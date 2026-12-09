//! Travel between rooms (8.1's third plan): [`AreasPlugin`]'s driver takes
//! the kit's travel request ([`TravelRequest`](crate::kit::TravelRequest),
//! which the `travel` cue action and [`travel`] write) and changes rooms
//! behind a fade, one room loaded through it at a time, at `(0, 0)`.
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

use std::rc::Rc;
use std::time::Instant;

use glam::Vec2;
use tungsten_core::assets::room::{PlaceShape, RoomLoad, RoomRegistry, SpawnedRoom};
use tungsten_core::physics::{Position, teleport};
use tungsten_core::post::{FadeParams, ScreenFade};
use tungsten_core::save::{AreaError, RestoreError, enter_area};
use tungsten_core::schedule::names::{STATE_DISPATCHER, UI_STATE_ROOTS};
use tungsten_core::{
    Bundle, CameraController, Climb, Entity, EventQueue, Floors, Plugin, Schedule, Stage, Time,
    Transform, World, set_floor, system,
};

use crate::kit::{Tags, Travel, TravelError, TravelRequest, may_travel, request_travel};

/// [`AreasPlugin`]'s system, in `PreUpdate` before the UI's roots and the
/// state dispatcher, where the frame's command buffer is empty after the
/// last frame's flush. Nothing orders it before a game's own `PreUpdate`
/// systems: one that queues a command goes after it by name, or the room's
/// unload refuses the buffer and the traveller stays.
pub const AREAS_TRAVEL: &str = "areas_travel";

/// A room change done (8.1's third plan): the room left, none for the
/// first, and the room entered. Sent in the first frame whose game clock
/// runs after the load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AreaChanged {
    /// The room left.
    pub from: Option<String>,
    /// The room entered.
    pub to: String,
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
}

/// The spawn a change gives each room's instance and objects, its bundle's
/// type erased.
trait Spawner {
    fn begin(&self, world: &mut World, room: &str) -> Result<RoomLoad, AreaError>;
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
    fn begin(&self, world: &mut World, room: &str) -> Result<RoomLoad, AreaError> {
        world.begin_room(room, Vec2::ZERO, &self.0)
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

/// A change in flight.
struct Change {
    travel: Travel,
    from: Option<String>,
    /// The traveller's point before the change, where a failed one puts it
    /// back.
    back: Vec2,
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
    /// The room the driver last entered.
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
            },
        }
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
            announce: Vec::new(),
            last_error: None,
            settings: self.settings,
            spawner: Rc::new(WithBundle(self.with.clone())),
        });
        world.register_event::<AreaChanged>();
        register_hooks(world);
        // A restore replaces the run a kept announcement spoke of.
        tungsten_core::save::on_restore(world, "areas_announce", |world| {
            if let Some(areas) = world.get_resource_mut::<Areas>() {
                areas.announce.clear();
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
/// `(0, 0)` with the plugin's bundle, then entered, and the room the
/// driver is in. No fade; a change waiting goes on waiting.
///
/// # Errors
///
/// [`StartError::NoDriver`] without [`AreasPlugin`]; the spawn's or the
/// entry's error, with the room spawned up to it.
pub fn start(world: &mut World, room: &str) -> Result<SpawnedRoom, StartError> {
    let spawner = world
        .get_resource::<Areas>()
        .map(|areas| Rc::clone(&areas.spawner))
        .ok_or(StartError::NoDriver)?;
    let spawned = spawn_whole(world, &*spawner, room).map_err(StartError::Area)?;
    spawner.enter(world, room).map_err(StartError::Entry)?;
    let areas = world.resource_mut::<Areas>();
    areas.current = Some(room.to_owned());
    areas.announce.clear();
    Ok(spawned)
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

/// Whether a change is in flight.
#[must_use]
pub fn changing(world: &World) -> bool {
    world.get_resource::<Areas>().is_some_and(Areas::changing)
}

/// Spawns `room` whole at `(0, 0)`: its load begun, every object, finished.
fn spawn_whole(
    world: &mut World,
    spawner: &dyn Spawner,
    room: &str,
) -> Result<SpawnedRoom, AreaError> {
    let mut load = spawner.begin(world, room)?;
    if let Err(err) = spawner.next(world, &mut load, usize::MAX) {
        load.abandon(world);
        return Err(err);
    }
    load.finish(world)
}

/// [`AREAS_TRAVEL`]: a change in flight a phase on, else a travel waiting
/// started once the screens settle.
fn areas_travel(world: &mut World) {
    let Some(areas) = world.get_resource_mut::<Areas>() else {
        return;
    };
    let Some(mut change) = areas.change.take() else {
        announce(world);
        let waiting = world
            .get_resource::<TravelRequest>()
            .is_some_and(|request| request.waiting().is_some());
        if waiting && crate::screens::settled(world) {
            begin(world);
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
    let back = point_of(world, travel.who);
    if let Some(time) = world.get_resource_mut::<Time>() {
        time.set_loading(true);
    }
    let areas = world.resource_mut::<Areas>();
    areas.change = Some(Change {
        travel,
        from: areas.current.clone(),
        back,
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
            if let Some(from) = change.from.clone()
                && let Err(err) = world.unload_room(&from)
            {
                fail(world, format!("unloading `{from}`: {err}; staying there"));
                lift(world, change, None);
                return true;
            }
            let room = change.travel.room.clone();
            let place = change.travel.place.clone();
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
            match spawner.begin(world, &room) {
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
            let room = change.travel.room.clone();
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
            let place = spawned.place(&change.travel.place);
            let at = place
                .and_then(|place| spot(&place.shape))
                .unwrap_or(Vec2::ZERO);
            let floor = place.map_or(0, |place| place.floor);
            land(world, change.travel.who, at, Some(floor));
            let areas = world.resource_mut::<Areas>();
            areas.current = Some(room.clone());
            areas.last_error = None;
            let announce = AreaChanged {
                from: change.from.clone(),
                to: room,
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
/// place's, a climb it was on dropped (redo 8.13), and cuts the camera to
/// it.
fn land(world: &mut World, who: Entity, at: Vec2, floor: Option<i8>) {
    if world.is_alive(who) {
        world.remove_component::<Climb>(who);
        teleport(world, who, at);
        if let Some(floor) = floor
            && world.has_resource::<Floors>()
        {
            set_floor(world, who, floor);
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
        let back = spawn_whole(world, spawner, &from)
            .map_err(|err| err.to_string())
            .and_then(|_| spawner.enter(world, &from).map_err(|err| err.to_string()));
        if let Err(err) = back {
            log::error!("areas: going back to `{from}`: {err}");
        }
    }
    land(world, change.travel.who, change.back, None);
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
