use super::*;
use serde_json::{Value, json};
use tungsten_core::save::{self as saves, capture_world, restore_world};
use tungsten_core::{ComponentRegistry, EventQueue, PrefabData, PrefabRegistry, Stage, Tag};

use crate::damage::health::Health;
use crate::foundation::tags::TagsPlugin;
use crate::foundation::trace::KitTrace;
use crate::lifecycle::ended::Despawning;
use crate::react::cues::ControllerCues;
use crate::{CueAction, Cues, CuesPlugin, ZoneEntered};

/// An eighth of a second: whole steps sum exactly.
const DT: f32 = 0.125;

/// A World with a clock, commands, a trace and the prefabs `rat` and
/// `bat`, `spawn.pad` and `team.enemy` declared, the waves' plugin built
/// and then `build`'s.
fn rig_with(build: impl FnOnce(&mut Schedule, &mut World)) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    let mut prefabs = PrefabRegistry::new();
    for id in ["rat", "bat"] {
        let prefab: PrefabData = serde_json::from_value(json!({ "tag": id })).unwrap();
        prefabs.insert(id.to_string(), prefab);
    }
    world.insert_resource(prefabs);
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["spawn.pad", "team.enemy"])
        .build(&mut schedule, &mut world);
    WavesPlugin.build(&mut schedule, &mut world);
    build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

fn rig() -> (World, Schedule) {
    rig_with(|_, _| {})
}

/// One step of `fixed_update` without the frame's flush.
fn step(world: &mut World, schedule: &mut Schedule) {
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
}

/// One frame of one step: the clock, the step, the command and event flush.
fn frame(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    step(world, schedule);
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

fn frames(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        frame(world, schedule);
    }
}

/// A schedule from its data form at `at`.
fn spawn_nest(world: &mut World, at: Vec2, waves: Value) -> Entity {
    let waves: Waves = serde_json::from_value(waves).unwrap();
    world.spawn_with((Transform::from_position(at), waves))
}

fn waves_of(world: &World, nest: Entity) -> &Waves {
    world.get::<Waves>(nest).unwrap()
}

/// The marked members in entity order: each with its wave's number, its
/// tag and its point.
fn members(world: &World) -> Vec<(Entity, u32, String, Vec2)> {
    let mut found: Vec<_> = world
        .query::<(Entity, &WaveMember, &Tag, &Transform)>()
        .map(|(member, mark, tag, transform)| {
            (member, mark.wave + 1, tag.name.clone(), transform.position)
        })
        .collect();
    found.sort_by_key(|(member, ..)| member.id());
    found
}

/// The marked members of wave `number`.
fn of_wave(world: &World, number: u32) -> Vec<Entity> {
    members(world)
        .into_iter()
        .filter(|&(_, wave, ..)| wave == number)
        .map(|(member, ..)| member)
        .collect()
}

/// The entities whose tag is `name`.
fn tagged(world: &World, name: &str) -> usize {
    world.query::<&Tag>().filter(|tag| tag.name == name).count()
}

/// The traced events about `entity`: each name and amount, in order.
fn events(world: &World, entity: Entity) -> Vec<(&'static str, Option<f32>)> {
    world
        .resource::<KitTrace>()
        .iter()
        .filter(|entry| entry.entity == entity)
        .filter_map(|entry| match entry.kind {
            TraceKind::Event { name, amount, .. } => Some((name, amount)),
            _ => None,
        })
        .collect()
}

/// Two waves of rats: two at once, then one.
fn two_waves(rest: f32) -> Value {
    json!({
        "rest": rest,
        "waves": [
            { "groups": [{ "prefab": "rat", "count": 2 }] },
            { "groups": [{ "prefab": "rat" }] }
        ]
    })
}

#[test]
fn a_spawn_start_runs_the_first_wave_at_once() {
    let (mut world, mut schedule) = rig();
    assert_eq!(schedule.stage_of(WAVES), Some(Stage::FixedUpdate));
    let at = Vec2::new(64.0, 32.0);
    let nest = spawn_nest(&mut world, at, two_waves(1.0));
    assert!(!waves_of(&world, nest).is_started());
    frame(&mut world, &mut schedule);
    let waves = waves_of(&world, nest);
    assert!(waves.is_started() && !waves.is_cleared());
    assert_eq!((waves.wave(), waves.wave_count()), (1, 2));
    let found = members(&world);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found
            .iter()
            .all(|(_, wave, tag, point)| *wave == 1 && tag == "rat" && *point == at),
        "{found:?}"
    );
    assert_eq!(events(&world, nest), [(WAVE_STARTED, Some(1.0))]);
    assert_eq!(
        waves_of(&world, nest).inspect_rows(),
        [
            ("state", "wave 1 of 2".to_owned()),
            ("alive", "0".to_owned())
        ],
        "its members land at the flush, counted at the next step"
    );
    frame(&mut world, &mut schedule);
    assert_eq!(waves_of(&world, nest).alive(), 2);
    assert_eq!(members(&world).len(), 2, "no wave more while they live");
}

#[test]
fn a_cue_start_waits_for_its_cue() {
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        world.register_event::<ZoneEntered>();
        CuesPlugin.build(schedule, world);
    });
    let mut waves = two_waves(1.0);
    waves["start"] = json!("cue");
    let gate = spawn_nest(&mut world, Vec2::ZERO, waves);
    world.insert(
        gate,
        Cues::new().on("zone_entered", [CueAction::start_waves()]),
    );
    let hero = world.spawn();
    frames(&mut world, &mut schedule, 3);
    assert!(!waves_of(&world, gate).is_started());
    assert!(members(&world).is_empty(), "nothing before its cue");
    assert_eq!(
        waves_of(&world, gate).inspect_rows()[0],
        ("state", "waiting (cue)".to_owned())
    );

    // The cue runs after the waves in the react phase: the first wave
    // comes at the next step.
    world
        .resource_mut::<EventQueue<ZoneEntered>>()
        .send(ZoneEntered::new(gate, hero, Vec2::ZERO));
    frame(&mut world, &mut schedule);
    assert!(waves_of(&world, gate).is_started());
    assert!(members(&world).is_empty());
    frame(&mut world, &mut schedule);
    assert_eq!(of_wave(&world, 1).len(), 2);

    // A started schedule ignores a start: a traced skip.
    world
        .resource_mut::<EventQueue<ZoneEntered>>()
        .send(ZoneEntered::new(gate, hero, Vec2::ZERO));
    frame(&mut world, &mut schedule);
    assert_eq!(waves_of(&world, gate).wave(), 1);
    assert!(
        world
            .resource::<KitTrace>()
            .iter()
            .any(|entry| entry.entity == gate
                && matches!(
                    entry.kind,
                    TraceKind::Skipped {
                        action: "waves",
                        ..
                    }
                )),
        "the second start was skipped"
    );
    assert!(!start_waves(&mut world, gate));
    assert!(!start_waves(&mut world, hero), "no schedule");
    assert!(
        crate::react::cues::changes_state(&CueAction::start_waves()),
        "a cutscene's skip keeps a start"
    );
}

#[test]
fn a_group_spawns_its_count_at_its_interval_after_its_delay() {
    let (mut world, mut schedule) = rig();
    let nest = spawn_nest(
        &mut world,
        Vec2::ZERO,
        json!({ "waves": [{ "groups": [
            { "prefab": "rat", "count": 3, "interval": 0.25, "delay": 0.5 },
            { "prefab": "bat" }
        ] }] }),
    );
    let mut seen = Vec::new();
    for _ in 0..10 {
        frame(&mut world, &mut schedule);
        seen.push((tagged(&world, "rat"), tagged(&world, "bat")));
    }
    // Its start at the first step; a rat at 0.5 s, 0.75 s and 1 s from it;
    // the bat at once.
    assert_eq!(
        seen,
        [
            (0, 1),
            (0, 1),
            (0, 1),
            (0, 1),
            (1, 1),
            (1, 1),
            (2, 1),
            (2, 1),
            (3, 1),
            (3, 1)
        ]
    );
    assert_eq!(
        world
            .resource::<KitTrace>()
            .iter()
            .filter(|entry| entry.entity == nest
                && matches!(entry.kind, TraceKind::Spawn { by: "waves", .. }))
            .count(),
        4
    );
}

#[test]
fn members_spawn_at_the_points_in_turn() {
    let (mut world, mut schedule) = rig();
    // Spawned out of place order: entity order decides.
    for x in [300.0, 100.0, 200.0] {
        world.spawn_with((
            Transform::from_position(Vec2::new(x, 0.0)),
            Tags::new(["spawn.pad"]),
        ));
    }
    world.spawn_with((
        Transform::from_position(Vec2::new(900.0, 0.0)),
        Tags::new(["team.enemy"]),
    ));
    let nest = spawn_nest(
        &mut world,
        Vec2::new(0.0, 50.0),
        json!({
            "at": { "all": ["spawn.pad"] },
            "rest": 0,
            "waves": [
                { "groups": [{ "prefab": "rat", "count": 4 }] },
                { "groups": [{ "prefab": "bat", "count": 2 }] }
            ]
        }),
    );
    frames(&mut world, &mut schedule, 2);
    let points = |world: &World, wave: u32| -> Vec<f32> {
        members(world)
            .into_iter()
            .filter(|&(_, number, ..)| number == wave)
            .map(|(.., point)| point.x)
            .collect()
    };
    assert_eq!(points(&world, 1), [300.0, 100.0, 200.0, 300.0]);
    for rat in of_wave(&world, 1) {
        world.despawn(rat);
    }
    frame(&mut world, &mut schedule);
    assert_eq!(waves_of(&world, nest).wave(), 2);
    // Sorted: the despawned rats' indices may come back in any order.
    let mut second = points(&world, 2);
    second.sort_by(f32::total_cmp);
    assert_eq!(second, [100.0, 200.0], "the turn runs on");

    // Points that none passes: the schedule's own.
    let (mut world, mut schedule) = rig();
    spawn_nest(
        &mut world,
        Vec2::new(0.0, 50.0),
        json!({
            "at": { "all": ["team.enemy"] },
            "waves": [{ "groups": [{ "prefab": "rat" }] }]
        }),
    );
    frame(&mut world, &mut schedule);
    assert_eq!(members(&world)[0].3, Vec2::new(0.0, 50.0));
}

#[test]
fn a_wave_clears_when_every_member_is_dead_or_gone() {
    let (mut world, mut schedule) = rig();
    let nest = spawn_nest(
        &mut world,
        Vec2::ZERO,
        json!({ "waves": [{ "groups": [{ "prefab": "rat", "count": 3 }] }] }),
    );
    // Two steps in one frame: its members are queued, not landed, so the
    // second step clears nothing though none lives yet.
    world.resource_mut::<Time>().advance_frame(DT);
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert!(!waves_of(&world, nest).is_cleared());
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    frame(&mut world, &mut schedule);
    assert_eq!(waves_of(&world, nest).alive(), 3);

    let rats = of_wave(&world, 1);
    world.despawn(rats[0]);
    frame(&mut world, &mut schedule);
    assert_eq!(waves_of(&world, nest).alive(), 2, "one gone");
    world.insert(rats[1], Despawning);
    frame(&mut world, &mut schedule);
    assert_eq!(waves_of(&world, nest).alive(), 1, "one despawning");
    assert!(!waves_of(&world, nest).is_cleared());
    let dead: Health = serde_json::from_value(json!({ "max": 10, "current": 0 })).unwrap();
    world.insert(rats[2], dead);
    frame(&mut world, &mut schedule);
    let waves = waves_of(&world, nest);
    assert!(waves.is_cleared(), "the last dead by its health");
    assert_eq!(waves.alive(), 0);
    assert_eq!(waves.inspect_rows()[0], ("state", "cleared".to_owned()));
    assert_eq!(
        events(&world, nest),
        [
            (WAVE_STARTED, Some(1.0)),
            (WAVE_CLEARED, Some(1.0)),
            (WAVES_CLEARED, None)
        ]
    );
}

#[test]
fn the_next_wave_starts_after_its_rest_or_its_timer() {
    // Its rest: a quarter second after the last clears, before its own
    // `after` of two seconds.
    let (mut world, mut schedule) = rig();
    let mut waves = two_waves(0.25);
    waves["waves"][1]["after"] = json!(2.0);
    let nest_a = spawn_nest(&mut world, Vec2::ZERO, waves);
    frames(&mut world, &mut schedule, 2);
    for rat in of_wave(&world, 1) {
        world.despawn(rat);
    }
    let mut seen = Vec::new();
    for _ in 0..3 {
        frame(&mut world, &mut schedule);
        seen.push(waves_of(&world, nest_a).wave());
    }
    assert_eq!(seen, [1, 1, 2], "cleared, then two steps of rest");

    // Its timer: half a second from the last's start, the last still alive;
    // the third waits for the second's clear and its rest, not the first's.
    let (mut world, mut schedule) = rig();
    let nest_b = spawn_nest(
        &mut world,
        Vec2::ZERO,
        json!({
            "rest": 0.5,
            "waves": [
                { "groups": [{ "prefab": "rat" }] },
                { "groups": [{ "prefab": "bat" }], "after": 0.5 },
                { "groups": [{ "prefab": "rat" }] }
            ]
        }),
    );
    let mut seen = Vec::new();
    for _ in 0..5 {
        frame(&mut world, &mut schedule);
        seen.push(waves_of(&world, nest_b).wave());
    }
    assert_eq!(seen, [1, 1, 1, 1, 2]);
    assert_eq!(of_wave(&world, 1).len(), 1, "the first still alive");
    frame(&mut world, &mut schedule);
    for rat in of_wave(&world, 1) {
        world.despawn(rat);
    }
    frames(&mut world, &mut schedule, 8);
    assert_eq!(
        waves_of(&world, nest_b).wave(),
        2,
        "the first's clear starts no rest"
    );
    for bat in of_wave(&world, 2) {
        world.despawn(bat);
    }
    let mut seen = Vec::new();
    for _ in 0..6 {
        frame(&mut world, &mut schedule);
        seen.push(waves_of(&world, nest_b).wave());
    }
    assert_eq!(
        seen,
        [2, 2, 2, 2, 3, 3],
        "the second's clear, then its rest"
    );
}

#[test]
fn the_events_carry_the_waves_number() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(ControllerCues(Vec::new()));
    let at = Vec2::new(40.0, 8.0);
    let named = spawn_nest(&mut world, at, two_waves(0.0));
    let mut cues = Cues::new();
    for event in [WAVE_STARTED, WAVE_CLEARED, WAVES_CLEARED] {
        cues = cues.on(event, [CueAction::counter_add("seen", 1)]);
    }
    world.insert(named, cues);
    let plain = spawn_nest(&mut world, Vec2::ZERO, two_waves(0.0));
    frames(&mut world, &mut schedule, 2);
    for (member, ..) in members(&world) {
        world.despawn(member);
    }
    frames(&mut world, &mut schedule, 2);
    for (member, ..) in members(&world) {
        world.despawn(member);
    }
    frame(&mut world, &mut schedule);
    let expected = [
        (WAVE_STARTED, Some(1.0)),
        (WAVE_CLEARED, Some(1.0)),
        (WAVE_STARTED, Some(2.0)),
        (WAVE_CLEARED, Some(2.0)),
        (WAVES_CLEARED, None),
    ];
    assert_eq!(events(&world, named), expected);
    assert_eq!(events(&world, plain), expected);
    // Only the schedule whose cues name them pushes them, at its point.
    let pushed: Vec<_> = world
        .resource::<ControllerCues>()
        .0
        .iter()
        .map(|cue| (cue.event, cue.entity, cue.at, cue.amount))
        .collect();
    assert_eq!(
        pushed,
        expected
            .iter()
            .map(|&(event, amount)| (event, named, at, amount))
            .collect::<Vec<_>>()
    );
}

#[test]
fn waves_cleared_waits_for_every_wave_even_when_the_last_clears_first() {
    let (mut world, mut schedule) = rig();
    let nest = spawn_nest(
        &mut world,
        Vec2::ZERO,
        json!({
            "waves": [
                { "groups": [{ "prefab": "rat" }] },
                { "groups": [{ "prefab": "bat" }], "after": 0.25 }
            ]
        }),
    );
    frames(&mut world, &mut schedule, 4);
    assert_eq!(waves_of(&world, nest).wave(), 2);
    for bat in of_wave(&world, 2) {
        world.despawn(bat);
    }
    frame(&mut world, &mut schedule);
    assert!(
        !waves_of(&world, nest).is_cleared(),
        "the first still lives"
    );
    for rat in of_wave(&world, 1) {
        world.despawn(rat);
    }
    frame(&mut world, &mut schedule);
    assert!(waves_of(&world, nest).is_cleared());
    frames(&mut world, &mut schedule, 3);
    assert_eq!(
        events(&world, nest),
        [
            (WAVE_STARTED, Some(1.0)),
            (WAVE_STARTED, Some(2.0)),
            (WAVE_CLEARED, Some(2.0)),
            (WAVE_CLEARED, Some(1.0)),
            (WAVES_CLEARED, None)
        ],
        "once, after the last to clear"
    );
}

#[test]
fn the_load_refuses_bad_waves() {
    let (world, _) = rig();
    let components = world.resource::<ComponentRegistry>();
    let check = |value: Value| components.check_in("waves", &value, &world);
    let good = json!({
        "start": "cue",
        "at": { "all": ["spawn.pad"] },
        "rest": 0,
        "waves": [
            { "groups": [{ "prefab": "rat", "count": 256, "interval": 0, "delay": 0 }] },
            { "groups": [{ "prefab": "bat" }], "after": 1.5 }
        ]
    });
    check(good.clone()).unwrap();
    let with = |path: &[&str], value: Value| {
        let mut bad = good.clone();
        let mut at = &mut bad;
        for key in &path[..path.len() - 1] {
            at = match key.parse::<usize>() {
                Ok(index) => &mut at[index],
                Err(_) => &mut at[*key],
            };
        }
        at[path[path.len() - 1]] = value;
        bad
    };
    for (bad, why) in [
        (json!({}), "no waves"),
        (with(&["waves"], json!([])), "an empty list"),
        (with(&["waves", "0", "groups"], json!([])), "an empty wave"),
        (
            with(&["waves", "0", "groups", "0", "count"], json!(0)),
            "a count of 0",
        ),
        (
            with(&["waves", "0", "groups", "0", "count"], json!(257)),
            "a count past 256",
        ),
        (
            with(&["waves", "0", "groups", "0", "interval"], json!(-1)),
            "a negative interval",
        ),
        (
            with(&["waves", "0", "groups", "0", "delay"], json!(-1)),
            "a negative delay",
        ),
        (
            with(&["waves", "0", "groups", "0", "prefab"], json!("wolf")),
            "an unknown prefab",
        ),
        (
            with(&["waves", "0", "after"], json!(1.0)),
            "an after on the first wave",
        ),
        (with(&["waves", "1", "after"], json!(0)), "an after of 0"),
        (with(&["rest"], json!(-0.5)), "a negative rest"),
        (with(&["start"], json!("later")), "an unknown start"),
        (
            with(&["at"], json!({ "all": ["spawn.nowhere"] })),
            "an undeclared tag",
        ),
        (with(&["every"], json!(1)), "an unknown field"),
    ] {
        assert!(check(bad.clone()).is_err(), "{why}: {bad}");
    }
    // The cue action's one op.
    let start: CueAction = serde_json::from_value(json!({ "waves": "start" })).unwrap();
    assert_eq!(start, CueAction::start_waves());
    assert_eq!(
        serde_json::to_value(&start).unwrap(),
        json!({ "waves": "start" })
    );
    assert!(serde_json::from_value::<CueAction>(json!({ "waves": "stop" })).is_err());
}

#[test]
fn waves_idle_without_schedules() {
    let (mut world, mut schedule) = rig();
    // A member whose schedule is gone, and no schedule: nothing runs.
    let gone = world.spawn();
    world.despawn(gone);
    world.spawn_with((Transform::default(), WaveMember { by: gone, wave: 0 }));
    frames(&mut world, &mut schedule, 3);
    assert_eq!(world.resource::<KitTrace>().iter().count(), 0);
    assert_eq!(tagged(&world, "rat"), 0);

    // Without a `CommandBuffer` or a `Time`, or without a point, a
    // schedule holds.
    let held = spawn_nest(&mut world, Vec2::ZERO, two_waves(1.0));
    let pointless: Waves = serde_json::from_value(two_waves(1.0)).unwrap();
    let pointless = world.spawn_with((pointless,));
    let commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.resource_mut::<Time>().advance_frame(DT);
    step(&mut world, &mut schedule);
    assert!(!waves_of(&world, held).is_started());
    world.insert_resource(commands);
    let time = world.remove_resource::<Time>().unwrap();
    step(&mut world, &mut schedule);
    assert!(!waves_of(&world, held).is_started());
    world.insert_resource(time);
    frame(&mut world, &mut schedule);
    assert!(waves_of(&world, held).is_started());
    assert!(!waves_of(&world, pointless).is_started());
}

#[test]
fn a_restore_starts_a_schedule_over() {
    #[derive(Debug, Clone, Copy)]
    struct Marker;

    let (mut world, mut schedule) = rig();
    let nest = spawn_nest(&mut world, Vec2::ZERO, two_waves(0.0));
    saves::name(&mut world, nest, None, "nest").unwrap();
    frames(&mut world, &mut schedule, 2);
    let saved = capture_world(&world).unwrap();
    for rat in of_wave(&world, 1) {
        world.despawn(rat);
    }
    frame(&mut world, &mut schedule);
    assert_eq!(waves_of(&world, nest).wave(), 2);
    let kept = of_wave(&world, 2);
    assert_eq!(kept.len(), 1);

    restore_world(&mut world, &saved, &(Marker,)).unwrap();
    assert!(!waves_of(&world, nest).is_started(), "its run started over");
    assert_eq!(waves_of(&world, nest).wave(), 0);
    assert!(members(&world).is_empty(), "no member keeps a mark");
    let rats = tagged(&world, "rat");
    assert!(rats >= 2, "the save's two rats: {rats}");
    frame(&mut world, &mut schedule);
    assert_eq!(waves_of(&world, nest).wave(), 1, "its first wave again");
    assert_eq!(of_wave(&world, 1).len(), 2);
    assert_eq!(tagged(&world, "rat"), rats + 2);
    frame(&mut world, &mut schedule);
    assert_eq!(
        waves_of(&world, nest).alive(),
        2,
        "the kept rats count toward no wave"
    );
}

/// A `Floors` table: layer `world` (0) the base, `world_1` (1) floor 1's
/// copy of it.
fn floors_table(world: &mut World) {
    use tungsten_core::{Above, Floors, PhysicsLayers, insert_floors};
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    assert!(insert_floors(world, table));
}

#[test]
fn two_floors_a_waves_members_spawn_on_its_floor_or_their_pads() {
    use tungsten_core::{Floor, set_floor};
    // A nest on floor 1: its first wave's two rats on floor 1. A nest on
    // floor 0 naming a pad on floor 1 and one on floor 0: its three rats in
    // turn on their pads' floors. Without a table, on no floor.
    let floors = |world: &World| -> Vec<Option<i8>> {
        members(world)
            .iter()
            .map(|&(member, ..)| world.get::<Floor>(member).map(|floor| floor.0))
            .collect()
    };
    for table in [false, true] {
        let on = |floor: i8| table.then_some(floor);
        let (mut world, mut schedule) = rig();
        if table {
            floors_table(&mut world);
        }
        let nest = spawn_nest(&mut world, Vec2::new(64.0, 32.0), two_waves(1.0));
        set_floor(&mut world, nest, 1);
        frame(&mut world, &mut schedule);
        assert_eq!(floors(&world), [on(1); 2], "table {table}");

        let (mut world, mut schedule) = rig();
        if table {
            floors_table(&mut world);
        }
        for floor in [1, 0] {
            let pad = world.spawn_with((
                Transform::from_position(Vec2::new(100.0, 0.0)),
                Tags::new(["spawn.pad"]),
            ));
            set_floor(&mut world, pad, floor);
        }
        spawn_nest(
            &mut world,
            Vec2::new(0.0, 50.0),
            json!({
                "at": { "all": ["spawn.pad"] },
                "rest": 0,
                "waves": [{ "groups": [{ "prefab": "rat", "count": 3 }] }]
            }),
        );
        frame(&mut world, &mut schedule);
        assert_eq!(floors(&world), [on(1), on(0), on(1)], "table {table}");
    }
}
