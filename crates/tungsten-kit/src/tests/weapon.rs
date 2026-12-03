use super::*;
use serde_json::json;
use tungsten_core::physics::{Position, PrevPosition};
use tungsten_core::{
    CommandBuffer, DataRef, Plugin, PrefabData, PrefabRegistry, Schedule, Stage, Tag, Time,
    Transform,
};

use crate::foundation::lines::Line;
use crate::foundation::stats::{Modifier, Stats, StatsPlugin};
use crate::foundation::tags::{TagFilter, Tags, TagsPlugin};
use crate::foundation::trace::KitTrace;
use crate::intent::ability::{
    AbilitiesPlugin, Ability, AbilityTarget, Payload, Place, Trigger, Used, use_ability,
};
use crate::intent::action_input::Intent;
use crate::intent::sheet::{Delivery, Skill, SkillLine};
use crate::intent::volley::Volley;
use crate::lifecycle::cooldown::CooldownElapsed;
use crate::motion::linear::{LinearMotion, LinearMotionPlugin};
use crate::react::cues::{CueAction, Cues, CuesPlugin};

/// A step of game time that sums exactly.
const DT: f32 = 0.125;

/// A World and its schedule: a command buffer, a trace, the plugins a
/// weapon reads and the prefabs `bolt` (a `linear_motion`) and `puff`.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(KitTrace::default());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["team.enemy", "skill.projectile"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    LinearMotionPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    AbilitiesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let mut prefabs = PrefabRegistry::new();
    for (id, data) in [
        (
            "bolt",
            json!({ "tag": "bolt", "components": { "linear_motion": { "velocity": [0, 0] } } }),
        ),
        ("puff", json!({ "tag": "puff" })),
    ] {
        let data: PrefabData = serde_json::from_value(data).unwrap();
        prefabs.insert(id.to_string(), data);
    }
    world.insert_resource(prefabs);
    (world, schedule)
}

/// One fixed step of [`DT`], then the command flush that ends the frame.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    world.resource_mut::<Time>().leave_fixed_steps();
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

/// An entity at the origin aiming right, owning `ability` as `#0`.
fn shooter(world: &mut World, ability: Ability) -> Entity {
    let mut intent = Intent::default();
    intent.set_aim(Some(Vec2::X));
    world.spawn_with((
        Position(Vec2::ZERO),
        PrevPosition(Vec2::ZERO),
        Transform::from_position(Vec2::ZERO),
        intent,
        Abilities::new().with(DataRef::inline(ability)),
    ))
}

/// Sets intent slot `slot` held, and pressed this step, or up.
fn hold(world: &mut World, entity: Entity, slot: &str, down: bool, pressed: bool) {
    world
        .get_mut::<Intent>(entity)
        .unwrap()
        .set_slot(slot, down, pressed);
}

/// A volley of `bolt`s at `speed`.
fn bolts(speed: f32) -> Payload {
    Payload::Volley(Box::new(Volley::new("bolt").with_speed(speed)))
}

/// A manual ability along the user's aim, firing `bolts(100)`, with
/// `weapon`.
fn armed(weapon: Weapon) -> Ability {
    Ability::new()
        .with_target(AbilityTarget::Aim)
        .with_payload(bolts(100.0))
        .with_weapon(weapon)
}

/// The rounds tagged `tag`, by index: each one's entity and velocity.
fn rounds_of(world: &World, tag: &str) -> Vec<(Entity, Vec2)> {
    let mut found: Vec<(Entity, Vec2)> = world
        .query::<(Entity, &Tag, Option<&LinearMotion>)>()
        .filter(|(_, named, _)| named.name == tag)
        .map(|(entity, _, motion)| (entity, motion.map_or(Vec2::ZERO, LinearMotion::velocity)))
        .collect();
    found.sort_by_key(|(entity, _)| entity.id());
    found
}

fn count(world: &World, tag: &str) -> usize {
    rounds_of(world, tag).len()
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

fn state(world: &World, entity: Entity) -> Option<&WeaponState> {
    world.get::<Abilities>(entity).unwrap().weapon_state("#0")
}

fn charges(world: &World, entity: Entity) -> Option<u32> {
    world.get::<Abilities>(entity).unwrap().charges("#0")
}

/// A skill on the ability, so its uses carry a delivery.
fn skilled(ability: Ability) -> Ability {
    ability.with_skill(Skill::new().with_damage("damage.fire", 2.0, 3.0))
}

fn repeats_line(amount: f32) -> SkillLine {
    SkillLine::stat(Stats::REPEATS, Line::new(Modifier::Add(amount)))
}

#[test]
fn a_burst_runs_its_payload_at_its_interval() {
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, armed(Weapon::new().with_burst(3, 0.25)));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    let mut counts = Vec::new();
    for _ in 0..6 {
        step(&mut world, &mut schedule);
        counts.push(count(&world, "bolt"));
    }
    // The first at the use, each later one 0.25 s on: two steps of 0.125.
    assert_eq!(counts, [1, 2, 2, 3, 3, 3]);
    assert!(
        state(&world, user).is_none(),
        "the burst ended, its state gone"
    );
}

#[test]
fn a_burst_spends_a_charge_a_run_and_ends_when_none_are_left() {
    let (mut world, mut schedule) = rig();
    let ability = armed(Weapon::new().with_burst(3, 0.25)).with_charges(2, 10.0, false);
    let user = shooter(&mut world, ability);
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    assert_eq!(charges(&world, user), Some(1));
    steps(&mut world, &mut schedule, 2);
    assert_eq!((count(&world, "bolt"), charges(&world, user)), (2, Some(0)));
    steps(&mut world, &mut schedule, 4);
    assert_eq!(count(&world, "bolt"), 2, "the third run had no charge");
    assert!(skipped(&world, user).contains(&("burst", "no charge is left")));
    assert!(state(&world, user).is_none());
}

#[test]
fn a_burst_whose_target_is_gone_ends() {
    let (mut world, mut schedule) = rig();
    let ability = Ability::new()
        .with_target(AbilityTarget::Nearest {
            filter: TagFilter::new().all(["team.enemy"]),
            range: Some(500.0),
        })
        .with_payload(bolts(100.0))
        .with_weapon(Weapon::new().with_burst(3, 0.25));
    let user = shooter(&mut world, ability);
    let foe = world.spawn_with((
        Position(Vec2::new(100.0, 0.0)),
        Transform::from_position(Vec2::new(100.0, 0.0)),
        Tags::new(["team.enemy"]),
    ));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    world.despawn(foe);
    steps(&mut world, &mut schedule, 4);
    assert_eq!(count(&world, "bolt"), 1);
    assert!(skipped(&world, user).contains(&("burst", "its target is gone")));
    // Ended, the entry takes a use again: refused for want of a target.
    assert_eq!(use_ability(&mut world, user, "#0"), Used::NoTarget);
    // A point a use would refuse ends it too: a place whose target left
    // its range.
    let (mut world, mut schedule) = rig();
    let ability = Ability::new()
        .with_target(AbilityTarget::Nearest {
            filter: TagFilter::new().all(["team.enemy"]),
            range: Some(500.0),
        })
        .with_payload(Payload::Place(Box::new(Place::new("puff").within(150.0))))
        .with_weapon(Weapon::new().with_burst(3, 0.25));
    let user = shooter(&mut world, ability);
    let foe = world.spawn_with((
        Position(Vec2::new(100.0, 0.0)),
        Transform::from_position(Vec2::new(100.0, 0.0)),
        Tags::new(["team.enemy"]),
    ));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    *world.get_mut::<Position>(foe).unwrap() = Position(Vec2::new(300.0, 0.0));
    world.get_mut::<Transform>(foe).unwrap().position = Vec2::new(300.0, 0.0);
    steps(&mut world, &mut schedule, 4);
    assert_eq!(count(&world, "puff"), 1);
    assert!(skipped(&world, user).contains(&(
        "burst",
        "its point is out of range, has no room or is capped"
    )));
}

#[test]
fn a_use_is_refused_not_ready_during_its_burst() {
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, armed(Weapon::new().with_burst(3, 0.25)));
    let ready = |world: &World| world.get::<Abilities>(user).unwrap().ready("#0");
    assert!(ready(&world));
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    assert!(!ready(&world), "a burst in flight");
    assert_eq!(use_ability(&mut world, user, "#0"), Used::NotReady);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(use_ability(&mut world, user, "#0"), Used::NotReady);
    step(&mut world, &mut schedule);
    assert!(ready(&world));
    assert_eq!(
        use_ability(&mut world, user, "#0"),
        Used::Used,
        "the burst ended"
    );
    // A held trigger's use on the step of its burst's last run is refused:
    // one run a step.
    let (mut world, mut schedule) = rig();
    let ability = armed(Weapon::new().with_burst(2, DT)).with_trigger(Trigger::Held("fire".into()));
    let held = shooter(&mut world, ability);
    hold(&mut world, held, "fire", true, true);
    let mut counts = Vec::new();
    for _ in 0..4 {
        step(&mut world, &mut schedule);
        hold(&mut world, held, "fire", true, false);
        counts.push(count(&world, "bolt"));
    }
    assert_eq!(counts, [1, 2, 3, 4]);
}

#[test]
fn later_runs_carry_delivery_repeated() {
    let (mut world, mut schedule) = rig();
    let user = shooter(
        &mut world,
        skilled(armed(Weapon::new().with_burst(2, 0.25))),
    );
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    steps(&mut world, &mut schedule, 2);
    let marks: Vec<bool> = rounds_of(&world, "bolt")
        .iter()
        .map(|&(bolt, _)| {
            world
                .get::<Delivery>(bolt)
                .unwrap()
                .state()
                .has("delivery.repeated")
        })
        .collect();
    assert_eq!(
        marks,
        [false, true],
        "the use's run plain, the later marked"
    );
}

#[test]
fn repeats_add_runs_from_the_sheet_within_eight() {
    // A skill without a burst repeats at 0.1 s: once a step of 0.125.
    let runs = |ability: Ability, amount: f32| {
        let (mut world, mut schedule) = rig();
        let user = shooter(&mut world, skilled(ability));
        world.get_mut::<Abilities>(user).unwrap().add_skill_lines(
            "#0",
            "support:test",
            [repeats_line(amount)],
        );
        assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
        steps(&mut world, &mut schedule, 12);
        count(&world, "bolt")
    };
    let plain = || {
        Ability::new()
            .with_target(AbilityTarget::Aim)
            .with_payload(bolts(100.0))
    };
    assert_eq!(runs(plain(), 1.0), 2);
    assert_eq!(runs(plain(), 20.0), 9, "eight repeats at most");
    assert_eq!(
        runs(armed(Weapon::new().with_burst(3, 0.125)), 1.0),
        4,
        "a burst's count less 1, then the line"
    );
    assert_eq!(runs(plain(), 0.0), 1);
}

#[test]
fn bloom_widens_each_run_to_its_max_and_recovers() {
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, armed(Weapon::new().with_bloom(2.0, 5.0, 4.0)));
    let mut blooms = Vec::new();
    for _ in 0..3 {
        assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
        blooms.push(state(&world, user).unwrap().bloom);
    }
    assert_eq!(blooms, [2.0, 4.0, 5.0]);
    // The first run flew along the aim; the second turned within 2°.
    step(&mut world, &mut schedule);
    let rounds = rounds_of(&world, "bolt");
    let heading = |velocity: Vec2| velocity.y.atan2(velocity.x).to_degrees();
    assert_eq!(heading(rounds[0].1), 0.0);
    let second = heading(rounds[1].1);
    assert!(second.abs() <= 2.0 + 1e-3 && second != 0.0, "{second}");
    // The step after a run holds it; then 4° a second, 0.5 a step.
    assert_eq!(state(&world, user).unwrap().bloom, 5.0);
    let mut falls = Vec::new();
    for _ in 0..3 {
        step(&mut world, &mut schedule);
        falls.push(state(&world, user).unwrap().bloom);
    }
    assert_eq!(falls, [4.5, 4.0, 3.5]);
    steps(&mut world, &mut schedule, 8);
    assert!(state(&world, user).is_none(), "recovered, its state gone");
}

#[test]
fn a_reload_empties_the_magazine_and_refills_it_after_its_time() {
    let (mut world, mut schedule) = rig();
    let ability = armed(Weapon::new())
        .with_charges(6, 0.5, true)
        .with_reload("reload");
    let user = shooter(&mut world, ability);
    use_ability(&mut world, user, "#0");
    use_ability(&mut world, user, "#0");
    assert_eq!(charges(&world, user), Some(4));
    hold(&mut world, user, "reload", true, true);
    step(&mut world, &mut schedule);
    hold(&mut world, user, "reload", false, false);
    assert_eq!(charges(&world, user), Some(0), "emptied");
    assert_eq!(use_ability(&mut world, user, "#0"), Used::NoCharge);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(charges(&world, user), Some(0), "0.375 s of 0.5");
    step(&mut world, &mut schedule);
    assert_eq!(charges(&world, user), Some(6), "refilled whole");
}

#[test]
fn the_reload_slot_the_method_and_the_cue_op_each_reload() {
    let magazine = || {
        armed(Weapon::new())
            .with_charges(6, 0.5, true)
            .with_reload("reload")
    };
    // Charges set again keep the slot while they still come back together.
    assert_eq!(
        magazine().with_charges(8, 0.5, true).reload_slot(),
        Some("reload")
    );
    assert_eq!(magazine().with_charges(8, 0.5, false).reload_slot(), None);
    // The slot, pressed: emptied in its tick.
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, magazine());
    use_ability(&mut world, user, "#0");
    hold(&mut world, user, "reload", true, true);
    step(&mut world, &mut schedule);
    assert_eq!(charges(&world, user), Some(0), "the slot");
    // The method: emptied at the next tick.
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, magazine());
    use_ability(&mut world, user, "#0");
    assert!(world.get_mut::<Abilities>(user).unwrap().reload("#0"));
    assert!(!world.get_mut::<Abilities>(user).unwrap().reload("#9"));
    assert_eq!(charges(&world, user), Some(5));
    step(&mut world, &mut schedule);
    assert_eq!(charges(&world, user), Some(0), "the method");
    // The cue op, from a cue the step runs after its tick: at the next.
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, magazine());
    world.insert(
        user,
        Cues::new().on("cooldown_elapsed", [CueAction::reload_ability("#0")]),
    );
    use_ability(&mut world, user, "#0");
    world.register_event::<CooldownElapsed>();
    world
        .resource_mut::<EventQueue<CooldownElapsed>>()
        .send(CooldownElapsed::new(user));
    step(&mut world, &mut schedule);
    assert_eq!(charges(&world, user), Some(5), "asked this step");
    step(&mut world, &mut schedule);
    assert_eq!(charges(&world, user), Some(0), "the cue op");
}

#[test]
fn a_full_or_reloading_magazine_ignores_a_reload() {
    let (mut world, mut schedule) = rig();
    let ability = armed(Weapon::new()).with_charges(2, 1.0, true);
    let user = shooter(&mut world, ability);
    step(&mut world, &mut schedule);
    assert_eq!(charges(&world, user), Some(2));
    world.get_mut::<Abilities>(user).unwrap().reload("#0");
    step(&mut world, &mut schedule);
    assert_eq!(charges(&world, user), Some(2), "full");
    use_ability(&mut world, user, "#0");
    use_ability(&mut world, user, "#0");
    step(&mut world, &mut schedule);
    let refill = world.get::<Abilities>(user).unwrap().refill_left("#0");
    assert_eq!(refill, Some(0.875));
    world.get_mut::<Abilities>(user).unwrap().reload("#0");
    step(&mut world, &mut schedule);
    let abilities = world.get::<Abilities>(user).unwrap();
    assert_eq!(
        (abilities.charges("#0"), abilities.refill_left("#0")),
        (Some(0), Some(0.75)),
        "reloading, its refill run on"
    );
}

#[test]
fn spin_up_holds_the_first_use_until_its_time() {
    let (mut world, mut schedule) = rig();
    let ability = armed(Weapon::new().with_spin_up(0.5))
        .with_trigger(Trigger::Held("fire".to_string()))
        .with_cooldown(1.0);
    let user = shooter(&mut world, ability);
    hold(&mut world, user, "fire", true, true);
    let mut counts = Vec::new();
    for _ in 0..5 {
        step(&mut world, &mut schedule);
        hold(&mut world, user, "fire", true, false);
        counts.push(count(&world, "bolt"));
    }
    // Held 0.125 a step: the first use at 0.5, the fourth step.
    assert_eq!(counts, [0, 0, 0, 1, 1]);
    let abilities = world.get::<Abilities>(user).unwrap();
    assert_eq!(abilities.held_for("#0"), Some(0.625));
    // A release starts it over.
    hold(&mut world, user, "fire", false, false);
    step(&mut world, &mut schedule);
    assert_eq!(
        world.get::<Abilities>(user).unwrap().held_for("#0"),
        Some(0.0)
    );
    steps(&mut world, &mut schedule, 4);
    hold(&mut world, user, "fire", true, true);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(
        count(&world, "bolt"),
        1,
        "its cooldown done, still spinning up"
    );
    step(&mut world, &mut schedule);
    assert_eq!(count(&world, "bolt"), 2);
}

/// A bow on `fire`: a bolt at 100 from 0.25 s, two at 200 from 0.5 s and a
/// puff from 1 s.
fn bow() -> Ability {
    Ability::new()
        .with_trigger(Trigger::Held("fire".to_string()))
        .with_target(AbilityTarget::Aim)
        .with_weapon(
            Weapon::new()
                .with_charge_level(0.25, [bolts(100.0)])
                .with_charge_level(
                    0.5,
                    [Payload::Volley(Box::new(
                        Volley::new("bolt")
                            .with_speed(200.0)
                            .with_count(2)
                            .with_arc(10.0),
                    ))],
                )
                .with_charge_level(
                    1.0,
                    [Payload::Volley(Box::new(Volley::new("puff").fixed_at(0.0)))],
                ),
        )
}

#[test]
fn a_release_fires_the_highest_level_the_hold_reached() {
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, bow());
    hold(&mut world, user, "fire", true, true);
    step(&mut world, &mut schedule);
    hold(&mut world, user, "fire", true, false);
    steps(&mut world, &mut schedule, 4);
    assert_eq!(count(&world, "bolt"), 0, "nothing while held");
    let held = world.get::<Abilities>(user).unwrap().held_for("#0");
    assert_eq!(held, Some(0.625));
    hold(&mut world, user, "fire", false, false);
    step(&mut world, &mut schedule);
    let rounds = rounds_of(&world, "bolt");
    assert_eq!(rounds.len(), 2, "0.5's level: {rounds:?}");
    assert!(
        rounds
            .iter()
            .all(|(_, velocity)| (velocity.length() - 200.0).abs() < 1e-3)
    );
    assert_eq!(
        world.get::<Abilities>(user).unwrap().held_for("#0"),
        Some(0.0)
    );
    // A use by name fires the level the hold has reached so far.
    hold(&mut world, user, "fire", true, true);
    steps(&mut world, &mut schedule, 8);
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    step(&mut world, &mut schedule);
    assert_eq!(count(&world, "puff"), 1, "1 s held");
}

#[test]
fn a_release_before_the_first_level_fires_nothing() {
    let (mut world, mut schedule) = rig();
    let user = shooter(&mut world, bow().with_cooldown(5.0));
    hold(&mut world, user, "fire", true, true);
    step(&mut world, &mut schedule);
    hold(&mut world, user, "fire", false, false);
    step(&mut world, &mut schedule);
    assert_eq!(count(&world, "bolt") + count(&world, "puff"), 0);
    let abilities = world.get::<Abilities>(user).unwrap();
    assert_eq!(abilities.cooldown_left("#0"), Some(0.0), "no use was made");
    assert_eq!(
        use_ability(&mut world, user, "#0"),
        Used::NotReady,
        "no hold"
    );
}

#[test]
fn the_load_refuses_a_bad_weapon() {
    let volley = json!([{ "volley": { "prefab": "bolt" } }]);
    let level = |after: f32| json!({ "after": after, "payload": [{ "impulse": 10 }] });
    for (data, why) in [
        (
            json!({ "payload": [{ "impulse": 10 }], "weapon": { "bloom": { "add": 1, "max": 4, "recover": 2 } } }),
            "a bloom widens a `volley`'s spread",
        ),
        (
            json!({ "trigger": { "held": "fire" }, "payload": volley, "weapon": { "charge": [level(0.5)] } }),
            "the ability's own stays empty",
        ),
        (
            json!({ "weapon": { "charge": [level(0.5)] } }),
            "a charge waits for a `held` trigger's release",
        ),
        (
            json!({ "payload": volley, "weapon": { "spin_up": 0.5 } }),
            "a spin-up holds a `held` trigger's first use",
        ),
        (
            json!({ "trigger": { "held": "fire" }, "weapon": { "spin_up": 0.5, "charge": [level(0.5)] } }),
            "a charge and a spin-up both wait on the hold",
        ),
        (
            json!({ "payload": volley, "weapon": { "burst": { "count": 0 } } }),
            "must be in 1..=16 (got 0)",
        ),
        (
            json!({ "payload": volley, "weapon": { "burst": { "count": 17 } } }),
            "must be in 1..=16 (got 17)",
        ),
        (
            json!({ "payload": volley, "weapon": { "burst": { "count": 2, "interval": 0 } } }),
            "must be finite and > 0 (got 0)",
        ),
        (
            json!({ "trigger": { "held": "fire" }, "weapon": { "charge": [level(0.5), level(0.5)] } }),
            "charge.1.after: 0.5 is not above the last level's 0.5",
        ),
        (
            json!({ "trigger": { "held": "fire" }, "weapon": { "charge": (0..9).map(|i| level(i as f32)).collect::<Vec<_>>() } }),
            "at most 8 levels (got 9)",
        ),
        (
            json!({ "trigger": { "held": "fire" }, "weapon": { "charge": [{ "after": 0, "payload": [] }] } }),
            "charge.0.payload: at least one",
        ),
        (
            json!({ "payload": volley, "charges": { "max": 3, "refill": 1, "reload": "reload" } }),
            "a reload refills a magazine",
        ),
        (
            json!({ "payload": volley, "weapon": { "recoil": 2 } }),
            "unknown field",
        ),
    ] {
        let error = serde_json::from_value::<Ability>(data.clone())
            .expect_err(&data.to_string())
            .to_string();
        assert!(error.contains(why), "{data}: {error}");
    }
    // A charge alone, its payload left out, loads.
    let bow: Ability = serde_json::from_value(
        json!({ "trigger": { "held": "fire" }, "weapon": { "charge": [level(0.0), level(0.5)] } }),
    )
    .unwrap();
    assert!(bow.payload().is_empty() && bow.weapon().unwrap().charged());
}

#[test]
fn a_restore_drops_a_burst_its_bloom_and_its_hold() {
    let (mut world, mut schedule) = rig();
    let weapon = Weapon::new()
        .with_burst(3, 0.25)
        .with_bloom(1.0, 4.0, 0.0)
        .with_spin_up(0.125);
    let ability = armed(weapon)
        .with_trigger(Trigger::Held("fire".to_string()))
        .with_cooldown(5.0);
    let user = shooter(&mut world, ability);
    hold(&mut world, user, "fire", true, true);
    step(&mut world, &mut schedule);
    let abilities = world.get::<Abilities>(user).unwrap();
    let state = abilities.weapon_state("#0").unwrap();
    assert!(state.burst.is_some() && state.bloom == 1.0 && state.hold == 0.125);
    let saved = serde_json::to_value(abilities).unwrap();
    let restored: Abilities = serde_json::from_value(saved).unwrap();
    assert!(restored.weapon_state("#0").is_none());
    assert_eq!(restored.held_for("#0"), Some(0.0));
    assert_eq!(
        restored.cooldown_left("#0"),
        abilities.cooldown_left("#0"),
        "the entry's saved state kept"
    );
}

// Redo 8.7's first plan, Step 3: a timed use's markers sit in `Pending`'s
// spare bytes.

#[test]
fn pending_keeps_its_size() {
    /// `Pending` without its two markers.
    #[allow(dead_code, reason = "a layout to measure")]
    struct Unmarked {
        left: u32,
        next: f32,
        interval: f32,
        level: Option<u8>,
        sheet: Option<Sheet>,
    }
    assert_eq!(
        std::mem::size_of::<Pending>(),
        std::mem::size_of::<Unmarked>(),
        "the markers take no room"
    );
    assert_eq!(std::mem::size_of::<Pending>(), 584);
    assert_eq!(std::mem::size_of::<WeaponState>(), 24);
}
