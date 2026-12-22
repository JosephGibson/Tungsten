use std::collections::BTreeSet;

use serde_json::{Value, json};
use tungsten_core::{DataRegistry, Schedule};

use super::*;
use crate::build::BuildPlugins;
use crate::items::affix::{AffixTier, range_positions};
use crate::items::inventory::{Inventory, ItemLedger, give_item, inventory};
use crate::items::item::{built, check_item, freshness};
use crate::{KitPlugins, Stats};

/// A World with the kit's and the build's plugins and §9.2's pool: the
/// wand, the ring, the six affixes and the four rarities of the `arpg`
/// fixtures.
fn pool_world() -> World {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    BuildPlugins::set().build(&mut schedule, &mut world);
    let data = world.resource_mut::<DataRegistry>();
    for (id, value) in [
        (
            "ashwood_wand",
            json!({ "name": "Ashwood Wand", "icon": "wand", "tags": ["item", "item.weapon", "item.wand", "item.one_hand"],
                "slot": "main_hand", "drop_level": 1, "weight": 100,
                "weapon": { "damage": { "elemental.fire": [3, 7] }, "use_time": 0.8, "crit_chance": 0.07 } }),
        ),
        (
            "iron_band",
            json!({ "name": "Iron Band", "icon": "ring", "tags": ["item", "item.ring"], "slot": "ring", "drop_level": 1, "weight": 100 }),
        ),
    ] {
        data.insert(id, serde_json::from_value::<ItemBase>(value).unwrap());
    }
    let pct =
        |stat: &str| json!({ "stat": stat, "modifier": { "pct": { "value": 0, "times": 0.01 } } });
    let tiers = |t: [(u32, u32, [u32; 2]); 3]| {
        t.map(
            |(level, weight, range)| json!({ "level": level, "weight": weight, "values": [range] }),
        )
    };
    for (id, value) in [
        (
            "keen",
            json!({ "kind": "suffix", "group": "crit_chance_pct", "weights": [{ "tag": "item.weapon", "weight": 600 }],
                "tiers": tiers([(1, 1000, [10, 19]), (30, 600, [20, 29]), (60, 300, [30, 39])]),
                "lines": [{ "stat": "crit_chance", "modifier": { "pct": { "value": 0, "times": 0.01 } }, "local": true }] }),
        ),
        (
            "quickened",
            json!({ "kind": "suffix", "group": "cast_speed_pct", "name": "of Quickening", "weights": [{ "tag": "item.wand", "weight": 800 }],
                "tiers": tiers([(1, 1000, [5, 9]), (25, 600, [10, 14]), (55, 300, [15, 19])]), "lines": [pct("use_speed")] }),
        ),
        (
            "searing",
            json!({ "kind": "prefix", "group": "fire_damage_pct", "name": "Searing",
                "weights": [{ "tag": "item.wand", "weight": 1000 }, { "tag": "item.ring", "weight": 500 }],
                "tiers": tiers([(1, 1000, [10, 16]), (20, 600, [17, 24]), (46, 300, [25, 32])]), "lines": [pct("damage")] }),
        ),
        (
            "spellwoven",
            json!({ "kind": "prefix", "group": "spell_damage_pct", "name": "Spellwoven", "weights": [{ "tag": "item.wand", "weight": 1000 }],
                "tiers": tiers([(1, 1000, [10, 19]), (24, 600, [20, 29]), (50, 300, [30, 39])]), "lines": [pct("damage")] }),
        ),
        (
            "warded_fire",
            json!({ "kind": "suffix", "group": "fire_resist", "name": "of Warding", "weights": [{ "tag": "item", "weight": 1000 }],
                "tiers": tiers([(1, 1000, [6, 11]), (18, 800, [12, 17]), (36, 500, [18, 23])]),
                "lines": [{ "resist": "elemental.fire", "modifier": { "add": { "value": 0, "times": -0.01 } } }] }),
        ),
        (
            "honed",
            json!({ "kind": "prefix", "group": "local_added_cold", "name": "Honed",
                "weights": [{ "tag": "item.wand", "weight": 0 }, { "tag": "item.weapon", "weight": 1000 }],
                "tiers": [{ "level": 1, "weight": 1000, "values": [[1, 2], [3, 5]] }],
                "lines": [{ "added": { "elemental.cold": [{ "value": 0 }, { "value": 1 }] }, "local": true }] }),
        ),
    ] {
        data.insert(id, serde_json::from_value::<Affix>(value).unwrap());
    }
    for (id, value) in [
        ("normal", json!({ "weight": 700 })),
        (
            "magic",
            json!({ "weight": 250, "counts": [[1, 60], [2, 40]], "prefixes": 1, "suffixes": 1 }),
        ),
        (
            "rare",
            json!({ "weight": 45, "counts": [[3, 40], [4, 30], [5, 20], [6, 10]], "prefixes": 3, "suffixes": 3,
                "names": [["Ember", "Gloom", "Ash"], ["Coil", "Brand", "Spire"]] }),
        ),
        (
            "unique",
            json!({ "weight": 5, "unique": true, "fallback": "rare" }),
        ),
    ] {
        data.insert(id, serde_json::from_value::<Rarity>(value).unwrap());
    }
    world
}

/// A rare wand's roll at 42, §9.2's.
fn rare_wand() -> ItemRoll {
    ItemRoll::new(42)
        .with_base("ashwood_wand")
        .with_rarity("rare")
}

/// The item `roll` rolls from `seed`, with no finder.
fn seeded(world: &World, roll: &ItemRoll, seed: u64) -> Item {
    rolled(world.resource::<DataRegistry>(), roll, seed, 1.0).unwrap()
}

#[test]
fn nine_twos_pool_weighs_4400_then_3400_2600_1600() {
    let world = pool_world();
    let data = world.resource::<DataRegistry>();
    let wand = data.get::<ItemBase>("ashwood_wand").unwrap();
    let mut taken = Taken::new(data.get::<Rarity>("rare").unwrap());
    let entries = |taken: &Taken| -> Vec<(String, usize, f64)> {
        pool(data, wand, 42, taken)
            .into_iter()
            .map(|entry| (entry.id.to_owned(), entry.tier + 1, entry.weight))
            .collect()
    };
    let total = |entries: &[(String, usize, f64)]| entries.iter().map(|entry| entry.2).sum::<f64>();
    // §2.4's table: `honed` out, its first matching entry 0; no tier
    // above 42.
    let want = [
        ("keen", 1, 375.0),
        ("keen", 2, 225.0),
        ("quickened", 1, 500.0),
        ("quickened", 2, 300.0),
        ("searing", 1, 625.0),
        ("searing", 2, 375.0),
        ("spellwoven", 1, 625.0),
        ("spellwoven", 2, 375.0),
        ("warded_fire", 1, 434.78),
        ("warded_fire", 2, 347.83),
        ("warded_fire", 3, 217.39),
    ];
    let first = entries(&taken);
    assert_eq!(first.len(), want.len(), "{first:?}");
    for ((id, tier, weight), (want_id, want_tier, want_weight)) in first.iter().zip(want) {
        assert_eq!((id.as_str(), *tier), (want_id, want_tier));
        assert!(
            (weight - want_weight).abs() <= 0.01,
            "{id} t{tier}: {weight} against {want_weight}"
        );
    }
    assert!((total(&first) - 4400.0).abs() < 1e-9, "{}", total(&first));
    // §9.2's draws: each takes its group and a slot of its kind.
    for (id, left) in [
        ("searing", 3400.0),
        ("quickened", 2600.0),
        ("spellwoven", 1600.0),
    ] {
        taken.take(data.get::<Affix>(id).unwrap());
        let now = entries(&taken);
        assert!(
            (total(&now) - left).abs() < 1e-9,
            "after {id}: {}",
            total(&now)
        );
        assert!(now.iter().all(|entry| entry.0 != id));
    }
    // A full kind takes none more of it: a magic's one prefix taken.
    let mut magic = Taken::new(data.get::<Rarity>("magic").unwrap());
    magic.take(data.get::<Affix>("searing").unwrap());
    let left = pool(data, wand, 42, &magic);
    assert!(!left.is_empty());
    assert!(
        left.iter()
            .all(|entry| entry.affix.kind() == AffixKind::Suffix)
    );
}

#[test]
fn values_land_on_their_steps_inside_their_ranges() {
    let world = pool_world();
    let data = world.resource::<DataRegistry>();
    // `searing` t2 [17, 24]: §9.2's 22 at `u` in [0.625, 0.75).
    let t2 = &data.get::<Affix>("searing").unwrap().tiers()[1];
    assert_eq!(range_positions(t2.values()[0], t2.step()), 8);
    for (u, value) in [
        (0.0, 17.0),
        (0.624, 21.0),
        (0.625, 22.0),
        (0.749, 22.0),
        (0.75, 23.0),
        (0.999, 24.0),
    ] {
        assert_eq!(t2.value_at(0, u), Some(value), "u {u}");
    }
    assert_eq!(t2.value_at(1, 0.5), None, "one range");
    let tier = |value: Value| serde_json::from_value::<AffixTier>(value).unwrap();
    // [0, 1] on a step of 0.6: 0 or 0.6, never past the range.
    let odd = tier(json!({ "level": 1, "weight": 1, "values": [[0, 1]], "step": 0.6 }));
    assert_eq!(range_positions(odd.values()[0], odd.step()), 2);
    assert_eq!(odd.value_at(0, 0.9), Some(0.6));
    let mut rng = KitRng::seeded(7);
    let mut seen = BTreeSet::new();
    for _ in 0..1_000 {
        let value = odd.value_at(0, rng.unit()).unwrap();
        assert!(value == 0.0 || value == 0.6, "{value}");
        seen.insert(value.to_bits());
    }
    assert_eq!(seen.len(), 2);
    // An offset range on a step of 0.2: 2.5, 2.7, 2.9 and 3.1, each held.
    let offset = tier(json!({ "level": 1, "weight": 1, "values": [[2.5, 3.1]], "step": 0.2 }));
    assert_eq!(range_positions(offset.values()[0], offset.step()), 4);
    let mut seen = BTreeSet::new();
    for _ in 0..1_000 {
        let value = offset.value_at(0, rng.unit()).unwrap();
        assert!(offset.holds(0, value), "{value}");
        seen.insert(value.to_bits());
    }
    let want: BTreeSet<u32> = [2.5_f32, 2.7, 2.9, 3.1].map(f32::to_bits).into();
    assert_eq!(seen, want);
}

#[test]
fn every_rolled_item_passes_the_item_check() {
    let mut world = pool_world();
    // A local affix weighted on every item: the ring, with no block, never
    // holds it.
    let edged: Affix = serde_json::from_value(json!({
        "kind": "prefix", "group": "local_edge", "weights": [{ "tag": "item", "weight": 1000 }],
        "tiers": [{ "level": 1, "weight": 1000, "values": [[1, 3]] }],
        "lines": [{ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } }, "local": true }]
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("edged", edged);
    let mut wand_edged = 0;
    for seed in 0..1_000_u64 {
        let level = 1 + u32::try_from(seed % 100).unwrap();
        for base in ["iron_band", "ashwood_wand"] {
            let item = seeded(&world, &ItemRoll::new(level).with_base(base), seed);
            assert_eq!(
                check_item(&world, "item", &item),
                Ok(()),
                "{seed} {base}: {item:?}"
            );
            let edged = item.affixes().iter().any(|affix| affix.id() == "edged");
            assert!(!(edged && base == "iron_band"), "{seed}: {item:?}");
            wand_edged += usize::from(edged);
        }
    }
    assert!(wand_edged > 0, "the wand holds it");
}

#[test]
fn a_roll_moves_the_world_stream_by_two_draws() {
    let mut world = pool_world();
    world.insert_resource(KitRng::seeded(99));
    let mut expected = KitRng::seeded(99);
    for (roll, rolls) in [
        (rare_wand(), true),
        (ItemRoll::new(42), true),
        (ItemRoll::new(42).with_base("no_such_base"), false),
        (
            ItemRoll::new(42).with_tags(TagFilter::new().all(["item.shield"])),
            false,
        ),
    ] {
        assert_eq!(roll_item(&mut world, &roll).is_some(), rolls, "{roll:?}");
        expected.next_u32();
        expected.next_u32();
        assert_eq!(world.resource::<KitRng>(), &expected, "{roll:?}");
    }
    // A World with no stream takes the default one's two draws.
    world.remove_resource::<KitRng>();
    assert!(roll_item(&mut world, &rare_wand()).is_some());
    assert_eq!(world.resource::<KitRng>().draws(), 2);
}

#[test]
fn a_seed_rolls_the_same_item_again() {
    let mut world = pool_world();
    world.insert_resource(KitRng::seeded(5));
    let first = roll_item(&mut world, &rare_wand()).unwrap();
    // Its saved seed rolls it again, uid aside.
    let mut again = seeded(&world, &rare_wand(), first.seed());
    assert_eq!(again.uid(), 0);
    again.set_uid(first.uid());
    assert_eq!(again, first);
    // And the stream reseeded rolls it again.
    world.insert_resource(KitRng::seeded(5));
    let mut second = roll_item(&mut world, &rare_wand()).unwrap();
    assert_eq!(second.uid(), first.uid() + 1);
    second.set_uid(first.uid());
    assert_eq!(second, first);
    // Another seed, another item.
    assert_ne!(seeded(&world, &rare_wand(), first.seed() ^ 1), again);
    // The roll's own fields: base, level, rarity and seed.
    assert_eq!(
        (first.base(), first.level(), first.rarity(), first.count()),
        ("ashwood_wand", 42, "rare", 1)
    );
    assert!((3..=6).contains(&first.affixes().len()), "{first:?}");
}

#[test]
fn the_finder_scales_every_rarity_but_the_plain_one() {
    let mut world = pool_world();
    let finder = world.spawn_with((Stats::new().with("rarity", 1.5),));
    let plain = world.spawn_with((Stats::new(),));
    assert_eq!(finder_factor(&world, Some(finder)), 1.5);
    assert_eq!(finder_factor(&world, Some(plain)), 1.0, "no stat");
    assert_eq!(finder_factor(&world, None), 1.0);
    let lowered = world.spawn_with((Stats::new().with("rarity", -2.0),));
    assert_eq!(finder_factor(&world, Some(lowered)), 0.0, "never below 0");
    let data = world.resource::<DataRegistry>();
    let weights: Vec<(&str, f64)> = rarity_weights(data, 1.5)
        .into_iter()
        .map(|(id, _, weight)| (id, weight))
        .collect();
    assert_eq!(
        weights,
        [
            ("magic", 375.0),
            ("normal", 700.0),
            ("rare", 67.5),
            ("unique", 7.5)
        ]
    );
    // At a factor of 0 every roll is plain.
    let any_wand = ItemRoll::new(42).with_base("ashwood_wand");
    for seed in 0..200 {
        let item = rolled(data, &any_wand, seed, 0.0).unwrap();
        assert_eq!((item.rarity(), item.affixes().len()), ("normal", 0));
    }
    // A finder's roll reads its factor.
    let roll = ItemRoll::new(42).with_finder(finder);
    assert!(roll_item(&mut world, &roll).is_some());
}

#[test]
fn a_roll_takes_its_uid_from_the_ledger() {
    let mut world = pool_world();
    world.remove_resource::<ItemLedger>();
    let first = roll_item(&mut world, &rare_wand()).unwrap();
    assert_eq!(first.uid(), 1, "a ledger inserted");
    assert_eq!(world.resource::<ItemLedger>().next_uid(), 2);
    let second = roll_item(&mut world, &rare_wand()).unwrap();
    assert_eq!(second.uid(), 2);
    // A failed roll takes none.
    assert!(roll_item(&mut world, &ItemRoll::new(1).with_base("no_such_base")).is_none());
    assert_eq!(world.resource::<ItemLedger>().next_uid(), 3);
}

#[test]
fn a_rolled_spoiling_item_ages_from_its_roll() {
    const HOUR: u64 = 3_600_000;
    let mut world = pool_world();
    let bread: ItemBase = serde_json::from_value(json!({
        "name": "Bread", "icon": "bread", "stack": 10, "spoils": { "hours": 72 }, "drop_level": 1, "weight": 1
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("bread", bread);
    let clock = |ms: u64| -> crate::sim::SimClock {
        serde_json::from_value(json!({ "now": ms, "started": true })).unwrap()
    };
    // 10:00:30, world minute 600.
    world.insert_resource(clock(10 * HOUR + 30_000));
    let loaf = roll_item(&mut world, &ItemRoll::new(1).with_base("bread")).unwrap();
    assert_eq!(loaf.made(), 601, "stamped at its roll");
    // Given straight to a bag later, it keeps its roll's stamp.
    world.insert_resource(clock(22 * HOUR));
    let pell = world.spawn_with((Inventory::new(1),));
    assert!(give_item(&mut world, pell, loaf).is_ok());
    let held = inventory(&world, pell).unwrap().cell(0).unwrap().clone();
    assert_eq!(held.made(), 601);
    // 36 hours after its roll: half fresh.
    world.insert_resource(clock(46 * HOUR));
    assert_eq!(freshness(&world, &held), Some(0.5));
    // A base that never spoils is never stamped.
    let wand = roll_item(&mut world, &rare_wand()).unwrap();
    assert_eq!(wand.made(), 0);
}

#[test]
fn a_rare_draws_a_word_from_each_list() {
    let world = pool_world();
    let (firsts, seconds) = (["Ember", "Gloom", "Ash"], ["Coil", "Brand", "Spire"]);
    let mut seen = BTreeSet::new();
    for seed in 0..100 {
        let rare = seeded(&world, &rare_wand(), seed);
        let words: Vec<&str> = rare.name_words().collect();
        assert_eq!(words.len(), 2, "{words:?}");
        assert!(
            firsts.contains(&words[0]) && seconds.contains(&words[1]),
            "{words:?}"
        );
        seen.extend(words.iter().map(|word| (*word).to_owned()));
        // A magic one saves no words: `built` names it.
        let magic = seeded(
            &world,
            &ItemRoll::new(42)
                .with_base("ashwood_wand")
                .with_rarity("magic"),
            seed,
        );
        assert_eq!(magic.name_words().count(), 0);
        assert!((1..=2).contains(&magic.affixes().len()), "{magic:?}");
    }
    assert_eq!(seen.len(), 6, "each word drawn: {seen:?}");
    // A unique rarity rolls its fallback until uniques land.
    let unique = seeded(
        &world,
        &ItemRoll::new(42)
            .with_base("ashwood_wand")
            .with_rarity("unique"),
        3,
    );
    assert_eq!(unique.rarity(), "rare");
    assert_eq!(unique.name_words().count(), 2);
}

// Redo 8.7's second plan, Step 3: a unique rarity's draw (§2.5).

#[test]
fn a_unique_rarity_draws_its_bases_unique_or_falls_back() {
    let mut world = pool_world();
    let unique = |value: Value| serde_json::from_value::<Unique>(value).unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert(
        "cinderwake_band",
        unique(json!({ "base": "iron_band", "name": "Cinderwake Band", "level": 30, "weight": 10, "values": [[15, 20]] })),
    );
    data.insert(
        "emberkeep",
        unique(
            json!({ "base": "iron_band", "name": "Emberkeep", "level": 60, "weight": 10,
            "values": [[1, 3], [0.5, 1.5]], "step": 0.5 }),
        ),
    );
    data.insert(
        "ashen_spire",
        unique(json!({ "base": "ashwood_wand", "name": "Ashen Spire", "level": 1, "weight": 0 })),
    );
    let band = |level: u32| {
        ItemRoll::new(level)
            .with_base("iron_band")
            .with_rarity("unique")
    };
    // At 51 the band's one unique at or below its level is Cinderwake's,
    // its value each of 15 to 20.
    let mut values = BTreeSet::new();
    for seed in 0..200 {
        let item = seeded(&world, &band(51), seed);
        let (id, rolled) = item.unique().unwrap();
        assert_eq!(
            (id, item.rarity(), item.level(), item.seed()),
            ("cinderwake_band", "unique", 51, seed)
        );
        assert!(item.affixes().is_empty() && item.name_words().next().is_none());
        assert!(rolled.len() == 1 && rolled[0].fract() == 0.0, "{rolled:?}");
        values.insert(rolled[0] as u32);
        check_item(&world, "item", &item).unwrap();
    }
    assert_eq!(values, (15..=20).collect());
    // At 60 Emberkeep draws too, by weight, its values on its half steps.
    let mut ids = BTreeSet::new();
    for seed in 0..200 {
        let item = seeded(&world, &band(60), seed);
        ids.insert(item.unique().unwrap().0.to_owned());
        check_item(&world, "item", &item).unwrap();
    }
    assert_eq!(
        ids,
        BTreeSet::from(["cinderwake_band".to_owned(), "emberkeep".to_owned()])
    );
    // Below 30 the band has none: the fallback rolls on from the count,
    // spending no draw on the uniques, so the rare its seed rolls.
    for seed in 0..50 {
        let low = seeded(&world, &band(29), seed);
        let rare = ItemRoll::new(29).with_base("iron_band").with_rarity("rare");
        assert_eq!(low, seeded(&world, &rare, seed), "seed {seed}");
        assert_eq!((low.unique(), low.rarity()), (None, "rare"));
    }
    // A unique of weight 0 never draws: the wand falls back.
    let wand = ItemRoll::new(42)
        .with_base("ashwood_wand")
        .with_rarity("unique");
    let item = seeded(&world, &wand, 7);
    assert_eq!((item.unique(), item.rarity()), (None, "rare"));
    // roll_item draws one too, with its uid and two draws of the stream.
    world.insert_resource(KitRng::seeded(5));
    let draws = world.resource::<KitRng>().draws();
    let rolled = roll_item(&mut world, &band(51)).unwrap();
    assert_eq!(world.resource::<KitRng>().draws() - draws, 2);
    assert_eq!(rolled.unique().unwrap().0, "cinderwake_band");
    assert_ne!(rolled.uid(), 0);
}

// Redo 8.7's second plan, Step 8: T5, a save's values outlive the table.

/// What a restored spawn takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// Each affix's tiers moved to ranges above any value §9.2's tiers hold,
/// as a game's data edited after a save.
fn edited(world: &mut World) {
    for id in ["keen", "quickened", "searing", "spellwoven", "warded_fire"] {
        let affix = world.resource::<DataRegistry>().get::<Affix>(id).unwrap();
        let mut value = serde_json::to_value(affix).unwrap();
        for (i, tier) in value["tiers"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .enumerate()
        {
            let low = 100 + 10 * i;
            tier["values"] = json!([[low, low + 5]]);
        }
        let affix: Affix = serde_json::from_value(value).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, affix);
    }
}

#[test]
fn an_edited_table_changes_no_saved_item() {
    use tungsten_core::save::{capture_world, name, restore_world};

    let mut world = pool_world();
    let keeper = world.spawn_with((Inventory::new(4),));
    name(&mut world, keeper, None, "keeper").unwrap();
    let wand = seeded(&world, &rare_wand(), 7);
    give_item(&mut world, keeper, wand).unwrap();
    let held = inventory(&world, keeper).unwrap().cell(0).unwrap().clone();
    assert!(!held.affixes().is_empty());
    let lines = |world: &World, item: &Item| -> Vec<String> {
        built(world, item)
            .unwrap()
            .lines()
            .iter()
            .map(|line| line.text().to_owned())
            .collect()
    };
    let read = lines(&world, &held);
    let saved = capture_world(&world).unwrap();
    // A new run on today's data, the keeper spawned as the game spawns it.
    let mut fresh = pool_world();
    edited(&mut fresh);
    let back = fresh.spawn_with((Inventory::new(4),));
    name(&mut fresh, back, None, "keeper").unwrap();
    let report = restore_world(&mut fresh, &saved, &(Restored,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    let restored = inventory(&fresh, back).unwrap().cell(0).unwrap().clone();
    assert_eq!(restored, held, "no value moved");
    assert_eq!(
        serde_json::to_string(&restored).unwrap(),
        serde_json::to_string(&held).unwrap(),
        "its saved form byte for byte"
    );
    assert_eq!(
        lines(&fresh, &restored),
        read,
        "its lines at its saved values"
    );
    assert!(
        check_item(&fresh, "item", &restored).is_err(),
        "today's ranges miss its values, which the restore kept"
    );
}

// Sexton's step 8: tags a roll carries beside its base's (SX4), and the
// public pool (EV-99).

/// §9.2's pool World with two affixes only `monster` weighs, `frenzied` 600
/// in two tiers and `frost_laced` 400 in one, and `brass_arm`, a base with
/// no tag of its own.
fn carrying_world() -> World {
    let mut world = pool_world();
    let data = world.resource_mut::<DataRegistry>();
    let arm = json!({ "name": "Brass Arm", "icon": "arm", "slot": "graft_arm" });
    data.insert(
        "brass_arm",
        serde_json::from_value::<ItemBase>(arm).unwrap(),
    );
    let pct =
        json!([{ "stat": "use_speed", "modifier": { "pct": { "value": 0, "times": 0.01 } } }]);
    for (id, value) in [
        (
            "frenzied",
            json!({ "kind": "prefix", "group": "monster_speed", "weights": [{ "tag": "monster", "weight": 600 }],
                "tiers": [{ "level": 1, "weight": 1000, "values": [[20, 30]] }, { "level": 45, "weight": 600, "values": [[31, 40]] }],
                "lines": pct }),
        ),
        (
            "frost_laced",
            json!({ "kind": "suffix", "group": "monster_cold", "weights": [{ "tag": "monster", "weight": 400 }],
                "tiers": [{ "level": 1, "weight": 1000, "values": [[20, 30]] }], "lines": pct }),
        ),
    ] {
        data.insert(id, serde_json::from_value::<Affix>(value).unwrap());
    }
    world
}

/// The band's one unique, from level 30.
fn insert_cinderwake(world: &mut World) {
    let band = json!({ "base": "iron_band", "name": "Cinderwake Band", "level": 30, "weight": 10, "values": [[15, 20]] });
    world.resource_mut::<DataRegistry>().insert(
        "cinderwake_band",
        serde_json::from_value::<Unique>(band).unwrap(),
    );
}

/// `affix`'s weight in `roll`'s pool, its tiers' summed.
fn pool_weight(world: &World, roll: &ItemRoll, affix: &str) -> f64 {
    affix_pool(world, roll)
        .unwrap()
        .iter()
        .filter(|entry| entry.affix == affix)
        .map(|entry| entry.weight)
        .sum()
}

#[test]
fn a_roll_with_carried_tags_draws_only_what_they_weigh() {
    let world = carrying_world();
    let arm = ItemRoll::new(42)
        .with_base("brass_arm")
        .with_rarity("magic");
    let monster = arm.clone().with_carried(["monster"]);
    let sleepless = arm.clone().with_carried(["sleepless"]);
    let mut seen = BTreeSet::new();
    for seed in 0..200 {
        // The arm has no tag, so nothing weighs on it; nor on a tag no
        // affix names.
        assert!(seeded(&world, &arm, seed).affixes().is_empty());
        assert!(seeded(&world, &sleepless, seed).affixes().is_empty());
        let item = seeded(&world, &monster, seed);
        assert!((1..=2).contains(&item.affixes().len()), "{seed}: {item:?}");
        check_item(&world, "item", &item).unwrap();
        seen.extend(item.affixes().iter().map(|affix| affix.id().to_owned()));
    }
    let want = ["frenzied", "frost_laced"].map(str::to_owned);
    assert_eq!(seen, BTreeSet::from(want));
    // roll_item reads them too, and the item saves none of them.
    let mut world = world;
    let item = roll_item(&mut world, &monster).unwrap();
    assert!(!item.affixes().is_empty());
    let saved = serde_json::to_string(&item).unwrap();
    assert!(!saved.contains("monster"), "{saved}");
}

#[test]
fn carried_tags_leave_the_base_rarity_and_unique_draws_alone() {
    let mut world = carrying_world();
    insert_cinderwake(&mut world);
    // Uniques common enough to meet in a few hundred seeds.
    let often = json!({ "weight": 500, "unique": true, "fallback": "rare" });
    world
        .resource_mut::<DataRegistry>()
        .insert("unique", serde_json::from_value::<Rarity>(often).unwrap());
    let any = ItemRoll::new(42);
    let monster = any.clone().with_carried(["monster"]);
    let (mut uniques, mut moved, mut longer) = (0, 0, 0);
    for seed in 0..600 {
        let plain = seeded(&world, &any, seed);
        let carried = seeded(&world, &monster, seed);
        assert_eq!(
            (plain.base(), plain.rarity(), plain.unique()),
            (carried.base(), carried.rarity(), carried.unique()),
            "seed {seed}"
        );
        assert_eq!(
            (plain.level(), plain.seed(), plain.name_words().count()),
            (
                carried.level(),
                carried.seed(),
                carried.name_words().count()
            ),
            "seed {seed}: a rare's words may differ, never how many"
        );
        let (had, has) = (plain.affixes().len(), carried.affixes().len());
        match plain.rarity() {
            "normal" | "unique" => assert_eq!(plain, carried, "seed {seed}"),
            // One prefix and one suffix weigh on either base as it is, so
            // the count drawn is the count held.
            "magic" => assert_eq!(had, has, "seed {seed}"),
            // A rare's count may run its pool out, which the carried tags
            // widen.
            _ => assert!(had <= has, "seed {seed}: {had} against {has}"),
        }
        uniques += usize::from(plain.unique().is_some());
        moved += usize::from(plain.affixes() != carried.affixes());
        longer += usize::from(had < has);
    }
    assert!(
        uniques > 0 && moved > 0 && longer > 0,
        "{uniques} {moved} {longer}"
    );
    // A base's filter reads the base's own tags, whatever the roll carries.
    let data = world.resource::<DataRegistry>();
    let monsters = any.with_tags(TagFilter::new().all(["monster"]));
    assert!(rolled(data, &monsters, 3, 1.0).is_none());
    assert!(rolled(data, &monsters.with_carried(["monster"]), 3, 1.0).is_none());
    // The World's stream moves by the roll's two draws.
    world.insert_resource(KitRng::seeded(99));
    roll_item(&mut world, &monster).unwrap();
    assert_eq!(world.resource::<KitRng>().draws(), 2);
}

#[test]
fn a_carried_tag_reads_as_the_bases_own_and_the_first_weight_wins() {
    let mut world = carrying_world();
    let data = world.resource_mut::<DataRegistry>();
    for (id, tags) in [
        ("iron_axe", json!(["item", "item.weapon"])),
        ("bare_wand", json!([])),
    ] {
        let base = json!({ "name": "Base", "icon": "base", "tags": tags,
            "weapon": { "damage": { "elemental.fire": [3, 7] }, "use_time": 0.8, "crit_chance": 0.07 } });
        data.insert(id, serde_json::from_value::<ItemBase>(base).unwrap());
    }
    let rare = |base: &str| ItemRoll::new(42).with_base(base).with_rarity("rare");
    let near = |roll: &ItemRoll, affix: &str, want: f64| {
        let weight = pool_weight(&world, roll, affix);
        assert!(
            (weight - want).abs() < 1e-9,
            "{affix}: {weight}, not {want}"
        );
    };
    // `searing` names wands, 1000, before rings, 500: a band that carries a
    // wand's tag weighs as a wand.
    near(&rare("iron_band"), "searing", 500.0);
    near(
        &rare("iron_band").with_carried(["item.wand"]),
        "searing",
        1000.0,
    );
    // A name carries its dotted ancestors, and no descendant.
    let ash = rare("iron_band").with_carried(["item.wand.ash"]);
    near(&ash, "searing", 1000.0);
    near(&rare("iron_band").with_carried(["item"]), "searing", 500.0);
    // `honed` names wands at 0 before weapons at 1000: an axe takes it
    // until it carries a wand's tag.
    near(&rare("iron_axe"), "honed", 1000.0);
    near(&rare("iron_axe").with_carried(["item.wand"]), "honed", 0.0);
    // A later list replaces the first, as the other builders do.
    let last = rare("iron_band")
        .with_carried(["item.wand"])
        .with_carried(["monster"]);
    near(&last, "searing", 500.0);
    // A base that carries a wand's tags rolls what the wand does, seed by
    // seed, but for its base.
    let as_wand =
        rare("bare_wand").with_carried(["item", "item.weapon", "item.wand", "item.one_hand"]);
    for seed in 0..50 {
        let (bare, wand) = (
            seeded(&world, &as_wand, seed),
            seeded(&world, &rare_wand(), seed),
        );
        assert_eq!(bare.affixes(), wand.affixes(), "seed {seed}");
        assert!(bare.name_words().eq(wand.name_words()), "seed {seed}");
    }
}

#[test]
#[should_panic(expected = "ItemRoll::with_carried: `Monster` is not a tag name")]
fn a_carried_name_that_is_no_tag_panics() {
    let _ = ItemRoll::new(1).with_carried(["Monster"]);
}

#[test]
fn affix_pool_lists_each_eligible_tier_with_its_chance() {
    let world = carrying_world();
    let pool = affix_pool(&world, &rare_wand()).unwrap();
    // §2.4's table over its 4,400, by affix ID then tier.
    let listed: Vec<(&str, u32)> = pool
        .iter()
        .map(|entry| (entry.affix.as_str(), entry.tier))
        .collect();
    let want = [
        ("keen", 1),
        ("keen", 2),
        ("quickened", 1),
        ("quickened", 2),
        ("searing", 1),
        ("searing", 2),
        ("spellwoven", 1),
        ("spellwoven", 2),
        ("warded_fire", 1),
        ("warded_fire", 2),
        ("warded_fire", 3),
    ];
    assert_eq!(listed, want);
    assert!((pool[0].weight - 375.0).abs() < 1e-9, "{:?}", pool[0]);
    for entry in &pool {
        assert!(
            (entry.chance - entry.weight / 4400.0).abs() < 1e-12,
            "{entry:?}"
        );
    }
    let sum = |pool: &[AffixChance]| pool.iter().map(|entry| entry.chance).sum::<f64>();
    assert!((sum(&pool) - 1.0).abs() < 1e-12, "{}", sum(&pool));
    // The carried tags' affixes join it, and every share falls to match.
    let carried = affix_pool(&world, &rare_wand().with_carried(["monster"])).unwrap();
    assert_eq!(carried.len(), want.len() + 2);
    assert_eq!(
        (carried[0].affix.as_str(), carried[0].tier),
        ("frenzied", 1)
    );
    assert!((carried[0].chance - 600.0 / 5400.0).abs() < 1e-12);
    assert!((sum(&carried) - 1.0).abs() < 1e-12);
    // It is the pool the first affix is drawn from: each entry is drawn,
    // and nothing outside it.
    let roll = rare_wand().with_carried(["monster"]);
    let mut left: BTreeSet<(String, u32)> = carried
        .iter()
        .map(|entry| (entry.affix.clone(), entry.tier))
        .collect();
    let all = left.clone();
    for seed in 0..2_000 {
        let item = seeded(&world, &roll, seed);
        let first = (item.affixes()[0].id().to_owned(), item.affixes()[0].tier());
        assert!(all.contains(&first), "seed {seed}: {first:?}");
        left.remove(&first);
    }
    assert!(left.is_empty(), "never drawn first: {left:?}");
}

#[test]
fn affix_pool_needs_a_base_and_a_rarity_the_data_holds() {
    let mut world = carrying_world();
    // A rarity whose ID is no rarity name never rolls.
    let odd = json!({ "weight": 1, "counts": [[1, 1]], "prefixes": 1 });
    world
        .resource_mut::<DataRegistry>()
        .insert("Odd", serde_json::from_value::<Rarity>(odd).unwrap());
    let wand = || ItemRoll::new(42).with_base("ashwood_wand");
    for (roll, why) in [
        (ItemRoll::new(42), "neither named"),
        (wand(), "no rarity named"),
        (ItemRoll::new(42).with_rarity("rare"), "no base named"),
        (
            ItemRoll::new(42).with_base("crown").with_rarity("rare"),
            "no such base",
        ),
        (wand().with_rarity("mythic"), "no such rarity"),
        (wand().with_rarity("Odd"), "a rarity that never rolls"),
    ] {
        assert_eq!(affix_pool(&world, &roll), None, "{why}");
    }
    assert_eq!(affix_pool(&World::new(), &rare_wand()), None, "no data");
    // A plain rarity holds no affix, whatever room it leaves for one, and
    // nothing weighs on the bare arm: each rolls an item, from an empty
    // pool.
    let roomy = json!({ "weight": 1, "counts": [[0, 1]], "prefixes": 3 });
    world
        .resource_mut::<DataRegistry>()
        .insert("roomy", serde_json::from_value::<Rarity>(roomy).unwrap());
    for roll in [
        wand().with_rarity("normal"),
        wand().with_rarity("roomy"),
        ItemRoll::new(42).with_base("brass_arm").with_rarity("rare"),
    ] {
        assert_eq!(affix_pool(&world, &roll), Some(Vec::new()), "{roll:?}");
        assert!(roll_item(&mut world, &roll).unwrap().affixes().is_empty());
    }
    // A named base's drop level and weight go unread, as the roll reads it.
    let late = json!({ "name": "Late", "icon": "late", "tags": ["item.wand"], "drop_level": 90 });
    world
        .resource_mut::<DataRegistry>()
        .insert("late", serde_json::from_value::<ItemBase>(late).unwrap());
    let roll = ItemRoll::new(1).with_base("late").with_rarity("rare");
    assert!(!affix_pool(&world, &roll).unwrap().is_empty());
}

#[test]
fn affix_pool_follows_a_unique_rarity_to_its_fallback() {
    let mut world = carrying_world();
    insert_cinderwake(&mut world);
    let band = |level: u32, rarity: &str| {
        ItemRoll::new(level)
            .with_base("iron_band")
            .with_rarity(rarity)
    };
    // Below the band's unique the roll is its fallback's, a rare's; at it,
    // the unique is drawn and no affix is.
    let below = affix_pool(&world, &band(29, "unique")).unwrap();
    assert!(!below.is_empty());
    assert_eq!(Some(below), affix_pool(&world, &band(29, "rare")));
    assert_eq!(affix_pool(&world, &band(30, "unique")), Some(Vec::new()));
    assert!(seeded(&world, &band(29, "unique"), 7).unique().is_none());
    assert!(seeded(&world, &band(30, "unique"), 7).unique().is_some());
    // A unique of weight 0 is never drawn, so the wand falls back.
    let spire = json!({ "base": "ashwood_wand", "name": "Ashen Spire", "level": 1, "weight": 0 });
    world.resource_mut::<DataRegistry>().insert(
        "ashen_spire",
        serde_json::from_value::<Unique>(spire).unwrap(),
    );
    let wand = ItemRoll::new(42)
        .with_base("ashwood_wand")
        .with_rarity("unique");
    assert_eq!(affix_pool(&world, &wand), affix_pool(&world, &rare_wand()));
    // A fallback the data lacks, or itself unique, rolls nothing.
    for (id, fallback) in [("lost", "mythic"), ("circular", "unique")] {
        let rarity = json!({ "weight": 1, "unique": true, "fallback": fallback });
        world
            .resource_mut::<DataRegistry>()
            .insert(id, serde_json::from_value::<Rarity>(rarity).unwrap());
        let roll = wand.clone().with_rarity(id);
        assert_eq!(affix_pool(&world, &roll), None, "{id}");
        assert_eq!(roll_item(&mut world, &roll), None, "{id}");
    }
}
