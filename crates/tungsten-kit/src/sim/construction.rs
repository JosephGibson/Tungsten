//! Construction (redo 8.9's second part, §2.6): a blueprint stands where a
//! tile will be. Hauls deliver the items it needs; with every need met it
//! is a frame, which a build advert's `when` reads; its builders' work
//! raises its progress, a dynamic sim stat, by their skill; and when a band
//! grants it `construction.built` its tile is written and it goes.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::{
    DataRegistry, Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext, TileIndex,
    TilemapInstance, TilemapRegistry, World, system,
};

use crate::ai::smart::{leaving, release_object};
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, SIM, TOP_DOWN, describe, describe_shape,
    round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::foundation::tags::{CONSTRUCTION_FRAME, TagFilter, Tags, covers};
use crate::items::base::ItemBase;
use crate::items::item::Item;
use crate::lifecycle::ended::{end, ensure_kit_despawn};
use crate::motion::drive::centre_of;
use crate::sim::hauling::{HAULING, Hauls};

/// [`ConstructionPlugin`]'s system, in the intent phase after `hauling`: it
/// tags each blueprint whose needs are met `construction.frame` and builds
/// each one granted `construction.built`.
pub const CONSTRUCTION: &str = "construction";

/// The scene component and its saved name.
const BLUEPRINT: &str = "blueprint";
/// The shapes of a blueprint's tile and of one of its needs.
const TILE_SHAPE: &str = "blueprint_tile";
const NEED_SHAPE: &str = "blueprint_need";
/// The tag a band grants a blueprint whose progress is complete, which a
/// game declares.
const BUILT: &str = "construction.built";
/// The most needs a blueprint holds.
const MOST_NEEDS: usize = 8;
/// The most of one need.
const MOST_COUNT: u32 = 9_999;

/// A blueprint (redo 8.9's second part, §2.6), the scene component
/// `blueprint`: the tile it becomes, `tile` on the layer named `layer` of
/// the first loaded map, in save order, whose bounds hold its centre; up to
/// eight `needs`, each `count` of the items whose base's tags `tags`
/// passes; and how many of each were `delivered`, saved. A haul delivers an
/// item a need still lacks before any stockpile takes it. With every need
/// met the [`CONSTRUCTION`] system tags it `construction.frame`; when a
/// band grants it `construction.built` (its progress complete, which
/// builders' [`Work`](crate::Work) raises) the system writes its tile,
/// drops the places held on it and despawns it. One that no loaded map
/// holds, or whose map lacks its layer or tile, warns once and stays.
///
/// Scene name `blueprint`: `{ "tile": { "layer": "walls", "tile": "rock" },
/// "needs": [{ "tags": { "all": ["item.log"] }, "count": 2 }] }`, a save
/// adding `delivered`; the load checks the needs' tags. Saved.
///
/// # Examples
///
/// ```
/// use tungsten_kit::TagFilter;
/// use tungsten_kit::sim::Blueprint;
///
/// let wall = Blueprint::new("walls", "rock").with_need(TagFilter::new().all(["item.log"]), 2);
/// assert_eq!((wall.short(0), wall.met()), (2, false));
/// assert!(Blueprint::new("walls", "rock").met(), "no needs");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "BlueprintFields", into = "BlueprintFields")]
pub struct Blueprint {
    tile: BlueprintTile,
    needs: Vec<BlueprintNeed>,
    /// One a need.
    delivered: Vec<u32>,
}

impl Blueprint {
    /// A blueprint of `tile` on layer `layer`, needing nothing.
    ///
    /// # Panics
    ///
    /// When `layer` or `tile` is empty.
    #[must_use]
    #[track_caller]
    pub fn new(layer: impl Into<String>, tile: impl Into<String>) -> Self {
        let tile = TileFields {
            layer: layer.into(),
            tile: tile.into(),
        };
        match BlueprintTile::try_from(tile) {
            Ok(tile) => Self {
                tile,
                needs: Vec::new(),
                delivered: Vec::new(),
            },
            Err(e) => panic!("Blueprint::new: {e}"),
        }
    }

    /// The blueprint, needing `count` of the items whose base's tags
    /// `tags` passes.
    ///
    /// # Panics
    ///
    /// When `count` is outside 1 to 9,999, or it already holds eight needs.
    #[must_use]
    #[track_caller]
    pub fn with_need(mut self, tags: TagFilter, count: u32) -> Self {
        assert!(
            self.needs.len() < MOST_NEEDS,
            "Blueprint::with_need: at most {MOST_NEEDS} needs"
        );
        match BlueprintNeed::try_from(NeedFields { tags, count }) {
            Ok(need) => self.needs.push(need),
            Err(e) => panic!("Blueprint::with_need: {e}"),
        }
        self.delivered.push(0);
        self
    }

    /// The map layer its tile goes on, by name.
    #[must_use]
    pub fn layer(&self) -> &str {
        &self.tile.layer
    }

    /// Its tile, by its sprite in the map's tileset.
    #[must_use]
    pub fn tile(&self) -> &str {
        &self.tile.tile
    }

    /// How many needs it holds.
    #[must_use]
    pub fn needs(&self) -> usize {
        self.needs.len()
    }

    /// How many of need `need` were delivered; 0 for no such need.
    #[must_use]
    pub fn delivered(&self, need: usize) -> u32 {
        self.delivered.get(need).copied().unwrap_or(0)
    }

    /// How many need `need` still lacks; 0 for no such need.
    #[must_use]
    pub fn short(&self, need: usize) -> u32 {
        self.needs
            .get(need)
            .map_or(0, |wanted| wanted.count - self.delivered(need))
    }

    /// Whether every need is met.
    #[must_use]
    pub fn met(&self) -> bool {
        (0..self.needs.len()).all(|need| self.short(need) == 0)
    }

    /// `count` of need `need` delivered, at most what it lacks.
    pub(crate) fn deliver(&mut self, need: usize, count: u32) {
        let short = self.short(need);
        if let Some(delivered) = self.delivered.get_mut(need) {
            *delivered += count.min(short);
        }
    }

    /// Whether need `need` takes `item`: its filter passes the base's tags.
    fn takes(&self, world: &World, need: usize, item: &Item) -> bool {
        let base = world
            .get_resource::<DataRegistry>()
            .and_then(|data| data.get::<ItemBase>(item.base()));
        self.needs.get(need).is_some_and(|wanted| {
            wanted.tags.matches_by(|tag| {
                base.is_some_and(|base| base.tags().any(|name| covers(name, tag)))
            })
        })
    }
}

/// A blueprint's tile: `tile` on the layer named `layer`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "TileFields", into = "TileFields")]
struct BlueprintTile {
    layer: String,
    tile: String,
}

/// A blueprint's tile as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TileFields {
    layer: String,
    tile: String,
}

impl TryFrom<TileFields> for BlueprintTile {
    type Error = String;

    fn try_from(fields: TileFields) -> Result<Self, Self::Error> {
        if fields.layer.is_empty() {
            return Err("layer: a map layer's name".into());
        }
        if fields.tile.is_empty() {
            return Err("tile: a sprite of the map's tileset".into());
        }
        Ok(Self {
            layer: fields.layer,
            tile: fields.tile,
        })
    }
}

impl From<BlueprintTile> for TileFields {
    fn from(tile: BlueprintTile) -> Self {
        Self {
            layer: tile.layer,
            tile: tile.tile,
        }
    }
}

/// One of a blueprint's needs: `count` of the items whose base's tags
/// `tags` passes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "NeedFields", into = "NeedFields")]
struct BlueprintNeed {
    tags: TagFilter,
    count: u32,
}

/// A need as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NeedFields {
    #[serde(default)]
    tags: TagFilter,
    count: u32,
}

impl TryFrom<NeedFields> for BlueprintNeed {
    type Error = String;

    fn try_from(fields: NeedFields) -> Result<Self, Self::Error> {
        if !(1..=MOST_COUNT).contains(&fields.count) {
            return Err(format!("count: 1 to {MOST_COUNT} (got {})", fields.count));
        }
        Ok(Self {
            tags: fields.tags,
            count: fields.count,
        })
    }
}

impl From<BlueprintNeed> for NeedFields {
    fn from(need: BlueprintNeed) -> Self {
        Self {
            tags: need.tags,
            count: need.count,
        }
    }
}

/// `blueprint` as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BlueprintFields {
    tile: BlueprintTile,
    #[serde(default)]
    needs: Vec<BlueprintNeed>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    delivered: Vec<u32>,
}

impl TryFrom<BlueprintFields> for Blueprint {
    type Error = String;

    fn try_from(fields: BlueprintFields) -> Result<Self, Self::Error> {
        if fields.needs.len() > MOST_NEEDS {
            return Err(format!("needs: at most {MOST_NEEDS}"));
        }
        let delivered = if fields.delivered.is_empty() {
            vec![0; fields.needs.len()]
        } else if fields.delivered.len() == fields.needs.len() {
            fields.delivered
        } else {
            return Err(format!(
                "delivered: one a need ({} for {})",
                fields.delivered.len(),
                fields.needs.len()
            ));
        };
        for (i, (delivered, need)) in delivered.iter().zip(&fields.needs).enumerate() {
            if *delivered > need.count {
                return Err(format!(
                    "delivered.{i}: at most its need's count {} (got {delivered})",
                    need.count
                ));
            }
        }
        Ok(Self {
            tile: fields.tile,
            needs: fields.needs,
            delivered,
        })
    }
}

impl From<Blueprint> for BlueprintFields {
    fn from(blueprint: Blueprint) -> Self {
        let delivered = if blueprint.delivered.iter().all(|&count| count == 0) {
            Vec::new()
        } else {
            blueprint.delivered
        };
        Self {
            tile: blueprint.tile,
            needs: blueprint.needs,
            delivered,
        }
    }
}

impl Inspectable for Blueprint {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let delivered: Vec<String> = self
            .needs
            .iter()
            .zip(&self.delivered)
            .map(|(need, delivered)| format!("{delivered}/{}", need.count))
            .collect();
        vec![
            ("tile", format!("{} on {}", self.tile.tile, self.tile.layer)),
            ("delivered", delivered.join(", ")),
        ]
    }
}

/// Where a haul delivers to `blueprint`: its centre, while it is a
/// blueprint in play.
pub(crate) fn blueprint_point(world: &World, blueprint: Entity) -> Option<Vec2> {
    if !world.has::<Blueprint>(blueprint) || leaving(world, blueprint) {
        return None;
    }
    centre_of(world, blueprint)
}

/// A blueprint's rank for a haul: its distance squared, then its save
/// order.
type Rank = (f32, (bool, u64));

/// What a haul takes to a blueprint: it, its need and how much.
type Take = (Entity, usize, u32);

/// The blueprint in play nearest `from` with a need that takes `item` and
/// still lacks some, the hauls' deliveries counted, ties to the first in
/// save order: it, its first such need and how much of the item that need
/// takes.
pub(crate) fn nearest_short(world: &World, item: &Item, from: Vec2) -> Option<Take> {
    if !world.has_any::<Blueprint>() {
        return None;
    }
    let order = order_of(world);
    let hauls = world.get_resource::<Hauls>();
    let mut best: Option<(Rank, Take)> = None;
    for (entity, blueprint) in world.query::<(Entity, &Blueprint)>() {
        if leaving(world, entity) {
            continue;
        }
        let Some(at) = centre_of(world, entity) else {
            continue;
        };
        let lacking = (0..blueprint.needs.len()).find_map(|need| {
            if !blueprint.takes(world, need, item) {
                return None;
            }
            let on_the_way = hauls.map_or(0, |hauls| hauls.on_the_way(entity, need, None));
            let short = blueprint.short(need).saturating_sub(on_the_way);
            (short > 0).then_some((need, short))
        });
        let Some((need, short)) = lacking else {
            continue;
        };
        let rank = (at.distance_squared(from), order.key(entity));
        if best.is_none_or(|(first, _)| rank.0 < first.0 || (rank.0 == first.0 && rank.1 < first.1))
        {
            best = Some((rank, (entity, need, short.min(item.count()))));
        }
    }
    best.map(|(_, take)| take)
}

/// Whether `entity` carries `tag`.
fn tagged(world: &World, entity: Entity, tag: &str) -> bool {
    world.get::<Tags>(entity).is_some_and(|tags| tags.has(tag))
}

/// Tags `entity` `construction.frame`, settled first and its change marked
/// for the pass.
fn frame(world: &mut World, entity: Entity) {
    crate::sim::settle(world, entity);
    match world.get_mut::<Tags>(entity) {
        Some(tags) => {
            tags.insert(CONSTRUCTION_FRAME);
        }
        None => world.insert(entity, Tags::new([CONSTRUCTION_FRAME])),
    }
    crate::sim::pass::mark(world, entity);
}

/// The map cell a blueprint at `point` becomes and its tile's index, on the
/// first loaded map in save order whose bounds hold the point: the map's
/// ID, the layer, the column and row, the tile; or why none.
fn cell_for(
    world: &World,
    point: Vec2,
    blueprint: &Blueprint,
) -> Result<(String, usize, u32, u32, TileIndex), String> {
    const NONE: &str = "no loaded map holds it";
    let registry = world.get_resource::<TilemapRegistry>().ok_or(NONE)?;
    let order = order_of(world);
    let mut maps: Vec<((bool, u64), Entity)> = world
        .query::<(Entity, &TilemapInstance)>()
        .map(|(entity, _)| (order.key(entity), entity))
        .collect();
    maps.sort_unstable_by_key(|&(key, _)| key);
    for (_, entity) in maps {
        let Some(instance) = world.get::<TilemapInstance>(entity) else {
            continue;
        };
        let Some(data) = registry.get(&instance.id) else {
            continue;
        };
        let Some((col, row)) = data.cell_at(instance.origin, point) else {
            continue;
        };
        let layer = data
            .layers
            .iter()
            .position(|layer| layer.name == blueprint.tile.layer)
            .ok_or_else(|| {
                format!(
                    "map `{}` has no layer `{}`",
                    instance.id, blueprint.tile.layer
                )
            })?;
        let tile = data
            .tileset
            .iter()
            .position(|sprite| *sprite == blueprint.tile.tile)
            .and_then(|at| TileIndex::try_from(at).ok())
            .ok_or_else(|| {
                format!(
                    "map `{}`'s tileset has no `{}`",
                    instance.id, blueprint.tile.tile
                )
            })?;
        return Ok((instance.id.clone(), layer, col, row, tile));
    }
    Err(NONE.to_owned())
}

/// [`CONSTRUCTION`]'s state between steps.
#[derive(Default)]
struct Builder {
    keys: Vec<((bool, u64), Entity)>,
    /// The blueprints warned of, each once.
    warned: Vec<Entity>,
}

impl Builder {
    /// Each blueprint in play, in save order: tagged `construction.frame`
    /// once its needs are met, and built once granted `construction.built`
    /// with its needs met.
    fn run(&mut self, world: &mut World) {
        if !world.has_any::<Blueprint>() {
            self.warned.clear();
            return;
        }
        {
            let order = order_of(world);
            self.keys.clear();
            self.keys.extend(
                world
                    .query::<(Entity, &Blueprint)>()
                    .map(|(entity, _)| (order.key(entity), entity)),
            );
        }
        self.keys.sort_unstable_by_key(|&(key, _)| key);
        self.warned
            .retain(|&entity| world.is_alive(entity) && world.has::<Blueprint>(entity));
        for at in 0..self.keys.len() {
            let entity = self.keys[at].1;
            if leaving(world, entity) {
                continue;
            }
            let met = world.get::<Blueprint>(entity).is_some_and(Blueprint::met);
            if met && !tagged(world, entity, CONSTRUCTION_FRAME) {
                frame(world, entity);
            }
            if met && tagged(world, entity, BUILT) {
                self.build(world, entity);
            }
        }
    }

    /// Writes `entity`'s tile, drops the places held on it and lists it for
    /// the step's despawn; or warns once that it stays.
    fn build(&mut self, world: &mut World, entity: Entity) {
        let Some(point) = centre_of(world, entity) else {
            return;
        };
        let cell = world
            .get::<Blueprint>(entity)
            .map(|blueprint| cell_for(world, point, blueprint));
        match cell {
            Some(Ok((map, layer, col, row, tile))) => {
                world
                    .resource_mut::<TilemapRegistry>()
                    .set_tile(&map, layer, col, row, tile);
                release_object(world, entity);
                end(world, entity, CONSTRUCTION);
            }
            Some(Err(why)) if !self.warned.contains(&entity) => {
                log::warn!("Blueprint on {entity:?} at {point}: {why}; it stays");
                self.warned.push(entity);
            }
            _ => {}
        }
    }
}

/// The load's check of a blueprint: each need's tags declared.
fn check_blueprint(blueprint: &Blueprint, world: &World) -> Result<(), MissingAsset> {
    for (i, need) in blueprint.needs.iter().enumerate() {
        need.tags.check(world, &format!("needs[{i}].tags"))?;
    }
    Ok(())
}

/// Construction (redo 8.9's second part, §2.6): registers the `blueprint`
/// component (saved) and its description, and [`CONSTRUCTION`] in the
/// intent phase after `hauling`: each step it tags each blueprint whose
/// needs are met `construction.frame`, and writes the tile of each one a
/// band granted `construction.built`, dropping the places held on it and
/// despawning it. It does nothing in a World with no blueprint.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, World};
/// use tungsten_kit::sim::{CONSTRUCTION, ConstructionPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// ConstructionPlugin.build(&mut schedule, &mut world);
/// assert!(schedule.contains(CONSTRUCTION));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct ConstructionPlugin;

impl Plugin for ConstructionPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        ensure_kit_despawn(schedule, world);
        register_rows::<Blueprint>(world, "Blueprint");
        world.register_saved::<Blueprint>(BLUEPRINT);
        world.register_component_with_assets(
            BLUEPRINT,
            check_blueprint,
            |def: Blueprint, _: &SpawnContext<'_>| (def,),
        );
        describe_blueprint(world);
        let mut builder = Builder::default();
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent.join(
                system(CONSTRUCTION, move |world: &mut World| builder.run(world))
                    .after_if_present(HAULING),
            ),
        );
    }
}

fn describe_blueprint(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            BLUEPRINT,
            "A tile to be: hauls deliver the items its needs lack, it is tagged `construction.frame` once every need is met, and when a band grants it `construction.built` its tile is written to the first loaded map that holds it and it goes.",
        )
        .field(FieldDescription::new(
            "tile",
            FieldType::Shape(TILE_SHAPE),
            "the tile it becomes",
        ))
        .field(
            FieldDescription::new(
                "needs",
                FieldType::List(Box::new(FieldType::Shape(NEED_SHAPE))),
                "what it needs delivered first, at most 8",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "delivered",
                FieldType::List(Box::new(FieldType::U32 {
                    min: Some(0),
                    max: Some(MOST_COUNT),
                })),
                "how many of each need were delivered, one a need, each at most its count; none delivered when left out, and a save writes it",
            )
            .default("null"),
        )
        .genre(TOP_DOWN)
        .genre(SIM)
        .sample(r#"{ "tile": { "layer": "walls", "tile": "rock" }, "needs": [{ "tags": { "all": ["item.log"] }, "count": 2 }] }"#)
        .roundtrip(round_trip::<Blueprint>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            TILE_SHAPE,
            "The tile a blueprint becomes: `tile`, a sprite of the map's tileset, on the map's layer `layer`.",
        )
        .field(FieldDescription::new(
            "layer",
            FieldType::Text,
            "the map's layer, by name",
        ))
        .field(FieldDescription::new(
            "tile",
            FieldType::Text,
            "the tile, by its sprite in the map's tileset",
        ))
        .sample(r#"{ "layer": "walls", "tile": "rock" }"#)
        .roundtrip(round_trip::<BlueprintTile>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            NEED_SHAPE,
            "One of a blueprint's needs: `count` of the items whose base's tags `tags` passes.",
        )
        .field(
            FieldDescription::new(
                "tags",
                FieldType::Filter,
                "the items it takes, by their base's tags; the load checks its tags",
            )
            .default("{}"),
        )
        .field(FieldDescription::new(
            "count",
            FieldType::U32 {
                min: Some(1),
                max: Some(MOST_COUNT),
            },
            "how many",
        ))
        .sample(r#"{ "tags": { "all": ["item.log"] }, "count": 2 }"#)
        .roundtrip(round_trip::<BlueprintNeed>),
    );
}

#[cfg(test)]
#[path = "../tests/sim_construction.rs"]
pub(crate) mod tests;
