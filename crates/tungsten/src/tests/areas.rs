use super::*;
use serde_json::json;
use tungsten_core::assets::room::Room;
use tungsten_core::save::{CaptureError, capture_world, on_area_unload};
use tungsten_core::{
    CameraState, CommandBuffer, Config, EventCursor, PrefabData, PrefabRegistry, system,
};

use crate::App;
use crate::kit::KitPlugins;
use crate::state::{GameState, StateContext, StateId, StateStack};
use crate::testing::Harness;

/// What each room's spawn gives its entities.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Spawned;

/// A frame, exact in binary so the fades land on whole frames.
const DT: f32 = 1.0 / 64.0;
/// Two frames' fade, each way.
const FADE: f32 = 2.0 / 64.0;

/// The rooms: `yard`, 8 by 4 cells of 16 px, with three barrels and the
/// places `door` and `gate`, a rect; `cellar`, with five barrels and the
/// place `stairs`.
fn rooms(world: &mut World) {
    let mut prefabs = PrefabRegistry::new();
    let barrel: PrefabData = serde_json::from_value(json!({ "tag": "barrel" })).unwrap();
    prefabs.insert("barrel".into(), barrel);
    world.insert_resource(prefabs);
    let barrels = |count: u32| -> Vec<serde_json::Value> {
        (0..count)
            .map(|i| json!({ "id": format!("barrel_{i}"), "prefab": "barrel", "at": [i, 1] }))
            .collect()
    };
    let yard = json!({ "version": 1, "cell": [16, 16], "size": [8, 4], "objects": barrels(3),
        "places": [{ "id": "door", "point": [7, 2] }, { "id": "gate", "rect": [4, 2, 2, 2] }] });
    let cellar = json!({ "version": 1, "cell": [16, 16], "size": [8, 4], "objects": barrels(5),
        "places": [{ "id": "stairs", "point": [1, 3] }] });
    for (id, room) in [("yard", yard), ("cellar", cellar)] {
        world
            .insert_room(id, Room::from_json(&room.to_string()).unwrap())
            .unwrap();
    }
}

/// A harness at [`DT`] with the kit and the driver, its fade `fade` each
/// way and `slice` objects a frame, the rooms, the yard entered and a
/// walker, unsaved, at `(20, 20)`.
fn rig(fade: f32, slice: usize) -> (Harness, Entity) {
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.add_plugins(KitPlugins::set());
    app.add_plugins(
        crate::PluginSet::new().with(
            AreasPlugin::new((Spawned,))
                .fade(fade, fade, [0.0, 0.0, 0.0, 1.0])
                .slice_objects(slice),
        ),
    );
    let mut harness = Harness::new(app);
    harness.set_dt(DT);
    rooms(harness.world_mut());
    start(harness.world_mut(), "yard").unwrap();
    let walker = harness
        .world_mut()
        .spawn_with((Transform::from_position(Vec2::new(20.0, 20.0)),));
    (harness, walker)
}

/// The fade's progress now, 0 without one.
fn fade_of(harness: &Harness) -> f32 {
    harness
        .world()
        .get_resource::<ScreenFade>()
        .map_or(0.0, |fade| fade.0.progress)
}

/// The cellar's objects spawned so far.
fn in_cellar(harness: &Harness) -> usize {
    let world = harness.world();
    world
        .get_resource::<tungsten_core::save::SaveState>()
        .map_or(0, |state| {
            (0..5)
                .filter(|i| {
                    state
                        .named_entity(tungsten_core::SaveId::authored(&format!(
                            "cellar.barrel_{i}"
                        )))
                        .is_some_and(|entity| world.is_alive(entity))
                })
                .count()
        })
}

fn room_of(harness: &Harness) -> Option<String> {
    harness
        .world()
        .resource::<Areas>()
        .current()
        .map(str::to_owned)
}

fn position_of(harness: &Harness, entity: Entity) -> Vec2 {
    harness.world().get::<Transform>(entity).unwrap().position
}

/// Steps until the change ends, at most 64 frames; the frames it took.
fn until_settled(harness: &mut Harness) -> u32 {
    for frame in 1..=64 {
        harness.step(1);
        if !changing(harness.world()) {
            return frame;
        }
    }
    panic!("the change never ended");
}

#[test]
fn the_change_runs_its_frames_from_fade_to_fade_at_a_fixed_slice() {
    let (mut harness, walker) = rig(FADE, 2);
    travel(harness.world_mut(), walker, "cellar.stairs").unwrap();
    let mut frames = Vec::new();
    for _ in 0..8 {
        harness.step(1);
        frames.push((
            fade_of(&harness),
            in_cellar(&harness),
            changing(harness.world()),
        ));
    }
    assert_eq!(
        frames,
        [
            (0.0, 0, true),  // the change begins: the clock stops
            (0.5, 0, true),  // the fade covers
            (1.0, 2, true),  // covered: the yard unloads, a slice of two
            (1.0, 4, true),  // another
            (1.0, 5, true),  // the last, then the entry
            (0.5, 5, true),  // the fade lifts
            (0.0, 5, false), // done
            (0.0, 5, false),
        ]
    );
    assert_eq!(room_of(&harness).as_deref(), Some("cellar"));
    assert!(
        !harness
            .world()
            .resource::<tungsten_core::save::SaveState>()
            .is_loaded("yard")
    );
}

#[test]
fn the_loading_stop_holds_the_clock_from_the_start_to_the_load() {
    let (mut harness, walker) = rig(FADE, 2);
    travel(harness.world_mut(), walker, "cellar.stairs").unwrap();
    let mut stopped = Vec::new();
    for _ in 0..7 {
        harness.step(1);
        let time = harness.world().resource::<Time>();
        stopped.push((time.is_loading(), time.delta() == 0.0));
    }
    // Set as the change begins and from the next frame on, released as the
    // fade begins to lift.
    assert_eq!(
        stopped,
        [
            (true, false),
            (true, true),
            (true, true),
            (true, true),
            (false, true),
            (false, false),
            (false, false),
        ]
    );
}

/// A screen to push, which does nothing.
struct Menu;

impl GameState for Menu {
    fn id(&self) -> StateId {
        "menu"
    }

    fn on_enter(&mut self, _: &mut StateContext) {}

    fn on_exit(&mut self, _: &mut StateContext) {}

    fn update(&mut self, _: &mut World) {}
}

#[test]
fn a_travel_waits_while_the_screens_change() {
    let (mut harness, walker) = rig(0.0, 8);
    harness
        .world_mut()
        .resource_mut::<StateStack>()
        .request_push(Menu);
    travel(harness.world_mut(), walker, "cellar.stairs").unwrap();
    harness.step(1);
    assert!(!changing(harness.world()), "a screen change waits");
    harness.step(1);
    assert!(changing(harness.world()), "settled: the change begins");
    assert!(
        !crate::screens::idle(harness.world()),
        "and the screens wait on it"
    );
    until_settled(&mut harness);
    assert!(crate::screens::idle(harness.world()));
}

#[test]
fn the_traveller_lands_at_the_places_spot_and_the_camera_cuts_to_it() {
    let (mut harness, walker) = rig(0.0, 8);
    travel(harness.world_mut(), walker, "yard.gate").unwrap();
    until_settled(&mut harness);
    // A rect's centre: cells 4 to 6 by 2 to 4, 16 px each.
    let gate = Vec2::new(80.0, 48.0);
    assert_eq!(position_of(&harness, walker), gate);
    harness.step(1);
    // The view's top-left: the spot at the centre of its 1280 by 720.
    let view = harness.world().resource::<CameraState>();
    assert_eq!(view.position + Vec2::new(640.0, 360.0) / view.zoom, gate);
}

#[test]
fn a_capture_waits_while_the_destination_loads() {
    let (mut harness, walker) = rig(0.0, 2);
    travel(harness.world_mut(), walker, "cellar.stairs").unwrap();
    harness.step(2);
    assert_eq!(in_cellar(&harness), 2, "mid-load");
    assert_eq!(
        capture_world(harness.world()).unwrap_err(),
        CaptureError::Loading {
            area: "cellar".to_owned()
        }
    );
    until_settled(&mut harness);
    assert!(capture_world(harness.world()).is_ok());
}

/// What a fixed-step reader saw of the changes.
#[derive(Debug, Default)]
struct Seen(Vec<AreaChanged>, Option<EventCursor<AreaChanged>>);

fn read_changes(world: &mut World) {
    let mut cursor = world.resource_mut::<Seen>().1.take().unwrap_or_default();
    let read: Vec<AreaChanged> = cursor
        .read(world.resource::<EventQueue<AreaChanged>>())
        .cloned()
        .collect();
    let seen = world.resource_mut::<Seen>();
    seen.0.extend(read);
    seen.1 = Some(cursor);
}

#[test]
fn area_changed_reaches_a_fixed_step_reader() {
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.add_plugins(KitPlugins::set());
    app.add_plugins(
        crate::PluginSet::new().with(
            AreasPlugin::new((Spawned,))
                .fade(FADE, FADE, [0.0, 0.0, 0.0, 1.0])
                .slice_objects(2),
        ),
    );
    app.add_system_to(Stage::FixedUpdate, system("read_changes", read_changes));
    let mut harness = Harness::new(app);
    harness.set_dt(DT);
    harness.world_mut().insert_resource(Seen::default());
    rooms(harness.world_mut());
    start(harness.world_mut(), "yard").unwrap();
    let walker = harness
        .world_mut()
        .spawn_with((Transform::from_position(Vec2::ZERO),));
    travel(harness.world_mut(), walker, "cellar.stairs").unwrap();
    until_settled(&mut harness);
    harness.step(2);
    assert_eq!(
        harness.world().resource::<Seen>().0,
        [AreaChanged {
            from: Some("yard".to_owned()),
            to: "cellar".to_owned()
        }]
    );
}

#[test]
fn start_enters_the_first_room_at_once() {
    let (harness, _) = rig(FADE, 2);
    assert_eq!(room_of(&harness).as_deref(), Some("yard"));
    assert!(!changing(harness.world()));
    assert_eq!(fade_of(&harness), 0.0, "no fade");
    let state = harness.world().resource::<tungsten_core::save::SaveState>();
    assert!(state.is_loaded("yard") && !state.is_loading("yard"));
    // A World without the driver has none to start.
    let mut bare = World::new();
    rooms(&mut bare);
    assert!(matches!(
        start(&mut bare, "yard"),
        Err(StartError::NoDriver)
    ));
}

#[test]
fn a_failed_entry_returns_the_traveller_to_the_room_it_left_with_the_clock_released() {
    let (mut harness, walker) = rig(FADE, 2);
    // A change the yard keeps: a barrel moved before leaving.
    let barrel = harness
        .world()
        .resource::<tungsten_core::save::SaveState>()
        .named_entity(tungsten_core::SaveId::authored("yard.barrel_1"))
        .unwrap();
    harness
        .world_mut()
        .get_mut::<Transform>(barrel)
        .unwrap()
        .position = Vec2::new(99.0, 7.0);
    travel(harness.world_mut(), walker, "cellar.nowhere").unwrap();
    until_settled(&mut harness);
    let areas = harness.world().resource::<Areas>();
    assert_eq!(areas.current(), Some("yard"));
    assert!(areas.last_error().unwrap().contains("no place `nowhere`"));
    assert_eq!(position_of(&harness, walker), Vec2::new(20.0, 20.0));
    assert!(!harness.world().resource::<Time>().is_loading());
    assert_eq!(fade_of(&harness), 0.0);
    // The yard went into its record and came back with the barrel moved.
    let again = harness
        .world()
        .resource::<tungsten_core::save::SaveState>()
        .named_entity(tungsten_core::SaveId::authored("yard.barrel_1"))
        .unwrap();
    assert_ne!(again, barrel);
    assert_eq!(position_of(&harness, again), Vec2::new(99.0, 7.0));
    assert_eq!(in_cellar(&harness), 0, "the cellar's load abandoned");
}

/// An unload hook that queues a command, which fails the unload.
fn queue_a_spawn(world: &mut World, _: &str) {
    world.resource_mut::<CommandBuffer>().spawn();
}

#[test]
fn a_failed_unload_ends_the_change_in_the_room_it_left() {
    let (mut harness, walker) = rig(FADE, 2);
    on_area_unload(harness.world_mut(), "queue", queue_a_spawn);
    let barrel = harness
        .world()
        .resource::<tungsten_core::save::SaveState>()
        .named_entity(tungsten_core::SaveId::authored("yard.barrel_0"))
        .unwrap();
    travel(harness.world_mut(), walker, "cellar.stairs").unwrap();
    until_settled(&mut harness);
    let areas = harness.world().resource::<Areas>();
    assert_eq!(areas.current(), Some("yard"));
    assert!(areas.last_error().unwrap().contains("unloading `yard`"));
    assert!(harness.world().is_alive(barrel), "the yard never left");
    assert_eq!(position_of(&harness, walker), Vec2::new(20.0, 20.0));
    assert!(!harness.world().resource::<Time>().is_loading());
    assert_eq!(in_cellar(&harness), 0);
}

#[test]
fn a_travel_refused_before_its_fade_changes_nothing() {
    let (mut harness, walker) = rig(FADE, 2);
    travel(harness.world_mut(), walker, "attic.hatch").unwrap();
    harness.step(1);
    let areas = harness.world().resource::<Areas>();
    assert!(!areas.changing());
    assert!(areas.last_error().unwrap().contains("no room `attic`"));
    assert_eq!(fade_of(&harness), 0.0);
    assert!(!harness.world().resource::<Time>().is_loading());
    // The probe reads it.
    let probe = tungsten_core::script::ScriptHooks::read_probe(
        harness.world(),
        "areas",
        &serde_json::Value::Null,
    )
    .unwrap();
    assert_eq!(probe["room"], json!("yard"));
    assert_eq!(probe["changing"], json!(false));
}

/// A population in the yard (redo 8.9's second part, §2.8): its two
/// members made at its first entry, at home at the gate; a travel to the
/// cellar takes them out into rows before the yard's capture; the way back
/// promotes them there again.
#[test]
fn a_travel_takes_the_rooms_members_out_and_back() {
    use crate::kit::sim::{Member, Population, PopulationEntry, SimPlugins};

    let mut app = App::new(Config::default()).expect("App::new failed");
    app.add_plugins(KitPlugins::set());
    app.add_plugins(SimPlugins::set());
    app.add_plugins(
        crate::PluginSet::new().with(
            AreasPlugin::new((Spawned,))
                .fade(FADE, FADE, [0.0, 0.0, 0.0, 1.0])
                .slice_objects(4),
        ),
    );
    let mut harness = Harness::new(app);
    harness.set_dt(DT);
    let world = harness.world_mut();
    rooms(world);
    let villager: PrefabData = serde_json::from_value(json!({ "tag": "villager" })).unwrap();
    world
        .resource_mut::<PrefabRegistry>()
        .insert("villager".into(), villager);
    let folk: PopulationEntry = serde_json::from_value(json!({ "area": "yard", "groups": [
        { "prefab": "villager", "count": 2, "home": "yard.gate" }
    ] }))
    .unwrap();
    world
        .resource_mut::<tungsten_core::DataRegistry>()
        .insert("folk", folk);
    harness.step(1);
    start(harness.world_mut(), "yard").unwrap();
    let members = |harness: &Harness| -> Vec<(String, Vec2)> {
        let world = harness.world();
        let mut all: Vec<(String, Vec2)> = world
            .query::<(Entity, &Member)>()
            .map(|(entity, member)| {
                let at = world.get::<Transform>(entity).unwrap().position;
                (member.key().to_owned(), at)
            })
            .collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    };
    let gate = Vec2::new(80.0, 48.0);
    let home = vec![("yard.0.0".to_owned(), gate), ("yard.0.1".to_owned(), gate)];
    assert_eq!(members(&harness), home);
    let walker = harness
        .world_mut()
        .spawn_with((Transform::from_position(Vec2::new(20.0, 20.0)),));
    travel(harness.world_mut(), walker, "cellar.stairs").unwrap();
    until_settled(&mut harness);
    assert_eq!(room_of(&harness).as_deref(), Some("cellar"));
    assert!(members(&harness).is_empty(), "out with the yard");
    let save = serde_json::to_value(capture_world(harness.world()).unwrap()).unwrap();
    assert_eq!(
        save["resources"]["population"]["keys"],
        json!(["yard.0.0", "yard.0.1"])
    );
    let spawns = save["areas"]["yard"]["spawns"].to_string();
    assert!(!spawns.contains("member"), "{spawns}");
    travel(harness.world_mut(), walker, "yard.door").unwrap();
    until_settled(&mut harness);
    assert_eq!(members(&harness), home, "back at the gate");
    assert!(harness.world().resource::<Population>().is_empty());
}

#[test]
fn stairway_travel_lands_on_its_places_floor() {
    use tungsten_core::{Climb, Floor, Floors, PhysicsLayers, floor_of};
    // The attic's loft is on its floor 1: a traveller lands there on floor
    // 1, under the attic's table, a climb it was on dropped; back in the
    // yard, which has no floors, on floor 0.
    let (mut harness, walker) = rig(0.0, 8);
    let world = harness.world_mut();
    world.insert_resource(PhysicsLayers::new([
        ("world".to_owned(), 0),
        ("world_1".to_owned(), 1),
    ]));
    let attic = json!({ "version": 1, "cell": [16, 16], "size": [8, 4],
        "floors": { "base": ["world"], "levels": [{ "floor": 1, "layers": ["world_1"] }] },
        "places": [{ "id": "loft", "point": [3, 1], "floor": 1 }] });
    world
        .insert_room("attic", Room::from_json(&attic.to_string()).unwrap())
        .unwrap();
    world.insert(
        walker,
        Climb {
            to: Vec2::new(500.0, 500.0),
            floor: 1,
            left: 30.0,
        },
    );
    travel(world, walker, "attic.loft").unwrap();
    until_settled(&mut harness);
    assert_eq!(room_of(&harness), Some("attic".to_owned()));
    assert!(!harness.world().has::<Climb>(walker), "its climb dropped");
    assert!(harness.world().has_resource::<Floors>());
    assert_eq!(position_of(&harness, walker), Vec2::new(48.0, 16.0));
    assert_eq!(floor_of(harness.world(), walker), 1);
    travel(harness.world_mut(), walker, "yard.door").unwrap();
    until_settled(&mut harness);
    assert_eq!(room_of(&harness), Some("yard".to_owned()));
    assert_eq!(harness.world().get::<Floor>(walker), Some(&Floor(0)));
}

#[test]
#[ignore = "kit-debug-pass F2"]
fn area_changed_waits_for_the_first_frame_whose_clock_runs_under_a_pause() {
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.add_plugins(KitPlugins::set());
    app.add_plugins(
        crate::PluginSet::new().with(
            AreasPlugin::new((Spawned,))
                .fade(FADE, FADE, [0.0, 0.0, 0.0, 1.0])
                .slice_objects(2),
        ),
    );
    app.add_system_to(Stage::FixedUpdate, system("read_changes", read_changes));
    let mut harness = Harness::new(app);
    harness.set_dt(DT);
    harness.world_mut().insert_resource(Seen::default());
    rooms(harness.world_mut());
    start(harness.world_mut(), "yard").unwrap();
    let walker = harness
        .world_mut()
        .spawn_with((Transform::from_position(Vec2::ZERO),));
    travel(harness.world_mut(), walker, "cellar.stairs").unwrap();
    // The game pauses as the change begins and stays paused past its end.
    harness.world_mut().resource_mut::<Time>().set_paused(true);
    until_settled(&mut harness);
    assert_eq!(room_of(&harness).as_deref(), Some("cellar"));
    harness.step(3);
    assert!(
        harness.world().resource::<Seen>().0.is_empty(),
        "no fixed step ran under the pause"
    );
    harness.world_mut().resource_mut::<Time>().set_paused(false);
    harness.step(4);
    assert!(
        harness.world().resource::<Time>().delta() > 0.0,
        "the clock runs again"
    );
    assert_eq!(
        harness.world().resource::<Seen>().0,
        [AreaChanged {
            from: Some("yard".to_owned()),
            to: "cellar".to_owned()
        }],
        "sent in the first frame whose clock runs, so a fixed-step reader sees it"
    );
}

#[test]
#[ignore = "kit-debug-pass F6"]
fn a_travel_keeps_the_frame_covered_when_a_cutscene_left_it_faded_out() {
    use crate::kit::{Cutscene, cutscene};

    let (mut harness, walker) = rig(FADE, 2);
    let dark: Cutscene =
        serde_json::from_value(json!({ "steps": [{ "fade": { "to": 1.0, "time": 0.0 } }] }))
            .unwrap();
    harness
        .world_mut()
        .resource_mut::<tungsten_core::DataRegistry>()
        .insert("dark", dark);
    assert!(cutscene::play(harness.world_mut(), "dark", None, None));
    for _ in 0..8 {
        if cutscene::running(harness.world()).is_some() {
            harness.step(1);
        }
    }
    assert_eq!(cutscene::running(harness.world()), None);
    assert_eq!(
        fade_of(&harness),
        1.0,
        "the cutscene left the frame covered"
    );
    travel(harness.world_mut(), walker, "cellar.stairs").unwrap();
    let mut frames = Vec::new();
    for _ in 0..16 {
        if room_of(&harness).as_deref() != Some("cellar") {
            harness.step(1);
            frames.push(fade_of(&harness));
        }
    }
    assert_eq!(room_of(&harness).as_deref(), Some("cellar"));
    assert!(
        frames.iter().all(|&progress| progress == 1.0),
        "the frame stays covered from the cutscene's fade to the room's change: {frames:?}"
    );
}
