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
