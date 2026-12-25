use super::*;
use crate::ai::mind::tests::{
    counts, ground, holder, insert_behaviour, insert_mind, mind, object, platform_holder, rig,
    rig_platform, rig_with, step, steps, walker,
};
use crate::ai::mind::{MindBudget, rethink};
use crate::ai::smart::{Advert, reservation_of, reserved};
use crate::damage::health::Health;
use crate::foundation::stats::Stats;
use crate::foundation::tags::{TagFilter, Tags};
use crate::foundation::trace::KitTrace;
use crate::nav::walker::Walker;
use crate::overlap::interact::{Interacted, Interactor};
use crate::react::counters::{Counters, Flags};
use crate::story::condition::Condition;
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::{
    DataRef, EventQueue, LayerKind, Plugin, Schedule, TilemapData, TilemapInstance, TilemapRegistry,
};

/// `rows` as a map of 16 px cells, `#` a wall, placed at the origin.
fn walls(world: &mut World, rows: &[&str]) {
    let (width, height) = (rows[0].len() as u32, rows.len() as u32);
    let mut map = TilemapData::new(16, 16, width, height);
    let solid = map.add_tile("solid");
    let layer = map.add_layer("walls", LayerKind::Collision);
    for (row, text) in rows.iter().enumerate() {
        for (col, mark) in text.chars().enumerate() {
            if mark == '#' {
                map.set_tile(layer, col as u32, row as u32, solid);
            }
        }
    }
    world
        .resource_mut::<TilemapRegistry>()
        .insert("walls".into(), map);
    let placed = world.spawn();
    world.insert(placed, TilemapInstance::new("walls", Vec2::ZERO));
}

fn cell(col: u32, row: u32) -> Vec2 {
    Vec2::new(col as f32 * 16.0 + 8.0, row as f32 * 16.0 + 8.0)
}

/// The `near` mind: the nearest advert, by a 1,000 px falloff.
fn near_mind(world: &mut World) {
    insert_mind(
        world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
}

/// The traced failures of `entity`'s behaviours: step and why.
fn failures(world: &World, entity: Entity) -> Vec<(&'static str, &'static str)> {
    world
        .resource::<KitTrace>()
        .about(entity)
        .filter_map(|entry| match entry.kind {
            TraceKind::Skipped {
                event: "behaviour",
                action,
                why,
            } => Some((action, why)),
            _ => None,
        })
        .collect()
}

fn position(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

#[test]
fn go_walks_the_navigator_to_the_spot_and_waits_for_arrival() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "stroll",
        json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
    );
    let bench = object(
        &mut world,
        Vec2::new(100.0, 0.0),
        vec![Advert::new("sit", "stroll").with_spot(Vec2::new(0.0, 20.0))],
    );
    let tobin = walker(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).step(), Some(0), "walking");
    let mut arrived = None;
    for frame in 0..200 {
        step(&mut world, &mut schedule);
        if mind(&world, tobin).step() == Some(1) {
            arrived = Some(frame);
            break;
        }
    }
    assert!(arrived.is_some(), "it arrives");
    assert!(position(&world, tobin).distance(Vec2::new(100.0, 20.0)) <= 4.0);
    assert_eq!(reservation_of(&world, tobin).unwrap().object(), bench);
}

#[test]
fn go_fails_on_an_unreachable_end_and_releases() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(KitTrace::new(64));
    walls(
        &mut world,
        &[
            "............",
            "......###...",
            "......#.#...",
            "......###...",
            "............",
        ],
    );
    near_mind(&mut world);
    insert_behaviour(&mut world, "walk", json!({ "steps": [{ "go": "spot" }] }));
    let shut = object(&mut world, cell(7, 2), vec![Advert::new("sit", "walk")]);
    let tobin = walker(&mut world, cell(1, 2), "near");
    step(&mut world, &mut schedule);
    assert_eq!(reserved(&world, shut, "sit"), 1);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(
        mind(&world, tobin).behaviour(),
        None,
        "its search ended unreachable"
    );
    assert_eq!(failures(&world, tobin), [("go", "unreachable")]);
    assert_eq!(reserved(&world, shut, "sit"), 0, "released");
    assert_eq!(counts(&world).aborted(), 1);
}

#[test]
fn go_fails_when_its_flow_field_cannot_reach_the_spot() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(KitTrace::new(64));
    walls(
        &mut world,
        &[
            ".........#..........",
            ".........#..........",
            ".........#..........",
            ".........#..........",
        ],
    );
    near_mind(&mut world);
    insert_behaviour(&mut world, "walk", json!({ "steps": [{ "go": "spot" }] }));
    let across = object(&mut world, cell(16, 1), vec![Advert::new("sit", "walk")]);
    let mote = walker(&mut world, cell(2, 1), "near");
    let mut flowing = Navigator::new(NavGoal::point(cell(2, 1))).with_flow();
    flowing.set_on(false);
    world.insert(mote, flowing);
    step(&mut world, &mut schedule);
    assert_eq!(reserved(&world, across, "sit"), 1);
    let mut failed = None;
    for frame in 0..30 {
        step(&mut world, &mut schedule);
        if mind(&world, mote).behaviour().is_none() {
            failed = Some(frame);
            break;
        }
    }
    assert!(failed.is_some(), "the built field reaches no cell of its");
    assert_eq!(failures(&world, mote), [("go", "unreachable")]);
    assert_eq!(position(&world, mote), cell(2, 1), "it never walked");
}

/// The step's `Interacted` events: object and user.
fn used(world: &World) -> Vec<(Entity, Entity)> {
    world
        .resource::<EventQueue<Interacted>>()
        .iter_current()
        .map(|event| (event.interactable, event.interactor))
        .collect()
}

#[test]
fn use_reaches_its_own_object_when_another_has_the_focus() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(&mut world, "press", json!({ "steps": [{ "use": {} }] }));
    let lever = world.spawn_with((
        Position(Vec2::new(40.0, 0.0)),
        Interactable::new("Pull"),
        SmartObject::new([Advert::new("pull", "press")]),
    ));
    let sign = world.spawn_with((Position(Vec2::new(10.0, 0.0)), Interactable::new("Read")));
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    world.insert(tobin, Interactor::new());
    step(&mut world, &mut schedule);
    assert_eq!(used(&world), [(lever, tobin)], "its own object");
    assert_eq!(
        world.get::<Interactor>(tobin).unwrap().focus(),
        Some(sign),
        "the nearer sign holds the focus"
    );
    assert_eq!(counts(&world).ended(), 1, "used, the behaviour ends");
}

#[test]
fn a_near_use_out_of_reach_fails_after_half_a_second() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(KitTrace::new(64));
    near_mind(&mut world);
    insert_behaviour(&mut world, "press", json!({ "steps": [{ "use": {} }] }));
    world.spawn_with((
        Position(Vec2::new(100.0, 0.0)),
        Interactable::new("Pull"),
        SmartObject::new([Advert::new("pull", "press")]),
    ));
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    world.insert(tobin, Interactor::new().with_reach(10.0));
    steps(&mut world, &mut schedule, 29);
    assert_eq!(
        mind(&world, tobin).behaviour(),
        Some("press"),
        "still trying"
    );
    assert!(used(&world).is_empty());
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).behaviour(), None);
    assert_eq!(
        failures(&world, tobin),
        [("use", "out of reach or refused")]
    );
}

#[test]
fn a_far_holder_uses_its_object_through_who_and_when() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(KitTrace::new(64));
    world.insert_resource(MindBudget::new(4));
    near_mind(&mut world);
    insert_behaviour(&mut world, "press", json!({ "steps": [{ "use": {} }] }));
    let gate = world.spawn_with((
        Position(Vec2::new(300.0, 0.0)),
        Interactable::new("Open")
            .with_who(TagFilter::new().all(["team.player"]))
            .with_when(Condition::flag("open").for_game()),
        SmartObject::new([Advert::new("open", "press").with_capacity(2)]),
    ));
    let player = holder(&mut world, Vec2::ZERO, "near");
    world.insert(player, Tags::new(["team.player"]));
    let stranger = holder(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    assert!(used(&world).is_empty(), "shut: `when` fails");
    world.resource_mut::<Flags>().set("open", true);
    step(&mut world, &mut schedule);
    assert_eq!(
        used(&world),
        [(gate, player)],
        "no interactor: no reach to keep"
    );
    steps(&mut world, &mut schedule, 30);
    assert_eq!(
        failures(&world, stranger),
        [("use", "out of reach or refused")],
        "its tags fail `who`"
    );
    assert!(failures(&world, player).is_empty());
}

#[test]
fn wait_counts_game_seconds_or_the_adverts_hours_of_world_time() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(&mut world, "pause", json!({ "steps": [{ "wait": 0.5 }] }));
    insert_behaviour(&mut world, "nap", json!({ "steps": [{ "wait": "hours" }] }));
    object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("sit", "pause")],
    );
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    steps(&mut world, &mut schedule, 29);
    assert_eq!(counts(&world).ended(), 0);
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).ended(), 1, "30 steps of 1/60 s");
    let _ = tobin;
    // Without a clock an hour is 3,600 game seconds: 0.0005 h is 108 steps.
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(&mut world, "nap", json!({ "steps": [{ "wait": "hours" }] }));
    object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("nap", "nap").with_hours(0.0005)],
    );
    holder(&mut world, Vec2::ZERO, "near");
    steps(&mut world, &mut schedule, 107);
    assert_eq!(counts(&world).ended(), 0);
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).ended(), 1);
    // On a sim clock of a world minute a step, half an hour is 30 steps.
    let (mut world, mut schedule) = rig_with(true);
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 8 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("days", calendar);
    near_mind(&mut world);
    insert_behaviour(&mut world, "nap", json!({ "steps": [{ "wait": "hours" }] }));
    object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("nap", "nap").with_hours(0.5)],
    );
    holder(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    let begun = world.resource::<SimClock>().now();
    let mut done = None;
    for _ in 0..40 {
        step(&mut world, &mut schedule);
        if counts(&world).ended() == 1 {
            done = Some(world.resource::<SimClock>().now() - begun);
            break;
        }
    }
    assert_eq!(done, Some(30 * 60_000), "half a world hour");
}

#[test]
fn a_cue_step_runs_its_list_with_the_holder_as_subject() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "warm",
        json!({ "steps": [{ "cue": [
            { "counter": { "name": "warmed", "add": 1 } },
            { "counter": { "name": "used", "add": 1, "target": "other" } }
        ] }] }),
    );
    let hearth = object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("warm", "warm")],
    );
    world.insert(hearth, Counters::default());
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    world.insert(tobin, Counters::default());
    step(&mut world, &mut schedule);
    assert_eq!(
        world.get::<Counters>(tobin).unwrap().get("warmed"),
        1,
        "the subject"
    );
    assert_eq!(
        world.get::<Counters>(hearth).unwrap().get("used"),
        1,
        "the other"
    );
    assert_eq!(counts(&world).ended(), 1);
}

#[test]
fn release_frees_the_place_and_the_behaviour_runs_on() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "drop_by",
        json!({ "steps": [{ "release": {} }, { "wait": 0.5 }] }),
    );
    let well = object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("drink", "drop_by")],
    );
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    assert_eq!(reserved(&world, well, "drink"), 0, "released");
    assert_eq!(mind(&world, tobin).step(), Some(1), "and on to its wait");
    steps(&mut world, &mut schedule, 28);
    assert_eq!(mind(&world, tobin).behaviour(), Some("drop_by"));
    assert_eq!(counts(&world).aborted(), 0, "no place to lose");
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).ended(), 1);
}

#[test]
fn a_despawned_object_or_a_failing_when_aborts_the_behaviour() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    let stall = object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("sit", "loiter")],
    );
    let open = Advert::new("drink", "loiter").with_when(Condition::flag("open").for_game());
    let tap = object(&mut world, Vec2::new(500.0, 0.0), vec![open]);
    world.resource_mut::<Flags>().set("open", true);
    let first = holder(&mut world, Vec2::ZERO, "near");
    let second = holder(&mut world, Vec2::new(500.0, 0.0), "near");
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, first).object(), Some(stall));
    assert_eq!(mind(&world, second).object(), Some(tap));
    world.despawn(stall);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, first).behaviour(), None, "its object went");
    assert_eq!(counts(&world).aborted(), 1);
    world.resource_mut::<Flags>().set("open", false);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, second).behaviour(), None, "its `when` failed");
    assert_eq!(counts(&world).aborted(), 2);
    assert_eq!(reserved(&world, tap, "drink"), 0);
}

#[test]
fn a_machine_behaviour_waits_for_behaviour_done() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(&mut world, "game_run", json!({ "machine": true }));
    let shrine = object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("pray", "game_run")],
    );
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    steps(&mut world, &mut schedule, 30);
    assert_eq!(
        mind(&world, tobin).behaviour(),
        Some("game_run"),
        "no step ends it"
    );
    assert_eq!(mind(&world, tobin).step(), Some(0));
    assert_eq!(reserved(&world, shrine, "pray"), 1);
    assert!(behaviour_done(&mut world, tobin));
    assert_eq!(mind(&world, tobin).behaviour(), None);
    assert_eq!(reserved(&world, shrine, "pray"), 0);
    assert_eq!(counts(&world).ended(), 1);
    assert!(!behaviour_done(&mut world, tobin), "it runs none");
    assert!(!behaviour_done(&mut world, shrine), "no mind");
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).started(), 2, "it chose again");
}

#[test]
fn a_behaviour_ends_and_the_mind_chooses_again_next_step() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(&mut world, "blink", json!({ "steps": [{ "wait": 0.1 }] }));
    object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("look", "blink")],
    );
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    steps(&mut world, &mut schedule, 6);
    assert_eq!(counts(&world).ended(), 1);
    assert_eq!(
        mind(&world, tobin).behaviour(),
        None,
        "ended in the step's behave"
    );
    assert_eq!(counts(&world).choices(), 1);
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).choices(), 2, "due the next step");
    assert_eq!(mind(&world, tobin).behaviour(), Some("blink"));
}

#[test]
fn a_dead_holder_ends_its_behaviour_and_stands() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "stroll",
        json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
    );
    let post = object(
        &mut world,
        Vec2::new(300.0, 0.0),
        vec![Advert::new("go", "stroll")],
    );
    let tobin = walker(&mut world, Vec2::ZERO, "near");
    world.insert(tobin, Health::new(10.0));
    steps(&mut world, &mut schedule, 10);
    assert_eq!(reserved(&world, post, "go"), 1);
    let dead: Health = serde_json::from_value(json!({ "max": 10.0, "current": 0.0 })).unwrap();
    world.insert(tobin, dead);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).behaviour(), None);
    assert_eq!(reserved(&world, post, "go"), 0);
    assert!(!world.get::<Navigator>(tobin).unwrap().is_on());
    assert_eq!(world.get::<Intent>(tobin).unwrap().movement(), Vec2::ZERO);
    let choices = counts(&world).choices();
    steps(&mut world, &mut schedule, 10);
    assert_eq!(counts(&world).choices(), choices, "the dead choose nothing");
}

#[test]
fn a_resident_with_a_mind_keeps_its_behaviour_across_a_block_change() {
    use crate::sim::{DaySchedule, ResidentList, ResidentsPlugin};
    use tungsten_core::assets::room::Room;
    use tungsten_core::save::enter_area;
    use tungsten_core::{CommandBuffer, Plugin, PrefabData, PrefabRegistry, Stage, Time};

    /// A room's spawn marker.
    #[derive(Debug, Clone, Copy)]
    struct Spawned;

    let (mut world, mut schedule) = rig_with(true);
    ResidentsPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "stroll",
        json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
    );
    let mut prefabs = PrefabRegistry::new();
    let keeper: PrefabData = serde_json::from_value(json!({ "tag": "keeper", "components": {
        "top_down_mover": { "speed": 120 },
        "navigator": { "goals": [{ "place": "yard.lamp" }], "on": false },
        "mind": { "mind": "near" } } }))
    .unwrap();
    prefabs.insert("keeper".to_owned(), keeper);
    world.insert_resource(prefabs);
    let yard = json!({ "version": 1, "cell": [16, 16], "size": [12, 6], "places": [
        { "id": "lamp", "point": [2, 2] },
        { "id": "post", "point": [10, 4] }
    ] });
    world
        .insert_room("yard", Room::from_json(&yard.to_string()).unwrap())
        .unwrap();
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 11.95 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert(
        "keeper_day",
        serde_json::from_value::<DaySchedule>(json!({ "blocks": [
            { "from": 6, "to": 12, "at": "yard.lamp", "activity": "work" },
            { "from": 12, "to": 6, "at": "yard.post", "activity": "leisure" }
        ] }))
        .unwrap(),
    );
    data.insert(
        "yard_folk",
        serde_json::from_value::<ResidentList>(json!({
            "keeper": { "prefab": "keeper", "schedule": "keeper_day" }
        }))
        .unwrap(),
    );
    world.spawn_room("yard", Vec2::ZERO, &(Spawned,)).unwrap();
    enter_area(&mut world, "yard", &(Spawned,)).unwrap();
    let frame = |world: &mut World, schedule: &mut Schedule| {
        world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
        schedule.run_stage(Stage::PreUpdate, world, |_, _| {});
        schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
        let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
        world.flush_reusing(&mut commands);
        world.insert_resource(commands);
        world.flush_events();
    };
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    let keeper = world
        .query::<(Entity, &Mind)>()
        .map(|(entity, _)| entity)
        .next()
        .expect("the resident spawned live");
    let bench = object(
        &mut world,
        Vec2::new(40.0, 80.0),
        vec![Advert::new("sit", "stroll")],
    );
    rethink(&mut world, keeper);
    frame(&mut world, &mut schedule);
    assert_eq!(mind(&world, keeper).object(), Some(bench));
    // Noon passes: its block now names the post, which a resident without
    // a mind is walked to.
    for _ in 0..10 {
        frame(&mut world, &mut schedule);
    }
    assert!(world.resource::<SimClock>().calendar().whole_hour() >= 12);
    let navigator = world.get::<Navigator>(keeper).unwrap();
    assert_eq!(
        navigator.goal_point(),
        Some(Vec2::new(40.0, 80.0)),
        "still the bench"
    );
    assert_eq!(mind(&world, keeper).behaviour(), Some("stroll"));
}

#[test]
fn a_restore_ends_every_behaviour_and_makes_its_mind_due() {
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Marker;

    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(&mut world, "walk", json!({ "steps": [{ "go": "spot" }] }));
    let bench = object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("sit", "loiter")],
    );
    let broken = object(
        &mut world,
        Vec2::new(5.0, 0.0),
        vec![Advert::new("go", "walk")],
    );
    save::name(&mut world, bench, None, "bench").unwrap();
    save::name(&mut world, broken, None, "broken").unwrap();
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    save::name(&mut world, tobin, None, "tobin").unwrap();
    // Its `go` fails (no navigator), then it sits on the bench.
    steps(&mut world, &mut schedule, 2);
    assert_eq!(mind(&world, tobin).object(), Some(bench));
    assert_eq!(mind(&world, tobin).run.failed.len(), 1);
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Marker,)).unwrap();
    let restored = mind(&world, tobin);
    assert_eq!(restored.behaviour(), None);
    assert!(restored.run.due && restored.run.failed.is_empty());
    assert!(reservation_of(&world, tobin).is_none());
    let started = counts(&world).started();
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).started(), started + 1, "it chooses at once");
    // Its waits cleared, it chose the broken advert again, which failed.
    let failed = &mind(&world, tobin).run.failed;
    assert!(
        failed.len() == 1 && failed[0].0.object == broken,
        "its waits cleared: {failed:?}"
    );
}

#[test]
fn a_pattern_step_switches_the_holders_pattern_and_fails_without_one() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(KitTrace::new(64));
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "amble",
        json!({ "steps": [{ "pattern": "wander" }, { "wait": 0.5 }] }),
    );
    object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("stroll", "amble")],
    );
    object(
        &mut world,
        Vec2::new(10.0, 200.0),
        vec![Advert::new("stroll", "amble")],
    );
    let ambler = holder(&mut world, Vec2::ZERO, "near");
    world.insert(ambler, crate::ai::pattern::Pattern::new("seek"));
    let bare = holder(&mut world, Vec2::new(0.0, 200.0), "near");
    step(&mut world, &mut schedule);
    let pattern = world.get::<crate::ai::pattern::Pattern>(ambler).unwrap();
    assert_eq!(pattern.entry(), "wander");
    assert_eq!(mind(&world, ambler).step(), Some(1), "on to its wait");
    assert_eq!(failures(&world, bare), [("pattern", "no pattern")]);
}

#[test]
fn an_attack_step_is_checked_at_load() {
    let (world, _) = rig();
    let behaviour: Behaviour = serde_json::from_value(json!({ "steps": [{ "attack": {
        "ability": "bite", "kind": "melee", "pressure": "menace", "close": "lunge"
    } }] }))
    .unwrap();
    let missing = check_behaviour(&behaviour, &world).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.kind, missing.id.as_str()),
        ("steps.0.attack.pressure", "patterns entry", "menace")
    );
}

/// The rig with effects and, with `clock`, a sim clock of a world minute a
/// step; the `near` mind and the effects `eating`, a sim status, and
/// `dining`, a plain one.
fn using_rig(clock: bool) -> (World, Schedule) {
    use crate::damage::effects::{Effect, EffectsPlugin};
    let (mut world, mut schedule) = rig_with(clock);
    EffectsPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    if clock {
        let calendar: crate::sim::Calendar = serde_json::from_value(json!({
            "ratio": 3600, "start": { "hour": 8 }, "seasons": [{ "name": "year", "days": 360 }]
        }))
        .unwrap();
        world
            .resource_mut::<DataRegistry>()
            .insert("days", calendar);
    }
    for (id, effect) in [
        ("eating", json!({ "intensity": { "max": 1, "rate": 0 } })),
        ("dining", json!({})),
    ] {
        let effect: Effect = serde_json::from_value(effect).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    near_mind(&mut world);
    (world, schedule)
}

/// `entity`'s instances of the effect `id`: each serial and source.
fn instances(world: &World, entity: Entity, id: &str) -> Vec<(u64, Option<Entity>)> {
    use crate::damage::effects::Effects;
    world
        .get::<Effects>(entity)
        .map_or_else(Vec::new, |effects| {
            effects
                .instances()
                .filter(|instance| instance.effect().id() == Some(id))
                .map(|instance| (instance.serial(), instance.source()))
                .collect()
        })
}

fn meals(world: &World, object: Entity) -> f32 {
    world.get::<Stats>(object).unwrap().base("meals").unwrap()
}

#[test]
fn a_use_applies_its_using_status_and_draws_its_stock() {
    use crate::ai::smart::Stock;
    use crate::sim::SimState;
    let (mut world, mut schedule) = using_rig(true);
    insert_behaviour(
        &mut world,
        "linger",
        json!({ "steps": [{ "use": {} }, { "wait": "rethink" }] }),
    );
    let eat = Advert::new("eat", "linger")
        .with_hours(0.5)
        .with_using(DataRef::by_id("eating"))
        .with_stock(Stock::new("meals", 1.0));
    let larder = object(&mut world, Vec2::new(10.0, 0.0), vec![eat]);
    world.insert(larder, Stats::new().with("meals", 2.0));
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    world.insert(tobin, SimState::new());
    step(&mut world, &mut schedule);
    let serial = mind(&world, tobin).run.using.expect("its status's serial");
    assert_eq!(instances(&world, tobin, "eating"), [(serial, Some(larder))]);
    assert_eq!(meals(&world, larder), 1.0, "one meal drawn");
    // Its behaviour runs on; the status ends at the advert's hours.
    let begun = world.resource::<SimClock>().now();
    let mut ended = None;
    for _ in 0..40 {
        step(&mut world, &mut schedule);
        if instances(&world, tobin, "eating").is_empty() {
            ended = Some(world.resource::<SimClock>().now() - begun);
            break;
        }
    }
    assert_eq!(ended, Some(30 * 60_000), "half a world hour");
    assert_eq!(mind(&world, tobin).behaviour(), Some("linger"));
    // A use its stock cannot meet fails before its press: half a meal.
    let (mut world, mut schedule) = using_rig(false);
    world.insert_resource(KitTrace::new(64));
    insert_behaviour(
        &mut world,
        "queue",
        json!({ "steps": [{ "wait": 0.1 }, { "use": {} }] }),
    );
    let eat = Advert::new("eat", "queue").with_stock(Stock::new("meals", 1.0));
    let larder = object(&mut world, Vec2::new(10.0, 0.0), vec![eat]);
    world.insert(larder, Stats::new().with("meals", 1.0));
    let ida = holder(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, ida).behaviour(), Some("queue"));
    world
        .get_mut::<Stats>(larder)
        .unwrap()
        .set_base("meals", 0.5);
    steps(&mut world, &mut schedule, 6);
    assert_eq!(failures(&world, ida), [("use", "out of stock")]);
    assert_eq!(meals(&world, larder), 0.5, "nothing drawn");
}

#[test]
fn an_end_and_a_release_end_the_using_status() {
    let (mut world, mut schedule) = using_rig(false);
    insert_behaviour(
        &mut world,
        "dine",
        json!({ "steps": [{ "use": {} }, { "wait": 0.5 }] }),
    );
    let dine = Advert::new("dine", "dine")
        .with_hours(1.0)
        .with_using(DataRef::by_id("dining"));
    let table = object(&mut world, Vec2::new(10.0, 0.0), vec![dine]);
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    let serial = mind(&world, tobin).run.using.unwrap();
    assert_eq!(instances(&world, tobin, "dining"), [(serial, Some(table))]);
    steps(&mut world, &mut schedule, 29);
    assert_eq!(counts(&world).ended(), 1, "its end");
    assert!(instances(&world, tobin, "dining").is_empty());
    assert_eq!(mind(&world, tobin).run.using, None);
    // A release ends it, the behaviour running on.
    let (mut world, mut schedule) = using_rig(false);
    insert_behaviour(
        &mut world,
        "snack",
        json!({ "steps": [{ "use": {} }, { "wait": 0.1 }, { "release": {} }, { "wait": 0.5 }] }),
    );
    let snack = Advert::new("snack", "snack")
        .with_hours(1.0)
        .with_using(DataRef::by_id("dining"));
    let stall = object(&mut world, Vec2::new(10.0, 0.0), vec![snack]);
    let ida = holder(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    assert_eq!(instances(&world, ida, "dining").len(), 1);
    steps(&mut world, &mut schedule, 6);
    assert_eq!(
        mind(&world, ida).step(),
        Some(3),
        "released, on to its wait"
    );
    assert!(instances(&world, ida, "dining").is_empty());
    assert_eq!(reserved(&world, stall, "snack"), 0);
    assert_eq!(mind(&world, ida).behaviour(), Some("snack"));
}

#[test]
fn a_haul_runs_on_past_its_pick_up() {
    use crate::items::ground::GroundItem;
    use crate::sim::hauling::Hauling;
    use crate::sim::hauling::tests::{haul_rig, lying, stockpile};
    let (mut world, mut schedule) = haul_rig();
    world.insert_resource(KitTrace::new(64));
    stockpile(&mut world, [200.0, -16.0, 32.0, 32.0], &["item.log"]);
    let log = lying(&mut world, Vec2::new(60.0, 0.0), "log", 1);
    let tobin = walker(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(log));
    let mut carrying = None;
    for _ in 0..600 {
        step(&mut world, &mut schedule);
        if carrying.is_none() && world.has::<Hauling>(tobin) {
            carrying = Some((
                mind(&world, tobin).behaviour().map(str::to_owned),
                mind(&world, tobin).step(),
                mind(&world, tobin).object(),
            ));
        }
        if mind(&world, tobin).behaviour().is_none() {
            break;
        }
    }
    assert_eq!(
        carrying,
        Some((Some("haul".to_owned()), Some(2), None)),
        "past its pick-up: its object gone, the run on by its cargo"
    );
    assert!(!world.is_alive(log), "the item's entity despawned");
    assert!(
        failures(&world, tobin).is_empty(),
        "{:?}",
        failures(&world, tobin)
    );
    assert_eq!((counts(&world).ended(), counts(&world).aborted()), (1, 0));
    let laid: Vec<Vec2> = world
        .query::<(Entity, &GroundItem)>()
        .map(|(entity, _)| {
            world
                .get::<tungsten_core::Transform>(entity)
                .unwrap()
                .position
        })
        .collect();
    assert_eq!(laid, [Vec2::new(216.0, 0.0)], "in the yard's cell");
    assert!(!world.has::<Hauling>(tobin));
}

#[test]
#[ignore = "known issue: a machine behaviour is not aborted by a failing when"]
fn a_failing_when_aborts_a_machine_behaviour() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(&mut world, "game_run", json!({ "machine": true }));
    let open = Advert::new("pray", "game_run").with_when(Condition::flag("open").for_game());
    let shrine = object(&mut world, Vec2::new(10.0, 0.0), vec![open]);
    world.resource_mut::<Flags>().set("open", true);
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).behaviour(), Some("game_run"));
    assert_eq!(reserved(&world, shrine, "pray"), 1);
    world.resource_mut::<Flags>().set("open", false);
    steps(&mut world, &mut schedule, 2);
    assert_eq!(reserved(&world, shrine, "pray"), 0, "its place is dropped");
    assert_eq!(
        (mind(&world, tobin).behaviour(), counts(&world).aborted()),
        (None, 1),
        "its `when` failed and its place dropped: the machine behaviour aborts"
    );
}

#[test]
fn a_switch_to_a_behaviour_without_a_go_stops_the_walk_to_the_released_place() {
    let (mut world, mut schedule) = rig();
    insert_behaviour(
        &mut world,
        "stroll",
        json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
    );
    insert_mind(
        &mut world,
        "pulled",
        json!({ "considerations": [
            { "input": { "stat": "pull_a" }, "with": { "any": ["advert.a"] } },
            { "input": { "stat": "pull_b" }, "with": { "any": ["advert.b"] } }
        ], "recheck": { "near": 60, "far": 60 } }),
    );
    let post = object(
        &mut world,
        Vec2::new(300.0, 0.0),
        vec![Advert::new("go", "stroll").with_tags(["advert.a"])],
    );
    let bench = object(
        &mut world,
        Vec2::new(0.0, 200.0),
        vec![Advert::new("sit", "loiter").with_tags(["advert.b"])],
    );
    let tobin = walker(&mut world, Vec2::ZERO, "pulled");
    world.insert(tobin, Stats::new().with("pull_a", 0.5).with("pull_b", 0.2));
    steps(&mut world, &mut schedule, 20);
    assert_eq!(mind(&world, tobin).object(), Some(post));
    assert!(position(&world, tobin).x > 20.0, "on its way to the post");
    // The bench pulls harder: its recheck switches to `loiter`, which has
    // no `go`.
    world
        .get_mut::<Stats>(tobin)
        .unwrap()
        .set_base("pull_b", 0.9);
    rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(bench));
    assert_eq!(mind(&world, tobin).behaviour(), Some("loiter"));
    assert_eq!(reserved(&world, post, "go"), 0, "the post's place released");
    let switched = position(&world, tobin);
    steps(&mut world, &mut schedule, 60);
    let walked = position(&world, tobin).distance(switched);
    assert!(
        walked <= 4.0,
        "its walk to the released place stops at the switch: {walked} px on, at {}",
        position(&world, tobin)
    );
}

// Redo 8.4: `go` on a walker with no navigator.

/// The platform rig with the `near` mind, a `stroll` of a `go` and a wait,
/// ground from 0 to 800 and a post at x 400 offering it.
fn platform_stroll() -> (World, Schedule, Entity) {
    let (mut world, schedule) = rig_platform();
    world.insert_resource(KitTrace::new(64));
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "stroll",
        json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
    );
    ground(&mut world, 0.0, 800.0, 300.0);
    let post = object(
        &mut world,
        Vec2::new(400.0, 288.0),
        vec![Advert::new("visit", "stroll")],
    );
    (world, schedule, post)
}

#[test]
fn go_walks_a_walker_to_the_spot_and_stands_it_on_arrival() {
    let (mut world, mut schedule, post) = platform_stroll();
    let tobin = platform_holder(&mut world, Vec2::new(100.0, 300.0), true, "near");
    step(&mut world, &mut schedule);
    let walker = world.get::<Walker>(tobin).unwrap();
    assert_eq!(
        walker.goal(),
        Some(Vec2::new(400.0, 288.0)),
        "its goal the spot"
    );
    assert!(walker.is_on());
    let mut arrived = false;
    for _ in 0..300 {
        step(&mut world, &mut schedule);
        if mind(&world, tobin).step() == Some(1) {
            arrived = true;
            break;
        }
    }
    assert!(arrived, "done on its arrival: {}", position(&world, tobin));
    assert!((position(&world, tobin).x - 400.0).abs() <= 16.0);
    let walker = world.get::<Walker>(tobin).unwrap();
    assert!(walker.goal().is_none() && !walker.is_on(), "it stands");
    assert_eq!(reservation_of(&world, tobin).unwrap().object(), post);
    assert!(failures(&world, tobin).is_empty());
}

#[test]
fn go_on_a_walker_fails_blocked_at_an_end_before_the_spot() {
    // A wall it cannot hop stands between it and the post.
    let (mut world, mut schedule, _) = platform_stroll();
    world.spawn_with(tungsten_core::physics::RigidBodyBundle::r#static(
        Position(Vec2::new(260.0, 250.0)),
        tungsten_core::physics::Collider::aabb(Vec2::new(10.0, 50.0)),
    ));
    let tobin = platform_holder(&mut world, Vec2::new(100.0, 300.0), true, "near");
    for _ in 0..300 {
        step(&mut world, &mut schedule);
        if !failures(&world, tobin).is_empty() {
            break;
        }
    }
    assert_eq!(failures(&world, tobin).first(), Some(&("go", "blocked")));
    let walker = world.get::<Walker>(tobin).unwrap();
    assert!(walker.goal().is_none() && !walker.is_on(), "it stands");
    assert!(position(&world, tobin).x < 250.0, "short of the wall");
}

#[test]
fn stand_turns_a_walker_off_and_clears_its_goal() {
    let (mut world, _) = rig_platform();
    let tobin = platform_holder(&mut world, Vec2::new(100.0, 300.0), true, "near");
    let walker = world.get_mut::<Walker>(tobin).unwrap();
    walker.set_on(true);
    walker.set_goal(Some(Vec2::new(400.0, 288.0)));
    stand(&mut world, tobin);
    let walker = world.get::<Walker>(tobin).unwrap();
    assert!(walker.goal().is_none() && !walker.is_on());
}

#[test]
fn a_hold_stands_a_walker_and_its_end_walks_it_on_to_the_spot() {
    let (mut world, mut schedule) = rig_platform();
    insert_behaviour(
        &mut world,
        "stroll",
        json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
    );
    insert_mind(
        &mut world,
        "jammable",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }],
                "hold": { "any": ["status.jammed"] } }),
    );
    ground(&mut world, 0.0, 800.0, 300.0);
    object(
        &mut world,
        Vec2::new(400.0, 288.0),
        vec![Advert::new("visit", "stroll")],
    );
    let tobin = platform_holder(&mut world, Vec2::new(100.0, 300.0), true, "jammable");
    world.insert(tobin, Tags::new(["team.player"]));
    steps(&mut world, &mut schedule, 20);
    assert!(position(&world, tobin).x > 120.0, "on its way");
    world
        .get_mut::<Tags>(tobin)
        .unwrap()
        .insert("status.jammed");
    step(&mut world, &mut schedule);
    assert!(mind(&world, tobin).is_held());
    let walker = world.get::<Walker>(tobin).unwrap();
    assert!(
        walker.goal().is_none() && !walker.is_on(),
        "the hold stands it"
    );
    steps(&mut world, &mut schedule, 10);
    let stopped = position(&world, tobin);
    steps(&mut world, &mut schedule, 20);
    assert_eq!(position(&world, tobin), stopped, "it stands");
    world
        .get_mut::<Tags>(tobin)
        .unwrap()
        .remove("status.jammed");
    steps(&mut world, &mut schedule, 10);
    assert!(!mind(&world, tobin).is_held());
    let walker = world.get::<Walker>(tobin).unwrap();
    assert!(walker.is_on(), "back on at the hold's end");
    assert_eq!(
        walker.goal(),
        Some(Vec2::new(400.0, 288.0)),
        "its goal set again"
    );
    assert!(position(&world, tobin).x > stopped.x, "on its way again");
}

// Sexton's step 8f: a `go` to what its own perception remembers.

#[test]
fn a_go_to_a_memory_ends_at_its_goal_or_as_it_fades() {
    use crate::ai::perception::{Perception, PerceptionPlugin, Sense};
    let (mut world, mut schedule) = rig();
    PerceptionPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "hunt",
        json!({ "steps": [{ "go": { "remembered": { "within": 1 } } }, { "wait": 60 }] }),
    );
    let den = object(
        &mut world,
        Vec2::ZERO,
        vec![Advert::new("hunt", "hunt").with_capacity(2)],
    );
    let hunter = |world: &mut World, at: Vec2, heard: Vec2| {
        let hunter = walker(world, at, "near");
        let mut perception = Perception::new().with_memory(60.0, 4);
        perception.remember(None, heard, Sense::Heard, 0.0);
        world.insert(hunter, perception);
        hunter
    };
    // 60 px at 120 px/s are half a second; 600 are five, and it forgets.
    let near = hunter(&mut world, Vec2::ZERO, Vec2::new(60.0, 0.0));
    let far = hunter(&mut world, Vec2::new(0.0, 100.0), Vec2::new(600.0, 100.0));
    steps(&mut world, &mut schedule, 40);
    assert_eq!(mind(&world, near).step(), Some(1), "at its goal");
    assert!(position(&world, near).distance(Vec2::new(60.0, 0.0)) <= 4.0);
    assert_eq!(mind(&world, far).step(), Some(0), "on its way");
    steps(&mut world, &mut schedule, 40);
    assert_eq!(mind(&world, far).step(), Some(1), "forgotten");
    let stood = position(&world, far);
    assert!(stood.x > 60.0 && stood.x < 200.0, "{stood}");
    steps(&mut world, &mut schedule, 30);
    assert!(position(&world, far).distance(stood) <= 4.0, "it stands");
    // A memory that wakes in the wait: its navigator is on still, as after
    // every `go`, and walks to it.
    let perception = world.get_mut::<Perception>(far).unwrap();
    perception.remember(None, Vec2::new(stood.x, 160.0), Sense::Heard, 0.0);
    steps(&mut world, &mut schedule, 40);
    assert_eq!(mind(&world, far).step(), Some(1), "in the same wait");
    assert!(position(&world, far).distance(Vec2::new(stood.x, 160.0)) <= 4.0);
    assert_eq!(reserved(&world, den, "hunt"), 2, "both at it still");
}

#[test]
fn a_go_to_a_memory_fails_with_nothing_remembered_no_path_or_no_navigator() {
    use crate::ai::perception::{Perception, PerceptionPlugin, Sense};
    let (mut world, mut schedule) = rig();
    PerceptionPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.insert_resource(KitTrace::new(256));
    walls(
        &mut world,
        &[
            "............",
            "......###...",
            "......#.#...",
            "......###...",
            "............",
        ],
    );
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "hunt",
        json!({ "steps": [{ "go": { "remembered": { "within": 1, "sense": "heard" } } }] }),
    );
    object(
        &mut world,
        cell(1, 1),
        vec![Advert::new("hunt", "hunt").with_capacity(8)],
    );
    let (open, shut) = (cell(4, 0), cell(7, 2));
    // A holder at the column's top, remembering a point sensed `age` ago.
    let mut hunter = |at: Vec2, recall: Option<(Vec2, Sense, f32)>| {
        let hunter = walker(&mut world, at, "near");
        if let Some((point, sense, age)) = recall {
            let mut perception = Perception::new().with_memory(60.0, 4);
            perception.remember(None, point, sense, age);
            world.insert(hunter, perception);
        }
        hunter
    };
    let blank = hunter(cell(0, 0), None);
    let saw = hunter(cell(1, 0), Some((open, Sense::Seen, 0.0)));
    let old = hunter(cell(2, 0), Some((open, Sense::Heard, 2.0)));
    let walled = hunter(cell(3, 0), Some((shut, Sense::Heard, 0.0)));
    let rooted = hunter(cell(0, 4), Some((open, Sense::Heard, 0.0)));
    world.remove_component::<Navigator>(rooted);
    // A walker walks to a spot or a cell alone.
    world.insert(rooted, Walker::new(1.0));
    steps(&mut world, &mut schedule, 4);
    for (entity, why) in [
        (blank, "no memory"),
        (saw, "no memory"),
        (old, "no memory"),
        (walled, "unreachable"),
        (rooted, "no navigator"),
    ] {
        assert_eq!(failures(&world, entity).first(), Some(&("go", why)));
    }
}

#[test]
fn a_remembered_go_reads_its_two_fields_and_refuses_others() {
    let read = |go: &serde_json::Value| {
        serde_json::from_value::<Behaviour>(json!({ "steps": [{ "go": go }] }))
    };
    for go in [
        json!({ "remembered": { "within": 6.0 } }),
        json!({ "remembered": { "within": 0.5, "sense": "heard" } }),
    ] {
        let back = serde_json::to_value(read(&go).unwrap()).unwrap();
        assert_eq!(back["steps"][0]["go"], go);
    }
    for (go, why) in [
        (
            json!({ "remembered": {} }),
            "remembered: missing field `within`",
        ),
        (
            json!({ "remembered": { "sense": "heard" } }),
            "missing field `within`",
        ),
        (
            json!({ "remembered": { "within": 0 } }),
            "must be finite and > 0",
        ),
        (
            json!({ "remembered": { "within": 6, "sense": "smelt" } }),
            "unknown variant `smelt`",
        ),
        (
            json!({ "remembered": { "within": 6, "who": "prey" } }),
            "unknown field `who`",
        ),
        (json!({ "remembered": 6 }), "remembered: invalid type"),
        (
            json!({ "remembered": { "within": 6 }, "place": "den.door" }),
            "`{ \"place\": ",
        ),
    ] {
        let error = read(&go).unwrap_err().to_string();
        assert!(error.contains(why), "{go}: {error}");
    }
}

/// Sexton's step 8f: a memory of a floor no link leads to is as far out of
/// reach as a walled one, and fails the step while it still lasts.
#[test]
fn a_go_to_a_memory_on_a_floor_no_link_leads_to_fails() {
    use crate::ai::perception::{Perception, PerceptionPlugin, Sense};
    use tungsten_core::{Above, Floors, PhysicsLayers, insert_floors};
    let (mut world, mut schedule) = rig();
    PerceptionPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.insert_resource(KitTrace::new(64));
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    assert!(insert_floors(&mut world, table));
    near_mind(&mut world);
    insert_behaviour(
        &mut world,
        "hunt",
        json!({ "steps": [{ "go": { "remembered": { "within": 6 } } }] }),
    );
    let den = vec![Advert::new("hunt", "hunt").with_capacity(2)];
    object(&mut world, Vec2::ZERO, den);
    let mut hunter = |floor: i8| {
        let hunter = walker(&mut world, Vec2::ZERO, "near");
        let mut perception = Perception::new().with_memory(60.0, 4);
        perception.remember_on(None, Vec2::new(300.0, 0.0), Sense::Heard, 0.0, floor);
        world.insert(hunter, perception);
        hunter
    };
    let (here, above) = (hunter(0), hunter(1));
    steps(&mut world, &mut schedule, 4);
    assert_eq!(mind(&world, here).step(), Some(0), "on its way");
    assert!(failures(&world, here).is_empty());
    assert_eq!(failures(&world, above), [("go", "unreachable")]);
}

/// Sexton's step 8f: a hold's end takes the walk up again, but on the step
/// its mind starts something else, which stands it.
#[test]
fn a_choice_as_a_hold_ends_takes_up_no_walk() {
    let (mut world, mut schedule) = rig();
    let near = json!([{ "input": "distance", "curve": "falloff" }]);
    let hold = json!({ "any": ["status.jammed"] });
    let jammable = json!({ "considerations": near, "hold": hold });
    insert_mind(&mut world, "jammable", jammable);
    let stroll = json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] });
    insert_behaviour(&mut world, "stroll", stroll);
    insert_behaviour(&mut world, "rest", json!({ "steps": [{ "wait": 60 }] }));
    let post = vec![Advert::new("visit", "stroll")];
    let post = object(&mut world, Vec2::new(400.0, 0.0), post);
    let tobin = walker(&mut world, Vec2::ZERO, "jammable");
    world.insert(tobin, Tags::new(["team.player"]));
    steps(&mut world, &mut schedule, 20);
    let tag = |world: &mut World, jammed: bool| {
        let tags = world.get_mut::<Tags>(tobin).unwrap();
        if jammed {
            tags.insert("status.jammed");
        } else {
            tags.remove("status.jammed");
        }
    };
    tag(&mut world, true);
    steps(&mut world, &mut schedule, 10);
    assert!(mind(&world, tobin).is_held());
    let stood = position(&world, tobin);
    assert!(stood.x > 20.0, "it was on its way: {stood}");
    // A mere end of the hold walks it on.
    tag(&mut world, false);
    steps(&mut world, &mut schedule, 10);
    assert!(position(&world, tobin).x > stood.x);
    // One on the step its mind turns to something nearer does not.
    tag(&mut world, true);
    steps(&mut world, &mut schedule, 10);
    let stood = position(&world, tobin);
    object(&mut world, stood, vec![Advert::new("sit", "rest")]);
    assert!(rethink(&mut world, tobin));
    tag(&mut world, false);
    steps(&mut world, &mut schedule, 30);
    assert_eq!(mind(&world, tobin).behaviour(), Some("rest"));
    assert_eq!(reserved(&world, post, "visit"), 0);
    assert_eq!(position(&world, tobin), stood, "it rests where it stood");
}

/// Sexton's step 8f: a start stands no holder its pattern steers: the
/// movement is the pattern's, which writes a far one's every few steps.
#[test]
fn a_start_leaves_a_steered_holder_its_patterns_movement() {
    let (mut world, mut schedule) = rig();
    near_mind(&mut world);
    insert_behaviour(&mut world, "rest", json!({ "steps": [{ "wait": 60 }] }));
    let bench = vec![Advert::new("sit", "rest").with_capacity(2)];
    object(&mut world, Vec2::ZERO, bench);
    let mut going = |steered: bool| {
        let going = walker(&mut world, Vec2::ZERO, "near");
        if steered {
            world.insert(going, crate::ai::pattern::Pattern::new("wander"));
        }
        let intent = world.get_mut::<Intent>(going).unwrap();
        intent.set_movement(Vec2::X);
        going
    };
    let (steered, bare) = (going(true), going(false));
    step(&mut world, &mut schedule);
    for (entity, movement) in [(steered, Vec2::X), (bare, Vec2::ZERO)] {
        assert_eq!(mind(&world, entity).behaviour(), Some("rest"));
        let intent = world.get::<Intent>(entity).unwrap();
        assert_eq!(intent.movement(), movement);
    }
}

/// Sexton's step 8f: a behaviour starts with its holder standing. A walk of
/// the holder's own ends there, at a first choice, under a machine and at a
/// switch, and a leading `go` walks in the same step all the same.
#[test]
fn a_walker_stands_as_its_minds_behaviour_starts() {
    let far = Vec2::new(700.0, 288.0);
    let walks = |world: &World, tobin: Entity| {
        let walker = world.get::<Walker>(tobin).unwrap();
        walker.is_on().then(|| walker.goal()).flatten()
    };
    let send = |world: &mut World, tobin: Entity| {
        let walker = world.get_mut::<Walker>(tobin).unwrap();
        walker.set_on(true);
        walker.set_goal(Some(far));
    };
    for rest in [
        json!({ "steps": [{ "wait": "rethink" }] }),
        json!({ "machine": true }),
    ] {
        let (mut world, mut schedule, post) = platform_stroll();
        insert_behaviour(&mut world, "rest", rest.clone());
        insert_mind(
            &mut world,
            "pulled",
            json!({ "considerations": [
                { "input": { "stat": "pull_a" }, "with": { "any": ["advert.a"] } },
                { "input": { "stat": "pull_b" }, "with": { "any": ["advert.b"] } }
            ], "recheck": { "near": 60, "far": 60 } }),
        );
        world.despawn(post);
        object(
            &mut world,
            Vec2::new(400.0, 288.0),
            vec![Advert::new("visit", "stroll").with_tags(["advert.a"])],
        );
        object(
            &mut world,
            Vec2::new(100.0, 288.0),
            vec![Advert::new("sit", "rest").with_tags(["advert.b"])],
        );
        let holder = |world: &mut World, a: f32, b: f32| {
            let tobin = platform_holder(world, Vec2::new(100.0, 300.0), true, "pulled");
            world.insert(tobin, Stats::new().with("pull_a", a).with("pull_b", b));
            send(world, tobin);
            tobin
        };

        // Its first choice, of one with no `go`.
        let first = holder(&mut world, 0.2, 0.5);
        step(&mut world, &mut schedule);
        assert_eq!(mind(&world, first).behaviour(), Some("rest"), "{rest}");
        assert_eq!(walks(&world, first), None, "{rest}: at its first choice");
        let stood = position(&world, first);
        steps(&mut world, &mut schedule, 30);
        assert!(position(&world, first).distance(stood) <= 4.0, "{rest}");
        world.despawn(first);

        // A leading `go` walks to its own goal from the same step on.
        let tobin = holder(&mut world, 0.5, 0.2);
        step(&mut world, &mut schedule);
        assert_eq!(mind(&world, tobin).behaviour(), Some("stroll"));
        assert_eq!(
            walks(&world, tobin),
            Some(Vec2::new(400.0, 288.0)),
            "{rest}"
        );
        steps(&mut world, &mut schedule, 20);
        assert!(position(&world, tobin).x > 120.0, "{rest}: on its way");
        // And a switch to one with none stops it.
        let stats = world.get_mut::<Stats>(tobin).unwrap();
        stats.set_base("pull_b", 0.9);
        rethink(&mut world, tobin);
        step(&mut world, &mut schedule);
        assert_eq!(mind(&world, tobin).behaviour(), Some("rest"));
        assert_eq!(walks(&world, tobin), None, "{rest}: at the switch");
        let stood = position(&world, tobin);
        steps(&mut world, &mut schedule, 30);
        assert!(position(&world, tobin).distance(stood) <= 4.0, "{rest}");
    }

    // A haul's leading `go` walks to the log's cell at once, off a walk of
    // the holder's own the other way.
    use crate::sim::hauling::tests::{haul_rig, lying, stockpile};
    let (mut world, mut schedule) = haul_rig();
    stockpile(&mut world, [200.0, -16.0, 32.0, 32.0], &["item.log"]);
    let log = lying(&mut world, Vec2::new(60.0, 0.0), "log", 1);
    let tobin = walker(&mut world, Vec2::ZERO, "near");
    navigate(&mut world, tobin, NavGoal::point(Vec2::new(-600.0, 0.0)));
    world.get_mut::<Navigator>(tobin).unwrap().set_on(true);
    steps(&mut world, &mut schedule, 10);
    assert_eq!(mind(&world, tobin).object(), Some(log));
    assert!(world.get::<Navigator>(tobin).unwrap().is_on());
    assert!(position(&world, tobin).x > 10.0, "to the log");
}
