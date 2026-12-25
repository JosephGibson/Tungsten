//! Travel between rooms (8.1's third plan): [`AreasPlugin`]'s driver takes
//! the kit's travel request ([`TravelRequest`](crate::kit::TravelRequest),
//! which the `travel` cue action and [`travel`] write) and changes rooms
//! behind a fade, one room loaded through it at a time, at its origin:
//! `(0, 0)`, or the point [`AreasPlugin::origin`] gives (redo 8.4).
//!
//! A change waits while the screens change or a rebind captures, then: the
//! game clock stops (its loading stop, [`Time::set_loading`]); the fade
//! covers the frame on the real clock (`D-129`); the current room unloads
//! into its kept record ([`World::unload_room`]) and the destination's load
//! begins ([`World::begin_room`]), its objects spawned a slice a frame; then
//! its entry ([`enter_area`]) takes back what the run changed there, the
//! traveller lands at the place's spot and the camera cuts to it; the clock
//! runs again as the fade lifts, and [`AreaChanged`] goes out in the first
//! frame whose clock runs, so a fixed-step reader sees it. A change that
//! fails after its unload goes back to the room it left; one that fails
//! before its fade changes nothing; either keeps its error
//! ([`Areas::last_error`]) and logs it once.
//!
//! [`leave`] takes a traveller out of the room to the game's own map
//! (redo 8.4): it waits and fades as a change does, the room unloads into
//! its kept record, the traveller lands at the point given and the camera
//! cuts to it, and [`AreaChanged`] goes out with no room entered. The
//! driver is then in no room until a travel or a [`start`] enters one, a
//! travel back taking up the room's record.

use std::rc::Rc;
use std::time::Instant;

use glam::Vec2;
use tungsten_core::assets::room::{PlaceShape, RoomLoad, RoomRegistry, SpawnedRoom};
use tungsten_core::physics::{Position, teleport};
use tungsten_core::post::{FadeParams, ScreenFade};
use tungsten_core::save::{
    AreaError, Moved, RestoreError, SaveState, Saved, TakeError, enter_area, move_back, move_entity,
};
use tungsten_core::schedule::names::{STATE_DISPATCHER, UI_STATE_ROOTS};
use tungsten_core::{
    Bundle, CameraController, Climb, Entity, EventQueue, Floors, Plugin, Schedule, Stage,
    TilemapInstance, TilemapRegistry, Time, Transform, World, set_floor, system,
};

use crate::kit::{Tags, TravelError, TravelRequest, carried_by, may_travel, request_travel};

/// [`AreasPlugin`]'s system, in `PreUpdate` before the UI's roots and the
/// state dispatcher, where the frame's command buffer is empty after the
/// last frame's flush. Nothing orders it before a game's own `PreUpdate`
/// systems: one that queues a command goes after it by name, or the room's
/// unload refuses the buffer and the traveller stays.
pub const AREAS_TRAVEL: &str = "areas_travel";

/// A room change done (8.1's third plan): the room left, none for the
/// first, and the room entered, none for a [`leave`] to the game's own map
/// (redo 8.4). Sent in the first frame whose game clock runs after the
/// change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaChanged {
    /// The room left.
    pub from: Option<String>,
    /// The room entered; none when a [`leave`] took the traveller out.
    pub to: Option<String>,
}

/// How many objects a frame of a change's load spawns.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Slice {
    /// Whole objects while this many wall-clock milliseconds last, an
    /// object that starts finishing.
    Millis(f32),
    /// This many objects: the same frames on every machine.
    Objects(usize),
}

/// What [`AreasPlugin`] was built with.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Settings {
    fade_out: f32,
    fade_in: f32,
    color: [f32; 4],
    slice: Slice,
    /// Where each room's top-left spawns.
    origin: Vec2,
}

/// The spawn a change gives each room's instance and objects, its bundle's
/// type erased.
trait Spawner {
    fn begin(&self, world: &mut World, room: &str, origin: Vec2) -> Result<RoomLoad, AreaError>;
    fn next(
        &self,
        world: &mut World,
        load: &mut RoomLoad,
        objects: usize,
    ) -> Result<bool, AreaError>;
    fn enter(&self, world: &mut World, room: &str) -> Result<(), RestoreError>;
}

struct WithBundle<B>(B);

impl<B: Bundle + Clone + 'static> Spawner for WithBundle<B> {
    fn begin(&self, world: &mut World, room: &str, origin: Vec2) -> Result<RoomLoad, AreaError> {
        world.begin_room(room, origin, &self.0)
    }

    fn next(
        &self,
        world: &mut World,
        load: &mut RoomLoad,
        objects: usize,
    ) -> Result<bool, AreaError> {
        load.spawn_next(world, objects, &self.0)
    }

    fn enter(&self, world: &mut World, room: &str) -> Result<(), RestoreError> {
        let report = enter_area(world, room, &self.0)?;
        for line in report.dropped {
            log::warn!("areas: entering `{room}`: {line}");
        }
        Ok(())
    }
}

/// Where a change takes its traveller.
enum Destination {
    /// A room's place, `<room>.<place>`.
    Place { room: String, place: String },
    /// Out of the room to the game's own map, at this point (redo 8.4).
    Out(Vec2),
}

/// A change in flight.
struct Change {
    who: Entity,
    to: Destination,
    from: Option<String>,
    /// The traveller's point before the change, where a failed one puts it
    /// back.
    back: Vec2,
    /// The body the traveller carries out of an area, and the identity it
    /// had there, a failed change's to give back.
    carried: Option<Moved>,
    phase: Phase,
}

enum Phase {
    /// The fade covering the frame.
    Out { elapsed: f32 },
    /// The destination's objects spawning a slice a frame.
    Loading { load: RoomLoad },
    /// The fade lifting, the clock running; `announce` sent at its first
    /// frame.
    In {
        elapsed: f32,
        announce: Option<AreaChanged>,
    },
}

/// The areas driver's state, a World resource [`AreasPlugin`] inserts: the
/// room the traveller is in, the change in flight and the last change's
/// error.
pub struct Areas {
    current: Option<String>,
    change: Option<Change>,
    /// Whether a change is in flight, also while the driver holds it.
    busy: bool,
    /// A [`leave`] waiting: its traveller and its point.
    leaving: Option<(Entity, Vec2)>,
    /// The changes' announcements, kept in order for the first frame whose
    /// clock runs.
    announce: Vec<AreaChanged>,
    last_error: Option<String>,
    settings: Settings,
    spawner: Rc<dyn Spawner>,
}

impl std::fmt::Debug for Areas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Areas")
            .field("current", &self.current)
            .field("changing", &self.busy)
            .field("last_error", &self.last_error)
            .finish_non_exhaustive()
    }
}

impl Areas {
    /// The room the driver is in: the one it last entered, none before
    /// the first and after a [`leave`].
    #[must_use]
    pub fn current(&self) -> Option<&str> {
        self.current.as_deref()
    }

    /// Whether a change is in flight.
    #[must_use]
    pub fn changing(&self) -> bool {
        self.busy
    }

    /// The last change's error, until a change succeeds.
    #[must_use]
    pub fn last_error(&self) -> Option<&str> {
        self.last_error.as_deref()
    }
}

/// Travel between rooms behind a fade (8.1's third plan): inserts
/// [`Areas`], registers [`AreaChanged`], the `areas` script probe and the
/// `travel` script action, and adds [`AREAS_TRAVEL`]. Opt in beside
/// `DefaultPlugins` and the kit; `with` goes to each room's instance and
/// objects, as `spawn_room`'s bundle (`()` for none).
#[derive(Debug, Clone)]
pub struct AreasPlugin<B> {
    with: B,
    settings: Settings,
}

impl<B: Bundle + Clone + 'static> AreasPlugin<B> {
    /// The driver, each room spawned with `with`: a quarter second's fade
    /// out and in to black, 4 ms of objects a frame.
    #[must_use]
    pub fn new(with: B) -> Self {
        Self {
            with,
            settings: Settings {
                fade_out: 0.25,
                fade_in: 0.25,
                color: [0.0, 0.0, 0.0, 1.0],
                slice: Slice::Millis(4.0),
                origin: Vec2::ZERO,
            },
        }
    }

    /// Spawns each room with its top-left at `at`, in [`start`] as in a
    /// change (redo 8.4): a game whose own map fills the space about
    /// `(0, 0)` puts its rooms clear of it. A room's places and objects
    /// move with it.
    ///
    /// # Panics
    ///
    /// When `at` is not finite.
    #[must_use]
    #[track_caller]
    pub fn origin(mut self, at: Vec2) -> Self {
        assert!(
            at.is_finite(),
            "AreasPlugin::origin: the origin is finite (got {at})"
        );
        self.settings.origin = at;
        self
    }

    /// Fades out over `out` and in over `fade_in` real seconds (0 at once)
    /// to `color`.
    ///
    /// # Panics
    ///
    /// When a time is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn fade(mut self, out: f32, fade_in: f32, color: [f32; 4]) -> Self {
        for (what, secs) in [("out", out), ("in", fade_in)] {
            assert!(
                secs.is_finite() && secs >= 0.0,
                "AreasPlugin::fade: the fade {what} is finite and >= 0 (got {secs})"
            );
        }
        self.settings.fade_out = out;
        self.settings.fade_in = fade_in;
        self.settings.color = color;
        self
    }

    /// Spawns whole objects a frame while `ms` wall-clock milliseconds
    /// last, an object that starts finishing.
    ///
    /// # Panics
    ///
    /// When `ms` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn slice_ms(mut self, ms: f32) -> Self {
        assert!(
            ms.is_finite() && ms > 0.0,
            "AreasPlugin::slice_ms: finite and above 0 (got {ms})"
        );
        self.settings.slice = Slice::Millis(ms);
        self
    }

    /// Spawns `objects` objects a frame: the same frames on every machine,
    /// as tests and guards want.
    ///
    /// # Panics
    ///
    /// When `objects` is 0.
    #[must_use]
    #[track_caller]
    pub fn slice_objects(mut self, objects: usize) -> Self {
        assert!(objects > 0, "AreasPlugin::slice_objects: at least one");
        self.settings.slice = Slice::Objects(objects);
        self
    }
}

impl<B: Bundle + Clone + 'static> Plugin for AreasPlugin<B> {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        world.insert_resource(Areas {
            current: None,
            change: None,
            busy: false,
            leaving: None,
            announce: Vec::new(),
            last_error: None,
            settings: self.settings,
            spawner: Rc::new(WithBundle(self.with.clone())),
        });
        world.register_event::<AreaChanged>();
        register_hooks(world);
        // A restore replaces the run a kept announcement and a waiting
        // leave spoke of.
        tungsten_core::save::on_restore(world, "areas_announce", |world| {
            if let Some(areas) = world.get_resource_mut::<Areas>() {
                areas.announce.clear();
                areas.leaving = None;
            }
        });
        schedule.add(
            Stage::PreUpdate,
            system(AREAS_TRAVEL, areas_travel)
                .before_if_present(UI_STATE_ROOTS)
                .before_if_present(STATE_DISPATCHER),
        );
    }
}

/// Why [`start`] entered no room.
#[derive(Debug)]
#[non_exhaustive]
pub enum StartError {
    /// The World has no [`AreasPlugin`].
    NoDriver,
    /// The room's spawn failed.
    Area(AreaError),
    /// Its entry failed.
    Entry(RestoreError),
}

impl std::fmt::Display for StartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StartError::NoDriver => f.write_str("the World has no AreasPlugin"),
            StartError::Area(err) => err.fmt(f),
            StartError::Entry(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for StartError {}

/// Enters `room` at once, the run's first (8.1's third plan): spawned at
/// the driver's origin with the plugin's bundle, then entered, and the
/// room the driver is in. No fade; a change waiting goes on waiting.
///
/// # Errors
///
/// [`StartError::NoDriver`] without [`AreasPlugin`]; the spawn's or the
/// entry's error, with the room spawned up to it.
pub fn start(world: &mut World, room: &str) -> Result<SpawnedRoom, StartError> {
    let (spawner, origin) = world
        .get_resource::<Areas>()
        .map(|areas| (Rc::clone(&areas.spawner), areas.settings.origin))
        .ok_or(StartError::NoDriver)?;
    let spawned = spawn_whole(world, &*spawner, room, origin).map_err(StartError::Area)?;
    spawner.enter(world, room).map_err(StartError::Entry)?;
    let areas = world.resource_mut::<Areas>();
    areas.current = Some(room.to_owned());
    areas.announce.clear();
    areas.leaving = None;
    Ok(spawned)
}

/// Forgets the run the driver was in (Sexton's step 8f): the room it is in,
/// a change in flight, its clock stop and its fade lifted, a leave or a
/// travel that waits, the changes not yet announced and the last error. It
/// despawns no room and keeps no record: a game calls it at a run's end,
/// where it puts its rooms away, so the next run starts from no room. A body
/// the change had taken out of the room it left goes, since no room is left
/// to take it. Nothing without [`AreasPlugin`].
pub fn reset(world: &mut World) {
    let Some(areas) = world.get_resource_mut::<Areas>() else {
        return;
    };
    let (change, color) = (areas.change.take(), areas.settings.color);
    areas.current = None;
    areas.leaving = None;
    areas.announce.clear();
    areas.last_error = None;
    areas.busy = false;
    if let Some(request) = world.get_resource_mut::<TravelRequest>() {
        request.take();
    }
    let Some(change) = change else {
        return;
    };
    if let Phase::Loading { load } = change.phase {
        load.abandon(world);
    }
    if let Some(moved) = change.carried {
        world.despawn(moved.entity());
    }
    if let Some(time) = world.get_resource_mut::<Time>() {
        time.set_loading(false);
    }
    set_fade(world, 0.0, color);
}

/// Asks for `who` to travel to `to`, `<room>.<place>`, as the kit's
/// `travel` action does.
///
/// # Errors
///
/// As [`request_travel`].
pub fn travel(world: &mut World, who: Entity, to: &str) -> Result<(), TravelError> {
    request_travel(world, who, to)
}

/// Why [`leave`] asked for no change (redo 8.4).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LeaveError {
    /// The driver is in no room, or the World has no [`AreasPlugin`].
    NoRoom,
    /// Refused as a travel is: one waits, a cutscene runs, or the
    /// traveller is gone or belongs to the room.
    Travel(TravelError),
}

impl std::fmt::Display for LeaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LeaveError::NoRoom => f.write_str("the areas driver is in no room"),
            LeaveError::Travel(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for LeaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LeaveError::NoRoom => None,
            LeaveError::Travel(err) => Some(err),
        }
    }
}

/// Asks for `who` to leave the room the driver is in for the game's own
/// map, landing at `at` (redo 8.4). The change waits as a travel does;
/// then, behind its fade, the room unloads into its kept record, `who`
/// lands at `at` (on floor 0 under a `Floors` table) and the camera cuts
/// to it, and [`AreaChanged`] goes out with `to` none. The driver is then
/// in no room; a travel back enters the room again from its record. A
/// travel asked for while the leave waits runs after it, from no room. A
/// [`start`] or a restore drops a leave that waits.
///
/// # Errors
///
/// [`LeaveError::NoRoom`] when the driver is in no room; as a travel,
/// [`TravelError::Waiting`] while a change runs or a travel or a leave
/// waits, [`TravelError::Cutscene`] while a cutscene runs, and as
/// [`may_travel`]. Nothing changes on an error.
///
/// # Panics
///
/// When `at` is not finite.
#[track_caller]
pub fn leave(world: &mut World, who: Entity, at: Vec2) -> Result<(), LeaveError> {
    assert!(
        at.is_finite(),
        "areas::leave: the point is finite (got {at})"
    );
    let Some(areas) = world
        .get_resource::<Areas>()
        .filter(|areas| areas.current.is_some())
    else {
        return Err(LeaveError::NoRoom);
    };
    if crate::kit::cutscene::running(world).is_some() {
        return Err(LeaveError::Travel(TravelError::Cutscene));
    }
    let travel_waits = world
        .get_resource::<TravelRequest>()
        .is_some_and(|request| request.waiting().is_some());
    if areas.busy || areas.leaving.is_some() || travel_waits {
        return Err(LeaveError::Travel(TravelError::Waiting));
    }
    may_travel(world, who).map_err(LeaveError::Travel)?;
    world.resource_mut::<Areas>().leaving = Some((who, at));
    Ok(())
}

/// Whether a change is in flight.
#[must_use]
pub fn changing(world: &World) -> bool {
    world.get_resource::<Areas>().is_some_and(Areas::changing)
}

/// Spawns `room` whole at `origin`: its load begun, every object,
/// finished.
fn spawn_whole(
    world: &mut World,
    spawner: &dyn Spawner,
    room: &str,
    origin: Vec2,
) -> Result<SpawnedRoom, AreaError> {
    let mut load = spawner.begin(world, room, origin)?;
    if let Err(err) = spawner.next(world, &mut load, usize::MAX) {
        load.abandon(world);
        return Err(err);
    }
    load.finish(world)
}

/// [`AREAS_TRAVEL`]: a change in flight a phase on, else a leave or a
/// travel waiting started once the screens settle, the leave first.
fn areas_travel(world: &mut World) {
    let Some(areas) = world.get_resource_mut::<Areas>() else {
        return;
    };
    let leaving = areas.leaving.is_some();
    let Some(mut change) = areas.change.take() else {
        announce(world);
        let waiting = world
            .get_resource::<TravelRequest>()
            .is_some_and(|request| request.waiting().is_some());
        if (leaving || waiting) && crate::screens::settled(world) {
            if leaving {
                begin_leave(world);
            } else {
                begin(world);
            }
        }
        return;
    };
    if advance(world, &mut change) {
        world.resource_mut::<Areas>().change = Some(change);
    } else {
        world.resource_mut::<Areas>().busy = false;
    }
    announce(world);
}

/// Sends each kept [`AreaChanged`], in order, in a frame whose game clock
/// runs, where a fixed-step reader sees it: under a game's pause they
/// wait, past their changes' ends when the pause outlasts them. A start or
/// a restore drops them with the run they spoke of.
fn announce(world: &mut World) {
    let runs = world
        .get_resource::<Time>()
        .is_some_and(|time| time.delta() > 0.0);
    let Some(areas) = world.get_resource_mut::<Areas>().filter(|_| runs) else {
        return;
    };
    if areas.announce.is_empty() {
        return;
    }
    let kept = std::mem::take(&mut areas.announce);
    if let Some(queue) = world.get_resource_mut::<EventQueue<AreaChanged>>() {
        for event in kept {
            queue.send(event);
        }
    }
}

/// The traveller's point: its body's, else its transform's.
fn point_of(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).map_or_else(
        || {
            world
                .get::<Transform>(entity)
                .map_or(Vec2::ZERO, |t| t.position)
        },
        |position| position.0,
    )
}

/// Keeps `error` as the last change's and logs it.
fn fail(world: &mut World, error: String) {
    log::warn!("areas: {error}");
    world.resource_mut::<Areas>().last_error = Some(error);
}

/// Starts the waiting travel: refused with no fade when its traveller can
/// no longer travel or its room is unknown, else the clock stopped and the
/// fade begun.
fn begin(world: &mut World) {
    let Some(travel) = world.resource_mut::<TravelRequest>().take() else {
        return;
    };
    let to = format!("{}.{}", travel.room, travel.place);
    if let Err(err) = may_travel(world, travel.who) {
        fail(world, format!("travel to `{to}` refused: {err}"));
        return;
    }
    let known = world
        .get_resource::<RoomRegistry>()
        .and_then(|rooms| rooms.room(&travel.room))
        .is_some();
    if !known {
        fail(
            world,
            format!("travel to `{to}` refused: no room `{}`", travel.room),
        );
        return;
    }
    let destination = Destination::Place {
        room: travel.room,
        place: travel.place,
    };
    start_change(world, travel.who, destination);
}

/// Starts the waiting leave (redo 8.4): refused with no fade when its
/// traveller can no longer travel or the driver is in no room, else the
/// clock stopped and the fade begun.
fn begin_leave(world: &mut World) {
    let Some((who, at)) = world.resource_mut::<Areas>().leaving.take() else {
        return;
    };
    if let Err(err) = may_travel(world, who) {
        fail(world, format!("leaving refused: {err}"));
        return;
    }
    if world.resource::<Areas>().current.is_none() {
        fail(world, "leaving refused: in no room".to_owned());
        return;
    }
    start_change(world, who, Destination::Out(at));
}

/// A change's start: the clock stopped and the fade begun, from the room
/// the driver is in.
fn start_change(world: &mut World, who: Entity, to: Destination) {
    let back = point_of(world, who);
    if let Some(time) = world.get_resource_mut::<Time>() {
        time.set_loading(true);
    }
    let areas = world.resource_mut::<Areas>();
    areas.change = Some(Change {
        who,
        to,
        from: areas.current.clone(),
        back,
        carried: None,
        phase: Phase::Out { elapsed: 0.0 },
    });
    areas.busy = true;
}

/// Sets the frame's fade to `progress` of `color`.
fn set_fade(world: &mut World, progress: f32, color: [f32; 4]) {
    if !world.has_resource::<ScreenFade>() {
        world.insert_resource(ScreenFade::default());
    }
    world.resource_mut::<ScreenFade>().0 = FadeParams { progress, color };
}

/// What `who` carries, taken out of the area that owns it before the room
/// it leaves unloads, with the identity it had: a body goes with its
/// carrier, unless that one is gone by the cover. A global or an unsaved one
/// is none's to take. An error is core's refusal, which stops the change.
fn take_along(world: &mut World, who: Entity) -> Result<Option<Moved>, TakeError> {
    let Some(body) = carried_by(world, who).filter(|_| world.is_alive(who)) else {
        return Ok(None);
    };
    if world.get::<Saved>(body).and_then(Saved::area).is_none() {
        return Ok(None);
    }
    move_entity(world, body, None).map(Some)
}

/// Gives what the change carried to `area` where the change landed, `at` on
/// `floor`: a loaded area, or none. A body let go since the cover, or whose
/// carrier is gone, has no room to lie in but this one, and is laid `at`.
fn hand_over(world: &mut World, change: &mut Change, area: Option<&str>, at: Vec2, floor: i8) {
    let Some(body) = change.carried.take().map(|moved| moved.entity()) else {
        return;
    };
    if !world.is_alive(body) {
        return;
    }
    if !world.is_alive(change.who) || carried_by(world, change.who) != Some(body) {
        teleport(world, body, at);
        if world.has_resource::<Floors>() {
            set_floor(world, body, floor);
        }
    }
    if let Some(area) = area
        && let Err(err) = move_entity(world, body, Some(area))
    {
        log::warn!("areas: a carried body is no area's: {err}");
    }
}

/// Gives what a failed change carried back as it was.
fn hand_back(world: &mut World, change: &mut Change) {
    if let Some(moved) = change.carried.take()
        && world.is_alive(moved.entity())
        && !move_back(world, &moved)
    {
        log::warn!("areas: a carried body is no area's: its own did not come back");
    }
}

/// The loaded area whose live map holds `at`, the first by name: the game's
/// own, where a leave lands.
fn area_at(world: &World, at: Vec2) -> Option<String> {
    let maps = world.get_resource::<TilemapRegistry>()?;
    let state = world.get_resource::<SaveState>()?;
    world
        .query::<&TilemapInstance>()
        .filter(|map| state.is_loaded(&map.id))
        .filter(|map| {
            maps.get(&map.id)
                .is_some_and(|data| data.cell_at(map.origin, at).is_some())
        })
        .map(|map| map.id.clone())
        .min()
}

/// The place's spot: a point, a rect's centre, a route's first stop.
fn spot(shape: &PlaceShape) -> Option<Vec2> {
    match shape {
        PlaceShape::Point(point) => Some(*point),
        PlaceShape::Rect { min, size } => Some(*min + *size * 0.5),
        PlaceShape::Route(stops) => stops.first().copied(),
        // A shape a later format adds lands at none.
        _ => None,
    }
}

/// Moves `change` a phase on; false once it is done.
fn advance(world: &mut World, change: &mut Change) -> bool {
    let (settings, spawner) = {
        let areas = world.resource::<Areas>();
        (areas.settings, Rc::clone(&areas.spawner))
    };
    let dt = world.get_resource::<Time>().map_or(0.0, Time::real_delta);
    match &mut change.phase {
        Phase::Out { elapsed } => {
            *elapsed += dt;
            let progress = if settings.fade_out > 0.0 {
                (*elapsed / settings.fade_out).min(1.0)
            } else {
                1.0
            };
            // A cover something else left up, a cutscene's fade, is not
            // lifted to be laid again.
            let covered = world
                .get_resource::<ScreenFade>()
                .map_or(0.0, |fade| fade.0.progress);
            let progress = progress.max(covered.min(1.0));
            set_fade(world, progress, settings.color);
            if progress < 1.0 {
                return true;
            }
            // Covered: the room left goes into its kept record, the
            // destination's load begins.
            match take_along(world, change.who) {
                Ok(carried) => change.carried = carried,
                Err(err) => {
                    fail(
                        world,
                        format!("what the traveller carries cannot leave: {err}; staying there"),
                    );
                    lift(world, change, None);
                    return true;
                }
            }
            if let Some(from) = change.from.clone()
                && let Err(err) = world.unload_room(&from)
            {
                fail(world, format!("unloading `{from}`: {err}; staying there"));
                hand_back(world, change);
                lift(world, change, None);
                return true;
            }
            let (room, place) = match &change.to {
                Destination::Place { room, place } => (room.clone(), place.clone()),
                // A leave (redo 8.4): the traveller lands on the game's map.
                &Destination::Out(at) => {
                    land(world, change.who, at, Some(0));
                    let area = area_at(world, at);
                    hand_over(world, change, area.as_deref(), at, 0);
                    let areas = world.resource_mut::<Areas>();
                    areas.current = None;
                    areas.last_error = None;
                    let announce = AreaChanged {
                        from: change.from.clone(),
                        to: None,
                    };
                    lift(world, change, Some(announce));
                    return true;
                }
            };
            let known = world
                .get_resource::<RoomRegistry>()
                .is_some_and(|rooms| rooms.place(&room, &place).is_some());
            if !known {
                go_back(
                    world,
                    change,
                    &*spawner,
                    format!("room `{room}` has no place `{place}`"),
                );
                return true;
            }
            match spawner.begin(world, &room, settings.origin) {
                Ok(load) => change.phase = Phase::Loading { load },
                Err(err) => {
                    go_back(world, change, &*spawner, format!("loading `{room}`: {err}"));
                    return true;
                }
            }
            advance(world, change)
        }
        Phase::Loading { load } => {
            let done = match settings.slice {
                Slice::Objects(objects) => spawner.next(world, load, objects),
                Slice::Millis(ms) => {
                    let started = Instant::now();
                    loop {
                        match spawner.next(world, load, 1) {
                            Ok(false) if started.elapsed().as_secs_f32() * 1000.0 < ms => {}
                            other => break other,
                        }
                    }
                }
            };
            let Destination::Place { room, .. } = &change.to else {
                unreachable!("a leave loads no room");
            };
            let room = room.clone();
            match done {
                Ok(false) => return true,
                Ok(true) => {}
                Err(err) => {
                    go_back(world, change, &*spawner, format!("loading `{room}`: {err}"));
                    return true;
                }
            }
            let Phase::Loading { load } =
                std::mem::replace(&mut change.phase, Phase::Out { elapsed: 0.0 })
            else {
                unreachable!("the phase is the load's");
            };
            let spawned = match load.finish(world) {
                Ok(spawned) => spawned,
                Err(err) => {
                    let _ = world.despawn_room(&room);
                    go_back(world, change, &*spawner, format!("loading `{room}`: {err}"));
                    return true;
                }
            };
            if let Err(err) = spawner.enter(world, &room) {
                // The room's kept record stays kept: put it away unentered.
                let _ = world.despawn_room(&room);
                go_back(
                    world,
                    change,
                    &*spawner,
                    format!("entering `{room}`: {err}"),
                );
                return true;
            }
            let Destination::Place { place, .. } = &change.to else {
                unreachable!("a leave loads no room");
            };
            let place = spawned.place(place);
            let at = place
                .and_then(|place| spot(&place.shape))
                .unwrap_or(Vec2::ZERO);
            let floor = place.map_or(0, |place| place.floor);
            land(world, change.who, at, Some(floor));
            hand_over(world, change, Some(&room), at, floor);
            let areas = world.resource_mut::<Areas>();
            areas.current = Some(room.clone());
            areas.last_error = None;
            let announce = AreaChanged {
                from: change.from.clone(),
                to: Some(room),
            };
            lift(world, change, Some(announce));
            true
        }
        Phase::In { elapsed, announce } => {
            // Kept on the resource: a game's pause may outlast the change.
            if let Some(event) = announce.take() {
                world.resource_mut::<Areas>().announce.push(event);
            }
            *elapsed += dt;
            let progress = if settings.fade_in > 0.0 {
                (1.0 - *elapsed / settings.fade_in).max(0.0)
            } else {
                0.0
            };
            set_fade(world, progress, settings.color);
            progress > 0.0
        }
    }
}

/// Puts `who` at `at`, under a `Floors` table on `floor` when given, its
/// place's, a climb it was on dropped (redo 8.13), what it carries as it
/// held it, and cuts the camera to it.
fn land(world: &mut World, who: Entity, at: Vec2, floor: Option<i8>) {
    if world.is_alive(who) {
        let by = at - point_of(world, who);
        world.remove_component::<Climb>(who);
        teleport(world, who, at);
        let body = carried_by(world, who);
        if let Some(body) = body {
            let held = point_of(world, body);
            teleport(world, body, held + by);
        }
        if let Some(floor) = floor
            && world.has_resource::<Floors>()
        {
            for entity in [who].into_iter().chain(body) {
                set_floor(world, entity, floor);
            }
        }
    }
    if let Some(camera) = world.get_resource_mut::<CameraController>() {
        camera.cut_to(at);
    }
}

/// The fade begins to lift and the clock runs again from the next frame,
/// `announce` sent then.
fn lift(world: &mut World, change: &mut Change, announce: Option<AreaChanged>) {
    if let Some(time) = world.get_resource_mut::<Time>() {
        time.set_loading(false);
    }
    change.phase = Phase::In {
        elapsed: 0.0,
        announce,
    };
}

/// A change that failed after its unload: the room it left spawned and
/// entered again, the traveller back where it stood, the fade lifting.
fn go_back(world: &mut World, change: &mut Change, spawner: &dyn Spawner, error: String) {
    if let Phase::Loading { .. } = change.phase {
        let Phase::Loading { load } =
            std::mem::replace(&mut change.phase, Phase::Out { elapsed: 0.0 })
        else {
            unreachable!("the phase is the load's");
        };
        load.abandon(world);
    }
    fail(world, error);
    if let Some(from) = change.from.clone() {
        let origin = world.resource::<Areas>().settings.origin;
        let back = spawn_whole(world, spawner, &from, origin)
            .map_err(|err| err.to_string())
            .and_then(|_| spawner.enter(world, &from).map_err(|err| err.to_string()));
        if let Err(err) = back {
            log::error!("areas: going back to `{from}`: {err}");
        }
    }
    land(world, change.who, change.back, None);
    hand_back(world, change);
    lift(world, change, None);
}

/// The driver's script hooks: the `areas` probe and the `travel` action.
fn register_hooks(world: &mut World) {
    use serde_json::{Value, json};
    world.add_script_probe(
        "areas",
        "The areas driver: `{room, changing, error}`, the room it is in, whether a change is in flight and the last change's error.",
        |world, _| {
            Ok(world.get_resource::<Areas>().map_or(Value::Null, |areas| {
                json!({
                    "room": areas.current,
                    "changing": areas.busy,
                    "error": areas.last_error,
                })
            }))
        },
    );
    world.add_script_action(
        "travel",
        "Asks for a travel: `{\"to\": \"<room>.<place>\", \"who\": slot or tag}`; fails as the kit's request refuses.",
        |world, args| {
            let to = args["to"].as_str().ok_or("`to`: `<room>.<place>`")?;
            let who = match &args["who"] {
                Value::Number(slot) => {
                    let slot = slot.as_u64().ok_or("`who`: a slot number or a tag")?;
                    world
                        .query::<(Entity, &Transform)>()
                        .map(|(entity, _)| entity)
                        .find(|entity| u64::from(entity.id()) == slot)
                        .ok_or_else(|| format!("no entity in slot {slot}"))?
                }
                Value::String(tag) => world
                    .query::<(Entity, &Tags)>()
                    .filter(|(_, tags)| tags.has(tag))
                    .map(|(entity, _)| entity)
                    .min_by_key(|entity| entity.id())
                    .ok_or_else(|| format!("no entity holds `{tag}`"))?,
                _ => return Err("`who`: a slot number or a tag".to_owned()),
            };
            request_travel(world, who, to).map_err(|err| err.to_string())
        },
    );
}

#[cfg(test)]
#[path = "tests/areas.rs"]
mod tests;
