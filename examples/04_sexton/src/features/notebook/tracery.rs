//! The causes' window as numbers: where its panes stand so that they fit
//! ([`fit`]), and its lines of light as triangles ([`Ink`]).

use tungsten::core::Vec2;
use tungsten::core::ui::UiVertex;

use super::causes::Cause;

/// The window's distance from its mount's sides and from its foot, where the
/// title starts, in UI units.
pub(super) const SIDE: f32 = 14.0;
pub(super) const FOOT: f32 = 18.0;
/// The space between two panes, a pane's round its words, the least a pane
/// is wide, and the space round words with no pane.
const APART: f32 = 16.0;
const PANE: Vec2 = Vec2::new(30.0, 10.0);
const LEAST: f32 = 104.0;
pub(super) const BARE: Vec2 = Vec2::new(8.0, 10.0);
/// A day's tab: how high it is, and how much of that lies on its pane.
pub(super) const TAB: f32 = 20.0;
pub(super) const OVER: f32 = 9.0;
/// The least a line shows between two rows, and the most that lies between
/// them.
const SEEN: f32 = 17.0;
const MOST: f32 = 74.0;
/// How high over its pane a chevron stands, and the room a line takes beside
/// the panes it passes.
const CHEVRON: f32 = 16.0;
const PASS: f32 = 2.0;
/// The longest line of words tried first, and by how much the next is
/// shorter, `BREAKS` times.
const LONGEST: f32 = 250.0;
const SHORTER: f32 = 22.0;
const BREAKS: u8 = 9;
/// How many straight parts an ogee is drawn in.
const PARTS: u8 = 18;

/// One way to set a cause's words, as the tree measured it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Way {
    pub words: String,
    pub size: Vec2,
}

/// Where a cause stands, in the mount's units.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Pane {
    /// Which of its words' ways it takes.
    pub way: usize,
    pub min: Vec2,
    pub size: Vec2,
    /// How many causes lie between it and the entry, and the row it stands
    /// in, that one or the next.
    pub depth: usize,
    row: usize,
}

/// A line of light up to a cause of `depth`.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Line {
    pub path: Vec<Vec2>,
    /// Whether he only heard of the cause.
    pub heard: bool,
    pub depth: usize,
}

/// A window laid out: its words' size over their style's, each cause's place,
/// `None` for one with no room, its lines, its joints with how far each
/// reaches and the chevrons, both with the row they are lit after.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Window {
    pub words: f32,
    pub panes: Vec<Option<Pane>>,
    pub lines: Vec<Line>,
    pub joints: Vec<(Vec2, f32, f32)>,
    pub chevrons: Vec<(Vec2, f32)>,
}

/// One try at a window: how many of the entry's own causes stand in it, its
/// words' size over their style's, how many rows, whether every second pane
/// with nothing over it stands a row higher, and the longest line.
#[derive(Debug, Clone, Copy)]
struct Try {
    first: usize,
    words: f32,
    rows: usize,
    raised: bool,
    longest: f32,
}

/// The window of `causes`, whose words measure as `ways`, in `room`, with
/// words `scale` of their style's size: the first try that fits, of shorter
/// lines, then a pane in two raised, then fewer rows, then smaller words and
/// at last fewer causes. With none, no pane stands.
pub(super) fn fit(causes: &[Cause], ways: &[Vec<Way>], room: Vec2, scale: f32) -> Window {
    let mut depths: Vec<usize> = Vec::new();
    for cause in causes {
        depths.push(cause.of.map_or(0, |of| depths[of] + 1));
    }
    let deepest = depths.iter().max().map_or(0, |depth| depth + 1);
    let own = causes.iter().filter(|cause| cause.of.is_none()).count();
    // Never under 0.6 of the size they are drawn in, however large the
    // player's.
    let least = ((6.0 / scale).ceil() as u8).clamp(3, 6);
    for first in (1..=own).rev() {
        for tenths in (least..=10).rev() {
            for rows in (1..=deepest).rev() {
                for raised in [false, true] {
                    for shorter in 0..BREAKS {
                        let by = Try {
                            first,
                            words: f32::from(tenths) / 10.0,
                            rows,
                            raised,
                            longest: LONGEST - SHORTER * f32::from(shorter),
                        };
                        let window = stand(causes, ways, &depths, (room, scale), by);
                        if let Some(window) = window {
                            return window;
                        }
                    }
                }
            }
        }
    }
    Window {
        words: 1.0,
        panes: vec![None; causes.len()],
        ..Window::default()
    }
}

/// The window `by` makes, or `None` where it is wider or higher than `room`.
fn stand(
    causes: &[Cause],
    ways: &[Vec<Way>],
    depths: &[usize],
    (room, scale): (Vec2, f32),
    by: Try,
) -> Option<Window> {
    let mut panes: Vec<Option<Pane>> = Vec::new();
    for (at, cause) in causes.iter().enumerate() {
        let here = match cause.of {
            None => at < by.first,
            Some(of) => panes[of].is_some() && depths[at] < by.rows,
        };
        panes.push(here.then(|| {
            let way = way(&ways[at], by.longest / by.words);
            let words = ways[at][way].size * by.words;
            let size = match cause.entry {
                Some(_) => (words + PANE).max(Vec2::new(LEAST, 0.0)),
                None => words + BARE,
            };
            let size = Vec2::new(size.x.min(room.x), size.y).ceil();
            let (min, depth) = (Vec2::ZERO, depths[at]);
            Pane {
                way,
                min,
                size,
                depth,
                row: depth,
            }
        }));
    }
    let mut middles = vec![0.0; causes.len()];
    let reach = spread(causes, &mut panes, &mut middles, None, by.raised);
    let left = reach.iter().map(|row| row.0).fold(0.0, f32::min);
    let right = reach.iter().map(|row| row.1).fold(0.0, f32::max);
    if right - left > room.x {
        return None;
    }
    // Each row as high as its highest pane, the rows spread over the height.
    let mut rows: Vec<f32> = Vec::new();
    for pane in panes.iter().flatten() {
        if rows.len() <= pane.row {
            rows.resize(pane.row + 1, 0.0);
        }
        rows[pane.row] = rows[pane.row].max(pane.size.y);
    }
    let kept_back: Vec<bool> = (0..causes.len())
        .map(|at| {
            let mut kids = causes.iter().zip(&panes);
            panes[at].is_some() && kids.any(|(kid, pane)| kid.of == Some(at) && pane.is_none())
        })
        .collect();
    let tab = TAB * scale * by.words - OVER;
    let head = if kept_back.contains(&true) {
        tab.max(CHEVRON)
    } else {
        tab
    };
    let gap = (room.y - head - rows.iter().sum::<f32>()) / rows.len() as f32;
    if gap < SEEN + tab {
        return None;
    }
    let gap = gap.min(MOST);
    let mut feet = Vec::new();
    let mut y = room.y;
    for high in &rows {
        feet.push(y - gap);
        y -= gap + high;
    }
    // Under the middle where that is, else as near it as what stands allows.
    let sill = (-left).max((room.x / 2.0).min(room.x - right)).round() + SIDE;
    let mut window = Window {
        words: by.words,
        joints: vec![(Vec2::new(sill, room.y), 9.0, 0.6)],
        ..Window::default()
    };
    for (at, cause) in causes.iter().enumerate() {
        let below = cause.of.and_then(|of| panes[of].clone());
        let Some(pane) = &mut panes[at] else {
            continue;
        };
        let from = match (cause.of, &below) {
            (Some(of), Some(below)) => Vec2::new(middles[of], below.min.y - 4.0),
            _ => Vec2::new(sill, room.y - 5.0),
        };
        middles[at] = (middles[at] + cause.of.map_or(sill, |of| middles[of])).round();
        let (middle, foot) = (middles[at], feet[pane.row]);
        let top = foot - (rows[pane.row] + pane.size.y) / 2.0;
        pane.min = Vec2::new(middle - pane.size.x / 2.0, top).round();
        // A raised one's line goes past the row under it, upright.
        let mut path = ogee(from, Vec2::new(middle, feet[pane.depth] + 1.0));
        let to = Vec2::new(middle, pane.min.y + pane.size.y + 1.0);
        path.push(to);
        window.lines.push(Line {
            path,
            heard: cause.entry.is_none(),
            depth: pane.depth,
        });
        let head = Vec2::new(middle, pane.min.y);
        let after = pane.depth as f32 + 1.0;
        let over = causes.iter().zip(&panes);
        let mut over = over.filter(|(over, _)| over.of == Some(at));
        if over.any(|(_, pane)| pane.is_some()) {
            window.joints.push((head, 6.0, after + 0.6));
        }
        if kept_back[at] {
            window.chevrons.push((head, after));
        }
    }
    window.panes = panes;
    Some(window)
}

/// Which of `ways` keeps to `longest`: the one line, or else the break whose
/// longer line is the least, the longer on top for choice.
fn way(ways: &[Way], longest: f32) -> usize {
    if ways.first().is_none_or(|way| way.size.x <= longest) {
        return 0;
    }
    let weight = |way: &Way| {
        let (top, foot) = way.words.split_once('\n').unwrap_or_default();
        let hangs = top.chars().count() < foot.chars().count();
        way.size.x * [1.0, 1.15][usize::from(hangs)]
    };
    let broken = (1..ways.len()).min_by(|a, b| weight(&ways[*a]).total_cmp(&weight(&ways[*b])));
    broken.unwrap_or(0)
}

/// Stands the causes of `of` beside each other, each with what stands over it
/// close against the last, and sets their `middles` from the one between the
/// first and the last, under which `of` stands. Returns how far they reach to
/// the left and the right of that, a row at a time.
fn spread(
    causes: &[Cause],
    panes: &mut [Option<Pane>],
    middles: &mut [f32],
    of: Option<usize>,
    raised: bool,
) -> Vec<(f32, f32)> {
    let its = (0..causes.len()).filter(|&at| causes[at].of == of && panes[at].is_some());
    let its: Vec<usize> = its.collect();
    let mut reach: Vec<(f32, f32)> = Vec::new();
    for (nth, &at) in its.iter().enumerate() {
        let over = spread(causes, panes, middles, Some(at), raised);
        let Some(pane) = &mut panes[at] else {
            continue;
        };
        let half = pane.size.x / 2.0;
        let mut own = vec![(-half, half)];
        if raised && nth % 2 == 1 && over.is_empty() {
            pane.row += 1;
            own.insert(0, (-PASS, PASS));
        }
        own.extend(over);
        let clear = own.iter().zip(&reach);
        let clear = clear.map(|(own, reach)| reach.1 - own.0 + APART);
        let middle = clear.fold(0.0, f32::max);
        middles[at] = middle;
        for (row, (left, right)) in own.into_iter().enumerate() {
            let own = (middle + left, middle + right);
            match reach.get_mut(row) {
                Some(reach) => *reach = (reach.0.min(own.0), reach.1.max(own.1)),
                None => reach.push(own),
            }
        }
    }
    let (Some(&first), Some(&last)) = (its.first(), its.last()) else {
        return reach;
    };
    let middle = f32::midpoint(middles[first], middles[last]);
    for at in its {
        middles[at] -= middle;
    }
    let reach = reach.into_iter();
    let reach = reach.map(|(left, right)| (left - middle, right - middle));
    reach.collect()
}

/// A line from `from` to `to`, upright where it leaves and where it lands.
fn ogee(from: Vec2, to: Vec2) -> Vec<Vec2> {
    let up = to.y - from.y;
    let bend = [
        from,
        Vec2::new(from.x, from.y + up * 0.66),
        Vec2::new(to.x, from.y + up * 0.34),
        to,
    ];
    let at = |part: u8| {
        let t = f32::from(part) / f32::from(PARTS);
        let u = 1.0 - t;
        let by = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        let parts = bend.iter().zip(by).map(|(point, by)| *point * by);
        parts.sum()
    };
    (0..=PARTS).map(at).collect()
}

/// Triangles over a box, drawn in its units with edges one unit soft.
#[derive(Debug, Default)]
pub struct Ink {
    size: Vec2,
    pub triangles: Vec<UiVertex>,
}

impl Ink {
    /// Nothing yet, over a box of `size`.
    pub fn new(size: Vec2) -> Self {
        let triangles = Vec::new();
        Self { size, triangles }
    }

    /// A line along `path`, `wide` across, in `color` as far as `lit`.
    pub fn line(&mut self, path: &[Vec2], wide: f32, color: [u8; 3], lit: f32) {
        let (full, soft) = ((wide - 1.0).max(0.0) / 2.0, f32::midpoint(wide, 1.0));
        let across = |at: usize| {
            let (from, to) = (at.saturating_sub(1), (at + 1).min(path.len() - 1));
            (path[to] - path[from]).normalize_or_zero().perp()
        };
        let strips = [
            [(-soft, 0.0), (-full, lit)],
            [(-full, lit), (full, lit)],
            [(full, lit), (soft, 0.0)],
        ];
        for at in 1..path.len() {
            for [near, far] in strips {
                let corner = |at: usize, (by, lit): (f32, f32)| (path[at] + across(at) * by, lit);
                let [a, b] = [near, far].map(|by| corner(at - 1, by));
                let [c, d] = [far, near].map(|by| corner(at, by));
                self.fill([a, b, c], color);
                self.fill([a, c, d], color);
            }
        }
    }

    /// A square on its corner that reaches `reach` from `at`.
    pub fn diamond(&mut self, at: Vec2, reach: f32, color: [u8; 3], lit: f32) {
        let ring = |reach: f32, lit: f32| {
            let ways = [Vec2::NEG_Y, Vec2::X, Vec2::Y, Vec2::NEG_X];
            ways.map(|way| (at + way * reach, lit))
        };
        let (full, soft) = (ring(reach - 0.7, lit), ring(reach + 0.7, 0.0));
        for side in 0..4 {
            let next = (side + 1) % 4;
            self.fill([(at, lit), full[side], full[next]], color);
            self.fill([full[side], soft[side], soft[next]], color);
            self.fill([full[side], soft[next], full[next]], color);
        }
    }

    /// A box from `min` to `max` in `color`, lit as far at its top and at its
    /// foot as `lit` says.
    pub fn quad(&mut self, min: Vec2, max: Vec2, color: [u8; 3], [top, foot]: [f32; 2]) {
        let corners = [min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)];
        let [a, b, c, d] = corners;
        self.fill([(a, top), (b, top), (c, foot)], color);
        self.fill([(a, top), (c, foot), (d, foot)], color);
    }

    /// One triangle, each corner a point and how far it is lit.
    fn fill(&mut self, corners: [(Vec2, f32); 3], [r, g, b]: [u8; 3]) {
        let corner = |(at, lit): (Vec2, f32)| {
            let alpha = (255.0 * lit).round() as u8;
            UiVertex::new(at / self.size, [r, g, b, alpha])
        };
        self.triangles.extend(corners.map(corner));
    }
}
