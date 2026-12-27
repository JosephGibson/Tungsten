//! Abstract mode's tests (redo 8.9's second part, §2.9).

use super::*;
use crate::ai::mind::MindPlugin;
use crate::ai::mind::tests::{insert_behaviour, insert_mind};
use crate::ai::smart::{SmartObjectsPlugin, reserve};
use crate::damage::effects::{Effect, EffectsPlugin};
use crate::foundation::stats::{StatBoundsList, Stats, StatsPlugin};
use crate::foundation::tags::{Tags, TagsPlugin};
use crate::motion::top_down::TopDownMoverPlugin;
use crate::nav::navigator::NavPlugin;
use crate::overlap::interact::InteractPlugin;
use crate::react::counters::{CountersPlugin, Flags};
use crate::react::cues::CuesPlugin;
use crate::sim::population::{PopulationEntry, PopulationPlugin};
use crate::sim::residents::ResidentsPlugin;
use crate::sim::spaces::SpacesPlugin;
use crate::sim::{Calendar, SimPlugin, skip};
use serde_json::json;
use tungsten_core::assets::prefab::{PrefabData, PrefabRegistry};
use tungsten_core::assets::room::Room;
use tungsten_core::physics::{PhysicsPlugin, Position};
use tungsten_core::save::enter_area;
use tungsten_core::{CommandBuffer, DataRegistry, Plugin, Schedule, Stage, TilemapRegistry, Time};

pub(crate) const HOUR: u64 = 3_600_000;
pub(crate) const MINUTE: u64 = 60_000;
pub(crate) const DAY: u64 = 24 * HOUR;
/// Food lost an hour awake: 1.6 a day.
pub(crate) const FALL: f64 = 1.6 / 24.0;

/// A marker for the rooms' spawns.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Spawned;

/// The ferry village of §10.5, in parts: its needs (food falling, a
/// `need.food.hungry` band at 0.3 that asks to choose, `malnutrition`
/// building 0.02 an hour at empty), the statuses `eating` (+0.9 food an
/// hour for half an hour), `sleeping` (food's fall halved) and `working`
/// (+1 fatigue an hour), the villagers' day (sleep 22:00–06:00, meals at
/// 07:00, 12:00 and 19:00 with nothing else then, work between), their
/// mind (`available` and `schedule`, a food advert's weight tripled while
/// hungry), the prefabs `villager`, `granary` (`meals` 300), `cots`,
/// `mill`, `dock`, `fields`, `shelf` and `bench`, and the room `village`
/// holding the granary, the cots and the three work places. The clock
/// starts at `hour`.
pub(crate) fn village(hour: f64) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(Flags::default());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TagsPlugin::new()
        .with_tags([
            "villager",
            "activity.eat",
            "activity.sleep",
            "activity.work",
            "advert.food",
            "need.food.hungry",
            "status.eating",
            "status.sleeping",
            "status.working",
        ])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    CountersPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    InteractPlugin.build(&mut schedule, &mut world);
    NavPlugin.build(&mut schedule, &mut world);
    SmartObjectsPlugin.build(&mut schedule, &mut world);
    MindPlugin.build(&mut schedule, &mut world);
    SimPlugin::new()
        .with_calendar("days")
        .build(&mut schedule, &mut world);
    SpacesPlugin.build(&mut schedule, &mut world);
    ResidentsPlugin::new().build(&mut schedule, &mut world);
    PopulationPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": hour }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    let needs: StatBoundsList = serde_json::from_value(json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [
            { "below": 0.3, "gap": 0.05, "grant": ["need.food.hungry"], "interrupt": "choose" },
            { "below": 0.000_001, "gap": 0.01,
              "lines": [{ "stat": "malnutrition_rate", "modifier": { "add": 0.02 } }] }
        ] },
        "food_rate": { "min": -5, "max": 5 },
        "malnutrition": { "min": 0, "max": 1, "rate": "malnutrition_rate" },
        "malnutrition_rate": { "min": -1, "max": 1 },
        "fatigue": { "min": 0, "max": 100, "rate": "fatigue_rate" },
        "fatigue_rate": { "min": -10, "max": 10 },
        "meals": { "min": 0, "max": 1000 },
        "weight": { "min": 0, "max": 100 }
    }))
    .unwrap();
    let day: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 22, "to": 6, "at": "village.cots", "activity": "sleep", "factor": 0.5 },
        { "from": 6, "to": 7, "at": "village.mill", "activity": "work", "factor": 0.5 },
        { "from": 7, "to": 7.5, "at": "village.granary", "activity": "eat", "factor": 0 },
        { "from": 7.5, "to": 12, "at": "village.mill", "activity": "work", "factor": 0.5 },
        { "from": 12, "to": 12.5, "at": "village.granary", "activity": "eat", "factor": 0 },
        { "from": 12.5, "to": 19, "at": "village.mill", "activity": "work", "factor": 0.5 },
        { "from": 19, "to": 19.5, "at": "village.granary", "activity": "eat", "factor": 0 },
        { "from": 19.5, "to": 22, "at": "village.mill", "activity": "work", "factor": 0.5 }
    ] }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert("needs", needs);
    data.insert("villager", day);
    for (id, effect) in [
        (
            "eating",
            json!({ "intensity": { "max": 1, "rate": 0 }, "grant": ["status.eating"],
                    "modifiers": [{ "stat": "food_rate", "modifier": { "add": 0.9 } }] }),
        ),
        (
            "sleeping",
            json!({ "intensity": { "max": 1, "rate": 0 }, "grant": ["status.sleeping"],
                    "modifiers": [{ "stat": "food_rate", "modifier": { "pct": -0.5 } }] }),
        ),
        (
            "working",
            json!({ "intensity": { "max": 1, "rate": 0 }, "grant": ["status.working"],
                    "modifiers": [{ "stat": "fatigue_rate", "modifier": { "add": 1 } }] }),
        ),
    ] {
        let effect: Effect = serde_json::from_value(effect).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    for id in ["eat", "sleep", "work"] {
        insert_behaviour(
            &mut world,
            id,
            json!({ "steps": [{ "use": {} }, { "wait": "hours" }] }),
        );
    }
    insert_mind(
        &mut world,
        "villager",
        json!({ "considerations": [{ "input": "available" }, { "input": "schedule" }],
                "search": 4000 }),
    );
    insert_mind(
        &mut world,
        "far_sighted",
        json!({ "considerations": [
            { "input": "available" },
            { "input": "schedule" },
            { "input": "distance", "curve": [[0, 1], [1000, 0]] }
        ], "search": 4000 }),
    );
    let work = |spot: [f32; 2]| {
        json!({ "smart_object": { "adverts": [{
            "id": "work", "tags": ["activity.work"], "behaviour": "work", "capacity": 14,
            "hours": 8, "using": "working", "spot": spot
        }] } })
    };
    let cots: Vec<[f32; 2]> = (0..40u8)
        .map(|place| [f32::from(place) * 4.0 - 78.0, 12.0])
        .collect();
    let mut prefabs = PrefabRegistry::new();
    for (id, components) in [
        (
            "villager",
            json!({
                "stats": { "food": 0.7, "food_rate": -FALL, "malnutrition": 0,
                           "malnutrition_rate": 0, "fatigue": 0, "fatigue_rate": 0,
                           "weight": { "base": 1, "lines": [{ "modifier": { "mul": 3 },
                               "with": { "all": ["advert.food"] },
                               "while": { "all": ["need.food.hungry"] } }] } },
                "tags": ["villager"],
                "mind": { "mind": "villager", "schedule": "villager" },
                "sim": {}
            }),
        ),
        (
            "granary",
            json!({ "stats": { "meals": 300 }, "smart_object": { "adverts": [{
                "id": "eat", "tags": ["activity.eat", "advert.food"],
                "satisfies": { "food": 0.45 }, "behaviour": "eat", "capacity": 40,
                "hours": 0.5, "using": "eating", "stock": { "stat": "meals" }, "spot": [0, 16]
            }] } }),
        ),
        (
            "shelf",
            json!({ "stats": { "meals": 5 }, "smart_object": { "adverts": [{
                "id": "eat", "tags": ["activity.eat", "advert.food"], "behaviour": "eat", "capacity": 4,
                "hours": 0.5, "using": "eating", "stock": { "stat": "meals" }, "spot": [0, -16]
            }] } }),
        ),
        (
            "cots",
            json!({ "smart_object": { "adverts": [{
                "id": "sleep", "tags": ["activity.sleep"], "behaviour": "sleep",
                "capacity": 40, "hours": 8, "using": "sleeping", "spot": cots
            }] } }),
        ),
        (
            "bench",
            json!({ "smart_object": { "adverts": [{
                "id": "sleep", "tags": ["activity.sleep"], "behaviour": "sleep",
                "capacity": 1, "hours": 8, "using": "sleeping", "spot": [0, 8]
            }] } }),
        ),
        ("mill", work([0.0, 8.0])),
        ("dock", work([0.0, 8.0])),
        ("fields", work([0.0, 8.0])),
    ] {
        let prefab = json!({ "tag": id, "components": components });
        prefabs.insert(
            id.to_owned(),
            serde_json::from_value::<PrefabData>(prefab).unwrap(),
        );
    }
    world.insert_resource(prefabs);
    let room = json!({ "version": 1, "cell": [16, 16], "size": [48, 16],
        "objects": [
            { "id": "the_granary", "prefab": "granary", "at": [2, 2] },
            { "id": "the_cots", "prefab": "cots", "at": [10, 2] },
            { "id": "the_mill", "prefab": "mill", "at": [20, 2] },
            { "id": "the_dock", "prefab": "dock", "at": [30, 2] },
            { "id": "the_fields", "prefab": "fields", "at": [40, 2] }
        ],
        "places": [
            { "id": "granary", "point": [2, 4] },
            { "id": "cots", "point": [10, 4] },
            { "id": "mill", "point": [20, 4] },
            { "id": "dock", "point": [30, 4] },
            { "id": "fields", "point": [40, 4] }
        ] });
    world
        .insert_room("village", Room::from_json(&room.to_string()).unwrap())
        .unwrap();
    (world, schedule)
}

/// The `populations` entry `village` with `count` villagers at home in the
/// cots.
pub(crate) fn populate(world: &mut World, count: u32) {
    let entry: PopulationEntry = serde_json::from_value(json!({ "area": "village", "groups": [
        { "prefab": "villager", "count": count, "home": "village.cots", "schedule": "villager" }
    ] }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("village", entry);
}

/// A frame of one fixed step (a world minute): the residents' tick, the
/// clock, the pass and the minds; the commands flushed.
pub(crate) fn frame(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::PreUpdate, world, |_, _| {});
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

pub(crate) fn now(world: &World) -> u64 {
    world.resource::<SimClock>().now()
}

/// Frames until world time `t`.
pub(crate) fn until(world: &mut World, schedule: &mut Schedule, t: u64) {
    while now(world) < t {
        frame(world, schedule);
    }
}

/// `room` spawned at the origin and entered.
pub(crate) fn enter(world: &mut World, room: &str) {
    world.spawn_room(room, Vec2::ZERO, &(Spawned,)).unwrap();
    enter_area(world, room, &(Spawned,)).unwrap();
}

/// Prefab `id` spawned at `at`.
pub(crate) fn object(world: &mut World, id: &str, at: Vec2) -> Entity {
    let entity = world.prepare_prefab(id, at).unwrap().spawn(world);
    world.insert(entity, Position(at));
    entity
}

/// A villager spawned at `at`, its food at `food`.
pub(crate) fn villager(world: &mut World, at: Vec2, food: f32) -> Entity {
    let entity = object(world, "villager", at);
    world
        .get_mut::<Stats>(entity)
        .unwrap()
        .set_base("food", food);
    entity
}

/// `entity`'s settled value of `stat` at world time now.
pub(crate) fn value(world: &mut World, entity: Entity, stat: &str) -> f64 {
    crate::sim::settle(world, entity);
    let t = now(world);
    world
        .get::<SimState>(entity)
        .and_then(|state| state.value(stat, t))
        .unwrap_or_else(|| f64::from(world.get::<Stats>(entity).unwrap().get(stat).unwrap()))
}

fn at(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

/// Where `object`'s advert's place `place` stands.
fn spot_of(world: &World, object: Entity, place: u16) -> Vec2 {
    let smart = world.get::<SmartObject>(object).unwrap();
    at(world, object) + smart.adverts()[0].spot(place)
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < 1e-5, "{what}: {a} against {b}");
}

/// The granary, the cots and the mill, spawned apart.
pub(crate) fn yard(world: &mut World) -> [Entity; 3] {
    [
        object(world, "granary", Vec2::new(0.0, 0.0)),
        object(world, "cots", Vec2::new(160.0, 0.0)),
        object(world, "mill", Vec2::new(320.0, 0.0)),
    ]
}

#[test]
fn a_mid_use_holder_keeps_its_advert() {
    let (mut world, mut schedule) = village(7.0);
    let [granary, _, mill] = yard(&mut world);
    let tobin = villager(&mut world, Vec2::new(64.0, 64.0), 0.4);
    // Live to 07:10: it chose the granary at 07:00 and eats.
    until(&mut world, &mut schedule, 7 * HOUR + 10 * MINUTE);
    assert!(in_use(&world, tobin));
    assert_eq!(
        world.get::<Stats>(granary).unwrap().base("meals"),
        Some(299.0)
    );
    let food = value(&mut world, tobin, "food");
    skip(&mut world, 8 * HOUR, &[]).unwrap();
    // Its meal ran on to its half hour, drawn once, then it worked.
    assert_eq!(
        world.get::<Stats>(granary).unwrap().base("meals"),
        Some(299.0)
    );
    close(
        value(&mut world, tobin, "food"),
        food + 0.9 * 20.0 / 60.0 - FALL * 50.0 / 60.0,
        "food at 08:00",
    );
    close(value(&mut world, tobin, "fatigue"), 0.5, "work from 07:30");
    assert_eq!(at(&world, tobin), spot_of(&world, mill, 0));
}

#[test]
fn a_holder_unloaded_between_its_events_starts_its_decisions_at_its_departure() {
    let (mut world, mut schedule) = village(7.3);
    populate(&mut world, 1);
    frame(&mut world, &mut schedule);
    // Made and promoted at 07:18, its row's meal to 07:30; no frame runs
    // after, so its mind never chose and no event moved its anchors.
    enter(&mut world, "village");
    let promoted = now(&world);
    let member = |world: &World| {
        world
            .query::<(Entity, &Member)>()
            .next()
            .map(|(entity, _)| entity)
            .unwrap()
    };
    let granary = |world: &World| {
        world
            .query::<(&Stats, &SmartObject)>()
            .find_map(|(stats, smart)| {
                (smart.adverts()[0].id() == "eat").then(|| stats.base("meals"))
            })
            .flatten()
    };
    world
        .resource_mut::<SimClock>()
        .set_now(7 * HOUR + 42 * MINUTE);
    world.unload_room("village").unwrap();
    world
        .resource_mut::<SimClock>()
        .set_now(8 * HOUR + 30 * MINUTE);
    enter(&mut world, "village");
    let tobin = member(&world);
    // It chose at 07:45, the first grid time after its departure at 07:42,
    // and worked to the return; from its anchors at 07:18 it would have
    // eaten at 07:20 and worked from 07:30.
    close(
        value(&mut world, tobin, "fatigue"),
        0.75,
        "fatigue at the return",
    );
    // Its spans started at its promotion, never at time 0.
    close(
        value(&mut world, tobin, "food"),
        0.7 - FALL * (8 * HOUR + 30 * MINUTE - promoted) as f64 / HOUR as f64,
        "food at the return",
    );
    assert_eq!(granary(&world), Some(300.0));
    let last = world.resource::<SimRuntime>().last;
    assert_eq!((last.choices, last.commits), (1, 1), "{last:?}");
}

#[test]
fn a_blocks_end_ends_an_activity() {
    let (mut world, mut schedule) = village(21.0);
    let [_, cots, _] = yard(&mut world);
    let tobin = villager(&mut world, Vec2::new(64.0, 64.0), 0.9);
    frame(&mut world, &mut schedule);
    let food = value(&mut world, tobin, "food");
    let t = now(&world);
    skip(&mut world, 23 * HOUR, &[]).unwrap();
    // Work to 22:00, its block's end; asleep after, its fall halved.
    let awake = (22 * HOUR - t) as f64 / HOUR as f64;
    close(
        value(&mut world, tobin, "food"),
        food - FALL * awake - FALL * 0.5,
        "food at 23:00",
    );
    assert_eq!(at(&world, tobin), spot_of(&world, cots, 0));
}

#[test]
fn choices_fall_only_on_grid_times() {
    let (mut world, mut schedule) = village(8.05);
    let _ = yard(&mut world);
    frame(&mut world, &mut schedule);
    let tobin = villager(&mut world, Vec2::new(64.0, 64.0), 0.9);
    let t = now(&world);
    assert!(
        !t.is_multiple_of(GRID_MS) && after_grid(t) == 8 * HOUR + 5 * MINUTE,
        "between grid times"
    );
    skip(&mut world, 9 * HOUR, &[]).unwrap();
    // Chosen at 08:05: 55 minutes of work.
    close(
        value(&mut world, tobin, "fatigue"),
        55.0 / 60.0,
        "fatigue at 09:00",
    );
}

#[test]
fn save_order_wins_the_last_meal() {
    let (mut world, mut schedule) = village(6.9);
    // The second, its draw lost, idles: the meal's block scores nothing
    // else.
    let granary = object(&mut world, "granary", Vec2::ZERO);
    let _mill = object(&mut world, "mill", Vec2::new(320.0, 0.0));
    world
        .get_mut::<Stats>(granary)
        .unwrap()
        .set_base("meals", 1.0);
    let first = villager(&mut world, Vec2::new(64.0, 64.0), 0.5);
    let second = villager(&mut world, Vec2::new(96.0, 64.0), 0.5);
    frame(&mut world, &mut schedule);
    let t = now(&world);
    skip(&mut world, 7 * HOUR + 40 * MINUTE, &[]).unwrap();
    assert_eq!(
        world.get::<Stats>(granary).unwrap().base("meals"),
        Some(0.0)
    );
    let span = (7 * HOUR + 40 * MINUTE - t) as f64 / HOUR as f64;
    close(
        value(&mut world, first, "food"),
        0.5 - FALL * span + 0.45,
        "the first ate",
    );
    close(
        value(&mut world, second, "food"),
        0.5 - FALL * span,
        "the second did not",
    );
}

#[test]
fn a_failed_draw_takes_the_next_candidate() {
    let (mut world, mut schedule) = village(7.0);
    let granary = object(&mut world, "granary", Vec2::ZERO);
    let shelf = object(&mut world, "shelf", Vec2::new(64.0, 0.0));
    world
        .get_mut::<Stats>(granary)
        .unwrap()
        .set_base("meals", 0.0);
    frame(&mut world, &mut schedule);
    let tobin = villager(&mut world, Vec2::new(32.0, 32.0), 0.6);
    // It holds the empty granary's place: the granary reads free to it and
    // ranks first, and its draw fails.
    assert!(reserve(&mut world, granary, "eat", tobin).is_some());
    let mut minds = Minds::default();
    let t = now(&world);
    let key = order_of(&world).key(tobin).1;
    let activity = stamped(&mut world, t, |world| minds.choose(world, tobin, key, t)).unwrap();
    assert_eq!(activity.choice.map(|choice| choice.object), Some(shelf));
    assert_eq!(
        reservation_of(&world, tobin).map(|held| held.object()),
        Some(shelf)
    );
    assert_eq!(world.get::<Stats>(shelf).unwrap().base("meals"), Some(4.0));
}

#[test]
fn a_choose_band_ends_an_activity() {
    let (mut world, mut schedule) = village(21.0);
    let [granary, ..] = yard(&mut world);
    let tobin = villager(&mut world, Vec2::new(64.0, 64.0), 0.32);
    frame(&mut world, &mut schedule);
    let food = value(&mut world, tobin, "food");
    let t = now(&world);
    skip(&mut world, 21 * HOUR + 40 * MINUTE, &[]).unwrap();
    // Hungry at 0.3: its work ended there and it chose the granary at the
    // next grid time, 21:20, its weight tripled.
    let entered = t + ((food - 0.3) / FALL * HOUR as f64).round() as u64;
    assert!(entered > 21 * HOUR + 15 * MINUTE && entered <= 21 * HOUR + 20 * MINUTE);
    let eaten = (21 * HOUR + 40 * MINUTE - 21 * HOUR - 20 * MINUTE) as f64 / HOUR as f64;
    let span = (21 * HOUR + 40 * MINUTE - t) as f64 / HOUR as f64;
    close(
        value(&mut world, tobin, "food"),
        food - FALL * span + 0.9 * eaten,
        "food at 21:40",
    );
    assert_eq!(at(&world, tobin), spot_of(&world, granary, 0));
}

#[test]
fn the_stamp_anchors_writes_at_the_decision_time() {
    let (mut world, mut schedule) = village(8.0);
    let tobin = villager(&mut world, Vec2::ZERO, 0.9);
    frame(&mut world, &mut schedule);
    let t = now(&world) + 2 * HOUR;
    let before = world
        .get::<SimState>(tobin)
        .unwrap()
        .value("food", t)
        .unwrap();
    stamped(&mut world, t, |world| {
        assert!(crate::sim::add_delta(world, tobin, "food", -0.1));
    });
    let state = world.get::<SimState>(tobin).unwrap();
    let span = state
        .span_of(crate::foundation::stats::StatId::of("food"))
        .unwrap();
    assert_eq!(span.t0, t, "anchored at the stamp");
    close(state.value("food", t).unwrap(), before - 0.1, "the write");
    assert_eq!(world.resource::<SimRuntime>().stamp, None, "lifted after");
}

#[test]
fn mindless_holders_run_as_before() {
    let run = |minded: bool| {
        let (mut world, mut schedule) = village(20.0);
        let _ = yard(&mut world);
        let pell = object(&mut world, "villager", Vec2::ZERO);
        world.remove_component::<Mind>(pell);
        if minded {
            villager(&mut world, Vec2::new(64.0, 64.0), 0.4);
        }
        frame(&mut world, &mut schedule);
        skip(&mut world, DAY + 9 * HOUR, &[]).unwrap();
        serde_json::to_string(world.get::<SimState>(pell).unwrap()).unwrap()
    };
    assert_eq!(run(true), run(false));
}

#[test]
fn leaving_stands_each_at_its_spot_with_its_place_released() {
    let (mut world, mut schedule) = village(21.5);
    let [_, cots, _] = yard(&mut world);
    let tobin = villager(&mut world, Vec2::new(64.0, 64.0), 0.9);
    let mira = villager(&mut world, Vec2::new(96.0, 64.0), 0.9);
    frame(&mut world, &mut schedule);
    skip(&mut world, DAY + 2 * HOUR, &[]).unwrap();
    assert_eq!(at(&world, tobin), spot_of(&world, cots, 0));
    assert_eq!(at(&world, mira), spot_of(&world, cots, 1));
    for holder in [tobin, mira] {
        assert!(reservation_of(&world, holder).is_none(), "released");
        assert!(world.get::<Mind>(holder).unwrap().run.due, "due");
        assert!(
            !world.get::<Tags>(holder).unwrap().has("status.sleeping"),
            "its status ended"
        );
    }
}

#[test]
fn a_full_advert_takes_the_next_candidate() {
    let (mut world, mut schedule) = village(21.5);
    let _mill = object(&mut world, "mill", Vec2::new(320.0, 0.0));
    let bench = object(&mut world, "bench", Vec2::new(160.0, 0.0));
    let cot = object(&mut world, "bench", Vec2::new(200.0, 0.0));
    let tobin = villager(&mut world, Vec2::new(64.0, 64.0), 0.9);
    let mira = villager(&mut world, Vec2::new(96.0, 64.0), 0.9);
    frame(&mut world, &mut schedule);
    skip(&mut world, 23 * HOUR, &[]).unwrap();
    // One place each: the first in save order takes the first bench.
    let first = at(&world, tobin);
    let second = at(&world, mira);
    assert_ne!(first, second);
    assert!([spot_of(&world, bench, 0), spot_of(&world, cot, 0)].contains(&first));
    assert!([spot_of(&world, bench, 0), spot_of(&world, cot, 0)].contains(&second));
}

#[test]
fn an_abstract_choice_reads_no_distance() {
    let (mut world, mut schedule) = village(7.0);
    let granary = object(&mut world, "granary", Vec2::new(2400.0, 0.0));
    let tobin = villager(&mut world, Vec2::ZERO, 0.6);
    world.insert(tobin, Mind::new("far_sighted").with_schedule("villager"));
    frame(&mut world, &mut schedule);
    skip(&mut world, 7 * HOUR + 10 * MINUTE, &[]).unwrap();
    // 2,400 px reads 0 live and 1 here: it ate.
    assert_eq!(
        world.get::<Stats>(granary).unwrap().base("meals"),
        Some(299.0)
    );
}

#[test]
fn a_skips_counts_name_its_events_choices_and_commits() {
    let (mut world, mut schedule) = village(21.5);
    let _ = yard(&mut world);
    frame(&mut world, &mut schedule);
    // Spawned after the frame: no live choice to keep.
    villager(&mut world, Vec2::new(64.0, 64.0), 0.9);
    skip(&mut world, DAY + 7 * HOUR + 15 * MINUTE, &[]).unwrap();
    let last = world.resource::<SimRuntime>().last;
    // Work at 21:35, sleep at 22:00, work at 06:00, the meal at 07:00.
    assert_eq!(last.commits, 4, "{last:?}");
    assert_eq!(last.choices, 4, "{last:?}");
    assert!(last.events > 0);
}

#[test]
fn a_released_place_is_not_kept() {
    let (mut world, mut schedule) = village(7.0);
    insert_behaviour(
        &mut world,
        "eat",
        json!({ "steps": [{ "use": {} }, { "release": {} }, { "wait": "hours" }] }),
    );
    let granary = object(&mut world, "granary", Vec2::ZERO);
    let tobin = villager(&mut world, Vec2::new(32.0, 32.0), 0.4);
    until(&mut world, &mut schedule, 7 * HOUR + 4 * MINUTE);
    assert!(world.get::<Mind>(tobin).unwrap().run.released);
    assert!(!in_use(&world, tobin));
    assert_eq!(
        world.get::<Stats>(granary).unwrap().base("meals"),
        Some(299.0)
    );
    skip(&mut world, 7 * HOUR + 30 * MINUTE, &[]).unwrap();
    // Not kept: it chose again at 07:05 and drew a second meal.
    assert_eq!(
        world.get::<Stats>(granary).unwrap().base("meals"),
        Some(298.0)
    );
}

/// A holder as the worker counts compare it (§2.10): its slot, its sim
/// state, stats and statuses, each span's value by its bits, where it
/// stands by its bits, and its mind's choice and choice count.
pub(crate) type Seen = (
    u32,
    SimState,
    Option<Stats>,
    Option<crate::damage::effects::Effects>,
    Vec<u64>,
    Option<[u32; 2]>,
    Option<(Option<Choice>, u64)>,
);

/// Every holder of `world` as the worker counts compare it, by slot.
pub(crate) fn census(world: &World) -> Vec<Seen> {
    let mut seen: Vec<Seen> = world
        .query::<(Entity, &SimState)>()
        .map(|(entity, state)| {
            (
                entity.id(),
                state.clone(),
                world.get::<Stats>(entity).cloned(),
                world
                    .get::<crate::damage::effects::Effects>(entity)
                    .cloned(),
                state
                    .spans
                    .iter()
                    .map(|held| held.span.x0.to_bits())
                    .collect(),
                centre_of(world, entity).map(|at| [at.x.to_bits(), at.y.to_bits()]),
                world
                    .get::<Mind>(entity)
                    .map(|mind| (mind.run.choice, mind.run.choices)),
            )
        })
        .collect();
    seen.sort_by_key(|seen| seen.0);
    seen
}

/// Where two censuses first differ, by slot.
pub(crate) fn first_difference(seen: &[Seen], alone: &[Seen]) -> Option<u32> {
    if seen.len() != alone.len() {
        return Some(u32::MAX);
    }
    seen.iter()
        .zip(alone)
        .find(|(a, b)| a != b)
        .map(|(a, _)| a.0)
}

/// 40 rows promoted at 07:18, left at 07:42 and loaded again at 13:30, the
/// catch-up on `workers`: its census, its counts and whether it forked.
fn caught_up(workers: tungsten_core::SystemWorkers) -> (Vec<Seen>, RunCounts, bool) {
    let (mut world, mut schedule) = village(7.3);
    populate(&mut world, 40);
    frame(&mut world, &mut schedule);
    enter(&mut world, "village");
    world
        .resource_mut::<SimClock>()
        .set_now(7 * HOUR + 42 * MINUTE);
    world.unload_room("village").unwrap();
    world
        .resource_mut::<SimClock>()
        .set_now(13 * HOUR + 30 * MINUTE);
    world.insert_resource(workers);
    enter(&mut world, "village");
    let started = world.resource::<tungsten_core::SystemWorkers>().started();
    (census(&world), world.resource::<SimRuntime>().last, started)
}

#[test]
fn a_catch_up_gives_one_result_at_one_two_and_six_workers() {
    use tungsten_core::SystemWorkers;
    let (alone, counts, started) = caught_up(SystemWorkers::new(1));
    assert!(!started, "one worker maps serially");
    // Work from 07:45, the noon meal and work again, for 40.
    assert!(counts.commits >= 80 && counts.events > 0, "{counts:?}");
    for (participants, workers) in [
        (2, SystemWorkers::forced(2, 1)),
        (6, SystemWorkers::forced(6, 1)),
    ] {
        let (seen, ran, started) = caught_up(workers);
        assert!(started, "{participants} workers fork");
        assert_eq!(ran, counts, "{participants} workers");
        assert_eq!(
            first_difference(&seen, &alone),
            None,
            "{participants} workers"
        );
    }
}

/// A `Floors` table: layer `world` (0) the base, `world_1` (1) floor 1's
/// copy of it.
fn floors_table(world: &mut World) {
    use tungsten_core::{Above, Floors, PhysicsLayers, insert_floors};
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    assert!(insert_floors(world, table));
}

#[test]
fn floored_space_a_time_skip_ending_at_an_upstairs_use_leaves_its_holder_upstairs() {
    use crate::sim::{SpaceShape, space_of};
    use tungsten_core::{floor_of, set_floor};
    // The cots upstairs, a loft over them there and a shop under it: asleep
    // in the cots as the skip ends, a villager stands at its cot on floor
    // 1, in the loft.
    let (mut world, mut schedule) = village(21.5);
    floors_table(&mut world);
    let [_, cots, _] = yard(&mut world);
    set_floor(&mut world, cots, 1);
    let [_, loft] = [0, 1].map(|floor| {
        world.spawn_with((
            Space::new(SpaceShape::Rect([60.0, -40.0, 200.0, 80.0])).with_floor(floor),
            Stats::new(),
            Tags::new([] as [&str; 0]),
            SimState::new(),
        ))
    });
    let tobin = villager(&mut world, Vec2::new(64.0, 64.0), 0.9);
    assert_eq!(floor_of(&world, tobin), 0);
    frame(&mut world, &mut schedule);
    skip(&mut world, DAY + 2 * HOUR, &[]).unwrap();
    assert_eq!(at(&world, tobin), spot_of(&world, cots, 0));
    assert_eq!(floor_of(&world, tobin), 1, "the cots' floor");
    frame(&mut world, &mut schedule);
    assert_eq!(space_of(&world, tobin), Some(loft));
}

#[test]
fn floored_space_a_resident_promoted_upstairs_stands_on_its_places_floor() {
    use crate::sim::residents::{Resident, ResidentList};
    use tungsten_core::{PhysicsLayers, floor_of};
    // A loft of two floors, its cots a place upstairs: a resident asleep
    // there by its schedule, promoted as the loft loads, stands at the
    // cots' spot on floor 1.
    let (mut world, mut schedule) = village(23.0);
    world.insert_resource(PhysicsLayers::new([
        ("world".to_owned(), 0),
        ("world_1".to_owned(), 1),
    ]));
    let loft = json!({ "version": 1, "cell": [16, 16], "size": [8, 8],
        "floors": { "base": ["world"], "levels": [{ "floor": 1, "layers": ["world_1"] }] },
        "places": [{ "id": "cots", "point": [2, 2], "floor": 1 }] });
    world
        .insert_room("loft", Room::from_json(&loft.to_string()).unwrap())
        .unwrap();
    let day: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 22, "to": 6, "at": "loft.cots", "activity": "sleep" }
    ] }))
    .unwrap();
    let people: ResidentList =
        serde_json::from_value(json!({ "tam": { "prefab": "villager", "schedule": "sleeper" } }))
            .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("sleeper", day);
    data.insert("people", people);
    frame(&mut world, &mut schedule);
    enter(&mut world, "loft");
    let tam = world
        .query::<(Entity, &Resident)>()
        .map(|(entity, _)| entity)
        .next()
        .expect("promoted");
    assert_eq!(centre_of(&world, tam), Some(Vec2::new(32.0, 32.0)));
    assert_eq!(floor_of(&world, tam), 1, "the cots' floor");
}

#[test]
fn a_catch_up_from_before_an_objects_last_event_leaves_its_stock_at_its_draws() {
    use crate::sim::residents::{Resident, ResidentList};
    // A hall that stays loaded, a larder in it whose stock rises 1 an hour,
    // and a resident away from 02:00 to 10:00: its row, left at 02:00, is
    // promoted at 10:00 and caught up alone from 02:00, its one meal drawn
    // at 02:05, hours before the larder's last event.
    let (mut world, mut schedule) = village(1.0);
    let stocks: StatBoundsList = serde_json::from_value(json!({
        "stock": { "min": 0, "max": 1000, "rate": "stock_rate" },
        "stock_rate": { "min": -10, "max": 10 }
    }))
    .unwrap();
    let day: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 0, "to": 2, "at": "hall.table", "activity": "eat" },
        { "from": 2, "to": 10, "at": "away.yard", "activity": "eat" },
        { "from": 10, "to": 24, "at": "hall.table", "activity": "eat" }
    ] }))
    .unwrap();
    let people: ResidentList =
        serde_json::from_value(json!({ "tam": { "prefab": "roamer", "schedule": "roamer" } }))
            .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("stocks", stocks);
    data.insert("roamer", day);
    data.insert("people", people);
    for (id, components) in [
        (
            "roamer",
            json!({ "stats": { "fatigue": 0, "fatigue_rate": 0 },
                    "mind": { "mind": "villager", "schedule": "roamer" }, "sim": {} }),
        ),
        (
            "larder",
            json!({ "stats": { "stock": 20, "stock_rate": 1 }, "sim": {},
                    "smart_object": { "adverts": [{
                        "id": "eat", "tags": ["activity.eat"], "behaviour": "eat", "capacity": 4,
                        "hours": 8, "stock": { "stat": "stock" }, "spot": [0, 16]
                    }] } }),
        ),
    ] {
        let prefab = json!({ "tag": id, "components": components });
        world.resource_mut::<PrefabRegistry>().insert(
            id.to_owned(),
            serde_json::from_value::<PrefabData>(prefab).unwrap(),
        );
    }
    let hall = json!({ "version": 1, "cell": [16, 16], "size": [8, 8],
        "places": [{ "id": "table", "point": [2, 2] }] });
    world
        .insert_room("hall", Room::from_json(&hall.to_string()).unwrap())
        .unwrap();
    frame(&mut world, &mut schedule);
    let larder = object(&mut world, "larder", Vec2::new(64.0, 32.0));
    enter(&mut world, "hall");
    let live = |world: &World| world.query::<(Entity, &Resident)>().next().map(|(e, _)| e);
    assert!(live(&world).is_some(), "promoted into the hall");
    // 02:00: its block names another room, so the tick demotes it there.
    world.resource_mut::<SimClock>().set_now(2 * HOUR);
    frame(&mut world, &mut schedule);
    assert!(live(&world).is_none(), "a row from 02:00");
    // 10:00: a live draw, the larder's last event; then the tick promotes
    // the row and catches it up alone.
    world.resource_mut::<SimClock>().set_now(10 * HOUR);
    assert!(crate::sim::add_delta(&mut world, larder, "stock", -1.0));
    let before = value(&mut world, larder, "stock");
    schedule.run_stage(Stage::PreUpdate, &mut world, |_, _| {});
    assert!(live(&world).is_some(), "promoted at 10:00");
    assert_eq!(now(&world), 10 * HOUR);
    let last = world.resource::<SimRuntime>().last;
    assert_eq!((last.choices, last.commits), (1, 1), "{last:?}");
    close(
        value(&mut world, larder, "stock"),
        before - 1.0,
        "the larder's stock at 10:00, its value then less the one draw of the catch-up",
    );
}

#[test]
fn a_member_whose_kept_activity_a_leaving_ended_chooses_at_its_next_catch_up() {
    let (mut world, mut schedule) = village(22.05);
    populate(&mut world, 1);
    frame(&mut world, &mut schedule);
    enter(&mut world, "village");
    let member = |world: &World| {
        world
            .query::<(Entity, &Member)>()
            .next()
            .map(|(entity, _)| entity)
            .unwrap()
    };
    let asleep = |world: &World, entity: Entity| {
        world
            .get::<Tags>(entity)
            .is_some_and(|tags| tags.has("status.sleeping"))
    };
    // Live to 22:20: asleep in the cots, its status to past 06:00.
    until(&mut world, &mut schedule, 22 * HOUR + 20 * MINUTE);
    let tobin = member(&world);
    assert!(in_use(&world, tobin) && asleep(&world, tobin), "asleep");
    // Left at 23:00 and back at 01:00: its row's sleep is kept to the
    // return, whose leaving ends it.
    world.resource_mut::<SimClock>().set_now(23 * HOUR);
    world.unload_room("village").unwrap();
    world.resource_mut::<SimClock>().set_now(DAY + HOUR);
    enter(&mut world, "village");
    let tobin = member(&world);
    assert!(!asleep(&world, tobin), "the leaving ended its sleep");
    // Left again at 01:01, before its mind's next use, and back at 05:00.
    world
        .resource_mut::<SimClock>()
        .set_now(DAY + HOUR + MINUTE);
    world.unload_room("village").unwrap();
    world.resource_mut::<SimClock>().set_now(DAY + 5 * HOUR);
    enter(&mut world, "village");
    let last = world.resource::<SimRuntime>().last;
    assert_eq!(
        (last.choices, last.commits),
        (1, 1),
        "awake when it left at 01:01, it chose at 01:05 and slept in the cots: {last:?}"
    );
}

#[test]
fn a_mid_use_holder_of_an_advert_with_hours_and_no_status_keeps_it_for_its_hours() {
    // A kiln fired 2 h at a time by whoever holds it, with no status; a
    // worker on an 08:00–18:00 block half an hour into it as an 8 h skip
    // begins.
    let (mut world, mut schedule) = village(8.0);
    let crafts: StatBoundsList = serde_json::from_value(json!({
        "craft": { "min": 0, "max": 1000, "rate": "craft_rate" },
        "craft_rate": { "min": 0, "max": 100 }
    }))
    .unwrap();
    let shift: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 8, "to": 18, "at": "village.mill", "activity": "work" }
    ] }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("crafts", crafts);
    data.insert("shift", shift);
    let kiln = json!({ "tag": "kiln", "components": {
        "stats": { "craft": 0, "craft_rate": 0 }, "sim": {},
        "smart_object": { "adverts": [{
            "id": "fire", "tags": ["activity.work"], "behaviour": "work", "capacity": 1,
            "hours": 2, "work": { "stat": "craft", "rate": 1 }, "spot": [0, 8]
        }] }
    } });
    world.resource_mut::<PrefabRegistry>().insert(
        "kiln".to_owned(),
        serde_json::from_value::<PrefabData>(kiln).unwrap(),
    );
    let kiln = object(&mut world, "kiln", Vec2::ZERO);
    let tobin = villager(&mut world, Vec2::new(64.0, 64.0), 1.0);
    world.insert(tobin, Mind::new("villager").with_schedule("shift"));
    until(&mut world, &mut schedule, 8 * HOUR + 30 * MINUTE);
    assert!(in_use(&world, tobin), "half an hour into its use");
    assert_eq!(
        reservation_of(&world, tobin).map(|held| held.object()),
        Some(kiln)
    );
    assert!(
        !world.get::<Tags>(tobin).unwrap().has("status.working"),
        "no status"
    );
    let from = now(&world);
    skip(&mut world, from + 8 * HOUR, &[]).unwrap();
    // Its 2 h end 90 minutes in, at 10:00 on the grid; it fires the kiln
    // again there and every 2 h after, four times by 16:30.
    let last = world.resource::<SimRuntime>().last;
    assert_eq!(
        (last.choices, last.commits),
        (4, 4),
        "kept for its hours, not to its block's end at 18:00: {last:?}"
    );
}

#[test]
fn a_choose_a_settle_raised_outlives_a_catch_up_of_other_holders() {
    // A worker's food falls under 0.3 at about 09:09, its band entered by a
    // settle between two passes; before the next pass the village is
    // entered, or not, its catch-up running its one member.
    let run = |entered: bool| {
        let (mut world, mut schedule) = village(9.0);
        populate(&mut world, 1);
        let [_, _, mill] = yard(&mut world);
        let tobin = villager(&mut world, Vec2::new(64.0, 64.0), 0.31);
        until(&mut world, &mut schedule, 9 * HOUR + 5 * MINUTE);
        assert_eq!(
            reservation_of(&world, tobin).map(|held| held.object()),
            Some(mill),
            "at work"
        );
        world
            .resource_mut::<SimClock>()
            .set_now(9 * HOUR + 20 * MINUTE);
        crate::sim::settle(&mut world, tobin);
        assert!(world.get::<Tags>(tobin).unwrap().has("need.food.hungry"));
        let raised = &world.resource::<SimRuntime>().interrupts;
        assert!(
            matches!(raised[..], [(holder, _, Interrupt::Choose)] if holder == tobin),
            "raised by the settle: {raised:?}"
        );
        if entered {
            enter(&mut world, "village");
        }
        frame(&mut world, &mut schedule);
        frame(&mut world, &mut schedule);
        reservation_of(&world, tobin).and_then(|held| {
            let smart = world.get::<SmartObject>(held.object())?;
            Some(smart.adverts()[0].id().to_owned())
        })
    };
    assert_eq!(
        run(false).as_deref(),
        Some("eat"),
        "the next pass drains it: the worker drops its work and eats"
    );
    assert_eq!(
        run(true).as_deref(),
        Some("eat"),
        "a catch-up of the village's member before that pass leaves the worker's choose for it"
    );
}

#[test]
fn a_nested_space_caught_up_reads_its_parent_as_one_that_stayed() {
    use tungsten_core::SaveId;
    use tungsten_core::save::SaveState;
    // A home of two spaces under a world at 4 °C: a cottage at 18 that
    // barely leaks, and a pantry inside it that takes its parent's
    // temperature within the hour. Their temperatures a day and a minute
    // after 09:00, the home lived in or left for the day and caught up.
    let run = |away: bool| {
        let (mut world, mut schedule) = village(8.0);
        let climate: StatBoundsList = serde_json::from_value(json!({
            "temperature": { "min": -50, "max": 80,
                "approach": { "target": "temperature_target", "rate": "exchange" } },
            "temperature_target": { "min": -50, "max": 80, "from": { "space": "temperature" } },
            "exchange": { "min": 0, "max": 10 }
        }))
        .unwrap();
        let calendar: Calendar = serde_json::from_value(json!({
            "ratio": 3600, "start": { "hour": 8 },
            "seasons": [{ "name": "year", "days": 360, "mean": 4 }]
        }))
        .unwrap();
        let data = world.resource_mut::<DataRegistry>();
        data.insert("climate", climate);
        data.insert("days", calendar);
        for (id, rect, exchange) in [
            ("cottage", [0, 0, 200, 200], 0.001),
            ("pantry", [20, 20, 40, 40], 2.0),
        ] {
            let prefab = json!({ "tag": id, "components": { "space": {
                "shape": { "rect": rect },
                "stats": { "temperature": 18, "temperature_target": 18, "exchange": exchange }
            } } });
            world.resource_mut::<PrefabRegistry>().insert(
                id.to_owned(),
                serde_json::from_value::<PrefabData>(prefab).unwrap(),
            );
        }
        let home = json!({ "version": 1, "cell": [16, 16], "size": [16, 16], "objects": [
            { "id": "cottage", "prefab": "cottage", "at": [0, 0] },
            { "id": "pantry", "prefab": "pantry", "at": [2, 2] }
        ] });
        world
            .insert_room("home", Room::from_json(&home.to_string()).unwrap())
            .unwrap();
        frame(&mut world, &mut schedule);
        enter(&mut world, "home");
        until(&mut world, &mut schedule, 9 * HOUR);
        if away {
            world.unload_room("home").unwrap();
        }
        until(&mut world, &mut schedule, DAY + 9 * HOUR);
        if away {
            enter(&mut world, "home");
        }
        frame(&mut world, &mut schedule);
        let [cottage, pantry] = ["home.cottage", "home.pantry"].map(|id| {
            world
                .resource::<SaveState>()
                .named_entity(SaveId::authored(id))
                .unwrap()
        });
        (
            value(&mut world, cottage, "temperature"),
            value(&mut world, pantry, "temperature"),
        )
    };
    let (cottage, pantry) = run(false);
    assert!(
        cottage > 17.0 && (cottage - pantry).abs() < 0.5,
        "lived in, the pantry holds the cottage's {cottage}: {pantry}"
    );
    let (left_cottage, left_pantry) = run(true);
    assert!(
        (left_cottage - cottage).abs() < 0.5,
        "the cottage a day on: {left_cottage} against {cottage}"
    );
    assert!(
        (left_pantry - pantry).abs() < 0.5,
        "caught up, the pantry read its parent, the cottage at {left_cottage}, not the world's 4: {left_pantry} against {pantry} lived in"
    );
}

/// The hut: a room whose own hermit, a villager of its file, eats from its
/// own granary and works its own mill.
fn hut(world: &mut World) {
    let hut = json!({ "version": 1, "cell": [16, 16], "size": [32, 16],
        "objects": [
            { "id": "its_granary", "prefab": "granary", "at": [2, 2] },
            { "id": "its_mill", "prefab": "mill", "at": [20, 2] },
            { "id": "hermit", "prefab": "villager", "at": [10, 4] }
        ] });
    world
        .insert_room("hut", Room::from_json(&hut.to_string()).unwrap())
        .unwrap();
}

#[test]
fn a_second_catch_up_of_an_area_runs_none_of_its_own_again() {
    use tungsten_core::save::capture_world;
    let (mut world, mut schedule) = village(7.0);
    hut(&mut world);
    frame(&mut world, &mut schedule);
    enter(&mut world, "hut");
    let hermit = |world: &World| {
        world
            .query::<(Entity, &Mind)>()
            .next()
            .map(|(entity, _)| entity)
            .unwrap()
    };
    let caught = |world: &World| {
        serde_json::to_value(capture_world(world).unwrap()).unwrap()["resources"]["population"]
            ["caught"]
            .clone()
    };
    // Left at 07:42 and entered at 13:30: its own hermit is caught up from
    // its departure, and the table says so.
    until(&mut world, &mut schedule, 7 * HOUR + 42 * MINUTE);
    world.unload_room("hut").unwrap();
    assert_eq!(caught(&world), json!(null), "none while it is away");
    world
        .resource_mut::<SimClock>()
        .set_now(13 * HOUR + 30 * MINUTE);
    enter(&mut world, "hut");
    let first = world.resource::<SimRuntime>().last;
    assert!(first.choices > 0, "caught up from 07:42: {first:?}");
    assert_eq!(caught(&world), json!(["hut"]));
    // Lived half an hour; then a second catch-up, as the entry after a load
    // of a save taken here makes: the hermit is the live pass's.
    until(&mut world, &mut schedule, 14 * HOUR);
    let held = |world: &World| {
        let hermit = hermit(world);
        (
            serde_json::to_string(world.get::<SimState>(hermit).unwrap()).unwrap(),
            in_use(world, hermit),
        )
    };
    let before = held(&world);
    crate::sim::residents::catch_up(&mut world, "hut");
    let second = world.resource::<SimRuntime>().last;
    assert_eq!((second.choices, second.commits), (0, 0), "{second:?}");
    assert_eq!(held(&world), before);
    // Its next unload ends that: the next entry runs it from there.
    world.unload_room("hut").unwrap();
    assert_eq!(caught(&world), json!(null));
    world.resource_mut::<SimClock>().set_now(20 * HOUR);
    enter(&mut world, "hut");
    let third = world.resource::<SimRuntime>().last;
    assert!(third.choices > 0, "caught up from 14:00: {third:?}");
}

#[test]
fn a_resident_first_promoted_at_a_load_is_not_run_from_the_areas_last_unload() {
    use crate::sim::residents::{Resident, ResidentList};
    // The village left at 07:42 with one member; `keeper`, a resident on
    // the villagers' day, is declared while it is away or not at all. The
    // entry at 13:30 promotes it for the first time.
    let choices = |declared: bool| {
        let (mut world, mut schedule) = village(7.3);
        populate(&mut world, 1);
        frame(&mut world, &mut schedule);
        enter(&mut world, "village");
        world
            .resource_mut::<SimClock>()
            .set_now(7 * HOUR + 42 * MINUTE);
        world.unload_room("village").unwrap();
        if declared {
            let people: ResidentList = serde_json::from_value(
                json!({ "keeper": { "prefab": "villager", "schedule": "villager" } }),
            )
            .unwrap();
            world
                .resource_mut::<DataRegistry>()
                .insert("people", people);
        }
        world
            .resource_mut::<SimClock>()
            .set_now(13 * HOUR + 30 * MINUTE);
        enter(&mut world, "village");
        assert_eq!(
            world.query::<&Resident>().count(),
            usize::from(declared),
            "promoted at the load"
        );
        let last = world.resource::<SimRuntime>().last;
        (last.choices, last.commits)
    };
    // It never left: the catch-up makes the member's choices alone.
    assert_eq!(choices(true), choices(false));
}

/// The village at `hour` with a storyteller whose raids are three hours
/// apart from its start.
fn raided_village(hour: f64) -> (World, Schedule) {
    use crate::sim::{StorytellerEntry, StorytellerPlugin};
    let (mut world, mut schedule) = village(hour);
    StorytellerPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let raids: StorytellerEntry = serde_json::from_value(json!({
        "every": 1, "points": { "per_day": 24 },
        "events": [{ "id": "raid", "cost": 3, "cue": "alarm" }]
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("raids", raids);
    (world, schedule)
}

/// A hall over the whole village.
const VILLAGE: [f32; 4] = [0.0, 0.0, 768.0, 256.0];

/// The village at 07:18 with its keeper, a resident on the villagers' day,
/// in a hall of `rect` that warms who is in it by 1 an hour and fills with
/// smoke by 1 an hour for each; `rule` answers the raid at 10:18.
fn kept_village(rect: [f32; 4], rule: crate::sim::FiringRule) -> (World, Schedule) {
    use crate::sim::residents::ResidentList;
    use crate::sim::{on_firing, start_storyteller};
    let (mut world, mut schedule) = raided_village(7.3);
    let people: ResidentList = serde_json::from_value(
        json!({ "keeper": { "prefab": "villager", "schedule": "villager" } }),
    )
    .unwrap();
    let warmed: Effect =
        serde_json::from_value(json!({ "intensity": { "max": 100, "rate": 1 } })).unwrap();
    let air: StatBoundsList = serde_json::from_value(json!({
        "occupants": { "min": 0, "max": 1000, "bands": [{ "above": 40, "grant": ["villager"] }] },
        "smoke": { "min": 0, "max": 1000, "rate": "occupants" }
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("people", people);
    data.insert("warmed", warmed);
    data.insert("air", air);
    let hall = json!({ "tag": "hall", "components": { "space": {
        "shape": { "rect": rect }, "stats": { "occupants": 0, "smoke": 0 },
        "occupant_statuses": ["warmed"]
    } } });
    world.resource_mut::<PrefabRegistry>().insert(
        "hall".to_owned(),
        serde_json::from_value::<PrefabData>(hall).unwrap(),
    );
    let hall = json!({ "version": 1, "cell": [16, 16], "size": [48, 16],
        "objects": [{ "id": "hall", "prefab": "hall", "at": [0, 0] }] });
    world
        .insert_room("hall", Room::from_json(&hall.to_string()).unwrap())
        .unwrap();
    frame(&mut world, &mut schedule);
    enter(&mut world, "hall");
    enter(&mut world, "village");
    assert!(start_storyteller(&mut world, "raids", 9));
    on_firing(&mut world, "raid", rule);
    (world, schedule)
}

/// A raid that brings the keeper back if they are away.
fn fetch(world: &mut World, _: &crate::sim::Firing) -> bool {
    if keeper(world).is_none() {
        crate::sim::residents::promote(world, "keeper", "village").unwrap();
    }
    true
}

/// The keeper, `None` while away as a row.
fn keeper(world: &World) -> Option<Entity> {
    let mut residents = world.query::<(Entity, &crate::sim::residents::Resident)>();
    residents.next().map(|(entity, _)| entity)
}

/// The keeper out of the village, as a block elsewhere has them.
fn leave(world: &mut World) {
    let keeper = keeper(world).unwrap();
    crate::sim::residents::demote(world, keeper).unwrap();
}

/// A frame's second fixed step, with no residents' tick before it.
fn second_step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
}

/// The village's object `id`.
fn in_village(world: &World, id: &str) -> Entity {
    world
        .resource::<tungsten_core::save::SaveState>()
        .named_entity(tungsten_core::SaveId::authored(&format!("village.{id}")))
        .unwrap()
}

#[test]
fn one_brought_back_in_a_skip_lives_each_hour_once() {
    // Away from 07:42 to the raid at 10:18, or to 08:00 as the skip begins,
    // before the residents' tick: they eat one meal at noon.
    for early in [false, true] {
        let (mut world, mut schedule) = kept_village(VILLAGE, fetch);
        until(&mut world, &mut schedule, 7 * HOUR + 42 * MINUTE);
        leave(&mut world);
        let granary = in_village(&world, "the_granary");
        let meals = |world: &World| world.get::<Stats>(granary).unwrap().base("meals").unwrap();
        let before = meals(&world);
        if early {
            skip(&mut world, 8 * HOUR, &[]).unwrap();
            crate::sim::residents::promote(&mut world, "keeper", "village").unwrap();
        }
        skip(&mut world, 13 * HOUR, &[]).unwrap();
        frame(&mut world, &mut schedule);
        assert_eq!(before - meals(&world), 1.0, "one meal at noon ({early})");
        // At work from 07:45 to noon and from half past twelve to one, but
        // for the grid time each choice waits for.
        let keeper = keeper(&world).unwrap();
        let worked = value(&mut world, keeper, "fatigue");
        assert!(
            (worked - 4.7).abs() < 0.1,
            "{worked} hours at the mill ({early})"
        );
    }
}

#[test]
fn a_rule_changes_one_it_brings_back_after_the_time_they_were_away() {
    // Away from 07:42 to the raid at 10:18, at the mill from 07:45, with ten
    // hours' fatigue more from the raid or a mark alone, slept or ticked.
    fn tire(world: &mut World, firing: &crate::sim::Firing) -> bool {
        fetch(world, firing);
        let keeper = keeper(world).unwrap();
        crate::sim::add_delta(world, keeper, "fatigue", 10.0)
    }
    fn touch(world: &mut World, firing: &crate::sim::Firing) -> bool {
        fetch(world, firing);
        let keeper = keeper(world).unwrap();
        crate::sim::changed(world, keeper);
        true
    }
    let rules: [(crate::sim::FiringRule, f64); 2] = [(tire, 10.0), (touch, 0.0)];
    for (rule, more) in rules {
        for ticked in [false, true] {
            let (mut world, mut schedule) = kept_village(VILLAGE, rule);
            until(&mut world, &mut schedule, 7 * HOUR + 42 * MINUTE);
            leave(&mut world);
            let end = 10 * HOUR + 20 * MINUTE;
            if ticked {
                // The raid comes before the residents' tick brings them back.
                skip(&mut world, end - 3 * MINUTE, &[]).unwrap();
                second_step(&mut world, &mut schedule);
                until(&mut world, &mut schedule, end);
            } else {
                skip(&mut world, end, &[]).unwrap();
            }
            let keeper = keeper(&world).unwrap();
            let worked = value(&mut world, keeper, "fatigue") - more;
            assert!(
                (worked - 2.55).abs() < 0.05,
                "{worked} hours at the mill (ticked {ticked}, {more} more)"
            );
        }
    }
}

#[test]
fn a_rule_changes_what_one_it_brings_back_worked_at_from_the_firing() {
    // The kiln, the one place to work, fires by 5 an hour from the raid at
    // 10:18, and by 1 more with the keeper back at it from 10:20.
    fn stoke(world: &mut World, firing: &crate::sim::Firing) -> bool {
        let kiln = world
            .query::<(Entity, &SmartObject, &SimState)>()
            .map(|(entity, ..)| entity)
            .next()
            .unwrap();
        crate::sim::settle(world, kiln);
        let stats = world.get_mut::<Stats>(kiln).unwrap();
        stats.set_base("craft_rate", 5.0);
        crate::sim::changed(world, kiln);
        fetch(world, firing)
    }
    let (mut world, mut schedule) = kept_village(VILLAGE, stoke);
    let kiln = lone_kiln(&mut world);
    until(&mut world, &mut schedule, 7 * HOUR + 21 * MINUTE);
    leave(&mut world);
    skip(&mut world, 11 * HOUR + 20 * MINUTE, &[]).unwrap();
    let fired = value(&mut world, kiln, "craft");
    assert!((fired - 5.0 * 62.0 / 60.0 - 1.0).abs() < 0.02, "{fired}");
}

#[test]
fn a_room_counts_one_a_rule_brings_back_from_the_firing() {
    // In the hall to 07:21 and from the raid at 10:18 on, two hours to 12:18.
    let (mut world, mut schedule) = kept_village(VILLAGE, fetch);
    until(&mut world, &mut schedule, 7 * HOUR + 21 * MINUTE);
    leave(&mut world);
    second_step(&mut world, &mut schedule);
    skip(&mut world, 12 * HOUR + 18 * MINUTE, &[]).unwrap();
    let hall = world
        .query::<(Entity, &Space)>()
        .find(|(_, space)| !space.is_outdoors())
        .map(|(entity, _)| entity)
        .unwrap();
    let smoke = value(&mut world, hall, "smoke");
    assert!((smoke - 2.0).abs() < 0.1, "{smoke} hours' smoke");
}

#[test]
fn a_skip_catches_up_whoever_is_just_back_as_a_skip_does() {
    use crate::react::world_cues::WorldCue;
    use crate::sim::SkipReason;
    use tungsten_core::EventQueue;
    // The keeper, away since 07:21, was rested an hour after 07:18; the
    // kiln's fire is lit since the last pass. A skip that begins at nine
    // settles both: no bell rings, and it ends where it began.
    let (mut world, mut schedule) = kept_village(VILLAGE, fetch);
    let kiln = lone_kiln(&mut world);
    let rest: StatBoundsList = serde_json::from_value(json!({
        "rest": { "min": 0, "max": 1, "rate": "rest_rate",
                  "bands": [{ "above": 1, "interrupt": "wake" }] },
        "rest_rate": { "min": -1, "max": 1 }
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("rest", rest);
    let away = keeper(&world).unwrap();
    let stats = world.get_mut::<Stats>(away).unwrap();
    stats.set_base("rest", 0.5);
    stats.set_base("rest_rate", 0.5);
    crate::sim::changed(&mut world, away);
    until(&mut world, &mut schedule, 7 * HOUR + 21 * MINUTE);
    leave(&mut world);
    skip(&mut world, 9 * HOUR, &[]).unwrap();
    let back = crate::sim::residents::promote(&mut world, "keeper", "village").unwrap();
    crate::sim::settle(&mut world, kiln);
    let stats = world.get_mut::<Stats>(kiln).unwrap();
    stats.set_base("fire", 50.0);
    stats.set_base("heat", 0.0);
    crate::sim::changed(&mut world, kiln);
    let done = skip(&mut world, 10 * HOUR, &[back]).unwrap();
    let cues = world.get_resource::<EventQueue<WorldCue>>();
    let bells = cues.map_or(0, |cues| {
        cues.iter().filter(|cue| cue.name == "bell").count()
    });
    assert_eq!(
        (done.reached, done.reason, bells),
        (9 * HOUR, SkipReason::Wake(back), 0)
    );
}

#[test]
fn a_skip_ends_no_earlier_than_a_firing_it_ran_through() {
    use crate::sim::{SkipReason, Storyteller};
    // The raid at 10:18 brings back the keeper, who was at the kiln from
    // 07:45, and the watched kiln passed its first hour's craft at 08:45.
    let (mut world, mut schedule) = kept_village(VILLAGE, fetch);
    let kiln = lone_kiln(&mut world);
    until(&mut world, &mut schedule, 7 * HOUR + 21 * MINUTE);
    leave(&mut world);
    let done = skip(&mut world, 12 * HOUR, &[kiln]).unwrap();
    let raid = world.resource::<Storyteller>().log().next().unwrap().at();
    assert_eq!(
        (done.reached, done.reason, now(&world)),
        (raid, SkipReason::Wake(kiln), raid)
    );
}

#[test]
fn a_skips_crossings_keep_their_order_past_one_a_rule_brings_back() {
    use crate::sim::BandCrossed;
    use tungsten_core::{EventCursor, EventQueue};
    // Hungry at about 07:51 while away, back at the raid at 10:18; a
    // neighbour, who only waits, hungry at about 09:30.
    let (mut world, mut schedule) = kept_village(VILLAGE, fetch);
    world.register_event::<BandCrossed>();
    let neighbour = villager(&mut world, Vec2::new(320.0, 64.0), 0.45);
    world.remove_component::<Mind>(neighbour);
    until(&mut world, &mut schedule, 7 * HOUR + 42 * MINUTE);
    let away = keeper(&world).unwrap();
    let food = value(&mut world, away, "food");
    assert!(crate::sim::add_delta(&mut world, away, "food", 0.31 - food));
    let food = value(&mut world, neighbour, "food");
    assert!(crate::sim::add_delta(
        &mut world,
        neighbour,
        "food",
        0.42 - food
    ));
    leave(&mut world);
    let mut cursor = EventCursor::<BandCrossed>::new();
    cursor
        .read(world.resource::<EventQueue<BandCrossed>>())
        .for_each(drop);
    skip(&mut world, 11 * HOUR, &[]).unwrap();
    frame(&mut world, &mut schedule);
    let crossed: Vec<(Entity, u64)> = cursor
        .read(world.resource::<EventQueue<BandCrossed>>())
        .map(|crossed| (crossed.holder, crossed.at))
        .collect();
    let back = keeper(&world).unwrap();
    for holder in [back, neighbour] {
        assert!(
            crossed.iter().any(|&(held, _)| held == holder),
            "{crossed:?}"
        );
    }
    assert!(crossed.is_sorted_by_key(|&(_, at)| at), "{crossed:?}");
}

#[test]
fn one_a_rule_brings_back_is_in_one_room_at_a_time() {
    // They leave at 07:21 from the granary and come back at the mill: in the
    // one hall, whose warmth goes on from where it was, or out of it.
    let warmth = |rect: [f32; 4], leaves: bool| {
        let (mut world, mut schedule) = kept_village(rect, fetch);
        until(&mut world, &mut schedule, 7 * HOUR + 21 * MINUTE);
        if leaves {
            leave(&mut world);
        }
        skip(&mut world, 11 * HOUR, &[]).unwrap();
        frame(&mut world, &mut schedule);
        let keeper = keeper(&world).unwrap();
        crate::sim::settle(&mut world, keeper);
        let held: Vec<f64> = world
            .get::<crate::damage::effects::Effects>(keeper)
            .unwrap()
            .instances()
            .filter(|instance| instance.effect().id() == Some("warmed"))
            .filter_map(|held| crate::sim::pass::status_value(&world, keeper, held.serial()))
            .collect();
        held
    };
    let (stayed, back) = (warmth(VILLAGE, false), warmth(VILLAGE, true));
    assert_eq!((stayed.len(), back.len()), (1, 1));
    close(back[0], stayed[0], "warmed since 07:18");
    let out = warmth([0.0, 0.0, 160.0, 256.0], true);
    assert!(out.is_empty(), "{out:?} out of the hall");
}

/// A kiln at `at` that one worker at a time fires at 1 an hour, four hours a
/// go. Its first of craft wakes, and the heat of a fire past 40 rings a bell.
fn kiln(world: &mut World, at: Vec2) -> Entity {
    let crafts: StatBoundsList = serde_json::from_value(json!({
        "craft": { "min": 0, "max": 1000, "rate": "craft_rate",
                   "bands": [{ "above": 1, "interrupt": "wake" }] },
        "craft_rate": { "min": 0, "max": 100 },
        "heat": { "min": 0, "max": 100, "from": { "stat": "fire" },
                  "bands": [{ "above": 40, "enter": [{ "cue": { "name": "bell" } }] }] }
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("crafts", crafts);
    let kiln = json!({ "tag": "kiln", "components": {
        "stats": { "craft": 0, "craft_rate": 0 }, "sim": {},
        "smart_object": { "adverts": [{
            "id": "fire", "tags": ["activity.work"], "behaviour": "work", "capacity": 1,
            "hours": 4, "work": { "stat": "craft", "rate": 1 }, "spot": [0, 8],
            "when": { "not": { "flag": { "name": "kiln.shut", "target": "game" } } }
        }] }
    } });
    world.resource_mut::<PrefabRegistry>().insert(
        "kiln".to_owned(),
        serde_json::from_value::<PrefabData>(kiln).unwrap(),
    );
    object(world, "kiln", at)
}

/// A [`kiln`], the village's one place to work.
fn lone_kiln(world: &mut World) -> Entity {
    for id in ["the_mill", "the_dock", "the_fields"] {
        let place = in_village(world, id);
        world.despawn(place);
    }
    kiln(world, Vec2::new(320.0, 64.0))
}

/// A shift from 08:00 to 18:00, a kiln with Tobin at it, and a storyteller
/// whose raids, each answered by `rule`, are three hours apart from 08:01.
fn raided_kiln(rule: crate::sim::FiringRule) -> (World, Schedule, Entity, Entity) {
    use crate::sim::{on_firing, start_storyteller};
    let (mut world, mut schedule) = raided_village(8.0);
    let shift: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 8, "to": 18, "at": "village.mill", "activity": "work" }
    ] }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("shift", shift);
    let kiln = kiln(&mut world, Vec2::ZERO);
    let tobin = worker(&mut world);
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    assert_eq!(now(&world), 8 * HOUR + MINUTE);
    assert!(start_storyteller(&mut world, "raids", 9));
    on_firing(&mut world, "raid", rule);
    until(&mut world, &mut schedule, 8 * HOUR + 30 * MINUTE);
    assert_eq!(
        reservation_of(&world, tobin).map(|held| held.object()),
        Some(kiln)
    );
    (world, schedule, kiln, tobin)
}

/// A villager on the shift, fed for the day.
fn worker(world: &mut World) -> Entity {
    let worker = villager(world, Vec2::new(64.0, 64.0), 1.0);
    world.insert(worker, Mind::new("villager").with_schedule("shift"));
    worker
}

/// Whom or what a test's rule takes out of the World at its first firing.
struct Taken(Entity);

fn take(world: &mut World, _: &crate::sim::Firing) -> bool {
    let taken = world.resource::<Taken>().0;
    if world.is_alive(taken) {
        world.despawn(taken);
    }
    true
}

fn first_raid(world: &World) -> u64 {
    let teller = world.resource::<crate::sim::Storyteller>();
    let raid = teller.log().next().expect("a raid");
    assert_eq!(raid.at(), 11 * HOUR + MINUTE);
    raid.at()
}

#[test]
fn a_rule_that_takes_a_worker_ends_his_work_and_frees_his_place() {
    // Tobin goes at 11:01, two and a half hours into the skip. Alone, he
    // leaves the kiln cold; with Mira waiting for his place, she has it from
    // the next grid time.
    for waits in [false, true] {
        let (mut world, _schedule, kiln, tobin) = raided_kiln(take);
        let mira = waits.then(|| worker(&mut world));
        world.insert_resource(Taken(tobin));
        let before = value(&mut world, kiln, "craft");
        skip(&mut world, 12 * HOUR, &[]).unwrap();
        assert!(!world.is_alive(tobin));
        let fired = first_raid(&world);
        let worked = (fired - (8 * HOUR + 30 * MINUTE)) as f64 / HOUR as f64;
        let after = if waits {
            (12 * HOUR - grid_ceil(fired)) as f64 / HOUR as f64
        } else {
            0.0
        };
        close(
            value(&mut world, kiln, "craft"),
            before + worked + after,
            "the kiln at noon",
        );
        if let Some(mira) = mira {
            assert_eq!(at(&world, mira), spot_of(&world, kiln, 0));
        }
        assert_eq!(crate::ai::smart::reserved(&world, kiln, "fire"), 0);
    }
}

#[test]
fn a_rule_that_closes_an_advert_ends_the_work_at_it() {
    // The kiln is shut at 11:01 with someone at it: Tobin by his mind, who
    // goes to work the mill, or a stoker with none, who holds its place as a
    // player does.
    fn shut(world: &mut World, _: &crate::sim::Firing) -> bool {
        world.resource_mut::<Flags>().set("kiln.shut", true);
        true
    }
    for minded in [true, false] {
        let (mut world, _schedule, kiln, tobin) = raided_kiln(shut);
        let mill = minded.then(|| object(&mut world, "mill", Vec2::new(320.0, 0.0)));
        if !minded {
            world.despawn(tobin);
            crate::ai::smart::end_work_with(&mut world, kiln);
            crate::ai::smart::release_object(&mut world, kiln);
            let stoker = world.spawn_with((Position(Vec2::new(0.0, 8.0)),));
            assert_eq!(reserve(&mut world, kiln, "fire", stoker), Some(0));
            begin_use(&mut world, stoker, kiln, 0).unwrap();
        }
        let before = value(&mut world, kiln, "craft");
        skip(&mut world, 12 * HOUR, &[]).unwrap();
        let worked = (first_raid(&world) - (8 * HOUR + 30 * MINUTE)) as f64 / HOUR as f64;
        close(
            value(&mut world, kiln, "craft"),
            before + worked,
            "the kiln at noon",
        );
        assert_eq!(crate::ai::smart::reserved(&world, kiln, "fire"), 0);
        if let Some(mill) = mill {
            assert_eq!(at(&world, tobin), spot_of(&world, mill, 0));
        }
    }
}

#[test]
fn a_rule_that_takes_an_object_sends_its_user_elsewhere() {
    // The kiln goes in the fourth of Tobin's hours at it: he works the mill
    // from the next grid time on.
    let (mut world, _schedule, kiln, tobin) = raided_kiln(take);
    let mill = object(&mut world, "mill", Vec2::new(320.0, 0.0));
    world.insert_resource(Taken(kiln));
    let before = value(&mut world, tobin, "fatigue");
    skip(&mut world, 12 * HOUR, &[]).unwrap();
    assert!(!world.is_alive(kiln));
    let fired = first_raid(&world);
    assert_eq!(at(&world, tobin), spot_of(&world, mill, 0));
    close(
        value(&mut world, tobin, "fatigue"),
        before + (12 * HOUR - grid_ceil(fired)) as f64 / HOUR as f64,
        "an hour of the mill's work at noon",
    );
}
