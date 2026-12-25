use std::collections::BTreeSet;

use super::*;
use serde_json::{Value, json};
use tungsten_core::physics::{
    PhysicsConfig, PhysicsPlugin, Position, PrevPosition, RigidBodyBundle,
};
use tungsten_core::{
    Bundle, Collider, CommandBuffer, DataRef, DataRegistry, EventCursor, EventQueue, Plugin,
    PrefabData, PrefabRegistry, Schedule, Stage, TilemapRegistry, Time, Transform, Vec2,
};

use crate::damage::effects::{
    Effect, EffectExpired, EffectInstance, EffectRequest, Effects, EffectsPlugin, Scaled,
};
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
        .with_tags(["status.asleep", "status.cold", "state.winded"])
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
    assert!(world.resource::<SimTable>().stats.is_empty());
    // A holder whose stats hold no dynamic stat: started, nothing ahead.
    let plain = holder(&mut world, &[("mana_max", 1.0)]);
    step(&mut world, &mut schedule);
    assert!(state(&world, plain).started());
    assert_eq!(state(&world, plain).next_event(), None);
    assert_eq!(state(&world, plain).stats().count(), 0);
}

/// Inserts `effect` as the `effects` entry `id`.
fn effect(world: &mut World, id: &str, effect: Value) {
    let effect: Effect = serde_json::from_value(effect).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, effect);
}

/// Applies the entry `id` to `entity` at `amount`, now.
fn apply(world: &mut World, entity: Entity, id: &str, amount: f32) -> u64 {
    EffectRequest::new(entity, DataRef::by_id(id))
        .with_amount(amount)
        .apply(world);
    serial_of(world, entity, id).unwrap()
}

/// The serial of `entity`'s instance of `id`.
fn serial_of(world: &World, entity: Entity, id: &str) -> Option<u64> {
    world
        .get::<Effects>(entity)?
        .instances()
        .find(|instance| instance.effect().id() == Some(id))
        .map(EffectInstance::serial)
}

/// The intensity of `entity`'s sim status numbered `serial` now.
fn intensity(world: &World, entity: Entity, serial: u64) -> Option<f64> {
    state(world, entity).status_value(serial, now(world))
}

/// Steps until world time `at`.
fn until(world: &mut World, schedule: &mut Schedule, at: u64) {
    while now(world) < at {
        step(world, schedule);
    }
}

#[test]
fn a_sim_status_rises_falls_ends_at_zero_and_holds_at_max_in_world_time() {
    let (mut world, mut schedule) = rig();
    effect(
        &mut world,
        "rising",
        json!({ "intensity": { "max": 1, "rate": 0.5 } }),
    );
    effect(
        &mut world,
        "fading",
        json!({ "intensity": { "max": 1, "rate": -0.25 } }),
    );
    let entity = holder(&mut world, &[("food", 1.0), ("food_rate", 0.0)]);
    step(&mut world, &mut schedule);
    let rising = apply(&mut world, entity, "rising", 0.25);
    let fading = apply(&mut world, entity, "fading", 0.5);
    until(&mut world, &mut schedule, HOUR);
    assert_eq!(intensity(&world, entity, rising), Some(0.75));
    assert_eq!(intensity(&world, entity, fading), Some(0.25));
    // Its max at 1.5 h, held there and mirrored.
    until(&mut world, &mut schedule, 3 * HOUR / 2);
    assert_eq!(intensity(&world, entity, rising), Some(1.0));
    let effects = world.get::<Effects>(entity).unwrap();
    assert_eq!(effects.intensity("rising"), Some(1.0));
    assert_eq!(intensity(&world, entity, fading), Some(0.125));
    // 0 at 2 h: it ends, sent as expired, its span gone.
    until(&mut world, &mut schedule, 2 * HOUR - 1_000);
    assert!(world.get::<Effects>(entity).unwrap().has("fading"));
    step(&mut world, &mut schedule);
    assert!(!world.get::<Effects>(entity).unwrap().has("fading"));
    assert_eq!(
        state(&world, entity).status_value(fading, now(&world)),
        None
    );
    let ended: Vec<_> = world
        .resource::<EventQueue<EffectExpired>>()
        .iter()
        .filter(|event| event.entity == entity)
        .map(|event| (event.id.clone(), event.ended))
        .collect();
    assert!(
        ended.contains(&(Some("fading".to_string()), false)),
        "{ended:?}"
    );
    // The risen one holds: nothing ahead of it.
    assert_eq!(state(&world, entity).next_event(), None);
    // `effect_tick` wore neither in game seconds.
    assert_eq!(
        world.get::<Effects>(entity).unwrap().intensity("rising"),
        Some(1.0)
    );
}

#[test]
fn a_sim_statuss_hours_end_it_at_their_world_time() {
    let (mut world, mut schedule) = rig();
    effect(
        &mut world,
        "nap",
        json!({ "intensity": { "max": 1, "rate": 0 }, "hours": 2 }),
    );
    let short = holder(&mut world, &[("food", 1.0)]);
    let mut long_stats = stats(&[("food", 1.0)]);
    long_stats.set_base(Stats::STATUS_DURATION, 1.5);
    let long = world.spawn_with((long_stats, SimState::new()));
    step(&mut world, &mut schedule);
    apply(&mut world, short, "nap", 0.5);
    apply(&mut world, long, "nap", 0.5);
    until(&mut world, &mut schedule, 2 * HOUR - 1_000);
    assert!(world.get::<Effects>(short).unwrap().has("nap"));
    step(&mut world, &mut schedule);
    assert_eq!(now(&world), 2 * HOUR);
    assert!(
        !world.get::<Effects>(short).unwrap().has("nap"),
        "2 world hours"
    );
    assert!(world.get::<Effects>(long).unwrap().has("nap"));
    until(&mut world, &mut schedule, 3 * HOUR);
    assert!(!world.get::<Effects>(long).unwrap().has("nap"), "times 1.5");
}

#[test]
fn a_request_on_a_sim_status_builds_its_span_in_f64_never_its_mirror() {
    let (mut world, mut schedule) = rig();
    effect(
        &mut world,
        "wound",
        json!({ "intensity": { "max": 10, "rate": 0.333_333_34 } }),
    );
    let entity = holder(&mut world, &[("food", 1.0)]);
    step(&mut world, &mut schedule);
    let serial = apply(&mut world, entity, "wound", 0.1);
    // It starts at the request's amount in `f64`; its mirror is that as
    // `f32`.
    let span = state(&world, entity).status_of(serial).unwrap().span;
    assert_eq!(span.x0.to_bits(), f64::from(0.1_f32).to_bits());
    until(&mut world, &mut schedule, HOUR);
    let rate = f64::from(0.333_333_34_f32);
    let expected = f64::from(0.1_f32) + rate * 1.0;
    assert_eq!(
        intensity(&world, entity, serial).unwrap().to_bits(),
        expected.to_bits()
    );
    let mirror = world
        .get::<Effects>(entity)
        .unwrap()
        .intensity("wound")
        .unwrap();
    assert_eq!(mirror, 0.1, "no event since the start");
    // A build adds to the span's value now, never to the mirror.
    apply(&mut world, entity, "wound", 0.2);
    let built = state(&world, entity).status_of(serial).unwrap().span.x0;
    let from_span = expected + f64::from(0.2_f32);
    assert_eq!(built.to_bits(), from_span.to_bits());
    assert_ne!(
        built.to_bits(),
        (f64::from(mirror) + f64::from(0.2_f32)).to_bits()
    );
    assert_eq!(
        world.get::<Effects>(entity).unwrap().intensity("wound"),
        Some(from_span as f32)
    );
    // A consumption takes from it the same way.
    crate::damage::effects::consume(&mut world, entity, &DataRef::by_id("wound"), 0.05, 0);
    let spent = state(&world, entity).status_of(serial).unwrap().span.x0;
    assert_eq!(spent.to_bits(), (from_span - f64::from(0.05_f32)).to_bits());
}

#[test]
fn a_sim_statuss_band_holds_its_lines_and_runs_enter_and_exit_at_the_crossing() {
    let (mut world, mut schedule) = rig();
    effect(
        &mut world,
        "glow",
        json!({ "intensity": { "max": 1, "rate": 0.6 }, "bands": [
            { "at": 0.5, "grant": ["status.cold"],
              "lines": [{ "stat": "food_rate", "modifier": { "add": -1 } }],
              "enter": [{ "delta": { "stat": "food", "amount": -0.125 } }],
              "exit": [{ "delta": { "stat": "food", "amount": 0.0625 } }] },
            { "at": 0.8, "grant": ["status.asleep"],
              "lines": [{ "stat": "food_rate", "modifier": { "add": -2 } }] }
        ] }),
    );
    let entity = holder(&mut world, &[("food", 1.0), ("food_rate", 0.0)]);
    step(&mut world, &mut schedule);
    let serial = apply(&mut world, entity, "glow", 0.2);
    let tags = |world: &World| {
        let tags = world.get::<Tags>(entity);
        (
            tags.is_some_and(|tags| tags.has("status.cold")),
            tags.is_some_and(|tags| tags.has("status.asleep")),
        )
    };
    // 0.5 at half an hour: the band's tag, its line and its enter at once.
    let half = HOUR / 2;
    until(&mut world, &mut schedule, half + 1_000);
    assert_eq!(tags(&world), (true, false));
    let food = *state(&world, entity).span_of(StatId::of("food")).unwrap();
    assert_eq!((food.t0, food.x0), (half, 0.875));
    assert_eq!(food.motion, Motion::Rate(-1.0));
    // 0.8 at an hour: both tags, the higher band's line alone.
    until(&mut world, &mut schedule, HOUR + 1_000);
    assert_eq!(tags(&world), (true, true));
    let food = *state(&world, entity).span_of(StatId::of("food")).unwrap();
    assert_eq!((food.t0, food.motion), (HOUR, Motion::Rate(-2.0)));
    // Taken below both: each band left, its exit at the change's time.
    let taken = now(&world);
    crate::damage::effects::consume(&mut world, entity, &DataRef::by_id("glow"), 0.5, 0);
    step(&mut world, &mut schedule);
    assert_eq!(tags(&world), (false, false));
    let food = *state(&world, entity).span_of(StatId::of("food")).unwrap();
    assert_eq!(food.t0, taken);
    assert_eq!(food.motion, Motion::Rate(0.0), "no band's line");
    let before = 0.875 - 1.0 * 0.5 - 2.0 * (1_000.0 / HOUR as f64);
    assert!((food.x0 - (before + 0.0625)).abs() < 1e-12, "{}", food.x0);
    assert!(intensity(&world, entity, serial).unwrap() < 0.5);
}

#[test]
fn a_drawn_at_is_drawn_once_in_its_range_and_kept_through_a_save() {
    let (mut world, mut schedule) = rig();
    effect(
        &mut world,
        "fever",
        json!({ "intensity": { "max": 1, "rate": 0 }, "bands": [{ "at": { "min": 0.5, "max": 1.0 } }] }),
    );
    let holders: Vec<Entity> = (0..200)
        .map(|_| holder(&mut world, &[("food", 1.0)]))
        .collect();
    step(&mut world, &mut schedule);
    let mut levels = Vec::new();
    for &entity in &holders {
        let serial = apply(&mut world, entity, "fever", 0.1);
        let drawn: Vec<(u32, f64)> = state(&world, entity).drawn(serial).collect();
        assert_eq!(drawn.len(), 1);
        let (band, level) = drawn[0];
        assert_eq!(band, 0);
        assert!((0.5..=1.0).contains(&level), "{level}");
        assert_eq!(state(&world, entity).draws(), 1);
        levels.push((entity, serial, level));
    }
    let mut distinct: Vec<u64> = levels.iter().map(|(.., level)| level.to_bits()).collect();
    distinct.sort_unstable();
    distinct.dedup();
    assert!(distinct.len() > 190, "{} distinct", distinct.len());
    // Kept as it was through steps and a save: drawn once.
    steps(&mut world, &mut schedule, 120);
    for &(entity, serial, level) in &levels {
        let saved = serde_json::to_string(state(&world, entity)).unwrap();
        let loaded: SimState = serde_json::from_str(&saved).unwrap();
        let drawn: Vec<(u32, f64)> = loaded.drawn(serial).collect();
        assert_eq!(drawn, [(0, level)]);
        assert_eq!(loaded.draws(), 1);
        assert_eq!(&loaded, state(&world, entity));
    }
}

#[test]
fn sim_outputs_apply_build_consume_remove_delta_and_cue_at_the_events_time() {
    let (mut world, mut schedule) = rig();
    let chime: crate::react::world_cues::WorldCueActions =
        serde_json::from_value(json!([{ "sound": { "id": "chime" } }])).unwrap();
    world.resource_mut::<DataRegistry>().insert("chime", chime);
    for id in ["added", "built", "spent", "gone"] {
        effect(
            &mut world,
            id,
            json!({ "intensity": { "max": 1, "rate": 0 } }),
        );
    }
    effect(
        &mut world,
        "trigger",
        json!({ "intensity": { "max": 1, "rate": 1.25 }, "bands": [{ "at": 0.5, "enter": [
            { "apply": { "status": "added" } },
            { "build": { "status": "built", "amount": 0.25 } },
            { "consume": { "status": "spent", "amount": 0.125 } },
            { "remove": "gone" },
            { "delta": { "stat": "food", "amount": 0.25 } },
            { "cue": { "name": "chime" } }
        ] }] }),
    );
    let entity = holder(&mut world, &[("food", 0.5), ("food_rate", 0.0)]);
    step(&mut world, &mut schedule);
    apply(&mut world, entity, "trigger", 0.25);
    let built = apply(&mut world, entity, "built", 0.25);
    let spent = apply(&mut world, entity, "spent", 0.5);
    apply(&mut world, entity, "gone", 0.5);
    // 0.25 to 0.5 at 1.25 an hour: the crossing at 0.2 h, its cue played
    // once, in that step.
    let crossing = HOUR / 5;
    until(&mut world, &mut schedule, crossing);
    let cues: Vec<String> = world
        .resource::<EventQueue<crate::WorldCue>>()
        .iter()
        .map(|cue| cue.name.clone())
        .collect();
    assert_eq!(cues, ["chime"]);
    until(&mut world, &mut schedule, crossing + 5_000);
    let state = state(&world, entity);
    let added = serial_of(&world, entity, "added").unwrap();
    for (serial, x0) in [(added, 1.0), (built, 0.5), (spent, 0.375)] {
        let span = state.status_of(serial).unwrap().span;
        assert_eq!((span.t0, span.x0), (crossing, x0), "instance {serial}");
    }
    assert!(serial_of(&world, entity, "gone").is_none());
    let food = *state.span_of(StatId::of("food")).unwrap();
    assert_eq!((food.t0, food.x0), (crossing, 0.75));
}

#[test]
fn a_sim_statuss_scaled_lines_put_its_holder_on_the_grid() {
    let (mut world, mut schedule) = rig();
    world
        .resource_mut::<DataRegistry>()
        .insert("bleed_scale", Curve::new([(0.0, 0.0), (1.0, 1.0)]));
    effect(
        &mut world,
        "bleeding",
        json!({ "intensity": { "max": 1, "rate": -0.25 },
                "modifiers": [{ "stat": "food_rate", "modifier": { "add": -0.5 } }],
                "scale": { "curve": "bleed_scale", "into": ["modifiers"] } }),
    );
    let entity = world.spawn_with((
        stats(&[("food", 1.0), ("food_rate", 0.0)]),
        SimState::new().with_phase(7.0),
    ));
    step(&mut world, &mut schedule);
    apply(&mut world, entity, "bleeding", 0.5);
    step(&mut world, &mut schedule);
    // On the grid at its phase: 7, 22, 37 minutes past each hour, while the
    // status moves.
    let minute = 60_000;
    let mut points = Vec::new();
    while now(&world) < HOUR {
        if let Some(next) = state(&world, entity).next_event()
            && points.last() != Some(&next)
        {
            points.push(next);
        }
        step(&mut world, &mut schedule);
    }
    assert_eq!(points, [7, 22, 37, 52, 67].map(|m| m * minute));
    // At each point the rate reads the line at the status's intensity then.
    let food = *state(&world, entity).span_of(StatId::of("food")).unwrap();
    assert_eq!(food.t0, 52 * minute);
    let at = 0.5 - 0.25 * 52.0 / 60.0;
    match food.motion {
        Motion::Rate(rate) => assert!((rate - -0.5 * at).abs() < 1e-6, "{rate}"),
        other => panic!("{other:?}"),
    }
    // It ends at 2 h; off the grid after.
    until(&mut world, &mut schedule, 2 * HOUR + 1_000);
    assert!(serial_of(&world, entity, "bleeding").is_none());
    assert_eq!(state(&world, entity).next_event(), None);
}

/// The World's clock at world time `at`, as a load writes it, with no
/// holder processed.
fn jump(world: &mut World, at: u64) {
    let mut saved = serde_json::to_value(world.resource::<SimClock>()).unwrap();
    saved["now"] = json!(at);
    *world.resource_mut::<SimClock>() = serde_json::from_value(saved).unwrap();
}

#[test]
fn an_end_effect_on_a_deferred_holder_keeps_the_outputs_its_settling_runs() {
    let (mut world, mut schedule) = rig();
    effect(
        &mut world,
        "mark",
        json!({ "intensity": { "max": 10, "rate": 1 } }),
    );
    effect(
        &mut world,
        "doomed",
        json!({ "intensity": { "max": 1, "rate": 0 } }),
    );
    effect(
        &mut world,
        "rising",
        json!({ "intensity": { "max": 1, "rate": 1 }, "bands": [
            { "at": 0.5, "enter": [{ "apply": { "status": "mark" } }] }
        ] }),
    );
    let entity = holder(&mut world, &[("food", 1.0)]);
    step(&mut world, &mut schedule);
    apply(&mut world, entity, "rising", 0.25);
    let doomed = apply(&mut world, entity, "doomed", 0.5);
    step(&mut world, &mut schedule);
    // An hour passes with no pass, as a load of a clock an hour on: the
    // crossing at 0.25 h is due, unrun.
    let start = now(&world);
    jump(&mut world, start + HOUR);
    assert!(
        state(&world, entity)
            .due()
            .is_some_and(|due| due < now(&world))
    );
    assert!(serial_of(&world, entity, "mark").is_none());
    // The end settles first, so the band's output lands before the end
    // takes the holder's effects, and survives it.
    assert!(crate::end_effect(
        &mut world,
        entity,
        &DataRef::by_id("doomed")
    ));
    let mark = serial_of(&world, entity, "mark").expect("the band's apply ran");
    assert!(serial_of(&world, entity, "doomed").is_none());
    // Applied at 1 at the crossing, rising 1 an hour since.
    let crossing = start - 1_000 + HOUR / 4;
    let risen = 1.0 + (now(&world) - crossing) as f64 / HOUR as f64;
    let value = intensity(&world, entity, mark).unwrap();
    assert!((value - risen).abs() < 1e-9, "{value} against {risen}");
    assert!(state(&world, entity).status_of(doomed).is_none());
    // So does an end by serial.
    let later = now(&world) + HOUR;
    jump(&mut world, later);
    assert!(crate::end_effect_serial(&mut world, entity, mark));
    assert!(serial_of(&world, entity, "rising").is_some());
}

/// Inserts `declared` as the `stats` entry `id`, beside the tests' own.
fn declare_more(world: &mut World, id: &str, declared: Value) {
    let list: StatBoundsList = serde_json::from_value(declared).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, list);
}

/// Inserts a curve as the `curves` entry `id`.
fn curve(world: &mut World, id: &str, points: &[(f32, f32)]) {
    world
        .resource_mut::<DataRegistry>()
        .insert(id, Curve::new(points.iter().copied()));
}

fn base(world: &World, entity: Entity, stat: &str) -> Option<f32> {
    world.get::<Stats>(entity).unwrap().base(stat)
}

#[test]
fn a_derived_stat_follows_its_source_through_a_curve_at_each_event() {
    let (mut world, mut schedule) = rig();
    curve(&mut world, "feel", &[(0.0, 0.0), (1.0, 10.0)]);
    declare_more(
        &mut world,
        "derived",
        json!({
            "felt": { "from": { "stat": "warmth", "curve": "feel" } },
            "doubled": { "from": { "stat": "felt" } },
            "warmth_up": {}
        }),
    );
    let entity = holder(
        &mut world,
        &[
            ("warmth", 0.0),
            ("warmth_target", 1.0),
            ("warmth_fall", 1.0),
            ("felt", 0.0),
            ("doubled", 0.0),
        ],
    );
    step(&mut world, &mut schedule);
    // At its start: the source's value through the curve, and a derived
    // stat of a derived one after it.
    assert_eq!(value(&world, entity, "felt"), 0.0);
    // Held between events while its source moves: warmth rises 0.5 an hour.
    until(&mut world, &mut schedule, HOUR);
    assert_eq!(value(&world, entity, "felt"), 0.0, "held until an event");
    // An event reads it again: here, a change the game marks.
    changed(&mut world, entity);
    step(&mut world, &mut schedule);
    assert_eq!(value(&world, entity, "felt"), 5.0);
    assert_eq!(value(&world, entity, "doubled"), 5.0);
    assert_eq!(base(&world, entity, "felt"), Some(5.0), "mirrored");
    // Warmth reaches its target at 2 h, an event of its own.
    until(&mut world, &mut schedule, 2 * HOUR + 1_000);
    assert_eq!(value(&world, entity, "felt"), 10.0);
    assert_eq!(base(&world, entity, "doubled"), Some(10.0));
}

#[test]
fn a_declared_lines_amount_reads_its_stat_through_a_curve() {
    let (mut world, mut schedule) = rig();
    curve(&mut world, "limp_speed", &[(0.0, -1.0), (1.0, 0.0)]);
    declare_more(
        &mut world,
        "moving",
        json!({
            "move_speed": { "lines": [{ "modifier": { "pct": { "from": "moving", "curve": "limp_speed" } } }] },
            "moving": {}
        }),
    );
    let entity = holder(&mut world, &[("move_speed", 100.0), ("moving", 0.5)]);
    let plain = world.spawn_with((stats(&[("move_speed", 100.0), ("moving", 0.5)]),));
    step(&mut world, &mut schedule);
    // Half able: -50 % through the curve, under the source `stat`.
    let speed = |world: &World, entity| world.get::<Stats>(entity).unwrap().get("move_speed");
    assert_eq!(speed(&world, entity), Some(50.0));
    assert!(
        world
            .get::<Stats>(entity)
            .unwrap()
            .lines_on("move_speed")
            .any(|line| line.source() == "stat")
    );
    assert_eq!(speed(&world, plain), Some(100.0), "a sim holder's alone");
    // Its amount read again at the holder's next event.
    world
        .get_mut::<Stats>(entity)
        .unwrap()
        .set_base("moving", 1.0);
    changed(&mut world, entity);
    step(&mut world, &mut schedule);
    assert_eq!(speed(&world, entity), Some(100.0));
}

#[test]
fn a_coupled_stat_resamples_on_the_grid_at_its_holders_phase() {
    let (mut world, mut schedule) = rig();
    curve(&mut world, "room_to_body", &[(0.0, 30.0), (20.0, 40.0)]);
    declare_more(
        &mut world,
        "coupled",
        json!({
            "room": { "min": -50, "max": 50, "rate": "room_rate" },
            "room_rate": {}
        }),
    );
    // body_target, the tests' own, derived here from the warming room.
    declare_more(
        &mut world,
        "a_target",
        json!({ "body_target": { "from": { "stat": "room", "curve": "room_to_body" } } }),
    );
    let pairs = [
        ("body", 36.0),
        ("body_target", 36.0),
        ("room", 5.0),
        ("room_rate", 2.0),
    ];
    let early = world.spawn_with((stats(&pairs), SimState::new().with_phase(0.0)));
    let late = world.spawn_with((stats(&pairs), SimState::new().with_phase(7.0)));
    step(&mut world, &mut schedule);
    let minute = 60_000;
    let mut seen = [Vec::new(), Vec::new()];
    while now(&world) < 40 * minute {
        for (i, entity) in [early, late].into_iter().enumerate() {
            if let Some(next) = state(&world, entity).next_event()
                && seen[i].last() != Some(&next)
            {
                seen[i].push(next);
            }
        }
        step(&mut world, &mut schedule);
    }
    assert_eq!(seen[0], [15, 30, 45].map(|m| m * minute));
    assert_eq!(seen[1], [7, 22, 37, 52].map(|m| m * minute));
    // At each point the target reads the room then: 5 + 2 × 37/60.
    let target = *state(&world, late)
        .span_of(StatId::of("body_target"))
        .unwrap();
    let room = 5.0 + 2.0 * 37.0 / 60.0;
    assert_eq!(target.t0, 37 * minute);
    assert!(
        (target.x0 - (30.0 + room / 2.0)).abs() < 1e-9,
        "{}",
        target.x0
    );
}

#[test]
fn a_band_enters_and_leaves_across_its_gap_and_grants_while_held() {
    let (mut world, mut schedule) = rig();
    declare_more(
        &mut world,
        "banded",
        json!({ "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [
            { "below": 0.3, "gap": 0.1, "grant": ["status.cold"] }
        ] } }),
    );
    let entity = holder(&mut world, &[("food", 1.0), ("food_rate", -0.5)]);
    step(&mut world, &mut schedule);
    let cold = |world: &World| {
        world
            .get::<Tags>(entity)
            .is_some_and(|tags| tags.has("status.cold"))
    };
    // 0.3 at 1.4 h: entered, granted.
    let enter = 14 * HOUR / 10;
    until(&mut world, &mut schedule, enter - 1_000);
    assert!(!cold(&world));
    step(&mut world, &mut schedule);
    assert!(cold(&world) && state(&world, entity).holds_band("food", 0));
    // Rising again: held through its gap to 0.4, left past it.
    world
        .get_mut::<Stats>(entity)
        .unwrap()
        .add_modifier("food_rate", "meal", Modifier::Add(1.0));
    changed(&mut world, entity);
    let turned = now(&world);
    step(&mut world, &mut schedule);
    let span = *state(&world, entity).span_of(StatId::of("food")).unwrap();
    assert_eq!(span.motion, Motion::Rate(0.5));
    // The band's level and gap in `f32`, as data gives them.
    let leave = span
        .crossing(f64::from(0.3_f32 + 0.1_f32), true, true)
        .unwrap();
    assert_eq!(state(&world, entity).next_event(), Some(leave));
    until(&mut world, &mut schedule, leave - 1_000);
    assert!(cold(&world), "inside its gap");
    until(&mut world, &mut schedule, leave);
    assert!(!cold(&world) && !state(&world, entity).holds_band("food", 0));
    assert!(leave > turned + HOUR / 5 - 2_000);
}

#[test]
fn only_the_deepest_held_band_of_a_chain_holds_its_lines() {
    let (mut world, mut schedule) = rig();
    declare_more(
        &mut world,
        "chained",
        json!({
            "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [
                { "below": 0.5, "lines": [{ "stat": "mood", "modifier": { "add": -1 } }] },
                { "below": 0.3, "lines": [{ "stat": "mood", "modifier": { "add": -2 } }] },
                { "below": 0.1, "lines": [{ "stat": "mood", "modifier": { "add": -3 } }] }
            ] },
            "mood": {}
        }),
    );
    let entity = holder(
        &mut world,
        &[("food", 1.0), ("food_rate", -1.0), ("mood", 0.0)],
    );
    step(&mut world, &mut schedule);
    let mood = |world: &World| world.get::<Stats>(entity).unwrap().get("mood").unwrap();
    until(&mut world, &mut schedule, 6 * HOUR / 10);
    assert_eq!(mood(&world), -1.0);
    until(&mut world, &mut schedule, 8 * HOUR / 10);
    assert_eq!(mood(&world), -2.0, "the deeper band's, not both");
    assert!(state(&world, entity).holds_band("food", 0));
    until(&mut world, &mut schedule, 95 * HOUR / 100);
    assert_eq!(mood(&world), -3.0);
    // Back up past every level: no line left.
    world
        .get_mut::<Stats>(entity)
        .unwrap()
        .add_modifier("food_rate", "feast", Modifier::Add(11.0));
    changed(&mut world, entity);
    until(&mut world, &mut schedule, 95 * HOUR / 100 + HOUR / 10);
    assert_eq!(mood(&world), 0.0);
}

#[test]
fn band_outputs_chain_eight_deep_and_the_rest_wait_a_millisecond() {
    let (mut world, mut schedule) = rig();
    let ladder = |stat: &str, last: Value| -> Vec<Value> {
        (0..8)
            .map(|i| {
                let mut enter = vec![json!({ "delta": { "stat": stat, "amount": -1 } })];
                if i == 7 && !last.is_null() {
                    enter.push(last.clone());
                }
                json!({ "below": 9 - i, "enter": enter })
            })
            .collect()
    };
    declare_more(
        &mut world,
        "ladders",
        json!({
            "x": { "min": -20, "max": 20, "rate": "x_rate",
                   "bands": ladder("x", json!({ "delta": { "stat": "y", "amount": -1 } })) },
            "x_rate": {},
            "y": { "min": -20, "max": 20, "rate": "y_rate", "bands": ladder("y", Value::Null) },
            "y_rate": {}
        }),
    );
    let entity = holder(
        &mut world,
        &[("x", 9.5), ("x_rate", -1.0), ("y", 9.5), ("y_rate", 0.0)],
    );
    step(&mut world, &mut schedule);
    // x reaches 9 at 0.5 h: eight rounds at that time, each band's delta
    // taking it past the next, the last pushing y past its first.
    let crossing = HOUR / 2;
    until(&mut world, &mut schedule, crossing);
    let held = |world: &World, stat: &str| {
        (0..8)
            .filter(|&band| state(world, entity).holds_band(stat, band))
            .count()
    };
    assert_eq!(held(&world, "x"), 8, "eight rounds at the crossing");
    assert_eq!(held(&world, "y"), 0, "the ninth waits");
    assert_eq!(state(&world, entity).pending(), Some(crossing + 1));
    assert!(world.resource::<SimRuntime>().warned, "logged once");
    // A millisecond on, y's ladder runs its own eight.
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, "y"), 8);
    let y = state(&world, entity).value("y", now(&world)).unwrap();
    assert_eq!(y, 0.5);
}

#[test]
fn band_memberships_inside_a_gap_survive_a_save() {
    let declared = json!({ "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [
        { "below": 0.3, "gap": 0.2, "grant": ["status.cold"] }
    ] } });
    let (mut world, mut schedule) = rig();
    declare_more(&mut world, "banded", declared.clone());
    let entity = holder(&mut world, &[("food", 0.5), ("food_rate", -1.0)]);
    step(&mut world, &mut schedule);
    until(&mut world, &mut schedule, HOUR / 4);
    assert!(state(&world, entity).holds_band("food", 0));
    // Rising to 0.4 by 0.45 h: inside the gap, held.
    world
        .get_mut::<Stats>(entity)
        .unwrap()
        .add_modifier("food_rate", "meal", Modifier::Add(2.0));
    changed(&mut world, entity);
    until(&mut world, &mut schedule, 45 * HOUR / 100);
    let x = state(&world, entity).value("food", now(&world)).unwrap();
    assert!(x > 0.3 && x < 0.5, "{x}");
    assert!(state(&world, entity).holds_band("food", 0));
    // A save and a load: the membership and its grant kept, though the
    // value alone would not tell them.
    let clock = serde_json::to_string(world.resource::<SimClock>()).unwrap();
    let held = serde_json::to_string(state(&world, entity)).unwrap();
    let kept = serde_json::to_string(world.get::<Stats>(entity).unwrap()).unwrap();
    let tags = world.get::<Tags>(entity).unwrap().clone();
    let (mut loaded, mut loaded_schedule) = rig();
    declare_more(&mut loaded, "banded", declared);
    *loaded.resource_mut::<SimClock>() = serde_json::from_str(&clock).unwrap();
    let back = loaded.spawn_with((
        serde_json::from_str::<Stats>(&kept).unwrap(),
        serde_json::from_str::<SimState>(&held).unwrap(),
        tags,
    ));
    assert!(state(&loaded, back).holds_band("food", 0));
    assert_eq!(state(&loaded, back), state(&world, entity));
    // Both leave at 0.5, at one time.
    for _ in 0..600 {
        step(&mut world, &mut schedule);
        step(&mut loaded, &mut loaded_schedule);
        assert_eq!(
            state(&loaded, back).holds_band("food", 0),
            state(&world, entity).holds_band("food", 0)
        );
    }
    assert!(!state(&world, entity).holds_band("food", 0));
    assert!(!loaded.get::<Tags>(back).unwrap().has("status.cold"));
}

#[test]
fn the_solve_maps_in_index_order_and_a_small_round_runs_serially() {
    use tungsten_core::SystemWorkers;
    // A hundred holders' solves: stops, crossings both ways and fixed
    // times, each item its own.
    let items: Vec<Solve> = (0..100_u64)
        .map(|i| {
            let x = i as f64 / 100.0;
            let falling = Span::new(1.0 - x, i * 1_000, Motion::Rate(-0.5 - x), 0.0, 1.0);
            let rising = Span::new(
                x,
                i * 1_000,
                Motion::Approach {
                    target: 2.0,
                    k: 0.8,
                },
                f64::NEG_INFINITY,
                f64::INFINITY,
            );
            Solve {
                stops: vec![falling],
                crossings: vec![(rising, 1.5, true, false), (falling, 0.25, false, true)],
                fixed: if i % 7 == 0 {
                    i * 1_000 + 60_000
                } else {
                    NEVER
                },
            }
        })
        .collect();
    let mut serial = Vec::new();
    solve_range(&items, 0..items.len(), &mut serial);
    assert_eq!(serial.len(), 100);
    assert_eq!(serial[0], items[0].fixed, "the fixed time first");
    // Forked in chunks of one on three workers: the same, in index order.
    let mut forced = SystemWorkers::forced(3, 1);
    assert!(forced.forks(items.len(), ROUND_CHUNK, ROUND_MIN));
    let mut out = Vec::new();
    let items = forced.map(items, 100, ROUND_CHUNK, ROUND_MIN, &mut out, solve_range);
    assert_eq!(out, serial);
    // A round below the minimum stays serial; one at it forks.
    let workers = SystemWorkers::new(4);
    assert!(!workers.forks(ROUND_MIN - 1, ROUND_CHUNK, ROUND_MIN));
    assert!(workers.forks(ROUND_MIN, ROUND_CHUNK, ROUND_MIN));
    assert!(
        !SystemWorkers::new(1).forks(ROUND_MIN * 4, ROUND_CHUNK, ROUND_MIN),
        "one worker never forks"
    );
    // The pass gives one result with workers forced or none.
    let run = |workers: Option<SystemWorkers>| {
        let (mut world, mut schedule) = rig();
        if let Some(workers) = workers {
            world.insert_resource(workers);
        }
        let holders: Vec<Entity> = (0..8)
            .map(|i| {
                world.spawn_with((
                    stats(&[
                        ("food", 1.0 - 0.05 * i as f32),
                        ("food_rate", -0.25 - 0.01 * i as f32),
                    ]),
                    SimState::new().with_phase(i as f32 * 3.0),
                ))
            })
            .collect();
        steps(&mut world, &mut schedule, 400);
        holders
            .iter()
            .map(|&entity| world.get::<SimState>(entity).unwrap().clone())
            .collect::<Vec<_>>()
    };
    let alone = run(None);
    assert_eq!(run(Some(SystemWorkers::forced(2, 1))), alone);
    assert_eq!(run(Some(SystemWorkers::forced(6, 1))), alone);
    drop(items);
}

#[test]
fn a_choose_band_makes_its_holder_choose_again() {
    use crate::ai::mind::Mind;
    let (mut world, mut schedule) = rig();
    declare_more(
        &mut world,
        "breaks",
        json!({ "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [
            { "below": 0.3, "gap": 0.1, "interrupt": "choose" }
        ] } }),
    );
    let pairs = [("food", 1.0), ("food_rate", -0.5)];
    let worker = holder_with(&mut world, &pairs, (Mind::new("work"),));
    let idler = holder(&mut world, &pairs);
    step(&mut world, &mut schedule);
    world.get_mut::<Mind>(worker).unwrap().run.due = false;
    let due = |world: &World| world.get::<Mind>(worker).unwrap().run.due;
    // 0.3 at 1.4 h: entered, and the worker's mind due.
    let enter = 14 * HOUR / 10;
    until(&mut world, &mut schedule, enter - 1_000);
    assert!(!due(&world));
    step(&mut world, &mut schedule);
    assert!(state(&world, worker).holds_band("food", 0) && due(&world));
    assert!(
        state(&world, idler).holds_band("food", 0),
        "entered without a mind"
    );
    assert!(
        world.resource::<SimRuntime>().interrupts.is_empty(),
        "drained by its pass"
    );
}

#[test]
fn interrupts_clear_at_each_live_pass() {
    use crate::ai::mind::Mind;
    use crate::foundation::stats::Interrupt;
    let (mut world, mut schedule) = rig();
    let worker = holder_with(&mut world, &[("food", 1.0)], (Mind::new("work"),));
    let sleeper = holder(&mut world, &[("food", 1.0)]);
    step(&mut world, &mut schedule);
    world.get_mut::<Mind>(worker).unwrap().run.due = false;
    // Raised between passes, as a settle elsewhere raises them.
    let t = now(&world);
    let runtime = world.resource_mut::<SimRuntime>();
    runtime.interrupts.push((sleeper, t, Interrupt::Wake));
    runtime.interrupts.push((worker, t, Interrupt::Choose));
    step(&mut world, &mut schedule);
    let runtime = world.resource::<SimRuntime>();
    assert!(runtime.interrupts.is_empty());
    assert!(runtime.interrupts.capacity() >= 2, "its room kept");
    assert!(
        world.get::<Mind>(worker).unwrap().run.due,
        "a choose drained at the pass's start"
    );
}

#[test]
fn the_marked_join_merges_by_save_order_each_holder_once() {
    let mut world = World::new();
    let held: Vec<Entity> = (0..6).map(|_| world.spawn()).collect();
    let key = |n: usize| ((false, n as u64), held[n]);
    let mut chosen = vec![key(0), key(2), key(4)];
    let mut buffer = Vec::new();
    merge_sorted(&mut chosen, &[key(1), key(2), key(5)], &mut buffer);
    assert_eq!(chosen, vec![key(0), key(1), key(2), key(4), key(5)]);
    merge_sorted(&mut chosen, &[], &mut buffer);
    assert_eq!(chosen.len(), 5);
    let mut empty = Vec::new();
    merge_sorted(&mut empty, &[key(3)], &mut buffer);
    assert_eq!(empty, vec![key(3)]);
}

#[test]
fn a_toward_that_reached_a_moving_from_target_waits_for_the_grid() {
    use crate::sim::spaces::{Space, SpaceShape, SpacesPlugin, space_of};
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new().build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    SpacesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    declare(&mut world);
    // A room warming toward 20 and never there; a holder who feels it, its
    // warmth's target the felt temperature through a curve, 0.5 at 20.
    curve(&mut world, "felt_to_warmth", &[(0.0, 0.0), (40.0, 1.0)]);
    declare_more(
        &mut world,
        "a_hamlet",
        json!({
            "temperature": { "approach": { "target": "temperature_target", "rate": 0.5 } },
            "temperature_target": {},
            "felt": { "from": { "space": "temperature" } },
            "warmth_target": { "from": { "stat": "felt", "curve": "felt_to_warmth" } }
        }),
    );
    let room = world.spawn_with((
        Space::new(SpaceShape::Rect([0.0, 0.0, 64.0, 48.0])),
        stats(&[("temperature", 0.0), ("temperature_target", 20.0)]),
        Tags::new([] as [&str; 0]),
        SimState::new(),
    ));
    let entity = world.spawn_with((
        Transform::from_position(Vec2::new(10.0, 10.0)),
        stats(&[
            ("felt", 0.0),
            ("warmth_target", 0.0),
            ("warmth", 0.0),
            ("warmth_fall", 0.5),
        ]),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ));
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, entity), Some(room));
    // It samples the moving room on its grid: the first point at 15 minutes.
    let minute = 60_000;
    assert_eq!(state(&world, entity).next_event(), Some(15 * minute));
    // At 15 minutes the target reads 0.5 × (1 − e^-0.125), which warmth,
    // rising 0.5 an hour, reaches seven minutes on, at 22:03; the target
    // moves on at under half that rate.
    until(&mut world, &mut schedule, 28 * minute);
    let warmth = value(&world, entity, "warmth");
    assert!(warmth > 0.05, "warmth rose to its target ({warmth})");
    assert_eq!(
        state(&world, entity).next_event(),
        Some(30 * minute),
        "held at the target it reached until its grid's next point, now {}",
        now(&world)
    );
}

/// `stamina`, a plain stat the sim does not own, and `wind` derived from
/// it, whose band under 3 grants `state.winded` until 4.
fn declare_wind(world: &mut World) {
    declare_more(
        world,
        "wind",
        json!({
            "stamina": { "min": 0 },
            "max_stamina": {},
            "wind": { "from": { "stat": "stamina" }, "bands": [
                { "below": 3, "gap": 1, "grant": ["state.winded"] }
            ] }
        }),
    );
}

/// What a holder at `stamina` of 10, whose wind reads it, carries.
fn winds(stamina: f32) -> [(&'static str, f32); 3] {
    [
        ("stamina", stamina),
        ("max_stamina", 10.0),
        ("wind", stamina),
    ]
}

fn winded(world: &World, entity: Entity) -> bool {
    let tags = world.get::<Tags>(entity);
    tags.is_some_and(|tags| tags.has("state.winded"))
}

/// Sexton's step 8f: the fuel an effect burns is a plain stat, and a band
/// that reads it flips while the effect still burns.
#[test]
fn a_burn_flips_the_band_that_reads_its_fuel() {
    let (mut world, mut schedule) = rig();
    declare_wind(&mut world);
    let burn = json!({ "fuel": { "stat": "stamina", "rate": 6 } });
    effect(&mut world, "sprint", burn);
    let entity = holder(&mut world, &winds(5.0));
    step(&mut world, &mut schedule);
    let serial = apply(&mut world, entity, "sprint", 1.0);
    // A step's pass reads what the step before it left.
    let mut left = 5.0;
    for n in 0..40 {
        step(&mut world, &mut schedule);
        assert_eq!(winded(&world, entity), left < 3.0, "step {n}, at {left}");
        left = mirror(&world, entity, "stamina");
    }
    assert!(left < 2.0, "it burnt past the band: {left}");
    assert_eq!(serial_of(&world, entity, "sprint"), Some(serial), "burning");
}

/// Sexton's step 8f: a restore of a plain stat flips the band that reads
/// it, whether it lands at once or each period.
#[test]
fn a_restore_flips_the_band_that_reads_its_stat_as_it_lands() {
    let (mut world, mut schedule) = rig();
    declare_wind(&mut world);
    let entity = holder(&mut world, &winds(1.0));
    steps(&mut world, &mut schedule, 2);
    assert!(winded(&world, entity), "under its band from the start");
    let draught = Effect::new().with_restore("stamina", 6.0, "max_stamina");
    EffectRequest::new(entity, DataRef::inline(draught)).apply(&mut world);
    assert_eq!(mirror(&world, entity, "stamina"), 7.0);
    step(&mut world, &mut schedule);
    assert!(!winded(&world, entity), "at once");

    let stats = world.get_mut::<Stats>(entity).unwrap();
    stats.set_base("stamina", 1.0);
    changed(&mut world, entity);
    step(&mut world, &mut schedule);
    assert!(winded(&world, entity));
    let rest = Effect::new()
        .with_period(0.1)
        .with_restore("stamina", 1.0, "max_stamina");
    EffectRequest::new(entity, DataRef::inline(rest)).apply(&mut world);
    let mut left = 1.0;
    for n in 0..30 {
        step(&mut world, &mut schedule);
        assert_eq!(winded(&world, entity), left <= 4.0, "step {n}, at {left}");
        left = mirror(&world, entity, "stamina");
    }
    assert!(left >= 5.0, "past the gap: {left}");
}

/// Sexton's step 8f: a holder whose sim reads nothing of the fuel it burns
/// takes no mark, so a burn costs it no event, though the table holds a
/// stat, one it lacks, that reads the same fuel.
#[test]
fn a_burn_no_sim_event_reads_marks_nothing() {
    let (mut world, mut schedule) = rig();
    declare_wind(&mut world);
    let burn = json!({ "fuel": { "stat": "stamina", "rate": 6 } });
    effect(&mut world, "sprint", burn);
    let reads = holder(&mut world, &winds(9.0));
    let [stamina, max, _] = winds(9.0);
    let food = [("food", 1.0), ("food_rate", -0.5)];
    let lacks = holder(&mut world, &[stamina, max, food[0], food[1]]);
    step(&mut world, &mut schedule);
    for entity in [reads, lacks] {
        apply(&mut world, entity, "sprint", 1.0);
    }
    step(&mut world, &mut schedule);
    let last = |world: &World| [reads, lacks].map(|entity| last_event(state(world, entity)));
    let before = last(&world);
    for _ in 0..30 {
        step(&mut world, &mut schedule);
        assert_eq!(state(&world, lacks).pending, None);
    }
    let after = last(&world);
    let burnt = [reads, lacks].map(|entity| mirror(&world, entity, "stamina"));
    assert!(burnt[0] < 7.0 && burnt[0] == burnt[1], "{burnt:?}");
    assert!(
        after[0] > before[0],
        "each burn is an event of its reader's"
    );
    assert_eq!(after[1], before[1], "and none of the other's");
}

/// Sexton's step 8f: a band reads the fuel at one remove, through a line
/// counted per it, a primary, or from an occupant of the space that burns
/// it, and flips as one that reads it outright.
#[test]
fn a_burn_flips_a_band_that_reads_its_fuel_per_a_primary_or_from_a_space() {
    use crate::foundation::lines::Per;
    use crate::sim::spaces::{Space, SpaceShape, SpacesPlugin};
    let (mut world, mut schedule) = rig();
    SpacesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let band = json!([{ "below": 3, "gap": 1, "grant": ["state.winded"] }]);
    declare_more(
        &mut world,
        "removed",
        json!({
            "might": { "primary": true, "min": 0 },
            "vigour": {},
            "stride": { "from": { "stat": "vigour" }, "bands": band },
            "oil": { "min": 0 },
            "glow": { "from": { "space": "oil" }, "bands": band }
        }),
    );
    for (id, stat) in [("weaken", "might"), ("burning", "oil")] {
        let burn = json!({ "fuel": { "stat": stat, "rate": 6 } });
        effect(&mut world, id, burn);
    }
    let mut strong = stats(&[("might", 5.0), ("vigour", 0.0), ("stride", 5.0)]);
    let per = Per::new("might", 1.0);
    strong.add_line_per("vigour", "trait", Line::new(Modifier::Add(1.0)), per);
    let strong = world.spawn_with((strong, SimState::new()));
    let room = Space::new(SpaceShape::Rect([0.0, 0.0, 64.0, 64.0]));
    let room = world.spawn_with((room, stats(&[("oil", 5.0)]), SimState::new()));
    let guest = Transform::from_position(Vec2::splat(32.0));
    let guest = holder_with(&mut world, &[("glow", 5.0)], (guest,));
    steps(&mut world, &mut schedule, 2);
    apply(&mut world, strong, "weaken", 1.0);
    apply(&mut world, room, "burning", 1.0);
    let mut left = 5.0_f32;
    for n in 0..40 {
        step(&mut world, &mut schedule);
        let flipped = [strong, guest].map(|entity| winded(&world, entity));
        // His line counts whole steps of might, and a band holds at its level.
        let read = [(left + 1e-3).floor(), left];
        let wanted = read.map(|level| level <= 3.0);
        assert_eq!(flipped, wanted, "step {n}, at {left}");
        left = mirror(&world, strong, "might");
        assert_eq!(mirror(&world, room, "oil"), left);
    }
    assert!(left < 2.0, "they burnt past the band: {left}");
}

#[test]
fn a_periodic_restore_keeps_its_holders_sim_status_spans() {
    let (mut world, mut schedule) = rig();
    effect(
        &mut world,
        "fever",
        json!({ "intensity": { "max": 1, "rate": 0 }, "hours": 2,
                "bands": [{ "at": { "min": 0.5, "max": 1.0 } }] }),
    );
    declare_wind(&mut world);
    let [stamina, max, wind] = winds(1.0);
    let mana = [("mana", 0.25), ("mana_rate", 0.0), ("mana_max", 1.0)];
    let entity = holder(&mut world, &[mana[0], mana[1], mana[2], stamina, max, wind]);
    step(&mut world, &mut schedule);
    let serial = apply(&mut world, entity, "fever", 0.25);
    let applied = now(&world);
    let span = |world: &World| {
        state(world, entity)
            .status_of(serial)
            .map(|status| (status.end, status.drawn.clone()))
    };
    let before = span(&world).expect("the status's span");
    assert_eq!(before.0, applied + 2 * HOUR, "its hours");
    assert_eq!(before.1.len(), 1, "its band's level, drawn once");
    // A plain effect restoring the simulated mana each game second: one
    // period on, its restore has landed as a delta.
    let drip = Effect::new()
        .with_period(1.0)
        .with_restore("mana", 0.125, "mana_max");
    EffectRequest::new(entity, DataRef::inline(drip)).apply(&mut world);
    steps(&mut world, &mut schedule, 65);
    assert_eq!(value(&world, entity, "mana"), 0.375, "one restore landed");
    assert_eq!(
        span(&world),
        Some(before.clone()),
        "the sim status keeps its span, its end and its drawn level"
    );
    // Nor does one of the plain stamina, whose band's flip is an event of
    // its holder's (Sexton's step 8f).
    assert!(winded(&world, entity));
    let rest = Effect::new()
        .with_period(1.0)
        .with_restore("stamina", 5.0, "max_stamina");
    EffectRequest::new(entity, DataRef::inline(rest)).apply(&mut world);
    steps(&mut world, &mut schedule, 65);
    assert_eq!(mirror(&world, entity, "stamina"), 6.0, "one landed");
    assert!(!winded(&world, entity));
    assert_eq!(span(&world), Some(before), "and its spans stand");
}

#[test]
fn a_tag_a_band_and_an_effect_both_grant_stays_while_either_grants_it() {
    // Food's band below 0.3 and the effect `chill` grant one tag. Whether
    // the holder carries it once the first granter has gone and the second
    // still grants it, and once both have gone.
    let carried = |effect_first: bool| {
        let (mut world, mut schedule) = rig();
        declare_more(
            &mut world,
            "banded",
            json!({ "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [
                { "below": 0.3, "gap": 0.1, "grant": ["status.cold"] }
            ] } }),
        );
        effect(&mut world, "chill", json!({ "grant": ["status.cold"] }));
        // A meal: food rises past the band's gap.
        let meal = |world: &mut World, entity: Entity| {
            world.get_mut::<Stats>(entity).unwrap().add_modifier(
                "food_rate",
                "meal",
                Modifier::Add(3.0),
            );
            changed(world, entity);
        };
        let entity = holder(&mut world, &[("food", 0.4), ("food_rate", -1.0)]);
        step(&mut world, &mut schedule);
        let chill = DataRef::<Effect>::by_id("chill");
        if effect_first {
            EffectRequest::new(entity, chill.clone()).apply(&mut world);
        }
        // 0.3 at 0.1 h: the band entered.
        until(&mut world, &mut schedule, HOUR / 10 + 1_000);
        assert!(state(&world, entity).holds_band("food", 0));
        assert!(world.get::<Tags>(entity).unwrap().has("status.cold"));
        if effect_first {
            // The effect ends; the band holds.
            assert!(crate::end_effect(&mut world, entity, &chill));
            step(&mut world, &mut schedule);
            assert!(state(&world, entity).holds_band("food", 0));
        } else {
            // The effect applies, then food rises past the band's gap.
            EffectRequest::new(entity, chill.clone()).apply(&mut world);
            meal(&mut world, entity);
            until(&mut world, &mut schedule, HOUR / 4);
            assert!(!state(&world, entity).holds_band("food", 0));
            assert!(world.get::<Effects>(entity).unwrap().has("chill"));
        }
        let under_one = world.get::<Tags>(entity).unwrap().has("status.cold");
        // Then the second granter goes too.
        if effect_first {
            let from = now(&world);
            meal(&mut world, entity);
            until(&mut world, &mut schedule, from + HOUR / 4);
            assert!(!state(&world, entity).holds_band("food", 0));
        } else {
            assert!(crate::end_effect(&mut world, entity, &chill));
            step(&mut world, &mut schedule);
        }
        let under_none = world.get::<Tags>(entity).unwrap().has("status.cold");
        (under_one, under_none)
    };
    let (band_left, effect_ended) = (carried(false), carried(true));
    assert!(
        band_left.0 && effect_ended.0,
        "the tag stays while a granter holds it: carried after the band left under a live effect \
         {}, after the effect ended under a held band {}",
        band_left.0,
        effect_ended.0
    );
    assert!(
        !band_left.1 && !effect_ended.1,
        "the tag leaves with its last granter: carried after both went, the band first {}, the \
         effect first {}",
        band_left.1,
        effect_ended.1
    );
}

#[test]
fn a_derived_stats_band_flips_at_the_event_a_declared_line_takes_it_past_the_level() {
    let (mut world, mut schedule) = rig();
    // Pace carries a declared line reading the dynamic food; comfort is
    // derived from pace and banded above 0.5.
    declare_more(
        &mut world,
        "eased",
        json!({
            "pace": { "lines": [{ "modifier": { "add": { "from": "food" } } }] },
            "comfort": { "from": { "stat": "pace" }, "bands": [
                { "above": 0.5, "grant": ["status.cold"] }
            ] }
        }),
    );
    let entity = holder(
        &mut world,
        &[
            ("food", 0.0),
            ("food_rate", 1.0),
            ("pace", 0.0),
            ("comfort", 0.0),
        ],
    );
    step(&mut world, &mut schedule);
    assert_eq!(value(&world, entity, "comfort"), 0.0);
    assert!(!state(&world, entity).holds_band("comfort", 0));
    // Food reaches its max at 1 h, an event: pace's line reads it again
    // and comfort follows it to 1, past its band's level.
    until(&mut world, &mut schedule, HOUR + 2_000);
    assert_eq!(value(&world, entity, "comfort"), 1.0);
    assert!(
        state(&world, entity).holds_band("comfort", 0),
        "comfort at 1 holds its band above 0.5 from the event that moved it, or a millisecond \
         on (next event {:?})",
        state(&world, entity).next_event()
    );
}

#[test]
#[ignore = "known issue: an occupant ahead of its deferred space reads the space's old value"]
fn an_occupant_settled_ahead_of_its_deferred_space_ends_at_the_values_of_no_deferral() {
    use crate::sim::spaces::{Space, SpaceShape, SpacesPlugin, space_of};
    // A shack whose fuel runs out at 450 s, its temperature falling from 20
    // toward 0 from then; eight holders before it in save order, due at
    // that time too. Its occupant's chill rises by the felt temperature
    // under 20; an effect's tick settles it each step, and it has `events`
    // events of its own while a budget of one keeps the shack waiting: its
    // food's floor near 452.5 s, its mana's max near 455.5 s. Its chill at
    // 470 s.
    let chill = |budget: usize, events: usize| -> f64 {
        let mut world = World::new();
        world.insert_resource(Time::new());
        world.insert_resource(CommandBuffer::new());
        let mut schedule = Schedule::new();
        TagsPlugin::new().build(&mut schedule, &mut world);
        StatsPlugin::new().build(&mut schedule, &mut world);
        EffectsPlugin.build(&mut schedule, &mut world);
        SimPlugin::new()
            .with_budget(budget)
            .build(&mut schedule, &mut world);
        SpacesPlugin.build(&mut schedule, &mut world);
        schedule.resolve().unwrap();
        declare(&mut world);
        curve(&mut world, "felt_to_chill", &[(0.0, 3600.0), (20.0, 0.0)]);
        declare_more(
            &mut world,
            "a_shack",
            json!({
                "fuel": { "min": 0, "max": 1, "rate": "burn", "bands": [
                    { "below": 0, "lines": [
                        { "stat": "temperature_target", "modifier": { "add": -20 } }
                    ] }
                ] },
                "burn": {},
                "temperature": { "approach": { "target": "temperature_target", "rate": 360 } },
                "temperature_target": {},
                "felt": { "from": { "space": "temperature" } },
                "chill": { "rate": "chill_rate" },
                "chill_rate": { "from": { "stat": "felt", "curve": "felt_to_chill" } }
            }),
        );
        for _ in 0..8 {
            holder(&mut world, &[("food", 0.5), ("food_rate", -4.0)]);
        }
        let shack = world.spawn_with((
            Space::new(SpaceShape::Rect([0.0, 0.0, 64.0, 48.0])),
            stats(&[
                ("fuel", 0.5),
                ("burn", -4.0),
                ("temperature", 20.0),
                ("temperature_target", 20.0),
            ])
            .with_bounds("fuel", 0.0, 1.0),
            Tags::new([] as [&str; 0]),
            SimState::new(),
        ));
        let mut pairs = vec![
            ("felt", 20.0),
            ("chill", 0.0),
            ("chill_rate", 0.0),
            ("food", 4.0 * 452.5 / 3600.0),
            ("food_rate", -4.0),
        ];
        if events == 2 {
            pairs.extend([("mana", 1.0 - 4.0 * 455.5 / 3600.0), ("mana_rate", 4.0)]);
        }
        let occupant = world.spawn_with((
            Transform::from_position(Vec2::new(10.0, 10.0)),
            stats(&pairs),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(0.0),
        ));
        step(&mut world, &mut schedule);
        step(&mut world, &mut schedule);
        assert_eq!(space_of(&world, occupant), Some(shack));
        let ticking = Effect::new().with_period(1_000.0);
        EffectRequest::new(occupant, DataRef::inline(ticking)).apply(&mut world);
        until(&mut world, &mut schedule, 457_000);
        let last = state(&world, occupant)
            .span_of(StatId::of("chill"))
            .unwrap()
            .t0;
        assert!(last > 450_000, "the occupant's own events ran ({last})");
        assert_eq!(
            state(&world, shack).due().is_some_and(|due| due <= 450_000),
            budget == 1,
            "the shack waits on a budget of one"
        );
        until(&mut world, &mut schedule, 470_000);
        settle_all(&mut world);
        assert!(state(&world, shack).holds_band("fuel", 0));
        value(&world, occupant, "chill")
    };
    let (deferred, direct) = (chill(1, 1), chill(512, 1));
    assert!(
        (deferred - direct).abs() < 1e-9,
        "one event of its own inside the wait: chill {deferred} deferred, {direct} with no deferral"
    );
    let (deferred, direct) = (chill(1, 2), chill(512, 2));
    assert!(
        (deferred - direct).abs() < 1e-9,
        "two events of its own inside the wait: chill {deferred} deferred, {direct} with no \
         deferral"
    );
}

#[test]
fn add_delta_on_a_derived_stat_moves_it_or_answers_false() {
    let (mut world, mut schedule) = rig();
    declare_more(
        &mut world,
        "derived",
        json!({ "comfort": { "from": { "stat": "ease" } }, "ease": {} }),
    );
    let entity = holder(&mut world, &[("ease", 0.5), ("comfort", 0.0)]);
    step(&mut world, &mut schedule);
    assert_eq!(value(&world, entity, "comfort"), 0.5);
    let added = add_delta(&mut world, entity, "comfort", 5.0);
    let after = value(&world, entity, "comfort");
    assert!(
        !added || after != 0.5,
        "a delta on a derived stat moves it, or answers false and changes nothing: answered \
         {added}, comfort {after} (mirror {:?})",
        base(&world, entity, "comfort")
    );
}

/// Inserts the `stats` entry `late`: a need the tests' declarations lack.
fn declare_late(world: &mut World) {
    let list: StatBoundsList = serde_json::from_value(json!({
        "thirst": { "min": 0, "max": 1, "rate": "thirst_rate" },
        "thirst_rate": {}
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("late", list);
}

/// Whether the table keeps the registry's stamp.
fn kept_stamp(world: &World) -> bool {
    world.resource::<SimTable>().stamp.as_ref() == Some(world.resource::<DataRegistry>().stamp())
}

/// The rig with a hungry holder, after the step that builds the table.
fn built() -> (World, Schedule) {
    let (mut world, mut schedule) = rig();
    holder(&mut world, &[("food", 0.5), ("food_rate", -1.0)]);
    step(&mut world, &mut schedule);
    assert!(world.resource::<SimTable>().fingerprint.is_some());
    assert!(kept_stamp(&world), "built under the registry's stamp");
    (world, schedule)
}

#[test]
fn registry_stamp_a_declaration_added_after_a_step_rebuilds_the_table() {
    let (mut world, mut schedule) = built();
    let print = world.resource::<SimTable>().fingerprint;
    assert!(
        world
            .resource::<SimTable>()
            .find(StatId::of("thirst"))
            .is_none()
    );
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<SimTable>().fingerprint, print);
    declare_late(&mut world);
    assert!(!kept_stamp(&world), "the insert gave a fresh stamp");
    step(&mut world, &mut schedule);
    let table = world.resource::<SimTable>();
    assert_ne!(table.fingerprint, print);
    assert!(table.find(StatId::of("thirst")).is_some(), "the new need");
    assert!(kept_stamp(&world));
}

#[test]
fn registry_stamp_the_same_content_put_back_keeps_its_fingerprint() {
    let (mut world, mut schedule) = built();
    let print = world.resource::<SimTable>().fingerprint;
    let stats = world.resource::<SimTable>().stats.clone();
    // A kind registered and the same entry put back: each a fresh stamp,
    // neither a declaration changed.
    world.register_data_kind::<Vec<u8>>("bytes");
    assert!(!kept_stamp(&world));
    step(&mut world, &mut schedule);
    assert!(kept_stamp(&world));
    declare(&mut world);
    assert!(!kept_stamp(&world));
    step(&mut world, &mut schedule);
    let table = world.resource::<SimTable>();
    assert_eq!(table.fingerprint, print);
    assert_eq!(table.stats, stats);
    assert!(kept_stamp(&world), "kept under the new stamp");
}

#[test]
fn registry_stamp_a_replaced_registry_rebuilds() {
    let (mut world, mut schedule) = built();
    let print = world.resource::<SimTable>().fingerprint;
    // Another rig's registry: the same declarations, then one more need.
    let (mut same, _) = rig();
    world.insert_resource(same.remove_resource::<DataRegistry>().unwrap());
    assert!(!kept_stamp(&world));
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<SimTable>().fingerprint, print);
    assert!(kept_stamp(&world));
    let (mut more, _) = rig();
    declare_late(&mut more);
    world.insert_resource(more.remove_resource::<DataRegistry>().unwrap());
    step(&mut world, &mut schedule);
    let table = world.resource::<SimTable>();
    assert_ne!(table.fingerprint, print);
    assert!(table.find(StatId::of("thirst")).is_some());
    assert!(kept_stamp(&world));
}

/// The negative control: a table that is not the declarations' under the
/// registry's stamp, as a write that kept the stamp would leave it, fails
/// the early return's debug check.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "stale under the registry's stamp")]
fn registry_stamp_a_stale_table_under_its_stamp_fails_the_debug_check() {
    let (mut world, mut schedule) = built();
    world.resource_mut::<SimTable>().fingerprint = Some(0);
    step(&mut world, &mut schedule);
}

/// The event-scratch tests' World (redo 8.11, KP6), `first` and six more
/// holders: `first` whose food reaches its floor at 450 s, every other one
/// deriving `felt` from its warmth through a curve and `doubled` from
/// `felt`; three plain ones reaching the floor two steps later; two at
/// 450.7 s and 450.2 s; and one alone at 270 s. A sim status is applied
/// after the first step to the first holder and the seventh. `seed` sets
/// the warmths' targets, each reached past the run. On the reference pass
/// when `reference`, with a trace.
fn scratch_world(
    sim: &SimPlugin,
    seed: u64,
    first: usize,
    reference: bool,
) -> (World, Schedule, Vec<Entity>) {
    let (mut world, mut schedule) = rig_with(sim);
    if reference {
        world.insert_resource(ReferencePass);
    }
    world.insert_resource(EventTrace::default());
    curve(&mut world, "feel", &[(0.0, 0.0), (1.0, 10.0)]);
    declare_more(
        &mut world,
        "derived",
        json!({
            "felt": { "from": { "stat": "warmth", "curve": "feel" } },
            "doubled": { "from": { "stat": "felt" } }
        }),
    );
    effect(
        &mut world,
        "rising",
        json!({ "intensity": { "max": 1, "rate": 0.5 } }),
    );
    let mut draw = seed;
    let mut target = move || {
        draw = draw
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        0.5 + 0.5 * ((draw >> 40) as f32 / (1_u64 << 24) as f32)
    };
    let mut holders = Vec::new();
    for at in 0..first {
        let mut pairs = vec![("food", 0.5), ("food_rate", -4.0)];
        if at % 2 == 0 {
            pairs.extend([
                ("warmth", 0.0),
                ("warmth_target", target()),
                ("warmth_fall", 1.0),
                ("felt", 0.0),
                ("doubled", 0.0),
            ]);
        }
        holders.push(holder(&mut world, &pairs));
    }
    for _ in 0..3 {
        holders.push(holder(&mut world, &[("food", 0.5017), ("food_rate", -4.0)]));
    }
    // Two due inside one step, the later one first in save order: one pass
    // runs them in two rounds, by due time.
    for food in [0.50078, 0.50022] {
        holders.push(holder(&mut world, &[("food", food), ("food_rate", -4.0)]));
    }
    holders.push(holder(&mut world, &[("food", 0.3), ("food_rate", -4.0)]));
    step(&mut world, &mut schedule);
    for at in [0, 6] {
        apply(&mut world, holders[at], "rising", 0.25);
    }
    (world, schedule, holders)
}

/// A traced pass's backlog kind, from its `(backlog, overdue, budget)`: 1
/// smaller than the budget, 2 equal to it, 3 larger with none overdue, 4
/// more overdue than the budget with some not, 5 all overdue past the
/// budget; 0 for the rest.
fn backlog_kind(&(len, late, budget): &(usize, usize, usize)) -> usize {
    if late > budget {
        if late == len { 5 } else { 4 }
    } else if len > budget {
        if late == 0 { 3 } else { 0 }
    } else if len == budget {
        2
    } else {
        1
    }
}

/// Runs the scratch World and its reference twin to `end` and checks that
/// they ran the same events in the same order through the same passes, and
/// end in the same state; returns the passes' backlog kinds.
fn scratch_pair(sim: &SimPlugin, seed: u64, first: usize, end: u64) -> BTreeSet<usize> {
    let (mut kept, mut kept_schedule, kept_holders) = scratch_world(sim, seed, first, false);
    let (mut old, mut old_schedule, old_holders) = scratch_world(sim, seed, first, true);
    until(&mut kept, &mut kept_schedule, end);
    until(&mut old, &mut old_schedule, end);
    let (a, b) = (kept.resource::<EventTrace>(), old.resource::<EventTrace>());
    assert!(a.events.len() > kept_holders.len(), "the run ran events");
    assert_eq!(a.events, b.events, "the events and their order");
    assert_eq!(a.passes, b.passes, "the passes' backlogs");
    assert_eq!(kept_holders, old_holders);
    for &entity in &kept_holders {
        assert_eq!(state(&kept, entity), state(&old, entity));
        let bits: Vec<_> = state(&kept, entity).span_bits().collect();
        assert_eq!(bits, state(&old, entity).span_bits().collect::<Vec<_>>());
        assert_eq!(kept.get::<Stats>(entity), old.get::<Stats>(entity));
        let statuses = |world: &World| {
            world
                .get::<Effects>(entity)
                .map(|effects| {
                    effects
                        .instances()
                        .map(|instance| {
                            (instance.serial(), instance.effect().id().map(str::to_owned))
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        };
        assert_eq!(statuses(&kept), statuses(&old));
    }
    a.passes.iter().map(backlog_kind).collect()
}

#[test]
fn event_scratch_each_backlog_runs_the_reference_events_in_order_to_its_state() {
    let mut kinds = BTreeSet::new();
    for seed in [1, 2] {
        let tight = SimPlugin::new().with_budget(2).with_horizon(1);
        kinds.extend(scratch_pair(&tight, seed, 10, 460_000));
    }
    kinds.extend(scratch_pair(
        &SimPlugin::new().with_budget(10),
        3,
        10,
        460_000,
    ));
    // A round of eighty, past the workers' least, then rounds of fewer
    // from the solves it kept.
    kinds.extend(scratch_pair(&SimPlugin::new(), 4, 80, 460_000));
    for kind in 1..=5 {
        assert!(
            kinds.contains(&kind),
            "backlog kind {kind} not reached: {kinds:?}"
        );
    }
}

#[test]
fn event_scratch_no_two_due_holders_share_a_due_and_key() {
    // Holders due together, saved and unsaved, some despawned and others
    // spawned on their freed indices: the backlog's `(due, key)` pairs,
    // which the partition orders, are distinct, so its first `n` are one
    // set whatever order the partition leaves them in.
    let sim = SimPlugin::new().with_budget(2).with_horizon(4);
    let (mut world, mut schedule, holders) = scratch_world(&sim, 5, 10, false);
    for (at, &entity) in holders.iter().enumerate() {
        if at % 2 == 1 {
            tungsten_core::save::name(&mut world, entity, None, &format!("due_{at}")).unwrap();
        }
    }
    for &entity in holders.iter().skip(1).step_by(4) {
        world.despawn(entity);
    }
    let fresh: Vec<Entity> = (0..3)
        .map(|_| holder(&mut world, &[("food", 0.5), ("food_rate", -4.0)]))
        .collect();
    assert!(
        fresh
            .iter()
            .any(|entity| holders.iter().any(|old| old.id() == entity.id())),
        "a holder spawned on a freed index"
    );
    let mut shared = 0;
    while now(&world) < 460_000 {
        step(&mut world, &mut schedule);
        let at = now(&world);
        let order = order_of(&world);
        let due: Vec<(u64, (bool, u64))> = world
            .query::<(Entity, &SimState)>()
            .filter_map(|(entity, state)| {
                state
                    .due()
                    .filter(|&due| due <= at)
                    .map(|due| (due, order.key(entity)))
            })
            .collect();
        let pairs: BTreeSet<(u64, (bool, u64))> = due.iter().copied().collect();
        assert_eq!(pairs.len(), due.len(), "at {at}");
        let times: BTreeSet<u64> = due.iter().map(|&(due, _)| due).collect();
        shared += due.len() - times.len();
    }
    assert!(shared > 0, "holders waited due at one time");
}

#[test]
fn event_scratch_a_partition_at_the_budget_alone_fails_on_more_overdue_than_the_budget() {
    // The control: the selection leaves out the overdue holders past the
    // budget, and the check against the sort fails at the first backlog
    // holding more of them than the budget, the fourth kind; the kinds
    // before it pass.
    let sim = SimPlugin::new().with_budget(2).with_horizon(1);
    let (mut world, mut schedule, _) = scratch_world(&sim, 1, 10, false);
    world.insert_resource(PartitionAtBudget);
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        until(&mut world, &mut schedule, 460_000);
    }));
    let Err(panic) = run else {
        panic!("the partition at the budget alone passed the check");
    };
    let message = panic
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| panic.downcast_ref::<&str>().copied())
        .unwrap_or_default();
    assert!(
        message.contains("the pass's partition chose other holders than the sort"),
        "{message}"
    );
    let kinds: Vec<usize> = world
        .resource::<EventTrace>()
        .passes
        .iter()
        .map(backlog_kind)
        .collect();
    assert_eq!(kinds.last(), Some(&4), "{kinds:?}");
    assert!(
        kinds[..kinds.len() - 1].iter().all(|&kind| kind < 4),
        "{kinds:?}"
    );
    assert!(
        kinds.contains(&3),
        "a larger backlog passed first: {kinds:?}"
    );
}

/// The crossings the queue holds, as a reader without a cursor meets them:
/// those of the step just run, until the next step's flush.
fn crossings(world: &World) -> Vec<BandCrossed> {
    world
        .resource::<EventQueue<BandCrossed>>()
        .iter()
        .cloned()
        .collect()
}

/// A crossing's line on `stat` from `source`.
fn line(stat: &str, source: &str, modifier: Modifier) -> CrossingLine {
    CrossingLine {
        stat: stat.to_owned(),
        source: source.to_owned(),
        modifier,
    }
}

/// `stat`'s band `index`.
fn stat_band(stat: &str, index: usize) -> CrossedBand {
    CrossedBand::Stat {
        stat: stat.to_owned(),
        index,
    }
}

/// Food with a band below 0.3, held to 0.4, whose line is on its own rate,
/// and whose entry gives 0.75 mana; mana with a band at 0.9.
fn declare_banded(world: &mut World) {
    declare_more(
        world,
        "banded",
        json!({
            "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [
                { "below": 0.3, "gap": 0.1, "grant": ["status.cold"],
                  "lines": [{ "stat": "food_rate", "modifier": { "add": -1 } }],
                  "enter": [{ "delta": { "stat": "mana", "amount": 0.75 } }] }
            ] },
            "mana": { "min": 0, "max": 1, "rate": "mana_rate", "bands": [{ "above": 0.9 }] }
        }),
    );
}

#[test]
fn a_stat_bands_crossing_sends_one_event_with_its_time_and_lines() {
    let (mut world, mut schedule) = rig();
    world.register_event::<BandCrossed>();
    declare_banded(&mut world);
    let asleep = TagFilter::new().all(["status.asleep"]);
    let mut needs = stats(&[("food", 1.0), ("food_rate", -0.25)]);
    needs.add_modifier("food_rate", "trait:glutton", Modifier::Add(-0.25));
    needs.add_line(
        "food_rate",
        "trait:sleeper",
        Line::new(Modifier::Pct(-0.5)).while_holder(asleep),
    );
    let entity = world.spawn_with((needs, SimState::new()));
    step(&mut world, &mut schedule);
    // 0.3 at 1.4 h, at 0.5 an hour: nothing before the crossing's time.
    let enter = state(&world, entity).next_event().unwrap();
    assert!(enter.abs_diff(14 * HOUR / 10) <= 1, "{enter}");
    until(&mut world, &mut schedule, enter - 1_000);
    assert_eq!(crossings(&world), []);
    // One event at the crossing's own time, its motion's: the lines in
    // force on its rate, without the line its filter kept out and without
    // the band's own, which the crossing placed.
    until(&mut world, &mut schedule, enter);
    assert_eq!(
        crossings(&world),
        [BandCrossed {
            holder: entity,
            at: enter,
            band: stat_band("food", 0),
            entered: true,
            delta: None,
            lines: vec![line("food_rate", "trait:glutton", Modifier::Add(-0.25))],
            source: None,
        }]
    );
    assert_eq!(
        world.get::<Stats>(entity).unwrap().get("food_rate"),
        Some(-1.5),
        "the band's line holds"
    );
    // The queue's window moves on: nothing is sent again.
    steps(&mut world, &mut schedule, 2);
    assert_eq!(crossings(&world), []);
    // Fed, it rises and leaves past its gap: the band's line was in force
    // at that crossing, which took it away.
    world
        .get_mut::<Stats>(entity)
        .unwrap()
        .add_modifier("food_rate", "meal", Modifier::Add(2.0));
    changed(&mut world, entity);
    step(&mut world, &mut schedule);
    let leave = state(&world, entity).next_event().unwrap();
    until(&mut world, &mut schedule, leave);
    assert_eq!(
        crossings(&world),
        [BandCrossed {
            holder: entity,
            at: leave,
            band: stat_band("food", 0),
            entered: false,
            delta: None,
            lines: vec![
                line("food_rate", "trait:glutton", Modifier::Add(-0.25)),
                line("food_rate", "band:food:below", Modifier::Add(-1.0)),
                line("food_rate", "meal", Modifier::Add(2.0)),
            ],
            source: None,
        }]
    );
}

#[test]
fn a_sim_statuss_band_crossing_names_its_effect_and_serial() {
    let (mut world, mut schedule) = rig();
    world.register_event::<BandCrossed>();
    effect(
        &mut world,
        "glow",
        json!({ "intensity": { "max": 1, "rate": 0.6 }, "bands": [
            { "at": 0.5, "grant": ["status.cold"],
              "lines": [{ "stat": "status_rate", "modifier": { "pct": -0.5 } }] },
            { "at": 0.8, "grant": ["status.asleep"] }
        ] }),
    );
    let lamp = world.spawn_with((Transform::default(),));
    let mut needs = stats(&[("food", 1.0), ("food_rate", 0.0), ("status_rate", 1.0)]);
    needs.add_modifier("status_rate", "trait:feverish", Modifier::Pct(1.0));
    let entity = world.spawn_with((needs, SimState::new()));
    step(&mut world, &mut schedule);
    EffectRequest::new(entity, DataRef::by_id("glow"))
        .with_amount(0.2)
        .with_source(lamp)
        .apply(&mut world);
    let serial = serial_of(&world, entity, "glow").unwrap();
    let applied = now(&world);
    step(&mut world, &mut schedule);
    assert_eq!(crossings(&world), [], "under its first band");
    let band = |index: usize| CrossedBand::Status {
        effect: Some("glow".to_owned()),
        serial,
        index,
    };
    // 0.2 rising 1.2 an hour, its rate doubled by its holder's
    // `status_rate`: 0.5 a quarter hour on. Its lines are that stat's, the
    // band's own not among them.
    let first = state(&world, entity).next_event().unwrap();
    assert!(first.abs_diff(applied + HOUR / 4) <= 1, "{first}");
    until(&mut world, &mut schedule, first);
    let feverish = line("status_rate", "trait:feverish", Modifier::Pct(1.0));
    assert_eq!(
        crossings(&world),
        [BandCrossed {
            holder: entity,
            at: first,
            band: band(0),
            entered: true,
            delta: None,
            lines: vec![feverish.clone()],
            source: Some(lamp),
        }]
    );
    // The second band, the first's line now among those in force.
    let second = state(&world, entity).next_event().unwrap();
    until(&mut world, &mut schedule, second);
    let sent = crossings(&world);
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert_eq!(
        (sent[0].at, &sent[0].band, sent[0].entered),
        (second, &band(1), true)
    );
    let banded = line(
        "status_rate",
        &format!("effect#{serial}.band"),
        Modifier::Pct(-0.5),
    );
    assert_eq!(sent[0].lines, [feverish.clone(), banded]);
    // Its source gone and its intensity taken under both: each band left,
    // the highest first, at the change's time, no source on them. The
    // second band holds no line, and its entry took the first's away.
    world.despawn(lamp);
    steps(&mut world, &mut schedule, 2);
    let taken = now(&world);
    crate::damage::effects::consume(&mut world, entity, &DataRef::by_id("glow"), 0.5, 0);
    assert_eq!(crossings(&world), [], "sent by the next pass");
    step(&mut world, &mut schedule);
    let left: Vec<BandCrossed> = [1, 0]
        .into_iter()
        .map(|index| BandCrossed {
            holder: entity,
            at: taken,
            band: band(index),
            entered: false,
            delta: None,
            lines: vec![feverish.clone()],
            source: None,
        })
        .collect();
    assert_eq!(crossings(&world), left);
}

#[test]
fn a_crossing_at_a_delta_names_its_amount() {
    let (mut world, mut schedule) = rig();
    world.register_event::<BandCrossed>();
    declare_banded(&mut world);
    let entity = holder(
        &mut world,
        &[
            ("food", 0.5),
            ("food_rate", 0.0),
            ("mana", 0.25),
            ("mana_rate", 0.0),
        ],
    );
    step(&mut world, &mut schedule);
    // A delta from outside the pass takes food under 0.3, and the band's
    // entry gives mana 0.75, past 0.9: each crossing names the amount that
    // landed on its own stat at that event. They wait for the next pass.
    let taken = now(&world);
    assert!(add_delta(&mut world, entity, "food", -0.375));
    assert_eq!(crossings(&world), [], "sent by the next pass");
    assert_eq!(world.resource::<SimRuntime>().crossings.len(), 2);
    step(&mut world, &mut schedule);
    let sent = crossings(&world);
    let read: Vec<_> = sent
        .iter()
        .map(|crossed| (crossed.at, &crossed.band, crossed.entered, crossed.delta))
        .collect();
    assert_eq!(
        read,
        [
            (taken, &stat_band("food", 0), true, Some(-0.375)),
            (taken, &stat_band("mana", 0), true, Some(0.75)),
        ]
    );
    assert!(sent.iter().all(|crossed| crossed.lines.is_empty()));
    assert!(world.resource::<SimRuntime>().deltas.is_empty());
    // One delta takes mana back under its band; food stays where it is.
    let spent = now(&world);
    assert!(add_delta(&mut world, entity, "mana", -0.5));
    step(&mut world, &mut schedule);
    let sent = crossings(&world);
    let read: Vec<_> = sent
        .iter()
        .map(|crossed| (crossed.at, &crossed.band, crossed.entered, crossed.delta))
        .collect();
    assert_eq!(read, [(spent, &stat_band("mana", 0), false, Some(-0.5))]);
    // A band whose entry takes its own stat back out, in one event: each
    // crossing names the delta since the one before it, not their sum.
    declare_more(
        &mut world,
        "bounce",
        json!({ "grit": { "min": 10, "max": 100, "rate": "grit_rate", "bands": [
            { "above": 50, "enter": [{ "delta": { "stat": "grit", "amount": -30 } }] }
        ] } }),
    );
    let bouncer = holder(&mut world, &[("grit", 20.0), ("grit_rate", 0.0)]);
    step(&mut world, &mut schedule);
    let raised = now(&world);
    assert!(add_delta(&mut world, bouncer, "grit", 40.0));
    step(&mut world, &mut schedule);
    let sent = crossings(&world);
    let read: Vec<_> = sent
        .iter()
        .map(|crossed| (crossed.at, &crossed.band, crossed.entered, crossed.delta))
        .collect();
    assert_eq!(
        read,
        [
            (raised, &stat_band("grit", 0), true, Some(40.0)),
            (raised, &stat_band("grit", 0), false, Some(-30.0)),
        ]
    );
    assert_eq!(value(&world, bouncer, "grit"), 30.0);
    let runtime = world.resource::<SimRuntime>();
    assert!(runtime.deltas.is_empty() && runtime.delta_base == 0);
}

#[test]
fn an_ending_sim_status_leaves_its_held_bands_with_events() {
    let (mut world, mut schedule) = rig();
    world.register_event::<BandCrossed>();
    effect(
        &mut world,
        "glow",
        json!({ "intensity": { "max": 1, "rate": 0 }, "hours": 1,
                "bands": [{ "at": 0.5 }, { "at": 0.8 }] }),
    );
    let entity = holder(&mut world, &[("food", 1.0), ("food_rate", 0.0)]);
    step(&mut world, &mut schedule);
    let read = |world: &World| -> Vec<(u64, CrossedBand, bool)> {
        crossings(world)
            .into_iter()
            .map(|crossed| (crossed.at, crossed.band, crossed.entered))
            .collect()
    };
    let band = |serial: u64, index: usize| CrossedBand::Status {
        effect: Some("glow".to_owned()),
        serial,
        index,
    };
    // Applied past both levels: both entered at its application's event.
    let first = apply(&mut world, entity, "glow", 0.9);
    let applied = now(&world);
    step(&mut world, &mut schedule);
    assert_eq!(
        read(&world),
        [
            (applied, band(first, 0), true),
            (applied, band(first, 1), true)
        ]
    );
    // Its hour passes in the pass: each band it held is left at the end's
    // world time, the highest first.
    until(&mut world, &mut schedule, applied + HOUR);
    assert!(serial_of(&world, entity, "glow").is_none());
    assert_eq!(
        read(&world),
        [
            (applied + HOUR, band(first, 1), false),
            (applied + HOUR, band(first, 0), false)
        ]
    );
    // Ended from outside the pass: its band left at that time, sent by the
    // next pass.
    let second = apply(&mut world, entity, "glow", 0.6);
    step(&mut world, &mut schedule);
    steps(&mut world, &mut schedule, 3);
    let ended = now(&world);
    assert!(crate::damage::effects::end_effect_serial(
        &mut world, entity, second
    ));
    assert_eq!(read(&world), [], "sent by the next pass");
    step(&mut world, &mut schedule);
    assert_eq!(read(&world), [(ended, band(second, 0), false)]);
    // Ended under abstract mode's stamp, earlier than the holder's last
    // event: left at that event, so its crossings stay in time order.
    let third = apply(&mut world, entity, "glow", 0.6);
    let last = now(&world);
    step(&mut world, &mut schedule);
    steps(&mut world, &mut schedule, 3);
    stamped(&mut world, last - 5_000, |world| {
        crate::damage::effects::end_effect_serial(world, entity, third)
    });
    step(&mut world, &mut schedule);
    assert_eq!(read(&world), [(last, band(third, 0), false)]);
}

#[test]
fn nothing_is_built_without_the_event_registered() {
    let (mut world, mut schedule) = rig();
    declare_banded(&mut world);
    effect(
        &mut world,
        "glow",
        json!({ "intensity": { "max": 1, "rate": 0 }, "hours": 1, "bands": [{ "at": 0.5 }] }),
    );
    let entity = holder(
        &mut world,
        &[
            ("food", 0.5),
            ("food_rate", -0.5),
            ("mana", 0.25),
            ("mana_rate", 0.0),
        ],
    );
    step(&mut world, &mut schedule);
    // A stat's band by its motion and by a delta, a status's band entered
    // and left with its end: the bands flip, and nothing is built or kept.
    apply(&mut world, entity, "glow", 0.9);
    until(&mut world, &mut schedule, HOUR / 2);
    assert!(state(&world, entity).holds_band("food", 0));
    assert!(state(&world, entity).holds_band("mana", 0));
    assert!(add_delta(&mut world, entity, "mana", -0.5));
    until(&mut world, &mut schedule, HOUR + 2_000);
    assert!(serial_of(&world, entity, "glow").is_none());
    let runtime = world.resource::<SimRuntime>();
    assert_eq!(
        (runtime.crossings.capacity(), runtime.deltas.capacity()),
        (0, 0),
        "no crossing and no delta kept"
    );
    assert!(!world.has_resource::<EventQueue<BandCrossed>>());
}

#[test]
fn a_restore_clears_unsent_crossings() {
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Marker;

    let (mut world, mut schedule) = rig();
    world.register_event::<BandCrossed>();
    declare_banded(&mut world);
    let entity = holder(&mut world, &[("food", 0.5), ("food_rate", 0.0)]);
    save::name(&mut world, entity, None, "eater").unwrap();
    step(&mut world, &mut schedule);
    // A crossing built between passes waits for the next one.
    assert!(add_delta(&mut world, entity, "food", -0.375));
    assert_eq!(world.resource::<SimRuntime>().crossings.len(), 1);
    // A restore replaces the World it belonged to: it is dropped, and the
    // restored holder, its band held in its save, crosses nothing.
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Marker,)).unwrap();
    assert!(world.resource::<SimRuntime>().crossings.is_empty());
    assert!(state(&world, entity).holds_band("food", 0));
    steps(&mut world, &mut schedule, 2);
    assert_eq!(crossings(&world), []);
}

#[test]
fn a_cursor_reads_each_crossing_once_across_frames() {
    let (mut world, mut schedule) = rig();
    world.register_event::<BandCrossed>();
    declare_banded(&mut world);
    // Three holders whose food reaches 0.3 at 1 h, 1.25 h and 1.4 h.
    let holders: Vec<Entity> = [-0.7, -0.56, -0.5]
        .into_iter()
        .map(|rate| holder(&mut world, &[("food", 1.0), ("food_rate", rate)]))
        .collect();
    // Frames of two fixed steps, as the app runs them: the queues' step
    // view on for the steps, each step ended, the frame's flush last. A
    // reader after the pass in each step, one with a cursor and one
    // without.
    let mut cursor = EventCursor::<BandCrossed>::new();
    let mut by_cursor: Vec<(Entity, u64)> = Vec::new();
    let mut without = 0;
    while now(&world) < 3 * HOUR / 2 {
        world.set_fixed_event_view(true);
        for _ in 0..2 {
            world.resource_mut::<Time>().advance_frame(STEP);
            schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
            let queue = world.resource::<EventQueue<BandCrossed>>();
            by_cursor.extend(
                cursor
                    .read(queue)
                    .map(|crossed| (crossed.holder, crossed.at)),
            );
            without += queue.iter().count();
            world.end_fixed_step_events();
        }
        world.set_fixed_event_view(false);
        let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
        world.flush_reusing(&mut commands);
        world.insert_resource(commands);
        world.flush_events();
    }
    let read: Vec<Entity> = by_cursor.iter().map(|&(holder, _)| holder).collect();
    assert_eq!(read, holders, "each once, in the order they were sent");
    assert!(by_cursor.windows(2).all(|pair| pair[0].1 < pair[1].1));
    assert_eq!(
        without, 6,
        "a reader without a cursor reads each again in the next frame's first step"
    );
}
