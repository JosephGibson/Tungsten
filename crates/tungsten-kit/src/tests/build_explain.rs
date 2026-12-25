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

// Redo 8.7's second plan, Step 8: `explain item`.

/// The rig with a wand, two of its affixes, a band, §2.5's Cinderwake Band
/// naming `burning_wake`, registered on the chain hook, and a unique whose
/// handler no handler holds.
fn item_rig() -> World {
    let mut world = rig();
    crate::build::add_handler(&mut world, "burning_wake", Hook::Chain, |_, _| {});
    let tier =
        |level: u32, range: [u32; 2]| json!({ "level": level, "weight": 100, "values": [range] });
    for (id, value) in [
        (
            "wand",
            json!({ "name": "Wand", "icon": "wand", "tags": ["item", "item.wand"], "slot": "main_hand",
                "implicit": [{ "stat": "damage", "modifier": { "pct": 0.08 }, "with": { "all": ["skill.spell"] } }],
                "weapon": { "damage": { "damage.fire": [3, 7] }, "use_time": 0.8, "crit_chance": 0.07 } }),
        ),
        (
            "band",
            json!({ "name": "Band", "icon": "band", "tags": ["item", "item.ring"], "slot": "ring" }),
        ),
    ] {
        insert(
            &mut world,
            id,
            serde_json::from_value::<ItemBase>(value).unwrap(),
        );
    }
    let pct = json!({ "pct": { "value": 0, "times": 0.01 } });
    for (id, value) in [
        (
            "searing",
            json!({ "kind": "prefix", "group": "fire_damage_pct", "weights": [{ "tag": "item.wand", "weight": 1000 }],
                "tiers": [tier(1, [10, 16]), tier(20, [17, 24])],
                "lines": [{ "stat": "damage", "modifier": pct, "with": { "any": ["damage.fire"] } }] }),
        ),
        (
            "keen",
            json!({ "kind": "suffix", "group": "crit_chance_pct", "weights": [{ "tag": "item.wand", "weight": 600 }],
                "tiers": [tier(1, [10, 19])],
                "lines": [{ "stat": "crit_chance", "modifier": pct, "local": true }] }),
        ),
    ] {
        insert(
            &mut world,
            id,
            serde_json::from_value::<Affix>(value).unwrap(),
        );
    }
    for (id, value) in [
        (
            "cinderwake_band",
            json!({ "base": "band", "name": "Cinderwake Band", "level": 30, "weight": 10, "values": [[15, 20]],
                "lines": [
                    { "stat": "damage", "modifier": { "pct": 0.1 }, "with": { "all": ["skill.spell"] } },
                    { "extra": { "from": "damage.cold", "to": "damage.fire", "pct": { "value": 0, "times": 0.01 } } }
                ],
                "handler": { "name": "burning_wake", "seconds": 1, "radius": 32 } }),
        ),
        (
            "unheld_band",
            json!({ "base": "band", "name": "Unheld Band", "level": 1, "weight": 1, "values": [[1, 2]],
                "lines": [], "handler": { "name": "unheld" } }),
        ),
    ] {
        insert(
            &mut world,
            id,
            serde_json::from_value::<Unique>(value).unwrap(),
        );
    }
    world
}

/// A holder with a bag of four, a main hand and a ring slot.
fn keeper(world: &mut World) -> Entity {
    world.spawn_with((Inventory::new(4)
        .with_slot("main_hand", "main_hand")
        .with_slot("ring", "ring"),))
}

/// The uid of the item in `holder`'s cell `cell`.
fn uid_at(world: &World, holder: Entity, cell: usize) -> u32 {
    world
        .get::<Inventory>(holder)
        .unwrap()
        .cell(cell)
        .unwrap()
        .uid()
}

/// A rare wand at 42 as a roll leaves it: `searing` at 22 and `keen`, a
/// local line, at 15.
fn rolled_wand() -> Item {
    Item::new("wand")
        .with_level(42)
        .with_rarity("rare")
        .with_seed(0x2a)
        .with_affix(crate::RolledAffix::new("searing", 2, [22.0]))
        .with_affix(crate::RolledAffix::new("keen", 1, [15.0]))
}

#[test]
fn explain_item_lists_a_rolled_wand() {
    let mut world = item_rig();
    let holder = keeper(&mut world);
    crate::give_item(&mut world, holder, rolled_wand()).unwrap();
    let uid = uid_at(&world, holder, 0);
    let why = explain_item(&world, uid).unwrap();
    assert_eq!(why.found, ItemFound::Held(holder, ItemPlace::Cell(0)));
    assert_eq!(
        (
            why.name.as_str(),
            why.base.as_str(),
            why.base_name.as_deref()
        ),
        ("Wand", "wand", Some("Wand"))
    );
    assert_eq!(
        (why.tags.as_slice(), why.slot.as_deref()),
        (
            &["item".to_owned(), "item.wand".to_owned()][..],
            Some("main_hand")
        )
    );
    assert_eq!(
        (why.rarity.as_str(), why.level, why.seed),
        ("rare", 42, 0x2a)
    );
    let affixes: Vec<_> = why
        .affixes
        .iter()
        .map(|affix| {
            (
                affix.id.as_str(),
                affix.kind,
                affix.group.as_deref(),
                affix.tier,
                affix.level,
                affix.ranges.clone(),
                affix.values.clone(),
            )
        })
        .collect();
    assert_eq!(
        affixes,
        [
            (
                "searing",
                Some(AffixKind::Prefix),
                Some("fire_damage_pct"),
                2,
                Some(20),
                vec![[17.0, 24.0]],
                vec![22.0]
            ),
            (
                "keen",
                Some(AffixKind::Suffix),
                Some("crit_chance_pct"),
                1,
                Some(1),
                vec![[10.0, 19.0]],
                vec![15.0]
            ),
        ]
    );
    assert_eq!(why.affixes[0].lines, ["+22% damage with damage.fire"]);
    assert_eq!(why.affixes[1].lines, ["+15% crit_chance (local)"]);
    let (before, after) = why.block.clone().unwrap();
    assert!((before.crit_chance() - 0.07).abs() < 1e-6);
    assert!(
        (after.crit_chance() - 0.0805).abs() < 1e-6,
        "keen's 15 % folded in"
    );
    assert_eq!(why.source, format!("item:{uid}"));
    assert_eq!(
        why.lines,
        [
            "+8% damage with skill.spell",
            "+22% damage with damage.fire"
        ],
        "the implicit line and searing's; keen's is local"
    );
    let text = why.to_string();
    println!("{text}");
    for line in [
        format!("explain item {uid}: Wand, in {holder}'s bag, cell 0"),
        "  base wand (Wand), slot main_hand, tags item, item.wand".to_owned(),
        "  rare, level 42, seed 0x2a".to_owned(),
        "  prefix searing (fire_damage_pct), tier 2 from level 20: 17\u{2013}24 \u{2192} 22"
            .to_owned(),
        "    +22% damage with damage.fire".to_owned(),
        "  suffix keen (crit_chance_pct), tier 1 from level 1: 10\u{2013}19 \u{2192} 15".to_owned(),
        "    +15% crit_chance (local)".to_owned(),
        "  block 3\u{2013}7 damage.fire, use time 0.8 s, crit chance 7%".to_owned(),
        "  after its local lines 3\u{2013}7 damage.fire, use time 0.8 s, crit chance 8.05%"
            .to_owned(),
        format!("  a wearer gains, under item:{uid}:"),
        "    +8% damage with skill.spell".to_owned(),
    ] {
        assert!(text.lines().any(|l| l == line), "{line:?} in\n{text}");
    }
    // Lines the build leaves out read so: a tier gone from the data, a
    // local line on a base with no block, and every line of a gone base.
    for item in [
        Item::new("wand").with_affix(crate::RolledAffix::new("searing", 3, [30.0])),
        Item::new("band").with_affix(crate::RolledAffix::new("keen", 1, [12.0])),
        Item::new("birch_wand").with_affix(crate::RolledAffix::new("searing", 1, [12.0])),
    ] {
        crate::give_item(&mut world, holder, item).unwrap();
    }
    let lines = |cell: usize| {
        let why = explain_item(&world, uid_at(&world, holder, cell)).unwrap();
        (why.affixes[0].lines.clone(), why.lines)
    };
    assert_eq!(
        lines(1),
        (
            vec!["+30% damage with damage.fire (left out)".to_owned()],
            vec!["+8% damage with skill.spell".to_owned()]
        )
    );
    assert_eq!(
        lines(2),
        (
            vec!["+12% crit_chance (local, left out: no weapon block)".to_owned()],
            vec![]
        )
    );
    assert_eq!(
        lines(3),
        (
            vec!["+12% damage with damage.fire (left out)".to_owned()],
            vec![]
        )
    );
}

#[test]
fn explain_item_shows_a_condition_below_1_beside_the_scaled_lines() {
    let mut world = item_rig();
    let holder = keeper(&mut world);
    for c in [0.4, 1.0, 0.0] {
        crate::give_item(&mut world, holder, rolled_wand().with_condition(c)).unwrap();
    }
    let at = |cell: usize| explain_item(&world, uid_at(&world, holder, cell)).unwrap();
    let worn = at(0);
    assert_eq!(worn.condition, 0.4);
    let text = worn.to_string();
    // The affixes as they rolled, and what a wearer gains at 40 %; the crit
    // chance 7 % × (1 + 0.15 × 0.4).
    for line in [
        "  rare, level 42, seed 0x2a, condition 40%",
        "    +22% damage with damage.fire",
        "    +15% crit_chance (local)",
        "  after its local lines 3\u{2013}7 damage.fire, use time 0.8 s, crit chance 7.42%",
        "    +3.2% damage with skill.spell",
        "    +8.8% damage with damage.fire",
    ] {
        assert!(text.lines().any(|l| l == line), "{line:?} in\n{text}");
    }
    assert_eq!(
        worn.lines,
        [
            "+3.2% damage with skill.spell",
            "+8.8% damage with damage.fire"
        ]
    );
    let whole = at(1);
    assert_eq!(whole.condition, 1.0);
    assert!(!whole.to_string().contains("condition"), "{whole}");
    let broken = at(2);
    assert!(
        broken.to_string().contains("seed 0x2a, condition 0%\n"),
        "{broken}"
    );
    assert_eq!(
        (broken.lines.len(), broken.affixes[0].lines.as_slice()),
        (0, &["+22% damage with damage.fire".to_owned()][..])
    );
    let (own, after) = broken.block.unwrap();
    assert_eq!(own, after, "no local line of its left");
}

#[test]
fn explain_item_names_a_uniques_handler() {
    let mut world = item_rig();
    let holder = keeper(&mut world);
    let band = Item::new("band")
        .with_level(51)
        .with_rarity("unique")
        .with_unique("cinderwake_band", [18.0]);
    crate::give_item(&mut world, holder, band).unwrap();
    let uid = uid_at(&world, holder, 0);
    crate::move_item(
        &mut world,
        holder,
        ItemPlace::Cell(0),
        ItemPlace::worn("ring"),
    )
    .unwrap();
    let why = explain_item(&world, uid).unwrap();
    assert_eq!(why.found, ItemFound::Held(holder, ItemPlace::worn("ring")));
    let unique = why.unique.clone().unwrap();
    assert_eq!(
        (unique.id.as_str(), unique.name.as_deref(), unique.level),
        ("cinderwake_band", Some("Cinderwake Band"), Some(30))
    );
    assert_eq!(
        (unique.ranges, unique.values),
        (vec![[15.0, 20.0]], vec![18.0])
    );
    assert_eq!(unique.lines.len(), 2);
    assert_eq!(
        unique.handler,
        Some(("burning_wake".to_owned(), Some(Hook::Chain)))
    );
    assert!(why.affixes.is_empty() && why.block.is_none());
    let text = why.to_string();
    println!("{text}");
    for line in [
        format!("explain item {uid}: Cinderwake Band, worn by {holder} in ring"),
        "  unique cinderwake_band (Cinderwake Band) from level 30: 15\u{2013}20 \u{2192} 18"
            .to_owned(),
        "    +10% damage with skill.spell".to_owned(),
        "    handler burning_wake on chain".to_owned(),
    ] {
        assert!(text.lines().any(|l| l == line), "{line:?} in\n{text}");
    }
    // A handler no registered handler holds is named as such.
    let unheld = Item::new("band").with_unique("unheld_band", [1.0]);
    crate::give_item(&mut world, holder, unheld).unwrap();
    let why = explain_item(&world, uid_at(&world, holder, 0)).unwrap();
    assert_eq!(
        why.unique.unwrap().handler,
        Some(("unheld".to_owned(), None))
    );
}

#[test]
fn explain_item_finds_bags_slots_and_the_ground() {
    let mut world = item_rig();
    let holder = keeper(&mut world);
    crate::give_item(&mut world, holder, rolled_wand()).unwrap();
    crate::give_item(&mut world, holder, Item::new("band")).unwrap();
    let (wand, band) = (uid_at(&world, holder, 0), uid_at(&world, holder, 1));
    crate::move_item(
        &mut world,
        holder,
        ItemPlace::Cell(1),
        ItemPlace::worn("ring"),
    )
    .unwrap();
    let lying: Item = serde_json::from_value(json!({ "uid": 77, "base": "wand" })).unwrap();
    let ground = world.spawn_with((GroundItem::new(lying),));
    let found = |uid: u32| explain_item(&world, uid).unwrap().found;
    assert_eq!(found(wand), ItemFound::Held(holder, ItemPlace::Cell(0)));
    assert_eq!(
        found(band),
        ItemFound::Held(holder, ItemPlace::worn("ring"))
    );
    assert_eq!(found(77), ItemFound::Ground(ground));
    let text = explain_item(&world, 77).unwrap().to_string();
    assert!(
        text.starts_with(&format!(
            "explain item 77: Wand, on the ground as {ground}\n"
        )),
        "{text}"
    );
    // A base gone from the data still shows by its ID.
    let gone: Item = serde_json::from_value(json!({ "uid": 78, "base": "birch_wand" })).unwrap();
    world.spawn_with((GroundItem::new(gone),));
    let why = explain_item(&world, 78).unwrap();
    assert_eq!(
        (why.name.as_str(), why.base_name.as_deref()),
        ("birch_wand", None)
    );
    assert!(
        why.to_string()
            .contains("  base birch_wand (gone from the data)\n")
    );
}

#[test]
fn explain_item_is_none_for_an_unknown_uid() {
    let mut world = item_rig();
    assert!(explain_item(&world, 1).is_none(), "no item at all");
    let holder = world.spawn_with((Inventory::new(2).with_item(Item::new("wand")),));
    assert_eq!(uid_at(&world, holder, 0), 0, "an item never given a uid");
    assert!(explain_item(&world, 0).is_none(), "uid 0 names no item");
    crate::give_item(&mut world, holder, Item::new("band")).unwrap();
    let band = uid_at(&world, holder, 1);
    assert!(explain_item(&world, band).is_some());
    assert!(explain_item(&world, band + 1).is_none());
}
