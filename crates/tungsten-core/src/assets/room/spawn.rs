//! Rooms in the World (redo 7.12): the [`RoomRegistry`] of tilesets, room
//! documents and their compiled forms; [`World::insert_room`], which
//! compiles a room and registers its map; [`World::spawn_room`], which
//! spawns it as an area with its objects named `<room>.<id>`, or
//! [`World::begin_room`] and its [`RoomLoad`], which spawn it a slice of
//! objects at a time (8.1's third plan); [`World::despawn_room`], which
//! puts a spawned room away and keeps it registered;
//! [`World::unload_room`], which puts it away into a kept record that its
//! next entry applies (8.1's third plan); [`World::remove_room`], which
//! takes it out with its map and its area.
//!
//! A room is live at most once: the registry records the instance
//! `spawn_room` spawned, and a second spawn of the room while that entity
//! lives is refused with [`AreaError::Live`], whether or not its objects
//! still hold their names (a dead entity's name is free). Saves work as for
//! any area (`D-230`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use glam::{Vec2, Vec3};

use super::{
    CompiledPlace, CompiledRoom, Generation, PlaceShape, Room, RoomError, RoomJournal, Tileset,
    hint,
};
use crate::assets::{PreparedPrefab, TilemapInstance, TilemapRegistry};
use crate::camera::Orientation;
use crate::ecs::{Bundle, Entity, World};
use crate::floors::{Floors, insert_floors, set_floor};
use crate::lighting::AmbientLight;
use crate::physics::{PhysicsLayers, RigidBody};
use crate::post::{PostPass, PostStack};
use crate::save::{AreaError, SaveState, name};

/// The rooms and tilesets a World holds, a resource: each room's document,
/// its compiled form and file, the instance its last spawn made and, for a
/// generated room, its [`Generation`]; each tileset with its file. The asset loader inserts it only for a manifest
/// that lists a room or a tileset, and [`World::insert_room`] when a game
/// builds rooms in code.
#[derive(Debug, Default)]
pub struct RoomRegistry {
    pub(super) rooms: BTreeMap<String, Registered>,
    pub(super) tilesets: BTreeMap<String, RegisteredTileset>,
}

#[derive(Debug)]
pub(super) struct Registered {
    pub(super) document: Room,
    pub(super) compiled: CompiledRoom,
    pub(super) path: Option<PathBuf>,
    pub(super) live: Option<Entity>,
    pub(super) generation: Option<Generation>,
}

#[derive(Debug)]
pub(super) struct RegisteredTileset {
    pub(super) tileset: Tileset,
    pub(super) path: Option<PathBuf>,
}

impl RoomRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers `tileset` as `id`, replacing a tileset of that ID; rooms
    /// already compiled on the old one keep their maps until they are
    /// inserted again.
    pub fn insert_tileset(&mut self, id: impl Into<String>, tileset: Tileset) {
        self.tilesets.insert(
            id.into(),
            RegisteredTileset {
                tileset,
                path: None,
            },
        );
    }

    /// [`insert_tileset`](Self::insert_tileset), keeping the file it was
    /// loaded from.
    pub fn insert_tileset_with_path(
        &mut self,
        id: impl Into<String>,
        tileset: Tileset,
        path: PathBuf,
    ) {
        self.tilesets.insert(
            id.into(),
            RegisteredTileset {
                tileset,
                path: Some(path),
            },
        );
    }

    /// The tileset `id`.
    #[must_use]
    pub fn tileset(&self, id: &str) -> Option<&Tileset> {
        self.tilesets.get(id).map(|entry| &entry.tileset)
    }

    /// The file tileset `id` was loaded from.
    #[must_use]
    pub fn tileset_path(&self, id: &str) -> Option<&Path> {
        self.tilesets
            .get(id)
            .and_then(|entry| entry.path.as_deref())
    }

    /// The tileset IDs, sorted.
    pub fn tileset_ids(&self) -> impl Iterator<Item = &str> {
        self.tilesets.keys().map(String::as_str)
    }

    /// Records `path` as the file tileset `id` loads from, as a manifest
    /// reload that moved it does. False for a tileset the registry lacks.
    pub fn set_tileset_path(&mut self, id: &str, path: PathBuf) -> bool {
        self.tilesets
            .get_mut(id)
            .map(|entry| entry.path = Some(path))
            .is_some()
    }

    /// The room IDs, sorted.
    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.rooms.keys().map(String::as_str)
    }

    /// Room `id`'s document, as its file gave it.
    #[must_use]
    pub fn room(&self, id: &str) -> Option<&Room> {
        self.rooms.get(id).map(|entry| &entry.document)
    }

    /// Room `id` compiled: its map before the auto-tiler, its places and
    /// its settings.
    #[must_use]
    pub fn compiled(&self, id: &str) -> Option<&CompiledRoom> {
        self.rooms.get(id).map(|entry| &entry.compiled)
    }

    /// The file room `id` was loaded from.
    #[must_use]
    pub fn path(&self, id: &str) -> Option<&Path> {
        self.rooms.get(id).and_then(|entry| entry.path.as_deref())
    }

    /// Records `path` as the file room `id` loads from, as a manifest
    /// reload that moved it does. False for a room the registry lacks.
    pub fn set_path(&mut self, id: &str, path: PathBuf) -> bool {
        self.rooms
            .get_mut(id)
            .map(|entry| entry.path = Some(path))
            .is_some()
    }

    /// Place `id` of room `room`, in the room's own pixels.
    #[must_use]
    pub fn place(&self, room: &str, id: &str) -> Option<&CompiledPlace> {
        self.compiled(room).and_then(|compiled| compiled.place(id))
    }

    /// The instance room `id`'s last spawn made, live or not.
    #[must_use]
    pub fn live(&self, id: &str) -> Option<Entity> {
        self.rooms.get(id).and_then(|entry| entry.live)
    }

    /// What generated room `id`; `None` for a room a file or
    /// [`World::insert_room`] gave, or none.
    #[must_use]
    pub fn generation(&self, id: &str) -> Option<&Generation> {
        self.rooms
            .get(id)
            .and_then(|entry| entry.generation.as_ref())
    }
}

/// A room [`World::spawn_room`] spawned: its instance, its objects by ID
/// and its places in world pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnedRoom {
    instance: Entity,
    origin: Vec2,
    objects: BTreeMap<String, Entity>,
    places: BTreeMap<String, CompiledPlace>,
}

impl SpawnedRoom {
    /// The room's map instance, the entity its liveness is read from.
    #[must_use]
    pub fn instance(&self) -> Entity {
        self.instance
    }

    /// Where the room's top-left was spawned.
    #[must_use]
    pub fn origin(&self) -> Vec2 {
        self.origin
    }

    /// The object `id` spawned as, named `<room>.<id>`.
    #[must_use]
    pub fn object(&self, id: &str) -> Option<Entity> {
        self.objects.get(id).copied()
    }

    /// Each object by its room ID, sorted.
    pub fn objects(&self) -> impl Iterator<Item = (&str, Entity)> {
        self.objects
            .iter()
            .map(|(id, &entity)| (id.as_str(), entity))
    }

    /// Place `id` in world pixels: the room's own, moved by its origin.
    #[must_use]
    pub fn place(&self, id: &str) -> Option<&CompiledPlace> {
        self.places.get(id)
    }
}

/// A room's load in slices (8.1's third plan), which [`World::begin_room`]
/// begins: its instance spawned and recorded as the room's live one, its
/// objects prepared and their names checked, each spawned and named by
/// [`spawn_next`](Self::spawn_next) a slice at a time in the room's order.
/// [`finish`](Self::finish) ends it as [`World::spawn_room`] ends;
/// [`abandon`](Self::abandon) despawns what it spawned. While it is open,
/// a capture of the World refuses with
/// [`CaptureError::Loading`](crate::save::CaptureError::Loading), since half
/// a room would write as its fresh spawn, and a second `begin_room` of the
/// room is refused as [`AreaError::Live`]; a `RoomLoad` dropped unfinished
/// leaves the room loading until [`World::despawn_room`] puts it away.
#[derive(Debug)]
#[must_use = "a room's load finishes or is abandoned"]
pub struct RoomLoad {
    room: String,
    instance: Entity,
    origin: Vec2,
    left: std::vec::IntoIter<(PreparedPrefab, String)>,
    objects: BTreeMap<String, Entity>,
    places: BTreeMap<String, CompiledPlace>,
    post: Option<Vec<PostPass>>,
    ambient: Option<Vec3>,
    orientation: Option<Orientation>,
    floors: BTreeMap<String, i8>,
}

impl RoomLoad {
    /// The room's ID.
    #[must_use]
    pub fn room(&self) -> &str {
        &self.room
    }

    /// The room's map instance, spawned at the load's beginning.
    #[must_use]
    pub fn instance(&self) -> Entity {
        self.instance
    }

    /// The objects left to spawn.
    #[must_use]
    pub fn left(&self) -> usize {
        self.left.len()
    }

    /// Spawns and names up to `objects` more of the room's objects, in the
    /// room's order, `with` added to each as it is prepared, in its one
    /// archetype move; `true` once none is left.
    ///
    /// # Errors
    ///
    /// [`AreaError::Name`] when a registered component fails to serialize
    /// at an object's naming: the objects up to it stay spawned, and the
    /// load stays open for [`abandon`](Self::abandon).
    pub fn spawn_next<B: Bundle + Clone>(
        &mut self,
        world: &mut World,
        objects: usize,
        with: &B,
    ) -> Result<bool, AreaError> {
        spawn_objects(
            world,
            &self.room,
            self.left.by_ref().take(objects),
            with,
            &self.floors,
            &mut self.objects,
        )?;
        Ok(self.left.len() == 0)
    }

    /// Ends the load as [`World::spawn_room`] ends: sets the World's
    /// `PostStack` and `AmbientLight` when the room gives them, and its
    /// `Orientation` when the room gives one other than the World's, and
    /// the room no longer loads.
    ///
    /// # Errors
    ///
    /// [`AreaError::Unfinished`] while objects are left: the load stays
    /// open, which [`World::despawn_room`] puts away.
    pub fn finish(self, world: &mut World) -> Result<SpawnedRoom, AreaError> {
        if self.left.len() > 0 {
            return Err(AreaError::Unfinished {
                room: self.room,
                left: self.left.len(),
            });
        }
        self.release(world);
        set_room_world(world, self.post, self.ambient, self.orientation);
        Ok(SpawnedRoom {
            instance: self.instance,
            origin: self.origin,
            objects: self.objects,
            places: self.places,
        })
    }

    /// Gives the load up: despawns what it spawned and puts the room away,
    /// as [`World::despawn_room`] does, for a load that failed midway or
    /// that its caller gave up.
    pub fn abandon(self, world: &mut World) {
        let _ = world.despawn_room(&self.room);
    }

    /// The room no longer loads.
    fn release(&self, world: &mut World) {
        if let Some(state) = world.get_resource_mut::<SaveState>() {
            state.loading.remove(&self.room);
        }
    }
}

/// A room's spawn begun: its instance spawned and recorded as live, its
/// objects prepared and their names checked, the floors table set.
struct Begun {
    instance: Entity,
    origin: Vec2,
    prepared: Vec<(PreparedPrefab, String)>,
    places: BTreeMap<String, CompiledPlace>,
    post: Option<Vec<PostPass>>,
    ambient: Option<Vec3>,
    orientation: Option<Orientation>,
    floors: BTreeMap<String, i8>,
}

/// Spawns `objects` of room `room`, each with `with`, put on its floor in
/// `floors` (by its name, 0 when absent), then named `<room>.<id>` in its
/// area, into `spawned` by its room ID.
fn spawn_objects<B: Bundle + Clone>(
    world: &mut World,
    room: &str,
    objects: impl Iterator<Item = (PreparedPrefab, String)>,
    with: &B,
    floors: &BTreeMap<String, i8>,
    spawned: &mut BTreeMap<String, Entity>,
) -> Result<(), AreaError> {
    let prefix = format!("{room}.");
    let floored = world.has_resource::<Floors>();
    for (prefab, object) in objects {
        let entity = prefab.with(with.clone()).spawn(world);
        let floor = floors.get(&object).copied().unwrap_or(0);
        if floor != 0 || floored {
            put_on_floor(world, entity, floor);
        }
        name(world, entity, Some(room), &object).map_err(|source| AreaError::Name {
            map: room.to_owned(),
            source,
        })?;
        let local = object.strip_prefix(&prefix).unwrap_or(&object).to_owned();
        spawned.insert(local, entity);
    }
    Ok(())
}

/// Puts `entity`, a room's object, on `floor` before its naming, so the
/// naming's baseline holds its floor's layers (redo 8.13): [`set_floor`]
/// for a nonzero floor; for floor 0 under the World's [`Floors`], its
/// body's bits alone, with no `Floor` written. A floor the World's table
/// lacks, as under a table [`insert_floors`] refused, is 0, as
/// `insert_floors` and a restore put such a body.
pub(super) fn put_on_floor(world: &mut World, entity: Entity, floor: i8) {
    let floor = match world.get_resource::<Floors>() {
        Some(floors) if !floors.has(floor) => 0,
        _ => floor,
    };
    if floor != 0 {
        set_floor(world, entity, floor);
        return;
    }
    let Some(floors) = world.get_resource::<Floors>() else {
        return;
    };
    let Some(body) = world.get::<RigidBody>(entity) else {
        return;
    };
    let (layers, mask) = (floors.bits_on(body.layers, 0), floors.bits_on(body.mask, 0));
    if (layers, mask) != (body.layers, body.mask)
        && let Some(body) = world.get_mut::<RigidBody>(entity)
    {
        body.layers = layers;
        body.mask = mask;
    }
}

/// A finished room's spawn: the World's `PostStack` and `AmbientLight`,
/// each when the room gives it, and its `Orientation` when the room gives
/// one other than the World's.
fn set_room_world(
    world: &mut World,
    post: Option<Vec<PostPass>>,
    ambient: Option<Vec3>,
    orientation: Option<Orientation>,
) {
    if let Some(post) = post {
        world.insert_resource(PostStack(post));
    }
    if let Some(ambient) = ambient {
        world.insert_resource(AmbientLight(ambient));
    }
    set_orientation(world, orientation);
}

/// Sets the World's [`Orientation`] to `orientation` when it is given and
/// differs from [`Orientation::of`] the World, so a game none of whose
/// rooms says isometric holds no resource, and a room without the field
/// leaves the World's view as it is.
pub(super) fn set_orientation(world: &mut World, orientation: Option<Orientation>) {
    if let Some(orientation) = orientation
        && orientation != Orientation::of(world)
    {
        world.insert_resource(orientation);
    }
}

/// `place` moved by `origin`.
fn moved(place: &CompiledPlace, origin: Vec2) -> CompiledPlace {
    let shape = match &place.shape {
        PlaceShape::Point(point) => PlaceShape::Point(*point + origin),
        PlaceShape::Rect { min, size } => PlaceShape::Rect {
            min: *min + origin,
            size: *size,
        },
        PlaceShape::Route(stops) => PlaceShape::Route(stops.iter().map(|&p| p + origin).collect()),
    };
    CompiledPlace {
        shape,
        to: place.to.clone(),
        by: place.by.clone(),
        floor: place.floor,
        climb: place.climb,
        cutaway: place.cutaway,
    }
}

impl World {
    /// Compiles `room` as `id` against the tileset it names, which the
    /// [`RoomRegistry`] holds ([`RoomRegistry::insert_tileset`] registers one
    /// in code), and the World's physics layer names, then registers it: its
    /// map in the `TilemapRegistry` under `id` (auto-tiled there) and the
    /// room in the `RoomRegistry`, each inserted when the World has none.
    /// A room inserted again keeps the record of its live instance; a
    /// generated room inserted again is no longer a generated one.
    ///
    /// # Errors
    ///
    /// A [`RoomError`] when the tileset is not registered, the room does not
    /// compile ([`Room::compile`]), or `id` is a tilemap's that no room
    /// registered. Nothing changes on an error.
    pub fn insert_room(&mut self, id: impl Into<String>, room: Room) -> Result<(), RoomError> {
        self.insert_room_from(id.into(), room, None)
    }

    /// [`insert_room`](Self::insert_room), keeping the file it was loaded
    /// from.
    ///
    /// # Errors
    ///
    /// As [`insert_room`](Self::insert_room).
    pub fn insert_room_with_path(
        &mut self,
        id: impl Into<String>,
        room: Room,
        path: PathBuf,
    ) -> Result<(), RoomError> {
        self.insert_room_from(id.into(), room, Some(path))
    }

    fn insert_room_from(
        &mut self,
        id: String,
        room: Room,
        path: Option<PathBuf>,
    ) -> Result<(), RoomError> {
        let empty = RoomRegistry::default();
        let registry = self.get_resource::<RoomRegistry>().unwrap_or(&empty);
        let blank = Tileset {
            version: super::TILESET_VERSION,
            texels: 1,
            tiles: Vec::new(),
        };
        let tileset = match &room.tileset {
            None => &blank,
            Some(name) => registry.tileset(name).ok_or_else(|| {
                RoomError::new(
                    "tileset",
                    format!("no tileset `{name}`{}", hint(name, registry.tileset_ids())),
                )
            })?,
        };
        let no_names = PhysicsLayers::default();
        let layers = self.get_resource::<PhysicsLayers>().unwrap_or(&no_names);
        let compiled = room.compile(&id, tileset, layers)?;
        let a_map = self
            .get_resource::<TilemapRegistry>()
            .is_some_and(|maps| maps.get(&id).is_some());
        if a_map && !registry.rooms.contains_key(&id) {
            return Err(RoomError::new(
                "",
                format!("`{id}` is a tilemap's ID; a room's ID is its map's"),
            ));
        }
        self.register_room(id, room, compiled, path, None);
        Ok(())
    }

    /// Registers room `id`, compiled: its map in the `TilemapRegistry`
    /// (auto-tiled there) and the room in the `RoomRegistry` with its file
    /// and generation, each inserted when the World has none; the record of
    /// its live instance kept.
    pub(super) fn register_room(
        &mut self,
        id: String,
        document: Room,
        compiled: CompiledRoom,
        path: Option<PathBuf>,
        generation: Option<Generation>,
    ) {
        if !self.has_resource::<TilemapRegistry>() {
            self.insert_resource(TilemapRegistry::new());
        }
        self.resource_mut::<TilemapRegistry>()
            .insert(id.clone(), compiled.map.clone());
        if !self.has_resource::<RoomRegistry>() {
            self.insert_resource(RoomRegistry::new());
        }
        let rooms = &mut self.resource_mut::<RoomRegistry>().rooms;
        let live = rooms.get(&id).and_then(|entry| entry.live);
        rooms.insert(
            id,
            Registered {
                document,
                compiled,
                path,
                live,
                generation,
            },
        );
    }

    /// Spawns room `id` at `origin`, as [`spawn_area`](Self::spawn_area)
    /// spawns a map: its map put back as inserted, its instance, then each
    /// object from its prefab, named `<room>.<id>` in area `<room>`; `with`
    /// goes to the instance and to each object as it is prepared, in its one
    /// archetype move. Sets the World's `PostStack` and `AmbientLight` when
    /// the room gives them, leaving them otherwise, and its
    /// [`Orientation`] when the room gives one other than the World's; it
    /// records the instance as the room's live one. A room that gives
    /// `floors` sets the World's [`Floors`] table first, when it differs
    /// ([`insert_floors`]), and puts each object on its floor before naming
    /// it (redo 8.13); [`begin_room`](Self::begin_room) sets it at the load's
    /// beginning, and an abandoned load keeps it. The last floored room
    /// spawned wins: two live rooms with different tables are unsupported.
    ///
    /// # Errors
    ///
    /// [`AreaError::UnknownRoom`] for a room the [`RoomRegistry`] lacks;
    /// [`AreaError::Live`] while the instance of the room's last spawn
    /// lives; then as `spawn_area`. Nothing changes on an error.
    ///
    /// # Panics
    ///
    /// As [`prepare_prefab`](Self::prepare_prefab).
    pub fn spawn_room<B: Bundle + Clone>(
        &mut self,
        id: &str,
        origin: impl Into<Vec2>,
        with: &B,
    ) -> Result<SpawnedRoom, AreaError> {
        // One call, so no capture can meet it half spawned: no loading mark.
        let begun = self.begin_spawn(id, origin.into(), with)?;
        let mut objects = BTreeMap::new();
        spawn_objects(
            self,
            id,
            begun.prepared.into_iter(),
            with,
            &begun.floors,
            &mut objects,
        )?;
        set_room_world(self, begun.post, begun.ambient, begun.orientation);
        Ok(SpawnedRoom {
            instance: begun.instance,
            origin: begun.origin,
            objects,
            places: begun.places,
        })
    }

    /// [`spawn_room`](Self::spawn_room)'s and
    /// [`begin_room`](Self::begin_room)'s first part: the room's checks, its
    /// objects prepared and their names checked, its floors table set, its
    /// map put back, its instance spawned with `with` and recorded as the
    /// room's live one. The table goes in before any object spawns, so a
    /// load in slices puts each on its floor's layers at once; a load
    /// abandoned or failed afterwards keeps it.
    fn begin_spawn<B: Bundle + Clone>(
        &mut self,
        id: &str,
        origin: Vec2,
        with: &B,
    ) -> Result<Begun, AreaError> {
        let unknown = || AreaError::UnknownRoom {
            room: id.to_owned(),
        };
        let entry = self
            .get_resource::<RoomRegistry>()
            .and_then(|rooms| rooms.rooms.get(id))
            .ok_or_else(unknown)?;
        if entry.live.is_some_and(|instance| self.is_alive(instance)) {
            return Err(AreaError::Live {
                room: id.to_owned(),
            });
        }
        let places: BTreeMap<String, CompiledPlace> = entry
            .compiled
            .places
            .iter()
            .map(|(place, compiled)| (place.clone(), moved(compiled, origin)))
            .collect();
        let post = entry.compiled.post.clone();
        let ambient = entry.compiled.ambient;
        // Read from the room itself: a compiled room carries none, since
        // it is held a room at a time in every registry.
        let orientation = entry.document.orientation;
        let table = (entry.compiled.floors.as_deref())
            .filter(|&table| self.get_resource::<Floors>() != Some(table))
            .cloned();
        let floors: BTreeMap<String, i8> = (entry.document.objects.iter())
            .filter(|object| object.floor != 0)
            .map(|object| (format!("{id}.{}", object.id), object.floor))
            .collect();
        let prepared = self.prepare_map_objects_named(id, origin)?;
        self.check_area_names(id, &prepared)?;
        if let Some(table) = table {
            insert_floors(self, table);
        }
        self.load_area_map(id);
        let instance = self.spawn_with((TilemapInstance::new(id, origin),).with(with.clone()));
        if let Some(entry) = self.resource_mut::<RoomRegistry>().rooms.get_mut(id) {
            entry.live = Some(instance);
        }
        Ok(Begun {
            instance,
            origin,
            prepared,
            places,
            post,
            ambient,
            orientation,
            floors,
        })
    }

    /// Begins room `id`'s load in slices at `origin` (8.1's third plan):
    /// [`spawn_room`](Self::spawn_room)'s checks and every object's name
    /// checked, its objects prepared, its map put back as inserted, its
    /// instance spawned with `with` and recorded as the room's live one at
    /// once, and the area loading until the [`RoomLoad`] finishes or is
    /// abandoned; [`RoomLoad::spawn_next`] spawns the objects.
    ///
    /// # Errors
    ///
    /// As [`spawn_room`](Self::spawn_room); nothing changes on an error.
    ///
    /// # Panics
    ///
    /// As [`prepare_prefab`](Self::prepare_prefab).
    pub fn begin_room<B: Bundle + Clone>(
        &mut self,
        id: &str,
        origin: impl Into<Vec2>,
        with: &B,
    ) -> Result<RoomLoad, AreaError> {
        let begun = self.begin_spawn(id, origin.into(), with)?;
        self.resource_mut::<SaveState>()
            .loading
            .insert(id.to_owned());
        Ok(RoomLoad {
            room: id.to_owned(),
            instance: begun.instance,
            origin: begun.origin,
            left: begun.prepared.into_iter(),
            objects: BTreeMap::new(),
            places: begun.places,
            post: begun.post,
            ambient: begun.ambient,
            orientation: begun.orientation,
            floors: begun.floors,
        })
    }

    /// Puts live room `id` away into a kept record (8.1's third plan), so
    /// that its next spawn, then [`enter_area`](crate::save::enter_area),
    /// puts back every change the run made there: refused while the
    /// World's command buffer holds commands, since a queued spawn takes its
    /// save ID at the flush; then the area's unload hooks
    /// ([`on_area_unload`](crate::save::on_area_unload)) in registration
    /// order; then its record captured as
    /// [`capture_world`](crate::save::capture_world) writes one (its named
    /// entities' changes, the names gone, its run's spawns whole or as
    /// tables, its maps' edits, the references waiting on its holders) and
    /// kept, a generated room's generation with it; then every live
    /// reference into the room held outside it, by a live saved entity's
    /// component or a saved resource, detached: the holder's value put again
    /// from its saved form, its references outside the room loaded again and
    /// those into it left waiting by save ID, for the entry to resolve; then
    /// the instance and every live entity named in the area despawned, as
    /// [`despawn_room`](Self::despawn_room) does, and with them every live
    /// saved entity the area owns, which that leaves live; the room not
    /// live, its area out of the loaded ones and its names forgotten.
    /// Returns how many entities it despawned; a room
    /// neither live nor loaded unloads nothing and runs no hook. An unsaved
    /// entity the room did not name stays.
    ///
    /// # Errors
    ///
    /// [`AreaError::UnknownRoom`] for a room the registry lacks;
    /// [`AreaError::Loading`] while its load in slices is open;
    /// [`AreaError::Queued`] while the command buffer holds commands, before
    /// any hook runs, or after them when a hook queued one;
    /// [`AreaError::Capture`] when a value fails to serialize. After the
    /// hooks, the room stays loaded, nothing detached or despawned.
    pub fn unload_room(&mut self, id: &str) -> Result<usize, AreaError> {
        let entry = self
            .get_resource::<RoomRegistry>()
            .and_then(|rooms| rooms.rooms.get(id))
            .ok_or_else(|| AreaError::UnknownRoom {
                room: id.to_owned(),
            })?;
        let instance = entry.live.filter(|&instance| self.is_alive(instance));
        let state = self.get_resource::<SaveState>();
        if state.is_some_and(|state| state.is_loading(id)) {
            return Err(AreaError::Loading {
                room: id.to_owned(),
            });
        }
        if instance.is_none() && !state.is_some_and(|state| state.is_loaded(id)) {
            return Ok(0);
        }
        let despawned = crate::save::world::unload(self, id, instance)?;
        if let Some(entry) = self.resource_mut::<RoomRegistry>().rooms.get_mut(id) {
            entry.live = None;
        }
        Ok(despawned)
    }

    /// Puts room `id` away and keeps it registered, so
    /// [`spawn_room`](Self::spawn_room) spawns it again: despawns the
    /// instance of its last spawn and every live entity named in its area,
    /// takes the area out of the World's loaded areas (and out of loading,
    /// for a load in slices left open) and forgets the names given in it. The room's document, map, file, journal and generation
    /// stay. Returns how many entities it despawned; a room that is not
    /// live, with no name left in its area, despawns none.
    ///
    /// A record a restore kept for the area stays kept: it is the player's
    /// progress there, which only [`remove_room`](Self::remove_room) and the
    /// area's own entering take. What the room's entities changed since the
    /// spawn is dropped with them, as it is for any area a game leaves
    /// without a save.
    ///
    /// # Errors
    ///
    /// [`AreaError::UnknownRoom`] for a room the registry lacks. Nothing
    /// changes on an error.
    pub fn despawn_room(&mut self, id: &str) -> Result<usize, AreaError> {
        let entry = self
            .get_resource::<RoomRegistry>()
            .and_then(|rooms| rooms.rooms.get(id))
            .ok_or_else(|| AreaError::UnknownRoom {
                room: id.to_owned(),
            })?;
        let mut entities: Vec<Entity> = entry
            .live
            .into_iter()
            .filter(|&instance| self.is_alive(instance))
            .collect();
        if let Some(state) = self.get_resource::<SaveState>() {
            entities.extend(
                state
                    .named
                    .values()
                    .filter(|named| {
                        named.area.as_deref() == Some(id) && self.is_alive(named.entity)
                    })
                    .map(|named| named.entity),
            );
        }
        // A despawned entity is no longer alive, so one named twice, or
        // the instance under a name, counts once.
        let mut despawned = 0;
        for entity in entities {
            if self.is_alive(entity) {
                self.despawn(entity);
                despawned += 1;
            }
        }
        if let Some(entry) = self.resource_mut::<RoomRegistry>().rooms.get_mut(id) {
            entry.live = None;
        }
        if let Some(state) = self.get_resource_mut::<SaveState>() {
            state.loaded.remove(id);
            state.loading.remove(id);
            state
                .named
                .retain(|_, named| named.area.as_deref() != Some(id));
        }
        Ok(despawned)
    }

    /// Removes room `id` and returns its document: its entry in the
    /// [`RoomRegistry`] (document, compiled form, file, live record and
    /// generation), its
    /// map from the `TilemapRegistry`, its [`RoomJournal`] history, and its
    /// area from the World's save state: loaded, kept, and every name given
    /// in it. Nothing despawns; the game despawns the room's entities first.
    /// References waiting on a kept record it forgets stay waiting, as those
    /// into an area never entered do. A manifest room removed is no room
    /// until a manifest reload loads it again.
    ///
    /// # Errors
    ///
    /// [`AreaError::UnknownRoom`] for a room the registry lacks;
    /// [`AreaError::Live`] while the instance of its last spawn lives;
    /// [`AreaError::Held`] while an entity named in its area lives, since a
    /// named entity saves as changes over the spawn its room makes. Nothing
    /// changes on an error.
    pub fn remove_room(&mut self, id: &str) -> Result<Room, AreaError> {
        let entry = self
            .get_resource::<RoomRegistry>()
            .and_then(|rooms| rooms.rooms.get(id))
            .ok_or_else(|| AreaError::UnknownRoom {
                room: id.to_owned(),
            })?;
        if entry.live.is_some_and(|instance| self.is_alive(instance)) {
            return Err(AreaError::Live {
                room: id.to_owned(),
            });
        }
        let held = self.get_resource::<SaveState>().and_then(|state| {
            state
                .named
                .values()
                .filter(|named| named.area.as_deref() == Some(id) && self.is_alive(named.entity))
                .map(|named| named.name.as_str())
                .min()
        });
        if let Some(name) = held {
            return Err(AreaError::Held {
                room: id.to_owned(),
                name: name.to_owned(),
            });
        }
        let entry = self
            .resource_mut::<RoomRegistry>()
            .rooms
            .remove(id)
            .expect("the room was found");
        if let Some(maps) = self.get_resource_mut::<TilemapRegistry>() {
            maps.remove(id);
        }
        if let Some(journal) = self.get_resource_mut::<RoomJournal>() {
            journal.clear(id);
        }
        if let Some(state) = self.get_resource_mut::<SaveState>() {
            state.loaded.remove(id);
            state.loading.remove(id);
            state.kept.remove(id);
            state
                .named
                .retain(|_, named| named.area.as_deref() != Some(id));
        }
        Ok(entry.document)
    }
}

#[cfg(test)]
#[path = "../../tests/assets/room_spawn.rs"]
mod tests;
