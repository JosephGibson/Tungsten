use serde_json::{Value, json};
use tungsten_core::{PluginSet, Schedule};

use super::*;
use crate::foundation::stats::Modifier;
use crate::{KitPlugins, StatsPlugin, TagsPlugin};

/// The tags the wand and its affixes name.
const TAGS: [&str; 10] = [
    "item.weapon",
    "item.wand",
    "item.one_hand",
    "item.ring",
    "skill.spell",
    "skill.attack",
    "status.chilled",
    "team.player",
    "damage.fire",
    "damage.cold",
];

/// A World with every kit plugin, the tags and `use_speed` declared, and
/// the damage types `damage.fire` and `damage.cold`.
fn rig() -> World {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    let plugins: PluginSet = KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags(TAGS))
        .without::<StatsPlugin>()
        .with(StatsPlugin::new().with_stat("use_speed", 0.0, f32::INFINITY));
    plugins.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "damage.fire": {}, "damage.cold": {} })).unwrap();
    world.resource_mut::<DataRegistry>().insert("types", types);
    world
}

fn base(value: Value) -> Result<ItemBase, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
}

fn affix(value: Value) -> Result<Affix, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
}

fn item(value: Value) -> Result<Item, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
}

/// A tier of `level`, its weight and one range.
fn tier(level: u32, weight: f32, range: [f32; 2]) -> Value {
    json!({ "level": level, "weight": weight, "values": [range] })
}

/// One `pct` line on `stat` reading the first rolled value as a share,
/// with a `with` filter of `any`.
fn pct_line(stat: &str, any: &str) -> Value {
    json!({ "stat": stat, "modifier": { "pct": { "value": 0, "times": 0.01 } }, "with": { "any": [any] } })
}

/// §9.2's wand, its five affixes and an iron band.
fn wand_data(world: &mut World) {
    let wand = base(json!({
        "name": "Ashwood Wand",
        "icon": "wand",
        "tags": ["item", "item.weapon", "item.wand", "item.one_hand"],
        "slot": "main_hand",
        "price": 40,
        "implicit": [{ "stat": "damage", "modifier": { "pct": 0.08 }, "with": { "all": ["skill.spell"] } }],
        "weapon": { "damage": { "damage.fire": [3, 7] }, "use_time": 0.8, "crit_chance": 0.07 }
    }))
    .unwrap();
    let band =
        base(json!({ "name": "Iron Band", "icon": "band", "tags": ["item.ring"], "slot": "ring" }))
            .unwrap();
    let affixes = [
        (
            "searing",
            json!({
                "kind": "prefix", "group": "fire_damage_pct",
                "weights": [{ "tag": "item.wand", "weight": 1000 }, { "tag": "item.ring", "weight": 500 }],
                "tiers": [tier(1, 1000.0, [10.0, 16.0]), tier(20, 600.0, [17.0, 24.0]), tier(46, 300.0, [25.0, 32.0])],
                "lines": [pct_line("damage", "damage.fire")]
            }),
        ),
        (
            "spellwoven",
            json!({
                "kind": "prefix", "group": "spell_damage_pct",
                "weights": [{ "tag": "item.wand", "weight": 1000 }],
                "tiers": [tier(1, 1000.0, [10.0, 19.0]), tier(24, 600.0, [20.0, 29.0]), tier(50, 300.0, [30.0, 39.0])],
                "lines": [pct_line("damage", "skill.spell")]
            }),
        ),
        (
            "quickened",
            json!({
                "kind": "suffix", "group": "cast_speed_pct",
                "weights": [{ "tag": "item.wand", "weight": 800 }],
                "tiers": [tier(1, 1000.0, [5.0, 9.0]), tier(25, 600.0, [10.0, 14.0]), tier(55, 300.0, [15.0, 19.0])],
                "lines": [pct_line("use_speed", "skill.spell")]
            }),
        ),
        (
            "warded_fire",
            json!({
                "kind": "suffix", "group": "fire_resist",
                "weights": [{ "tag": "item", "weight": 1000 }],
                "tiers": [tier(1, 1000.0, [6.0, 11.0]), tier(18, 800.0, [12.0, 17.0]), tier(36, 500.0, [18.0, 23.0])],
                "lines": [{ "resist": "damage.fire", "modifier": { "add": { "value": 0, "times": -0.01 } } }]
            }),
        ),
        (
            "honed",
            json!({
                "kind": "prefix", "group": "local_added",
                "weights": [{ "tag": "item.wand", "weight": 0 }, { "tag": "item.weapon", "weight": 1000 }],
                "tiers": [
                    { "level": 1, "weight": 1000, "values": [[1, 2], [3, 5]] },
                    { "level": 22, "weight": 600, "values": [[3, 5], [6, 9]] },
                    { "level": 44, "weight": 300, "values": [[6, 9], [10, 14]] }
                ],
                "lines": [{ "added": { "damage.cold": [{ "value": 0 }, { "value": 1 }] }, "local": true }]
            }),
        ),
    ];
    let data = world.resource_mut::<DataRegistry>();
    data.insert("ashwood_wand", wand);
    data.insert("iron_band", band);
    for (id, value) in affixes {
        data.insert(id, affix(value).unwrap_or_else(|e| panic!("{id}: {e}")));
    }
}

/// §4.6's wand as JSON.
fn wand_json() -> Value {
    json!({
        "uid": 9137, "base": "ashwood_wand", "level": 42, "rarity": "rare", "seed": "0x9e3779b97f4a7c15",
        "affixes": [
            { "id": "searing", "tier": 2, "values": [22] },
            { "id": "quickened", "tier": 2, "values": [11] },
            { "id": "spellwoven", "tier": 2, "values": [26] },
            { "id": "warded_fire", "tier": 3, "values": [19] }
        ],
        "name": ["Ember", "Coil"]
    })
}

/// Each line as (stat or tag, modifier, its `with` filter's names).
fn lines_of(built: &BuiltItem) -> Vec<(String, Modifier, Vec<String>)> {
    built
        .lines()
        .iter()
        .map(|line| {
            if let Some((stat, line)) = line.as_stat() {
                let names = line.context_filter().names().map(str::to_owned).collect();
                (stat.to_owned(), line.modifier(), names)
            } else if let Some((tag, Some(line), _)) = line.as_resist() {
                (format!("resist {tag}"), line.modifier(), Vec::new())
            } else {
                panic!("an unexpected line {line:?}")
            }
        })
        .collect()
}

fn close(a: Modifier, b: Modifier) -> bool {
    match (a, b) {
        (Modifier::Add(x), Modifier::Add(y))
        | (Modifier::Pct(x), Modifier::Pct(y))
        | (Modifier::Mul(x), Modifier::Mul(y))
        | (Modifier::Override(x), Modifier::Override(y)) => (x - y).abs() < 1e-6,
        _ => false,
    }
}

#[test]
fn the_wand_from_its_json_round_trips() {
    let wand = item(wand_json()).unwrap();
    assert_eq!(
        (wand.uid(), wand.base(), wand.level(), wand.rarity()),
        (9137, "ashwood_wand", 42, "rare")
    );
    assert_eq!(wand.seed(), 0x9e37_79b9_7f4a_7c15);
    assert_eq!(wand.name_words().collect::<Vec<_>>(), ["Ember", "Coil"]);
    assert_eq!(
        (
            wand.affixes()[3].id(),
            wand.affixes()[3].tier(),
            wand.affixes()[3].values()
        ),
        ("warded_fire", 3, &[19.0][..])
    );
    let written = serde_json::to_value(&wand).unwrap();
    assert_eq!(written["seed"], "0x9e3779b97f4a7c15");
    assert!(written.get("count").is_none(), "a count of 1 is left out");
    assert_eq!(item(written).unwrap(), wand);
    let stack = Item::new("oil_flask").with_count(3);
    let written = serde_json::to_value(&stack).unwrap();
    assert_eq!(
        (written["count"].clone(), written["seed"].clone()),
        (json!(3), json!("0x0"))
    );
    assert_eq!(item(written).unwrap(), stack);
    for (broken, why) in [
        (json!({ "base": "ashwood_wand", "level": 0 }), "level"),
        (json!({ "base": "ashwood_wand", "seed": "9e37" }), "seed"),
        (
            json!({ "base": "ashwood_wand", "name": ["a", "b", "c", "d", "e"] }),
            "name",
        ),
        (json!({ "base": "ashwood_wand", "count": 0 }), "count"),
        (
            json!({ "unique": "cinderwake_band", "base": "iron_band" }),
            "unique",
        ),
        (
            json!({ "base": "ashwood_wand", "affixes": [{ "id": "searing", "tier": 0, "values": [1] }] }),
            "tier",
        ),
    ] {
        let error = item(broken.clone()).unwrap_err();
        assert!(error.contains(why), "{broken}: {error}");
    }
}

#[test]
fn the_wand_builds_its_affixes_lines_at_their_values() {
    let mut world = rig();
    wand_data(&mut world);
    let wand = item(wand_json()).unwrap();
    check_item(&world, "item", &wand).unwrap();
    let made = built(&world, &wand).unwrap();
    assert_eq!(
        (made.name(), made.rarity(), made.known()),
        ("Ember Coil", "rare", true)
    );
    let lines = lines_of(&made);
    let want = [
        ("damage", Modifier::Pct(0.08), vec!["skill.spell"]),
        ("damage", Modifier::Pct(0.22), vec!["damage.fire"]),
        ("use_speed", Modifier::Pct(0.11), vec!["skill.spell"]),
        ("damage", Modifier::Pct(0.26), vec!["skill.spell"]),
        ("resist damage.fire", Modifier::Add(-0.19), vec![]),
    ];
    assert_eq!(lines.len(), want.len(), "{lines:?}");
    for ((stat, modifier, with), (want_stat, want_modifier, want_with)) in lines.iter().zip(want) {
        assert_eq!(stat, want_stat);
        assert!(close(*modifier, want_modifier), "{stat}: {modifier:?}");
        assert_eq!(with, &want_with);
    }
    let block = made.block().unwrap();
    assert_eq!(
        block.damage().collect::<Vec<_>>(),
        [("damage.fire", [3.0, 7.0])]
    );
    assert_eq!((block.use_time(), block.crit_chance()), (0.8, 0.07));
    let ring = Item::new("iron_band").with_affix(RolledAffix::new("searing", 1, [12.0]));
    let ring = built(&world, &ring).unwrap();
    assert_eq!(ring.name(), "Iron Band");
    assert!(ring.block().is_none());
    assert_eq!(ring.lines()[0].text(), "+12% damage with damage.fire");
}

#[test]
fn a_local_line_folds_into_the_block() {
    let mut world = rig();
    wand_data(&mut world);
    let honed = Item::new("ashwood_wand")
        .with_level(30)
        .with_affix(RolledAffix::new("honed", 2, [4.0, 7.0]));
    check_item(&world, "item", &honed).unwrap();
    let built_wand = built(&world, &honed).unwrap();
    assert_eq!(
        built_wand.lines().len(),
        1,
        "the local line is no global line"
    );
    let block = built_wand.block().unwrap();
    assert_eq!(
        block.damage().collect::<Vec<_>>(),
        [("damage.fire", [3.0, 7.0]), ("damage.cold", [4.0, 7.0])],
        "a local `added` adds a part"
    );
    // The fold's order: the adds, then 1 + Σpct, then Πmul, by `with`.
    let keen = base(json!({
        "name": "Keen Rod", "icon": "rod",
        "implicit": [
            { "added": { "damage.fire": [2, 3] }, "local": true },
            { "stat": "damage", "modifier": { "pct": 0.5 }, "with": { "any": ["damage.fire"] }, "local": true },
            { "stat": "damage", "modifier": { "mul": 2 }, "local": true },
            { "stat": "use_time", "modifier": { "pct": -0.25 }, "local": true },
            { "stat": "crit_chance", "modifier": { "add": 2 }, "local": true }
        ],
        "weapon": { "damage": { "damage.fire": [2, 5], "damage.cold": [1, 1] }, "use_time": 1.0, "crit_chance": 0.05 }
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("keen_rod", keen);
    let block = built(&world, &Item::new("keen_rod"))
        .unwrap()
        .block()
        .cloned()
        .unwrap();
    assert_eq!(
        block.damage().collect::<Vec<_>>(),
        [("damage.cold", [2.0, 2.0]), ("damage.fire", [12.0, 24.0])],
        "fire (2+2) × 1.5 × 2 and (5+3) × 1.5 × 2; cold 1 × 2"
    );
    assert_eq!(block.use_time(), 0.75);
    assert_eq!(block.crit_chance(), 1.0, "clamped to 1");
    assert_eq!(
        block.text(),
        [
            "2–2 damage.cold",
            "12–24 damage.fire",
            "use time 0.75 s",
            "crit chance 100%"
        ]
    );
}

#[test]
fn a_local_line_without_a_block_or_with_a_holder_or_hit_scope_is_refused() {
    let local = |line: Value| {
        base(json!({ "name": "Rod", "icon": "rod", "implicit": [line],
        "weapon": { "damage": { "damage.fire": [1, 2] }, "use_time": 1 } }))
    };
    local(json!({ "stat": "damage", "modifier": { "pct": 0.1 }, "with": { "any": ["damage.fire"] }, "local": true })).unwrap();
    for (line, why) in [
        (
            json!({ "stat": "damage", "modifier": { "pct": 0.1 }, "while": { "all": ["status.chilled"] }, "local": true }),
            "takes `with` alone",
        ),
        (
            json!({ "stat": "damage", "modifier": { "pct": 0.1 }, "against": { "all": ["status.chilled"] }, "local": true }),
            "takes `with` alone",
        ),
        (
            json!({ "stat": "damage", "modifier": { "override": 3 }, "local": true }),
            "may not override",
        ),
        (
            json!({ "stat": "move_speed", "modifier": { "pct": 0.1 }, "local": true }),
            "not `move_speed`",
        ),
        (
            json!({ "stat": "use_time", "modifier": { "pct": 0.1 }, "with": { "any": ["damage.fire"] }, "local": true }),
            "folds into the block whole",
        ),
        (
            json!({ "pen": { "damage.fire": 0.1 }, "local": true }),
            "not a `pen` or `resist`",
        ),
        (
            json!({ "resist": "damage.fire", "modifier": { "add": 0.1 }, "local": true }),
            "not a `pen` or `resist`",
        ),
    ] {
        let error = local(line.clone()).unwrap_err();
        assert!(error.contains(why), "{line}: {error}");
    }
    let error = base(json!({ "name": "Charm", "icon": "charm",
        "implicit": [{ "added": { "damage.fire": [1, 2] }, "local": true }] }))
    .unwrap_err();
    assert!(
        error.contains("implicit.0: a local line folds into a `weapon` block"),
        "{error}"
    );
    // An affix's local line is refused on an instance whose base has no
    // block.
    let mut world = rig();
    wand_data(&mut world);
    let ring = Item::new("iron_band")
        .with_level(30)
        .with_affix(RolledAffix::new("honed", 2, [4.0, 7.0]));
    let missing = check_item(&world, "item", &ring).unwrap_err();
    assert_eq!(missing.field, "item.affixes.0.id");
}

#[test]
fn tiers_ascend_and_ranges_hold_or_the_affix_is_refused() {
    let with_tiers = |tiers: Value, lines: Value| {
        affix(json!({ "kind": "suffix", "group": "g", "tiers": tiers, "lines": lines }))
    };
    let one = json!([pct_line("damage", "damage.fire")]);
    with_tiers(
        json!([tier(1, 1.0, [1.0, 2.0]), tier(5, 1.0, [3.0, 4.0])]),
        one.clone(),
    )
    .unwrap();
    for (tiers, lines, why) in [
        (
            json!([tier(5, 1.0, [1.0, 2.0]), tier(5, 1.0, [3.0, 4.0])]),
            one.clone(),
            "tiers.1.level: 5 after 5",
        ),
        (
            json!([tier(9, 1.0, [1.0, 2.0]), tier(4, 1.0, [3.0, 4.0])]),
            one.clone(),
            "tiers.1.level: 4 after 9",
        ),
        (
            json!([tier(1, 1.0, [3.0, 2.0])]),
            one.clone(),
            "values.0: [3, 2]",
        ),
        (
            json!([tier(0, 1.0, [1.0, 2.0])]),
            one.clone(),
            "level: 1 to 100",
        ),
        (
            json!([tier(1, 0.0, [1.0, 2.0])]),
            one.clone(),
            "must be finite and > 0",
        ),
        (json!([]), one.clone(), "tiers: 1 to 16"),
        (
            json!([tier(1, 1.0, [1.0, 2.0])]),
            json!([]),
            "lines: 1 to 8",
        ),
        (
            json!([{ "level": 1, "weight": 1, "values": [[1, 2], [3, 4]] }, tier(9, 1.0, [3.0, 4.0])]),
            json!([{ "stat": "damage", "modifier": { "add": { "value": 1 } } }]),
            "lines.0: reads rolled value 1, past the 1 every tier rolls",
        ),
        (
            json!([tier(1, 1.0, [1.0, 2.0])]),
            json!([{ "stat": "damage", "modifier": { "add": { "value": 4 } } }]),
            "names no rolled value",
        ),
    ] {
        let error = with_tiers(tiers.clone(), lines).unwrap_err();
        assert!(error.contains(why), "{tiers}: {error}");
    }
    // The load holds the weights' tags and the lines' names.
    let world = rig();
    let stray = affix(
        json!({ "kind": "prefix", "group": "g", "weights": [{ "tag": "item.shield", "weight": 1 }],
        "tiers": [tier(1, 1.0, [1.0, 2.0])], "lines": [pct_line("damage", "damage.fire")] }),
    )
    .unwrap();
    assert_eq!(
        crate::items::affix::check_affix(&stray, &world)
            .unwrap_err()
            .field,
        "weights.0.tag"
    );
    let undeclared = affix(json!({ "kind": "prefix", "group": "g",
        "tiers": [tier(1, 1.0, [1.0, 2.0])], "lines": [pct_line("spell_echo", "damage.fire")] }))
    .unwrap();
    assert_eq!(
        crate::items::affix::check_affix(&undeclared, &world)
            .unwrap_err()
            .field,
        "lines.0.stat"
    );
}

#[test]
fn an_instance_out_of_its_tier_or_range_is_refused_with_its_field_path() {
    let mut world = rig();
    wand_data(&mut world);
    let wand = |affixes: Value| {
        item(json!({ "base": "ashwood_wand", "level": 42, "affixes": affixes })).unwrap()
    };
    for (affixes, field) in [
        (
            json!([{ "id": "searing", "tier": 3, "values": [26] }]),
            "item.affixes.0.tier",
        ),
        (
            json!([{ "id": "searing", "tier": 4, "values": [26] }]),
            "item.affixes.0.tier",
        ),
        (
            json!([{ "id": "searing", "tier": 2, "values": [25] }]),
            "item.affixes.0.values.0",
        ),
        (
            json!([{ "id": "searing", "tier": 2, "values": [20.5] }]),
            "item.affixes.0.values.0",
        ),
        (
            json!([{ "id": "searing", "tier": 2, "values": [20, 21] }]),
            "item.affixes.0.values",
        ),
        (
            json!([{ "id": "searing", "tier": 1, "values": [12] }, { "id": "searing", "tier": 2, "values": [20] }]),
            "item.affixes.1.id",
        ),
        (
            json!([{ "id": "blazing", "tier": 1, "values": [12] }]),
            "item.affixes.0.id",
        ),
    ] {
        let missing = check_item(&world, "item", &wand(affixes.clone())).unwrap_err();
        assert_eq!(missing.field, field, "{affixes}");
    }
    let lost = item(json!({ "base": "birch_wand" })).unwrap();
    assert_eq!(
        check_item(&world, "item", &lost).unwrap_err().field,
        "item.base"
    );
    let stacked = Item::new("ashwood_wand").with_count(2);
    assert_eq!(
        check_item(&world, "item", &stacked).unwrap_err().field,
        "item.count"
    );
}

#[test]
fn a_restored_item_keeps_an_unknown_base_or_affix_and_warns_once() {
    let mut world = rig();
    wand_data(&mut world);
    let mut saved = wand_json();
    saved["affixes"][1]["id"] = "hastened".into();
    saved["affixes"][2]["tier"] = 9.into();
    let wand = item(saved).unwrap();
    for _ in 0..3 {
        let made = built(&world, &wand).unwrap();
        assert!(made.known());
        assert_eq!(
            lines_of(&made).len(),
            3,
            "the implicit line, searing's and warded_fire's: the unknown affix and tier left out"
        );
    }
    assert_eq!(
        world.resource::<ItemWarnings>().len(),
        2,
        "each warned once"
    );
    let lost = Item::new("birch_wand").with_affix(RolledAffix::new("searing", 1, [12.0]));
    for _ in 0..2 {
        let made = built(&world, &lost).unwrap();
        assert_eq!((made.name(), made.known()), ("birch_wand", false));
        assert!(made.lines().is_empty() && made.block().is_none());
    }
    assert_eq!(world.resource::<ItemWarnings>().len(), 3);
    // Kept as saved: it writes back what it read.
    let written = serde_json::to_value(&wand).unwrap();
    assert_eq!(written["affixes"][1]["id"], "hastened");
    assert_eq!(written["affixes"][2]["tier"], 9);
}

#[test]
fn a_build_skips_the_lines_its_saved_values_cannot_fill() {
    let mut world = rig();
    wand_data(&mut world);
    // An affix kept in the data with a second range its saved items lack.
    let widened = affix(json!({
        "kind": "prefix", "group": "fire_damage_pct",
        "tiers": [{ "level": 1, "weight": 1000, "values": [[10, 16], [1, 3]] }],
        "lines": [pct_line("damage", "damage.fire"), { "stat": "crit_chance", "modifier": { "add": { "value": 1, "times": 0.01 } } }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("searing", widened);
    let saved = Item::new("iron_band").with_affix(RolledAffix::new("searing", 1, [12.0]));
    let built_ring = built(&world, &saved).unwrap();
    assert_eq!(
        built_ring.lines().len(),
        1,
        "the second line reads a value the save lacks"
    );
    assert_eq!(built_ring.lines()[0].text(), "+12% damage with damage.fire");
    // A base that lost its block: the affix's local line is left out.
    let blockless =
        base(json!({ "name": "Ashwood Wand", "icon": "wand", "slot": "main_hand" })).unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("ashwood_wand", blockless);
    let honed = Item::new("ashwood_wand")
        .with_level(30)
        .with_affix(RolledAffix::new("honed", 2, [4.0, 7.0]));
    let built_wand = built(&world, &honed).unwrap();
    assert!(built_wand.block().is_none() && built_wand.lines().is_empty());
    assert_eq!(world.resource::<ItemWarnings>().len(), 2);
}

#[test]
fn a_lines_text_is_its_own_or_reads_its_stat_number_and_scope() {
    let mut world = rig();
    let lines = json!([
        { "stat": "crit_chance", "modifier": { "add": 1 } },
        { "stat": "damage", "modifier": { "pct": 0.22 }, "with": { "any": ["damage.fire"] } },
        { "stat": "move_speed", "modifier": { "pct": -0.05 }, "while": { "all": ["status.chilled"] } },
        { "stat": "damage", "modifier": { "mul": 1.2 }, "against": { "all": ["status.chilled"] } },
        { "stat": "max_health", "modifier": { "override": 12.5 } },
        { "added": { "damage.fire": [4, 6] }, "with": { "all": ["skill.attack"] } },
        { "pen": { "damage.fire": 0.1 } },
        { "resist": "damage.fire", "modifier": { "add": -0.19 } },
        { "resist": "damage.cold", "modifier": { "add": 0.1 }, "floor": { "add": -0.05 } },
        { "stat": "damage", "modifier": { "pct": 0.3 }, "text": "Burns {0} brighter" }
    ]);
    let charm = base(json!({ "name": "Charm", "icon": "charm", "implicit": lines.as_array().unwrap()[..8].to_vec() })).unwrap();
    world.resource_mut::<DataRegistry>().insert("charm", charm);
    let texts: Vec<String> = built(&world, &Item::new("charm"))
        .unwrap()
        .lines()
        .iter()
        .map(|line| line.text().to_owned())
        .collect();
    assert_eq!(
        texts,
        [
            "+1 crit_chance",
            "+22% damage with damage.fire",
            "-5% move_speed while status.chilled",
            "×1.2 damage against status.chilled",
            "max_health = 12.5",
            "adds 4–6 damage.fire with skill.attack",
            "penetrates 10% damage.fire",
            "damage.fire resist +19%",
        ]
    );
    let more = base(json!({ "name": "Ring", "icon": "ring", "implicit": lines.as_array().unwrap()[8..].to_vec() })).unwrap();
    world.resource_mut::<DataRegistry>().insert("ring", more);
    let texts: Vec<String> = built(&world, &Item::new("ring"))
        .unwrap()
        .lines()
        .iter()
        .map(|line| line.text().to_owned())
        .collect();
    assert_eq!(
        texts,
        [
            "damage.cold resist -10%, damage.cold floor -5%",
            "Burns {0} brighter"
        ],
        "an implicit line has no rolled value for `{{0}}`"
    );
    let own = affix(json!({ "kind": "suffix", "group": "g", "tiers": [tier(1, 1.0, [10.0, 30.0])],
        "lines": [{ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } }, "text": "Burns {0}% brighter" }] }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("bright", own);
    let ring = Item::new("ring").with_affix(RolledAffix::new("bright", 1, [17.0]));
    assert_eq!(
        built(&world, &ring).unwrap().lines()[2].text(),
        "Burns 17% brighter"
    );
}

#[test]
fn an_item_is_128_bytes() {
    // 8cd169f1's 120, where a time stamp lives in the spare bytes, and a
    // pointer to what an instance holds of its own (Sexton's step 8).
    assert_eq!(std::mem::size_of::<Item>(), 128);
}

/// A brass arm that keeps its donor: every kind of value an item's data
/// holds.
fn donors_arm() -> Item {
    Item::new("brass_arm")
        .with_data("donor", "Tobin Reed")
        .with_data("seed", 9_007_199_254_740_993_u64)
        .with_data("rank", -3)
        .with_data("weight", 2.5)
        .with_data("grafted", true)
        .with_data("traits", json!(["beast.furred", 4, false]))
}

#[test]
fn item_data_round_trips_and_is_unwritten_when_empty() {
    let arm = donors_arm();
    let written = serde_json::to_value(&arm).unwrap();
    assert_eq!(
        written["data"],
        json!({
            "donor": "Tobin Reed", "grafted": true, "rank": -3,
            "seed": 9_007_199_254_740_993_u64, "traits": ["beast.furred", 4, false], "weight": 2.5
        })
    );
    assert_eq!(item(written).unwrap(), arm);
    let text = serde_json::to_string(&arm).unwrap();
    assert_eq!(
        serde_json::from_str::<Item>(&text).unwrap(),
        arm,
        "through a save's text, the seed past a float's whole numbers kept"
    );
    assert_eq!(arm.data("donor"), Some(&json!("Tobin Reed")));
    assert_eq!(arm.data("name"), None);
    assert_eq!(
        arm.data_entries().map(|(name, _)| name).collect::<Vec<_>>(),
        ["donor", "grafted", "rank", "seed", "traits", "weight"]
    );
    let renamed = arm.with_data("donor", "Ann");
    assert_eq!(renamed.data("donor"), Some(&json!("Ann")), "in its place");

    let bare = serde_json::to_value(Item::new("brass_arm")).unwrap();
    assert!(bare.get("data").is_none(), "{bare}");
    let empty = item(json!({ "base": "brass_arm", "data": {} })).unwrap();
    assert_eq!(empty, Item::new("brass_arm"));
    assert_eq!(empty.data_entries().count(), 0);
}

#[test]
fn item_data_refuses_a_bad_name_a_null_an_object_and_past_its_bounds() {
    let data = |data: Value| item(json!({ "base": "brass_arm", "data": data }));
    let numbered = |count: usize| -> Value {
        (0..count)
            .map(|i| (format!("n{i}"), json!(i)))
            .collect::<serde_json::Map<_, _>>()
            .into()
    };
    let kinds = "a string, a number, a bool or a list of those";
    for (refused, why) in [
        (json!({ "Donor": 1 }), "data: `Donor` is not a name"),
        (json!({ "-": ["donor"] }), "data: `-` is not a name"),
        (json!({ "": 1 }), "data: `` is not a name"),
        (json!({ "donor": null }), kinds),
        (json!({ "donor": { "name": "Tobin" } }), kinds),
        (
            json!({ "donor": "x".repeat(201) }),
            "data.donor: at most 200 characters",
        ),
        (
            json!({ "traits": vec![0; 33] }),
            "data.traits: a list of at most 32",
        ),
        (json!({ "traits": [1, null] }), "data.traits.1: "),
        (json!({ "traits": [[1]] }), "data.traits.0: "),
        (json!({ "traits": [{}] }), "data.traits.0: "),
        (
            json!({ "traits": ["x".repeat(201)] }),
            "data.traits.0: at most 200 characters",
        ),
        (numbered(17), "data: at most 16 names"),
        (json!(null), "null"),
        (json!(["donor"]), "sequence"),
    ] {
        let error = data(refused.clone()).unwrap_err();
        assert!(error.contains(why), "{refused}: {error}");
    }
    // At each bound it reads, a letter of two bytes counted once.
    for held in [
        json!({ "donor": "é".repeat(200) }),
        json!({ "traits": vec!["x"; 32] }),
        json!({ "traits": [] }),
        numbered(16),
    ] {
        assert!(data(held.clone()).is_ok(), "{held}");
    }
}

#[test]
#[should_panic(expected = "Item::with_data: data.donor: a string, a number, a bool")]
fn an_items_data_holds_no_null() {
    let _ = Item::new("brass_arm").with_data("donor", Value::Null);
}

#[test]
fn items_stack_only_with_equal_data() {
    let flask = Item::new("oil_flask");
    let labelled = |label: &str| flask.clone().with_data("label", label);
    assert!(flask.stacks_with(&flask.clone().with_count(3)));
    assert!(!flask.stacks_with(&labelled("night")));
    assert!(!labelled("night").stacks_with(&flask));
    assert!(labelled("night").stacks_with(&labelled("night").with_count(2)));
    assert!(!labelled("night").stacks_with(&labelled("day")));
    assert!(
        !labelled("night").stacks_with(&labelled("night").with_data("sealed", true)),
        "every name counts"
    );
}

/// What a part of the base `fields` describe builds into at condition `c`.
fn part_at(world: &mut World, fields: &Value, c: f32) -> BuiltItem {
    let mut whole = json!({ "name": "Part", "icon": "part" });
    let rest = fields.as_object().unwrap().clone();
    whole.as_object_mut().unwrap().extend(rest);
    let part = base(whole).unwrap_or_else(|e| panic!("{fields}: {e}"));
    world.resource_mut::<DataRegistry>().insert("part", part);
    built(world, &Item::new("part").with_condition(c)).unwrap()
}

#[test]
fn each_kind_of_line_scales_by_its_items_condition() {
    let mut world = rig();
    let spell = json!({ "all": ["skill.spell"] });
    // Each line, and the line a base would write to give what it does at
    // half: its value halved, a `mul`'s way from 1, and an `override` whole.
    for (line, half) in [
        (
            json!({ "stat": "max_health", "modifier": { "add": 20 } }),
            json!({ "stat": "max_health", "modifier": { "add": 10 } }),
        ),
        (
            json!({ "stat": "damage", "modifier": { "pct": -0.5 }, "with": spell }),
            json!({ "stat": "damage", "modifier": { "pct": -0.25 }, "with": spell }),
        ),
        (
            json!({ "stat": "damage", "modifier": { "mul": 2 } }),
            json!({ "stat": "damage", "modifier": { "mul": 1.5 } }),
        ),
        (
            json!({ "stat": "damage", "modifier": { "mul": 0 } }),
            json!({ "stat": "damage", "modifier": { "mul": 0.5 } }),
        ),
        (
            json!({ "stat": "move_speed", "modifier": { "override": 60 } }),
            json!({ "stat": "move_speed", "modifier": { "override": 60 } }),
        ),
        (
            json!({ "added": { "damage.cold": [3, 5] }, "with": spell }),
            json!({ "added": { "damage.cold": [1.5, 2.5] }, "with": spell }),
        ),
        (
            json!({ "pen": { "damage.fire": 0.25 } }),
            json!({ "pen": { "damage.fire": 0.125 } }),
        ),
        (
            json!({ "convert": { "from": "damage.fire", "to": "damage.cold", "pct": 0.5 } }),
            json!({ "convert": { "from": "damage.fire", "to": "damage.cold", "pct": 0.25 } }),
        ),
        (
            json!({ "extra": { "from": "damage.fire", "to": "damage.cold", "pct": 0.25 } }),
            json!({ "extra": { "from": "damage.fire", "to": "damage.cold", "pct": 0.125 } }),
        ),
        (
            json!({ "resist": "damage.fire", "modifier": { "add": -0.5 }, "floor": { "add": -0.25 } }),
            json!({ "resist": "damage.fire", "modifier": { "add": -0.25 }, "floor": { "add": -0.125 } }),
        ),
        (
            json!({ "resist": "damage.fire", "modifier": { "pct": 0.5 }, "floor": { "pct": 0.5 } }),
            json!({ "resist": "damage.fire", "modifier": { "pct": 0.25 }, "floor": { "pct": 0.25 } }),
        ),
        (
            json!({ "resist": "damage.fire", "modifier": { "mul": 0.5 }, "floor": { "mul": 2 } }),
            json!({ "resist": "damage.fire", "modifier": { "mul": 0.75 }, "floor": { "mul": 1.5 } }),
        ),
        (
            json!({ "resist": "damage.fire", "modifier": { "override": 0.5 }, "floor": { "override": 0.25 } }),
            json!({ "resist": "damage.fire", "modifier": { "override": 0.5 }, "floor": { "override": 0.25 } }),
        ),
    ] {
        let made = part_at(&mut world, &json!({ "implicit": [line] }), 0.5);
        let want = part_at(&mut world, &json!({ "implicit": [half] }), 1.0);
        assert_eq!(made.lines().len(), 1, "{line}");
        assert_eq!(
            made.lines(),
            want.lines(),
            "{line}: its number and its text"
        );
    }

    // A local line scales before it folds: fire (4 + 1) × 1.5 and
    // (8 + 2) × 1.5, a use time of 1 less a quarter, a crit chance of 0.25
    // and a half of 0.5.
    let rod = json!({
        "implicit": [
            { "added": { "damage.fire": [2, 4] }, "local": true },
            { "stat": "damage", "modifier": { "mul": 2 }, "local": true },
            { "stat": "use_time", "modifier": { "pct": -0.5 }, "local": true },
            { "stat": "crit_chance", "modifier": { "add": 0.5 }, "local": true }
        ],
        "weapon": { "damage": { "damage.fire": [4, 8] }, "use_time": 1, "crit_chance": 0.25 }
    });
    let block = part_at(&mut world, &rod, 0.5).block().cloned().unwrap();
    assert_eq!(
        block.damage().collect::<Vec<_>>(),
        [("damage.fire", [7.5, 15.0])]
    );
    assert_eq!((block.use_time(), block.crit_chance()), (0.75, 0.5));

    // Rolled lines after they resolve, the implicit one with them.
    wand_data(&mut world);
    let wand = item(wand_json()).unwrap();
    let half = lines_of(&built(&world, &wand.clone().with_condition(0.5)).unwrap());
    let want = [
        Modifier::Pct(0.04),
        Modifier::Pct(0.11),
        Modifier::Pct(0.055),
        Modifier::Pct(0.13),
        Modifier::Add(-0.095),
    ];
    assert_eq!(half.len(), want.len(), "{half:?}");
    for ((name, modifier, _), want) in half.iter().zip(want) {
        assert!(close(*modifier, want), "{name}: {modifier:?} for {want:?}");
    }
    assert_eq!(
        built(&world, &wand.clone().with_condition(1.0)),
        built(&world, &wand),
        "whole, as one never asked"
    );
}

#[test]
fn an_item_at_condition_0_gives_no_line_and_its_bases_block() {
    let mut world = rig();
    wand_data(&mut world);
    // The implicit line, `searing`'s, and `honed`'s local one.
    let wand = Item::new("ashwood_wand")
        .with_level(30)
        .with_affix(RolledAffix::new("honed", 2, [4.0, 7.0]))
        .with_affix(RolledAffix::new("searing", 2, [20.0]));
    let at = |c: f32| built(&world, &wand.clone().with_condition(c)).unwrap();
    let gone = at(0.0);
    assert_eq!(gone.lines(), [], "its implicit line with the rest");
    let own: WeaponBlock = serde_json::from_value(
        json!({ "damage": { "damage.fire": [3, 7] }, "use_time": 0.8, "crit_chance": 0.07 }),
    )
    .unwrap();
    assert_eq!(gone.block(), Some(&own), "the base's, no cold part of 0");
    assert_eq!(
        (gone.name(), gone.rarity(), gone.known()),
        (at(1.0).name(), "normal", true)
    );
    // Just above it each line stands, however little it gives.
    let last = at(0.001);
    assert_eq!(last.lines().len(), 2);
    assert_eq!(last.block().unwrap().damage().count(), 2);
}

#[test]
fn a_count_line_rounds_away_from_0_and_never_past_its_value() {
    let mut world = rig();
    let mut at = |stat: &str, modifier: Value, c: f32| -> Modifier {
        let line = json!({ "stat": stat, "modifier": modifier });
        let made = part_at(&mut world, &json!({ "implicit": [line] }), c);
        made.lines()[0].as_stat().unwrap().1.modifier()
    };
    for stat in ["projectile_count", "pierce", "repeats", "chain", "fork"] {
        for (whole, c, want) in [
            (1.0, 0.9, 1.0),
            (1.0, 0.01, 1.0),
            (3.0, 0.5, 2.0),
            (2.0, 0.5, 1.0),
            // A third, a tenth and seven tenths are not whole in an `f32`:
            // a hair over is no more than the number it means.
            (3.0, 1.0 / 3.0, 1.0),
            (3.0, 2.0 / 3.0, 2.0),
            (10.0, 0.1, 1.0),
            (10.0, 0.7, 7.0),
            (-1.0, 0.5, -1.0),
            (-3.0, 0.5, -2.0),
            // Two halves make a whole, so a half stays one.
            (0.5, 0.5, 0.5),
            (2.5, 0.5, 2.0),
            (2.5, 0.9, 2.5),
        ] {
            assert_eq!(
                at(stat, json!({ "add": whole }), c),
                Modifier::Add(want),
                "{stat} {whole} at {c}"
            );
        }
    }
    assert_eq!(
        at("projectile_count", json!({ "pct": 0.5 }), 0.5),
        Modifier::Pct(0.25),
        "its `add` alone rounds"
    );
    assert_eq!(
        at("projectile_count", json!({ "mul": 2 }), 0.5),
        Modifier::Mul(1.5)
    );
    assert_eq!(
        at("max_health", json!({ "add": 1 }), 0.5),
        Modifier::Add(0.5),
        "no count"
    );
}

#[test]
fn a_lines_own_text_shows_its_scaled_number() {
    let mut world = rig();
    wand_data(&mut world);
    let mut text = |line: &Value, values: &[f32], c: f32| -> String {
        let ranges: Vec<[f32; 2]> = values.iter().map(|&v| [v, v]).collect();
        let worded = affix(json!({
            "kind": "prefix", "group": "worded",
            "tiers": [{ "level": 1, "weight": 1, "values": ranges }], "lines": [line]
        }))
        .unwrap_or_else(|e| panic!("{line}: {e}"));
        world
            .resource_mut::<DataRegistry>()
            .insert("worded", worded);
        let ring = Item::new("iron_band")
            .with_affix(RolledAffix::new("worded", 1, values.iter().copied()))
            .with_condition(c);
        let made = built(&world, &ring).unwrap();
        assert_eq!(made.lines().len(), 1, "{line}");
        made.lines()[0].text().to_owned()
    };
    for (line, values, whole, half) in [
        // In the value's own units, whatever its line's `times`.
        (
            json!({ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } },
                    "text": "+{0}% damage and 9 sparks" }),
            &[22.0][..],
            "+22% damage and 9 sparks",
            "+11% damage and 9 sparks",
        ),
        (
            json!({ "resist": "damage.fire", "modifier": { "add": { "value": 0, "times": -0.01 } },
                    "text": "{0}% less fire" }),
            &[19.0],
            "19% less fire",
            "9.5% less fire",
        ),
        // A `mul` goes half its way to 1.
        (
            json!({ "stat": "damage", "modifier": { "mul": { "value": 0 } }, "text": "damage x{0}" }),
            &[1.5],
            "damage x1.5",
            "damage x1.25",
        ),
        (
            json!({ "stat": "damage", "modifier": { "mul": { "value": 0, "times": 0.01 } },
                    "text": "{0}% of its damage" }),
            &[150.0],
            "150% of its damage",
            "125% of its damage",
        ),
        // A count is the whole number it gives.
        (
            json!({ "stat": "projectile_count", "modifier": { "add": { "value": 0 } },
                    "text": "fires {0} more" }),
            &[3.0],
            "fires 3 more",
            "fires 2 more",
        ),
        // An `override` stands whole.
        (
            json!({ "stat": "move_speed", "modifier": { "override": { "value": 0 } },
                    "text": "walks at {0}" }),
            &[60.0],
            "walks at 60",
            "walks at 60",
        ),
        // A value read at `times` 0, and one no amount reads, scale alone.
        (
            json!({ "stat": "damage", "modifier": { "add": { "value": 0, "times": 0 } },
                    "text": "hums at {0}" }),
            &[8.0],
            "hums at 8",
            "hums at 4",
        ),
        (
            json!({ "stat": "damage", "modifier": { "add": { "value": 0 } }, "text": "+{0}, mark {1}" }),
            &[4.0, 6.0],
            "+4, mark 6",
            "+2, mark 3",
        ),
        // One two amounts read shows the first's: the factor's, whose
        // `mul` goes to 0.75 where the floor's `add` goes to 0.25.
        (
            json!({ "resist": "damage.fire", "modifier": { "mul": { "value": 0 } },
                    "floor": { "add": { "value": 0 } }, "text": "fire x{0}" }),
            &[0.5],
            "fire x0.5",
            "fire x0.75",
        ),
    ] {
        assert_eq!(text(&line, values, 1.0), whole);
        assert_eq!(text(&line, values, 0.5), half);
    }
    // A generic text reads the scaled line.
    let plain = json!({ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } } });
    assert_eq!(text(&plain, &[22.0], 0.5), "+11% damage");
}

#[test]
fn condition_round_trips_refuses_out_of_range_and_parts_stacks() {
    let worn = Item::new("iron_band").with_condition(0.4);
    assert_eq!(worn.condition(), 0.4);
    let text = serde_json::to_string(&worn).unwrap();
    assert!(text.contains(r#""condition":0.4"#), "{text}");
    assert_eq!(serde_json::from_str::<Item>(&text).unwrap(), worn);
    let broken = Item::new("iron_band").with_condition(0.0);
    let written = serde_json::to_value(&broken).unwrap();
    assert_eq!(written["condition"], json!(0.0));
    assert_eq!(item(written).unwrap(), broken);

    // Whole is the default, unwritten.
    let whole = Item::new("iron_band");
    assert_eq!(whole.condition(), 1.0);
    assert_eq!(worn.with_condition(1.0), whole);
    assert!(
        serde_json::to_value(&whole)
            .unwrap()
            .get("condition")
            .is_none()
    );
    assert_eq!(
        item(json!({ "base": "iron_band", "condition": 1 })).unwrap(),
        whole
    );
    for (bad, why) in [
        (json!(-0.1), "condition: 0 to 1 (got -0.1)"),
        (json!(1.5), "condition: 0 to 1 (got 1.5)"),
        (json!("half"), "invalid type"),
        (json!(null), "invalid type"),
    ] {
        let error = item(json!({ "base": "iron_band", "condition": bad })).unwrap_err();
        assert!(error.contains(why), "{bad}: {error}");
    }

    let flask = Item::new("oil_flask");
    let half = flask.clone().with_condition(0.5);
    assert!(!flask.stacks_with(&half) && !half.stacks_with(&flask));
    assert!(half.stacks_with(&half.clone().with_count(4)));
    assert!(!half.stacks_with(&flask.clone().with_condition(0.25)));
    // Beside data, each kept where the other is set or goes.
    let both = half.with_data("label", "night");
    assert_eq!(
        (both.condition(), both.data("label")),
        (0.5, Some(&json!("night")))
    );
    let mended = both.clone().with_condition(1.0);
    assert_eq!(
        (mended.condition(), mended.data("label")),
        (1.0, Some(&json!("night")))
    );
    let mut bare = both;
    bare.set_data("label", None).unwrap();
    assert_eq!(bare, flask.with_condition(0.5));
}

#[test]
#[should_panic(expected = "Item::with_condition: 0 to 1 (got 1.5)")]
fn a_condition_past_whole_panics() {
    let _ = Item::new("iron_band").with_condition(1.5);
}

/// A started clock at world time `ms`.
fn clock_at(ms: u64) -> crate::sim::SimClock {
    serde_json::from_value(json!({ "now": ms, "started": true })).unwrap()
}

/// A world hour in world milliseconds.
const HOUR: u64 = 3_600_000;

#[test]
fn made_round_trips_and_is_not_written_at_0() {
    let bread = Item::new("bread").with_count(2).with_made(1_441);
    let written = serde_json::to_value(&bread).unwrap();
    assert_eq!(written["made"], json!(1_441));
    assert_eq!(item(written).unwrap(), bread);
    let never = serde_json::to_value(Item::new("bread")).unwrap();
    assert!(never.get("made").is_none(), "{never}");
    assert_eq!(
        item(json!({ "base": "bread", "made": 0 })).unwrap().made(),
        0
    );
}

#[test]
fn a_fixture_item_reads_as_before() {
    // The ARPG design's wand and a stack as a save wrote them before `made`.
    for value in [
        json!({ "uid": 9137, "base": "ashwood_wand", "level": 42, "rarity": "rare", "seed": "0x9e3779b97f4a7c15",
            "affixes": [{ "id": "searing", "tier": 2, "values": [22.0] }], "name": ["Ember", "Coil"] }),
        json!({ "uid": 4, "base": "oil_flask", "level": 1, "rarity": "normal", "seed": "0x0", "affixes": [], "count": 3 }),
    ] {
        let read = item(value.clone()).unwrap();
        assert_eq!(read.made(), 0);
        assert_eq!(serde_json::to_value(&read).unwrap(), value);
    }
}

#[test]
fn freshness_falls_in_closed_form_from_made_to_its_hours() {
    let mut world = World::new();
    let mut data = DataRegistry::new();
    data.register::<ItemBase>("item_bases");
    data.insert(
        "bread",
        base(json!({ "name": "Bread", "icon": "bread", "spoils": { "hours": 72 } })).unwrap(),
    );
    data.insert(
        "stone",
        base(json!({ "name": "Stone", "icon": "stone" })).unwrap(),
    );
    world.insert_resource(data);
    // Made at 06:00, world minute 360.
    let bread = Item::new("bread").with_made(361);
    assert_eq!(freshness(&world, &bread), Some(1.0), "no clock, no age");
    for (hours, fresh) in [
        (0, 1.0),
        (18, 0.75),
        (36, 0.5),
        (54, 0.25),
        (72, 0.0),
        (100, 0.0),
    ] {
        world.insert_resource(clock_at((6 + hours) * HOUR));
        assert_eq!(freshness(&world, &bread), Some(fresh), "{hours} h");
    }
    assert_eq!(
        freshness(&world, &Item::new("bread")),
        Some(1.0),
        "never stamped"
    );
    assert_eq!(freshness(&world, &Item::new("stone").with_made(361)), None);
    assert_eq!(freshness(&world, &Item::new("unknown")), None);
}

#[test]
fn spoils_hold_their_hours_falling_stages_and_a_use() {
    let eat = json!([{ "counter": { "name": "ate", "add": 1 } }]);
    let bread = |spoils: Value| {
        base(json!({ "name": "Bread", "icon": "bread", "use": eat.clone(), "spoils": spoils }))
    };
    let stage = |below: f32| json!({ "below": below, "use": eat.clone() });
    let fine = bread(json!({ "hours": 72, "stages": [stage(0.5), stage(0.2)] })).unwrap();
    assert_eq!(fine.spoils().unwrap().hours(), 72.0);
    for (spoils, why) in [
        (json!({ "hours": 0 }), "hours"),
        (json!({ "hours": -1 }), "hours"),
        (json!({ "hours": 72, "stages": [stage(0.0)] }), "below"),
        (json!({ "hours": 72, "stages": [stage(1.5)] }), "below"),
        (
            json!({ "hours": 72, "stages": [stage(0.2), stage(0.5)] }),
            "lower than the stage before it",
        ),
        (
            json!({ "hours": 72, "stages": [stage(0.5), stage(0.5)] }),
            "lower than the stage before it",
        ),
        (
            json!({ "hours": 72, "stages": [{ "below": 0.5, "use": [] }] }),
            "use",
        ),
        (
            json!({ "hours": 72, "stages": [stage(0.9), stage(0.7), stage(0.5), stage(0.3), stage(0.1)] }),
            "at most 4",
        ),
    ] {
        let error = bread(spoils.clone()).unwrap_err();
        assert!(error.contains(why), "{spoils}: {error}");
    }
    let unused = base(json!({ "name": "Bread", "icon": "bread", "spoils": { "hours": 72, "stages": [stage(0.5)] } }))
        .unwrap_err();
    assert!(unused.contains("no `use`"), "{unused}");
    assert!(base(json!({ "name": "Bread", "icon": "bread", "spoils": { "hours": 72 } })).is_ok());
}

// Redo 8.7's second plan, Step 1: drops, affix names and the two rule lines.

#[test]
fn a_base_takes_a_drop_level_and_a_weight() {
    let wand =
        base(json!({ "name": "Wand", "icon": "wand", "drop_level": 12, "weight": 100 })).unwrap();
    assert_eq!((wand.drop_level(), wand.weight()), (12, 100.0));
    let back = serde_json::to_value(&wand).unwrap();
    assert_eq!(
        (&back["drop_level"], &back["weight"]),
        (&json!(12), &json!(100.0))
    );
    assert_eq!(serde_json::from_value::<ItemBase>(back).unwrap(), wand);
    // Unsaid: it drops from level 1 and is never drawn.
    let stone = base(json!({ "name": "Stone", "icon": "stone" })).unwrap();
    assert_eq!((stone.drop_level(), stone.weight()), (1, 0.0));
    for (bad, says) in [
        (json!({ "drop_level": 0 }), "drop_level: 1 to 100"),
        (json!({ "drop_level": 101 }), "drop_level: 1 to 100"),
        (json!({ "weight": -1 }), "must be finite and >= 0"),
    ] {
        let mut value = json!({ "name": "Wand", "icon": "wand" });
        for (key, field) in bad.as_object().unwrap() {
            value[key] = field.clone();
        }
        let error = base(value).unwrap_err();
        assert!(error.contains(says), "{bad}: {error}");
    }
}

/// A rule line's from, to and share.
type Rule = (String, String, f32);

/// `id`'s affix as the data holds it, named `name`.
fn named(world: &World, id: &str, name: &str) -> Affix {
    let mut value =
        serde_json::to_value(world.resource::<DataRegistry>().get::<Affix>(id).unwrap()).unwrap();
    value["name"] = json!(name);
    affix(value).unwrap()
}

#[test]
fn named_affixes_name_a_magic_item_around_its_base() {
    let mut world = rig();
    wand_data(&mut world);
    let name = |world: &World, item: &Item| built(world, item).unwrap().name().to_owned();
    let searing = RolledAffix::new("searing", 2, [22.0]);
    let warded = RolledAffix::new("warded_fire", 3, [19.0]);
    let magic = Item::new("ashwood_wand")
        .with_level(42)
        .with_rarity("magic")
        .with_affix(searing.clone())
        .with_affix(warded.clone());
    // Nameless affixes: the base's name, as before.
    assert_eq!(name(&world, &magic), "Ashwood Wand");

    let renamed = [
        ("searing", "Searing"),
        ("spellwoven", "Arcane"),
        ("warded_fire", "of Warding"),
        ("quickened", "of Haste"),
    ]
    .map(|(id, word)| (id, named(&world, id, word)));
    let back = serde_json::to_value(&renamed[0].1).unwrap();
    assert_eq!(back["name"], json!("Searing"));
    assert_eq!(serde_json::from_value::<Affix>(back).unwrap(), renamed[0].1);
    assert_eq!(renamed[2].1.name(), Some("of Warding"));
    for (id, affix) in renamed {
        world.resource_mut::<DataRegistry>().insert(id, affix);
    }
    assert_eq!(name(&world, &magic), "Searing Ashwood Wand of Warding");
    // The first named of each kind, whatever follows.
    let four = Item::new("ashwood_wand")
        .with_level(42)
        .with_affix(RolledAffix::new("spellwoven", 2, [26.0]))
        .with_affix(RolledAffix::new("quickened", 2, [11.0]))
        .with_affix(searing.clone())
        .with_affix(warded.clone());
    assert_eq!(name(&world, &four), "Arcane Ashwood Wand of Haste");
    // A suffix alone, and a gone affix naming nothing.
    let suffixed = Item::new("ashwood_wand")
        .with_level(42)
        .with_affix(RolledAffix::new("gone", 1, [1.0]))
        .with_affix(warded);
    assert_eq!(name(&world, &suffixed), "Ashwood Wand of Warding");
    // The item's own words win.
    let rare = magic.clone().with_name(["Ember", "Coil"]);
    assert_eq!(name(&world, &rare), "Ember Coil");
    // A name is 1 to 32 bytes with no space at its ends.
    for bad in [json!(""), json!(" Searing"), json!("x".repeat(33))] {
        let mut value = serde_json::to_value(
            world
                .resource::<DataRegistry>()
                .get::<Affix>("searing")
                .unwrap(),
        )
        .unwrap();
        value["name"] = bad.clone();
        let error = affix(value).unwrap_err();
        assert!(error.contains("name: 1 to 32 bytes"), "{bad}: {error}");
    }
}

#[test]
fn item_lines_convert_and_add_extra_damage() {
    let mut world = rig();
    wand_data(&mut world);
    let rime = affix(json!({
        "kind": "suffix", "group": "rime", "tiers": [tier(1, 1.0, [15.0, 20.0])],
        "lines": [
            { "extra": { "from": "damage.cold", "to": "damage.fire", "pct": { "value": 0, "times": 0.01 } } },
            { "convert": { "from": "damage.fire", "to": "damage.cold", "pct": 0.25 }, "with": { "all": ["skill.spell"] } }
        ]
    }))
    .unwrap();
    let back = serde_json::to_value(&rime).unwrap();
    let extra = &back["lines"][0]["extra"];
    assert_eq!(
        (&extra["from"], &extra["to"], &extra["pct"]["value"]),
        (&json!("damage.cold"), &json!("damage.fire"), &json!(0))
    );
    assert_eq!(serde_json::from_value::<Affix>(back).unwrap(), rime);
    assert_eq!(crate::items::affix::check_affix(&rime, &world), Ok(()));
    world.resource_mut::<DataRegistry>().insert("rime", rime);
    let ring = Item::new("iron_band").with_affix(RolledAffix::new("rime", 1, [18.0]));
    let made = built(&world, &ring).unwrap();
    let rules: Vec<(String, Option<Rule>, Option<Rule>)> = made
        .lines()
        .iter()
        .map(|line| {
            let skill = line.as_skill_line().unwrap();
            let own = |(from, to, pct): (&str, &str, f32)| (from.to_owned(), to.to_owned(), pct);
            (
                line.text().to_owned(),
                skill.as_extra().map(own),
                skill.as_convert().map(own),
            )
        })
        .collect();
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].0, "adds 18% of damage.cold as damage.fire");
    let (from, to, pct) = rules[0].1.clone().unwrap();
    assert_eq!((from.as_str(), to.as_str()), ("damage.cold", "damage.fire"));
    assert!((pct - 0.18).abs() < 1e-6, "{pct}");
    assert_eq!(
        rules[1],
        (
            "converts 25% of damage.fire to damage.cold with skill.spell".to_owned(),
            None,
            Some(("damage.fire".to_owned(), "damage.cold".to_owned(), 0.25))
        )
    );
    // A rolled share past 1 builds to nothing, warned.
    let past = Item::new("iron_band").with_affix(RolledAffix::new("rime", 1, [150.0]));
    assert_eq!(built(&world, &past).unwrap().lines().len(), 1);

    // Refused: local, waiting for the hit, one type, a written share past
    // 1, two forms; and at load, an unknown type.
    let line = |value: Value| {
        serde_json::from_value::<crate::items::base::ItemLine>(value).map_err(|e| e.to_string())
    };
    let rule = json!({ "from": "damage.cold", "to": "damage.fire", "pct": 0.5 });
    for (bad, says) in [
        (json!({ "extra": rule, "local": true }), "never local"),
        (
            json!({ "convert": rule, "against": { "all": ["team.player"] } }),
            "may not wait for the hit",
        ),
        (
            json!({ "extra": { "from": "damage.cold", "to": "damage.cold", "pct": 0.5 } }),
            "extra: to: must differ",
        ),
        (
            json!({ "convert": { "from": "damage.cold", "to": "damage.fire", "pct": 1.5 } }),
            "convert: pct: must be in [0, 1]",
        ),
        (
            json!({ "convert": rule, "extra": rule }),
            "a line is one of",
        ),
        (
            json!({ "extra": { "from": "damage.cold", "to": "damage.fire" } }),
            "pct",
        ),
    ] {
        let error = line(bad.clone()).unwrap_err();
        assert!(error.contains(says), "{bad}: {error}");
    }
    let void = line(json!({ "extra": { "from": "damage.cold", "to": "damage.void", "pct": 0.5 } }))
        .unwrap();
    let missing = void.check_in(&world, "lines.0").unwrap_err();
    assert_eq!(missing.field, "lines.0.extra.to");
    // An affix whose tier rolls a share past 1 is refused at its parse.
    let wide = affix(json!({
        "kind": "suffix", "group": "rime",
        "tiers": [tier(1, 1.0, [15.0, 20.0]), tier(5, 1.0, [15.0, 150.0])],
        "lines": [{ "extra": { "from": "damage.cold", "to": "damage.fire", "pct": { "value": 0, "times": 0.01 } } }]
    }))
    .unwrap_err();
    assert!(
        wide.contains("lines.0: tiers.1 rolls its `pct` from") && wide.contains("to 1.5; a share"),
        "{wide}"
    );
}

// Redo 8.7's second plan, Step 2: representable tiers.

#[test]
fn a_tier_whose_positions_f32_cannot_hold_is_refused() {
    let tier = |value: Value| {
        serde_json::from_value::<crate::items::affix::AffixTier>(value).map_err(|e| e.to_string())
    };
    // [1000, 1001] on a step of 0.01: its third value stores as
    // 1000.0200195, 2.002 steps past its least.
    let error = tier(json!({ "level": 1, "weight": 1, "values": [[1000, 1001]], "step": 0.01 }))
        .unwrap_err();
    assert!(
        error.contains(
            "values.0: [1000, 1001] on a step of 0.01: its value 2 stores as 1000.02, off its step"
        ),
        "{error}"
    );
    // 10,001 values are refused, 10,000 held.
    let error = tier(json!({ "level": 1, "weight": 1, "values": [[0, 10000]] })).unwrap_err();
    assert!(error.contains("rolls 10001 values, past 10000"), "{error}");
    assert!(tier(json!({ "level": 1, "weight": 1, "values": [[1, 10000]] })).is_ok());
    // A range too wide to count saturates and is refused.
    let error = tier(json!({ "level": 1, "weight": 1, "values": [[0, 3.0e38]], "step": 1e-30 }))
        .unwrap_err();
    assert!(error.contains("past 10000"), "{error}");
    // The affix that holds such a tier is refused at its parse.
    let error = affix(json!({
        "kind": "prefix", "group": "g",
        "tiers": [{ "level": 1, "weight": 1, "values": [[1000, 1001]], "step": 0.01 }],
        "lines": [pct_line("damage", "damage.fire")]
    }))
    .unwrap_err();
    assert!(error.contains("its value 2 stores as"), "{error}");
}

// Redo 8.7's second plan, Step 3: uniques (§2.5).

/// [`rig`] with item generation's kinds, the wand data, and two uniques:
/// §2.5's Cinderwake Band on the iron band, on the rig's names, and an
/// Ashen Spire on the wand, whose local line folds into its block.
fn unique_rig() -> World {
    let mut world = rig();
    let mut schedule = Schedule::new();
    tungsten_core::Plugin::build(&crate::build::ItemGenPlugin, &mut schedule, &mut world);
    wand_data(&mut world);
    let unique = |value: Value| serde_json::from_value::<Unique>(value).unwrap();
    let band = unique(json!({
        "base": "iron_band", "name": "Cinderwake Band", "level": 30, "weight": 10, "values": [[15, 20]],
        "lines": [
            { "stat": "damage", "modifier": { "pct": 0.1 }, "with": { "all": ["skill.spell"] } },
            { "extra": { "from": "damage.cold", "to": "damage.fire", "pct": { "value": 0, "times": 0.01 } } },
            { "resist": "damage.cold", "modifier": { "add": 0.1 } }
        ]
    }));
    let spire = unique(json!({
        "base": "ashwood_wand", "name": "Ashen Spire", "level": 1, "weight": 1, "values": [[40, 60]],
        "lines": [{ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } }, "local": true }]
    }));
    let data = world.resource_mut::<DataRegistry>();
    data.insert("cinderwake_band", band);
    data.insert("ashen_spire", spire);
    world
}

/// §2.5's band at 51, its value 18.
fn band_json() -> Value {
    json!({ "uid": 9140, "base": "iron_band", "unique": "cinderwake_band", "level": 51, "rarity": "unique",
        "seed": "0x51", "values": [18] })
}

#[test]
fn a_unique_instance_round_trips_its_form() {
    let band = item(band_json()).unwrap();
    assert_eq!(band.unique(), Some(("cinderwake_band", &[18.0][..])));
    assert!(band.affixes().is_empty(), "a unique holds no affixes");
    assert_eq!(
        (
            band.uid(),
            band.base(),
            band.level(),
            band.rarity(),
            band.seed()
        ),
        (9140, "iron_band", 51, "unique", 0x51)
    );
    let written = serde_json::to_value(&band).unwrap();
    assert_eq!(
        written,
        json!({ "uid": 9140, "base": "iron_band", "level": 51, "rarity": "unique", "seed": "0x51",
            "unique": "cinderwake_band", "values": [18.0] })
    );
    assert_eq!(item(written).unwrap(), band);
    let mut built_by_hand = Item::new("iron_band")
        .with_level(51)
        .with_rarity("unique")
        .with_seed(0x51)
        .with_unique("cinderwake_band", [18.0]);
    built_by_hand.set_uid(9140);
    assert_eq!(built_by_hand, band);
    // An item that is no unique writes neither field, and its affixes as
    // before.
    let plain = serde_json::to_value(Item::new("iron_band")).unwrap();
    assert!(plain.get("unique").is_none() && plain.get("values").is_none());
    assert_eq!(plain["affixes"], json!([]));
    assert_eq!(item(wand_json()).unwrap().unique(), None);
    // The load checks it: the unique known, its base the item's, its level
    // at least the unique's, one value a range on its step.
    let world = unique_rig();
    check_item(&world, "item", &band).unwrap();
    let with = |field: &str, value: Value| {
        let mut band = band_json();
        band[field] = value;
        item(band).unwrap()
    };
    for (broken, field, id) in [
        (
            with("unique", json!("ashen_crown")),
            "item.unique",
            "ashen_crown",
        ),
        (
            with("base", json!("ashwood_wand")),
            "item.base",
            "ashwood_wand",
        ),
        (with("level", json!(29)), "item.level", "29"),
        (with("values", json!([18, 19])), "item.values", "2"),
        (with("values", json!([21])), "item.values.0", "21"),
        (with("values", json!([18.5])), "item.values.0", "18.5"),
    ] {
        let missing = check_item(&world, "item", &broken).unwrap_err();
        assert_eq!(
            (missing.field.as_str(), missing.id.as_str()),
            (field, id),
            "{broken:?}"
        );
    }
    // A World without item generation's plugin refuses it, naming the
    // plugin.
    let mut bare = rig();
    wand_data(&mut bare);
    let missing = check_item(&bare, "item", &band).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.kind, missing.id.as_str()),
        (
            "item.unique",
            "kind of ItemGenPlugin (BuildPlugins::set)",
            "uniques"
        )
    );
}

#[test]
fn a_unique_builds_its_name_and_lines() {
    let world = unique_rig();
    let band = item(band_json()).unwrap();
    let made = built(&world, &band).unwrap();
    assert_eq!(
        (made.name(), made.rarity(), made.known()),
        ("Cinderwake Band", "unique", true)
    );
    let texts: Vec<&str> = made.lines().iter().map(BuiltLine::text).collect();
    assert_eq!(texts.len(), 3, "{texts:?}");
    let (stat, line) = made.lines()[0].as_stat().unwrap();
    assert_eq!(stat, "damage");
    assert!(close(line.modifier(), Modifier::Pct(0.1)));
    // The extra reads its value: 18 at 0.01, 18 % of cold as fire.
    let extra = serde_json::to_value(made.lines()[1].as_skill_line().unwrap()).unwrap();
    assert_eq!(
        (&extra["extra"]["from"], &extra["extra"]["to"]),
        (&json!("damage.cold"), &json!("damage.fire")),
        "{extra}"
    );
    assert!(
        (extra["extra"]["pct"].as_f64().unwrap() - 0.18).abs() < 1e-6,
        "{extra}"
    );
    let (tag, line, _) = made.lines()[2].as_resist().unwrap();
    assert_eq!(tag, "damage.cold");
    assert!(close(line.unwrap().modifier(), Modifier::Add(0.1)));
    // Its own words still come first.
    let named = band.clone().with_name(["Ember", "Ring"]);
    assert_eq!(built(&world, &named).unwrap().name(), "Ember Ring");
    // The wand's unique: the base's implicit line, then its local line
    // folded into the block at its value, 50 %.
    let spire = Item::new("ashwood_wand").with_unique("ashen_spire", [50.0]);
    check_item(&world, "item", &spire).unwrap();
    let made = built(&world, &spire).unwrap();
    assert_eq!(made.name(), "Ashen Spire");
    assert_eq!(made.lines().len(), 1, "the implicit line alone");
    assert_eq!(
        made.block().unwrap().damage().collect::<Vec<_>>(),
        [("damage.fire", [4.5, 10.5])]
    );
}

#[test]
fn a_unique_refuses_affixes_beside_it() {
    let refused = |value: Value| item(value).unwrap_err();
    let error = refused(
        json!({ "base": "iron_band", "unique": "cinderwake_band", "values": [18],
        "affixes": [{ "id": "warded_fire", "tier": 1, "values": [8] }] }),
    );
    assert!(error.contains("affixes: a unique holds none"), "{error}");
    // An empty list beside it is nothing beside it.
    let empty = item(
        json!({ "base": "iron_band", "unique": "cinderwake_band", "values": [18], "affixes": [] }),
    );
    assert_eq!(
        empty.unwrap().unique(),
        Some(("cinderwake_band", &[18.0][..]))
    );
    for (broken, why) in [
        (
            json!({ "base": "iron_band", "values": [18] }),
            "values: an item's own values are a unique's",
        ),
        (
            json!({ "base": "iron_band", "unique": "", "values": [18] }),
            "unique: a `uniques` ID",
        ),
        (
            json!({ "base": "iron_band", "unique": "cinderwake_band", "values": [1, 2, 3, 4, 5] }),
            "values: at most 4",
        ),
    ] {
        let error = refused(broken.clone());
        assert!(error.contains(why), "{broken}: {error}");
    }
    // The builders refuse it too, either way round.
    let band = Item::new("iron_band").with_unique("cinderwake_band", [18.0]);
    let held = band.clone();
    assert!(
        std::panic::catch_unwind(move || held.with_affix(RolledAffix::new(
            "warded_fire",
            1,
            [8.0]
        )))
        .is_err()
    );
    let affixed = Item::new("iron_band").with_affix(RolledAffix::new("warded_fire", 1, [8.0]));
    assert!(
        std::panic::catch_unwind(move || affixed.with_unique("cinderwake_band", [18.0])).is_err()
    );
    // A unique never stacks, not even with its twin.
    assert!(!band.stacks_with(&band.clone()));
    // A list is a list: `null` is refused, as before.
    let error = refused(json!({ "base": "iron_band", "affixes": null }));
    assert!(error.contains("invalid type: null"), "{error}");
}

// Redo 8.7's second plan, Step 8: a unique gone from the data.

#[test]
fn a_gone_unique_warns_once_and_shows_its_base() {
    let world = unique_rig();
    let mut saved = band_json();
    saved["unique"] = "ember_crown".into();
    let band = item(saved.clone()).unwrap();
    let before = world.resource::<ItemWarnings>().len();
    for _ in 0..3 {
        let made = built(&world, &band).unwrap();
        assert!(made.known(), "its base is known");
        assert_eq!(
            (made.name(), made.rarity()),
            ("Iron Band", "unique"),
            "its base's name"
        );
        assert!(
            made.lines().is_empty(),
            "its unique's lines left out, the band having none of its own"
        );
    }
    assert_eq!(
        world.resource::<ItemWarnings>().len(),
        before + 1,
        "warned once"
    );
    // Kept as saved: it writes back what it read.
    let written = serde_json::to_value(&band).unwrap();
    assert_eq!(written["unique"], "ember_crown");
    assert_eq!(written["values"], json!([18.0]));
    assert_eq!(item(written).unwrap(), band);
}

// The kit debug pass, slice B: an item line's load checks and the local fold.

#[test]
fn an_item_line_on_a_stat_spent_at_a_use_that_waits_for_the_hit_is_refused_at_load() {
    let world = rig();
    // The load: the parse, then the kind's check against the declared tags.
    let load = base(json!({
        "name": "Band", "icon": "band", "slot": "ring",
        "implicit": [{ "stat": "area", "modifier": { "pct": 0.2 }, "against": { "all": ["team.player"] } }]
    }))
    .and_then(|band| {
        crate::items::base::check_base(&band, &world)
            .map_err(|missing| format!("{}: {}", missing.field, missing.kind))
    });
    assert!(
        load.is_err(),
        "`area` is spent at a use and `against` waits for the hit, a line `Effect::with_line` panics on when the band is worn; the load took it"
    );
}

#[test]
fn a_local_damage_line_reaches_each_part_its_with_covers() {
    let mut world = rig();
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "elemental.fire": {}, "elemental.cold": {} })).unwrap();
    world.resource_mut::<DataRegistry>().insert("types", types);
    let rod = base(json!({
        "name": "Ember Rod", "icon": "rod",
        "implicit": [
            { "stat": "damage", "modifier": { "pct": 0.5 }, "with": { "any": ["elemental"] }, "local": true }
        ],
        "weapon": { "damage": { "elemental.fire": [2, 5] }, "use_time": 1 }
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("ember_rod", rod);
    let block = built(&world, &Item::new("ember_rod"))
        .unwrap()
        .block()
        .cloned()
        .unwrap();
    assert_eq!(
        block.damage().collect::<Vec<_>>(),
        [("elemental.fire", [3.0, 7.5])],
        "a part of type `elemental.fire` carries `elemental`, so the line's `with` passes it: (2, 5) × 1.5"
    );
}
