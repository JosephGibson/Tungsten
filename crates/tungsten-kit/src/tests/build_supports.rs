use serde_json::json;
use tungsten_core::{DataRef, DataRegistry, Schedule};

use super::*;
use crate::build::handlers::tests::{calls, darts, foe, hooks, rig, shooter, step, steps};
use crate::build::{BuildPlugins, Hook};
use crate::intent::ability::{Abilities, Used, use_ability};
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
fn a_support_loads_and_refuses_unknown_tags_and_fields() {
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
    // The form takes a handler (redo 8.7's second plan), and refuses an
    // unknown field, a bad group and a bad or ninth added tag.
    let refused = |value: serde_json::Value| {
        serde_json::from_value::<Support>(value)
            .unwrap_err()
            .to_string()
    };
    assert!(refused(json!({ "spare": 1 })).contains("unknown field `spare`"));
    let echo: Support = serde_json::from_value(json!({ "handler": { "name": "echo" } })).unwrap();
    assert_eq!(echo.handler().map(HandlerRef::name), Some("echo"));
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

#[test]
fn a_supports_handler_runs_on_use_only() {
    let (mut world, mut schedule) = rig(true);
    world.resource_mut::<DataRegistry>().insert(
        "tolling",
        Support::new().with_handler(HandlerRef::new("on_use").with_param("times", 1)),
    );
    let user = shooter(&mut world, darts(1));
    world
        .get_mut::<Abilities>(user)
        .unwrap()
        .link("#0", "tolling");
    let first = foe(&mut world, glam::Vec2::new(30.0, 0.0), 10.0);
    let next = foe(&mut world, glam::Vec2::new(30.0, 100.0), 1000.0);
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    // A hit that kills and a chained strike follow the use; only the use
    // calls it, once, at its user's point.
    assert_eq!(steps(&mut world, &mut schedule, 30), [first, next]);
    let got = calls(&world);
    assert_eq!(got.len(), 1, "{got:?}");
    let call = &got[0];
    assert_eq!(
        (
            call.hook,
            call.name.as_str(),
            call.source.as_str(),
            call.holder,
            call.other,
            call.at
        ),
        (
            Hook::Use,
            "on_use",
            "support:tolling",
            user,
            None,
            glam::Vec2::ZERO
        )
    );
    assert_eq!(call.params, *json!({ "times": 1 }).as_object().unwrap());
    // A support's handler on another hook fails the load (Q6).
    let support: Support =
        serde_json::from_value(json!({ "handler": { "name": "on_hit" } })).unwrap();
    let refused = DataRef::inline(support).check(&world, "x").unwrap_err();
    assert_eq!(
        (refused.field.as_str(), refused.kind, refused.id.as_str()),
        ("x.handler", "handler on the `use` hook", "on_hit")
    );
}

#[test]
fn an_inert_supports_handler_never_runs() {
    let (mut world, mut schedule) = rig(true);
    let tolling = |id: &str| HandlerRef::new("on_use").with_param("support", id);
    let data = world.resource_mut::<DataRegistry>();
    data.insert(
        "melee_only",
        Support::new()
            .supporting(TagFilter::new().all(["skill.melee"]))
            .with_handler(tolling("melee_only")),
    );
    for id in ["first", "second"] {
        data.insert(
            id,
            Support::new()
                .with_group("volley")
                .with_handler(tolling(id)),
        );
    }
    let user = shooter(&mut world, darts(0));
    let abilities = world.get_mut::<Abilities>(user).unwrap();
    for id in ["melee_only", "gone", "first", "second"] {
        abilities.link("#0", id);
    }
    assert_eq!(use_ability(&mut world, user, "#0"), Used::Used);
    step(&mut world, &mut schedule);
    // A filter miss, an unknown ID and a second support of a held group
    // call nothing: `first` alone applied.
    assert_eq!(hooks(&world), [(Hook::Use, "support:first".to_owned())]);
}
