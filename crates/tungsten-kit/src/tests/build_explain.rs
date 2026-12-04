use serde_json::json;
use tungsten_core::{CommandBuffer, DataRef, DataRegistry, Schedule, Time};

use super::*;
use crate::build::{BuildPlugins, Passives, Support};
use crate::damage::kinds::DamageTypes;
use crate::foundation::lines::{Line, Per};
use crate::foundation::stats::Modifier;
use crate::foundation::tags::{TagFilter, TagsPlugin};
use crate::intent::ability::{Ability, Used, use_ability};
use crate::intent::sheet::{Skill, SkillLine, resolve};
use crate::{DamageRequest, Health, KitPlugins, KitRng, Resist};

/// The tags the tests name.
const TAGS: [&str; 10] = [
    "damage.fire",
    "damage.cold",
    "skill.spell",
    "skill.projectile",
    "skill.fire",
    "skill.melee",
    "skill.area",
    "status.chilled",
    "status.focused",
    "team.player",
];

/// A World with the kit's and the build's sets, the tags declared and the
/// damage types `damage.fire` and `damage.cold`.
fn rig() -> World {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags(TAGS))
        .build(&mut schedule, &mut world);
    BuildPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: DamageTypes =
        serde_json::from_value(json!({ "damage.fire": {}, "damage.cold": {} })).unwrap();
    world.resource_mut::<DataRegistry>().insert("types", types);
    world
}

fn insert<T: 'static>(world: &mut World, id: &str, value: T) {
    world.resource_mut::<DataRegistry>().insert(id, value);
}

fn all(tag: &str) -> TagFilter {
    TagFilter::new().all([tag])
}

/// Each line's source and outcome, in order.
fn outcomes(why: &StatExplain) -> Vec<(&str, LineOutcome)> {
    why.stat
        .lines
        .iter()
        .map(|line| (line.source.as_str(), line.outcome.clone()))
        .collect()
}

#[test]
fn explain_stat_lists_each_line_its_source_and_why() {
    let mut world = rig();
    let mut stats = Stats::new().with("damage", 10.0);
    stats.add_modifier("damage", "item:ring", Modifier::Add(2.0));
    stats.add_line(
        "damage",
        "passive:spellcraft",
        Line::new(Modifier::Pct(0.4)).with(all("skill.spell")),
    );
    stats.add_line(
        "damage",
        "status#3",
        Line::new(Modifier::Pct(0.5)).while_holder(all("status.focused")),
    );
    stats.add_line(
        "damage",
        "passive:cold_snap",
        Line::new(Modifier::Pct(0.2)).against(all("status.chilled")),
    );
    let mage = world.spawn_with((stats, Tags::new(["status.focused"])));
    let why = explain_stat(&world, mage, "damage", None, None).unwrap();
    assert_eq!(
        outcomes(&why),
        [
            ("item:ring", LineOutcome::Applied),
            (
                "passive:spellcraft",
                LineOutcome::Skipped("skill.spell not in context".to_owned())
            ),
            ("status#3", LineOutcome::Applied),
            (
                "passive:cold_snap",
                LineOutcome::Skipped("against reads only at a hit".to_owned())
            ),
        ]
    );
    // (10 + 2) × 1.5.
    assert_eq!((why.stat.base, why.stat.value), (10.0, 18.0));
    assert!(why.context.is_empty() && why.skill.is_none());
    let listing = why.to_string();
    for line in [
        "  damage 18.00 in [0, inf]: 12.00 × 1.50 × 1.00",
        "    pct   0.40 passive:spellcraft   with skill.spell              skipped: skill.spell not in context",
        "    pct  +0.50 status#3             while status.focused          use",
    ] {
        assert!(listing.lines().any(|got| got == line), "{line}\n{listing}");
    }
    let statless = world.spawn_with((Tags::new(["team.player"]),));
    assert!(
        explain_stat(&world, statless, "damage", None, None).is_none(),
        "no stats, no read"
    );
}

/// A bolt: spell and projectile, fire 10 to 10, cooldown 2 less 0.1 per
/// 5 might, linked to `wide`, which adds `skill.area`, and to `brutal`,
/// melee only.
fn bolter(world: &mut World) -> Entity {
    insert(
        world,
        "bolt",
        Ability::new()
            .with_tags(["skill.spell", "skill.projectile"])
            .with_payload(crate::Payload::Hitbox(0.1))
            .with_skill(
                Skill::new()
                    .with_damage("damage.fire", 10.0, 10.0)
                    .with_cooldown(2.0)
                    .with_line(
                        SkillLine::stat("cooldown", Line::new(Modifier::Add(-0.1)))
                            .with_per(Per::new("might", 5.0)),
                    ),
            ),
    );
    insert(
        world,
        "wide",
        Support::new()
            .adding_tags(["skill.area"])
            .with_line(SkillLine::stat(
                "damage",
                Line::new(Modifier::Mul(0.9)).with(all("skill.area")),
            )),
    );
    insert(
        world,
        "brutal",
        Support::new()
            .supporting(all("skill.melee"))
            .with_line(SkillLine::stat("damage", Line::new(Modifier::Mul(2.0)))),
    );
    let mut stats = Stats::new().with("might", 20.0).with("mana", 50.0);
    stats.add_line(
        "damage",
        "passive:spellcraft",
        Line::new(Modifier::Pct(0.4)).with(all("skill.spell")),
    );
    let mut abilities = Abilities::new().with(DataRef::by_id("bolt"));
    abilities.link("bolt", "wide");
    abilities.link("bolt", "brutal");
    world.spawn_with((stats, Tags::new(["team.player"]), abilities))
}

#[test]
fn explain_stat_with_a_skill_reads_its_sheets_context_and_supports() {
    let mut world = rig();
    let mage = bolter(&mut world);
    let why = explain_stat(&world, mage, "damage", Some("bolt"), None).unwrap();
    assert_eq!(
        why.context,
        ["skill.projectile", "skill.spell", "skill.area"]
    );
    let supports: Vec<(&str, bool)> = why
        .supports
        .iter()
        .map(|support| (support.id.as_str(), support.applied))
        .collect();
    assert_eq!(supports, [("wide", true), ("brutal", false)]);
    assert_eq!(
        outcomes(&why),
        [
            ("passive:spellcraft", LineOutcome::Applied),
            ("support:wide", LineOutcome::Applied),
        ],
        "spellcraft in the skill's context, wide's line by its own tag"
    );
    assert!((why.stat.sums.pct() - 0.4).abs() < 1e-6 && (why.stat.sums.mul() - 0.9).abs() < 1e-6);
    // A sheet stat: the cooldown, its skill line counted 4 times by 20
    // might, at the value a use takes.
    let why = explain_stat(&world, mage, "cooldown", Some("bolt"), None).unwrap();
    assert!((why.stat.value - 1.6).abs() < 1e-6, "{}", why.stat.value);
    assert_eq!(why.stat.lines[0].source, "skill:bolt");
    assert_eq!(
        why.per,
        [Some(PerRecord {
            stat: "might".to_owned(),
            step: 5.0,
            coefficient: 4.0
        })]
    );
    let listing = why.to_string();
    assert!(listing.starts_with(&format!(
        "explain cooldown of {mage} with bolt in skill.projectile, skill.spell, skill.area\n"
    )));
    assert!(
        listing.contains("  support brutal inert: filter, skill.melee\n"),
        "{listing}"
    );
    assert!(
        listing.contains("      per might every 5: ×4\n"),
        "{listing}"
    );
    assert!(explain_stat(&world, mage, "cooldown", Some("nothing"), None).is_none());
    // A stat the sheet reads on a base its record lacks.
    let effect = explain_stat(&world, mage, "status_effect", Some("bolt"), None).unwrap();
    assert_eq!((effect.stat.base, effect.stat.value), (1.0, 1.0));
}

#[test]
fn explain_stat_against_an_entity_reads_its_tags() {
    let mut world = rig();
    let mage = bolter(&mut world);
    world.get_mut::<Stats>(mage).unwrap().add_line(
        "damage",
        "passive:cold_snap",
        Line::new(Modifier::Pct(0.2)).against(all("status.chilled")),
    );
    world.get_mut::<Stats>(mage).unwrap().add_line(
        "crit_chance",
        "passive:executioner",
        Line::new(Modifier::Add(0.1)).against(all("status.chilled")),
    );
    // Read on the hit track, as a hit reads it.
    world.get_mut::<Stats>(mage).unwrap().add_line(
        "crit_chance",
        "passive:opener",
        Line::new(Modifier::Add(0.05))
            .with(all(crate::foundation::tags::TRACK_HIT))
            .against(all("status.chilled")),
    );
    // A status effect line the use reads alone (the stats spent at a use
    // refuse an `against` line).
    world.get_mut::<Stats>(mage).unwrap().add_line(
        "status_effect",
        "passive:thrift",
        Line::new(Modifier::Pct(-0.5)).against(all("status.chilled")),
    );
    let chilled = world.spawn_with((Tags::new(["status.chilled"]),));
    let warm = world.spawn_with((Tags::new(["team.player"]),));
    let line = |why: &StatExplain, source: &str| {
        let line = why
            .stat
            .lines
            .iter()
            .find(|line| line.source == source)
            .unwrap();
        (line.read, line.outcome.clone())
    };
    // By the entity: applied on the chilled, named on the warm.
    let on = explain_stat(&world, mage, "damage", None, Some(chilled)).unwrap();
    assert_eq!(
        line(&on, "passive:cold_snap"),
        (ReadAt::Hit, LineOutcome::Applied)
    );
    let off = explain_stat(&world, mage, "damage", None, Some(warm)).unwrap();
    assert_eq!(
        line(&off, "passive:cold_snap"),
        (
            ReadAt::Hit,
            LineOutcome::Skipped("status.chilled not on the target".to_owned())
        )
    );
    // By the sheet: left for the hit at the use, taken against the
    // chilled.
    let at_use = explain_stat(&world, mage, "crit_chance", Some("bolt"), None).unwrap();
    assert_eq!(
        line(&at_use, "passive:executioner"),
        (ReadAt::Use, LineOutcome::Deferred)
    );
    assert_eq!(at_use.stat.value, 0.0);
    let at_hit = explain_stat(&world, mage, "crit_chance", Some("bolt"), Some(chilled)).unwrap();
    assert_eq!(
        line(&at_hit, "passive:executioner"),
        (ReadAt::Hit, LineOutcome::Applied)
    );
    assert_eq!(
        line(&at_hit, "passive:opener"),
        (ReadAt::Hit, LineOutcome::Applied)
    );
    assert!(
        (at_hit.stat.value - 0.15).abs() < 1e-6,
        "{}",
        at_hit.stat.value
    );
    // Another sheet stat is the use's: its `against` line as the use
    // leaves it.
    let thrift = explain_stat(&world, mage, "status_effect", Some("bolt"), Some(chilled)).unwrap();
    assert_eq!(
        line(&thrift, "passive:thrift"),
        (ReadAt::Use, LineOutcome::Deferred)
    );
    assert_eq!(at_hit.against, Some(chilled));
    assert!(
        at_hit
            .to_string()
            .contains(&format!(" against {chilled}\n"))
    );
}

#[test]
fn explain_stat_spends_nothing_and_leaves_the_ring() {
    let mut world = rig();
    world.insert_resource(KitExplain::new());
    world.insert_resource(KitRng::seeded(7));
    let mage = bolter(&mut world);
    let target = world.spawn_with((Health::new(10.0),));
    DamageRequest::new(target, 1.0).apply(&mut world);
    let before = world.resource::<KitExplain>().records();
    let draw = KitRng::seeded(7).unit();
    for stat in ["damage", "cooldown", "crit_chance", "mana"] {
        explain_stat(&world, mage, stat, Some("bolt"), Some(target)).unwrap();
        explain_stat(&world, mage, stat, None, None).unwrap();
    }
    assert_eq!(world.resource::<KitExplain>().records(), before);
    let abilities = world.get::<Abilities>(mage).unwrap();
    assert!(abilities.ready("bolt") && abilities.cooldown_left("bolt") == Some(0.0));
    assert_eq!(world.get::<Stats>(mage).unwrap().get("mana"), Some(50.0));
    assert_eq!(world.resource_mut::<KitRng>().unit(), draw, "nothing drawn");
}

#[test]
fn explain_hit_returns_the_nth_latest_hit_on_a_target() {
    let mut world = rig();
    let a = world.spawn_with((Health::new(100.0),));
    let b = world.spawn_with((Health::new(100.0),));
    DamageRequest::new(a, 1.0).apply(&mut world);
    assert!(explain_hit(&world, a, 0).is_none(), "no ring, no record");
    world.insert_resource(KitExplain::new());
    for (target, amount) in [(a, 2.0), (b, 3.0), (a, 4.0), (b, 5.0)] {
        DamageRequest::new(target, amount).apply(&mut world);
    }
    let amount = |target, back| explain_hit(&world, target, back).map(|hit| hit.amount);
    assert_eq!(
        [amount(a, 0), amount(a, 1), amount(a, 2)],
        [Some(4.0), Some(2.0), None]
    );
    assert_eq!([amount(b, 0), amount(b, 1)], [Some(5.0), Some(3.0)]);
    assert_eq!(explain_hit(&world, a, 0).unwrap().target, a);
}

/// §9.1's seeds: the first draw within 10⁻⁴ of 0.5, the second missing a
/// 0.09 crit chance.
const PLAIN: u64 = 7228;

#[test]
fn the_cold_parts_listing_matches_nine_ones() {
    let mut world = rig();
    world.insert_resource(KitExplain::new());
    let pct = |pct: f32, scope: serde_json::Value| {
        let mut line = json!({ "stat": "damage", "modifier": { "pct": pct } });
        line.as_object_mut()
            .unwrap()
            .extend(scope.as_object().unwrap().clone());
        line
    };
    // §9.1's eight nodes off a start, as data.
    let tree: crate::build::PassiveTree = serde_json::from_value(json!({
        "start": ["root"],
        "nodes": {
            "root": { "links": ["spellcraft", "marksman", "brawler"] },
            "spellcraft": { "lines": [pct(0.4, json!({ "with": { "all": ["skill.spell"] } }))] },
            "frostcraft": { "links": ["spellcraft"], "lines": [pct(0.2, json!({ "with": { "any": ["damage.cold"] } }))] },
            "cold_snap": { "links": ["frostcraft"], "lines": [pct(0.2, json!({ "against": { "all": ["status.chilled"] } }))] },
            "precision": { "links": ["spellcraft"], "lines": [{ "stat": "crit_chance", "modifier": { "pct": 0.5 } }] },
            "deadeye": { "links": ["precision"], "lines": [{ "stat": "crit_multiplier", "modifier": { "add": 0.4 } }] },
            "marksman": { "lines": [pct(0.25, json!({ "with": { "all": ["skill.projectile"] } }))] },
            "brawler": { "lines": [pct(0.3, json!({ "with": { "all": ["skill.melee"] } }))] }
        }
    }))
    .unwrap();
    insert(&mut world, "nine", tree);
    // Its three supports, as data.
    for (id, support) in [
        (
            "threefold",
            json!({ "supports": { "all": ["skill.projectile"] }, "group": "volley", "lines": [
                { "stat": "projectile_count", "modifier": { "add": 2 } },
                { "stat": "damage", "modifier": { "mul": 0.8 } },
                { "stat": "cost", "modifier": { "mul": 1.3 } }
            ] }),
        ),
        (
            "ricochet",
            json!({ "supports": { "all": ["skill.projectile"] }, "lines": [
                { "stat": "chain", "modifier": { "add": 2 } },
                { "stat": "damage", "modifier": { "mul": 0.85 }, "with": { "all": ["delivery.chained"] } },
                { "stat": "cost", "modifier": { "mul": 1.2 } }
            ] }),
        ),
        (
            "rimecraft",
            json!({ "supports": { "all": ["skill.fire"] }, "lines": [
                { "convert": { "from": "damage.fire", "to": "damage.cold", "pct": 0.5 } },
                { "stat": "cost", "modifier": { "mul": 1.1 } }
            ] }),
        ),
    ] {
        let support: Support = serde_json::from_value(support).unwrap();
        insert(&mut world, id, support);
    }
    let cinder = Ability::new()
        .with_tags(["skill.spell", "skill.projectile", "skill.fire"])
        .with_payload(crate::Payload::Hitbox(0.1))
        .with_skill(
            Skill::new()
                .with_damage("damage.fire", 16.0, 24.0)
                .with_crit_chance(0.06)
                .with_cost(12.0),
        );
    insert(&mut world, "cinder", cinder.clone());
    // The wand's, its affixes' and the kindled status's lines stay
    // stand-ins on the stats, the ring's `pen` a holder line.
    let mut stats = Stats::new();
    for (source, modifier, filter) in [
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
        (
            "item:9137 searing",
            Modifier::Pct(0.22),
            TagFilter::new().any(["damage.fire"]),
        ),
        (
            "status#41",
            Modifier::Mul(1.1),
            TagFilter::new().any(["damage.fire"]),
        ),
    ] {
        stats.add_line("damage", source, Line::new(modifier).with(filter));
    }
    let mut abilities = Abilities::new().with(DataRef::by_id("cinder"));
    abilities.set_level("cinder", 10);
    for support in ["threefold", "ricochet", "rimecraft"] {
        abilities.link("cinder", support);
    }
    abilities.add_lines("item:ring", [SkillLine::pen("damage.fire", 0.10)]);
    let nodes = [
        "root",
        "spellcraft",
        "frostcraft",
        "cold_snap",
        "precision",
        "deadeye",
        "marksman",
        "brawler",
    ];
    let holder = world.spawn_with((
        stats,
        Tags::new(["team.player"]),
        abilities,
        Passives::new("nine").with_allocated(nodes),
    ));
    crate::build::passives::apply(&mut world, holder);
    let brute = world.spawn_with((
        Health::new(100_000.0),
        Tags::new(["status.chilled"]),
        Resist::new()
            .with_factor("damage.fire", 0.6)
            .with_factor("damage.cold", 0.75),
    ));
    let delivery = resolve(&world, holder, "cinder", &cinder, cinder.skill().unwrap()).delivery;
    world.insert_resource(KitRng::seeded(PLAIN));
    DamageRequest::from_delivery(&world, brute, &delivery).apply(&mut world);
    let hit = explain_hit(&world, brute, 0).unwrap();
    assert!((hit.amount - 32.07).abs() < 0.005, "{}", hit.amount);
    let listing = hit.to_string();
    for line in [
        "cold part  10.00   from fire 16–24 at u 0.50 → 20.00, converted 0.5 to cold (support:rimecraft)",
        "  pct  +0.40 passive:spellcraft   with skill.spell              use",
        "  pct  +0.08 item:9137 implicit   with skill.spell              use",
        "  pct  +0.26 item:9137 spellwoven with skill.spell              use",
        "  pct  +0.22 item:9137 searing    with damage.fire              use (history)",
        "  pct  +0.20 passive:frostcraft   with damage.cold              use",
        "  pct  +0.25 passive:marksman     with skill.projectile         use",
        "  pct  +0.20 passive:cold_snap    against status.chilled        hit",
        "  pct   0.30 passive:brawler      with skill.melee              skipped: skill.melee not in context",
        "  mul  ×0.80 support:threefold                                  use",
        "  mul  ×1.10 status#41            with damage.fire              use (history)",
        "  mul  ×0.85 support:ricochet     with delivery.chained         skipped: delivery.chained not set",
        "  = 10.00 × 2.61 × 0.88 = 22.97; no crit (draw 0.85 ≥ 0.09)",
        "  resist  damage.cold 0.75 (no floor; no penetration) → 17.23",
        "  damage_taken 1.00 → 17.23",
    ] {
        assert!(listing.lines().any(|got| got == line), "{line}\n{listing}");
    }
    // The cold part's own lines, in the design's order, a line each.
    let cold = listing
        .split("cold part")
        .nth(1)
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("  pct") || line.starts_with("  mul"))
        .count();
    assert_eq!(cold, 11);
}

#[test]
fn the_cost_listing_shows_its_scale_and_matches_the_spend() {
    let mut world = rig();
    insert(
        &mut world,
        "hex",
        Ability::new()
            .with_cost("mana", 1.0)
            .with_cost_scale("mana_scale")
            .with_payload(crate::Payload::Hitbox(0.1))
            .with_skill(Skill::new().with_cost(10.0)),
    );
    let witch = world.spawn_with((
        Stats::new().with("mana", 100.0).with("mana_scale", 0.5),
        Abilities::new().with(DataRef::by_id("hex")),
    ));
    let why = explain_stat(&world, witch, "cost", Some("hex"), None).unwrap();
    assert_eq!(why.stat.scale, Some(("mana_scale".to_owned(), 0.5)));
    assert_eq!(why.stat.value, 5.0);
    let listing = why.to_string();
    assert!(
        listing.contains("  cost 5.00 in [0, inf]: 10.00 × 1.00 × 1.00 × 0.50 mana_scale\n"),
        "{listing}"
    );
    assert_eq!(use_ability(&mut world, witch, "hex"), Used::Used);
    assert_eq!(
        world.get::<Stats>(witch).unwrap().get("mana"),
        Some(95.0),
        "the 5 listed"
    );
}
