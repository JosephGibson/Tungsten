use super::*;
use glam::Vec2;
use serde_json::json;
use tungsten_core::{CommandBuffer, DataRegistry, Plugin, Schedule, Stage, Time, Transform};

use crate::damage::effects::EffectsPlugin;
use crate::foundation::curve::Curve;
use crate::foundation::spans::SimState;
use crate::foundation::stats::{StatBoundsList, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::sim::{Calendar, SimClock, SimPlugin, Space, SpaceShape, SpacesPlugin, Weather};

fn parse(value: serde_json::Value) -> Result<Condition, String> {
    serde_json::from_value(value).map_err(|e| e.to_string())
}

fn condition(value: serde_json::Value) -> Condition {
    let text = value.to_string();
    parse(value).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[test]
fn each_form_reads_its_target() {
    let mut world = World::new();
    let keeper = world.spawn_with((
        Flags::new().with("lamp.promised"),
        Counters::new().with("trust", 3),
        Stats::new().with("vigour", 25.0),
        Tags::new(["team.npc"]),
    ));
    let warden = world.spawn_with((
        Flags::new().with("lamp.asked"),
        Counters::new().with("coins", 9),
        Tags::new(["team.player"]),
    ));
    world.insert_resource(Flags::new().with("night"));
    world.insert_resource(Counters::new().with("lamps", 2));
    let at = |value: serde_json::Value| condition(value).holds(&world, Some(keeper), Some(warden));

    assert!(at(json!({ "flag": "lamp.promised" })));
    assert!(
        !at(json!({ "flag": "lamp.asked" })),
        "the subject's, not the other's"
    );
    assert!(at(
        json!({ "flag": { "name": "lamp.asked", "target": "other" } })
    ));
    assert!(at(json!({ "flag": { "name": "night", "target": "game" } })));
    assert!(!at(
        json!({ "flag": { "name": "lamp.promised", "target": "game" } })
    ));

    assert!(at(
        json!({ "counter": { "name": "trust", "min": 3, "max": 9 } })
    ));
    assert!(!at(json!({ "counter": { "name": "trust", "min": 4 } })));
    assert!(
        at(json!({ "counter": { "name": "trust", "max": 3 } })),
        "inclusive"
    );
    assert!(
        at(json!({ "counter": { "name": "absent", "max": 0 } })),
        "none counts 0"
    );
    assert!(at(
        json!({ "counter": { "name": "coins", "min": 9, "target": "other" } })
    ));
    assert!(at(
        json!({ "counter": { "name": "lamps", "min": 2, "max": 2, "target": "game" } })
    ));

    assert!(at(json!({ "stat": { "name": "vigour", "min": 20 } })));
    assert!(!at(json!({ "stat": { "name": "vigour", "max": 20 } })));
    assert!(
        at(json!({ "stat": { "name": "vigour" } })),
        "no bound: it has the stat"
    );
    assert!(
        !at(json!({ "stat": { "name": "vigour", "target": "other" } })),
        "the other has none"
    );

    assert!(at(json!({ "tags": { "all": ["team.npc"] } })));
    assert!(at(
        json!({ "tags": { "any": ["team.player"], "target": "other" } })
    ));
    assert!(!at(
        json!({ "tags": { "none": ["team.player"], "target": "other" } })
    ));

    assert!(at(
        json!({ "all": [{ "flag": "lamp.promised" }, { "counter": { "name": "trust", "min": 1 } }] })
    ));
    assert!(!at(
        json!({ "all": [{ "flag": "lamp.promised" }, { "flag": "nets_torn" }] })
    ));
    assert!(at(
        json!({ "any": [{ "flag": "nets_torn" }, { "flag": "lamp.promised" }] })
    ));
    assert!(!at(json!({ "any": [{ "flag": "nets_torn" }] })));
    assert!(at(json!({ "not": { "flag": "nets_torn" } })));

    let built = Condition::all([
        Condition::flag("lamp.asked").for_other(),
        Condition::counter("lamps", Some(1), None).for_game(),
        Condition::not(Condition::stat("vigour", None, Some(10.0))),
        Condition::tags(TagFilter::new().all(["team.player"])).for_other(),
    ]);
    assert!(built.holds(&world, Some(keeper), Some(warden)));
    let data = serde_json::to_value(&built).unwrap();
    assert_eq!(
        data["all"][0],
        json!({ "flag": { "name": "lamp.asked", "target": "other" } })
    );
    assert_eq!(condition(data), built, "round trip");
    assert_eq!(
        serde_json::to_value(Condition::flag("night")).unwrap(),
        json!({ "flag": "night" })
    );
}

#[test]
fn an_absent_target_holds_no_form() {
    let mut world = World::new();
    let keeper = world.spawn_with((Flags::new().with("lit"), Stats::new().with("vigour", 5.0)));
    let gone = world.spawn_with((Flags::new().with("lit"), Tags::new(["team.npc"])));
    world.despawn(gone);
    for value in [
        json!({ "flag": { "name": "lit", "target": "other" } }),
        json!({ "counter": { "name": "trust", "max": 0, "target": "other" } }),
        json!({ "stat": { "name": "vigour", "target": "other" } }),
        json!({ "tags": { "none": ["team.npc"], "target": "other" } }),
        json!({ "flag": { "name": "lit", "target": "game" } }),
        json!({ "counter": { "name": "trust", "max": 0, "target": "game" } }),
    ] {
        let form = condition(value.clone());
        assert!(!form.holds(&world, Some(keeper), None), "{value}: no other");
        assert!(
            !form.holds(&world, Some(keeper), Some(gone)),
            "{value}: a dead other"
        );
        assert!(
            Condition::not(form).holds(&world, Some(keeper), Some(gone)),
            "{value}: its `not` holds"
        );
    }
    let mine = condition(json!({ "flag": "lit" }));
    assert!(mine.holds(&world, Some(keeper), None));
    assert!(!mine.holds(&world, None, Some(keeper)), "no subject");
    assert!(!mine.holds(&world, Some(gone), None), "a dead subject");
}

#[test]
fn the_load_refuses_an_undeclared_stat_a_game_stat_and_a_deep_nest() {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    StatsPlugin::new()
        .with_stat("vigour", 0.0, 100.0)
        .build(&mut schedule, &mut world);
    TagsPlugin::new()
        .with_tags(["team.player"])
        .build(&mut schedule, &mut world);

    let declared = condition(json!({ "all": [
        { "stat": { "name": "vigour", "min": 1 } },
        { "stat": { "name": "max_health", "min": 1 } },
        { "tags": { "all": ["team.player"] } },
        { "flag": "anything.goes" },
    ] }));
    assert!(declared.check(&world, "when").is_ok());
    let error =
        condition(json!({ "not": { "any": [{ "flag": "x" }, { "stat": { "name": "grit" } }] } }))
            .check(&world, "when")
            .unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.kind, error.id.as_str()),
        ("when.not.any.1.stat.name", "stat", "grit")
    );
    let error = condition(json!({ "tags": { "any": ["team.ghost"] } }))
        .check(&world, "when")
        .unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.kind),
        ("when.tags.any.0", "tag")
    );

    for (value, why) in [
        (
            json!({ "stat": { "name": "vigour", "target": "game" } }),
            "a game stat",
        ),
        (
            json!({ "tags": { "all": ["team.player"], "target": "game" } }),
            "game tags",
        ),
        (
            json!({ "stat": { "name": "vigour", "min": 5, "max": 1 } }),
            "min past max",
        ),
        (
            json!({ "counter": { "name": "trust" } }),
            "a counter with no bound",
        ),
        (
            json!({ "counter": { "name": "Trust", "min": 1 } }),
            "a bad name",
        ),
        (
            json!({ "flag": "lamp", "not": { "flag": "x" } }),
            "two forms",
        ),
        (json!({}), "no form"),
        (json!({ "all": [] }), "an empty list"),
        (json!({ "when": { "flag": "x" } }), "an unknown form"),
    ] {
        assert!(parse(value.clone()).is_err(), "{why}: {value} parsed");
    }
    let mut nest = json!({ "flag": "deep" });
    for _ in 1..MAX_DEPTH {
        nest = json!({ "not": nest });
    }
    assert!(parse(nest.clone()).is_ok(), "8 deep parses");
    let error = parse(json!({ "all": [nest] })).unwrap_err();
    assert!(error.contains("at most 8 deep"), "{error}");
    let long: Vec<_> = (0..=MAX_LIST).map(|_| json!({ "flag": "x" })).collect();
    let error = parse(json!({ "any": long })).unwrap_err();
    assert!(error.contains("at most 32"), "{error}");
}

#[test]
fn the_item_form_counts_the_bag_and_the_worn() {
    use crate::{Inventory, Item, ItemBase, ItemPlace, KitPlugins, move_item};
    let mut world = World::new();
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    for (id, base) in [
        ("net", json!({ "name": "Net", "icon": "net", "stack": 9 })),
        (
            "ring",
            json!({ "name": "Ring", "icon": "ring", "slot": "ring" }),
        ),
    ] {
        let base: ItemBase = serde_json::from_value(base).unwrap();
        world
            .resource_mut::<tungsten_core::DataRegistry>()
            .insert(id, base);
    }
    let fisher = world.spawn_with((Inventory::new(4)
        .with_slot("hand", "ring")
        .with_item(Item::new("net").with_count(3))
        .with_item(Item::new("ring")),));
    move_item(
        &mut world,
        fisher,
        ItemPlace::Cell(1),
        ItemPlace::worn("hand"),
    )
    .unwrap();
    let keeper = world.spawn_with((Inventory::new(2).with_item(Item::new("net")),));
    let at = |value: serde_json::Value| condition(value).holds(&world, Some(fisher), Some(keeper));
    assert!(at(json!({ "item": { "id": "net", "min": 3 } })));
    assert!(!at(json!({ "item": { "id": "net", "min": 4 } })));
    assert!(at(json!({ "item": { "id": "net", "min": 1, "max": 3 } })));
    assert!(
        at(json!({ "item": { "id": "ring" } })),
        "the worn count, at least 1 with no bound"
    );
    assert!(!at(json!({ "item": { "id": "ring", "max": 0 } })));
    assert!(
        at(json!({ "item": { "id": "net", "max": 1, "target": "other" } })),
        "the other's bag"
    );
    assert!(!at(json!({ "item": { "id": "lure" } })));
    assert!(
        !condition(json!({ "item": { "id": "net" } })).holds(&world, None, None),
        "no subject holds no form"
    );
    assert_eq!(
        condition(json!({ "item": { "id": "net", "min": 3 } })),
        Condition::item("net", Some(3), None)
    );
    for (value, why) in [
        (
            json!({ "item": { "id": "net", "target": "game" } }),
            "a bag is an entity's",
        ),
        (
            json!({ "item": { "id": "net", "min": 4, "max": 3 } }),
            "`min` 4 exceeds `max` 3",
        ),
    ] {
        let error = parse(value.clone()).unwrap_err();
        assert!(error.contains(why), "{value}: {error}");
    }
    let missing = condition(json!({ "all": [{ "item": { "id": "lure" } }] }))
        .check(&world, "when")
        .unwrap_err();
    assert_eq!(missing.field, "when.all.0.item.id");
    assert!(condition(json!({ "item": { "id": "net", "target": "other" } })).reads_other());
}

#[test]
fn the_stance_form_reads_from_either_side() {
    use crate::ai::relations::tests::{bare_relations, place};
    use crate::ai::relations::{Relations, Stance};
    let mut world = World::new();
    bare_relations(&mut world);
    let watchman = world.spawn_with((Relations::new("watch"),));
    let brigand = world.spawn_with((Relations::new("brigands"),));
    let gone = world.spawn_with((Relations::new("brigands"),));
    world.despawn(gone);
    place(&mut world);
    let mine = condition(json!({ "stance": { "is": "hostile" } }));
    assert_eq!(mine, Condition::stance(Stance::Hostile));
    assert!(mine.holds(&world, Some(watchman), Some(brigand)));
    assert!(
        !mine.holds(&world, Some(brigand), Some(watchman)),
        "one-sided"
    );
    let theirs = condition(json!({ "stance": { "is": "hostile", "from": "other" } }));
    assert_eq!(theirs, Condition::stance(Stance::Hostile).for_other());
    assert!(theirs.holds(&world, Some(brigand), Some(watchman)));
    assert!(!theirs.holds(&world, Some(watchman), Some(brigand)));
    let calm = condition(json!({ "stance": { "is": ["neutral", "friendly"], "from": "self" } }));
    assert_eq!(
        calm,
        Condition::stance(Stance::Neutral).or_stance(Stance::Friendly)
    );
    assert!(calm.holds(&world, Some(brigand), Some(watchman)));
    assert!(!calm.holds(&world, Some(watchman), Some(brigand)));
    for (subject, other) in [
        (Some(watchman), None),
        (None, Some(brigand)),
        (Some(watchman), Some(gone)),
    ] {
        assert!(!mine.holds(&world, subject, other), "false without both");
        assert!(!calm.holds(&world, subject, other), "false without both");
    }
    for refused in [
        json!({ "stance": { "is": [] } }),
        json!({ "stance": { "is": "hostile", "from": "game" } }),
        json!({ "stance": { "is": "hostile", "target": "other" } }),
    ] {
        assert!(parse(refused.clone()).is_err(), "{refused}");
    }
}

#[test]
fn the_opinion_form_bands() {
    use crate::ai::relations::tests::{bare_relations, place};
    use crate::ai::relations::{Relations, set_opinion};
    let mut world = World::new();
    bare_relations(&mut world);
    let watchman = world.spawn_with((Relations::new("watch"),));
    let brigand = world.spawn_with((Relations::new("brigands"),));
    let stranger = world.spawn();
    let gone = world.spawn_with((Relations::new("brigands"),));
    world.despawn(gone);
    place(&mut world);
    set_opinion(&mut world, watchman, brigand, 40);
    set_opinion(&mut world, brigand, watchman, -40);
    let fond = condition(json!({ "opinion": { "min": 20, "max": 60 } }));
    assert_eq!(fond, Condition::opinion(Some(20), Some(60)));
    assert!(fond.holds(&world, Some(watchman), Some(brigand)));
    assert!(
        !fond.holds(&world, Some(brigand), Some(watchman)),
        "the subject's own"
    );
    let theirs = condition(json!({ "opinion": { "max": -20, "from": "other" } }));
    assert_eq!(theirs, Condition::opinion(None, Some(-20)).for_other());
    assert!(theirs.holds(&world, Some(watchman), Some(brigand)));
    assert!(!theirs.holds(&world, Some(brigand), Some(watchman)));
    let exact = condition(json!({ "opinion": { "min": 40, "max": 40, "from": "self" } }));
    assert!(
        exact.holds(&world, Some(watchman), Some(brigand)),
        "inclusive"
    );
    let none = condition(json!({ "opinion": { "min": 0, "max": 0 } }));
    assert!(
        none.holds(&world, Some(watchman), Some(stranger)),
        "none held reads 0"
    );
    for (subject, other) in [
        (Some(watchman), None),
        (None, Some(brigand)),
        (Some(watchman), Some(gone)),
    ] {
        assert!(!none.holds(&world, subject, other), "false without both");
    }
    for refused in [
        json!({ "opinion": {} }),
        json!({ "opinion": { "min": 30, "max": 20 } }),
        json!({ "opinion": { "min": -101 } }),
        json!({ "opinion": { "max": 101 } }),
        json!({ "opinion": { "min": 0, "from": "game" } }),
        json!({ "opinion": { "min": 0, "target": "other" } }),
    ] {
        assert!(parse(refused.clone()).is_err(), "{refused}");
    }
}

#[test]
fn the_tags_form_refuses_an_unknown_key() {
    let parsed = parse(json!({ "tags": { "nonee": ["team.enemy"] } }));
    assert!(
        parsed.as_ref().is_err_and(|error| error.contains("nonee")),
        "a misspelt key parsed, not refused by its name: {parsed:?}"
    );
}

// Sexton's grey-box kit: the clock's and the world's forms.

const HOUR: u64 = 3_600_000;
const MINUTE: u64 = 60_000;

/// A World on the sim clock, a world minute a step, with tags, stats,
/// effects and the spaces, on `calendar`: the `daily` curve (-1 at
/// midnight, 1 at 14:00), the weather `grey`, whose one state takes 3 off
/// the temperature, and a `corruption` that rises by its `seep` an hour.
fn clock_rig_on(calendar: serde_json::Value) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags([
            "season.winter",
            "weather.grey",
            "time.day",
            "time.night",
            "space.district",
            "space.cellar",
        ])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    SimPlugin::new()
        .with_calendar("days")
        .build(&mut schedule, &mut world);
    SpacesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let calendar: Calendar = serde_json::from_value(calendar).unwrap();
    let grey: Weather = serde_json::from_value(json!({
        "period": 6, "start": "grey", "states": { "grey": {
            "lines": [{ "stat": "temperature", "modifier": { "add": -3 } }],
            "wind": 2,
            "next": { "grey": 1 }
        } }
    }))
    .unwrap();
    let list: StatBoundsList = serde_json::from_value(json!({
        "corruption": { "min": 0, "max": 1, "rate": "seep" },
        "seep": { "min": -1, "max": 1 }
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert(
        "daily",
        Curve::new([(0.0, -1.0), (14.0, 1.0), (24.0, -1.0)]),
    );
    data.insert("grey", grey);
    data.insert("days", calendar);
    data.insert("decl", list);
    (world, schedule)
}

/// [`clock_rig_on`] a winter of 30 days, 4 degrees swinging 6 by `daily`
/// under `grey`, with the phases dawn (6), day (8), dusk (18) and night
/// (21), started: its first step run, at world time 0.
fn clock_rig() -> (World, Schedule) {
    let (mut world, mut schedule) = clock_rig_on(json!({
        "ratio": 3600,
        "start": { "hour": 0 },
        "seasons": [{ "name": "winter", "days": 30, "mean": 4, "swing": 6, "day": "daily", "weather": "grey" }],
        "phases": [
            { "name": "dawn", "at": 6 }, { "name": "day", "at": 8 },
            { "name": "dusk", "at": 18 }, { "name": "night", "at": 21 }
        ]
    }));
    tick(&mut world, &mut schedule);
    assert_eq!(world.resource::<SimClock>().now(), 0);
    (world, schedule)
}

fn tick(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

/// The clock set a world minute before `t` and stepped onto it, so the
/// world's weather is drawn to it.
fn jump(world: &mut World, schedule: &mut Schedule, t: u64) {
    world.resource_mut::<SimClock>().set_now(t - MINUTE);
    tick(world, schedule);
    assert_eq!(world.resource::<SimClock>().now(), t);
}

/// Steps to world time `t`, a world minute a step.
fn until(world: &mut World, schedule: &mut Schedule, t: u64) {
    while world.resource::<SimClock>().now() < t {
        tick(world, schedule);
    }
    assert_eq!(world.resource::<SimClock>().now(), t);
}

#[test]
fn a_phase_holds_in_its_phase_alone() {
    let (mut world, mut schedule) = clock_rig();
    let holds = |world: &World, value: serde_json::Value| condition(value).holds(world, None, None);
    for (hour, phase) in [
        (6.5, "dawn"),
        (8.0, "day"),
        (17.99, "day"),
        (19.0, "dusk"),
        (23.0, "night"),
        // The day's last phase runs past midnight to the next day's first.
        (24.0 + 3.0, "night"),
        (24.0 + 6.0, "dawn"),
    ] {
        let t = (hour * HOUR as f64).round() as u64 / MINUTE * MINUTE;
        jump(&mut world, &mut schedule, t);
        for name in ["dawn", "day", "dusk", "night"] {
            assert_eq!(
                holds(&world, json!({ "phase": name })),
                name == phase,
                "`{name}` at hour {hour}, in `{phase}`"
            );
        }
        assert_eq!(
            holds(&world, json!({ "phase": ["dusk", "night"] })),
            matches!(phase, "dusk" | "night"),
            "the list at hour {hour}"
        );
        assert!(
            !holds(&world, json!({ "phase": "noon" })),
            "a name the calendar has none of"
        );
        assert_eq!(
            holds(&world, json!({ "not": { "phase": "night" } })),
            phase != "night"
        );
    }
    // A name alone and a list each write back as they were read.
    for value in [
        json!({ "phase": "night" }),
        json!({ "phase": ["dusk", "night"] }),
    ] {
        assert_eq!(
            serde_json::to_value(condition(value.clone())).unwrap(),
            value
        );
    }
    assert_eq!(
        condition(json!({ "phase": ["night"] })),
        condition(json!({ "phase": "night" })),
        "a list of one is the name alone"
    );
}

#[test]
fn day_and_hour_bounds_hold_and_an_hour_range_wraps_midnight() {
    let (mut world, mut schedule) = clock_rig();
    let holds = |world: &World, value: serde_json::Value| condition(value).holds(world, None, None);
    let day = 24 * HOUR;
    // The day counts from 0 at world time 0, as `PhaseBegan` counts it.
    assert!(holds(&world, json!({ "day": { "max": 0 } })));
    assert!(!holds(&world, json!({ "day": { "min": 1 } })));
    jump(&mut world, &mut schedule, 3 * day - MINUTE);
    assert!(
        !holds(&world, json!({ "day": { "min": 3 } })),
        "day 2's last minute"
    );
    assert!(holds(&world, json!({ "day": { "min": 2, "max": 2 } })));
    jump(&mut world, &mut schedule, 3 * day);
    assert!(
        holds(&world, json!({ "day": { "min": 3 } })),
        "day 3's first"
    );
    assert!(holds(&world, json!({ "day": { "min": 3, "max": 9 } })));
    assert!(!holds(&world, json!({ "day": { "max": 2 } })));
    jump(&mut world, &mut schedule, 10 * day);
    assert!(!holds(&world, json!({ "day": { "min": 3, "max": 9 } })));

    let night = json!({ "hour": { "min": 22, "max": 5 } });
    let office = json!({ "hour": { "min": 9, "max": 17 } });
    for (hour, minute, in_night, in_office) in [
        (21, 59, false, false),
        (22, 0, true, false),
        (23, 30, true, false),
        (0, 0, true, false),
        (3, 0, true, false),
        (5, 0, true, false),
        (5, 1, false, false),
        (8, 59, false, false),
        (9, 0, false, true),
        (12, 0, false, true),
        (17, 0, false, true),
        (17, 1, false, false),
    ] {
        let t = 11 * day + hour * HOUR + minute * MINUTE;
        jump(&mut world, &mut schedule, t);
        assert_eq!(
            holds(&world, night.clone()),
            in_night,
            "22 to 5 at {hour}:{minute:02}"
        );
        assert_eq!(
            holds(&world, office.clone()),
            in_office,
            "9 to 17 at {hour}:{minute:02}"
        );
        // One bound alone: from it to the day's end, or from its start to it.
        assert_eq!(holds(&world, json!({ "hour": { "min": 22 } })), hour >= 22);
        assert_eq!(
            holds(&world, json!({ "hour": { "max": 5 } })),
            hour < 5 || (hour, minute) == (5, 0)
        );
    }
    // An f32 bound is written back as a float: `22.0`.
    let value =
        json!({ "all": [{ "day": { "min": 3 } }, { "hour": { "min": 22.0, "max": 5.0 } }] });
    assert_eq!(
        serde_json::to_value(condition(value.clone())).unwrap(),
        value
    );
}

#[test]
fn a_world_stat_reads_the_weathers_temperature_now() {
    let (mut world, mut schedule) = clock_rig();
    let holds = |world: &World, value: serde_json::Value| condition(value).holds(world, None, None);
    // 14:00: 4 + 6 by the curve's 1, less the weather's 3.
    jump(&mut world, &mut schedule, 14 * HOUR);
    assert_eq!(crate::sim::world_stat(&world, "temperature"), Some(7.0));
    assert!(holds(
        &world,
        json!({ "world": { "stat": "temperature", "min": 7 } })
    ));
    assert!(holds(
        &world,
        json!({ "world": { "stat": "temperature", "min": 5, "max": 7 } })
    ));
    assert!(!holds(
        &world,
        json!({ "world": { "stat": "temperature", "max": 6.5 } })
    ));
    // Midnight: 4 - 6 - 3.
    jump(&mut world, &mut schedule, 24 * HOUR);
    assert_eq!(crate::sim::world_stat(&world, "temperature"), Some(-5.0));
    assert!(holds(
        &world,
        json!({ "world": { "stat": "temperature", "max": -5 } })
    ));
    assert!(!holds(
        &world,
        json!({ "world": { "stat": "temperature", "min": -4.5 } })
    ));
    // A bound the value equals at the bound's own precision holds, as the
    // stat form's does: 01:00 reads a seventh's fraction no f32 holds.
    jump(&mut world, &mut schedule, 25 * HOUR);
    let exact = crate::sim::world_stat(&world, "temperature").unwrap();
    let bound = exact as f32;
    assert_ne!(f64::from(bound), exact, "a value between two f32s");
    assert!(holds(
        &world,
        json!({ "world": { "stat": "temperature", "min": bound, "max": bound } })
    ));
    // No bound: the world gives the stat; one it has no line on reads 0.
    assert!(holds(&world, json!({ "world": { "stat": "rain" } })));
    assert!(holds(
        &world,
        json!({ "world": { "stat": "rain", "max": 0 } })
    ));
    assert!(holds(
        &world,
        json!({ "world": { "stat": "wind", "min": 2, "max": 2 } })
    ));
    let value = json!({ "world": { "stat": "temperature", "min": -5.0 } });
    assert_eq!(
        serde_json::to_value(condition(value.clone())).unwrap(),
        value
    );
}

/// A space of `rect` carrying `tag`, with `stats`.
fn tagged_space(world: &mut World, rect: [f32; 4], tag: &str, stats: Stats) -> Entity {
    world.spawn_with((
        Space::new(SpaceShape::Rect(rect)),
        stats,
        Tags::new([tag]),
        SimState::new(),
    ))
}

/// A holder standing at `at`.
fn dweller(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with((
        Transform::from_position(at),
        Stats::new()
            .with("seep", 0.0)
            .with_bounds("seep", -1.0, 1.0),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ))
}

#[test]
fn a_space_stat_reads_its_targets_space_or_a_tagged_one_now() {
    let (mut world, mut schedule) = clock_rig();
    // A district whose corruption seeps up a tenth an hour, and a cellar
    // with none.
    let seeping = Stats::new()
        .with("corruption", 0.0)
        .with_bounds("corruption", 0.0, 1.0)
        .with("seep", 0.1)
        .with_bounds("seep", -1.0, 1.0);
    let district = tagged_space(
        &mut world,
        [0.0, 0.0, 100.0, 100.0],
        "space.district",
        seeping,
    );
    let still = Stats::new()
        .with("seep", 0.0)
        .with_bounds("seep", -1.0, 1.0);
    tagged_space(
        &mut world,
        [200.0, 0.0, 100.0, 100.0],
        "space.cellar",
        still,
    );
    let inside = dweller(&mut world, Vec2::new(50.0, 50.0));
    let outside = dweller(&mut world, Vec2::new(500.0, 500.0));
    tick(&mut world, &mut schedule);
    let from = world.resource::<SimClock>().now();
    assert_eq!(crate::sim::space_of(&world, inside), Some(district));
    let by_tag =
        |min: f64, tag: &str| json!({ "space": { "stat": "corruption", "min": min, "tag": tag } });
    let by_target =
        |target: &str| json!({ "space": { "stat": "corruption", "min": 0.42, "target": target } });
    let holds = |world: &World, value: serde_json::Value, subject: Entity, other: Entity| {
        condition(value).holds(world, Some(subject), Some(other))
    };

    until(&mut world, &mut schedule, from + 3 * HOUR);
    assert!(
        !holds(&world, by_tag(0.42, "space.district"), inside, outside),
        "0.3 at three hours"
    );
    assert!(!holds(&world, by_target("self"), inside, outside));

    // Half past four, between the district's events: 0.45 by the pass's
    // read, where its `Stats` still mirror an event before.
    until(&mut world, &mut schedule, from + 4 * HOUR + 30 * MINUTE);
    let mirrored = world
        .get::<Stats>(district)
        .unwrap()
        .get("corruption")
        .unwrap();
    assert!(mirrored < 0.42, "the mirror lags: {mirrored}");
    assert!(holds(
        &world,
        by_tag(0.42, "space.district"),
        inside,
        outside
    ));
    assert!(!holds(
        &world,
        by_tag(0.46, "space.district"),
        inside,
        outside
    ));
    assert!(holds(
        &world,
        json!({ "space": { "stat": "corruption", "max": 0.46, "tag": "space.district" } }),
        inside,
        outside
    ));
    assert!(!holds(
        &world,
        json!({ "space": { "stat": "corruption", "max": 0.3, "tag": "space.district" } }),
        inside,
        outside
    ));
    // A tagged space without the stat, and a tag no space carries.
    assert!(!holds(&world, by_tag(0.0, "space.cellar"), inside, outside));
    assert!(!holds(
        &world,
        json!({ "space": { "stat": "corruption", "tag": "space.cellar" } }),
        inside,
        outside
    ));
    assert!(!holds(&world, by_tag(0.0, "space.attic"), inside, outside));
    assert!(
        holds(
            &world,
            json!({ "space": { "stat": "corruption", "tag": "space" } }),
            inside,
            outside
        ),
        "a dotted parent"
    );
    // The target's own space: the one inside, by either side; the one
    // outdoors has no such stat around it. No target named reads the
    // subject's.
    assert!(holds(&world, by_target("self"), inside, outside));
    assert!(!holds(&world, by_target("self"), outside, inside));
    assert!(holds(&world, by_target("other"), outside, inside));
    assert!(!holds(&world, by_target("other"), inside, outside));
    assert!(holds(
        &world,
        json!({ "space": { "stat": "corruption", "min": 0.42 } }),
        inside,
        outside
    ));
    assert!(
        !condition(by_target("self")).holds(&world, None, Some(inside)),
        "no subject"
    );
    // It walks out: its space is the outdoors by the next step.
    world.get_mut::<Transform>(inside).unwrap().position = Vec2::new(500.0, 400.0);
    tick(&mut world, &mut schedule);
    assert!(!holds(&world, by_target("self"), inside, outside));
    assert!(
        holds(&world, by_tag(0.42, "space.district"), inside, outside),
        "the district's still"
    );

    for value in [
        json!({ "space": { "stat": "corruption", "min": 0.5, "target": "self" } }),
        json!({ "space": { "stat": "corruption", "max": 0.5, "target": "other" } }),
        json!({ "space": { "stat": "corruption", "min": 0.5, "tag": "space.district" } }),
    ] {
        assert_eq!(
            serde_json::to_value(condition(value.clone())).unwrap(),
            value
        );
    }
    assert_eq!(
        serde_json::to_value(condition(json!({ "space": { "stat": "corruption" } }))).unwrap(),
        json!({ "space": { "stat": "corruption", "target": "self" } })
    );
}

#[test]
fn the_clock_and_world_forms_hold_none_without_a_clock_or_a_world() {
    let forms = || {
        [
            json!({ "phase": "night" }),
            json!({ "day": { "min": 0 } }),
            json!({ "hour": { "min": 0 } }),
            json!({ "world": { "stat": "temperature" } }),
            json!({ "space": { "stat": "corruption", "target": "self" } }),
            json!({ "space": { "stat": "corruption", "tag": "space.district" } }),
        ]
    };
    // No clock at all, and a clock that has not run its first step.
    let mut bare = World::new();
    let nobody = bare.spawn();
    for started in [false, true] {
        for form in forms() {
            let form = condition(form);
            assert!(!form.holds(&bare, Some(nobody), None), "{form:?}");
            assert!(Condition::not(form).holds(&bare, Some(nobody), None));
        }
        if !started {
            bare.insert_resource(SimClock::new());
        }
    }
    // A clock on a calendar with no phases and no world: its day and hour
    // alone.
    let (mut world, mut schedule) = clock_rig_on(json!({
        "ratio": 3600, "seasons": [{ "name": "winter", "days": 30 }]
    }));
    tick(&mut world, &mut schedule);
    let lodger = dweller(&mut world, Vec2::ZERO);
    let ghost = world.spawn();
    tick(&mut world, &mut schedule);
    let holds =
        |value: serde_json::Value| condition(value).holds(&world, Some(lodger), Some(ghost));
    assert!(!holds(json!({ "phase": "night" })), "no phases");
    assert!(
        !holds(json!({ "world": { "stat": "temperature" } })),
        "no world"
    );
    assert!(holds(json!({ "day": { "min": 0 } })));
    assert!(holds(json!({ "hour": { "min": 0 } })));
    // A target outdoors, one that is no holder and no space tagged so.
    assert!(!holds(
        json!({ "space": { "stat": "corruption", "target": "self" } })
    ));
    assert!(!holds(
        json!({ "space": { "stat": "corruption", "target": "other" } })
    ));
    assert!(!holds(
        json!({ "space": { "stat": "corruption", "tag": "space.district" } })
    ));
}

/// A storyteller's check reads its events at the check's own time: each of
/// the clock's and the world's forms holds by the time it is given, on each
/// side of a bound, whatever the clock reads, and `holds` is `holds_at` now.
#[test]
fn holds_at_reads_the_clock_and_world_forms_at_its_time() {
    let (mut world, mut schedule) = clock_rig();
    let seeping = Stats::new()
        .with("corruption", 0.0)
        .with_bounds("corruption", 0.0, 1.0)
        .with("seep", 0.1)
        .with_bounds("seep", -1.0, 1.0);
    tagged_space(
        &mut world,
        [0.0, 0.0, 100.0, 100.0],
        "space.district",
        seeping,
    );
    let inside = dweller(&mut world, Vec2::new(50.0, 50.0));
    tick(&mut world, &mut schedule);
    let from = world.resource::<SimClock>().now();
    // 04:30 of day 0, in the night that runs to dawn at 06:00.
    until(&mut world, &mut schedule, from + 4 * HOUR + 30 * MINUTE);
    let now = world.resource::<SimClock>().now();
    let day = 24 * HOUR;
    let at = |world: &World, value: serde_json::Value, t: u64| {
        condition(value).holds_at(world, Some(inside), None, t)
    };
    let phase = |name: &str| json!({ "phase": name });
    // A phase, each side of dawn's start, ahead of now, and the day before.
    assert!(at(&world, phase("night"), 6 * HOUR - MINUTE));
    assert!(!at(&world, phase("night"), 6 * HOUR));
    assert!(at(&world, phase("dawn"), 6 * HOUR));
    assert!(at(&world, phase("day"), 12 * HOUR));
    assert!(at(&world, phase("night"), 0), "behind now");
    // A day, each side of midnight.
    let second = json!({ "day": { "min": 1, "max": 1 } });
    assert!(!at(&world, second.clone(), day - MINUTE));
    assert!(at(&world, second.clone(), day));
    assert!(at(&world, second.clone(), 2 * day - MINUTE));
    assert!(!at(&world, second, 2 * day));
    // An hour's range that wraps midnight, each side of both its bounds.
    let small = json!({ "hour": { "min": 22, "max": 5 } });
    assert!(!at(&world, small.clone(), 22 * HOUR - MINUTE));
    assert!(at(&world, small.clone(), 22 * HOUR));
    assert!(at(&world, small.clone(), day + 5 * HOUR));
    assert!(!at(&world, small.clone(), day + 5 * HOUR + MINUTE));
    assert!(!at(&world, small, 12 * HOUR), "noon, with now inside it");
    // The district's stat by its span: 0.41 at 04:06, 0.45 now, 0.5 at
    // 05:00, which no event of its has reached.
    let seeped = |min: f64| json!({ "space": { "stat": "corruption", "min": min, "tag": "space.district" } });
    assert!(!at(&world, seeped(0.42), from + 4 * HOUR + 6 * MINUTE));
    assert!(at(&world, seeped(0.42), now));
    assert!(!at(&world, seeped(0.48), now));
    assert!(at(&world, seeped(0.48), from + 5 * HOUR));
    let own = json!({ "space": { "stat": "corruption", "min": 0.48, "target": "self" } });
    assert!(!at(&world, own.clone(), now));
    assert!(at(&world, own, from + 5 * HOUR), "the target's own space");
    // The lists and `not` pass the time on.
    let morning = json!({ "all": [{ "day": { "min": 1 } }, { "hour": { "min": 5, "max": 7 } }] });
    assert!(!at(&world, morning.clone(), 6 * HOUR), "day 0's");
    assert!(at(&world, morning.clone(), day + 6 * HOUR));
    assert!(!at(&world, morning, day + 8 * HOUR));
    let either = json!({ "any": [{ "phase": "dusk" }, { "day": { "min": 3 } }] });
    assert!(!at(&world, either.clone(), 12 * HOUR));
    assert!(at(&world, either.clone(), 19 * HOUR));
    assert!(at(&world, either, 3 * day + 12 * HOUR));
    let waking = json!({ "not": { "phase": "night" } });
    assert!(!at(&world, waking.clone(), now));
    assert!(at(&world, waking, 7 * HOUR));

    // The world's stat, at two hours the weather is drawn to: 14:00 of day
    // 0 reads 7 and midnight -5, with the clock at 14:00 of day 1.
    jump(&mut world, &mut schedule, day + 14 * HOUR);
    let warm = json!({ "world": { "stat": "temperature", "min": 7 } });
    let cold = json!({ "world": { "stat": "temperature", "max": -5 } });
    assert!(at(&world, warm.clone(), 14 * HOUR));
    assert!(!at(&world, warm.clone(), day));
    assert!(at(&world, cold.clone(), day));
    assert!(!at(&world, cold.clone(), 14 * HOUR));

    // `holds` is `holds_at` the clock's now, form by form.
    let now = world.resource::<SimClock>().now();
    for value in [
        phase("day"),
        phase("night"),
        json!({ "day": { "min": 1, "max": 1 } }),
        json!({ "day": { "min": 2 } }),
        json!({ "hour": { "min": 9, "max": 17 } }),
        json!({ "hour": { "min": 22, "max": 5 } }),
        warm,
        cold,
        seeped(0.42),
        json!({ "space": { "stat": "corruption", "max": 0.3, "target": "self" } }),
        json!({ "not": { "phase": "night" } }),
    ] {
        let form = condition(value);
        assert_eq!(
            form.holds(&world, Some(inside), None),
            form.holds_at(&world, Some(inside), None, now),
            "{form:?}"
        );
    }

    // Without a clock, or before its first step, no time holds a form.
    let mut bare = World::new();
    let nobody = bare.spawn();
    for started in [false, true] {
        for value in [
            json!({ "phase": "night" }),
            json!({ "day": { "min": 0 } }),
            json!({ "hour": { "min": 0 } }),
            json!({ "world": { "stat": "temperature" } }),
            json!({ "space": { "stat": "corruption", "target": "self" } }),
        ] {
            let form = condition(value);
            for t in [0, 12 * HOUR, 3 * day] {
                assert!(!form.holds_at(&bare, Some(nobody), None, t), "{form:?}");
            }
        }
        if !started {
            bare.insert_resource(SimClock::new());
        }
    }
}

#[test]
fn the_new_forms_refuse_bad_bounds_at_the_check() {
    for (refused, why) in [
        (json!({ "phase": "" }), "phase"),
        (json!({ "phase": [] }), "at least one"),
        (json!({ "phase": ["dusk", "Night"] }), "`Night`"),
        (json!({ "phase": { "is": "night" } }), "phase"),
        (json!({ "day": {} }), "`min`, `max` or both"),
        (json!({ "day": { "min": -1 } }), "at least 0"),
        (
            json!({ "day": { "min": 5, "max": 2 } }),
            "`min` 5 exceeds `max` 2",
        ),
        (json!({ "day": { "min": 1.5 } }), "invalid type"),
        (
            json!({ "day": { "min": 1, "target": "game" } }),
            "unknown field",
        ),
        (json!({ "hour": {} }), "`min`, `max` or both"),
        (json!({ "hour": { "min": -1 } }), "at least 0"),
        (json!({ "hour": { "max": -0.5 } }), "at least 0"),
        (
            json!({ "hour": { "min": 1, "of": "day" } }),
            "unknown field",
        ),
        (json!({ "world": { "min": 1 } }), "missing field `stat`"),
        (json!({ "world": { "stat": "Heat" } }), "`Heat`"),
        (
            json!({ "world": { "stat": "temperature", "min": 5, "max": 2 } }),
            "`min` 5 exceeds `max` 2",
        ),
        (
            json!({ "world": { "stat": "temperature", "target": "self" } }),
            "unknown field",
        ),
        (json!({ "space": { "min": 1 } }), "missing field `stat`"),
        (json!({ "space": { "stat": "" } }), "``"),
        (
            json!({ "space": { "stat": "corruption", "min": 2, "max": 1 } }),
            "`min` 2 exceeds `max` 1",
        ),
        (
            json!({ "space": { "stat": "corruption", "target": "self", "tag": "space.district" } }),
            "one of `target` and `tag`",
        ),
        (
            json!({ "space": { "stat": "corruption", "target": "game" } }),
            "game",
        ),
        (
            json!({ "space": { "stat": "corruption", "tag": "Space District" } }),
            "`Space District`",
        ),
    ] {
        let parsed = parse(refused.clone());
        assert!(
            parsed.as_ref().is_err_and(|error| error.contains(why)),
            "{refused}: wanted `{why}`, got {parsed:?}"
        );
    }
    // An hour range's `min` may exceed its `max`: it wraps.
    assert!(parse(json!({ "hour": { "min": 22, "max": 5 } })).is_ok());

    // The load's check: a space form's stat and tag declared; the clock's
    // and the world's forms name nothing the data declares.
    let mut world = World::new();
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags(["space.district"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    let list: StatBoundsList =
        serde_json::from_value(json!({ "corruption": { "min": 0, "max": 1 } })).unwrap();
    world.resource_mut::<DataRegistry>().insert("decl", list);
    for fine in [
        json!({ "phase": "noon" }),
        json!({ "day": { "min": 3 } }),
        json!({ "hour": { "max": 5 } }),
        json!({ "world": { "stat": "temperature" } }),
        json!({ "space": { "stat": "corruption", "tag": "space.district" } }),
        json!({ "space": { "stat": "corruption", "target": "other" } }),
    ] {
        assert!(
            condition(fine.clone()).check(&world, "when").is_ok(),
            "{fine}"
        );
    }
    let error =
        condition(json!({ "any": [{ "space": { "stat": "rot", "tag": "space.district" } }] }))
            .check(&world, "when")
            .unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.kind, error.id.as_str()),
        ("when.any.0.space.stat", "stat", "rot")
    );
    let error = condition(json!({ "space": { "stat": "corruption", "tag": "space.attic" } }))
        .check(&world, "when")
        .unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.kind, error.id.as_str()),
        ("when.space.tag", "tag", "space.attic")
    );
    // A world form's stat is one the world gives: a weather line's too.
    for fine in ["temperature", "rain", "wind", "light"] {
        assert!(
            condition(json!({ "world": { "stat": fine } }))
                .check(&world, "when")
                .is_ok(),
            "{fine}"
        );
    }
    let error = condition(json!({ "not": { "world": { "stat": "temprature", "max": 6 } } }))
        .check(&world, "when")
        .unwrap_err();
    assert_eq!(
        (error.field.as_str(), error.id.as_str()),
        ("when.not.world.stat", "temprature")
    );
    assert!(error.kind.starts_with("world stat"), "{}", error.kind);
    // The space form reads the other entity only by its `other` target.
    assert!(
        condition(json!({ "space": { "stat": "corruption", "target": "other" } })).reads_other()
    );
    for form in [
        json!({ "space": { "stat": "corruption", "target": "self" } }),
        json!({ "space": { "stat": "corruption", "tag": "space.district" } }),
        json!({ "phase": "night" }),
        json!({ "day": { "min": 3 } }),
        json!({ "hour": { "max": 5 } }),
        json!({ "world": { "stat": "temperature" } }),
    ] {
        assert!(!condition(form.clone()).reads_other(), "{form}");
    }
}
