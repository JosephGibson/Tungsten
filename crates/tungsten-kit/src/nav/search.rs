//! A* over a navigation grid (redo 8.2's first plan, §2.4): 8 neighbours,
//! 10 straight and 14 diagonal, a diagonal only where both orthogonal cells
//! hold the body, so no corner is cut; the octile heuristic; ties by the
//! lower f, then the higher g, then the lower cell index, so equal paths
//! tie the same way on every run. A search expands at most
//! [`NavBudget::nodes`] cells and allocates its path alone: its scratch is
//! its grid's, sized once and stamped by a search counter.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use glam::Vec2;
use tungsten_core::World;
use tungsten_core::physics::SpatialFilter;

use super::grid::{Grid, NavBudget, NavGrids, Sight, footprint};

/// A straight step's cost.
const STRAIGHT: u32 = 10;
/// A diagonal step's cost.
const DIAGONAL: u32 = 14;
/// The rings of cells an end that cannot hold the body looks through for
/// one that can.
const SNAP_RINGS: i64 = 2;
/// How far, in px, a box may touch a blocked cell without meeting it: a box
/// flush against a wall slides along it, as a cast does.
const TOUCH: f32 = 1e-3;
/// The neighbours' offsets, straight first, in a fixed order.
const STEPS: [(i64, i64); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];

/// How a [`NavPath`] ends (redo 8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NavEnd {
    /// At the goal's own cell.
    Complete,
    /// At a cell beside the goal, which it snapped to because the goal's own
    /// cell could not hold the body.
    Near,
    /// At the expanded cell nearest the goal: the search's node bound
    /// ([`NavBudget::nodes`]) stopped it before the goal.
    Bounded,
    /// At the expanded cell nearest the goal: no cell was left to search,
    /// so the goal is out of reach.
    Unreachable,
}

/// A path [`find_path`] found: its waypoints in world px, how it ends, and
/// the cells its body's box crosses along them.
#[derive(Debug, Clone, PartialEq)]
pub struct NavPath {
    points: Vec<Vec2>,
    /// The cells, by row-major index, the box covers along its segments,
    /// sorted.
    cells: Vec<u32>,
    end: NavEnd,
    /// The grid it was searched on; `None` for a straight walk off every
    /// grid.
    pub(crate) grid: Option<u64>,
    /// The half extents of the box it was pulled for.
    pub(crate) half: Vec2,
}

impl NavPath {
    /// Its waypoints in world px, in order, never empty: the centres of the
    /// body's footprints where the path turns, the last `to` itself only
    /// when the path is [`Complete`](NavEnd::Complete) and the box fits
    /// there, else the goal cell's footprint centre.
    #[must_use]
    pub fn points(&self) -> &[Vec2] {
        &self.points
    }

    /// How it ends.
    #[must_use]
    pub fn end(&self) -> NavEnd {
        self.end
    }

    /// The straight walk to `point` of a navigator with no grid under it.
    pub(crate) fn straight(point: Vec2) -> Self {
        Self {
            points: vec![point],
            cells: Vec::new(),
            end: NavEnd::Complete,
            grid: None,
            half: Vec2::ZERO,
        }
    }

    /// The path, ending `end` instead.
    pub(crate) fn ending(mut self, end: NavEnd) -> Self {
        self.end = end;
        self
    }

    /// Whether any of `changed`, sorted, is among the cells the path's box
    /// crosses.
    pub(crate) fn meets(&self, changed: &[u32]) -> bool {
        let (mut a, mut b) = (0, 0);
        while a < self.cells.len() && b < changed.len() {
            match self.cells[a].cmp(&changed[b]) {
                Ordering::Less => a += 1,
                Ordering::Greater => b += 1,
                Ordering::Equal => return true,
            }
        }
        false
    }
}

/// A path for a body of `size` whose centre is at `from`, to `to`, on the
/// grid of the placement under `from` for what `filter`, its mover's own,
/// sees, built or brought up to date first. `None` when no placement's map
/// holds `from`, when `to` lies off that placement, or when no cell within
/// two of either end holds the body. Under a
/// [`Floors`](tungsten_core::Floors) table, a mover's filter through
/// [`floor_filter`](tungsten_core::floor_filter) searches its floor's grid.
///
/// The ends are the body's footprints under them (its widest side in cells,
/// 1 to 8), an end that cannot hold it snapped to the nearest cell that
/// can within two, ring by ring, ties by cell index. The path is pulled
/// straight: a waypoint is dropped while the box swept from the last kept
/// one to the next covers no blocked cell, so no pulled corner clips a wall.
/// Past [`NavBudget::nodes`] expansions, or with no cell left to search, it
/// goes to the expanded cell nearest the goal ([`NavPath::end`]). It inserts
/// the [`NavGrids`] resource when the World has none.
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::physics::SpatialFilter;
/// use tungsten_core::{LayerKind, TilemapData, TilemapInstance, TilemapRegistry, World};
/// use tungsten_kit::{NavEnd, find_path};
///
/// // A 10 × 6 room of 16 px cells with a wall down column 4, open at the
/// // bottom row.
/// let mut room = TilemapData::new(16, 16, 10, 6);
/// let wall = room.add_tile("wall");
/// let walls = room.add_layer("walls", LayerKind::Collision);
/// for row in 0..5 {
///     room.set_tile(walls, 4, row, wall);
/// }
/// let mut world = World::new();
/// world.insert_resource(TilemapRegistry::new());
/// world.resource_mut::<TilemapRegistry>().insert("room".into(), room);
/// let placed = world.spawn();
/// world.insert(placed, TilemapInstance::new("room", Vec2::ZERO));
///
/// let to = Vec2::new(120.0, 24.0);
/// let path = find_path(&mut world, Vec2::new(24.0, 24.0), to, Vec2::splat(12.0), &SpatialFilter::new())
///     .unwrap();
/// assert_eq!(path.end(), NavEnd::Complete);
/// assert_eq!(*path.points().last().unwrap(), to);
/// // Round the wall's foot, under row 5's top.
/// assert!(path.points().iter().any(|point| point.y > 80.0));
/// ```
pub fn find_path(
    world: &mut World,
    from: Vec2,
    to: Vec2,
    size: Vec2,
    filter: &SpatialFilter,
) -> Option<NavPath> {
    if !(from.is_finite() && to.is_finite() && size.is_finite()) {
        return None;
    }
    if !world.has_resource::<NavGrids>() {
        world.insert_resource(NavGrids::default());
    }
    let nodes = world
        .get_resource::<NavBudget>()
        .copied()
        .unwrap_or_default()
        .nodes();
    let mut grids = std::mem::take(world.resource_mut::<NavGrids>());
    grids.refresh(world);
    let path = grids
        .grid_at(world, from, Sight::of(filter))
        .and_then(|index| grids.grids[index].search(from, to, size.max(Vec2::ZERO), nodes));
    *world.resource_mut::<NavGrids>() = grids;
    path
}

/// An open cell: its f and g costs and its index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Open {
    f: u32,
    g: u32,
    cell: u32,
}

impl Ord for Open {
    /// The heap pops the greatest: the lowest f, then the highest g, then
    /// the lowest cell index.
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .f
            .cmp(&self.f)
            .then(self.g.cmp(&other.g))
            .then(other.cell.cmp(&self.cell))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// How a search stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// It reached its goal cell.
    Reached,
    /// Its node bound stopped it.
    Bounded,
    /// No cell was left to search.
    Emptied,
}

/// A grid's search scratch, sized to it once and reused: per cell the
/// search that last reached it, its cost and its parent, the open heap,
/// and the lists a path is built in, so a search allocates its path alone.
#[derive(Debug, Default)]
pub(crate) struct Scratch {
    /// Per cell: twice the search that last reached it, plus one once
    /// closed.
    mark: Vec<u32>,
    /// Per cell: its cost from the start, valid while marked this search.
    cost: Vec<u32>,
    /// Per cell: the cell it was reached from.
    parent: Vec<u32>,
    /// The open cells.
    open: BinaryHeap<Open>,
    /// The searches since the marks were last cleared.
    search: u32,
    /// The last search's cells, start first.
    pub(crate) nodes: Vec<u32>,
    /// The last path's waypoints.
    points: Vec<Vec2>,
    /// The cells the last path's box crosses.
    crossed: Vec<u32>,
}

impl Scratch {
    /// Sized to `cells`, its marks cleared when it was another size.
    fn fit(&mut self, cells: usize) {
        if self.mark.len() != cells {
            self.mark.clear();
            self.mark.resize(cells, 0);
            self.cost.clear();
            self.cost.resize(cells, 0);
            self.parent.clear();
            self.parent.resize(cells, 0);
            self.search = 0;
        }
    }

    /// The next search's mark: its "reached" value, one more once closed.
    fn next_mark(&mut self) -> u32 {
        if self.search >= u32::MAX / 2 - 1 {
            self.mark.fill(0);
            self.search = 0;
        }
        self.search += 1;
        self.search * 2
    }
}

impl Grid {
    /// The path for a body of `size` from `from` to `to` on this grid, at
    /// most `nodes` cells expanded ([`find_path`]'s rules).
    pub(crate) fn search(
        &mut self,
        from: Vec2,
        to: Vec2,
        size: Vec2,
        nodes: u32,
    ) -> Option<NavPath> {
        let k = footprint(size, self.cell);
        if self.width < u32::from(k) || self.height < u32::from(k) {
            return None;
        }
        self.cell_under(to)?;
        let start = self.snap(self.footprint_at(from, k), k)?;
        let own = self.footprint_at(to, k);
        let goal = self.snap(own, k)?;
        let mut scratch = std::mem::take(&mut self.scratch);
        let (stop, reached) = self.astar(&mut scratch, start, goal, k, nodes);
        let end = match stop {
            Stop::Reached if goal == own => NavEnd::Complete,
            Stop::Reached => NavEnd::Near,
            Stop::Bounded => NavEnd::Bounded,
            Stop::Emptied => NavEnd::Unreachable,
        };
        // The cells, start first.
        scratch.nodes.clear();
        let mut at = reached;
        loop {
            scratch.nodes.push(at as u32);
            if at == start {
                break;
            }
            at = scratch.parent[at] as usize;
        }
        scratch.nodes.reverse();
        let half = size.min(self.cell * f32::from(k)) * 0.5;
        let path = self.pull(&mut scratch, from, to, half, k, end);
        self.scratch = scratch;
        Some(path)
    }

    /// The top-left cell of the `k` × `k` footprint nearest to centring on
    /// `point`, held on the grid.
    pub(crate) fn footprint_at(&self, point: Vec2, k: u8) -> usize {
        let side = f32::from(k);
        let local = (point - self.origin) / self.cell - Vec2::splat(side * 0.5 - 0.5);
        let col = local
            .x
            .floor()
            .clamp(0.0, (self.width - u32::from(k)) as f32) as u32;
        let row = local
            .y
            .floor()
            .clamp(0.0, (self.height - u32::from(k)) as f32) as u32;
        self.index(col, row)
    }

    /// The centre in world px of the `k` × `k` footprint whose top-left is
    /// the cell at `index`.
    pub(crate) fn footprint_centre(&self, index: usize, k: u8) -> Vec2 {
        let (col, row) = self.col_row(index);
        let half = f32::from(k) * 0.5;
        self.origin + (Vec2::new(col as f32, row as f32) + Vec2::splat(half)) * self.cell
    }

    /// `index` when its footprint fits, else the nearest cell within
    /// [`SNAP_RINGS`] whose footprint does, ring by ring, by distance and
    /// then index; `None` when none does.
    pub(crate) fn snap(&self, index: usize, k: u8) -> Option<usize> {
        if self.holds(index, k) {
            return Some(index);
        }
        let (col, row) = self.col_row(index);
        let (width, height) = (i64::from(self.width), i64::from(self.height));
        for ring in 1..=SNAP_RINGS {
            let mut best: Option<(i64, usize)> = None;
            for dy in -ring..=ring {
                for dx in -ring..=ring {
                    if dx.abs().max(dy.abs()) != ring {
                        continue;
                    }
                    let (c, r) = (i64::from(col) + dx, i64::from(row) + dy);
                    if c < 0 || r < 0 || c >= width || r >= height {
                        continue;
                    }
                    let at = self.index(c as u32, r as u32);
                    let key = (dx * dx + dy * dy, at);
                    if self.holds(at, k) && best.is_none_or(|best| key < best) {
                        best = Some(key);
                    }
                }
            }
            if let Some((_, at)) = best {
                return Some(at);
            }
        }
        None
    }

    /// The octile distance's cost from `index` to `goal`.
    fn heuristic(&self, index: usize, goal: (u32, u32)) -> u32 {
        let (col, row) = self.col_row(index);
        let (dx, dy) = (col.abs_diff(goal.0), row.abs_diff(goal.1));
        STRAIGHT * dx.max(dy) + (DIAGONAL - STRAIGHT) * dx.min(dy)
    }

    /// A* from `start` to `goal` for a footprint of `k`, expanding at most
    /// `bound` cells: how it stopped and the cell it ended at, the goal or
    /// the expanded cell nearest it, ties by index.
    fn astar(
        &self,
        scratch: &mut Scratch,
        start: usize,
        goal: usize,
        k: u8,
        bound: u32,
    ) -> (Stop, usize) {
        scratch.fit(self.blocked.len());
        let seen = scratch.next_mark();
        let closed = seen + 1;
        let target = self.col_row(goal);
        scratch.open.clear();
        scratch.mark[start] = seen;
        scratch.cost[start] = 0;
        scratch.parent[start] = start as u32;
        scratch.open.push(Open {
            f: self.heuristic(start, target),
            g: 0,
            cell: start as u32,
        });
        let mut best = (self.heuristic(start, target), start);
        let mut expanded = 0;
        let (width, height) = (i64::from(self.width), i64::from(self.height));
        while let Some(top) = scratch.open.pop() {
            let at = top.cell as usize;
            if scratch.mark[at] == closed || top.g > scratch.cost[at] {
                continue;
            }
            scratch.mark[at] = closed;
            if at == goal {
                return (Stop::Reached, goal);
            }
            if expanded == bound {
                return (Stop::Bounded, best.1);
            }
            expanded += 1;
            best = best.min((self.heuristic(at, target), at));
            let (col, row) = self.col_row(at);
            for (dx, dy) in STEPS {
                let (c, r) = (i64::from(col) + dx, i64::from(row) + dy);
                if c < 0 || r < 0 || c >= width || r >= height {
                    continue;
                }
                let next = self.index(c as u32, r as u32);
                if !self.holds(next, k) || scratch.mark[next] == closed {
                    continue;
                }
                let diagonal = dx != 0 && dy != 0;
                if diagonal
                    && !(self.holds(self.index(c as u32, row), k)
                        && self.holds(self.index(col, r as u32), k))
                {
                    continue;
                }
                let g = top.g + if diagonal { DIAGONAL } else { STRAIGHT };
                if scratch.mark[next] >= seen && g >= scratch.cost[next] {
                    continue;
                }
                scratch.mark[next] = seen;
                scratch.cost[next] = g;
                scratch.parent[next] = at as u32;
                scratch.open.push(Open {
                    f: g + self.heuristic(next, target),
                    g,
                    cell: next as u32,
                });
            }
        }
        (Stop::Emptied, best.1)
    }

    /// The path over `scratch.nodes` pulled straight for a box of `half`
    /// extents from `from`, its last waypoint `to` when it ends complete
    /// and the box fits there, with the cells the box crosses.
    fn pull(
        &self,
        scratch: &mut Scratch,
        from: Vec2,
        to: Vec2,
        half: Vec2,
        k: u8,
        end: NavEnd,
    ) -> NavPath {
        let nodes = &scratch.nodes;
        let last_node = nodes.len() - 1;
        let last_centre = self.footprint_centre(nodes[last_node] as usize, k);
        let to_fits = end == NavEnd::Complete
            && self.sweep(to, to, half, None)
            && self.sweep(last_centre, to, half, None);
        let last = last_node + usize::from(to_fits);
        let target = |i: usize| {
            if i > last_node {
                to
            } else {
                self.footprint_centre(nodes[i] as usize, k)
            }
        };
        let points = &mut scratch.points;
        points.clear();
        let mut anchor = from;
        let mut at = 0;
        let mut on_node = false;
        while at < last {
            let mut next = at + 1;
            if !self.sweep(anchor, target(next), half, None) {
                if on_node {
                    // Neighbouring footprints share free cells: take the
                    // next as it stands.
                    points.push(target(next));
                    anchor = target(next);
                    at = next;
                } else {
                    // From off the grid's centres, by the start's first.
                    anchor = target(at);
                    points.push(anchor);
                    on_node = true;
                }
                continue;
            }
            while next < last && self.sweep(anchor, target(next + 1), half, None) {
                next += 1;
            }
            anchor = target(next);
            points.push(anchor);
            at = next;
            on_node = true;
        }
        if points.is_empty() {
            points.push(target(last));
        }
        let crossed = &mut scratch.crossed;
        crossed.clear();
        let mut previous = from;
        for &point in points.iter() {
            self.sweep(previous, point, half, Some(crossed));
            previous = point;
        }
        crossed.sort_unstable();
        crossed.dedup();
        NavPath {
            points: points.clone(),
            cells: crossed.clone(),
            end,
            grid: Some(self.id),
            half,
        }
    }

    /// Whether a box of `half` extents walking from `from` through `points`
    /// covers any of `changed`, sorted.
    pub(crate) fn crosses(&self, from: Vec2, points: &[Vec2], half: Vec2, changed: &[u32]) -> bool {
        let mut at = from;
        points.iter().any(|&point| {
            let met = self.covers(at, point, half, changed);
            at = point;
            met
        })
    }

    /// Whether a box of `half` extents swept from `a` to `b` covers any of
    /// `cells`, sorted.
    fn covers(&self, a: Vec2, b: Vec2, half: Vec2, cells: &[u32]) -> bool {
        let Some((cols, rows)) = self.span(a, b, half) else {
            return false;
        };
        rows.into_iter().any(|row| {
            cols.clone().any(|col| {
                let at = self.index(col, row);
                cells.binary_search(&(at as u32)).is_ok() && self.meets_cell(a, b, half, col, row)
            })
        })
    }

    /// The columns and rows of the cells a box of `half` extents swept
    /// from `a` to `b` may cover; `None` off the grid.
    fn span(
        &self,
        a: Vec2,
        b: Vec2,
        half: Vec2,
    ) -> Option<(std::ops::RangeInclusive<u32>, std::ops::RangeInclusive<u32>)> {
        let low = (a.min(b) - half - self.origin) / self.cell;
        let high = (a.max(b) + half - self.origin) / self.cell;
        let last_col = self.width as f32 - 1.0;
        let last_row = self.height as f32 - 1.0;
        if high.x < 0.0 || high.y < 0.0 || low.x > last_col + 1.0 || low.y > last_row + 1.0 {
            return None;
        }
        let cols =
            low.x.floor().clamp(0.0, last_col) as u32..=high.x.floor().clamp(0.0, last_col) as u32;
        let rows =
            low.y.floor().clamp(0.0, last_row) as u32..=high.y.floor().clamp(0.0, last_row) as u32;
        Some((cols, rows))
    }

    /// Whether a box of `half` extents swept from `a` to `b` covers cell
    /// `(col, row)`, touching its face not counting.
    fn meets_cell(&self, a: Vec2, b: Vec2, half: Vec2, col: u32, row: u32) -> bool {
        let min = self.origin + Vec2::new(col as f32, row as f32) * self.cell - half;
        let max = min + self.cell + half * 2.0;
        segment_meets(a, b, min + TOUCH, max - TOUCH)
    }

    /// Whether a box of `half` extents swept from `a` to `b` covers no
    /// blocked cell, a box touching a cell's face not covering it; each cell
    /// it covers pushed onto `crossed` when given.
    pub(crate) fn sweep(
        &self,
        a: Vec2,
        b: Vec2,
        half: Vec2,
        mut crossed: Option<&mut Vec<u32>>,
    ) -> bool {
        let Some((cols, rows)) = self.span(a, b, half) else {
            return true;
        };
        let mut clear = true;
        for row in rows {
            for col in cols.clone() {
                if !self.meets_cell(a, b, half, col, row) {
                    continue;
                }
                let at = self.index(col, row);
                if self.blocked[at] != 0 {
                    clear = false;
                    if crossed.is_none() {
                        return false;
                    }
                }
                if let Some(crossed) = crossed.as_deref_mut() {
                    crossed.push(at as u32);
                }
            }
        }
        clear
    }
}

/// Whether the segment from `a` to `b` passes through the open box `[min,
/// max]`, touching its edge not counting.
fn segment_meets(a: Vec2, b: Vec2, min: Vec2, max: Vec2) -> bool {
    if min.x >= max.x || min.y >= max.y {
        return false;
    }
    let delta = b - a;
    let (mut enter, mut leave) = (0.0_f32, 1.0_f32);
    for (start, step, low, high) in [(a.x, delta.x, min.x, max.x), (a.y, delta.y, min.y, max.y)] {
        if step == 0.0 {
            if start <= low || start >= high {
                return false;
            }
            continue;
        }
        let (mut t0, mut t1) = ((low - start) / step, (high - start) / step);
        if t0 > t1 {
            std::mem::swap(&mut t0, &mut t1);
        }
        enter = enter.max(t0);
        leave = leave.min(t1);
        if enter >= leave {
            return false;
        }
    }
    true
}

#[cfg(test)]
#[path = "../tests/nav_search.rs"]
pub(crate) mod tests;
