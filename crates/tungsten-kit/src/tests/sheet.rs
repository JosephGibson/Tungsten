use serde_json::json;
use tungsten_core::save::{capture_world, restore_world};
use tungsten_core::{CommandBuffer, EventQueue, PrefabRegistry, Schedule, Time};

use super::*;
use crate::{
    DamageRequest, Damaged, DamagedPart, Health, KitExplain, KitPlugins, KitRng, LineOutcome,
    ReadAt, Resist, TagsPlugin, damage,
};

/// Spawns the empty prefab `id`, named `id` for a save.
fn placed(world: &mut World, id: &str) -> Entity {
    let entity = world.spawn_prefab(id, [0.0, 0.0]).unwrap();
    tungsten_core::save::name(world, entity, None, id).unwrap();
    entity
}

/// What a restored spawn takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Loaded;

/// The skill's damage types and tags the tests name.
const TAGS: [&str; 11] = [
    "damage.fire",
    "damage.cold",
    "skill.spell",
    "skill.attack",
    "skill.projectile",
    "skill.fire",
    "skill.melee",
    "status.chilled",
    "status.marked",
    "team.player",
    "team.enemy",
];

/// A World with every kit plugin, the tags declared and the damage types
/// `damage.fire` and `damage.cold`.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut prefabs = PrefabRegistry::new();
    for id in ["bolt", "target", "caster"] {
        prefabs.insert(
            id.to_string(),
            serde_json::from_value(json!({ "tag": id })).unwrap(),
        );
    }
    world.insert_resource(prefabs);
    let mut schedule = Schedule::new();
    KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags(TAGS))
        .build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "damage.fire": {}, "damage.cold": {} })).unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("types", types);
    data.insert("double_by_level", Curve::new([(1.0, 20.0), (11.0, 40.0)]));
    (world, schedule)
}

/// Cinder: fire 16 to 24 and cold 4 to 8, spells, cost 12 of mana.
fn cinder() -> Ability {
    Ability::new()
        .with_cost("mana", 5.0)
        .with_cooldown(2.0)
        .with_tags(["skill.spell"])
        .with_payload(crate::Payload::Hitbox(0.1))
        .with_skill(
            Skill::new()
                .with_damage("damage.fire", 16.0, 24.0)
                .with_damage("damage.cold", 4.0, 8.0)
                .with_crit_chance(0.25)
                .with_cost(12.0)
                .with_cooldown(0.5),
        )
}

/// A caster owning `ability` as `cinder`, with mana and its stats.
fn caster(world: &mut World, ability: Ability, stats: Stats) -> Entity {
    world
        .resource_mut::<DataRegistry>()
        .insert("cinder", ability);
    world.spawn_with((
        stats.with("mana", 100.0),
        Tags::new(["team.player"]),
        Abilities::new().with(DataRef::by_id("cinder")),
    ))
}

fn sheet_of(world: &World, holder: Entity) -> Sheet {
    let ability = world
        .resource::<DataRegistry>()
        .get::<Ability>("cinder")
        .unwrap()
        .clone();
    resolve(world, holder, "cinder", &ability, ability.skill().unwrap())
}

fn sums(part: &DeliveryPart) -> (f64, f64) {
    let (_, factor, product, ..) = part.hit.sums().numbers();
    (factor - 1.0, product)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn skill_level_adds_add_lines_in_context_and_clamps_to_1_through_40() {
    let (mut world, _) = rig();
    let ability = cinder().with_skill(
        Skill::new()
            .with_damage("damage.fire", 10.0, 30.0)
            .with_level_curve("damage", DataRef::by_id("double_by_level")),
    );
    let mut stats = Stats::new();
    let spells = TagFilter::new().all(["skill.spell"]);
    let attacks = TagFilter::new().all(["skill.attack"]);
    stats.add_line(
        Stats::SKILL_LEVEL,
        "passive:lore",
        Line::new(Modifier::Add(3.0)).with(spells),
    );
    stats.add_line(
        Stats::SKILL_LEVEL,
        "passive:drill",
        Line::new(Modifier::Add(9.0)).with(attacks),
    );
    stats.add_line(
        Stats::SKILL_LEVEL,
        "passive:odd",
        Line::new(Modifier::Mul(10.0)),
    );
    let holder = caster(&mut world, ability, stats);
    world
        .get_mut::<Abilities>(holder)
        .unwrap()
        .set_level("cinder", 3);
    let sheet = sheet_of(&world, holder);
    assert_eq!(
        sheet.delivery.level(),
        6.0,
        "3 and the spell's 3; the attack's and a `mul` none"
    );
    assert_eq!(
        sheet.delivery.parts[0].range,
        [15.0, 45.0],
        "the curve's 30 at 6: × 1.5"
    );
    world
        .get_mut::<Abilities>(holder)
        .unwrap()
        .set_level("cinder", 40);
    assert_eq!(sheet_of(&world, holder).delivery.level(), 40.0, "clamped");
    let mut low = Stats::new();
    low.add_line(Stats::SKILL_LEVEL, "curse", Line::new(Modifier::Add(-9.0)));
    world.insert(holder, low.with("mana", 100.0));
    world
        .get_mut::<Abilities>(holder)
        .unwrap()
        .set_level("cinder", 2);
    assert_eq!(
        sheet_of(&world, holder).delivery.level(),
        1.0,
        "clamped below"
    );
}

#[test]
fn a_level_curve_scales_a_range_about_its_midpoint() {
    let (mut world, _) = rig();
    let ability = cinder().with_skill(
        Skill::new()
            .with_damage("damage.fire", 16.0, 24.0)
            .with_level_curve("damage", DataRef::by_id("double_by_level")),
    );
    let holder = caster(&mut world, ability, Stats::new());
    let at = |world: &World| sheet_of(world, holder).delivery.parts[0].range;
    assert_eq!(
        at(&world),
        [16.0, 24.0],
        "level 1: the curve's 20 is the midpoint"
    );
    world
        .get_mut::<Abilities>(holder)
        .unwrap()
        .set_level("cinder", 11);
    assert_eq!(at(&world), [32.0, 48.0], "level 11: 40, the spread kept");
}

#[test]
fn a_skill_local_line_reaches_only_its_skill_and_added_adds_to_its_types_range() {
    let (mut world, _) = rig();
    let holder = caster(&mut world, cinder(), Stats::new());
    world
        .resource_mut::<DataRegistry>()
        .insert("other", cinder());
    world
        .get_mut::<Abilities>(holder)
        .unwrap()
        .add(DataRef::by_id("other"));
    let abilities = world.get_mut::<Abilities>(holder).unwrap();
    abilities.add_skill_lines(
        "cinder",
        "support:twin",
        [
            SkillLine::stat("damage", Line::new(Modifier::Mul(0.8))),
            SkillLine::added("damage.fire", 4.0, 6.0),
            SkillLine::added("damage.cold", 1.0, 1.0).with(TagFilter::new().all(["skill.attack"])),
        ],
    );
    let sheet = sheet_of(&world, holder);
    let fire = &sheet.delivery.parts[1];
    assert_eq!(
        (fire.kind.as_str(), fire.range),
        ("damage.fire", [20.0, 30.0])
    );
    assert_eq!(
        sheet.delivery.parts[0].range,
        [4.0, 8.0],
        "the attack's `added` skipped"
    );
    assert!(close(sums(fire).1, 0.8));
    let other = world
        .resource::<DataRegistry>()
        .get::<Ability>("other")
        .unwrap()
        .clone();
    let theirs = resolve(&world, holder, "other", &other, other.skill().unwrap());
    assert_eq!(
        theirs.delivery.parts[1].range,
        [16.0, 24.0],
        "the other skill takes none"
    );
    assert!(close(sums(&theirs.delivery.parts[1]).1, 1.0));
    let abilities = world.get_mut::<Abilities>(holder).unwrap();
    assert_eq!(abilities.remove_skill_lines("cinder", "support:twin"), 3);
    assert_eq!(
        sheet_of(&world, holder).delivery.parts[1].range,
        [16.0, 24.0]
    );
}

#[test]
fn the_sheets_cost_and_cooldown_replace_the_abilitys() {
    let (mut world, _) = rig();
    let mut stats = Stats::new();
    stats.add_line(Stats::COST, "item:9", Line::new(Modifier::Mul(1.5)));
    let holder = caster(&mut world, cinder(), stats);
    let sheet = sheet_of(&world, holder);
    assert_eq!((sheet.cost, sheet.cooldown), (Some(18.0), 0.5));
    assert_eq!(
        crate::use_ability(&mut world, holder, "cinder"),
        crate::Used::Used
    );
    let stats = world.get::<Stats>(holder).unwrap();
    assert_eq!(
        stats.base("mana"),
        Some(82.0),
        "the sheet's 12 × 1.5, not the ability's 5"
    );
    let left = world
        .get::<Abilities>(holder)
        .unwrap()
        .cooldown_left("cinder");
    assert_eq!(left, Some(0.5));
    // Without its own, the ability's.
    let plain = Ability::new()
        .with_cost("mana", 5.0)
        .with_cooldown(2.0)
        .with_payload(crate::Payload::Hitbox(0.1))
        .with_skill(Skill::new().with_damage("damage.fire", 1.0, 1.0));
    world.resource_mut::<DataRegistry>().insert("cinder", plain);
    assert_eq!(
        (
            sheet_of(&world, holder).cost,
            sheet_of(&world, holder).cooldown
        ),
        (Some(7.5), 2.0)
    );
}

#[test]
fn a_two_part_sheet_hit_draws_twice_both_parts_at_one_u_the_crit_draw_second() {
    let (mut world, _) = rig();
    let holder = caster(&mut world, cinder(), Stats::new());
    let target = world.spawn_with((Health::new(1000.0),));
    let delivery = sheet_of(&world, holder).delivery;
    let request = DamageRequest::from_delivery(&world, target, &delivery);
    let mids: Vec<f32> = request
        .parts()
        .iter()
        .map(crate::DamagePart::amount)
        .collect();
    assert_eq!(mids, [6.0, 20.0], "the midpoints until the draw");
    world.insert_resource(KitRng::seeded(11));
    let mut stream = KitRng::seeded(11);
    let (u, roll) = (stream.unit(), stream.unit());
    request.apply(&mut world);
    assert_eq!(world.resource::<KitRng>().draws(), 2);
    let crit = roll < 0.25;
    let times = if crit { 1.5 } else { 1.0 };
    let parts: Vec<f32> = world
        .resource::<EventQueue<DamagedPart>>()
        .iter()
        .map(|part| part.amount)
        .collect();
    let expect = |min: f32, max: f32| {
        ((f64::from(min) + f64::from(u) * f64::from(max - min)) * times) as f32
    };
    assert_eq!(
        parts,
        [expect(4.0, 8.0), expect(16.0, 24.0)],
        "u {u}, crit draw {roll}"
    );
    assert_eq!(
        world
            .resource::<EventQueue<Damaged>>()
            .iter()
            .next()
            .unwrap()
            .crit,
        crit
    );
}

#[test]
fn a_deferred_line_folds_in_at_the_hit_against_the_target_and_the_state() {
    let (mut world, _) = rig();
    let mut stats = Stats::new();
    let chilled = TagFilter::new().all(["status.chilled"]);
    let chained = TagFilter::new().all(["delivery.chained"]);
    stats.add_line(
        Stats::DAMAGE,
        "passive:cold_snap",
        Line::new(Modifier::Pct(0.5)).against(chilled.clone()),
    );
    stats.add_line(
        Stats::DAMAGE,
        "support:ricochet",
        Line::new(Modifier::Mul(0.5)).with(chained),
    );
    stats.add_line(
        Stats::CRIT_CHANCE,
        "passive:exploit",
        Line::new(Modifier::Add(1.0)).against(chilled),
    );
    let holder = caster(
        &mut world,
        cinder().with_skill(Skill::new().with_damage("damage.fire", 10.0, 10.0)),
        stats,
    );
    let delivery = sheet_of(&world, holder).delivery;
    assert_eq!(delivery.deferred.len(), 3);
    let warm = world.spawn_with((Health::new(1000.0),));
    let cold = world.spawn_with((Health::new(1000.0), Tags::new(["status.chilled"])));
    world.insert_resource(KitRng::seeded(1));
    let hit = |world: &mut World, target, delivery: &Delivery| {
        DamageRequest::from_delivery(world, target, delivery).apply(world);
        let sent = world
            .resource::<EventQueue<Damaged>>()
            .iter()
            .last()
            .copied()
            .unwrap();
        (sent.amount, sent.crit)
    };
    let (amount, _) = hit(&mut world, warm, &delivery);
    assert!(amount == 10.0 || amount == 15.0, "{amount}");
    assert_eq!(
        hit(&mut world, cold, &delivery),
        (22.5, true),
        "15 × 1.5, a sure crit against the chill"
    );
    let chain = delivery.clone().with_state(Tags::new(["delivery.chained"]));
    assert_eq!(hit(&mut world, cold, &chain), (11.25, true));
}

#[test]
fn a_line_on_what_a_use_spends_may_not_wait_for_the_hit() {
    let marked = TagFilter::new().all(["status.marked"]);
    for bad in [
        json!({ "stat": "cost", "modifier": { "mul": 2 }, "against": { "all": ["status.marked"] } }),
        json!({ "stat": "skill_level", "modifier": { "add": 1 }, "with": { "all": ["delivery.chained"] } }),
        json!({ "stat": "cooldown", "modifier": { "mul": 2 }, "against": { "none": ["boss"] } }),
        json!({ "added": { "damage.fire": [1, 2] }, "against": { "all": ["status.marked"] } }),
        json!({ "added": { "damage.fire": [3, 2] } }),
        json!({ "pen": { "damage.fire": 0.1 }, "added": { "damage.fire": [1, 2] } }),
    ] {
        assert!(
            serde_json::from_value::<SkillLine>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    let skill = json!({ "lines": [{ "stat": "cost", "modifier": { "mul": 2 }, "against": { "all": ["x"] } }] });
    assert!(serde_json::from_value::<Skill>(skill).is_err());
    let stats = json!({ "cost": { "base": 1, "lines": [{ "modifier": { "mul": 2 }, "against": { "all": ["x"] } }] } });
    assert!(serde_json::from_value::<Stats>(stats).is_err());
    // A damage line, a crit line and a `pen` line may.
    for good in [
        json!({ "stat": "damage", "modifier": { "mul": 2 }, "against": { "all": ["status.marked"] } }),
        json!({ "stat": "crit_chance", "modifier": { "add": 0.5 }, "with": { "all": ["delivery.forked"] } }),
        json!({ "pen": { "damage.fire": 0.1 }, "against": { "all": ["status.marked"] } }),
    ] {
        assert!(
            serde_json::from_value::<SkillLine>(good.clone()).is_ok(),
            "{good}"
        );
    }
    let mut stats = Stats::new();
    let refused = std::panic::catch_unwind(move || {
        stats.add_line(
            Stats::COST,
            "x",
            Line::new(Modifier::Mul(2.0)).against(marked.clone()),
        );
    });
    assert!(refused.is_err(), "by `add_line`");
    let refused = std::panic::catch_unwind(|| {
        let mut abilities = Abilities::new();
        abilities.add_skill_lines(
            "cinder",
            "support:x",
            [SkillLine::added("damage.fire", 1.0, 2.0).against(TagFilter::new().all(["boss"]))],
        );
    });
    assert!(refused.is_err(), "by `add_skill_lines`");
}

#[test]
fn a_deliverys_hit_reads_the_holders_tags_at_the_use_for_every_against() {
    let (mut world, _) = rig();
    let mut stats = Stats::new();
    let marked = TagFilter::new().all(["status.marked"]);
    stats.add_line(
        Stats::DAMAGE,
        "passive:x",
        Line::new(Modifier::Mul(2.0)).while_holder(marked.clone()),
    );
    let holder = caster(
        &mut world,
        cinder().with_skill(Skill::new().with_damage("damage.fire", 10.0, 10.0)),
        stats,
    );
    world
        .get_mut::<Tags>(holder)
        .unwrap()
        .insert("status.marked");
    let delivery = sheet_of(&world, holder).delivery;
    world
        .get_mut::<Tags>(holder)
        .unwrap()
        .remove("status.marked");
    // A defender whose lines read the attacker: its `damage_taken` and its
    // resistance, against the marked.
    let mut taken = Stats::new().with(Stats::DAMAGE_TAKEN, 1.0);
    taken.add_line(
        Stats::DAMAGE_TAKEN,
        "base",
        Line::new(Modifier::Mul(0.5)).against(marked.clone()),
    );
    let mut resist = Resist::new();
    resist.add_line(
        "damage.fire",
        "ward",
        Line::new(Modifier::Mul(0.5)).against(marked),
    );
    let target = world.spawn_with((Health::new(1000.0), taken, resist));
    world.insert_resource(KitRng::seeded(1));
    DamageRequest::from_delivery(&world, target, &delivery).apply(&mut world);
    let amount = world
        .resource::<EventQueue<Damaged>>()
        .iter()
        .last()
        .unwrap()
        .amount;
    let crit = if amount > 5.0 { 1.5 } else { 1.0 };
    assert_eq!(
        amount,
        (5.0 * crit) as f32,
        "20 at the use, the holder marked then: × 0.5 × 0.5"
    );
}

#[test]
fn a_delivery_whose_holder_is_gone_hits_with_no_source_and_its_damage() {
    let (mut world, mut schedule) = rig();
    let holder = caster(
        &mut world,
        cinder().with_skill(Skill::new().with_damage("damage.fire", 10.0, 10.0)),
        Stats::new(),
    );
    let delivery = sheet_of(&world, holder).delivery;
    let bolt = placed(&mut world, "bolt");
    world.insert(bolt, delivery.clone());
    let target = placed(&mut world, "target");
    world.insert(target, Health::new(1000.0));
    world.despawn(holder);
    let saved = capture_world(&world).unwrap();
    let hit = |world: &mut World, target: Entity, delivery: &Delivery| {
        world.insert_resource(KitRng::seeded(4));
        DamageRequest::from_delivery(world, target, delivery).apply(world);
        let sent = world
            .resource::<EventQueue<Damaged>>()
            .iter()
            .last()
            .copied()
            .unwrap();
        (sent.amount, sent.source)
    };
    let before = hit(&mut world, target, &delivery);
    assert_eq!(before.1, None, "no source once the holder is gone");
    let (mut loaded, _) = rig();
    let (bolt, target) = (placed(&mut loaded, "bolt"), placed(&mut loaded, "target"));
    restore_world(&mut loaded, &saved, &(Loaded,)).unwrap();
    let back = loaded.get::<Delivery>(bolt).unwrap().clone();
    assert_eq!(back.holder(), None);
    assert_eq!(
        hit(&mut loaded, target, &back),
        before,
        "the same damage after a load"
    );
    let _ = &mut schedule;
}

#[test]
fn a_saved_delivery_loads_with_its_holder_and_resolves_the_same() {
    let (mut world, _) = rig();
    let mut stats = Stats::new();
    stats.add_line(
        Stats::DAMAGE,
        "passive:x",
        Line::new(Modifier::Pct(0.5)).against(TagFilter::new().all(["status.chilled"])),
    );
    let holder = caster(&mut world, cinder(), stats);
    tungsten_core::save::name(&mut world, holder, None, "caster").unwrap();
    let delivery = sheet_of(&world, holder).delivery.armed(3);
    let bolt = placed(&mut world, "bolt");
    world.insert(bolt, delivery.clone());
    let saved = capture_world(&world).unwrap();
    let (mut loaded, _) = rig();
    loaded
        .resource_mut::<DataRegistry>()
        .insert("cinder", cinder());
    let (caster_b, bolt_b) = (placed(&mut loaded, "caster"), placed(&mut loaded, "bolt"));
    restore_world(&mut loaded, &saved, &(Loaded,)).unwrap();
    let back = loaded.get::<Delivery>(bolt_b).unwrap().clone();
    assert_eq!(back.holder(), Some(caster_b));
    let mut expected = delivery.clone();
    expected.holder = Some(caster_b);
    assert_eq!(back, expected, "every snapshot field");
    let cold =
        |world: &mut World| world.spawn_with((Health::new(1000.0), Tags::new(["status.chilled"])));
    let (a, b) = (cold(&mut world), cold(&mut loaded));
    for (world, target, delivery) in [(&mut world, a, &delivery), (&mut loaded, b, &back)] {
        world.insert_resource(KitRng::seeded(9));
        DamageRequest::from_delivery(world, target, delivery).apply(world);
    }
    let amount = |world: &World| {
        world
            .resource::<EventQueue<Damaged>>()
            .iter()
            .last()
            .unwrap()
            .amount
    };
    assert_eq!(amount(&world), amount(&loaded));
}

#[test]
fn an_ability_without_a_skill_uses_as_before() {
    let (mut world, _) = rig();
    let plain = Ability::new()
        .with_cost("mana", 5.0)
        .with_cooldown(2.0)
        .with_payload(crate::Payload::Hitbox(0.1));
    let holder = caster(&mut world, plain, Stats::new());
    assert_eq!(
        crate::use_ability(&mut world, holder, "cinder"),
        crate::Used::Used
    );
    assert_eq!(world.get::<Stats>(holder).unwrap().base("mana"), Some(95.0));
    assert_eq!(
        world
            .get::<Abilities>(holder)
            .unwrap()
            .cooldown_left("cinder"),
        Some(2.0)
    );
    assert!(world.get::<Delivery>(holder).is_none());
    damage(&mut world, holder, 0.0);
}

// 7.10a, Step 6: conversion and extra with history; §9.1.

/// A skill of `damage` (type to range) and `lines`, its sheet resolved for
/// a holder with `stats`.
fn sheet_with(
    world: &mut World,
    damage: &[(&str, f32, f32)],
    lines: Vec<SkillLine>,
    stats: Stats,
) -> Delivery {
    let mut skill = Skill::new();
    for &(kind, min, max) in damage {
        skill = skill.with_damage(kind, min, max);
    }
    for line in lines {
        skill = skill.with_line(line);
    }
    let holder = caster(world, cinder().with_skill(skill), stats);
    sheet_of(world, holder).delivery
}

/// The parts' types, histories and ranges.
fn shape(delivery: &Delivery) -> Vec<(String, Vec<String>, [f32; 2])> {
    delivery
        .parts
        .iter()
        .map(|part| (part.kind.clone(), part.history.clone(), part.range))
        .collect()
}

fn fire() -> String {
    "damage.fire".to_string()
}

fn cold() -> String {
    "damage.cold".to_string()
}

#[test]
fn a_converted_share_keeps_its_history_and_never_converts_again() {
    let (mut world, _) = rig();
    let delivery = sheet_with(
        &mut world,
        &[("damage.fire", 10.0, 20.0)],
        vec![
            SkillLine::convert("damage.fire", "damage.cold", 0.5),
            SkillLine::convert("damage.cold", "damage.fire", 1.0),
        ],
        Stats::new(),
    );
    assert_eq!(
        shape(&delivery),
        [
            (fire(), vec![], [5.0, 10.0]),
            (cold(), vec![fire()], [5.0, 10.0])
        ],
        "one pass: the cold share stays cold"
    );
}

#[test]
fn shares_past_one_normalize_and_equal_parts_merge() {
    let (mut world, _) = rig();
    let delivery = sheet_with(
        &mut world,
        &[("damage.fire", 10.0, 10.0)],
        vec![
            SkillLine::convert("damage.fire", "damage.cold", 0.75),
            SkillLine::convert("damage.fire", "damage.cold", 0.75),
        ],
        Stats::new(),
    );
    assert_eq!(
        shape(&delivery),
        [(cold(), vec![fire()], [10.0, 10.0])],
        "1.5 normalized, merged"
    );
    // A native cold part and a converted one stay apart; two natives
    // merge.
    let delivery = sheet_with(
        &mut world,
        &[("damage.fire", 10.0, 10.0), ("damage.cold", 2.0, 2.0)],
        vec![
            SkillLine::convert("damage.fire", "damage.cold", 0.5),
            SkillLine::added("damage.cold", 1.0, 1.0),
        ],
        Stats::new(),
    );
    assert_eq!(
        shape(&delivery),
        [
            (cold(), vec![], [3.0, 3.0]),
            (fire(), vec![], [5.0, 5.0]),
            (cold(), vec![fire()], [5.0, 5.0]),
        ]
    );
}

#[test]
fn extra_parts_come_from_every_part_carrying_from_and_make_none() {
    let (mut world, _) = rig();
    let delivery = sheet_with(
        &mut world,
        &[("damage.fire", 10.0, 10.0)],
        vec![
            SkillLine::convert("damage.fire", "damage.cold", 0.5),
            SkillLine::extra("damage.fire", "damage.cold", 0.5),
            SkillLine::extra("damage.cold", "damage.fire", 0.5),
        ],
        Stats::new(),
    );
    // Fire to cold from the fire part (merging into the converted cold) and
    // from the converted cold (fire by its history); cold to fire from the
    // converted cold alone, none from the extra cold.
    let both = vec![cold(), fire()];
    assert_eq!(
        shape(&delivery),
        [
            (fire(), vec![], [5.0, 5.0]),
            (cold(), vec![fire()], [7.5, 7.5]),
            (cold(), both.clone(), [2.5, 2.5]),
            (fire(), both, [2.5, 2.5]),
        ]
    );
}

#[test]
fn a_line_reaches_a_part_by_its_history_and_pen_by_its_type() {
    let (mut world, _) = rig();
    let mut stats = Stats::new();
    let by_fire = TagFilter::new().any(["damage.fire"]);
    stats.add_line(
        Stats::DAMAGE,
        "item:searing",
        Line::new(Modifier::Pct(0.5)).with(by_fire.clone()),
    );
    let delivery = sheet_with(
        &mut world,
        &[("damage.fire", 10.0, 10.0), ("damage.cold", 4.0, 4.0)],
        vec![
            SkillLine::convert("damage.fire", "damage.cold", 0.5),
            SkillLine::pen("damage.cold", 0.25).with(by_fire.clone()),
        ],
        stats,
    );
    let parts: Vec<(String, Vec<String>, f64, f32)> = delivery
        .parts
        .iter()
        .map(|part| {
            (
                part.kind.clone(),
                part.history.clone(),
                sums(part).0,
                part.pen,
            )
        })
        .collect();
    assert_eq!(
        parts,
        [
            (cold(), vec![], 0.0, 0.0),
            (fire(), vec![], 0.5, 0.0),
            (cold(), vec![fire()], 0.5, 0.25),
        ],
        "searing reaches the converted cold by its history; the cold `pen` with fire only that one"
    );
    // A defender's `damage_taken` so scoped halves the fire and the
    // converted cold, not the native cold.
    let mut taken = Stats::new().with(Stats::DAMAGE_TAKEN, 1.0);
    taken.add_line(
        Stats::DAMAGE_TAKEN,
        "base",
        Line::new(Modifier::Mul(0.5)).with(by_fire),
    );
    let target = world.spawn_with((Health::new(1000.0), taken));
    world.insert_resource(KitRng::seeded(7228));
    DamageRequest::from_delivery(&world, target, &delivery).apply(&mut world);
    let landed: Vec<f32> = world
        .resource::<EventQueue<DamagedPart>>()
        .iter()
        .map(|part| part.amount)
        .collect();
    assert_eq!(landed[0], 4.0, "native cold, whole");
    assert!(
        (landed[1] - 3.75).abs() < 1e-4,
        "fire 5 × 1.5, halved: {landed:?}"
    );
    assert!(
        (landed[2] - 3.75).abs() < 1e-4,
        "converted cold 5 × 1.5, halved: {landed:?}"
    );
}

#[test]
fn a_convert_or_extra_line_may_not_wait_for_the_hit() {
    for bad in [
        json!({ "convert": { "from": "damage.fire", "to": "damage.cold", "pct": 0.5 }, "against": { "all": ["boss"] } }),
        json!({ "extra": { "from": "damage.fire", "to": "damage.cold", "pct": 0.5 }, "with": { "all": ["delivery.chained"] } }),
        json!({ "convert": { "from": "damage.fire", "to": "damage.fire", "pct": 0.5 } }),
        json!({ "extra": { "from": "damage.fire", "to": "damage.cold", "pct": 1.5 } }),
    ] {
        assert!(
            serde_json::from_value::<SkillLine>(bad.clone()).is_err(),
            "{bad}"
        );
    }
    let good = json!({ "extra": { "from": "damage.fire", "to": "damage.cold", "pct": 0.25 }, "with": { "all": ["skill.spell"] } });
    let line: SkillLine = serde_json::from_value(good.clone()).unwrap();
    assert_eq!(line.as_extra(), Some(("damage.fire", "damage.cold", 0.25)));
    assert_eq!(serde_json::to_value(&line).unwrap(), good);
    let refused = std::panic::catch_unwind(|| {
        SkillLine::convert("damage.fire", "damage.cold", 0.5)
            .against(TagFilter::new().all(["boss"]))
    });
    assert!(refused.is_err());
}

#[test]
fn with_damage_panic_names_itself() {
    for (kind, min, max) in [
        ("Fire", 1.0, 2.0),
        ("damage.fire", 3.0, 2.0),
        ("damage.fire", -1.0, 2.0),
    ] {
        let refused = std::panic::catch_unwind(|| Skill::new().with_damage(kind, min, max));
        let Err(panic) = refused else {
            panic!("Skill::with_damage({kind}, {min}, {max}) builds");
        };
        let message = panic.downcast_ref::<String>().unwrap();
        assert!(
            message.starts_with("Skill::with_damage:"),
            "Skill::with_damage({kind}, {min}, {max}) panics as another: {message}"
        );
    }
}

#[test]
fn a_request_without_a_sheet_converts_as_before() {
    let (mut world, _) = rig();
    let target = world.spawn_with((Health::new(1000.0),));
    DamageRequest::from_parts(
        target,
        [crate::DamagePart::new(8.0).with_tags(Tags::new(["damage.fire"]))],
    )
    .with_conversion(
        crate::Conversion::new()
            .with_rule("damage.fire", "damage.cold", 0.75)
            .with_rule("damage.fire", "damage.cold", 0.75),
    )
    .apply(&mut world);
    let parts: Vec<f32> = world
        .resource::<EventQueue<DamagedPart>>()
        .iter()
        .map(|part| part.amount)
        .collect();
    assert_eq!(
        parts,
        [8.0],
        "both shares normalized into one cold part, as before"
    );
}

/// §9.1's caster: Cinder Volley at fire 16 to 24 with `threefold`,
/// `ricochet` and `rimecraft` as skill-local `support:` lines, the
/// passives, the wand's and the status's lines on its stats, and the
/// rings' `pen` and, with `ring`, the unique's `extra` as holder lines.
fn nine_one(world: &mut World, ring: bool) -> Entity {
    let all = |tag: &str| TagFilter::new().all([tag]);
    let any = |tag: &str| TagFilter::new().any([tag]);
    let mut stats = Stats::new();
    for (source, modifier, filter) in [
        (
            "passive:spellcraft",
            Modifier::Pct(0.40),
            all("skill.spell"),
        ),
        (
            "item:9137 implicit",
            Modifier::Pct(0.08),
            all("skill.spell"),
        ),
        (
            "item:9137 spellwoven",
            Modifier::Pct(0.26),
            all("skill.spell"),
        ),
        ("item:9137 searing", Modifier::Pct(0.22), any("damage.fire")),
        (
            "passive:frostcraft",
            Modifier::Pct(0.20),
            any("damage.cold"),
        ),
        (
            "passive:marksman",
            Modifier::Pct(0.25),
            all("skill.projectile"),
        ),
        ("passive:brawler", Modifier::Pct(0.30), all("skill.melee")),
        ("status#41", Modifier::Mul(1.1), any("damage.fire")),
    ] {
        stats.add_line(Stats::DAMAGE, source, Line::new(modifier).with(filter));
    }
    stats.add_line(
        Stats::DAMAGE,
        "passive:cold_snap",
        Line::new(Modifier::Pct(0.20)).against(all("status.chilled")),
    );
    stats.add_line(
        Stats::CRIT_CHANCE,
        "passive:precision",
        Line::new(Modifier::Pct(0.5)),
    );
    stats.add_line(
        Stats::CRIT_MULTIPLIER,
        "passive:deadeye",
        Line::new(Modifier::Add(0.4)),
    );
    let volley = Ability::new()
        .with_cost("mana", 1.0)
        .with_tags(["skill.spell", "skill.projectile", "skill.fire"])
        .with_payload(crate::Payload::Hitbox(0.1))
        .with_skill(
            Skill::new()
                .with_damage("damage.fire", 16.0, 24.0)
                .with_crit_chance(0.06)
                .with_cost(12.0),
        );
    let holder = caster(world, volley, stats);
    let abilities = world.get_mut::<Abilities>(holder).unwrap();
    abilities.add_skill_lines(
        "cinder",
        "support:threefold",
        [
            SkillLine::stat("damage", Line::new(Modifier::Mul(0.8))),
            SkillLine::stat("cost", Line::new(Modifier::Mul(1.3))),
        ],
    );
    abilities.add_skill_lines(
        "cinder",
        "support:ricochet",
        [
            SkillLine::stat(
                "damage",
                Line::new(Modifier::Mul(0.85)).with(all("delivery.chained")),
            ),
            SkillLine::stat("cost", Line::new(Modifier::Mul(1.2))),
        ],
    );
    abilities.add_skill_lines(
        "cinder",
        "support:rimecraft",
        [
            SkillLine::convert("damage.fire", "damage.cold", 0.5),
            SkillLine::stat("cost", Line::new(Modifier::Mul(1.1))),
        ],
    );
    abilities.add_lines("item:ring", [SkillLine::pen("damage.fire", 0.10)]);
    if ring {
        abilities.add_lines(
            "item:9140",
            [SkillLine::extra("damage.cold", "damage.fire", 0.18)],
        );
    }
    holder
}

/// A chilled fen brute: fire 0.6, cold 0.75, no floors.
fn brute(world: &mut World) -> Entity {
    world.spawn_with((
        Health::new(100_000.0),
        Tags::new(["status.chilled"]),
        Resist::new()
            .with_factor("damage.fire", 0.6)
            .with_factor("damage.cold", 0.75),
    ))
}

/// The hit `delivery` lands on `target` under `seed`: its amount and crit.
fn landing(world: &mut World, target: Entity, delivery: &Delivery, seed: u64) -> (f32, bool) {
    world.insert_resource(KitRng::seeded(seed));
    DamageRequest::from_delivery(world, target, delivery).apply(world);
    let hit = world
        .resource::<EventQueue<Damaged>>()
        .iter()
        .last()
        .copied()
        .unwrap();
    (hit.amount, hit.crit)
}

/// §9.1's pinned seeds: the first draw within 10⁻⁴ of 0.5 at both, the
/// second missing a 0.09 chance at the first and making it at the second.
const PLAIN: u64 = 7228;
const CRIT: u64 = 2638;

#[test]
fn nine_one_hits_at_32_07_crits_at_60_94_chains_at_27_26_and_the_ring_adds_2_89() {
    for (seed, crit) in [(PLAIN, false), (CRIT, true)] {
        let mut rng = KitRng::seeded(seed);
        let (u, roll) = (rng.unit(), rng.unit());
        assert!(
            (u - 0.5).abs() < 1e-4 && (roll < 0.09) == crit,
            "seed {seed}: {u}, {roll}"
        );
    }
    let (mut world, _) = rig();
    let holder = nine_one(&mut world, false);
    let sheet = sheet_of(&world, holder);
    let delivery = sheet.delivery;
    let chance = delivery.crit_chance.sums().value(0.0, 1.0);
    let multiplier = delivery.crit_multiplier.sums().value(1.0, f32::INFINITY);
    assert!((chance - 0.09).abs() < 1e-6, "{chance}");
    assert!((multiplier - 1.9).abs() < 1e-6, "{multiplier}");
    let cost = sheet.cost.unwrap();
    assert!((cost - 20.59).abs() < 0.005, "12 × 1.3 × 1.2 × 1.1: {cost}");
    assert_eq!(
        shape(&delivery),
        [
            (fire(), vec![], [8.0, 12.0]),
            (cold(), vec![fire()], [8.0, 12.0])
        ],
        "half the fire to cold"
    );
    let near = |got: f32, want: f32| (got - want).abs() < 0.005;
    let target = brute(&mut world);
    let (hit, crit) = landing(&mut world, target, &delivery, PLAIN);
    assert!(near(hit, 32.0716) && !crit, "the first hit: {hit}");
    let (critical, crit) = landing(&mut world, target, &delivery, CRIT);
    assert!(near(critical, 60.94) && crit, "on a crit: {critical}");
    let chained = delivery.clone().with_state(Tags::new(["delivery.chained"]));
    let (hit_chained, _) = landing(&mut world, target, &chained, PLAIN);
    assert!(near(hit_chained, 27.26), "a chained hit: {hit_chained}");
    // Worn with the unique ring: 18 % of cold as extra fire.
    let (mut ringed, _) = rig();
    let holder = nine_one(&mut ringed, true);
    let delivery = sheet_of(&ringed, holder).delivery;
    let target = brute(&mut ringed);
    let (with_ring, _) = landing(&mut ringed, target, &delivery, PLAIN);
    assert!(
        near(with_ring - hit, 2.89),
        "the ring's extra fire: {}",
        with_ring - hit
    );
}

// 7.10a, Step 7: why-records.

#[test]
fn nine_ones_cold_part_records_its_listing_as_a_set_with_its_draw_factor_and_damage_taken() {
    let (mut world, _) = rig();
    world.insert_resource(KitExplain::new());
    let holder = nine_one(&mut world, false);
    let delivery = sheet_of(&world, holder).delivery;
    let target = brute(&mut world);
    landing(&mut world, target, &delivery, PLAIN);
    let hit = world.resource::<KitExplain>().last_hit().unwrap();
    let part = &hit.parts[1];
    assert_eq!((&part.tags, &part.history), (&vec![cold()], &vec![fire()]));
    let all = |tag: &str| Scope::new().with(TagFilter::new().all([tag]));
    let any = |tag: &str| Scope::new().with(TagFilter::new().any([tag]));
    let against = Scope::new().against(TagFilter::new().all(["status.chilled"]));
    let use_ = (ReadAt::Use, LineOutcome::Applied);
    let history = (ReadAt::Use, LineOutcome::ThroughHistory);
    let skipped = |read, why: &str| (read, LineOutcome::Skipped(why.to_owned()));
    let mut want = vec![
        (
            "passive:spellcraft",
            Modifier::Pct(0.40),
            all("skill.spell"),
            use_.clone(),
        ),
        (
            "item:9137 implicit",
            Modifier::Pct(0.08),
            all("skill.spell"),
            use_.clone(),
        ),
        (
            "item:9137 spellwoven",
            Modifier::Pct(0.26),
            all("skill.spell"),
            use_.clone(),
        ),
        (
            "item:9137 searing",
            Modifier::Pct(0.22),
            any("damage.fire"),
            history.clone(),
        ),
        (
            "passive:frostcraft",
            Modifier::Pct(0.20),
            any("damage.cold"),
            use_.clone(),
        ),
        (
            "passive:marksman",
            Modifier::Pct(0.25),
            all("skill.projectile"),
            use_.clone(),
        ),
        (
            "passive:brawler",
            Modifier::Pct(0.30),
            all("skill.melee"),
            skipped(ReadAt::Use, "skill.melee not in context"),
        ),
        ("status#41", Modifier::Mul(1.1), any("damage.fire"), history),
        (
            "passive:cold_snap",
            Modifier::Pct(0.20),
            against,
            (ReadAt::Hit, LineOutcome::Applied),
        ),
        ("support:threefold", Modifier::Mul(0.8), Scope::new(), use_),
        (
            "support:ricochet",
            Modifier::Mul(0.85),
            all("delivery.chained"),
            skipped(ReadAt::Hit, "delivery.chained not set"),
        ),
    ];
    let mut got: Vec<_> = part
        .lines
        .iter()
        .map(|line| {
            assert_eq!(line.stat, "damage");
            (
                line.source.as_str(),
                line.modifier,
                line.scope.clone(),
                (line.read, line.outcome.clone()),
            )
        })
        .collect();
    want.sort_by(|a, b| a.0.cmp(b.0));
    got.sort_by(|a, b| a.0.cmp(b.0));
    assert_eq!(got, want);
    // Its draw, factor, crit draw, resistance and damage taken.
    let mut rng = KitRng::seeded(PLAIN);
    let (u, roll) = (rng.unit(), rng.unit());
    assert_eq!(hit.draw, Some(u));
    assert_eq!(
        hit.crit,
        crate::CritRecord::Drawn {
            chance: delivery.crit_chance.sums().value(0.0, 1.0),
            roll,
            multiplier: delivery.crit_multiplier.sums().value(1.0, f32::INFINITY),
        }
    );
    let near = |got: f64, want: f64| (got - want).abs() < 0.005;
    assert!(near(part.base, 10.0) && near(1.0 + part.pct, 2.61) && near(part.mul, 0.88));
    assert!(near(part.before, 22.97) && part.crit == 1.0, "{part:?}");
    let resist = part.resist.unwrap();
    assert_eq!((resist.factor, resist.floor, resist.pen), (0.75, None, 0.0));
    assert!(near(resist.product, 0.75) && part.taken == 1.0);
    assert!(near(f64::from(part.after), 17.23), "{}", part.after);
    assert_eq!(
        hit.parts[0].resist.unwrap().pen,
        0.10,
        "the ring's pen on the fire part"
    );
    // The listing, a line each.
    let listing = hit.to_string();
    for line in [
        "cold part  10.00   from fire 16–24 at u 0.50 → 20.00, converted 0.5 to cold (support:rimecraft)",
        "  pct  +0.40 passive:spellcraft   with skill.spell              use",
        "  pct  +0.22 item:9137 searing    with damage.fire              use (history)",
        "  pct  +0.20 passive:cold_snap    against status.chilled        hit",
        "  pct   0.30 passive:brawler      with skill.melee              skipped: skill.melee not in context",
        "  mul  ×0.80 support:threefold                                  use",
        "  mul  ×0.85 support:ricochet     with delivery.chained         skipped: delivery.chained not set",
        "  = 10.00 × 2.61 × 0.88 = 22.97; no crit (draw 0.85 ≥ 0.09)",
        "  resist  damage.cold 0.75 (no floor; no penetration) → 17.23",
        "  damage_taken 1.00 → 17.23",
    ] {
        assert!(listing.lines().any(|got| got == line), "{line}\n{listing}");
    }
}

#[test]
fn a_skipped_line_names_why() {
    let (mut world, _) = rig();
    world.insert_resource(KitExplain::new());
    let all = |tag: &str| TagFilter::new().all([tag]);
    let mut stats = Stats::new();
    for (source, line) in [
        (
            "passive:brawler",
            Line::new(Modifier::Pct(0.3)).with(all("skill.melee")),
        ),
        (
            "passive:chill",
            Line::new(Modifier::Pct(0.2)).while_holder(all("status.chilled")),
        ),
        (
            "passive:hunter",
            Line::new(Modifier::Pct(0.1)).against(all("status.marked")),
        ),
    ] {
        stats.add_line(Stats::DAMAGE, source, line);
    }
    let holder = caster(&mut world, cinder(), stats);
    world.get_mut::<Abilities>(holder).unwrap().add_skill_lines(
        "cinder",
        "support:ricochet",
        [SkillLine::stat(
            "damage",
            Line::new(Modifier::Mul(0.85)).with(all("delivery.chained")),
        )],
    );
    let delivery = sheet_of(&world, holder).delivery;
    let target = world.spawn_with((Health::new(1000.0),));
    DamageRequest::from_delivery(&world, target, &delivery).apply(&mut world);
    let hit = world.resource::<KitExplain>().last_hit().unwrap();
    let why: Vec<(&str, ReadAt, &LineOutcome)> = hit.parts[0]
        .lines
        .iter()
        .map(|line| (line.source.as_str(), line.read, &line.outcome))
        .collect();
    let skipped = |why: &str| LineOutcome::Skipped(why.to_owned());
    assert_eq!(
        why,
        [
            (
                "passive:brawler",
                ReadAt::Use,
                &skipped("skill.melee not in context")
            ),
            (
                "passive:chill",
                ReadAt::Use,
                &skipped("status.chilled not on the holder")
            ),
            (
                "passive:hunter",
                ReadAt::Hit,
                &skipped("status.marked not on the target")
            ),
            (
                "support:ricochet",
                ReadAt::Hit,
                &skipped("delivery.chained not set")
            ),
        ]
    );
}

#[test]
fn a_sheets_record_rides_its_delivery_to_the_hit() {
    let (mut world, _) = rig();
    world.insert_resource(KitExplain::new());
    let holder = caster(&mut world, cinder(), Stats::new());
    world.insert(
        holder,
        crate::Hitbox::new(crate::HitShape::circle(8.0), 1.0),
    );
    assert_eq!(
        crate::use_ability(&mut world, holder, "cinder"),
        crate::Used::Used
    );
    let sheet = world.resource::<KitExplain>().last_sheet().unwrap();
    assert_eq!((sheet.holder, sheet.ability.as_str()), (holder, "cinder"));
    let names: Vec<&str> = sheet.stats.iter().map(|stat| stat.stat.as_str()).collect();
    assert_eq!(
        names,
        [
            "skill_level",
            "crit_chance",
            "crit_multiplier",
            "cost",
            "cooldown",
            "area"
        ]
    );
    let armed = world.get::<Delivery>(holder).unwrap().clone();
    assert_eq!(
        armed.explain.as_deref(),
        Some(&sheet),
        "on the armed hitbox"
    );
    let target = world.spawn_with((Health::new(1000.0),));
    DamageRequest::from_delivery(&world, target, &armed).apply(&mut world);
    let explain = world.resource::<KitExplain>();
    assert_eq!(explain.last_hit().unwrap().sheet.as_deref(), Some(&sheet));
    assert_eq!(explain.len(), 2, "the use's sheet, then the hit");
}

// Redo 8.7, Step 4: linked supports at the resolve.

/// The rig with the build's supports and `supports` in its data.
fn supported(supports: Vec<(&str, crate::build::Support)>) -> World {
    use tungsten_core::Plugin;

    let (mut world, mut schedule) = rig();
    crate::build::SupportsPlugin.build(&mut schedule, &mut world);
    world.insert_resource(KitExplain::new());
    for (id, support) in supports {
        world.resource_mut::<DataRegistry>().insert(id, support);
    }
    world
}

/// `holder`'s `cinder` linked to `ids`, in order.
fn link(world: &mut World, holder: Entity, ids: &[&str]) {
    let abilities = world.get_mut::<Abilities>(holder).unwrap();
    for id in ids {
        abilities.link("cinder", id);
    }
}

/// The last sheet's support records.
fn records(world: &World) -> Vec<SupportRecord> {
    world
        .resource::<KitExplain>()
        .last_sheet()
        .unwrap()
        .supports
        .clone()
}

fn applied(id: &str) -> SupportRecord {
    SupportRecord {
        id: id.to_owned(),
        applied: true,
        reason: None,
    }
}

fn inert(id: &str, reason: InertReason) -> SupportRecord {
    SupportRecord {
        id: id.to_owned(),
        applied: false,
        reason: Some(reason),
    }
}

/// A support of `group` whose one line multiplies `cost` by `factor`.
fn costing(filter: Option<&str>, group: Option<&str>, factor: f32) -> crate::build::Support {
    let mut support = crate::build::Support::new()
        .with_line(SkillLine::stat("cost", Line::new(Modifier::Mul(factor))));
    if let Some(tag) = filter {
        support = support.supporting(TagFilter::new().all([tag]));
    }
    if let Some(group) = group {
        support = support.with_group(group);
    }
    support
}

#[test]
fn a_linked_support_applies_its_lines_under_its_source() {
    let threefold = costing(Some("skill.spell"), Some("volley"), 1.3).with_line(SkillLine::stat(
        Stats::PROJECTILE_COUNT,
        Line::new(Modifier::Add(2.0)),
    ));
    let mut world = supported(vec![("threefold", threefold)]);
    let holder = caster(&mut world, cinder(), Stats::new());
    assert!(close(
        f64::from(sheet_of(&world, holder).cost.unwrap()),
        12.0
    ));
    link(&mut world, holder, &["threefold"]);
    let sheet = sheet_of(&world, holder);
    assert!(close(f64::from(sheet.cost.unwrap()), 12.0 * 1.3));
    assert_eq!(
        sheet.counts[0],
        Partial::of(&{
            let mut sums = Sums::new(0.0);
            sums.fold(Modifier::Add(2.0));
            sums
        }),
        "projectile_count +2"
    );
    assert_eq!(records(&world), [applied("threefold")]);
    let record = world.resource::<KitExplain>().last_sheet().unwrap();
    let cost = record
        .stats
        .iter()
        .find(|stat| stat.stat == "cost")
        .unwrap();
    assert_eq!(
        cost.lines
            .iter()
            .map(|line| (line.source.as_str(), &line.outcome))
            .collect::<Vec<_>>(),
        [("support:threefold", &LineOutcome::Applied)]
    );
    assert!(record.to_string().contains("support threefold applied"));
    // Unlinked, the sheet reads as before; a reload of the kind shows at
    // the next use.
    world
        .get_mut::<Abilities>(holder)
        .unwrap()
        .unlink("cinder", "threefold");
    assert!(close(
        f64::from(sheet_of(&world, holder).cost.unwrap()),
        12.0
    ));
    assert!(records(&world).is_empty());
    link(&mut world, holder, &["threefold"]);
    world
        .resource_mut::<DataRegistry>()
        .insert("threefold", costing(None, None, 2.0));
    assert!(close(
        f64::from(sheet_of(&world, holder).cost.unwrap()),
        24.0
    ));
}

#[test]
fn a_support_whose_filter_misses_the_skills_own_tags_is_inert_with_its_reason() {
    let mut world = supported(vec![(
        "threefold",
        costing(Some("skill.projectile"), Some("volley"), 1.3),
    )]);
    let holder = caster(&mut world, cinder(), Stats::new());
    link(&mut world, holder, &["threefold", "nope"]);
    assert!(close(
        f64::from(sheet_of(&world, holder).cost.unwrap()),
        12.0
    ));
    assert_eq!(
        records(&world),
        [
            inert(
                "threefold",
                InertReason::Filter(vec!["skill.projectile".to_owned()])
            ),
            inert("nope", InertReason::Unknown),
        ]
    );
    let shown = world
        .resource::<KitExplain>()
        .last_sheet()
        .unwrap()
        .to_string();
    assert!(
        shown.contains("support threefold inert: filter, skill.projectile")
            && shown.contains("support nope inert: unknown"),
        "{shown}"
    );
    // A projectile spell passes it.
    let volley = cinder().with_tags(["skill.spell", "skill.projectile"]);
    world
        .resource_mut::<DataRegistry>()
        .insert("cinder", volley);
    assert!(close(
        f64::from(sheet_of(&world, holder).cost.unwrap()),
        12.0 * 1.3
    ));
}

#[test]
fn a_second_support_of_a_group_is_inert() {
    let mut world = supported(vec![
        ("threefold", costing(None, Some("volley"), 1.3)),
        ("twin", costing(None, Some("volley"), 2.0)),
        ("lens", costing(None, Some("focus"), 1.5)),
        ("blocked", costing(Some("skill.melee"), Some("focus"), 3.0)),
    ]);
    let holder = caster(&mut world, cinder(), Stats::new());
    // `blocked` is inert by its filter, so it holds no group: `lens` of
    // the same group applies after it.
    link(
        &mut world,
        holder,
        &["threefold", "twin", "blocked", "lens"],
    );
    assert!(close(
        f64::from(sheet_of(&world, holder).cost.unwrap()),
        12.0 * 1.3 * 1.5
    ));
    assert_eq!(
        records(&world),
        [
            applied("threefold"),
            inert("twin", InertReason::Group("threefold".to_owned())),
            inert(
                "blocked",
                InertReason::Filter(vec!["skill.melee".to_owned()])
            ),
            applied("lens"),
        ]
    );
    world
        .get_mut::<Abilities>(holder)
        .unwrap()
        .unlink("cinder", "threefold");
    assert!(close(
        f64::from(sheet_of(&world, holder).cost.unwrap()),
        12.0 * 2.0 * 1.5
    ));
    assert_eq!(records(&world)[0], applied("twin"));
}

#[test]
fn adds_tags_reach_line_scopes_and_no_supports_filter() {
    let melee = || TagFilter::new().all(["skill.melee"]);
    let mut world = supported(vec![
        (
            "honed",
            crate::build::Support::new().adding_tags(["skill.melee"]),
        ),
        ("brutal", costing(Some("skill.melee"), None, 2.0)),
        (
            "keen",
            crate::build::Support::new().with_line(SkillLine::stat(
                "damage",
                Line::new(Modifier::Pct(0.5)).with(melee()),
            )),
        ),
    ]);
    let holder = caster(&mut world, cinder(), Stats::new());
    world.get_mut::<Abilities>(holder).unwrap().add_skill_lines(
        "cinder",
        "item:9",
        [SkillLine::stat(
            "cost",
            Line::new(Modifier::Mul(3.0)).with(melee()),
        )],
    );
    assert!(close(
        f64::from(sheet_of(&world, holder).cost.unwrap()),
        12.0
    ));
    link(&mut world, holder, &["honed", "brutal", "keen"]);
    let sheet = sheet_of(&world, holder);
    // `honed` adds `skill.melee`: the placed line and `keen`'s read it,
    // `brutal`'s filter reads the skill's own tags and misses it.
    assert!(close(f64::from(sheet.cost.unwrap()), 36.0));
    assert_eq!(
        records(&world),
        [
            applied("honed"),
            inert(
                "brutal",
                InertReason::Filter(vec!["skill.melee".to_owned()])
            ),
            applied("keen"),
        ]
    );
    assert!(
        sheet
            .delivery
            .context
            .iter()
            .any(|tag| tag == "skill.melee"),
        "the context rides the delivery to the hit"
    );
    let (pct, _) = sums(&sheet.delivery.parts[0]);
    assert!(
        close(pct, 0.5),
        "keen's damage line in the added context: {pct}"
    );
    // Without `honed`, neither line reaches.
    world
        .get_mut::<Abilities>(holder)
        .unwrap()
        .unlink("cinder", "honed");
    let sheet = sheet_of(&world, holder);
    assert!(close(f64::from(sheet.cost.unwrap()), 12.0));
    assert!(
        !sheet
            .delivery
            .context
            .iter()
            .any(|tag| tag == "skill.melee")
    );
}

#[test]
fn without_the_resource_nothing_is_recorded() {
    let (mut world, _) = rig();
    let holder = caster(&mut world, cinder(), Stats::new());
    let delivery = sheet_of(&world, holder).delivery;
    assert!(delivery.explain.is_none());
    let target = world.spawn_with((Health::new(1000.0),));
    DamageRequest::from_delivery(&world, target, &delivery).apply(&mut world);
    assert!(!world.has_resource::<KitExplain>());
    // A delivery recorded while it was kept hits without it unrecorded.
    world.insert_resource(KitExplain::new());
    let carried = sheet_of(&world, holder).delivery;
    let explain = world.remove_resource::<KitExplain>().unwrap();
    assert_eq!(explain.len(), 1);
    DamageRequest::from_delivery(&world, target, &carried).apply(&mut world);
    assert!(!world.has_resource::<KitExplain>());
    assert_eq!(world.resource::<EventQueue<Damaged>>().iter().count(), 2);
}

// 7.10b: a damage-over-time status's rate from the hit (PA-8).

#[test]
fn a_dot_status_takes_its_rate_from_the_hit() {
    use crate::{
        Conversion, DamagePart, Effect, EffectRequest, Effects, Interaction, Line, Modifier,
        Scaled, TagFilter,
    };
    let (mut world, mut schedule) = rig();
    let data = world.resource_mut::<DataRegistry>();
    data.insert(
        "burning",
        Effect::new()
            .with_duration(10.0)
            .with_period(0.5)
            .with_typed_damage("damage.fire", 1.0),
    );
    data.insert(
        "legacy",
        Effect::new()
            .with_duration(10.0)
            .with_period(0.5)
            .with_typed_damage("damage.fire", 2.0),
    );
    let rule: Interaction = serde_json::from_value(json!({
        "stimulus": "damage.fire", "on": { "all": ["team.enemy"] },
        "outputs": [{ "apply": { "status": "burning", "dot": 0.25 } }]
    }))
    .unwrap();
    data.insert("ignites", rule);
    let mut step = |world: &mut World, count: usize| {
        for _ in 0..count {
            world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
            schedule.run_stage(tungsten_core::Stage::FixedUpdate, world, |_, _| {});
            let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
            world.flush_reusing(&mut commands);
            world.insert_resource(commands);
            world.flush_events();
        }
    };
    // A sheet's fire part drawn at 10, `delivery.dot` +50 %, its status
    // effect 1.2: a base of 18, a rate of 0.25 × 18.
    let mut stats = Stats::new().with(Stats::STATUS_EFFECT, 1.2);
    stats.add_line(
        Stats::DAMAGE,
        "passive:dot",
        Line::new(Modifier::Pct(0.5)).with(TagFilter::new().all(["delivery.dot"])),
    );
    let holder = caster(
        &mut world,
        cinder().with_skill(Skill::new().with_damage("damage.fire", 10.0, 10.0)),
        stats,
    );
    let delivery = sheet_of(&world, holder).delivery;
    assert!((delivery.status_effect() - 1.2).abs() < 1e-6);
    let target = world.spawn_with((Health::new(1000.0), Tags::new(["team.enemy"])));
    world.insert_resource(KitRng::seeded(3));
    DamageRequest::from_delivery(&world, target, &delivery).apply(&mut world);
    let part = world
        .resource::<EventQueue<DamagedPart>>()
        .iter()
        .last()
        .copied()
        .unwrap();
    assert!((part.dot_base - 18.0).abs() < 1e-4, "{}", part.dot_base);
    assert!((part.status_effect - 1.2).abs() < 1e-6);
    step(&mut world, 1);
    let rate = |world: &World, entity: Entity| {
        world
            .get::<Effects>(entity)
            .unwrap()
            .instances()
            .next()
            .unwrap()
            .rate()
    };
    assert!((rate(&world, target).unwrap() - 4.5).abs() < 1e-4);
    // Its user's lines change and its source gains a fire-to-cold
    // conversion: the ticks stay 2.25 of fire every half second.
    world
        .get_mut::<Stats>(holder)
        .unwrap()
        .add_modifier(Stats::DAMAGE, "rage", Modifier::Pct(1.0));
    world.insert(
        holder,
        Conversion::new().with_rule("damage.fire", "damage.cold", 1.0),
    );
    let mut ticks = Vec::new();
    for _ in 0..61 {
        step(&mut world, 1);
        ticks.extend(
            world
                .resource::<EventQueue<DamagedPart>>()
                .iter()
                .filter(|part| part.entity == target && part.periodic)
                .map(|part| (part.amount, part.kinds.names(&world).join(","))),
        );
    }
    assert_eq!(
        ticks,
        [
            (2.25, "damage.fire".to_string()),
            (2.25, "damage.fire".to_string())
        ]
    );
    // A plain part of 8 before the factors: 2 a second.
    let plain_source = world.spawn();
    let resisting = world.spawn_with((
        Health::new(1000.0),
        Tags::new(["team.enemy"]),
        Resist::new().with_factor("damage.fire", 0.5),
    ));
    DamageRequest::from_parts(
        resisting,
        [DamagePart::new(8.0).with_tags(Tags::new(["damage.fire"]))],
    )
    .with_source(plain_source)
    .apply(&mut world);
    step(&mut world, 1);
    assert!((rate(&world, resisting).unwrap() - 2.0).abs() < 1e-4);
    // A legacy effect's payload is converted by its source as before.
    let legacy = world.spawn_with((Health::new(1000.0),));
    EffectRequest::new(legacy, DataRef::by_id("legacy"))
        .with_source(holder)
        .apply(&mut world);
    let mut converted = Vec::new();
    for _ in 0..31 {
        step(&mut world, 1);
        converted.extend(
            world
                .resource::<EventQueue<DamagedPart>>()
                .iter()
                .filter(|part| part.entity == legacy)
                .map(|part| part.kinds.names(&world).join(",")),
        );
    }
    assert_eq!(converted, ["damage.cold"]);
    // The rate is fixed: a curve scaling the periodic payload (`y = 2x` on
    // an intensity decaying from 4) leaves each tick at `rate × period`,
    // as a status without one.
    let data = world.resource_mut::<DataRegistry>();
    data.insert("double", Curve::new([(0.0, 0.0), (4.0, 8.0)]));
    data.insert(
        "flaring",
        Effect::new()
            .with_intensity(4.0, 0.5)
            .with_period(0.5)
            .with_typed_damage("damage.fire", 1.0)
            .with_scale(DataRef::by_id("double"), Scaled::NONE.periodic()),
    );
    let flaring = world.spawn_with((Health::new(1000.0),));
    let steady = world.spawn_with((Health::new(1000.0),));
    EffectRequest::new(flaring, DataRef::by_id("flaring"))
        .with_amount(4.0)
        .with_rate(3.0)
        .apply(&mut world);
    EffectRequest::new(steady, DataRef::by_id("burning"))
        .with_rate(3.0)
        .apply(&mut world);
    let mut ticks = [Vec::new(), Vec::new()];
    for _ in 0..170 {
        step(&mut world, 1);
        for part in world
            .resource::<EventQueue<DamagedPart>>()
            .iter()
            .filter(|part| part.periodic)
        {
            for (i, target) in [flaring, steady].into_iter().enumerate() {
                if part.entity == target {
                    ticks[i].push(part.amount);
                }
            }
        }
    }
    assert_eq!(ticks[0], [1.5; 5], "3 a second, a tick every half second");
    assert_eq!(ticks[0], ticks[1]);
}

/// A stat line on `stat` of `modifier` counted per `might`'s `step`.
fn per_might(stat: &str, modifier: Modifier, step: f32) -> SkillLine {
    SkillLine::stat(stat, Line::new(modifier)).with_per(Per::new("might", step))
}

#[test]
fn a_skill_lines_per_reads_its_holders_primary() {
    let (mut world, _) = rig();
    let ability = cinder().with_skill(
        Skill::new()
            .with_damage("damage.fire", 10.0, 10.0)
            .with_crit_chance(0.05)
            .with_cost(10.0)
            .with_line(per_might(Stats::COST, Modifier::Add(1.0), 5.0))
            .with_line(per_might(Stats::DAMAGE, Modifier::Pct(0.02), 1.0)),
    );
    let holder = caster(&mut world, ability, Stats::new().with("might", 20.0));
    // A holder-wide line counts per the same primary.
    world.get_mut::<Abilities>(holder).unwrap().add_lines(
        "passive:keen",
        [per_might(Stats::CRIT_CHANCE, Modifier::Add(0.01), 4.0)],
    );
    let sheet = sheet_of(&world, holder);
    assert_eq!(sheet.cost, Some(14.0), "10 + 1 × floor(20 / 5)");
    let (pct, _) = sums(&sheet.delivery.parts[0]);
    assert!(close(pct, 0.4), "0.02 × 20: {pct}");
    let crit = sheet.delivery.crit_chance.sums().value(0.0, 1.0);
    assert!((crit - 0.10).abs() < 1e-6, "0.05 + 0.01 × 5: {crit}");
    // Without the primary, each reads 0.
    world
        .get_mut::<Stats>(holder)
        .unwrap()
        .set_base("might", 0.0);
    let sheet = sheet_of(&world, holder);
    assert_eq!(sheet.cost, Some(10.0));
    assert!(close(sums(&sheet.delivery.parts[0]).0, 0.0));
}

#[test]
fn a_deferred_per_line_freezes_its_coefficient_at_use() {
    let (mut world, _) = rig();
    let chilled = TagFilter::new().all(["status.chilled"]);
    let ability = cinder().with_skill(
        Skill::new()
            .with_damage("damage.fire", 10.0, 10.0)
            .with_line(
                SkillLine::stat(
                    Stats::DAMAGE,
                    Line::new(Modifier::Pct(0.1)).against(chilled.clone()),
                )
                .with_per(Per::new("might", 1.0)),
            ),
    );
    let mut stats = Stats::new().with("might", 20.0);
    stats.add_line_per(
        Stats::DAMAGE,
        "passive:cold_snap",
        Line::new(Modifier::Pct(0.05)).against(chilled),
        Per::new("might", 10.0),
    );
    let holder = caster(&mut world, ability, stats);
    let sheet = sheet_of(&world, holder);
    let deferred: Vec<(&str, Modifier)> = sheet
        .delivery
        .deferred
        .iter()
        .map(|(source, line)| (source.as_str(), line.as_stat().unwrap().1))
        .collect();
    assert_eq!(
        deferred,
        [
            ("passive:cold_snap", Modifier::Pct(0.1)),
            ("skill:cinder", Modifier::Pct(2.0)),
        ],
        "each count frozen at 20 might"
    );
    assert!(
        sheet
            .delivery
            .deferred
            .iter()
            .all(|(_, line)| line.per().is_none()),
        "no `per` left"
    );
    // The hit reads the copy, never its user.
    world
        .get_mut::<Stats>(holder)
        .unwrap()
        .set_base("might", 0.0);
    let saved = serde_json::to_value(&sheet.delivery).unwrap();
    assert!(saved["deferred"][1][1].get("per").is_none(), "{saved}");
    let chilled_brute = Tags::new(["status.chilled"]);
    let mut out = Vec::new();
    sheet
        .delivery
        .amounts(Some(&chilled_brute), 0.5, 1.0, &mut out, None);
    assert!(
        close(out[0].0, 10.0 * 3.1),
        "10 × (1 + 0.1 + 2.0): {}",
        out[0].0
    );
}

// Redo 8.7's first plan, Step 2: area and projectile speed on the sheet.

/// Cinder firing a volley of bolts at 600 px/s.
fn cinder_volley() -> Ability {
    cinder().with_payload(crate::Payload::Volley(Box::new(
        crate::Volley::new("bolt").with_speed(600.0),
    )))
}

#[test]
fn projectile_speed_scales_each_payloads_own_speed() {
    let (mut world, _) = rig();
    let plain = caster(&mut world, cinder_volley(), Stats::new());
    let sheet = sheet_of(&world, plain);
    assert_eq!(sheet.speed(600.0), 600.0, "no line: the payload's own");
    let mut stats = Stats::new();
    stats.add_line(
        Stats::PROJECTILE_SPEED,
        "passive:fletcher",
        Line::new(Modifier::Pct(0.15)),
    );
    let fletched = caster(&mut world, cinder_volley(), stats);
    world.insert_resource(KitExplain::new());
    let sheet = sheet_of(&world, fletched);
    // §9.1's 690 is 600 × 1.15; each payload starts from its own speed.
    assert!((sheet.speed(600.0) - 690.0).abs() < 1e-3);
    assert!((sheet.speed(400.0) - 460.0).abs() < 1e-3);
    let record = world.resource::<KitExplain>().last_sheet().unwrap();
    let speed = record
        .stats
        .iter()
        .find(|stat| stat.stat == Stats::PROJECTILE_SPEED)
        .unwrap();
    assert_eq!(speed.base, 600.0, "the first speed payload's");
    assert!((speed.value - 690.0).abs() < 1e-3);
    assert_eq!(speed.lines.len(), 1);
    assert_eq!(speed.lines[0].source, "passive:fletcher");
    // A slowing line stops at 0.
    let mut stats = Stats::new();
    stats.add_line(
        Stats::PROJECTILE_SPEED,
        "curse:x",
        Line::new(Modifier::Add(-1000.0)),
    );
    let cursed = caster(&mut world, cinder_volley(), stats);
    assert_eq!(sheet_of(&world, cursed).speed(600.0), 0.0);
}

#[test]
fn area_reads_from_one_within_its_bounds() {
    let (mut world, _) = rig();
    let area_of = |world: &mut World, modifier: Option<Modifier>| {
        let mut stats = Stats::new();
        if let Some(modifier) = modifier {
            stats.add_line(Stats::AREA, "passive:x", Line::new(modifier));
        }
        let holder = caster(world, cinder(), stats);
        let sheet = sheet_of(world, holder);
        (sheet.area, sheet.reach_scale())
    };
    assert_eq!(
        area_of(&mut world, None),
        (1.0, 1.0),
        "1 with no line, its root exactly 1"
    );
    let (area, root) = area_of(&mut world, Some(Modifier::Pct(0.44)));
    assert!((area - 1.44).abs() < 1e-6 && (root - 1.2).abs() < 1e-6);
    assert_eq!(area_of(&mut world, Some(Modifier::Mul(0.05))).0, 0.1);
    assert_eq!(area_of(&mut world, Some(Modifier::Add(19.0))).0, 10.0);
    // The record carries it.
    world.insert_resource(KitExplain::new());
    area_of(&mut world, Some(Modifier::Pct(0.44)));
    let record = world.resource::<KitExplain>().last_sheet().unwrap();
    let area = record
        .stats
        .iter()
        .find(|stat| stat.stat == Stats::AREA)
        .unwrap();
    assert_eq!((area.base, area.clamp), (1.0, [0.1, 10.0]));
    assert!((area.value - 1.44).abs() < 1e-6);
    assert!(
        record
            .stats
            .iter()
            .all(|stat| stat.stat != Stats::PROJECTILE_SPEED),
        "no speed payload, no speed record"
    );
}

// Redo 8.7's first plan, Step 3: use time.

/// Cinder with §4.2's `use_time` 0.8 and `windup` 0.5.
fn timed_cinder() -> Ability {
    let skill = cinder().skill().unwrap().clone().with_use_time(0.8, 0.5);
    cinder().with_skill(skill)
}

#[test]
fn use_speed_reads_from_one_within_its_bounds() {
    let (mut world, _) = rig();
    world.insert_resource(KitExplain::new());
    let timing_of = |world: &mut World, modifier: Option<Modifier>| {
        let mut stats = Stats::new();
        if let Some(modifier) = modifier {
            stats.add_line("use_speed", "item:quickened", Line::new(modifier));
        }
        let holder = caster(world, timed_cinder(), stats);
        let (windup, recovery) = sheet_of(world, holder).timing().unwrap();
        let record = world.resource::<KitExplain>().last_sheet().unwrap();
        let speed = record
            .stats
            .iter()
            .find(|stat| stat.stat == "use_speed")
            .map(|stat| (stat.base, stat.clamp, stat.value))
            .unwrap();
        assert_eq!((speed.0, speed.1), (1.0, [0.1, 10.0]));
        (windup, recovery, speed.2)
    };
    let near = |(windup, recovery, speed): (f32, f32, f32), want: (f32, f32, f32)| {
        (windup - want.0).abs() < 1e-5
            && (recovery - want.1).abs() < 1e-5
            && (speed - want.2).abs() < 1e-6
    };
    // From 1: half of 0.8 each side.
    let read = timing_of(&mut world, None);
    assert!(near(read, (0.4, 0.4, 1.0)), "{read:?}");
    // The wand's 11 %: 0.8 / 1.11, 0.360 each side.
    let read = timing_of(&mut world, Some(Modifier::Pct(0.11)));
    assert!(near(read, (0.36036, 0.36036, 1.11)), "{read:?}");
    // Held to 0.1–10, whatever a game declares.
    let read = timing_of(&mut world, Some(Modifier::Mul(0.01)));
    assert!(near(read, (4.0, 4.0, 0.1)), "{read:?}");
    let read = timing_of(&mut world, Some(Modifier::Add(99.0)));
    assert!(near(read, (0.04, 0.04, 10.0)), "{read:?}");
    // Untimed: no lengths and no record.
    let holder = caster(&mut world, cinder(), Stats::new());
    assert_eq!(sheet_of(&world, holder).timing(), None);
    let record = world.resource::<KitExplain>().last_sheet().unwrap();
    assert!(record.stats.iter().all(|stat| stat.stat != "use_speed"));
}

#[test]
fn nine_one_reads_690_px_s_and_a_0_721_s_use_time() {
    let (mut world, _) = rig();
    let holder = nine_one(&mut world, false);
    // §4.2's bases on its inline skill, the wand's `quickened` and
    // fletcher's line on its stats.
    let volley = world
        .resource::<DataRegistry>()
        .get::<Ability>("cinder")
        .unwrap()
        .clone();
    let skill = volley.skill().unwrap().clone().with_use_time(0.8, 0.5);
    world
        .resource_mut::<DataRegistry>()
        .insert("cinder", volley.with_skill(skill));
    let stats = world.get_mut::<Stats>(holder).unwrap();
    stats.add_line(
        "use_speed",
        "item:9137 quickened",
        Line::new(Modifier::Pct(0.11)).with(TagFilter::new().all(["skill.spell"])),
    );
    stats.add_line(
        Stats::PROJECTILE_SPEED,
        "passive:fletcher",
        Line::new(Modifier::Pct(0.15)),
    );
    let sheet = sheet_of(&world, holder);
    assert!((sheet.speed(600.0) - 690.0).abs() < 1e-3);
    let (windup, recovery) = sheet.timing().unwrap();
    assert!(
        (windup - 0.360).abs() < 5e-4 && (recovery - 0.360).abs() < 5e-4,
        "{windup}, {recovery}"
    );
    assert!(((windup + recovery) - 0.721).abs() < 5e-4);
}

// Redo 8.7's second plan, Step 7: the main-hand attack.

/// Inserts the wand: a `main_hand` base tagged `item.wand`, its block fire
/// 3 to 7 in 0.8 s at a 0.07 crit chance, and a local line adding cold 1
/// to 1 to the block.
fn wand(world: &mut World) {
    let wand: crate::ItemBase = serde_json::from_value(json!({
        "name": "Wand",
        "icon": "wand",
        "tags": ["item.wand"],
        "slot": "main_hand",
        "implicit": [{ "added": { "damage.cold": [1, 1] }, "local": true }],
        "weapon": { "damage": { "damage.fire": [3, 7] }, "use_time": 0.8, "crit_chance": 0.07 }
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("wand", wand);
}

/// Lash: fire 1 to 2, its own use time of 1 s and crit chance of 0.05, a
/// cost of 12, and a share of 1.2 of the block worn in `main_hand`.
fn lash() -> Skill {
    Skill::new()
        .with_damage("damage.fire", 1.0, 2.0)
        .with_crit_chance(0.05)
        .with_cost(12.0)
        .with_use_time(1.0, 0.0)
        .with_weapon_share(1.2, "main_hand")
}

/// An attack of `skill`, as `cinder`.
fn attack(skill: Skill) -> Ability {
    Ability::new()
        .with_cost("mana", 5.0)
        .with_tags(["skill.attack", "skill.melee"])
        .with_payload(crate::Payload::Hitbox(0.1))
        .with_skill(skill)
}

/// A caster of `ability` with the wand in its bag and slots `slots`, each
/// a `main_hand` kind; the wand worn in `wear` when given.
fn wielder(
    world: &mut World,
    ability: Ability,
    stats: Stats,
    slots: &[&str],
    wear: Option<&str>,
) -> Entity {
    let holder = caster(world, ability, stats);
    let mut bag = crate::Inventory::new(2).with_item(crate::Item::new("wand"));
    for slot in slots {
        bag = bag.with_slot(slot, "main_hand");
    }
    world.insert(holder, bag);
    if let Some(slot) = wear {
        crate::move_item(
            world,
            holder,
            crate::ItemPlace::Cell(0),
            crate::ItemPlace::worn(slot),
        )
        .unwrap();
    }
    holder
}

/// The parts' types and ranges.
fn parts_of(sheet: &Sheet) -> Vec<(String, [f32; 2])> {
    sheet
        .delivery
        .parts
        .iter()
        .map(|part| (part.kind.clone(), part.range))
        .collect()
}

/// Whether the parts are `expected`'s, each bound within 10⁻⁴.
fn parts_near(sheet: &Sheet, expected: &[(&str, [f32; 2])]) -> bool {
    let parts = parts_of(sheet);
    parts.len() == expected.len()
        && parts
            .iter()
            .zip(expected)
            .all(|((kind, range), (want, at))| {
                kind == want && (range[0] - at[0]).abs() < 1e-4 && (range[1] - at[1]).abs() < 1e-4
            })
}

fn crit_of(sheet: &Sheet) -> f32 {
    sheet.delivery.crit_chance.sums().value(0.0, 1.0)
}

/// The uid of the item `holder` wears in `slot`.
fn worn_uid(world: &World, holder: Entity, slot: &str) -> u32 {
    world
        .get::<crate::Inventory>(holder)
        .unwrap()
        .worn(slot)
        .unwrap()
        .uid()
}

#[test]
fn an_attack_takes_its_worn_blocks_parts_times_its_share() {
    let (mut world, _) = rig();
    wand(&mut world);
    world.insert_resource(KitExplain::new());
    let holder = wielder(
        &mut world,
        attack(lash()),
        Stats::new(),
        &["main_hand"],
        Some("main_hand"),
    );
    let sheet = sheet_of(&world, holder);
    // The block's fire 3–7 and its local cold 1–1, each × 1.2; the fire
    // merged with lash's own 1–2.
    assert!(
        parts_near(
            &sheet,
            &[("damage.fire", [4.6, 10.4]), ("damage.cold", [1.2, 1.2])]
        ),
        "{:?}",
        parts_of(&sheet)
    );
    let source = format!("item:{}", worn_uid(&world, holder, "main_hand"));
    let record = world.resource::<KitExplain>().last_sheet().unwrap();
    let origins: Vec<(String, Option<String>)> = record
        .parts
        .iter()
        .flat_map(|part| {
            part.origins
                .iter()
                .map(|origin| (origin.kind.clone(), origin.added.clone()))
        })
        .collect();
    assert_eq!(
        origins,
        [
            ("damage.fire".to_owned(), None),
            ("damage.fire".to_owned(), Some(source.clone())),
            ("damage.cold".to_owned(), Some(source)),
        ],
        "the weapon's parts show the item's source"
    );
    // The damage curve scales lash's own range alone: its 1.5 midpoint to
    // the curve's 20 at level 1, the block's parts as they were.
    world.resource_mut::<DataRegistry>().insert(
        "cinder",
        attack(lash().with_level_curve("damage", DataRef::by_id("double_by_level"))),
    );
    let sheet = sheet_of(&world, holder);
    let own = [1.0 * 20.0 / 1.5, 2.0 * 20.0 / 1.5];
    assert!(
        parts_near(
            &sheet,
            &[
                ("damage.fire", [own[0] + 3.6, own[1] + 8.4]),
                ("damage.cold", [1.2, 1.2])
            ]
        ),
        "{:?}",
        parts_of(&sheet)
    );
}

#[test]
fn a_worn_block_replaces_the_use_time_and_crit() {
    let (mut world, _) = rig();
    wand(&mut world);
    world
        .resource_mut::<DataRegistry>()
        .insert("half", Curve::new([(1.0, 0.5), (40.0, 0.5)]));
    let skill = lash().with_level_curve("crit_chance", DataRef::by_id("half"));
    let mut stats = Stats::new();
    stats.add_line("use_speed", "passive:quick", Line::new(Modifier::Pct(0.25)));
    let holder = wielder(
        &mut world,
        attack(skill),
        stats,
        &["main_hand"],
        Some("main_hand"),
    );
    let sheet = sheet_of(&world, holder);
    let (windup, recovery) = sheet.timing().unwrap();
    assert!(
        windup == 0.0 && (recovery - 0.8 / 1.25).abs() < 1e-6,
        "the block's 0.8 s over the use speed: {windup}, {recovery}"
    );
    assert!(
        (crit_of(&sheet) - 0.07).abs() < 1e-6,
        "the block's crit chance, not the skill's or its curve's: {}",
        crit_of(&sheet)
    );
    // Taken off, the skill's own time and its curve's crit chance.
    crate::move_item(
        &mut world,
        holder,
        crate::ItemPlace::worn("main_hand"),
        crate::ItemPlace::Cell(0),
    )
    .unwrap();
    let sheet = sheet_of(&world, holder);
    let (_, recovery) = sheet.timing().unwrap();
    assert!((recovery - 1.0 / 1.25).abs() < 1e-6, "{recovery}");
    assert!((crit_of(&sheet) - 0.5).abs() < 1e-6, "{}", crit_of(&sheet));
}

#[test]
fn a_worn_bases_tags_reach_line_scopes_not_supports() {
    let wands = || TagFilter::new().all(["item.wand"]);
    let mut world = supported(vec![("wanded", costing(Some("item.wand"), None, 2.0))]);
    wand(&mut world);
    let mut stats = Stats::new();
    stats.add_line(
        Stats::DAMAGE,
        "passive:wandcraft",
        Line::new(Modifier::Pct(0.1)).with(wands()),
    );
    let holder = wielder(
        &mut world,
        attack(lash()),
        stats,
        &["main_hand"],
        Some("main_hand"),
    );
    world.get_mut::<Abilities>(holder).unwrap().add_skill_lines(
        "cinder",
        "passive:wandcost",
        [SkillLine::stat(
            "cost",
            Line::new(Modifier::Mul(3.0)).with(wands()),
        )],
    );
    link(&mut world, holder, &["wanded"]);
    let sheet = sheet_of(&world, holder);
    // The wand's tag reaches the placed cost line and the damage line;
    // `wanded`'s filter reads the skill's own tags and misses it.
    assert!(close(f64::from(sheet.cost.unwrap()), 36.0));
    assert_eq!(
        records(&world),
        [inert(
            "wanded",
            InertReason::Filter(vec!["item.wand".to_owned()])
        )]
    );
    assert!(
        sheet.delivery.context.iter().any(|tag| tag == "item.wand"),
        "the context rides the delivery to the hit"
    );
    let (pct, _) = sums(&sheet.delivery.parts[0]);
    assert!(close(pct, 0.1), "the wand line: {pct}");
    // Taken off, neither line reaches.
    crate::move_item(
        &mut world,
        holder,
        crate::ItemPlace::worn("main_hand"),
        crate::ItemPlace::Cell(0),
    )
    .unwrap();
    let sheet = sheet_of(&world, holder);
    assert!(close(f64::from(sheet.cost.unwrap()), 12.0));
    assert!(!sheet.delivery.context.iter().any(|tag| tag == "item.wand"));
    let (pct, _) = sums(&sheet.delivery.parts[0]);
    assert!(close(pct, 0.0), "{pct}");
}

#[test]
fn an_attack_without_a_worn_block_reads_its_own_bases() {
    let (mut world, _) = rig();
    wand(&mut world);
    let charm: crate::ItemBase = serde_json::from_value(json!({
        "name": "Charm", "icon": "charm", "tags": ["item.wand"], "slot": "main_hand"
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("charm", charm);
    let own = |world: &World, holder: Entity| {
        let sheet = sheet_of(world, holder);
        parts_near(&sheet, &[("damage.fire", [1.0, 2.0])])
            && sheet.timing() == Some((0.0, 1.0))
            && (crit_of(&sheet) - 0.05).abs() < 1e-6
            && !sheet.delivery.context.iter().any(|tag| tag == "item.wand")
    };
    // In the bag, not worn.
    let bagged = wielder(
        &mut world,
        attack(lash()),
        Stats::new(),
        &["main_hand"],
        None,
    );
    assert!(own(&world, bagged), "in the bag");
    // No inventory at all.
    let bare = caster(&mut world, attack(lash()), Stats::new());
    assert!(own(&world, bare), "no inventory");
    // Worn in a slot the share does not read; read when it names it.
    let off = wielder(
        &mut world,
        attack(lash()),
        Stats::new(),
        &["off_hand"],
        Some("off_hand"),
    );
    assert!(own(&world, off), "another slot");
    world
        .resource_mut::<DataRegistry>()
        .insert("cinder", attack(lash().with_weapon_share(1.2, "off_hand")));
    assert!(!own(&world, off), "the share's own slot");
    assert!(own(&world, bagged), "still in the bag");
    // A worn base with no block.
    world
        .resource_mut::<DataRegistry>()
        .insert("cinder", attack(lash()));
    let charmed = caster(&mut world, attack(lash()), Stats::new());
    world.insert(
        charmed,
        crate::Inventory::new(1)
            .with_slot("main_hand", "main_hand")
            .with_item(crate::Item::new("charm")),
    );
    crate::move_item(
        &mut world,
        charmed,
        crate::ItemPlace::Cell(0),
        crate::ItemPlace::worn("main_hand"),
    )
    .unwrap();
    assert!(own(&world, charmed), "a base with no block");
}

#[test]
fn a_skill_without_a_share_reads_no_weapon() {
    let (mut world, _) = rig();
    wand(&mut world);
    let holder = wielder(
        &mut world,
        cinder(),
        Stats::new(),
        &["main_hand"],
        Some("main_hand"),
    );
    let sheet = sheet_of(&world, holder);
    assert!(
        parts_near(
            &sheet,
            &[("damage.cold", [4.0, 8.0]), ("damage.fire", [16.0, 24.0])]
        ),
        "{:?}",
        parts_of(&sheet)
    );
    assert_eq!(sheet.timing(), None, "untimed, the wand worn");
    assert!((crit_of(&sheet) - 0.25).abs() < 1e-6);
    assert!(!sheet.delivery.context.iter().any(|tag| tag == "item.wand"));
    assert_eq!(
        (
            cinder().skill().unwrap().weapon_share(),
            cinder().skill().unwrap().weapon_slot()
        ),
        (None, None)
    );
}

#[test]
fn a_weapon_share_reads_main_hand_unless_named_and_round_trips() {
    let skill: Skill = serde_json::from_value(json!({ "bases": { "weapon_share": 1.2 } })).unwrap();
    assert_eq!(
        (skill.weapon_share(), skill.weapon_slot()),
        (Some(1.2), Some("main_hand"))
    );
    let saved = serde_json::to_value(&skill).unwrap();
    assert!(
        saved["bases"].get("weapon_slot").is_none()
            && saved["bases"]["weapon_share"]
                .as_f64()
                .is_some_and(|share| (share - 1.2).abs() < 1e-6),
        "`main_hand` is the slot the form leaves out: {saved}"
    );
    assert_eq!(serde_json::from_value::<Skill>(saved).unwrap(), skill);
    let named: Skill = serde_json::from_value(
        json!({ "bases": { "weapon_share": 0.5, "weapon_slot": "off_hand" } }),
    )
    .unwrap();
    assert_eq!(named, Skill::new().with_weapon_share(0.5, "off_hand"));
    assert_eq!(
        serde_json::from_value::<Skill>(serde_json::to_value(&named).unwrap()).unwrap(),
        named
    );
    for (bases, why) in [
        (
            json!({ "weapon_slot": "off_hand" }),
            "needs a `weapon_share`",
        ),
        (json!({ "weapon_share": 0 }), "> 0"),
        (
            json!({ "weapon_share": 1, "weapon_slot": "Off" }),
            "slot name",
        ),
    ] {
        let error = serde_json::from_value::<Skill>(json!({ "bases": bases }))
            .unwrap_err()
            .to_string();
        assert!(error.contains(why), "{error}");
    }
}
