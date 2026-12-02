//! Influence maps (8.14's first plan, §2.8): an `influence` layer's value
//! over the cells of each tilemap placement its sources stand on, the cells
//! 8.2's grids use. A layer falls due every `every` seconds and refreshes
//! through the AI queue's `Refresh` lane: each source, an index member
//! whose tags pass its `from`, adds `strength` × (1 − distance / `radius`)
//! to each cell whose centre lies within `radius`; the sum stops at `most`,
//! and each touched cell keeps the larger of that sum and its old value
//! decayed to now. A read decays a cell lazily, halving it each
//! `half_life` since its write. A pattern's `influence` contributor reads a
//! layer as danger, a mind's `{ "influence": layer }` input as a
//! candidate's level.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::save;
use tungsten_core::{
    DataRegistry, Entity, MissingAsset, Plugin, Schedule, TilemapData, TilemapInstance,
    TilemapRegistry, Time, World, system,
};

use super::detail::{AiBudget, AiQueue, AiWork, order_lane};
use super::neighbours::{NEIGHBOURS, Neighbours, ensure_crowd};
use super::pattern::CrowdCounts;
use super::perception::PERCEIVE;
use super::relations::{FACTIONS, FactionEntry, faction_of};
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape,
    round_trip,
};
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::positive;
use crate::foundation::saved::order_of;
use crate::foundation::tags::{TagFilter, Tags};
use crate::nav::grid::MAX_CELLS;

/// The influence system, in the tick phase after the neighbour index.
pub const INFLUENCE: &str = "influence";

/// The `influence` data kind.
pub(crate) const INFLUENCE_KIND: &str = "influence";

/// An `influence` entry's shape.
const INFLUENCE_LAYER: &str = "influence_layer";

/// The restore hook that clears the maps.
const RESTORE_HOOK: &str = "kit.influence";

fn layer_radius() -> f32 {
    96.0
}

fn one() -> f32 {
    1.0
}

fn layer_half_life() -> f32 {
    2.0
}

fn layer_every() -> f32 {
    0.25
}

/// An `influence` entry (8.14's first plan, §2.8): one layer, from the
/// index members whose tags pass `from` and, when `faction` is given, who
/// are that faction's members (8.14's second plan), each adding `strength`
/// falling to 0 at `radius` px, a cell's sum stopping at `most`, halving
/// each `half_life` seconds unrefreshed and refreshed every `every`
/// seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct InfluenceEntry {
    pub(crate) from: TagFilter,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) faction: Option<String>,
    #[serde(default = "layer_radius", deserialize_with = "positive")]
    pub(crate) radius: f32,
    #[serde(default = "one", deserialize_with = "positive")]
    pub(crate) strength: f32,
    #[serde(default = "one", deserialize_with = "positive")]
    pub(crate) most: f32,
    #[serde(default = "layer_half_life", deserialize_with = "positive")]
    pub(crate) half_life: f32,
    #[serde(default = "layer_every", deserialize_with = "positive")]
    pub(crate) every: f32,
}

/// The `influence` kind's load check: its filter's tags declared.
fn check_layer(entry: &InfluenceEntry, world: &World) -> Result<(), MissingAsset> {
    entry.from.check(world, "from")?;
    // A `faction` names a `factions` entry, once the relations are built.
    match (&entry.faction, world.get_resource::<DataRegistry>()) {
        (Some(faction), Some(data))
            if data.contains_kind(FACTIONS) && data.get::<FactionEntry>(faction).is_none() =>
        {
            Err(MissingAsset::new("faction", FACTIONS, faction))
        }
        _ => Ok(()),
    }
}

/// `value` decayed over `age` seconds by `half_life`.
fn decayed(value: f32, age: f64, half_life: f32) -> f32 {
    if value <= 0.0 {
        return 0.0;
    }
    (f64::from(value) * (-age.max(0.0) / f64::from(half_life)).exp2()) as f32
}

/// A layer's map over one placement's cells: a value and its write time a
/// cell, with a refresh's sums.
#[derive(Debug, Clone)]
struct Map {
    placement: Entity,
    /// The placement's place in the World's order: a layer's maps sort by
    /// it, and a read takes the first that holds its point.
    key: (bool, u64),
    tilemap: String,
    origin: Vec2,
    cell: Vec2,
    width: u32,
    height: u32,
    values: Vec<f32>,
    /// Game seconds at each value's write.
    times: Vec<f64>,
    /// A refresh's sums, 0 between refreshes, and the cells it touched.
    sums: Vec<f32>,
    touched: Vec<u32>,
}

impl Map {
    /// The cell under `point`, by its index; `None` off the map.
    fn index_of(&self, point: Vec2) -> Option<usize> {
        let local = (point - self.origin) / self.cell;
        let (col, row) = (local.x.floor(), local.y.floor());
        let inside =
            col >= 0.0 && row >= 0.0 && col < self.width as f32 && row < self.height as f32;
        inside.then(|| row as usize * self.width as usize + col as usize)
    }

    /// A source at `centre` added to the sums: `strength` × (1 − distance
    /// / `radius`) to each cell whose centre lies within `radius`.
    fn add(&mut self, centre: Vec2, radius: f32, strength: f32) {
        let last = Vec2::new(self.width as f32 - 1.0, self.height as f32 - 1.0);
        let least = ((centre - radius - self.origin) / self.cell)
            .floor()
            .max(Vec2::ZERO);
        let most = ((centre + radius - self.origin) / self.cell)
            .floor()
            .min(last);
        if least.x > most.x || least.y > most.y {
            return;
        }
        for row in least.y as u32..=most.y as u32 {
            for col in least.x as u32..=most.x as u32 {
                let at = self.origin + (Vec2::new(col as f32, row as f32) + 0.5) * self.cell;
                let distance = at.distance(centre);
                if distance >= radius {
                    continue;
                }
                let index = row as usize * self.width as usize + col as usize;
                if self.sums[index] == 0.0 {
                    self.touched.push(index as u32);
                }
                self.sums[index] += strength * (1.0 - distance / radius);
            }
        }
    }

    /// The refresh's sums written at `now`: each touched cell the larger of
    /// its sum, stopped at `most`, and its old value decayed to now.
    fn settle(&mut self, now: f64, most: f32, half_life: f32) {
        for &index in &self.touched {
            let index = index as usize;
            let sum = self.sums[index].min(most);
            let old = decayed(self.values[index], now - self.times[index], half_life);
            self.values[index] = sum.max(old);
            self.times[index] = now;
            self.sums[index] = 0.0;
        }
        self.touched.clear();
    }
}

/// One layer: its entry, its maps and when it next falls due.
#[derive(Debug, Clone)]
struct Layer {
    id: String,
    /// Its piece's name in the queue's lane, never reused.
    serial: u32,
    entry: InfluenceEntry,
    maps: Vec<Map>,
    /// Game seconds at which it next falls due.
    due: f64,
    /// Its refresh waits in the queue.
    waiting: bool,
}

impl Layer {
    /// Its value at `point` at `now`, decayed: the first of its maps that
    /// holds the point; 0 off them.
    fn value(&self, point: Vec2, now: f64) -> f32 {
        self.maps
            .iter()
            .find_map(|map| {
                map.index_of(point).map(|index| {
                    decayed(
                        map.values[index],
                        now - map.times[index],
                        self.entry.half_life,
                    )
                })
            })
            .unwrap_or(0.0)
    }

    /// The map of `placement`, made over its map's cells when it has none;
    /// `None` for a map past the cells a grid holds.
    fn map_for(
        &mut self,
        key: (bool, u64),
        placement: Entity,
        instance: &TilemapInstance,
        data: &TilemapData,
    ) -> Option<&mut Map> {
        if let Some(at) = self.maps.iter().position(|map| map.placement == placement) {
            return Some(&mut self.maps[at]);
        }
        let cells = u64::from(data.width) * u64::from(data.height);
        if cells > MAX_CELLS {
            return None;
        }
        let cells = cells as usize;
        let map = Map {
            placement,
            key,
            tilemap: instance.id.clone(),
            origin: instance.origin,
            cell: cell_of(data),
            width: data.width,
            height: data.height,
            values: vec![0.0; cells],
            times: vec![0.0; cells],
            sums: vec![0.0; cells],
            touched: Vec::new(),
        };
        let at = self.maps.partition_point(|map| map.key < key);
        self.maps.insert(at, map);
        Some(&mut self.maps[at])
    }
}

/// A map's cell size, px.
fn cell_of(data: &TilemapData) -> Vec2 {
    Vec2::new(data.tile_width as f32, data.tile_height as f32)
}

/// The influence maps (8.14's first plan), a World resource
/// [`InfluencePlugin`] inserts: each `influence` layer's maps, one a tilemap
/// placement its sources stood on, refreshed through the AI queue's
/// `Refresh` lane. Not saved: a restore clears them, and the layers fill
/// again at their next refreshes.
///
/// ```
/// use tungsten_kit::Influence;
///
/// let influence = Influence::default();
/// assert!(influence.is_empty());
/// assert_eq!(influence.maps("threat"), 0);
/// ```
#[derive(Debug, Clone, Default)]
pub struct Influence {
    /// The layers, by ID, as the registry's entries.
    layers: Vec<Layer>,
    next_serial: u32,
    /// The maps past the cells a grid holds, each warned of once.
    warned: Vec<String>,
}

impl Influence {
    /// The layers held, one an `influence` entry.
    #[must_use]
    pub fn len(&self) -> usize {
        self.layers.len()
    }

    /// Whether it holds no layer.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    /// The maps layer `layer` holds, one a placement its sources stood on.
    #[must_use]
    pub fn maps(&self, layer: &str) -> usize {
        self.layers
            .iter()
            .find(|held| held.id == layer)
            .map_or(0, |held| held.maps.len())
    }

    /// The layer `id`'s place.
    pub(crate) fn layer_of(&self, id: &str) -> Option<usize> {
        self.layers.iter().position(|layer| layer.id == id)
    }

    /// The layer at `layer`'s level at `point` at `now`: its value over its
    /// `most`, 0 to 1.
    pub(crate) fn level(&self, layer: usize, point: Vec2, now: f64) -> f32 {
        self.layers.get(layer).map_or(0.0, |layer| {
            (layer.value(point, now) / layer.entry.most).clamp(0.0, 1.0)
        })
    }

    /// The layers kept to `data`'s entries: when they differ, made again,
    /// each layer whose entry is unchanged kept with its maps and its place
    /// in the queue, a new one due at `now`. Whether they differed.
    fn sync(&mut self, data: &DataRegistry, now: f64) -> bool {
        let mut entries = data.entries::<InfluenceEntry>();
        let same = self.layers.iter().all(|layer| {
            entries
                .next()
                .is_some_and(|(id, entry)| layer.id == id && layer.entry == *entry)
        }) && entries.next().is_none();
        if same {
            return false;
        }
        let mut old = std::mem::take(&mut self.layers);
        for (id, entry) in data.entries::<InfluenceEntry>() {
            if let Some(at) = old
                .iter()
                .position(|layer| layer.id == id && layer.entry == *entry)
            {
                self.layers.push(old.swap_remove(at));
            } else {
                self.layers.push(Layer {
                    id: id.to_owned(),
                    serial: self.next_serial,
                    entry: entry.clone(),
                    maps: Vec::new(),
                    due: now,
                    waiting: false,
                });
                self.next_serial = self.next_serial.wrapping_add(1);
            }
        }
        true
    }

    /// The layer at `at` refreshed at `now` from `index`'s members over
    /// `placements`, its maps of placements gone, moved or changed dropped
    /// first.
    fn refresh(
        &mut self,
        world: &World,
        at: usize,
        now: f64,
        index: &Neighbours,
        placements: &[((bool, u64), Entity)],
    ) {
        let Self { layers, warned, .. } = self;
        let layer = &mut layers[at];
        let Some(registry) = world.get_resource::<TilemapRegistry>() else {
            layer.maps.clear();
            return;
        };
        layer.maps.retain(|map| {
            world
                .get::<TilemapInstance>(map.placement)
                .is_some_and(|instance| instance.id == map.tilemap && instance.origin == map.origin)
                && registry.get(&map.tilemap).is_some_and(|data| {
                    data.width == map.width
                        && data.height == map.height
                        && cell_of(data) == map.cell
                })
        });
        let (radius, strength) = (layer.entry.radius, layer.entry.strength);
        for member in index.members() {
            if !layer.entry.from.matches(world.get::<Tags>(member.entity))
                || layer
                    .entry
                    .faction
                    .as_deref()
                    .is_some_and(|faction| faction_of(world, member.entity) != Some(faction))
            {
                continue;
            }
            let Some((key, placement, instance, data)) =
                placement_at(world, registry, placements, member.centre)
            else {
                continue;
            };
            if let Some(map) = layer.map_for(key, placement, instance, data) {
                map.add(member.centre, radius, strength);
            } else if !warned.contains(&instance.id) {
                log::warn!(
                    "Influence: map {:?} has {} × {} cells, past the {MAX_CELLS} a grid holds; \
                     no map, so its sources add nothing",
                    instance.id,
                    data.width,
                    data.height
                );
                warned.push(instance.id.clone());
            }
        }
        let (most, half_life) = (layer.entry.most, layer.entry.half_life);
        for map in &mut layer.maps {
            map.settle(now, most, half_life);
        }
    }
}

/// The placement under `point`: the first of `placements`, in the World's
/// order, whose map holds it.
fn placement_at<'w>(
    world: &'w World,
    registry: &'w TilemapRegistry,
    placements: &[((bool, u64), Entity)],
    point: Vec2,
) -> Option<((bool, u64), Entity, &'w TilemapInstance, &'w TilemapData)> {
    placements.iter().find_map(|&(key, entity)| {
        let instance = world.get::<TilemapInstance>(entity)?;
        let data = registry.get(&instance.id)?;
        data.cell_at(instance.origin, point)
            .map(|_| (key, entity, instance, data))
    })
}

/// Layer `layer`'s value at `point` now (8.14's first plan): its cell's
/// value decayed to now, 0 to the layer's `most`; 0 without the layer or a
/// map there.
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::World;
/// use tungsten_kit::influence_at;
///
/// assert_eq!(influence_at(&World::new(), "threat", Vec2::ZERO), 0.0);
/// ```
#[must_use]
pub fn influence_at(world: &World, layer: &str, point: Vec2) -> f32 {
    let Some(influence) = world.get_resource::<Influence>() else {
        return 0.0;
    };
    let now = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
    influence
        .layers
        .iter()
        .find(|held| held.id == layer)
        .map_or(0.0, |held| held.value(point, now))
}

/// Layer `layer`'s level at `point` now: its value over its `most`, 0 to
/// 1; 0 without the layer.
pub(crate) fn level_at(world: &World, layer: &str, point: Vec2) -> f32 {
    let Some(influence) = world.get_resource::<Influence>() else {
        return 0.0;
    };
    let now = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
    influence
        .layer_of(layer)
        .map_or(0.0, |at| influence.level(at, point, now))
}

/// Whether any `influence` entry exists: a reader of the index.
pub(crate) fn has_layers(world: &World) -> bool {
    world
        .get_resource::<DataRegistry>()
        .is_some_and(|data| data.ids(INFLUENCE_KIND).next().is_some())
}

/// The tilemap placements, in the World's order.
fn placements(world: &World) -> Vec<((bool, u64), Entity)> {
    let order = order_of(world);
    let mut placements: Vec<((bool, u64), Entity)> = world
        .query::<(Entity, &TilemapInstance)>()
        .map(|(entity, _)| (order.key(entity), entity))
        .collect();
    placements.sort_unstable_by_key(|&(key, _)| key);
    placements
}

/// The [`INFLUENCE`] system: the layers kept to the `influence` entries,
/// each falling due every `every` seconds into the queue's `Refresh` lane,
/// and the lane served up to its allowance, the rest deferred.
fn run(world: &mut World) {
    let Some(mut influence) = world.get_resource_mut::<Influence>().map(std::mem::take) else {
        return;
    };
    let now = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
    let changed = world
        .get_resource::<DataRegistry>()
        .is_some_and(|data| influence.sync(data, now));
    // A layer made again or gone leaves no piece waiting in the lane.
    if changed && let Some(queue) = world.get_resource_mut::<AiQueue>() {
        let layers = &influence.layers;
        queue.keep_layers(|serial| layers.iter().any(|layer| layer.serial == serial));
    }
    let served = serve(world, &mut influence, now);
    *world.resource_mut::<Influence>() = influence;
    if let Some((served, deferred)) = served
        && let Some(counts) = world.get_resource_mut::<CrowdCounts>()
    {
        counts.refreshed += served;
        counts.deferred += deferred;
    }
}

/// The due layers queued and the lane served: the refreshes run and left
/// waiting, or `None` with no layer or queue.
fn serve(world: &mut World, influence: &mut Influence, now: f64) -> Option<(u64, u64)> {
    if influence.layers.is_empty() {
        return None;
    }
    let queue = world.get_resource_mut::<AiQueue>()?;
    for (place, layer) in influence.layers.iter_mut().enumerate() {
        if !layer.waiting && layer.due <= now {
            queue.push_layer(layer.serial, place as u64);
            layer.waiting = true;
        }
    }
    order_lane(world, AiWork::Refresh);
    let budget = world
        .get_resource::<AiBudget>()
        .and_then(AiBudget::refreshes);
    let queue = world.get_resource_mut::<AiQueue>()?;
    let allowance = queue.allowance(AiWork::Refresh, budget);
    let mut serving = Vec::new();
    while allowance.is_none_or(|allowance| serving.len() < allowance as usize) {
        let Some(serial) = queue.pop_layer() else {
            break;
        };
        // A layer made again since it fell due has no piece to serve.
        if let Some(at) = influence
            .layers
            .iter()
            .position(|layer| layer.serial == serial)
        {
            serving.push(at);
        }
    }
    queue.count(AiWork::Refresh, serving.len() as u32);
    let deferred = queue.waiting(AiWork::Refresh) as u64;
    if !serving.is_empty() {
        let placements = placements(world);
        let empty = Neighbours::default();
        let index = world.get_resource::<Neighbours>().unwrap_or(&empty);
        for &at in &serving {
            influence.refresh(world, at, now, index, &placements);
            let layer = &mut influence.layers[at];
            layer.waiting = false;
            layer.due = now + f64::from(layer.entry.every);
        }
    }
    Some((serving.len() as u64, deferred))
}

/// The restore hook: every map cleared and every layer due at once.
fn clear_maps(world: &mut World) {
    if let Some(influence) = world.get_resource_mut::<Influence>() {
        for layer in &mut influence.layers {
            layer.maps.clear();
            layer.waiting = false;
            layer.due = f64::NEG_INFINITY;
        }
    }
}

/// The queue's restore: each layer free to fall due again, its lane
/// emptied.
pub(crate) fn unqueue_refreshes(world: &mut World) {
    if let Some(influence) = world.get_resource_mut::<Influence>() {
        for layer in &mut influence.layers {
            layer.waiting = false;
        }
    }
}

/// The influence maps' plugin (8.14's first plan): the `influence` kind,
/// [`Influence`] and [`INFLUENCE`] in the tick phase after the neighbour
/// index, idle without a layer. It calls the index and queue's setup once.
pub struct InfluencePlugin;

impl Plugin for InfluencePlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        ensure_crowd(schedule, world);
        if !world.has_resource::<Influence>() {
            world.insert_resource(Influence::default());
        }
        world.register_data_kind_with_assets::<InfluenceEntry>(INFLUENCE_KIND, check_layer);
        describe_influence(world);
        save::on_restore(world, RESTORE_HOOK, clear_maps);
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(INFLUENCE, run))
                .after(NEIGHBOURS)
                .before_if_present(PERCEIVE),
        );
    }
}

/// The kind's and its entry's descriptions.
fn describe_influence(world: &mut World) {
    let number = |name: &'static str, what: &'static str, default: &'static str| {
        FieldDescription::new(
            name,
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            what,
        )
        .default(default)
    };
    describe_kind(
        world,
        INFLUENCE_KIND,
        "An `influence_layer`: a layer of influence from the index members whose tags pass `from`, of `faction` when given, over the cells of each placement they stand on.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            INFLUENCE_LAYER,
            "An influence layer: each refresh, each source adds `strength` × (1 − distance / `radius`) to each cell within `radius`, the sum stopping at `most`, and a cell keeps the larger of that and its old value halved each `half_life` since.",
        )
        .field(FieldDescription::new(
            "from",
            FieldType::Filter,
            "the index members it is from, by their tags",
        ))
        .field(
            FieldDescription::new(
                "faction",
                FieldType::Text,
                "the `factions` ID whose members alone it is from, beside `from`; every faction's without one",
            )
            .default("null"),
        )
        .field(number("radius", "px about a source its influence reaches", "96.0"))
        .field(number("strength", "a source's influence at its centre", "1.0"))
        .field(number("most", "the most a cell holds", "1.0"))
        .field(number(
            "half_life",
            "seconds an unrefreshed cell takes to halve",
            "2.0",
        ))
        .field(number("every", "seconds between its refreshes", "0.25"))
        .sample(r#"{ "from": { "any": ["team.enemy"] } }"#)
        .roundtrip(round_trip::<InfluenceEntry>),
    );
}

#[cfg(test)]
#[path = "../tests/influence.rs"]
mod tests;
