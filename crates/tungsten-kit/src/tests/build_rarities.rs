use serde_json::{Value, json};
use tungsten_core::{DataRef, DataRegistry, Schedule};

use super::*;
use crate::KitPlugins;
use crate::build::BuildPlugins;

/// A World with the kit's and the build's plugins.
fn world() -> World {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    BuildPlugins::set().build(&mut schedule, &mut world);
    world
}

fn rarity(value: Value) -> Result<Rarity, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
}

/// §7's rare.
fn rare() -> Rarity {
    rarity(json!({
        "weight": 45,
        "counts": [[3, 40], [4, 30], [5, 20], [6, 10]],
        "prefixes": 3,
        "suffixes": 3,
        "names": [["Ember", "Gloom", "Ash"], ["Coil", "Brand", "Spire"]]
    }))
    .unwrap()
}

#[test]
fn a_rarity_loads_its_counts_caps_and_names() {
    let rare = rare();
    assert_eq!(rare.weight(), 45.0);
    assert_eq!(rare.counts(), [(3, 40.0), (4, 30.0), (5, 20.0), (6, 10.0)]);
    assert_eq!((rare.prefixes(), rare.suffixes()), (3, 3));
    assert_eq!(rare.names().len(), 2);
    assert_eq!(rare.names()[1], ["Coil", "Brand", "Spire"]);
    assert!(!rare.is_plain() && !rare.is_unique());
    assert_eq!(rare.fallback(), None);
    let back = serde_json::to_value(&rare).unwrap();
    assert_eq!(serde_json::from_value::<Rarity>(back).unwrap(), rare);

    // A normal rarity: no affixes by default, so plain.
    let normal = rarity(json!({ "weight": 700 })).unwrap();
    assert_eq!(normal.counts(), [(0, 1.0)]);
    assert_eq!((normal.prefixes(), normal.suffixes()), (0, 0));
    assert!(normal.is_plain());
    // A magic rarity holds affixes, so it is not plain.
    let magic = rarity(
        json!({ "weight": 250, "counts": [[1, 60], [2, 40]], "prefixes": 1, "suffixes": 1 }),
    )
    .unwrap();
    assert!(!magic.is_plain());

    // A unique rarity falls back to a known rarity that is not unique.
    let mut world = world();
    let unique = rarity(json!({ "weight": 5, "unique": true, "fallback": "rare" })).unwrap();
    assert!(unique.is_unique() && !unique.is_plain());
    assert_eq!(unique.fallback(), Some("rare"));
    let back = serde_json::to_value(&unique).unwrap();
    assert_eq!(serde_json::from_value::<Rarity>(back).unwrap(), unique);
    world.resource_mut::<DataRegistry>().insert("rare", rare);
    assert_eq!(DataRef::inline(unique).check(&world, "unique"), Ok(()));
    assert_eq!(
        world.resource::<DataRegistry>().kind_of::<Rarity>(),
        Some(RARITIES)
    );
}

#[test]
fn rarities_refuse_bad_counts_caps_and_fallbacks() {
    let refused = |value: Value| rarity(value).unwrap_err();
    // A count past its caps together: 7 with 3 + 3.
    let error = refused(json!({ "weight": 1, "counts": [[7, 1]], "prefixes": 3, "suffixes": 3 }));
    assert!(error.contains("counts.0: 7 affixes, past its 6"), "{error}");
    assert!(
        refused(json!({ "weight": 1, "counts": [[13, 1]], "prefixes": 12, "suffixes": 12 }))
            .contains("counts.0: a count of 0 to 12")
    );
    assert!(
        refused(json!({ "weight": 1, "counts": [[1, 0]], "prefixes": 1 }))
            .contains("counts.0: a weight above 0")
    );
    assert!(refused(json!({ "weight": 1, "counts": [] })).contains("counts: 1 to 13 pairs"));
    assert!(refused(json!({ "weight": 1, "prefixes": 13 })).contains("prefixes: 0 to 12"));
    assert!(refused(json!({ "weight": -1 })).contains("must be finite and >= 0"));
    assert!(refused(json!({ "counts": [[0, 1]] })).contains("missing field `weight`"));
    // Names: at most four lists, each of words with no space.
    assert!(
        refused(json!({ "weight": 1, "names": [["Two Words"]] })).contains("names.0: `Two Words`")
    );
    assert!(refused(json!({ "weight": 1, "names": [[]] })).contains("names.0: at least one word"));
    let five = json!({ "weight": 1, "names": [["A"], ["B"], ["C"], ["D"], ["E"]] });
    assert!(refused(five).contains("names: at most 4"));
    // A unique rarity: its fallback required, and no counts, caps or names.
    assert!(
        refused(json!({ "weight": 5, "unique": true }))
            .contains("fallback: a unique rarity names the rarity")
    );
    for extra in [
        json!({ "counts": [[1, 1]], "prefixes": 1 }),
        json!({ "suffixes": 1 }),
        json!({ "names": [["Ember"]] }),
    ] {
        let mut value = json!({ "weight": 5, "unique": true, "fallback": "rare" });
        for (key, field) in extra.as_object().unwrap() {
            value[key] = field.clone();
        }
        assert!(
            refused(value.clone()).contains("unique: a unique rarity rolls a unique"),
            "{value}"
        );
    }
    assert!(
        refused(json!({ "weight": 5, "fallback": "rare" })).contains("fallback: only a unique")
    );
    assert!(refused(json!({ "weight": 5, "spare": 1 })).contains("unknown field `spare`"));

    // The load: a fallback unknown, then one that is itself unique.
    let mut world = world();
    let unique = rarity(json!({ "weight": 5, "unique": true, "fallback": "rare" })).unwrap();
    let missing = DataRef::inline(unique.clone())
        .check(&world, "unique")
        .unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.id.as_str()),
        ("unique.fallback", "rare")
    );
    world
        .resource_mut::<DataRegistry>()
        .insert("rare", unique.clone());
    let missing = DataRef::inline(unique).check(&world, "unique").unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.kind),
        ("unique.fallback", "rarity that is not unique")
    );
}
