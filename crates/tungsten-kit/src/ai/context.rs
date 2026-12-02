//! Context steering's map (8.14, §2.5): interest and danger over a fixed
//! set of directions, the contributors' writes, the mask and the choice.
//! Pure functions over plain data with no World, so `steer` maps them on
//! the workers and `explain_steer` reads the same ones.

use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};

use glam::Vec2;

/// The fewest directions an entry may have.
pub(crate) const LEAST_DIRECTIONS: usize = 4;

/// The most directions an entry may have.
pub(crate) const MOST_DIRECTIONS: usize = 32;

/// Direction `i` of `n`: at angle 2πi/n from east, turning toward +y.
pub(crate) fn direction(i: usize, n: usize) -> Vec2 {
    let angle = TAU * i as f32 / n as f32;
    Vec2::new(angle.cos(), angle.sin())
}

/// The `n` directions' unit vectors, the rest of the table zero.
pub(crate) fn directions(n: usize) -> [Vec2; MOST_DIRECTIONS] {
    let mut units = [Vec2::ZERO; MOST_DIRECTIONS];
    for (i, unit) in units.iter_mut().enumerate().take(n) {
        *unit = direction(i, n);
    }
    units
}

/// One contributor's writes before its weight: interest summed, danger
/// summed (an overlap adds) and stopped at 1 once weighted.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Writes {
    pub(crate) interest: [f32; MOST_DIRECTIONS],
    pub(crate) danger: [f32; MOST_DIRECTIONS],
}

impl Default for Writes {
    fn default() -> Self {
        Self {
            interest: [0.0; MOST_DIRECTIONS],
            danger: [0.0; MOST_DIRECTIONS],
        }
    }
}

impl Writes {
    /// Cleared for the next contributor.
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    /// Interest in a lobe about `toward` (a unit vector): (1 + cos θ) / 2
    /// times `strength`, so a side step keeps half and the way back none.
    pub(crate) fn lobe(&mut self, units: &[Vec2], toward: Vec2, strength: f32) {
        if !(strength > 0.0 && toward.is_finite()) || toward == Vec2::ZERO {
            return;
        }
        for (interest, unit) in self.interest.iter_mut().zip(units) {
            *interest += strength * (1.0 + unit.dot(toward)) * 0.5;
        }
    }

    /// Danger toward a point in `toward` (a unit vector): max(0, cos θ)
    /// times `strength`.
    pub(crate) fn toward(&mut self, units: &[Vec2], toward: Vec2, strength: f32) {
        if !(strength > 0.0 && toward.is_finite()) || toward == Vec2::ZERO {
            return;
        }
        for (danger, unit) in self.danger.iter_mut().zip(units) {
            *danger += strength * unit.dot(toward).max(0.0);
        }
    }
}

/// The map: each direction's interest and danger, and for each the
/// contributor (its index in the entry) that wrote the most of it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ContextMap {
    pub(crate) n: usize,
    pub(crate) interest: [f32; MOST_DIRECTIONS],
    pub(crate) danger: [f32; MOST_DIRECTIONS],
    pub(crate) interest_by: [Option<(u8, f32)>; MOST_DIRECTIONS],
    pub(crate) danger_by: [Option<(u8, f32)>; MOST_DIRECTIONS],
}

impl ContextMap {
    /// An empty map over `n` directions.
    pub(crate) fn new(n: usize) -> Self {
        Self {
            n: n.clamp(LEAST_DIRECTIONS, MOST_DIRECTIONS),
            interest: [0.0; MOST_DIRECTIONS],
            danger: [0.0; MOST_DIRECTIONS],
            interest_by: [None; MOST_DIRECTIONS],
            danger_by: [None; MOST_DIRECTIONS],
        }
    }

    /// Adds contributor `by`'s `writes` at `weight`: its interest summed
    /// into the map's, its danger stopped at 1 and the map's the larger.
    pub(crate) fn add(&mut self, by: u8, weight: f32, writes: &Writes) {
        for i in 0..self.n {
            let interest = weight * writes.interest[i];
            if interest > 0.0 {
                self.interest[i] += interest;
                if self.interest_by[i].is_none_or(|(_, most)| interest > most) {
                    self.interest_by[i] = Some((by, interest));
                }
            }
            let danger = (weight * writes.danger[i]).min(1.0);
            if danger > self.danger[i] {
                self.danger[i] = danger;
                self.danger_by[i] = Some((by, danger));
            }
        }
    }

    /// The direction of its summed interest, Σ interestᵢ × directionᵢ over
    /// `units`, its first `n`: what it wants. `None` when that sum's length
    /// is within 1e-4 of the interest it sums, as opposed lobes cancel to a
    /// rounding's length.
    pub(crate) fn wanted(&self, units: &[Vec2]) -> Option<Vec2> {
        let (sum, total) = self.interest[..self.n]
            .iter()
            .zip(units)
            .fold((Vec2::ZERO, 0.0_f32), |(sum, total), (&interest, &unit)| {
                (sum + unit * interest, total + interest)
            });
        if sum.length() > total * 1.0e-4 {
            sum.try_normalize()
        } else {
            None
        }
    }
}

/// What a map chose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Choice {
    /// The winning direction; `None` stands.
    pub(crate) winner: Option<usize>,
    /// The masked directions, a bit each.
    pub(crate) masked: u32,
    /// The heading chosen, a unit vector; zero when it stands.
    pub(crate) heading: Vec2,
    /// The winner's own interest, at most 1, times 1 − its danger, times
    /// the queue's factor once [`queued`](Self::queued): 0 to 1.
    pub(crate) speed: f32,
}

impl Choice {
    /// The movement it writes: heading × speed.
    pub(crate) fn movement(&self) -> Vec2 {
        self.heading * self.speed
    }

    /// Its speed times the queue's `factor` (0 to 1), which reads the
    /// heading chosen.
    #[must_use]
    pub(crate) fn queued(mut self, factor: f32) -> Self {
        self.speed = (self.speed * factor.clamp(0.0, 1.0)).max(0.0);
        self
    }
}

/// The direction of `units[..n]` nearest `heading`, ties to the lower.
fn nearest(units: &[Vec2], n: usize, heading: Vec2) -> Option<usize> {
    if heading == Vec2::ZERO || !heading.is_finite() {
        return None;
    }
    let mut best: Option<(usize, f32)> = None;
    for (i, unit) in units.iter().enumerate().take(n) {
        let dot = unit.dot(heading);
        if best.is_none_or(|(_, most)| dot > most) {
            best = Some((i, dot));
        }
    }
    best.map(|(i, _)| i)
}

/// The choice (§2.5): a direction whose danger exceeds the lowest by more
/// than `tolerance` masked; the unmasked direction of greatest interest,
/// ties to the lower index, the one nearest `last` counted with `inertia`
/// for the choice alone when its own interest is above 0. With no
/// unmasked direction's own interest above 0, the direction of least
/// danger among those whose own interest is above 0 and danger below 1,
/// ties to the greater interest and then the lower index (§2.6's
/// fallback); with none, a stand. A parabola through the winner's and its unmasked neighbours' own
/// interest turns the heading by at most half a direction; the queue scales
/// the speed after ([`Choice::queued`]).
pub(crate) fn choose(
    map: &ContextMap,
    units: &[Vec2],
    tolerance: f32,
    inertia: f32,
    last: Option<Vec2>,
) -> Choice {
    let n = map.n;
    let lowest = map.danger[..n]
        .iter()
        .copied()
        .fold(f32::INFINITY, f32::min);
    let mut masked = 0_u32;
    for i in 0..n {
        if map.danger[i] > lowest + tolerance {
            masked |= 1 << i;
        }
    }
    let open = |i: usize| masked & (1 << i) == 0;
    let near = last.and_then(|last| nearest(units, n, last));
    let mut winner: Option<(usize, f32)> = None;
    for i in 0..n {
        let own = map.interest[i];
        if !open(i) || own <= 0.0 {
            continue;
        }
        let score = if near == Some(i) { own + inertia } else { own };
        if winner.is_none_or(|(_, best)| score > best) {
            winner = Some((i, score));
        }
    }
    let winner = winner.or_else(|| {
        // The mask leaves no direction with interest: the direction with
        // interest of least danger, ties to the greater interest, then the
        // lower index; one at danger 1 moves nothing, so it stands.
        let mut best: Option<(usize, f32, f32)> = None;
        for i in 0..n {
            let (own, danger) = (map.interest[i], map.danger[i]);
            if own > 0.0
                && danger < 1.0
                && best.is_none_or(|(_, least, most)| {
                    danger < least || (danger == least && own > most)
                })
            {
                best = Some((i, danger, own));
            }
        }
        best.map(|(i, _, own)| (i, own))
    });
    let Some((w, _)) = winner else {
        return Choice {
            winner: None,
            masked,
            heading: Vec2::ZERO,
            speed: 0.0,
        };
    };
    let own = |i: usize| if open(i) { map.interest[i] } else { 0.0 };
    let (left, centre, right) = (own((w + n - 1) % n), map.interest[w], own((w + 1) % n));
    let bend = left - 2.0 * centre + right;
    let offset = if bend < 0.0 {
        ((left - right) / (2.0 * bend)).clamp(-0.5, 0.5)
    } else {
        0.0
    };
    let angle = TAU * (w as f32 + offset) / n as f32;
    let heading = Vec2::new(angle.cos(), angle.sin());
    let speed = (centre.min(1.0) * (1.0 - map.danger[w])).max(0.0);
    Choice {
        winner: Some(w),
        masked,
        heading,
        speed,
    }
}

/// A box, its least and greatest corners.
pub(crate) type Rect = (Vec2, Vec2);

/// Where a ray from `from` along `unit` enters `rect`, in px: `Some(0)`
/// from inside it, `None` when it misses.
pub(crate) fn enters(from: Vec2, unit: Vec2, (min, max): Rect) -> Option<f32> {
    let (mut enter, mut leave) = (0.0_f32, f32::INFINITY);
    for (start, step, low, high) in [
        (from.x, unit.x, min.x, max.x),
        (from.y, unit.y, min.y, max.y),
    ] {
        if step == 0.0 {
            if start < low || start > high {
                return None;
            }
            continue;
        }
        let (mut t0, mut t1) = ((low - start) / step, (high - start) / step);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        enter = enter.max(t0);
        leave = leave.min(t1);
        if enter > leave {
            return None;
        }
    }
    Some(enter)
}

/// How far a ray from `from` inside `rect` runs along `unit` before it
/// leaves it.
pub(crate) fn leaves(from: Vec2, unit: Vec2, (min, max): Rect) -> f32 {
    let mut leave = f32::INFINITY;
    for (start, step, low, high) in [
        (from.x, unit.x, min.x, max.x),
        (from.y, unit.y, min.y, max.y),
    ] {
        if step > 0.0 {
            leave = leave.min((high - start) / step);
        } else if step < 0.0 {
            leave = leave.min((low - start) / step);
        }
    }
    leave.max(0.0)
}

/// Whether `point` lies in `rect`, its edges included.
pub(crate) fn inside(point: Vec2, (min, max): Rect) -> bool {
    point.cmpge(min).all() && point.cmple(max).all()
}

/// A ray contributor's danger over `rects` within `reach` (§2.5's `areas`
/// and `hazards`, as `walls`): along each direction, 1 − distance /
/// `reach` to the first box it enters; from inside a box, the distance to
/// leave it past the shortest way out, over `reach`, so the shortest way
/// out carries none at any weight and a holder leaves at its pace. The
/// largest over the boxes.
pub(crate) fn ray_rects(
    writes: &mut Writes,
    units: &[Vec2],
    from: Vec2,
    reach: f32,
    rects: impl Iterator<Item = Rect>,
) {
    let mut leave = [0.0_f32; MOST_DIRECTIONS];
    for rect in rects {
        if inside(from, rect) {
            let mut shortest = f32::INFINITY;
            for (at, &unit) in leave.iter_mut().zip(units) {
                *at = leaves(from, unit, rect);
                shortest = shortest.min(*at);
            }
            for (danger, at) in writes.danger.iter_mut().zip(&leave).take(units.len()) {
                *danger = danger.max(((at - shortest) / reach).min(1.0));
            }
        } else {
            for (danger, &unit) in writes.danger.iter_mut().zip(units) {
                if let Some(at) = enters(from, unit, rect).filter(|at| *at <= reach) {
                    *danger = danger.max(1.0 - at / reach);
                }
            }
        }
    }
}

/// A grid's cells as `walls` reads them: its top-left, a cell's size, its
/// columns and rows and its blocked bytes, row-major.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cells<'a> {
    pub(crate) origin: Vec2,
    pub(crate) cell: Vec2,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) blocked: &'a [u8],
}

impl Cells<'_> {
    /// Whether the cell at `(col, row)` is on the grid and blocked.
    fn blocked(&self, col: i64, row: i64) -> bool {
        col >= 0
            && row >= 0
            && col < i64::from(self.width)
            && row < i64::from(self.height)
            && self.blocked[(row as usize) * self.width as usize + col as usize] != 0
    }

    /// The distance along `unit` from `from` to the first blocked cell
    /// past the one it starts in, within `reach`.
    pub(crate) fn first_blocked(&self, from: Vec2, unit: Vec2, reach: f32) -> Option<f32> {
        if !(self.cell.x > 0.0 && self.cell.y > 0.0) {
            return None;
        }
        let at = (from - self.origin) / self.cell;
        let (mut col, mut row) = (at.x.floor() as i64, at.y.floor() as i64);
        let axis = |unit: f32, at: i64, from: f32, origin: f32, side: f32| {
            if unit > 0.0 {
                (
                    1,
                    (origin + (at + 1) as f32 * side - from) / unit,
                    side / unit,
                )
            } else if unit < 0.0 {
                (-1, (origin + at as f32 * side - from) / unit, -side / unit)
            } else {
                (0, f32::INFINITY, f32::INFINITY)
            }
        };
        let (step_x, mut next_x, delta_x) = axis(unit.x, col, from.x, self.origin.x, self.cell.x);
        let (step_y, mut next_y, delta_y) = axis(unit.y, row, from.y, self.origin.y, self.cell.y);
        loop {
            let at = next_x.min(next_y);
            if at.is_nan() || at > reach {
                return None;
            }
            if next_x <= next_y {
                col += step_x;
                next_x += delta_x;
            } else {
                row += step_y;
                next_y += delta_y;
            }
            if self.blocked(col, row) {
                return Some(at.max(0.0));
            }
        }
    }
}

/// `walls`' danger: along each direction, 1 − distance / `reach` to the
/// first blocked cell of `cells` within `reach`.
pub(crate) fn walls(writes: &mut Writes, units: &[Vec2], cells: &Cells, from: Vec2, reach: f32) {
    for (danger, &unit) in writes.danger.iter_mut().zip(units) {
        if let Some(at) = cells.first_blocked(from, unit, reach) {
            *danger = 1.0 - at / reach;
        }
    }
}

/// The unit vector from `from` to `to` and the distance, `None` when they
/// meet.
fn toward(from: Vec2, to: Vec2) -> Option<(Vec2, f32)> {
    let distance = from.distance(to);
    (distance > 0.0 && distance.is_finite()).then(|| ((to - from) / distance, distance))
}

/// `path`: interest toward the navigator's recorded `heading` at its
/// `pace`; nothing while it stands.
pub(crate) fn path(writes: &mut Writes, units: &[Vec2], heading: Option<(Vec2, f32)>) {
    if let Some((heading, pace)) = heading {
        writes.lobe(units, heading.normalize_or_zero(), pace.min(1.0));
    }
}

/// `seek`: interest toward `point` plus `velocity` × min(`lead`, distance
/// / `speed`), the holder's speed (a standing one leads by `lead` in
/// full); its strength distance / `arrive` within `arrive`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn seek(
    writes: &mut Writes,
    units: &[Vec2],
    centre: Vec2,
    speed: f32,
    point: Vec2,
    velocity: Vec2,
    lead: f32,
    arrive: f32,
) {
    let distance = centre.distance(point);
    let ahead = if speed > 0.0 {
        lead.min(distance / speed)
    } else {
        lead
    };
    let led = point + velocity * ahead;
    let Some((unit, distance)) = toward(centre, led) else {
        return;
    };
    let strength = if arrive > 0.0 && distance < arrive {
        distance / arrive
    } else {
        1.0
    };
    writes.lobe(units, unit, strength);
}

/// `flee`: within `range` of `point` led by `velocity` × `lead`, interest
/// away and danger toward it, both 1 − distance / `range`.
pub(crate) fn flee(
    writes: &mut Writes,
    units: &[Vec2],
    centre: Vec2,
    point: Vec2,
    velocity: Vec2,
    range: f32,
    lead: f32,
) {
    let led = point + velocity * lead;
    let Some((unit, distance)) = toward(centre, led) else {
        return;
    };
    if distance >= range {
        return;
    }
    let strength = 1.0 - distance / range;
    writes.lobe(units, -unit, strength);
    writes.toward(units, unit, strength);
}

/// `wander`: interest toward the heading at `angle` radians.
pub(crate) fn wander(writes: &mut Writes, units: &[Vec2], angle: f32) {
    writes.lobe(units, Vec2::new(angle.cos(), angle.sin()), 1.0);
}

/// `wander`'s angle at `game` seconds: each period of `every` draws a
/// heading within `spread` radians of east by `draw(period)` (0 to 1),
/// eased from one period's to the next's along the shorter arc.
pub(crate) fn wander_angle(game: f64, every: f32, spread: f32, draw: impl Fn(u64) -> f64) -> f32 {
    let at = (game / f64::from(every)).max(0.0);
    let period = at.floor();
    let into = (at - period) as f32;
    let angle = |period: f64| ((draw(period as u64) - 0.5) * f64::from(spread)) as f32;
    let from = angle(period);
    let turn = (angle(period + 1.0) - from + PI).rem_euclid(TAU) - PI;
    from + turn * ease(into)
}

/// `keep_range`: interest toward `point` past `far`, away inside `near`,
/// along both tangents at half strength between: half of |cos θ| about the
/// tangent, since two opposite lobes would sum to the same interest in
/// every direction.
pub(crate) fn keep_range(
    writes: &mut Writes,
    units: &[Vec2],
    centre: Vec2,
    point: Vec2,
    near: f32,
    far: f32,
) {
    let Some((unit, distance)) = toward(centre, point) else {
        return;
    };
    if distance > far {
        writes.lobe(units, unit, 1.0);
    } else if distance < near {
        writes.lobe(units, -unit, 1.0);
    } else {
        let tangent = unit.perp();
        for (interest, direction) in writes.interest.iter_mut().zip(units) {
            *interest += 0.5 * direction.dot(tangent).abs();
        }
    }
}

/// `strafe`: interest along the tangent about `point` its draw picks:
/// below a half, the one `perp` gives, else the other.
pub(crate) fn strafe(writes: &mut Writes, units: &[Vec2], centre: Vec2, point: Vec2, draw: f64) {
    let Some((unit, _)) = toward(centre, point) else {
        return;
    };
    let tangent = if draw < 0.5 {
        unit.perp()
    } else {
        -unit.perp()
    };
    writes.lobe(units, tangent, 1.0);
}

/// `follow`: interest toward the point `distance` behind `point` along
/// its `heading`, or `distance` short of it on the holder's side without
/// one; its strength distance / `arrive` within `arrive`.
pub(crate) fn follow(
    writes: &mut Writes,
    units: &[Vec2],
    centre: Vec2,
    point: Vec2,
    heading: Option<Vec2>,
    distance: f32,
    arrive: f32,
) {
    let behind = match heading.map(Vec2::normalize_or_zero) {
        Some(heading) if heading != Vec2::ZERO => point - heading * distance,
        _ => match toward(point, centre) {
            Some((unit, _)) => point + unit * distance,
            None => point,
        },
    };
    let Some((unit, gap)) = toward(centre, behind) else {
        return;
    };
    let strength = if arrive > 0.0 && gap < arrive {
        gap / arrive
    } else {
        1.0
    };
    writes.lobe(units, unit, strength);
}

/// `separation`'s danger from one neighbour at `other` of radius
/// `other_radius`: toward it, 1 − gap / `radius` while the gap (the
/// distance less both radii) is under `radius`.
pub(crate) fn separate(
    writes: &mut Writes,
    units: &[Vec2],
    centre: Vec2,
    own_radius: f32,
    other: Vec2,
    other_radius: f32,
    radius: f32,
) {
    let Some((unit, distance)) = toward(centre, other) else {
        return;
    };
    let gap = distance - own_radius - other_radius;
    if gap < radius {
        writes.toward(units, unit, (1.0 - gap.max(0.0) / radius).min(1.0));
    }
}

/// `influence`'s danger: along each direction, a layer's `level` `reach`
/// ahead of `centre`, past `above`, as (level − `above`) / (1 − `above`).
pub(crate) fn influence(
    writes: &mut Writes,
    units: &[Vec2],
    centre: Vec2,
    reach: f32,
    above: f32,
    level: impl Fn(Vec2) -> f32,
) {
    for (danger, &unit) in writes.danger.iter_mut().zip(units) {
        let past = (level(centre + unit * reach) - above) / (1.0 - above);
        if past > 0.0 {
            *danger = past.min(1.0);
        }
    }
}

/// `alignment`: interest along `mean`, the mean velocity of the neighbours
/// it reads, its strength that mean's length over the holder's `speed`
/// (its mover's last, read as at least 1 px/s), at most 1: a standing
/// holder takes a moving herd's whole, and a mean that cancels to a
/// rounding's length nothing.
pub(crate) fn align(writes: &mut Writes, units: &[Vec2], mean: Vec2, speed: f32) {
    let length = mean.length();
    if !(length > 0.0 && length.is_finite()) {
        return;
    }
    let strength = (length / speed.max(1.0)).min(1.0);
    writes.lobe(units, mean / length, strength);
}

/// `cohesion`: interest toward `mean`, the mean centre of the neighbours
/// it reads, its strength the distance to it over `radius`, at most 1.
pub(crate) fn cohere(writes: &mut Writes, units: &[Vec2], centre: Vec2, mean: Vec2, radius: f32) {
    if let Some((unit, distance)) = toward(centre, mean) {
        writes.lobe(units, unit, (distance / radius).min(1.0));
    }
}

/// `queue`'s factor from one neighbour `ahead` of the holder (its centre
/// less the holder's): within 45° of `heading` and its gap (the distance
/// less `radii`, both radii) under `gap`, max(0, its gap / `gap`); else 1.
/// Whatever its speed: one pulling away opens the gap and the cut fades
/// with it, and one coming on is held off for `pass` or separation to turn
/// aside.
pub(crate) fn queue_factor(heading: Vec2, ahead: Vec2, radii: f32, gap: f32) -> f32 {
    let distance = ahead.length();
    if !(distance > 0.0 && distance.is_finite()) || ahead.dot(heading) < distance * FRAC_1_SQRT_2 {
        return 1.0;
    }
    let between = distance - radii;
    if between >= gap {
        return 1.0;
    }
    (between / gap).max(0.0)
}

/// `pass`'s strength from one neighbour `ahead` of the holder (its centre
/// less the holder's): ahead of `reference` (the cosine of its bearing
/// above 0) and coming against it (its `velocity` along `reference` below
/// 0), its gap (the distance less `radii`, both radii) under `reach`:
/// (1 − gap / `reach`) × that cosine; else 0.
pub(crate) fn pass_strength(
    reference: Vec2,
    ahead: Vec2,
    radii: f32,
    velocity: Vec2,
    reach: f32,
) -> f32 {
    let distance = ahead.length();
    if !(distance > 0.0 && distance.is_finite()) || velocity.dot(reference) >= 0.0 {
        return 0.0;
    }
    let bearing = ahead.dot(reference) / distance;
    let gap = (distance - radii).max(0.0);
    if bearing <= 0.0 || gap >= reach {
        return 0.0;
    }
    (1.0 - gap / reach) * bearing
}

/// `unit` turned 90° to the right on a y-down screen: east's right is
/// south.
pub(crate) fn right_of(unit: Vec2) -> Vec2 {
    Vec2::new(-unit.y, unit.x)
}

/// A smooth step from 0 to 1 over `t` in 0 to 1.
pub(crate) fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
#[path = "../tests/context.rs"]
mod tests;
