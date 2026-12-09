use serde_json::{Value, json};
use tungsten_core::camera::{CameraState, update as draw};
use tungsten_core::physics::{Collider, PrevPosition, RigidBodyBundle};
use tungsten_core::{AudioCommand, CommandBuffer, ShakeEvent, SoundData, Stage, Transform};

use super::*;
use crate::damage::health::Health;
use crate::foundation::plugins::KitPlugins;
use crate::foundation::trace::KitTrace;
use crate::overlap::hit::{HitShape, Hitbox, Hurtbox};
use crate::react::counters::Flags;
use crate::story::dialogue::Speaker;
use crate::story::say::Barks;
use crate::story::travel::{TravelError, request_travel};

/// The window the camera draws in.
const WINDOW: Vec2 = Vec2::new(640.0, 360.0);

/// The cutscenes a test saw end, in order.
#[derive(Default)]
struct Seen(Vec<CutsceneEnded>);

/// A World with every kit plugin, a clock, commands, a trace, audio with
/// the sounds `theme` and `blip`, the shake queue, the speaker `keeper`
/// and the two-line conversation `chat`.
fn rig() -> (World, Schedule) {
    rig_with(|_, _| {})
}

/// [`rig`] with `more` built after the kit's plugins.
fn rig_with(more: impl FnOnce(&mut Schedule, &mut World)) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    world.insert_resource(AudioCommands::new());
    world.insert_resource(Seen::default());
    world.register_event::<ShakeEvent>();
    let mut sounds = SoundRegistry::new();
    for id in ["theme", "blip"] {
        let data = SoundData {
            samples: vec![0.0; 4],
            sample_rate: 44_100,
            channels: 1,
        };
        sounds.register(id.to_owned(), data, 1.0, false);
    }
    world.insert_resource(sounds);
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    more(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let chat: Conversation = serde_json::from_value(json!({
        "speaker": "keeper", "start": "hi", "nodes": { "hi": { "lines": ["Evening.", "Cold one."] } }
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("keeper", Speaker::new("Old Tamsin"));
    data.insert("chat", chat);
    (world, schedule)
}

/// `value` as the `cutscenes` entry `id`.
fn add(world: &mut World, id: &str, value: Value) {
    let cutscene: Cutscene = serde_json::from_value(value).unwrap_or_else(|e| panic!("{id}: {e}"));
    world.resource_mut::<DataRegistry>().insert(id, cutscene);
}

/// One fixed step of `dt`: the commands flushed, the cutscenes that ended
/// noted, the events turned over.
fn step_by(world: &mut World, schedule: &mut Schedule, dt: f32) {
    world.resource_mut::<Time>().advance_frame(dt);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    let ended: Vec<CutsceneEnded> = world
        .resource::<EventQueue<CutsceneEnded>>()
        .iter_current()
        .cloned()
        .collect();
    world.resource_mut::<Seen>().0.extend(ended);
    world.flush_events();
}

fn step(world: &mut World, schedule: &mut Schedule) {
    step_by(world, schedule, 1.0 / 60.0);
}

fn seen(world: &World) -> Vec<(String, bool)> {
    world
        .resource::<Seen>()
        .0
        .iter()
        .map(|ended| (ended.id.clone(), ended.skipped))
        .collect()
}

fn flag(world: &World, name: &str) -> bool {
    world
        .get_resource::<Flags>()
        .is_some_and(|flags| flags.has(name))
}

/// A cue step setting game flag `name`.
fn set(name: &str) -> Value {
    json!({ "cue": [{ "flag": { "name": name, "target": "game" } }] })
}

/// The steps the trace saw skipped with `why`.
fn skips(world: &World, why: &str) -> usize {
    world
        .resource::<KitTrace>()
        .iter()
        .filter(|entry| matches!(entry.kind, TraceKind::Skipped { why: w, .. } if w == why))
        .count()
}

fn at(world: &World, entity: Entity) -> Vec2 {
    world.get::<Transform>(entity).unwrap().position
}

/// An entity tagged `name` at `point`.
fn tagged(world: &mut World, name: &str, point: Vec2) -> Entity {
    world.spawn_with((Transform::from_position(point), Tag::new(name)))
}

#[test]
fn a_cutscene_runs_its_steps_in_order_and_waits() {
    for dt in [1.0 / 60.0, 1.0 / 30.0] {
        let (mut world, mut schedule) = rig();
        add(
            &mut world,
            "order",
            json!({ "steps": [set("a"), { "wait": 0.5 }, set("b"), { "wait": "all" }, set("c")] }),
        );
        assert!(play(&mut world, "order", None, None));
        assert_eq!(running(&world), Some("order"));
        assert!(!flag(&world, "a"), "its steps wait for the tick");
        step_by(&mut world, &mut schedule, dt);
        assert!(flag(&world, "a") && !flag(&world, "b"));
        let steps = (0.5 / dt).round() as usize;
        for _ in 1..steps {
            step_by(&mut world, &mut schedule, dt);
        }
        assert!(!flag(&world, "b"), "{dt}: the wait holds until 0.5 s");
        assert!(seen(&world).is_empty());
        step_by(&mut world, &mut schedule, dt);
        assert!(
            flag(&world, "b") && flag(&world, "c"),
            "{dt}: nothing runs, so `all` passes"
        );
        assert_eq!(running(&world), None);
        assert_eq!(seen(&world), [("order".to_owned(), false)]);
    }
}

#[test]
fn a_move_writes_the_actors_position_each_step_and_ends_on_its_point() {
    let (mut world, mut schedule) = rig();
    let puppet = world.spawn_with((
        Transform::from_position(Vec2::ZERO),
        Position(Vec2::ZERO),
        PrevPosition(Vec2::ZERO),
    ));
    add(
        &mut world,
        "walk",
        json!({ "steps": [
            { "move": { "who": "self", "to": [60, 0], "time": 0.5, "ease": "linear" } },
            { "wait": "all" },
            { "move": { "who": "self", "by": [0, 30], "time": 0.25, "ease": "linear" } }
        ] }),
    );
    assert!(play(&mut world, "walk", Some(puppet), None));
    step(&mut world, &mut schedule);
    assert_eq!(at(&world, puppet), Vec2::ZERO, "the move began at the tick");
    for k in 1..=29 {
        step(&mut world, &mut schedule);
        let x = 120.0 * k as f32 / 60.0;
        let point = world.get::<Position>(puppet).unwrap().0;
        assert!((point.x - x).abs() < 1e-3 && point.y == 0.0, "{k}: {point}");
        assert_eq!(world.get::<PrevPosition>(puppet).unwrap().0, point);
        assert_eq!(at(&world, puppet), point, "its drawn point with it");
    }
    step(&mut world, &mut schedule);
    assert_eq!(
        at(&world, puppet),
        Vec2::new(60.0, 0.0),
        "exactly on its point"
    );
    for _ in 0..15 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(at(&world, puppet), Vec2::new(60.0, 30.0));
    assert_eq!(seen(&world), [("walk".to_owned(), false)]);
}

#[test]
fn a_puppets_move_is_where_overlaps_and_hits_see_it() {
    let (mut world, mut schedule) = rig();
    let target = world.spawn_with((
        Transform::from_position(Vec2::ZERO),
        Hurtbox::new(HitShape::circle(8.0)),
        Health::new(100.0),
    ));
    let blade = world.spawn_with((
        Transform::from_position(Vec2::new(-61.0, 0.0)),
        Hitbox::new(HitShape::circle(4.0), 5.0),
    ));
    add(
        &mut world,
        "strike",
        json!({ "steps": [{ "move": { "who": "self", "by": [122, 0], "time": 1.0, "ease": "linear" } }] }),
    );
    assert!(play(&mut world, "strike", Some(blade), None));
    let health = |world: &World| world.get::<Health>(target).unwrap().current();
    // The blade's point after step k: -61 + 122 (k - 1) / 60; the shapes
    // meet from -12, first at step 26.
    for k in 1..=25 {
        step(&mut world, &mut schedule);
        assert_eq!(health(&world), 100.0, "{k}: {}", at(&world, blade));
    }
    step(&mut world, &mut schedule);
    assert!(
        (at(&world, blade).x - (-61.0 + 122.0 * 25.0 / 60.0)).abs() < 1e-3,
        "{}",
        at(&world, blade)
    );
    assert_eq!(
        health(&world),
        95.0,
        "the hit saw the step's scripted point, not the last step's"
    );
}

#[test]
fn a_move_of_a_mover_driven_or_dynamic_actor_is_a_traced_skip() {
    let (mut world, mut schedule) = rig();
    let walker = world.spawn_with((
        Transform::from_position(Vec2::ZERO),
        Position(Vec2::ZERO),
        TopDownMover::new(60.0),
        Tag::new("walker"),
    ));
    let ball = world.spawn_with(RigidBodyBundle::dynamic(
        Position(Vec2::new(0.0, 40.0)),
        Collider::circle(4.0),
    ));
    world.insert(ball, Tag::new("ball"));
    let cart = world.spawn_with(RigidBodyBundle::kinematic(
        Position(Vec2::new(0.0, 80.0)),
        Collider::circle(4.0),
    ));
    world.insert(cart, Tag::new("cart"));
    add(
        &mut world,
        "push",
        json!({ "steps": [
            { "move": { "who": { "tag": "walker" }, "by": [10, 0] } },
            { "move": { "who": { "tag": "ball" }, "by": [10, 0] } },
            { "move": { "who": { "tag": "cart" }, "by": [10, 0] } },
            { "move": { "who": { "tag": "nobody" }, "by": [10, 0] } }
        ] }),
    );
    assert!(play(&mut world, "push", None, None));
    for _ in 0..3 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(world.get::<Position>(walker).unwrap().0, Vec2::ZERO);
    assert_eq!(
        world.get::<Position>(ball).unwrap().0.x,
        0.0,
        "a dynamic body is left"
    );
    assert_eq!(
        world.get::<Position>(cart).unwrap().0,
        Vec2::new(10.0, 80.0),
        "a kinematic body is a puppet"
    );
    assert_eq!(skips(&world, NOT_A_PUPPET), 2);
    assert_eq!(skips(&world, NO_ACTOR), 1);
}

#[test]
fn a_talk_step_waits_for_the_talks_end() {
    let (mut world, mut schedule) = rig();
    let keeper = world.spawn();
    let warden = world.spawn();
    add(
        &mut world,
        "talky",
        json!({ "steps": [{ "talk": { "dialogue": "chat" } }, set("after")] }),
    );
    assert!(play(&mut world, "talky", Some(keeper), Some(warden)));
    step(&mut world, &mut schedule);
    let talk = world.resource::<Dialogue>().current().expect("a talk runs");
    assert_eq!((talk.speaker(), talk.listener()), (keeper, warden));
    for _ in 0..30 {
        step(&mut world, &mut schedule);
    }
    assert!(!flag(&world, "after"), "the talk holds the steps");
    assert!(Dialogue::advance(&mut world));
    assert!(Dialogue::advance(&mut world));
    assert!(world.resource::<Dialogue>().current().is_none());
    step(&mut world, &mut schedule);
    assert!(flag(&world, "after"));
    assert_eq!(seen(&world), [("talky".to_owned(), false)]);

    add(
        &mut world,
        "aside",
        json!({ "steps": [{ "talk": { "dialogue": "chat", "wait": false } }, set("on")] }),
    );
    assert!(play(&mut world, "aside", Some(keeper), Some(warden)));
    step(&mut world, &mut schedule);
    assert!(flag(&world, "on"), "`wait: false` runs on");
    assert!(world.resource::<Dialogue>().current().is_some());
    assert_eq!(running(&world), None, "the talk outlives it");
    assert!(play(&mut world, "aside", Some(keeper), Some(warden)));
    step(&mut world, &mut schedule);
    assert_eq!(skips(&world, TALKING), 1, "a talk while one runs");
}

#[test]
fn the_camera_steps_raise_the_cutscenes_rigs_and_its_end_lowers_them() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(CameraController::default());
    world.insert_resource(CameraState::new());
    let hero = world.spawn_with((
        Transform::from_position(Vec2::new(100.0, 100.0)),
        CameraRig::follow(FollowRig::default()).with_view_height(180.0),
    ));
    tagged(&mut world, "lamp", Vec2::new(300.0, 50.0));
    let frame = |world: &mut World| {
        draw(world, WINDOW, 1.0 / 60.0);
        let controller = world.resource::<CameraController>();
        let frame = controller.frame();
        (
            controller.winner(),
            frame.corner + frame.size * 0.5,
            frame.size.y,
        )
    };
    let (winner, centre, height) = frame(&mut world);
    assert_eq!(
        (winner, centre, height),
        (Some(hero), Vec2::new(100.0, 100.0), 180.0)
    );
    add(
        &mut world,
        "look",
        json!({ "steps": [
            { "camera": { "at": [400, 100], "time": 0.5, "ease": "linear", "view_height": 360 } },
            { "wait": "all" },
            { "camera": { "follow": { "tag": "lamp" } } },
            { "wait": 0.25 }
        ] }),
    );
    assert!(play(&mut world, "look", None, None));
    step(&mut world, &mut schedule);
    let (winner, centre, height) = frame(&mut world);
    let scripted = winner.expect("the cutscene's rig");
    assert_ne!(scripted, hero);
    assert_eq!(
        world.get::<CameraRig>(scripted).unwrap().priority,
        CUTSCENE_PRIORITY
    );
    assert_eq!(
        (centre, height),
        (Vec2::new(100.0, 100.0), 180.0),
        "from the drawn view"
    );
    for _ in 0..15 {
        step(&mut world, &mut schedule);
    }
    let (_, centre, height) = frame(&mut world);
    assert!((centre.x - 250.0).abs() < 0.5, "half way: {centre}");
    assert!(height > 180.0 && height < 360.0, "{height}");
    for _ in 0..15 {
        step(&mut world, &mut schedule);
    }
    let (winner, centre, height) = frame(&mut world);
    let follow = winner.expect("the cutscene's follow rig");
    assert_ne!(follow, scripted, "the follow step raised its own rig");
    assert_eq!(
        (centre, height),
        (Vec2::new(300.0, 50.0), 360.0),
        "on the lamp"
    );
    for _ in 0..15 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(seen(&world), [("look".to_owned(), false)]);
    assert!(
        !world.is_alive(scripted) && !world.is_alive(follow),
        "its own rigs despawned"
    );
    let (winner, ..) = frame(&mut world);
    assert_eq!(winner, Some(hero), "handed back");
}

#[test]
fn a_fade_step_drives_the_screen_fade() {
    let (mut world, mut schedule) = rig();
    add(
        &mut world,
        "dark",
        json!({ "steps": [
            { "fade": { "to": 1.0, "time": 0.5, "color": [0.2, 0.0, 0.0, 1.0] } },
            set("covered"),
            { "fade": { "to": 0.0, "time": 0.25, "wait": false } },
            set("clearing")
        ] }),
    );
    assert!(play(&mut world, "dark", None, None));
    let progress = |world: &World| world.resource::<ScreenFade>().0.progress;
    step(&mut world, &mut schedule);
    assert_eq!(progress(&world), 0.0);
    assert_eq!(world.resource::<ScreenFade>().0.color, [0.2, 0.0, 0.0, 1.0]);
    for k in 1..30 {
        step(&mut world, &mut schedule);
        assert!((progress(&world) - k as f32 / 30.0).abs() < 1e-4, "{k}");
        assert!(!flag(&world, "covered"));
    }
    step(&mut world, &mut schedule);
    assert_eq!(progress(&world), 1.0);
    assert!(
        flag(&world, "covered") && flag(&world, "clearing"),
        "the second runs on"
    );
    for _ in 0..15 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(progress(&world), 0.0);
    assert_eq!(seen(&world), [("dark".to_owned(), false)]);
    assert_eq!(
        world.resource::<ScreenFade>().pass(),
        None,
        "a clear fade draws nothing"
    );
}

#[test]
fn a_clock_step_skips_to_its_hour() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        crate::sim::SimPlugins::set().build(schedule, world);
    });
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 60, "start": { "hour": 6 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("days", calendar);
    step(&mut world, &mut schedule);
    let hour = |world: &World| world.resource::<SimClock>().calendar().hour;
    assert!((hour(&world) - 6.0).abs() < 0.01);
    add(
        &mut world,
        "dusk",
        json!({ "steps": [{ "clock": { "to": 20 } }, set("dusk"), { "clock": { "by": 1.5 } }] }),
    );
    assert!(play(&mut world, "dusk", None, None));
    step(&mut world, &mut schedule);
    assert!(flag(&world, "dusk"));
    assert!((hour(&world) - 21.5).abs() < 1e-6, "{}", hour(&world));
    add(
        &mut world,
        "back",
        json!({ "steps": [{ "clock": { "to": 6 } }] }),
    );
    assert!(play(&mut world, "back", None, None));
    step(&mut world, &mut schedule);
    let time = world.resource::<SimClock>().calendar();
    assert_eq!(
        (time.day, time.hour),
        (2, 6.0),
        "its next occurrence: tomorrow"
    );

    let (mut bare, mut schedule) = rig();
    add(
        &mut bare,
        "dusk",
        json!({ "steps": [{ "clock": { "to": 20 } }] }),
    );
    assert!(play(&mut bare, "dusk", None, None));
    step(&mut bare, &mut schedule);
    assert_eq!(skips(&bare, NO_CLOCK), 1, "no sim clock: a traced skip");
}

#[test]
fn a_skip_runs_the_state_steps_and_drops_the_presentation() {
    let (mut world, mut schedule) = rig();
    let puppet = world.spawn_with((Transform::from_position(Vec2::ZERO),));
    let warden = world.spawn();
    tagged(&mut world, "keeper", Vec2::new(-20.0, 0.0));
    let lamp = tagged(&mut world, "lamp", Vec2::new(40.0, 0.0));
    let mut light = Light::point(glam::Vec3::ONE, 64.0);
    light.intensity = 1.0;
    world.insert(lamp, light);
    add(
        &mut world,
        "turn",
        json!({ "steps": [
            { "move": { "who": "self", "to": [40, 0], "time": 1.0 } },
            { "light": { "who": { "tag": "lamp" }, "intensity": 0.0, "time": 1.0 } },
            { "talk": { "dialogue": "chat", "speaker": { "tag": "keeper" }, "listener": "other" } },
            { "say": { "text": "Hm.", "who": "other" } },
            { "fade": { "to": 1.0, "time": 0.5 } },
            { "music": { "play": "theme", "fade": 2.0 } },
            { "cue": [{ "sound": { "id": "blip" } }, { "flag": { "name": "turned", "target": "game" } }, { "shake": 0.5 }] },
            { "move": { "who": "self", "by": [0, 20], "time": 0.5 } }
        ] }),
    );
    assert!(play(&mut world, "turn", Some(puppet), Some(warden)));
    for _ in 0..3 {
        step(&mut world, &mut schedule);
    }
    assert!(
        world.resource::<Dialogue>().current().is_some(),
        "the talk waits"
    );
    world.resource_mut::<AudioCommands>().drain();
    assert!(skip(&mut world));
    assert_eq!(
        at(&world, puppet),
        Vec2::new(40.0, 20.0),
        "both moves at their ends"
    );
    assert_eq!(world.get::<Light>(lamp).unwrap().intensity, 0.0);
    assert!(
        world.resource::<Dialogue>().current().is_none(),
        "the talk ended"
    );
    assert!(
        world.get_resource::<Barks>().is_none_or(Barks::is_empty),
        "no bark"
    );
    assert_eq!(world.resource::<ScreenFade>().0.progress, 1.0);
    assert!(flag(&world, "turned"), "the state action ran");
    let theme = world
        .resource::<SoundRegistry>()
        .get_by_id("theme")
        .unwrap();
    let played: Vec<_> = world
        .resource_mut::<AudioCommands>()
        .drain()
        .into_iter()
        .filter_map(|command| match command {
            AudioCommand::Play { handle, .. } => Some(handle),
            _ => None,
        })
        .collect();
    assert_eq!(played, [theme], "the music at its target, the blip dropped");
    assert!(
        world.resource::<EventQueue<ShakeEvent>>().is_empty(),
        "no shake"
    );
    assert_eq!(running(&world), None);
    let ended: Vec<CutsceneEnded> = world
        .resource::<EventQueue<CutsceneEnded>>()
        .iter_current()
        .cloned()
        .collect();
    world.resource_mut::<Seen>().0.extend(ended);
    assert_eq!(seen(&world), [("turn".to_owned(), true)]);
    assert!(!skip(&mut world), "nothing runs");

    add(
        &mut world,
        "fixed",
        json!({ "steps": [{ "wait": 1.0 }], "skip": false }),
    );
    assert!(play(&mut world, "fixed", None, None));
    assert!(!skip(&mut world), "`skip: false` refuses");
    assert_eq!(running(&world), Some("fixed"));
}

#[test]
fn a_cutscene_refuses_a_second_and_travel_while_it_runs() {
    let (mut world, mut schedule) = rig();
    add(&mut world, "one", json!({ "steps": [{ "wait": 1.0 }] }));
    add(&mut world, "two", json!({ "steps": [set("two")] }));
    let walker = world.spawn();
    assert!(play(&mut world, "one", None, None));
    assert!(!play(&mut world, "two", None, None), "one at a time");
    assert!(!play(&mut world, "missing", None, None));
    assert_eq!(running(&world), Some("one"));
    assert_eq!(
        request_travel(&mut world, walker, "cellar.stairs"),
        Err(TravelError::Cutscene)
    );
    step(&mut world, &mut schedule);
    assert!(skip(&mut world));
    assert_eq!(request_travel(&mut world, walker, "cellar.stairs"), Ok(()));
    let start = [CueAction::cutscene("two")];
    run_list(&mut world, &start, Some(walker), None, Vec2::ZERO);
    assert_eq!(running(&world), None, "a travel waits");
    assert_eq!(
        skips(
            &world,
            "a cutscene runs, a travel waits, a room change loads, or no `cutscenes` entry holds the ID"
        ),
        1
    );
    world.resource_mut::<TravelRequest>().take();
    world.resource_mut::<Time>().set_loading(true);
    assert!(!play(&mut world, "two", None, None), "a room change loads");
    world.resource_mut::<Time>().set_loading(false);
    run_list(&mut world, &start, Some(walker), None, Vec2::ZERO);
    assert_eq!(running(&world), Some("two"));
    step(&mut world, &mut schedule);
    assert!(flag(&world, "two"));
}

#[test]
fn the_cutscene_kind_reports_its_field_paths() {
    for (value, error) in [
        (json!({ "steps": [] }), "steps: 1 to 256 steps, not 0"),
        (
            json!({ "steps": [{ "wait": 1 }, { "move": { "who": "self", "to": [1, 2], "by": [1, 0] } }] }),
            "steps.1.move: exactly one of `to` and `by`",
        ),
        (
            json!({ "steps": [{ "fade": { "to": 2 } }] }),
            "steps.0.fade.to: 2 is outside [0, 1]",
        ),
        (
            json!({ "steps": [{ "camera": { "at": [0, 0], "time": -1 } }] }),
            "steps.0.camera.time: -1 is negative or not finite",
        ),
        (
            json!({ "steps": [{ "camera": { "follow": "self", "time": 1 } }] }),
            "steps.0.camera.time: `time` and `ease` pan an `at`",
        ),
        (
            json!({ "steps": [{ "light": { "who": "boss", "intensity": 1 } }] }),
            r#"steps.0.light: `boss` is not "self", "other" or { "tag": name }"#,
        ),
        (
            json!({ "steps": [{ "move": { "who": "self", "to": "cellar" } }] }),
            "steps.0.move: `cellar` is not `<room>.<place>`",
        ),
        (
            json!({ "steps": [{ "music": { "fade": 1 } }] }),
            "steps.0.music: exactly one of `play` and `stop: true`",
        ),
        (
            json!({ "steps": [{ "clock": { "to": 20, "by": 1 } }] }),
            "steps.0.clock: exactly one of `to` and `by`",
        ),
        (
            json!({ "steps": [{ "wait": -1 }] }),
            "steps.0.wait: -1 is negative or not finite",
        ),
        (
            json!({ "steps": [{ "wait": 1, "fade": { "to": 1 } }] }),
            "steps.0: ",
        ),
        (
            json!({ "steps": [{ "dance": {} }] }),
            "steps.0.dance: unknown variant `dance`",
        ),
    ] {
        let got = serde_json::from_value::<Cutscene>(value.clone())
            .map(|_| ())
            .unwrap_err()
            .to_string();
        assert!(got.contains(error), "{value}: {got}");
    }
    let (world, _) = rig();
    let missing = |value: Value| {
        let cutscene: Cutscene = serde_json::from_value(value).unwrap();
        let missing = check_cutscene(&cutscene, &world).unwrap_err();
        (missing.field, missing.id)
    };
    assert_eq!(
        missing(json!({ "steps": [{ "wait": 1 }, { "talk": { "dialogue": "nope" } }] })),
        ("steps.1.talk.dialogue".to_owned(), "nope".to_owned())
    );
    assert_eq!(
        missing(json!({ "steps": [{ "music": { "play": "hum" } }] })),
        ("steps.0.music.play".to_owned(), "hum".to_owned())
    );
    assert_eq!(
        missing(json!({ "steps": [{ "cue": [
            { "flag": { "name": "a", "target": "game" } },
            { "travel": "cellar.stairs" }
        ] }] })),
        ("steps.0.cue.1.travel".to_owned(), "travel".to_owned())
    );
    assert_eq!(
        missing(json!({ "steps": [{ "cue": [{ "loop": { "id": "theme" } }] }] })),
        ("steps.0.cue.0.loop".to_owned(), "loop".to_owned())
    );
    let fine: Cutscene = serde_json::from_value(json!({ "steps": [
        { "talk": { "dialogue": "chat", "speaker": { "tag": "keeper" } } },
        { "music": { "play": "theme" } },
        { "cue": [{ "sound": { "id": "blip" } }, { "cutscene": "turn" }] }
    ] }))
    .unwrap();
    let error = check_cutscene(&fine, &world).unwrap_err();
    assert_eq!(error.field, "steps.2.cue.1.cutscene", "an unknown cutscene");
    let mut world = world;
    add(&mut world, "turn", json!({ "steps": [{ "wait": 1 }] }));
    assert!(check_cutscene(&fine, &world).is_ok());
    let back: Value = serde_json::to_value(&fine).unwrap();
    assert_eq!(
        serde_json::from_value::<Cutscene>(back).unwrap(),
        fine,
        "it round-trips"
    );
}

#[test]
#[ignore = "kit-debug-pass F1"]
fn a_wait_all_ends_with_the_changes_still_running_not_a_replaced_pans_end() {
    let (mut world, mut schedule) = rig();
    add(
        &mut world,
        "glance",
        json!({ "steps": [
            { "camera": { "at": [400, 0], "time": 4.0 } },
            { "wait": 1.0 },
            { "camera": { "at": [0, 0], "time": 1.0 } },
            { "wait": "all" },
            set("looked")
        ] }),
    );
    assert!(play(&mut world, "glance", None, None));
    // Step k runs at cutscene time (k - 1) / 60: the second pan replaces
    // the first at 1 s and ends at 2 s.
    for _ in 0..115 {
        step(&mut world, &mut schedule);
    }
    assert!(!flag(&world, "looked"), "the second pan still runs");
    for _ in 0..12 {
        step(&mut world, &mut schedule);
    }
    assert!(
        flag(&world, "looked"),
        "the only running pan ended at 2 s, so `all` passes: at {:?} s the steps still wait",
        world.resource::<Cutscenes>().elapsed()
    );
}

#[test]
#[ignore = "kit-debug-pass F4"]
fn a_skip_cuts_the_camera_to_the_rig_that_wins_once_its_raised_prefab_rig_is_lowered() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(CameraController::default());
    world.insert_resource(CameraState::new());
    let stands = Vec2::new(100.0, 100.0);
    let above = Vec2::new(900.0, 500.0);
    // An easing follow, so the view shows where the cut put it.
    let hero = world.spawn_with((
        Transform::from_position(stands),
        CameraRig::follow(FollowRig::default().with_smoothing(Vec2::splat(0.1))),
    ));
    let overlook = world.spawn_with((
        CameraRig::fixed(FixedRig::At(above))
            .with_priority(10)
            .lowered(),
        CameraRigId::new("overlook"),
    ));
    world.resource_mut::<CameraController>().cut_to(stands);
    let frame = |world: &mut World| {
        draw(world, WINDOW, 1.0 / 60.0);
        let controller = world.resource::<CameraController>();
        let frame = controller.frame();
        (controller.winner(), frame.corner + frame.size * 0.5)
    };
    assert_eq!(frame(&mut world), (Some(hero), stands));
    add(
        &mut world,
        "survey",
        json!({ "steps": [{ "camera": { "rig": "overlook" } }, { "wait": 5.0 }] }),
    );
    assert!(play(&mut world, "survey", None, None));
    for _ in 0..60 {
        step(&mut world, &mut schedule);
        frame(&mut world);
    }
    assert_eq!(
        frame(&mut world),
        (Some(overlook), above),
        "the step raised the prefab rig"
    );
    assert!(skip(&mut world));
    assert!(
        !world.get::<CameraRig>(overlook).unwrap().is_live(),
        "the skip lowered the rig the cutscene raised"
    );
    let (winner, centre) = frame(&mut world);
    assert_eq!(winner, Some(hero), "handed back");
    assert!(
        centre.distance(stands) < 0.5,
        "the cut is to the view of the rig that wins once the cutscene's are gone, the hero's at {stands}: {centre}"
    );
}

#[test]
#[ignore = "kit-debug-pass F9"]
fn a_clock_step_by_more_hours_than_the_clock_holds_is_refused_or_a_traced_skip() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        crate::sim::SimPlugins::set().build(schedule, world);
    });
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 60, "start": { "hour": 6 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("days", calendar);
    step(&mut world, &mut schedule);
    assert!(world.resource::<SimClock>().started());
    let value = json!({ "steps": [{ "clock": { "by": 1e13 } }] });
    let Ok(cutscene) = serde_json::from_value::<Cutscene>(value) else {
        return; // Refused at the load.
    };
    world
        .resource_mut::<DataRegistry>()
        .insert("aeon", cutscene);
    assert!(play(&mut world, "aeon", None, None));
    let before = world.resource::<SimClock>().now();
    let stepped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        step(&mut world, &mut schedule);
    }));
    assert!(
        stepped.is_ok(),
        "1e13 hours is past the clock's range: the step is a traced skip, not an overflow of the clock's milliseconds"
    );
    let traced = world
        .resource::<KitTrace>()
        .iter()
        .filter(|entry| {
            matches!(
                entry.kind,
                TraceKind::Skipped {
                    action: "clock",
                    ..
                }
            )
        })
        .count();
    assert_eq!(traced, 1, "traced");
    assert_eq!(
        world.resource::<SimClock>().now(),
        before,
        "the clock is left"
    );
}
