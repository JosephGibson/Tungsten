use super::*;
use serde_json::json;
use tungsten_core::physics::PrevPosition;
use tungsten_core::{
    AssetRegistry, Bundle, ComponentRegistry, EventCursor, PrefabData, Schedule, Stage,
};

use crate::damage::effects::{Effect, Effects, EffectsPlugin};
use crate::damage::health::HealthPlugin;
use crate::foundation::stats::{Modifier, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::foundation::trace::KitTrace;
use crate::intent::sheet::SkillLine;
use crate::motion::knockback::Knockback;
use crate::motion::linear::LinearMotionPlugin;
use crate::overlap::hit::HitShape;
use crate::react::counters::{Counters, CountersPlugin};
use crate::react::cues::{CueAction, Cues, CuesPlugin};
use crate::{KIT_INTENT, KIT_MOVE};

const STEP: f32 = 1.0 / 60.0;

/// A World with time, a command buffer, a trace, the prefabs `bolt` (with
/// a `linear_motion`) and `puff` (without), and the plugins the abilities
/// read: tags, stats (`mana`), health, linear motion, effects, counters,
/// cues and abilities.
fn rig() -> (World, Schedule) {
    rig_with(|_, _| {})
}

/// [`rig`], with what `more` builds after its plugins.
fn rig_with(more: impl FnOnce(&mut Schedule, &mut World)) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags([
            "team.enemy",
            "team.player",
            "status.swift",
            "status.overheated",
        ])
        .build(&mut schedule, &mut world);
    StatsPlugin::new()
        .with_stat("mana", 0.0, 100.0)
        .build(&mut schedule, &mut world);
    HealthPlugin.build(&mut schedule, &mut world);
    LinearMotionPlugin.build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    CountersPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    more(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let mut prefabs = PrefabRegistry::new();
    let bolt: PrefabData = serde_json::from_value(json!({
        "tag": "bolt",
        "components": { "linear_motion": { "velocity": [100, 0] } }
    }))
    .unwrap();
    prefabs.insert("bolt".to_string(), bolt);
    let puff: PrefabData = serde_json::from_value(json!({ "tag": "puff" })).unwrap();
    prefabs.insert("puff".to_string(), puff);
    world.insert_resource(prefabs);
    (world, schedule)
}

/// One fixed step at the frame's `dt`, then the command flush that ends
/// the frame.
fn step(world: &mut World, schedule: &mut Schedule, dt: f32) {
    world.resource_mut::<Time>().advance_frame(dt);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    world.resource_mut::<Time>().leave_fixed_steps();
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

/// Inserts `ability` as the `abilities` entry `id`.
fn insert(world: &mut World, id: &str, ability: Ability) -> DataRef<Ability> {
    world.resource_mut::<DataRegistry>().insert(id, ability);
    DataRef::by_id(id)
}

/// An entity at `at` with `rest`.
fn at(world: &mut World, x: f32, y: f32, rest: impl Bundle) -> Entity {
    world.spawn_with(
        (
            Position(Vec2::new(x, y)),
            PrevPosition(Vec2::new(x, y)),
            Transform::from_position(Vec2::new(x, y)),
        )
            .with(rest),
    )
}

fn uses(world: &World) -> Vec<(Entity, String, Option<Entity>)> {
    world
        .resource::<EventQueue<AbilityUsed>>()
        .iter()
        .map(|event| (event.entity, event.name.clone(), event.target))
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

/// The entities tagged `bolt`, with their linear velocity.
fn bolts(world: &World) -> Vec<(Entity, Vec2)> {
    world
        .query::<(Entity, &tungsten_core::Tag, &LinearMotion)>()
        .filter(|(_, tag, _)| tag.name == "bolt")
        .map(|(entity, _, motion)| (entity, motion.velocity()))
        .collect()
}

fn mana(world: &World, entity: Entity) -> Option<f32> {
    world
        .get::<Stats>(entity)
        .and_then(|stats| stats.base("mana"))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn the_plugin_registers_its_kind_queue_and_system_in_the_intent_phase() {
    let (world, schedule) = rig();
    assert!(world.has_event::<AbilityUsed>());
    let data = world.resource::<DataRegistry>();
    assert_eq!(data.kind_of::<Ability>(), Some(ABILITIES));
    assert!(
        world
            .resource::<ComponentRegistry>()
            .names()
            .any(|n| n == ABILITIES)
    );
    let names: Vec<&str> = schedule.names(Stage::FixedUpdate).collect();
    let at = |name: &str| names.iter().position(|n| *n == name).unwrap();
    assert!(at(KIT_INTENT) < at(ABILITY_TICK) && at(ABILITY_TICK) < at(KIT_MOVE));
}

#[test]
fn each_trigger_form_fires_as_written() {
    let (mut world, mut schedule) = rig();
    let manual = insert(
        &mut world,
        "manual",
        Ability::new().with_payload(Payload::Hitbox(0.1)),
    );
    let pressed = insert(
        &mut world,
        "pressed",
        Ability::new()
            .with_trigger(Trigger::Action("attack".to_string()))
            .with_payload(Payload::Hitbox(0.1)),
    );
    let timed = insert(
        &mut world,
        "timed",
        Ability::new()
            .with_trigger(Trigger::Interval(3.0 * STEP))
            .with_payload(Payload::Hitbox(0.1)),
    );
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(manual).with(pressed).with(timed),
            Intent::default(),
        ),
    );
    let mut used = Vec::new();
    for i in 1..=7 {
        world
            .get_mut::<Intent>(hero)
            .unwrap()
            .set_slot("attack", i == 2, i == 2);
        steps(&mut world, &mut schedule, 1);
        used.extend(uses(&world).into_iter().map(|(_, name, _)| (i, name)));
    }
    assert_eq!(
        used,
        [
            (2, "pressed".to_string()),
            (3, "timed".to_string()),
            (6, "timed".to_string()),
        ],
        "manual never fires on its own, action on the press, interval every three steps"
    );
    assert_eq!(use_ability(&mut world, hero, "manual"), Used::Used);
    // A long frame fires an interval at most once.
    let before = uses(&world).len();
    step(&mut world, &mut schedule, 10.0 * STEP);
    assert_eq!(uses(&world).len() - before, 1);
    // A held slot that was not just pressed does nothing.
    world
        .get_mut::<Intent>(hero)
        .unwrap()
        .set_slot("attack", true, false);
    step(&mut world, &mut schedule, STEP);
    assert!(uses(&world).iter().all(|(_, name, _)| name != "pressed"));
}

#[test]
fn a_cost_is_refused_below_the_base_and_spent_from_it() {
    let (mut world, mut schedule) = rig();
    let bolt = insert(
        &mut world,
        "bolt",
        Ability::new()
            .with_cost("mana", 4.0)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let mage = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(bolt.clone()),
            Stats::new().with("mana", 10.0),
        ),
    );
    assert_eq!(use_ability(&mut world, mage, "bolt"), Used::Used);
    assert_eq!(use_ability(&mut world, mage, "bolt"), Used::Used);
    assert_eq!(mana(&world, mage), Some(2.0));
    assert_eq!(use_ability(&mut world, mage, "bolt"), Used::NoCost);
    assert_eq!(mana(&world, mage), Some(2.0), "nothing spent");
    let poor = at(&mut world, 0.0, 0.0, (Abilities::new().with(bolt),));
    assert_eq!(
        use_ability(&mut world, poor, "bolt"),
        Used::NoCost,
        "no stat at all"
    );
    steps(&mut world, &mut schedule, 1);
    assert_eq!(uses(&world).len(), 2);
}

#[test]
fn a_scaled_cost_spends_the_amount_times_the_users_stat() {
    let (mut world, _schedule) = rig();
    let bolt = insert(
        &mut world,
        "bolt",
        Ability::new()
            .with_cost("mana", 4.0)
            .with_cost_scale("spell_cost")
            .with_payload(Payload::Hitbox(0.1)),
    );
    let mage = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(bolt.clone()),
            Stats::new().with("mana", 10.0).with("spell_cost", 2.0),
        ),
    );
    let ability = world
        .resource::<DataRegistry>()
        .get::<Ability>("bolt")
        .unwrap()
        .clone();
    assert_eq!(ability.cost(), Some(("mana", 4.0)), "the data's amount");
    assert_eq!(ability.cost_scale(), Some("spell_cost"));
    assert_eq!(
        ability.cost_for(world.get::<Stats>(mage)),
        Some(("mana", 8.0))
    );
    assert_eq!(use_ability(&mut world, mage, "bolt"), Used::Used);
    assert_eq!(mana(&world, mage), Some(2.0), "twice the amount");
    // 1.9 times the amount is short of twice it.
    world
        .get_mut::<Stats>(mage)
        .unwrap()
        .set_base("mana", 4.0 * 1.9);
    assert_eq!(use_ability(&mut world, mage, "bolt"), Used::NoCost);
    assert!(close(mana(&world, mage).unwrap(), 7.6), "nothing spent");
    // A user without the scale stat pays the amount, and a negative scale
    // nothing.
    let plain = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(bolt.clone()),
            Stats::new().with("mana", 10.0),
        ),
    );
    assert_eq!(use_ability(&mut world, plain, "bolt"), Used::Used);
    assert_eq!(mana(&world, plain), Some(6.0));
    assert_eq!(ability.cost_for(None), Some(("mana", 4.0)));
    let odd = Stats::new().with("spell_cost", -1.0);
    assert_eq!(ability.cost_for(Some(&odd)), Some(("mana", 0.0)));
    // The data form, with and without the scale.
    let scaled: Ability = serde_json::from_value(json!({
        "cost": { "stat": "mana", "amount": 4, "scale": "spell_cost" },
        "payload": [{ "impulse": 1 }]
    }))
    .unwrap();
    assert_eq!(
        scaled,
        Ability::new()
            .with_cost("mana", 4.0)
            .with_cost_scale("spell_cost")
            .with_payload(Payload::Impulse(1.0))
    );
    let back = serde_json::to_value(&scaled).unwrap();
    assert_eq!(
        back["cost"],
        json!({ "stat": "mana", "amount": 4.0, "scale": "spell_cost" })
    );
    assert_eq!(serde_json::from_value::<Ability>(back).unwrap(), scaled);
    let unscaled = serde_json::to_value(
        Ability::new()
            .with_cost("mana", 4.0)
            .with_payload(Payload::Impulse(1.0)),
    )
    .unwrap();
    assert_eq!(unscaled["cost"], json!({ "stat": "mana", "amount": 4.0 }));
    assert_eq!(
        serde_json::from_value::<Ability>(unscaled)
            .unwrap()
            .cost_scale(),
        None
    );
    assert!(
        serde_json::from_value::<Ability>(json!({
            "cost": { "stat": "mana", "amount": 4, "scale": "Spell" },
            "payload": [{ "impulse": 1 }]
        }))
        .is_err()
    );
    assert!(
        std::panic::catch_unwind(|| Ability::new()
            .with_cost("mana", 1.0)
            .with_cost_scale("Spell"))
        .is_err()
    );
    assert!(std::panic::catch_unwind(|| Ability::new().with_cost_scale("spell_cost")).is_err());
}

#[test]
fn a_cooldown_counts_at_the_cooldown_rate() {
    let (mut world, mut schedule) = rig();
    let swing = insert(
        &mut world,
        "swing",
        Ability::new()
            .with_cooldown(6.0 * STEP)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let slow = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(swing.clone()),),
    );
    let fast = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(swing),
            Stats::new().with(Stats::COOLDOWN_RATE, 2.0),
        ),
    );
    assert_eq!(use_ability(&mut world, slow, "swing"), Used::Used);
    assert_eq!(use_ability(&mut world, fast, "swing"), Used::Used);
    assert_eq!(use_ability(&mut world, slow, "swing"), Used::NotReady);
    let mut ready_at = (None, None);
    for i in 1..=8 {
        steps(&mut world, &mut schedule, 1);
        let abilities = |entity| world.get::<Abilities>(entity).unwrap();
        if ready_at.0.is_none() && abilities(slow).ready("swing") {
            ready_at.0 = Some(i);
        }
        if ready_at.1.is_none() && abilities(fast).ready("swing") {
            ready_at.1 = Some(i);
        }
    }
    assert_eq!(ready_at, (Some(6), Some(3)), "half the steps at rate 2");
    assert!(close(
        world
            .get::<Abilities>(slow)
            .unwrap()
            .cooldown_left("swing")
            .unwrap(),
        0.0
    ));
}

#[test]
fn an_all_refill_waits_for_the_last_charge_spent_in_another_step() {
    let (mut world, mut schedule) = rig();
    let all = insert(
        &mut world,
        "all",
        Ability::new()
            .with_charges(3, 2.0 * STEP, true)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let hero = at(&mut world, 0.0, 0.0, (Abilities::new().with(all),));
    steps(&mut world, &mut schedule, 1);
    let charges = |world: &World| world.get::<Abilities>(hero).unwrap().charges("all");
    let mut seen = Vec::new();
    for _ in 0..3 {
        assert_eq!(use_ability(&mut world, hero, "all"), Used::Used);
        // Three steps between uses, longer than the two-step refill.
        for _ in 0..3 {
            steps(&mut world, &mut schedule, 1);
            seen.push(charges(&world));
        }
    }
    assert_eq!(
        seen,
        [
            Some(2),
            Some(2),
            Some(2),
            Some(1),
            Some(1),
            Some(1),
            Some(0),
            Some(3),
            Some(3),
        ],
        "none back while one is left; all back two steps after the last"
    );
}

#[test]
fn charges_are_spent_and_refilled_one_by_one_or_all_at_once() {
    let (mut world, mut schedule) = rig();
    let each = insert(
        &mut world,
        "each",
        Ability::new()
            .with_charges(3, 2.0 * STEP, false)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let all = insert(
        &mut world,
        "all",
        Ability::new()
            .with_charges(3, 2.0 * STEP, true)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(each).with(all),),
    );
    steps(&mut world, &mut schedule, 1);
    let charges = |world: &World, name: &str| world.get::<Abilities>(hero).unwrap().charges(name);
    assert_eq!(
        (charges(&world, "each"), charges(&world, "all")),
        (Some(3), Some(3))
    );
    for _ in 0..3 {
        assert_eq!(use_ability(&mut world, hero, "each"), Used::Used);
        assert_eq!(use_ability(&mut world, hero, "all"), Used::Used);
    }
    assert_eq!(use_ability(&mut world, hero, "each"), Used::NoCharge);
    assert_eq!(use_ability(&mut world, hero, "all"), Used::NoCharge);
    let mut seen = Vec::new();
    for _ in 0..6 {
        steps(&mut world, &mut schedule, 1);
        seen.push((charges(&world, "each"), charges(&world, "all")));
    }
    assert_eq!(
        seen,
        [
            (Some(0), Some(0)),
            (Some(1), Some(3)),
            (Some(1), Some(3)),
            (Some(2), Some(3)),
            (Some(2), Some(3)),
            (Some(3), Some(3)),
        ],
        "one back every two steps; all back together two steps after the last"
    );
    // A use with charges left starts the refill at once; a refill makes
    // it ready with every charge.
    assert_eq!(use_ability(&mut world, hero, "each"), Used::Used);
    steps(&mut world, &mut schedule, 2);
    assert_eq!(charges(&world, "each"), Some(3));
    use_ability(&mut world, hero, "each");
    assert!(world.get_mut::<Abilities>(hero).unwrap().refill("each"));
    assert!(!world.get_mut::<Abilities>(hero).unwrap().refill("nothing"));
    assert_eq!(
        charges(&world, "each"),
        None,
        "full, counted at the next tick"
    );
    assert!(world.get::<Abilities>(hero).unwrap().ready("each"));
    steps(&mut world, &mut schedule, 1);
    assert_eq!(charges(&world, "each"), Some(3));
}

#[test]
fn nearest_and_random_take_live_targets_only_and_random_repeats_under_a_seed() {
    let (mut world, mut schedule) = rig();
    let enemies = TagFilter::new().all(["team.enemy"]);
    let nearest = insert(
        &mut world,
        "nearest",
        Ability::new()
            .with_target(AbilityTarget::Nearest {
                filter: enemies.clone(),
                range: Some(200.0),
            })
            .with_payload(Payload::Spawn {
                prefab: "bolt".to_string(),
                speed: 100.0,
                offset: 0.0,
            })
            .with_cost("mana", 1.0),
    );
    let random = insert(
        &mut world,
        "random",
        Ability::new()
            .with_target(AbilityTarget::Random {
                filter: enemies,
                range: Some(200.0),
            })
            .with_payload(Payload::Effect(DataRef::inline(
                Effect::new()
                    .with_duration(1.0)
                    .with_grant(["status.swift"]),
            ))),
    );
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(nearest).with(random),
            Stats::new().with("mana", 10.0),
        ),
    );
    let corpse = at(
        &mut world,
        20.0,
        0.0,
        (Tags::new(["team.enemy"]), Health::new(1.0)),
    );
    crate::damage(&mut world, corpse, 5.0);
    let far = at(
        &mut world,
        0.0,
        60.0,
        (Tags::new(["team.enemy"]), Health::new(1.0)),
    );
    let out_of_range = at(&mut world, 500.0, 0.0, (Tags::new(["team.enemy"]),));
    assert_eq!(use_ability(&mut world, hero, "nearest"), Used::Used);
    steps(&mut world, &mut schedule, 1);
    let [(_, velocity)] = bolts(&world)[..] else {
        panic!("one bolt");
    };
    assert!(
        (velocity - Vec2::new(0.0, 100.0)).length() < 1e-4,
        "toward the live enemy, past the nearer corpse: {velocity}"
    );
    assert_eq!(uses(&world)[0].2, Some(far));
    assert_eq!(mana(&world, hero), Some(9.0));
    // No live target in range spends nothing.
    world.despawn(far);
    assert_eq!(use_ability(&mut world, hero, "nearest"), Used::NoTarget);
    assert_eq!(mana(&world, hero), Some(9.0));
    assert!(world.is_alive(out_of_range));
    // Random: the same seed picks the same targets.
    let mut picks = Vec::new();
    for seed in [7, 7, 8] {
        let (mut world, _) = rig();
        world.insert_resource(KitRng::seeded(seed));
        let hero = at(
            &mut world,
            0.0,
            0.0,
            (Abilities::new().with(DataRef::by_id("random")),),
        );
        insert(
            &mut world,
            "random",
            Ability::new()
                .with_target(AbilityTarget::Random {
                    filter: TagFilter::new().all(["team.enemy"]),
                    range: None,
                })
                .with_payload(Payload::Effect(DataRef::inline(
                    Effect::new().with_grant(["status.swift"]),
                ))),
        );
        let foes: Vec<Entity> = (0..5)
            .map(|i| {
                at(
                    &mut world,
                    i as f32 * 10.0,
                    0.0,
                    (Tags::new(["team.enemy"]),),
                )
            })
            .collect();
        let mut picked = Vec::new();
        for _ in 0..6 {
            assert_eq!(use_ability(&mut world, hero, "random"), Used::Used);
            let target = uses(&world).last().unwrap().2.unwrap();
            picked.push(foes.iter().position(|&foe| foe == target).unwrap());
        }
        picks.push(picked);
    }
    assert_eq!(picks[0], picks[1], "one seed, one stream");
    assert_ne!(picks[0], picks[2]);
    assert!(picks[0].iter().any(|&pick| pick != picks[0][0]), "a spread");
}

#[test]
fn aim_with_no_direction_spends_nothing_and_each_payload_lands() {
    let (mut world, mut schedule) = rig();
    let swift = DataRef::inline(
        Effect::new()
            .with_duration(1.0)
            .with_grant(["status.swift"]),
    );
    let volley = insert(
        &mut world,
        "volley",
        Ability::new()
            .with_target(AbilityTarget::Aim)
            .with_cost("mana", 1.0)
            .with_payload(Payload::Spawn {
                prefab: "bolt".to_string(),
                speed: 300.0,
                offset: 10.0,
            })
            .with_payload(Payload::Effect(swift))
            .with_payload(Payload::Impulse(50.0))
            .with_payload(Payload::Hitbox(0.5)),
    );
    let hero = at(
        &mut world,
        10.0,
        20.0,
        (
            Abilities::new().with(volley),
            Stats::new().with("mana", 5.0),
            Intent::default(),
            Knockback::new(0.2),
            Hitbox::new(HitShape::circle(4.0), 1.0),
        ),
    );
    assert_eq!(use_ability(&mut world, hero, "volley"), Used::NoTarget);
    assert_eq!(
        mana(&world, hero),
        Some(5.0),
        "nothing spent without a direction"
    );
    world
        .get_mut::<Intent>(hero)
        .unwrap()
        .set_aim(Some(Vec2::new(0.0, -2.0)));
    assert_eq!(use_ability(&mut world, hero, "volley"), Used::Used);
    assert_eq!(mana(&world, hero), Some(4.0));
    steps(&mut world, &mut schedule, 1);
    let [(bolt, velocity)] = bolts(&world)[..] else {
        panic!("one bolt");
    };
    assert!(
        (velocity - Vec2::new(0.0, -300.0)).length() < 1e-4,
        "{velocity}"
    );
    let spawned_at = world.get::<Transform>(bolt).unwrap().position;
    assert!(
        (spawned_at - Vec2::new(10.0, 10.0)).length() < 1.0,
        "at the point plus the offset along the aim: {spawned_at}"
    );
    assert!(
        world.get::<Effects>(hero).unwrap().instances().count() == 1,
        "the effect on the entity itself"
    );
    assert!(world.get::<Tags>(hero).unwrap().has("status.swift"));
    assert_eq!(
        world.get::<Knockback>(hero).unwrap().push(),
        Vec2::new(0.0, -50.0)
    );
    let hitbox = world.get::<Hitbox>(hero).unwrap();
    assert!(hitbox.is_armed() && hitbox.window() == Some(0.5));
    assert_eq!(uses(&world), [(hero, "volley".to_string(), None)]);
    // An Aim's direction serves too, and a missing hitbox or knockback is
    // traced, not fatal.
    let bare = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(DataRef::by_id("volley")),
            Stats::new().with("mana", 5.0),
            Aim::intent(),
            Intent::default(),
        ),
    );
    world
        .get_mut::<Intent>(bare)
        .unwrap()
        .set_aim(Some(Vec2::X));
    assert_eq!(
        use_ability(&mut world, bare, "volley"),
        Used::Used,
        "the intent's aim serves before the aim system runs"
    );
    assert_eq!(
        skipped(&world, bare),
        [("impulse", NO_KNOCKBACK), ("hitbox", NO_HITBOX)]
    );
}

#[test]
fn the_load_refuses_a_name_twice_a_speedy_spawn_without_motion_and_bad_values() {
    let (mut world, _) = rig();
    insert(
        &mut world,
        "wand",
        Ability::new().with_payload(Payload::Hitbox(0.1)),
    );
    let components = world.resource::<ComponentRegistry>();
    let check = |value: serde_json::Value| {
        components
            .check_in(ABILITIES, &value, &world)
            .map_err(|e| e.to_string())
    };
    assert!(check(json!(["wand", { "payload": [{ "impulse": 1 }] }])).is_ok());
    assert_eq!(
        check(json!(["wand", "wand"])).unwrap_err(),
        "component `abilities`: 1: `wand` is named twice"
    );
    assert_eq!(
        check(json!(["sword"])).unwrap_err(),
        "component `abilities`, field `0`: unknown abilities `sword`"
    );
    assert_eq!(
        check(json!([{ "payload": [{ "spawn": { "prefab": "puff", "speed": 10 } }] }]))
            .unwrap_err(),
        "component `abilities`, field `0.payload.0.spawn.prefab`: unknown prefab with a `linear_motion`, for a spawn with a speed `puff`"
    );
    assert!(check(json!([{ "payload": [{ "spawn": { "prefab": "puff" } }] }])).is_ok());
    assert!(
        check(json!([{ "payload": [{ "spawn": { "prefab": "bolt", "speed": 10 } }] }])).is_ok()
    );
    assert_eq!(
        check(json!([{ "payload": [{ "spawn": { "prefab": "ghost" } }] }])).unwrap_err(),
        "component `abilities`, field `0.payload.0.spawn.prefab`: unknown prefab `ghost`"
    );
    assert_eq!(
        check(json!([{ "payload": [{ "effect": "nope" }] }])).unwrap_err(),
        "component `abilities`, field `0.payload.0.effect`: unknown effects `nope`"
    );
    assert_eq!(
        check(json!([{ "target": { "nearest": { "all": ["team.ghost"] } }, "payload": [{ "impulse": 1 }] }])).unwrap_err(),
        "component `abilities`, field `0.target.nearest.all.0`: unknown tag `team.ghost`"
    );
    assert_eq!(
        check(json!([{ "target": { "random": { "any": ["team.enemy", "team.ghost"] } }, "payload": [{ "impulse": 1 }] }])).unwrap_err(),
        "component `abilities`, field `0.target.random.any.1`: unknown tag `team.ghost`"
    );
    for bad in [
        json!({ "payload": [] }),
        json!({}),
        json!({ "trigger": { "interval": 0 }, "payload": [{ "impulse": 1 }] }),
        json!({ "trigger": { "action": "Attack" }, "payload": [{ "impulse": 1 }] }),
        json!({ "trigger": { "action": "a", "interval": 1 }, "payload": [{ "impulse": 1 }] }),
        json!({ "cost": { "stat": "mana", "amount": -1 }, "payload": [{ "impulse": 1 }] }),
        json!({ "cooldown": -1, "payload": [{ "impulse": 1 }] }),
        json!({ "charges": { "max": 0, "refill": 1 }, "payload": [{ "impulse": 1 }] }),
        json!({ "charges": { "max": 1, "refill": 0 }, "payload": [{ "impulse": 1 }] }),
        json!({ "target": { "nearest": { "none": ["boss"] } }, "payload": [{ "impulse": 1 }] }),
        json!({ "target": { "nearest": { "all": ["a"], "range": 0 } }, "payload": [{ "impulse": 1 }] }),
        json!({ "payload": [{ "impulse": "far" }] }),
        json!({ "payload": [{ "hitbox": 0 }] }),
        json!({ "payload": [{ "spawn": { "prefab": "bolt", "speed": -1 } }] }),
        json!({ "payload": [{ "spawn": "bolt" }] }),
        json!({ "extra": 1, "payload": [{ "impulse": 1 }] }),
    ] {
        assert!(
            serde_json::from_value::<Ability>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    // A negative impulse is a recoil, pushed against the direction.
    let recoil: Ability =
        serde_json::from_value(json!({ "payload": [{ "impulse": -1 }] })).unwrap();
    assert_eq!(recoil.payload(), [Payload::Impulse(-1.0)]);
    let full: Ability = serde_json::from_value(json!({
        "trigger": { "action": "attack" },
        "cost": { "stat": "mana", "amount": 10 },
        "cooldown": 0.8,
        "charges": { "max": 6, "refill": 1.5, "all": true },
        "target": { "random": { "any": ["team.enemy"], "none": ["boss"], "range": 320 } },
        "payload": [
            { "spawn": { "prefab": "bolt", "speed": 420, "offset": 12 } },
            { "effect": "swift" },
            { "impulse": 600 },
            { "hitbox": 0.2 }
        ]
    }))
    .unwrap();
    assert_eq!(full.trigger(), &Trigger::Action("attack".to_string()));
    assert_eq!(full.cost(), Some(("mana", 10.0)));
    assert_eq!(full.charges(), Some((6, 1.5, true)));
    assert!(matches!(full.target(), AbilityTarget::Random { range: Some(r), .. } if *r == 320.0));
    let back = serde_json::to_value(&full).unwrap();
    assert_eq!(
        back["target"],
        json!({ "random": { "any": ["team.enemy"], "none": ["boss"], "range": 320.0 } })
    );
    assert_eq!(serde_json::from_value::<Ability>(back).unwrap(), full);
    assert_eq!(
        serde_json::to_value(Ability::new().with_payload(Payload::Impulse(1.0))).unwrap(),
        json!({
            "trigger": { "manual": {} }, "cost": null, "cooldown": 0.0, "charges": null,
            "target": { "self": {} }, "payload": [{ "impulse": 1.0 }]
        })
    );
    assert!(std::panic::catch_unwind(|| Ability::new().with_cooldown(-1.0)).is_err());
    assert!(std::panic::catch_unwind(|| Ability::new().with_charges(0, 1.0, false)).is_err());
    assert!(
        std::panic::catch_unwind(|| Ability::new().with_trigger(Trigger::Interval(0.0))).is_err()
    );
    assert!(
        std::panic::catch_unwind(|| Ability::new().with_payload(Payload::Hitbox(0.0))).is_err()
    );
    assert!(
        std::panic::catch_unwind(|| Ability::new().with_target(AbilityTarget::Nearest {
            filter: TagFilter::new().none(["boss"]),
            range: None,
        }))
        .is_err()
    );
}

#[test]
fn an_inline_ability_of_each_written_form_round_trips_through_its_data() {
    // Per case: the ability's data, a key its written form holds and that
    // key's value, as an inline ability in a save writes it.
    let impulse = json!([{ "impulse": 1 }]);
    let cases = [
        (
            "interval",
            json!({ "trigger": { "interval": 1.5 }, "payload": impulse }),
            "/trigger",
            json!({ "interval": 1.5 }),
        ),
        (
            "random",
            json!({ "target": { "random": { "any": ["team.enemy"], "range": 64 } }, "payload": impulse }),
            "/target",
            json!({ "random": { "any": ["team.enemy"], "range": 64.0 } }),
        ),
        (
            "aim",
            json!({ "target": { "aim": {} }, "payload": impulse }),
            "/target",
            json!({ "aim": {} }),
        ),
        (
            "nearest",
            json!({ "target": { "nearest": { "any": ["team.enemy"], "range": 64 } }, "payload": impulse }),
            "/target",
            json!({ "nearest": { "any": ["team.enemy"], "range": 64.0 } }),
        ),
        (
            "cone",
            json!({ "payload": [{ "cone": { "reach": 80, "half_angle": 30, "damage": 3, "tags": ["damage.cold"] } }] }),
            "/payload/0/cone/half_angle",
            json!(30.0),
        ),
        (
            "conduct",
            json!({
                "target": { "random": { "any": ["team.enemy"] } },
                "payload": [{ "conduct": { "damage": 5, "reach": 100, "jumps": 3, "receivers": { "all": ["conductive"] } } }]
            }),
            "/payload/0/conduct/jumps",
            json!(3),
        ),
        (
            "place",
            json!({ "payload": [{ "place": { "prefab": "puff", "range": 120 } }] }),
            "/payload/0/place",
            json!({ "prefab": "puff", "range": 120.0 }),
        ),
        (
            "centred lob",
            json!({ "payload": [{ "spawn": { "prefab": "puff", "offset": 4, "centred": true, "lob": { "speed": 400, "time": [0.25, 2] } } }] }),
            "/payload/0/spawn",
            json!({ "prefab": "puff", "speed": 0.0, "offset": 4.0, "centred": true, "lob": { "speed": 400.0, "time": [0.25, 2.0] } }),
        ),
    ];
    for (case, data, key, want) in cases {
        let ability: Ability = serde_json::from_value(data).unwrap();
        let written = serde_json::to_value(&ability).unwrap();
        assert_eq!(written.pointer(key), Some(&want), "{case}: {written}");
        assert_eq!(
            serde_json::from_value::<Ability>(written).unwrap(),
            ability,
            "{case}: read back the same"
        );
    }
}

#[test]
fn the_component_names_inline_entries_replaces_owned_names_and_saves_its_state() {
    let (mut world, mut schedule) = rig();
    let wand = insert(
        &mut world,
        "wand",
        Ability::new()
            .with_cooldown(1.0)
            .with_charges(2, 1.0, false)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let dash = Ability::new().with_payload(Payload::Hitbox(0.5));
    let mut abilities = Abilities::new()
        .with(wand.clone())
        .with(DataRef::inline(dash.clone()));
    assert_eq!(abilities.names().collect::<Vec<_>>(), ["wand", "#1"]);
    abilities.add(wand);
    assert_eq!(abilities.names().count(), 2, "an owned name is replaced");
    let hero = at(&mut world, 0.0, 0.0, (abilities,));
    assert_eq!(use_ability(&mut world, hero, "wand"), Used::Used);
    assert_eq!(use_ability(&mut world, hero, "#1"), Used::Used);
    assert_eq!(use_ability(&mut world, hero, "#2"), Used::NoAbility);
    steps(&mut world, &mut schedule, 1);
    let abilities = world.get::<Abilities>(hero).unwrap().clone();
    let saved = serde_json::to_value(&abilities).unwrap();
    assert_eq!(saved["entries"][0]["name"], "wand");
    assert_eq!(saved["entries"][0]["charges"], 1);
    assert!(close(
        saved["entries"][0]["cooldown_left"].as_f64().unwrap() as f32,
        1.0 - STEP
    ));
    assert_eq!(saved["entries"][1]["name"], "#1");
    assert_eq!(
        saved["entries"][1]["ability"]["payload"],
        json!([{ "hitbox": 0.5 }])
    );
    let read: Abilities = serde_json::from_value(saved).unwrap();
    assert_eq!(read, abilities);
    assert!(
        serde_json::from_value::<Abilities>(json!({ "entries": [
        { "name": "a", "ability": "wand" }, { "name": "a", "ability": "wand" }
    ] }))
        .is_err(),
        "twice"
    );
    assert!(
        serde_json::from_value::<Abilities>(json!({ "entries": [
        { "name": "a", "ability": "wand", "cooldown_left": -1 }
    ] }))
        .is_err()
    );
    let rows = abilities.inspect_rows();
    assert_eq!(rows.len(), 2);
    assert!(
        rows[0].1.starts_with("wand, 0.98 s, 1 charges"),
        "{}",
        rows[0].1
    );
    assert_eq!(rows[1].1, "#1, ready");
    // A scene list builds the same component.
    let components = world.resource::<ComponentRegistry>();
    assert!(
        components
            .check_in(
                ABILITIES,
                &json!(["wand", { "payload": [{ "impulse": 1 }] }]),
                &world
            )
            .is_ok()
    );
}

#[test]
fn the_ability_cue_action_uses_or_refills_the_subject_or_the_other() {
    let (mut world, mut schedule) = rig();
    insert(
        &mut world,
        "volley",
        Ability::new()
            .with_charges(2, 100.0, false)
            .with_payload(Payload::Hitbox(0.1)),
    );
    insert(
        &mut world,
        "swing",
        Ability::new()
            .with_cooldown(100.0)
            .with_payload(Payload::Hitbox(0.1)),
    );
    // A pickup refills its collector's volley; the collector's own cue
    // swings on `picked_up`'s... no: on `ability_used`, the counter counts.
    let ranger = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new()
                .with(DataRef::by_id("volley"))
                .with(DataRef::by_id("swing")),
            Cues::new().on("ability_used", [CueAction::counter_add("used", 1)]),
            Hitbox::new(HitShape::circle(4.0), 1.0),
        ),
    );
    steps(&mut world, &mut schedule, 1);
    use_ability(&mut world, ranger, "volley");
    use_ability(&mut world, ranger, "volley");
    assert_eq!(use_ability(&mut world, ranger, "volley"), Used::NoCharge);
    let ammo = at(
        &mut world,
        0.0,
        0.0,
        (Cues::new().on("cooldown_elapsed", [CueAction::ability("swing")]),),
    );
    // A game event with the ranger as the other refills, as a pickup's
    // `picked_up` would.
    let crate_ = at(
        &mut world,
        0.0,
        0.0,
        (Cues::new().on(
            "zone_entered",
            [
                CueAction::refill_ability("volley").for_other(),
                CueAction::ability("swing").for_other(),
            ],
        ),),
    );
    world.register_event::<crate::ZoneEntered>();
    world
        .resource_mut::<EventQueue<crate::ZoneEntered>>()
        .send(crate::ZoneEntered::new(crate_, ranger, Vec2::ZERO));
    world.register_event::<crate::CooldownElapsed>();
    world
        .resource_mut::<EventQueue<crate::CooldownElapsed>>()
        .send(crate::CooldownElapsed::new(ammo));
    let before = uses(&world).len();
    steps(&mut world, &mut schedule, 1);
    assert!(
        world.get::<Abilities>(ranger).unwrap().ready("volley"),
        "refilled by the other"
    );
    let after = uses(&world);
    assert_eq!(
        after.len() - before,
        1,
        "the ranger's swing by the crate; the ammo owns none"
    );
    assert_eq!(after.last().unwrap().0, ranger);
    assert_eq!(
        world.get::<Counters>(ranger).unwrap().get("used"),
        2,
        "the two volleys, read this step; the swing's use is counted next step"
    );
    steps(&mut world, &mut schedule, 1);
    assert_eq!(world.get::<Counters>(ranger).unwrap().get("used"), 3);
    assert!(skipped(&world, ammo).contains(&("ability", "the entity owns no such ability")));
    assert_eq!(use_ability(&mut world, ranger, "swing"), Used::NotReady);
    // The data forms and the load's checks.
    let components = world.resource::<ComponentRegistry>();
    let check = |value: serde_json::Value| {
        components
            .check_in("cues", &value, &world)
            .map_err(|e| e.to_string())
    };
    assert!(check(json!({ "picked_up": [{ "ability": { "name": "volley", "op": "refill", "target": "other" } }] })).is_ok());
    assert!(check(json!({ "killed": [{ "ability": "swing" }] })).is_ok());
    assert_eq!(
        check(
            json!({ "cooldown_elapsed": [{ "ability": { "name": "swing", "target": "other" } }] })
        )
        .unwrap_err(),
        "component `cues`, field `cooldown_elapsed.0.ability.target`: unknown cue event with an other entity `cooldown_elapsed`"
    );
    assert!(
        serde_json::from_value::<CueAction>(json!({ "ability": { "name": "x", "op": "fire" } }))
            .is_err()
    );
    assert!(serde_json::from_value::<CueAction>(json!({ "ability": { "op": "use" } })).is_err());
    assert_eq!(
        serde_json::from_value::<CueAction>(
            json!({ "ability": { "name": "volley", "op": "refill" } })
        )
        .unwrap(),
        CueAction::refill_ability("volley")
    );
}

// 7.10a: skills, their levels and lines, and the delivery a spawn carries.

#[test]
fn an_entry_takes_a_level_in_data_and_a_skilled_ability_round_trips() {
    let (mut world, _) = rig();
    let skilled = json!({
        "tags": ["status.swift"],
        "skill": { "bases": { "cost": 3 }, "lines": [{ "stat": "cost", "modifier": { "mul": 2 } }] },
        "payload": [{ "spawn": { "prefab": "puff" } }]
    });
    let ability: Ability = serde_json::from_value(skilled.clone()).unwrap();
    assert_eq!(ability.tags(), ["status.swift"]);
    assert_eq!(ability.skill().unwrap().cost(), Some(3.0));
    let back = serde_json::to_value(&ability).unwrap();
    assert_eq!(serde_json::from_value::<Ability>(back).unwrap(), ability);
    let plain = serde_json::to_value(Ability::new().with_payload(Payload::Impulse(1.0))).unwrap();
    assert!(
        plain.get("tags").is_none() && plain.get("skill").is_none(),
        "as before 7.10a"
    );
    world.resource_mut::<DataRegistry>().insert("zap", ability);
    let components = world.resource::<ComponentRegistry>();
    let check = |value: serde_json::Value| components.check_in(ABILITIES, &value, &world);
    assert!(check(json!([{ "id": "zap", "level": 10 }])).is_ok());
    for bad in [
        json!([{ "id": "zap", "level": 41 }]),
        json!([{ "id": "zap", "level": 0 }]),
        json!([{ "id": "zap", "level": 2, "spare": 1 }]),
        json!([{ "id": "zap", "level": 2 }, "zap"]),
    ] {
        assert!(check(bad.clone()).is_err(), "{bad}");
    }
    let prefab: PrefabData = serde_json::from_value(
        json!({ "components": { "abilities": [{ "id": "zap", "level": 10 }, "zap_b"] } }),
    )
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("zap_b", Ability::new().with_payload(Payload::Impulse(1.0)));
    world
        .resource_mut::<PrefabRegistry>()
        .insert("mage".to_string(), prefab);
    let mage = world.spawn_prefab("mage", [0.0, 0.0]).unwrap();
    let abilities = world.get::<Abilities>(mage).unwrap();
    assert_eq!(
        (
            abilities.level("zap"),
            abilities.level("zap_b"),
            abilities.level("nope")
        ),
        (Some(10), Some(1), None)
    );
}

#[test]
fn levels_and_placed_lines_save_with_the_abilities_and_leave_with_their_source() {
    let mut abilities = Abilities::new()
        .with(DataRef::by_id("zap"))
        .with_level("zap", 7);
    abilities.add_skill_lines(
        "zap",
        "support:twin",
        [SkillLine::added("damage.fire", 1.0, 2.0)],
    );
    abilities.add_lines("item:9", [SkillLine::pen("damage.fire", 0.1)]);
    let saved = serde_json::to_value(&abilities).unwrap();
    assert_eq!(saved["levels"], json!([["zap", 7]]));
    assert_eq!(saved["skill_lines"][0][1], json!("support:twin"));
    assert_eq!(saved["lines"][0][0], json!("item:9"));
    assert_eq!(
        serde_json::from_value::<Abilities>(saved).unwrap(),
        abilities
    );
    assert_eq!(abilities.remove_skill_lines("zap", "support:twin"), 1);
    assert_eq!(abilities.remove_lines("item:9"), 1);
    abilities.set_level("zap", 1);
    assert_eq!(
        serde_json::to_value(&abilities)
            .unwrap()
            .as_object()
            .unwrap()
            .len(),
        1,
        "only the entries again"
    );
}

// Redo 8.7, Step 4: supports linked to an entry.

#[test]
fn links_load_from_the_entry_and_refuse_an_unknown_support() {
    use crate::build::{Support, SupportsPlugin};

    let (mut world, mut schedule) = rig();
    world
        .resource_mut::<DataRegistry>()
        .insert("zap", Ability::new().with_payload(Payload::Impulse(1.0)));
    let linked = json!([{ "id": "zap", "supports": ["threefold", "ricochet"] }]);
    let check = |world: &World, value: &serde_json::Value| {
        world
            .resource::<ComponentRegistry>()
            .check_in(ABILITIES, value, world)
            .map_err(|error| error.to_string())
    };
    // Without the build's set no kind holds a support: the link fails.
    assert!(check(&world, &linked).unwrap_err().contains("0.supports.0"));
    SupportsPlugin.build(&mut schedule, &mut world);
    let data = world.resource_mut::<DataRegistry>();
    data.insert("threefold", Support::new());
    data.insert("ricochet", Support::new());
    assert!(check(&world, &linked).is_ok());
    assert!(
        check(
            &world,
            &json!([{ "id": "zap", "level": 3, "supports": [] }])
        )
        .is_ok()
    );
    let unknown = json!([{ "id": "zap", "supports": ["threefold", "nope"] }]);
    let error = check(&world, &unknown).unwrap_err();
    assert!(
        error.contains("0.supports.1") && error.contains("nope"),
        "{error}"
    );
    let nine = json!([{ "id": "zap", "supports": vec!["threefold"; 9] }]);
    assert!(check(&world, &nine).unwrap_err().contains("past 8"));
    let twice = json!([{ "id": "zap", "supports": ["threefold", "ricochet", "threefold"] }]);
    assert!(
        check(&world, &twice)
            .unwrap_err()
            .contains("supports.2: `threefold` is linked twice")
    );
    let prefab: PrefabData =
        serde_json::from_value(json!({ "components": { "abilities": linked } })).unwrap();
    world
        .resource_mut::<PrefabRegistry>()
        .insert("mage".to_string(), prefab);
    let mage = world.spawn_prefab("mage", [0.0, 0.0]).unwrap();
    let abilities = world.get::<Abilities>(mage).unwrap();
    assert_eq!(
        abilities.links("zap").collect::<Vec<_>>(),
        ["threefold", "ricochet"]
    );
    assert_eq!(abilities.level("zap"), Some(1), "no level written: 1");
}

#[test]
fn links_round_trip_their_save_and_a_save_without_keeps_its_bytes() {
    let mut abilities = Abilities::new()
        .with(DataRef::by_id("zap"))
        .with_level("zap", 7);
    let before = serde_json::to_string(&abilities).unwrap();
    abilities.link("zap", "threefold");
    abilities.link("zap", "ricochet");
    let saved = serde_json::to_value(&abilities).unwrap();
    assert_eq!(
        saved["links"],
        json!([["zap", "threefold"], ["zap", "ricochet"]])
    );
    let loaded = serde_json::from_value::<Abilities>(saved).unwrap();
    assert_eq!(loaded, abilities);
    assert_eq!(
        loaded.links("zap").collect::<Vec<_>>(),
        ["threefold", "ricochet"]
    );
    // Unlinked again, the save is the one before, byte for byte.
    assert!(abilities.unlink("zap", "threefold") && abilities.unlink("zap", "ricochet"));
    assert_eq!(serde_json::to_string(&abilities).unwrap(), before);
    assert!(!before.contains("links"));
}

#[test]
fn link_and_unlink_keep_link_order() {
    let mut abilities = Abilities::new()
        .with(DataRef::by_id("zap"))
        .with(DataRef::by_id("bolt"));
    for id in ["a", "b", "c"] {
        abilities.link("zap", id);
    }
    abilities.link("bolt", "b");
    assert!(abilities.unlink("zap", "b"));
    assert_eq!(abilities.links("zap").collect::<Vec<_>>(), ["a", "c"]);
    assert_eq!(abilities.links("bolt").collect::<Vec<_>>(), ["b"]);
    assert!(!abilities.unlink("zap", "b"), "linked once");
    assert!(!abilities.unlink("nope", "a"));
    abilities.link("zap", "b");
    assert_eq!(abilities.links("zap").collect::<Vec<_>>(), ["a", "c", "b"]);
    for (entry, id) in [("zap", "a"), ("zap", "c"), ("zap", "b"), ("bolt", "b")] {
        assert!(abilities.unlink(entry, id));
    }
    assert_eq!(abilities.links("zap").count(), 0);
    assert!(
        abilities.skills.is_none(),
        "the side box goes with the last link"
    );
}

#[test]
fn a_skills_spawn_carries_its_delivery_and_a_plain_one_none() {
    let (mut world, mut schedule) = rig();
    let skilled = Ability::new()
        .with_payload(Payload::Spawn {
            prefab: "puff".to_string(),
            speed: 0.0,
            offset: 0.0,
        })
        .with_skill(crate::Skill::new().with_damage("damage.fire", 3.0, 5.0));
    let plain = Ability::new().with_payload(Payload::Spawn {
        prefab: "bolt".to_string(),
        speed: 0.0,
        offset: 0.0,
    });
    let caster = world.spawn_with((
        Transform::from_position(Vec2::ZERO),
        Abilities::new()
            .with(DataRef::inline(skilled))
            .with(DataRef::inline(plain)),
    ));
    assert_eq!(use_ability(&mut world, caster, "#0"), Used::Used);
    assert_eq!(use_ability(&mut world, caster, "#1"), Used::Used);
    step(&mut world, &mut schedule, STEP);
    let carried: Vec<(String, Option<Entity>)> = world
        .query::<(&tungsten_core::Tag, Option<&crate::Delivery>)>()
        .map(|(tag, delivery)| (tag.name.clone(), delivery.and_then(crate::Delivery::holder)))
        .collect();
    assert!(
        carried.contains(&("puff".to_string(), Some(caster))),
        "{carried:?}"
    );
    assert!(carried.contains(&("bolt".to_string(), None)), "{carried:?}");
}

// 7.10c, Step 2: a held trigger, a direction and the refill.

#[test]
fn a_held_trigger_uses_each_cooldown_while_its_slot_is_held() {
    let (mut world, mut schedule) = rig();
    let smg = insert(
        &mut world,
        "smg",
        Ability::new()
            .with_trigger(Trigger::Held("fire".to_string()))
            .with_cooldown(6.0 * STEP)
            .with_payload(Payload::Hitbox(0.05)),
    );
    let burst = insert(
        &mut world,
        "burst",
        Ability::new()
            .with_trigger(Trigger::Held("burst".to_string()))
            .with_charges(2, 100.0, false)
            .with_payload(Payload::Hitbox(0.05)),
    );
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(smg).with(burst), Intent::default()),
    );
    let mut used = Vec::new();
    for i in 1..=40 {
        // Held from step 1 through step 30, pressed at the first.
        let intent = world.get_mut::<Intent>(hero).unwrap();
        intent.set_slot("fire", i <= 30, i == 1);
        intent.set_slot("burst", i <= 30, i == 1);
        steps(&mut world, &mut schedule, 1);
        used.extend(uses(&world).into_iter().map(|(_, name, _)| (i, name)));
    }
    let at_steps = |name: &str| -> Vec<usize> {
        used.iter()
            .filter(|(_, used)| used == name)
            .map(|&(i, _)| i)
            .collect()
    };
    assert_eq!(
        at_steps("smg"),
        [1, 7, 13, 19, 25],
        "a use each 0.1 s while held, none after the release"
    );
    assert_eq!(
        at_steps("burst"),
        [1, 2],
        "a use each step held until the charges run out"
    );
    // The data form.
    let held: Ability = serde_json::from_value(json!({
        "trigger": { "held": "fire" },
        "payload": [{ "hitbox": 0.1 }]
    }))
    .unwrap();
    assert_eq!(held.trigger(), &Trigger::Held("fire".to_string()));
    assert_eq!(
        serde_json::to_value(&held).unwrap()["trigger"],
        json!({ "held": "fire" })
    );
    assert!(
        serde_json::from_value::<Ability>(json!({
            "trigger": { "held": "Fire" },
            "payload": [{ "hitbox": 0.1 }]
        }))
        .is_err()
    );
}

#[test]
fn a_movement_direction_follows_the_intent_else_the_aim() {
    let (mut world, mut schedule) = rig();
    let bolt = || Payload::Spawn {
        prefab: "bolt".to_string(),
        speed: 100.0,
        offset: 0.0,
    };
    let dodge = insert(
        &mut world,
        "dodge",
        Ability::new()
            .with_direction(Direction::Movement)
            .with_payload(bolt())
            .with_payload(Payload::Impulse(50.0)),
    );
    let shot = insert(&mut world, "shot", Ability::new().with_payload(bolt()));
    let seek = insert(
        &mut world,
        "seek",
        Ability::new()
            .with_direction(Direction::Movement)
            .with_target(AbilityTarget::Nearest {
                filter: TagFilter::new().all(["team.enemy"]),
                range: None,
            })
            .with_payload(bolt()),
    );
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(dodge).with(shot).with(seek),
            Intent::default(),
            Knockback::new(0.2),
        ),
    );
    at(&mut world, 0.0, 50.0, (Tags::new(["team.enemy"]),));
    // Each use's new bolt's velocity.
    let fired = |world: &mut World, schedule: &mut Schedule, name: &str| -> Vec2 {
        let before: Vec<Entity> = bolts(world).iter().map(|&(bolt, _)| bolt).collect();
        assert_eq!(use_ability(world, hero, name), Used::Used, "{name}");
        steps(world, schedule, 1);
        bolts(world)
            .into_iter()
            .find(|(bolt, _)| !before.contains(bolt))
            .map(|(_, velocity)| velocity)
            .unwrap()
    };
    let near = |a: Vec2, b: Vec2| (a - b).length() < 1e-4;
    // Moving right while aiming up: the dodge goes right, the shot up.
    {
        let intent = world.get_mut::<Intent>(hero).unwrap();
        intent.set_movement(Vec2::X);
        intent.set_aim(Some(Vec2::NEG_Y));
    }
    let dodged = fired(&mut world, &mut schedule, "dodge");
    assert!(near(dodged, Vec2::new(100.0, 0.0)), "{dodged}");
    assert_eq!(
        world.get::<Knockback>(hero).unwrap().push(),
        Vec2::new(50.0, 0.0),
        "the impulse along the move stick"
    );
    let shot = fired(&mut world, &mut schedule, "shot");
    assert!(near(shot, Vec2::new(0.0, -100.0)), "{shot}");
    // A nearest target keeps the direction to its target.
    let sought = fired(&mut world, &mut schedule, "seek");
    assert!(near(sought, Vec2::new(0.0, 100.0)), "{sought}");
    // At rest the dodge takes the aim's direction.
    world
        .get_mut::<Intent>(hero)
        .unwrap()
        .set_movement(Vec2::ZERO);
    let still = fired(&mut world, &mut schedule, "dodge");
    assert!(near(still, Vec2::new(0.0, -100.0)), "{still}");
    // With neither, no direction: no use.
    world.get_mut::<Intent>(hero).unwrap().set_aim(None);
    assert_eq!(use_ability(&mut world, hero, "dodge"), Used::NoTarget);
    // The data form: `movement` written, `aim` left out.
    let dodge: Ability = serde_json::from_value(json!({
        "direction": "movement",
        "payload": [{ "impulse": 600 }]
    }))
    .unwrap();
    assert_eq!(dodge.direction(), Direction::Movement);
    assert_eq!(
        serde_json::to_value(&dodge).unwrap()["direction"],
        json!("movement")
    );
    let aimed = Ability::new().with_payload(Payload::Impulse(600.0));
    assert_eq!(aimed.direction(), Direction::Aim);
    assert!(
        serde_json::to_value(&aimed)
            .unwrap()
            .get("direction")
            .is_none()
    );
    assert!(
        serde_json::from_value::<Ability>(json!({
            "direction": "behind",
            "payload": [{ "impulse": 600 }]
        }))
        .is_err()
    );
}

#[test]
fn refill_left_reads_a_running_refill_alone() {
    let (mut world, mut schedule) = rig();
    let each = insert(
        &mut world,
        "each",
        Ability::new()
            .with_charges(3, 2.0 * STEP, false)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let all = insert(
        &mut world,
        "all",
        Ability::new()
            .with_charges(3, 2.0 * STEP, true)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let plain = insert(
        &mut world,
        "plain",
        Ability::new()
            .with_cooldown(1.0)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(each).with(all).with(plain),),
    );
    let refill =
        |world: &World, name: &str| world.get::<Abilities>(hero).unwrap().refill_left(name);
    assert_eq!(
        (refill(&world, "each"), refill(&world, "all")),
        (None, None),
        "full, not yet counted"
    );
    steps(&mut world, &mut schedule, 1);
    assert_eq!(
        (refill(&world, "each"), refill(&world, "all")),
        (None, None),
        "every charge"
    );
    // One spent: the one-at-a-time refill runs, a partial `all` magazine's
    // waits for its last charge.
    assert_eq!(use_ability(&mut world, hero, "each"), Used::Used);
    assert_eq!(use_ability(&mut world, hero, "all"), Used::Used);
    assert!(refill(&world, "each").is_some_and(|left| close(left, 2.0 * STEP)));
    assert_eq!(refill(&world, "all"), None, "charges left");
    steps(&mut world, &mut schedule, 1);
    assert!(refill(&world, "each").is_some_and(|left| close(left, STEP)));
    steps(&mut world, &mut schedule, 1);
    assert_eq!(refill(&world, "each"), None, "its charge back, full");
    // The magazine emptied: its refill runs from the last charge.
    assert_eq!(use_ability(&mut world, hero, "all"), Used::Used);
    assert_eq!(refill(&world, "all"), None, "one left");
    assert_eq!(use_ability(&mut world, hero, "all"), Used::Used);
    assert!(refill(&world, "all").is_some_and(|left| close(left, 2.0 * STEP)));
    steps(&mut world, &mut schedule, 1);
    assert!(refill(&world, "all").is_some_and(|left| close(left, STEP)));
    steps(&mut world, &mut schedule, 1);
    assert_eq!(refill(&world, "all"), None);
    assert_eq!(
        world.get::<Abilities>(hero).unwrap().charges("all"),
        Some(3)
    );
    // Without charges, or not owned: none.
    assert_eq!(use_ability(&mut world, hero, "plain"), Used::Used);
    assert_eq!(refill(&world, "plain"), None);
    assert_eq!(refill(&world, "sword"), None);
}

// 7.10c, Step 3: the ability cue events.

#[test]
fn a_refusal_carries_its_reason() {
    use crate::react::cues::KitCues;
    let (mut world, mut schedule) = rig();
    let hitbox = || Payload::Hitbox(0.1);
    let cool = insert(
        &mut world,
        "cool",
        Ability::new().with_cooldown(1.0).with_payload(hitbox()),
    );
    let spent = insert(
        &mut world,
        "spent",
        Ability::new()
            .with_charges(1, 100.0, false)
            .with_payload(hitbox()),
    );
    let dear = insert(
        &mut world,
        "dear",
        Ability::new()
            .with_cost("mana", 50.0)
            .with_payload(hitbox()),
    );
    let aimed = insert(
        &mut world,
        "aimed",
        Ability::new()
            .with_target(AbilityTarget::Aim)
            .with_payload(hitbox()),
    );
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new()
                .with(cool)
                .with(spent)
                .with(dear)
                .with(aimed),
            Stats::new().with("mana", 5.0),
            Cues::new().on(ABILITY_REFUSED, [CueAction::counter_add("refused", 1)]),
            Counters::new(),
        ),
    );
    for name in ["cool", "spent"] {
        assert_eq!(use_ability(&mut world, hero, name), Used::Used);
    }
    for (name, used) in [
        ("cool", Used::NotReady),
        ("spent", Used::NoCharge),
        ("dear", Used::NoCost),
        ("aimed", Used::NoTarget),
        ("sword", Used::NoAbility),
    ] {
        assert_eq!(use_ability(&mut world, hero, name), used, "{name}");
    }
    let abilities = world.get::<Abilities>(hero).unwrap();
    let pushed: Vec<(&str, Option<&str>, u8)> = world
        .resource::<KitCues>()
        .0
        .iter()
        .map(|cue| {
            (
                cue.event,
                abilities.name_at(usize::from(cue.entry)),
                cue.reason,
            )
        })
        .collect();
    assert_eq!(
        pushed,
        [
            (ABILITY_REFUSED, Some("cool"), 1),
            (ABILITY_REFUSED, Some("spent"), 2),
            (ABILITY_REFUSED, Some("dear"), 3),
            (ABILITY_REFUSED, Some("aimed"), 4),
        ],
        "each owned ability's refusal with its reason; none for a name it does not own"
    );
    steps(&mut world, &mut schedule, 1);
    assert_eq!(world.get::<Counters>(hero).unwrap().get("refused"), 4);
    assert!(
        world.resource::<KitCues>().0.is_empty(),
        "the cue system drained them"
    );
}

#[test]
fn an_entry_turns_ready_once_a_cooldown() {
    let (mut world, mut schedule) = rig();
    let hitbox = || Payload::Hitbox(0.1);
    let cool = insert(
        &mut world,
        "cool",
        Ability::new()
            .with_cooldown(3.0 * STEP)
            .with_payload(hitbox()),
    );
    let shot = insert(
        &mut world,
        "shot",
        Ability::new()
            .with_charges(1, 2.0 * STEP, false)
            .with_payload(hitbox()),
    );
    let free = insert(&mut world, "free", Ability::new().with_payload(hitbox()));
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(cool).with(shot).with(free),
            Cues::new().on(ABILITY_READY, [CueAction::counter_add("ready", 1)]),
            Counters::new(),
        ),
    );
    let ready = |world: &World| world.get::<Counters>(hero).unwrap().get("ready");
    steps(&mut world, &mut schedule, 5);
    assert_eq!(
        ready(&world),
        0,
        "an entry starts ready: a spawn sends none"
    );
    for name in ["cool", "shot", "free"] {
        assert_eq!(use_ability(&mut world, hero, name), Used::Used);
    }
    let mut seen = Vec::new();
    for _ in 0..6 {
        steps(&mut world, &mut schedule, 1);
        seen.push(ready(&world));
    }
    assert_eq!(
        seen,
        [0, 1, 2, 2, 2, 2],
        "the shot's charge back at step 2, the cooldown out at step 3; the free one never waits"
    );
    // A refill makes it ready at once, which no counting sees.
    assert_eq!(use_ability(&mut world, hero, "cool"), Used::Used);
    assert!(world.get_mut::<Abilities>(hero).unwrap().refill("cool"));
    steps(&mut world, &mut schedule, 4);
    assert_eq!(ready(&world), 2);
}

#[test]
fn an_ability_sends_its_ready_event() {
    let (mut world, mut schedule) = rig();
    let hitbox = || Payload::Hitbox(0.1);
    let cool = insert(
        &mut world,
        "cool",
        Ability::new().with_cooldown(0.5).with_payload(hitbox()),
    );
    let shot = insert(
        &mut world,
        "shot",
        Ability::new()
            .with_charges(1, 2.0 * STEP, false)
            .with_payload(hitbox()),
    );
    let free = insert(&mut world, "free", Ability::new().with_payload(hitbox()));
    let quiet = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(cool.clone()).with(shot).with(free),),
    );
    let named = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(cool),
            Cues::new().on(ABILITY_READY, [CueAction::counter_add("ready", 1)]),
            Counters::new(),
        ),
    );
    let mut cursor = EventCursor::<AbilityReady>::new();
    let mut read = |world: &World| -> Vec<(Entity, String)> {
        cursor
            .read(world.resource::<EventQueue<AbilityReady>>())
            .map(|ready| (ready.entity, ready.name.clone()))
            .collect()
    };
    steps(&mut world, &mut schedule, 5);
    assert!(
        read(&world).is_empty(),
        "an entry starts ready: a spawn sends none"
    );
    for name in ["cool", "shot", "free"] {
        assert_eq!(use_ability(&mut world, quiet, name), Used::Used);
    }
    assert_eq!(use_ability(&mut world, named, "cool"), Used::Used);
    let mut seen = Vec::new();
    for step in 1..=32 {
        steps(&mut world, &mut schedule, 1);
        seen.extend(
            read(&world)
                .into_iter()
                .map(|(entity, name)| (step, entity, name)),
        );
    }
    assert_eq!(
        seen,
        [
            (2, quiet, "shot".to_string()),
            (30, quiet, "cool".to_string()),
            (30, named, "cool".to_string()),
        ],
        "the charge back from none at step 2 and the 0.5 s cooldown's end at step 30, \
         each once, with no cue naming `ability_ready` on `quiet`; `free` never waits"
    );
    assert_eq!(
        world.get::<Counters>(named).unwrap().get("ready"),
        1,
        "a named cue still fires beside the event"
    );
    steps(&mut world, &mut schedule, 2);
    assert!(read(&world).is_empty(), "each event read once");
}

#[test]
fn a_held_trigger_cues_its_hold_and_release() {
    let (mut world, mut schedule) = rig();
    let run = insert(
        &mut world,
        "run",
        Ability::new()
            .with_trigger(Trigger::Held("run".to_string()))
            .with_payload(Payload::Hitbox(0.05)),
    );
    let dash = insert(
        &mut world,
        "dash",
        Ability::new()
            .with_trigger(Trigger::Action("run".to_string()))
            .with_payload(Payload::Hitbox(0.05)),
    );
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(run).with(dash),
            Intent::default(),
            Cues::new()
                .on(ABILITY_HELD, [CueAction::counter_add("held", 1)])
                .on(ABILITY_RELEASED, [CueAction::counter_add("released", 1)]),
            Counters::new(),
        ),
    );
    let counts = |world: &World| {
        let counters = world.get::<Counters>(hero).unwrap();
        (counters.get("held"), counters.get("released"))
    };
    let mut seen = Vec::new();
    for i in 1..=7 {
        world
            .get_mut::<Intent>(hero)
            .unwrap()
            .set_slot("run", (2..=4).contains(&i), i == 2);
        steps(&mut world, &mut schedule, 1);
        seen.push(counts(&world));
    }
    assert_eq!(
        seen,
        [(0, 0), (1, 0), (1, 0), (1, 0), (1, 1), (1, 1), (1, 1)],
        "down at step 2 and up at step 5, once each; the action trigger on the slot cues no hold"
    );
    // The flag is unsaved, so a load sees a held slot's hold begin again.
    world
        .get_mut::<Intent>(hero)
        .unwrap()
        .set_slot("run", true, true);
    steps(&mut world, &mut schedule, 1);
    assert_eq!(counts(&world), (2, 1));
    let saved = serde_json::to_value(world.get::<Abilities>(hero).unwrap()).unwrap();
    assert!(!saved.to_string().contains("held"), "{saved}");
    *world.get_mut::<Abilities>(hero).unwrap() = serde_json::from_value(saved).unwrap();
    world
        .get_mut::<Intent>(hero)
        .unwrap()
        .set_slot("run", true, false);
    steps(&mut world, &mut schedule, 1);
    assert_eq!(counts(&world), (3, 1));
}

// Sexton's step 8f: a held trigger that asks its holder to move.

/// A holder at `speed` px/s along x of `run`, which its slot of the same
/// name fires while it goes.
fn runner(world: &mut World, speed: f32, run: Ability) -> Entity {
    let run = run.with_trigger(Trigger::HeldMoving("run".to_string()));
    let run = insert(world, "run", run);
    let moves = Velocity(Vec2::new(speed, 0.0));
    let abilities = Abilities::new().with(run);
    at(world, 0.0, 0.0, (abilities, Intent::default(), moves))
}

/// Something a use does that no test here looks at.
fn armed() -> Ability {
    Ability::new().with_payload(Payload::Hitbox(0.05))
}

fn intend(world: &mut World, entity: Entity, movement: Vec2, held: bool, pressed: bool) {
    let intent = world.get_mut::<Intent>(entity).unwrap();
    intent.set_movement(movement);
    intent.set_slot("run", held, pressed);
}

#[test]
fn a_held_moving_trigger_fires_while_its_holder_goes() {
    let (mut world, mut schedule) = rig();
    let hero = runner(&mut world, 90.0, armed());
    let mut fired = Vec::new();
    for i in 1..=8 {
        // Down from step 2 through step 6; it walks until step 4.
        let movement = if i <= 4 { Vec2::X } else { Vec2::ZERO };
        intend(&mut world, hero, movement, (2..=6).contains(&i), i == 2);
        steps(&mut world, &mut schedule, 1);
        fired.extend((!uses(&world).is_empty()).then_some(i));
    }
    assert_eq!(fired, [2, 3, 4], "each step it goes with its slot down");

    // Moved with no `Velocity`, it has nothing to stop it: it goes as it
    // means to.
    world.remove_component::<Velocity>(hero);
    for (movement, count) in [(Vec2::ZERO, 0), (Vec2::X, 1)] {
        intend(&mut world, hero, movement, true, false);
        steps(&mut world, &mut schedule, 1);
        assert_eq!(uses(&world).len(), count, "{movement}, no velocity");
    }

    // The data form, which a weapon that charges or spins up refuses.
    let form = json!({ "held_moving": "run" });
    let payload = json!([{ "hitbox": 0.1 }]);
    let read: Ability =
        serde_json::from_value(json!({ "trigger": form, "payload": payload })).unwrap();
    assert_eq!(read.trigger(), &Trigger::HeldMoving("run".to_string()));
    assert_eq!(serde_json::to_value(&read).unwrap()["trigger"], form);
    let charge = json!([{ "after": 0.2, "payload": payload }]);
    for (data, why) in [
        (
            json!({ "trigger": { "held_moving": "Run" }, "payload": payload }),
            "held_moving: `Run` is not a slot name",
        ),
        (
            json!({ "trigger": form, "payload": payload, "weapon": { "spin_up": 0.2 } }),
            "a spin-up holds a `held` trigger's first use",
        ),
        (
            json!({ "trigger": form, "weapon": { "charge": charge } }),
            "a charge waits for a `held` trigger's release",
        ),
    ] {
        let error = serde_json::from_value::<Ability>(data)
            .unwrap_err()
            .to_string();
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn a_held_moving_trigger_follows_an_on_navigator() {
    use crate::nav::navigator::{NavGoal, Navigator};
    let (mut world, mut schedule) = rig();
    let hero = runner(&mut world, 90.0, armed());
    intend(&mut world, hero, Vec2::ZERO, true, true);
    world.insert(hero, Navigator::new(NavGoal::point(Vec2::new(500.0, 0.0))));
    let mut fired = Vec::new();
    // On, on with its path stalled, then off.
    for (on, speed) in [(true, 90.0), (true, 0.0), (false, 90.0)] {
        world.get_mut::<Navigator>(hero).unwrap().set_on(on);
        world.insert(hero, Velocity(Vec2::new(speed, 0.0)));
        steps(&mut world, &mut schedule, 1);
        fired.push(uses(&world).len());
    }
    assert_eq!(fired, [1, 0, 0]);

    // There, its navigator still on, a push moves it and it does not go.
    let mut there = serde_json::to_value(world.get::<Navigator>(hero).unwrap()).unwrap();
    there["on"] = json!(true);
    there["arrived"] = json!(true);
    let there: Navigator = serde_json::from_value(there).unwrap();
    assert!(there.is_on() && there.arrived());
    world.insert(hero, there);
    steps(&mut world, &mut schedule, 1);
    assert_eq!(uses(&world).len(), 0, "pushed off its goal");
}

/// A step it does not go is no use and no refusal, though it could not pay
/// for one: standing, leaning on a wall, falling down one, slower than an
/// animator's walk, or carried along without meaning to go.
#[test]
fn a_held_moving_trigger_at_rest_or_at_a_wall_tries_nothing() {
    let (mut world, mut schedule) = rig();
    world.register_event::<AbilityRefused>();
    let mut cursor = EventCursor::new();
    let hero = runner(&mut world, 0.0, armed().with_cost("mana", 1.0));
    for (movement, speed, tried) in [
        (Vec2::ZERO, 0.0, 0),
        (Vec2::X, 0.0, 0),
        (Vec2::X, 9.9, 0),
        (Vec2::ZERO, 90.0, 0),
        (Vec2::X, 10.0, 1),
    ] {
        intend(&mut world, hero, movement, true, false);
        world.insert(hero, Velocity(Vec2::new(speed, 0.0)));
        steps(&mut world, &mut schedule, 1);
        let refused = refusals(&world, &mut cursor);
        assert_eq!(refused.len(), tried, "{movement} at {speed}");
        assert!(uses(&world).is_empty(), "it has no mana");
    }
    // A platformer in the air goes across alone.
    world.insert(hero, PlatformerController::new(560.0, 1280.0));
    for (across, tried) in [(0.0, 0), (-90.0, 1)] {
        world.insert(hero, Velocity(Vec2::new(across, 300.0)));
        steps(&mut world, &mut schedule, 1);
        let refused = refusals(&world, &mut cursor);
        assert_eq!(refused.len(), tried, "falling, {across} across");
    }
}

/// Its slot is down while held or pressed, so a tap let go between two
/// steps, or inside a hit stop, runs once where a plain `held` drops it.
#[test]
fn a_tap_on_a_held_moving_trigger_fires_once() {
    use crate::lifecycle::hit_stop::{HitStopPlugin, hit_stop};
    use tungsten_core::{ActionMap, Binding, InputState, KeyCode};

    use crate::intent::action_input::{ActionInput, ActionInputPlugin};
    let (mut world, mut schedule) = rig_with(|schedule, world| {
        let mut actions = ActionMap::new();
        for (action, code) in [
            ("left", KeyCode::ArrowLeft),
            ("right", KeyCode::ArrowRight),
            ("run", KeyCode::ShiftLeft),
        ] {
            actions.replace_bindings(action, vec![Binding::Key { code }]);
        }
        world.insert_resource(actions);
        world.insert_resource(InputState::new());
        HitStopPlugin.build(schedule, world);
        ActionInputPlugin.build(schedule, world);
    });
    let hero = runner(&mut world, 90.0, armed());
    let held = armed().with_trigger(Trigger::Held("run".to_string()));
    let held = insert(&mut world, "held", held);
    world.get_mut::<Abilities>(hero).unwrap().add(held);
    let input = ActionInput::new("left", "right").with_slot("run", "run");
    world.insert(hero, input);
    let frame = |world: &mut World, act: &dyn Fn(&mut InputState)| {
        let input = world.resource_mut::<InputState>();
        input.begin_frame();
        act(input);
    };
    let mut names = |world: &mut World| {
        steps(world, &mut schedule, 1);
        let used = uses(world).into_iter().map(|(_, name, _)| name);
        used.collect::<Vec<_>>()
    };
    let tap = |input: &mut InputState| {
        input.key_down(KeyCode::ShiftLeft);
        input.key_up(KeyCode::ShiftLeft);
    };
    frame(&mut world, &|input| input.key_down(KeyCode::ArrowRight));
    assert_eq!(names(&mut world), [""; 0]);

    frame(&mut world, &tap);
    assert_eq!(names(&mut world), ["run"], "down and up between two steps");
    frame(&mut world, &|_| {});
    assert_eq!(names(&mut world), [""; 0], "once");

    hit_stop(&mut world, hero, 3.0 * STEP);
    let mut seen = Vec::new();
    for step in 0..6 {
        frame(&mut world, &|input| {
            if step == 1 {
                tap(input);
            }
        });
        seen.extend(names(&mut world));
    }
    assert_eq!(seen, ["run"], "let go inside the stop, once out of it");
}

// 7.10c, Step 4: spawns by their centre, their motion kept, a lob.

/// Registers sprite `id`, `size` source pixels, anchored at `anchor` when
/// given, on the World's asset registry.
fn sprite(world: &mut World, id: &str, size: [u32; 2], anchor: Option<[f32; 2]>) {
    use std::path::PathBuf;
    use tungsten_core::assets::{FilterMode, TextureHandle, UvRect};
    if !world.has_resource::<AssetRegistry>() {
        world.insert_resource(AssetRegistry::new());
    }
    let assets = world.resource_mut::<AssetRegistry>();
    assets.register_sprite(
        id.to_string(),
        FilterMode::Nearest,
        size[0],
        size[1],
        PathBuf::from(format!("{id}.png")),
        TextureHandle(0),
        UvRect::FULL,
        None,
        None,
        None,
    );
    assets.set_sprite_frame(id, None, anchor);
}

/// Adds prefab `id` as `data` to the World's registry.
fn prefab(world: &mut World, id: &str, data: serde_json::Value) {
    let data: PrefabData = serde_json::from_value(data).unwrap();
    world
        .resource_mut::<PrefabRegistry>()
        .insert(id.to_string(), data);
}

/// The entities tagged `name`, by index.
fn tagged(world: &World, name: &str) -> Vec<Entity> {
    let mut found: Vec<Entity> = world
        .query::<(Entity, &tungsten_core::Tag)>()
        .filter(|(_, tag)| tag.name == name)
        .map(|(entity, _)| entity)
        .collect();
    found.sort_by_key(|entity| entity.id());
    found
}

/// The command flush that lands queued spawns.
fn flush(world: &mut World) {
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

/// A spawn of `prefab` with no speed or offset, centred or not.
fn spawn_of(prefab: &str, centred: bool, offset: f32) -> Payload {
    if centred {
        Payload::SpawnWith(Box::new(
            SpawnWith::new(prefab).with_offset(offset).centred(),
        ))
    } else {
        Payload::Spawn {
            prefab: prefab.to_string(),
            speed: 0.0,
            offset,
        }
    }
}

#[test]
fn a_centred_spawn_puts_the_prefabs_centre_on_the_users() {
    use tungsten_core::physics::Collider;
    let (mut world, mut schedule) = rig();
    sprite(&mut world, "mote", [8, 6], None);
    prefab(
        &mut world,
        "mote",
        json!({ "tag": "mote", "sprite": { "asset_id": "mote" } }),
    );
    let centred = insert(
        &mut world,
        "centred",
        Ability::new().with_payload(spawn_of("mote", true, 0.0)),
    );
    let ahead = insert(
        &mut world,
        "ahead",
        Ability::new().with_payload(spawn_of("mote", true, 10.0)),
    );
    let plain = insert(
        &mut world,
        "plain",
        Ability::new().with_payload(spawn_of("mote", false, 0.0)),
    );
    // A body whose collider sits 8 px above its point.
    let hero = world.spawn_with((
        Position(Vec2::new(10.0, 20.0)),
        Collider::aabb(Vec2::splat(4.0)).with_offset(Vec2::new(0.0, -8.0)),
        Abilities::new().with(centred).with(ahead).with(plain),
        Intent::default(),
    ));
    world
        .get_mut::<Intent>(hero)
        .unwrap()
        .set_aim(Some(Vec2::X));
    let mut placed = Vec::new();
    for name in ["centred", "ahead", "plain"] {
        let before = tagged(&world, "mote");
        assert_eq!(use_ability(&mut world, hero, name), Used::Used);
        steps(&mut world, &mut schedule, 1);
        let mote = tagged(&world, "mote")
            .into_iter()
            .find(|mote| !before.contains(mote))
            .unwrap();
        placed.push((
            world.get::<Transform>(mote).unwrap().position,
            centre_of(&world, mote).unwrap(),
        ));
    }
    assert_eq!(
        placed,
        [
            (Vec2::new(6.0, 9.0), Vec2::new(10.0, 12.0)),
            (Vec2::new(16.0, 9.0), Vec2::new(20.0, 12.0)),
            (Vec2::new(10.0, 20.0), Vec2::new(14.0, 23.0)),
        ],
        "its sprite's centre on the user's collider centre, then 10 px on along the aim; \
         uncentred, its point on the user's point"
    );
}

#[test]
fn a_drawn_centre_reads_the_anchor_scale_flip_and_turn() {
    use tungsten_core::Sprite;
    use tungsten_core::components::SpriteFlip;
    let (mut world, mut schedule) = rig();
    sprite(&mut world, "banner", [16, 8], Some([4.0, 8.0]));
    let banner = world
        .resource::<AssetRegistry>()
        .sprite_id("banner")
        .unwrap();
    // Scaled 2, turned a quarter and flipped: the flipped anchor (12, 8),
    // scaled to (24, 16), sits on the point; the centre (16, 8) lies
    // (−8, −8) from it, turned a quarter to (8, −8).
    let mut transform = Transform::from_position(Vec2::new(100.0, 50.0));
    transform.scale = Vec2::splat(2.0);
    transform.rotation = std::f32::consts::FRAC_PI_2;
    let flag = world.spawn_with((transform, Sprite::new(banner), SpriteFlip(true)));
    let centre = centre_of(&world, flag).unwrap();
    assert!(
        (centre - Vec2::new(108.0, 42.0)).length() < 1e-4,
        "{centre}"
    );
    // Unscaled, unturned, unflipped: the anchor (4, 8) on the point, the
    // centre (8, 4) at (4, −4) from it.
    let plain = world.spawn_with((
        Transform::from_position(Vec2::new(100.0, 50.0)),
        Sprite::new(banner),
    ));
    assert_eq!(centre_of(&world, plain), Some(Vec2::new(104.0, 46.0)));
    // A bodiless prefab anchored so: a centred spawn puts its point 4 px
    // left of and below the user's centre.
    prefab(
        &mut world,
        "banner",
        json!({ "tag": "banner", "sprite": { "asset_id": "banner" } }),
    );
    let raise = insert(
        &mut world,
        "raise",
        Ability::new().with_payload(spawn_of("banner", true, 0.0)),
    );
    let bearer = at(&mut world, 30.0, 30.0, (Abilities::new().with(raise),));
    assert_eq!(use_ability(&mut world, bearer, "raise"), Used::Used);
    steps(&mut world, &mut schedule, 1);
    let [raised] = tagged(&world, "banner")[..] else {
        panic!("one banner");
    };
    assert_eq!(
        world.get::<Transform>(raised).unwrap().position,
        Vec2::new(26.0, 34.0)
    );
    assert_eq!(centre_of(&world, raised), Some(Vec2::new(30.0, 30.0)));
}

#[test]
fn a_spawn_keeps_its_prefabs_acceleration() {
    let (mut world, mut schedule) = rig();
    prefab(
        &mut world,
        "shell",
        json!({ "tag": "shell", "components": { "linear_motion": { "velocity": [0, 0], "acceleration": [0, 300] } } }),
    );
    let fired = |prefab: &str| Payload::Spawn {
        prefab: prefab.to_string(),
        speed: 200.0,
        offset: 0.0,
    };
    let shell = insert(
        &mut world,
        "shell",
        Ability::new()
            .with_target(AbilityTarget::Aim)
            .with_payload(fired("shell")),
    );
    let bolt = insert(
        &mut world,
        "bolt",
        Ability::new()
            .with_target(AbilityTarget::Aim)
            .with_payload(fired("bolt")),
    );
    let hero = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(shell).with(bolt), Intent::default()),
    );
    world
        .get_mut::<Intent>(hero)
        .unwrap()
        .set_aim(Some(Vec2::X));
    for name in ["shell", "bolt"] {
        assert_eq!(use_ability(&mut world, hero, name), Used::Used);
    }
    steps(&mut world, &mut schedule, 1);
    let [thrown] = tagged(&world, "shell")[..] else {
        panic!("one shell");
    };
    let motion = world.get::<LinearMotion>(thrown).unwrap();
    assert_eq!(
        (motion.velocity(), motion.acceleration()),
        (Vec2::new(200.0, 0.0), Vec2::new(0.0, 300.0)),
        "its speed along the aim, its prefab's acceleration kept"
    );
    let [(_, velocity)] = bolts(&world)[..] else {
        panic!("one bolt");
    };
    assert_eq!(velocity, Vec2::new(200.0, 0.0));
    let [bolt] = tagged(&world, "bolt")[..] else {
        panic!("one bolt");
    };
    assert_eq!(
        world.get::<LinearMotion>(bolt).unwrap().acceleration(),
        Vec2::ZERO,
        "a prefab without one gets none"
    );
}

/// A World with a clock at fixed step `dt`, a command buffer, a trace,
/// gravity 600 px/s² down, the physics and the tags (`team.enemy`), linear
/// motion and ability plugins.
fn physics_rig(dt: f32) -> (World, Schedule) {
    use tungsten_core::physics::{PhysicsConfig, PhysicsPlugin};
    let mut world = World::new();
    let mut time = Time::new();
    time.set_fixed_step(dt);
    world.insert_resource(time);
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    world.insert_resource(PrefabRegistry::new());
    world.insert_resource(PhysicsConfig {
        gravity: Vec2::new(0.0, 600.0),
        ..PhysicsConfig::default()
    });
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.enemy"])
        .build(&mut schedule, &mut world);
    PhysicsPlugin.build(&mut schedule, &mut world);
    LinearMotionPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

#[test]
fn a_lob_lands_on_the_aims_point_by_its_body_kind() {
    let target = Vec2::new(300.0, -40.0);
    let dynamic = |scale: Option<f32>| {
        let mut body = json!({ "kind": "dynamic", "shape": { "kind": "circle", "radius": 2 } });
        if let Some(scale) = scale {
            body["gravity_scale"] = json!(scale);
        }
        body
    };
    let linear = json!({ "velocity": [0, 0], "acceleration": [0, 300] });
    let kinds = [
        ("stone", json!({ "rigid_body": dynamic(Some(2.0)) })),
        ("shell", json!({ "linear_motion": linear })),
        (
            "both",
            json!({ "rigid_body": dynamic(None), "linear_motion": linear }),
        ),
    ];
    for dt in [STEP, 2.0 * STEP] {
        for (id, components) in &kinds {
            let (mut world, mut schedule) = physics_rig(dt);
            prefab(
                &mut world,
                id,
                json!({ "tag": id, "components": components }),
            );
            let lob = insert(
                &mut world,
                "lob",
                Ability::new()
                    .with_target(AbilityTarget::Nearest {
                        filter: TagFilter::new().all(["team.enemy"]),
                        range: None,
                    })
                    .with_payload(Payload::SpawnWith(Box::new(
                        SpawnWith::new(*id).with_lob(Lob::new(400.0, [0.2, 2.0])),
                    ))),
            );
            let thrower = at(&mut world, 0.0, 0.0, (Abilities::new().with(lob),));
            at(&mut world, target.x, target.y, (Tags::new(["team.enemy"]),));
            assert_eq!(use_ability(&mut world, thrower, "lob"), Used::Used);
            flush(&mut world);
            let [thrown] = tagged(&world, id)[..] else {
                panic!("{id}: one");
            };
            // 302.6 px at 400 px/s: 45 steps at 1/60 s, 23 at 1/30 s.
            let flight = ((target.length() / 400.0).clamp(0.2, 2.0) / dt).round() as usize;
            for _ in 0..flight {
                step(&mut world, &mut schedule, dt);
            }
            let landed = point_of(&world, thrown).unwrap();
            assert!(
                (landed - target).length() < 0.5,
                "{id} at dt {dt}: {landed} after {flight} steps"
            );
        }
    }
    // The load refuses a lob beside a speed, and on a prefab that holds
    // neither a dynamic body nor a `linear_motion`.
    assert!(
        serde_json::from_value::<Ability>(json!({
            "payload": [{ "spawn": { "prefab": "shell", "speed": 100, "lob": { "speed": 400, "time": [0.2, 2] } } }]
        }))
        .is_err()
    );
    let (mut world, _) = physics_rig(STEP);
    prefab(&mut world, "puff", json!({ "tag": "puff" }));
    let still = Ability::new().with_payload(Payload::SpawnWith(Box::new(
        SpawnWith::new("puff").with_lob(Lob::new(400.0, [0.2, 2.0])),
    )));
    let error = still.check(&world).unwrap_err();
    assert_eq!(error.field, "payload.0.spawn.prefab", "{error:?}");
}

// 7.10c, Step 7: conduction.

/// The filter of conductors.
fn conductive() -> TagFilter {
    TagFilter::new().all(["conductive"])
}

/// A conductor at `x, y` with 100 health and `more` tags.
fn conductor(world: &mut World, x: f32, y: f32, more: &[&str]) -> Entity {
    let mut tags = vec!["conductive"];
    tags.extend_from_slice(more);
    at(world, x, y, (Tags::new(tags), Health::new(100.0)))
}

/// A caster at the origin whose `zap` fires on the slot `zap`, conducting
/// `conduct` from the nearest conductor.
fn zapper(world: &mut World, conduct: Conduct) -> Entity {
    let zap = insert(
        world,
        "zap",
        Ability::new()
            .with_trigger(Trigger::Action("zap".to_string()))
            .with_target(AbilityTarget::Nearest {
                filter: conductive(),
                range: None,
            })
            .with_payload(Payload::Conduct(Box::new(conduct))),
    );
    at(
        world,
        0.0,
        0.0,
        (Abilities::new().with(zap), Intent::default()),
    )
}

/// `count` steps, `zap` pressed on `caster` at the first when `press`:
/// each step's damage, by target.
fn zap_steps(
    world: &mut World,
    schedule: &mut Schedule,
    caster: Entity,
    count: usize,
    press: bool,
) -> Vec<Vec<(Entity, f32)>> {
    (1..=count)
        .map(|i| {
            if world.is_alive(caster) {
                world.get_mut::<Intent>(caster).unwrap().set_slot(
                    "zap",
                    press && i == 1,
                    press && i == 1,
                );
            }
            steps(world, schedule, 1);
            world
                .resource::<EventQueue<crate::Damaged>>()
                .iter()
                .map(|hit| (hit.entity, hit.amount))
                .collect()
        })
        .collect()
}

#[test]
fn a_conduction_jumps_to_the_nearest_unchained_receiver_one_a_step() {
    let (mut world, mut schedule) = rig();
    let caster = zapper(
        &mut world,
        Conduct::new(32.0, 120.0, conductive()).with_keep(0.5),
    );
    let first = conductor(&mut world, 100.0, 0.0, &[]);
    let near = conductor(&mut world, 150.0, 80.0, &[]);
    let last = conductor(&mut world, 200.0, 0.0, &[]);
    let away = conductor(&mut world, 900.0, 0.0, &[]);
    assert_eq!(
        zap_steps(&mut world, &mut schedule, caster, 5, true),
        [
            vec![(first, 32.0)],
            vec![(near, 16.0)],
            vec![(last, 8.0)],
            vec![],
            vec![],
        ],
        "the target, then 94 px on to the nearer, then the last, halving; none in reach after"
    );
    assert_eq!(world.get::<Health>(away).unwrap().current(), 100.0);
    // Equally near, the lower in save order goes first.
    let (mut world, mut schedule) = rig();
    let caster = zapper(
        &mut world,
        Conduct::new(10.0, 120.0, conductive()).with_jumps(1),
    );
    let first = conductor(&mut world, 100.0, 0.0, &[]);
    let lower = conductor(&mut world, 100.0, 90.0, &[]);
    let higher = conductor(&mut world, 100.0, -90.0, &[]);
    let struck = zap_steps(&mut world, &mut schedule, caster, 3, true);
    assert_eq!(struck[1].len(), 1);
    assert_eq!(struck[1][0].0, lower, "{struck:?}");
    assert_eq!(world.get::<Health>(higher).unwrap().current(), 100.0);
    let _ = first;
}

#[test]
fn a_conduction_ends_at_an_immune_or_stopping_receiver_and_at_its_jumps() {
    use crate::damage::defense::Resist;
    let bolt = || {
        Conduct::new(20.0, 120.0, conductive())
            .with_tags(["damage.lightning"])
            .with_stop(TagFilter::new().any(["status.frozen"]))
    };
    for case in ["immune", "frozen", "jumps"] {
        let (mut world, mut schedule) = rig();
        let conduct = if case == "jumps" {
            bolt().with_jumps(1)
        } else {
            bolt()
        };
        let caster = zapper(&mut world, conduct);
        let first = conductor(&mut world, 100.0, 0.0, &[]);
        let second = match case {
            "frozen" => conductor(&mut world, 200.0, 0.0, &["status.frozen"]),
            _ => conductor(&mut world, 200.0, 0.0, &[]),
        };
        if case == "immune" {
            world.insert(second, Resist::new().with_factor("damage.lightning", 0.0));
        }
        let third = conductor(&mut world, 300.0, 0.0, &[]);
        let struck: Vec<Entity> = zap_steps(&mut world, &mut schedule, caster, 5, true)
            .into_iter()
            .flatten()
            .map(|(entity, _)| entity)
            .collect();
        let expected = if case == "jumps" {
            vec![first, second]
        } else {
            vec![first]
        };
        assert_eq!(struck, expected, "{case}");
        assert_eq!(
            world.get::<Health>(third).unwrap().current(),
            100.0,
            "{case}"
        );
    }
    // A frozen target takes no strike at all.
    let (mut world, mut schedule) = rig();
    let caster = zapper(&mut world, bolt());
    conductor(&mut world, 100.0, 0.0, &["status.frozen"]);
    assert!(
        zap_steps(&mut world, &mut schedule, caster, 3, true)
            .iter()
            .all(Vec::is_empty)
    );
    // The load refuses a conduction on a `self` or `aim` target.
    for target in [json!({ "self": {} }), json!({ "aim": {} })] {
        assert!(
            serde_json::from_value::<Ability>(json!({
                "target": target,
                "payload": [{ "conduct": { "damage": 5, "reach": 100, "receivers": { "all": ["conductive"] } } }]
            }))
            .is_err()
        );
    }
}

/// What a restored entity takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Restored;

#[test]
fn a_chain_ends_when_its_user_or_last_receiver_goes() {
    use tungsten_core::save::{capture_world, name, restore_world};
    let bolt = || Conduct::new(20.0, 120.0, conductive());
    for gone in ["user", "receiver"] {
        let (mut world, mut schedule) = rig();
        let caster = zapper(&mut world, bolt());
        let first = conductor(&mut world, 100.0, 0.0, &[]);
        let next = conductor(&mut world, 200.0, 0.0, &[]);
        assert_eq!(
            zap_steps(&mut world, &mut schedule, caster, 1, true),
            [vec![(first, 20.0)]]
        );
        world.despawn(if gone == "user" { caster } else { first });
        assert!(
            zap_steps(&mut world, &mut schedule, caster, 4, false)
                .iter()
                .all(Vec::is_empty),
            "{gone} gone: no strike after"
        );
        assert_eq!(world.get::<Health>(next).unwrap().current(), 100.0);
    }
    // A capture restored into the same World, as a load's new run.
    let (mut world, mut schedule) = rig();
    let caster = zapper(&mut world, bolt());
    name(&mut world, caster, None, "caster").unwrap();
    let first = conductor(&mut world, 100.0, 0.0, &[]);
    let next = conductor(&mut world, 200.0, 0.0, &[]);
    zap_steps(&mut world, &mut schedule, caster, 1, true);
    let saved = capture_world(&world).unwrap();
    world.despawn(caster);
    let caster = zapper(&mut world, bolt());
    name(&mut world, caster, None, "caster").unwrap();
    restore_world(&mut world, &saved, &(Restored,)).unwrap();
    for _ in 0..4 {
        steps(&mut world, &mut schedule, 1);
        assert!(
            world
                .resource::<EventQueue<crate::Damaged>>()
                .iter()
                .all(|hit| hit.entity != next),
            "the chain ended with its run"
        );
    }
    let _ = first;
}

// example-01-spells-toys-gun, Step 1: conduction from code, its strikes as
// a blast's hits, its jump event and two opt-ins.

/// The damage the last step dealt, by target.
fn hurt(world: &World) -> Vec<(Entity, f32)> {
    world
        .resource::<EventQueue<crate::Damaged>>()
        .iter()
        .map(|hit| (hit.entity, hit.amount))
        .collect()
}

/// The jumps the last step sent.
fn jumped(world: &World) -> Vec<Conducted> {
    world
        .resource::<EventQueue<Conducted>>()
        .iter()
        .copied()
        .collect()
}

/// A step's damage by target and its jumps.
type Zapped = (Vec<(Entity, f32)>, Vec<Conducted>);

/// `count` steps, `zap` pressed on `caster` at the first when `press`
/// (nothing pressed when `caster` has no intent): each step's damage by
/// target and its jumps.
fn zap_jumps(
    world: &mut World,
    schedule: &mut Schedule,
    caster: Entity,
    count: usize,
    press: bool,
) -> Vec<Zapped> {
    (1..=count)
        .map(|i| {
            if let Some(intent) = world.get_mut::<Intent>(caster) {
                intent.set_slot("zap", press && i == 1, press && i == 1);
            }
            steps(world, schedule, 1);
            (hurt(world), jumped(world))
        })
        .collect()
}

/// The chains in flight: each one's last receiver, its chained receivers,
/// its damage and its jumps left.
fn chains(world: &World) -> Vec<(Entity, Vec<Entity>, f32, u32)> {
    conductions(world)
        .into_iter()
        .map(|chain| (chain.last, chain.chained, chain.damage, chain.jumps))
        .collect()
}

#[test]
fn a_conduction_from_code_jumps_past_its_chained_receivers() {
    use crate::damage::pipeline::Requests;
    let (mut world, mut schedule) = rig();
    let user = at(&mut world, 0.0, 0.0, (Intent::default(),));
    // From the start the chained receiver lies nearest; from the next, the
    // start and the chained one lie nearer than or as near as the last.
    let first = conductor(&mut world, 100.0, 0.0, &[]);
    let chained = conductor(&mut world, 150.0, 0.0, &[]);
    let next = conductor(&mut world, 210.0, 0.0, &[]);
    let last = conductor(&mut world, 320.0, 0.0, &[]);
    let bolt = Conduct::new(20.0, 120.0, conductive())
        .with_keep(0.5)
        .with_jumps(2);
    assert!(conduct_from(&mut world, user, first, &bolt, &[chained]));
    assert!(
        world.resource::<Requests>().damage().is_empty(),
        "no strike at the start"
    );
    assert_eq!(conductions(&world)[0].user, user);
    assert_eq!(chains(&world), [(first, vec![chained, first], 20.0, 2)]);
    let run = zap_jumps(&mut world, &mut schedule, user, 1, false);
    assert_eq!(
        run[0].0,
        [(next, 10.0)],
        "its first jump at the next step's tick, past the chained one"
    );
    assert_eq!(
        chains(&world),
        [(next, vec![chained, first, next], 10.0, 1)]
    );
    let run = zap_jumps(&mut world, &mut schedule, user, 1, false);
    assert_eq!(run[0].0, [(last, 5.0)], "never back, the tie to the last");
    assert!(conductions(&world).is_empty(), "spent, it reads none");
    assert!(
        zap_jumps(&mut world, &mut schedule, user, 2, false)
            .iter()
            .all(|(hits, jumps)| hits.is_empty() && jumps.is_empty())
    );
    for receiver in [first, chained] {
        assert_eq!(world.get::<Health>(receiver).unwrap().current(), 100.0);
    }
}

#[test]
fn a_conduction_from_code_refuses_a_spent_or_stopped_start() {
    use crate::damage::defense::Resist;
    let (mut world, _) = rig();
    let user = at(&mut world, 0.0, 0.0, (Intent::default(),));
    let bolt = Conduct::new(20.0, 120.0, conductive())
        .with_tags(["damage.lightning"])
        .with_stop(TagFilter::new().any(["status.frozen"]));
    let dead = conductor(&mut world, 100.0, 0.0, &[]);
    crate::kill(&mut world, dead);
    let immune = conductor(&mut world, 100.0, 0.0, &[]);
    world.insert(immune, Resist::new().with_factor("damage.lightning", 0.0));
    let frozen = conductor(&mut world, 100.0, 0.0, &["status.frozen"]);
    let going = conductor(&mut world, 100.0, 0.0, &[]);
    world.insert(going, Despawning);
    let gone = conductor(&mut world, 100.0, 0.0, &[]);
    world.despawn(gone);
    let live = conductor(&mut world, 100.0, 0.0, &[]);
    for (first, conduct, why) in [
        (dead, bolt.clone(), "dead"),
        (immune, bolt.clone(), "immune"),
        (frozen, bolt.clone(), "stopping"),
        (
            frozen,
            bolt.clone().with_stop_struck(true),
            "stopping, unstruck",
        ),
        (going, bolt.clone(), "despawning"),
        (gone, bolt.clone(), "gone"),
        (live, bolt.clone().with_jumps(0), "no jumps"),
    ] {
        assert!(
            !conduct_from(&mut world, user, first, &conduct, &[]),
            "{why}"
        );
        assert!(conductions(&world).is_empty(), "{why}: nothing pushed");
    }
    assert!(skipped(&world, user).is_empty());
    for _ in 0..MAX_CHAINS {
        assert!(conduct_from(&mut world, user, live, &bolt, &[]));
    }
    assert!(!conduct_from(&mut world, user, live, &bolt, &[]));
    assert_eq!(
        conductions(&world).len(),
        MAX_CHAINS,
        "the 65th pushed nothing"
    );
    assert_eq!(skipped(&world, user), [("conduct", NO_CHAIN_STARTED)]);
}

/// A preparation that marks, by a knockback, a strike whose point, source
/// and `hit.spell` context are set and whose crit is not rolled yet.
fn grounding(_: &World, hit: &mut DamageRequest) {
    if hit.position().is_some()
        && hit.source().is_some()
        && hit.context().has("hit.spell")
        && !hit.is_crit()
    {
        let taken = std::mem::replace(hit, DamageRequest::new(hit.target(), 0.0));
        *hit = taken.with_knockback(Vec2::new(0.0, -1.0));
    }
}

#[test]
fn a_conductions_strike_is_a_blasts_hit() {
    use crate::damage::pipeline::Requests;
    let bolt = || {
        Conduct::new(20.0, 120.0, conductive())
            .with_keep(0.5)
            .with_tags(["damage.lightning"])
            .with_context(["hit.spell"])
            .with_prepare("grounding")
    };
    let sure = || {
        Stats::new()
            .with(Stats::CRIT_CHANCE, 1.0)
            .with(Stats::CRIT_MULTIPLIER, 2.0)
    };
    // The payload: its target struck, an iron rod without health passed
    // through, the one past it struck; one crit draw a struck receiver with
    // health.
    let (mut world, mut schedule) = rig();
    crate::add_hit_prep(&mut world, "grounding", grounding);
    let caster = zapper(&mut world, bolt());
    world.insert(caster, sure());
    let first = conductor(&mut world, 100.0, 0.0, &[]);
    let rod = at(&mut world, 200.0, 0.0, (Tags::new(["conductive"]),));
    let far = conductor(&mut world, 300.0, 0.0, &[]);
    world.insert_resource(KitRng::seeded(7));
    let mut draws = Vec::new();
    let mut hits = Vec::new();
    let mut jumps = Vec::new();
    for i in 1..=4 {
        world
            .get_mut::<Intent>(caster)
            .unwrap()
            .set_slot("zap", i == 1, i == 1);
        steps(&mut world, &mut schedule, 1);
        jumps.push(
            jumped(&world)
                .iter()
                .map(|jump| (jump.receiver, jump.struck))
                .collect::<Vec<_>>(),
        );
        hits.push(
            world
                .resource::<EventQueue<crate::Damaged>>()
                .iter()
                .map(|hit| (hit.entity, hit.amount, hit.crit, hit.source, hit.position))
                .collect::<Vec<_>>(),
        );
        draws.push(world.resource::<KitRng>().draws());
    }
    let at_of = |x: f32| Some(Vec2::new(x, 0.0));
    assert_eq!(
        hits,
        [
            vec![(first, 40.0, true, Some(caster), at_of(100.0))],
            vec![],
            vec![(far, 10.0, true, Some(caster), at_of(300.0))],
            vec![],
        ],
        "a crit's 2 on each struck receiver with health, at its centre, from the user"
    );
    assert_eq!(draws, [1, 1, 2, 2], "no request, no draw, on the rod");
    assert_eq!(
        jumps,
        [vec![], vec![(rod, true)], vec![(far, true)], vec![]],
        "the rod struck all the same"
    );
    // A jump's request, read before the resolve: its context, its point and
    // the preparation run before its crit.
    let (mut world, _) = rig();
    crate::add_hit_prep(&mut world, "grounding", grounding);
    let user = at(&mut world, 0.0, 0.0, (sure(),));
    let first = conductor(&mut world, 100.0, 0.0, &[]);
    let next = conductor(&mut world, 200.0, 0.0, &[]);
    assert!(conduct_from(&mut world, user, first, &bolt(), &[]));
    jump_chains(&mut world);
    let requests = world.resource::<Requests>().damage();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.target(), next);
    assert!(request.context().has("hit.spell"));
    assert_eq!(request.position(), Some(Vec2::new(200.0, 0.0)));
    assert_eq!(request.source(), Some(user));
    assert_eq!(
        request.knockback(),
        Some(Vec2::new(0.0, -1.0)),
        "prepared before its crit"
    );
    assert!(request.is_crit());
    assert_eq!(request.amount(), 20.0, "10, a crit's 2");
    // A conduction naming no registered preparation is refused.
    let (mut world, mut schedule) = rig();
    let caster = zapper(&mut world, bolt().with_prepare("missing"));
    let first = conductor(&mut world, 100.0, 0.0, &[]);
    assert!(!conduct_from(&mut world, caster, first, &bolt(), &[]));
    assert!(
        zap_steps(&mut world, &mut schedule, caster, 3, true)
            .iter()
            .all(Vec::is_empty)
    );
    assert!(conductions(&world).is_empty());
}

#[test]
fn a_conduction_sends_each_jump() {
    let (mut world, mut schedule) = rig();
    let caster = zapper(
        &mut world,
        Conduct::new(20.0, 120.0, conductive())
            .with_keep(0.5)
            .with_stop(TagFilter::new().any(["status.frozen"])),
    );
    let first = conductor(&mut world, 100.0, 0.0, &[]);
    let second = conductor(&mut world, 200.0, 0.0, &[]);
    let frozen = conductor(&mut world, 300.0, 0.0, &["status.frozen"]);
    let jumps: Vec<Vec<Conducted>> = zap_jumps(&mut world, &mut schedule, caster, 5, true)
        .into_iter()
        .map(|(_, jumps)| jumps)
        .collect();
    let jump = |receiver, from: f32, to: f32, jump, damage, struck| Conducted {
        user: caster,
        receiver,
        from: Vec2::new(from, 0.0),
        to: Vec2::new(to, 0.0),
        jump,
        damage,
        struck,
    };
    assert_eq!(
        jumps,
        [
            vec![],
            vec![jump(second, 100.0, 200.0, 1, 10.0, true)],
            vec![jump(frozen, 200.0, 300.0, 2, 5.0, false)],
            vec![],
            vec![],
        ],
        "the target's strike no jump; the frozen one's jump sent unstruck"
    );
    assert_eq!(world.get::<Health>(frozen).unwrap().current(), 100.0);
    let _ = first;
}

#[test]
fn a_struck_stop_ends_the_chain_after_its_strike() {
    use crate::damage::defense::Resist;
    let bolt = || {
        Conduct::new(20.0, 120.0, conductive())
            .with_keep(0.5)
            .with_tags(["damage.lightning"])
            .with_stop(TagFilter::new().any(["status.frozen"]))
            .with_stop_struck(true)
    };
    for case in ["frozen", "immune"] {
        let (mut world, mut schedule) = rig();
        let caster = zapper(&mut world, bolt());
        let first = conductor(&mut world, 100.0, 0.0, &[]);
        let stop = if case == "frozen" {
            conductor(&mut world, 200.0, 0.0, &["status.frozen"])
        } else {
            let stop = conductor(&mut world, 200.0, 0.0, &[]);
            world.insert(stop, Resist::new().with_factor("damage.lightning", 0.0));
            stop
        };
        let third = conductor(&mut world, 300.0, 0.0, &[]);
        let run = zap_jumps(&mut world, &mut schedule, caster, 5, true);
        assert_eq!(run[1].1.len(), 1, "{case}");
        assert!(run[1].1[0].struck, "{case}: struck");
        assert!(
            run[2..]
                .iter()
                .all(|(hits, jumps)| hits.is_empty() && jumps.is_empty()),
            "{case}: the chain ends there"
        );
        assert_eq!(world.get::<Health>(third).unwrap().current(), 100.0);
        let lost = 100.0 - world.get::<Health>(stop).unwrap().current();
        assert_eq!(lost, if case == "frozen" { 10.0 } else { 0.0 }, "{case}");
        assert_eq!(world.get::<Health>(first).unwrap().current(), 80.0);
    }
    // A stopping target takes the payload's strike, and nothing jumps on.
    let (mut world, mut schedule) = rig();
    let caster = zapper(&mut world, bolt());
    let frozen = conductor(&mut world, 100.0, 0.0, &["status.frozen"]);
    let next = conductor(&mut world, 200.0, 0.0, &[]);
    assert_eq!(
        zap_steps(&mut world, &mut schedule, caster, 3, true),
        [vec![(frozen, 20.0)], vec![], vec![]]
    );
    assert_eq!(world.get::<Health>(next).unwrap().current(), 100.0);
}

#[test]
fn a_chain_past_gone_jumps_on_from_its_last_point() {
    for (past, despawned) in [(true, true), (true, false), (false, true), (false, false)] {
        let case = format!("past_gone {past}, despawned {despawned}");
        let (mut world, mut schedule) = rig();
        let caster = zapper(
            &mut world,
            Conduct::new(20.0, 120.0, conductive())
                .with_keep(0.5)
                .with_past_gone(past),
        );
        let first = conductor(&mut world, 100.0, 0.0, &[]);
        let second = conductor(&mut world, 200.0, 0.0, &[]);
        let third = conductor(&mut world, 300.0, 0.0, &[]);
        let run = zap_jumps(&mut world, &mut schedule, caster, 1, true);
        assert_eq!(run[0].0, [(first, 20.0)], "{case}");
        // The last receiver goes after its strike: despawned, or carried
        // out of every reach and being despawned.
        if despawned {
            world.despawn(first);
        } else {
            let away = Vec2::new(900.0, 0.0);
            world.get_mut::<Position>(first).unwrap().0 = away;
            *world.get_mut::<Transform>(first).unwrap() = Transform::from_position(away);
            world.insert(first, Despawning);
        }
        let run = zap_jumps(&mut world, &mut schedule, caster, 3, false);
        if past {
            assert_eq!(run[0].0, [(second, 10.0)], "{case}");
            assert_eq!(
                run[0].1[0].from,
                Vec2::new(100.0, 0.0),
                "{case}: from its kept centre"
            );
            assert_eq!(run[1].0, [(third, 5.0)], "{case}");
            assert_eq!(run[1].1[0].from, Vec2::new(200.0, 0.0), "{case}");
        } else {
            assert!(
                run.iter()
                    .all(|(hits, jumps)| hits.is_empty() && jumps.is_empty()),
                "{case}: the chain ends"
            );
        }
    }
}

// example-01-spells-toys-gun, Step 2: the chains saved by save ID.

/// The line's names: a caster and five conductors.
const LINE: [&str; 6] = ["caster", "c0", "c1", "c2", "c3", "c4"];

/// A World whose caster, named `caster`, conducts `conduct` from the
/// nearest conductor on its `zap`, and five conductors named `c0` to `c4`,
/// 100 px apart from x 100, each within a jump of the next and out of one
/// from the one after: `others` entities spawned and despawned first, so
/// its entities take other indices, the conductors spawned from the far
/// end when `reversed`, and the names in `skip` left out.
fn line_rig(
    conduct: &Conduct,
    others: usize,
    reversed: bool,
    skip: &[&str],
) -> (World, Schedule, Vec<(&'static str, Entity)>) {
    use tungsten_core::save::name;
    let (mut world, schedule) = rig();
    for _ in 0..others {
        let other = world.spawn();
        world.despawn(other);
    }
    let mut order: Vec<usize> = (0..5).collect();
    if reversed {
        order.reverse();
    }
    let mut named = Vec::new();
    if !skip.contains(&"caster") {
        let caster = zapper(&mut world, conduct.clone());
        name(&mut world, caster, None, "caster").unwrap();
        named.push(("caster", caster));
    }
    for i in order {
        let label = LINE[i + 1];
        if skip.contains(&label) {
            continue;
        }
        let entity = conductor(&mut world, 100.0 + 100.0 * i as f32, 0.0, &[]);
        name(&mut world, entity, None, label).unwrap();
        named.push((label, entity));
    }
    (world, schedule, named)
}

/// The entity named `label` in `named`.
fn named(named: &[(&'static str, Entity)], label: &str) -> Entity {
    named
        .iter()
        .find(|(name, _)| *name == label)
        .map_or_else(|| panic!("no {label}"), |&(_, entity)| entity)
}

/// A step's jumps and hits by save ID: each jump's receiver, number,
/// damage, from and to, and each hit's target and amount.
type ById = (
    Vec<(Option<u64>, u32, f32, Vec2, Vec2)>,
    Vec<(Option<u64>, f32)>,
);

/// `run`'s steps by save ID.
fn by_id(world: &World, run: &[Zapped]) -> Vec<ById> {
    use tungsten_core::save::Saved;
    let id = |entity: Entity| world.get::<Saved>(entity).map(|saved| saved.id().0);
    run.iter()
        .map(|(hits, jumps)| {
            (
                jumps
                    .iter()
                    .map(|jump| {
                        (
                            id(jump.receiver),
                            jump.jump,
                            jump.damage,
                            jump.from,
                            jump.to,
                        )
                    })
                    .collect(),
                hits.iter()
                    .map(|&(target, amount)| (id(target), amount))
                    .collect(),
            )
        })
        .collect()
}

/// The capture of `world`, as JSON.
fn captured(world: &World) -> serde_json::Value {
    serde_json::to_value(tungsten_core::save::capture_world(world).unwrap()).unwrap()
}

/// The line's World, zapped and stepped past its chain's second jump, and
/// its capture then.
fn mid_chain(conduct: &Conduct) -> (World, Schedule, Entity, tungsten_core::save::WorldSave) {
    let (mut world, mut schedule, line) = line_rig(conduct, 0, false, &[]);
    let caster = named(&line, "caster");
    let run = zap_jumps(&mut world, &mut schedule, caster, 3, true);
    assert_eq!(
        run.iter().map(|(_, jumps)| jumps.len()).collect::<Vec<_>>(),
        [0, 1, 1],
        "the strike, then two jumps"
    );
    let saved = tungsten_core::save::capture_world(&world).unwrap();
    (world, schedule, caster, saved)
}

#[test]
fn a_conduction_saves_and_loads_mid_chain() {
    use tungsten_core::save::restore_world;
    let bolt = Conduct::new(40.0, 120.0, conductive()).with_keep(0.5);
    let (mut a, mut schedule_a, caster_a, saved) = mid_chain(&bolt);
    let text = serde_json::to_value(&saved).unwrap();
    assert_eq!(
        text["resources"]["conductions"]["chains"][0]["jumps"],
        json!(4),
        "{text}"
    );
    let (mut b, mut schedule_b, line) = line_rig(&bolt, 5, true, &[]);
    restore_world(&mut b, &saved, &(Restored,)).unwrap();
    assert_eq!(
        captured(&b),
        text,
        "the capture after the load the one before it"
    );
    let chain = &conductions(&b)[0];
    assert_eq!(chain.user, named(&line, "caster"));
    assert_eq!(chain.last, named(&line, "c2"));
    assert_eq!(
        chain.chained,
        ["c0", "c1", "c2"].map(|label| named(&line, label))
    );
    let unsaved = zap_jumps(&mut a, &mut schedule_a, caster_a, 4, false);
    let loaded = zap_jumps(&mut b, &mut schedule_b, named(&line, "caster"), 4, false);
    let unsaved = by_id(&a, &unsaved);
    assert_eq!(
        unsaved
            .iter()
            .map(|(jumps, _)| jumps.len())
            .collect::<Vec<_>>(),
        [1, 1, 0, 0],
        "on to c3 and c4, then none in reach"
    );
    assert_eq!(
        by_id(&b, &loaded),
        unsaved,
        "the same jumps by save ID, at the same steps"
    );
    assert!(conductions(&b).is_empty() && conductions(&a).is_empty());
}

#[test]
fn a_loaded_chain_drops_what_did_not_load() {
    use tungsten_core::save::restore_world;
    let bolt = Conduct::new(40.0, 120.0, conductive()).with_keep(0.5);
    let (_, _, _, saved) = mid_chain(&bolt);
    // Its user did not load: dropped.
    let (mut b, mut schedule_b, line) = line_rig(&bolt, 2, false, &["caster"]);
    restore_world(&mut b, &saved, &(Restored,)).unwrap();
    assert!(conductions(&b).is_empty(), "no user, no chain");
    let caster = named(&line, "c0");
    assert!(
        zap_jumps(&mut b, &mut schedule_b, caster, 3, false)
            .iter()
            .all(|(hits, jumps)| hits.is_empty() && jumps.is_empty())
    );
    // A chained receiver did not load: gone from the list, the chain on.
    let (mut b, mut schedule_b, line) = line_rig(&bolt, 2, false, &["c0"]);
    restore_world(&mut b, &saved, &(Restored,)).unwrap();
    assert_eq!(
        conductions(&b)[0].chained,
        ["c1", "c2"].map(|label| named(&line, label))
    );
    let run = zap_jumps(&mut b, &mut schedule_b, named(&line, "caster"), 2, false);
    assert_eq!(run[0].0, [(named(&line, "c3"), 5.0)]);
    assert_eq!(run[1].0, [(named(&line, "c4"), 2.5)]);
    // Its last receiver did not load: ended, or with `past_gone` jumping on
    // from the point it was struck at.
    for past in [false, true] {
        let bolt = bolt.clone().with_past_gone(past);
        let (_, _, _, saved) = mid_chain(&bolt);
        let (mut b, mut schedule_b, line) = line_rig(&bolt, 2, false, &["c2"]);
        restore_world(&mut b, &saved, &(Restored,)).unwrap();
        let run = zap_jumps(&mut b, &mut schedule_b, named(&line, "caster"), 2, false);
        if past {
            assert_eq!(conductions(&b).len(), 1, "kept, until it jumps on");
            assert_eq!(run[0].0, [(named(&line, "c3"), 5.0)]);
            assert_eq!(run[0].1[0].from, Vec2::new(300.0, 0.0), "from c2's point");
        } else {
            assert!(
                run.iter()
                    .all(|(hits, jumps)| hits.is_empty() && jumps.is_empty()),
                "no last receiver, no chain"
            );
        }
    }
}

// place-and-caps, Step 2: the place payload (S-17).

/// A World with a clock at the fixed step, a command buffer, a trace,
/// physics without gravity, and the tags (`spot`), stats (`mana`), aim,
/// cue, ability and cap plugins.
fn place_rig() -> (World, Schedule) {
    use crate::intent::aim::AimPlugin;
    use crate::lifecycle::cap::CapPlugin;
    use tungsten_core::physics::{PhysicsConfig, PhysicsPlugin};
    let mut world = World::new();
    let mut time = Time::new();
    time.set_fixed_step(STEP);
    world.insert_resource(time);
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    world.insert_resource(PrefabRegistry::new());
    world.insert_resource(PhysicsConfig {
        gravity: Vec2::ZERO,
        ..PhysicsConfig::default()
    });
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["spot"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new()
        .with_stat("mana", 0.0, 100.0)
        .build(&mut schedule, &mut world);
    PhysicsPlugin.build(&mut schedule, &mut world);
    AimPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    CapPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

/// A place of `prefab` at any distance.
fn place_of(prefab: &str) -> Payload {
    Payload::Place(Box::new(Place::new(prefab)))
}

/// The nearest `spot`.
fn at_spot() -> AbilityTarget {
    AbilityTarget::Nearest {
        filter: TagFilter::new().all(["spot"]),
        range: None,
    }
}

#[test]
fn a_place_sets_the_prefab_down_at_the_aims_point() {
    use tungsten_core::physics::{Collider, RigidBodyBundle};
    use tungsten_core::{CameraState, InputState};
    let (mut world, mut schedule) = place_rig();
    // A body's centre is its offset; a bodiless sprite's its drawn centre.
    prefab(
        &mut world,
        "salt",
        json!({ "tag": "salt", "components": { "rigid_body": {
            "kind": "static", "shape": { "kind": "aabb", "half_extents": [4, 4] }, "offset": [0, -4]
        } } }),
    );
    sprite(&mut world, "glyph", [8, 6], None);
    prefab(
        &mut world,
        "glyph",
        json!({ "tag": "glyph", "sprite": { "asset_id": "glyph" } }),
    );
    let salt = insert(
        &mut world,
        "salt",
        Ability::new()
            .with_target(at_spot())
            .with_payload(Payload::Place(Box::new(Place::new("salt").within(300.0)))),
    );
    let glyph = insert(
        &mut world,
        "glyph",
        Ability::new().with_payload(place_of("glyph")),
    );
    // The cursor at (60, 30) in the world.
    world.insert_resource(CameraState::new());
    let mut input = InputState::new();
    input.update_cursor_position(60.0, 30.0);
    world.insert_resource(input);
    let user = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(salt).with(glyph), Aim::cursor()),
    );
    // A spot on a dynamic body whose centre sits 8 px above its point.
    let spot = world.spawn_with(RigidBodyBundle::dynamic(
        Position(Vec2::new(100.0, 50.0)),
        Collider::circle(4.0).with_offset(Vec2::new(0.0, -8.0)),
    ));
    world.insert(spot, Tags::new(["spot"]));
    steps(&mut world, &mut schedule, 1);
    let mark = centre_of(&world, spot).unwrap();
    assert_eq!(mark, Vec2::new(100.0, 42.0));
    assert_eq!(use_ability(&mut world, user, "salt"), Used::Used);
    assert_eq!(use_ability(&mut world, user, "glyph"), Used::Used);
    flush(&mut world);
    let [salt] = tagged(&world, "salt")[..] else {
        panic!("one salt");
    };
    assert_eq!(
        point_of(&world, salt),
        Some(Vec2::new(100.0, 46.0)),
        "its point the target's centre less its offset"
    );
    assert_eq!(centre_of(&world, salt), Some(mark), "within its range");
    assert_eq!(
        world
            .get::<crate::Source>(salt)
            .map(|source| source.entity()),
        Some(user),
        "from the user"
    );
    let [glyph] = tagged(&world, "glyph")[..] else {
        panic!("one glyph");
    };
    assert_eq!(
        centre_of(&world, glyph),
        Some(Vec2::new(60.0, 30.0)),
        "a bodiless sprite's drawn centre on the cursor's point"
    );
}

#[test]
fn a_place_is_refused_with_no_point_no_room_or_at_its_cap() {
    use crate::react::cues::KitCues;
    use tungsten_core::physics::{Collider, RigidBodyBundle};
    use tungsten_core::{LayerKind, TileProps, TilemapData, TilemapInstance, TilemapRegistry};
    let (mut world, mut schedule) = place_rig();
    let capped =
        |group: &str, max: u32, past: &str| json!({ "group": group, "max": max, "past": past });
    for (id, components) in [
        (
            "block",
            json!({ "rigid_body": { "kind": "static", "shape": { "kind": "aabb", "half_extents": [4, 4] } } }),
        ),
        ("claim", json!({ "cap": capped("claims", 1, "refuse") })),
        ("seal", json!({ "cap": capped("seals", 1, "oldest") })),
        ("pair", json!({ "cap": capped("pairs", 1, "refuse") })),
        ("trio", json!({ "cap": capped("trios", 1, "refuse") })),
        ("keep", json!({ "cap": capped("mixed", 1, "oldest") })),
        (
            "broken_keep",
            json!({ "cap": capped("mixed", 1, "oldest"), "nonesuch": {} }),
        ),
        ("ward", json!({ "cap": capped("mixed", 2, "refuse") })),
    ] {
        prefab(
            &mut world,
            id,
            json!({ "tag": id, "components": components }),
        );
    }
    // The refused abilities have a cooldown, two charges and a cost, so a
    // refusal shows nothing spent; the free ones set the scene.
    let dear = |payload: &[Payload]| {
        payload.iter().cloned().fold(
            Ability::new()
                .with_target(at_spot())
                .with_cooldown(1.0)
                .with_charges(2, 10.0, false)
                .with_cost("mana", 1.0),
            Ability::with_payload,
        )
    };
    let free = |payload: Payload| Ability::new().with_target(at_spot()).with_payload(payload);
    let spawn = |id: &str| Payload::Spawn {
        prefab: id.to_string(),
        speed: 0.0,
        offset: 0.0,
    };
    let mut abilities = Abilities::new();
    for (name, ability) in [
        // Its own aim, which it lacks: no point.
        (
            "aimless",
            Ability::new()
                .with_cooldown(1.0)
                .with_charges(2, 10.0, false)
                .with_cost("mana", 1.0)
                .with_payload(place_of("block")),
        ),
        (
            "near",
            dear(&[Payload::Place(Box::new(Place::new("block").within(50.0)))]),
        ),
        ("block", dear(&[place_of("block")])),
        ("claim", dear(&[place_of("claim")])),
        ("seal", dear(&[place_of("seal")])),
        ("pairs", dear(&[place_of("pair"), place_of("pair")])),
        ("spawn_then_place", dear(&[spawn("trio"), place_of("trio")])),
        ("mixed", dear(&[spawn("keep"), place_of("ward")])),
        (
            "mixed_broken",
            dear(&[spawn("broken_keep"), place_of("ward")]),
        ),
        ("free_block", free(place_of("block"))),
        ("free_claim", free(place_of("claim"))),
        ("free_seal", free(place_of("seal"))),
        ("free_ward", free(place_of("ward"))),
    ] {
        abilities = abilities.with(insert(&mut world, name, ability));
    }
    // A kinematic user with mana that names its refusals.
    let user = world.spawn_with(RigidBodyBundle::kinematic(
        Position(Vec2::ZERO),
        Collider::aabb(Vec2::new(6.0, 6.0)),
    ));
    world.insert(user, Transform::default());
    world.insert(user, abilities);
    world.insert(user, Stats::new().with("mana", 10.0));
    world.insert(
        user,
        Cues::new().on("ability_refused", [CueAction::counter_add("refused", 1)]),
    );
    let spot = at(&mut world, 0.0, 0.0, (Tags::new(["spot"]),));
    let aim = |world: &mut World, x: f32, y: f32| {
        world.insert(spot, Position(Vec2::new(x, y)));
        world.insert(spot, Transform::from_position(Vec2::new(x, y)));
    };
    // The blockers and what passes, each 100 px on along x.
    let body = |kind: fn(Position, Collider) -> RigidBodyBundle, x: f32| {
        kind(
            Position(Vec2::new(x, 0.0)),
            Collider::aabb(Vec2::new(6.0, 6.0)),
        )
    };
    world.spawn_with(body(RigidBodyBundle::r#static, 200.0));
    world.spawn_with(body(RigidBodyBundle::kinematic, 300.0));
    world.spawn_with(body(RigidBodyBundle::dynamic, 500.0));
    world.spawn_with(body(RigidBodyBundle::sensor, 600.0));
    // A solid tile's cell centred at (400, 0), a one-way one's at (700, 0).
    let mut tiles = TilemapRegistry::new();
    for (id, one_way) in [("solid", false), ("ledge", true)] {
        let mut map = TilemapData::new(16, 16, 1, 1);
        let tile = map.add_tile("stone");
        map.set_tile_props(tile, {
            let mut props = TileProps::default();
            props.one_way = one_way;
            props
        });
        let layer = map.add_layer("ground", LayerKind::Collision);
        map.fill(layer, tile);
        tiles.insert(id.to_owned(), map);
    }
    world.insert_resource(tiles);
    world.spawn_with((TilemapInstance::new("solid", Vec2::new(392.0, -8.0)),));
    world.spawn_with((TilemapInstance::new("ledge", Vec2::new(692.0, -8.0)),));
    steps(&mut world, &mut schedule, 1);

    let spent = |world: &World, name: &str| {
        let abilities = world.get::<Abilities>(user).unwrap();
        (
            abilities.ready(name),
            abilities.charges(name),
            mana(world, user),
        )
    };
    let reasons = |world: &mut World| -> Vec<u8> {
        world
            .resource_mut::<KitCues>()
            .0
            .drain(..)
            .map(|cue| cue.reason)
            .collect()
    };
    let refuse = |world: &mut World, name: &str, at: [f32; 2], expected: Used, reason: u8| {
        aim(world, at[0], at[1]);
        assert_eq!(use_ability(world, user, name), expected, "{name} at {at:?}");
        assert_eq!(
            spent(world, name),
            (true, Some(2), Some(10.0)),
            "{name}: nothing spent"
        );
        assert_eq!(reasons(world), [reason], "{name}: its reason pushed");
    };
    // No point, or one past the range.
    refuse(&mut world, "aimless", [0.0, 0.0], Used::NoTarget, 4);
    refuse(&mut world, "near", [100.0, 0.0], Used::NoTarget, 4);
    // No room on a static body, a kinematic one and a solid tile.
    for x in [200.0, 300.0, 400.0] {
        refuse(&mut world, "block", [x, 0.0], Used::NoRoom, 5);
    }
    // Room over a dynamic body, a sensor, a one-way tile and its user.
    for x in [500.0, 600.0, 700.0, 0.0] {
        aim(&mut world, x, 0.0);
        assert_eq!(
            use_ability(&mut world, user, "free_block"),
            Used::Used,
            "at {x}"
        );
    }
    flush(&mut world);
    assert_eq!(tagged(&world, "block").len(), 4);
    // At a full `refuse` cap.
    aim(&mut world, 0.0, 100.0);
    assert_eq!(use_ability(&mut world, user, "free_claim"), Used::Used);
    flush(&mut world);
    refuse(&mut world, "claim", [0.0, 100.0], Used::Capped, 6);
    // At an `oldest` cap full of this frame's admissions.
    assert_eq!(use_ability(&mut world, user, "free_seal"), Used::Used);
    refuse(&mut world, "seal", [0.0, 100.0], Used::Capped, 6);
    // Two places into one `max: 1` group, and a spawn then a place.
    refuse(&mut world, "pairs", [0.0, 100.0], Used::Capped, 6);
    refuse(
        &mut world,
        "spawn_then_place",
        [0.0, 100.0],
        Used::Capped,
        6,
    );
    // An `oldest` `max: 1` spawn, then a `refuse` `max: 2` place, into a
    // group of two, whether or not the spawn's prefab prepares.
    for _ in 0..2 {
        assert_eq!(use_ability(&mut world, user, "free_ward"), Used::Used);
    }
    flush(&mut world);
    refuse(&mut world, "mixed", [0.0, 100.0], Used::Capped, 6);
    refuse(&mut world, "mixed_broken", [0.0, 100.0], Used::Capped, 6);
    flush(&mut world);
    let counts: Vec<usize> = ["claim", "seal", "pair", "trio", "keep", "ward"]
        .iter()
        .map(|id| tagged(&world, id).len())
        .collect();
    assert_eq!(counts, [1, 1, 0, 0, 0, 2], "nothing more spawned");
}

/// The clips `caster_idle` and `caster_cast` and the sprite `cinder_icon`
/// in `world`, for a look's load check.
fn look_assets(world: &mut World) {
    use tungsten_core::assets::AnimationFrame;
    use tungsten_core::{AnimationData, AnimationRegistry, SpriteAssetId};
    let mut clips = AnimationRegistry::new();
    for (id, first) in [("caster_idle", 0), ("caster_cast", 4)] {
        let frames = vec![AnimationFrame {
            sprite: SpriteAssetId::new(first),
            duration_ms: 100,
            sound: None,
        }];
        clips.insert(
            id.to_string(),
            AnimationData {
                looping: false,
                frames,
            },
        );
    }
    world.insert_resource(clips);
    let mut assets = AssetRegistry::new();
    assets.intern_sprite("cinder_icon");
    world.insert_resource(assets);
}

fn puff() -> Payload {
    Payload::Spawn {
        prefab: "puff".to_string(),
        speed: 0.0,
        offset: 0.0,
    }
}

#[test]
fn a_use_plays_its_clip_and_names_its_icon() {
    use crate::present::character::{CharacterAnimator, Clips};
    let (mut world, _) = rig();
    look_assets(&mut world);
    let cast = insert(
        &mut world,
        "cast",
        Ability::new()
            .with_payload(puff())
            .with_icon("cinder_icon")
            .with_clip("caster_cast"),
    );
    let caster = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(cast.clone()),
            CharacterAnimator::new("caster_idle"),
        ),
    );
    let post = at(&mut world, 50.0, 0.0, (Abilities::new().with(cast),));
    assert_eq!(use_ability(&mut world, caster, "cast"), Used::Used);
    assert_eq!(
        world.get::<CharacterAnimator>(caster).unwrap().playing(),
        Some(&Clips::one("caster_cast"))
    );
    assert!(skipped(&world, caster).is_empty());
    assert_eq!(use_ability(&mut world, post, "cast"), Used::Used);
    assert_eq!(skipped(&world, post), [("clip", NO_ANIMATOR)]);
    let data = world.resource::<DataRegistry>();
    let abilities = world.get::<Abilities>(caster).unwrap();
    assert_eq!(abilities.icon(data, "cast"), Some("cinder_icon"));
    assert_eq!(
        abilities.clip(data, "cast"),
        Some(&Clips::one("caster_cast"))
    );
    assert_eq!(abilities.icon(data, "wand"), None, "not owned");

    // The data form, the load's check, and a plain ability's bytes.
    let shown: Ability = serde_json::from_value(json!({
        "payload": [{ "impulse": 0 }],
        "icon": "cinder_icon",
        "clip": { "aim": ["caster_idle", "caster_cast"] }
    }))
    .unwrap();
    assert_eq!(serde_json::to_value(&shown).unwrap()["icon"], "cinder_icon");
    shown.check(&world).unwrap();
    for (ability, field, id) in [
        (shown.clone().with_icon("cinder_icn"), "icon", "cinder_icn"),
        (shown.clone().with_clip("caster_cst"), "clip", "caster_cst"),
    ] {
        let error = ability.check(&world).unwrap_err();
        assert_eq!((error.field.as_str(), error.id.as_str()), (field, id));
    }
    let plain = serde_json::to_value(Ability::new().with_payload(puff())).unwrap();
    assert!(plain.get("icon").is_none() && plain.get("clip").is_none());
}

#[test]
fn an_inline_abilitys_look_is_shared_across_the_tick() {
    let (mut world, mut schedule) = rig();
    let cast = Ability::new()
        .with_payload(puff())
        .with_icon("cinder_icon")
        .with_clip("caster_cast")
        .with_blocked_by(["status.overheated"]);
    let caster = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(DataRef::inline(cast)),),
    );
    let shared = |world: &World| {
        world.get::<Abilities>(caster).unwrap().entries[0]
            .ability
            .as_inline()
            .unwrap()
            .shared
            .clone()
            .unwrap()
    };
    let before = shared(&world);
    steps(&mut world, &mut schedule, 2);
    assert!(
        Arc::ptr_eq(&before, &shared(&world)),
        "the ticker's clone copies the pointer"
    );
    assert_eq!(std::mem::size_of::<Option<Arc<AbilityShared>>>(), 8);
}

#[test]
fn an_id_backed_look_reads_before_a_tick_and_after_a_reload() {
    use crate::present::character::Clips;
    let (mut world, mut schedule) = rig();
    insert(
        &mut world,
        "cinder",
        Ability::new()
            .with_payload(puff())
            .with_icon("cinder_icon")
            .with_clip("caster_cast"),
    );
    let caster = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(DataRef::by_id("cinder")),),
    );
    let read = |world: &World| {
        let data = world.resource::<DataRegistry>();
        let abilities = world.get::<Abilities>(caster).unwrap();
        (
            abilities.icon(data, "cinder").map(str::to_owned),
            abilities.clip(data, "cinder").cloned(),
        )
    };
    assert_eq!(
        read(&world),
        (Some("cinder_icon".into()), Some(Clips::one("caster_cast"))),
        "before its first tick"
    );
    // A reload replaces the entry: the next read shows it.
    insert(
        &mut world,
        "cinder",
        Ability::new().with_payload(puff()).with_icon("ember_icon"),
    );
    assert_eq!(read(&world), (Some("ember_icon".into()), None));
    steps(&mut world, &mut schedule, 1);
    assert_eq!(read(&world), (Some("ember_icon".into()), None));
}

#[test]
fn the_payload_keeps_its_size() {
    assert_eq!(std::mem::size_of::<Payload>(), 32);
}

// Sexton's step 8 (SX7): a tag on its user blocks an ability.

/// Every puff there is.
fn puffs(world: &World) -> usize {
    tagged(world, "puff").len()
}

/// Puts the lock's tag on `entity`, or takes it off.
fn heat(world: &mut World, entity: Entity, hot: bool) {
    let tags = world.get_mut::<Tags>(entity).unwrap();
    if hot {
        tags.insert("status.overheated");
    } else {
        tags.remove("status.overheated");
    }
}

#[test]
fn a_carried_tag_blocks_a_use_before_its_cooldown_and_spends_nothing() {
    let (mut world, mut schedule) = rig();
    let piston = insert(
        &mut world,
        "piston",
        Ability::new()
            .with_cost("mana", 3.0)
            .with_cooldown(1.0)
            .with_charges(2, 10.0, false)
            .with_blocked_by(["status.swift", "status.overheated"])
            .with_payload(puff()),
    );
    let smith = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(piston),
            Stats::new().with("mana", 10.0),
            Tags::new(["team.player", "status.overheated"]),
        ),
    );
    steps(&mut world, &mut schedule, 1);
    let held = |world: &World| {
        let abilities = world.get::<Abilities>(smith).unwrap();
        (
            mana(world, smith),
            abilities.cooldown_left("piston"),
            abilities.charges("piston"),
        )
    };
    let whole = (Some(10.0), Some(0.0), Some(2));
    assert_eq!(held(&world), whole);
    assert_eq!(use_ability(&mut world, smith, "piston"), Used::Blocked);
    assert_eq!(held(&world), whole, "nothing spent, no cooldown started");
    assert!(uses(&world).is_empty());
    flush(&mut world);
    assert_eq!(puffs(&world), 0);
    // `ready` has no World to read the lock from.
    assert!(world.get::<Abilities>(smith).unwrap().ready("piston"));
    // The lock lifts with the tag.
    heat(&mut world, smith, false);
    assert_eq!(use_ability(&mut world, smith, "piston"), Used::Used);
    assert_eq!(held(&world), (Some(7.0), Some(1.0), Some(1)));
    assert_eq!(use_ability(&mut world, smith, "piston"), Used::NotReady);
    // Both refuse it now: the lock is the reason given.
    heat(&mut world, smith, true);
    assert_eq!(use_ability(&mut world, smith, "piston"), Used::Blocked);
    assert_eq!(held(&world), (Some(7.0), Some(1.0), Some(1)));
    // Without tags, nothing blocks it.
    world.remove_component::<Tags>(smith);
    steps(&mut world, &mut schedule, 61);
    assert_eq!(use_ability(&mut world, smith, "piston"), Used::Used);
}

#[test]
fn a_burst_already_begun_runs_on_under_a_block() {
    // A burst's later runs, then a timed use's payload past its wind-up,
    // each with the steps its last leaves within.
    let burst = Ability::new()
        .with_payload(puff())
        .with_weapon(Weapon::new().with_burst(3, 2.0 * STEP));
    for (ability, runs, within) in [(burst, 3, 5), (timed(), 1, 22)] {
        let (mut world, mut schedule) = rig();
        let ability = ability.with_blocked_by(["status.overheated"]);
        let user = quickened(&mut world, Abilities::new().with(DataRef::inline(ability)));
        world.insert(user, Tags::default());
        assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
        heat(&mut world, user, true);
        steps(&mut world, &mut schedule, within);
        assert_eq!(puffs(&world), runs);
        // Over, its next use is refused.
        steps(&mut world, &mut schedule, 30);
        assert_eq!(use_ability(&mut world, user, "#0"), Used::Blocked);
        steps(&mut world, &mut schedule, 30);
        assert_eq!(puffs(&world), runs);
    }
}

#[test]
fn a_charge_released_under_a_block_is_dropped() {
    let (mut world, mut schedule) = rig();
    let bow = Ability::new()
        .with_trigger(Trigger::Held("fire".to_string()))
        .with_blocked_by(["status.overheated"])
        .with_weapon(Weapon::new().with_charge_level(2.0 * STEP, [puff()]));
    let archer = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(DataRef::inline(bow)),
            Intent::default(),
            Tags::default(),
        ),
    );
    // Holds the bow four steps, then lets go.
    let mut draw = |world: &mut World| {
        for i in 1..=5 {
            world
                .get_mut::<Intent>(archer)
                .unwrap()
                .set_slot("fire", i <= 4, i == 1);
            steps(world, &mut schedule, 1);
        }
        steps(world, &mut schedule, 3);
    };
    heat(&mut world, archer, true);
    draw(&mut world);
    assert_eq!(puffs(&world), 0, "let go under the lock");
    // Dropped, not kept for when the lock lifts.
    heat(&mut world, archer, false);
    assert_eq!(use_ability(&mut world, archer, "#0"), Used::NotReady);
    draw(&mut world);
    assert_eq!(puffs(&world), 1, "the next draw's alone");
}

#[test]
fn a_block_reads_a_sim_bands_tag_at_the_hour_of_the_use() {
    use crate::sim::{SimClock, SimPlugin, SimState};
    let (mut world, mut schedule) =
        rig_with(|schedule, world| SimPlugin::new().build(schedule, world));
    // Heat that rises past the tag's band within half an hour, and heat
    // that falls out of it.
    for (id, rate) in [("heating", 1.0), ("cooling", -1.0)] {
        let effect: Effect = serde_json::from_value(json!({
            "intensity": { "max": 1, "rate": rate },
            "bands": [{ "at": 0.5, "grant": ["status.overheated"] }]
        }))
        .unwrap();
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    insert(
        &mut world,
        "piston",
        Ability::new()
            .with_blocked_by(["status.overheated"])
            .with_payload(puff()),
    );
    let smiths = [("heating", 0.25), ("cooling", 0.9)].map(|(id, amount)| {
        let smith = at(
            &mut world,
            0.0,
            0.0,
            (
                Abilities::new().with(DataRef::by_id("piston")),
                Stats::new(),
                SimState::new(),
                Tags::default(),
            ),
        );
        (smith, id, amount)
    });
    steps(&mut world, &mut schedule, 1);
    for (smith, id, amount) in smiths {
        EffectRequest::new(smith, DataRef::by_id(id))
            .with_amount(amount)
            .apply(&mut world);
    }
    steps(&mut world, &mut schedule, 1);
    let hot = |world: &World| {
        smiths.map(|(smith, ..)| world.get::<Tags>(smith).unwrap().has("status.overheated"))
    };
    assert_eq!(hot(&world), [false, true]);
    // Half an hour on, as a load of a later clock leaves it: no step has
    // run, so neither crossing is in the tags yet.
    let mut clock = serde_json::to_value(world.resource::<SimClock>()).unwrap();
    clock["now"] = json!(world.resource::<SimClock>().now() + 1_800_000);
    *world.resource_mut::<SimClock>() = serde_json::from_value(clock).unwrap();
    assert_eq!(hot(&world), [false, true]);
    let used = smiths.map(|(smith, ..)| use_ability(&mut world, smith, "piston"));
    assert_eq!(used, [Used::Blocked, Used::Used]);
    assert_eq!(hot(&world), [true, false], "each settled at its use");
}

/// The refusals sent since `cursor` last read.
fn refusals(world: &World, cursor: &mut EventCursor<AbilityRefused>) -> Vec<AbilityRefused> {
    let queue = world.resource::<EventQueue<AbilityRefused>>();
    cursor.read(queue).cloned().collect()
}

/// Sexton's step 8f: each refused use of an ability its user owns goes out
/// with its reason, the stat its cost wanted and the first by name of the
/// tags carried that block it.
#[test]
fn a_refused_use_tells_its_reason_its_stat_and_the_tag_that_blocked_it() {
    use tungsten_core::physics::{Collider, RigidBodyBundle};
    let (mut world, mut schedule) = place_rig();
    world.register_event::<AbilityRefused>();
    let claim = json!({ "cap": { "group": "claims", "max": 1, "past": "refuse" } });
    let shape = json!({ "kind": "aabb", "half_extents": [4, 4] });
    let block = json!({ "rigid_body": { "kind": "static", "shape": shape } });
    for (id, components) in [("claim", claim), ("block", block)] {
        let data = json!({ "tag": id, "components": components });
        prefab(&mut world, id, data);
    }
    let armed = || Ability::new().with_payload(Payload::Hitbox(0.1));
    let put = |id: &str| {
        let ability = Ability::new().with_target(at_spot());
        ability.with_payload(place_of(id))
    };
    let locks = ["team.enemy", "status.swift", "status.overheated"];
    let mut abilities = Abilities::new();
    for (name, ability) in [
        ("cool", armed().with_cooldown(1.0)),
        ("spent", armed().with_charges(1, 100.0, false)),
        ("dear", armed().with_cost("mana", 50.0)),
        ("lost", armed().with_target(AbilityTarget::Aim)),
        ("hot", armed().with_blocked_by(locks)),
        ("claim", put("claim")),
        ("block", put("block")),
    ] {
        abilities = abilities.with(insert(&mut world, name, ability));
    }
    let stats = Stats::new().with("mana", 5.0);
    // Two of the three locks, so not the first of them by name.
    let carried = Tags::new([locks[0], locks[1]]);
    let hero = at(&mut world, 0.0, 0.0, (abilities, stats, carried));
    // Open ground, then a wall.
    let spot = at(&mut world, 0.0, 100.0, (Tags::new(["spot"]),));
    let wall = Vec2::new(200.0, 0.0);
    let size = Collider::aabb(Vec2::splat(6.0));
    world.spawn_with(RigidBodyBundle::r#static(Position(wall), size));
    steps(&mut world, &mut schedule, 1);

    let mut cursor = EventCursor::new();
    for name in ["cool", "spent", "claim"] {
        assert_eq!(use_ability(&mut world, hero, name), Used::Used, "{name}");
    }
    flush(&mut world);
    assert_eq!(refusals(&world, &mut cursor), [], "each of them ran");
    for (name, reason, stat, tag) in [
        ("cool", Used::NotReady, None, None),
        ("spent", Used::NoCharge, None, None),
        ("dear", Used::NoCost, Some("mana"), None),
        ("lost", Used::NoTarget, None, None),
        ("hot", Used::Blocked, None, Some("status.swift")),
        ("claim", Used::Capped, None, None),
        ("block", Used::NoRoom, None, None),
    ] {
        if name == "block" {
            world.insert(spot, Position(wall));
            world.insert(spot, Transform::from_position(wall));
        }
        assert_eq!(use_ability(&mut world, hero, name), reason, "{name}");
        let told = AbilityRefused {
            entity: hero,
            name: name.to_owned(),
            reason,
            stat: stat.map(str::to_owned),
            tag: tag.map(str::to_owned),
        };
        assert_eq!(refusals(&world, &mut cursor), [told]);
    }
    assert_eq!(use_ability(&mut world, hero, "sword"), Used::NoAbility);
    assert_eq!(refusals(&world, &mut cursor), [], "it owns no sword");
}

/// Sexton's step 8f: a World whose game has not asked for the event builds
/// none; one that has is told of each step a held trigger is refused in.
#[test]
fn no_refused_use_is_told_without_its_queue() {
    let (mut world, mut schedule) = rig();
    let dear = Ability::new()
        .with_trigger(Trigger::Held("fire".to_string()))
        .with_cost("mana", 50.0)
        .with_payload(Payload::Hitbox(0.1));
    let abilities = Abilities::new().with(DataRef::inline(dear));
    let stats = Stats::new().with("mana", 5.0);
    let hero = at(&mut world, 0.0, 0.0, (abilities, stats, Intent::default()));
    let intent = world.get_mut::<Intent>(hero).unwrap();
    intent.set_slot("fire", true, true);
    assert_eq!(use_ability(&mut world, hero, "#0"), Used::NoCost);
    steps(&mut world, &mut schedule, 2);
    assert!(!world.has_resource::<EventQueue<AbilityRefused>>());

    world.register_event::<AbilityRefused>();
    let mut cursor = EventCursor::new();
    for _ in 0..3 {
        steps(&mut world, &mut schedule, 1);
        let told = refusals(&world, &mut cursor);
        assert_eq!(told.len(), 1, "one a step held");
        assert_eq!(told[0].reason, Used::NoCost);
        assert_eq!(told[0].stat.as_deref(), Some("mana"));
    }
}

#[test]
fn blocked_by_round_trips_and_its_tags_are_declared() {
    let (world, _) = rig();
    let piston: Ability = serde_json::from_value(json!({
        "blocked_by": ["status.swift", "status.overheated", "status.swift"],
        "payload": [{ "hitbox": 0.1 }]
    }))
    .unwrap();
    assert_eq!(piston.blocked_by(), ["status.overheated", "status.swift"]);
    assert_eq!(
        piston,
        Ability::new()
            .with_payload(Payload::Hitbox(0.1))
            .with_blocked_by(["status.swift"])
            .with_blocked_by(["status.overheated", "status.swift"]),
        "sorted, each once, a second call adding to the first"
    );
    piston.check(&world).unwrap();
    let data = serde_json::to_value(&piston).unwrap();
    assert_eq!(
        data["blocked_by"],
        json!(["status.overheated", "status.swift"])
    );
    assert_eq!(serde_json::from_value::<Ability>(data).unwrap(), piston);
    // One with none writes none, an icon beside it or not.
    let plain = Ability::new().with_payload(puff());
    for ability in [plain.clone(), plain.clone().with_icon("cinder_icon")] {
        assert!(ability.blocked_by().is_empty());
        let data = serde_json::to_value(&ability).unwrap();
        assert!(data.get("blocked_by").is_none(), "{data}");
    }
    let none: Ability = serde_json::from_value(json!({
        "blocked_by": [],
        "payload": [{ "spawn": { "prefab": "puff" } }]
    }))
    .unwrap();
    assert_eq!(none, plain);
    // A name that is no tag's, at the parse; one undeclared, at the load.
    let error = serde_json::from_value::<Ability>(json!({
        "blocked_by": ["status.swift", "Overheated"],
        "payload": [{ "hitbox": 0.1 }]
    }))
    .unwrap_err()
    .to_string();
    assert!(
        error.starts_with("blocked_by: `Overheated` is not a tag name"),
        "{error}"
    );
    let error = plain
        .with_blocked_by(["status.overheated", "status.unheard"])
        .check(&world)
        .unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.id.as_str()),
        ("blocked_by.1", "status.unheard")
    );
}

#[test]
fn an_ability_keeps_its_size_with_a_block() {
    // Beside the icon and the clip, behind their one pointer.
    assert_eq!(std::mem::size_of::<Ability>(), 296);
}

// 7.13c: a scaled prefab's centred spawn, by its drawn centre.

#[test]
fn a_scaled_prefab_spawns_by_its_scaled_centre() {
    let (mut world, mut schedule) = rig();
    sprite(&mut world, "missile", [64, 64], None);
    prefab(
        &mut world,
        "missile",
        json!({ "tag": "missile", "sprite": { "asset_id": "missile" }, "scale": [0.625, 0.625] }),
    );
    assert_eq!(
        crate::motion::drive::prefab_centre(&world, "missile"),
        Vec2::new(20.0, 20.0),
        "its 64 px sprite at 0.625"
    );
    let cast = insert(
        &mut world,
        "cast",
        Ability::new().with_payload(spawn_of("missile", true, 0.0)),
    );
    let caster = world.spawn_with((
        Position(Vec2::new(100.0, 100.0)),
        Abilities::new().with(cast),
        Intent::default(),
    ));
    assert_eq!(use_ability(&mut world, caster, "cast"), Used::Used);
    steps(&mut world, &mut schedule, 1);
    let missile = tagged(&world, "missile")[0];
    assert_eq!(
        (
            world.get::<Transform>(missile).unwrap().position,
            centre_of(&world, missile).unwrap()
        ),
        (Vec2::new(80.0, 80.0), Vec2::new(100.0, 100.0)),
        "its drawn centre on the caster's"
    );
}

// 7.13d's toys and data: a bodiless sprite's centre by its noted size.

#[test]
fn a_centred_spawn_centres_a_bodiless_sprite_by_its_noted_size() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(AssetRegistry::new());
    for id in ["missile", "glow", "spark"] {
        prefab(
            &mut world,
            id,
            json!({ "tag": id, "sprite": { "asset_id": id }, "scale": [0.625, 0.625] }),
        );
    }
    // Headless, the missile's 64 × 64 art noted, never registered.
    let assets = world.resource_mut::<AssetRegistry>();
    assets.note_sprite_size("missile", 64, 64, None);
    // Noted at 64 but registered at 32: the registered size wins.
    assets.note_sprite_size("glow", 64, 64, None);
    sprite(&mut world, "glow", [32, 32], None);
    // The spark is neither noted nor registered.
    world.resource_mut::<AssetRegistry>().intern_sprite("spark");
    let mut placed = Vec::new();
    for id in ["missile", "glow", "spark"] {
        let cast = insert(
            &mut world,
            id,
            Ability::new().with_payload(spawn_of(id, true, 0.0)),
        );
        let caster = world.spawn_with((
            Position(Vec2::new(100.0, 100.0)),
            Abilities::new().with(cast),
            Intent::default(),
        ));
        assert_eq!(use_ability(&mut world, caster, id), Used::Used);
        steps(&mut world, &mut schedule, 1);
        let spawned = tagged(&world, id)[0];
        placed.push(world.get::<Transform>(spawned).unwrap().position);
    }
    assert_eq!(
        placed,
        [
            Vec2::new(80.0, 80.0),
            Vec2::new(90.0, 90.0),
            Vec2::new(100.0, 100.0)
        ],
        "the noted 64 px at 0.625 puts its point 20, 20 short of the caster's \
         centre; the registered 32 px wins at 10, 10; with neither, the caster's centre"
    );
}

// 7.13c's foes: a bodiless prefab's centre from its own shapes.

#[test]
fn a_bodiless_prefab_centres_on_its_shapes_offset() {
    use crate::motion::drive::prefab_centre;
    let (mut world, mut schedule) = rig();
    crate::PickupPlugin.build(&mut schedule, &mut world);
    crate::HitPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    // No art loaded: the orb's and the dart's sprites are never registered.
    prefab(
        &mut world,
        "orb",
        json!({ "tag": "orb", "sprite": { "asset_id": "orb" },
                "components": { "pickup": { "shape": { "circle": 6 }, "offset": [6, 6] } } }),
    );
    prefab(
        &mut world,
        "dart",
        json!({ "tag": "dart", "sprite": { "asset_id": "dart" },
                "components": { "hitbox": { "shape": { "aabb": [8, 2] }, "offset": [8, 2], "damage": 1 } } }),
    );
    // A body's offset first, over its hurtbox's; a projectile's own shape's;
    // with neither, its sprite's drawn centre, else its point.
    prefab(
        &mut world,
        "rock",
        json!({ "tag": "rock", "components": {
            "rigid_body": { "kind": "dynamic", "shape": { "kind": "circle", "radius": 4 }, "offset": [4, 4] },
            "hurtbox": { "shape": { "circle": 4 }, "offset": [9, 9] } } }),
    );
    prefab(
        &mut world,
        "pellet",
        json!({ "tag": "pellet", "components": {
            "projectile": { "shape": { "circle": 2 }, "offset": [3, 1] } } }),
    );
    sprite(&mut world, "mote", [8, 6], None);
    prefab(
        &mut world,
        "mote",
        json!({ "tag": "mote", "sprite": { "asset_id": "mote" } }),
    );
    prefab(&mut world, "speck", json!({ "tag": "speck" }));
    let centres =
        ["orb", "dart", "rock", "pellet", "mote", "speck"].map(|id| prefab_centre(&world, id));
    assert_eq!(
        centres,
        [
            Vec2::new(6.0, 6.0),
            Vec2::new(8.0, 2.0),
            Vec2::new(4.0, 4.0),
            Vec2::new(3.0, 1.0),
            Vec2::new(4.0, 3.0),
            Vec2::ZERO,
        ]
    );
    // Spawned centred by a user at (100, 50), each shape's centre on the
    // user's.
    let drop = insert(
        &mut world,
        "drop",
        Ability::new().with_payload(spawn_of("orb", true, 0.0)),
    );
    let throw = insert(
        &mut world,
        "throw",
        Ability::new().with_payload(spawn_of("dart", true, 0.0)),
    );
    let user = at(
        &mut world,
        100.0,
        50.0,
        (Abilities::new().with(drop).with(throw), Intent::default()),
    );
    for (ability, prefab, shape) in [
        ("drop", "orb", Vec2::new(6.0, 6.0)),
        ("throw", "dart", Vec2::new(8.0, 2.0)),
    ] {
        assert_eq!(
            use_ability(&mut world, user, ability),
            Used::Used,
            "{ability}"
        );
        steps(&mut world, &mut schedule, 1);
        let [spawned] = tagged(&world, prefab)[..] else {
            panic!("one {prefab}");
        };
        let point = world.get::<Transform>(spawned).unwrap().position;
        assert_eq!(
            point + shape,
            Vec2::new(100.0, 50.0),
            "the {prefab}'s shape centred on the user"
        );
    }
}

// Redo 8.7's first plan, Step 2: a sheet's area and projectile speed at
// the spawns.

/// A World for a sheet's spawns: a fixed step, commands, a trace, no
/// gravity, the tags `spot`, `team.enemy` and `damage.fire` (a damage
/// type), and the stats, health, physics, motion, hit, aim, cue, ability
/// and cap plugins.
fn area_rig() -> (World, Schedule) {
    use crate::intent::aim::AimPlugin;
    use crate::lifecycle::cap::CapPlugin;
    use crate::overlap::hit::HitPlugin;
    use tungsten_core::physics::{PhysicsConfig, PhysicsPlugin};
    let mut world = World::new();
    let mut time = Time::new();
    time.set_fixed_step(STEP);
    world.insert_resource(time);
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    world.insert_resource(PrefabRegistry::new());
    world.insert_resource(PhysicsConfig {
        gravity: Vec2::ZERO,
        ..PhysicsConfig::default()
    });
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["spot", "team.enemy", "damage.fire"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    HealthPlugin.build(&mut schedule, &mut world);
    PhysicsPlugin.build(&mut schedule, &mut world);
    LinearMotionPlugin.build(&mut schedule, &mut world);
    HitPlugin.build(&mut schedule, &mut world);
    AimPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    CapPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "damage.fire": {} })).unwrap();
    world.resource_mut::<DataRegistry>().insert("types", types);
    (world, schedule)
}

/// `payload` as a skill dealing fire 1, with its own `lines`.
fn sheeted(payload: Payload, lines: Vec<SkillLine>) -> Ability {
    let skill = lines.into_iter().fold(
        crate::Skill::new().with_damage("damage.fire", 1.0, 1.0),
        crate::Skill::with_line,
    );
    Ability::new().with_payload(payload).with_skill(skill)
}

fn area_line(modifier: Modifier) -> SkillLine {
    SkillLine::stat(Stats::AREA, crate::Line::new(modifier))
}

/// Each `tag`ged entity's hitbox: its half extents and offset.
fn hitboxes(world: &World, tag: &str) -> Vec<(Vec2, Vec2)> {
    tagged(world, tag)
        .iter()
        .map(|&entity| {
            let hitbox = world.get::<Hitbox>(entity).unwrap();
            (hitbox.shape().shape().half_extents(), hitbox.offset())
        })
        .collect()
}

fn near(a: Vec2, b: Vec2) -> bool {
    a.abs_diff_eq(b, 1e-4)
}

#[test]
fn an_area_line_scales_a_spawned_hitbox_and_its_offset_by_its_root() {
    let (mut world, _) = area_rig();
    for (id, shape) in [
        ("nova", json!({ "circle": 10 })),
        ("slab", json!({ "aabb": [6, 3] })),
    ] {
        prefab(
            &mut world,
            id,
            json!({ "tag": id, "components": {
                "hitbox": { "shape": shape, "offset": [5, -2], "damage": 1 }
            } }),
        );
    }
    let wide = || vec![area_line(Modifier::Pct(0.44))];
    let user = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new()
            .with(DataRef::inline(sheeted(
                spawn_of("nova", false, 0.0),
                wide(),
            )))
            .with(DataRef::inline(sheeted(
                spawn_of("slab", false, 0.0),
                wide(),
            ))),),
    );
    for name in ["#0", "#1"] {
        assert_eq!(use_ability(&mut world, user, name), Used::Used);
    }
    flush(&mut world);
    // Area 1.44: each length times its root, 1.2.
    let [(radius, offset)] = hitboxes(&world, "nova")[..] else {
        panic!("one nova");
    };
    assert!(near(radius, Vec2::splat(12.0)), "{radius}");
    assert!(near(offset, Vec2::new(6.0, -2.4)), "{offset}");
    let [(half, offset)] = hitboxes(&world, "slab")[..] else {
        panic!("one slab");
    };
    assert!(near(half, Vec2::new(7.2, 3.6)), "{half}");
    assert!(near(offset, Vec2::new(6.0, -2.4)), "{offset}");
}

#[test]
fn an_area_line_scales_a_cones_reach() {
    use crate::overlap::cone::Cone;
    use crate::overlap::hit::Hurtbox;
    use crate::{Damaged, Intent};
    // A foe whose near edge is 111 px off, past the cone's 100.
    let struck = |lines: Vec<SkillLine>| {
        let (mut world, mut schedule) = area_rig();
        let cone = Cone::new(100.0, 10.0, 1.0).with_filter(TagFilter::new().all(["team.enemy"]));
        let mut intent = Intent::default();
        intent.set_aim(Some(Vec2::X));
        let user = at(
            &mut world,
            0.0,
            0.0,
            (
                Abilities::new().with(DataRef::inline(sheeted(
                    Payload::Cone(Box::new(cone)),
                    lines,
                ))),
                intent,
            ),
        );
        let foe = at(
            &mut world,
            115.0,
            0.0,
            (
                Tags::new(["team.enemy"]),
                Health::new(10.0),
                Hurtbox::new(HitShape::circle(4.0)),
            ),
        );
        step(&mut world, &mut schedule, STEP);
        assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
        step(&mut world, &mut schedule, STEP);
        world
            .resource::<EventQueue<Damaged>>()
            .iter()
            .any(|hit| hit.entity == foe)
    };
    assert!(!struck(Vec::new()), "out of the cone's 100 px");
    assert!(
        struck(vec![area_line(Modifier::Pct(0.44))]),
        "area 1.44 reaches 120 px"
    );
}

#[test]
fn a_lob_keeps_its_launch() {
    let launch = |lines: Vec<SkillLine>| {
        let (mut world, _) = physics_rig(STEP);
        prefab(
            &mut world,
            "shell",
            json!({ "tag": "shell", "components": {
                "linear_motion": { "velocity": [0, 0], "acceleration": [0, 300] }
            } }),
        );
        let lob = sheeted(
            Payload::SpawnWith(Box::new(
                SpawnWith::new("shell").with_lob(Lob::new(400.0, [0.2, 2.0])),
            )),
            lines,
        )
        .with_target(AbilityTarget::Nearest {
            filter: TagFilter::new().all(["team.enemy"]),
            range: None,
        });
        let thrower = at(
            &mut world,
            0.0,
            0.0,
            (Abilities::new().with(DataRef::inline(lob)),),
        );
        at(&mut world, 300.0, -40.0, (Tags::new(["team.enemy"]),));
        assert_eq!(use_ability(&mut world, thrower, "#0"), Used::Used);
        flush(&mut world);
        let [shell] = tagged(&world, "shell")[..] else {
            panic!("one shell");
        };
        world.get::<LinearMotion>(shell).unwrap().velocity()
    };
    let plain = launch(Vec::new());
    assert!(plain.length() > 0.0);
    let fast = SkillLine::stat(
        Stats::PROJECTILE_SPEED,
        crate::Line::new(Modifier::Pct(0.5)),
    );
    assert_eq!(launch(vec![fast]), plain, "a lob keeps its launch");
    // A spawn at a speed takes the lines, even to a stop, and not the
    // prefab's own velocity then.
    let (mut world, _) = rig();
    let halt = SkillLine::stat(
        Stats::PROJECTILE_SPEED,
        crate::Line::new(Modifier::Add(-1000.0)),
    );
    let shot = sheeted(
        Payload::Spawn {
            prefab: "bolt".to_string(),
            speed: 300.0,
            offset: 0.0,
        },
        vec![halt],
    );
    let mut intent = Intent::default();
    intent.set_aim(Some(Vec2::X));
    let user = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(DataRef::inline(shot)), intent),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    assert_eq!(bolts(&world).len(), 1);
    assert_eq!(
        bolts(&world)[0].1,
        Vec2::ZERO,
        "stopped, not the prefab's 100"
    );
}

#[test]
fn an_area_of_one_spawns_the_prefab_as_written() {
    let (mut world, _) = area_rig();
    prefab(
        &mut world,
        "nova",
        json!({ "tag": "nova", "components": {
            "hitbox": { "shape": { "circle": 10 }, "offset": [5, -2], "damage": 1 }
        } }),
    );
    prefab(
        &mut world,
        "dart",
        json!({ "tag": "dart", "components": {
            "hitbox": { "shape": { "circle": 2 }, "damage": 1 },
            "projectile": { "range": 600 }
        } }),
    );
    // No override at 1, nor on a projectile, whose own shape keeps its size.
    assert!(matches!(
        scaled_hitbox(&world, "nova", Vec2::ZERO, 1.0),
        Ok(None)
    ));
    assert!(matches!(
        scaled_hitbox(&world, "dart", Vec2::ZERO, 2.0),
        Ok(None)
    ));
    assert!(matches!(
        scaled_hitbox(&world, "nova", Vec2::ZERO, 2.0),
        Ok(Some(_))
    ));
    // A sheet without an area line spawns it as written.
    let user = at(
        &mut world,
        0.0,
        0.0,
        (Abilities::new().with(DataRef::inline(sheeted(
            spawn_of("nova", false, 0.0),
            Vec::new(),
        ))),),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    assert_eq!(
        hitboxes(&world, "nova"),
        [(Vec2::splat(10.0), Vec2::new(5.0, -2.0))]
    );
}

/// A prefab's `box` hitbox and body read its sprite (redo 8.3): an area
/// scales the hitbox's box and its centre with it, and a placement meets
/// the body's box at the prefab's scale.
#[test]
fn a_box_hitbox_scales_with_the_area_and_a_box_body_has_its_shape() {
    let (mut world, _) = area_rig();
    let mut assets = AssetRegistry::new();
    assets.note_sprite_shape(
        "slash",
        Some([0.0, 8.0]),
        std::collections::BTreeMap::new(),
        std::collections::BTreeMap::from([
            ("blade".to_owned(), [4.0, 0.0, 12.0, 8.0]),
            ("body".to_owned(), [0.0, 0.0, 6.0, 8.0]),
        ]),
    );
    world.insert_resource(assets);
    prefab(
        &mut world,
        "slash",
        json!({ "tag": "slash", "sprite": { "asset_id": "slash" }, "components": {
            "hitbox": { "box": "blade", "damage": 1 }
        } }),
    );
    prefab(
        &mut world,
        "golem",
        json!({ "tag": "golem", "sprite": { "asset_id": "slash" }, "scale": [2.0, 2.0],
            "components": { "rigid_body": { "kind": "dynamic", "box": "body" } } }),
    );
    // The blade, half (6, 4) at (10, -4) from the anchor, twice at an area
    // of 2, its centre with it.
    let prepared = scaled_hitbox(&world, "slash", Vec2::ZERO, 2.0)
        .unwrap()
        .expect("scaled");
    let mut buffer = CommandBuffer::new();
    let pending = buffer.spawn();
    prepared.insert_pending(&mut buffer, pending);
    world.flush(buffer);
    let hitbox = world.query::<&Hitbox>().next().unwrap();
    assert_eq!(
        (hitbox.shape().shape().half_extents(), hitbox.offset()),
        (Vec2::new(12.0, 8.0), Vec2::new(20.0, -8.0))
    );
    assert_eq!(
        crate::motion::drive::prefab_centre(&world, "slash"),
        Vec2::new(10.0, -4.0)
    );
    assert_eq!(
        crate::motion::drive::prefab_centre_scaled(&world, "slash", 2.0),
        Vec2::new(20.0, -8.0)
    );
    // The body's box at the prefab's scale, and its centre.
    assert_eq!(
        prefab_shape(&world, "golem"),
        Some(Shape::Aabb {
            half_extents: Vec2::new(6.0, 8.0)
        })
    );
    assert_eq!(
        crate::motion::drive::prefab_centre(&world, "golem"),
        Vec2::new(6.0, -8.0)
    );
}

#[test]
fn a_centred_spawn_and_a_place_keep_a_scaled_hitbox_centred() {
    let (mut world, mut schedule) = area_rig();
    prefab(
        &mut world,
        "ring",
        json!({ "tag": "ring", "components": {
            "hitbox": { "shape": { "circle": 6 }, "offset": [8, 2], "damage": 1 }
        } }),
    );
    // Area 4: its root 2.
    let four = || vec![area_line(Modifier::Mul(4.0))];
    let centred = sheeted(spawn_of("ring", true, 0.0), four());
    let placed = sheeted(place_of("ring"), four()).with_target(at_spot());
    let user = at(
        &mut world,
        100.0,
        50.0,
        (Abilities::new()
            .with(DataRef::inline(centred))
            .with(DataRef::inline(placed)),),
    );
    at(&mut world, 100.0, 50.0, (Tags::new(["spot"]),));
    steps(&mut world, &mut schedule, 1);
    for name in ["#0", "#1"] {
        assert_eq!(use_ability(&mut world, user, name), Used::Used, "{name}");
    }
    flush(&mut world);
    let rings = tagged(&world, "ring");
    assert_eq!(rings.len(), 2);
    for ring in rings {
        let hitbox = world.get::<Hitbox>(ring).unwrap();
        assert!(near(hitbox.offset(), Vec2::new(16.0, 4.0)));
        let centre = point_of(&world, ring).unwrap() + hitbox.offset();
        assert!(
            near(centre, Vec2::new(100.0, 50.0)),
            "its scaled hitbox's centre on the point: {centre}"
        );
    }
}

// Redo 8.7's first plan, Step 3: a timed use's wind-up, payloads and
// recovery.

/// A timed skill spawning a puff: §4.2's `use_time` 0.8 and `windup` 0.5,
/// 5 mana a use and two charges refilling in 10 s.
fn timed() -> Ability {
    Ability::new()
        .with_cost("mana", 5.0)
        .with_charges(2, 10.0, false)
        .with_payload(puff())
        .with_skill(
            crate::Skill::new()
                .with_damage("damage.fire", 1.0, 1.0)
                .with_use_time(0.8, 0.5),
        )
}

/// A holder of `abilities` with 100 mana and the wand's 11 % use speed:
/// §9.1's 0.8 / 1.11 s, 0.360 each side of the payload, so the payload
/// leaves at the 22nd step of 1/60 and the holder is free at the 44th.
fn quickened(world: &mut World, abilities: Abilities) -> Entity {
    let mut stats = Stats::new().with("mana", 100.0);
    stats.add_line(
        "use_speed",
        "item:quickened",
        crate::Line::new(Modifier::Pct(0.11)),
    );
    at(world, 0.0, 0.0, (abilities, stats))
}

fn busy(world: &World, entity: Entity) -> bool {
    world.get::<Abilities>(entity).unwrap().busy()
}

/// Each puff's delivery, by entity: whether it is marked repeated.
fn repeated(world: &World) -> Vec<bool> {
    tagged(world, "puff")
        .iter()
        .map(|&puff| {
            world
                .get::<crate::Delivery>(puff)
                .unwrap()
                .state()
                .has("delivery.repeated")
        })
        .collect()
}

#[test]
fn a_wind_up_releases_its_payload_at_its_end() {
    let (mut world, mut schedule) = rig();
    let ability = timed().with_cooldown(2.0);
    let user = quickened(&mut world, Abilities::new().with(DataRef::inline(ability)));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    // At the use: the cost, the cooldown, a charge and the event; no
    // payload yet.
    assert_eq!(mana(&world, user), Some(95.0));
    let abilities = world.get::<Abilities>(user).unwrap();
    assert_eq!(
        (abilities.cooldown_left("#0"), abilities.charges("#0")),
        (Some(2.0), Some(1))
    );
    assert_eq!(uses(&world).len(), 1);
    assert!(busy(&world, user));
    steps(&mut world, &mut schedule, 21);
    assert!(tagged(&world, "puff").is_empty(), "winding up at 0.350 s");
    steps(&mut world, &mut schedule, 1);
    assert_eq!(
        repeated(&world),
        [false],
        "released at 0.367 s, not repeated"
    );
    assert_eq!(
        world.get::<Abilities>(user).unwrap().charges("#0"),
        Some(1),
        "no charge at the release"
    );
    assert!(uses(&world).is_empty(), "no second event");
    assert!(busy(&world, user), "recovering");
    steps(&mut world, &mut schedule, 21);
    assert!(busy(&world, user), "recovering at 0.717 s");
    steps(&mut world, &mut schedule, 1);
    assert!(!busy(&world, user), "free at 0.733 s, past 0.721");
    assert_eq!(tagged(&world, "puff").len(), 1);
    assert_eq!(mana(&world, user), Some(95.0));
    // Its target gone at the release: the run is skipped, its cost stays
    // spent, and the recovery still follows.
    let (mut world, mut schedule) = rig();
    let aimed = timed().with_target(AbilityTarget::Nearest {
        filter: TagFilter::new().all(["team.enemy"]),
        range: None,
    });
    let user = quickened(&mut world, Abilities::new().with(DataRef::inline(aimed)));
    let foe = at(&mut world, 50.0, 0.0, (Tags::new(["team.enemy"]),));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    steps(&mut world, &mut schedule, 10);
    world.despawn(foe);
    steps(&mut world, &mut schedule, 12);
    assert!(tagged(&world, "puff").is_empty());
    assert!(skipped(&world, user).contains(&("burst", "its target is gone")));
    assert_eq!(mana(&world, user), Some(95.0));
    assert!(busy(&world, user), "recovering at 0.367 s");
    steps(&mut world, &mut schedule, 22);
    assert!(!busy(&world, user), "free at 0.733 s");
}

#[test]
fn a_busy_holder_refuses_its_other_entries_until_its_recovery_ends() {
    let (mut world, mut schedule) = rig();
    let jab = Ability::new().with_payload(puff());
    let user = quickened(
        &mut world,
        Abilities::new()
            .with(DataRef::inline(timed()))
            .with(DataRef::inline(jab)),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    for step in 0..44 {
        let abilities = world.get::<Abilities>(user).unwrap();
        assert!(abilities.busy() && !abilities.ready("#1"), "step {step}");
        assert_eq!(
            use_ability(&mut world, user, "#1"),
            Used::NotReady,
            "step {step}"
        );
        steps(&mut world, &mut schedule, 1);
    }
    // Its refill ran meanwhile.
    let abilities = world.get::<Abilities>(user).unwrap();
    assert!(!abilities.busy() && abilities.ready("#1"));
    assert!(abilities.refill_left("#0").is_some_and(|left| left < 9.5));
    assert_eq!(use_ability(&mut world, user, "#1"), Used::Used);
}

#[test]
fn a_use_without_use_time_fires_at_once() {
    let (mut world, _) = rig();
    let plain = Ability::new()
        .with_payload(puff())
        .with_skill(crate::Skill::new().with_damage("damage.fire", 1.0, 1.0));
    let user = quickened(&mut world, Abilities::new().with(DataRef::inline(plain)));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    flush(&mut world);
    assert_eq!(repeated(&world), [false]);
    let abilities = world.get::<Abilities>(user).unwrap();
    assert!(!abilities.busy() && abilities.weapon_state("#0").is_none());
}

#[test]
fn repeats_follow_the_release_marked_repeated() {
    let (mut world, mut schedule) = rig();
    let skill = timed().skill().unwrap().clone().with_line(SkillLine::stat(
        Stats::REPEATS,
        crate::Line::new(Modifier::Add(1.0)),
    ));
    let user = quickened(
        &mut world,
        Abilities::new().with(DataRef::inline(timed().with_skill(skill))),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    steps(&mut world, &mut schedule, 22);
    assert_eq!(repeated(&world), [false], "the use's own run");
    // The repeat 0.1 s on, then the recovery after it.
    steps(&mut world, &mut schedule, 6);
    assert_eq!(repeated(&world), [false, true]);
    assert!(busy(&world, user));
    steps(&mut world, &mut schedule, 22);
    assert!(!busy(&world, user));
    assert_eq!(tagged(&world, "puff").len(), 2);
}

#[test]
fn a_load_drops_a_wind_up_in_flight() {
    let (mut world, mut schedule) = rig();
    let user = quickened(&mut world, Abilities::new().with(DataRef::inline(timed())));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    steps(&mut world, &mut schedule, 5);
    let saved = serde_json::to_value(world.get::<Abilities>(user).unwrap()).unwrap();
    let loaded: Abilities = serde_json::from_value(saved).unwrap();
    assert!(!loaded.busy(), "a wind-up is unsaved, like a burst");
    world.insert(user, loaded);
    steps(&mut world, &mut schedule, 60);
    assert!(
        tagged(&world, "puff").is_empty(),
        "its payload never leaves"
    );
    assert_eq!(mana(&world, user), Some(95.0), "its cost stays spent");
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
}

#[test]
fn a_timed_use_waits_for_another_entrys_burst() {
    let (mut world, mut schedule) = rig();
    let burst = Ability::new()
        .with_payload(puff())
        .with_weapon(crate::Weapon::new().with_burst(3, 0.11));
    let user = quickened(
        &mut world,
        Abilities::new()
            .with(DataRef::inline(burst))
            .with(DataRef::inline(timed())),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    let in_flight = |world: &World| {
        world
            .get::<Abilities>(user)
            .unwrap()
            .weapon_state("#0")
            .is_some_and(|state| state.burst.is_some())
    };
    let mut steps_taken = 0;
    while in_flight(&world) {
        assert_eq!(
            use_ability(&mut world, user, "#1"),
            Used::NotReady,
            "step {steps_taken}"
        );
        steps(&mut world, &mut schedule, 1);
        steps_taken += 1;
        assert!(steps_taken < 60);
    }
    assert_eq!(tagged(&world, "puff").len(), 3, "the burst's three");
    assert_eq!(use_ability(&mut world, user, "#1"), Used::Used);
    // And the burst's entry waits for the timed use.
    assert_eq!(use_ability(&mut world, user, "#0"), Used::NotReady);
}

// Redo 8.7's second plan, Step 7: a use timed by its worn weapon block.

#[test]
fn a_weapon_timed_use_waits_for_another_entrys_burst() {
    let (mut world, mut schedule) = rig();
    // The items' kinds, none of their systems.
    crate::ItemsPlugin.build(&mut Schedule::new(), &mut world);
    let blade: crate::ItemBase = serde_json::from_value(json!({
        "name": "Blade",
        "icon": "blade",
        "slot": "main_hand",
        "weapon": { "damage": { "damage.fire": [1, 1] }, "use_time": 0.8 }
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("blade", blade);
    // A share of the main hand's block, with no use time of its own.
    let shared = || {
        Ability::new()
            .with_cost("mana", 5.0)
            .with_charges(2, 10.0, false)
            .with_payload(puff())
            .with_skill(
                crate::Skill::new()
                    .with_damage("damage.fire", 1.0, 1.0)
                    .with_weapon_share(1.0, "main_hand"),
            )
    };
    let holder = |world: &mut World, worn: bool| {
        let burst = Ability::new()
            .with_payload(puff())
            .with_weapon(crate::Weapon::new().with_burst(3, 0.11));
        let user = quickened(
            world,
            Abilities::new()
                .with(DataRef::inline(burst))
                .with(DataRef::inline(shared())),
        );
        world.insert(
            user,
            crate::Inventory::new(1)
                .with_slot("main_hand", "main_hand")
                .with_item(crate::Item::new("blade")),
        );
        if worn {
            crate::move_item(
                world,
                user,
                crate::ItemPlace::Cell(0),
                crate::ItemPlace::worn("main_hand"),
            )
            .unwrap();
        }
        user
    };
    let in_flight = |world: &World, user: Entity| {
        world
            .get::<Abilities>(user)
            .unwrap()
            .weapon_state("#0")
            .is_some_and(|state| state.burst.is_some())
    };
    // The blade in the bag: the share's use is untimed and fires at once.
    let bare = holder(&mut world, false);
    assert_eq!(use_ability(&mut world, bare, "#0"), Used::Used);
    assert!(in_flight(&world, bare));
    assert_eq!(use_ability(&mut world, bare, "#1"), Used::Used, "untimed");
    assert!(!busy(&world, bare));
    // Worn, the blade's use time times it: it waits for the burst.
    let user = holder(&mut world, true);
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    let mut steps_taken = 0;
    while in_flight(&world, user) {
        assert_eq!(
            use_ability(&mut world, user, "#1"),
            Used::NotReady,
            "step {steps_taken}"
        );
        steps(&mut world, &mut schedule, 1);
        steps_taken += 1;
        assert!(steps_taken < 60);
    }
    assert!(steps_taken > 0);
    assert_eq!(use_ability(&mut world, user, "#1"), Used::Used);
    assert!(busy(&world, user), "the blade's use time holds its user");
    assert_eq!(use_ability(&mut world, user, "#0"), Used::NotReady);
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
fn two_floors_a_place_has_room_over_another_floors_body_and_summons_take_the_casters_floor() {
    use tungsten_core::physics::{Collider, RigidBody, RigidBodyBundle};
    use tungsten_core::{Floor, set_floor};
    // A caster on floor 1, a static body on floor 0 at x 200 and one on
    // floor 1 at x 300. Under a table a block placed over floor 0's has
    // room and over floor 1's none; without one, neither has room. Its
    // placed and spawned blocks are on floor 1, their bodies in floor 1's
    // layer after the next step.
    for table in [false, true] {
        let (mut world, mut schedule) = place_rig();
        if table {
            floors_table(&mut world);
        }
        prefab(
            &mut world,
            "block",
            json!({ "tag": "block", "components": { "rigid_body": {
                "kind": "static", "shape": { "kind": "aabb", "half_extents": [4, 4] }
            } } }),
        );
        let place = insert(
            &mut world,
            "place",
            Ability::new()
                .with_target(at_spot())
                .with_payload(place_of("block")),
        );
        let spawn = insert(
            &mut world,
            "spawn",
            Ability::new().with_payload(Payload::Spawn {
                prefab: "block".to_string(),
                speed: 0.0,
                offset: 0.0,
            }),
        );
        let user = at(
            &mut world,
            0.0,
            0.0,
            (Abilities::new().with(place).with(spawn),),
        );
        set_floor(&mut world, user, 1);
        for (x, floor) in [(200.0, 0), (300.0, 1)] {
            let wall = world.spawn_with(RigidBodyBundle::r#static(
                Position(Vec2::new(x, 0.0)),
                Collider::aabb(Vec2::new(6.0, 6.0)),
            ));
            set_floor(&mut world, wall, floor);
        }
        let spot = at(&mut world, 0.0, 0.0, (Tags::new(["spot"]),));
        steps(&mut world, &mut schedule, 1);
        let aim = |world: &mut World, x: f32| {
            world.insert(spot, Position(Vec2::new(x, 0.0)));
            world.insert(spot, Transform::from_position(Vec2::new(x, 0.0)));
        };
        aim(&mut world, 200.0);
        let over_floor_0 = if table { Used::Used } else { Used::NoRoom };
        assert_eq!(
            use_ability(&mut world, user, "place"),
            over_floor_0,
            "table {table}"
        );
        aim(&mut world, 300.0);
        assert_eq!(
            use_ability(&mut world, user, "place"),
            Used::NoRoom,
            "table {table}"
        );
        assert_eq!(use_ability(&mut world, user, "spawn"), Used::Used);
        flush(&mut world);
        steps(&mut world, &mut schedule, 1);
        let blocks: Vec<(Option<i8>, u32)> = tagged(&world, "block")
            .into_iter()
            .map(|block| {
                (
                    world.get::<Floor>(block).map(|floor| floor.0),
                    world.get::<RigidBody>(block).unwrap().layers,
                )
            })
            .collect();
        let want = if table {
            vec![(Some(1), 0b10); 2]
        } else {
            vec![(None, 1)]
        };
        assert_eq!(blocks, want, "table {table}");
    }
}

/// The abilities-taken tests' World (redo 8.11, `D-342`'s KP7): a caster with a
/// held ability on a cooldown, one cooling after each press at a cost,
/// and a charged one on an interval; a second holder whose interval use
/// despawns it through its cue mid-tick; each tick cloning its holder's
/// abilities when `clone`.
fn taken_world(clone: bool) -> (World, Schedule, [Entity; 2]) {
    let (mut world, schedule) = rig();
    if clone {
        world.insert_resource(CloneAbilities);
    }
    let held = insert(
        &mut world,
        "held",
        Ability::new()
            .with_trigger(Trigger::Held("cast".to_string()))
            .with_cooldown(3.0 * STEP)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let cooling = insert(
        &mut world,
        "cooling",
        Ability::new()
            .with_trigger(Trigger::Action("attack".to_string()))
            .with_cooldown(3.0 * STEP)
            .with_cost("mana", 4.0)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let charged = insert(
        &mut world,
        "charged",
        Ability::new()
            .with_trigger(Trigger::Interval(2.0 * STEP))
            .with_charges(3, 5.0 * STEP, false)
            .with_payload(Payload::Hitbox(0.1)),
    );
    let doom = insert(
        &mut world,
        "doom",
        Ability::new()
            .with_trigger(Trigger::Interval(7.0 * STEP))
            .with_payload(Payload::Hitbox(0.1)),
    );
    let caster = at(
        &mut world,
        0.0,
        0.0,
        (
            Abilities::new().with(held).with(cooling).with(charged),
            Intent::default(),
            Stats::new().with("mana", 30.0),
        ),
    );
    let doomed = at(
        &mut world,
        8.0,
        0.0,
        (
            Abilities::new().with(doom),
            Cues::new().on("ability_used", [CueAction::despawn()]),
        ),
    );
    (world, schedule, [caster, doomed])
}

/// The step's ready events, by holder and name.
fn readied(world: &World) -> Vec<(Entity, String)> {
    world
        .resource::<EventQueue<AbilityReady>>()
        .iter()
        .map(|event| (event.entity, event.name.clone()))
        .collect()
}

#[test]
fn abilities_taken_a_tick_leaves_what_the_cloning_tick_left() {
    let (mut taken, mut taken_schedule, holders) = taken_world(false);
    let (mut cloned, mut cloned_schedule, cloned_holders) = taken_world(true);
    // The cloning tick's read through the World finds its own each tick.
    cloned.insert_resource(ReadAbilitiesMidTick);
    assert_eq!(holders, cloned_holders);
    let [caster, doomed] = holders;
    let mut used = 0;
    for frame in 0..40 {
        for (world, schedule) in [
            (&mut taken, &mut taken_schedule),
            (&mut cloned, &mut cloned_schedule),
        ] {
            let intent = world.get_mut::<Intent>(caster).unwrap();
            intent.set_slot("cast", (5..15).contains(&frame), frame == 5);
            intent.set_slot("attack", frame % 4 == 1, frame % 4 == 1);
            step(world, schedule, STEP);
        }
        assert_eq!(uses(&taken), uses(&cloned), "frame {frame}");
        assert_eq!(readied(&taken), readied(&cloned), "frame {frame}");
        used += uses(&taken).len();
        for entity in holders {
            assert_eq!(
                taken.get::<Abilities>(entity),
                cloned.get::<Abilities>(entity),
                "frame {frame}"
            );
        }
        assert_eq!(mana(&taken, caster), mana(&cloned, caster), "frame {frame}");
    }
    assert!(used > 10, "{used}");
    assert!(
        mana(&taken, caster).is_some_and(|mana| mana < 4.0),
        "the cost refused"
    );
    assert!(
        taken.get::<Abilities>(doomed).is_none(),
        "its own use despawned it"
    );
}

#[test]
#[should_panic(expected = "a mid-tick read of the holder's abilities")]
fn abilities_taken_a_mid_tick_read_through_the_world_finds_them_gone() {
    // The control: a read of the holder's abilities through the World
    // between the take and the write-back finds the default in their
    // place; the cloning tick's read, in the comparison above, finds its
    // own.
    let (mut taken, mut schedule, _) = taken_world(false);
    taken.insert_resource(ReadAbilitiesMidTick);
    steps(&mut taken, &mut schedule, 3);
}
