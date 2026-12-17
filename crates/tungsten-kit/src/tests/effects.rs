use super::*;
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::{
    CommandBuffer, ComponentRegistry, PrefabData, PrefabRegistry, Schedule, Stage, Transform,
};

use crate::damage::health::{Damaged, HealthPlugin};
use crate::foundation::stats::StatsPlugin;
use crate::foundation::tags::TagsPlugin;
use crate::foundation::trace::KitTrace;
use crate::motion::top_down::{TopDownMover, TopDownMoverPlugin};
use crate::react::counters::{Counters, CountersPlugin};
use crate::react::cues::{CueAction, Cues, CuesPlugin};
use crate::{KIT_INTENT, KIT_REACT, KIT_RESOLVE, KIT_TICK, Line, Read, TagFilter, TagSet};

const STEP: f32 = 1.0 / 60.0;

/// The status tags the tests declare.
const STATUS: [&str; 6] = [
    "status.burning",
    "status.frozen",
    "status.thawed",
    "status.marked",
    "status.other",
    "status.warm",
];

/// A World with time, a command buffer, a trace and `build`'s plugins.
fn rig_with(build: impl FnOnce(&mut Schedule, &mut World)) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    let mut schedule = Schedule::new();
    build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

/// Tags, stats, health, counters, cues and effects.
fn rig() -> (World, Schedule) {
    rig_with(|schedule, world| {
        TagsPlugin::new().with_tags(STATUS).build(schedule, world);
        StatsPlugin::new()
            .with_stat("armor", f32::NEG_INFINITY, f32::INFINITY)
            .build(schedule, world);
        HealthPlugin.build(schedule, world);
        CountersPlugin.build(schedule, world);
        CuesPlugin.build(schedule, world);
        EffectsPlugin.build(schedule, world);
    })
}

/// One fixed step at the frame's `dt` (a world driven by hand reads the
/// game dt), then the command flush that ends the frame.
fn step(world: &mut World, schedule: &mut Schedule, dt: f32) {
    world.resource_mut::<Time>().advance_frame(dt);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule, STEP);
    }
}

/// Inserts `effect` as the `effects` entry `id`.
fn insert(world: &mut World, id: &str, effect: Effect) -> DataRef<Effect> {
    world.resource_mut::<DataRegistry>().insert(id, effect);
    DataRef::by_id(id)
}

fn stat(world: &World, entity: Entity, name: &str) -> Option<f32> {
    world.get::<Stats>(entity).and_then(|stats| stats.get(name))
}

fn has_tag(world: &World, entity: Entity, tag: &str) -> bool {
    world.get::<Tags>(entity).is_some_and(|tags| tags.has(tag))
}

fn instances(world: &World, entity: Entity) -> Vec<(Option<String>, u32, Option<f32>)> {
    world.get::<Effects>(entity).map_or(Vec::new(), |effects| {
        effects
            .instances()
            .map(|i| (i.effect().id().map(str::to_owned), i.stacks(), i.left()))
            .collect()
    })
}

fn applied(world: &World) -> Vec<(Entity, u32, Option<String>)> {
    world
        .resource::<EventQueue<EffectApplied>>()
        .iter()
        .map(|event| (event.entity, event.stacks, event.id.clone()))
        .collect()
}

/// The stacks of the last `EffectApplied` sent.
fn last_applied(world: &World) -> Option<u32> {
    world
        .resource::<EventQueue<EffectApplied>>()
        .iter()
        .last()
        .map(|event| event.stacks)
}

fn expired(world: &World) -> Vec<(Entity, Option<String>, bool)> {
    world
        .resource::<EventQueue<EffectExpired>>()
        .iter()
        .map(|event| (event.entity, event.id.clone(), event.ended))
        .collect()
}

fn skipped(world: &World, entity: Entity) -> Vec<(&'static str, &'static str)> {
    world
        .resource::<KitTrace>()
        .about(entity)
        .filter_map(|entry| match entry.kind {
            TraceKind::Skipped { action, why, .. } => Some((action, why)),
            _ => None,
        })
        .collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn the_plugin_registers_its_kinds_queues_and_systems() {
    let (world, schedule) = rig_with(|schedule, world| EffectsPlugin.build(schedule, world));
    assert!(world.has_event::<EffectApplied>() && world.has_event::<EffectExpired>());
    assert!(world.has_resource::<EffectRequests>());
    let data = world.resource::<DataRegistry>();
    assert_eq!(data.kind_of::<Effect>(), Some(EFFECTS));
    assert_eq!(data.kind_of::<Curve>(), Some(CURVES));
    assert!(
        world
            .resource::<ComponentRegistry>()
            .names()
            .any(|n| n == EFFECTS)
    );
    assert_eq!(schedule.stage_of(EFFECT_TICK), Some(Stage::FixedUpdate));
    assert_eq!(schedule.stage_of(EFFECT_RESOLVE), Some(Stage::FixedUpdate));
    let names: Vec<&str> = schedule.names(Stage::FixedUpdate).collect();
    let at = |name: &str| names.iter().position(|n| *n == name).unwrap();
    assert!(at(KIT_TICK) < at(EFFECT_TICK) && at(EFFECT_TICK) < at(KIT_INTENT));
    assert!(at(KIT_RESOLVE) < at(EFFECT_RESOLVE) && at(EFFECT_RESOLVE) < at(KIT_REACT));
}

#[test]
fn a_scale_curve_with_a_y_below_0_is_refused_at_load() {
    let (mut world, _) = rig();
    let bad = Effect::new().with_scale(
        DataRef::inline(Curve::new([(0.0, 1.0), (1.0, -0.5)])),
        Scaled::ALL,
    );
    let error = bad.check(&world).unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.kind, error.id.as_str()),
        ("scale.curve", "curve with every y at least 0", "[1, -0.5]")
    );
    world
        .resource_mut::<DataRegistry>()
        .insert("dip", Curve::new([(0.0, -1.0)]));
    let by_id = Effect::new().with_scale(DataRef::by_id("dip"), Scaled::ALL);
    assert_eq!(by_id.check(&world).unwrap_err().field, "scale.curve");
    let missing = Effect::new().with_scale(DataRef::by_id("nowhere"), Scaled::ALL);
    let error = missing.check(&world).unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.kind),
        ("scale.curve", "curves")
    );
    world
        .resource_mut::<DataRegistry>()
        .insert("rise", Curve::new([(0.0, 0.0), (1.0, 2.0)]));
    assert!(
        Effect::new()
            .with_scale(DataRef::by_id("rise"), Scaled::ALL)
            .check(&world)
            .is_ok()
    );
    // The scene component's check names the entry's index.
    let components = world.resource::<ComponentRegistry>();
    let error = components
        .check_in(
            EFFECTS,
            &json!([
                "rise_effect",
                { "scale": { "curve": [[0, -1]] } }
            ]),
            &world,
        )
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("field `0`: unknown effects `rise_effect`"),
        "{error}"
    );
    let error = components
        .check_in(
            EFFECTS,
            &json!([{ "scale": { "curve": [[0, -1]] } }]),
            &world,
        )
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("field `0.scale.curve`: unknown curve with every y at least 0"),
        "{error}"
    );
    let error = components
        .check_in(EFFECTS, &json!([{ "grant": ["status.nowhere"] }]), &world)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("field `0.grant.0`: unknown tag `status.nowhere`"),
        "{error}"
    );
    let error = components
        .check_in(EFFECTS, &json!([{ "on_expire": "gone" }]), &world)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("field `0.on_expire`: unknown effects `gone`"),
        "{error}"
    );
    assert!(
        components
            .check_in(
                EFFECTS,
                &json!([{ "duration": 1, "grant": ["status.marked"] }]),
                &world
            )
            .is_ok()
    );
}

#[test]
fn a_stack_at_its_limit_keeps_its_count_and_its_time_follows_refresh() {
    for (refresh, left_after) in [
        (Refresh::Refresh, 1.0),
        (Refresh::Keep, 1.0 - 2.0 * STEP),
        (Refresh::Extend, 3.0 - 2.0 * STEP),
    ] {
        let (mut world, mut schedule) = rig();
        let effect = insert(
            &mut world,
            "stacking",
            Effect::new()
                .with_duration(1.0)
                .with_stack(2, refresh, Expire::Clear)
                .with_modifier("armor", Modifier::Add(1.0)),
        );
        let knight = world.spawn_with((Stats::new().with("armor", 0.0),));
        let request = EffectRequest::new(knight, effect);
        let mut counts = Vec::new();
        assert_eq!(request.clone().apply(&mut world), Applied::Applied);
        counts.push(last_applied(&world));
        steps(&mut world, &mut schedule, 1);
        assert_eq!(request.clone().apply(&mut world), Applied::Stacked);
        counts.push(last_applied(&world));
        steps(&mut world, &mut schedule, 1);
        assert_eq!(request.apply(&mut world), Applied::Stacked, "at the limit");
        counts.push(last_applied(&world));
        let [(id, stacks, left)] = &instances(&world, knight)[..] else {
            panic!("one instance");
        };
        assert_eq!((id.as_deref(), *stacks), (Some("stacking"), 2));
        assert!(close(left.unwrap(), left_after), "{refresh:?}: {left:?}");
        assert_eq!(stat(&world, knight, "armor"), Some(2.0), "per stack");
        assert_eq!(counts, [Some(1), Some(2), Some(2)]);
    }
}

#[test]
fn remove_one_drops_a_stack_and_restarts_and_clear_ends_every_stack() {
    let (mut world, mut schedule) = rig();
    let effect = insert(
        &mut world,
        "swift",
        Effect::new()
            .with_duration(2.0 * STEP)
            .with_stack(3, Refresh::Refresh, Expire::RemoveOne)
            .with_modifier(Stats::MOVE_SPEED, Modifier::Pct(0.1)),
    );
    let hero = world.spawn_with((Stats::new().with(Stats::MOVE_SPEED, 100.0),));
    for _ in 0..3 {
        EffectRequest::new(hero, effect.clone()).apply(&mut world);
    }
    assert!(close(stat(&world, hero, Stats::MOVE_SPEED).unwrap(), 130.0));
    let mut seen = Vec::new();
    let mut ended = 0;
    for _ in 0..7 {
        steps(&mut world, &mut schedule, 1);
        seen.push((
            instances(&world, hero).first().map(|(_, n, _)| *n),
            stat(&world, hero, Stats::MOVE_SPEED).unwrap().round(),
        ));
        ended += expired(&world).len();
    }
    assert_eq!(
        seen,
        [
            (Some(3), 130.0),
            (Some(2), 120.0),
            (Some(2), 120.0),
            (Some(1), 110.0),
            (Some(1), 110.0),
            (None, 100.0),
            (None, 100.0),
        ]
    );
    assert_eq!(ended, 1, "once, at the last stack's end");

    let (mut world, mut schedule) = rig();
    let effect = insert(
        &mut world,
        "swift",
        Effect::new()
            .with_duration(2.0 * STEP)
            .with_stack(3, Refresh::Refresh, Expire::Clear)
            .with_modifier(Stats::MOVE_SPEED, Modifier::Pct(0.1)),
    );
    let hero = world.spawn_with((Stats::new().with(Stats::MOVE_SPEED, 100.0),));
    for _ in 0..3 {
        EffectRequest::new(hero, effect.clone()).apply(&mut world);
    }
    steps(&mut world, &mut schedule, 2);
    assert!(instances(&world, hero).is_empty());
    assert_eq!(stat(&world, hero, Stats::MOVE_SPEED), Some(100.0));
    assert_eq!(expired(&world), [(hero, Some("swift".to_string()), false)]);
}

#[test]
fn modifiers_leave_with_their_source_and_a_games_own_stay() {
    let (mut world, _) = rig();
    let mut stats = Stats::new().with("armor", 2.0);
    stats.add_modifier("armor", "boots", Modifier::Add(1.0));
    let knight = world.spawn_with((stats, Resist::new().with_factor("status", 0.5)));
    let curse = DataRef::inline(
        Effect::new()
            .with_modifier("armor", Modifier::Mul(2.0))
            .with_resist("status", Modifier::Mul(3.0))
            .with_resist("status.burning", Modifier::Add(0.5)),
    );
    EffectRequest::new(knight, curse.clone()).apply(&mut world);
    assert_eq!(stat(&world, knight, "armor"), Some(6.0));
    let resist = world.get::<Resist>(knight).unwrap();
    assert_eq!(resist.factor(&Tags::new(["status.burning"])), 1.5 * 1.5);
    assert!(end_effect(&mut world, knight, &curse));
    assert!(!end_effect(&mut world, knight, &curse), "gone");
    assert_eq!(stat(&world, knight, "armor"), Some(3.0), "the boots stay");
    let resist = world.get::<Resist>(knight).unwrap();
    assert_eq!(resist.factor(&Tags::new(["status.burning"])), 0.5);
    assert_eq!(
        resist.base("status.burning"),
        None,
        "a tag listed by the effect alone left"
    );
    assert_eq!(expired(&world), [(knight, None, true)]);
    // A target without stats or resist takes nothing, traced once.
    let bare = world.spawn();
    EffectRequest::new(bare, curse.clone()).apply(&mut world);
    EffectRequest::new(bare, curse).apply(&mut world);
    assert_eq!(
        skipped(&world, bare),
        [("modifiers", NO_STATS), ("resist", NO_RESIST)]
    );
}

#[test]
fn a_with_line_is_kept_for_reads_in_context_and_leaves_with_its_instance() {
    let (mut world, _) = rig();
    let knight = world.spawn_with((Stats::new().with("armor", 2.0),));
    let focused = Effect::new()
        .with_modifier("armor", Modifier::Add(1.0))
        .with_line(
            "armor",
            Line::new(Modifier::Mul(2.0)).with(TagFilter::new().all(["status.burning"])),
        );
    let lines: Vec<(&str, bool)> = focused
        .lines()
        .map(|(stat, line)| (stat, line.is_scoped()))
        .collect();
    assert_eq!(lines, [("armor", false), ("armor", true)]);
    let focused = DataRef::inline(focused);
    EffectRequest::new(knight, focused.clone()).apply(&mut world);
    let stats = world.get::<Stats>(knight).unwrap();
    assert_eq!(
        stats.get("armor"),
        Some(3.0),
        "an unscoped line is a modifier"
    );
    let burning = [TagSet::Name("status.burning")];
    assert_eq!(stats.read("armor", &Read::new(&burning)), Some(6.0));
    assert_eq!(stats.read("armor", &Read::default()), Some(3.0));
    let kept: Vec<&str> = stats.lines().map(|(_, source, _)| source).collect();
    assert_eq!(kept.len(), 1);
    assert!(kept[0].starts_with("effect#"), "{kept:?}");
    assert!(end_effect(&mut world, knight, &focused));
    let stats = world.get::<Stats>(knight).unwrap();
    assert_eq!(stats.lines().count(), 0);
    assert_eq!(stats.read("armor", &Read::new(&burning)), Some(2.0));

    // The data form, its tags checked at the load.
    let data = json!({ "modifiers": [{ "stat": "armor", "modifier": { "mul": 2 }, "with": { "all": ["status.burning"] }, "against": { "none": ["status.frozen"] } }] });
    let effect: Effect = serde_json::from_value(data.clone()).unwrap();
    let back = serde_json::to_value(&effect).unwrap();
    assert_eq!(
        back["modifiers"],
        json!([{ "stat": "armor", "modifier": { "mul": 2.0 }, "with": { "all": ["status.burning"] }, "against": { "none": ["status.frozen"] } }])
    );
    assert!(effect.check(&world).is_ok());
    let unknown: Effect = serde_json::from_value(json!({ "modifiers": [{ "stat": "armor", "modifier": { "mul": 2 }, "while": { "all": ["status.unknown"] } }] })).unwrap();
    let error = unknown.check(&world).unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.id.as_str()),
        ("modifiers.0.while.all.0", "status.unknown")
    );
    let scoped_override = json!({ "modifiers": [{ "stat": "armor", "modifier": { "override": 0 }, "with": { "all": ["status.burning"] } }] });
    assert!(serde_json::from_value::<Effect>(scoped_override).is_err());
}

#[test]
fn a_line_on_a_stat_spent_at_use_that_waits_for_the_hit_is_refused_at_load() {
    let load = |line: serde_json::Value| {
        serde_json::from_value::<Effect>(json!({ "modifiers": [line] })).map(|_| ())
    };
    // A sheet spends these at the use, before any hit: `against`, or a state
    // tag in `with`, only the hit knows.
    for stat in [Stats::SKILL_LEVEL, Stats::COST, Stats::COOLDOWN] {
        for (field, filter) in [("against", "team.enemy"), ("with", "delivery.chained")] {
            let line =
                json!({ "stat": stat, "modifier": { "add": 1 }, field: { "all": [filter] } });
            let loaded = load(line);
            assert!(
                loaded
                    .as_ref()
                    .is_err_and(|error| error.to_string().contains("may not wait for the hit")),
                "a line on {stat} {field} {filter} loads: {loaded:?}"
            );
        }
        let holder = json!({ "stat": stat, "modifier": { "add": 1 }, "while": { "all": ["status.burning"] } });
        assert!(load(holder).is_ok(), "{stat} while the holder burns loads");
        assert!(load(json!({ "stat": stat, "modifier": { "add": 1 } })).is_ok());
    }
    let armor =
        json!({ "stat": "armor", "modifier": { "add": 1 }, "against": { "all": ["team.enemy"] } });
    assert!(
        load(armor).is_ok(),
        "a stat read at the hit may wait for it"
    );
    // The Rust builder refuses it as it is built, not at the hit.
    let built = std::panic::catch_unwind(|| {
        Effect::new().with_line(
            Stats::COST,
            Line::new(Modifier::Add(1.0)).against(TagFilter::new().all(["team.enemy"])),
        )
    });
    let Err(panic) = built else {
        panic!("Effect::with_line builds a line on cost against an enemy");
    };
    let message = panic.downcast_ref::<String>().unwrap();
    assert!(message.starts_with("Effect::with_line:"), "{message}");
}

#[test]
fn a_resist_modifier_scopes_its_factor_and_moves_its_floor() {
    let (mut world, _) = rig();
    let knight = world.spawn_with((Resist::new()
        .with_factor("status", 0.5)
        .with_floor("status", 0.25),));
    let braced = Effect::new()
        .with_resist_line(
            "status.burning",
            Line::new(Modifier::Mul(0.5)).with(TagFilter::new().all(["side.front"])),
        )
        .with_resist("status", Modifier::Mul(0.25))
        .with_resist_floor("status", Modifier::Add(0.25));
    assert_eq!(braced.resist().count(), 2);
    assert_eq!(
        braced.resist_floors().collect::<Vec<_>>(),
        [("status", Modifier::Add(0.25))]
    );
    let braced = DataRef::inline(braced);
    EffectRequest::new(knight, braced.clone()).apply(&mut world);
    let resist = world.get::<Resist>(knight).unwrap();
    let burning = Tags::new(["status.burning"]);
    assert_eq!(resist.floor("status"), Some(0.5));
    assert_eq!(
        resist.factor(&burning),
        0.5,
        "0.125 rises to the moved floor"
    );
    let front = [TagSet::Name("side.front")];
    assert_eq!(
        resist.factor_in(&burning, &Read::new(&front)),
        0.25,
        "and the front's half"
    );
    assert!(end_effect(&mut world, knight, &braced));
    let resist = world.get::<Resist>(knight).unwrap();
    assert_eq!(
        (resist.floor("status"), resist.factor(&burning)),
        (Some(0.25), 0.5)
    );
    assert_eq!(resist.factor_in(&burning, &Read::new(&front)), 0.5);

    // The data form: each of `modifier` and `floor`, the filters on the
    // modifier, the tags checked at the load.
    let data = json!({ "resist": [
        { "tag": "status", "modifier": { "mul": 2 }, "with": { "all": ["side.rear"] }, "against": { "all": ["status.marked"] } },
        { "tag": "status", "floor": { "add": 0.5 } }
    ] });
    let effect: Effect = serde_json::from_value(data.clone()).unwrap();
    assert_eq!(
        serde_json::to_value(&effect).unwrap()["resist"],
        json!([
            { "tag": "status", "modifier": { "mul": 2.0 }, "with": { "all": ["side.rear"] }, "against": { "all": ["status.marked"] } },
            { "tag": "status", "floor": { "add": 0.5 } }
        ])
    );
    assert!(effect.check(&world).is_ok());
    for bad in [
        json!({ "resist": [{ "tag": "status" }] }),
        json!({ "resist": [{ "tag": "status", "with": { "all": ["side.rear"] }, "floor": { "add": 1 } }] }),
        json!({ "resist": [{ "tag": "status", "modifier": { "override": 1 }, "against": { "all": ["status.marked"] } }] }),
    ] {
        assert!(
            serde_json::from_value::<Effect>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    let unknown: Effect = serde_json::from_value(json!({ "resist": [{ "tag": "status", "modifier": { "mul": 2 }, "against": { "all": ["status.unknown"] } }] })).unwrap();
    let error = unknown.check(&world).unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.id.as_str()),
        ("resist.0.against.all.0", "status.unknown")
    );
}

#[test]
fn a_tag_two_instances_grant_leaves_with_the_second_to_expire_in_both_orders() {
    for (first, second) in [(1, 3), (3, 1)] {
        let (mut world, mut schedule) = rig();
        let short = insert(
            &mut world,
            "short",
            Effect::new()
                .with_duration(first as f32 * STEP)
                .with_grant(["status.marked"]),
        );
        let long = insert(
            &mut world,
            "long",
            Effect::new()
                .with_duration(second as f32 * STEP)
                .with_grant(["status.marked", "status.other"]),
        );
        let golem = world.spawn();
        EffectRequest::new(golem, short).apply(&mut world);
        EffectRequest::new(golem, long).apply(&mut world);
        let effects = world.get::<Effects>(golem).unwrap();
        assert_eq!(
            effects.granted().collect::<Vec<_>>(),
            [("status.marked", 2), ("status.other", 1)]
        );
        let mut marked = Vec::new();
        for _ in 0..4 {
            steps(&mut world, &mut schedule, 1);
            marked.push((
                has_tag(&world, golem, "status.marked"),
                has_tag(&world, golem, "status.other"),
            ));
        }
        // `marked` stays while either instance runs; `other` leaves with
        // the one that granted it.
        let expected: Vec<(bool, bool)> = (1..=4)
            .map(|at| (at < first.max(second), at < second))
            .collect();
        assert_eq!(marked, expected, "{first} then {second}");
        assert_eq!(world.get::<Effects>(golem).unwrap().granted().count(), 0);
    }
    // A tag the entity carried before stays.
    let (mut world, mut schedule) = rig();
    let mark = Effect::new()
        .with_duration(STEP)
        .with_grant(["status.marked"]);
    let veteran = world.spawn_with((Tags::new(["status.marked", "team.x"]),));
    EffectRequest::new(veteran, DataRef::inline(mark)).apply(&mut world);
    steps(&mut world, &mut schedule, 2);
    assert!(instances(&world, veteran).is_empty());
    assert!(has_tag(&world, veteran, "status.marked") && has_tag(&world, veteran, "team.x"));
}

#[test]
fn an_effect_that_only_counts_down_keeps_the_full_steps_time_and_end() {
    // Alone, and among a crowd of ticking effects that rests the counting
    // pass, so the full step counts it on most steps.
    for crowd in [0, 40] {
        only_counting_effects_end_as_ticking_ones_do(crowd);
    }
}

fn only_counting_effects_end_as_ticking_ones_do(crowd: usize) {
    let (mut world, mut schedule) = rig();
    // `plain` and the inline twin only count their time, which the tick
    // does in place; `ticking` has a period, so it takes the full step.
    let timed = || Effect::new().with_duration(0.25);
    let plain = insert(&mut world, "plain", timed().with_grant(["status.marked"]));
    let ticking = insert(&mut world, "ticking", timed().with_period(10.0));
    for _ in 0..crowd {
        let holder = world.spawn();
        EffectRequest::new(holder, ticking.clone()).apply(&mut world);
    }
    let holders = [plain, DataRef::inline(timed()), ticking].map(|effect| {
        let holder = world.spawn();
        EffectRequest::new(holder, effect).apply(&mut world);
        holder
    });
    let lefts = |world: &World| {
        holders.map(|holder| instances(world, holder).first().map(|instance| instance.2))
    };
    // A step of no time moves none of them.
    let before = lefts(&world);
    step(&mut world, &mut schedule, 0.0);
    assert_eq!(lefts(&world), before);
    let mut ended = [None; 3];
    for at in 1..=20 {
        step(&mut world, &mut schedule, STEP);
        let [plain, inline, ticking] = lefts(&world);
        assert_eq!(
            (plain, inline),
            (ticking, ticking),
            "step {at}, crowd {crowd}"
        );
        for (holder, end) in ended.iter_mut().enumerate() {
            if end.is_none() && instances(&world, holders[holder]).is_empty() {
                *end = Some(at);
                assert!(
                    expired(&world)
                        .iter()
                        .any(|event| event.0 == holders[holder]),
                    "the end's event in its step"
                );
            }
        }
        assert_eq!(
            has_tag(&world, holders[0], "status.marked"),
            ended[0].is_none()
        );
    }
    assert_eq!(ended, [Some(15); 3]);
    // An entry reloaded with a period takes the full step from the next
    // one: its payload lands.
    let golem = world.spawn_with((Health::new(10.0),));
    let burn = insert(&mut world, "burn", Effect::new().with_duration(1.0));
    EffectRequest::new(golem, burn).apply(&mut world);
    steps(&mut world, &mut schedule, 2);
    insert(
        &mut world,
        "burn",
        Effect::new()
            .with_duration(1.0)
            .with_period(STEP)
            .with_damage(1.0),
    );
    steps(&mut world, &mut schedule, 3);
    assert!(world.get::<Health>(golem).unwrap().current() < 10.0);
}

#[test]
fn a_counted_instance_moved_to_another_world_is_read_by_its_id_there() {
    // A holder the counting pass has read carries the pass's token, and its
    // instances their entries' places in that pass. Another World's pass
    // keeps its own entries, in its own order, so it must not trust the
    // places: there `plain` has a period and damage, and the entry at the
    // place the instance carries only counts.
    let (mut home, mut home_schedule) = rig();
    let plain = insert(&mut home, "plain", Effect::new().with_duration(2.0));
    let holder = home.spawn_with((Health::new(10.0),));
    EffectRequest::new(holder, plain).apply(&mut home);
    steps(&mut home, &mut home_schedule, 3);
    let carried = home.get::<Effects>(holder).unwrap().clone();
    assert!(
        carried.counted.0.is_some(),
        "the home World's pass read the holder"
    );
    assert_eq!(carried.instances[0].slot.0, 1, "its first known entry");

    let (mut away, mut away_schedule) = rig();
    // The away World's first known entry is another effect, one that only
    // counts; `plain` ticks there.
    let other = insert(&mut away, "other", Effect::new().with_duration(9.0));
    insert(
        &mut away,
        "plain",
        Effect::new()
            .with_duration(2.0)
            .with_period(STEP)
            .with_damage(1.0),
    );
    let bystander = away.spawn();
    EffectRequest::new(bystander, other).apply(&mut away);
    steps(&mut away, &mut away_schedule, 2);
    let guest = away.spawn_with((Health::new(10.0),));
    away.insert(guest, carried.clone());
    steps(&mut away, &mut away_schedule, 4);
    assert!(
        away.get::<Health>(guest).unwrap().current() < 10.0,
        "the moved instance's period ran: the away pass read its ID"
    );

    // A clone keeps the mark, and at home it still only counts: its time
    // runs down with no payload.
    let twin = home.spawn_with((Health::new(10.0),));
    home.insert(twin, carried);
    let left = |world: &World, entity| instances(world, entity).first().map(|instance| instance.2);
    let before = left(&home, twin);
    steps(&mut home, &mut home_schedule, 2);
    assert!(left(&home, twin) < before);
    assert_eq!(left(&home, twin), left(&home, holder));
    assert_eq!(home.get::<Health>(twin).unwrap().current(), 10.0);
}

#[test]
fn the_counting_passes_mark_is_no_part_of_an_instance() {
    // Two instances that differ only in the mark are equal and print the
    // same, as they did before the mark: a save, a test's comparison and a
    // trace read an instance, not which pass last looked at it.
    let (mut world, mut schedule) = rig();
    let plain = insert(&mut world, "plain", Effect::new().with_duration(2.0));
    let holder = world.spawn();
    EffectRequest::new(holder, plain).apply(&mut world);
    let fresh_holder = world.get::<Effects>(holder).unwrap().clone();
    let fresh = fresh_holder.instances[0].clone();
    assert!(fresh_holder.counted.0.is_none() && fresh.slot.0 == 0);
    step(&mut world, &mut schedule, 0.0);
    let marked_holder = world.get::<Effects>(holder).unwrap().clone();
    let marked = marked_holder.instances[0].clone();
    assert!(marked_holder.counted.0.is_some() && marked.slot.0 == 1);
    assert_eq!(marked, fresh);
    assert_eq!(marked_holder, fresh_holder);
    assert_eq!(format!("{marked_holder:?}"), format!("{fresh_holder:?}"));
    assert!(!format!("{marked_holder:?}").contains("counted"));
    assert_eq!(
        std::mem::size_of::<EffectInstance>(),
        168,
        "no larger for its slot"
    );
    let printed = format!("{marked:?}");
    assert_eq!(printed, format!("{fresh:?}"));
    assert!(
        printed.starts_with("EffectInstance { effect: ") && printed.ends_with("emit_left: None }"),
        "{printed}"
    );
    assert!(
        !printed.contains("counted") && !printed.contains("slot"),
        "{printed}"
    );
    // A save writes no mark, and what it reads back carries none.
    let saved = serde_json::to_string(&marked).unwrap();
    assert_eq!(saved, serde_json::to_string(&fresh).unwrap());
    let read: EffectInstance = serde_json::from_str(&saved).unwrap();
    assert_eq!(read.slot.0, 0);
    let saved = serde_json::to_string(&marked_holder).unwrap();
    assert_eq!(saved, serde_json::to_string(&fresh_holder).unwrap());
    let read: Effects = serde_json::from_str(&saved).unwrap();
    assert!(read.counted.0.is_none() && read.instances[0].slot.0 == 0);
}

#[test]
fn the_id_mask_follows_each_way_an_instance_joins_or_leaves() {
    // The ID mask (P6) is the one the holder's instances make after every
    // join and leave: `put_back` checks it after each change, and each read
    // by ID checks it and finds the instance the walk without it finds.
    let (mut world, mut schedule) = rig();
    let short = insert(&mut world, "short", Effect::new().with_duration(2.0 * STEP));
    let long = insert(&mut world, "long", Effect::new().with_duration(9.0));
    let chill = insert(&mut world, "chill", Effect::new().with_intensity(4.0, 0.0));
    let inline = DataRef::inline(Effect::new().with_duration(9.0));
    let holder = world.spawn();
    let ids = ["short", "long", "chill", "absent"];
    let has = |world: &World| {
        let effects = world.get::<Effects>(holder).unwrap();
        ids.map(|id| effects.has(id))
    };
    for effect in [&short, &long, &chill, &inline] {
        let request = EffectRequest::new(holder, effect.clone()).with_amount(2.0);
        assert_eq!(request.apply(&mut world), Applied::Applied);
    }
    // A second `long` apart from the first: one leaving keeps its bit.
    let apart = apply_apart_quietly(&mut world, &EffectRequest::new(holder, long.clone()));
    assert_eq!(has(&world), [true, true, true, false]);
    let effects = world.get::<Effects>(holder).unwrap();
    assert_eq!((effects.stacks("long"), effects.stacks("absent")), (1, 0));
    assert_eq!(
        (effects.intensity("chill"), effects.intensity("long")),
        (Some(2.0), None)
    );
    assert_eq!(effects.instances().count(), 5);

    // Run out in the tick.
    steps(&mut world, &mut schedule, 3);
    assert_eq!(has(&world), [false, true, true, false]);
    // Ended by its serial, with another of its entry left; then by its entry.
    assert!(end_effect_serial(&mut world, holder, apart.unwrap()));
    assert_eq!(has(&world), [false, true, true, false]);
    assert!(end_effect(&mut world, holder, &long));
    assert_eq!(has(&world), [false, false, true, false]);
    // Consumed to nothing.
    assert!(consume(&mut world, holder, &chill, 2.0, 0));
    assert_eq!(has(&world), [false, false, false, false]);
    // The effect in place is left, and it has no ID to set a bit.
    let effects = world.get::<Effects>(holder).unwrap();
    assert_eq!((effects.instances().count(), effects.ids.0), (1, 0));

    // A save's instances make the mask of what it reads back.
    EffectRequest::new(holder, long).apply(&mut world);
    let saved = serde_json::to_value(world.get::<Effects>(holder).unwrap()).unwrap();
    let read: Effects = serde_json::from_value(saved).unwrap();
    assert_eq!(read.ids.0, IdMask::bit("long"));
    assert!(read.has("long") && !read.has("short"));
}

#[test]
fn the_id_mask_is_no_part_of_the_effects() {
    // Two holders that differ only in the mask are equal, print the same
    // and save the same: a save, a digest, a comparison and a trace read the
    // instances, not the cache of their IDs.
    let (mut world, _) = rig();
    let long = insert(&mut world, "long", Effect::new().with_duration(9.0));
    let holder = world.spawn();
    EffectRequest::new(holder, long).apply(&mut world);
    let right = world.get::<Effects>(holder).unwrap().clone();
    let mut other = right.clone();
    other.ids = IdMask(!right.ids.0);
    assert_eq!(other, right);
    assert_eq!(format!("{other:?}"), format!("{right:?}"));
    assert!(!format!("{right:?}").contains("ids"));
    let saved = serde_json::to_string(&right).unwrap();
    assert_eq!(serde_json::to_string(&other).unwrap(), saved);
    assert!(!saved.contains("ids"), "{saved}");
    // A `Vec` takes half the bytes on a 32-bit target.
    #[cfg(target_pointer_width = "64")]
    assert_eq!(
        std::mem::size_of::<Effects>(),
        96,
        "the mask's 8 bytes over 88"
    );
}

#[test]
#[should_panic(expected = "a stale effect-ID mask")]
fn a_stale_id_mask_fails_the_reads_check() {
    // The negative control: a mask that lost an instance's bit would read
    // the instance as absent, and the check on the read refuses it.
    let (mut world, _) = rig();
    let long = insert(&mut world, "long", Effect::new().with_duration(9.0));
    let holder = world.spawn();
    EffectRequest::new(holder, long).apply(&mut world);
    let mut stale = world.get::<Effects>(holder).unwrap().clone();
    stale.ids = IdMask::default();
    let _ = stale.has("long");
}

#[test]
fn a_blocking_tag_refuses_the_effect() {
    let (mut world, _) = rig();
    let frost = DataRef::inline(
        Effect::new()
            .with_duration(1.0)
            .with_grant(["status.frozen"])
            .with_blocked_by(["status.warm"]),
    );
    let cold = world.spawn();
    let warm = world.spawn_with((Tags::new(["status.warm"]),));
    assert_eq!(
        EffectRequest::new(cold, frost.clone()).apply(&mut world),
        Applied::Applied
    );
    assert_eq!(
        EffectRequest::new(warm, frost).apply(&mut world),
        Applied::Blocked
    );
    assert!(!has_tag(&world, warm, "status.frozen"));
    assert!(world.get::<Effects>(warm).is_none(), "nothing inserted");
    assert_eq!(skipped(&world, warm), [("apply", BLOCKED)]);
    assert_eq!(applied(&world).len(), 1);
}

#[test]
fn restore_stops_at_the_max_stat() {
    let (mut world, mut schedule) = rig();
    let regen = DataRef::inline(
        Effect::new()
            .with_period(0.1)
            .with_restore("mana", 1.5, "max_mana"),
    );
    let mage = world.spawn_with((Stats::new().with("mana", 95.0).with("max_mana", 100.0),));
    let full = world.spawn_with((Stats::new().with("mana", 120.0).with("max_mana", 100.0),));
    let mute = world.spawn_with((Stats::new().with("max_mana", 100.0),));
    for entity in [mage, full, mute] {
        EffectRequest::new(entity, regen.clone()).apply(&mut world);
    }
    let base = |world: &World, entity: Entity| world.get::<Stats>(entity).unwrap().base("mana");
    steps(&mut world, &mut schedule, 12);
    assert_eq!(base(&world, mage), Some(98.0), "two payloads in 0.2 s");
    steps(&mut world, &mut schedule, 12);
    assert_eq!(
        base(&world, mage),
        Some(100.0),
        "capped at max_mana's value"
    );
    steps(&mut world, &mut schedule, 60);
    assert_eq!(base(&world, mage), Some(100.0));
    assert_eq!(
        base(&world, full),
        Some(120.0),
        "a base above the cap is left alone"
    );
    assert_eq!(base(&world, mute), None, "a stat it lacks is not added");
    assert!(skipped(&world, mute).contains(&("restore", NO_RESTORE)));
    // The cap is the max stat's value, its modifiers counted.
    world
        .get_mut::<Stats>(mage)
        .unwrap()
        .add_modifier("max_mana", "ring", Modifier::Add(10.0));
    steps(&mut world, &mut schedule, 60);
    assert_eq!(base(&world, mage), Some(110.0));
    // An instant restore lands once, at the application.
    let potion = DataRef::inline(
        Effect::new()
            .with_duration(0.0)
            .with_restore("mana", 30.0, "max_mana"),
    );
    world.get_mut::<Stats>(mage).unwrap().set_base("mana", 50.0);
    EffectRequest::new(mage, potion).apply(&mut world);
    assert_eq!(base(&world, mage), Some(80.0));
}

#[test]
fn a_suppressing_tag_pauses_and_resumes_a_running_effect() {
    let (mut world, mut schedule) = rig();
    let regen = DataRef::inline(
        Effect::new()
            .with_duration(2.0)
            .with_period(0.1)
            .with_restore("mana", 1.0, "max_mana")
            .with_grant(["status.warm"])
            .with_modifier("armor", Modifier::Add(1.0))
            .with_suppressed_by(["status.frozen"]),
    );
    let stats = || {
        Stats::new()
            .with("mana", 0.0)
            .with("max_mana", 100.0)
            .with("armor", 0.0)
    };
    let held = world.spawn_with((stats(),));
    let free = world.spawn_with((stats(),));
    let frozen = world.spawn_with((stats(), Tags::new(["status.frozen"])));
    for entity in [held, free] {
        EffectRequest::new(entity, regen.clone()).apply(&mut world);
    }
    assert_eq!(
        EffectRequest::new(frozen, regen).apply(&mut world),
        Applied::Applied,
        "an application while held still applies"
    );
    let mana = |world: &World, entity: Entity| world.get::<Stats>(entity).unwrap().base("mana");
    let clock = |world: &World, entity: Entity| {
        world
            .get::<Effects>(entity)
            .and_then(|effects| effects.instances().next())
            .map(|instance| (instance.left(), instance.period_left))
    };
    let mut ended = [None, None];
    let mut during = None;
    for n in 0..200 {
        if n == 15 {
            world.get_mut::<Tags>(held).unwrap().insert("status.frozen");
            during = clock(&world, held);
        }
        if n == 45 {
            assert_eq!(clock(&world, held), during, "its time and period held");
            assert_eq!(mana(&world, held), Some(2.0), "no payload while held");
            assert!(has_tag(&world, held, "status.warm"), "its tags stay");
            assert_eq!(stat(&world, held, "armor"), Some(1.0), "its modifiers stay");
            world.get_mut::<Tags>(held).unwrap().remove("status.frozen");
        }
        step(&mut world, &mut schedule, STEP);
        for (k, entity) in [held, free].into_iter().enumerate() {
            if ended[k].is_none() && instances(&world, entity).is_empty() {
                ended[k] = Some(n);
            }
        }
    }
    let (held_end, free_end) = (ended[0].unwrap(), ended[1].unwrap());
    assert_eq!(held_end, free_end + 30, "it ends 30 held steps later");
    assert_eq!(mana(&world, held), mana(&world, free), "the same payloads");
    assert_eq!(mana(&world, frozen), Some(0.0));
    assert_eq!(clock(&world, frozen), Some((Some(2.0), Some(0.1))));
    let held_lines = |entity| {
        skipped(&world, entity)
            .into_iter()
            .filter(|&(action, why)| (action, why) == ("tick", SUPPRESSED))
            .count()
    };
    assert_eq!(held_lines(held), 1, "traced once per suppression");
    assert_eq!(held_lines(frozen), 1);
    assert_eq!(held_lines(free), 0);
    // Each suppressing tag is checked at load.
    let undeclared = Effect::new().with_suppressed_by(["status.nope"]);
    assert!(undeclared.check(&world).is_err());
    assert!(
        Effect::new()
            .with_suppressed_by(["status.frozen"])
            .check(&world)
            .is_ok()
    );
}

#[test]
fn an_instant_effect_lands_its_payload_and_queues_its_on_expire() {
    let (mut world, mut schedule) = rig();
    let mark = insert(
        &mut world,
        "mark",
        Effect::new()
            .with_duration(5.0)
            .with_grant(["status.marked"]),
    );
    let smite = insert(
        &mut world,
        "smite",
        Effect::new()
            .with_duration(0.0)
            .with_damage(2.0)
            .with_heal(0.5)
            .with_grant(["status.other"])
            .with_modifier("armor", Modifier::Add(9.0))
            .with_on_expire(mark),
    );
    let priest = world.spawn();
    let ghoul = world.spawn_with((Health::new(10.0), Stats::new().with("armor", 0.0)));
    assert_eq!(
        EffectRequest::new(ghoul, smite)
            .with_source(priest)
            .apply(&mut world),
        Applied::Applied
    );
    assert_eq!(world.get::<Health>(ghoul).unwrap().current(), 8.5);
    assert!(world.get::<Effects>(ghoul).is_none(), "no instance");
    assert!(!has_tag(&world, ghoul, "status.other"));
    assert_eq!(stat(&world, ghoul, "armor"), Some(0.0));
    assert_eq!(applied(&world), [(ghoul, 1, Some("smite".to_string()))]);
    assert_eq!(expired(&world), [(ghoul, Some("smite".to_string()), false)]);
    let hit = world
        .resource::<EventQueue<Damaged>>()
        .iter()
        .next()
        .unwrap();
    assert_eq!(
        (hit.amount, hit.source, hit.periodic),
        (2.0, Some(priest), true)
    );
    steps(&mut world, &mut schedule, 1);
    assert!(
        has_tag(&world, ghoul, "status.marked"),
        "the next step's resolve"
    );
    let instance = world
        .get::<Effects>(ghoul)
        .unwrap()
        .instances()
        .next()
        .unwrap();
    assert_eq!(instance.source(), Some(priest), "from the same source");
}

#[test]
fn a_period_and_a_duration_ending_inside_one_step_land_inside_the_lifetime() {
    for dt in [1.0 / 60.0, 1.0 / 30.0] {
        let (mut world, mut schedule) = rig();
        let burn = DataRef::inline(
            Effect::new()
                .with_duration(0.01)
                .with_period(0.005)
                .with_damage(1.0),
        );
        let slime = world.spawn_with((Health::new(10.0),));
        EffectRequest::new(slime, burn).apply(&mut world);
        assert_eq!(
            world.get::<Health>(slime).unwrap().current(),
            10.0,
            "none at the application"
        );
        step(&mut world, &mut schedule, dt);
        assert_eq!(
            world.get::<Health>(slime).unwrap().current(),
            8.0,
            "two ticks at {dt}"
        );
        assert!(instances(&world, slime).is_empty());
        step(&mut world, &mut schedule, dt);
        assert_eq!(world.get::<Health>(slime).unwrap().current(), 8.0);
    }
    // A longer period lands once per period, at most 16 a step.
    let (mut world, mut schedule) = rig();
    let regen = DataRef::inline(Effect::new().with_period(0.1).with_heal(1.0));
    let runner = world.spawn_with((Health::new(100.0),));
    crate::damage(&mut world, runner, 50.0);
    EffectRequest::new(runner, regen).apply(&mut world);
    steps(&mut world, &mut schedule, 60);
    assert_eq!(world.get::<Health>(runner).unwrap().current(), 60.0);
    step(&mut world, &mut schedule, 10.0);
    assert_eq!(
        world.get::<Health>(runner).unwrap().current(),
        76.0,
        "capped at 16"
    );
    // The capped instance starts its next cycle whole, and its save reloads.
    let effects = world.get::<Effects>(runner).unwrap().clone();
    let saved = serde_json::to_value(&effects).unwrap();
    assert_eq!(
        saved["instances"][0]["period_left"].as_f64().unwrap() as f32,
        0.1
    );
    assert_eq!(serde_json::from_value::<Effects>(saved).unwrap(), effects);
}

#[test]
fn a_scaled_duration_and_modifier_land_and_a_huge_factor_clamps() {
    let (mut world, _) = rig();
    world
        .resource_mut::<DataRegistry>()
        .insert("ramp", Curve::new([(0.0, 1.0), (1.0, 2.0), (2.0, 1e30)]));
    let scaled = insert(
        &mut world,
        "scaled",
        Effect::new()
            .with_duration(3.0)
            .with_modifier("armor", Modifier::Add(10.0))
            .with_scale(DataRef::by_id("ramp"), Scaled::ALL),
    );
    let knight = world.spawn_with((Stats::new().with("armor", 0.0),));
    EffectRequest::new(knight, scaled.clone())
        .with_scale(1.0)
        .apply(&mut world);
    assert_eq!(instances(&world, knight)[0].2, Some(6.0));
    assert_eq!(stat(&world, knight, "armor"), Some(20.0));
    let instance = world
        .get::<Effects>(knight)
        .unwrap()
        .instances()
        .next()
        .unwrap();
    assert_eq!(instance.factor(), 2.0);
    EffectRequest::new(knight, scaled)
        .with_scale(2.0)
        .apply(&mut world);
    let factor = f64::from(1e30_f32);
    assert_eq!(instances(&world, knight)[0].2, Some((3.0 * factor) as f32));
    assert_eq!(stat(&world, knight, "armor"), Some((10.0 * factor) as f32));
    // Past f32::MAX, the product clamps and the stat stays finite.
    let huge = insert(
        &mut world,
        "huge",
        Effect::new()
            .with_modifier("armor", Modifier::Add(1e10))
            .with_scale(DataRef::by_id("ramp"), Scaled::NONE.modifiers()),
    );
    let giant = world.spawn_with((Stats::new().with("armor", 0.0),));
    EffectRequest::new(giant, huge)
        .with_scale(2.0)
        .apply(&mut world);
    assert_eq!(stat(&world, giant, "armor"), Some(f32::MAX));
    // A scale that reaches the duration only leaves the modifier as written.
    let half = DataRef::inline(
        Effect::new()
            .with_duration(2.0)
            .with_modifier("armor", Modifier::Add(10.0))
            .with_scale(DataRef::by_id("ramp"), Scaled::NONE.duration()),
    );
    let squire = world.spawn_with((Stats::new().with("armor", 0.0),));
    EffectRequest::new(squire, half)
        .with_scale(1.0)
        .apply(&mut world);
    assert_eq!(instances(&world, squire)[0].2, Some(4.0));
    assert_eq!(stat(&world, squire, "armor"), Some(10.0));
    // A duration scaled to 0 is instant: the payload lands, no instance stays.
    world
        .resource_mut::<DataRegistry>()
        .insert("flat", Curve::new([(0.0, 0.0), (1.0, 1.0)]));
    let brief = DataRef::inline(
        Effect::new()
            .with_duration(1.0)
            .with_damage(2.0)
            .with_modifier("armor", Modifier::Add(10.0))
            .with_grant(["status.marked"])
            .with_scale(DataRef::by_id("flat"), Scaled::ALL),
    );
    let page = world.spawn_with((Health::new(10.0), Stats::new().with("armor", 0.0)));
    assert_eq!(
        EffectRequest::new(page, brief)
            .with_scale(0.0)
            .apply(&mut world),
        Applied::Applied
    );
    assert!(world.get::<Effects>(page).is_none(), "no instance");
    assert_eq!(stat(&world, page, "armor"), Some(0.0));
    assert!(!has_tag(&world, page, "status.marked"));
    assert_eq!(
        world.get::<Health>(page).unwrap().current(),
        10.0,
        "the payload scaled to 0 too"
    );
    assert_eq!(expired(&world).last(), Some(&(page, None, false)));
}

#[test]
fn a_lethal_listed_effect_despawns_at_the_same_step_under_both_plugin_orders() {
    let doomed: PrefabData = serde_json::from_value(json!({
        "tag": "doomed",
        "components": {
            "health": { "max": 1, "despawn_on_death": 0 },
            "effects": [{ "damage": 5 }]
        }
    }))
    .unwrap();
    let mut gone_at = Vec::new();
    for effects_first in [true, false] {
        let (mut world, mut schedule) = rig_with(|schedule, world| {
            if effects_first {
                EffectsPlugin.build(schedule, world);
                HealthPlugin.build(schedule, world);
            } else {
                HealthPlugin.build(schedule, world);
                EffectsPlugin.build(schedule, world);
            }
        });
        let mut prefabs = PrefabRegistry::new();
        prefabs.insert("doomed".to_string(), doomed.clone());
        world.insert_resource(prefabs);
        let prepared = world.prepare_prefab("doomed", [0.0, 0.0]).unwrap();
        let entity = prepared.spawn(&mut world);
        assert_eq!(world.get::<Effects>(entity).unwrap().pending().len(), 1);
        let mut at = None;
        for i in 1..=5 {
            steps(&mut world, &mut schedule, 1);
            if !world.is_alive(entity) {
                at = Some(i);
                break;
            }
        }
        gone_at.push(at);
    }
    assert_eq!(
        gone_at,
        [Some(2), Some(2)],
        "effects first, then health first"
    );
}

#[test]
fn a_k_step_move_speed_effect_moves_a_bodiless_mover_for_k_steps_under_both_orders() {
    for effects_first in [true, false] {
        for k in [1_u32, 3] {
            let (mut world, mut schedule) = rig_with(|schedule, world| {
                if effects_first {
                    EffectsPlugin.build(schedule, world);
                    StatsPlugin::new().build(schedule, world);
                } else {
                    StatsPlugin::new().build(schedule, world);
                    EffectsPlugin.build(schedule, world);
                }
                TopDownMoverPlugin.build(schedule, world);
            });
            let mut mover = TopDownMover::new(100.0);
            mover.set_direction(glam::Vec2::X);
            let hero = world.spawn_with((
                Position(glam::Vec2::ZERO),
                Transform::default(),
                mover,
                Stats::new().with(Stats::MOVE_SPEED, 100.0),
            ));
            let haste = DataRef::inline(
                Effect::new()
                    .with_duration(k as f32 * STEP)
                    .with_modifier(Stats::MOVE_SPEED, Modifier::Pct(1.0)),
            );
            assert!(EffectRequest::new(hero, haste).queue(&mut world));
            let mut moved = Vec::new();
            let mut last = 0.0;
            for _ in 0..(k + 3) {
                steps(&mut world, &mut schedule, 1);
                let x = world.get::<Position>(hero).unwrap().0.x;
                moved.push(((x - last) / STEP).round());
                last = x;
            }
            let mut expected = vec![100.0];
            expected.extend(std::iter::repeat_n(200.0, k as usize));
            expected.extend([100.0, 100.0]);
            assert_eq!(moved, expected, "k = {k}, effects first = {effects_first}");
        }
    }
}

#[test]
fn a_thaw_grants_before_a_lower_index_sources_freeze_on_the_same_step_in_both_orders() {
    for target_first in [true, false] {
        let (mut world, mut schedule) = rig();
        let thawed = insert(
            &mut world,
            "thawed",
            Effect::new()
                .with_duration(1.0)
                .with_grant(["status.thawed"]),
        );
        let frozen = insert(
            &mut world,
            "frozen",
            Effect::new()
                .with_duration(2.0 * STEP)
                .with_grant(["status.frozen"])
                .with_blocked_by(["status.thawed"])
                .with_on_expire(thawed),
        );
        let (golem, mage) = if target_first {
            let golem = world.spawn();
            (golem, world.spawn())
        } else {
            let mage = world.spawn();
            (world.spawn(), mage)
        };
        let later = world.spawn();
        EffectRequest::new(golem, frozen.clone())
            .with_source(later)
            .apply(&mut world);
        steps(&mut world, &mut schedule, 1);
        assert!(has_tag(&world, golem, "status.frozen"));
        // The step the freeze expires on, a lower-index source asks again.
        assert!(
            EffectRequest::new(golem, frozen)
                .with_source(mage)
                .queue(&mut world)
        );
        steps(&mut world, &mut schedule, 1);
        assert!(
            has_tag(&world, golem, "status.thawed"),
            "target first: {target_first}"
        );
        assert!(!has_tag(&world, golem, "status.frozen"));
        let effects = world.get::<Effects>(golem).unwrap();
        assert!(effects.has("thawed") && !effects.has("frozen"));
        assert_eq!(skipped(&world, golem), [("apply", BLOCKED)]);
        let thaw = effects.instances().next().unwrap();
        assert_eq!(thaw.source(), Some(later), "the freeze's source");
    }
}

#[test]
fn a_reloaded_definition_releases_the_tag_the_instance_granted_and_tunes_its_payload() {
    let (mut world, mut schedule) = rig();
    let mark = insert(
        &mut world,
        "mark",
        Effect::new()
            .with_duration(3.0 * STEP)
            .with_period(STEP)
            .with_damage(1.0)
            .with_grant(["status.marked"]),
    );
    let golem = world.spawn_with((Health::new(100.0),));
    EffectRequest::new(golem, mark).apply(&mut world);
    steps(&mut world, &mut schedule, 1);
    assert_eq!(world.get::<Health>(golem).unwrap().current(), 99.0);
    // The reload: another tag, a stronger tick.
    insert(
        &mut world,
        "mark",
        Effect::new()
            .with_duration(3.0 * STEP)
            .with_period(STEP)
            .with_damage(5.0)
            .with_grant(["status.other"]),
    );
    steps(&mut world, &mut schedule, 1);
    assert_eq!(
        world.get::<Health>(golem).unwrap().current(),
        94.0,
        "tuned live"
    );
    assert!(has_tag(&world, golem, "status.marked"));
    steps(&mut world, &mut schedule, 1);
    assert!(instances(&world, golem).is_empty());
    assert!(
        !has_tag(&world, golem, "status.marked"),
        "released as placed"
    );
    assert!(!has_tag(&world, golem, "status.other"), "never granted");
}

#[test]
fn apply_returns_its_outcome_at_once_and_queue_waits_for_the_resolve() {
    let (mut world, mut schedule) = rig();
    let slow = insert(&mut world, "slow", Effect::new().with_duration(1.0));
    let slime = world.spawn_with((Health::new(1.0),));
    assert_eq!(
        EffectRequest::new(slime, slow.clone()).apply(&mut world),
        Applied::Applied
    );
    assert_eq!(
        EffectRequest::new(slime, slow.clone()).apply(&mut world),
        Applied::Stacked
    );
    let nobody = world.spawn();
    world.despawn(nobody);
    assert_eq!(
        EffectRequest::new(nobody, slow.clone()).apply(&mut world),
        Applied::Ignored
    );
    assert_eq!(
        EffectRequest::new(slime, DataRef::by_id("nothing")).apply(&mut world),
        Applied::Ignored
    );
    crate::damage(&mut world, slime, 5.0);
    assert_eq!(
        EffectRequest::new(slime, slow.clone()).apply(&mut world),
        Applied::Ignored,
        "dead"
    );
    assert_eq!(
        skipped(&world, slime),
        [("apply", NO_EFFECT), ("apply", GONE)]
    );
    let other = world.spawn();
    assert!(EffectRequest::new(other, slow.clone()).queue(&mut world));
    assert!(
        world.get::<Effects>(other).is_none(),
        "nothing until the resolve"
    );
    steps(&mut world, &mut schedule, 1);
    assert_eq!(instances(&world, other).len(), 1);
    // Without the plugin's queue, nothing queues.
    let (mut bare, _) = rig_with(|_, _| {});
    let lone = bare.spawn();
    assert!(!EffectRequest::new(lone, slow).queue(&mut bare));
    let request = EffectRequest::new(lone, DataRef::by_id("x"))
        .with_source(other)
        .with_scale(2.5);
    assert_eq!(
        (request.target(), request.source(), request.scale()),
        (lone, Some(other), 2.5)
    );
    assert_eq!(request.effect().id(), Some("x"));
}

#[test]
fn the_component_saves_its_instances_and_table_without_the_source() {
    let (mut world, mut schedule) = rig();
    let mark = insert(
        &mut world,
        "mark",
        Effect::new()
            .with_duration(2.0)
            .with_period(0.5)
            .with_grant(["status.marked"]),
    );
    let mage = world.spawn();
    let golem = world.spawn_with((Tags::new(["status.marked"]),));
    EffectRequest::new(golem, mark)
        .with_source(mage)
        .with_scale(1.0)
        .apply(&mut world);
    EffectRequest::new(
        golem,
        DataRef::inline(Effect::new().with_grant(["status.other"])),
    )
    .apply(&mut world);
    steps(&mut world, &mut schedule, 1);
    let effects = world.get::<Effects>(golem).unwrap().clone();
    let saved = serde_json::to_value(&effects).unwrap();
    assert_eq!(saved["next_serial"], 2);
    assert_eq!(saved["instances"][0]["effect"], "mark");
    assert_eq!(saved["instances"][0]["granted"], json!(["status.marked"]));
    assert_eq!(
        saved["instances"][1]["effect"]["grant"],
        json!(["status.other"])
    );
    assert_eq!(
        saved["granted"],
        json!([
            { "tag": "status.marked", "owners": 1, "prior": true },
            { "tag": "status.other", "owners": 1, "prior": false }
        ])
    );
    assert!(saved["instances"][0].get("source").is_none());
    let read: Effects = serde_json::from_value(saved).unwrap();
    let instance = read.instances().next().unwrap();
    assert_eq!(instance.source(), None, "an entity is not data");
    assert_eq!(instance.stacks(), 1);
    assert!(close(instance.left().unwrap(), 2.0 - STEP));
    assert_eq!(
        read.granted().collect::<Vec<_>>(),
        [("status.marked", 1), ("status.other", 1)]
    );
    assert!(
        serde_json::from_value::<Effects>(json!({ "instances": [{ "effect": "x", "stacks": 0 }] }))
            .is_err()
    );
    assert!(
        serde_json::from_value::<Effects>(json!({ "instances": [{ "effect": "x", "left": -1 }] }))
            .is_err()
    );
    assert!(
        serde_json::from_value::<Effects>(
            json!({ "granted": [{ "tag": "Bad", "owners": 1, "prior": false }] })
        )
        .is_err()
    );
    let rows = effects.inspect_rows();
    assert_eq!(rows[0].0, "effect");
    assert!(
        rows[0]
            .1
            .starts_with("mark ×1, 1.98 s, next payload 0.48 s, from "),
        "{}",
        rows[0].1
    );
    assert_eq!(rows[1].1, "inline ×1, infinite");
    assert_eq!(
        rows[2],
        ("granted", "status.marked (1), status.other (1)".to_string())
    );
    let pending = Effects::new().with(DataRef::by_id("regen"));
    assert_eq!(pending.inspect_rows(), [("pending", "regen".to_string())]);
    assert_eq!(pending.pending().len(), 1);
    assert!(!pending.has("regen") && pending.stacks("regen") == 0);
}

#[test]
fn set_source_restores_a_loaded_instances_source_by_serial() {
    let (mut world, mut schedule) = rig();
    let mark = insert(&mut world, "mark", Effect::new().with_duration(2.0));
    let burn = insert(
        &mut world,
        "burn",
        Effect::new()
            .with_duration(1.0)
            .with_period(0.5)
            .with_damage(2.0)
            .with_on_expire(mark),
    );
    let mage = world.spawn();
    let golem = world.spawn_with((Health::new(100.0),));
    EffectRequest::new(golem, burn)
        .with_source(mage)
        .apply(&mut world);
    // A save and a load: the instance comes back with no source.
    let saved = serde_json::to_value(world.get::<Effects>(golem).unwrap()).unwrap();
    let mut loaded: Effects = serde_json::from_value(saved).unwrap();
    let serial = loaded.instances().next().unwrap().serial();
    assert_eq!(loaded.instances().next().unwrap().source(), None);
    let before = loaded.clone();
    assert!(
        !loaded.set_source(serial + 7, Some(mage)),
        "no such instance"
    );
    assert_eq!(loaded, before, "an unknown serial changes nothing");
    assert!(loaded.set_source(serial, Some(mage)));
    let (named, was) = (
        loaded.instances().next().unwrap(),
        before.instances().next().unwrap(),
    );
    assert_eq!(named.source(), Some(mage));
    assert_eq!(
        (named.stacks(), named.left(), named.factor(), named.serial()),
        (was.stacks(), was.left(), was.factor(), was.serial()),
        "only the source changes"
    );
    world.insert(golem, loaded);
    // Its ticks, and the `on_expire` it hands on, come from the mage.
    let mut ticks = Vec::new();
    for _ in 0..62 {
        steps(&mut world, &mut schedule, 1);
        ticks.extend(
            world
                .resource::<EventQueue<Damaged>>()
                .iter()
                .map(|hit| (hit.source, hit.periodic)),
        );
    }
    assert!(!ticks.is_empty());
    assert!(
        ticks.iter().all(|&tick| tick == (Some(mage), true)),
        "{ticks:?}"
    );
    let effects = world.get_mut::<Effects>(golem).unwrap();
    let next = effects.instances().next().unwrap();
    assert_eq!(
        (next.effect().id(), next.source()),
        (Some("mark"), Some(mage))
    );
    let serial = next.serial();
    assert!(effects.set_source(serial, None), "cleared");
    assert_eq!(effects.instances().next().unwrap().source(), None);
}

#[test]
fn the_data_form_round_trips_and_refuses_bad_values() {
    let effect: Effect = serde_json::from_value(json!({
        "duration": 3, "period": 0.5,
        "damage": { "elemental.fire": 1 }, "heal": 0,
        "stack": { "limit": 3, "refresh": "extend", "expire": "remove_one" },
        "modifiers": [{ "stat": "move_speed", "modifier": { "pct": -0.2 } }],
        "resist": [{ "tag": "digital", "modifier": { "add": 0.25 } }],
        "grant": ["status.burning"], "blocked_by": ["status.wet"],
        "restore": { "stat": "mana", "amount": 1.5, "max": "max_mana" },
        "suppressed_by": ["casting", "casting"],
        "scale": { "curve": "burn_scale", "into": ["duration", "periodic", "modifiers"] },
        "on_expire": "thawed"
    }))
    .unwrap();
    assert_eq!(
        effect,
        Effect::new()
            .with_duration(3.0)
            .with_period(0.5)
            .with_typed_damage("elemental.fire", 1.0)
            .with_stack(3, Refresh::Extend, Expire::RemoveOne)
            .with_modifier("move_speed", Modifier::Pct(-0.2))
            .with_resist("digital", Modifier::Add(0.25))
            .with_grant(["status.burning"])
            .with_blocked_by(["status.wet"])
            .with_restore("mana", 1.5, "max_mana")
            .with_suppressed_by(["casting"])
            .with_scale(DataRef::by_id("burn_scale"), Scaled::ALL)
            .with_on_expire(DataRef::by_id("thawed"))
    );
    assert_eq!(effect.restore(), Some(("mana", 1.5, "max_mana")));
    assert_eq!(effect.suppressed_by(), ["casting"]);
    let back = serde_json::to_value(&effect).unwrap();
    assert_eq!(serde_json::from_value::<Effect>(back).unwrap(), effect);
    assert_eq!(
        serde_json::to_value(Effect::new()).unwrap(),
        json!({
            "duration": null, "period": null, "damage": 0.0, "heal": 0.0,
            "stack": { "limit": 1, "refresh": "refresh", "expire": "clear" },
            "modifiers": [], "resist": [], "grant": [], "blocked_by": [],
            "restore": null, "suppressed_by": [],
            "scale": null, "on_expire": null
        })
    );
    for bad in [
        json!({ "duration": -1 }),
        json!({ "period": 0 }),
        json!({ "heal": -1 }),
        json!({ "damage": -1 }),
        json!({ "stack": { "limit": 0 } }),
        json!({ "modifiers": [{ "stat": "Move", "modifier": { "add": 1 } }] }),
        json!({ "modifiers": [{ "stat": "move_speed", "modifier": { "add": 1, "pct": 1 } }] }),
        json!({ "resist": [{ "tag": "Digital", "modifier": { "add": 1 } }] }),
        json!({ "grant": ["Bad Tag"] }),
        json!({ "scale": { "curve": "x", "into": ["heal"] } }),
        json!({ "scale": { "into": [] } }),
        json!({ "extra": 1 }),
        json!({ "restore": { "stat": "mana", "amount": 1 } }),
        json!({ "restore": { "amount": 1, "max": "max_mana" } }),
        json!({ "restore": { "stat": "mana", "amount": 0, "max": "max_mana" } }),
        json!({ "restore": { "stat": "mana", "amount": -1, "max": "max_mana" } }),
        json!({ "restore": { "stat": "Mana", "amount": 1, "max": "max_mana" } }),
        json!({ "restore": { "stat": "mana", "amount": 1, "max": "max mana" } }),
        json!({ "restore": { "stat": "mana", "amount": 1, "max": "max_mana", "per": 1 } }),
        json!({ "suppressed_by": ["Bad Tag"] }),
    ] {
        assert!(
            serde_json::from_value::<Effect>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    let scaled: Effect = serde_json::from_value(json!({ "scale": { "curve": [[0, 1]] } })).unwrap();
    assert_eq!(
        scaled.scale().unwrap().1,
        Scaled::ALL,
        "every target by default"
    );
    let none: Effect =
        serde_json::from_value(json!({ "scale": { "curve": "x", "into": [] } })).unwrap();
    assert_eq!(none.scale().unwrap().1, Scaled::NONE);
    // The builders refuse what the data refuses.
    assert!(std::panic::catch_unwind(|| Effect::new().with_duration(-1.0)).is_err());
    assert!(std::panic::catch_unwind(|| Effect::new().with_period(0.0)).is_err());
    assert!(
        std::panic::catch_unwind(|| Effect::new().with_stack(0, Refresh::Keep, Expire::Clear))
            .is_err()
    );
    assert!(
        std::panic::catch_unwind(|| Effect::new().with_modifier("Move", Modifier::Add(1.0)))
            .is_err()
    );
    assert!(std::panic::catch_unwind(|| Effect::new().with_typed_damage("x", -1.0)).is_err());
    for (stat, amount, max) in [
        ("Mana", 1.0, "max_mana"),
        ("mana", 1.0, "max mana"),
        ("mana", 0.0, "max_mana"),
        ("mana", f32::NAN, "max_mana"),
        ("mana", f32::INFINITY, "max_mana"),
    ] {
        assert!(
            std::panic::catch_unwind(|| Effect::new().with_restore(stat, amount, max)).is_err(),
            "{stat} {amount} {max}"
        );
    }
    assert!(std::panic::catch_unwind(|| Effect::new().with_suppressed_by(["Bad Tag"])).is_err());
    assert_eq!(
        Effect::new()
            .with_suppressed_by(["b", "a"])
            .with_suppressed_by(["b"])
            .suppressed_by(),
        ["a", "b"]
    );
    let typed = Effect::new()
        .with_damage(4.0)
        .with_typed_damage("a", 1.0)
        .with_typed_damage("b", 2.0)
        .with_typed_damage("a", 3.0);
    assert_eq!(typed.damage(), 5.0, "the number gave way; `a` replaced");
    assert_eq!(typed.with_damage(1.0).damage(), 1.0);
    // A typed part of 0 is no part, so every built effect reloads.
    let zeroed = Effect::new()
        .with_typed_damage("a", 0.0)
        .with_typed_damage("b", 1.0)
        .with_typed_damage("b", 0.0);
    assert_eq!(serde_json::to_value(&zeroed).unwrap()["damage"], json!(0.0));
    let saved = serde_json::to_value(&zeroed).unwrap();
    assert_eq!(serde_json::from_value::<Effect>(saved).unwrap(), zeroed);
    let partly = Effect::new()
        .with_typed_damage("a", 0.0)
        .with_typed_damage("b", 1.0);
    assert_eq!(
        serde_json::to_value(&partly).unwrap()["damage"],
        json!({ "b": 1.0 })
    );
    let effect = Effect::new()
        .with_grant(["b", "a", "b"])
        .with_blocked_by(["z"])
        .with_heal(2.0);
    assert_eq!(effect.grant(), ["a", "b"]);
    assert_eq!(
        (effect.blocked_by(), effect.heal()),
        (&["z".to_string()][..], 2.0)
    );
    assert_eq!(
        (effect.refresh(), effect.expire(), effect.stack_limit()),
        (Refresh::Refresh, Expire::Clear, 1)
    );
    assert_eq!(effect.modifiers().count() + effect.resist().count(), 0);
    assert!(effect.on_expire().is_none() && effect.period().is_none());
}

#[test]
fn the_effect_cue_action_queues_on_the_subject_or_the_other() {
    let (mut world, mut schedule) = rig();
    let mark = insert(
        &mut world,
        "mark",
        Effect::new()
            .with_duration(1.0)
            .with_grant(["status.marked"]),
    );
    let burn = insert(
        &mut world,
        "burn",
        Effect::new()
            .with_duration(1.0)
            .with_grant(["status.burning"]),
    );
    // A hit on the golem: its own cue marks it (from the source), and the
    // source's cue burns the golem (the other).
    let golem = world.spawn_with((
        Health::new(10.0),
        Cues::new().on("damaged", [CueAction::effect(mark.clone())]),
    ));
    let mage = world.spawn_with((Cues::new().on(
        "effect_applied",
        [CueAction::counter_add("applied", 1).for_game()],
    ),));
    crate::DamageRequest::new(golem, 1.0)
        .with_source(mage)
        .apply(&mut world);
    steps(&mut world, &mut schedule, 1);
    assert!(
        !has_tag(&world, golem, "status.marked"),
        "queued by the cues, after the resolve"
    );
    steps(&mut world, &mut schedule, 1);
    assert!(has_tag(&world, golem, "status.marked"));
    let instance = world
        .get::<Effects>(golem)
        .unwrap()
        .instances()
        .next()
        .unwrap();
    assert_eq!(
        instance.source(),
        Some(mage),
        "from the event's other entity"
    );
    // `effect_applied` on the golem counts, with the stacks as the amount.
    let counted = world.spawn_with((Cues::new()
        .on("effect_applied", [CueAction::counter_add("applied", 1)])
        .on("effect_expired", [CueAction::counter_add("expired", 1)]),));
    EffectRequest::new(counted, burn.clone()).apply(&mut world);
    EffectRequest::new(counted, burn.clone()).apply(&mut world);
    steps(&mut world, &mut schedule, 1);
    assert_eq!(world.get::<Counters>(counted).unwrap().get("applied"), 2);
    assert!(end_effect(&mut world, counted, &burn));
    steps(&mut world, &mut schedule, 1);
    assert_eq!(world.get::<Counters>(counted).unwrap().get("expired"), 1);
    // `for_other` puts it on the other, from the subject.
    let hitter = world
        .spawn_with((Cues::new().on("effect_applied", [CueAction::effect(burn).for_other()]),));
    let victim = world.spawn();
    EffectRequest::new(hitter, mark)
        .with_source(victim)
        .apply(&mut world);
    steps(&mut world, &mut schedule, 2);
    assert!(has_tag(&world, victim, "status.burning"));
    let instance = world
        .get::<Effects>(victim)
        .unwrap()
        .instances()
        .next()
        .unwrap();
    assert_eq!(instance.source(), Some(hitter));
    // The load checks the effect and the target.
    let components = world.resource::<ComponentRegistry>();
    let check = |value: serde_json::Value| {
        components
            .check_in("cues", &value, &world)
            .map_err(|e| e.to_string())
    };
    assert!(check(json!({ "damaged": [{ "effect": "mark" }] })).is_ok());
    assert!(
        check(json!({ "damaged": [{ "effect": { "id": { "duration": 1 }, "target": "other" } }] }))
            .is_ok()
    );
    assert_eq!(
        check(json!({ "damaged": [{ "effect": "nope" }] })).unwrap_err(),
        "component `cues`, field `damaged.0.effect`: unknown effects `nope`"
    );
    assert_eq!(
        check(json!({ "cooldown_elapsed": [{ "effect": { "id": "mark", "target": "other" } }] }))
            .unwrap_err(),
        "component `cues`, field `cooldown_elapsed.0.effect.target`: unknown cue event with an other entity `cooldown_elapsed`"
    );
    assert!(
        check(json!({ "damaged": [{ "effect": { "id": { "grant": ["status.nowhere"] } } }] }))
            .is_err()
    );
    assert!(
        serde_json::from_value::<CueAction>(json!({ "effect": { "duration": 1 } })).is_err(),
        "the definition sits under `id`"
    );
    assert!(
        serde_json::from_value::<CueAction>(json!({ "effect": { "id": "x", "target": "game" } }))
            .is_err()
    );
}

/// The three frame lengths the status tests run at.
const STATUS_DTS: [f32; 3] = [1.0 / 60.0, 1.0 / 30.0, 1.0 / 144.0];

/// Steps at `dt` until `entity` carries no `id`: the steps taken, and
/// whether an expiry's `EffectExpired` went out for it.
fn steps_until_gone(
    world: &mut World,
    schedule: &mut Schedule,
    dt: f32,
    entity: Entity,
    id: &str,
) -> (usize, bool) {
    let mut sent = false;
    for n in 1..=(20.0 / dt) as usize {
        step(world, schedule, dt);
        sent |= expired(world)
            .iter()
            .any(|(e, which, ended)| *e == entity && which.as_deref() == Some(id) && !*ended);
        if !world
            .get::<Effects>(entity)
            .is_some_and(|effects| effects.has(id))
        {
            return (n, sent);
        }
    }
    panic!("{id} still on {entity:?} after 20 s at dt {dt}");
}

/// Whether `steps` at `dt` end `seconds` in, within a step.
fn within_a_step(steps: usize, dt: f32, seconds: f32) -> bool {
    (steps as f32 * dt - seconds).abs() <= dt + 1e-4
}

fn intensity(world: &World, entity: Entity, id: &str) -> Option<f32> {
    world
        .get::<Effects>(entity)
        .and_then(|effects| effects.intensity(id))
}

#[test]
fn an_intensity_status_builds_to_its_max_and_decays() {
    for dt in STATUS_DTS {
        let (mut world, mut schedule) = rig();
        let burning = insert(
            &mut world,
            "burning",
            Effect::new().with_intensity(4.0, 1.0),
        );
        let crate_ = world.spawn();
        let mut built = Vec::new();
        for _ in 0..3 {
            let outcome = EffectRequest::new(crate_, burning.clone())
                .with_amount(1.5)
                .apply(&mut world);
            assert_ne!(outcome, Applied::Ignored);
            built.push(intensity(&world, crate_, "burning").unwrap());
        }
        assert_eq!(built, [1.5, 3.0, 4.0], "dt {dt}: capped at the max");
        let effects = world.get::<Effects>(crate_).unwrap();
        assert_eq!(effects.stacks("burning"), 1, "one stack");
        assert_eq!(last_applied(&world), Some(1));
        let (steps, sent) = steps_until_gone(&mut world, &mut schedule, dt, crate_, "burning");
        assert!(within_a_step(steps, dt, 4.0), "dt {dt}: {steps} steps");
        assert!(sent, "dt {dt}: run out is an expiry");

        // A shorter duration ends it first.
        let short = insert(
            &mut world,
            "short",
            Effect::new().with_intensity(4.0, 1.0).with_duration(2.0),
        );
        let other = world.spawn();
        EffectRequest::new(other, short)
            .with_amount(4.0)
            .apply(&mut world);
        let (steps, sent) = steps_until_gone(&mut world, &mut schedule, dt, other, "short");
        assert!(within_a_step(steps, dt, 2.0), "dt {dt}: {steps} steps");
        assert!(sent);
    }
    // A first build of 0 makes nothing.
    let (mut world, _) = rig();
    let burning = insert(
        &mut world,
        "burning",
        Effect::new().with_intensity(4.0, 1.0),
    );
    let crate_ = world.spawn();
    let outcome = EffectRequest::new(crate_, burning)
        .with_amount(0.0)
        .apply(&mut world);
    assert_eq!(outcome, Applied::Ignored);
    assert_eq!(skipped(&world, crate_), [("apply", NO_BUILD)]);
}

#[test]
fn bands_grant_their_tags_while_reached() {
    for dt in STATUS_DTS {
        let (mut world, mut schedule) = rig();
        let smoulder = insert(
            &mut world,
            "smoulder",
            Effect::new()
                .with_intensity(4.0, 1.0)
                .with_band(1.0, ["status.marked"])
                .with_band(3.0, ["status.other"]),
        );
        // A crate with no tags, and one that carried `status.marked` before
        // and whose `status.other` a second effect also grants.
        let bare = world.spawn();
        let owned = world.spawn_with((Tags::new(["status.marked"]),));
        let other = insert(
            &mut world,
            "other",
            Effect::new().with_grant(["status.other"]),
        );
        EffectRequest::new(owned, other).apply(&mut world);
        for (entity, kept) in [(bare, false), (owned, true)] {
            let build = |world: &mut World, amount: f32| {
                EffectRequest::new(entity, smoulder.clone())
                    .with_amount(amount)
                    .apply(world);
            };
            build(&mut world, 0.5);
            assert_eq!(has_tag(&world, entity, "status.other"), kept);
            assert_eq!(has_tag(&world, entity, "status.marked"), kept);
            build(&mut world, 1.0);
            assert!(has_tag(&world, entity, "status.marked"), "dt {dt}: 1.5");
            assert_eq!(has_tag(&world, entity, "status.other"), kept);
            build(&mut world, 2.0);
            assert!(has_tag(&world, entity, "status.other"), "dt {dt}: 3.5");
            // Each tag stays from the step it reaches its band to the step
            // the intensity falls below it.
            loop {
                step(&mut world, &mut schedule, dt);
                let Some(now) = intensity(&world, entity, "smoulder") else {
                    break;
                };
                assert_eq!(
                    has_tag(&world, entity, "status.marked"),
                    kept || now >= 1.0,
                    "dt {dt}: at {now}"
                );
                assert_eq!(
                    has_tag(&world, entity, "status.other"),
                    kept || now >= 3.0,
                    "dt {dt}: at {now}"
                );
            }
            assert_eq!(has_tag(&world, entity, "status.marked"), kept, "dt {dt}");
            assert_eq!(has_tag(&world, entity, "status.other"), kept, "dt {dt}");
        }
        let table: Vec<(String, u32)> = world
            .get::<Effects>(owned)
            .unwrap()
            .granted()
            .map(|(tag, owners)| (tag.to_owned(), owners))
            .collect();
        assert_eq!(table, [("status.other".to_string(), 1)], "dt {dt}");
    }
}

#[test]
fn a_status_scales_by_its_intensity() {
    for dt in STATUS_DTS {
        let (mut world, mut schedule) = rig();
        world
            .resource_mut::<DataRegistry>()
            .insert("level", Curve::new([(0.0, 0.0), (10.0, 10.0)]));
        let shaken = insert(
            &mut world,
            "shaken",
            Effect::new()
                .with_intensity(5.0, 1.0)
                .with_modifier("move_speed", Modifier::Pct(-0.1))
                .with_scale(DataRef::by_id("level"), Scaled::NONE.modifiers()),
        );
        let runner = world.spawn_with((Stats::new().with(Stats::MOVE_SPEED, 100.0),));
        EffectRequest::new(runner, shaken)
            .with_amount(3.0)
            .apply(&mut world);
        assert!(
            close(stat(&world, runner, "move_speed").unwrap(), 70.0),
            "dt {dt}"
        );
        let mut followed = 0;
        loop {
            step(&mut world, &mut schedule, dt);
            let speed = stat(&world, runner, "move_speed").unwrap();
            let Some(now) = intensity(&world, runner, "shaken") else {
                assert_eq!(speed, 100.0, "dt {dt}: gone with its instance");
                break;
            };
            let expected = 100.0 * (1.0 - 0.1 * now);
            assert!((speed - expected).abs() < 1e-3, "dt {dt}: {speed} at {now}");
            followed += 1;
        }
        assert!(within_a_step(followed + 1, dt, 3.0), "dt {dt}: {followed}");
    }
}

#[test]
fn fuel_drains_its_stat_and_ends_the_status() {
    for dt in STATUS_DTS {
        let (mut world, mut schedule) = rig();
        let lit = insert(&mut world, "lit", Effect::new().with_fuel("oil", 1.0));
        let lamp = world.spawn_with((Stats::new().with("oil", 2.0),));
        EffectRequest::new(lamp, lit.clone()).apply(&mut world);
        step(&mut world, &mut schedule, dt);
        let oil = world.get::<Stats>(lamp).unwrap().base("oil").unwrap();
        assert!(close(oil, 2.0 - dt), "dt {dt}: {oil}");
        let (steps, sent) = steps_until_gone(&mut world, &mut schedule, dt, lamp, "lit");
        assert!(within_a_step(steps + 1, dt, 2.0), "dt {dt}: {steps} steps");
        assert!(sent, "dt {dt}");
        assert_eq!(world.get::<Stats>(lamp).unwrap().base("oil"), Some(0.0));

        // A holder without the stat runs it out at its first step.
        let dry = world.spawn_with((Stats::new().with("water", 2.0),));
        EffectRequest::new(dry, lit.clone()).apply(&mut world);
        assert_eq!(
            steps_until_gone(&mut world, &mut schedule, dt, dry, "lit"),
            (1, true)
        );
        assert!(skipped(&world, dry).contains(&("fuel", NO_FUEL)));
        let bare = world.spawn();
        EffectRequest::new(bare, lit).apply(&mut world);
        assert_eq!(
            steps_until_gone(&mut world, &mut schedule, dt, bare, "lit"),
            (1, true)
        );
    }
}

#[test]
fn the_status_effect_scales_an_application() {
    let (mut world, _) = rig();
    let burning = insert(
        &mut world,
        "burning",
        Effect::new().with_intensity(10.0, 0.0),
    );
    world
        .resource_mut::<DataRegistry>()
        .insert("double", Curve::new([(0.0, 0.0), (10.0, 20.0)]));
    let mark = insert(
        &mut world,
        "mark",
        Effect::new()
            .with_duration(1.0)
            .with_scale(DataRef::by_id("double"), Scaled::NONE.duration()),
    );
    let strong = world.spawn_with((Stats::new().with(Stats::STATUS_EFFECT, 2.0),));
    let plain = world.spawn_with((Stats::new().with("armor", 1.0),));
    let read = |world: &mut World, source: Entity, named: Option<f32>| {
        let target = world.spawn();
        let mut build = EffectRequest::new(target, burning.clone())
            .with_source(source)
            .with_amount(1.5);
        let mut scaled = EffectRequest::new(target, mark.clone())
            .with_source(source)
            .with_scale(1.5);
        if let Some(named) = named {
            build = build.with_status_effect(named);
            scaled = scaled.with_status_effect(named);
        }
        build.apply(world);
        scaled.apply(world);
        let effects = world.get::<Effects>(target).unwrap();
        let left = effects
            .instances()
            .find(|instance| instance.effect().id() == Some("mark"))
            .and_then(EffectInstance::left)
            .unwrap();
        (effects.intensity("burning").unwrap(), left)
    };
    assert_eq!(read(&mut world, strong, None), (3.0, 6.0), "doubled");
    assert_eq!(read(&mut world, plain, None), (1.5, 3.0), "absent: 1");
    assert_eq!(
        read(&mut world, strong, Some(0.5)),
        (0.75, 1.5),
        "named wins"
    );
    let none = EffectRequest::new(plain, burning.clone());
    assert_eq!((none.amount(), none.status_effect()), (1.0, None));
}

#[test]
fn instance_lines_live_and_save_with_their_instance() {
    let (mut world, mut schedule) = rig();
    let guarded = insert(&mut world, "guarded", Effect::new().with_duration(0.5));
    let knight = world.spawn_with((Stats::new().with("armor", 1.0),));
    let request = EffectRequest::new(knight, guarded.clone())
        .with_lines([("armor", Line::new(Modifier::Add(2.0)))]);
    assert_eq!(request.lines().count(), 1);
    request.apply(&mut world);
    assert_eq!(
        stat(&world, knight, "armor"),
        Some(3.0),
        "on while it lives"
    );
    // Kept through a save: the instance and the stats both hold it.
    let saved = serde_json::to_value(world.get::<Effects>(knight).unwrap()).unwrap();
    assert_eq!(
        saved["instances"][0]["lines"],
        json!([{ "stat": "armor", "modifier": { "add": 2.0 } }])
    );
    let loaded: Effects = serde_json::from_value(saved).unwrap();
    let lines: Vec<(&str, Modifier)> = loaded
        .instances()
        .next()
        .unwrap()
        .lines()
        .map(|(stat, line)| (stat, line.modifier()))
        .collect();
    assert_eq!(lines, [("armor", Modifier::Add(2.0))]);
    let stats = serde_json::to_value(world.get::<Stats>(knight).unwrap()).unwrap();
    let restored: Stats = serde_json::from_value(stats).unwrap();
    world.insert(knight, loaded);
    world.insert(knight, restored);
    assert_eq!(stat(&world, knight, "armor"), Some(3.0), "after the load");
    // A re-application replaces them.
    EffectRequest::new(knight, guarded.clone())
        .with_lines([("armor", Line::new(Modifier::Add(5.0)))])
        .apply(&mut world);
    assert_eq!(stat(&world, knight, "armor"), Some(6.0));
    steps(&mut world, &mut schedule, 31);
    assert!(!world.get::<Effects>(knight).unwrap().has("guarded"));
    assert_eq!(stat(&world, knight, "armor"), Some(1.0), "gone at its end");
}

#[test]
fn statuses_round_trip_their_data_and_save() {
    let data = json!({
        "intensity": { "max": 4.0, "decay": 0.5 },
        "bands": [
            { "at": 1.0, "grant": ["status.marked"] },
            { "at": 4.0, "grant": ["status.other"] }
        ],
        "fuel": { "stat": "oil", "rate": 1.0 }
    });
    let effect: Effect = serde_json::from_value(data.clone()).unwrap();
    assert_eq!(effect.intensity(), Some((4.0, 0.5)));
    let bands: Vec<(f32, Vec<String>)> = effect
        .bands()
        .map(|(at, tags)| (at, tags.to_vec()))
        .collect();
    assert_eq!(
        bands,
        [
            (1.0, vec!["status.marked".to_string()]),
            (4.0, vec!["status.other".to_string()])
        ]
    );
    assert_eq!(effect.fuel(), Some(("oil", 1.0)));
    let out = serde_json::to_value(&effect).unwrap();
    for field in ["intensity", "bands", "fuel"] {
        assert_eq!(out[field], data[field], "{field}");
    }
    let built = Effect::new()
        .with_intensity(4.0, 0.5)
        .with_band(1.0, ["status.marked"])
        .with_band(4.0, ["status.other"])
        .with_fuel("oil", 1.0);
    assert_eq!(built, effect);
    // An effect without them writes none of them.
    let plain = serde_json::to_value(Effect::new()).unwrap();
    for field in ["intensity", "bands", "fuel"] {
        assert!(plain.get(field).is_none(), "{field}");
    }
    for bad in [
        json!({ "bands": [{ "at": 1 }] }),
        json!({ "intensity": { "max": 2 }, "bands": [{ "at": 3 }] }),
        json!({ "intensity": { "max": 4 }, "bands": [{ "at": 2 }, { "at": 2 }] }),
        json!({ "intensity": { "max": 4 }, "bands": [{ "at": 0 }] }),
        json!({ "intensity": { "max": 0 } }),
        json!({ "intensity": { "max": 1, "decay": -1 } }),
        json!({ "intensity": { "max": 1, "rate": 1, "decay": 1 } }),
        json!({ "fuel": { "stat": "oil", "rate": 0 } }),
        json!({ "fuel": { "stat": "Oil", "rate": 1 } }),
        json!({ "fuel": { "stat": "oil" } }),
    ] {
        assert!(
            serde_json::from_value::<Effect>(bad.clone()).is_err(),
            "{bad}"
        );
    }

    // An instance with no status state writes the bytes it wrote before
    // statuses, and a save from then loads with no intensity.
    let (mut world, _) = rig();
    let mark = insert(&mut world, "mark", Effect::new().with_duration(2.0));
    let golem = world.spawn();
    EffectRequest::new(golem, mark).apply(&mut world);
    let instance = world
        .get::<Effects>(golem)
        .unwrap()
        .instances()
        .next()
        .unwrap()
        .clone();
    assert_eq!(
        serde_json::to_string(&instance).unwrap(),
        r#"{"effect":"mark","stacks":1,"left":2.0,"period_left":null,"factor":1.0,"serial":0,"granted":[]}"#
    );
    let old: EffectInstance = serde_json::from_value(json!({
        "effect": "mark", "stacks": 1, "left": 1.5, "period_left": null,
        "factor": 1.0, "serial": 3, "granted": []
    }))
    .unwrap();
    assert_eq!((old.intensity(), old.lines().count()), (None, 0));
    // A status's instance saves its intensity and bands.
    let smoulder = insert(
        &mut world,
        "smoulder",
        Effect::new()
            .with_intensity(4.0, 0.5)
            .with_band(1.0, ["status.marked"]),
    );
    EffectRequest::new(golem, smoulder)
        .with_amount(2.5)
        .apply(&mut world);
    let saved = serde_json::to_value(world.get::<Effects>(golem).unwrap()).unwrap();
    assert_eq!(saved["instances"][1]["intensity"], json!(2.5));
    assert_eq!(saved["instances"][1]["bands"], json!([1]));
    assert_eq!(saved["instances"][1]["granted"], json!(["status.marked"]));
    let loaded: Effects = serde_json::from_value(saved).unwrap();
    assert_eq!(loaded.intensity("smoulder"), Some(2.5));
    for bad in [
        json!({ "instances": [{ "effect": "x", "intensity": 0.0 }] }),
        json!({ "instances": [{ "effect": "x", "bands": [1] }] }),
    ] {
        assert!(
            serde_json::from_value::<Effects>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    // A queued request saves its amount, status effect and lines.
    let request = EffectRequest::new(golem, DataRef::by_id("smoulder"))
        .with_amount(2.0)
        .with_status_effect(1.5)
        .with_lines([("armor", Line::new(Modifier::Add(1.0)))]);
    let form = serde_json::to_value(EffectRequestSave::from(&request)).unwrap();
    assert_eq!(form["amount"], json!(2.0));
    assert_eq!(form["status_effect"], json!(1.5));
    let back = EffectRequest::from(serde_json::from_value::<EffectRequestSave>(form).unwrap());
    assert_eq!(
        (back.amount(), back.status_effect(), back.lines().count()),
        (2.0, Some(1.5), 1)
    );
    let plain = serde_json::to_value(EffectRequestSave::from(&EffectRequest::new(
        golem,
        DataRef::by_id("smoulder"),
    )))
    .unwrap();
    assert_eq!(plain, json!({ "effect": "smoulder", "scale": 1.0 }));
}

#[test]
fn an_apart_request_never_merges_and_ends_by_serial() {
    let (mut world, _) = rig();
    let golem = world.spawn_with((Stats::new().with(Stats::MOVE_SPEED, 80.0),));
    let ring = DataRef::inline(
        Effect::new()
            .with_modifier("move_speed", Modifier::Add(10.0))
            .with_grant(["status.warm"]),
    );
    let (first, one) = EffectRequest::new(golem, ring.clone()).apply_apart(&mut world);
    let (second, two) = EffectRequest::new(golem, ring.clone()).apply_apart(&mut world);
    assert_eq!((first, second), (Applied::Applied, Applied::Applied));
    let (one, two) = (one.unwrap(), two.unwrap());
    assert_ne!(one, two);
    let instances = |world: &World| world.get::<Effects>(golem).unwrap().instances().count();
    assert_eq!(
        instances(&world),
        2,
        "two equal inline effects, two instances"
    );
    assert_eq!(
        world.get::<Stats>(golem).unwrap().get("move_speed"),
        Some(100.0)
    );
    let applied = |world: &World| world.resource::<EventQueue<EffectApplied>>().iter().count();
    let expired = |world: &World| world.resource::<EventQueue<EffectExpired>>().iter().count();
    assert_eq!(applied(&world), 2);
    assert!(end_effect_serial(&mut world, golem, one));
    assert!(!end_effect_serial(&mut world, golem, one), "ended once");
    assert_eq!(instances(&world), 1);
    assert_eq!(
        world.get::<Stats>(golem).unwrap().get("move_speed"),
        Some(90.0)
    );
    assert!(
        world.get::<Tags>(golem).unwrap().has("status.warm"),
        "the other instance still grants it"
    );
    assert_eq!(expired(&world), 1);
    // The quiet forms send nothing and trace nothing.
    let traced = world.resource::<KitTrace>().iter().count();
    let serial = apply_apart_quietly(&mut world, &EffectRequest::new(golem, ring.clone())).unwrap();
    assert_eq!(instances(&world), 2);
    assert!(end_effect_serial_quietly(&mut world, golem, serial));
    assert_eq!((applied(&world), expired(&world)), (2, 1));
    assert_eq!(world.resource::<KitTrace>().iter().count(), traced);
    assert!(end_effect_serial(&mut world, golem, two));
    assert!(!world.get::<Tags>(golem).unwrap().has("status.warm"));
    assert_eq!(
        world.get::<Stats>(golem).unwrap().get("move_speed"),
        Some(80.0)
    );
}

#[test]
fn fuel_on_a_dynamic_stat_is_refused() {
    let (mut world, _) = rig();
    let list: crate::foundation::stats::StatBoundsList = serde_json::from_value(json!({
        "oil": { "min": 0, "max": 10, "rate": "oil_rate" },
        "oil_rate": {},
        "wax": { "min": 0, "max": 10 }
    }))
    .unwrap();
    world
        .resource_mut::<tungsten_core::DataRegistry>()
        .insert("game", list);
    // A dynamic stat's base is its span's, which a fuel's burn would fight.
    let lit = Effect::new().with_fuel("oil", 1.0);
    let error = lit.check(&world).unwrap_err();
    assert_eq!(error.field, "fuel.stat");
    assert_eq!(error.kind, "stat that is not dynamic");
    assert_eq!(error.id, "oil");
    // A static stat burns as it always has.
    assert!(Effect::new().with_fuel("wax", 1.0).check(&world).is_ok());
}

#[test]
fn a_status_with_a_rate_refuses_decay_duration_periods_fuel_emits_and_damage() {
    let sim: Effect = serde_json::from_value(json!({
        "intensity": { "max": 1, "rate": -0.2 },
        "hours": 3,
        "bands": [{ "at": { "min": 0.5, "max": 0.9 }, "grant": ["status.marked"],
                    "exit": [{ "remove": "thawed" }],
                    "lines": [{ "stat": "armor", "modifier": { "add": 1 } }] }]
    }))
    .unwrap();
    assert!(sim.is_sim_status());
    assert_eq!((sim.sim_rate(), sim.hours()), (Some(-0.2), Some(3.0)));
    assert_eq!(sim.band_level(0), (0.5, Some(0.9)));
    let back = serde_json::to_value(&sim).unwrap();
    assert_eq!(back["intensity"]["rate"], json!(-0.2_f32));
    assert_eq!(
        back["bands"][0]["at"],
        json!({ "min": 0.5, "max": 0.9_f32 })
    );
    assert_eq!(serde_json::from_value::<Effect>(back).unwrap(), sim);
    // A combat status writes the bytes it always has.
    let combat = Effect::new().with_intensity(2.0, 0.5);
    assert_eq!(
        serde_json::to_value(&combat).unwrap()["intensity"],
        json!({ "max": 2.0, "decay": 0.5 })
    );
    let rate = json!({ "max": 1, "rate": 0.1 });
    for (bad, why) in [
        (
            json!({ "intensity": { "max": 1, "rate": 0.1, "decay": 0.5 } }),
            "decay",
        ),
        (json!({ "intensity": rate, "duration": 2 }), "duration"),
        (json!({ "intensity": rate, "period": 1 }), "period"),
        (
            json!({ "intensity": rate, "fuel": { "stat": "oil", "rate": 1 } }),
            "fuel",
        ),
        (
            json!({ "intensity": rate, "emit": { "stimulus": "heat", "amount": 1, "radius": 4, "period": 1 } }),
            "emit",
        ),
        (json!({ "intensity": rate, "damage": 3 }), "damage"),
        (json!({ "intensity": rate, "heal": 1 }), "heal"),
        (
            json!({ "intensity": rate, "restore": { "stat": "mana", "amount": 1, "max": "mana_max" } }),
            "restore",
        ),
        (json!({ "hours": 2 }), "hours"),
        (json!({ "intensity": rate, "hours": 0 }), "> 0"),
        (
            json!({ "intensity": { "max": 1, "decay": 0.5 }, "bands": [{ "at": 0.5, "exit": [{ "remove": "thawed" }] }] }),
            "exit",
        ),
        (
            json!({ "intensity": { "max": 1, "decay": 0.5 }, "bands": [{ "at": { "min": 0.5, "max": 0.6 } }] }),
            "drawn",
        ),
        (
            json!({ "intensity": { "max": 1, "decay": 0.5 }, "bands": [{ "at": 0.5, "lines": [{ "stat": "armor", "modifier": { "add": 1 } }] }] }),
            "lines",
        ),
        (
            json!({ "intensity": rate, "bands": [{ "at": { "min": 0.5, "max": 0.4 } }] }),
            "at.max",
        ),
        (
            json!({ "intensity": rate, "bands": [{ "at": { "min": 0.2, "max": 0.6 } }, { "at": 0.5 }] }),
            "bands.1.at",
        ),
    ] {
        let error = serde_json::from_value::<Effect>(bad.clone())
            .err()
            .unwrap_or_else(|| panic!("{bad} loaded"))
            .to_string();
        assert!(error.contains(why), "{bad}: {error}");
    }
}

/// Stats on a holder of a status's effects for the factor tests: `armor`
/// and every line `lines` names.
fn factored(lines: &[(&str, Line)]) -> Stats {
    let mut stats = Stats::new().with("armor", 10.0);
    for (stat, line) in lines {
        stats.add_line(stat, "trait:test", line.clone());
    }
    stats
}

#[test]
fn holder_factors_scale_build_rate_duration_and_strength_in_the_instances_context() {
    let (mut world, mut schedule) = rig();
    {
        let data = world.resource_mut::<DataRegistry>();
        data.insert(
            "bleeding",
            Effect::new().with_modifier("armor", Modifier::Add(-2.0)),
        );
        data.insert(
            "bruised",
            Effect::new().with_modifier("armor", Modifier::Add(-2.0)),
        );
        data.insert("burning", Effect::new().with_duration(2.0));
        data.insert("frost", Effect::new().with_intensity(10.0, 1.0));
    }
    let bleeding = TagFilter::new().all(["status.bleeding"]);
    let coated = TagFilter::new().all(["tar.coated"]);
    let holder = world.spawn_with((
        factored(&[
            // A bandage: a bleeding's lines at a tenth.
            (
                Stats::STATUS_STRENGTH,
                Line::new(Modifier::Mul(0.1)).with(bleeding),
            ),
            // Hardy: every decay a quarter slower.
            (Stats::STATUS_RATE, Line::new(Modifier::Pct(-0.25))),
            // EV-21: tar doubles a burn while it coats.
            (
                Stats::STATUS_DURATION,
                Line::new(Modifier::Mul(2.0)).while_holder(coated),
            ),
            // Builds twice over.
            (Stats::STATUS_BUILD, Line::new(Modifier::Mul(2.0))),
        ]),
        Tags::new(["tar.coated"]),
    ));
    let apply = |world: &mut World, id: &str, amount: f32| {
        EffectRequest::new(holder, DataRef::by_id(id))
            .with_amount(amount)
            .apply(world)
    };
    // Strength in the instance's context: the bleeding's -2 at a tenth, the
    // bruise's whole.
    apply(&mut world, "bleeding", 1.0);
    let armor = world.get::<Stats>(holder).unwrap().get("armor").unwrap();
    assert!((armor - 9.8).abs() < 1e-6, "{armor}");
    apply(&mut world, "bruised", 1.0);
    let armor = world.get::<Stats>(holder).unwrap().get("armor").unwrap();
    assert!((armor - 7.8).abs() < 1e-6, "{armor}");
    // Duration while the holder carries the tag.
    apply(&mut world, "burning", 1.0);
    let left = |world: &World, id: &str| {
        world
            .get::<Effects>(holder)
            .unwrap()
            .instances()
            .find(|instance| instance.effect().id() == Some(id))
            .and_then(EffectInstance::left)
    };
    assert_eq!(left(&world, "burning"), Some(4.0));
    // Build twice over, then a decay of 1 a second at three quarters.
    apply(&mut world, "frost", 1.0);
    assert_eq!(
        world.get::<Effects>(holder).unwrap().intensity("frost"),
        Some(2.0)
    );
    for _ in 0..60 {
        step(&mut world, &mut schedule, STEP);
    }
    let frost = world
        .get::<Effects>(holder)
        .unwrap()
        .intensity("frost")
        .unwrap();
    assert!((frost - 1.25).abs() < 1e-4, "{frost}");
    // Without the tag, the burn's own two seconds.
    let bare = world.spawn_with((factored(&[(
        Stats::STATUS_DURATION,
        Line::new(Modifier::Mul(2.0)).while_holder(TagFilter::new().all(["tar.coated"])),
    )]),));
    EffectRequest::new(bare, DataRef::by_id("burning")).apply(&mut world);
    let left = world
        .get::<Effects>(bare)
        .unwrap()
        .instances()
        .next()
        .unwrap()
        .left();
    assert_eq!(left, Some(2.0));
}

#[test]
fn a_factor_reads_a_base_alone_and_lines_over_one_without_the_stat() {
    let (mut world, _) = rig();
    world.resource_mut::<DataRegistry>().insert(
        "weak",
        Effect::new().with_modifier("armor", Modifier::Add(-4.0)),
    );
    let strength = StatId::STATUS_STRENGTH;
    // A base alone: the stat with no line.
    let based = world.spawn_with((Stats::new()
        .with("armor", 10.0)
        .with(Stats::STATUS_STRENGTH, 0.5),));
    // A line over 1: no stat, an unscoped line kept for the context reads.
    let lined = world.spawn_with((factored(&[(
        Stats::STATUS_STRENGTH,
        Line::new(Modifier::Add(0.5)),
    )]),));
    // Neither: no factor, the effect as it always was.
    let plain = world.spawn_with((Stats::new().with("armor", 10.0),));
    assert_eq!(
        holder_factor(&world, based, strength, Some("weak"), &[]),
        Some(0.5)
    );
    assert_eq!(
        holder_factor(&world, lined, strength, Some("weak"), &[]),
        Some(1.5)
    );
    assert_eq!(
        holder_factor(&world, plain, strength, Some("weak"), &[]),
        None
    );
    for (entity, expected) in [(based, 8.0), (lined, 4.0), (plain, 6.0)] {
        EffectRequest::new(entity, DataRef::by_id("weak")).apply(&mut world);
        assert_eq!(
            world.get::<Stats>(entity).unwrap().get("armor"),
            Some(expected),
            "{entity:?}"
        );
    }
    // A scoped line names the instance's `status.<id>`, built on the stack.
    let scoped = world.spawn_with((factored(&[(
        Stats::STATUS_STRENGTH,
        Line::new(Modifier::Mul(0.25)).with(TagFilter::new().all(["status.weak"])),
    )]),));
    assert_eq!(
        holder_factor(&world, scoped, strength, Some("weak"), &[]),
        Some(0.25)
    );
    assert_eq!(
        holder_factor(&world, scoped, strength, Some("other"), &[]),
        Some(1.0)
    );
    assert_eq!(
        holder_factor(&world, scoped, strength, None, &[]),
        Some(1.0)
    );
    let long = "x".repeat(200);
    assert_eq!(
        holder_factor(&world, scoped, strength, Some(&long), &[]),
        Some(1.0)
    );
}

#[test]
fn a_sim_status_on_an_entity_with_no_sim_component_ends_at_its_hours_or_is_refused() {
    use crate::sim::{SimClock, SimPlugin};
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        TagsPlugin::new().with_tags(STATUS).build(schedule, world);
        StatsPlugin::new()
            .with_stat("armor", f32::NEG_INFINITY, f32::INFINITY)
            .build(schedule, world);
        HealthPlugin.build(schedule, world);
        CountersPlugin.build(schedule, world);
        CuesPlugin.build(schedule, world);
        EffectsPlugin.build(schedule, world);
        SimPlugin::new().build(schedule, world);
    });
    // Falling 0.25 a world hour from 0.5, an hour long: gone at 1 h by its
    // hours, and run out at 2 h without them.
    let nap = insert(
        &mut world,
        "nap",
        Effect::new()
            .with_sim_intensity(1.0, -0.25)
            .with_hours(1.0)
            .with_grant(["status.marked"]),
    );
    // Stats and effects, no `sim`.
    let entity = world.spawn_with((Stats::new().with("armor", 10.0), Effects::new()));
    step(&mut world, &mut schedule, STEP);
    let outcome = EffectRequest::new(entity, nap)
        .with_amount(0.5)
        .apply(&mut world);
    steps(&mut world, &mut schedule, 2 * 3600 + 1);
    assert!(world.resource::<SimClock>().now() > 2 * 3_600_000);
    let held = world.get::<Effects>(entity).unwrap();
    assert!(
        outcome != Applied::Applied || !held.has("nap"),
        "past two world hours the status has ended, or was refused: {outcome:?}, intensity {:?}, \
         tagged {}",
        held.intensity("nap"),
        has_tag(&world, entity, "status.marked")
    );
}

/// Redo 8.11's KP10 (`quiet_holders`): the holders a quiet World's system
/// marks, one each fifth step between the sim's pass and the tick, the
/// one it gives a fresh sim state at step 200, and the steps it has run.
struct QuietMarks {
    holders: Vec<Entity>,
    fresh: Entity,
    step: usize,
}

/// A sim World of quiet, due, pending, suppressed and looked-at holders, a
/// world minute a step, and its 95 holders: ten for a decaying `ache` or
/// a rising, banded `fever`, sim statuses alone; one for `dulled`, held
/// while it carries `status.calm`; one for `glow`, which shows a look; one
/// for `ache` beside a counted `burn`; one holding only what its pending
/// list queues; one with no sim state, for `burn`; and 80 for a steady
/// `fever`, so the counting pass mostly rests between its own reads. Each
/// fifth step a system between the sim's pass and the tick marks one of
/// the ten ([`crate::sim::changed`]), due at the tick, and at step 200 it
/// gives the first steady holder a fresh sim state, not yet started.
/// `reference` takes every holder's full step ([`NoQuiet`]); `control`
/// passes over a due one ([`QuietWhenDue`]).
fn quiet_world(reference: bool, control: bool) -> (World, Schedule, Vec<Entity>) {
    quiet_world_with(reference, control, None)
}

/// [`quiet_world`] with `workers` in its World, so its walk's verdicts fork.
fn quiet_world_with(
    reference: bool,
    control: bool,
    workers: Option<tungsten_core::SystemWorkers>,
) -> (World, Schedule, Vec<Entity>) {
    use crate::sim::{Calendar, SIM_PASS, SimPlugin};

    let (mut world, schedule) = rig_with(|schedule, world| {
        TagsPlugin::new()
            .with_tags(["status.calm", "status.feverish"])
            .build(schedule, world);
        StatsPlugin::new().build(schedule, world);
        EffectsPlugin.build(schedule, world);
        SimPlugin::new()
            .with_calendar("days")
            .build(schedule, world);
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system("quiet_marks", |world: &mut World| {
                    let (holder, fresh) = {
                        let marks = world.resource_mut::<QuietMarks>();
                        marks.step += 1;
                        let holder = marks
                            .step
                            .is_multiple_of(5)
                            .then(|| marks.holders[marks.step / 5 % marks.holders.len()]);
                        (holder, (marks.step == 200).then_some(marks.fresh))
                    };
                    if let Some(holder) = holder {
                        crate::sim::changed(world, holder);
                    }
                    if let Some(fresh) = fresh {
                        world.insert(fresh, SimState::new().with_phase(0.0));
                    }
                }))
                .after(SIM_PASS)
                .before(EFFECT_TICK),
        );
    });
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 3600, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("days", calendar);
    for (id, effect) in [
        ("ache", json!({ "intensity": { "max": 1, "rate": -0.5 } })),
        (
            "fever",
            json!({
                "intensity": { "max": 1, "rate": 0.25 },
                "bands": [{ "at": 0.5, "grant": ["status.feverish"] }]
            }),
        ),
        (
            "dulled",
            json!({ "intensity": { "max": 1, "rate": -0.1 }, "suppressed_by": ["status.calm"] }),
        ),
        (
            "glow",
            json!({ "intensity": { "max": 1, "rate": -0.2 }, "look": { "tint": [1, 0.6, 0.6, 1] } }),
        ),
        ("burn", json!({ "duration": 3 })),
    ] {
        let effect: Effect =
            serde_json::from_value(effect).unwrap_or_else(|error| panic!("{id}: {error}"));
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    let holders: Vec<Entity> = (0..95)
        .map(|i| {
            let holder =
                world.spawn_with((Stats::new(), Tags::new([] as [&str; 0]), Effects::new()));
            if i != 14 {
                world.insert(holder, SimState::new().with_phase(0.0));
            }
            holder
        })
        .collect();
    world.insert_resource(QuietMarks {
        holders: holders[..10].to_vec(),
        fresh: holders[15],
        step: 0,
    });
    if reference {
        world.insert_resource(NoQuiet);
    } else {
        world.insert_resource(QuietSeen::default());
        world.insert_resource(VerdictsTrusted::default());
    }
    if control {
        world.insert_resource(QuietWhenDue);
    }
    if let Some(workers) = workers {
        world.insert_resource(workers);
    }
    (world, schedule, holders)
}

/// Step `at` of a [`quiet_world`]: its statuses applied at its second step
/// and each 150th after, as they run out; `status.calm` put on and taken
/// off `dulled`'s holder each 40th; `ache` left on the pending list each
/// 50th; `ache` reloaded with a look at step 333 and without one at 433,
/// mostly between the counting pass's own reads; then one fixed step and
/// the frame's flushes. What it sent, as lines: the applies' outcomes, the
/// applied and expired events.
fn quiet_step(
    world: &mut World,
    schedule: &mut Schedule,
    holders: &[Entity],
    at: usize,
) -> Vec<String> {
    let apply = |world: &mut World, holder: Entity, id: &str, amount: f32| {
        let outcome = EffectRequest::new(holder, DataRef::by_id(id))
            .with_amount(amount)
            .apply(world);
        format!("{outcome:?}")
    };
    let mut lines = Vec::new();
    if at % 150 == 1 {
        for (i, &holder) in holders[..10].iter().enumerate() {
            let id = if i % 2 == 0 { "ache" } else { "fever" };
            lines.push(apply(world, holder, id, 0.2 + 0.07 * i as f32));
        }
        lines.push(apply(world, holders[10], "dulled", 0.9));
        lines.push(apply(world, holders[11], "glow", 0.9));
        lines.push(apply(world, holders[12], "ache", 0.6));
        lines.push(apply(world, holders[12], "burn", 1.0));
        lines.push(apply(world, holders[14], "burn", 1.0));
        for &holder in &holders[15..] {
            lines.push(apply(world, holder, "fever", 0.9));
        }
    }
    if at % 40 == 20 {
        let tags = world.get_mut::<Tags>(holders[10]).unwrap();
        if !tags.remove("status.calm") {
            tags.insert("status.calm");
        }
    }
    if at % 50 == 25 {
        world
            .get_mut::<Effects>(holders[13])
            .unwrap()
            .pending
            .push(DataRef::by_id("ache"));
    }
    if at == 333 || at == 433 {
        let mut ache = json!({ "intensity": { "max": 1, "rate": -0.5 } });
        if at == 333 {
            ache["look"] = json!({ "tint": [0.6, 0.6, 1, 1] });
        }
        let ache: Effect = serde_json::from_value(ache).unwrap();
        world.resource_mut::<DataRegistry>().insert("ache", ache);
    }
    world.resource_mut::<Time>().advance_frame(STEP);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    lines.extend(
        world
            .resource::<EventQueue<EffectApplied>>()
            .iter_current()
            .map(|event| format!("{event:?}")),
    );
    lines.extend(
        world
            .resource::<EventQueue<EffectExpired>>()
            .iter_current()
            .map(|event| format!("{event:?}")),
    );
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
    lines
}

/// What a [`quiet_world`] holds, as lines: its state lines, its trace and
/// the step's running looks.
fn quiet_state(world: &World) -> Vec<String> {
    let mut lines: Vec<String> = tungsten_core::save::state_lines(world)
        .unwrap()
        .into_iter()
        .map(|line| format!("{:?} {} {}", line.entity, line.name, line.text))
        .collect();
    lines.push(format!("{:?}", world.resource::<KitTrace>()));
    lines.push(format!("{:?}", world.resource::<LookHolders>().0));
    lines
}

/// Runs a [`quiet_world`] beside its reference for 600 steps, `control`
/// passing over its due holders, each step checked to send the same lines
/// and hold the same state in both; the holders' steps the quiet World
/// passed over, and whether it ran a look and traced a held status.
fn quiet_pair(control: bool) -> (usize, bool, bool) {
    let (seen, looked, held, _) = quiet_pair_with(control, None);
    (seen, looked, held)
}

/// [`quiet_pair`] with `workers` in the quiet World; also the verdicts its
/// walk trusted and the walks whose verdicts forked.
fn quiet_pair_with(
    control: bool,
    workers: Option<tungsten_core::SystemWorkers>,
) -> (usize, bool, bool, (usize, usize)) {
    let (mut old, mut old_schedule, old_holders) = quiet_world(true, false);
    let (mut new, mut new_schedule, new_holders) = quiet_world_with(false, control, workers);
    let (mut looked, mut held) = (false, false);
    for at in 0..600 {
        let was = quiet_step(&mut old, &mut old_schedule, &old_holders, at);
        let is = quiet_step(&mut new, &mut new_schedule, &new_holders, at);
        assert!(
            was == is && quiet_state(&old) == quiet_state(&new),
            "the quiet ticker's World differs from the full steps' at step {at}"
        );
        looked |= !new.resource::<LookHolders>().0.is_empty();
        held |= new
            .resource::<KitTrace>()
            .iter()
            .any(|entry| matches!(entry.kind, TraceKind::Skipped { action: "tick", .. }));
    }
    let counts = new.resource::<VerdictsTrusted>();
    (
        new.resource::<QuietSeen>().0,
        looked,
        held,
        (counts.trusted, counts.forked),
    )
}

/// Redo 8.11's KP10 (`quiet_holders`): over 600 steps, a World whose tick
/// passes over its quiet holders sends the same events, traces the same
/// and holds the same state as one that takes every holder's full step,
/// its due, pending, suppressed and looked-at holders among them; the
/// quiet check's reads are checked against the definitions and the sim's
/// time on every holder it passes over.
#[test]
fn quiet_holders_tick_to_the_full_steps_state_and_events_over_600_steps() {
    let (seen, looked, held) = quiet_pair(false);
    assert!(seen > 2000, "{seen} holders' steps passed over");
    assert!(
        looked && held,
        "a look ran {looked}, a held status traced {held}"
    );
}

/// The control: a holder made due between the sim's pass and the tick,
/// passed over as quiet, keeps its mark past the tick.
#[test]
#[should_panic(expected = "the quiet ticker's World differs from the full steps'")]
fn quiet_holders_a_due_holder_passed_over_drifts_from_the_full_steps() {
    quiet_pair(true);
}

/// The quiet holders' 600 steps with the walk's verdicts forked over the
/// holders' rows on a forced pool, at 1, 2, 3, 4, 6 and 12 participants
/// (chunks of 1, and of 7 at 3): the same events, trace and state as the
/// World of full steps, each trusted verdict checked against the holder's
/// live check as the walk reaches it, the verdicts taken in place at one
/// participant and forked at two or more.
#[test]
fn quiet_holders_tick_alike_with_their_verdicts_forked_at_every_count() {
    use tungsten_core::SystemWorkers;
    for (participants, chunk) in [(1, 1), (2, 1), (3, 1), (3, 7), (4, 1), (6, 1), (12, 1)] {
        let (seen, looked, held, (trusted, forked)) =
            quiet_pair_with(false, Some(SystemWorkers::forced(participants, chunk)));
        eprintln!(
            "{participants} participants, chunks of {chunk}: {seen} passed over, \
             {trusted} by verdicts, {forked} walks forked"
        );
        assert!(seen > 2000, "{seen} holders' steps passed over");
        assert!(
            looked && held,
            "a look ran {looked}, a held status traced {held}"
        );
        assert!(
            trusted > 0,
            "{participants} participants: no verdict trusted"
        );
        assert_eq!(
            forked > 0,
            participants > 1,
            "{participants} participants: {forked} walks forked their verdicts"
        );
    }
}

/// An entry ID past `COUNTING_ID`'s 48 bytes, which the counting pass never
/// keeps.
const LONG_ID: &str = "plain.a_name_long_enough_to_pass_the_counting_pass_limit";

/// A World for the count-down's fork: 70 timed entries that only count, one
/// with an ID too long to keep, one with a period and damage; holders and
/// `workers` come later ([`count_step`]).
fn count_world(workers: Option<tungsten_core::SystemWorkers>) -> (World, Schedule) {
    let (mut world, schedule) = rig_with(|schedule, world| {
        TagsPlugin::new().with_tags(STATUS).build(schedule, world);
        StatsPlugin::new().build(schedule, world);
        HealthPlugin.build(schedule, world);
        crate::HitStopPlugin.build(schedule, world);
        EffectsPlugin.build(schedule, world);
    });
    for i in 0..70_u16 {
        insert(
            &mut world,
            &format!("plain.{i:02}"),
            Effect::new().with_duration(0.4 + 0.03 * f32::from(i)),
        );
    }
    insert(&mut world, LONG_ID, Effect::new().with_duration(1.2));
    insert(
        &mut world,
        "ticking",
        Effect::new()
            .with_duration(1.5)
            .with_period(0.1)
            .with_damage(0.5),
    );
    if let Some(workers) = workers {
        world.insert_resource(workers);
    }
    (world, schedule)
}

/// Step `at` of a [`count_world`], its holders in `holders`: each tenth step
/// to 100, 24 new holders of entries the pass has not met (the 65th on past
/// its 64 places), and a second entry on a third of the older ones; at 5
/// holders of the long ID, at 7 of an inline entry, at 12 of `ticking`; at
/// 15 a holder whose effects another World's pass read (`away`); each 25th
/// step a hit stop on three holders; each 40th an entry left pending; two
/// steps of no time; then the step. The applied and expired events, as
/// lines.
fn count_step(
    world: &mut World,
    schedule: &mut Schedule,
    holders: &mut Vec<Entity>,
    away: &Effects,
    at: usize,
) -> Vec<String> {
    let apply = |world: &mut World, holder: Entity, effect: DataRef<Effect>| {
        format!("{:?}", EffectRequest::new(holder, effect).apply(world))
    };
    let mut lines = Vec::new();
    if at.is_multiple_of(10) && at < 100 {
        for (k, &holder) in holders.iter().enumerate().step_by(3) {
            let id = format!("plain.{:02}", (at / 10 * 11 + k) % 70);
            lines.push(apply(world, holder, DataRef::by_id(&id)));
        }
        for k in 0..24 {
            let holder = world.spawn_with((Health::new(50.0),));
            let id = format!("plain.{:02}", (at / 10 * 7 + k) % 70);
            lines.push(apply(world, holder, DataRef::by_id(&id)));
            holders.push(holder);
        }
    }
    let some = |holders: &[Entity], from: usize| -> Vec<Entity> {
        holders
            .iter()
            .copied()
            .skip(from)
            .step_by(7)
            .take(6)
            .collect()
    };
    match at {
        5 => {
            for holder in some(holders, 1) {
                lines.push(apply(world, holder, DataRef::by_id(LONG_ID)));
            }
        }
        7 => {
            for holder in some(holders, 2) {
                let inline = DataRef::inline(Effect::new().with_duration(0.9));
                lines.push(apply(world, holder, inline));
            }
        }
        12 => {
            for holder in some(holders, 3) {
                lines.push(apply(world, holder, DataRef::by_id("ticking")));
            }
        }
        15 => {
            let guest = world.spawn_with((Health::new(50.0),));
            world.insert(guest, away.clone());
            holders.push(guest);
        }
        _ => {}
    }
    if at % 25 == 3 {
        for holder in some(holders, 4).into_iter().take(3) {
            crate::hit_stop(world, holder, 0.05);
        }
    }
    if at % 40 == 20
        && let Some(effects) = world.get_mut::<Effects>(holders[5])
    {
        effects.pending.push(DataRef::by_id("plain.03"));
    }
    let dt = if (30..32).contains(&at) { 0.0 } else { STEP };
    step(world, schedule, dt);
    lines.extend(
        expired(world)
            .into_iter()
            .map(|event| format!("expired {event:?}")),
    );
    lines.extend(
        applied(world)
            .into_iter()
            .map(|event| format!("applied {event:?}")),
    );
    lines
}

/// Each holder's instances: ID, stacks, time left's bits and counting place,
/// with its health's bits, in entity order.
fn count_state(world: &World) -> Vec<String> {
    let mut rows: Vec<(u32, String)> = world
        .query::<(Entity, &Effects, Option<&Health>)>()
        .map(|(entity, effects, health)| {
            let instances: Vec<(Option<&str>, u32, Option<u32>, u8)> = effects
                .instances
                .iter()
                .map(|i| {
                    (
                        i.effect().id(),
                        i.stacks(),
                        i.left().map(f32::to_bits),
                        i.slot.0,
                    )
                })
                .collect();
            let counted = effects.counted.0.is_some();
            let health = health.map(|health| health.current().to_bits());
            (
                entity.id(),
                format!(
                    "{entity:?} {instances:?} pending {} counted {counted} health {health:?}",
                    effects.pending.len()
                ),
            )
        })
        .collect();
    rows.sort_unstable_by_key(|row| row.0);
    rows.into_iter().map(|(_, row)| row).collect()
}

/// A holder's effects as another World's counting pass left them: its
/// token and places that World's.
fn away_effects() -> Effects {
    let (mut away, mut schedule) = count_world(None);
    let holder = away.spawn_with((Health::new(50.0),));
    for id in ["plain.69", "plain.01"] {
        EffectRequest::new(holder, DataRef::by_id(id)).apply(&mut away);
    }
    steps(&mut away, &mut schedule, 3);
    let effects = away.get::<Effects>(holder).unwrap().clone();
    assert!(effects.counted.0.is_some(), "the away pass read the holder");
    effects
}

/// The count-down forked over its holders' rows on a forced pool, at 1, 2,
/// 3, 4, 6 and 12 participants over chunks of 1, 2, 3, 7 and 64, steps as
/// the pass in place: holders it claims, IDs it adds past its 64 places and
/// one too long to keep, inline entries, a holder from another World's
/// pass, stopped holders, a pending entry, steps of no time and holders
/// whose time runs out. Each step's events, every instance's time left and
/// counting place, and the holders' health match.
#[test]
fn a_forked_count_down_counts_as_the_pass_in_place_at_every_count_and_chunk() {
    use tungsten_core::SystemWorkers;
    const STEPS: usize = 120;
    let away = away_effects();
    let run = |workers: Option<SystemWorkers>| {
        let (mut world, mut schedule) = count_world(workers);
        let mut holders = Vec::new();
        let mut steps = Vec::with_capacity(STEPS);
        for at in 0..STEPS {
            let lines = count_step(&mut world, &mut schedule, &mut holders, &away, at);
            steps.push((lines, count_state(&world)));
        }
        let started = world
            .get_resource::<SystemWorkers>()
            .is_some_and(SystemWorkers::started);
        (steps, started)
    };
    let (want, _) = run(None);
    let full_steps = want.iter().flat_map(|(lines, _)| lines).count();
    assert!(full_steps > 300, "{full_steps} events");
    for participants in [1, 2, 3, 4, 6, 12] {
        for chunk in [1, 2, 3, 7, 64] {
            let (got, started) = run(Some(SystemWorkers::forced(participants, chunk)));
            assert_eq!(
                started,
                participants > 1,
                "{participants} participants, chunks of {chunk}: forked"
            );
            for (at, (got, want)) in got.iter().zip(&want).enumerate() {
                assert!(
                    got == want,
                    "{participants} participants, chunks of {chunk}: step {at} differs"
                );
            }
        }
    }
}
