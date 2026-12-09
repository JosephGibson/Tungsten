//! Flow fields (redo 8.2's first plan, §2.8, PS-18): a cost to a goal cell
//! for every cell of a grid that holds a footprint, which flowing
//! navigators sample instead of searching a path each, so a crowd shares
//! one field a goal. A field is built from the goal by Dijkstra over a
//! bucket queue, costs 10 and 14 with no corner cut, up to a cost of
//! 65,535; a cell past it, or out of reach, is unreached.

use super::grid::{Grid, MAX_FOOTPRINT, NavGrids};

/// A straight step's cost.
const STRAIGHT: u16 = 10;
/// A diagonal step's cost.
const DIAGONAL: u16 = 14;
/// An unreached cell's cost.
pub(crate) const UNREACHED: u16 = u16::MAX;
/// The fields the cache keeps at most.
pub(crate) const MAX_FIELDS: usize = 8;
/// The buckets of the circular queue: one more than the dearest step.
const BUCKETS: usize = DIAGONAL as usize + 1;
/// The neighbours' offsets in a fixed order, straight first, which the
/// sampling's ties follow.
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

/// What a field is for: its grid, its goal cell (a footprint's top-left)
/// and the footprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FieldKey {
    pub(crate) grid: u64,
    pub(crate) goal: u32,
    pub(crate) k: u8,
}

/// A flow field: each cell's cost to its goal, [`UNREACHED`] where the
/// footprint cannot stand or no way leads.
#[derive(Debug)]
pub(crate) struct Field {
    pub(crate) key: FieldKey,
    cost: Vec<u16>,
    /// False once a change in or beside its reached cells left it stale:
    /// no one samples it until it is built again.
    pub(crate) valid: bool,
    /// The pass it was last sampled in, for the cache's least recently
    /// sampled.
    pub(crate) sampled: u64,
}

impl Field {
    /// The field for `key` on `grid`, built.
    fn build(key: FieldKey, grid: &Grid, buckets: &mut [Vec<u32>; BUCKETS]) -> Self {
        let mut field = Self {
            key,
            cost: Vec::new(),
            valid: false,
            sampled: 0,
        };
        field.rebuild(grid, buckets);
        field
    }

    /// Built again on `grid`: Dijkstra from the goal over a circular
    /// bucket queue, each bucket's cells in the order they were reached.
    fn rebuild(&mut self, grid: &Grid, buckets: &mut [Vec<u32>; BUCKETS]) {
        let cells = grid.blocked.len();
        self.cost.clear();
        self.cost.resize(cells, UNREACHED);
        self.valid = true;
        for bucket in buckets.iter_mut() {
            bucket.clear();
        }
        let k = self.key.k;
        let goal = self.key.goal as usize;
        if goal >= cells || !grid.holds(goal, k) {
            return;
        }
        self.cost[goal] = 0;
        buckets[0].push(goal as u32);
        let (width, height) = (i64::from(grid.width), i64::from(grid.height));
        let mut at_cost: u32 = 0;
        let mut pending = 1usize;
        while pending > 0 {
            let slot = (at_cost as usize) % BUCKETS;
            let mut i = 0;
            while i < buckets[slot].len() {
                let cell = buckets[slot][i] as usize;
                i += 1;
                pending -= 1;
                // A cell reached again more cheaply was pushed again; this
                // entry is stale.
                if u32::from(self.cost[cell]) != at_cost {
                    continue;
                }
                let (col, row) = grid.col_row(cell);
                for (dx, dy) in STEPS {
                    let (c, r) = (i64::from(col) + dx, i64::from(row) + dy);
                    if c < 0 || r < 0 || c >= width || r >= height {
                        continue;
                    }
                    let next = grid.index(c as u32, r as u32);
                    if !grid.holds(next, k) {
                        continue;
                    }
                    let diagonal = dx != 0 && dy != 0;
                    if diagonal
                        && !(grid.holds(grid.index(c as u32, row), k)
                            && grid.holds(grid.index(col, r as u32), k))
                    {
                        continue;
                    }
                    let step = u32::from(if diagonal { DIAGONAL } else { STRAIGHT });
                    let cost = at_cost + step;
                    if cost >= u32::from(UNREACHED) || cost >= u32::from(self.cost[next]) {
                        continue;
                    }
                    self.cost[next] = cost as u16;
                    buckets[cost as usize % BUCKETS].push(next as u32);
                    pending += 1;
                }
            }
            buckets[slot].clear();
            at_cost += 1;
        }
    }

    /// The cost at cell `index`, [`UNREACHED`] off it.
    pub(crate) fn cost(&self, index: usize) -> u16 {
        self.cost.get(index).copied().unwrap_or(UNREACHED)
    }

    /// The neighbour of `index` a mover on it takes: the one of least cost
    /// below its own, ties in a fixed order, corners never cut; `None` on
    /// the goal or an unreached cell.
    pub(crate) fn next(&self, grid: &Grid, index: usize) -> Option<usize> {
        let own = self.cost(index);
        if own == UNREACHED || own == 0 {
            return None;
        }
        let k = self.key.k;
        let (col, row) = grid.col_row(index);
        let (width, height) = (i64::from(grid.width), i64::from(grid.height));
        let mut best: Option<(u16, usize)> = None;
        for (dx, dy) in STEPS {
            let (c, r) = (i64::from(col) + dx, i64::from(row) + dy);
            if c < 0 || r < 0 || c >= width || r >= height {
                continue;
            }
            let next = grid.index(c as u32, r as u32);
            if dx != 0
                && dy != 0
                && !(grid.holds(grid.index(c as u32, row), k)
                    && grid.holds(grid.index(col, r as u32), k))
            {
                continue;
            }
            let cost = self.cost(next);
            if cost < own && best.is_none_or(|(least, _)| cost < least) {
                best = Some((cost, next));
            }
        }
        best.map(|(_, next)| next)
    }

    /// Whether a change of passability at `changed`, sorted, touches it: a
    /// footprint that holds or held a changed cell lies among its reached
    /// cells or beside one.
    fn touched_by(&self, grid: &Grid, changed: &[u32]) -> bool {
        let k = u32::from(self.key.k);
        let reached_about = |col: u32, row: u32| {
            let (c0, r0) = (col.saturating_sub(1), row.saturating_sub(1));
            let (c1, r1) = (
                (col + 1).min(grid.width - 1),
                (row + 1).min(grid.height - 1),
            );
            (r0..=r1).any(|r| (c0..=c1).any(|c| self.cost(grid.index(c, r)) != UNREACHED))
        };
        changed.iter().any(|&cell| {
            let (col, row) = grid.col_row(cell as usize);
            (row.saturating_sub(k - 1)..=row)
                .any(|r| (col.saturating_sub(k - 1)..=col).any(|c| reached_about(c, r)))
        })
    }
}

/// The cache's state a pass shares: the fields, the requests waiting and
/// the scratch a build uses.
#[derive(Debug, Default)]
pub(crate) struct Flows {
    pub(crate) fields: Vec<Field>,
    /// The fields asked for, first in, first out, each once.
    pub(crate) queue: std::collections::VecDeque<FieldKey>,
    /// The passes since the cache was made.
    pub(crate) clock: u64,
    /// Fields built since the cache was made.
    pub(crate) built: u64,
    /// Whether more goals than the cache keeps were warned of.
    warned: bool,
    buckets: [Vec<u32>; BUCKETS],
}

impl Flows {
    /// The field for `key`, valid or not, its sampling stamped.
    pub(crate) fn sample(&mut self, key: FieldKey) -> Option<&Field> {
        let clock = self.clock;
        let field = self.fields.iter_mut().find(|field| field.key == key)?;
        field.sampled = clock;
        Some(field)
    }

    /// Whether the field for `key` stands, valid.
    pub(crate) fn ready(&self, key: FieldKey) -> bool {
        self.fields
            .iter()
            .any(|field| field.key == key && field.valid)
    }

    /// Asks for the field for `key`, once.
    pub(crate) fn ask(&mut self, key: FieldKey) {
        if !self.queue.contains(&key) {
            self.queue.push_back(key);
        }
    }
}

impl NavGrids {
    /// The flow fields the cache keeps.
    #[must_use]
    pub fn fields(&self) -> usize {
        self.flows.fields.len()
    }

    /// Every field the pass's changes touch made invalid, built again once
    /// a navigator sampling it asks; a field whose grid went dropped.
    pub(crate) fn invalidate_fields(&mut self) {
        let NavGrids { grids, flows, .. } = self;
        flows
            .fields
            .retain(|field| grids.iter().any(|grid| grid.id == field.key.grid));
        for field in &mut flows.fields {
            if !field.valid {
                continue;
            }
            let Some(grid) = grids.iter().find(|grid| grid.id == field.key.grid) else {
                continue;
            };
            if grid.replaced || field.touched_by(grid, &grid.changed) {
                field.valid = false;
            }
        }
    }

    /// Builds the fields asked for, first in first out, at most `budget`:
    /// an invalid one again in place, a new one admitted, the least
    /// recently sampled dropped at the cache's bound.
    pub(crate) fn build_fields(&mut self, budget: u32) {
        let NavGrids { grids, flows, .. } = self;
        let mut built = 0;
        while built < budget {
            let Some(key) = flows.queue.pop_front() else {
                break;
            };
            let Some(grid) = grids.iter().find(|grid| grid.id == key.grid) else {
                continue;
            };
            if u32::from(key.k) > u32::from(MAX_FOOTPRINT)
                || key.goal as usize >= grid.blocked.len()
            {
                continue;
            }
            if let Some(field) = flows.fields.iter_mut().find(|field| field.key == key) {
                if !field.valid {
                    field.rebuild(grid, &mut flows.buckets);
                    flows.built += 1;
                    built += 1;
                }
                continue;
            }
            if flows.fields.len() >= MAX_FIELDS {
                if !flows.warned {
                    flows.warned = true;
                    log::warn!(
                        "NavGrids: more than {MAX_FIELDS} flow field goals in use; the least \
                         recently sampled is dropped for each new one, and its navigators stand \
                         until it is built again: give many distinct goals paths instead"
                    );
                }
                let oldest = flows
                    .fields
                    .iter()
                    .enumerate()
                    .min_by_key(|(at, field)| (field.sampled, *at))
                    .map(|(at, _)| at)
                    .expect("the cache is full");
                flows.fields.remove(oldest);
            }
            let mut field = Field::build(key, grid, &mut flows.buckets);
            field.sampled = flows.clock;
            flows.fields.push(field);
            flows.built += 1;
            built += 1;
        }
    }
}

#[cfg(test)]
#[path = "../tests/nav_flow.rs"]
mod tests;
