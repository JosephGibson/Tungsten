//! The simulation design's worked examples as kit tests (redo 8.9): each
//! table's world times to the minute and its values to its decimals.

use super::*;
use glam::Vec2;
use serde_json::json;
use tungsten_core::{CommandBuffer, DataRef, DataRegistry, Entity, PluginSet, Stage, Time, World};

use crate::damage::effects::{Effect, EffectRequest, Effects, end_effect};
use crate::damage::health::Health;
use crate::damage::kinds::DamageTypes;
use crate::foundation::curve::Curve;
use crate::foundation::stats::{StatBoundsList, Stats};
use crate::foundation::tags::{Tags, TagsPlugin};
use crate::items::base::ItemBase;
use crate::items::inventory::{Inventory, use_item_at};
use crate::items::item::Item;
use crate::overlap::grid::{Blow, strike};
use crate::sim::{Space, SpaceShape, SpacesPlugin};
use crate::{Interaction, KitPlugins};

const STEP: f32 = 1.0 / 60.0;
/// World milliseconds in a minute and in an hour.
const MINUTE: u64 = 60_000;
const HOUR: u64 = 3_600_000;

/// World time `h:m` on the first day, or the next for an hour past 24.
fn at(h: u64, m: u64) -> u64 {
    h * HOUR + m * MINUTE
}

/// `t` to the nearest minute, as `h:m` past the first midnight.
fn minute(t: u64) -> (u64, u64) {
    let minutes = (t + MINUTE / 2) / MINUTE;
    (minutes / 60, minutes % 60)
}

/// `x` to `places` decimals.
fn round(x: f64, places: i32) -> f64 {
    let scale = 10_f64.powi(places);
    (x * scale).round() / scale
}

/// §10.1's World: the kit's set and the sim's, a calendar a world minute a
/// step from 13:00, the damage type `cut`, the humanoid, the statuses, the
/// rule that cuts flesh and the bandage.
fn foot_rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    let kit: PluginSet =
        KitPlugins::set()
            .without::<TagsPlugin>()
            .with(TagsPlugin::new().with_tags([
                "body.flesh",
                "status.asleep",
                "status.bleeding",
                "status.exposure",
                "status.immunity",
            ]));
    kit.build(&mut schedule, &mut world);
    PluginSet::new()
        .with(SimPlugin::new().with_calendar("days"))
        .with(BodyPlugin)
        .build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 13 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    let types: DamageTypes = serde_json::from_value(json!({ "cut": {} })).unwrap();
    let plan: BodyPlan = serde_json::from_value(json!({ "sites": {
        "head": { "cover": 0.08 },
        "torso": { "cover": 0.32 },
        "leg.left": { "cover": 0.11, "capacity": { "moving": 0.25 } },
        "foot.left": { "cover": 0.03, "capacity": { "moving": 0.25 } }
    } }))
    .unwrap();
    let declared: StatBoundsList = serde_json::from_value(json!({
        "blood": { "min": 0, "max": 1, "rate": "blood_rate" },
        "blood_rate": { "min": -10, "max": 10 },
        "moving": { "min": 0, "max": 1, "from": { "capacity": "moving" } }
    }))
    .unwrap();
    let rule: Interaction = serde_json::from_value(json!({
        "stimulus": "cut",
        "on": { "all": ["body.flesh"] },
        "outputs": [
            { "build": { "status": "laceration", "amount": 0.6 } },
            { "build": { "status": "bleeding", "amount": 0.6 } },
            { "build": { "status": "exposure", "amount": 0.02 } }
        ]
    }))
    .unwrap();
    let bandage: ItemBase = serde_json::from_value(json!({
        "name": "Bandage", "icon": "bandage",
        "use": [{ "effect": { "id": "bandage", "amount": 0.01 } }]
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert("fantasy", types);
    data.insert("humanoid", plan);
    data.insert("pell", declared);
    data.insert("cut_flesh", rule);
    data.insert("bandage", bandage);
    data.insert("identity", Curve::new([(0.0, 0.0), (1.0, 1.0)]));
    let scaled = json!({ "curve": "identity", "into": ["modifiers"] });
    let with = |status: &str| json!({ "all": [status] });
    for (id, effect) in [
        (
            "laceration",
            json!({ "intensity": { "max": 1, "rate": -0.04 }, "impair": 0.5, "scale": scaled }),
        ),
        (
            "bleeding",
            json!({
                "intensity": { "max": 1, "rate": -0.2 },
                "scale": scaled,
                "modifiers": [{ "stat": "blood_rate", "modifier": { "add": -0.5 } }]
            }),
        ),
        (
            "exposure",
            json!({
                "intensity": { "max": 1, "rate": 0.08 },
                "bands": [{ "at": 0.62, "enter": [
                    { "build": { "status": "infection", "amount": 0.05 } },
                    { "build": { "status": "immunity", "amount": 0.01 } },
                    { "remove": "exposure" }
                ] }]
            }),
        ),
        (
            "infection",
            json!({ "intensity": { "max": 1, "rate": 0.1 } }),
        ),
        (
            "immunity",
            json!({
                "intensity": { "max": 1, "rate": 0.12 },
                "modifiers": [{
                    "stat": "status_rate", "modifier": { "pct": 0.25 },
                    "with": with("status.immunity"), "while": { "all": ["status.asleep"] }
                }],
                "bands": [{ "at": 1, "enter": [
                    { "remove": "infection" },
                    { "remove": "immunity" },
                    { "apply": { "status": "scar" } }
                ] }]
            }),
        ),
        ("scar", json!({ "intensity": { "max": 1, "rate": 0 } })),
        (
            "bandage",
            json!({
                "intensity": { "max": 1, "rate": 0.1 },
                "bands": [
                    { "at": 0.01, "lines": [
                        { "stat": "status_strength", "modifier": { "mul": 0.1 }, "with": with("status.bleeding") },
                        { "stat": "status_rate", "modifier": { "mul": 3 }, "with": with("status.bleeding") },
                        { "stat": "status_rate", "modifier": { "mul": 0.25 }, "with": with("status.exposure") }
                    ] },
                    { "at": 0.6, "lines": [
                        { "stat": "status_rate", "modifier": { "mul": 1.5 }, "with": with("status.exposure") }
                    ] }
                ]
            }),
        ),
        ("asleep", json!({ "grant": ["status.asleep"] })),
    ] {
        let effect: Effect =
            serde_json::from_value(effect).unwrap_or_else(|error| panic!("{id}: {error}"));
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    (world, schedule)
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(STEP);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

fn now(world: &World) -> u64 {
    world.resource::<SimClock>().now()
}

/// Steps until the clock reads `t`.
fn until(world: &mut World, schedule: &mut Schedule, t: u64) {
    while now(world) < t {
        step(world, schedule);
    }
    assert_eq!(now(world), t, "the steps land on whole minutes");
}

/// Pell: flesh, blood full, whole, on a 0-minute phase, with a bandage;
/// each stat bounded as the declarations bound it, as a scene's load does.
fn spawn_pell(world: &mut World) -> Entity {
    world.spawn_with((
        Health::new(100.0),
        Tags::new(["body.flesh"]),
        Stats::new()
            .with("blood", 1.0)
            .with_bounds("blood", 0.0, 1.0)
            .with("blood_rate", 0.02)
            .with_bounds("blood_rate", -10.0, 10.0)
            .with("moving", 1.0)
            .with_bounds("moving", 0.0, 1.0),
        SimState::new().with_phase(0.0),
        Body::new("humanoid"),
        Inventory::new(2).with_item(Item::new("bandage")),
    ))
}

/// 14:00: the glass's hit at the foot, a step before, landing as the
/// clock reads 14:00.
fn cut_at_two(world: &mut World, schedule: &mut Schedule, pell: Entity) {
    until(world, schedule, at(13, 59));
    let glass = world.spawn_with((HitSite::new("foot.left"),));
    let cut = Tags::new(["cut"]);
    strike(
        world,
        &Blow {
            hitter: glass,
            target: pell,
            hitter_at: Vec2::ZERO,
            target_at: Vec2::ZERO,
            relative: Vec2::ZERO,
            damage: 12.0,
            tags: &cut,
            typed: None,
            knockback: 0.0,
        },
    );
    step(world, schedule);
    assert_eq!(now(world), at(14, 0));
}

/// The serial of `pell`'s instance of `id`, at its site.
fn instance(world: &World, pell: Entity, id: &str) -> Option<(u64, Option<String>)> {
    let body = world.get::<Body>(pell)?;
    world
        .get::<Effects>(pell)?
        .instances()
        .find(|i| i.effect().id() == Some(id))
        .map(|i| (i.serial(), body.site_of(i.serial()).map(str::to_owned)))
}

fn state(world: &World, pell: Entity) -> &SimState {
    world.get::<SimState>(pell).unwrap()
}

/// `id`'s intensity at `t`, by its span.
fn status_at(world: &World, pell: Entity, id: &str, t: u64) -> f64 {
    let (serial, _) = instance(world, pell, id).unwrap_or_else(|| panic!("no {id}"));
    state(world, pell).status_value(serial, t).unwrap()
}

/// The world time `id`'s span reaches `level`, rising or falling.
fn status_reaches(world: &World, pell: Entity, id: &str, level: f32, rising: bool) -> u64 {
    let (serial, _) = instance(world, pell, id).unwrap_or_else(|| panic!("no {id}"));
    state(world, pell)
        .status_of(serial)
        .unwrap()
        .span
        .crossing(f64::from(level), rising, false)
        .unwrap_or_else(|| panic!("{id} never reaches {level}"))
}

/// `stat`'s value at `t`, by its span.
fn stat_at(world: &World, pell: Entity, stat: &str, t: u64) -> f64 {
    state(world, pell).value(stat, t).unwrap()
}

/// The rate a world hour `id`'s span holds now.
fn rate_of(world: &World, pell: Entity, id: &str) -> f64 {
    let (serial, _) = instance(world, pell, id).unwrap();
    match state(world, pell).status_of(serial).unwrap().span.motion {
        crate::foundation::spans::Motion::Rate(rate) => rate,
        other => panic!("{id} moves by {other:?}"),
    }
}

#[test]
fn a_foot_laceration_bandaged_and_infected_follows_its_table() {
    let (mut world, mut schedule) = foot_rig();
    let pell = spawn_pell(&mut world);
    cut_at_two(&mut world, &mut schedule, pell);
    step(&mut world, &mut schedule);
    // 14:00: three sited statuses at the foot, blood falling on the grid,
    // the foot impaired 0.3.
    let foot = Some("foot.left".to_owned());
    for (id, x) in [("laceration", 0.6), ("bleeding", 0.6), ("exposure", 0.02)] {
        assert_eq!(
            instance(&world, pell, id).unwrap().1,
            foot,
            "{id} at the foot"
        );
        assert_eq!(round(status_at(&world, pell, id, at(14, 0)), 4), x, "{id}");
    }
    assert_eq!(round(rate_of(&world, pell, "laceration"), 4), -0.04);
    assert_eq!(round(rate_of(&world, pell, "exposure"), 4), 0.08);
    let moving = f64::from(world.get::<Stats>(pell).unwrap().base("moving").unwrap());
    assert_eq!(round(moving, 4), 0.925, "1 − 0.25 × 0.5 × 0.6");
    // 14:00–15:00: the grid holds blood's rate, 0.02 − 0.5 × bleeding.
    until(&mut world, &mut schedule, at(14, 59));
    assert!(use_item_at(&mut world, pell, 0, pell, "foot.left"));
    step(&mut world, &mut schedule);
    assert_eq!(round(stat_at(&world, pell, "blood", at(15, 0)), 4), 0.7575);
    step(&mut world, &mut schedule);
    // 15:00: the bandage at the foot, its clean band's lines on bleeding
    // and exposure there.
    assert_eq!(instance(&world, pell, "bandage").unwrap().1, foot);
    assert_eq!(
        round(status_at(&world, pell, "bandage", at(15, 0)), 4),
        0.01
    );
    assert_eq!(round(rate_of(&world, pell, "bandage"), 4), 0.1);
    assert_eq!(
        round(status_at(&world, pell, "bleeding", at(15, 0)), 4),
        0.4
    );
    assert_eq!(round(rate_of(&world, pell, "bleeding"), 4), -0.6);
    assert_eq!(
        round(status_at(&world, pell, "exposure", at(15, 0)), 4),
        0.1
    );
    assert_eq!(round(rate_of(&world, pell, "exposure"), 4), 0.02);
    // 15:40: bleeding reaches 0 and ends; blood recovers at +0.02, full at
    // 03:34.
    let clotted = status_reaches(&world, pell, "bleeding", 0.0, false);
    assert_eq!(minute(clotted), (15, 40));
    until(&mut world, &mut schedule, at(15, 41));
    assert!(
        instance(&world, pell, "bleeding").is_none(),
        "bleeding ended"
    );
    assert_eq!(round(stat_at(&world, pell, "blood", clotted), 4), 0.7619);
    // 20:54: the dirt crosses 0.6, its dirty band in the clean one's place.
    let dirty = status_reaches(&world, pell, "bandage", 0.6, true);
    assert_eq!(minute(dirty), (20, 54));
    assert_eq!(round(status_at(&world, pell, "exposure", dirty), 3), 0.218);
    until(&mut world, &mut schedule, at(20, 55));
    assert_eq!(round(rate_of(&world, pell, "exposure"), 4), 0.12);
    // 22:00: Pell sleeps.
    until(&mut world, &mut schedule, at(22, 0));
    EffectRequest::new(pell, DataRef::by_id("asleep")).apply(&mut world);
    // 00:15: exposure crosses its 0.62 and ends; infection and immunity at
    // the foot, immunity at +0.15 asleep.
    let crossed = status_reaches(&world, pell, "exposure", 0.62, true);
    assert_eq!(minute(crossed), (24, 15));
    until(&mut world, &mut schedule, at(24, 16));
    assert!(
        instance(&world, pell, "exposure").is_none(),
        "exposure ended"
    );
    for (id, x) in [("infection", 0.05), ("immunity", 0.01)] {
        assert_eq!(
            instance(&world, pell, id).unwrap().1,
            foot,
            "{id} at the foot"
        );
        assert_eq!(round(status_at(&world, pell, id, crossed), 4), x, "{id}");
    }
    assert_eq!(round(rate_of(&world, pell, "infection"), 4), 0.1);
    assert_eq!(round(rate_of(&world, pell, "immunity"), 4), 0.15);
    let full = state(&world, pell)
        .span_of(crate::foundation::stats::StatId::of("blood"))
        .unwrap()
        .crossing(1.0, true, false)
        .unwrap();
    assert_eq!(minute(full), (24 + 3, 34), "blood full");
    // 05:00: the laceration ends and the foot moves whole.
    let healed = status_reaches(&world, pell, "laceration", 0.0, false);
    assert_eq!(minute(healed), (24 + 5, 0));
    until(&mut world, &mut schedule, at(24 + 5, 1));
    assert!(instance(&world, pell, "laceration").is_none());
    assert_eq!(world.get::<Stats>(pell).unwrap().base("moving"), Some(1.0));
    // 06:00: Pell wakes, immunity 0.8725, back to +0.12.
    until(&mut world, &mut schedule, at(24 + 6, 0));
    assert_eq!(
        round(status_at(&world, pell, "immunity", at(24 + 6, 0)), 4),
        0.8725
    );
    assert!(end_effect(&mut world, pell, &DataRef::by_id("asleep")));
    step(&mut world, &mut schedule);
    assert_eq!(round(rate_of(&world, pell, "immunity"), 4), 0.12);
    // 07:04: immunity reaches 1.0 first, ending infection at 0.731 and
    // itself, and leaves a scar at the foot.
    let won = status_reaches(&world, pell, "immunity", 1.0, true);
    assert_eq!(minute(won), (24 + 7, 4));
    assert_eq!(round(status_at(&world, pell, "infection", won), 3), 0.731);
    until(&mut world, &mut schedule, at(24 + 7, 5));
    assert!(instance(&world, pell, "infection").is_none());
    assert!(instance(&world, pell, "immunity").is_none());
    assert_eq!(instance(&world, pell, "scar").unwrap().1, foot);
}

#[test]
fn unbandaged_exposure_crosses_at_21_30_and_awake_the_race_ends_at_08_30() {
    // Unbandaged: exposure at +0.08 crosses at 21:30.
    let (mut world, mut schedule) = foot_rig();
    let pell = spawn_pell(&mut world);
    cut_at_two(&mut world, &mut schedule, pell);
    step(&mut world, &mut schedule);
    let crossed = status_reaches(&world, pell, "exposure", 0.62, true);
    assert_eq!(minute(crossed), (21, 30));
    until(&mut world, &mut schedule, at(21, 31));
    assert!(instance(&world, pell, "exposure").is_none());
    assert!(instance(&world, pell, "immunity").is_some());
    // Bandaged and awake all night: the race ends at 08:30.
    let (mut world, mut schedule) = foot_rig();
    let pell = spawn_pell(&mut world);
    cut_at_two(&mut world, &mut schedule, pell);
    until(&mut world, &mut schedule, at(14, 59));
    assert!(use_item_at(&mut world, pell, 0, pell, "foot.left"));
    until(&mut world, &mut schedule, at(24, 16));
    assert_eq!(round(rate_of(&world, pell, "immunity"), 4), 0.12);
    let won = status_reaches(&world, pell, "immunity", 1.0, true);
    assert_eq!(minute(won), (24 + 8, 30));
    until(&mut world, &mut schedule, at(24 + 8, 31));
    assert!(instance(&world, pell, "infection").is_none());
    assert_eq!(
        instance(&world, pell, "scar").unwrap().1.as_deref(),
        Some("foot.left")
    );
}

/// §10.2's World: tags, stats, effects, the sim and the spaces, a world
/// minute a step from 20:00 in rain (0.8) and wind (10 m/s), outdoors 4 °C,
/// 3 from 21:00, 2.5 from 22:00, 2 from 23:00; the declarations of felt
/// temperature, wetness and body temperature, and the shack's.
fn night_rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags([
            "in.enclosed",
            "fire.lit",
            "wetness.damp",
            "wetness.wet",
            "wetness.soaked",
            "cold.chilled",
            "cold.hypothermic",
        ])
        .build(&mut schedule, &mut world);
    crate::foundation::stats::StatsPlugin::new().build(&mut schedule, &mut world);
    crate::damage::effects::EffectsPlugin.build(&mut schedule, &mut world);
    PluginSet::new()
        .with(SimPlugin::new().with_calendar("autumn"))
        .with(SpacesPlugin)
        .build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 20 },
        "seasons": [{ "name": "autumn", "days": 30, "swing": 1, "day": "evening", "weather": "drizzle" }]
    }))
    .unwrap();
    let drizzle: Weather = serde_json::from_value(json!({
        "period": 24, "start": "rain",
        "states": { "rain": { "lines": [{ "stat": "rain", "modifier": { "add": 0.8 } }], "wind": 10 } }
    }))
    .unwrap();
    let line = |stat: &str, pct: f32| json!({ "stat": stat, "modifier": { "pct": pct } });
    let declared: StatBoundsList = serde_json::from_value(json!({
        "felt": { "min": -50, "max": 60, "from": { "space": "temperature" }, "lines": [
            { "modifier": { "add": { "from": "insulation" } } },
            { "modifier": { "add": { "from": "wind_here", "curve": "chill" } }, "while": { "none": ["in.enclosed"] } }
        ] },
        "wind_here": { "min": 0, "max": 100, "from": { "space": "wind" } },
        "insulation": { "min": 0, "max": 50 },
        "wet": { "min": 0, "max": 1, "rate": "wet_rate", "bands": [
            { "above": 0.3, "gap": 0.02, "grant": ["wetness.damp"], "lines": [line("insulation", -0.2)] },
            { "above": 0.6, "gap": 0.02, "grant": ["wetness.wet"], "lines": [line("insulation", -0.4)] },
            { "above": 0.9, "gap": 0.02, "grant": ["wetness.soaked"], "lines": [line("insulation", -0.6)] }
        ] },
        "wet_rate": { "min": -5, "max": 5, "from": { "space": "rain", "curve": "wetting" },
                      "lines": [{ "modifier": { "add": -0.25 }, "while": { "all": ["in.enclosed"] } }] },
        "body": { "min": 25, "max": 45, "approach": { "target": "body_target", "rate": 0.8 }, "bands": [
            { "below": 36, "gap": 0.1, "grant": ["cold.chilled"] },
            { "below": 35, "gap": 0.1, "grant": ["cold.hypothermic"] }
        ] },
        "body_target": { "min": 25, "max": 45, "from": { "stat": "felt", "curve": "thermo" } },
        "temperature": { "min": -50, "max": 80, "approach": { "target": "temperature_target", "rate": "exchange" } },
        "temperature_target": { "min": -50, "max": 80, "from": { "space": "temperature" } },
        "exchange": { "min": 0, "max": 10 }
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("autumn", calendar);
    data.insert("drizzle", drizzle);
    data.insert("night", declared);
    data.insert(
        "evening",
        Curve::new([
            (0.0, 2.0),
            (20.0, 4.0),
            (21.0, 3.0),
            (22.0, 2.5),
            (23.0, 2.0),
        ]),
    );
    data.insert(
        "chill",
        Curve::new([(0.0, 0.0), (4.0, -2.0), (8.0, -4.0), (16.0, -7.0)]),
    );
    data.insert("wetting", Curve::new([(0.0, 0.0), (1.0, 0.6)]));
    data.insert(
        "thermo",
        Curve::new([
            (-10.0, 33.2),
            (0.0, 34.6),
            (5.0, 35.4),
            (10.0, 36.2),
            (15.0, 36.8),
            (20.0, 37.0),
        ]),
    );
    for (id, effect) in [
        ("in_enclosed", json!({ "grant": ["in.enclosed"] })),
        ("lit", json!({ "grant": ["fire.lit"] })),
    ] {
        let effect: Effect = serde_json::from_value(effect).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    (world, schedule)
}

/// `stats` with each pair, bounded as the night's declarations bound it.
fn night_stats(pairs: &[(&str, f32, f32, f32)]) -> Stats {
    let mut stats = Stats::new();
    for &(name, value, min, max) in pairs {
        stats = stats.with(name, value).with_bounds(name, min, max);
    }
    stats
}

/// Oda outdoors at 20:00, in light clothes; her shack at 6 °C, exchanging
/// 0.5 an hour, with its stove.
fn oda_and_shack(world: &mut World) -> (Entity, Entity, Entity) {
    let shack = world.spawn_with((
        Space::new(SpaceShape::Rect([0.0, 0.0, 100.0, 100.0]))
            .with_occupant_statuses([DataRef::by_id("in_enclosed")]),
        night_stats(&[
            ("temperature", 6.0, -50.0, 80.0),
            ("temperature_target", 0.0, -50.0, 80.0),
            ("exchange", 0.5, 0.0, 10.0),
        ]),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ));
    let stove: crate::sim::Contributes = serde_json::from_value(json!({
        "lines": [{ "stat": "temperature_target", "modifier": { "add": 14 }, "while": { "all": ["fire.lit"] } }]
    }))
    .unwrap();
    let stove = world.spawn_with((
        tungsten_core::Transform::from_position(Vec2::new(50.0, 50.0)),
        stove,
        Stats::new(),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ));
    let oda = world.spawn_with((
        tungsten_core::Transform::from_position(Vec2::new(-500.0, 50.0)),
        night_stats(&[
            ("felt", 0.0, -50.0, 60.0),
            ("wind_here", 0.0, 0.0, 100.0),
            ("insulation", 6.0, 0.0, 50.0),
            ("wet", 0.05, 0.0, 1.0),
            ("wet_rate", 0.0, -5.0, 5.0),
            ("body", 36.9, 25.0, 45.0),
            ("body_target", 0.0, 25.0, 45.0),
        ]),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ));
    (oda, shack, stove)
}

/// The world time `entity`'s span of `stat` crosses `level` from where it
/// stands: rising or falling, past it when `strict`.
fn crosses(
    world: &World,
    entity: Entity,
    stat: &str,
    level: f32,
    rising: bool,
    strict: bool,
) -> u64 {
    world
        .get::<SimState>(entity)
        .unwrap()
        .span_of(crate::foundation::stats::StatId::of(stat))
        .unwrap()
        .crossing(f64::from(level), rising, strict)
        .unwrap_or_else(|| panic!("{stat} never crosses {level}"))
}

/// `entity`'s `stat` at world time `t`, by its span.
fn value_at(world: &World, entity: Entity, stat: &str, t: u64) -> f64 {
    world
        .get::<SimState>(entity)
        .unwrap()
        .value(stat, t)
        .unwrap()
}

#[test]
fn a_cold_wet_night_follows_its_table() {
    let (mut world, mut schedule) = night_rig();
    let (oda, shack, stove) = oda_and_shack(&mut world);
    // 20:00: she leaves the mill; outdoors, no grid.
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert_eq!(now(&world), at(20, 1));
    assert_eq!(
        minute(crosses(&world, oda, "wet", 0.3, true, false)),
        (20, 31),
        "damp"
    );
    until(&mut world, &mut schedule, at(21, 1));
    assert_eq!(
        minute(crosses(&world, oda, "body", 36.0, false, false)),
        (21, 3),
        "chilled"
    );
    assert_eq!(
        minute(crosses(&world, oda, "wet", 0.6, true, false)),
        (21, 9),
        "wet"
    );
    // 21:30: into her shack, out of the wind, the grid on.
    until(&mut world, &mut schedule, at(21, 29));
    world
        .get_mut::<tungsten_core::Transform>(oda)
        .unwrap()
        .position = Vec2::new(30.0, 30.0);
    until(&mut world, &mut schedule, at(21, 31));
    assert_eq!(crate::sim::space_of(&world, oda), Some(shack));
    assert!(world.get::<Tags>(oda).unwrap().has("in.enclosed"));
    assert_eq!(
        round(value_at(&world, shack, "temperature", at(21, 30)), 1),
        4.7
    );
    assert_eq!(
        round(value_at(&world, oda, "body", at(21, 30)), 3),
        35.675,
        "its lowest"
    );
    let felt = world.get::<Stats>(oda).unwrap().get("felt").unwrap();
    assert_eq!(round(f64::from(felt), 2), 8.32);
    // 21:40: the stove lit, the shack's target 17 °C then.
    until(&mut world, &mut schedule, at(21, 40));
    EffectRequest::new(stove, DataRef::by_id("lit")).apply(&mut world);
    until(&mut world, &mut schedule, at(21, 41));
    assert_eq!(
        world.get::<Stats>(shack).unwrap().get("temperature_target"),
        Some(17.0)
    );
    // 22:16: she leaves `wetness.wet`; 22:47 `cold.chilled`; 23:28
    // `wetness.damp`.
    until(&mut world, &mut schedule, at(22, 15));
    assert_eq!(
        minute(crosses(&world, oda, "wet", 0.58, false, true)),
        (22, 16),
        "wet left"
    );
    until(&mut world, &mut schedule, at(22, 46));
    assert_eq!(
        minute(crosses(&world, oda, "body", 36.1, true, true)),
        (22, 47),
        "chilled left"
    );
    until(&mut world, &mut schedule, at(23, 27));
    assert_eq!(
        minute(crosses(&world, oda, "wet", 0.28, false, true)),
        (23, 28),
        "damp left"
    );
    until(&mut world, &mut schedule, at(23, 30));
    let tags = world.get::<Tags>(oda).unwrap();
    assert!(!tags.has("wetness.damp") && !tags.has("wetness.wet") && !tags.has("cold.chilled"));
}

#[test]
fn staying_outside_she_is_soaked_saturated_and_hypothermic() {
    let (mut world, mut schedule) = night_rig();
    let (oda, _, _) = oda_and_shack(&mut world);
    until(&mut world, &mut schedule, at(21, 10));
    assert_eq!(
        minute(crosses(&world, oda, "wet", 0.9, true, false)),
        (21, 46),
        "soaked"
    );
    until(&mut world, &mut schedule, at(21, 47));
    let saturated = world
        .get::<SimState>(oda)
        .unwrap()
        .span_of(crate::foundation::stats::StatId::of("wet"))
        .unwrap()
        .limit()
        .unwrap()
        .0;
    assert_eq!(minute(saturated), (21, 59), "saturated");
    until(&mut world, &mut schedule, at(22, 1));
    assert_eq!(
        minute(crosses(&world, oda, "body", 35.0, false, false)),
        (22, 53),
        "hypothermic"
    );
    until(&mut world, &mut schedule, at(22, 54));
    assert!(world.get::<Tags>(oda).unwrap().has("cold.hypothermic"));
    assert!(world.get::<Tags>(oda).unwrap().has("wetness.soaked"));
}

/// §10.4's World: tags, stats, effects, the sim at 1× (a world second a
/// step) from 22:00 and the spaces; outdoors −1 °C at 22:00 falling a
/// degree an hour to −5 at 02:00, −6 from 04:00, −5 at 06:00; the shack,
/// its stove's three hours of fuel and Pell asleep in bed with
/// `insulation`.
fn cold_rig(insulation: f32) -> (World, Schedule, Entity, Entity, Entity) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags([
            "fire.out",
            "status.asleep",
            "cold.chilled",
            "cold.hypothermic",
            "rested",
            "need.food.hungry",
        ])
        .build(&mut schedule, &mut world);
    crate::foundation::stats::StatsPlugin::new().build(&mut schedule, &mut world);
    crate::damage::effects::EffectsPlugin.build(&mut schedule, &mut world);
    PluginSet::new()
        .with(SimPlugin::new().with_calendar("winter"))
        .with(SpacesPlugin)
        .build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 60, "start": { "hour": 22 },
        "seasons": [{ "name": "winter", "days": 30, "swing": 1, "day": "cold_night" }]
    }))
    .unwrap();
    let declared: StatBoundsList = serde_json::from_value(json!({
        "temperature": { "min": -50, "max": 80, "approach": { "target": "temperature_target", "rate": "exchange" } },
        "temperature_target": { "min": -50, "max": 80, "from": { "space": "temperature" } },
        "exchange": { "min": 0, "max": 10 },
        "fuel": { "min": 0, "max": 10, "rate": "burn", "bands": [{ "below": 0, "grant": ["fire.out"] }] },
        "burn": { "min": -10, "max": 10 },
        "felt": { "min": -50, "max": 80, "from": { "space": "temperature" },
                  "lines": [{ "modifier": { "add": { "from": "insulation" } } }] },
        "insulation": { "min": 0, "max": 50 },
        "body": { "min": 25, "max": 45, "approach": { "target": "body_target", "rate": 0.8 }, "bands": [
            { "below": 36, "gap": 0.1, "grant": ["cold.chilled"] },
            { "below": 35, "gap": 0.1, "grant": ["cold.hypothermic"], "interrupt": "wake" }
        ] },
        "body_target": { "min": 25, "max": 45, "from": { "stat": "felt", "curve": "thermo" } },
        "rest": { "min": 0, "max": 1, "rate": "rest_rate", "bands": [{ "above": 1, "grant": ["rested"], "interrupt": "wake" }] },
        "rest_rate": { "min": -5, "max": 5 },
        "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [{ "below": 0.25, "gap": 0.02, "grant": ["need.food.hungry"] }] },
        "food_rate": { "min": -5, "max": 5 }
    }))
    .unwrap();
    let asleep: Effect = serde_json::from_value(json!({
        "grant": ["status.asleep"],
        "modifiers": [
            { "stat": "rest_rate", "modifier": { "add": 0.095 } },
            { "stat": "food_rate", "modifier": { "pct": -0.5 } }
        ]
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("winter", calendar);
    data.insert("cold", declared);
    data.insert("asleep", asleep);
    data.insert(
        "cold_night",
        Curve::new([
            (0.0, -3.0),
            (1.0, -4.0),
            (2.0, -5.0),
            (3.0, -5.0),
            (4.0, -6.0),
            (5.0, -6.0),
            (6.0, -5.0),
            (22.0, -1.0),
            (23.0, -2.0),
        ]),
    );
    data.insert(
        "thermo",
        Curve::new([
            (-10.0, 33.2),
            (0.0, 34.6),
            (5.0, 35.4),
            (10.0, 36.2),
            (15.0, 36.8),
            (20.0, 37.0),
        ]),
    );
    let shack = world.spawn_with((
        Space::new(SpaceShape::Rect([0.0, 0.0, 100.0, 100.0])),
        night_stats(&[
            ("temperature", 15.0, -50.0, 80.0),
            ("temperature_target", 0.0, -50.0, 80.0),
            ("exchange", 0.5, 0.0, 10.0),
        ]),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ));
    let lines: crate::sim::Contributes = serde_json::from_value(json!({
        "lines": [{ "stat": "temperature_target", "modifier": { "add": 14 }, "while": { "none": ["fire.out"] } }]
    }))
    .unwrap();
    let stove = world.spawn_with((
        tungsten_core::Transform::from_position(Vec2::new(80.0, 80.0)),
        lines,
        night_stats(&[("fuel", 3.0, 0.0, 10.0), ("burn", -1.0, -10.0, 10.0)]),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ));
    let pell = world.spawn_with((
        tungsten_core::Transform::from_position(Vec2::new(30.0, 30.0)),
        night_stats(&[
            ("felt", 0.0, -50.0, 80.0),
            ("insulation", insulation, 0.0, 50.0),
            ("body", 36.8, 25.0, 45.0),
            ("body_target", 0.0, 25.0, 45.0),
            ("rest", 0.25, 0.0, 1.0),
            ("rest_rate", 0.0, -5.0, 5.0),
            ("food", 0.6, 0.0, 1.0),
            ("food_rate", -1.6 / 24.0, -5.0, 5.0),
        ]),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ));
    (world, schedule, shack, stove, pell)
}

/// The first step at 22:00, its membership, and Pell asleep then.
fn sleep_at_ten(world: &mut World, schedule: &mut Schedule, pell: Entity) {
    step(world, schedule);
    assert_eq!(now(world), at(22, 0));
    EffectRequest::new(pell, DataRef::by_id("asleep")).apply(world);
}

/// The world time `entity` entered `tag` in the last skip's record.
fn entered(world: &World, entity: Entity, tag: &str) -> Option<u64> {
    crate::sim::explain_skip(world)?
        .watched
        .iter()
        .find(|holder| holder.entity == entity)?
        .events
        .iter()
        .find(|event| event.entered.iter().any(|held| held == tag))
        .map(|event| event.at)
}

#[test]
fn eight_hours_asleep_in_the_cold_follows_its_table() {
    let (mut world, mut schedule, shack, stove, pell) = cold_rig(10.0);
    world.insert_resource(crate::foundation::explain::KitExplain::new());
    sleep_at_ten(&mut world, &mut schedule, pell);
    // The stove's fuel runs out at 01:00, three hours on.
    let fuel = *world
        .get::<SimState>(stove)
        .unwrap()
        .span_of(crate::foundation::stats::StatId::of("fuel"))
        .unwrap();
    assert_eq!(
        fuel.limit().map(|(t, _)| minute(t)),
        Some((24 + 1, 0)),
        "{fuel:?}"
    );
    let done = crate::sim::skip(&mut world, at(24 + 6, 0), &[pell]).unwrap();
    assert_eq!(done.reason, crate::sim::SkipReason::Wake(pell));
    assert_eq!(minute(done.reached), (24 + 5, 54), "rested's wake");
    assert_eq!(
        minute(entered(&world, pell, "cold.chilled").unwrap()),
        (24 + 5, 32)
    );
    assert!(world.get::<Tags>(stove).unwrap().has("fire.out"));
    assert_eq!(
        world.get::<Stats>(shack).unwrap().get("temperature_target"),
        Some(-6.0),
        "its target without the stove's 14"
    );
    assert_eq!(
        round(value_at(&world, pell, "body", done.reached), 2),
        35.90
    );
    assert_eq!(
        round(value_at(&world, pell, "food", done.reached), 3),
        0.337
    );
    assert!(world.get::<Tags>(pell).unwrap().has("cold.chilled"));
}

#[test]
fn without_the_blanket_hypothermia_ends_the_skip_at_05_50() {
    let (mut world, mut schedule, _, _, pell) = cold_rig(4.0);
    world.insert_resource(crate::foundation::explain::KitExplain::new());
    sleep_at_ten(&mut world, &mut schedule, pell);
    let done = crate::sim::skip(&mut world, at(24 + 6, 0), &[pell]).unwrap();
    assert_eq!(done.reason, crate::sim::SkipReason::Wake(pell));
    assert_eq!(minute(done.reached), (24 + 5, 50), "hypothermic's wake");
    assert_eq!(
        minute(entered(&world, pell, "cold.chilled").unwrap()),
        (24 + 3, 27)
    );
    assert!(world.get::<Tags>(pell).unwrap().has("cold.hypothermic"));
}

#[test]
fn a_skip_and_a_live_night_at_1x_give_bit_identical_stats() {
    // No watch: the skip runs to 06:00, as the live night does.
    let (mut skipped, mut schedule, skipped_shack, _, skipped_pell) = cold_rig(10.0);
    sleep_at_ten(&mut skipped, &mut schedule, skipped_pell);
    crate::sim::skip(&mut skipped, at(24 + 6, 0), &[]).unwrap();
    let (mut live, mut schedule, live_shack, _, live_pell) = cold_rig(10.0);
    sleep_at_ten(&mut live, &mut schedule, live_pell);
    let mut steps = 0;
    while now(&live) < at(24 + 6, 0) {
        step(&mut live, &mut schedule);
        steps += 1;
    }
    assert_eq!(steps, 28_800, "eight hours at a world second a step");
    assert_eq!(now(&live), now(&skipped));
    let state = |world: &World, entity: Entity| world.get::<SimState>(entity).unwrap().clone();
    assert_eq!(state(&skipped, skipped_pell), state(&live, live_pell));
    assert_eq!(
        skipped.get::<Stats>(skipped_pell),
        live.get::<Stats>(live_pell)
    );
    assert_eq!(
        skipped.get::<crate::damage::effects::Effects>(skipped_pell),
        live.get::<crate::damage::effects::Effects>(live_pell)
    );
    assert_eq!(
        skipped.get::<Stats>(skipped_shack),
        live.get::<Stats>(live_shack)
    );
    // Every span's numbers and every instance's intensity, bit for bit.
    for (a, b) in [(skipped_pell, live_pell), (skipped_shack, live_shack)] {
        let (left, right) = (state(&skipped, a), state(&live, b));
        assert_eq!(left.spans.len(), right.spans.len());
        for (x, y) in left.spans.iter().zip(&right.spans) {
            assert_eq!(x.span.x0.to_bits(), y.span.x0.to_bits(), "{}", x.name);
            assert_eq!(x.span.t0, y.span.t0, "{}", x.name);
            assert_eq!(
                format!("{:?}", x.span.motion),
                format!("{:?}", y.span.motion),
                "{}",
                x.name
            );
        }
    }
    let intensities = |world: &World, entity: Entity| -> Vec<Option<u32>> {
        world
            .get::<crate::damage::effects::Effects>(entity)
            .map(|effects| {
                effects
                    .instances()
                    .map(|i| i.intensity().map(f32::to_bits))
                    .collect()
            })
            .unwrap_or_default()
    };
    assert_eq!(
        intensities(&skipped, skipped_pell),
        intensities(&live, live_pell)
    );
}

/// A holder as the worker counts compare it: its slot, state, stats and
/// statuses, each span's value and each intensity by its bits.
type Census = (
    u32,
    SimState,
    Option<Stats>,
    Option<Effects>,
    Vec<u64>,
    Vec<Option<u32>>,
);

/// Every holder of `world` with its state, stats and statuses, for a
/// comparison across worker counts: each span's numbers and each
/// intensity by its bits beside.
fn census(world: &World) -> Vec<Census> {
    let mut holders: Vec<Census> = world
        .query::<(Entity, &SimState)>()
        .map(|(entity, state)| {
            let bits = state
                .spans
                .iter()
                .map(|held| held.span.x0.to_bits())
                .collect();
            let effects = world.get::<Effects>(entity).cloned();
            let intensities = effects
                .as_ref()
                .map(|effects| {
                    effects
                        .instances()
                        .map(|i| i.intensity().map(f32::to_bits))
                        .collect()
                })
                .unwrap_or_default();
            (
                entity.id(),
                state.clone(),
                world.get::<Stats>(entity).cloned(),
                effects,
                bits,
                intensities,
            )
        })
        .collect();
    holders.sort_by_key(|holder| holder.0);
    holders
}

/// §10.1's night for 24 Pells, phases spread, on `workers`, to 08:00.
fn foot_nights(workers: tungsten_core::SystemWorkers) -> (World, usize) {
    let (mut world, mut schedule) = foot_rig();
    world.insert_resource(workers);
    let pells: Vec<Entity> = (0..24)
        .map(|i| {
            let pell = spawn_pell(&mut world);
            *world.get_mut::<SimState>(pell).unwrap() = SimState::new().with_phase(i as f32 * 0.6);
            pell
        })
        .collect();
    until(&mut world, &mut schedule, at(13, 59));
    let cut = Tags::new(["cut"]);
    for &pell in &pells {
        let glass = world.spawn_with((HitSite::new("foot.left"),));
        let blow = Blow {
            hitter: glass,
            target: pell,
            hitter_at: Vec2::ZERO,
            target_at: Vec2::ZERO,
            relative: Vec2::ZERO,
            damage: 12.0,
            tags: &cut,
            typed: None,
            knockback: 0.0,
        };
        strike(&mut world, &blow);
    }
    until(&mut world, &mut schedule, at(14, 59));
    for &pell in &pells {
        assert!(use_item_at(&mut world, pell, 0, pell, "foot.left"));
    }
    until(&mut world, &mut schedule, at(22, 0));
    for &pell in &pells {
        EffectRequest::new(pell, DataRef::by_id("asleep")).apply(&mut world);
    }
    until(&mut world, &mut schedule, at(24 + 6, 0));
    for &pell in &pells {
        end_effect(&mut world, pell, &DataRef::by_id("asleep"));
    }
    until(&mut world, &mut schedule, at(24 + 8, 0));
    for &pell in &pells {
        assert!(
            instance(&world, pell, "scar").is_some(),
            "each Pell healed to a scar"
        );
    }
    (world, pells.len())
}

/// §10.2's night for 24 Odas, phases spread, on `workers`, to 23:30.
fn wet_nights(workers: tungsten_core::SystemWorkers) -> (World, usize) {
    let (mut world, mut schedule) = night_rig();
    world.insert_resource(workers);
    let (first, _, stove) = oda_and_shack(&mut world);
    let mut odas = vec![first];
    for i in 1..24 {
        let oda = world.spawn_with((
            tungsten_core::Transform::from_position(Vec2::new(-500.0, 50.0)),
            night_stats(&[
                ("felt", 0.0, -50.0, 60.0),
                ("wind_here", 0.0, 0.0, 100.0),
                ("insulation", 6.0, 0.0, 50.0),
                ("wet", 0.05, 0.0, 1.0),
                ("wet_rate", 0.0, -5.0, 5.0),
                ("body", 36.9, 25.0, 45.0),
                ("body_target", 0.0, 25.0, 45.0),
            ]),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(i as f32 * 0.6),
        ));
        odas.push(oda);
    }
    until(&mut world, &mut schedule, at(21, 29));
    for &oda in &odas {
        world
            .get_mut::<tungsten_core::Transform>(oda)
            .unwrap()
            .position = Vec2::new(30.0, 30.0);
    }
    until(&mut world, &mut schedule, at(21, 40));
    EffectRequest::new(stove, DataRef::by_id("lit")).apply(&mut world);
    until(&mut world, &mut schedule, at(23, 30));
    for &oda in &odas {
        assert!(
            world.get::<Tags>(oda).unwrap().has("in.enclosed"),
            "each Oda home"
        );
    }
    (world, odas.len())
}

/// §10.4's night for 24 Pells, phases spread, lived on `workers` at ten
/// world seconds a step, to 06:00.
fn cold_nights(workers: tungsten_core::SystemWorkers) -> (World, usize) {
    let (mut world, mut schedule, _, _, first) = cold_rig(10.0);
    world.insert_resource(workers);
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 600, "start": { "hour": 22 },
        "seasons": [{ "name": "winter", "days": 30, "swing": 1, "day": "cold_night" }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("winter", calendar);
    let mut pells = vec![first];
    for i in 1..24 {
        let stats = world.get::<Stats>(first).unwrap().clone();
        let pell = world.spawn_with((
            tungsten_core::Transform::from_position(Vec2::new(30.0 + i as f32, 30.0)),
            stats,
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(i as f32 * 0.6),
        ));
        pells.push(pell);
    }
    step(&mut world, &mut schedule);
    for &pell in &pells {
        EffectRequest::new(pell, DataRef::by_id("asleep")).apply(&mut world);
    }
    until(&mut world, &mut schedule, at(24 + 6, 0));
    for &pell in &pells {
        let tags = world.get::<Tags>(pell).unwrap();
        assert!(
            tags.has("rested") && tags.has("cold.chilled"),
            "each Pell rested and chilled"
        );
    }
    (world, pells.len())
}

#[test]
fn the_three_nights_give_one_result_at_one_two_and_six_workers() {
    use tungsten_core::SystemWorkers;
    let nights: [fn(SystemWorkers) -> (World, usize); 3] = [foot_nights, wet_nights, cold_nights];
    let mut holders = 0;
    for night in nights {
        let (alone, count) = night(SystemWorkers::new(1));
        holders += count;
        let expected = census(&alone);
        for (participants, workers) in [
            (2, SystemWorkers::forced(2, 1)),
            (6, SystemWorkers::forced(6, 1)),
        ] {
            let (world, _) = night(workers);
            assert!(
                tungsten_core::workers::forks(
                    &world,
                    count,
                    crate::sim::pass::ROUND_CHUNK,
                    crate::sim::pass::ROUND_MIN
                ),
                "{participants} workers fork a round of {count}"
            );
            assert_eq!(census(&world), expected, "{participants} workers");
        }
        assert!(!tungsten_core::workers::forks(
            &alone,
            count,
            crate::sim::pass::ROUND_CHUNK,
            crate::sim::pass::ROUND_MIN
        ));
    }
    assert_eq!(holders, 72);
}

/// §10.5's ferry village (redo 8.9's second part, §2.9), its work holding
/// no status: its 40 rows made and promoted at day 0 08:00 with food 0.70,
/// the area left at once and loaded again at `back`; the members in save
/// order.
fn ferry_village_back_at(back: u64) -> (World, Schedule, Vec<Entity>) {
    ferry_village(back, None)
}

/// [`ferry_village_back_at`], its catch-up on `workers` when given.
fn ferry_village(
    back: u64,
    workers: Option<tungsten_core::SystemWorkers>,
) -> (World, Schedule, Vec<Entity>) {
    use crate::sim::activity::tests as rig;
    let (mut world, mut schedule) = rig::village(7.5);
    // Its work holds no status, as §10.5's has none.
    let prefabs = world.resource_mut::<tungsten_core::assets::prefab::PrefabRegistry>();
    for id in ["mill", "dock", "fields"] {
        let prefab = json!({ "tag": id, "components": { "smart_object": { "adverts": [{
            "id": "work", "tags": ["activity.work"], "behaviour": "work", "capacity": 14,
            "hours": 8, "spot": [0, 8]
        }] } } });
        prefabs.insert(id.to_owned(), serde_json::from_value(prefab).unwrap());
    }
    rig::populate(&mut world, 40);
    rig::frame(&mut world, &mut schedule);
    world.resource_mut::<SimClock>().set_now(at(8, 0));
    rig::enter(&mut world, "village");
    for (_, member) in members(&world) {
        assert!((rig::value(&mut world, member, "food") - 0.7).abs() < 1e-6);
    }
    world.unload_room("village").unwrap();
    world.resource_mut::<SimClock>().set_now(back);
    if let Some(workers) = workers {
        world.insert_resource(workers);
    }
    rig::enter(&mut world, "village");
    let rows = members(&world)
        .into_iter()
        .map(|(_, member)| member)
        .collect();
    (world, schedule, rows)
}

/// The live members by save order.
fn members(world: &World) -> Vec<((bool, u64), Entity)> {
    let order = crate::foundation::saved::order_of(world);
    let mut members: Vec<((bool, u64), Entity)> = world
        .query::<(Entity, &Member)>()
        .map(|(entity, _)| (order.key(entity), entity))
        .collect();
    members.sort_unstable_by_key(|&(key, _)| key);
    members
}

/// The ferry village's granary and its meals.
fn granary(world: &World) -> (Entity, f32) {
    world
        .query::<(Entity, &Stats, &crate::ai::smart::SmartObject)>()
        .find_map(|(entity, stats, smart)| {
            (smart.adverts()[0].id() == "eat").then(|| (entity, stats.base("meals").unwrap()))
        })
        .unwrap()
}

#[test]
fn an_area_loaded_after_three_days_away_follows_its_table() {
    use crate::sim::activity::tests as rig;
    let fall = rig::FALL;
    let day = 24 * HOUR;
    // Day 2 21:20: the eighth meal, at 19:00, fed the first 20 in save
    // order; the last 20, holding 0.45 then, crossed `need.food.hungry`
    // (0.3) at 21:15.
    let (mut world, _, rows) = ferry_village_back_at(2 * day + at(21, 20));
    assert_eq!(rows.len(), 40);
    assert_eq!(granary(&world).1, 0.0, "seven meals of 40 and one of 20");
    for (n, &row) in rows.iter().enumerate() {
        let food = rig::value(&mut world, row, "food");
        let hungry = world.get::<Tags>(row).unwrap().has("need.food.hungry");
        if n < 20 {
            let ate = 0.45 + 0.45 - fall * 140.0 / 60.0;
            assert!((food - ate).abs() < 1e-5, "row {n}: {food} against {ate}");
            assert!(!hungry, "row {n}");
        } else {
            let missed = 0.45 - fall * 140.0 / 60.0;
            assert!((food - missed).abs() < 1e-5, "row {n}: {food}");
            let crossed = at(19, 0) + ((0.45 - 0.3) / fall * HOUR as f64).round() as u64;
            assert_eq!(minute(crossed), (21, 15));
            assert!(hungry, "row {n}");
        }
    }
    // Day 3 08:00, the return: nine meals have fallen, the last 20 empty
    // since 05:30 with `malnutrition` 0.05, the first 20 at 0.30.
    let (mut world, mut schedule, rows) = ferry_village_back_at(3 * day + at(8, 0));
    let last = world.resource::<crate::sim::pass::SimRuntime>().last;
    let (granary_entity, meals) = granary(&world);
    assert_eq!(meals, 0.0);
    for (n, &row) in rows.iter().enumerate() {
        let food = rig::value(&mut world, row, "food");
        let malnutrition = rig::value(&mut world, row, "malnutrition");
        if n < 20 {
            assert!((food - 0.3).abs() < 1e-5, "row {n}: {food}");
            assert!(malnutrition.abs() < 1e-9, "row {n}");
        } else {
            assert!(food.abs() < 1e-5, "row {n}: {food}");
            assert!(
                (malnutrition - 0.05).abs() < 1e-5,
                "row {n}: {malnutrition}"
            );
            assert!(world.get::<Tags>(row).unwrap().has("need.food.hungry"));
        }
    }
    // About 1,000 span ends: sleeps, wakes, meals and crossings by row.
    assert!((900..=1_200).contains(&last.events), "{last:?}");
    // Each stands at its work's spot: a work block at 08:00.
    let works: Vec<Vec2> = world
        .query::<(Entity, &crate::ai::smart::SmartObject)>()
        .filter(|(_, smart)| smart.adverts()[0].id() == "work")
        .map(|(entity, _)| crate::motion::drive::centre_of(&world, entity).unwrap())
        .collect();
    assert_eq!(works.len(), 3);
    for &row in &rows {
        let stands = crate::motion::drive::centre_of(&world, row).unwrap();
        assert!(
            works.iter().any(|work| work.distance(stands) <= 16.0),
            "{stands} at no work"
        );
    }
    // On load the hungry choose food first, the granary restocked.
    world
        .get_mut::<Stats>(granary_entity)
        .unwrap()
        .set_base("meals", 40.0);
    for _ in 0..10 {
        rig::frame(&mut world, &mut schedule);
    }
    for &row in &rows[20..] {
        let choice = world.get::<crate::ai::mind::Mind>(row).unwrap().run.choice;
        assert_eq!(choice.map(|choice| choice.object), Some(granary_entity));
    }
}

#[test]
fn the_three_days_away_give_one_result_at_one_two_and_six_workers() {
    use crate::sim::activity::tests as rig;
    use tungsten_core::SystemWorkers;
    let back = 3 * 24 * HOUR + at(8, 0);
    let away = |workers: SystemWorkers| {
        let (world, _, rows) = ferry_village(back, Some(workers));
        assert_eq!(rows.len(), 40);
        let started = world.resource::<SystemWorkers>().started();
        let counts = world.resource::<crate::sim::pass::SimRuntime>().last;
        (rig::census(&world), counts, started)
    };
    let (alone, counts, started) = away(SystemWorkers::new(1));
    assert!(!started, "one worker maps serially");
    assert!((900..=1_200).contains(&counts.events), "{counts:?}");
    for (participants, workers) in [
        (2, SystemWorkers::forced(2, 1)),
        (6, SystemWorkers::forced(6, 1)),
    ] {
        let (seen, ran, started) = away(workers);
        assert!(started, "{participants} workers fork");
        assert_eq!(ran, counts, "{participants} workers");
        assert_eq!(
            rig::first_difference(&seen, &alone),
            None,
            "{participants} workers"
        );
    }
}
