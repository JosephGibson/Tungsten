//! The sim's differential tests (redo 8.10): two Worlds that should hold
//! the same state, compared a registered value at a time. A skip against
//! the steps it skips; a save's round trip against the run that never
//! saved, from a capture inside a span, from one on an event's millisecond
//! and through an area's rows; and the kit's next draws after a load.
//!
//! Three rules keep a comparison fair. Lines are compared under their
//! holder's save ID, never its handle (a population member and a resident
//! under the key a demotion and a promotion keep, their save IDs compared
//! as a line), and every compared entity is saved. Both Worlds are settled
//! at one clock before their lines are read: at a budget of 1 the pass
//! leaves due holders waiting by design. And a World with one input an ulp
//! apart must differ, or the comparison reads nothing. A round trip goes
//! through a save's text into a World that first spawned and despawned
//! eight entities, so its handles are not the kept World's.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use glam::Vec2;
use serde_json::json;
use tungsten_core::assets::prefab::{PrefabData, PrefabRegistry};
use tungsten_core::physics::{Position, PrevPosition};
use tungsten_core::save::{SaveId, WorldSave, capture_world, name, restore_world, state_lines};
use tungsten_core::{CommandBuffer, DataRef, DataRegistry, Entity, Stage, Tag, Time, Transform};

use crate::ai::mind::Mind;
use crate::build::BuildPlugins;
use crate::build::itemgen::{ItemRoll, roll_item};
use crate::build::rarities::Rarity;
use crate::damage::effects::{Applied, Effect, EffectRequest};
use crate::foundation::curve::Curve;
use crate::foundation::rng::KitRng;
use crate::foundation::stats::{StatBoundsList, StatId, Stats};
use crate::foundation::tags::{Tags, TagsPlugin};
use crate::intent::ability::{Abilities, Ability, AbilityTarget, Payload, Used, use_ability};
use crate::intent::action_input::Intent;
use crate::intent::volley::Volley;
use crate::items::affix::Affix;
use crate::items::base::ItemBase;
use crate::items::inventory::{Inventory, give_item, use_item};
use crate::items::item::Item;
use crate::motion::linear::LinearMotion;
use crate::react::counters::Counters;
use crate::sim::activity::tests as village;
use crate::sim::activity::tests::{DAY, HOUR, MINUTE};
use crate::sim::body::{draw_site, site_index};
use crate::sim::weather::world_tags;
use crate::{CooldownPlugin, CuesPlugin, Health, KitPlugins, LevelPlugin};

const STEP: f32 = 1.0 / 60.0;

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

/// Ada's food's span: its anchor and its value there, by its bits.
fn food_span(world: &World) -> (u64, u64) {
    let state = world.get::<SimState>(named(world, "ada")).unwrap();
    let span = state.span_of(StatId::of("food")).unwrap();
    (span.t0, span.x0.to_bits())
}

/// A line's place in a comparison: its holder (`None` for a resource) and
/// its name.
type Place = (Option<String>, String);

/// The line a member's or a resident's save ID is compared as.
const SAVE_ID: &str = "save id";

/// `world`'s lines of `names`, by place: a saved entity's under its name
/// among `called`, or else its save ID; a population member's and a
/// resident's under its key, which a demotion and a promotion keep, with
/// its save ID as a line of its own. A name no line has, a line on an
/// entity no save holds and two lines at one place each fail the test: any
/// would leave the comparison reading less than it says.
fn lines(world: &World, names: &[&str], called: &[&str]) -> BTreeMap<Place, String> {
    let mut held = BTreeMap::new();
    for line in state_lines(world).unwrap() {
        if !names.contains(&line.name.as_str()) {
            continue;
        }
        let holder = match (line.entity, line.id) {
            (None, _) => None,
            (Some(entity), Some(id)) => {
                let key = world
                    .get::<Member>(entity)
                    .map(|member| format!("member {}", member.key()))
                    .or_else(|| {
                        world
                            .get::<Resident>(entity)
                            .map(|resident| format!("resident {}", resident.key()))
                    });
                if let Some(key) = &key {
                    held.insert(
                        (Some(key.clone()), SAVE_ID.to_owned()),
                        format!("{:#x}", id.0),
                    );
                }
                key.or_else(|| {
                    called
                        .iter()
                        .find(|called| SaveId::authored(called).0 == id.0)
                        .map(|called| (*called).to_owned())
                })
                .or_else(|| Some(format!("{:#x}", id.0)))
            }
            (Some(entity), None) => panic!(
                "`{}` on {entity}, which no save holds: every compared entity is saved",
                line.name
            ),
        };
        let place = (holder, line.name);
        assert!(
            !held.contains_key(&place),
            "two lines at {place:?}: two holders under one name"
        );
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
/// holder, the line's name and each World's text.
fn first_difference(a: &World, b: &World, names: &[&str], called: &[&str]) -> Option<String> {
    let (a, b) = (lines(a, names, called), lines(b, names, called));
    let places: BTreeSet<&Place> = a.keys().chain(b.keys()).collect();
    places.into_iter().find_map(|place| {
        let (left, right) = (a.get(place), b.get(place));
        (left != right).then(|| {
            let holder = place.0.as_deref().unwrap_or("the world");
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
    let held = lines(&lived, &COMPARED, &NAMES);
    let line = |called: &str, name: &str| &held[&(Some(called.to_owned()), name.to_owned())];
    assert!(line("cottage", "stats").contains("contributes:"));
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
    assert!(
        food_span(&skipped).1 != 0.0_f64.to_bits(),
        "her food is not spent"
    );
    assert_ne!(food_span(&skipped), food_span(&nudged));
}

#[test]
fn three_days_skipped_equal_three_days_lived() {
    three_days_skipped_equal_three_lived(SimPlugin::new, false);
}

#[test]
fn three_days_skipped_equal_three_days_lived_at_a_budget_of_one() {
    three_days_skipped_equal_three_lived(|| SimPlugin::new().with_budget(1), true);
}

/// What a restore's spawns carry.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// Eight entities spawned and despawned, so what a World spawns next takes
/// other handles than the kept World's.
fn churn(world: &mut World) {
    let spawned: Vec<Entity> = (0..8).map(|_| world.spawn()).collect();
    for entity in spawned {
        world.despawn(entity);
    }
}

/// `world`'s capture as a save file holds it: written as text and parsed.
fn saved(world: &World) -> WorldSave {
    let text = serde_json::to_string(&capture_world(world).unwrap()).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// Where a round trip of the hamlet takes its capture.
#[derive(Debug, Clone, Copy)]
enum CaptureAt {
    /// A step no holder's event ran at and no holder waits at.
    InsideASpan,
    /// A step a holder's event ran at, or, at a budget that leaves holders
    /// waiting, a step one waits at.
    OnAnEvent,
}

/// Whether a holder's span starts at the clock: its event ran at this
/// step's millisecond.
fn any_ran_now(world: &World) -> bool {
    let now = now(world);
    world
        .query::<&SimState>()
        .any(|state| state.spans.iter().any(|held| held.span.t0 == now))
}

/// The hamlet twenty-seven hours on, in its second night with the hearth's
/// lamp lit, then stepped to the first step `at` names.
fn hamlet_at(sim: SimPlugin, at: CaptureAt, waiting: bool) -> (World, Schedule) {
    let (mut world, mut schedule) = started(sim, ADA_RATE);
    while now(&world) < 27 * HOUR {
        step(&mut world, &mut schedule);
    }
    let there = |world: &World| match at {
        CaptureAt::InsideASpan => !any_waiting(world) && !any_ran_now(world),
        CaptureAt::OnAnEvent if waiting => any_waiting(world),
        CaptureAt::OnAnEvent => any_ran_now(world),
    };
    let mut steps = 0;
    while !there(&world) {
        step(&mut world, &mut schedule);
        steps += 1;
        assert!(steps < 240, "no step {at:?} in four hours");
    }
    (world, schedule)
}

/// A new hamlet in other handles, `save` restored into it.
fn restored_hamlet(sim: SimPlugin, save: &WorldSave) -> (World, Schedule) {
    let (mut world, schedule) = rig(sim);
    churn(&mut world);
    hamlet(&mut world, ADA_RATE);
    let report = restore_world(&mut world, save, &(Restored,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    (world, schedule)
}

/// `world` stepped to a day after `from`, then settled.
fn a_day_on(world: &mut World, schedule: &mut Schedule, from: u64) {
    while now(world) < from + DAY {
        step(world, schedule);
    }
    settle_all(world);
}

/// The hamlet at `at`, in its second night with the hearth's line on the
/// cottage, and its capture there.
fn hamlet_captured(sim: SimPlugin, at: CaptureAt, waiting: bool) -> (World, Schedule, WorldSave) {
    let (kept, schedule) = hamlet_at(sim, at, waiting);
    let hearth = named(&kept, "hearth");
    assert!(kept.get::<Tags>(hearth).unwrap().has("lamp.lit"));
    let save = saved(&kept);
    (kept, schedule, save)
}

/// A new hamlet with `save` restored into it and Ada's rate then an ulp
/// apart.
fn nudged_hamlet(sim: SimPlugin, save: &WorldSave) -> (World, Schedule) {
    let (mut nudged, schedule) = restored_hamlet(sim, save);
    let ada = named(&nudged, "ada");
    nudged
        .get_mut::<Stats>(ada)
        .unwrap()
        .set_base("food_rate", f32::from_bits(ADA_RATE.to_bits() + 1));
    (nudged, schedule)
}

/// A capture holds what the World held: the hamlet captured at `at`,
/// unsettled, through text, into a new hamlet in other handles, equals the
/// kept one line for line, and a holder waiting at the capture waits after
/// the load.
fn a_capture_holds_what_the_world_held(sim: impl Fn() -> SimPlugin, at: CaptureAt, waiting: bool) {
    let (kept, _, save) = hamlet_captured(sim(), at, waiting);
    let (loaded, _) = restored_hamlet(sim(), &save);
    assert_ne!(named(&kept, "ada"), named(&loaded, "ada"), "other handles");
    assert_eq!(first_difference(&kept, &loaded, &COMPARED, &NAMES), None);
    assert_eq!(any_waiting(&loaded), any_waiting(&kept));
    assert_eq!(
        any_waiting(&kept),
        waiting && matches!(at, CaptureAt::OnAnEvent)
    );
    // Sensitive: with Ada's rate an ulp apart the loaded World differs.
    let (nudged, _) = nudged_hamlet(sim(), &save);
    assert!(first_difference(&kept, &nudged, &COMPARED, &NAMES).is_some());
}

/// A capture into a fresh World against the run it left: the hamlet
/// captured at `at`, through text, into a new hamlet in other handles, then
/// both run on a day and settled.
fn a_capture_equals_the_run_it_left(sim: impl Fn() -> SimPlugin, at: CaptureAt, waiting: bool) {
    let (mut kept, mut kept_schedule, save) = hamlet_captured(sim(), at, waiting);
    let taken = now(&kept);
    let (mut loaded, mut loaded_schedule) = restored_hamlet(sim(), &save);
    a_day_on(&mut kept, &mut kept_schedule, taken);
    a_day_on(&mut loaded, &mut loaded_schedule, taken);

    // Sensitive: a second loaded World with Ada's rate an ulp apart differs
    // from the first a day on, and on what the rate moved.
    let (mut nudged, mut nudged_schedule) = nudged_hamlet(sim(), &save);
    a_day_on(&mut nudged, &mut nudged_schedule, taken);
    assert!(first_difference(&loaded, &nudged, &COMPARED, &NAMES).is_some());
    assert_ne!(food_span(&loaded), food_span(&nudged));

    assert_eq!(first_difference(&kept, &loaded, &COMPARED, &NAMES), None);
}

#[test]
fn a_capture_inside_a_span_holds_what_the_world_held() {
    a_capture_holds_what_the_world_held(SimPlugin::new, CaptureAt::InsideASpan, false);
}

#[test]
fn a_capture_on_an_events_millisecond_holds_what_the_world_held() {
    a_capture_holds_what_the_world_held(SimPlugin::new, CaptureAt::OnAnEvent, false);
}

#[test]
fn a_capture_inside_a_span_holds_what_the_world_held_at_a_budget_of_one() {
    let sim = || SimPlugin::new().with_budget(1);
    a_capture_holds_what_the_world_held(sim, CaptureAt::InsideASpan, true);
}

#[test]
fn a_capture_with_holders_waiting_holds_what_the_world_held_at_a_budget_of_one() {
    let sim = || SimPlugin::new().with_budget(1);
    a_capture_holds_what_the_world_held(sim, CaptureAt::OnAnEvent, true);
}

#[test]
fn a_capture_inside_a_span_equals_the_run_it_left() {
    a_capture_equals_the_run_it_left(SimPlugin::new, CaptureAt::InsideASpan, false);
}

#[test]
fn a_capture_on_an_events_millisecond_equals_the_run_it_left() {
    a_capture_equals_the_run_it_left(SimPlugin::new, CaptureAt::OnAnEvent, false);
}

#[test]
fn a_capture_inside_a_span_equals_the_run_it_left_at_a_budget_of_one() {
    let sim = || SimPlugin::new().with_budget(1);
    a_capture_equals_the_run_it_left(sim, CaptureAt::InsideASpan, true);
}

#[test]
fn a_capture_with_holders_waiting_equals_the_run_it_left_at_a_budget_of_one() {
    let sim = || SimPlugin::new().with_budget(1);
    a_capture_equals_the_run_it_left(sim, CaptureAt::OnAnEvent, true);
}

/// What a round trip through rows compares: each member's and the
/// resident's sim state, stats, statuses and tags and what names them, the
/// stats of the room's objects, the two tables and the clock.
const ROWS_COMPARED: [&str; 9] = [
    "sim",
    "stats",
    "effects",
    "tags",
    "member",
    "resident",
    "population",
    "residents",
    "sim_clock",
];

/// The fatigue the first member starts at, the input a sensitivity check
/// nudges by an ulp.
const FATIGUE: f32 = 1.0;

/// When the village is left, a day before it is entered again.
const LEFT: u64 = 12 * HOUR + 10 * MINUTE;

/// The village of the activity tests at 07:18 with a population group of
/// three and the resident `keeper`, all on the villagers' day: of the
/// prefab `villager`, minded, or of `plain`, the villager without its mind.
/// The status `fever` rises 0.01 an hour and adds a quarter to
/// `fatigue_rate` in a band drawn between 0.3 and 0.5. `budget` is the
/// pass's, or the default. `fresh` churns the World before its first spawn,
/// as a round trip's does.
fn through_rows_rig(minded: bool, budget: Option<usize>, fresh: bool) -> (World, Schedule) {
    let (mut world, schedule) = village::village(7.3);
    assert_eq!(world.query::<Entity>().count(), 0, "nothing spawned yet");
    if fresh {
        churn(&mut world);
    }
    if let Some(budget) = budget {
        world.resource_mut::<SimSettings>().budget = budget;
    }
    let plain = json!({ "tag": "plain", "components": {
        "stats": { "food": 0.7, "food_rate": -village::FALL, "malnutrition": 0,
                   "malnutrition_rate": 0, "fatigue": 0, "fatigue_rate": 0 },
        "tags": ["villager"],
        "sim": {}
    } });
    world.resource_mut::<PrefabRegistry>().insert(
        "plain".to_owned(),
        serde_json::from_value::<PrefabData>(plain).unwrap(),
    );
    let prefab = if minded { "villager" } else { "plain" };
    let entry: PopulationEntry = serde_json::from_value(json!({ "area": "village", "groups": [
        { "prefab": prefab, "count": 3, "home": "village.cots", "schedule": "villager" }
    ] }))
    .unwrap();
    let people: ResidentList =
        serde_json::from_value(json!({ "keeper": { "prefab": prefab, "schedule": "villager" } }))
            .unwrap();
    let fever: Effect = serde_json::from_value(json!({
        "intensity": { "max": 1, "rate": 0.01 },
        "bands": [{ "at": { "min": 0.3, "max": 0.5 },
                    "lines": [{ "stat": "fatigue_rate", "modifier": { "add": 0.25 } }] }]
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("village", entry);
    data.insert("people", people);
    data.insert("fever", fever);
    // As the membership pass spawns it, here so it is named: every holder's
    // space is a reference a save can hold.
    let outdoors = world.spawn_with((
        Space::outdoors(),
        Stats::new(),
        Tags::new([] as [&str; 0]),
        SimState::new(),
    ));
    name(&mut world, outdoors, None, "outdoors").unwrap();
    (world, schedule)
}

/// The live member `key`.
fn member(world: &World, key: &str) -> Entity {
    world
        .query::<(Entity, &Member)>()
        .find(|(_, member)| member.key() == key)
        .map_or_else(|| panic!("member `{key}` is live"), |(entity, _)| entity)
}

/// The live resident `key`.
fn resident(world: &World, key: &str) -> Entity {
    world
        .query::<(Entity, &Resident)>()
        .find(|(_, resident)| resident.key() == key)
        .map_or_else(|| panic!("resident `{key}` is live"), |(entity, _)| entity)
}

/// `entity`'s `fatigue_rate` with its lines.
fn fatigue_rate(world: &World, entity: Entity) -> f32 {
    world
        .get::<Stats>(entity)
        .unwrap()
        .get("fatigue_rate")
        .unwrap()
}

/// Which captures a run through rows goes through, each into a fresh
/// World in other handles.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Through {
    /// None: the kept run.
    Kept,
    /// One while the members are rows, nine hours after the village is left.
    Rows,
    /// That one, and one a step after their promotion into a new run that
    /// has loaded the village, as `restore_world` asks of a World.
    RowsThenLoaded,
    /// That one, and one a step after their promotion into a new run that
    /// enters the village after the restore, which keeps a loaded area's
    /// record for its entry.
    RowsThenEntered,
}

/// A day through rows: the village entered at 07:18, the first member and
/// the keeper feverish inside the fever's band and the second below it, the
/// first's fatigue raised by `fatigue`; lived to 12:10 and left, so the
/// members and the keeper are rows; entered again a day on, so they are
/// promoted and caught up; lived six hours more and settled. Each capture
/// of `through` carries the run on in a fresh World, through a save's text.
fn through_rows(minded: bool, budget: Option<usize>, through: Through, fatigue: f32) -> World {
    let (mut world, mut schedule) = through_rows_rig(minded, budget, false);
    village::frame(&mut world, &mut schedule);
    village::enter(&mut world, "village");
    let first = member(&world, "village.0.0");
    let second = member(&world, "village.0.1");
    let third = member(&world, "village.0.2");
    let keeper = resident(&world, "keeper");
    for (entity, amount) in [(first, 0.55), (keeper, 0.55), (second, 0.25)] {
        let applied = EffectRequest::new(entity, DataRef::by_id("fever"))
            .with_amount(amount)
            .apply(&mut world);
        assert_eq!(applied, Applied::Applied);
    }
    assert!(add_delta(&mut world, first, "fatigue", f64::from(fatigue)));
    village::until(&mut world, &mut schedule, LEFT);
    // Mid-band: the first's and the keeper's fever is past the level its
    // band drew, the second's still below any.
    let unfevered = fatigue_rate(&world, third);
    assert_eq!(fatigue_rate(&world, first), unfevered + 0.25);
    assert_eq!(fatigue_rate(&world, keeper), unfevered + 0.25);
    assert_eq!(fatigue_rate(&world, second), unfevered);
    world.unload_room("village").unwrap();
    assert_eq!(world.query::<&Member>().count(), 0, "rows");
    assert_eq!(world.resource::<Population>().len(), 3);
    assert!(world.resource::<Residents>().is_row("keeper"));

    village::until(&mut world, &mut schedule, LEFT + 9 * HOUR);
    if through != Through::Kept {
        let save = saved(&world);
        (world, schedule) = through_rows_rig(minded, budget, true);
        // A new run that has not loaded the village, as the kept World
        // stands.
        let report = restore_world(&mut world, &save, &(village::Spawned,)).unwrap();
        assert!(report.is_clean(), "{report:?}");
    }
    village::until(&mut world, &mut schedule, LEFT + DAY);
    village::enter(&mut world, "village");
    village::frame(&mut world, &mut schedule);
    if matches!(through, Through::RowsThenLoaded | Through::RowsThenEntered) {
        let save = saved(&world);
        (world, schedule) = through_rows_rig(minded, budget, true);
        if through == Through::RowsThenLoaded {
            village::enter(&mut world, "village");
        }
        let report = restore_world(&mut world, &save, &(village::Spawned,)).unwrap();
        assert!(report.is_clean(), "{report:?}");
        if through == Through::RowsThenEntered {
            village::enter(&mut world, "village");
        }
    }
    village::until(&mut world, &mut schedule, LEFT + DAY + 6 * HOUR);
    settle_all(&mut world);
    world
}

/// The kept run through rows, checked for the scenario it says: its three
/// members and its keeper live again, the second member's fever entered
/// its band while it was a row, and a minded member chose, so its ties
/// were keyed on a count past 0.
fn kept_through_rows(minded: bool, budget: Option<usize>) -> World {
    let kept = through_rows(minded, budget, Through::Kept, FATIGUE);
    assert_eq!(kept.query::<&Member>().count(), 3);
    assert_eq!(kept.query::<&Resident>().count(), 1);
    let second = member(&kept, "village.0.1");
    let third = member(&kept, "village.0.2");
    assert_eq!(
        fatigue_rate(&kept, second),
        fatigue_rate(&kept, third) + 0.25
    );
    assert_eq!(
        kept.get::<Mind>(second)
            .is_some_and(|mind| mind.run.choices > 0),
        minded
    );
    kept
}

/// A round trip through rows against the run that never saved, the
/// members and the resident `minded` or not, at the pass's `budget`:
/// `through`'s captures, each into a World in other handles.
fn a_day_as_rows_equals_through(minded: bool, budget: Option<usize>, through: Through) {
    let kept = kept_through_rows(minded, budget);
    let loaded = through_rows(minded, budget, through, FATIGUE);
    assert_ne!(
        named(&kept, "outdoors"),
        named(&loaded, "outdoors"),
        "other handles"
    );
    assert_eq!(first_difference(&kept, &loaded, &ROWS_COMPARED, &[]), None);

    // Sensitive: the first member's fatigue an ulp apart at its start
    // differs a day on, through the same saves, on its fatigue's span.
    let nudged = f32::from_bits(FATIGUE.to_bits() + 1);
    let nudged = through_rows(minded, budget, through, nudged);
    assert!(first_difference(&kept, &nudged, &ROWS_COMPARED, &[]).is_some());
    let fatigue = |world: &World| {
        let state = world.get::<SimState>(member(world, "village.0.0")).unwrap();
        state.span_of(StatId::of("fatigue")).unwrap().x0.to_bits()
    };
    assert_ne!(fatigue(&kept), fatigue(&nudged));
}

#[test]
fn a_day_as_rows_equals_through_a_save_unminded() {
    a_day_as_rows_equals_through(false, None, Through::Rows);
}

#[test]
fn a_day_as_rows_equals_through_a_save_unminded_at_a_budget_of_one() {
    a_day_as_rows_equals_through(false, Some(1), Through::Rows);
}

#[test]
fn a_day_as_rows_equals_through_a_save_minded() {
    a_day_as_rows_equals_through(true, None, Through::Rows);
}

#[test]
fn a_day_as_rows_equals_through_a_save_minded_at_a_budget_of_one() {
    a_day_as_rows_equals_through(true, Some(1), Through::Rows);
}

#[test]
#[ignore = "known issue: a restore into a run that loaded the area leaves two members a key"]
fn a_second_save_into_a_run_in_the_village_equals_the_kept_run_unminded() {
    a_day_as_rows_equals_through(false, None, Through::RowsThenLoaded);
}

#[test]
#[ignore = "known issue: a restore into a run that loaded the area leaves two members a key"]
fn a_second_save_into_a_run_in_the_village_equals_the_kept_run_unminded_at_a_budget_of_one() {
    a_day_as_rows_equals_through(false, Some(1), Through::RowsThenLoaded);
}

#[test]
#[ignore = "known issue: a restore into a run that loaded the area leaves two members a key"]
fn a_second_save_into_a_run_in_the_village_equals_the_kept_run_minded() {
    a_day_as_rows_equals_through(true, None, Through::RowsThenLoaded);
}

#[test]
#[ignore = "known issue: a restore into a run that loaded the area leaves two members a key"]
fn a_second_save_into_a_run_in_the_village_equals_the_kept_run_minded_at_a_budget_of_one() {
    a_day_as_rows_equals_through(true, Some(1), Through::RowsThenLoaded);
}

#[test]
fn a_second_save_entered_after_its_load_equals_the_kept_run_unminded() {
    a_day_as_rows_equals_through(false, None, Through::RowsThenEntered);
}

#[test]
fn a_second_save_entered_after_its_load_equals_the_kept_run_unminded_at_a_budget_of_one() {
    a_day_as_rows_equals_through(false, Some(1), Through::RowsThenEntered);
}

#[test]
#[ignore = "known issue: a minded holder saved mid-use chooses again after a load"]
fn a_second_save_entered_after_its_load_equals_the_kept_run_minded() {
    a_day_as_rows_equals_through(true, None, Through::RowsThenEntered);
}

#[test]
#[ignore = "known issue: a minded holder saved mid-use chooses again after a load"]
fn a_second_save_entered_after_its_load_equals_the_kept_run_minded_at_a_budget_of_one() {
    a_day_as_rows_equals_through(true, Some(1), Through::RowsThenEntered);
}

/// What a load keeps of the kept run when a mind was saved mid-use: a
/// restore drops its run (`D-330`), so it chooses and draws again and its
/// `sim`, `stats` and `effects` leave the kept run's (known issues); the
/// rows, the tags and the clock stay.
const RUNLESS_COMPARED: [&str; 6] = [
    "tags",
    "member",
    "resident",
    "population",
    "residents",
    "sim_clock",
];

/// The catch-up of an area entered after a restore leaves its restored
/// holders to the live pass: no holder is run again from the area's last
/// departure, which trips the pass's `debug_assert!`.
fn a_second_save_entered_keeps_the_rows(budget: Option<usize>) {
    let kept = kept_through_rows(true, budget);
    let loaded = through_rows(true, budget, Through::RowsThenEntered, FATIGUE);
    assert_eq!(
        first_difference(&kept, &loaded, &RUNLESS_COMPARED, &[]),
        None
    );
}

#[test]
fn a_second_save_entered_after_its_load_keeps_the_kept_runs_rows_minded() {
    a_second_save_entered_keeps_the_rows(None);
}

#[test]
fn a_second_save_entered_after_its_load_keeps_the_kept_runs_rows_minded_at_a_budget_of_one() {
    a_second_save_entered_keeps_the_rows(Some(1));
}

/// A World for the kit's draws: the kit's set, the build's and the body,
/// with a body plan, a round's prefab and a pool an item rolls from.
/// `registered` keeps the three plugins that register the kit's stream as
/// saved (`CooldownPlugin`, `LevelPlugin`, `CuesPlugin`); without them the
/// first draw inserts a stream no save holds.
fn draws_rig(registered: bool) -> World {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    let kit = if registered {
        KitPlugins::set()
    } else {
        KitPlugins::set()
            .without::<CooldownPlugin>()
            .without::<LevelPlugin>()
            .without::<CuesPlugin>()
    };
    kit.build(&mut schedule, &mut world);
    BuildPlugins::set().build(&mut schedule, &mut world);
    BodyPlugin.build(&mut schedule, &mut world);
    let mut prefabs = PrefabRegistry::new();
    let bolt = json!({ "tag": "bolt", "components": { "linear_motion": { "velocity": [0, 0] } } });
    prefabs.insert(
        "bolt".to_owned(),
        serde_json::from_value::<PrefabData>(bolt).unwrap(),
    );
    world.insert_resource(prefabs);
    let plan: BodyPlan = serde_json::from_value(json!({ "sites": {
        "head": { "cover": 0.2 },
        "torso": { "cover": 0.3 },
        "arm": { "cover": 0.2 },
        "leg": { "cover": 0.3 }
    } }))
    .unwrap();
    let tiers = |low: u32| {
        json!([{ "level": 1, "weight": 1000, "values": [[low, low + 9]] },
               { "level": 30, "weight": 600, "values": [[low + 10, low + 19]] }])
    };
    let pct = json!({ "pct": { "value": 0, "times": 0.01 } });
    let data = world.resource_mut::<DataRegistry>();
    data.insert("humanoid", plan);
    for (id, value) in [
        (
            "wand",
            json!({ "name": "Wand", "icon": "wand", "tags": ["item", "item.wand"],
                    "slot": "main_hand", "drop_level": 1, "weight": 100 }),
        ),
        (
            "band",
            json!({ "name": "Band", "icon": "ring", "tags": ["item", "item.ring"],
                    "slot": "ring", "drop_level": 1, "weight": 100 }),
        ),
    ] {
        data.insert(id, serde_json::from_value::<ItemBase>(value).unwrap());
    }
    for (id, kind, group, stat, low) in [
        ("searing", "prefix", "fire_damage_pct", "damage", 10),
        ("sturdy", "prefix", "life_pct", "life", 5),
        ("quickened", "suffix", "cast_speed_pct", "use_speed", 5),
        ("keen", "suffix", "crit_chance_pct", "crit_chance", 10),
    ] {
        let affix = json!({ "kind": kind, "group": group, "name": id,
            "weights": [{ "tag": "item", "weight": 1000 }], "tiers": tiers(low),
            "lines": [{ "stat": stat, "modifier": pct }] });
        data.insert(id, serde_json::from_value::<Affix>(affix).unwrap());
    }
    for (id, value) in [
        ("normal", json!({ "weight": 300 })),
        (
            "magic",
            json!({ "weight": 400, "counts": [[1, 60], [2, 40]], "prefixes": 1, "suffixes": 1 }),
        ),
        (
            "rare",
            json!({ "weight": 300, "counts": [[3, 60], [4, 40]], "prefixes": 2, "suffixes": 2,
                    "names": [["Ember", "Gloom", "Ash"], ["Coil", "Brand", "Spire"]] }),
        ),
    ] {
        data.insert(id, serde_json::from_value::<Rarity>(value).unwrap());
    }
    world
}

/// The draws' cast, each named: Ada, who has a body, and an archer whose
/// ability `#0` fires five rounds four degrees apart at most.
fn draws_cast(world: &mut World) {
    let ada = world.spawn_with((Transform::from_position(Vec2::ZERO), Body::new("humanoid")));
    let mut intent = Intent::default();
    intent.set_aim(Some(Vec2::X));
    let volley = Volley::new("bolt")
        .with_speed(100.0)
        .with_count(5)
        .with_spread(4.0);
    let ability = Ability::new()
        .with_target(AbilityTarget::Aim)
        .with_payload(Payload::Volley(Box::new(volley)));
    let archer = world.spawn_with((
        Position(Vec2::ZERO),
        PrevPosition(Vec2::ZERO),
        Transform::from_position(Vec2::ZERO),
        intent,
        Abilities::new().with(DataRef::inline(ability)),
    ));
    name(world, ada, None, "ada").unwrap();
    name(world, archer, None, "archer").unwrap();
}

/// A World of the draws with the kit's stream `draws` hit sites and a roll
/// (two draws) on from its start.
fn draws_started(registered: bool, draws: u32) -> World {
    let mut world = draws_rig(registered);
    draws_cast(&mut world);
    let ada = named(&world, "ada");
    for _ in 0..draws {
        assert_ne!(draw_site(&mut world, ada), 0);
    }
    assert!(roll_item(&mut world, &ItemRoll::new(42)).is_some());
    assert_eq!(
        world.resource::<KitRng>().draws(),
        u64::from(draws) + 2,
        "a draw a site, two a roll"
    );
    world
}

/// The rounds of `world`.
fn rounds(world: &World) -> Vec<Entity> {
    world
        .query::<(Entity, &Tag, &LinearMotion)>()
        .filter(|(_, tag, _)| tag.name == "bolt")
        .map(|(entity, ..)| entity)
        .collect()
}

/// `world`'s next draws: six hit sites on Ada, in order; the headings of
/// the archer's next five rounds by their bits, sorted, since a restore
/// gives the rounds other handles and no order of entities is shared; and
/// the next rolled item as a save writes it.
fn next_draws(world: &mut World) -> (Vec<u8>, Vec<u32>, String) {
    let (ada, archer) = (named(world, "ada"), named(world, "archer"));
    let sites: Vec<u8> = (0..6).map(|_| draw_site(world, ada)).collect();
    let before = rounds(world);
    assert_eq!(use_ability(world, archer, "#0"), Used::Used);
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    let mut headings: Vec<u32> = rounds(world)
        .into_iter()
        .filter(|round| !before.contains(round))
        .map(|round| {
            let velocity = world.get::<LinearMotion>(round).unwrap().velocity();
            velocity.y.atan2(velocity.x).to_bits()
        })
        .collect();
    headings.sort_unstable();
    assert_eq!(headings.len(), 5);
    let item: Item = roll_item(world, &ItemRoll::new(42)).expect("the pool rolls");
    (sites, headings, serde_json::to_string(&item).unwrap())
}

/// The kit's next draws after a load against the kept World's: a hit
/// site's, a volley's spread and an item's roll, five draws into the
/// stream, with the stream `registered` as saved or not.
fn the_next_draws_equal_the_kept_runs_after_a_load(registered: bool) {
    let mut kept = draws_started(registered, 3);
    let save = saved(&kept);
    let mut loaded = draws_rig(registered);
    churn(&mut loaded);
    draws_cast(&mut loaded);
    let report = restore_world(&mut loaded, &save, &(Restored,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_ne!(named(&kept, "ada"), named(&loaded, "ada"), "other handles");
    let kept_draws = next_draws(&mut kept);

    // Sensitive: a World one draw further on draws otherwise, in each of
    // the three.
    let ahead = next_draws(&mut draws_started(registered, 4));
    assert_ne!(ahead.0, kept_draws.0, "the sites");
    assert_ne!(ahead.1, kept_draws.1, "the spread");
    assert_ne!(ahead.2, kept_draws.2, "the roll");

    assert_eq!(next_draws(&mut loaded), kept_draws);
}

#[test]
fn the_next_draws_equal_the_kept_runs_after_a_load_with_the_stream_registered() {
    the_next_draws_equal_the_kept_runs_after_a_load(true);
}

#[test]
#[ignore = "known issue: a draw with no plugin registering the stream starts it over at a load"]
fn the_next_draws_equal_the_kept_runs_after_a_load_with_no_plugin_registering_the_stream() {
    the_next_draws_equal_the_kept_runs_after_a_load(false);
}

#[test]
fn a_holder_outdoors_keeps_its_next_event_through_a_load() {
    use tungsten_core::EventQueue;
    // A walker in no space, so in the kit's own outdoors, which the
    // membership makes at its first pass and no save holds; its felt
    // temperature is the world's, its body's follows it.
    let build = |fresh: bool| {
        let (mut world, schedule) = rig(SimPlugin::new());
        if fresh {
            churn(&mut world);
        }
        let ada = world.spawn_with((
            Transform::from_position(Vec2::new(500.0, 500.0)),
            stats(&[("felt", 0.0), ("body", 37.0), ("body_target", 37.0)]),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(7.0),
        ));
        name(&mut world, ada, None, "ada").unwrap();
        (world, schedule)
    };
    let (mut kept, mut kept_schedule) = build(false);
    while now(&kept) < 2 * HOUR + 7 * MINUTE {
        step(&mut kept, &mut kept_schedule);
    }
    let save = saved(&kept);
    let (mut loaded, mut loaded_schedule) = build(true);
    restore_world(&mut loaded, &save, &(Restored,)).unwrap();
    // Both a step on, to 2 h 08: whether the step entered Ada into a
    // space, her pending change and her next event.
    let a_step_on = |world: &mut World, schedule: &mut Schedule| {
        step(world, schedule);
        let ada = named(world, "ada");
        let entered = world
            .resource::<EventQueue<SpaceEntered>>()
            .iter()
            .filter(|event| event.entity == ada)
            .count();
        let state = world.get::<SimState>(ada).unwrap();
        (entered, state.pending(), state.next_event())
    };
    let kept_on = a_step_on(&mut kept, &mut kept_schedule);
    assert_eq!(kept_on.0, 0, "the kept run enters her nowhere at 2 h 08");
    assert_eq!(
        a_step_on(&mut loaded, &mut loaded_schedule),
        kept_on,
        "a load reads no input: no entry, no pending change, the unbroken run's next event"
    );
}

#[test]
#[ignore = "known issue: a restore into a started run leaves two residents a key"]
fn a_save_restored_into_a_started_run_in_the_village_leaves_one_resident_a_key() {
    // The activity tests' village at 07:18 with the resident `keeper`,
    // entered once its clock has started, so the keeper is live there.
    let entered = |fresh: bool| {
        let (mut world, mut schedule) = village::village(7.3);
        if fresh {
            churn(&mut world);
        }
        let people: ResidentList = serde_json::from_value(
            json!({ "keeper": { "prefab": "villager", "schedule": "villager" } }),
        )
        .unwrap();
        world
            .resource_mut::<DataRegistry>()
            .insert("people", people);
        village::frame(&mut world, &mut schedule);
        village::enter(&mut world, "village");
        (world, schedule)
    };
    let keepers = |world: &World| {
        world
            .query::<&Resident>()
            .filter(|resident| resident.key() == "keeper")
            .count()
    };
    let (mut kept, mut schedule) = entered(false);
    village::frame(&mut kept, &mut schedule);
    assert_eq!(keepers(&kept), 1, "live in the village");
    let save = saved(&kept);
    // A new run that has started its clock and loaded the village, as
    // `restore_world` asks of a World: its own keeper is live there too.
    let (mut loaded, _) = entered(true);
    assert_eq!(keepers(&loaded), 1, "the new run's own");
    restore_world(&mut loaded, &save, &(village::Spawned,)).unwrap();
    assert_eq!(
        keepers(&loaded),
        1,
        "one live resident a key after a restore"
    );
}

// The kit debug pass, slice B: a holder's keyed draws after a load, with an
// item worn.

#[test]
fn a_status_gained_after_a_load_draws_the_kept_runs_level_on_a_holder_wearing_an_item() {
    use crate::items::inventory::{ItemPlace, move_item};
    // The hamlet at its second step, Cole with a ring slot and a band worn.
    let ringed = |fresh: bool| {
        let (mut world, mut schedule) = rig(SimPlugin::new());
        if fresh {
            churn(&mut world);
        }
        let band: ItemBase = serde_json::from_value(json!({
            "name": "Band", "icon": "band", "slot": "ring",
            "implicit": [{ "stat": "mood", "modifier": { "add": 1 } }]
        }))
        .unwrap();
        world.resource_mut::<DataRegistry>().insert("band", band);
        let cole = hamlet(&mut world, ADA_RATE).cole;
        world.insert(cole, Inventory::new(2).with_slot("ring", "ring"));
        if !fresh {
            step(&mut world, &mut schedule);
            step(&mut world, &mut schedule);
            assert!(give_item(&mut world, cole, Item::new("band")).is_ok());
            move_item(
                &mut world,
                cole,
                ItemPlace::Cell(0),
                ItemPlace::worn("ring"),
            )
            .unwrap();
        }
        world
    };
    let mut kept = ringed(false);
    let save = saved(&kept);
    let mut loaded = ringed(true);
    let report = restore_world(&mut loaded, &save, &(Restored,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    let worn = |world: &World| {
        let bag = world.get::<Inventory>(named(world, "cole")).unwrap();
        bag.worn("ring").map(|item| item.base().to_owned())
    };
    assert_eq!(
        worn(&loaded),
        Some("band".to_owned()),
        "worn after the load"
    );

    // The fever on `called` now: its instance's serial and the level its
    // band drew from the holder's keyed stream.
    let fevered = |world: &mut World, called: &str| -> (u64, Vec<(u32, f64)>) {
        let holder = named(world, called);
        let fever = EffectRequest::new(holder, DataRef::by_id("fever"))
            .with_amount(0.2)
            .apply(world);
        assert_eq!(fever, Applied::Applied);
        let state = world.get::<SimState>(holder).unwrap();
        assert_eq!(state.statuses.len(), 1, "{called}'s one sim status");
        (state.statuses[0].serial, state.statuses[0].drawn.clone())
    };
    // Bram wears nothing: his draw after the load is the kept run's.
    let (kept_bram, loaded_bram) = (fevered(&mut kept, "bram"), fevered(&mut loaded, "bram"));
    assert_eq!(kept_bram.1.len(), 1, "the fever's one drawn band");
    assert_eq!(loaded_bram, kept_bram);
    let ((kept_serial, kept_drawn), (loaded_serial, loaded_drawn)) =
        (fevered(&mut kept, "cole"), fevered(&mut loaded, "cole"));
    assert_eq!(
        loaded_drawn, kept_drawn,
        "Cole's fever drew another level after the load: its serial is {loaded_serial} there and {kept_serial} in the kept run"
    );
}

// The kit debug pass, slice K: a wander's keyed draws after a load.

#[test]
#[ignore = "known issue: a wander's draw counter restarts with the session's clock at a load"]
fn a_wanderers_headings_after_a_load_are_the_kept_runs() {
    use crate::ai::pattern::{Pattern, PatternEntry};
    use crate::motion::top_down::TopDownMover;
    // A saved wanderer alone on a `wander` entry at inertia 0, so its
    // heading is its periods' draws' alone: its last heading, which no save
    // holds and a load chooses again, has no part in it.
    let roaming = |fresh: bool| {
        let (mut world, schedule) = rig(SimPlugin::new());
        if fresh {
            churn(&mut world);
        }
        let roam: PatternEntry =
            serde_json::from_value(json!({ "inertia": 0, "contributors": [{ "wander": {} }] }))
                .unwrap();
        world.resource_mut::<DataRegistry>().insert("roam", roam);
        let wanderer = world.spawn_with((
            Position(Vec2::ZERO),
            TopDownMover::new(60.0),
            Pattern::new("roam"),
        ));
        name(&mut world, wanderer, None, "wanderer").unwrap();
        (world, schedule)
    };
    // Its heading after each of the next `count` steps.
    let headings = |world: &mut World, schedule: &mut Schedule, count: usize| -> Vec<Vec2> {
        (0..count)
            .map(|_| {
                step(world, schedule);
                let wanderer = named(world, "wanderer");
                let pattern = world.get::<Pattern>(wanderer).unwrap();
                pattern.heading().expect("it wanders")
            })
            .collect()
    };
    // Ten seconds on, in the seventh of its 1.5 s periods.
    let (mut kept, mut kept_schedule) = roaming(false);
    headings(&mut kept, &mut kept_schedule, 600);
    let save = saved(&kept);
    let (mut loaded, mut loaded_schedule) = roaming(true);
    let report = restore_world(&mut loaded, &save, &(Restored,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(
        loaded.resource::<KitRng>().seed(),
        kept.resource::<KitRng>().seed(),
        "one seed"
    );
    // Both four periods on.
    let kept_on = headings(&mut kept, &mut kept_schedule, 360);
    let loaded_on = headings(&mut loaded, &mut loaded_schedule, 360);
    // Sensitive: the kept run's heading turns over those periods.
    assert!(
        kept_on.iter().any(|heading| *heading != kept_on[0]),
        "the kept run turns"
    );
    let bits = |heading: &Vec2| heading.to_array().map(f32::to_bits);
    let first = kept_on
        .iter()
        .zip(&loaded_on)
        .position(|(kept, loaded)| bits(kept) != bits(loaded));
    assert_eq!(
        first.map(|at| (at + 1, kept_on[at], loaded_on[at])),
        None,
        "the first step after the load whose heading leaves the kept run's, the kept run's \
         heading there and the loaded one's; the kept clock reads {:.2} s and the loaded {:.2} s",
        kept.resource::<Time>().elapsed(),
        loaded.resource::<Time>().elapsed()
    );
}

/// A person of the crowd the tier's oracle adds: `i` picks its space (the
/// cottage, the barn or the outdoors), its rates and its phase.
fn crowd_person(world: &mut World, i: usize) -> Entity {
    let x = match i % 3 {
        0 => 2.0 + (i * 13 % 96) as f32,
        1 => 202.0 + (i * 17 % 96) as f32,
        _ => 400.0 + (i * 29 % 300) as f32,
    };
    let y = 2.0 + (i * 7 % 96) as f32;
    let people = stats(&[
        ("food", 0.2 + (i * 37 % 80) as f32 / 100.0),
        ("food_rate", -0.002 - (i % 9) as f32 * 0.0015),
        ("mood", 0.0),
        ("felt", 0.0),
        ("warmth", 0.3 + (i % 7) as f32 * 0.1),
        ("warmth_target", (i % 5) as f32 * 0.2),
        ("warmth_fall", 0.1 + (i % 4) as f32 * 0.1),
        ("body", 35.0 + (i % 5) as f32 * 0.6),
        ("body_target", 37.0),
        ("lamp", (i % 2) as f32),
    ]);
    world.spawn_with((
        Transform::from_position(Vec2::new(x, y)),
        people,
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(i as f32 * 1.7),
    ))
}

/// A digest of every holder's sim state, stats, effects and tags as their
/// `Debug` prints them (every float by its shortest exact form), beside the
/// save's state digest.
fn holders_digest(world: &World) -> (u64, u64) {
    let mut text = String::new();
    let mut holders: Vec<Entity> = world.query::<Entity>().collect();
    holders.sort_unstable_by_key(|entity| entity.id());
    for entity in holders {
        use std::fmt::Write;
        let _ = writeln!(
            text,
            "{entity:?} {:?} {:?} {:?} {:?}",
            world.get::<SimState>(entity),
            world.get::<Stats>(entity),
            world.get::<crate::damage::effects::Effects>(entity),
            world.get::<Tags>(entity),
        );
    }
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in text.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    (
        hash,
        tungsten_core::save::state_digest(world).unwrap_or_default(),
    )
}

/// A crowd run's digests a step, its events in order and the tier's counts.
type CrowdRun = (Vec<(u64, u64)>, Vec<(Entity, u64)>, [u64; 4]);

/// The crowded hamlet run `steps` steps with `workers`, a change in the
/// frame before many of them: spawns (a slot reused), despawns, archetype
/// moves (a bag, a body, stats and tags taken and given back), a fever (a
/// sim status, so statuses that change and bands that run outputs), a
/// space no space holds and an effect whose ID the registry lost. Each
/// step's digests, the events in the order they ran and the tier's counts.
fn crowd_run(workers: Option<tungsten_core::SystemWorkers>, steps: usize) -> CrowdRun {
    let (mut world, mut schedule) = rig(SimPlugin::new());
    if let Some(workers) = workers {
        world.insert_resource(workers);
    }
    world.insert_resource(crate::sim::pass::EventTrace::default());
    world.insert_resource(crate::sim::pass::TierSeen::default());
    let hamlet = hamlet(&mut world, ADA_RATE);
    let mut crowd: Vec<Entity> = (0..100).map(|i| crowd_person(&mut world, i)).collect();
    let ghost: Effect = serde_json::from_value(json!({
        "intensity": { "max": 1, "rate": 0.02 },
        "bands": [{ "at": { "min": 0.3, "max": 0.3 }, "grant": ["status.fever"] }]
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("ghost", ghost);
    let mut digests = Vec::new();
    for step_at in 0..steps {
        let pick = |k: usize| crowd[(step_at * 7 + k) % crowd.len()];
        match step_at % 24 {
            3 => crowd.push(crowd_person(&mut world, step_at)),
            5 => {
                let gone = crowd.swap_remove(step_at % crowd.len());
                world.despawn(gone);
            }
            7 => {
                let entity = pick(1);
                world.insert(entity, Counters::new());
            }
            9 => {
                let entity = pick(2);
                if world.has::<Tags>(entity) {
                    world.remove_component::<Tags>(entity);
                } else {
                    world.insert(entity, Tags::new([] as [&str; 0]));
                }
            }
            11 => {
                let entity = pick(3);
                let _ = EffectRequest::new(entity, DataRef::by_id("fever"))
                    .with_amount(0.3 + (step_at % 5) as f32 * 0.15)
                    .apply(&mut world);
            }
            13 => {
                let entity = pick(4);
                if world.has::<Body>(entity) {
                    world.remove_component::<Body>(entity);
                } else {
                    world.insert(entity, Body::new("humanoid"));
                }
            }
            15 => {
                let entity = pick(5);
                if let Some(stats) = world.remove_component::<Stats>(entity) {
                    world.insert(pick(6), Counters::new());
                    crate::sim::pass::settle(&mut world, entity);
                    world.insert(entity, stats);
                }
            }
            17 => {
                // A space the share does not hold: a person's own.
                let (entity, other) = (pick(7), pick(8));
                if let Some(state) = world.get_mut::<SimState>(entity) {
                    state.space = Some(other);
                }
            }
            19 => {
                let entity = pick(9);
                let _ = EffectRequest::new(entity, DataRef::by_id("ghost"))
                    .with_amount(0.5)
                    .apply(&mut world);
            }
            21 if step_at > 100 => {
                // The ghost is no sim status any more: its instances' statuses
                // leave at their holders' next events.
                let plain: Effect =
                    serde_json::from_value(json!({ "grant": ["status.fever"] })).unwrap();
                world.resource_mut::<DataRegistry>().insert("ghost", plain);
            }
            _ => {}
        }
        step(&mut world, &mut schedule);
        digests.push(holders_digest(&world));
    }
    let _ = hamlet.ada;
    let trace = std::mem::take(&mut world.resource_mut::<crate::sim::pass::EventTrace>().events);
    (
        digests,
        trace,
        world.resource::<crate::sim::pass::TierSeen>().0,
    )
}

#[test]
fn the_character_tier_forks_as_it_runs_in_place_at_every_count_and_chunk() {
    const STEPS: usize = 240;
    let (alone, trace, seen) = crowd_run(None, STEPS);
    assert_eq!(seen, [0; 4], "no tier forks without workers");
    assert!(
        trace.len() > 2_000,
        "the crowd's events ran: {}",
        trace.len()
    );
    let mut forked = [0; 4];
    for participants in [1, 2, 3, 4, 6, 12] {
        for chunk in [1, 2, 3, 7, 64] {
            let workers = tungsten_core::SystemWorkers::forced(participants, chunk);
            let (got, got_trace, seen) = crowd_run(Some(workers), STEPS);
            if let Some(step_at) = (0..STEPS).find(|&i| got[i] != alone[i]) {
                panic!(
                    "{participants} participants, chunks of {chunk}: the World differs at step {step_at}"
                );
            }
            assert_eq!(
                got_trace, trace,
                "{participants} participants, chunks of {chunk}: the events ran in another order"
            );
            if participants == 1 {
                assert_eq!(seen, [0; 4], "one participant runs the base pass");
            } else {
                assert!(seen[0] > 0, "{participants}, {chunk}: the tier forked");
            }
            for (sum, count) in forked.iter_mut().zip(seen) {
                *sum += count;
            }
        }
    }
    // Every outcome taken: events done on the workers, rests and wholes.
    assert!(
        forked[1] > 0 && forked[2] > 0 && forked[3] > 0,
        "outcomes {forked:?}"
    );
}

/// The sim bench's first frames, small: `people` whose food falls slowly
/// from high, no band near, and no space, so the membership pass spawns
/// the outdoors after the pass that started them and lists them in it, and
/// the outdoors' start at the next pass marks them all before a round of
/// characters alone; a budget of 4.
/// Each step's digests, the events in order and the tier's counts.
fn outdoors_first_run(
    workers: Option<tungsten_core::SystemWorkers>,
    people: usize,
    steps: usize,
) -> CrowdRun {
    let (mut world, mut schedule) = rig(SimPlugin::new());
    if let Some(workers) = workers {
        world.insert_resource(workers);
    }
    world.resource_mut::<SimSettings>().budget = 4;
    world.insert_resource(crate::sim::pass::EventTrace::default());
    world.insert_resource(crate::sim::pass::TierSeen::default());
    for i in 0..people {
        world.spawn_with((
            Transform::from_position(Vec2::new(
                400.0 + (i * 29 % 300) as f32,
                2.0 + (i * 7 % 96) as f32,
            )),
            stats(&[
                ("food", 0.9 - (i % 7) as f32 * 0.01),
                ("food_rate", -0.001 - (i % 5) as f32 * 0.0005),
                ("mood", 0.0),
            ]),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(i as f32 * 1.7),
        ));
    }
    let mut digests = Vec::new();
    for _ in 0..steps {
        step(&mut world, &mut schedule);
        digests.push(holders_digest(&world));
    }
    let trace = std::mem::take(&mut world.resource_mut::<crate::sim::pass::EventTrace>().events);
    (
        digests,
        trace,
        world.resource::<crate::sim::pass::TierSeen>().0,
    )
}

/// The holders marked before a round whose tier forks, by the outdoors'
/// start at the pass, join the step over the budget as the serial pass
/// joins them after its next event: the tier forked runs as in place.
#[test]
fn the_character_tier_joins_the_holders_the_outdoors_start_marked() {
    const STEPS: usize = 48;
    let (alone, trace, seen) = outdoors_first_run(None, 40, STEPS);
    assert_eq!(seen, [0; 4], "no tier forks without workers");
    for (participants, chunk) in [(2, 1), (3, 2), (6, 3), (12, 1)] {
        let workers = tungsten_core::SystemWorkers::forced(participants, chunk);
        let (got, got_trace, seen) = outdoors_first_run(Some(workers), 40, STEPS);
        if let Some(step_at) = (0..STEPS).find(|&i| got[i] != alone[i]) {
            panic!(
                "{participants} participants, chunks of {chunk}: the World differs at step {step_at}"
            );
        }
        assert_eq!(
            got_trace, trace,
            "{participants} participants, chunks of {chunk}: the events ran in another order"
        );
        assert!(
            seen[1] > 0,
            "{participants}, {chunk}: events done on the workers"
        );
    }
}

/// A crowd person with factor stats: every fifth holds `status_strength`
/// (a lined status's lines are placed again at each of its events, the
/// step's `mirror_own` `Err`), every seventh `status_rate`.
fn tier_person(world: &mut World, i: usize) -> Entity {
    let entity = crowd_person(world, i);
    if i.is_multiple_of(5) || i.is_multiple_of(7) {
        let mut held = world.remove_component::<Stats>(entity).unwrap();
        if i.is_multiple_of(5) {
            held = held.with("status_strength", 1.0);
        }
        if i.is_multiple_of(7) {
            held = held.with("status_rate", 1.5);
        }
        world.insert(entity, held);
    }
    entity
}

/// The step's event queues and the runtime's shared lists as their `Debug`
/// prints them, hashed: the order of the outputs the tier's apply runs.
fn tier_queues(world: &World) -> u64 {
    use std::fmt::Write;
    let mut text = String::new();
    if let Some(queue) =
        world.get_resource::<tungsten_core::EventQueue<crate::damage::effects::EffectApplied>>()
    {
        for event in queue.iter() {
            let _ = writeln!(text, "applied {event:?}");
        }
    }
    if let Some(queue) =
        world.get_resource::<tungsten_core::EventQueue<crate::damage::effects::EffectExpired>>()
    {
        for event in queue.iter() {
            let _ = writeln!(text, "expired {event:?}");
        }
    }
    if let Some(queue) =
        world.get_resource::<tungsten_core::EventQueue<crate::react::world_cues::WorldCue>>()
    {
        for event in queue.iter() {
            let _ = writeln!(text, "cue {event:?}");
        }
    }
    if let Some(runtime) = world.get_resource::<crate::sim::pass::SimRuntime>() {
        let _ = writeln!(
            text,
            "runtime {:?} {:?} {:?} {} {} {:?} {:?}",
            runtime.interrupts,
            runtime.marked,
            runtime.in_process,
            runtime.at,
            runtime.warned,
            runtime.stamp,
            runtime.arrivals,
        );
    }
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in text.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

/// A verifier's run's digests a step (holders, save, queues), the events in
/// order and the tier's counts.
type TierRun = (Vec<(u64, u64, u64)>, Vec<(Entity, u64)>, [u64; 4]);

/// The hamlet and `people` of the crowd, `steps` steps with `workers`: sim
/// statuses whose bands run every sim output (apply, build, delta, cue,
/// remove, consume, an `on_end`), a lined status whose factor follows its
/// intensity, holders with `status_strength` and `status_rate`, an effect
/// that becomes a sim status with a drawn band mid-run (its instances'
/// statuses start at their holders' next events, the definitions taken
/// again), spawns, despawns and bodies given and taken.
fn tier_run(workers: Option<tungsten_core::SystemWorkers>, people: usize, steps: usize) -> TierRun {
    let (mut world, mut schedule) = rig(SimPlugin::new());
    if let Some(workers) = workers {
        world.insert_resource(workers);
    }
    world.insert_resource(crate::sim::pass::EventTrace::default());
    world.insert_resource(crate::sim::pass::TierSeen::default());
    let _hamlet = hamlet(&mut world, ADA_RATE);
    world
        .resource_mut::<DataRegistry>()
        .insert("identity", Curve::new([(0.0, 0.0), (1.0, 1.0)]));
    for (id, effect) in [
        (
            "scaled",
            json!({ "intensity": { "max": 1, "rate": -0.25 },
                    "modifiers": [{ "stat": "food_rate", "modifier": { "add": -0.002 } }],
                    "scale": { "curve": "identity", "into": ["modifiers"] } }),
        ),
        (
            "trigger",
            json!({ "intensity": { "max": 1, "rate": -0.6 }, "hours": 2,
                    "bands": [{ "at": { "min": 0.4, "max": 0.6 }, "grant": ["status.fever"],
                                "lines": [{ "stat": "mood", "modifier": { "add": -1 } }],
                                "enter": [{ "apply": { "status": "added" } },
                                          { "build": { "status": "built", "amount": 0.25 } },
                                          { "delta": { "stat": "food", "amount": -0.05 } },
                                          { "cue": { "name": "chime" } }],
                                "exit": [{ "remove": "added" },
                                         { "consume": { "status": "built", "amount": 0.1 } },
                                         { "cue": { "name": "chime_out" } }] }],
                    "on_end": [{ "delta": { "stat": "food", "amount": 0.02 } }] }),
        ),
        (
            "added",
            json!({ "intensity": { "max": 1, "rate": -0.3 },
                    "modifiers": [{ "stat": "food_rate", "modifier": { "add": -0.001 } }] }),
        ),
        ("built", json!({ "intensity": { "max": 1, "rate": -0.2 } })),
        (
            "late",
            json!({ "intensity": { "max": 1, "decay": 0.01 }, "grant": ["status.fever"] }),
        ),
    ] {
        let effect: Effect = serde_json::from_value(effect).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    let mut crowd: Vec<Entity> = (0..people).map(|i| tier_person(&mut world, i)).collect();
    let mut digests = Vec::new();
    for step_at in 0..steps {
        let pick = |k: usize| crowd[(step_at * 11 + k * 13) % crowd.len()];
        match step_at % 16 {
            2 => {
                for k in 0..3 {
                    let _ = EffectRequest::new(pick(k), DataRef::by_id("trigger"))
                        .with_amount(0.95)
                        .apply(&mut world);
                }
            }
            4 => {
                for k in 3..5 {
                    let _ = EffectRequest::new(pick(k), DataRef::by_id("scaled"))
                        .with_amount(0.8)
                        .apply(&mut world);
                }
            }
            6 => {
                let _ = EffectRequest::new(pick(5), DataRef::by_id("late"))
                    .with_amount(0.7)
                    .apply(&mut world);
            }
            8 if step_at % 64 == 40 => {
                // `late` becomes a sim status with a drawn band.
                let late: Effect = serde_json::from_value(json!({
                    "intensity": { "max": 1, "rate": -0.1 },
                    "bands": [{ "at": { "min": 0.2, "max": 0.8 }, "grant": ["status.fever"],
                                "enter": [{ "cue": { "name": "late_in" } }] }]
                }))
                .unwrap();
                world.resource_mut::<DataRegistry>().insert("late", late);
            }
            8 if step_at % 64 == 8 && step_at > 8 => {
                // And back to a plain effect: its statuses leave.
                let late: Effect = serde_json::from_value(
                    json!({ "intensity": { "max": 1, "decay": 0.01 }, "grant": ["status.fever"] }),
                )
                .unwrap();
                world.resource_mut::<DataRegistry>().insert("late", late);
            }
            10 => crowd.push(tier_person(&mut world, 1000 + step_at)),
            12 => {
                let gone = crowd.swap_remove(step_at % crowd.len());
                world.despawn(gone);
            }
            14 => {
                let entity = pick(6);
                if world.has::<Body>(entity) {
                    world.remove_component::<Body>(entity);
                } else {
                    world.insert(entity, Body::new("humanoid"));
                }
            }
            _ => {}
        }
        step(&mut world, &mut schedule);
        let (held, saved) = holders_digest(&world);
        digests.push((held, saved, tier_queues(&world)));
    }
    let trace = std::mem::take(&mut world.resource_mut::<crate::sim::pass::EventTrace>().events);
    (
        digests,
        trace,
        world.resource::<crate::sim::pass::TierSeen>().0,
    )
}

/// Compares a run against `alone` at each step, its trace too.
fn tier_same(label: &str, alone: &TierRun, got: &TierRun) {
    let steps = alone.0.len();
    if let Some(step_at) = (0..steps).find(|&i| got.0[i] != alone.0[i]) {
        panic!(
            "{label}: the World differs at step {step_at}: (holders, save, queues) {:?} forked, {:?} in place",
            got.0[step_at], alone.0[step_at]
        );
    }
    if got.1 != alone.1 {
        let at = got
            .1
            .iter()
            .zip(&alone.1)
            .position(|(a, b)| a != b)
            .unwrap_or(got.1.len().min(alone.1.len()));
        panic!(
            "{label}: the events ran in another order from event {at} ({} vs {} events)",
            got.1.len(),
            alone.1.len()
        );
    }
}

#[test]
fn the_character_tier_forks_exactly_with_outputs_strength_scales_and_late_statuses() {
    const STEPS: usize = 200;
    let alone = tier_run(None, 120, STEPS);
    assert_eq!(alone.2, [0; 4], "no tier forks without workers");
    let mut forked = [0; 4];
    for (participants, chunk) in [(2, 1), (3, 2), (4, 3), (6, 7), (12, 1), (2, 64)] {
        let workers = tungsten_core::SystemWorkers::forced(participants, chunk);
        let got = tier_run(Some(workers), 120, STEPS);
        tier_same(
            &format!("{participants} participants, chunks of {chunk}"),
            &alone,
            &got,
        );
        assert!(got.2[0] > 0, "{participants}, {chunk}: the tier forked");
        for (sum, count) in forked.iter_mut().zip(got.2) {
            *sum += count;
        }
    }
    assert!(
        forked[1] > 0 && forked[2] > 0 && forked[3] > 0,
        "outcomes {forked:?}"
    );
}

/// `outdoors_first_run` at the bench's own budget (512) and the release
/// pool (not forced: `TIER_MIN` 512, `TIER_CHUNK` 128): `people` with no
/// space, so the outdoors' start marks them all and a round of the
/// budget's 512 characters, then one of those joined, runs; the queues and
/// the runtime digested too.
fn tier_release_run(
    workers: Option<tungsten_core::SystemWorkers>,
    people: usize,
    steps: usize,
) -> TierRun {
    let (mut world, mut schedule) = rig(SimPlugin::new());
    if let Some(workers) = workers {
        world.insert_resource(workers);
    }
    world.insert_resource(crate::sim::pass::EventTrace::default());
    world.insert_resource(crate::sim::pass::TierSeen::default());
    for i in 0..people {
        let entity = world.spawn_with((
            Transform::from_position(Vec2::new(
                400.0 + (i * 29 % 300) as f32,
                2.0 + (i * 7 % 96) as f32,
            )),
            stats(&[
                ("food", 0.9 - (i % 7) as f32 * 0.01),
                ("food_rate", -0.001 - (i % 5) as f32 * 0.0005),
                ("mood", 0.0),
                ("felt", 0.0),
                ("lamp", (i % 2) as f32),
            ]),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase((i % 3) as f32),
        ));
        if i % 9 == 0 {
            world.insert(entity, Body::new("humanoid"));
        }
    }
    let mut digests = Vec::new();
    for _ in 0..steps {
        step(&mut world, &mut schedule);
        let (held, saved) = holders_digest(&world);
        digests.push((held, saved, tier_queues(&world)));
    }
    let trace = std::mem::take(&mut world.resource_mut::<crate::sim::pass::EventTrace>().events);
    (
        digests,
        trace,
        world.resource::<crate::sim::pass::TierSeen>().0,
    )
}

#[test]
fn the_character_tier_forks_exactly_at_its_release_thresholds() {
    const STEPS: usize = 40;
    let mut forked = [0; 4];
    for people in [700, 1100] {
        let alone = tier_release_run(None, people, STEPS);
        assert_eq!(alone.2, [0; 4], "no tier forks without workers");
        for participants in [1, 2, 3, 6, 12] {
            let workers = tungsten_core::SystemWorkers::new(participants);
            let got = tier_release_run(Some(workers), people, STEPS);
            tier_same(
                &format!("{people} people, {participants} participants (release pool)"),
                &alone,
                &got,
            );
            for (sum, count) in forked.iter_mut().zip(got.2) {
                *sum += count;
            }
        }
    }
    assert!(
        forked[0] > 0 && forked[1] > 0,
        "a release-sized tier forked and ran events on the workers: {forked:?}"
    );
}
