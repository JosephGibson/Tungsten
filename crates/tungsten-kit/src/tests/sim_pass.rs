use super::*;
use serde_json::{Value, json};
use tungsten_core::physics::{
    PhysicsConfig, PhysicsPlugin, Position, PrevPosition, RigidBodyBundle,
};
use tungsten_core::{
    Bundle, Collider, CommandBuffer, DataRef, DataRegistry, Plugin, PrefabData, PrefabRegistry,
    Schedule, Stage, TilemapRegistry, Time, Transform, Vec2,
};

use crate::damage::effects::{Effect, EffectRequest, EffectsPlugin, Scaled};
use crate::damage::health::HealthPlugin;
use crate::foundation::curve::Curve;
use crate::foundation::lines::Line;
use crate::foundation::stats::{Modifier, StatBoundsList, StatsPlugin};
use crate::foundation::tags::{TagFilter, TagsPlugin};
use crate::intent::ability::{Abilities, AbilitiesPlugin, Ability, Payload, Used, use_ability};
use crate::motion::platformer::{PlatformerController, PlatformerControllerPlugin};
use crate::react::counters::CountersPlugin;
use crate::react::cues::CuesPlugin;
use crate::sim::SimPlugin;

const STEP: f32 = 1.0 / 60.0;
/// World milliseconds in a world hour.
const HOUR: u64 = 3_600_000;

/// The declarations the tests read: needs falling by a rate stat, a pool
/// regenerating by one, a stat with a floor of 10, a warmth moving toward a
/// target and a temperature approaching one.
fn declarations() -> Value {
    json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate" },
        "food_rate": { "min": -10, "max": 10 },
        "mana": { "min": 0, "max": 1, "rate": "mana_rate" },
        "mana_rate": {},
        "mana_max": {},
        "grit": { "min": 10, "max": 100, "rate": "grit_rate" },
        "grit_rate": {},
        "warmth": { "min": 0, "max": 1, "toward": { "target": "warmth_target", "up": 0.5, "down": "warmth_fall" } },
        "warmth_target": {},
        "warmth_fall": {},
        "body": { "min": 25, "max": 45, "approach": { "target": "body_target", "rate": 0.8 } },
        "body_target": {}
    })
}

/// Inserts the tests' declarations as the `stats` entry `sim`.
fn declare(world: &mut World) {
    let list: StatBoundsList = serde_json::from_value(declarations()).unwrap();
    world.resource_mut::<DataRegistry>().insert("sim", list);
}

/// A World with tags, stats, health, effects, counters, cues, abilities and
/// `sim`, and the tests' declarations.
fn rig_with(sim: &SimPlugin) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["status.asleep", "status.cold"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    HealthPlugin.build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    CountersPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    sim.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    declare(&mut world);
    let mut prefabs = PrefabRegistry::new();
    let puff: PrefabData = serde_json::from_value(json!({ "tag": "puff" })).unwrap();
    prefabs.insert("puff".to_string(), puff);
    world.insert_resource(prefabs);
    (world, schedule)
}

fn rig() -> (World, Schedule) {
    rig_with(&SimPlugin::new())
}

/// One fixed step, then the frame's command flush.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(STEP);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule);
    }
}

fn now(world: &World) -> u64 {
    world.resource::<SimClock>().now()
}

fn state(world: &World, entity: Entity) -> &SimState {
    world.get::<SimState>(entity).unwrap()
}

/// `stat`'s value at world time now, by its span.
fn value(world: &World, entity: Entity, stat: &str) -> f64 {
    state(world, entity).value(stat, now(world)).unwrap()
}

/// `stat`'s base in [`Stats`]: the sim's mirror.
fn mirror(world: &World, entity: Entity, stat: &str) -> f32 {
    world.get::<Stats>(entity).unwrap().base(stat).unwrap()
}

/// Stats of `pairs`, each a stat and its base, bounded as the tests'
/// declarations bound them.
fn stats(pairs: &[(&str, f32)]) -> Stats {
    let mut stats = Stats::new();
    for &(name, base) in pairs {
        stats.set_base(name, base);
        let bounds = match name {
            "food" | "mana" | "warmth" => Some((0.0, 1.0)),
            "food_rate" => Some((-10.0, 10.0)),
            "grit" => Some((10.0, 100.0)),
            "body" => Some((25.0, 45.0)),
            _ => None,
        };
        if let Some((min, max)) = bounds {
            stats = stats.with_bounds(name, min, max);
        }
    }
    stats
}

fn holder(world: &mut World, pairs: &[(&str, f32)]) -> Entity {
    world.spawn_with((stats(pairs), SimState::new()))
}

fn holder_with(world: &mut World, pairs: &[(&str, f32)], rest: impl Bundle) -> Entity {
    world.spawn_with((stats(pairs), SimState::new()).with(rest))
}

#[test]
fn a_need_falls_at_its_rate_read_in_the_holders_context() {
    let (mut world, mut schedule) = rig();
    let asleep = TagFilter::new().all(["status.asleep"]);
    let mut needs = stats(&[("food", 1.0), ("food_rate", -0.5)]);
    needs.add_line(
        "food_rate",
        "trait:sleeper",
        Line::new(Modifier::Pct(-0.5)).while_holder(asleep),
    );
    let awake = world.spawn_with((needs.clone(), SimState::new()));
    let sleeper = world.spawn_with((needs, SimState::new(), Tags::new(["status.asleep"])));
    // The first step starts both at world time 0; an hour on, the awake
    // one has fallen 0.5 and the sleeper, its rate read with its tags, 0.25.
    step(&mut world, &mut schedule);
    assert!(state(&world, awake).started() && state(&world, sleeper).started());
    steps(&mut world, &mut schedule, 3600);
    assert_eq!(now(&world), HOUR);
    assert_eq!(value(&world, awake, "food"), 0.5);
    assert_eq!(value(&world, sleeper, "food"), 0.75);
    // No event yet: the mirror holds the start's value.
    assert_eq!(mirror(&world, awake, "food"), 1.0);
    assert_eq!(state(&world, awake).next_event(), Some(2 * HOUR));
    // At 2 h the awake one's food reaches its floor: an event, held at 0,
    // the mirror written; the sleeper's floor is 4 h away.
    steps(&mut world, &mut schedule, 3600);
    assert_eq!(value(&world, awake, "food"), 0.0);
    assert_eq!(mirror(&world, awake, "food"), 0.0);
    assert_eq!(state(&world, awake).next_event(), None);
    assert_eq!(value(&world, sleeper, "food"), 0.5);
    assert_eq!(state(&world, sleeper).next_event(), Some(4 * HOUR));
    // A stat the holder lacks gets no span; a static stat none either.
    let names: Vec<&str> = state(&world, awake).stats().collect();
    assert_eq!(names, ["food"]);
}

#[test]
fn a_status_applied_mid_span_changes_the_rate_from_its_steps_world_time() {
    let (mut world, mut schedule) = rig();
    let entity = holder(&mut world, &[("food", 1.0), ("food_rate", -0.5)]);
    step(&mut world, &mut schedule);
    steps(&mut world, &mut schedule, 1800);
    let applied = now(&world);
    assert_eq!(applied, HOUR / 2);
    let slow = Effect::new().with_modifier("food_rate", Modifier::Pct(-0.5));
    EffectRequest::new(entity, DataRef::inline(slow)).apply(&mut world);
    // The application marked the change at its step's world time; the next
    // step's pass reads the rate again there.
    assert_eq!(state(&world, entity).pending(), Some(applied));
    step(&mut world, &mut schedule);
    assert_eq!(state(&world, entity).pending(), None);
    let span = state(&world, entity).span_of(StatId::of("food")).unwrap();
    assert_eq!((span.t0, span.x0), (applied, 0.75));
    assert_eq!(span.motion, Motion::Rate(-0.25));
    steps(&mut world, &mut schedule, 3599);
    assert_eq!(now(&world), applied + HOUR);
    assert_eq!(
        value(&world, entity, "food"),
        0.5,
        "0.75 less an hour at 0.25"
    );
}

#[test]
fn restores_ability_costs_and_air_jump_costs_reach_a_dynamic_stat_at_once() {
    let (mut world, mut schedule) = rig();
    world.resource_mut::<DataRegistry>().insert(
        "bolt",
        Ability::new()
            .with_cost("mana", 0.25)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let mage = holder_with(
        &mut world,
        &[("mana", 0.5), ("mana_rate", 0.125), ("mana_max", 1.0)],
        (
            Abilities::new().with(DataRef::by_id("bolt")),
            Position(Vec2::ZERO),
            PrevPosition(Vec2::ZERO),
            Transform::default(),
        ),
    );
    step(&mut world, &mut schedule);
    steps(&mut world, &mut schedule, 1800);
    // Settled, half an hour of regeneration: 0.5625.
    assert_eq!(value(&world, mage, "mana"), 0.5625);
    assert_eq!(
        mirror(&world, mage, "mana"),
        0.5,
        "no event since the start"
    );
    // A restore adds its raise at once, from the settled value.
    let tonic = Effect::new()
        .with_duration(0.0)
        .with_restore("mana", 0.25, "mana_max");
    EffectRequest::new(mage, DataRef::inline(tonic)).apply(&mut world);
    assert_eq!(mirror(&world, mage, "mana"), 0.8125);
    let span = *state(&world, mage).span_of(StatId::of("mana")).unwrap();
    assert_eq!((span.x0, span.t0), (0.8125, now(&world)));
    // An ability's cost, at once.
    assert_eq!(use_ability(&mut world, mage, "bolt"), Used::Used);
    assert_eq!(mirror(&world, mage, "mana"), 0.5625);
    assert_eq!(value(&world, mage, "mana"), 0.5625);

    // A paid air jump, at once.
    let (mut world, mut schedule) = rig_with_body();
    let mut controller = PlatformerController::new(560.0, 1280.0);
    controller.set_air_jump_cost(Some(("mana", 0.25)));
    let hero = world.spawn_with(
        RigidBodyBundle::kinematic(
            Position(Vec2::new(0.0, -500.0)),
            Collider::aabb(Vec2::new(10.0, 20.0)),
        )
        .with((
            controller,
            stats(&[("mana", 0.5), ("mana_rate", 0.125)]),
            SimState::new(),
        )),
    );
    step(&mut world, &mut schedule);
    steps(&mut world, &mut schedule, 1800);
    world
        .get_mut::<PlatformerController>(hero)
        .unwrap()
        .press_jump();
    step(&mut world, &mut schedule);
    assert!(
        world
            .get::<PlatformerController>(hero)
            .unwrap()
            .paid_air_jumped()
    );
    // 0.5 and 1801 s of regeneration at 0.125 an hour, less the cost.
    let expected = 0.5 + 0.125 * (1_801_000.0 / 3_600_000.0) - 0.25;
    assert_eq!(value(&world, hero, "mana"), expected);
    assert_eq!(mirror(&world, hero, "mana"), expected as f32);
}

/// [`rig`]'s World with physics and the platformer controller, for a body.
fn rig_with_body() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(PhysicsConfig {
        gravity: Vec2::new(0.0, 100.0),
        ..PhysicsConfig::default()
    });
    world.insert_resource(TilemapRegistry::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    PlatformerControllerPlugin.build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    declare(&mut world);
    (world, schedule)
}

#[test]
fn two_uses_in_one_step_cannot_spend_one_balance_twice_or_past_its_minimum() {
    let (mut world, mut schedule) = rig();
    for (id, stat, cost) in [("drain", "mana", 1.0), ("toll", "grit", 10.0)] {
        world.resource_mut::<DataRegistry>().insert(
            id,
            Ability::new()
                .with_cost(stat, cost)
                .with_payload(Payload::Hitbox(0.1)),
        );
    }
    world.resource_mut::<DataRegistry>().insert(
        "drain_again",
        Ability::new()
            .with_cost("mana", 1.0)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let place = (
        Position(Vec2::ZERO),
        PrevPosition(Vec2::ZERO),
        Transform::default(),
    );
    let mage = holder_with(
        &mut world,
        &[
            ("mana", 1.0),
            ("mana_rate", 0.0),
            ("grit", 30.0),
            ("grit_rate", 0.0),
        ],
        (
            Abilities::new()
                .with(DataRef::by_id("drain"))
                .with(DataRef::by_id("drain_again"))
                .with(DataRef::by_id("toll")),
            place,
        ),
    );
    step(&mut world, &mut schedule);
    // The whole balance twice in one step: the second reads what the first
    // left.
    assert_eq!(use_ability(&mut world, mage, "drain"), Used::Used);
    assert_eq!(use_ability(&mut world, mage, "drain_again"), Used::NoCost);
    assert_eq!(mirror(&world, mage, "mana"), 0.0);
    // A floor of 10: 30 pays twice, then 10 less 10 would sit below it.
    assert_eq!(use_ability(&mut world, mage, "toll"), Used::Used);
    step(&mut world, &mut schedule);
    assert_eq!(use_ability(&mut world, mage, "toll"), Used::Used);
    assert_eq!(value(&world, mage, "grit"), 10.0);
    step(&mut world, &mut schedule);
    assert_eq!(use_ability(&mut world, mage, "toll"), Used::NoCost);
    assert_eq!(
        value(&world, mage, "grit"),
        10.0,
        "a clamp makes no use free"
    );
    // A stat the sim does not own keeps the old rule: a base of at least
    // the cost.
    let plain = world.spawn_with((
        Stats::new()
            .with("grit", 10.0)
            .with_bounds("grit", 10.0, 100.0),
        Abilities::new().with(DataRef::by_id("toll")),
        (
            Position(Vec2::ZERO),
            PrevPosition(Vec2::ZERO),
            Transform::default(),
        ),
    ));
    assert_eq!(use_ability(&mut world, plain, "toll"), Used::Used);
}

/// Ten holders whose food reaches its floor at one step, beside rates that
/// differ, and their run of `count` steps.
fn crowd(sim: &SimPlugin, count: usize) -> (World, Vec<Entity>) {
    let (mut world, mut schedule) = rig_with(sim);
    let holders: Vec<Entity> = (0..10)
        .map(|i| {
            let i = i as f32;
            holder(
                &mut world,
                &[
                    ("food", 0.5),
                    ("food_rate", -6.0),
                    ("mana", 0.1 * i),
                    ("mana_rate", 1.5 + i),
                    ("warmth", 0.9),
                    ("warmth_target", 0.05 * i),
                    ("warmth_fall", 2.0),
                    ("body", 36.8),
                    ("body_target", 34.0 + i * 0.2),
                ],
            )
        })
        .collect();
    step(&mut world, &mut schedule);
    let mut deferred = 0;
    for _ in 0..count {
        step(&mut world, &mut schedule);
        let at = now(&world);
        deferred += holders
            .iter()
            .filter(|&&entity| state(&world, entity).due().is_some_and(|due| due < at))
            .count();
    }
    assert!(count < 300 || deferred > 0 || world.resource::<SimSettings>().budget > 2);
    settle_all(&mut world);
    (world, holders)
}

#[test]
fn deferral_past_the_budget_gives_the_values_of_no_deferral() {
    let (deferred, a) = crowd(&SimPlugin::new().with_budget(2), 600);
    let (direct, b) = crowd(&SimPlugin::new(), 600);
    for (&x, &y) in a.iter().zip(&b) {
        assert_eq!(state(&deferred, x), state(&direct, y));
        let bits: Vec<_> = state(&deferred, x).span_bits().collect();
        assert_eq!(bits, state(&direct, y).span_bits().collect::<Vec<_>>());
        assert_eq!(deferred.get::<Stats>(x), direct.get::<Stats>(y));
    }
    // The run did defer: at the floor's step, eight of ten waited.
    let (mut world, mut schedule) = rig_with(&SimPlugin::new().with_budget(2));
    let holders: Vec<Entity> = (0..10)
        .map(|_| holder(&mut world, &[("food", 0.5), ("food_rate", -4.0)]))
        .collect();
    step(&mut world, &mut schedule);
    steps(&mut world, &mut schedule, 450);
    let at = now(&world);
    assert_eq!(at, 450_000, "the floor, 0.5 at 4 an hour");
    let waiting = holders
        .iter()
        .filter(|&&entity| state(&world, entity).due().is_some_and(|due| due <= at))
        .count();
    assert_eq!(waiting, 8);
}

/// A holder whose inputs change while a budget of one defers it behind
/// six others, all due at one step: an effect applied and another
/// expiring while it waits, and a scaled status decaying on it; its state
/// and stats at the end of the run.
fn changes(budget: usize) -> (SimState, Stats) {
    let (mut world, mut schedule) = rig_with(&SimPlugin::new().with_budget(budget));
    world
        .resource_mut::<DataRegistry>()
        .insert("chill", Curve::new([(0.0, 0.0), (1.0, 1.0)]));
    for _ in 0..6 {
        holder(&mut world, &[("food", 0.5), ("food_rate", -6.0)]);
    }
    let entity = holder(
        &mut world,
        &[
            ("food", 0.5),
            ("food_rate", -6.0),
            ("warmth", 0.5),
            ("warmth_target", 1.0),
            ("warmth_fall", 1.0),
        ],
    );
    step(&mut world, &mut schedule);
    steps(&mut world, &mut schedule, 283);
    // Expiring 20 steps on, at the fourth step of the wait.
    let short = Effect::new()
        .with_duration(20.0 * STEP)
        .with_modifier("warmth_target", Modifier::Add(-0.3));
    EffectRequest::new(entity, DataRef::inline(short)).apply(&mut world);
    // Every holder's food reaches its floor at 300,000: one a step.
    steps(&mut world, &mut schedule, 18);
    let waiting = |world: &World| {
        state(world, entity)
            .due()
            .is_some_and(|due| due < now(world))
    };
    assert_eq!(waiting(&world), budget == 1, "the wait's second step");
    let steep = Effect::new().with_modifier("warmth_fall", Modifier::Pct(1.0));
    EffectRequest::new(entity, DataRef::inline(steep)).apply(&mut world);
    step(&mut world, &mut schedule);
    assert_eq!(
        waiting(&world),
        budget == 1,
        "waiting again after its change"
    );
    let cold = Effect::new()
        .with_intensity(1.0, 0.5)
        .with_modifier("warmth_target", Modifier::Add(-0.5))
        .with_scale(DataRef::by_id("chill"), Scaled::NONE.modifiers());
    EffectRequest::new(entity, DataRef::inline(cold))
        .with_amount(1.0)
        .apply(&mut world);
    steps(&mut world, &mut schedule, 60);
    settle_all(&mut world);
    (
        world.get::<SimState>(entity).unwrap().clone(),
        world.get::<Stats>(entity).unwrap().clone(),
    )
}

#[test]
fn a_deferred_holder_reads_each_input_change_at_its_own_time() {
    let (deferred, deferred_stats) = changes(1);
    let (direct, direct_stats) = changes(512);
    assert_eq!(deferred, direct);
    assert_eq!(
        deferred.span_bits().collect::<Vec<_>>(),
        direct.span_bits().collect::<Vec<_>>()
    );
    assert_eq!(deferred_stats, direct_stats);
    // The short effect left, the steep one and the cold stayed.
    let span = deferred.span_of(StatId::of("warmth")).unwrap();
    assert!(span.x0 > 0.5, "warmth rose toward its target");
}

#[test]
fn a_save_and_a_load_mid_span_continue_bit_for_bit() {
    let pairs = [
        ("food", 0.9),
        ("food_rate", -0.3),
        ("warmth", 0.2),
        ("warmth_target", 0.8),
        ("warmth_fall", 0.1),
        ("body", 36.8),
        ("body_target", 35.4),
    ];
    let (mut world, mut schedule) = rig();
    let entity = holder(&mut world, &pairs);
    step(&mut world, &mut schedule);
    steps(&mut world, &mut schedule, 1234);
    // A save as the World's writes it: the clock, the holder's state and its
    // stats, every number at full precision.
    let clock = serde_json::to_string(world.resource::<SimClock>()).unwrap();
    let held = serde_json::to_string(state(&world, entity)).unwrap();
    let kept = serde_json::to_string(world.get::<Stats>(entity).unwrap()).unwrap();
    let (mut loaded, mut loaded_schedule) = rig();
    *loaded.resource_mut::<SimClock>() = serde_json::from_str(&clock).unwrap();
    let back = loaded.spawn_with((
        serde_json::from_str::<Stats>(&kept).unwrap(),
        serde_json::from_str::<SimState>(&held).unwrap(),
    ));
    assert_eq!(state(&loaded, back), state(&world, entity));
    for _ in 0..4321 {
        step(&mut world, &mut schedule);
        step(&mut loaded, &mut loaded_schedule);
    }
    settle_all(&mut world);
    settle_all(&mut loaded);
    assert_eq!(now(&loaded), now(&world));
    assert_eq!(state(&loaded, back), state(&world, entity));
    assert_eq!(
        state(&loaded, back).span_bits().collect::<Vec<_>>(),
        state(&world, entity).span_bits().collect::<Vec<_>>()
    );
    assert_eq!(loaded.get::<Stats>(back), world.get::<Stats>(entity));
}

#[test]
fn a_world_without_holders_or_the_plugin_runs_nothing() {
    // The kit without the sim: the calls into it find nothing, and an
    // ability's cost and a restore write the base as before.
    let mut world = World::new();
    world.insert_resource(Time::new());
    let mut schedule = Schedule::new();
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    declare(&mut world);
    let entity = world.spawn_with((stats(&[("mana", 0.5), ("mana_max", 1.0)]), SimState::new()));
    settle(&mut world, entity);
    changed(&mut world, entity);
    assert!(!state(&world, entity).started());
    assert!(!add_delta(&mut world, entity, "mana", 0.25));
    let tonic = Effect::new()
        .with_duration(0.0)
        .with_restore("mana", 0.25, "mana_max");
    EffectRequest::new(entity, DataRef::inline(tonic)).apply(&mut world);
    assert_eq!(mirror(&world, entity, "mana"), 0.75);
    assert!(world.get_resource::<SimTable>().is_none());
    // The sim without a holder: the clock counts, the pass builds nothing.
    let (mut world, mut schedule) = rig();
    steps(&mut world, &mut schedule, 5);
    assert_eq!(now(&world), 4_000);
    assert_eq!(world.resource::<SimTable>().fingerprint, None);
    assert!(world.resource::<SimTable>().dynamics.is_empty());
    // A holder whose stats hold no dynamic stat: started, nothing ahead.
    let plain = holder(&mut world, &[("mana_max", 1.0)]);
    step(&mut world, &mut schedule);
    assert!(state(&world, plain).started());
    assert_eq!(state(&world, plain).next_event(), None);
    assert_eq!(state(&world, plain).stats().count(), 0);
}
