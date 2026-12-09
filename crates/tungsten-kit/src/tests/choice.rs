use super::*;
use crate::ai::mind::MindPlugin;
use crate::ai::mind::tests::{insert_behaviour, insert_curve, insert_mind, step};
use crate::ai::smart::{Advert, SmartObject, SmartObjectsPlugin, reservation_of};
use crate::foundation::lines::Line;
use crate::foundation::rng::KitRng;
use crate::foundation::spans::SimState;
use crate::foundation::stats::{StatBoundsList, Stats, StatsPlugin};
use crate::foundation::tags::{TagFilter, TagsPlugin};
use crate::motion::top_down::TopDownMoverPlugin;
use crate::nav::navigator::NavPlugin;
use crate::overlap::interact::InteractPlugin;
use crate::react::counters::{CountersPlugin, Flags};
use crate::react::cues::CuesPlugin;
use crate::sim::spaces::{Space, SpaceShape, SpacesPlugin};
use crate::sim::{Calendar, DaySchedule, SimPlugin};
use glam::Vec2;
use tungsten_core::physics::{PhysicsPlugin, Position};
use tungsten_core::{CommandBuffer, DataRegistry, Plugin, Schedule, TilemapRegistry};

/// Where Tobin stands: 8 px a metre, the fire pit 40 m east, the tavern
/// 60 m south, home 120 m west and the well bench 20 m north.
const TOBIN: Vec2 = Vec2::new(2000.0, 2000.0);

/// The world of §10.3: Tobin at 19:10 in a leisure block, his needs, the
/// four candidates and the two enclosed spaces.
struct Square {
    world: World,
    schedule: Schedule,
    tobin: Entity,
    pit: Entity,
    tavern: Entity,
    home: Entity,
    bench: Entity,
}

fn square(claustrophobic: bool) -> Square {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(Flags::default());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TagsPlugin::new()
        .with_tags(["space.enclosed", "activity.leisure", "tobin"])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    CountersPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    InteractPlugin.build(&mut schedule, &mut world);
    NavPlugin.build(&mut schedule, &mut world);
    SmartObjectsPlugin.build(&mut schedule, &mut world);
    MindPlugin.build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    SpacesPlugin.build(&mut schedule, &mut world);
    world.register_data_kind::<DaySchedule>("schedules");
    schedule.resolve().unwrap();
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 1, "start": { "hour": 19.1667 },
        "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    let day: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 6, "to": 18, "at": "town.square", "activity": "work" },
        { "from": 18, "to": 22, "at": "town.green", "activity": "leisure" },
        { "from": 22, "to": 6, "at": "town.home", "activity": "sleep" }
    ] }))
    .unwrap();
    let needs: StatBoundsList = serde_json::from_value(json!({
        "food": { "min": 0, "max": 1, "urgency": [[0.35, 0.4625], [1, 0]] },
        "social": { "min": 0, "max": 1, "urgency": [[0.30, 0.43], [1, 0]] },
        "body_temp": { "min": 30, "max": 42 },
        "warmth": { "min": 0, "max": 1,
            "from": { "stat": "body_temp", "curve": [[35, 0], [37, 1]] },
            "urgency": [[0.6, 0.48], [1, 0]] },
        "rest": { "min": 0, "max": 1, "urgency": [[0.9, 0.075], [1, 0]] }
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert("tobin_day", day);
    data.insert("needs", needs);
    insert_curve(&mut world, "dist_falloff", &[[0.0, 1.0], [2000.0, 0.0]]);
    insert_behaviour(
        &mut world,
        "loiter",
        json!({ "steps": [{ "wait": "rethink" }] }),
    );
    insert_mind(
        &mut world,
        "villager",
        json!({ "considerations": [
            { "input": "available" },
            { "input": "schedule" },
            { "input": "benefit" },
            { "input": "distance", "curve": "dist_falloff" }
        ], "search": 1000 }),
    );
    let leisure = |advert: Advert| advert.with_tags(["activity.leisure"]);
    // The fire pit's six places ring it; the first stands 320 px east.
    let ring: Vec<Vec2> = (0..6)
        .map(|k| {
            let angle = std::f32::consts::PI + k as f32 * std::f32::consts::TAU / 6.0;
            Vec2::new(angle.cos(), angle.sin()) * 24.0
        })
        .collect();
    let pit = world.spawn_with((
        Position(TOBIN + Vec2::new(344.0, 0.0)),
        Tag::new("fire_pit"),
        SmartObject::new([leisure(
            Advert::new("sit_by_fire", "loiter")
                .satisfying("warmth", 0.6)
                .satisfying("social", 0.3)
                .with_capacity(6)
                .with_spots(ring),
        )]),
    ));
    let tavern = world.spawn_with((
        Position(TOBIN + Vec2::new(0.0, 480.0)),
        Tag::new("tavern_hearth"),
        SmartObject::new([leisure(
            Advert::new("drink", "loiter")
                .satisfying("warmth", 0.8)
                .satisfying("social", 0.5)
                .satisfying("food", 0.6)
                .with_capacity(4),
        )]),
    ));
    let home = world.spawn_with((
        Position(TOBIN + Vec2::new(-960.0, 0.0)),
        Tag::new("home_stove"),
        SmartObject::new([leisure(
            Advert::new("cook", "loiter")
                .satisfying("warmth", 0.7)
                .satisfying("food", 0.4),
        )]),
    ));
    let bench = world.spawn_with((
        Position(TOBIN + Vec2::new(0.0, -160.0)),
        Tag::new("well_bench"),
        SmartObject::new([leisure(
            Advert::new("rest", "loiter")
                .satisfying("rest", 0.2)
                .satisfying("social", 0.1),
        )]),
    ));
    for rect in [
        [1900.0, 2400.0, 200.0, 200.0],
        [940.0, 1900.0, 200.0, 200.0],
    ] {
        world.spawn_with((
            Space::new(SpaceShape::Rect(rect)),
            Tags::new(["space.enclosed"]),
        ));
    }
    let mut stats = Stats::new()
        .with("food", 0.35)
        .with("social", 0.30)
        .with("body_temp", 36.2)
        .with("warmth", 0.0)
        .with("rest", 0.9);
    if claustrophobic {
        stats.add_line(
            "weight",
            "trait:claustrophobic",
            Line::new(Modifier::Mul(0.4)).with(TagFilter::new().all(["space.enclosed"])),
        );
    }
    let tobin = world.spawn_with((
        Position(TOBIN),
        stats,
        SimState::new(),
        Tags::new(["tobin"]),
    ));
    // A step before the mind: the spaces' index built and warmth derived,
    // as a running world has them when Tobin chooses at 19:10.
    step(&mut world, &mut schedule);
    world.insert(tobin, Mind::new("villager").with_schedule("tobin_day"));
    Square {
        world,
        schedule,
        tobin,
        pit,
        tavern,
        home,
        bench,
    }
}

/// `value` to four places.
fn places(value: f64, expected: f64) -> bool {
    (value - expected).abs() < 5e-5
}

/// A candidate's benefit, product and score.
fn row(record: &ChoiceRecord, object: Entity) -> [f64; 3] {
    let candidate = record
        .candidates
        .iter()
        .find(|candidate| candidate.object == object)
        .expect("a candidate");
    let benefit = candidate
        .considerations
        .iter()
        .find(|consideration| consideration.input == "benefit")
        .and_then(|consideration| consideration.reading)
        .map_or(f64::NAN, |[raw, ..]| raw);
    [benefit, candidate.product, candidate.score]
}

#[test]
fn tobin_chooses_the_fire_pit_as_section_10_3_scores_it() {
    let Square {
        mut world,
        mut schedule,
        tobin,
        pit,
        tavern,
        home,
        bench,
    } = square(true);
    world.insert_resource(KitExplain::new());
    step(&mut world, &mut schedule);
    let warmth = world.get::<Stats>(tobin).unwrap().get("warmth").unwrap();
    assert!((warmth - 0.6).abs() < 1e-5, "derived from 36.2: {warmth}");
    let record = world
        .resource::<KitExplain>()
        .last_choice()
        .expect("think's record");
    println!("{record}");
    let expected = [
        (pit, [0.4170, 0.5639, 0.5639]),
        (tavern, [0.8765, 0.8589, 0.3435]),
        (home, [0.5210, 0.5008, 0.2003]),
        (bench, [0.0580, 0.0965, 0.0965]),
    ];
    for (object, values) in expected {
        let got = row(&record, object);
        println!(
            "{object:?}: benefit {:.4}, product {:.4}, score {:.4}",
            got[0], got[1], got[2]
        );
        for (got, want) in got.iter().zip(values) {
            assert!(places(*got, want), "{object:?}: {got:.6} for {want}");
        }
    }
    assert_eq!(record.won().map(|won| won.object), Some(pit));
    assert_eq!(record.reserved, Some(0), "one of its six places");
    let held = reservation_of(&world, tobin).unwrap();
    assert_eq!((held.object(), held.place()), (pit, 0));
    assert_eq!(record.won().unwrap().capacity, 6);
}

#[test]
fn without_the_trait_the_tavern_wins_at_0_8589() {
    let Square {
        mut world,
        mut schedule,
        tobin,
        tavern,
        ..
    } = square(false);
    step(&mut world, &mut schedule);
    let mind = world.get::<Mind>(tobin).unwrap();
    assert_eq!(mind.object(), Some(tavern));
    assert!(places(mind.score(), 0.8589), "{}", mind.score());
}

#[test]
fn explain_choice_prints_each_consideration_the_weight_lines_and_the_winner() {
    let Square {
        mut world,
        mut schedule,
        tobin,
        ..
    } = square(true);
    step(&mut world, &mut schedule);
    let text = explain_choice(&world, tobin).unwrap().to_string();
    for column in [
        "candidate",
        "satisfies",
        "available",
        "schedule",
        "benefit",
        "distance",
        "product",
        "weight",
        "score",
    ] {
        assert!(text.contains(column), "{column}: {text}");
    }
    assert!(text.contains("fire_pit sit_by_fire 0/6"), "{text}");
    assert!(text.contains("social 0.30, warmth 0.60"), "{text}");
    assert!(
        text.contains("weight  trait:claustrophobic  mul 0.40  with space.enclosed  applied"),
        "{text}"
    );
    assert!(text.contains("winner fire_pit sit_by_fire"), "{text}");
    assert!(
        text.contains("(+0.10 inertia)"),
        "the running choice: {text}"
    );
}

#[test]
fn explain_choice_reserves_nothing_and_draws_nothing() {
    let Square {
        mut world,
        tobin,
        pit,
        ..
    } = square(true);
    world.insert_resource(KitRng::seeded(5));
    let record = explain_choice(&world, tobin).unwrap();
    assert_eq!(record.won().map(|won| won.object), Some(pit));
    assert_eq!(record.reserved, None);
    assert!(
        world
            .resource::<crate::ai::smart::Reservations>()
            .is_empty()
    );
    assert_eq!(world.resource::<KitRng>().draws(), 0);
    let mind = world.get::<Mind>(tobin).unwrap();
    assert_eq!((mind.behaviour(), mind.run.choices), (None, 0));
    // A tie records its keyed draw, still moving no stream.
    let twin = world.spawn_with((
        Position(TOBIN + Vec2::new(-344.0, 0.0)),
        Tag::new("twin_pit"),
        SmartObject::new([Advert::new("sit_by_fire", "loiter")
            .with_tags(["activity.leisure"])
            .satisfying("warmth", 0.6)
            .satisfying("social", 0.3)
            .with_capacity(6)
            .with_spot(Vec2::new(24.0, 0.0))]),
    ));
    let record = explain_choice(&world, tobin).unwrap();
    assert!(record.draw.is_some(), "the pits tie");
    assert!([pit, twin].contains(&record.won().unwrap().object));
    assert_eq!(world.resource::<KitRng>().draws(), 0);
}

#[test]
fn a_choice_under_kit_explain_keeps_its_record() {
    let Square {
        mut world,
        mut schedule,
        tobin,
        pit,
        ..
    } = square(true);
    step(&mut world, &mut schedule);
    assert!(world.get_resource::<KitExplain>().is_none());
    world.insert_resource(KitExplain::new());
    crate::ai::mind::rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    let explain = world.resource::<KitExplain>();
    let record = explain.last_choice().expect("kept");
    assert_eq!(
        (record.entity, record.won().map(|won| won.object)),
        (tobin, Some(pit))
    );
    assert!(matches!(
        explain.records().last(),
        Some(ExplainRecord::Choice(_))
    ));
    assert!(record.world.is_some() && record.game > 0.0);
}

#[test]
fn the_explain_choice_probe_returns_the_table() {
    use tungsten_core::script::ScriptHooks;
    let Square {
        mut world,
        mut schedule,
        tobin,
        ..
    } = square(true);
    step(&mut world, &mut schedule);
    let by_tag =
        ScriptHooks::read_probe(&world, EXPLAIN_CHOICE, &json!({ "entity": "tobin" })).unwrap();
    let text = by_tag.as_str().expect("the table");
    assert!(text.contains("winner fire_pit sit_by_fire"), "{text}");
    let by_slot =
        ScriptHooks::read_probe(&world, EXPLAIN_CHOICE, &json!({ "entity": tobin.id() })).unwrap();
    assert_eq!(by_slot, by_tag);
    assert!(
        ScriptHooks::read_probe(&world, EXPLAIN_CHOICE, &json!({ "entity": "nobody" })).is_err()
    );
}
