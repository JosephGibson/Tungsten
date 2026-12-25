//! Capture and restore: a world's saved entities, their references and the
//! registered resources, in one call each.
//!
//! A [`WorldSave`] is plain JSON a game's `SaveData` type holds as a field;
//! the envelope and slots stay `D-160`'s. Its keys sort and a run's spawns
//! go by ID, so two captures of one world are byte-equal. Sixteen or more
//! spawns of one area, one prefab and one set of saved components are a
//! table (format 2, `D-295`, [`super::table`]): a row a spawn, its
//! components' leaves in place of a record's tree.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use super::area::{AreaError, TilePlan, TileRecord, apply_tiles, capture_tiles, plan_tiles};
use super::id::{AUTHORED, PendingRef, SaveId, SaveState, Saved};
use super::patch::{diff, merge};
use super::registry::{Entry, Holder, Refs, SaveRegistry};
use super::table::{
    Cells, Shape, SpawnEntry, SpawnTable, TABLE_MIN, Token, expanded, records_in_order,
};
use crate::assets::{
    GenerateError, GeneratedRooms, Generation, PrefabError, PreparedPrefab, RoomGenerators,
    RoomRegistry, TilemapRegistry,
};
use crate::ecs::{Bundle, CommandBuffer, Entity, World};
use crate::physics::{BodyKind, Position, RigidBody, free_spot, teleport};

/// The format this build writes. It reads this one and format 1, whose
/// spawns are records alone; format 2 writes many spawns of one prefab as a
/// table (`D-295`).
pub const FORMAT: u32 = 2;

/// The oldest format this build reads.
const OLDEST_FORMAT: u32 = 1;

/// The saved component a body's place restores through
/// [`teleport`](crate::physics::teleport), so its history moves with it.
const POSITION: &str = "position";

/// A world's save: what [`capture_world`] wrote and [`restore_world`]
/// reads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldSave {
    format: u32,
    next_id: u64,
    versions: Versions,
    global: AreaSave,
    areas: BTreeMap<String, AreaSave>,
    resources: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    resource_refs: BTreeMap<String, Refs>,
    /// Each generated area's [`Generation`] (redo 7.12): its records are
    /// changes over that generation's spawn. Apart from the areas, so a save
    /// with none costs nothing more.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    generated: BTreeMap<String, Generation>,
    /// References the capture dropped: entities without a save ID.
    #[serde(skip)]
    dropped_refs: usize,
}

impl WorldSave {
    /// The run's next spawn ID as captured.
    #[must_use]
    pub fn next_id(&self) -> u64 {
        self.next_id
    }

    /// References the capture dropped, each to an entity without a save ID.
    #[must_use]
    pub fn dropped_refs(&self) -> usize {
        self.dropped_refs
    }

    /// The areas it holds, by name; the global record is not one.
    pub fn area_names(&self) -> impl Iterator<Item = &str> {
        self.areas.keys().map(String::as_str)
    }

    /// Each generated area by name, with the [`Generation`] that made its
    /// room (redo 7.12).
    pub fn generations(&self) -> impl Iterator<Item = (&str, &Generation)> {
        self.generated
            .iter()
            .map(|(name, generation)| (name.as_str(), generation))
    }
}

/// Each kept generated area's [`Generation`], which a capture writes with
/// its record: a resource [`restore_world`] inserts while it keeps one, and
/// an area's entry takes its line out of.
#[derive(Debug, Default)]
pub(crate) struct KeptGenerations(BTreeMap<String, Generation>);

/// Each saved component's and resource's version, as written.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Versions {
    components: BTreeMap<String, u32>,
    resources: BTreeMap<String, u32>,
}

/// One area's record, or the global one.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct AreaSave {
    #[serde(default)]
    pub(crate) named: BTreeMap<String, NamedRecord>,
    #[serde(default)]
    pub(crate) gone: Vec<String>,
    /// The run's spawns here: records by ID, then tables.
    #[serde(default)]
    pub(crate) spawns: Vec<SpawnEntry>,
    /// Each of the area's maps the game edited or damaged.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) tiles: BTreeMap<String, TileRecord>,
}

/// A named entity's changes over its fresh spawn.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct NamedRecord {
    /// Each component's patch over its value at the naming; whole for one
    /// the entity gained since.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) components: BTreeMap<String, Value>,
    /// Components the fresh spawn had and the run took off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) removed: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) refs: BTreeMap<String, Refs>,
}

impl NamedRecord {
    fn is_empty(&self) -> bool {
        self.components.is_empty() && self.removed.is_empty() && self.refs.is_empty()
    }
}

/// A run's spawn, in full.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct SpawnRecord {
    pub(crate) id: SaveId,
    pub(crate) prefab: String,
    pub(crate) components: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) refs: BTreeMap<String, Refs>,
}

/// Why [`capture_world`] failed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum CaptureError {
    /// The World's command buffer holds commands: a capture runs at a
    /// frame boundary, after the flush.
    #[error("the command buffer holds {commands} commands; capture after the flush")]
    Queued {
        /// The commands waiting.
        commands: usize,
    },
    /// A value's own `Serialize` failed.
    #[error("{what} failed to serialize: {message}")]
    Serialize {
        /// The value: an entity's component or a resource.
        what: String,
        /// Why.
        message: String,
    },
    /// A room is loading in slices (`World::begin_room`): half its objects
    /// would write as its fresh spawn over its kept record, so a capture
    /// waits for its load to finish (8.1's third plan).
    #[error("area `{area}` is loading in slices; capture after its load finishes")]
    Loading {
        /// The first such area, by name.
        area: String,
    },
}

/// A saved run's spawn taken out of the World whole (8.1's third plan):
/// its record as a capture writes one (its save ID, its prefab, each saved
/// component, its references by save ID) and the version of each component
/// it was taken at, so it outlives the World's registry moving on. A game
/// keeps it in a saved resource of its own, and puts it back into any
/// loaded area ([`put_entity`]): a resident leaving a room and arriving in
/// another.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TakenEntity {
    record: SpawnRecord,
    versions: BTreeMap<String, u32>,
}

impl TakenEntity {
    /// Its save ID, which it keeps.
    #[must_use]
    pub fn id(&self) -> SaveId {
        self.record.id
    }

    /// The prefab it came from.
    #[must_use]
    pub fn prefab(&self) -> &str {
        &self.record.prefab
    }
}

/// Why [`take_entity`] took nothing; the World is as it was.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum TakeError {
    /// The World has no save state: nothing in it is saved.
    #[error("the World has no save state")]
    NoSaveState,
    /// The entity is not alive.
    #[error("the entity is not alive")]
    Dead,
    /// The entity has no save identity.
    #[error("the entity is not saved")]
    Unsaved,
    /// A named entity: its area's spawn owns it, and a save writes it as
    /// changes over that spawn.
    #[error("`{name}` is named; its area's spawn owns it")]
    Named {
        /// Its name.
        name: String,
    },
    /// A kept identity ([`Saved::kept`]): the game saves it itself.
    #[error("save ID {} is a kept identity, which the game saves itself", .id.0)]
    Kept {
        /// Its save ID.
        id: SaveId,
    },
    /// [`move_entity`]'s area is not loaded.
    #[error("area `{area}` is not loaded")]
    NotLoaded {
        /// The area.
        area: String,
    },
    /// The run's save IDs ran out.
    #[error("the run's save IDs ran out")]
    NoId,
    /// The World's command buffer holds commands: a take runs at a frame
    /// boundary, after the flush.
    #[error("the command buffer holds {commands} commands; take after the flush")]
    Queued {
        /// The commands waiting.
        commands: usize,
    },
    /// A component's own `Serialize` failed.
    #[error("{what} failed to serialize: {message}")]
    Serialize {
        /// The component.
        what: String,
        /// Why.
        message: String,
    },
}

/// Takes the saved run's spawn `entity` out of the World whole (8.1's
/// third plan): writes its record as a capture would, with the references
/// waiting on it into a kept area, and despawns it at once. References to
/// it drop at the next capture while it is out, as for any entity gone.
///
/// # Errors
///
/// [`TakeError`] for a World without save state, a dead or unsaved entity,
/// a named entity, a kept identity, a command buffer holding commands, or a
/// component that fails to serialize; nothing changes on an error.
pub fn take_entity(world: &mut World, entity: Entity) -> Result<TakenEntity, TakeError> {
    let Some(state) = world.get_resource::<SaveState>() else {
        return Err(TakeError::NoSaveState);
    };
    if let Some(buffer) = world.get_resource::<CommandBuffer>()
        && !buffer.is_empty()
    {
        return Err(TakeError::Queued {
            commands: buffer.len(),
        });
    }
    if !world.is_alive(entity) {
        return Err(TakeError::Dead);
    }
    let Some(saved) = world.get::<Saved>(entity) else {
        return Err(TakeError::Unsaved);
    };
    let id = saved.id;
    let Some(prefab) = saved.prefab.clone() else {
        return Err(match state.named.get(&id) {
            Some(named) => TakeError::Named {
                name: named.name.clone(),
            },
            None => TakeError::Kept { id },
        });
    };
    let empty = SaveRegistry::new();
    let registry = world.get_resource::<SaveRegistry>().unwrap_or(&empty);
    let ids = |held: Entity| world.get::<Saved>(held).map(|saved| saved.id);
    let at = Holder::Entity(entity);
    let mut record = SpawnRecord {
        id,
        prefab,
        components: BTreeMap::new(),
        refs: BTreeMap::new(),
    };
    let mut versions = BTreeMap::new();
    for (name, entry) in &registry.components.entries {
        if let Some(value) = entry.saved.to_value(world, at) {
            let value = value.map_err(|err| TakeError::Serialize {
                what: format!("save ID {}'s `{name}`", id.0),
                message: err.to_string(),
            })?;
            record.components.insert(name.clone(), value);
            versions.insert(name.clone(), entry.version);
        }
        if let Some((refs, _)) = entry.saved.save_refs(world, at, &ids)
            && !refs.is_empty()
        {
            record.refs.insert(name.clone(), refs);
        }
    }
    let by_id = saved_entities(world);
    let mut waiting = waiting_refs(world, registry, state, &by_id);
    add_refs(&mut record.refs, waiting.remove(&Some(id)));

    // Written: from here it is out.
    world.despawn(entity);
    world
        .resource_mut::<SaveState>()
        .pending
        .retain(|pending| pending.holder != Some(id));
    Ok(TakenEntity { record, versions })
}

/// Puts `taken` back into the World in `area` (`None` for a global entity)
/// (8.1's third plan), as a restore puts a run's spawn: its components
/// migrated from the versions it was taken at by the registry's steps, its
/// prefab spawned unsaved with a clone of `with`, its components put whole
/// and the rest of the registry's taken off, its save identity in `area`,
/// then its references resolved in a second pass for it alone, those into
/// a kept area waiting for its entry. A component the registry no longer
/// saves is dropped with a warning. The caller places it, as with
/// [`teleport`](crate::physics::teleport); it stands where its saved
/// `transform` or `position` put it.
///
/// # Errors
///
/// [`RestoreError::NotLoaded`] for an area the World has not loaded;
/// [`RestoreError::Duplicate`] while an entity holds its save ID; as
/// [`restore_world`] for a migration, a value or a prefab that fails.
/// Nothing changes on an error.
pub fn put_entity<B: Bundle + Clone>(
    world: &mut World,
    area: Option<&str>,
    taken: &TakenEntity,
    with: &B,
) -> Result<Entity, RestoreError> {
    if let Some(area) = area
        && !world
            .get_resource::<SaveState>()
            .is_some_and(|state| state.is_loaded(area))
    {
        return Err(RestoreError::NotLoaded {
            area: area.to_owned(),
        });
    }
    let record = &taken.record;
    if saved_entities(world).contains_key(&record.id) {
        return Err(RestoreError::Duplicate { id: record.id });
    }
    let registry = world
        .get_resource::<SaveRegistry>()
        .cloned()
        .unwrap_or_default();
    let what = format!("taken spawn {} (`{}`)", record.id.0, record.prefab);
    let mut puts = Vec::new();
    for (component, value) in &record.components {
        let Some(entry) = registry.components.entries.get(component) else {
            log::warn!("{what}'s `{component}`: not a saved component, dropped");
            continue;
        };
        let what = format!("{what}'s `{component}`");
        let value = migrate(
            entry,
            saved_version(&taken.versions, component),
            value.clone(),
            &what,
        )?;
        check(entry, &value, &what)?;
        puts.push((entry.clone(), component.clone(), value));
    }
    let prefab = world
        .prepare_prefab(&record.prefab, spawn_position(&puts))
        .map_err(|err| RestoreError::Prefab {
            what: what.clone(),
            message: err.to_string(),
        })?;

    // Checked: from here every change applies.
    if !world.has_resource::<SaveState>() {
        world.insert_resource(SaveState::default());
    }
    let entity = prefab.unsaved().with(with.clone()).spawn(world);
    let kept: Vec<String> = puts.iter().map(|(_, name, _)| name.clone()).collect();
    put_all(world, entity, puts);
    for (name, entry) in &registry.components.entries {
        if !kept.contains(name) {
            entry.saved.remove(world, Holder::Entity(entity));
        }
    }
    world.insert(
        entity,
        Saved {
            id: record.id,
            area: area.map(str::to_owned),
            prefab: Some(record.prefab.clone()),
        },
    );
    super::id::pick_variant(world, entity, record.id);
    let mut report = RestoreReport::default();
    resolve_all(
        world,
        &registry,
        vec![(entity, record.refs.clone())],
        &BTreeMap::new(),
        &mut report,
    );
    for line in &report.dropped {
        log::warn!("{what}: {line}");
    }
    Ok(entity)
}

/// What [`move_entity`] moved and the identity it had, [`move_back`]'s to
/// give back.
#[derive(Debug, Clone, PartialEq)]
pub struct Moved {
    entity: Entity,
    /// Its save ID since the move.
    id: SaveId,
    was: Saved,
}

impl Moved {
    /// The entity moved.
    #[must_use]
    pub fn entity(&self) -> Entity {
        self.entity
    }

    /// The identity it had.
    #[must_use]
    pub fn was(&self) -> &Saved {
        &self.was
    }
}

/// Gives the saved entity `entity` to `area` (`None` for a global entity)
/// where it stands, alive and with every component (Sexton's step 8f): the
/// next capture writes it there, and the area it was of unloads without it.
/// The answer undoes the move ([`move_back`]).
///
/// A run's spawn keeps its save ID. An object of a room is the room's by its
/// name, which the room's next spawn takes again: it becomes a run's spawn
/// of its prefab under the run's next ID, and the room's record holds its
/// name as gone. What the room's file set on it and no save writes is its
/// prefab's after a load, and its
/// [`SpriteVariants`](crate::components::SpriteVariants) pick again. Live
/// references to it stand.
///
/// # Errors
///
/// [`TakeError::NotLoaded`] for an area the World has not loaded, whose
/// kept record it would be missing from; as [`take_entity`] for a World
/// without save state, a dead or unsaved entity, a kept identity and a named
/// entity that is no room's object; [`TakeError::NoId`] once the run's IDs
/// ran out. Nothing changes on an error. A command waiting in the World's
/// buffer refuses nothing: the entity stays, and takes it at the flush.
pub fn move_entity(
    world: &mut World,
    entity: Entity,
    area: Option<&str>,
) -> Result<Moved, TakeError> {
    let Some(state) = world.get_resource::<SaveState>() else {
        return Err(TakeError::NoSaveState);
    };
    if !world.is_alive(entity) {
        return Err(TakeError::Dead);
    }
    let Some(was) = world.get::<Saved>(entity).cloned() else {
        return Err(TakeError::Unsaved);
    };
    if let Some(area) = area.filter(|area| !state.is_loaded(area)) {
        return Err(TakeError::NotLoaded {
            area: area.to_owned(),
        });
    }
    let old = was.id;
    if was.area.as_deref() == area {
        return Ok(Moved {
            entity,
            id: old,
            was,
        });
    }
    let prefab = match (&was.prefab, state.named.get(&old)) {
        (Some(prefab), _) => prefab.clone(),
        (None, None) => return Err(TakeError::Kept { id: old }),
        (None, Some(named)) => named
            .area
            .as_deref()
            .and_then(|room| world.get_resource::<TilemapRegistry>()?.get(room))
            .into_iter()
            .flat_map(|map| &map.object_layers)
            .flat_map(|layer| &layer.objects)
            .find(|object| object.name == named.name)
            .map(|object| object.class.clone())
            .ok_or_else(|| TakeError::Named {
                name: named.name.clone(),
            })?,
    };
    // A name's ID is its area's: the name's next holder takes it.
    let state = world.resource_mut::<SaveState>();
    let id = if old.is_authored() {
        let id = state.take_id().ok_or(TakeError::NoId)?;
        if let Some(named) = state.named.get_mut(&old)
            && named.entity == entity
        {
            named.entity = Entity::PLACEHOLDER;
        }
        rekey(state, old, id);
        id
    } else {
        old
    };
    world.insert(
        entity,
        Saved {
            id,
            area: area.map(str::to_owned),
            prefab: Some(prefab),
        },
    );
    if id != old {
        super::id::pick_variant(world, entity, id);
    }
    Ok(Moved { entity, id, was })
}

/// Undoes `moved`, for a journey that failed: its entity is again the
/// area's it was of, and a room's object bears its name, so a capture writes
/// what changed of it over its room's spawn as before. The run's ID an
/// object took stays spent, since no ID is given twice.
///
/// False, changing nothing, when the entity is not alive or bears another
/// ID than the move left it, when its area is not loaded, or when its area
/// has no such name or another live entity holds it.
pub fn move_back(world: &mut World, moved: &Moved) -> bool {
    let Moved { entity, id, was } = moved;
    let (Some(now), Some(state)) = (
        world.get::<Saved>(*entity).map(|saved| saved.id),
        world.get_resource::<SaveState>(),
    ) else {
        return false;
    };
    let loaded = |area: &String| state.is_loaded(area);
    let free = !was.id.is_authored()
        || state.named.get(&was.id).is_some_and(|named| {
            let held = named.entity != *entity && world.is_alive(named.entity);
            named.area == was.area && !held
        });
    if now != *id || !free || !was.area.as_ref().is_none_or(loaded) {
        return false;
    }
    let state = world.resource_mut::<SaveState>();
    // One that took a named object's place, a prefab of its own under the
    // name's ID, never bore the name.
    if was.prefab.is_none()
        && let Some(named) = state.named.get_mut(&was.id)
    {
        named.entity = *entity;
    }
    rekey(state, now, was.id);
    world.insert(*entity, was.clone());
    if was.id != now {
        super::id::pick_variant(world, *entity, was.id);
    }
    true
}

/// Hands the references the holder `old` waits on to `new`.
fn rekey(state: &mut SaveState, old: SaveId, new: SaveId) {
    for pending in &mut state.pending {
        if pending.holder == Some(old) {
            pending.holder = Some(new);
        }
    }
}

/// Why [`restore_world`] refused a save; the World is as it was.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum RestoreError {
    /// A format this build does not read.
    #[error("world save format {found}; this build reads formats {OLDEST_FORMAT} to {FORMAT}")]
    Format {
        /// The format it names.
        found: u32,
    },
    /// The run's counter at or past the authored IDs.
    #[error("world save's next ID {next_id} reaches the authored IDs")]
    NextId {
        /// The counter it holds.
        next_id: u64,
    },
    /// A value saved at a version newer than the registry's.
    #[error("saved {kind} `{name}` is version {saved}, newer than this build's {current}")]
    NewerVersion {
        /// `component` or `resource`.
        kind: &'static str,
        /// Its name.
        name: String,
        /// The version saved.
        saved: u32,
        /// The registry's.
        current: u32,
    },
    /// A migration step failed.
    #[error("{what} failed to migrate: {message}")]
    Migration {
        /// The value.
        what: String,
        /// Why.
        message: String,
    },
    /// A value does not fit its type.
    #[error("{what} does not load: {message}")]
    Value {
        /// The value.
        what: String,
        /// Why.
        message: String,
    },
    /// A spawn's prefab failed to prepare.
    #[error("{what}: {message}")]
    Prefab {
        /// The spawn.
        what: String,
        /// Why.
        message: String,
    },
    /// [`put_entity`]'s area is not loaded (8.1's third plan).
    #[error("area `{area}` is not loaded")]
    NotLoaded {
        /// The area.
        area: String,
    },
    /// [`put_entity`]'s save ID is held by a live entity (8.1's third
    /// plan).
    #[error("save ID {} is held by a live entity", .id.0)]
    Duplicate {
        /// The save ID.
        id: SaveId,
    },
    /// A generated area whose generation the World's room no longer has,
    /// which its generator did not migrate (or the World lacks it).
    #[error(
        "area `{area}` was generated by {saved}, and the World's by {}; its generator did not migrate it",
        now_text(.now.as_deref())
    )]
    Generation {
        /// The area.
        area: String,
        /// The generation the save names.
        saved: Box<Generation>,
        /// The World's: its room's, or that of the saved generator, seed and
        /// prefix; `None` for an authored room or none.
        now: Option<Box<Generation>>,
    },
}

/// A [`RestoreError::Generation`]'s World side.
fn now_text(now: Option<&Generation>) -> String {
    now.map_or_else(|| "none".to_owned(), ToString::to_string)
}

/// What [`restore_world`] dropped: a line each for a component name the
/// registry lacks, a prefab the manifest lacks, a named record whose entity
/// the level no longer has, and a reference that did not resolve.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct RestoreReport {
    /// One line per dropped item.
    pub dropped: Vec<String>,
}

impl RestoreReport {
    /// Whether nothing was dropped.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.dropped.is_empty()
    }
}

/// Captures the World: each saved entity's registered components (a named
/// one's as changes over its fresh spawn, a run's spawn in full), its
/// references by save ID, the named entities gone since their naming, each
/// loaded area's tiles, each registered resource whole, the run's counter,
/// and each area kept while the World has not loaded it, with the
/// references waiting on one. A World with no save state captures its
/// resources alone.
///
/// Sixteen or more spawns of one area, one prefab and one set of saved
/// components are written as a table (format 2): a row a spawn, for each
/// that holds the references and the layout of the group's lowest ID; any
/// other spawn is a record. Which spawns join rests on what the World
/// holds, so a World restored into other entities captures the same bytes,
/// and [`expand_tables`](super::expand_tables) writes the tables back as
/// records.
///
/// # Errors
///
/// [`CaptureError::Queued`] while the World's command buffer holds
/// commands, since a queued spawn's cost is already paid;
/// [`CaptureError::Loading`] while a room loads in slices;
/// [`CaptureError::Serialize`] when a value's own `Serialize` fails.
pub fn capture_world(world: &World) -> Result<WorldSave, CaptureError> {
    capture(world, SpawnWalk::ByArchetype, None)
}

/// How a capture reads the run's spawns.
#[derive(Clone, Copy)]
enum SpawnWalk {
    /// An archetype at a time ([`capture_spawns`]).
    ByArchetype,
    /// Tests: every registered component asked of every spawn, the walk as
    /// it stood ([`capture_spawns_asking_every_component`]).
    #[cfg(test)]
    EveryComponent,
}

/// Tests: [`capture_world`] with the spawns read as they were before the
/// walk by archetype, for comparing the two captures' bytes.
#[cfg(test)]
pub(crate) fn capture_world_asking_every_component(
    world: &World,
) -> Result<WorldSave, CaptureError> {
    capture(world, SpawnWalk::EveryComponent, None)
}

/// A capture; with `only`, of that one area alone (an unload's record): its
/// named entities, its run's spawns and its tiles, and no other area, no
/// kept record and no resource, so `only: None` writes `capture_world`'s
/// bytes.
fn capture(
    world: &World,
    spawns: SpawnWalk,
    only: Option<&str>,
) -> Result<WorldSave, CaptureError> {
    if let Some(buffer) = world.get_resource::<CommandBuffer>()
        && !buffer.is_empty()
    {
        return Err(CaptureError::Queued {
            commands: buffer.len(),
        });
    }
    let empty = SaveRegistry::new();
    let registry = world.get_resource::<SaveRegistry>().unwrap_or(&empty);
    let no_state = SaveState::default();
    let state = world.get_resource::<SaveState>().unwrap_or(&no_state);
    let loading = match only {
        None => state.loading.iter().next(),
        Some(area) => state.loading.get(area),
    };
    if let Some(area) = loading {
        return Err(CaptureError::Loading { area: area.clone() });
    }
    let wanted = |area: Option<&str>| only.is_none_or(|only| area == Some(only));
    let ids = |entity: Entity| world.get::<Saved>(entity).map(|saved| saved.id);
    let by_id = saved_entities(world);
    let mut waiting = waiting_refs(world, registry, state, &by_id);
    let mut capture = Capture {
        global: AreaSave::default(),
        areas: BTreeMap::new(),
        dropped: 0,
    };

    let rooms = world.get_resource::<RoomRegistry>();
    let mut generated = BTreeMap::new();
    for (area, maps) in &state.loaded {
        if !wanted(Some(area)) {
            continue;
        }
        capture.areas.entry(area.clone()).or_default().tiles = capture_tiles(world, maps.iter());
        if let Some(generation) = rooms.and_then(|rooms| rooms.generation(area)) {
            generated.insert(area.clone(), generation.clone());
        }
    }
    for (&id, named) in &state.named {
        if !wanted(named.area.as_deref()) {
            continue;
        }
        let alive = by_id.get(&id) == Some(&named.entity);
        let area = capture.area(named.area.as_deref());
        if !alive {
            area.gone.push(named.name.clone());
            continue;
        }
        let mut record = NamedRecord::default();
        let at = Holder::Entity(named.entity);
        for (name, entry) in &registry.components.entries {
            let current = entry
                .saved
                .to_value(world, at)
                .transpose()
                .map_err(|err| serialize_error(&named.name, name, &err))?;
            match (current, named.baseline.get(name)) {
                (Some(value), Some(base)) => {
                    if let Some(patch) = diff(base, &value) {
                        record.components.insert(name.clone(), patch);
                    }
                }
                (Some(value), None) => {
                    record.components.insert(name.clone(), value);
                }
                (None, Some(_)) => record.removed.push(name.clone()),
                (None, None) => {}
            }
            if let Some((refs, dropped)) = entry.saved.save_refs(world, at, &ids) {
                capture.dropped += dropped;
                if !refs.is_empty() {
                    record.refs.insert(name.clone(), refs);
                }
            }
        }
        add_refs(&mut record.refs, waiting.remove(&Some(id)));
        if !record.is_empty() {
            let area = capture.area(named.area.as_deref());
            area.named.insert(named.name.clone(), record);
        }
    }

    match spawns {
        SpawnWalk::ByArchetype => {
            capture_spawns(world, registry, &ids, &wanted, &mut waiting, &mut capture)?;
        }
        #[cfg(test)]
        SpawnWalk::EveryComponent => capture_spawns_asking_every_component(
            world,
            registry,
            &ids,
            &mut waiting,
            &mut capture,
        )?,
    }
    capture.global.spawns.sort_by(SpawnEntry::order);
    for area in capture.areas.values_mut() {
        area.spawns.sort_by(SpawnEntry::order);
    }
    if only.is_some() {
        return Ok(WorldSave {
            format: FORMAT,
            next_id: state.next_id,
            versions: Versions::default(),
            global: capture.global,
            areas: capture.areas,
            resources: BTreeMap::new(),
            resource_refs: BTreeMap::new(),
            generated,
            dropped_refs: capture.dropped,
        });
    }
    let kept_generations = world.get_resource::<KeptGenerations>();
    for (name, area) in &state.kept {
        if !state.loaded.contains_key(name) {
            capture.areas.insert(name.clone(), area.clone());
            if let Some(generation) = kept_generations.and_then(|kept| kept.0.get(name)) {
                generated.insert(name.clone(), generation.clone());
            }
        }
    }

    let mut resources = BTreeMap::new();
    let mut resource_refs = BTreeMap::new();
    for (name, entry) in &registry.resources.entries {
        if let Some(value) = entry.saved.to_value(world, Holder::Resource) {
            let value = value.map_err(|err| CaptureError::Serialize {
                what: format!("resource `{name}`"),
                message: err.to_string(),
            })?;
            resources.insert(name.clone(), value);
        }
        if let Some((refs, dropped)) = entry.saved.save_refs(world, Holder::Resource, &ids) {
            capture.dropped += dropped;
            if !refs.is_empty() {
                resource_refs.insert(name.clone(), refs);
            }
        }
    }
    add_refs(&mut resource_refs, waiting.remove(&None));

    Ok(WorldSave {
        format: FORMAT,
        next_id: state.next_id,
        versions: Versions {
            components: versions(&registry.components.entries),
            resources: versions(&registry.resources.entries),
        },
        global: capture.global,
        areas: capture.areas,
        resources,
        resource_refs,
        generated,
        dropped_refs: capture.dropped,
    })
}

/// A capture's records as it builds them.
struct Capture {
    global: AreaSave,
    areas: BTreeMap<String, AreaSave>,
    dropped: usize,
}

impl Capture {
    /// The record of `area`, the global one for `None`, made when the
    /// capture has none yet: its name is cloned only then.
    fn area(&mut self, area: Option<&str>) -> &mut AreaSave {
        let Some(area) = area else {
            return &mut self.global;
        };
        if !self.areas.contains_key(area) {
            self.areas.insert(area.to_owned(), AreaSave::default());
        }
        self.areas
            .get_mut(area)
            .expect("the area's record was found or just made")
    }

    /// Tests: [`Self::area`] as it stood, the name cloned at every call.
    #[cfg(test)]
    fn area_cloning_its_name(&mut self, area: Option<&str>) -> &mut AreaSave {
        match area {
            None => &mut self.global,
            Some(area) => self.areas.entry(area.to_owned()).or_default(),
        }
    }
}

/// The references waiting on a holder, as a capture adds them to its
/// record: nothing is looked up while none wait.
type Waiting = HashMap<Option<SaveId>, BTreeMap<String, Refs>>;

/// A group of the run's spawns: one area, one prefab and one set of saved
/// components.
struct Group<'w> {
    area: Option<&'w str>,
    prefab: &'w str,
    /// The spawns it holds.
    count: usize,
    /// Its lowest ID and that spawn's entity: the spawn a table opens on.
    lowest: (SaveId, Entity),
    /// Its table, once it holds [`TABLE_MIN`] spawns and its lowest-ID
    /// spawn gave a layout.
    table: Option<Building>,
}

/// A table as a capture fills it.
struct Building {
    table: SpawnTable,
    /// Each column's layout as the first row serialized, which each later
    /// row is held to.
    layouts: Vec<Vec<Token>>,
}

#[cfg(test)]
thread_local! {
    /// Tests: the tables a capture opened and the spawns whose components
    /// it serialized, each time it did, on this thread.
    pub(crate) static CAPTURE_COUNTS: std::cell::Cell<(usize, usize)> =
        const { std::cell::Cell::new((0, 0)) };
}

/// Tests: counts a table opened or a spawn's components serialized.
#[cfg(test)]
fn count_capture(tables: usize, spawns: usize) {
    CAPTURE_COUNTS.with(|counts| {
        let (opened, serialized) = counts.get();
        counts.set((opened + tables, serialized + spawns));
    });
}

/// A spawn's references as a capture writes them: each held component's
/// own, then those waiting on the spawn.
fn spawn_refs(
    world: &World,
    held: &[(&String, &Entry)],
    (id, at): (SaveId, Holder),
    ids: &dyn Fn(Entity) -> Option<SaveId>,
    waiting: &mut Waiting,
    dropped: &mut usize,
) -> BTreeMap<String, Refs> {
    let mut all = BTreeMap::new();
    for &(name, entry) in held {
        if let Some((refs, lost)) = entry.saved.save_refs(world, at, ids) {
            *dropped += lost;
            if !refs.is_empty() {
                all.insert(name.clone(), refs);
            }
        }
    }
    if !waiting.is_empty() {
        add_refs(&mut all, waiting.remove(&Some(id)));
    }
    all
}

/// One spawn's leaves onto `building`'s cells, held to its layouts, or
/// recorded as them for its first row. False, with the cells as they were,
/// when the spawn does not fit: a component whose form gives another
/// layout, or one that fails to serialize.
fn push_row(
    world: &World,
    held: &[(&String, &Entry)],
    at: Holder,
    building: &mut Building,
    first: bool,
) -> bool {
    #[cfg(test)]
    count_capture(0, 1);
    let start = building.table.cells.len();
    for (&(_, entry), layout) in held.iter().zip(&mut building.layouts) {
        let mut cells = Cells {
            leaves: &mut building.table.cells,
            layout,
            cursor: (!first).then_some(0),
        };
        let wrote = entry.saved.to_leaves(world, at, &mut cells);
        if !matches!(wrote, Some(Ok(()))) || !cells.fits() {
            building.table.cells.truncate(start);
            return false;
        }
    }
    true
}

/// The run's spawns, each pushed onto its area's list: the saved entities
/// an archetype at a time, each registered component asked once an
/// archetype whether its rows hold it, so a spawn reads its own components
/// alone, in the registry's order.
///
/// A first walk reads no value: it counts each group of one area, one
/// prefab and one set of saved components, and finds the group's lowest ID.
/// A group of [`TABLE_MIN`] or more opens a table on that spawn, whose
/// leaves fix each column's layout and whose references are the table's.
/// In the second walk a spawn of the group joins the table when its
/// references equal the table's and its cells fit the layout; any other
/// spawn is a record, the one a walk that asks every component of every
/// spawn writes. A table left under [`TABLE_MIN`] rows goes back to
/// records. So a spawn's place rests on what the World holds, never on the
/// order its archetypes or rows are walked in.
fn capture_spawns(
    world: &World,
    registry: &SaveRegistry,
    ids: &dyn Fn(Entity) -> Option<SaveId>,
    wanted: &dyn Fn(Option<&str>) -> bool,
    waiting: &mut Waiting,
    capture: &mut Capture,
) -> Result<(), CaptureError> {
    let archetypes: Vec<_> = world.query_slices::<(Entity, &Saved)>().collect();

    // The first walk: each archetype's set of saved components, and each
    // spawn's group, found by the last spawn's, then by a map.
    let mut sets: Vec<Vec<(&String, &Entry)>> = Vec::new();
    let mut set_of: Vec<usize> = Vec::with_capacity(archetypes.len());
    let mut groups: Vec<Group> = Vec::new();
    let mut group_of: HashMap<(Option<&str>, &str, usize), usize> = HashMap::new();
    let mut spawn_groups: Vec<usize> =
        Vec::with_capacity(archetypes.iter().map(|(rows, _)| rows).sum());
    let mut held: Vec<(&String, &Entry)> = Vec::new();
    for (_, (entities, saveds)) in &archetypes {
        // Every row of an archetype holds the same components.
        let first = Holder::Entity(entities[0]);
        held.clear();
        held.extend(
            registry
                .components
                .entries
                .iter()
                .filter(|(_, entry)| entry.saved.has(world, first)),
        );
        let same = |set: &Vec<(&String, &Entry)>| {
            set.len() == held.len()
                && set
                    .iter()
                    .zip(&held)
                    .all(|((a, _), (b, _))| std::ptr::eq(*a, *b))
        };
        let set = sets.iter().position(same).unwrap_or_else(|| {
            sets.push(held.clone());
            sets.len() - 1
        });
        set_of.push(set);
        let mut last: Option<usize> = None;
        for (&entity, saved) in entities.iter().zip(saveds.iter()) {
            let Some(prefab) = &saved.prefab else {
                continue;
            };
            let area = saved.area.as_deref();
            if !wanted(area) {
                continue;
            }
            let group = match last {
                Some(group) if groups[group].prefab == prefab && groups[group].area == area => {
                    group
                }
                _ => *group_of.entry((area, prefab, set)).or_insert_with(|| {
                    groups.push(Group {
                        area,
                        prefab,
                        count: 0,
                        lowest: (saved.id, entity),
                        table: None,
                    });
                    groups.len() - 1
                }),
            };
            last = Some(group);
            let found = &mut groups[group];
            found.count += 1;
            if saved.id < found.lowest.0 {
                found.lowest = (saved.id, entity);
            }
            spawn_groups.push(group);
        }
    }

    // Each group of enough spawns opens its table on its lowest ID. A spawn
    // that gives no layout opens none, and is reported, if it fails, where
    // the second walk meets it.
    for (&(_, _, set), &group) in &group_of {
        let group = &mut groups[group];
        if group.count < TABLE_MIN {
            continue;
        }
        let held = &sets[set];
        let (id, entity) = group.lowest;
        let at = Holder::Entity(entity);
        let mut building = Building {
            table: SpawnTable {
                prefab: group.prefab.to_owned(),
                columns: Vec::new(),
                refs: BTreeMap::new(),
                ids: Vec::new(),
                cells: Vec::new(),
                width: 0,
            },
            layouts: vec![Vec::new(); held.len()],
        };
        if !push_row(world, held, at, &mut building, true) {
            continue;
        }
        let shapes: Option<Vec<Shape>> = building
            .layouts
            .iter()
            .map(|layout| Shape::from_tokens(layout))
            .collect();
        let Some(shapes) = shapes else {
            continue;
        };
        #[cfg(test)]
        count_capture(1, 0);
        let table = &mut building.table;
        table.columns = held
            .iter()
            .zip(shapes)
            .map(|((name, _), shape)| ((*name).clone(), shape))
            .collect();
        table.width = table.cells.len();
        table.cells.reserve(table.width * (group.count - 1));
        table.ids.reserve(group.count);
        table.ids.push(id);
        table.refs = spawn_refs(world, held, (id, at), ids, waiting, &mut capture.dropped);
        group.table = Some(building);
    }

    // The second walk: a row for each spawn that fits its group's table, a
    // record for every other.
    let mut spawn_groups = spawn_groups.into_iter();
    for ((_, (entities, saveds)), &set) in archetypes.iter().zip(&set_of) {
        let held = &sets[set];
        for (&entity, saved) in entities.iter().zip(saveds.iter()) {
            let Some(prefab) = &saved.prefab else {
                continue;
            };
            if !wanted(saved.area.as_deref()) {
                continue;
            }
            let group = spawn_groups.next().expect("the first walk met each spawn");
            let at = Holder::Entity(entity);
            let mut refs = None;
            if let Some(building) = &mut groups[group].table {
                if saved.id == building.table.ids[0] {
                    continue;
                }
                let own = spawn_refs(
                    world,
                    held,
                    (saved.id, at),
                    ids,
                    waiting,
                    &mut capture.dropped,
                );
                if own == building.table.refs && push_row(world, held, at, building, false) {
                    building.table.ids.push(saved.id);
                    continue;
                }
                refs = Some(own);
            }
            #[cfg(test)]
            count_capture(0, 1);
            let mut record = SpawnRecord {
                id: saved.id,
                prefab: prefab.clone(),
                components: BTreeMap::new(),
                refs: BTreeMap::new(),
            };
            let read_refs = refs.is_none();
            for &(name, entry) in held {
                if let Some(value) = entry.saved.to_value(world, at) {
                    let value = value.map_err(|err| {
                        serialize_error(&format!("spawn {}", saved.id.0), name, &err)
                    })?;
                    record.components.insert(name.clone(), value);
                }
                if read_refs && let Some((refs, dropped)) = entry.saved.save_refs(world, at, ids) {
                    capture.dropped += dropped;
                    if !refs.is_empty() {
                        record.refs.insert(name.clone(), refs);
                    }
                }
            }
            match refs {
                Some(refs) => record.refs = refs,
                None if !waiting.is_empty() => {
                    add_refs(&mut record.refs, waiting.remove(&Some(saved.id)));
                }
                None => {}
            }
            capture
                .area(saved.area.as_deref())
                .spawns
                .push(SpawnEntry::Record(record));
        }
    }

    // A table that kept its rows joins its area's spawns, its rows by ID;
    // one left under the floor goes back to the records it stands for.
    for group in groups {
        let Some(Building { mut table, .. }) = group.table else {
            continue;
        };
        let spawns = &mut capture.area(group.area).spawns;
        if table.ids.len() < TABLE_MIN {
            spawns.extend(table.records().map(SpawnEntry::Record));
        } else {
            table.sort_rows();
            spawns.push(SpawnEntry::Table(Box::new(table)));
        }
    }
    Ok(())
}

/// Tests: [`capture_spawns`] as it stood: every registered component asked
/// of every spawn by a keyed read, the error's label built for each, the
/// waiting references looked up for each and the area's name cloned for
/// each.
#[cfg(test)]
fn capture_spawns_asking_every_component(
    world: &World,
    registry: &SaveRegistry,
    ids: &dyn Fn(Entity) -> Option<SaveId>,
    waiting: &mut Waiting,
    capture: &mut Capture,
) -> Result<(), CaptureError> {
    for (entity, saved) in world.query::<(Entity, &Saved)>() {
        let Some(prefab) = &saved.prefab else {
            continue;
        };
        let at = Holder::Entity(entity);
        let mut record = SpawnRecord {
            id: saved.id,
            prefab: prefab.clone(),
            components: BTreeMap::new(),
            refs: BTreeMap::new(),
        };
        for (name, entry) in &registry.components.entries {
            let what = format!("spawn {}", saved.id.0);
            if let Some(value) = entry.saved.to_value(world, at) {
                let value = value.map_err(|err| serialize_error(&what, name, &err))?;
                record.components.insert(name.clone(), value);
            }
            if let Some((refs, dropped)) = entry.saved.save_refs(world, at, ids) {
                capture.dropped += dropped;
                if !refs.is_empty() {
                    record.refs.insert(name.clone(), refs);
                }
            }
        }
        add_refs(&mut record.refs, waiting.remove(&Some(saved.id)));
        capture
            .area_cloning_its_name(saved.area.as_deref())
            .spawns
            .push(SpawnEntry::Record(record));
    }
    Ok(())
}

/// Each live saved entity by its ID.
fn saved_entities(world: &World) -> HashMap<SaveId, Entity> {
    world
        .query::<(Entity, &Saved)>()
        .map(|(entity, saved)| (saved.id, entity))
        .collect()
}

/// The references waiting on an area that still hang on a key their
/// holder has, by holder (`None` for a resource), as a capture writes them.
fn waiting_refs(
    world: &World,
    registry: &SaveRegistry,
    state: &SaveState,
    by_id: &HashMap<SaveId, Entity>,
) -> Waiting {
    let mut waiting = Waiting::new();
    for pending in &state.pending {
        let Some((holder, entry)) = holder_of(registry, by_id, pending) else {
            continue;
        };
        if !entry
            .saved
            .keys(world, holder)
            .is_some_and(|keys| keys.contains(&pending.key))
        {
            continue;
        }
        waiting
            .entry(pending.holder)
            .or_default()
            .entry(pending.component.clone())
            .or_default()
            .entry(pending.key.clone())
            .or_default()
            .extend(pending.ids.iter().copied());
    }
    waiting
}

/// A pending reference's holder and its registration, while it lives.
fn holder_of<'a>(
    registry: &'a SaveRegistry,
    by_id: &HashMap<SaveId, Entity>,
    pending: &PendingRef,
) -> Option<(Holder, &'a Entry)> {
    match pending.holder {
        Some(id) => Some((
            Holder::Entity(*by_id.get(&id)?),
            registry.components.entries.get(&pending.component)?,
        )),
        None => Some((
            Holder::Resource,
            registry.resources.entries.get(&pending.component)?,
        )),
    }
}

fn add_refs(into: &mut BTreeMap<String, Refs>, extra: Option<BTreeMap<String, Refs>>) {
    for (component, refs) in extra.into_iter().flatten() {
        let held = into.entry(component).or_default();
        for (key, ids) in refs {
            held.entry(key).or_default().extend(ids);
        }
    }
}

fn versions(entries: &BTreeMap<String, Entry>) -> BTreeMap<String, u32> {
    entries
        .iter()
        .map(|(name, entry)| (name.clone(), entry.version))
        .collect()
}

fn serialize_error(what: &str, component: &str, err: &serde_json::Error) -> CaptureError {
    CaptureError::Serialize {
        what: format!("`{what}`'s `{component}`"),
        message: err.to_string(),
    }
}

/// Restores `save` into a World the game has spawned as a new run, its
/// entities named and its areas loaded: each loaded area's maps go back as
/// inserted with the save's edits and damage written; its named entities
/// take their changes over the fresh spawn (a body's moved position through
/// [`teleport`](crate::physics::teleport)), the gone despawn, each run's
/// spawn comes back from its prefab with a clone of `with` (a state's
/// marker, as a prefab spawn's `with`), its saved components and its ID,
/// the resources are replaced and the counter set; a World that named
/// nothing gains save state only when the save names something. Each area
/// the World has not loaded is kept, migrated to the registry's versions, for
/// [`enter_area`](super::enter_area) and the next capture. Then a second
/// pass resolves the references by save ID, once every entity exists; one
/// into a kept area waits for it, so a key split between a loaded area and
/// a kept one loads in two calls, each in saved order. Last, each moving body it placed that
/// overlaps a solid goes to its [`free_spot`](crate::physics::free_spot).
///
/// A generated area (redo 7.12), loaded or not, is matched first against
/// the World's generation: its room's, or, with no room of its ID, the one
/// of its generator, seed and prefix ([`regenerate`]). Equal, it restores as
/// any area; otherwise its components migrate to the registry's versions,
/// its generator's [`migrate`](crate::assets::RoomGenerator::migrate)
/// rewrites the record for the World's generation, and a refusal or a
/// generator the World lacks refuses the restore
/// ([`RestoreError::Generation`]). An area whose save names no generation
/// restores as before, since names decide (`D-230`).
///
/// Once it has applied, it runs the hooks [`on_restore`] registered.
///
/// It checks everything first, as [`check_world`], and changes nothing on
/// an error: the format, each version, each value migrated a step at a
/// time and merged, each spawn's prefab prepared, each tile against its
/// map. A component
/// name the registry lacks, a prefab the manifest lacks, a named record
/// whose entity the level no longer has and a tile edit past its map's
/// layers or cells, on a layer whose name changed or naming a sprite its
/// tileset lacks are dropped, a line each in the report, so a save outlives
/// a content change.
///
/// # Errors
///
/// [`RestoreError`], with the World as it was.
pub fn restore_world<B: Bundle + Clone>(
    world: &mut World,
    save: &WorldSave,
    with: &B,
) -> Result<RestoreReport, RestoreError> {
    let Checked {
        registry,
        plan,
        kept,
        kept_generations,
        mut report,
    } = check_save(world, save)?;

    // Checked: from here every change applies. A save from a floored World
    // (redo 8.13) saves `floor` and `climb` here too, so they load into a
    // World that never had a `Floors` table and the next capture keeps
    // them.
    if crate::floors::names_floors(save.versions.components.keys()) {
        crate::floors::register_saved(world);
    }
    // A World that named nothing gains save state only from a save that
    // names something (D-230).
    if !world.has_resource::<SaveState>() && names_anything(save, &kept) {
        world.insert_resource(SaveState::default());
    }
    let holders = apply(world, &registry, plan, with);
    let placed: Vec<Entity> = holders.iter().map(|&(entity, _)| entity).collect();
    if let Some(state) = world.get_resource_mut::<SaveState>() {
        state.next_id = save.next_id;
        state.kept = kept;
        state.pending.clear();
    }
    if !kept_generations.is_empty() {
        world.insert_resource(KeptGenerations(kept_generations));
    } else if world.has_resource::<KeptGenerations>() {
        world.remove_resource::<KeptGenerations>();
    }
    resolve_all(world, &registry, holders, &save.resource_refs, &mut report);
    // Each body on its floor's layers before it settles, so `free_spot`
    // reads the solids of its own floor; a floor the World's table lacks
    // goes to 0, a line in the report (redo 8.13).
    crate::floors::restore_pass(world, &placed, &mut report.dropped);
    settle(world, &placed, &mut report);
    run_restore_hooks(world);
    Ok(report)
}

/// The hooks [`restore_world`] runs once a restore has applied, a World
/// resource [`on_restore`] inserts: each name's hook, in registration
/// order.
#[derive(Debug, Default)]
pub(crate) struct RestoreHooks(Vec<(String, RestoreHook)>);

/// A hook [`on_restore`] registers.
type RestoreHook = fn(&mut World);

/// Registers `hook` to run each time [`restore_world`] has applied a save,
/// after every other change, in registration order; a failed restore runs
/// none (redo 8.1). A second registration under `name` replaces the first
/// in its place. It is for state kept outside saves that a restore makes
/// stale: the kit's plugins register one that ends a running conversation
/// and one that clears the barks, since a restore leaves every unsaved
/// resource as it was.
pub fn on_restore(world: &mut World, name: &str, hook: fn(&mut World)) {
    if !world.has_resource::<RestoreHooks>() {
        world.insert_resource(RestoreHooks::default());
    }
    let hooks = &mut world.resource_mut::<RestoreHooks>().0;
    match hooks.iter_mut().find(|(known, _)| known == name) {
        Some((_, held)) => *held = hook,
        None => hooks.push((name.to_owned(), hook)),
    }
}

/// The hooks an area's unload and its entry run (8.1's third plan), a
/// World resource [`on_area_unload`] and [`on_area_load`] insert: each
/// name's hook, in registration order.
#[derive(Debug, Default)]
pub(crate) struct AreaHooks {
    unload: Vec<(String, AreaHook)>,
    load: Vec<(String, AreaHook)>,
}

/// A hook [`on_area_unload`] or [`on_area_load`] registers: the World and
/// the area's name.
type AreaHook = fn(&mut World, &str);

/// `hook` under `name` in `hooks`, replacing a hook of that name in its
/// place.
fn register_area_hook(hooks: &mut Vec<(String, AreaHook)>, name: &str, hook: AreaHook) {
    match hooks.iter_mut().find(|(known, _)| known == name) {
        Some((_, held)) => *held = hook,
        None => hooks.push((name.to_owned(), hook)),
    }
}

/// Registers `hook` to run at each area's unload
/// ([`World::unload_room`](crate::World::unload_room)), before its record
/// is captured, in registration order, with the area's name (8.1's third
/// plan). A second registration under `name` replaces the first in its
/// place. A hook may take entities out of the area or change them, since
/// the capture writes what it leaves; it may not queue commands, which
/// fails the unload with the room still loaded.
pub fn on_area_unload(world: &mut World, name: &str, hook: fn(&mut World, &str)) {
    if !world.has_resource::<AreaHooks>() {
        world.insert_resource(AreaHooks::default());
    }
    register_area_hook(&mut world.resource_mut::<AreaHooks>().unload, name, hook);
}

/// Registers `hook` to run at the end of each [`enter_area`](super::enter_area),
/// once the area's kept record has applied and the references waiting on
/// it resolved, with or without a record, in registration order, with the
/// area's name (8.1's third plan). Not after [`restore_world`], whose
/// [`on_restore`] hooks serve. A second registration under `name` replaces
/// the first in its place.
pub fn on_area_load(world: &mut World, name: &str, hook: fn(&mut World, &str)) {
    if !world.has_resource::<AreaHooks>() {
        world.insert_resource(AreaHooks::default());
    }
    register_area_hook(&mut world.resource_mut::<AreaHooks>().load, name, hook);
}

/// Runs the World's unload hooks, or its load hooks, on `area`, in order.
fn run_area_hooks(world: &mut World, unload: bool, area: &str) {
    let Some(hooks) = world.get_resource::<AreaHooks>() else {
        return;
    };
    let list = if unload { &hooks.unload } else { &hooks.load };
    let list: Vec<AreaHook> = list.iter().map(|&(_, hook)| hook).collect();
    for hook in list {
        hook(world, area);
    }
}

/// A live reference held outside an unloading area that names one of its
/// entities: the holder's value put again from its saved form, then its
/// references outside the area loaded again and those into it left waiting
/// by save ID.
struct Detach {
    holder: Holder,
    id: Option<SaveId>,
    entry: Entry,
    component: String,
    form: Value,
    outside: Refs,
    inside: Refs,
}

/// Unloads area `area`, its room's checks passed (`World::unload_room`):
/// refused while the command buffer holds commands; its unload hooks; its
/// record captured as [`capture_world`] writes one and kept, with its
/// generation; every live reference held outside it that names one of its
/// entities detached to wait for its entry; then `instance`, every live
/// entity named in it and every live saved entity it owns despawned, the
/// area out of the loaded ones and its names forgotten. Returns how many
/// entities it despawned. A capture or a detach that fails, after the hooks
/// ran, returns its error with the area still loaded and nothing detached
/// or despawned.
pub(crate) fn unload(
    world: &mut World,
    area: &str,
    instance: Option<Entity>,
) -> Result<usize, AreaError> {
    if let Some(buffer) = world.get_resource::<CommandBuffer>()
        && !buffer.is_empty()
    {
        return Err(AreaError::Queued {
            commands: buffer.len(),
        });
    }
    run_area_hooks(world, true, area);
    let mut save = capture(world, SpawnWalk::ByArchetype, Some(area)).map_err(|err| match err {
        CaptureError::Queued { commands } => AreaError::Queued { commands },
        other => AreaError::Capture(other),
    })?;
    let record = save.areas.remove(area).unwrap_or_default();
    let generation = save.generated.remove(area);
    let detaching = detach_plan(world, area).map_err(AreaError::Capture)?;

    // Checked: from here every change applies.
    let inside: HashSet<SaveId> = world
        .query::<&Saved>()
        .filter(|saved| saved.area.as_deref() == Some(area))
        .map(|saved| saved.id)
        .collect();
    let by_id = saved_entities(world);
    let mut waiting = Vec::new();
    for detach in detaching {
        let loaded = detach.entry.saved.put(world, detach.holder, detach.form);
        debug_assert!(loaded.is_ok(), "a captured form failed to load");
        let resolved: BTreeMap<String, Vec<Entity>> = detach
            .outside
            .into_iter()
            .map(|(key, ids)| {
                let entities = ids.iter().filter_map(|id| by_id.get(id).copied());
                (key, entities.collect())
            })
            .collect();
        detach
            .entry
            .saved
            .load_refs(world, detach.holder, &resolved);
        for (key, ids) in detach.inside {
            waiting.push(PendingRef {
                holder: detach.id,
                component: detach.component.clone(),
                key,
                ids,
            });
        }
    }
    let mut doomed: Vec<Entity> = instance.into_iter().collect();
    doomed.extend(
        world
            .query::<(Entity, &Saved)>()
            .filter(|(_, saved)| saved.area.as_deref() == Some(area))
            .map(|(entity, _)| entity),
    );
    if let Some(state) = world.get_resource::<SaveState>() {
        doomed.extend(
            state
                .named
                .values()
                .filter(|named| named.area.as_deref() == Some(area))
                .map(|named| named.entity),
        );
    }
    // A despawned entity is no longer alive, so one met twice counts once.
    let mut despawned = 0;
    for entity in doomed {
        if world.is_alive(entity) {
            world.despawn(entity);
            despawned += 1;
        }
    }
    if let Some(state) = world.get_resource_mut::<SaveState>() {
        state.loaded.remove(area);
        state
            .named
            .retain(|_, named| named.area.as_deref() != Some(area));
        // What waited on the area's own holders went into its record.
        state
            .pending
            .retain(|pending| pending.holder.is_none_or(|id| !inside.contains(&id)));
        state.pending.extend(waiting);
        state.kept.insert(area.to_owned(), record);
    }
    if let Some(generation) = generation {
        if !world.has_resource::<KeptGenerations>() {
            world.insert_resource(KeptGenerations::default());
        }
        world
            .resource_mut::<KeptGenerations>()
            .0
            .insert(area.to_owned(), generation);
    }
    Ok(despawned)
}

/// Each live reference held outside `area`, by a live saved entity's
/// registered component or a saved resource, that names one of `area`'s
/// saved entities, as [`unload`] detaches it.
fn detach_plan(world: &World, area: &str) -> Result<Vec<Detach>, CaptureError> {
    let inside: HashSet<SaveId> = world
        .query::<&Saved>()
        .filter(|saved| saved.area.as_deref() == Some(area))
        .map(|saved| saved.id)
        .collect();
    let mut plans = Vec::new();
    let Some(registry) = world.get_resource::<SaveRegistry>() else {
        return Ok(plans);
    };
    if inside.is_empty() {
        return Ok(plans);
    }
    let ids = |entity: Entity| world.get::<Saved>(entity).map(|saved| saved.id);
    let mut holders: Vec<(Holder, Option<SaveId>, &BTreeMap<String, Entry>)> = world
        .query::<(Entity, &Saved)>()
        .filter(|(_, saved)| saved.area.as_deref() != Some(area))
        .map(|(entity, saved)| {
            (
                Holder::Entity(entity),
                Some(saved.id),
                &registry.components.entries,
            )
        })
        .collect();
    holders.push((Holder::Resource, None, &registry.resources.entries));
    for (holder, id, entries) in holders {
        for (name, entry) in entries {
            if !entry.saved.has_refs() {
                continue;
            }
            let Some((refs, _)) = entry.saved.save_refs(world, holder, &ids) else {
                continue;
            };
            if !refs
                .values()
                .flatten()
                .any(|target| inside.contains(target))
            {
                continue;
            }
            let what = match id {
                Some(id) => format!("save ID {}'s `{name}`", id.0),
                None => format!("resource `{name}`"),
            };
            let form = match entry.saved.to_value(world, holder) {
                Some(Ok(form)) => form,
                Some(Err(err)) => {
                    return Err(CaptureError::Serialize {
                        what,
                        message: err.to_string(),
                    });
                }
                None => continue,
            };
            let (mut outside, mut into) = (Refs::new(), Refs::new());
            for (key, targets) in refs {
                for target in targets {
                    let side = if inside.contains(&target) {
                        &mut into
                    } else {
                        &mut outside
                    };
                    side.entry(key.clone()).or_default().push(target);
                }
            }
            plans.push(Detach {
                holder,
                id,
                entry: entry.clone(),
                component: name.clone(),
                form,
                outside,
                inside: into,
            });
        }
    }
    Ok(plans)
}

/// Runs the World's [`RestoreHooks`] in order.
fn run_restore_hooks(world: &mut World) {
    let Some(hooks) = world.get_resource::<RestoreHooks>() else {
        return;
    };
    let hooks: Vec<RestoreHook> = hooks.0.iter().map(|&(_, hook)| hook).collect();
    for hook in hooks {
        hook(world);
    }
}

/// [`restore_world`]'s checks alone: the format, the counter, each
/// version, each loaded area's records (each value migrated a step at a
/// time and merged, each spawn's prefab prepared, each tile against its
/// map), each kept area's and each resource's value. It changes no entity,
/// component, resource or save state, so a game that stages entities
/// before a restore checks first and stages only a save that passes;
/// preparing a spawn's prefab may intern its sprite names, as any spawn of
/// it would. The report holds the lines the restore would log.
///
/// # Errors
///
/// The [`RestoreError`] [`restore_world`] would return.
pub fn check_world(world: &mut World, save: &WorldSave) -> Result<RestoreReport, RestoreError> {
    check_save(world, save).map(|checked| checked.report)
}

/// What [`check_save`] found: the plan a restore applies.
struct Checked {
    registry: SaveRegistry,
    plan: Plan,
    kept: BTreeMap<String, AreaSave>,
    kept_generations: BTreeMap<String, Generation>,
    report: RestoreReport,
}

fn check_save(world: &mut World, save: &WorldSave) -> Result<Checked, RestoreError> {
    if !(OLDEST_FORMAT..=FORMAT).contains(&save.format) {
        return Err(RestoreError::Format { found: save.format });
    }
    if save.next_id >= AUTHORED {
        return Err(RestoreError::NextId {
            next_id: save.next_id,
        });
    }
    let mut registry = world
        .get_resource::<SaveRegistry>()
        .cloned()
        .unwrap_or_default();
    // A save from a floored World names `floor` and `climb`, which a World
    // registers only with a `Floors` table: checked as saved (redo 8.13).
    if crate::floors::names_floors(save.versions.components.keys()) {
        crate::floors::register_saved_in(&mut registry);
    }
    check_versions(
        "component",
        &save.versions.components,
        &registry.components.entries,
    )?;
    check_versions(
        "resource",
        &save.versions.resources,
        &registry.resources.entries,
    )?;

    let mut report = RestoreReport::default();
    let mut plan = Plan::default();
    let versions = &save.versions.components;
    plan_area(
        world,
        &registry,
        versions,
        None,
        &save.global,
        &mut plan,
        &mut report,
    )?;
    let mut kept = BTreeMap::new();
    let mut kept_generations = BTreeMap::new();
    let current = self::versions(&registry.components.entries);
    for (name, area) in &save.areas {
        let loaded = world
            .get_resource::<SaveState>()
            .is_some_and(|state| state.loaded.contains_key(name));
        // A generated area whose room's generation changed restores as its
        // generator migrates it, its components at the registry's versions.
        let (migrated, generation) = match save.generated.get(name) {
            None => (None, None),
            Some(saved) => match generation_now(world, name, saved) {
                Some(now) if now == *saved => (None, Some(now)),
                now => {
                    let record = migrate_generated(
                        world,
                        &registry,
                        versions,
                        (name, area),
                        saved,
                        now.as_ref(),
                        &mut report,
                    )?;
                    (Some(record), now)
                }
            },
        };
        let (area, at) = match &migrated {
            Some(migrated) => (migrated, &current),
            None => (area, versions),
        };
        if loaded {
            plan_area(
                world,
                &registry,
                at,
                Some(name),
                area,
                &mut plan,
                &mut report,
            )?;
        } else {
            let area = keep_area(&registry, at, name, area, &mut report)?;
            kept.insert(name.clone(), area);
            if let Some(generation) = generation {
                kept_generations.insert(name.clone(), generation);
            }
        }
    }
    for (name, value) in &save.resources {
        let Some(entry) = registry.resources.entries.get(name) else {
            report
                .dropped
                .push(format!("resource `{name}`: not a saved resource"));
            continue;
        };
        let what = format!("resource `{name}`");
        let saved = save.versions.resources.get(name).copied().unwrap_or(1);
        let value = migrate(entry, saved, value.clone(), &what)?;
        check(entry, &value, &what)?;
        plan.resources.push((entry.clone(), value));
    }
    Ok(Checked {
        registry,
        plan,
        kept,
        kept_generations,
        report,
    })
}

/// Whether `save` names something a World keeps save state for: a named
/// record, a gone name or a spawn in any area, an area the restore keeps,
/// or a counter above 0. A save of resources alone names nothing.
fn names_anything(save: &WorldSave, kept: &BTreeMap<String, AreaSave>) -> bool {
    let names = |area: &AreaSave| {
        !area.named.is_empty() || !area.gone.is_empty() || !area.spawns.is_empty()
    };
    save.next_id > 0 || !kept.is_empty() || names(&save.global) || save.areas.values().any(names)
}

/// The World's generation for saved generated area `area`: its room's
/// when one of that ID is registered (`None` for an authored room); else
/// the one of `saved`'s generator, seed and prefix, whose rooms no longer
/// include it; `None` when the World holds neither.
fn generation_now(world: &World, area: &str, saved: &Generation) -> Option<Generation> {
    let rooms = world.get_resource::<RoomRegistry>()?;
    if rooms.room(area).is_some() {
        return rooms.generation(area).cloned();
    }
    rooms
        .ids()
        .filter_map(|id| rooms.generation(id))
        .find(|now| {
            now.generator == saved.generator && now.seed == saved.seed && now.prefix == saved.prefix
        })
        .cloned()
}

/// Generated area `name`'s record for the World's generation `now`: its
/// components migrated to the registry's versions, as a kept area's are,
/// then rewritten by the saved generator's `migrate`.
fn migrate_generated(
    world: &World,
    registry: &SaveRegistry,
    versions: &BTreeMap<String, u32>,
    (name, area): (&str, &AreaSave),
    saved: &Generation,
    now: Option<&Generation>,
    report: &mut RestoreReport,
) -> Result<AreaSave, RestoreError> {
    let refused = || RestoreError::Generation {
        area: name.to_owned(),
        saved: Box::new(saved.clone()),
        now: now.cloned().map(Box::new),
    };
    let Some(generator) = world
        .get_resource::<RoomGenerators>()
        .and_then(|generators| generators.get(&saved.generator))
    else {
        return Err(refused());
    };
    // A generator's `migrate` reads records alone.
    let mut record = keep_area(registry, versions, name, area, report)?;
    record.spawns = expanded(&record.spawns);
    let what = format!("area `{name}`'s migrated record");
    let mut value = serde_json::to_value(&record).map_err(|err| RestoreError::Value {
        what: what.clone(),
        message: err.to_string(),
    })?;
    if !generator.migrate(saved, now, &mut value) {
        return Err(refused());
    }
    serde_json::from_value(value).map_err(|err| RestoreError::Value {
        what,
        message: err.to_string(),
    })
}

/// Registers every generation `save` names, one a distinct generator, seed
/// and prefix, so a game restores a generated run by `regenerate`, then
/// [`spawn_room`](World::spawn_room) for the rooms it shows, then
/// [`restore_world`], as for any area. Each generation runs at its saved
/// version when its generator still reproduces it and every saved template's
/// hash matches the template now, at the generator's current version
/// otherwise, and `restore_world` then matches the area's record against
/// the new one. A generation whose rooms the World already holds under an
/// equal record is skipped. All of them are prepared before any registers.
///
/// # Errors
///
/// [`GenerateError::UnknownGenerator`] for a generator the World lacks, a
/// room ID held ([`GenerateError::Taken`]), or the generation's own error;
/// nothing registers on an error.
pub fn regenerate(
    world: &mut World,
    save: &WorldSave,
) -> Result<Vec<GeneratedRooms>, GenerateError> {
    let mut groups: BTreeMap<(&str, u64, &str), &Generation> = BTreeMap::new();
    for generation in save.generated.values() {
        groups
            .entry((&generation.generator, generation.seed, &generation.prefix))
            .or_insert(generation);
    }
    let mut ids = BTreeSet::new();
    let mut prepared = Vec::with_capacity(groups.len());
    for saved in groups.into_values() {
        let Some(generation) = world.prepare_regeneration(saved)? else {
            continue;
        };
        if let Some(id) = generation.ids().find(|&id| !ids.insert(id.to_owned())) {
            return Err(GenerateError::Taken {
                room: id.to_owned(),
            });
        }
        prepared.push(generation);
    }
    Ok(prepared
        .into_iter()
        .map(|generation| world.register_generation(generation))
        .collect())
}

/// Applies area `level`'s kept record, once the game has spawned it, then
/// resolves the references waiting on an area, then runs the load hooks
/// ([`super::enter_area`]); a failed entry runs none.
pub(crate) fn enter<B: Bundle + Clone>(
    world: &mut World,
    level: &str,
    with: &B,
) -> Result<RestoreReport, RestoreError> {
    let report = enter_record(world, level, with)?;
    run_area_hooks(world, false, level);
    Ok(report)
}

/// [`enter`]'s record and references.
fn enter_record<B: Bundle + Clone>(
    world: &mut World,
    level: &str,
    with: &B,
) -> Result<RestoreReport, RestoreError> {
    let mut report = RestoreReport::default();
    let Some(record) = world
        .get_resource::<SaveState>()
        .map(|state| state.kept.get(level).cloned())
    else {
        return Ok(report);
    };
    let registry = world
        .get_resource::<SaveRegistry>()
        .cloned()
        .unwrap_or_default();
    let mut plan = Plan::default();
    if let Some(record) = &record {
        let versions = versions(&registry.components.entries);
        plan_area(
            world,
            &registry,
            &versions,
            Some(level),
            record,
            &mut plan,
            &mut report,
        )?;
    }

    // Checked: from here every change applies.
    let state = world.resource_mut::<SaveState>();
    state.kept.remove(level);
    let waiting = std::mem::take(&mut state.pending);
    if let Some(kept) = world.get_resource_mut::<KeptGenerations>() {
        kept.0.remove(level);
    }
    let holders = apply(world, &registry, plan, with);
    let placed: Vec<Entity> = holders.iter().map(|&(entity, _)| entity).collect();
    resolve_all(world, &registry, holders, &BTreeMap::new(), &mut report);
    settle(world, &placed, &mut report);

    let by_id = saved_entities(world);
    let waits = Waits::of(world.resource::<SaveState>());
    let mut still = Vec::new();
    for pending in waiting {
        let Some((holder, entry)) = holder_of(&registry, &by_id, &pending) else {
            continue;
        };
        if !entry
            .saved
            .keys(world, holder)
            .is_some_and(|keys| keys.contains(&pending.key))
        {
            continue;
        }
        let mut resolved = Vec::new();
        let mut unresolved = Vec::new();
        for id in pending.ids {
            match by_id.get(&id) {
                Some(&entity) => resolved.push(entity),
                None if waits.could_wait(id) => unresolved.push(id),
                None => report
                    .dropped
                    .push(unresolved_line(&pending.component, &pending.key, id)),
            }
        }
        if !resolved.is_empty() {
            let refs = BTreeMap::from([(pending.key.clone(), resolved)]);
            entry.saved.load_refs(world, holder, &refs);
        }
        if !unresolved.is_empty() {
            still.push(PendingRef {
                ids: unresolved,
                ..pending
            });
        }
    }
    world.resource_mut::<SaveState>().pending.extend(still);
    Ok(report)
}

fn check_versions(
    kind: &'static str,
    saved: &BTreeMap<String, u32>,
    entries: &BTreeMap<String, Entry>,
) -> Result<(), RestoreError> {
    for (name, &version) in saved {
        if let Some(entry) = entries.get(name)
            && version > entry.version
        {
            return Err(RestoreError::NewerVersion {
                kind,
                name: name.clone(),
                saved: version,
                current: entry.version,
            });
        }
    }
    Ok(())
}

/// What a checked restore changes, in order.
#[derive(Default)]
struct Plan {
    tiles: Vec<TilePlan>,
    despawn: Vec<Entity>,
    named: Vec<NamedPlan>,
    spawns: Vec<SpawnPlan>,
    resources: Vec<(Entry, Value)>,
}

struct NamedPlan {
    entity: Entity,
    puts: Vec<(Entry, String, Value)>,
    removes: Vec<Entry>,
    refs: BTreeMap<String, Refs>,
}

struct SpawnPlan {
    id: SaveId,
    area: Option<String>,
    prefab_id: String,
    prefab: PreparedPrefab,
    puts: Vec<(Entry, String, Value)>,
    refs: BTreeMap<String, Refs>,
}

/// The version `component` was saved at.
fn saved_version(versions: &BTreeMap<String, u32>, component: &str) -> u32 {
    versions.get(component).copied().unwrap_or(1)
}

/// Checks `area`'s records against the World and adds what they change to
/// `plan`.
fn plan_area(
    world: &mut World,
    registry: &SaveRegistry,
    versions: &BTreeMap<String, u32>,
    area: Option<&str>,
    record: &AreaSave,
    plan: &mut Plan,
    report: &mut RestoreReport,
) -> Result<(), RestoreError> {
    let in_area = |name: &str| match area {
        Some(area) => format!("`{name}` in area `{area}`"),
        None => format!("`{name}`"),
    };
    let entity_of = |world: &World, name: &str| -> Option<Entity> {
        let id = SaveId::authored(name);
        let state = world.get_resource::<SaveState>()?;
        let named = state.named.get(&id)?;
        (named.name == name
            && named.area.as_deref() == area
            && world.get::<Saved>(named.entity).map(|saved| saved.id) == Some(id))
        .then_some(named.entity)
    };

    if let Some(area) = area {
        plan.tiles
            .extend(plan_tiles(world, area, &record.tiles, report));
    }

    for (name, named) in &record.named {
        let Some(entity) = entity_of(world, name) else {
            report
                .dropped
                .push(format!("{}: the level no longer has it", in_area(name)));
            continue;
        };
        let mut puts = Vec::new();
        for (component, patch) in &named.components {
            let what = format!("{}'s `{component}`", in_area(name));
            let Some(entry) = registry.components.entries.get(component) else {
                report
                    .dropped
                    .push(format!("{what}: not a saved component"));
                continue;
            };
            let saved = saved_version(versions, component);
            let patch = migrate(entry, saved, patch.clone(), &what)?;
            let value = match entry.saved.to_value(world, Holder::Entity(entity)) {
                Some(Ok(fresh)) => merge(fresh, &patch),
                _ => patch,
            };
            check(entry, &value, &what)?;
            puts.push((entry.clone(), component.clone(), value));
        }
        // A component with references and no patch is put from its own saved
        // form too, so its codec's `load` starts from the form's placeholders,
        // as a patched one's does, not from the references the level gave
        // the fresh spawn (`RefCodec::load`).
        for (component, entry) in &registry.components.entries {
            if !entry.saved.has_refs()
                || named.components.contains_key(component)
                || named.removed.contains(component)
            {
                continue;
            }
            if let Some(Ok(form)) = entry.saved.to_value(world, Holder::Entity(entity)) {
                let what = format!("{}'s `{component}`", in_area(name));
                if check(entry, &form, &what).is_ok() {
                    puts.push((entry.clone(), component.clone(), form));
                }
            }
        }
        let mut removes = Vec::new();
        for component in &named.removed {
            match registry.components.entries.get(component) {
                Some(entry) => removes.push(entry.clone()),
                None => report.dropped.push(format!(
                    "{}'s removed `{component}`: not a saved component",
                    in_area(name)
                )),
            }
        }
        plan.named.push(NamedPlan {
            entity,
            puts,
            removes,
            refs: named.refs.clone(),
        });
    }

    for name in &record.gone {
        if let Some(entity) = entity_of(world, name) {
            plan.despawn.push(entity);
        }
    }

    // A table's row takes its record's path. With a table the area's
    // spawns apply by ID across records and rows; records alone keep their
    // file's order.
    for spawn in &records_in_order(&record.spawns) {
        let what = format!("spawn {} (`{}`)", spawn.id.0, spawn.prefab);
        let mut puts = Vec::new();
        for (component, value) in &spawn.components {
            let Some(entry) = registry.components.entries.get(component) else {
                report
                    .dropped
                    .push(format!("{what}'s `{component}`: not a saved component"));
                continue;
            };
            let what = format!("{what}'s `{component}`");
            let saved = saved_version(versions, component);
            let value = migrate(entry, saved, value.clone(), &what)?;
            check(entry, &value, &what)?;
            puts.push((entry.clone(), component.clone(), value));
        }
        let at = spawn_position(&puts);
        let prefab = match world.prepare_prefab(&spawn.prefab, at) {
            Ok(prefab) => prefab,
            Err(PrefabError::Unknown { .. }) => {
                report
                    .dropped
                    .push(format!("{what}: the manifest has no such prefab"));
                continue;
            }
            Err(err) => {
                return Err(RestoreError::Prefab {
                    what,
                    message: err.to_string(),
                });
            }
        };
        plan.spawns.push(SpawnPlan {
            id: spawn.id,
            area: area.map(str::to_owned),
            prefab_id: spawn.prefab.clone(),
            prefab: prefab.unsaved(),
            puts,
            refs: spawn.refs.clone(),
        });
    }
    Ok(())
}

/// Area `name`'s record migrated to the registry's versions, kept while
/// the World has not loaded it; a component name the registry lacks is
/// dropped with a line.
fn keep_area(
    registry: &SaveRegistry,
    versions: &BTreeMap<String, u32>,
    name: &str,
    area: &AreaSave,
    report: &mut RestoreReport,
) -> Result<AreaSave, RestoreError> {
    let mut kept = area.clone();
    let migrate_all = |what: &str,
                       components: &mut BTreeMap<String, Value>,
                       whole: bool,
                       report: &mut RestoreReport|
     -> Result<(), RestoreError> {
        let mut migrated = BTreeMap::new();
        for (component, value) in std::mem::take(components) {
            let what = format!("{what}'s `{component}`");
            let Some(entry) = registry.components.entries.get(&component) else {
                report
                    .dropped
                    .push(format!("{what}: not a saved component"));
                continue;
            };
            let value = migrate(entry, saved_version(versions, &component), value, &what)?;
            if whole {
                check(entry, &value, &what)?;
            }
            migrated.insert(component, value);
        }
        *components = migrated;
        Ok(())
    };
    for (object, record) in &mut kept.named {
        let what = format!("`{object}` in area `{name}`");
        migrate_all(&what, &mut record.components, false, report)?;
        record
            .removed
            .retain(|component| registry.components.entries.contains_key(component));
    }
    // A table is checked as its records are, in their order: each spawn's
    // components, a row's built back, are migrated and checked by ID across
    // the records and the rows, so a report's lines and the first error are
    // its expansion's. A table stays the table it came as when no column
    // was saved at an older version and the registry holds every column;
    // else its records are kept, migrated, less what was dropped.
    let entries = std::mem::take(&mut kept.spawns);
    let mut records = Vec::with_capacity(entries.len());
    for record in records_in_order(&entries) {
        let mut spawn = record.into_owned();
        let what = format!("spawn {} (`{}`)", spawn.id.0, spawn.prefab);
        migrate_all(&what, &mut spawn.components, true, report)?;
        records.push(spawn);
    }
    let as_saved = |table: &SpawnTable| {
        table.columns.iter().all(|(component, _)| {
            registry
                .components
                .entries
                .get(component)
                .is_some_and(|entry| saved_version(versions, component) == entry.version)
        })
    };
    let mut in_tables = HashSet::new();
    let mut spawns = Vec::with_capacity(entries.len());
    for entry in entries {
        if let SpawnEntry::Table(table) = entry
            && as_saved(&table)
        {
            in_tables.extend(table.ids.iter().copied());
            spawns.push(SpawnEntry::Table(table));
        }
    }
    spawns.extend(
        records
            .into_iter()
            .filter(|spawn| !in_tables.contains(&spawn.id))
            .map(SpawnEntry::Record),
    );
    // Records alone keep their file's order, as before tables.
    if !in_tables.is_empty() {
        spawns.sort_by(SpawnEntry::order);
    }
    kept.spawns = spawns;
    Ok(kept)
}

fn migrate(entry: &Entry, saved: u32, value: Value, what: &str) -> Result<Value, RestoreError> {
    entry
        .migrate(saved, value)
        .map_err(|message| RestoreError::Migration {
            what: what.to_owned(),
            message,
        })
}

fn check(entry: &Entry, value: &Value, what: &str) -> Result<(), RestoreError> {
    entry
        .saved
        .check(value.clone())
        .map_err(|err| RestoreError::Value {
            what: what.to_owned(),
            message: err.to_string(),
        })
}

/// A spawn's top-left from its saved `transform`, else its `position`.
fn spawn_position(puts: &[(Entry, String, Value)]) -> Vec2 {
    let point = |value: &Value| -> Option<Vec2> {
        let [x, y] = <[f32; 2]>::deserialize(value).ok()?;
        Some(Vec2::new(x, y))
    };
    let find = |name: &str| puts.iter().find(|(_, put, _)| put == name);
    find("transform")
        .and_then(|(_, _, value)| point(value.get("position")?))
        .or_else(|| find(POSITION).and_then(|(_, _, value)| point(value)))
        .unwrap_or(Vec2::ZERO)
}

/// Writes `puts` on `entity`: its position first, through
/// [`teleport`](crate::physics::teleport), then the rest, so a saved
/// velocity or transform overrides what the teleport set.
fn put_all(world: &mut World, entity: Entity, puts: Vec<(Entry, String, Value)>) {
    let (position, rest): (Vec<_>, Vec<_>) =
        puts.into_iter().partition(|(_, name, _)| name == POSITION);
    for (entry, _, value) in position.into_iter().chain(rest) {
        let is_position = entry.saved.has(world, Holder::Entity(entity))
            && world.has::<Position>(entity)
            && entry.type_name == std::any::type_name::<Position>();
        // Checked before anything changed, so it loads.
        let loaded = entry.saved.put(world, Holder::Entity(entity), value);
        debug_assert!(loaded.is_ok(), "a checked value failed to load");
        if is_position && let Some(&Position(at)) = world.get::<Position>(entity) {
            teleport(world, entity, at);
        }
    }
}

/// Applies a checked plan and returns each entity it wrote with the
/// references its record holds.
fn apply<B: Bundle + Clone>(
    world: &mut World,
    registry: &SaveRegistry,
    plan: Plan,
    with: &B,
) -> Vec<(Entity, BTreeMap<String, Refs>)> {
    apply_tiles(world, plan.tiles);
    for entity in plan.despawn {
        world.despawn(entity);
    }
    let mut holders = Vec::new();
    for named in plan.named {
        put_all(world, named.entity, named.puts);
        for entry in named.removes {
            entry.saved.remove(world, Holder::Entity(named.entity));
        }
        holders.push((named.entity, named.refs));
    }
    for spawn in plan.spawns {
        let entity = spawn.prefab.with(with.clone()).spawn(world);
        let kept: Vec<String> = spawn.puts.iter().map(|(_, name, _)| name.clone()).collect();
        put_all(world, entity, spawn.puts);
        for (name, entry) in &registry.components.entries {
            if !kept.contains(name) {
                entry.saved.remove(world, Holder::Entity(entity));
            }
        }
        world.insert(
            entity,
            Saved {
                id: spawn.id,
                area: spawn.area,
                prefab: Some(spawn.prefab_id),
            },
        );
        super::id::pick_variant(world, entity, spawn.id);
        holders.push((entity, spawn.refs));
    }
    for (entry, value) in plan.resources {
        let loaded = entry.saved.put(world, Holder::Resource, value);
        debug_assert!(loaded.is_ok(), "a checked value failed to load");
    }
    holders
}

/// The restore's last pass: each moving body it placed that overlaps a
/// solid goes to its [`free_spot`]; one with none in reach stays where it
/// was, a line in the report.
fn settle(world: &mut World, placed: &[Entity], report: &mut RestoreReport) {
    for &entity in placed {
        let Some(body) = world.get::<RigidBody>(entity) else {
            continue;
        };
        if matches!(body.kind, BodyKind::Static | BodyKind::Sensor) {
            continue;
        }
        let Some(&Position(at)) = world.get::<Position>(entity) else {
            continue;
        };
        match free_spot(world, entity) {
            Some(spot) if spot != at => teleport(world, entity, spot),
            Some(_) => {}
            None => {
                let id = world.get::<Saved>(entity).map_or(0, |saved| saved.id.0);
                report.dropped.push(format!(
                    "body of save ID {id}: no free spot within eight cells, left where it was"
                ));
            }
        }
    }
}

/// Which unresolved references wait for a kept area: a run's spawn a kept
/// record holds, or a name no loaded area gave while an area is kept.
struct Waits {
    named: HashSet<SaveId>,
    kept_spawns: HashSet<SaveId>,
    any_kept: bool,
}

impl Waits {
    fn of(state: &SaveState) -> Self {
        Self {
            named: state.named.keys().copied().collect(),
            kept_spawns: state
                .kept
                .values()
                .flat_map(|area| &area.spawns)
                .flat_map(|entry| match entry {
                    SpawnEntry::Record(spawn) => std::slice::from_ref(&spawn.id),
                    SpawnEntry::Table(table) => table.ids.as_slice(),
                })
                .copied()
                .collect(),
            any_kept: !state.kept.is_empty(),
        }
    }

    fn could_wait(&self, id: SaveId) -> bool {
        if id.is_authored() {
            self.any_kept && !self.named.contains(&id)
        } else {
            self.kept_spawns.contains(&id)
        }
    }
}

fn unresolved_line(component: &str, key: &str, id: SaveId) -> String {
    format!(
        "`{component}`'s reference `{key}` to save ID {}: no such entity",
        id.0
    )
}

/// The second pass: loads each holder's references that resolve, keeps
/// those into a kept area waiting and reports the rest.
fn resolve_all(
    world: &mut World,
    registry: &SaveRegistry,
    holders: Vec<(Entity, BTreeMap<String, Refs>)>,
    resource_refs: &BTreeMap<String, Refs>,
    report: &mut RestoreReport,
) {
    let by_id = saved_entities(world);
    // Without save state nothing is kept, so nothing waits.
    let no_state = SaveState::default();
    let waits = Waits::of(world.get_resource::<SaveState>().unwrap_or(&no_state));
    let mut waiting = Vec::new();
    for (entity, refs) in holders {
        let id = world.get::<Saved>(entity).map(|saved| saved.id);
        let mut pass = Pass {
            by_id: &by_id,
            waits: &waits,
            waiting: &mut waiting,
            report,
        };
        pass.resolve(
            world,
            &registry.components.entries,
            Holder::Entity(entity),
            id,
            &refs,
        );
    }
    let mut pass = Pass {
        by_id: &by_id,
        waits: &waits,
        waiting: &mut waiting,
        report,
    };
    pass.resolve(
        world,
        &registry.resources.entries,
        Holder::Resource,
        None,
        resource_refs,
    );
    if let Some(state) = world.get_resource_mut::<SaveState>() {
        state.pending.extend(waiting);
    }
}

/// The second pass's lookups and what it collects.
struct Pass<'a> {
    by_id: &'a HashMap<SaveId, Entity>,
    waits: &'a Waits,
    waiting: &'a mut Vec<PendingRef>,
    report: &'a mut RestoreReport,
}

impl Pass<'_> {
    /// Loads each of `holder`'s values' references that resolve.
    fn resolve(
        &mut self,
        world: &mut World,
        entries: &BTreeMap<String, Entry>,
        holder: Holder,
        id: Option<SaveId>,
        refs: &BTreeMap<String, Refs>,
    ) {
        for (name, refs) in refs {
            let Some(entry) = entries.get(name).filter(|entry| entry.saved.has_refs()) else {
                self.report
                    .dropped
                    .push(format!("`{name}`'s references: no reference codec"));
                continue;
            };
            let mut resolved: BTreeMap<String, Vec<Entity>> = BTreeMap::new();
            for (key, ids) in refs {
                let mut unresolved = Vec::new();
                for &target in ids {
                    match self.by_id.get(&target) {
                        Some(&entity) => resolved.entry(key.clone()).or_default().push(entity),
                        None if self.waits.could_wait(target) => unresolved.push(target),
                        None => self.report.dropped.push(unresolved_line(name, key, target)),
                    }
                }
                if !unresolved.is_empty() {
                    self.waiting.push(PendingRef {
                        holder: id,
                        component: name.clone(),
                        key: key.clone(),
                        ids: unresolved,
                    });
                }
            }
            entry.saved.load_refs(world, holder, &resolved);
        }
    }
}

#[cfg(test)]
#[path = "../tests/save/world.rs"]
mod tests;
