use serde_json::{Value, json};
use tungsten_core::{DataRef, DataRegistry, PluginSet, Schedule};

use super::*;
use crate::build::BuildPlugins;
use crate::{KitPlugins, StatsPlugin, TagsPlugin};

/// A World with the kit's and the build's plugins, the tags its uniques'
/// lines name, `chain` declared, the damage types `damage.fire` and
/// `damage.cold`, and two bases: an iron band, and an ashwood wand with a
/// block.
fn world() -> World {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    let kit: PluginSet = KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags([
            "item",
            "item.ring",
            "item.wand",
            "skill.projectile",
            "damage.fire",
            "damage.cold",
        ]))
        .without::<StatsPlugin>()
        .with(StatsPlugin::new().with_stat("chain", 0.0, f32::INFINITY));
    kit.build(&mut schedule, &mut world);
    BuildPlugins::set().build(&mut schedule, &mut world);
    let types: crate::damage::kinds::DamageTypes =
        serde_json::from_value(json!({ "damage.fire": {}, "damage.cold": {} })).unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("types", types);
    for (id, value) in [
        (
            "iron_band",
            json!({ "name": "Iron Band", "icon": "band", "tags": ["item", "item.ring"], "slot": "ring" }),
        ),
        (
            "ashwood_wand",
            json!({ "name": "Ashwood Wand", "icon": "wand", "tags": ["item", "item.wand"], "slot": "main_hand",
                "weapon": { "damage": { "damage.fire": [3, 7] }, "use_time": 0.8 } }),
        ),
    ] {
        data.insert(id, serde_json::from_value::<ItemBase>(value).unwrap());
    }
    world
}

fn unique(value: Value) -> Result<Unique, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
}

/// §2.5's Cinderwake Band, on the World's damage types.
fn band() -> Value {
    json!({
        "base": "iron_band", "name": "Cinderwake Band", "level": 30, "weight": 10, "values": [[15, 20]],
        "lines": [
            { "stat": "chain", "modifier": { "add": 1 }, "with": { "all": ["skill.projectile"] } },
            { "extra": { "from": "damage.cold", "to": "damage.fire", "pct": { "value": 0, "times": 0.01 } } },
            { "resist": "damage.cold", "modifier": { "add": 0.1 } }
        ]
    })
}

#[test]
fn a_unique_loads_its_ranges_and_lines() {
    let world = world();
    let band = unique(band()).unwrap();
    assert_eq!(
        (band.base(), band.name(), band.level(), band.weight()),
        ("iron_band", "Cinderwake Band", 30, 10.0)
    );
    assert_eq!((band.values(), band.step()), (&[[15.0, 20.0]][..], 1.0));
    assert_eq!(band.lines().len(), 3);
    let back = serde_json::to_value(&band).unwrap();
    assert_eq!(back["step"], json!(1.0), "the step is written");
    assert_eq!(unique(back).unwrap(), band);
    assert_eq!(
        DataRef::inline(band.clone()).check(&world, "unique"),
        Ok(())
    );
    assert_eq!(
        world.resource::<DataRegistry>().kind_of::<Unique>(),
        Some(UNIQUES)
    );
    // A value rolls as an affix tier's: the least at a draw of 0, the
    // most just under 1; another range is none.
    assert_eq!(band.value_at(0, 0.0), Some(15.0));
    assert_eq!(band.value_at(0, 0.999), Some(20.0));
    assert_eq!(band.value_at(1, 0.5), None);
    assert!(band.holds(0, 18.0) && !band.holds(0, 18.5) && !band.holds(0, 21.0));
    // Its values may be none, its lines too, and its step a half.
    let bare =
        unique(json!({ "base": "iron_band", "name": "Plain Band", "level": 1, "weight": 0 }))
            .unwrap();
    assert!(bare.values().is_empty() && bare.lines().is_empty());
    let halves = unique(
        json!({ "base": "iron_band", "name": "Half Band", "level": 1, "weight": 1,
        "values": [[0.5, 1.5]], "step": 0.5 }),
    )
    .unwrap();
    assert!(halves.holds(0, 1.0) && !halves.holds(0, 0.75));
    // A local line folds into a base with a block.
    let spire = unique(json!({ "base": "ashwood_wand", "name": "Ashen Spire", "level": 1, "weight": 1,
        "values": [[40, 60]],
        "lines": [{ "stat": "damage", "modifier": { "pct": { "value": 0, "times": 0.01 } }, "local": true }] }))
    .unwrap();
    assert_eq!(DataRef::inline(spire).check(&world, "unique"), Ok(()));
}

#[test]
fn uniques_refuse_a_missing_base_and_bad_ranges() {
    let refused = |value: Value| unique(value).unwrap_err();
    let with = |field: &str, value: Value| {
        let mut band = band();
        band[field] = value;
        band
    };
    for (broken, why) in [
        (with("base", json!("")), "base: an `item_bases` ID"),
        (with("name", json!("")), "name: 1 to 64 bytes"),
        (with("name", json!("x".repeat(65))), "name: 1 to 64 bytes"),
        (with("name", json!(" Band")), "name: 1 to 64 bytes"),
        (with("level", json!(0)), "level: 1 to 100 (got 0)"),
        (with("level", json!(101)), "level: 1 to 100 (got 101)"),
        (with("weight", json!(-1)), "must be finite and >= 0"),
        (with("step", json!(0)), "must be finite and > 0 (got 0)"),
        (
            with("values", json!([[1, 2], [1, 2], [1, 2], [1, 2], [1, 2]])),
            "values: at most 4 ranges",
        ),
        (
            with("values", json!([[20, 15]])),
            "values.0: [20, 15] is not a range with min <= max",
        ),
        (
            with("values", json!([[0, 10000]])),
            "rolls 10001 values, past 10000",
        ),
        (
            with(
                "lines",
                json!([{ "stat": "damage", "modifier": { "add": { "value": 1 } } }]),
            ),
            "lines.0: reads rolled value 1, past the unique's 1 ranges",
        ),
        (
            with(
                "lines",
                json!(vec![
                    json!({ "resist": "damage.cold", "modifier": { "add": 0.1 } });
                    9
                ]),
            ),
            "lines: at most 8",
        ),
        (
            with(
                "lines",
                json!([{ "extra": { "from": "damage.cold", "to": "damage.fire", "pct": { "value": 0, "times": 0.1 } } }]),
            ),
            "lines.0: rolls its `pct` from 1.5 to 2; a share is in [0, 1]",
        ),
        (
            with("handler", json!({ "name": "burning_wake" })),
            "unknown field `handler`",
        ),
    ] {
        let error = refused(broken.clone());
        assert!(error.contains(why), "{broken}: {error}");
    }
    // The load: a base the data lacks, a local line on a base with no
    // block, and a line's undeclared tag, each by its field.
    let world = world();
    let check = |value: Value| DataRef::inline(unique(value).unwrap()).check(&world, "unique");
    let missing = check(with("base", json!("crown"))).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.kind, missing.id.as_str()),
        ("unique.base", "item base", "crown")
    );
    let local = with(
        "lines",
        json!([{ "stat": "damage", "modifier": { "pct": 0.1 }, "local": true }]),
    );
    let missing = check(local).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.id.as_str()),
        ("unique.lines.0", "iron_band")
    );
    let undeclared = with(
        "lines",
        json!([{ "stat": "chain", "modifier": { "add": 1 }, "with": { "all": ["skill.arcane"] } }]),
    );
    let missing = check(undeclared).unwrap_err();
    assert!(missing.field.starts_with("unique.lines.0"), "{missing:?}");
    assert_eq!(missing.id, "skill.arcane");
}
