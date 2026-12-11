use super::*;
use crate::ai::smart::{SmartObjectsPlugin, reservation_of, reserve, reserved};
use crate::foundation::lines::Line;
use crate::foundation::stats::{Modifier, StatBoundsList, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::intent::action_input::Intent;
use crate::motion::platformer::{PlatformerController, PlatformerControllerPlugin};
use crate::motion::steering::Steering;
use crate::motion::target::Target;
use crate::motion::top_down::{TopDownMover, TopDownMoverPlugin};
use crate::nav::navigator::{NavGoal, NavPlugin, Navigator};
use crate::nav::walker::{Walker, WalkerPlugin};
use crate::overlap::interact::InteractPlugin;
use crate::react::counters::{Counters, CountersPlugin, Flags};
use crate::react::cues::CuesPlugin;
use crate::sim::{DaySchedule, SimPlugin};
use serde_json::json;
use tungsten_core::physics::{Collider, PhysicsPlugin, Position, RigidBodyBundle};
use tungsten_core::{Bundle, CommandBuffer, Stage, TilemapRegistry, Time};

pub(crate) const DT: f32 = 1.0 / 60.0;

/// The tags the tests declare.
const TAGS: [&str; 12] = [
    "team.player",
    "advert.a",
    "advert.b",
    "advert.ammo",
    "advert.post",
    "status.jammed",
    "status.calm",
    "space.enclosed",
    "obj.shrine",
    "activity.work",
    "activity.leisure",
    "status.sleepy",
];

/// A World with physics, tags, stats, counters, cues, the top-down mover,
/// interaction, navigation, smart objects and minds; `sim` adds the sim
/// clock and span pass.
pub(crate) fn rig_with(sim: bool) -> (World, Schedule) {
    rig_of(sim, false)
}

/// [`rig`]'s World with the platformer controller and the walker, a side
/// view's (redo 8.4).
pub(crate) fn rig_platform() -> (World, Schedule) {
    rig_of(false, true)
}

fn rig_of(sim: bool, platform: bool) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(Flags::default());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TagsPlugin::new()
        .with_tags(TAGS)
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    CountersPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    InteractPlugin.build(&mut schedule, &mut world);
    NavPlugin.build(&mut schedule, &mut world);
    SmartObjectsPlugin.build(&mut schedule, &mut world);
    MindPlugin.build(&mut schedule, &mut world);
    if platform {
        PlatformerControllerPlugin.build(&mut schedule, &mut world);
        WalkerPlugin.build(&mut schedule, &mut world);
    }
    if sim {
        SimPlugin::new().build(&mut schedule, &mut world);
    }
    schedule.resolve().unwrap();
    insert_curve(&mut world, "falloff", &[[0.0, 1.0], [1000.0, 0.0]]);
    insert_behaviour(
        &mut world,
        "loiter",
        json!({ "steps": [{ "wait": "rethink" }] }),
    );
    (world, schedule)
}

pub(crate) fn rig() -> (World, Schedule) {
    rig_with(false)
}

/// One fixed step, its commands flushed; its events kept, so a test reads
/// every one sent.
pub(crate) fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

pub(crate) fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule);
    }
}

pub(crate) fn insert_curve(world: &mut World, id: &str, points: &[[f32; 2]]) {
    let curve: Curve = serde_json::from_value(json!(points)).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, curve);
}

pub(crate) fn insert_mind(world: &mut World, id: &str, value: serde_json::Value) {
    let entry: MindEntry = serde_json::from_value(value).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, entry);
}

pub(crate) fn insert_behaviour(world: &mut World, id: &str, value: serde_json::Value) {
    let behaviour: Behaviour = serde_json::from_value(value).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, behaviour);
}

/// The `stats` entry `needs`.
pub(crate) fn declare(world: &mut World, value: serde_json::Value) {
    let list: StatBoundsList = serde_json::from_value(value).unwrap();
    world.resource_mut::<DataRegistry>().insert("needs", list);
}

/// A smart object at `at` offering `adverts`.
pub(crate) fn object(world: &mut World, at: Vec2, adverts: Vec<Advert>) -> Entity {
    world.spawn_with((Position(at), SmartObject::new(adverts)))
}

/// A bodiless holder at `at` of `minds` entry `mind`.
pub(crate) fn holder(world: &mut World, at: Vec2, mind: &str) -> Entity {
    world.spawn_with((Position(at), Mind::new(mind)))
}

/// A bodiless 120 px/s mover at `at` with a navigator, off until a `go`.
pub(crate) fn walker(world: &mut World, at: Vec2, mind: &str) -> Entity {
    let mut navigator = Navigator::new(NavGoal::point(at));
    navigator.set_on(false);
    world.spawn_with((
        Position(at),
        TopDownMover::new(120.0),
        navigator,
        Intent::default(),
        Mind::new(mind),
    ))
}

/// Static ground from `x0` to `x1` across, its top at `top`.
pub(crate) fn ground(world: &mut World, x0: f32, x1: f32, top: f32) -> Entity {
    let half = Vec2::new((x1 - x0) * 0.5, 10.0);
    world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(x0 + half.x, top + half.y)),
        Collider::aabb(half),
    ))
}

/// A 16 × 24 body on a 120 px/s platformer controller, its feet at
/// `feet`, holding a mind of `mind`, with a walker, off until a `go`, when
/// `walking` (redo 8.4).
pub(crate) fn platform_holder(world: &mut World, feet: Vec2, walking: bool, mind: &str) -> Entity {
    let body = RigidBodyBundle::kinematic(
        Position(feet - Vec2::new(0.0, 12.0)),
        Collider::aabb(Vec2::new(8.0, 12.0)),
    );
    let controller = PlatformerController::new(120.0, 300.0).with_gravity(1_500.0);
    let holder = world.spawn_with(body.with((controller, Intent::default(), Mind::new(mind))));
    if walking {
        let mut walker = Walker::new(1.0);
        walker.set_on(false);
        world.insert(holder, walker);
    }
    holder
}

pub(crate) fn mind(world: &World, entity: Entity) -> &Mind {
    world.get::<Mind>(entity).unwrap()
}

pub(crate) fn counts(world: &World) -> MindCounts {
    *world.resource::<MindCounts>()
}

/// A stats component of `pairs`.
fn stats(pairs: &[(&str, f32)]) -> Stats {
    pairs
        .iter()
        .fold(Stats::new(), |stats, &(name, base)| stats.with(name, base))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn the_highest_score_wins_and_reserves_before_its_behaviour_starts() {
    let (mut world, mut schedule) = rig();
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    let far = object(
        &mut world,
        Vec2::new(300.0, 0.0),
        vec![Advert::new("sit", "loiter")],
    );
    let near = object(
        &mut world,
        Vec2::new(100.0, 0.0),
        vec![Advert::new("sit", "loiter")],
    );
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    assert_eq!(mind(&world, tobin).behaviour(), None);
    step(&mut world, &mut schedule);
    let held = reservation_of(&world, tobin).expect("the winner's place");
    assert_eq!(held.object(), near);
    let chosen = mind(&world, tobin);
    assert_eq!(
        (chosen.behaviour(), chosen.step(), chosen.object()),
        (Some("loiter"), Some(0), Some(near))
    );
    assert!(close(chosen.score(), 0.9), "{}", chosen.score());
    assert_eq!((counts(&world).choices(), counts(&world).started()), (1, 1));
    assert_eq!(reserved(&world, far, "sit"), 0);
}

#[test]
fn considerations_compensate_for_their_count_and_a_zero_disqualifies() {
    let (mut world, mut schedule) = rig();
    insert_mind(
        &mut world,
        "two",
        json!({ "considerations": [
            { "input": { "stat": "a" } },
            { "input": { "stat": "b" } }
        ] }),
    );
    object(
        &mut world,
        Vec2::new(50.0, 0.0),
        vec![Advert::new("sit", "loiter")],
    );
    let tobin = holder(&mut world, Vec2::ZERO, "two");
    world.insert(tobin, stats(&[("a", 0.5), ("b", 0.8)]));
    step(&mut world, &mut schedule);
    // Two considerations: each c + (1 − c)·(1 − 1/2)·c; 0.625 × 0.88.
    assert!(close(mind(&world, tobin).score(), 0.625 * 0.88));
    world.get_mut::<Stats>(tobin).unwrap().set_base("b", 0.0);
    rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).behaviour(), None, "a zero disqualifies");
    assert_eq!(reservation_of(&world, tobin), None);
}

#[test]
fn a_considerations_with_scopes_it_to_the_candidates_it_passes() {
    let (mut world, mut schedule) = rig();
    insert_curve(&mut world, "spent", &[[0.0, 1.0], [1.0, 0.0]]);
    insert_mind(
        &mut world,
        "trooper",
        json!({ "considerations": [
            { "input": { "stat": "rounds" }, "curve": "spent", "with": { "any": ["advert.ammo"] } },
            { "input": "distance", "curve": "falloff" }
        ] }),
    );
    let crate_ = object(
        &mut world,
        Vec2::new(50.0, 0.0),
        vec![Advert::new("resupply", "loiter").with_tags(["advert.ammo"])],
    );
    let post = object(
        &mut world,
        Vec2::new(200.0, 0.0),
        vec![Advert::new("guard", "loiter").with_tags(["advert.post"])],
    );
    let full = holder(&mut world, Vec2::ZERO, "trooper");
    world.insert(full, stats(&[("rounds", 1.0)]));
    let short = holder(&mut world, Vec2::ZERO, "trooper");
    world.insert(short, stats(&[("rounds", 0.0)]));
    step(&mut world, &mut schedule);
    // Full on rounds, the crate's stat zeroes it; the post weighs distance
    // alone, uncompensated.
    assert_eq!(mind(&world, full).object(), Some(post));
    assert!(close(mind(&world, full).score(), 0.8));
    // Short of rounds, the crate scores both, each compensated for two.
    assert_eq!(mind(&world, short).object(), Some(crate_));
    let distance = 0.95_f64;
    let expected = distance + (1.0 - distance) * 0.5 * distance;
    assert!(close(mind(&world, short).score(), expected));
}

#[test]
fn an_advert_no_consideration_applies_to_is_no_candidate() {
    let (mut world, mut schedule) = rig();
    insert_mind(
        &mut world,
        "picky",
        json!({ "considerations": [
            { "input": { "stat": "rounds" }, "with": { "any": ["advert.ammo"] } }
        ] }),
    );
    object(
        &mut world,
        Vec2::new(20.0, 0.0),
        vec![Advert::new("guard", "loiter").with_tags(["advert.post"])],
    );
    let tobin = holder(&mut world, Vec2::ZERO, "picky");
    world.insert(tobin, stats(&[("rounds", 0.5)]));
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).behaviour(), None, "no product of 1");
    assert_eq!(counts(&world).choices(), 1);
    let crate_ = object(
        &mut world,
        Vec2::new(40.0, 0.0),
        vec![Advert::new("resupply", "loiter").with_tags(["advert.ammo"])],
    );
    rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(crate_));
    assert!(close(mind(&world, tobin).score(), 0.5));
}

/// A scorer for `holder` of a one-input `minds` entry `entry`.
fn with_scorer<T>(
    world: &World,
    holder: Entity,
    mind: &Mind,
    entry: &MindEntry,
    read: impl FnOnce(&Scorer<'_>) -> T,
) -> T {
    let centre = centre_of(world, holder).unwrap();
    read(&Scorer::new(world, holder, mind, entry, centre).unwrap())
}

fn entry(value: serde_json::Value) -> MindEntry {
    serde_json::from_value(value).unwrap()
}

#[test]
fn benefit_sums_satisfies_by_urgency_capped_at_one() {
    let (mut world, _) = rig();
    insert_curve(&mut world, "want", &[[0.0, 1.0], [1.0, 0.0]]);
    declare(
        &mut world,
        json!({
            "food": { "min": 0, "max": 1, "urgency": "want" },
            "social": { "min": 0, "max": 1, "urgency": "want" },
            "rest": { "min": 0, "max": 1 }
        }),
    );
    let tobin = world.spawn_with((
        Position(Vec2::ZERO),
        stats(&[("food", 0.2), ("social", 0.5), ("rest", 0.1)]),
    ));
    let rule = entry(json!({ "considerations": [{ "input": "benefit" }] }));
    let mind = Mind::new("x");
    let meal = Advert::new("eat", "loiter")
        .satisfying("food", 0.6)
        .satisfying("social", 0.4)
        .satisfying("rest", 1.0);
    let feast = Advert::new("feast", "loiter")
        .satisfying("food", 1.0)
        .satisfying("social", 1.0);
    let drink = Advert::new("drink", "loiter").satisfying("thirst", 1.0);
    with_scorer(&world, tobin, &mind, &rule, |scorer| {
        // 0.6 × 0.8 + 0.4 × 0.5, and rest has no urgency.
        assert!(
            close(scorer.benefit(&meal, tobin, Vec2::ZERO), 0.68),
            "{}",
            scorer.benefit(&meal, tobin, Vec2::ZERO)
        );
        assert!(
            close(scorer.benefit(&feast, tobin, Vec2::ZERO), 1.0),
            "0.8 + 0.5, capped"
        );
        assert!(
            close(scorer.benefit(&drink, tobin, Vec2::ZERO), 0.0),
            "no thirst to read"
        );
    });
}

#[test]
fn a_benefit_scales_by_satisfaction_in_the_adverts_context() {
    let (mut world, _) = rig();
    insert_curve(&mut world, "want", &[[0.0, 1.0], [1.0, 0.0]]);
    declare(
        &mut world,
        json!({
            "food": { "min": 0, "max": 1, "urgency": "want" },
            "social": { "min": 0, "max": 1, "urgency": "want" }
        }),
    );
    let all = |tag: &str| TagFilter::new().all([tag.to_owned()]);
    let mut tastes = stats(&[("food", 0.5), ("social", 0.5)]);
    for (source, factor, tag) in [
        ("trait:gourmet", 2.0, "advert.a"),
        ("trait:pious", 1.5, "obj.shrine"),
        ("trait:loner", 0.5, "need.social"),
    ] {
        tastes.add_line(
            "taste",
            source,
            Line::new(Modifier::Mul(factor)).with(all(tag)),
        );
    }
    let tobin = world.spawn_with((Position(Vec2::ZERO), tastes));
    let tasting = entry(json!({
        "considerations": [{ "input": "benefit" }], "satisfaction": "taste"
    }));
    let plain = entry(json!({ "considerations": [{ "input": "benefit" }] }));
    let mind = Mind::new("x");
    let cooked = Advert::new("eat", "loiter")
        .with_tags(["advert.a"])
        .satisfying("food", 0.4);
    let bread = Advert::new("eat", "loiter").satisfying("food", 0.4);
    let chat = Advert::new("chat", "loiter")
        .satisfying("food", 0.2)
        .satisfying("social", 0.4);
    let table = object(&mut world, Vec2::new(10.0, 0.0), vec![bread.clone()]);
    let shrine = object(&mut world, Vec2::new(20.0, 0.0), vec![bread.clone()]);
    world.insert(shrine, Tags::new(["obj.shrine"]));
    let read = |rule: &MindEntry, advert: &Advert, object: Entity| {
        let spot = centre_of(&world, object).unwrap();
        with_scorer(&world, tobin, &mind, rule, |scorer| {
            scorer.benefit(advert, object, spot)
        })
    };
    // Each need at 0.5 reads an urgency of 0.5.
    assert!(close(read(&tasting, &bread, table), 0.2), "no line passes");
    assert!(
        close(read(&tasting, &cooked, table), 0.4),
        "the advert's tags"
    );
    assert!(
        close(read(&tasting, &bread, shrine), 0.3),
        "the object's tags"
    );
    // 0.2 × 0.5 for food, 0.4 × 0.5 × 0.5 for social.
    assert!(close(read(&tasting, &chat, table), 0.2), "the need's tag");
    assert!(close(read(&plain, &cooked, table), 0.2), "no field reads 1");
    // A distaste below 0 reads 0: it takes nothing from food's share.
    world.get_mut::<Stats>(tobin).unwrap().add_line(
        "taste",
        "trait:hermit",
        Line::new(Modifier::Add(-1.0)).with(all("need.social")),
    );
    let spot = centre_of(&world, table).unwrap();
    let distaste = with_scorer(&world, tobin, &mind, &tasting, |scorer| {
        scorer.benefit(&chat, table, spot)
    });
    assert!(close(distaste, 0.1), "social reads 0: {distaste}");
}

#[test]
fn a_mind_without_satisfaction_scores_as_before() {
    use crate::nav::search::tests::allocations;
    let (mut world, mut schedule) = rig();
    insert_curve(&mut world, "want", &[[0.0, 1.0], [1.0, 0.0]]);
    declare(
        &mut world,
        json!({ "food": { "min": 0, "max": 1, "urgency": "want" } }),
    );
    insert_mind(
        &mut world,
        "plain",
        json!({ "considerations": [{ "input": "benefit" }] }),
    );
    insert_mind(
        &mut world,
        "tasting",
        json!({ "considerations": [{ "input": "benefit" }], "satisfaction": "taste" }),
    );
    // Tobin's taste lines go unread without the field; Ida has no stat;
    // Mira's lines read in the advert's context.
    let tasted = |world: &mut World, mind: &str| {
        let mut lined = stats(&[("food", 0.5)]);
        lined.add_line(
            "taste",
            "trait:gourmet",
            Line::new(Modifier::Mul(2.0)).with(TagFilter::new().all(["need.food"])),
        );
        let who = holder(world, Vec2::ZERO, mind);
        world.insert(who, lined);
        who
    };
    let tobin = tasted(&mut world, "plain");
    let ida = holder(&mut world, Vec2::ZERO, "tasting");
    world.insert(ida, stats(&[("food", 0.5)]));
    let mira = tasted(&mut world, "tasting");
    let meal = Advert::new("eat", "loiter")
        .satisfying("food", 0.4)
        .with_capacity(3);
    let larder = object(&mut world, Vec2::new(10.0, 0.0), vec![meal]);
    step(&mut world, &mut schedule);
    for (who, expected) in [(tobin, 0.2), (ida, 0.2), (mira, 0.4)] {
        assert_eq!(mind(&world, who).object(), Some(larder));
        let score = mind(&world, who).score();
        assert!(close(score, expected), "0.4 × an urgency of 0.5: {score}");
    }
    // A steady choice's scoring allocates nothing; a think's own
    // allocations are its World queries', one each.
    let mut objects = Vec::new();
    objects_in_order(&world, &mut objects);
    let (mut listed, mut ranks) = (Vec::new(), Vec::new());
    for round in 0..2 {
        for who in [tobin, ida, mira] {
            let held = mind(&world, who);
            let entry = entry_of(&world, held).unwrap();
            let before = allocations();
            let scorer = Scorer::new(&world, who, held, entry, Vec2::ZERO).unwrap();
            candidates(&scorer, &objects, held.run.choice, &[], &mut listed);
            let best = ranked(&world, &listed, entry.inertia, 0, 0, &mut ranks);
            let spent = allocations() - before;
            assert!(best.is_some_and(|(score, _)| score > 0.0));
            if round > 0 {
                assert_eq!(spent, 0, "a steady choice's scoring allocates nothing");
            }
        }
    }
    rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(larder));
}

#[test]
fn a_simulated_need_reads_its_span_at_the_steps_world_time() {
    let (mut world, mut schedule) = rig_with(true);
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 8 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("days", calendar);
    insert_curve(&mut world, "want", &[[0.0, 1.0], [1.0, 0.0]]);
    declare(
        &mut world,
        json!({
            "food": { "min": 0, "max": 1, "rate": "food_rate", "urgency": "want" },
            "food_rate": { "min": -10, "max": 10 }
        }),
    );
    let needs = Stats::new()
        .with("food", 0.8)
        .with_bounds("food", 0.0, 1.0)
        .with("food_rate", -0.6);
    let tobin = world.spawn_with((Position(Vec2::ZERO), needs, SimState::new()));
    steps(&mut world, &mut schedule, 30);
    let now = world.resource::<SimClock>().now();
    let span = world
        .get::<SimState>(tobin)
        .unwrap()
        .value("food", now)
        .unwrap();
    let mirror = f64::from(world.get::<Stats>(tobin).unwrap().get("food").unwrap());
    assert!(span < 0.8 - 0.1, "half an hour at −0.6 an hour: {span}");
    assert!(
        (span - mirror).abs() > 1e-3,
        "the mirror waits for an event"
    );
    let rule = entry(json!({ "considerations": [{ "input": "benefit" }] }));
    let mind = Mind::new("x");
    let meal = Advert::new("eat", "loiter").satisfying("food", 1.0);
    let benefit = with_scorer(&world, tobin, &mind, &rule, |scorer| {
        scorer.benefit(&meal, tobin, Vec2::ZERO)
    });
    assert!(
        close(benefit, 1.0 - f64::from(span as f32)),
        "{benefit} by {span}"
    );
}

#[test]
fn the_weight_reads_its_lines_in_the_candidates_context() {
    use crate::sim::spaces::{Space, SpaceShape, SpacesPlugin};
    let (mut world, mut schedule) = rig();
    SpacesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let all = |tag: &str| TagFilter::new().all([tag.to_owned()]);
    let mut weights = Stats::new();
    for (source, factor, line) in [
        ("trait:claustrophobic", 0.4, Line::new(Modifier::Mul(0.4))),
        ("taste:ammo", 2.0, Line::new(Modifier::Mul(2.0))),
        ("fear:shrine", 0.5, Line::new(Modifier::Mul(0.5))),
        ("mood:calm", 3.0, Line::new(Modifier::Mul(3.0))),
    ] {
        let _ = factor;
        let line = match source {
            "trait:claustrophobic" => line.with(all("space.enclosed")),
            "taste:ammo" => line.with(all("advert.ammo")),
            "fear:shrine" => line.with(all("obj.shrine")),
            _ => line.while_holder(all("status.calm")),
        };
        weights.add_line("weight", source, line);
    }
    let tobin = world.spawn_with((Position(Vec2::ZERO), weights));
    let ammo = Advert::new("resupply", "loiter").with_tags(["advert.ammo"]);
    let plain = Advert::new("sit", "loiter");
    let crate_ = object(&mut world, Vec2::new(10.0, 0.0), vec![ammo.clone()]);
    let shrine = object(&mut world, Vec2::new(20.0, 0.0), vec![plain.clone()]);
    world.insert(shrine, Tags::new(["obj.shrine"]));
    let hearth = object(&mut world, Vec2::new(500.0, 500.0), vec![plain.clone()]);
    let tavern = world.spawn_with((
        Space::new(SpaceShape::Rect([400.0, 400.0, 200.0, 200.0])),
        Tags::new(["space.enclosed"]),
    ));
    let bench = object(&mut world, Vec2::new(30.0, 0.0), vec![plain.clone()]);
    // The space index is built at the first pass that finds a sim holder.
    world.spawn_with((Position(Vec2::ZERO), SimState::new()));
    step(&mut world, &mut schedule);
    assert_eq!(
        crate::sim::spaces::space_at(&world, Vec2::new(500.0, 500.0)),
        Some(tavern)
    );
    let rule = entry(json!({ "considerations": [{ "input": "benefit" }] }));
    let mind = Mind::new("x");
    let read = |world: &World, advert: &Advert, object: Entity| {
        let spot = centre_of(world, object).unwrap();
        with_scorer(world, tobin, &mind, &rule, |scorer| {
            scorer.weight(advert, object, spot)
        })
    };
    assert!(close(read(&world, &ammo, crate_), 2.0), "the advert's tags");
    assert!(
        close(read(&world, &plain, shrine), 0.5),
        "the object's tags"
    );
    assert!(
        close(read(&world, &plain, hearth), 0.4),
        "the space's at its spot"
    );
    assert!(close(read(&world, &plain, bench), 1.0), "none passes");
    world.insert(tobin, Tags::new(["status.calm"]));
    assert!(
        close(read(&world, &plain, hearth), 1.2),
        "`while` the holder's"
    );
}

#[test]
fn a_holder_without_a_weight_stat_weighs_one() {
    let (mut world, _) = rig();
    let bare = world.spawn_with((Position(Vec2::ZERO),));
    let lined = world.spawn_with((Position(Vec2::ZERO), Stats::new()));
    world.get_mut::<Stats>(lined).unwrap().add_line(
        "weight",
        "taste:ammo",
        Line::new(Modifier::Mul(0.5)).with(TagFilter::new().all(["advert.ammo"])),
    );
    let based = world.spawn_with((Position(Vec2::ZERO), stats(&[("priority", 2.0)])));
    let ammo = Advert::new("resupply", "loiter").with_tags(["advert.ammo"]);
    let crate_ = object(&mut world, Vec2::new(10.0, 0.0), vec![ammo.clone()]);
    let rule = entry(json!({ "considerations": [{ "input": "benefit" }] }));
    let by_priority = entry(json!({
        "considerations": [{ "input": "benefit" }], "weight": "priority"
    }));
    let mind = Mind::new("x");
    let spot = Vec2::new(10.0, 0.0);
    let read = |holder: Entity, rule: &MindEntry| {
        with_scorer(&world, holder, &mind, rule, |scorer| {
            scorer.weight(&ammo, crate_, spot)
        })
    };
    assert!(close(read(bare, &rule), 1.0), "no stats at all");
    assert!(
        close(read(lined, &rule), 0.5),
        "a base of 1 under its lines"
    );
    assert!(close(read(based, &rule), 1.0), "no `weight` stat");
    assert!(
        close(read(based, &by_priority), 2.0),
        "the entry's own stat"
    );
}

#[test]
fn the_schedule_reads_one_for_its_activity_and_the_blocks_factor_else() {
    let (mut world, mut schedule) = rig_with(true);
    world.register_data_kind::<DaySchedule>("schedules");
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 17.9 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("days", calendar);
    let day: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 6, "to": 18, "at": "town.square", "activity": "work" },
        { "from": 18, "to": 22, "at": "town.green", "activity": "leisure", "factor": 0.6 },
        { "from": 22, "to": 6, "at": "town.home", "activity": "any" }
    ] }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("tobin_day", day);
    let tobin = world.spawn_with((Position(Vec2::ZERO),));
    step(&mut world, &mut schedule);
    let rule = entry(json!({ "considerations": [{ "input": "schedule" }] }));
    let work = Advert::new("haul", "loiter").with_tags(["activity.work"]);
    let play = Advert::new("dance", "loiter").with_tags(["activity.leisure"]);
    let plain = Advert::new("sit", "loiter");
    let read = |world: &World, mind: &Mind, advert: &Advert| {
        with_scorer(world, tobin, mind, &rule, |scorer| {
            scorer
                .score(advert, Entity::PLACEHOLDER, None, true, Vec2::ZERO)
                .unwrap()
                .read[0]
                .unwrap()
                .raw
        })
    };
    let scheduled = Mind::new("x").with_schedule("tobin_day");
    let free = Mind::new("x");
    assert!(close(read(&world, &scheduled, &work), 1.0), "17:5x: work");
    assert!(
        close(read(&world, &scheduled, &plain), 0.25),
        "the default factor"
    );
    assert!(close(read(&world, &free, &plain), 1.0), "no schedule");
    // Past 18:00 the leisure block, its own factor.
    steps(&mut world, &mut schedule, 10);
    assert!(close(read(&world, &scheduled, &play), 1.0));
    assert!(close(read(&world, &scheduled, &work), 0.6));
    // Past 22:00 an `any` block serves every advert.
    steps(&mut world, &mut schedule, 4 * 60);
    assert!(close(read(&world, &scheduled, &plain), 1.0));
}

#[test]
fn the_owned_abstract_score_reads_as_the_scorer() {
    use crate::sim::spaces::{Space, SpaceShape, SpacesPlugin};
    let (mut world, mut schedule) = rig_with(true);
    SpacesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.register_data_kind::<DaySchedule>("schedules");
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 17.5 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    let day: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 6, "to": 22, "at": "town.green", "activity": "leisure", "factor": 0.6 },
        { "from": 22, "to": 6, "at": "town.home", "activity": "any" }
    ] }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert("tobin_day", day);
    insert_curve(&mut world, "want", &[[0.0, 1.0], [1.0, 0.0]]);
    insert_curve(&mut world, "calm", &[[0.0, 0.2], [10.0, 1.0]]);
    declare(
        &mut world,
        json!({
            "food": { "min": 0, "max": 1, "rate": "food_rate", "urgency": "want" },
            "food_rate": { "min": -10, "max": 10 },
            "social": { "min": 0, "max": 1, "urgency": "want" }
        }),
    );
    // Abstract mode's inputs alone, a `with` among them, a satisfaction
    // and a weight read in each candidate's context.
    insert_mind(
        &mut world,
        "taster",
        json!({ "considerations": [
            { "input": "available" },
            { "input": "schedule" },
            { "input": { "stat": "mood" }, "curve": "calm" },
            { "input": "benefit", "with": { "any": ["advert.a", "advert.b", "obj.shrine"] } }
        ], "satisfaction": "taste", "search": 4000 }),
    );
    let all = |tag: &str| TagFilter::new().all([tag.to_owned()]);
    let mut needs = Stats::new()
        .with("food", 0.8)
        .with_bounds("food", 0.0, 1.0)
        .with("food_rate", -0.6)
        .with("social", 0.4)
        .with("mood", 4.0);
    for (stat, source, line) in [
        (
            "taste",
            "trait:gourmet",
            Line::new(Modifier::Mul(2.0)).with(all("advert.a")),
        ),
        (
            "taste",
            "trait:pious",
            Line::new(Modifier::Mul(1.5)).with(all("obj.shrine")),
        ),
        (
            "taste",
            "trait:loner",
            Line::new(Modifier::Mul(0.5)).with(all("need.social")),
        ),
        (
            "taste",
            "trait:homebody",
            Line::new(Modifier::Mul(1.25)).with(all("space.enclosed")),
        ),
        (
            "weight",
            "taste:b",
            Line::new(Modifier::Mul(2.0)).with(all("advert.b")),
        ),
        (
            "weight",
            "mood:calm",
            Line::new(Modifier::Mul(3.0)).while_holder(all("status.calm")),
        ),
    ] {
        needs.add_line(stat, source, line);
    }
    let tobin = world.spawn_with((
        Position(Vec2::ZERO),
        needs,
        Tags::new(["status.calm"]),
        SimState::new(),
    ));
    let feast = Advert::new("feast", "loiter")
        .with_tags(["advert.a"])
        .satisfying("food", 0.6)
        .satisfying("social", 0.4);
    let chat = Advert::new("chat", "loiter")
        .with_tags(["advert.b", "activity.leisure"])
        .satisfying("social", 0.8);
    let sit = Advert::new("sit", "loiter").satisfying("food", 0.3);
    let bench = Advert::new("bench", "loiter")
        .with_tags(["advert.a"])
        .satisfying("food", 0.5);
    let _table = object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![feast.clone(), sit.clone()],
    );
    let shrine = object(&mut world, Vec2::new(20.0, 0.0), vec![sit, chat.clone()]);
    world.insert(shrine, Tags::new(["obj.shrine"]));
    let _hearth = object(&mut world, Vec2::new(500.0, 500.0), vec![feast, chat]);
    world.spawn_with((
        Space::new(SpaceShape::Rect([400.0, 400.0, 200.0, 200.0])),
        Tags::new(["space.enclosed"]),
    ));
    let full = object(&mut world, Vec2::new(30.0, 0.0), vec![bench]);
    let sitter = world.spawn_with((Position(Vec2::new(30.0, 0.0)),));
    assert!(reserve(&mut world, full, "bench", sitter).is_some());
    // Half an hour on: food's span has moved past its mirror.
    steps(&mut world, &mut schedule, 30);
    let now = world.resource::<SimClock>().now();
    let mind = Mind::new("taster").with_schedule("tobin_day");
    let entry = entry_of(&world, &mind).unwrap();
    let mut objects = Vec::new();
    objects_in_order(&world, &mut objects);
    let scorer = Scorer::new(&world, tobin, &mind, entry, Vec2::ZERO).unwrap();
    let mut live = Vec::new();
    candidates(&scorer, &objects, None, &[], &mut live);
    let mut input = OwnedChoices::default();
    let slot = input
        .gather(&world, tobin, &mind, entry, Vec2::ZERO, now, &objects)
        .unwrap();
    let range = input.ranges[slot].clone();
    let mut scores = Vec::new();
    score_range(&input, range.clone(), &mut scores);
    let owned: Vec<(Choice, bool, [u32; 2], u64)> = input.candidates[range]
        .iter()
        .zip(&scores)
        .filter_map(|(candidate, score)| {
            let spot = [candidate.spot.x.to_bits(), candidate.spot.y.to_bits()];
            score.map(|score| (candidate.choice, candidate.free, spot, score.to_bits()))
        })
        .collect();
    let expected: Vec<(Choice, bool, [u32; 2], u64)> = live
        .iter()
        .map(|candidate| {
            let spot = [candidate.spot.x.to_bits(), candidate.spot.y.to_bits()];
            (
                candidate.choice,
                candidate.free,
                spot,
                candidate.score.to_bits(),
            )
        })
        .collect();
    assert_eq!(owned, expected);
    // Seven candidates, the full bench among them at 0, the rest apart.
    assert_eq!(expected.len(), 7);
    let mut distinct: Vec<u64> = expected.iter().map(|&(.., score)| score).collect();
    distinct.sort_unstable();
    distinct.dedup();
    assert!(distinct.len() >= 5, "{live:?}");
    assert!(expected.iter().any(|&(choice, free, _, score)| {
        choice.object == full && !free && f64::from_bits(score) == 0.0
    }));
}

#[test]
fn available_shows_a_full_advert_only_to_a_mind_that_lists_it() {
    let (mut world, _) = rig();
    let bench = object(
        &mut world,
        Vec2::new(40.0, 0.0),
        vec![Advert::new("sit", "loiter")],
    );
    let mira = holder(&mut world, Vec2::ZERO, "x");
    reserve(&mut world, bench, "sit", mira).unwrap();
    let tobin = world.spawn_with((Position(Vec2::ZERO),));
    let skips = entry(json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }));
    let shows = entry(json!({ "considerations": [
        { "input": "available" },
        { "input": "distance", "curve": "falloff" }
    ] }));
    let mut objects = Vec::new();
    objects_in_order(&world, &mut objects);
    let list = |rule: &MindEntry| {
        let mind = Mind::new("x");
        let mut out = Vec::new();
        with_scorer(&world, tobin, &mind, rule, |scorer| {
            candidates(scorer, &objects, None, &[], &mut out);
        });
        out
    };
    assert!(list(&skips).is_empty(), "a full advert, skipped");
    let shown = list(&shows);
    assert_eq!(shown.len(), 1);
    assert!(
        !shown[0].free && shown[0].score == 0.0,
        "listed, disqualified"
    );
    // Its own place counts free to its holder.
    let mine = {
        let mind = Mind::new("x");
        let mut out = Vec::new();
        with_scorer(&world, mira, &mind, &skips, |scorer| {
            candidates(scorer, &objects, None, &[], &mut out);
        });
        out
    };
    assert!(mine.len() == 1 && mine[0].free);
}

/// Two objects, `a` and `b`, each scored by the holder's `pull_a` or
/// `pull_b` alone through its advert's tag.
fn pulls(world: &mut World, inertia: f32) -> (Entity, Entity, Entity) {
    insert_mind(
        world,
        "pulled",
        json!({ "considerations": [
            { "input": { "stat": "pull_a" }, "with": { "any": ["advert.a"] } },
            { "input": { "stat": "pull_b" }, "with": { "any": ["advert.b"] } }
        ], "inertia": inertia, "recheck": { "near": 60, "far": 60 } }),
    );
    let a = object(
        world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("a", "loiter").with_tags(["advert.a"])],
    );
    let b = object(
        world,
        Vec2::new(20.0, 0.0),
        vec![Advert::new("b", "loiter").with_tags(["advert.b"])],
    );
    let tobin = holder(world, Vec2::ZERO, "pulled");
    world.insert(tobin, stats(&[("pull_a", 0.5), ("pull_b", 0.4)]));
    (a, b, tobin)
}

fn pull(world: &mut World, holder: Entity, stat: &str, value: f32) {
    world
        .get_mut::<Stats>(holder)
        .unwrap()
        .set_base(stat, value);
}

#[test]
fn inertia_keeps_the_current_advert_until_another_beats_it_by_more() {
    let (mut world, mut schedule) = rig();
    let (a, b, tobin) = pulls(&mut world, 0.1);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(a));
    pull(&mut world, tobin, "pull_b", 0.55);
    rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    assert_eq!(
        mind(&world, tobin).object(),
        Some(a),
        "0.55 is under 0.5 + 0.1"
    );
    assert_eq!(counts(&world).started(), 1);
    pull(&mut world, tobin, "pull_b", 0.65);
    rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(b), "0.65 beats 0.6");
    assert_eq!(reservation_of(&world, tobin).unwrap().object(), b);
    assert_eq!((counts(&world).started(), counts(&world).aborted()), (2, 1));
}

#[test]
fn exact_ties_draw_by_the_holders_key_and_repeat() {
    let pick = || {
        let (mut world, mut schedule) = rig();
        world.insert_resource(KitRng::seeded(9));
        insert_mind(
            &mut world,
            "even",
            json!({ "considerations": [{ "input": { "stat": "pull" } }] }),
        );
        let first = object(
            &mut world,
            Vec2::new(10.0, 0.0),
            vec![Advert::new("sit", "loiter")],
        );
        let second = object(
            &mut world,
            Vec2::new(-10.0, 0.0),
            vec![Advert::new("sit", "loiter")],
        );
        let tobin = holder(&mut world, Vec2::ZERO, "even");
        world.insert(tobin, stats(&[("pull", 0.5)]));
        step(&mut world, &mut schedule);
        assert_eq!(world.resource::<KitRng>().draws(), 0, "no stream moved");
        let drawn = (keyed_unit(9, u64::from(tobin.id()), 0) * 2.0) as usize;
        let expected = [first, second][drawn];
        let chosen = mind(&world, tobin).object().unwrap();
        assert_eq!(chosen, expected, "the keyed draw's pick");
        chosen.id()
    };
    assert_eq!(pick(), pick(), "and it repeats");
}

#[test]
fn choices_past_the_step_budget_wait_oldest_first() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(MindBudget::new(2));
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("sit", "loiter").with_capacity(8)],
    );
    let crowd: Vec<Entity> = (0..5)
        .map(|_| holder(&mut world, Vec2::ZERO, "near"))
        .collect();
    let chosen = |world: &World| -> Vec<bool> {
        crowd
            .iter()
            .map(|&entity| mind(world, entity).behaviour().is_some())
            .collect()
    };
    step(&mut world, &mut schedule);
    assert_eq!(chosen(&world), [true, true, false, false, false]);
    step(&mut world, &mut schedule);
    assert_eq!(chosen(&world), [true, true, true, true, false]);
    step(&mut world, &mut schedule);
    assert_eq!(chosen(&world), [true; 5]);
    assert_eq!(counts(&world).choices(), 5);
}

#[test]
fn without_the_ai_queue_due_minds_wait_in_one_of_their_own() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(MindBudget::new(2));
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("sit", "loiter").with_capacity(8)],
    );
    let crowd: Vec<Entity> = (0..3)
        .map(|_| holder(&mut world, Vec2::ZERO, "near"))
        .collect();
    world.remove_resource::<AiQueue>();
    let chosen = |world: &World| -> Vec<bool> {
        crowd
            .iter()
            .map(|&entity| mind(world, entity).behaviour().is_some())
            .collect()
    };
    step(&mut world, &mut schedule);
    assert_eq!(chosen(&world), [true, true, false]);
    step(&mut world, &mut schedule);
    assert_eq!(chosen(&world), [true; 3]);
}

#[test]
fn a_rethink_chooses_at_the_next_step() {
    let (mut world, mut schedule) = rig();
    let (a, b, tobin) = pulls(&mut world, 0.1);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(a));
    pull(&mut world, tobin, "pull_b", 0.9);
    steps(&mut world, &mut schedule, 5);
    assert_eq!(
        mind(&world, tobin).object(),
        Some(a),
        "its recheck is a minute off"
    );
    assert!(rethink(&mut world, tobin));
    assert!(!rethink(&mut world, a), "no mind");
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).object(), Some(b));
}

#[test]
fn a_held_mind_neither_chooses_nor_steps_and_its_decelerating_mover_stops_at_once() {
    let (mut world, mut schedule) = rig();
    insert_behaviour(
        &mut world,
        "stroll",
        json!({ "steps": [{ "go": "spot" }, { "wait": "rethink" }] }),
    );
    insert_mind(
        &mut world,
        "jammable",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }],
                "hold": { "any": ["status.jammed"] } }),
    );
    let post = object(
        &mut world,
        Vec2::new(300.0, 0.0),
        vec![Advert::new("go", "stroll")],
    );
    let tobin = walker(&mut world, Vec2::ZERO, "jammable");
    world.insert(tobin, TopDownMover::new(120.0).with_deceleration(30.0));
    world.insert(tobin, Tags::new(["team.player"]));
    steps(&mut world, &mut schedule, 20);
    assert!(
        world
            .get::<TopDownMover>(tobin)
            .unwrap()
            .velocity()
            .length()
            > 100.0
    );
    let choices = counts(&world).choices();
    world
        .get_mut::<Tags>(tobin)
        .unwrap()
        .insert("status.jammed");
    step(&mut world, &mut schedule);
    let stopped = world.get::<Position>(tobin).unwrap().0;
    assert_eq!(
        world.get::<TopDownMover>(tobin).unwrap().velocity(),
        Vec2::ZERO
    );
    assert!(mind(&world, tobin).is_held());
    assert!(!world.get::<Navigator>(tobin).unwrap().is_on());
    rethink(&mut world, tobin);
    steps(&mut world, &mut schedule, 30);
    assert_eq!(
        world.get::<Position>(tobin).unwrap().0,
        stopped,
        "it stands"
    );
    assert_eq!(counts(&world).choices(), choices, "no choice while held");
    assert_eq!(mind(&world, tobin).step(), Some(0), "no step either");
    world
        .get_mut::<Tags>(tobin)
        .unwrap()
        .remove("status.jammed");
    steps(&mut world, &mut schedule, 10);
    assert!(!mind(&world, tobin).is_held());
    assert!(world.get::<Navigator>(tobin).unwrap().is_on());
    assert!(
        world.get::<Position>(tobin).unwrap().0.x > stopped.x,
        "on its way again"
    );
    assert_eq!(mind(&world, tobin).object(), Some(post));
}

#[test]
fn a_failed_advert_waits_out_the_far_recheck() {
    let (mut world, mut schedule) = rig();
    insert_behaviour(&mut world, "walk", json!({ "steps": [{ "go": "spot" }] }));
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }],
                "recheck": { "near": 0.5, "far": 0.5 } }),
    );
    let near = object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("go", "walk")],
    );
    let far = object(
        &mut world,
        Vec2::new(300.0, 0.0),
        vec![Advert::new("sit", "loiter")],
    );
    // No navigator: its `go` fails at once.
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, tobin).behaviour(), None, "failed");
    assert_eq!(counts(&world).aborted(), 1);
    step(&mut world, &mut schedule);
    assert_eq!(
        mind(&world, tobin).object(),
        Some(far),
        "the failed advert waits"
    );
    // At the recheck after its half second, the near one is chosen again.
    let started = counts(&world).started();
    let mut again = None;
    for frame in 0..40 {
        step(&mut world, &mut schedule);
        if counts(&world).started() > started {
            again = Some(frame);
            break;
        }
    }
    assert!(again.is_some_and(|frame| frame >= 25), "{again:?}");
    let _ = near;
}

#[test]
fn a_mind_beside_action_input_or_an_on_steering_is_refused() {
    use crate::intent::action_input::ActionInput;
    let (mut world, mut schedule) = rig();
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("sit", "loiter").with_capacity(4)],
    );
    let player = holder(&mut world, Vec2::ZERO, "near");
    world.insert(player, ActionInput::new("move_left", "move_right"));
    let steered = holder(&mut world, Vec2::ZERO, "near");
    world.insert(steered, Steering::seek(Target::point(Vec2::ONE), 50.0));
    let idle = holder(&mut world, Vec2::ZERO, "near");
    let mut off = Steering::seek(Target::point(Vec2::ONE), 50.0);
    off.set_on(false);
    world.insert(idle, off);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(mind(&world, player).behaviour(), None);
    assert_eq!(mind(&world, steered).behaviour(), None);
    assert_eq!(
        mind(&world, idle).behaviour(),
        Some("loiter"),
        "a steering off"
    );
    assert_eq!(counts(&world).choices(), 1);
}

#[test]
fn the_load_refuses_a_bad_mind_or_a_bad_urgency() {
    let refuse = |value: serde_json::Value, says: &str| {
        let error = serde_json::from_value::<MindEntry>(value.clone())
            .expect_err(&value.to_string())
            .to_string();
        assert!(error.contains(says), "{value}: {error}");
    };
    let benefit = json!({ "input": "benefit" });
    refuse(json!({ "considerations": [] }), "considerations: 0");
    refuse(
        json!({ "considerations": vec![benefit.clone(); 17] }),
        "considerations: 17",
    );
    refuse(
        json!({ "considerations": [{ "input": "distance" }] }),
        "takes a curve",
    );
    refuse(
        json!({ "considerations": [{ "input": "hunger" }] }),
        "no input",
    );
    refuse(
        json!({ "considerations": [{ "input": { "stat": "Bad" } }] }),
        "`{ \"stat\": name }`",
    );
    refuse(
        json!({ "considerations": [benefit.clone()], "inertia": -1 }),
        "inertia",
    );
    refuse(
        json!({ "considerations": [benefit.clone()], "search": 0 }),
        "search",
    );
    refuse(
        json!({ "considerations": [benefit.clone()], "weight": "W" }),
        "weight",
    );
    refuse(
        json!({ "considerations": [benefit.clone()], "recheck": { "near": 0 } }),
        "must be finite and > 0",
    );
    // The load checks its names: curves, tags and the component's entry.
    let (mut world, _) = rig();
    let missing = check_entry(
        &entry(json!({ "considerations": [
            { "input": "distance", "curve": "nowhere" }
        ] })),
        &world,
    )
    .unwrap_err();
    assert_eq!(missing.id, "nowhere");
    let undeclared = check_entry(
        &entry(json!({ "considerations": [benefit.clone()], "hold": { "any": ["status.zzz"] } })),
        &world,
    )
    .unwrap_err();
    assert_eq!(undeclared.id, "status.zzz");
    assert_eq!(
        check_mind(&Mind::new("nobody"), &world).unwrap_err().id,
        "nobody"
    );
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [benefit.clone()] }),
    );
    assert!(check_mind(&Mind::new("near"), &world).is_ok());
    // A stat's urgency names a curve the load checks.
    let list: StatBoundsList =
        serde_json::from_value(json!({ "food": { "min": 0, "max": 1, "urgency": "hunger" } }))
            .unwrap();
    let missing = crate::foundation::stats::check_declarations(&list, &world).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.id.as_str()),
        ("food.urgency", "hunger")
    );
    let well_known =
        serde_json::from_value::<StatBoundsList>(json!({ "max_health": { "urgency": "hunger" } }));
    assert!(well_known.is_err(), "a well-known stat takes lines alone");
    let _ = Counters::default();
}

#[test]
fn an_influence_input_parses_reads_after_distance_and_names_a_checked_layer() {
    use crate::ai::influence::{InfluenceEntry, InfluencePlugin};

    let consideration: Consideration =
        serde_json::from_value(json!({ "input": { "influence": "threat" } })).unwrap();
    assert_eq!(consideration.input, Input::Influence("threat".to_owned()));
    assert_eq!(consideration.input.name(), "threat");
    assert_eq!(
        serde_json::to_value(&consideration.input).unwrap(),
        json!({ "influence": "threat" })
    );
    for bad in [
        json!({ "influence": "" }),
        json!({ "influence": 3 }),
        json!({ "influence": "threat", "stat": "rounds" }),
    ] {
        let error = serde_json::from_value::<Input>(bad.clone())
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("`{ \"influence\": layer }`"),
            "{bad}: {error}"
        );
    }
    // A level, 0 to 1, takes no curve; it reads after `distance`.
    let entry = entry(json!({ "considerations": [
        { "input": "range", "curve": "falloff" },
        { "input": { "influence": "threat" } },
        { "input": "distance", "curve": "falloff" }
    ] }));
    assert_eq!(entry.order, vec![2, 1, 0]);
    // The load refuses a layer no `influence` entry names.
    let (mut world, mut schedule) = rig();
    let missing = check_entry(&entry, &world).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.id.as_str()),
        ("considerations.1.input.influence", "threat")
    );
    InfluencePlugin.build(&mut schedule, &mut world);
    let layer: InfluenceEntry =
        serde_json::from_value(json!({ "from": { "any": ["team.player"] } })).unwrap();
    world.resource_mut::<DataRegistry>().insert("threat", layer);
    assert!(check_entry(&entry, &world).is_ok());
}

#[test]
fn an_influence_input_reads_the_layers_level_at_each_spot() {
    use crate::ai::influence::{InfluenceEntry, InfluencePlugin};

    let (mut world, mut schedule) = rig();
    InfluencePlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.resource_mut::<TilemapRegistry>().insert(
        "floor".into(),
        tungsten_core::TilemapData::new(16, 16, 32, 8),
    );
    let placed = world.spawn();
    world.insert(
        placed,
        tungsten_core::TilemapInstance::new("floor", Vec2::ZERO),
    );
    let layer: InfluenceEntry =
        serde_json::from_value(json!({ "from": { "any": ["team.player"] }, "radius": 64 }))
            .unwrap();
    world.resource_mut::<DataRegistry>().insert("threat", layer);
    insert_mind(
        &mut world,
        "wary",
        json!({ "considerations": [
            { "input": { "influence": "threat" }, "curve": [[0, 1], [1, 0]] }
        ] }),
    );
    // The nearer seat lies under the player's influence, 16 px off it.
    let near = object(
        &mut world,
        Vec2::new(104.0, 40.0),
        vec![Advert::new("sit", "loiter")],
    );
    let clear = object(
        &mut world,
        Vec2::new(392.0, 40.0),
        vec![Advert::new("sit", "loiter")],
    );
    world.spawn_with((
        Position(Vec2::new(120.0, 40.0)),
        TopDownMover::new(60.0),
        crate::foundation::tags::Tags::new(["team.player"]),
    ));
    step(&mut world, &mut schedule);
    let level = crate::ai::influence::level_at(&world, "threat", Vec2::new(104.0, 40.0));
    assert!((level - 0.75).abs() < 1e-6, "{level}");
    let wary = holder(&mut world, Vec2::new(40.0, 40.0), "wary");
    step(&mut world, &mut schedule);
    let chosen = mind(&world, wary);
    assert_eq!(chosen.object(), Some(clear));
    assert!(close(chosen.score(), 1.0), "{}", chosen.score());
    assert_eq!(reserved(&world, near, "sit"), 0);
}

#[test]
fn hostile_and_the_stance_input_take_a_stance() {
    use crate::ai::perception::{Perception, Sense};
    use crate::ai::relations::Relations;
    let (mut world, mut schedule) = rig();
    crate::ai::relations::tests::add_relations(&mut world, &mut schedule);
    let watchman = world.spawn_with((
        Position(Vec2::ZERO),
        Relations::new("watch"),
        Perception::new().with_memory(10.0, 4),
    ));
    let brigand = world.spawn_with((
        Position(Vec2::new(40.0, 0.0)),
        Tags::new(["team.player"]),
        Relations::new("brigands"),
    ));
    let townsman = world.spawn_with((Position(Vec2::new(20.0, 0.0)), Tags::new(["team.player"])));
    step(&mut world, &mut schedule);
    // The brigand seen a while ago, the townsman just now.
    let perception = world.get_mut::<Perception>(watchman).unwrap();
    perception.remember(Some(brigand), Vec2::new(40.0, 0.0), Sense::Seen, 0.5);
    perception.remember(Some(townsman), Vec2::new(20.0, 0.0), Sense::Seen, 0.0);
    let by_tags = entry(json!({
        "considerations": [{ "input": "threat", "curve": "falloff" }],
        "hostile": { "any": ["team.player"] }
    }));
    let by_stance = entry(json!({
        "considerations": [{ "input": "threat", "curve": "falloff" }],
        "hostile": { "any": ["team.player"], "stance": "hostile" }
    }));
    let threat = |entry: &MindEntry| threat_of(&world, watchman, entry).map(|threat| threat.target);
    assert_eq!(
        threat(&by_tags),
        Some(Some(townsman)),
        "the freshest its tags pass"
    );
    assert_eq!(
        threat(&by_stance),
        Some(Some(brigand)),
        "the freshest it holds hostile"
    );
    // The input: 1 when the holder's stance toward the candidate's object
    // is listed, else 0.
    let hostile = entry(json!({ "considerations": [{ "input": { "stance": ["hostile"] } }] }));
    let either = entry(json!({
        "considerations": [{ "input": { "stance": ["neutral", "hostile"] } }]
    }));
    let advert = Advert::new("arrest", "loiter");
    let mind = Mind::new("x");
    let read = |entry: &MindEntry, object: Entity| {
        with_scorer(&world, watchman, &mind, entry, |scorer| {
            scorer
                .score(&advert, object, None, true, Vec2::ZERO)
                .unwrap()
                .read[0]
                .unwrap()
                .raw
        })
    };
    assert!(close(read(&hostile, brigand), 1.0));
    assert!(close(read(&hostile, townsman), 0.0), "neutral");
    assert!(close(read(&either, townsman), 1.0));
    assert!(close(read(&hostile, watchman), 0.0), "itself, friendly");
}

#[test]
fn the_opinion_input_reads_the_candidate() {
    use crate::ai::relations::{Relations, set_opinion};
    let (mut world, mut schedule) = rig();
    crate::ai::relations::tests::add_relations(&mut world, &mut schedule);
    let watchman = world.spawn_with((Position(Vec2::ZERO), Relations::new("watch")));
    let [friend, foe, stranger] = std::array::from_fn(|_| {
        world.spawn_with((Position(Vec2::ZERO), Relations::new("brigands")))
    });
    step(&mut world, &mut schedule);
    set_opinion(&mut world, watchman, friend, 60);
    set_opinion(&mut world, watchman, foe, -80);
    let fond = entry(json!({
        "considerations": [{ "input": "opinion", "curve": [[-100, 0], [100, 1]] }]
    }));
    let advert = Advert::new("greet", "loiter");
    let mind = Mind::new("x");
    let read = |object: Entity| {
        with_scorer(&world, watchman, &mind, &fond, |scorer| {
            let reading = scorer
                .score(&advert, object, None, true, Vec2::ZERO)
                .unwrap()
                .read[0]
                .unwrap();
            (reading.raw, reading.curved)
        })
    };
    let (raw, curved) = read(friend);
    assert!(close(raw, 60.0) && close(curved, 0.8), "{raw} {curved}");
    let (raw, curved) = read(foe);
    assert!(close(raw, -80.0) && close(curved, 0.1), "{raw} {curved}");
    let (raw, curved) = read(stranger);
    assert!(close(raw, 0.0) && close(curved, 0.5), "none held reads 0");
    let bare = json!({ "considerations": [{ "input": "opinion" }] });
    assert!(
        serde_json::from_value::<MindEntry>(bare).is_err(),
        "it takes a curve"
    );
}

/// A meeting advert, hosted by `host_chat` and scored by `advert.a`.
fn meeting() -> Advert {
    Advert::new("chat", "chat")
        .with_tags(["advert.a"])
        .with_meet(meetings::Meet::new("host_chat"))
}

/// The `chatty` mind and its behaviours: a meeting scored by the holder's
/// `chat` stat and its nearness within `search`, a seat by its `rest`.
fn chatty(world: &mut World, search: f32) {
    insert_mind(
        world,
        "chatty",
        json!({ "considerations": [
            { "input": { "stat": "chat" }, "with": { "any": ["advert.a"] } },
            { "input": "distance", "curve": "falloff", "with": { "any": ["advert.a"] } },
            { "input": { "stat": "rest" }, "with": { "any": ["advert.b"] } }
        ], "search": search, "recheck": { "near": 1, "far": 1 } }),
    );
    insert_behaviour(
        world,
        "chat",
        json!({ "steps": [{ "go": "spot" }, { "meet": {} }, { "wait": 0.5 }] }),
    );
    insert_behaviour(
        world,
        "host_chat",
        json!({ "steps": [{ "wait": "rethink" }] }),
    );
}

/// A seeded World of `count` walkers of mind `chatty`, each offering a
/// meeting and wanting one by its own draw, and four seats of two places;
/// partner searches scan every object when `scan`.
fn gossips(seed: u64, count: usize, scan: bool) -> (World, Schedule, Vec<Entity>) {
    let (mut world, schedule) = rig();
    if scan {
        world.insert_resource(ScanPartners);
    }
    chatty(&mut world, 160.0);
    let mut state = seed;
    let mut draw = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as f32 / (1_u64 << 24) as f32
    };
    let side = 120.0 + 40.0 * (count as f32).sqrt();
    let mut people = Vec::with_capacity(count);
    for _ in 0..count {
        let at = Vec2::new(draw() * side, draw() * side);
        let person = walker(&mut world, at, "chatty");
        world.insert(person, stats(&[("chat", draw()), ("rest", draw() * 0.5)]));
        world.insert(person, SmartObject::new([meeting()]));
        people.push(person);
    }
    for _ in 0..4 {
        let at = Vec2::new(draw() * side, draw() * side);
        let seat = Advert::new("sit", "loiter")
            .with_tags(["advert.b"])
            .with_capacity(2);
        object(&mut world, at, vec![seat]);
    }
    (world, schedule, people)
}

#[test]
fn partner_searches_on_the_index_match_the_scan() {
    let mut met = 0;
    for (seed, count) in [(1, 2), (2, 5), (3, 13), (4, 32), (5, 64)] {
        let (mut indexed, mut schedule, people) = gossips(seed, count, false);
        let (mut scanned, mut scan_schedule, _) = gossips(seed, count, true);
        for frame in 0..200 {
            step(&mut indexed, &mut schedule);
            step(&mut scanned, &mut scan_schedule);
            for &person in &people {
                let (a, b) = (mind(&indexed, person), mind(&scanned, person));
                let at = |world: &World| world.get::<Position>(person).map(|at| at.0);
                assert_eq!(
                    (a.behaviour(), a.step(), a.object(), at(&indexed)),
                    (b.behaviour(), b.step(), b.object(), at(&scanned)),
                    "seed {seed}, {count} gossips, step {frame}"
                );
                let meeting = meetings::meeting_of(&indexed, person);
                assert_eq!(meeting, meetings::meeting_of(&scanned, person));
                met += usize::from(meeting.is_some_and(|m| m.started() && m.user() == person));
            }
        }
        assert!(indexed.resource::<Neighbours>().built(), "the index read");
        assert_eq!(counts(&indexed), counts(&scanned));
    }
    assert!(met > 0, "gossips met");
}

/// What a test system in the intent phase does before `think`, after the
/// index's build, once each: listed entities moved to their points, and a
/// member offering a meeting spawned at `spawn`.
#[derive(Default)]
struct Teleports(Vec<(Entity, Vec2)>, Option<Vec2>);

/// [`rig`], with [`Teleports`] in the intent phase before `think`.
fn teleporting() -> (World, Schedule) {
    let (mut world, mut schedule) = rig();
    world.insert_resource(Teleports::default());
    schedule.add(
        Phase::Intent.stage(),
        Phase::Intent
            .join(system("teleport", |world: &mut World| {
                let teleports = world.resource_mut::<Teleports>();
                let (moves, spawn) = (std::mem::take(&mut teleports.0), teleports.1.take());
                for (entity, at) in moves {
                    world.get_mut::<Position>(entity).unwrap().0 = at;
                }
                if let Some(at) = spawn {
                    world.spawn_with((
                        Position(at),
                        TopDownMover::new(60.0),
                        SmartObject::new([meeting()]),
                    ));
                }
            }))
            .before(THINK),
    );
    schedule.resolve().unwrap();
    (world, schedule)
}

#[test]
fn a_member_spawned_after_the_build_is_found_at_once() {
    let (mut world, mut schedule) = teleporting();
    chatty(&mut world, 100.0);
    let far = world.spawn_with((
        Position(Vec2::new(300.0, 0.0)),
        TopDownMover::new(60.0),
        SmartObject::new([meeting()]),
    ));
    let seeker = walker(&mut world, Vec2::ZERO, "chatty");
    world.insert(seeker, stats(&[("chat", 0.9)]));
    steps(&mut world, &mut schedule, 2);
    assert!(world.resource::<Neighbours>().built());
    assert_eq!(mind(&world, seeker).object(), None, "{far:?} out of reach");
    world.resource_mut::<Teleports>().1 = Some(Vec2::new(50.0, 0.0));
    rethink(&mut world, seeker);
    step(&mut world, &mut schedule);
    assert!(
        mind(&world, seeker)
            .object()
            .is_some_and(|object| object != far),
        "the build missed it: scanned"
    );
}

#[test]
fn a_member_moved_before_think_is_found_a_step_late() {
    let (mut world, mut schedule) = teleporting();
    chatty(&mut world, 100.0);
    // A member without a mind, so it agrees, 300 px off.
    let host = world.spawn_with((
        Position(Vec2::new(300.0, 0.0)),
        TopDownMover::new(60.0),
        SmartObject::new([meeting()]),
    ));
    let seeker = walker(&mut world, Vec2::ZERO, "chatty");
    world.insert(seeker, stats(&[("chat", 0.9)]));
    step(&mut world, &mut schedule);
    assert!(world.resource::<Neighbours>().adverts, "think flagged it");
    step(&mut world, &mut schedule);
    assert!(world.resource::<Neighbours>().built());
    assert_eq!(mind(&world, seeker).object(), None, "out of its search");
    // Moved within its search after the build: found at its built point.
    world
        .resource_mut::<Teleports>()
        .0
        .push((host, Vec2::new(50.0, 0.0)));
    rethink(&mut world, seeker);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, seeker).object(), None, "a step late");
    rethink(&mut world, seeker);
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, seeker).object(), Some(host), "found");
}

#[test]
fn a_run_with_cargo_skips_timed_rechecks() {
    use crate::sim::hauling::Hauling;
    use crate::sim::hauling::tests::{haul_rig, lying, stockpile};
    let (mut world, mut schedule) = haul_rig();
    insert_mind(
        &mut world,
        "brisk",
        json!({
            "considerations": [{ "input": "distance", "curve": "falloff" }],
            "recheck": { "near": 0.1, "far": 0.1 }
        }),
    );
    stockpile(&mut world, [300.0, -16.0, 32.0, 32.0], &["item.log"]);
    lying(&mut world, Vec2::new(60.0, 0.0), "log", 1);
    let tobin = walker(&mut world, Vec2::ZERO, "brisk");
    for _ in 0..300 {
        step(&mut world, &mut schedule);
        if world.has::<Hauling>(tobin) {
            break;
        }
    }
    assert!(world.has::<Hauling>(tobin), "it picked the log up");
    let picked = counts(&world).choices();
    assert!(picked > 2, "its rechecks ran on the way: {picked}");
    let mut carried = 0;
    while world.has::<Hauling>(tobin) && carried < 600 {
        step(&mut world, &mut schedule);
        carried += 1;
    }
    assert!(carried > 60, "over a second carrying: {carried} steps");
    assert_eq!(
        counts(&world).choices(),
        picked,
        "no recheck while it carried"
    );
    assert_eq!(counts(&world).aborted(), 0, "the haul ran to its drop");
    assert_eq!(counts(&world).ended(), 1);
}

#[test]
#[ignore = "known issue: a choice waiting past the budget is served to a held mind"]
fn a_mind_held_while_its_choice_waits_past_the_budget_chooses_nothing() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(MindBudget::new(1));
    insert_mind(
        &mut world,
        "jammable",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }],
                "hold": { "any": ["status.jammed"] } }),
    );
    let bench = object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("sit", "loiter").with_capacity(8)],
    );
    let first = holder(&mut world, Vec2::ZERO, "jammable");
    let second = holder(&mut world, Vec2::ZERO, "jammable");
    world.insert(second, Tags::new(["team.player"]));
    step(&mut world, &mut schedule);
    assert_eq!(counts(&world).choices(), 1, "a budget of one");
    assert!(mind(&world, first).behaviour().is_some());
    assert_eq!(mind(&world, second).behaviour(), None, "it waits");
    // Jammed while its choice waits in the queue.
    world
        .get_mut::<Tags>(second)
        .unwrap()
        .insert("status.jammed");
    step(&mut world, &mut schedule);
    assert_eq!(
        (
            counts(&world).choices(),
            mind(&world, second).behaviour(),
            reserved(&world, bench, "sit")
        ),
        (1, None, 1),
        "no choice while held: the waiting one is not served"
    );
}

#[test]
#[ignore = "known issue: a mind's stat input reads a simulated stat's last mirror"]
fn the_stat_input_reads_a_simulated_stat_at_the_steps_world_time() {
    let (mut world, mut schedule) = rig_with(true);
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": 8 }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("days", calendar);
    declare(
        &mut world,
        json!({
            "fatigue": { "min": 0, "max": 1, "rate": "fatigue_rate" },
            "fatigue_rate": { "min": -10, "max": 10 }
        }),
    );
    insert_mind(
        &mut world,
        "weary",
        json!({ "considerations": [{ "input": { "stat": "fatigue" } }],
                "recheck": { "near": 600, "far": 600 } }),
    );
    let cot = object(
        &mut world,
        Vec2::new(10.0, 0.0),
        vec![Advert::new("rest", "loiter")],
    );
    // A tenth an hour from 0, its bound ten hours off: no event on the way.
    let tired = Stats::new()
        .with("fatigue", 0.0)
        .with_bounds("fatigue", 0.0, 1.0)
        .with("fatigue_rate", 0.1);
    let tobin = world.spawn_with((
        Position(Vec2::ZERO),
        tired,
        SimState::new(),
        Mind::new("weary"),
    ));
    // Five world hours, a world minute a step.
    steps(&mut world, &mut schedule, 300);
    assert_eq!(mind(&world, tobin).object(), None, "rested at its start");
    rethink(&mut world, tobin);
    step(&mut world, &mut schedule);
    let now = world.resource::<SimClock>().now();
    let span = world
        .get::<SimState>(tobin)
        .unwrap()
        .value("fatigue", now)
        .unwrap();
    assert!((span - 0.5).abs() < 0.01, "five hours at 0.1: {span}");
    let chosen = mind(&world, tobin);
    assert!(
        chosen.object() == Some(cot) && (chosen.score() - span).abs() < 0.01,
        "its `stat` input reads fatigue now, {span}: it chose {:?} at {}",
        chosen.object(),
        chosen.score()
    );
}

#[test]
#[ignore = "known issue: a mind's scan lists characters on other floors"]
fn a_character_on_another_floor_is_no_candidate_of_a_scan_or_of_explain_choice() {
    use tungsten_core::{Above, PhysicsLayers, insert_floors, set_floor};
    let (mut world, mut schedule) = rig();
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    assert!(insert_floors(&mut world, table));
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    // A character offering a seat 20 px off, a floor up.
    let upstairs = world.spawn_with((
        Position(Vec2::new(20.0, 0.0)),
        TopDownMover::new(60.0),
        SmartObject::new([Advert::new("sit", "loiter")]),
    ));
    set_floor(&mut world, upstairs, 1);
    let tobin = holder(&mut world, Vec2::ZERO, "near");
    let explained = crate::ai::choice::explain_choice(&world, tobin)
        .unwrap()
        .won()
        .map(|won| won.object);
    // Its first choosing step: the index not yet built for adverts.
    step(&mut world, &mut schedule);
    assert_eq!(
        (explained, mind(&world, tobin).object()),
        (None, None),
        "{upstairs:?} is a floor up: no winner of `explain_choice`, no choice of the scan"
    );
}

#[test]
fn a_mind_beside_a_controller_chooses_only_with_a_walker_beside_it() {
    // Redo 8.4: a walker drives the controller, so the mind beside it
    // chooses; with no walker the controller still refuses the mind.
    let (mut world, mut schedule) = rig_platform();
    insert_mind(
        &mut world,
        "near",
        json!({ "considerations": [{ "input": "distance", "curve": "falloff" }] }),
    );
    ground(&mut world, 0.0, 800.0, 300.0);
    let post = object(
        &mut world,
        Vec2::new(300.0, 288.0),
        vec![Advert::new("sit", "loiter").with_capacity(2)],
    );
    let walking = platform_holder(&mut world, Vec2::new(100.0, 300.0), true, "near");
    let bare = platform_holder(&mut world, Vec2::new(500.0, 300.0), false, "near");
    assert_eq!(refused(&world, walking), None);
    assert!(refused(&world, bare).is_some());
    step(&mut world, &mut schedule);
    assert_eq!(mind(&world, walking).object(), Some(post));
    assert_eq!(mind(&world, bare).behaviour(), None);
}
