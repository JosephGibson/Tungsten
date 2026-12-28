//! Blight on the ground (SX29, SX30): the district's discord, shown.
//!
//! The picture is data: [`STATUS`], an effect a ground cell carries,
//! writes the blighted tile while it holds and the ground back at its
//! end, and emits a stimulus that taints a body standing on it, by the
//! game second. The truth is the district's, by the world hour, so the
//! game keeps the picture to it and never the other way ([`paint`]): the
//! cells that carry blight are the first so many of the town's open
//! ground cells in a fixed order, a draw of the parish's seed and the
//! cell, with the cells a lamp holds, and the chapel's, last. A silent
//! engine adds the held cells the draw alone would have taken. So the
//! lamps hold their circles while it sings, and its fall lets the blight
//! in and clears none.
//!
//! [`tick`] paints each world hour, at the first step after a skip or a
//! continue, and when the engine falls silent or sings again. While a purge
//! burns the picture is its Censers' to change: what they [`clear`] stays
//! clear, and takes its share of the discord with it, so the next painting
//! finds none to put back. Nothing else folds back: the town never unloads,
//! and the picture holds no state the district lacks.

use std::collections::BTreeSet;

use tungsten::Plugin;
use tungsten::core::assets::room::RoomRegistry;
use tungsten::core::{Schedule, TilemapInstance, TilemapRegistry, Transform, Vec2, World, system};
use tungsten::kit::sim::{SIM_PASS, SimClock};
use tungsten::kit::{
    Phase, Tags, TileCell, TileStatuses, apply_tile_status, end_tile_status, ensure_phases,
    keyed_draw,
};

use crate::features::town::TOWN;
use crate::features::trip::{inside, live_place};
use crate::features::{parish, purge, spiral};

/// The effect a blighted cell carries.
pub const STATUS: &str = "blight";

/// The town's layer whose cells carry it, and the place they lie in.
pub const LAYER: &str = "ground";
pub const PLACE: &str = "parish";

/// The place a singing engine holds beside the lamps' circles.
pub const CHAPEL: &str = "chapel";

/// The tag a lamp carries.
pub const LAMP: &str = "lamp";

/// [`tick`]'s name in the schedule.
pub const PAINT: &str = "blight_paint";

/// The order's key among the parish seed's draws.
const KEY: u64 = 0x626c_6967_6874;

/// When the picture was last painted: the world hour and whether the
/// engine was silent. A run's own, unsaved, so a continue paints at its
/// first step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Painted {
    hour: Option<u64>,
    silent: Option<bool>,
}

/// Adds [`tick`] to the tick phase, after the dawn's reckoning, whose
/// discord it reads.
pub struct BlightPlugin;

impl Plugin for BlightPlugin {
    fn build(&self, schedule: &mut Schedule, _: &mut World) {
        ensure_phases(schedule);
        let paint = Phase::Tick.join(system(PAINT, tick));
        schedule.add(
            Phase::Tick.stage(),
            paint.after(SIM_PASS).after(spiral::RECKON),
        );
    }
}

/// Starts a run's picture, in `parish::begin_run`: unpainted, so its
/// first step paints.
pub fn begin_run(world: &mut World) {
    world.insert_resource(Painted::default());
}

/// The town's placement and its ground: the placement's top-left, the
/// ground layer's index and the map's size in cells and a cell's in
/// pixels. `None` while the town is not live.
fn ground(world: &World) -> Option<(Vec2, usize, [u32; 2], Vec2)> {
    let rooms = world.get_resource::<RoomRegistry>()?;
    let instance = rooms.live(TOWN).filter(|&town| world.is_alive(town))?;
    let origin = world.get::<TilemapInstance>(instance)?.origin;
    let map = world.get_resource::<TilemapRegistry>()?.get(TOWN)?;
    let layer = map.layers.iter().position(|layer| layer.name == LAYER)?;
    let cell = Vec2::new(map.tile_width as f32, map.tile_height as f32);
    Some((origin, layer, [map.width, map.height], cell))
}

/// The town's open ground cells by a draw of the parish's seed and the
/// cell, each with whether a lamp's reach or the chapel holds it, its
/// column and its row. A cell another layer covers (a wall, the gate's
/// mark) is none of them: nobody sees its ground. Empty while the town is
/// not live.
fn open(world: &World) -> Vec<(bool, u32, u32)> {
    let Some((origin, ground, [width, height], cell)) = ground(world) else {
        return Vec::new();
    };
    let (Some(parish), Some(place)) = (parish::data(world), live_place(world, TOWN, PLACE)) else {
        return Vec::new();
    };
    let Some(map) = world
        .get_resource::<TilemapRegistry>()
        .and_then(|maps| maps.get(TOWN))
    else {
        return Vec::new();
    };
    let covered = |col, row| {
        (0..map.layers.len())
            .filter(|&layer| layer != ground)
            .any(|layer| map.tile_at(layer, col, row).is_some_and(|tile| tile >= 0))
    };
    let chapel = live_place(world, TOWN, CHAPEL);
    let lamps: Vec<Vec2> = world
        .query::<(&Tags, &Transform)>()
        .filter(|(tags, _)| tags.has(LAMP))
        .map(|(_, at)| at.position)
        .collect();
    let reach = parish.blight.lamp;
    let mut cells: Vec<(u64, bool, u32, u32)> = Vec::new();
    for row in 0..height {
        for col in 0..width {
            let centre = origin + (Vec2::new(col as f32, row as f32) + 0.5) * cell;
            if !inside(&place, centre) || covered(col, row) {
                continue;
            }
            let lit = lamps.iter().any(|lamp| lamp.distance(centre) < reach);
            let hallowed = chapel.as_ref().is_some_and(|chapel| inside(chapel, centre));
            let draw = keyed_draw(parish.seed, KEY, u64::from(row * width + col));
            cells.push((draw, lit || hallowed, col, row));
        }
    }
    cells.sort_unstable();
    cells
        .into_iter()
        .map(|(_, held, col, row)| (held, col, row))
        .collect()
}

/// The cells the picture has at `count`, each a column and a row: the
/// first `count` of the open cells by their draw, the held ones last; and
/// while the engine is silent, the held ones among the draw's own first
/// `count` beside them, so its fall adds cells and clears none.
#[must_use]
pub fn wanted(world: &World, count: usize) -> BTreeSet<(u32, u32)> {
    let cells = open(world);
    let at = |&(_, col, row): &(bool, u32, u32)| (col, row);
    let free = cells.iter().filter(|cell| !cell.0);
    let held = cells.iter().filter(|cell| cell.0);
    let mut want: BTreeSet<(u32, u32)> = free.chain(held).take(count).map(at).collect();
    if parish::silent(world) {
        want.extend(cells.iter().take(count).filter(|cell| cell.0).map(at));
    }
    want
}

/// The town's cells that carry blight now, each a column and a row.
#[must_use]
pub fn cells(world: &World) -> BTreeSet<(u32, u32)> {
    let Some((_, layer, ..)) = ground(world) else {
        return BTreeSet::new();
    };
    let Some(statuses) = world.get_resource::<TileStatuses>() else {
        return BTreeSet::new();
    };
    statuses
        .iter()
        .filter(|view| view.status == Some(STATUS))
        .filter(|view| view.cell.map == TOWN && view.cell.layer == layer)
        .map(|view| (view.cell.col, view.cell.row))
        .collect()
}

/// The middle of the town's ground cell `cell`, a column and a row, in world
/// px; `None` while the town is not live.
#[must_use]
pub fn centre(world: &World, (col, row): (u32, u32)) -> Option<Vec2> {
    let (origin, .., cell) = ground(world)?;
    Some(origin + (Vec2::new(col as f32, row as f32) + 0.5) * cell)
}

/// Ends the blight that the town's ground cell `cell` carries. Whether it
/// carried any.
pub fn clear(world: &mut World, (col, row): (u32, u32)) -> bool {
    let Some((origin, layer, ..)) = ground(world) else {
        return false;
    };
    let cell = TileCell {
        map: TOWN,
        origin,
        layer,
        col,
        row,
    };
    end_tile_status(world, cell, STATUS)
}

/// Keeps the picture to the truth: [`wanted`]'s cells at a count of
/// `round((discord − from) × cells)`, none under the rule's `from`, carry
/// blight; each missing one takes it whole, and each other one's ends.
/// Nothing while the town is not live.
pub fn paint(world: &mut World) {
    let Some((origin, layer, ..)) = ground(world) else {
        return;
    };
    let Some(rule) = parish::data(world).map(|parish| parish.blight) else {
        return;
    };
    let discord = spiral::discord(world).unwrap_or(0.0);
    let count = ((discord - rule.from).max(0.0) * rule.cells).round() as usize;
    let want = wanted(world, count);
    let have = cells(world);
    let cell = |&(col, row): &(u32, u32)| TileCell {
        map: TOWN,
        origin,
        layer,
        col,
        row,
    };
    for missing in want.difference(&have) {
        apply_tile_status(world, cell(missing), STATUS, 1.0);
    }
    for extra in have.difference(&want) {
        end_tile_status(world, cell(extra), STATUS);
    }
}

/// `blight_paint`, each step after the sim's pass: paints when the world
/// hour or the engine's silence is not the one last painted at, which a
/// run's first step, a continue's and the step after a skip are too; and
/// never while a purge burns.
pub fn tick(world: &mut World) {
    let Some(clock) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
    else {
        return;
    };
    let calendar = clock.calendar_in_use();
    let hour_ms = (calendar.day_ms() / u64::from(calendar.hours_per_day())).max(1);
    let now = Painted {
        hour: Some(clock.now() / hour_ms),
        silent: Some(parish::silent(world)),
    };
    let painted = world.get_resource::<Painted>() == Some(&now);
    if painted || purge::burning(world).is_some() || ground(world).is_none() {
        return;
    }
    paint(world);
    world.insert_resource(now);
}
