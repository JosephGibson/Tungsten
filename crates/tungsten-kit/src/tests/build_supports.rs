use serde_json::json;
use tungsten_core::{DataRef, DataRegistry, Schedule};

use super::*;
use crate::build::BuildPlugins;
use crate::{KitPlugins, Line, Modifier, TagsPlugin};

/// A World with the kit's and the build's plugins, `skill.projectile` and
/// `skill.melee` declared.
fn world() -> World {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    KitPlugins::set()
        .without::<TagsPlugin>()
        .with(TagsPlugin::new().with_tags(["skill.projectile", "skill.melee"]))
        .build(&mut schedule, &mut world);
    BuildPlugins::set().build(&mut schedule, &mut world);
    world
}

#[test]
fn a_support_loads_and_refuses_unknown_tags_fields_and_a_handler() {
    let world = world();
    let threefold: Support = serde_json::from_value(json!({
        "supports": { "all": ["skill.projectile"] },
        "group": "volley",
        "adds_tags": ["skill.melee"],
        "lines": [
            { "stat": "projectile_count", "modifier": { "add": 2 } },
            { "stat": "cost", "modifier": { "mul": 1.3 } }
        ]
    }))
    .unwrap();
    assert_eq!(
        threefold,
        Support::new()
            .supporting(TagFilter::new().all(["skill.projectile"]))
            .with_group("volley")
            .adding_tags(["skill.melee"])
            .with_line(SkillLine::stat(
                "projectile_count",
                Line::new(Modifier::Add(2.0))
            ))
            .with_line(SkillLine::stat("cost", Line::new(Modifier::Mul(1.3))))
    );
    let back = serde_json::to_value(&threefold).unwrap();
    assert_eq!(serde_json::from_value::<Support>(back).unwrap(), threefold);
    assert_eq!(
        DataRef::inline(threefold).check(&world, "threefold"),
        Ok(())
    );
    // Every skill, in no group, adding nothing: its data form is empty.
    assert_eq!(
        serde_json::to_value(Support::new()).unwrap(),
        json!({ "adds_tags": [], "lines": [] })
    );
    assert!(Support::new().passes(&[]));

    // Each name the load checks, by its field.
    for (bad, field) in [
        (
            json!({ "supports": { "all": ["skill.unknown"] } }),
            "x.supports.all.0",
        ),
        (json!({ "adds_tags": ["skill.unknown"] }), "x.adds_tags.0"),
    ] {
        let support: Support = serde_json::from_value(bad.clone()).unwrap();
        let missing = DataRef::inline(support).check(&world, "x").unwrap_err();
        assert_eq!(missing.field, field, "{bad}");
    }
    // The form refuses an unknown field, a handler until the second plan,
    // a bad group and a bad or ninth added tag.
    let refused = |value: serde_json::Value| {
        serde_json::from_value::<Support>(value)
            .unwrap_err()
            .to_string()
    };
    assert!(refused(json!({ "spare": 1 })).contains("unknown field `spare`"));
    assert!(refused(json!({ "handler": "echo" })).contains("unknown field `handler`"));
    assert!(refused(json!({ "group": "Volley" })).contains("group: `Volley`"));
    assert!(refused(json!({ "adds_tags": ["Bad Tag"] })).contains("adds_tags: `Bad Tag`"));
    let nine: Vec<String> = (0..9).map(|i| format!("tag.t{i}")).collect();
    assert!(refused(json!({ "adds_tags": nine })).contains("past 8"));
    // A kind with an entry: read by its ID.
    let mut world = world;
    world.resource_mut::<DataRegistry>().insert(
        "echo",
        Support::new().supporting(TagFilter::new().none(["skill.melee"])),
    );
    let echo = world
        .resource::<DataRegistry>()
        .get::<Support>("echo")
        .unwrap();
    assert!(echo.passes(&["skill.projectile".to_owned()]));
    assert_eq!(echo.misses(&["skill.melee".to_owned()]), ["skill.melee"]);
}
