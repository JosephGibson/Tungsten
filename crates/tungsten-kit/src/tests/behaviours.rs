use super::*;
use crate::ai::mind::tests::{
    counts, holder, insert_behaviour, insert_mind, mind, object, rig, rig_with, step, steps, walker,
};
use crate::ai::mind::{MindBudget, rethink};
use crate::ai::smart::{Advert, reservation_of, reserved};
use crate::damage::health::Health;
use crate::foundation::tags::{TagFilter, Tags};
use crate::foundation::trace::KitTrace;
use crate::overlap::interact::{Interacted, Interactor};
use crate::react::counters::{Counters, Flags};
use crate::story::condition::Condition;
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::{
    EventQueue, LayerKind, Schedule, TilemapData, TilemapInstance, TilemapRegistry,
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
