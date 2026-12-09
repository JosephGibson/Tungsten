//! The sim's differential tests (redo 8.10): two Worlds that should hold
//! the same state, compared a registered value at a time. Here, a skip
//! against the steps it skips.
//!
//! Three rules keep a comparison fair. Lines are compared under their
//! holder's save ID, never its handle, and every compared entity is saved.
//! Both Worlds are settled at one clock before their lines are read: at a
//! budget of 1 the pass leaves due holders waiting by design. And a World
//! with one input an ulp apart must differ, or the comparison reads nothing.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use glam::Vec2;
use serde_json::json;
use tungsten_core::save::{SaveId, name, state_lines};
use tungsten_core::{CommandBuffer, DataRef, DataRegistry, Entity, Stage, Time, Transform};

use crate::damage::effects::{Applied, Effect, EffectRequest};
use crate::foundation::curve::Curve;
use crate::foundation::stats::{StatBoundsList, StatId, Stats};
use crate::foundation::tags::{Tags, TagsPlugin};
use crate::items::base::ItemBase;
use crate::items::inventory::{Inventory, give_item, use_item};
use crate::items::item::Item;
use crate::react::counters::Counters;
use crate::sim::body::site_index;
use crate::sim::weather::world_tags;
use crate::{Health, KitPlugins};

const STEP: f32 = 1.0 / 60.0;
const HOUR: u64 = 3_600_000;
const DAY: u64 = 24 * HOUR;

/// Ada's `food_rate`, the input a sensitivity check nudges by an ulp.
const ADA_RATE: f32 = -0.004;

/// The components and the resource the hamlet's comparison reads: a
/// holder's sim state, its stats with their modifiers, its statuses, its
/// tags, its body's sites, its bag and what using the bag counted, and the
/// clock, which holds the weather's history.
const COMPARED: [&str; 8] = [
    "sim",
    "stats",
    "effects",
    "tags",
    "body",
    "inventory",
    "counters",
    "sim_clock",
];

/// The hamlet's saved entities, by the names their save IDs come from.
const NAMES: [&str; 8] = [
    "outdoors", "cottage", "barn", "hearth", "ada", "bram", "cole", "dara",
];

/// The hamlet's declarations: a dynamic of each kind with a band chain.
/// `food` falls at a rate the night, the rain and the frost each steepen;
/// `warmth` moves toward a target each person holds; `body` approaches what
/// the felt temperature allows; a space's temperature approaches its
/// parent's with its contributions; and `lamp` follows the world's light,
/// so its band is lit by night.
fn declarations() -> serde_json::Value {
    json!({
        "food": { "min": 0, "max": 1, "rate": "food_rate", "bands": [
            { "below": 0.5, "grant": ["hunger.peckish"], "lines": [{ "stat": "mood", "modifier": { "add": -1 } }] },
            { "below": 0.3, "grant": ["hunger.hungry"], "lines": [{ "stat": "mood", "modifier": { "add": -2 } }] },
            { "below": 0.1, "grant": ["hunger.starving"], "lines": [{ "stat": "mood", "modifier": { "add": -3 } }] }
        ] },
        "food_rate": { "min": -10, "max": 10, "lines": [
            { "modifier": { "add": -0.004 }, "with": { "all": ["time.night"] } },
            { "modifier": { "add": -0.003 }, "with": { "all": ["weather.rain"] } },
            { "modifier": { "add": -0.002 }, "with": { "all": ["season.frost"] } }
        ] },
        "mood": { "min": -10, "max": 10 },
        "felt": { "min": -50, "max": 80, "from": { "space": "temperature" } },
        "warmth": { "min": 0, "max": 1,
            "toward": { "target": "warmth_target", "up": 0.5, "down": "warmth_fall" },
            "bands": [
                { "below": 0.5, "gap": 0.02, "grant": ["cold.chilled"] },
                { "below": 0.25, "gap": 0.02, "grant": ["cold.numb"] }
            ] },
        "warmth_target": { "min": 0, "max": 1 },
        "warmth_fall": { "min": 0, "max": 5 },
        "body": { "min": 25, "max": 45, "approach": { "target": "body_target", "rate": 0.8 }, "bands": [
            { "below": 36, "gap": 0.1, "grant": ["cold.shivering"] },
            { "below": 35, "gap": 0.1, "grant": ["cold.hypothermic"] }
        ] },
        "body_target": { "min": 25, "max": 45, "from": { "stat": "felt", "curve": "thermo" } },
        "temperature": { "min": -50, "max": 80, "approach": { "target": "temperature_target", "rate": "exchange" } },
        "temperature_target": { "min": -50, "max": 80, "from": { "space": "temperature" } },
        "exchange": { "min": 0, "max": 10 },
        "lamp": { "min": 0, "max": 1, "from": { "world": "light" }, "bands": [
            { "below": 0.5, "grant": ["lamp.lit"] }
        ] }
    })
}

/// A World with the kit's set, the sim (`sim` its plugin), the spaces and
/// the body: a calendar a world minute a step, two days of `thaw` then two
/// of `frost`, on the weather `vale` of three states in six-hour periods.
fn rig(sim: SimPlugin) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    let kit: PluginSet =
        KitPlugins::set()
            .without::<TagsPlugin>()
            .with(TagsPlugin::new().with_tags([
                "time.day",
                "time.night",
                "season.thaw",
                "season.frost",
                "weather.rain",
                "in.enclosed",
                "lamp.lit",
                "hunger.peckish",
                "hunger.hungry",
                "hunger.starving",
                "cold.chilled",
                "cold.numb",
                "cold.shivering",
                "cold.hypothermic",
                "status.fever",
            ]));
    kit.build(&mut schedule, &mut world);
    PluginSet::new()
        .with(sim.with_calendar("days"))
        .with(SpacesPlugin)
        .with(BodyPlugin)
        .build(&mut schedule, &mut world);
    schedule.resolve().unwrap();

    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 3600, "seed": 7,
        "seasons": [
            { "name": "thaw", "days": 2, "mean": 10, "swing": 5, "day": "daily",
              "daylight": [6, 20], "weather": "vale" },
            { "name": "frost", "days": 2, "mean": -4, "swing": 3, "day": "daily",
              "daylight": [8, 16], "weather": "vale" }
        ]
    }))
    .unwrap();
    let vale: Weather = serde_json::from_value(json!({ "period": 6, "start": "clear", "states": {
        "clear": { "wind": 2, "next": { "clear": 6, "overcast": 3, "rain": 1 } },
        "overcast": {
            "lines": [{ "stat": "temperature", "modifier": { "add": -1 } },
                      { "stat": "light", "modifier": { "mul": 0.6 } }],
            "wind": [3, 6],
            "next": { "clear": 3, "overcast": 4, "rain": 3 }
        },
        "rain": {
            "lines": [{ "stat": "rain", "modifier": { "add": 0.8 } },
                      { "stat": "temperature", "modifier": { "add": -2 } }],
            "wind": [5, 10],
            "next": { "rain": 3, "overcast": 4, "clear": 2 }
        }
    } }))
    .unwrap();
    let plan: BodyPlan = serde_json::from_value(json!({ "sites": {
        "head": { "cover": 0.08 },
        "torso": { "cover": 0.32 },
        "foot.left": { "cover": 0.03 }
    } }))
    .unwrap();
    let bread: ItemBase = serde_json::from_value(json!({
        "name": "Bread", "icon": "bread", "stack": 5,
        "use": [{ "counter": { "name": "fresh", "add": 1 } }],
        "spoils": { "hours": 72, "stages": [
            { "below": 0.5, "use": [{ "counter": { "name": "stale", "add": 1 } }] },
            { "below": 0.2, "use": [{ "counter": { "name": "bad", "add": 1 } }] }
        ] }
    }))
    .unwrap();
    let declared: StatBoundsList = serde_json::from_value(declarations()).unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert("vale", vale);
    data.insert("humanoid", plan);
    data.insert("bread", bread);
    data.insert("hamlet", declared);
    data.insert(
        "daily",
        Curve::new([(0.0, -1.0), (14.0, 1.0), (24.0, -1.0)]),
    );
    data.insert(
        "thermo",
        Curve::new([(-10.0, 33.2), (0.0, 34.6), (10.0, 36.2), (20.0, 37.0)]),
    );
    for (id, effect) in [
        ("in_enclosed", json!({ "grant": ["in.enclosed"] })),
        // A sim status whose band's level is drawn at its application.
        (
            "fever",
            json!({
                "intensity": { "max": 1, "rate": 0.05 },
                "bands": [{ "at": { "min": 0.5, "max": 1.0 }, "grant": ["status.fever"],
                            "lines": [{ "stat": "food_rate", "modifier": { "add": -0.003 } }] }]
            }),
        ),
    ] {
        let effect: Effect = serde_json::from_value(effect).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    (world, schedule)
}

/// Stats with each pair, bounded as the declarations bound it, as a scene's
/// load does.
fn stats(pairs: &[(&str, f32)]) -> Stats {
    let declared = declarations();
    let mut stats = Stats::new();
    for &(stat, value) in pairs {
        stats = stats.with(stat, value);
        let bound = |key: &str| declared[stat][key].as_f64().map(|v| v as f32);
        if let (Some(min), Some(max)) = (bound("min"), bound("max")) {
            stats = stats.with_bounds(stat, min, max);
        }
    }
    stats
}

/// The hamlet's entities.
struct Hamlet {
    ada: Entity,
    cole: Entity,
}

/// The hamlet, each holder and space named: the outdoors; the cottage,
/// whose occupants take `in_enclosed`, with a hearth that warms it while
/// its lamp is lit, Ada, who has a body, and Bram; the bare barn, with
/// Cole, who carries a bag, and Dara. `ada_rate` is Ada's `food_rate`.
fn hamlet(world: &mut World, ada_rate: f32) -> Hamlet {
    let no_tags = || Tags::new([] as [&str; 0]);
    let room = |temperature: f32| {
        stats(&[
            ("temperature", temperature),
            ("temperature_target", 0.0),
            ("exchange", 0.5),
        ])
    };
    let person = |food: f32, rate: f32, (target, fall): (f32, f32)| {
        stats(&[
            ("food", food),
            ("food_rate", rate),
            ("mood", 0.0),
            ("felt", 0.0),
            ("warmth", 0.8),
            ("warmth_target", target),
            ("warmth_fall", fall),
            ("body", 37.0),
            ("body_target", 37.0),
        ])
    };
    // As the membership pass spawns it, here so it is named.
    let outdoors = world.spawn_with((Space::outdoors(), Stats::new(), no_tags(), SimState::new()));
    let cottage = world.spawn_with((
        Space::new(SpaceShape::Rect([0.0, 0.0, 100.0, 100.0]))
            .with_occupant_statuses([DataRef::by_id("in_enclosed")]),
        room(12.0),
        no_tags(),
        SimState::new().with_phase(0.0),
    ));
    let barn = world.spawn_with((
        Space::new(SpaceShape::Rect([200.0, 0.0, 100.0, 100.0])),
        room(6.0),
        no_tags(),
        SimState::new().with_phase(0.0),
    ));
    let warms: Contributes = serde_json::from_value(json!({
        "lines": [{ "stat": "temperature_target", "modifier": { "add": 14 },
                    "while": { "all": ["lamp.lit"] } }]
    }))
    .unwrap();
    let hearth = world.spawn_with((
        Transform::from_position(Vec2::new(50.0, 50.0)),
        warms,
        stats(&[("lamp", 1.0)]),
        no_tags(),
        SimState::new().with_phase(0.0),
    ));
    let ada = world.spawn_with((
        Transform::from_position(Vec2::new(10.0, 10.0)),
        person(0.9, ada_rate, (0.6, 0.3)),
        no_tags(),
        SimState::new().with_phase(7.0),
        Health::new(100.0),
        Body::new("humanoid"),
    ));
    let bram = world.spawn_with((
        Transform::from_position(Vec2::new(20.0, 30.0)),
        person(0.7, -0.006, (0.3, 0.2)),
        no_tags(),
        SimState::new().with_phase(19.0),
    ));
    let cole = world.spawn_with((
        Transform::from_position(Vec2::new(210.0, 10.0)),
        person(0.6, -0.008, (0.2, 0.4)),
        no_tags(),
        SimState::new().with_phase(31.0),
        Inventory::new(2),
        Counters::new(),
    ));
    let dara = world.spawn_with((
        Transform::from_position(Vec2::new(250.0, 60.0)),
        person(0.45, -0.002, (0.1, 0.1)),
        no_tags(),
        SimState::new().with_phase(43.0),
    ));
    for (entity, called) in [outdoors, cottage, barn, hearth, ada, bram, cole, dara]
        .into_iter()
        .zip(NAMES)
    {
        name(world, entity, None, called).unwrap();
    }
    Hamlet { ada, cole }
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

/// The hamlet at its start: two steps, so the clock runs and each holder
/// is in its space, then Ada's fever on her left foot and Cole's bread.
fn started(sim: SimPlugin, ada_rate: f32) -> (World, Schedule) {
    let (mut world, mut schedule) = rig(sim);
    let hamlet = hamlet(&mut world, ada_rate);
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    let foot = site_index(&world, hamlet.ada, "foot.left");
    assert_ne!(foot, 0, "the plan has the site");
    let fever = EffectRequest::new(hamlet.ada, DataRef::by_id("fever"))
        .with_amount(0.2)
        .at_site_index(foot)
        .apply(&mut world);
    assert_eq!(fever, Applied::Applied);
    assert!(give_item(&mut world, hamlet.cole, Item::new("bread").with_count(3)).is_ok());
    (world, schedule)
}

/// The entity named `called`.
fn named(world: &World, called: &str) -> Entity {
    world
        .resource::<tungsten_core::save::SaveState>()
        .named_entity(SaveId::authored(called))
        .unwrap_or_else(|| panic!("no entity named {called}"))
}

/// A line's place in a comparison: its holder's save ID (`None` for a
/// resource) and its name.
type Place = (Option<u64>, String);

/// `world`'s lines of `names`, by place. A name no line has, a line on an
/// entity no save holds and two lines at one place each fail the test: any
/// would leave the comparison reading less than it says.
fn lines(world: &World, names: &[&str]) -> BTreeMap<Place, String> {
    let mut held = BTreeMap::new();
    for line in state_lines(world).unwrap() {
        if !names.contains(&line.name.as_str()) {
            continue;
        }
        let holder = match (line.entity, line.id) {
            (None, _) => None,
            (Some(_), Some(id)) => Some(id.0),
            (Some(entity), None) => panic!(
                "`{}` on {entity}, which no save holds: every compared entity is saved",
                line.name
            ),
        };
        let place = (holder, line.name);
        assert!(!held.contains_key(&place), "two lines at {place:?}");
        held.insert(place, line.text);
    }
    for name in names {
        assert!(
            held.keys().any(|(_, held)| held == name),
            "no `{name}` line to compare"
        );
    }
    held
}

/// The first line of `names` the two Worlds hold differently, as its
/// holder's name among `called`, the line's and each World's text.
fn first_difference(a: &World, b: &World, names: &[&str], called: &[&str]) -> Option<String> {
    let (a, b) = (lines(a, names), lines(b, names));
    let places: BTreeSet<&Place> = a.keys().chain(b.keys()).collect();
    places.into_iter().find_map(|place| {
        let (left, right) = (a.get(place), b.get(place));
        (left != right).then(|| {
            let holder = match place.0 {
                None => "the world".to_owned(),
                Some(id) => called
                    .iter()
                    .find(|called| SaveId::authored(called).0 == id)
                    .map_or_else(|| format!("{id:#x}"), |called| (*called).to_owned()),
            };
            let text = |line: Option<&String>| line.map_or("(no line)", String::as_str).to_owned();
            format!(
                "{holder}'s `{}`:\n  {}\n  {}",
                place.1,
                text(left),
                text(right)
            )
        })
    })
}

/// Whether a holder's event is due and not yet run.
fn any_waiting(world: &World) -> bool {
    let now = now(world);
    world
        .query::<&SimState>()
        .any(|state| state.due().is_some_and(|due| due <= now))
}

/// The hamlet three days on, settled, with Cole's bread used once: by the
/// steps that live them, or by one skip of them.
fn three_days_on(sim: SimPlugin, ada_rate: f32, lived: bool, waiting: bool) -> World {
    let until = 3 * DAY;
    let (mut world, mut schedule) = started(sim, ada_rate);
    if lived {
        let mut steps = 0_u32;
        while now(&world) < until {
            step(&mut world, &mut schedule);
            steps += 1;
        }
        assert_eq!(steps, 4_319, "three days at a world minute a step");
        assert_eq!(now(&world), until);
        // At a budget of 1 the last step left holders due, which is what
        // that budget is here for; at the default it left none.
        assert_eq!(any_waiting(&world), waiting);
    } else {
        let done = skip(&mut world, until, &[]).unwrap();
        assert_eq!((done.reached, done.reason), (until, SkipReason::Until));
    }
    settle_all(&mut world);
    assert!(!any_waiting(&world));
    // The bread's stage is read from the clock at its use.
    let cole = named(&world, "cole");
    assert!(use_item(&mut world, cole, 0));
    world
}

/// A skip against its ticks: three days lived a step at a time against one
/// skip of them from the same start, at `sim`'s budget, under which the
/// lived run's last step leaves holders `waiting` or none.
fn three_days_skipped_equal_three_lived(sim: impl Fn() -> SimPlugin, waiting: bool) {
    let lived = three_days_on(sim(), ADA_RATE, true, waiting);
    let skipped = three_days_on(sim(), ADA_RATE, false, waiting);

    // The hamlet is the scenario it says: the weather went through its
    // three states and into the frost, the lamp is lit, bands crossed, the
    // fever's drawn band was entered, the cottage alone encloses and holds
    // its hearth's line, and the bread was used at its last stage.
    let clock = lived.resource::<SimClock>();
    let states: BTreeSet<u8> = clock.weather().iter().copied().collect();
    assert_eq!(states.len(), 3, "{:?}", clock.weather());
    assert!(world_tags(&lived, clock.now()).contains(&Some("season.frost")));
    let tagged =
        |called: &str, tag: &str| lived.get::<Tags>(named(&lived, called)).unwrap().has(tag);
    assert!(tagged("hearth", "lamp.lit"), "midnight");
    assert!(tagged("dara", "hunger.hungry") && tagged("dara", "cold.numb"));
    assert!(tagged("ada", "status.fever"));
    assert!(tagged("ada", "in.enclosed") && !tagged("cole", "in.enclosed"));
    let held = lines(&lived, &COMPARED);
    let line =
        |called: &str, name: &str| &held[&(Some(SaveId::authored(called).0), name.to_owned())];
    assert!(line("cottage", "stats").contains("contrib:"));
    assert_eq!(line("cole", "counters"), r#"{"bad":1}"#);

    assert_eq!(first_difference(&lived, &skipped, &COMPARED, &NAMES), None);

    // Sensitive: with Ada's rate an ulp apart the comparison differs, and
    // on what the rate moved, her food's span, not only on the stat nudged.
    let nudged = three_days_on(
        sim(),
        f32::from_bits(ADA_RATE.to_bits() + 1),
        false,
        waiting,
    );
    assert!(first_difference(&lived, &nudged, &COMPARED, &NAMES).is_some());
    let food = |world: &World| {
        let state = world.get::<SimState>(named(world, "ada")).unwrap();
        let span = state.span_of(StatId::of("food")).unwrap();
        (span.t0, span.x0.to_bits())
    };
    assert!(
        food(&skipped).1 != 0.0_f64.to_bits(),
        "her food is not spent"
    );
    assert_ne!(food(&skipped), food(&nudged));
}

#[test]
fn three_days_skipped_equal_three_days_lived() {
    three_days_skipped_equal_three_lived(SimPlugin::new, false);
}

#[test]
fn three_days_skipped_equal_three_days_lived_at_a_budget_of_one() {
    three_days_skipped_equal_three_lived(|| SimPlugin::new().with_budget(1), true);
}
