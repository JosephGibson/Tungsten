//! Navigation grids (redo 8.2's first plan, §2.3): one map placement's
//! cells as a mover's casts meet them, with each cell's clearance, built
//! the first time a search needs the placement under a point and kept up to
//! date by the map's journal.
//!
//! A cell is blocked by the mover's own cast rule, so the grid and the
//! casts that move it agree: with its filter seeing tiles, a collision
//! layer whose physics layers meet the filter's mask and not its skipped
//! layers blocks the cell with a tile, a one-way tile only when the filter
//! sees one-way tiles. A cast meets a one-way cell only moving down onto
//! its top; the grid, with no direction per step, takes such a cell as a
//! wall.

use std::collections::VecDeque;
use std::fmt;

use glam::Vec2;
use tungsten_core::physics::SpatialFilter;
use tungsten_core::{
    Entity, LayerKind, MapCursor, TileChanges, TilemapData, TilemapInstance, TilemapRegistry, World,
};

use super::search::Scratch;
use crate::foundation::saved::order_of;

/// The most cells a placed map may have for a grid: a larger map builds
/// none.
pub(crate) const MAX_CELLS: u64 = 1_048_576;

/// The largest footprint, in cells: a wider body navigates as this wide and
/// its mover slides the rest.
pub(crate) const MAX_FOOTPRINT: u8 = 8;

/// A cell's bit for the tiles that block it.
pub(crate) const TILE_BLOCKED: u8 = 1;

/// A cell's bit for a shut door that blocks it.
pub(crate) const DOOR_BLOCKED: u8 = 2;

/// How far, in px, a door's box may touch a cell without covering it.
const DOOR_TOUCH: f32 = 1e-3;

/// A shut door as the grids read it: its box in world px and the physics
/// layers its body was spawned in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct DoorBox {
    /// Its box's top-left.
    pub(crate) min: Vec2,
    /// Its box's bottom-right.
    pub(crate) max: Vec2,
    /// The layers its body was spawned in.
    pub(crate) layers: u32,
}

/// The changed cells a grid keeps for the navigators' pass: past them it
/// counts as replaced.
const CHANGED_BOUND: usize = 4_096;

/// How much path work the kit's navigation does (redo 8.2): a search
/// expands at most [`nodes`](Self::nodes) cells, and the navigators' pass
/// serves at most [`searches`](Self::searches) a step and builds at most
/// [`fields`](Self::fields) flow fields, the rest waiting their turn. A resource a game inserts to change it; without one the
/// defaults hold.
///
/// ```
/// use tungsten_kit::NavBudget;
///
/// assert_eq!((NavBudget::new().nodes(), NavBudget::new().searches()), (4_096, 8));
/// assert_eq!(NavBudget::new().fields(), 2);
/// assert_eq!(NavBudget::new().with_nodes(512).nodes(), 512);
/// assert_eq!(NavBudget::new().with_searches(2).searches(), 2);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavBudget {
    nodes: u32,
    searches: u32,
    fields: u32,
}

impl Default for NavBudget {
    fn default() -> Self {
        Self {
            nodes: 4_096,
            searches: 8,
            fields: 2,
        }
    }
}

impl NavBudget {
    /// The defaults: 4,096 cells a search, 8 searches a step.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The budget, a search expanding at most `nodes` cells; past them the
    /// path goes to the expanded cell nearest its goal and ends
    /// [`NavEnd::Bounded`](crate::NavEnd::Bounded).
    ///
    /// # Panics
    ///
    /// When `nodes` is 0.
    #[must_use]
    #[track_caller]
    pub fn with_nodes(mut self, nodes: u32) -> Self {
        assert!(nodes > 0, "NavBudget::with_nodes: nodes must be above 0");
        self.nodes = nodes;
        self
    }

    /// The cells a search expands at most.
    #[must_use]
    pub fn nodes(&self) -> u32 {
        self.nodes
    }

    /// The budget, the navigators' pass serving at most `searches` a step.
    ///
    /// # Panics
    ///
    /// When `searches` is 0.
    #[must_use]
    #[track_caller]
    pub fn with_searches(mut self, searches: u32) -> Self {
        assert!(
            searches > 0,
            "NavBudget::with_searches: searches must be above 0"
        );
        self.searches = searches;
        self
    }

    /// The searches the navigators' pass serves a step at most.
    #[must_use]
    pub fn searches(&self) -> u32 {
        self.searches
    }

    /// The budget, the navigators' pass building at most `fields` flow
    /// fields a step.
    ///
    /// # Panics
    ///
    /// When `fields` is 0.
    #[must_use]
    #[track_caller]
    pub fn with_fields(mut self, fields: u32) -> Self {
        assert!(fields > 0, "NavBudget::with_fields: fields must be above 0");
        self.fields = fields;
        self
    }

    /// The flow fields the navigators' pass builds a step at most.
    #[must_use]
    pub fn fields(&self) -> u32 {
        self.fields
    }
}

/// What a mover's filter sees of the terrain: the half of a grid's key that
/// is not its placement, read from core's `SpatialFilter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Independent switches, as the filter's own are.
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct Sight {
    /// The layers it sees.
    pub(crate) mask: u32,
    /// The layers it skips.
    pub(crate) without: u32,
    /// It sees the tiles of collision layers.
    pub(crate) tiles: bool,
    /// Its casts meet one-way tiles.
    pub(crate) one_way: bool,
    /// It sees bodies.
    pub(crate) bodies: bool,
}

impl Sight {
    /// What `filter` sees.
    pub(crate) fn of(filter: &SpatialFilter) -> Self {
        Self {
            mask: filter.mask(),
            without: filter.without(),
            tiles: filter.sees_tiles(),
            one_way: filter.sees_one_way(),
            bodies: filter.sees_bodies(),
        }
    }

    /// It sees what lies in `layers`: a layer its mask holds and none it
    /// skips, the filter's own rule.
    pub(crate) fn meets(self, layers: u32) -> bool {
        layers & self.mask != 0 && layers & self.without == 0
    }
}

/// The kit's navigation grids (redo 8.2): one per map placement and mover
/// filter, built the first time a search needs the placement under a
/// point, brought up to date by its map's journal before a search, and
/// dropped once its placement despawns or moves (a moved placement is a new
/// one). The placement under a point is the first `TilemapInstance`, in the
/// World's order, whose map holds it. A resource, not saved: a load builds
/// the grids again. [`find_path`](crate::find_path) inserts it when it is
/// missing.
#[derive(Default)]
pub struct NavGrids {
    /// The grids, in the order they were built.
    pub(crate) grids: Vec<Grid>,
    /// The placements, by the World's order: its key, then the entity.
    placements: Vec<((bool, u64), Entity)>,
    /// The maps warned of as too large to grid, each once.
    warned: Vec<String>,
    /// A journal read's cells, reused.
    collect: Vec<u32>,
    /// The next grid's ID.
    next_id: u64,
    /// The navigators waiting for a search, first in first out.
    pub(crate) queue: VecDeque<Entity>,
    /// The searches the navigators' pass has run.
    pub(crate) searches: u64,
    /// The changed cells a journal read found, before they are merged.
    flipped: Vec<u32>,
    /// The shut doors, in the World's order, as the doors' pass last read
    /// them.
    pub(crate) doors: Vec<DoorBox>,
    /// A door pass's cells, reused.
    door_scratch: Vec<u32>,
    /// The flow fields and the requests for them.
    pub(crate) flows: super::flow::Flows,
}

impl fmt::Debug for NavGrids {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NavGrids")
            .field("grids", &self.grids.len())
            .field("queued", &self.queue.len())
            .field("searches", &self.searches)
            .finish_non_exhaustive()
    }
}

impl NavGrids {
    /// The grids it holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.grids.len()
    }

    /// Whether it holds none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.grids.is_empty()
    }

    /// The navigators waiting for a search.
    #[must_use]
    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    /// The searches the navigators' pass has run since the resource was
    /// made, cumulative.
    #[must_use]
    pub fn searches(&self) -> u64 {
        self.searches
    }

    /// Every grid brought up to date by its map's journal, each one's
    /// changed cells and whether it was replaced kept for the pass.
    pub(crate) fn update_all(&mut self, world: &World) {
        let Some(registry) = world.get_resource::<TilemapRegistry>() else {
            return;
        };
        let NavGrids {
            grids,
            collect,
            flipped,
            doors,
            ..
        } = self;
        for grid in grids.iter_mut() {
            if let Some(data) = registry.get(&grid.map) {
                grid.update(registry, data, doors, collect, flipped);
            }
        }
    }

    /// The shut doors set to `shut`: when they differ from the last pass's,
    /// every grid's door cells are set again, each cell whose passability
    /// flipped marked changed.
    pub(crate) fn set_doors(&mut self, shut: &[DoorBox]) {
        if self.doors == shut {
            return;
        }
        self.doors.clear();
        self.doors.extend_from_slice(shut);
        let NavGrids {
            grids,
            doors,
            door_scratch,
            flipped,
            collect,
            ..
        } = self;
        for grid in grids.iter_mut() {
            grid.reapply_doors(doors, door_scratch, collect);
            grid.mark_changed(collect, flipped);
        }
    }

    /// The pass's changes taken: every grid's changed cells and its
    /// replacement cleared.
    pub(crate) fn end_pass(&mut self) {
        for grid in &mut self.grids {
            grid.changed.clear();
            grid.replaced = false;
        }
    }

    /// The grid whose ID is `id`, while it stands.
    pub(crate) fn grid(&self, id: u64) -> Option<&Grid> {
        self.grids.iter().find(|grid| grid.id == id)
    }

    /// The first grid built for `sight` that holds `point`, as last built
    /// (redo 8.2's cover points): a read for `&World`, building nothing.
    pub(crate) fn built_at(&self, point: Vec2, sight: Sight) -> Option<&Grid> {
        self.grids
            .iter()
            .find(|grid| grid.sight == sight && grid.cell_under(point).is_some())
    }

    /// Reads the World's placements in its order and drops each grid whose
    /// placement despawned or moved, or whose map is gone.
    pub(crate) fn refresh(&mut self, world: &World) {
        let order = order_of(world);
        self.placements.clear();
        self.placements.extend(
            world
                .query::<(Entity, &TilemapInstance)>()
                .map(|(entity, _)| (order.key(entity), entity)),
        );
        self.placements.sort_unstable_by_key(|&(key, _)| key);
        let registry = world.get_resource::<TilemapRegistry>();
        self.grids.retain(|grid| {
            let placed = world
                .get::<TilemapInstance>(grid.placement)
                .is_some_and(|instance| {
                    instance.id == grid.map && origin_bits(instance.origin) == grid.origin_bits
                });
            placed && registry.is_some_and(|registry| registry.get(&grid.map).is_some())
        });
    }

    /// The first placement, in the World's order as [`refresh`](Self::refresh)
    /// last read it, whose map holds `point`, with its map.
    fn placement_at<'w>(
        &self,
        world: &'w World,
        registry: &'w TilemapRegistry,
        point: Vec2,
    ) -> Option<(Entity, &'w TilemapInstance, &'w TilemapData)> {
        self.placements.iter().find_map(|&(_, entity)| {
            let instance = world.get::<TilemapInstance>(entity)?;
            let data = registry.get(&instance.id)?;
            data.cell_at(instance.origin, point)
                .map(|_| (entity, instance, data))
        })
    }

    /// The index of the grid of the placement under `point` for `sight`,
    /// built or brought up to date; `None` where no placement's map holds
    /// the point or its map has more cells than a grid holds (warned once).
    pub(crate) fn grid_at(&mut self, world: &World, point: Vec2, sight: Sight) -> Option<usize> {
        let registry = world.get_resource::<TilemapRegistry>()?;
        let (entity, instance, data) = self.placement_at(world, registry, point)?;
        let bits = origin_bits(instance.origin);
        let found = self.grids.iter().position(|grid| {
            grid.placement == entity
                && grid.origin_bits == bits
                && grid.sight == sight
                && grid.map == instance.id
        });
        if let Some(index) = found {
            let NavGrids {
                grids,
                collect,
                flipped,
                doors,
                ..
            } = self;
            grids[index].update(registry, data, doors, collect, flipped);
            return Some(index);
        }
        if u64::from(data.width) * u64::from(data.height) > MAX_CELLS {
            if !self.warned.contains(&instance.id) {
                log::warn!(
                    "NavGrids: map {:?} has {} × {} cells, past the {MAX_CELLS} a grid holds; \
                     no grid, so its navigators head straight for their goals",
                    instance.id,
                    data.width,
                    data.height
                );
                self.warned.push(instance.id.clone());
            }
            return None;
        }
        let cursor = registry.cursor(&instance.id);
        let id = self.next_id;
        self.next_id += 1;
        self.grids.push(Grid::build(
            id,
            entity,
            instance,
            data,
            cursor,
            sight,
            &self.doors,
        ));
        Some(self.grids.len() - 1)
    }
}

/// A placement origin's bits, a grid's key.
fn origin_bits(origin: Vec2) -> [u32; 2] {
    [origin.x.to_bits(), origin.y.to_bits()]
}

/// The footprint, in cells, of a body of `size` on cells of `cell`: the
/// cells its widest side spans, 1 to [`MAX_FOOTPRINT`].
pub(crate) fn footprint(size: Vec2, cell: Vec2) -> u8 {
    let cells = (size.x / cell.x).ceil().max((size.y / cell.y).ceil());
    if cells.is_nan() || cells <= 1.0 {
        1
    } else {
        cells.min(f32::from(MAX_FOOTPRINT)) as u8
    }
}

/// One placement's grid for one sight.
pub(crate) struct Grid {
    /// Its ID, unique among the resource's grids.
    pub(crate) id: u64,
    /// The placement's entity.
    pub(crate) placement: Entity,
    /// Its map's ID.
    pub(crate) map: String,
    /// Its origin's bits.
    origin_bits: [u32; 2],
    /// What its mover sees.
    pub(crate) sight: Sight,
    /// Its top-left in world px.
    pub(crate) origin: Vec2,
    /// A cell's size in px.
    pub(crate) cell: Vec2,
    /// Its columns.
    pub(crate) width: u32,
    /// Its rows.
    pub(crate) height: u32,
    /// Where the map's journal stood at its last read.
    cursor: Option<MapCursor>,
    /// Per cell, row-major: what blocks it ([`TILE_BLOCKED`]), 0 for free.
    pub(crate) blocked: Vec<u8>,
    /// Per cell: the side of the largest free square whose top-left it is,
    /// at most [`MAX_FOOTPRINT`], 0 when blocked.
    pub(crate) clearance: Vec<u8>,
    /// The cells whose passability changed since the navigators' pass took
    /// its changes, sorted.
    pub(crate) changed: Vec<u32>,
    /// It was rebuilt whole since the navigators' pass took its changes.
    pub(crate) replaced: bool,
    /// The cells a shut door blocks, sorted.
    door_cells: Vec<u32>,
    /// Its searches' scratch, sized at the first search.
    pub(crate) scratch: Scratch,
}

impl Grid {
    /// The grid of `instance`, `entity`'s placement of `data`, for `sight`.
    fn build(
        id: u64,
        entity: Entity,
        instance: &TilemapInstance,
        data: &TilemapData,
        cursor: Option<MapCursor>,
        sight: Sight,
        doors: &[DoorBox],
    ) -> Self {
        let mut grid = Self {
            id,
            placement: entity,
            map: instance.id.clone(),
            origin_bits: origin_bits(instance.origin),
            sight,
            origin: instance.origin,
            cell: Vec2::new(data.tile_width as f32, data.tile_height as f32),
            width: 0,
            height: 0,
            cursor,
            blocked: Vec::new(),
            clearance: Vec::new(),
            changed: Vec::new(),
            replaced: false,
            door_cells: Vec::new(),
            scratch: Scratch::default(),
        };
        grid.rebuild(data, doors);
        grid
    }

    /// Every cell classified again from `data`, the map as it stands, and
    /// `doors`, the shut ones.
    fn rebuild(&mut self, data: &TilemapData, doors: &[DoorBox]) {
        self.width = data.width;
        self.height = data.height;
        self.cell = Vec2::new(data.tile_width as f32, data.tile_height as f32);
        let cells = (data.width as usize) * (data.height as usize);
        self.blocked.clear();
        self.blocked.resize(cells, 0);
        self.clearance.clear();
        self.clearance.resize(cells, 0);
        for row in 0..self.height {
            for col in 0..self.width {
                if tiles_block(data, self.sight, col, row) {
                    let at = self.index(col, row);
                    self.blocked[at] = TILE_BLOCKED;
                }
            }
        }
        self.door_cells.clear();
        for door in doors {
            self.cover(door, |grid, at| grid.blocked[at] |= DOOR_BLOCKED);
        }
        for at in 0..self.blocked.len() {
            if self.blocked[at] & DOOR_BLOCKED != 0 {
                self.door_cells.push(at as u32);
            }
        }
        for row in (0..self.height).rev() {
            for col in (0..self.width).rev() {
                let at = self.index(col, row);
                self.clearance[at] = self.clearance_from(col, row);
            }
        }
    }

    /// The map's journal read since the grid's last read: written collision
    /// cells classified again and the clearance about each that flipped
    /// recomputed; a replaced map rebuilt whole.
    fn update(
        &mut self,
        registry: &TilemapRegistry,
        data: &TilemapData,
        doors: &[DoorBox],
        collect: &mut Vec<u32>,
        merged: &mut Vec<u32>,
    ) {
        let Some(cursor) = self.cursor else {
            self.rebuild(data, doors);
            self.replace();
            self.cursor = registry.cursor(&self.map);
            return;
        };
        match registry.changes_since(&self.map, &cursor) {
            None | Some(TileChanges::Unchanged) => return,
            Some(TileChanges::Replaced) => {
                self.rebuild(data, doors);
                self.replace();
            }
            Some(TileChanges::Cells(cells)) => {
                collect.clear();
                for change in cells {
                    let collision = data
                        .layers
                        .get(change.layer)
                        .is_some_and(|layer| layer.kind == LayerKind::Collision);
                    if collision && change.col < self.width && change.row < self.height {
                        collect.push(self.index(change.col, change.row) as u32);
                    }
                }
                collect.sort_unstable();
                collect.dedup();
                // Classified again; the cells whose passability flipped kept.
                let mut flipped = 0;
                for read in 0..collect.len() {
                    let at = collect[read] as usize;
                    let (col, row) = self.col_row(at);
                    let was = self.blocked[at];
                    let now = if tiles_block(data, self.sight, col, row) {
                        was | TILE_BLOCKED
                    } else {
                        was & !TILE_BLOCKED
                    };
                    self.blocked[at] = now;
                    if (was == 0) != (now == 0) {
                        collect[flipped] = at as u32;
                        flipped += 1;
                    }
                }
                collect.truncate(flipped);
                for &at in collect.iter() {
                    let (col, row) = self.col_row(at as usize);
                    self.recompute_about(col, row);
                }
                self.mark_changed(collect, merged);
            }
        }
        self.cursor = registry.cursor(&self.map);
    }

    /// Calls `mark` with each cell `door`'s box covers, a touch at a face
    /// not covering, when its sight sees bodies in the door's layers.
    fn cover(&mut self, door: &DoorBox, mut mark: impl FnMut(&mut Self, usize)) {
        if !(self.sight.bodies && self.sight.meets(door.layers)) {
            return;
        }
        let low = (door.min - self.origin) / self.cell;
        let high = (door.max - self.origin) / self.cell;
        let touch = Vec2::splat(DOOR_TOUCH) / self.cell;
        let (c0, r0) = ((low.x + touch.x).floor(), (low.y + touch.y).floor());
        let (c1, r1) = (
            (high.x - touch.x).ceil() - 1.0,
            (high.y - touch.y).ceil() - 1.0,
        );
        let (last_col, last_row) = (self.width as f32 - 1.0, self.height as f32 - 1.0);
        if c1 < 0.0 || r1 < 0.0 || c0 > last_col || r0 > last_row || c0 > c1 || r0 > r1 {
            return;
        }
        for row in r0.max(0.0) as u32..=r1.min(last_row) as u32 {
            for col in c0.max(0.0) as u32..=c1.min(last_col) as u32 {
                let at = self.index(col, row);
                mark(self, at);
            }
        }
    }

    /// Its door cells set again from `doors`, the shut ones; the cells whose
    /// passability flipped left in `flipped`, sorted, their clearance
    /// recomputed.
    fn reapply_doors(&mut self, doors: &[DoorBox], touched: &mut Vec<u32>, flipped: &mut Vec<u32>) {
        // Every cell a door covered or covers, with whether it was blocked.
        touched.clear();
        touched.extend_from_slice(&self.door_cells);
        for door in doors {
            self.cover(door, |_, at| touched.push(at as u32));
        }
        touched.sort_unstable();
        touched.dedup();
        flipped.clear();
        for &at in touched.iter() {
            let was = self.blocked[at as usize] != 0;
            self.blocked[at as usize] &= !DOOR_BLOCKED;
            flipped.push(u32::from(was));
        }
        for door in doors {
            self.cover(door, |grid, at| grid.blocked[at] |= DOOR_BLOCKED);
        }
        self.door_cells.clear();
        let mut kept = 0;
        for i in 0..touched.len() {
            let at = touched[i] as usize;
            if self.blocked[at] & DOOR_BLOCKED != 0 {
                self.door_cells.push(at as u32);
            }
            if (flipped[i] == 1) != (self.blocked[at] != 0) {
                flipped[kept] = at as u32;
                kept += 1;
            }
        }
        flipped.truncate(kept);
        for &at in flipped.iter() {
            let (col, row) = self.col_row(at as usize);
            self.recompute_about(col, row);
        }
    }

    /// Marked rebuilt whole: every path on it searches again.
    fn replace(&mut self) {
        self.replaced = true;
        self.changed.clear();
    }

    /// `cells`, sorted, joined to the changed cells the pass will take;
    /// past [`CHANGED_BOUND`] the grid counts as replaced.
    pub(crate) fn mark_changed(&mut self, cells: &[u32], merged: &mut Vec<u32>) {
        if self.replaced || cells.is_empty() {
            return;
        }
        merged.clear();
        merged.extend_from_slice(&self.changed);
        merged.extend_from_slice(cells);
        merged.sort_unstable();
        merged.dedup();
        if merged.len() > CHANGED_BOUND {
            self.replace();
            return;
        }
        std::mem::swap(&mut self.changed, merged);
    }

    /// The clearance of the cells whose free square can reach `(col, row)`,
    /// the 8 × 8 up and left of it, from the bottom-right.
    fn recompute_about(&mut self, col: u32, row: u32) {
        let reach = u32::from(MAX_FOOTPRINT) - 1;
        for r in (row.saturating_sub(reach)..=row).rev() {
            for c in (col.saturating_sub(reach)..=col).rev() {
                let at = self.index(c, r);
                self.clearance[at] = self.clearance_from(c, r);
            }
        }
    }

    /// `(col, row)`'s clearance from its own blocked bits and its right,
    /// lower and lower-right neighbours' clearance; outside the map is 0.
    fn clearance_from(&self, col: u32, row: u32) -> u8 {
        if self.blocked[self.index(col, row)] != 0 {
            return 0;
        }
        let right = col + 1 < self.width;
        let below = row + 1 < self.height;
        let at = |c: u32, r: u32, inside: bool| {
            if inside {
                self.clearance[self.index(c, r)]
            } else {
                0
            }
        };
        let least = at(col + 1, row, right).min(at(col, row + 1, below)).min(at(
            col + 1,
            row + 1,
            right && below,
        ));
        (least + 1).min(MAX_FOOTPRINT)
    }

    /// The row-major index of `(col, row)`.
    pub(crate) fn index(&self, col: u32, row: u32) -> usize {
        (row as usize) * (self.width as usize) + col as usize
    }

    /// The column and row of the cell at `index`.
    pub(crate) fn col_row(&self, index: usize) -> (u32, u32) {
        let width = self.width as usize;
        ((index % width) as u32, (index / width) as u32)
    }

    /// The cell under `point`, `None` off the grid.
    pub(crate) fn cell_under(&self, point: Vec2) -> Option<(u32, u32)> {
        let local = (point - self.origin) / self.cell;
        let (col, row) = (local.x.floor(), local.y.floor());
        let inside =
            col >= 0.0 && row >= 0.0 && col < self.width as f32 && row < self.height as f32;
        inside.then_some((col as u32, row as u32))
    }

    /// Whether the `k` × `k` footprint whose top-left is the cell at `index`
    /// is free and on the grid.
    pub(crate) fn holds(&self, index: usize, k: u8) -> bool {
        self.clearance[index] >= k
    }
}

/// Whether `sight` meets a tile of a collision layer at `(col, row)` of
/// `data`.
fn tiles_block(data: &TilemapData, sight: Sight, col: u32, row: u32) -> bool {
    if !sight.tiles {
        return false;
    }
    let at = (row as usize) * (data.width as usize) + col as usize;
    data.layers.iter().enumerate().any(|(layer, tiles)| {
        tiles.kind == LayerKind::Collision
            && sight.meets(data.layer_physics(layer).layers)
            && tiles
                .tiles
                .get(at)
                .is_some_and(|&tile| tile >= 0 && (sight.one_way || !data.tile_props(tile).one_way))
    })
}

#[cfg(test)]
#[path = "../tests/nav_grid.rs"]
mod tests;
