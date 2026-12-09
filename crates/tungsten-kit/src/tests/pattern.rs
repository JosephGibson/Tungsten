use super::*;
use crate::ai::detail::ai_band;
use crate::ai::influence::{InfluenceEntry, InfluencePlugin};
use crate::ai::neighbours::NEIGHBOURS;
use crate::ai::slots::{Surround, SurroundRing};
use crate::chemistry::tiles::{self, Cell};
use crate::damage::effects::{EFFECTS, Effect};
use crate::foundation::tags::TagsPlugin;
use crate::lifecycle::hit_stop::{HitStopPlugin, hit_stop};
use crate::motion::top_down::TopDownMoverPlugin;
use crate::nav::navigator::NavPlugin;
use serde_json::json;
use std::rc::Rc;
use tungsten_core::physics::{PhysicsPlugin, RigidBodyBundle};
use tungsten_core::{
    Bundle, CameraState, CommandBuffer, DataRef, EMPTY_TILE, LayerKind, Stage, StagedLoad,
    SystemWorkers, TilemapData, TilemapInstance, TilemapRegistry, WindowSize,
};

const DT: f32 = 1.0 / 60.0;

const TAGS: [&str; 5] = ["prey", "hunter", "herd", "telegraph", "burning"];

/// The plugins a holder needs, with `tags` declared; unresolved.
fn parts(tags: &[String]) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TagsPlugin::new()
        .with_tags(tags.iter().cloned())
        .build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    NavPlugin.build(&mut schedule, &mut world);
    PatternPlugin.build(&mut schedule, &mut world);
    (world, schedule)
}

fn tags() -> Vec<String> {
    TAGS.map(String::from).to_vec()
}

fn rig() -> (World, Schedule) {
    let (world, mut schedule) = parts(&tags());
    schedule.resolve().unwrap();
    (world, schedule)
}

/// One fixed step, its commands flushed.
fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule);
    }
}

/// The `patterns` entry `id`.
fn entry(world: &mut World, id: &str, value: serde_json::Value) {
    let entry: PatternEntry = serde_json::from_value(value).unwrap();
    world.resource_mut::<DataRegistry>().insert(id, entry);
}

/// A bodiless 120 px/s holder at `at` of the `patterns` entry `id`.
fn holder(world: &mut World, at: Vec2, id: &str) -> Entity {
    world.spawn_with((Position(at), TopDownMover::new(120.0), Pattern::new(id)))
}

/// A 12 px kinematic holder at `at` of the entry `id`.
fn body(world: &mut World, at: Vec2, id: &str) -> Entity {
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0))).with((
            TopDownMover::new(120.0),
            Pattern::new(id),
            Intent::default(),
        )),
    )
}

fn at(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

fn pattern_of(world: &World, entity: Entity) -> &Pattern {
    world.get::<Pattern>(entity).unwrap()
}

fn movement(world: &World, entity: Entity) -> Vec2 {
    world
        .get::<Intent>(entity)
        .map_or(Vec2::ZERO, Intent::movement)
}

fn counts(world: &World) -> CrowdCounts {
    *world.resource::<CrowdCounts>()
}

/// `rows` as an arena of 16 px cells at the origin, grass on its ground
/// layer: `#` a wall on its collision layer, `~` a burning cell.
fn arena(world: &mut World, rows: &[&str]) {
    let (width, height) = (rows[0].len() as u32, rows.len() as u32);
    let mut map = TilemapData::new(16, 16, width, height);
    let solid = map.add_tile("solid");
    let grass = map.add_tile("grass");
    let walls = map.add_layer("walls", LayerKind::Collision);
    let ground = map.add_layer("ground", LayerKind::Render);
    let mut burning = Vec::new();
    for (row, text) in rows.iter().enumerate() {
        for (col, mark) in text.chars().enumerate() {
            let (col, row) = (col as u32, row as u32);
            map.set_tile(ground, col, row, grass);
            match mark {
                '#' => map.set_tile(walls, col, row, solid),
                '~' => burning.push((col, row)),
                _ => {}
            }
        }
    }
    world
        .resource_mut::<TilemapRegistry>()
        .insert("arena".into(), map);
    let placed = world.spawn();
    world.insert(placed, TilemapInstance::new("arena", Vec2::ZERO));
    if burning.is_empty() {
        return;
    }
    if !world.resource::<DataRegistry>().contains_kind(EFFECTS) {
        world.register_data_kind::<Effect>(EFFECTS);
    }
    world
        .resource_mut::<DataRegistry>()
        .insert("burning", Effect::new().with_grant(["burning"]));
    if !world.has_resource::<TileStatuses>() {
        world.insert_resource(TileStatuses::default());
    }
    for (col, row) in burning {
        let cell = Cell::new(Rc::from("arena"), Vec2::ZERO, ground, col, row);
        let burns = DataRef::by_id("burning");
        assert!(tiles::apply(world, &cell, &burns, 1.0, 1.0, None, 0));
    }
}

/// Loads `files` as `patterns` entries through a staged load from `dir`.
fn load(
    world: &mut World,
    dir: &std::path::Path,
    files: &[(&str, serde_json::Value)],
) -> Result<(), String> {
    std::fs::create_dir_all(dir).unwrap();
    let mut staged = StagedLoad::new();
    for (id, value) in files {
        let path = dir.join(format!("{id}.json"));
        std::fs::write(&path, value.to_string()).unwrap();
        staged
            .add_data(world, PATTERNS, *id, &path)
            .map_err(|error| error.to_string())?;
    }
    staged.commit(world).map_err(|error| error.to_string())
}

#[test]
fn an_entry_takes_its_defaults_and_refuses_past_its_bounds() {
    let entry: PatternEntry =
        serde_json::from_value(json!({ "contributors": [{ "path": {} }] })).unwrap();
    assert_eq!(
        (
            entry.directions,
            entry.tolerance,
            entry.inertia,
            entry.far.as_deref()
        ),
        (16, 0.05, 0.1, None)
    );
    assert_eq!(entry.contributors[0].weight(), 1.0);
    let back: PatternEntry = serde_json::from_value(serde_json::to_value(&entry).unwrap()).unwrap();
    assert_eq!(back, entry);
    let path = || json!({ "path": {} });
    let seventeen: Vec<serde_json::Value> = (0..17).map(|_| path()).collect();
    for refused in [
        json!({ "directions": 3, "contributors": [path()] }),
        json!({ "directions": 33, "contributors": [path()] }),
        json!({ "contributors": [] }),
        json!({ "contributors": seventeen }),
        json!({ "contributors": [{ "path": { "weight": 8.5 } }] }),
        json!({ "contributors": [{ "path": {}, "walls": {} }] }),
        json!({ "contributors": [{ "seek": {} }] }),
        json!({ "contributors": [{ "wander": { "spread": 400 } }] }),
        json!({ "contributors": [{ "flee": { "of": { "source": {} }, "range": 0 } }] }),
        json!({ "contributors": [{ "hazards": {} }] }),
        json!({ "far": "", "contributors": [path()] }),
        json!({ "contributors": [path()], "speed": 1 }),
        json!({ "contributors": [{ "keep_range": { "of": { "point": [0, 0] }, "near": 200, "far": 100 } }] }),
        json!({ "contributors": [{ "influence": {} }] }),
        json!({ "contributors": [{ "influence": { "layer": "threat", "above": 1 } }] }),
        json!({ "contributors": [{ "influence": { "layer": "threat", "reach": 0 } }] }),
    ] {
        assert!(
            serde_json::from_value::<PatternEntry>(refused.clone()).is_err(),
            "{refused}"
        );
    }
    let wary: PatternEntry =
        serde_json::from_value(json!({ "contributors": [{ "influence": { "layer": "threat" } }] }))
            .unwrap();
    let Contributor::Influence(influence) = &wary.contributors[0] else {
        panic!("an influence contributor");
    };
    assert_eq!(
        (influence.layer.as_str(), influence.reach, influence.above),
        ("threat", 32.0, 0.25)
    );
    assert!(serde_json::from_value::<Pattern>(json!({ "pattern": "" })).is_err());
    assert!(serde_json::from_value::<Pattern>(json!({ "pattern": "a", "radius": -1 })).is_err());
    let pattern: Pattern = serde_json::from_value(json!({ "pattern": "a" })).unwrap();
    assert_eq!((pattern.entry(), pattern.radius()), ("a", 8.0));
}

#[test]
fn the_kinds_check_refuses_an_unknown_far_its_own_and_undeclared_tags() {
    let dir = std::env::temp_dir().join(format!("tungsten_patterns_{}", std::process::id()));
    let walls = json!([{ "walls": {} }]);
    let cases = [
        (
            vec![("near", json!({ "far": "nowhere", "contributors": walls }))],
            "nowhere",
        ),
        (
            vec![("near", json!({ "far": "near", "contributors": walls }))],
            "other than its own",
        ),
        (
            vec![(
                "near",
                json!({ "contributors": [{ "seek": { "of": { "nearest": { "any": ["ghost"] } } } }] }),
            )],
            "ghost",
        ),
        (
            vec![(
                "near",
                json!({ "contributors": [{ "separation": { "with": { "any": ["spectre"] } } }] }),
            )],
            "spectre",
        ),
        (
            vec![(
                "near",
                json!({ "contributors": [{ "influence": { "layer": "nowhere" } }] }),
            )],
            "nowhere",
        ),
    ];
    for (files, named) in cases {
        let (mut world, _) = rig();
        let error = load(&mut world, &dir, &files).expect_err(named);
        assert!(error.contains(named), "{error}");
    }
    let (mut world, _) = rig();
    let pair = [
        ("near", json!({ "far": "cheap", "contributors": walls })),
        ("cheap", json!({ "directions": 8, "contributors": walls })),
    ];
    assert_eq!(load(&mut world, &dir, &pair), Ok(()));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn more_than_sixty_four_neighbour_filters_over_every_entry_are_refused() {
    let dir = std::env::temp_dir().join(format!("tungsten_pattern_bits_{}", std::process::id()));
    let names: Vec<String> = (0..65).map(|i| format!("herd.h{i}")).collect();
    let entries = |count: usize| -> Vec<(String, serde_json::Value)> {
        names[..count]
            .chunks(16)
            .enumerate()
            .map(|(i, chunk)| {
                let contributors: Vec<serde_json::Value> = chunk
                    .iter()
                    .map(|name| json!({ "separation": { "with": { "any": [name] } } }))
                    .collect();
                (format!("flock{i}"), json!({ "contributors": contributors }))
            })
            .collect()
    };
    for (count, loads) in [(64, true), (65, false)] {
        let (mut world, mut schedule) = parts(&names);
        schedule.resolve().unwrap();
        let files = entries(count);
        let files: Vec<(&str, serde_json::Value)> = files
            .iter()
            .map(|(id, value)| (id.as_str(), value.clone()))
            .collect();
        let loaded = load(&mut world, &dir, &files);
        assert_eq!(loaded.is_ok(), loads, "{count} filters: {loaded:?}");
        if let Err(error) = loaded {
            assert!(error.contains("64 at most"), "{error}");
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_entry_edited_past_sixty_four_filters_reads_its_own_neighbours() {
    // Each edit a new filter: the step's tables keep the live entries'
    // filters alone, so the 65th and later still read theirs.
    let names: Vec<String> = (0..70).map(|i| format!("herd.h{i}")).collect();
    let (mut world, mut schedule) = parts(&[tags(), names.clone()].concat());
    schedule.resolve().unwrap();
    let walker = holder(&mut world, Vec2::new(100.0, 100.0), "apart");
    world.spawn_with((
        Position(Vec2::new(112.0, 100.0)),
        TopDownMover::new(1.0),
        Tags::new(["herd.h69"]),
    ));
    for (i, name) in names.iter().enumerate() {
        entry(
            &mut world,
            "apart",
            json!({ "contributors": [
                { "seek": { "of": { "point": [1000, 100] } } },
                { "separation": { "with": { "any": [name] }, "radius": 16 } },
            ] }),
        );
        world.get_mut::<Position>(walker).unwrap().0 = Vec2::new(100.0, 100.0);
        step(&mut world, &mut schedule);
        let going = movement(&world, walker).normalize_or_zero();
        if i == 69 {
            assert!(going.y.abs() > 0.1, "{i}: kept apart from its own: {going}");
        } else {
            assert!(going.x > 0.99, "{i}: kept apart from no other: {going}");
        }
    }
}

#[test]
fn a_pattern_is_refused_beside_each_other_driver() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "go",
        json!({ "contributors": [{ "seek": { "of": { "point": [400, 100] } } }] }),
    );
    let control = holder(&mut world, Vec2::new(100.0, 100.0), "go");
    let mut on = Steering::seek(Target::point(Vec2::ZERO), 100.0);
    on.set_on(true);
    let beside = |world: &mut World, row: f32, driver: &dyn Fn(&mut World, Entity)| {
        let entity = holder(world, Vec2::new(100.0, row), "go");
        world.insert(entity, Intent::default());
        driver(world, entity);
        entity
    };
    let refused = [
        beside(&mut world, 140.0, &|world, entity| {
            world.insert(entity, on.clone());
        }),
        beside(&mut world, 180.0, &|world, entity| {
            world.insert(entity, PlatformerController::new(100.0, 300.0));
        }),
        beside(&mut world, 220.0, &|world, entity| {
            world.insert(entity, Follower::new(Target::point(Vec2::ZERO)));
        }),
        beside(&mut world, 260.0, &|world, entity| {
            world.insert(entity, Orbit::new(30.0, 1.0));
        }),
        beside(&mut world, 300.0, &|world, entity| {
            let points = [Vec2::ZERO, Vec2::new(50.0, 0.0)];
            world.insert(entity, PathFollower::new(points, 50.0));
        }),
        beside(&mut world, 340.0, &|world, entity| {
            world.insert(entity, LinearMotion::new(Vec2::X));
        }),
        world.spawn_with((
            Position(Vec2::new(100.0, 380.0)),
            Pattern::new("go"),
            Intent::default(),
        )),
    ];
    steps(&mut world, &mut schedule, 3);
    assert!(pattern_of(&world, control).heading().is_some());
    assert!(movement(&world, control).x > 0.0);
    for entity in refused {
        assert_eq!(pattern_of(&world, entity).heading(), None, "{entity:?}");
        assert_eq!(movement(&world, entity), Vec2::ZERO, "{entity:?}");
    }
    assert_eq!(counts(&world).steered(), 3, "the control alone, each step");
}

#[test]
fn a_holder_seeks_its_nearest_and_stands_once_it_is_lost() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "chase",
        json!({ "contributors": [{ "seek": { "of": { "nearest": { "any": ["prey"] } } } }] }),
    );
    let hunter = holder(&mut world, Vec2::new(100.0, 100.0), "chase");
    let prey = world.spawn_with((Position(Vec2::new(300.0, 100.0)), Tags::new(["prey"])));
    step(&mut world, &mut schedule);
    let heading = pattern_of(&world, hunter).heading().expect("steered");
    assert!(heading.x > 0.99, "{heading}");
    assert!(movement(&world, hunter).x > 0.99);
    world.despawn(prey);
    step(&mut world, &mut schedule);
    assert_eq!(movement(&world, hunter), Vec2::ZERO, "it stands");
    assert_eq!(pattern_of(&world, hunter).speed(), 0.0);
    assert_eq!(pattern_of(&world, hunter).heading(), Some(heading), "kept");
    assert_eq!((counts(&world).steered(), counts(&world).stood()), (1, 1));
}

#[test]
fn set_entry_steers_by_the_new_entry_from_the_next_step() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "east",
        json!({ "contributors": [{ "seek": { "of": { "point": [1000, 100] } } }] }),
    );
    entry(
        &mut world,
        "west",
        json!({ "contributors": [{ "seek": { "of": { "point": [-1000, 100] } } }] }),
    );
    let walker = holder(&mut world, Vec2::new(100.0, 100.0), "east");
    step(&mut world, &mut schedule);
    assert!(movement(&world, walker).x > 0.99);
    world.get_mut::<Pattern>(walker).unwrap().set_entry("west");
    step(&mut world, &mut schedule);
    assert!(
        movement(&world, walker).x < -0.99,
        "no inertia without interest"
    );
    assert_eq!(pattern_of(&world, walker).entry(), "west");
}

#[test]
fn a_holder_whose_entry_is_gone_stands_rather_than_slide_on() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "east",
        json!({ "contributors": [{ "seek": { "of": { "point": [1000, 100] } } }] }),
    );
    let walker = holder(&mut world, Vec2::new(100.0, 100.0), "east");
    step(&mut world, &mut schedule);
    assert!(movement(&world, walker).x > 0.99);
    world.get_mut::<Pattern>(walker).unwrap().set_entry("gone");
    step(&mut world, &mut schedule);
    assert_eq!(movement(&world, walker), Vec2::ZERO, "it stands");
    assert_eq!(pattern_of(&world, walker).speed(), 0.0);
    assert_eq!((counts(&world).steered(), counts(&world).stood()), (1, 1));
}

#[test]
fn a_bodiless_holder_takes_its_intent_and_its_radius_in_the_index() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "go",
        json!({ "contributors": [{ "seek": { "of": { "point": [300, 100] } } }] }),
    );
    let walker = world.spawn_with((
        Position(Vec2::new(100.0, 100.0)),
        TopDownMover::new(120.0),
        Pattern::new("go").with_radius(5.0),
    ));
    let solid = body(&mut world, Vec2::new(100.0, 200.0), "go");
    step(&mut world, &mut schedule);
    assert!(movement(&world, walker).x > 0.99, "its intent inserted");
    let radius = |world: &World, entity: Entity| {
        world
            .resource::<Neighbours>()
            .members()
            .iter()
            .find(|member| member.entity == entity)
            .map(|member| member.radius)
    };
    assert_eq!(radius(&world, walker), Some(5.0));
    assert_eq!(radius(&world, solid), Some(6.0), "a body's half extent");
    steps(&mut world, &mut schedule, 30);
    assert!(at(&world, walker).x > 110.0, "it walks");
}

#[test]
fn steer_is_idle_without_a_pattern() {
    let (mut world, mut schedule) = rig();
    assert!(schedule.contains(STEER) && schedule.contains(NEIGHBOURS));
    let mover = world.spawn_with((Position(Vec2::ZERO), TopDownMover::new(100.0)));
    steps(&mut world, &mut schedule, 2);
    assert!(!world.has::<Intent>(mover));
    assert_eq!(counts(&world), CrowdCounts::default());
}

#[test]
fn a_stopped_holder_is_not_steered() {
    let (mut world, mut schedule) = parts(&tags());
    HitStopPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    entry(
        &mut world,
        "go",
        json!({ "contributors": [{ "seek": { "of": { "point": [300, 100] } } }] }),
    );
    let stopped = holder(&mut world, Vec2::new(100.0, 100.0), "go");
    let free = holder(&mut world, Vec2::new(100.0, 140.0), "go");
    hit_stop(&mut world, stopped, 1.0);
    steps(&mut world, &mut schedule, 3);
    assert_eq!(pattern_of(&world, stopped).heading(), None);
    assert!(pattern_of(&world, free).heading().is_some());
}

#[test]
fn separation_keeps_two_holders_apart_where_seek_alone_meets() {
    let least = |separation: bool| {
        let (mut world, mut schedule) = rig();
        let mut contributors =
            vec![json!({ "seek": { "of": { "point": [200, 100] }, "arrive": 8 } })];
        if separation {
            contributors.push(json!({ "separation": { "radius": 16 } }));
        }
        entry(&mut world, "meet", json!({ "contributors": contributors }));
        let a = holder(&mut world, Vec2::new(100.0, 80.0), "meet");
        let b = holder(&mut world, Vec2::new(100.0, 120.0), "meet");
        let mut least = f32::INFINITY;
        for _ in 0..180 {
            step(&mut world, &mut schedule);
            least = least.min(at(&world, a).distance(at(&world, b)));
        }
        least
    };
    let (apart, alone) = (least(true), least(false));
    assert!(alone < 4.0, "seek alone meets: {alone}");
    assert!(apart >= 12.0, "separation keeps them apart: {apart}");
}

/// Two bodiless holders with no `Velocity` on one line, each seeking the
/// other's start, steps until both have arrived or `limit`: the eastbound's
/// and westbound's points at the step they drew level, if they did, their
/// least distance and their last points.
fn head_on(with_pass: bool, limit: usize) -> (Option<(Vec2, Vec2)>, f32, Vec2, Vec2) {
    let (mut world, mut schedule) = rig();
    let mut contributors = vec![
        json!({ "seek": { "of": { "point": [500, 100] }, "arrive": 8 } }),
        json!({ "separation": { "radius": 8 } }),
    ];
    if with_pass {
        contributors.push(json!({ "pass": {} }));
    }
    entry(&mut world, "east", json!({ "contributors": contributors }));
    contributors[0] = json!({ "seek": { "of": { "point": [100, 100] }, "arrive": 8 } });
    entry(&mut world, "west", json!({ "contributors": contributors }));
    let east = holder(&mut world, Vec2::new(100.0, 100.0), "east");
    let west = holder(&mut world, Vec2::new(500.0, 100.0), "west");
    let (mut level, mut least) = (None, f32::INFINITY);
    for _ in 0..limit {
        step(&mut world, &mut schedule);
        let (e, w) = (at(&world, east), at(&world, west));
        least = least.min(e.distance(w));
        if level.is_none() && e.x >= w.x {
            level = Some((e, w));
        }
        if e.x > 490.0 && w.x < 110.0 {
            break;
        }
    }
    (level, least, at(&world, east), at(&world, west))
}

#[test]
fn two_holders_head_on_pass_on_their_right() {
    let (level, least, east, west) = head_on(true, 600);
    let (e, w) = level.expect("they draw level");
    assert!(
        e.y > 100.0 && w.y < 100.0,
        "each bears to its right: {e} {w}"
    );
    assert!(least >= 16.0, "their gap never below 0 (radii 8): {least}");
    assert!(east.distance(Vec2::new(500.0, 100.0)) <= 12.0, "{east}");
    assert!(west.distance(Vec2::new(100.0, 100.0)) <= 12.0, "{west}");
    let (e, w) = head_on(false, 600).0.expect("they draw level");
    assert!(
        e.y < w.y,
        "without `pass` the side is the map's tie, here each to its left: {e} {w}"
    );
}

#[test]
fn a_bodiless_holders_velocity_reaches_the_index_from_its_mover() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "far",
        json!({ "contributors": [{ "seek": { "of": { "point": [1000, 100] } } }] }),
    );
    let ghost = holder(&mut world, Vec2::new(100.0, 100.0), "far");
    assert!(world.get::<Velocity>(ghost).is_none());
    steps(&mut world, &mut schedule, 30);
    let member = world
        .resource::<Neighbours>()
        .members()
        .iter()
        .find(|member| member.entity == ghost)
        .copied()
        .unwrap();
    assert!(member.velocity.x > 100.0, "{}", member.velocity);
    assert!(
        member
            .velocity
            .abs_diff_eq(world.get::<TopDownMover>(ghost).unwrap().velocity(), 1e-3),
        "its mover's last: {}",
        member.velocity
    );
}

#[test]
fn a_queue_holds_a_holder_behind_a_standing_one_ahead_at_its_gap() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "line",
        json!({ "contributors": [
            { "seek": { "of": { "point": [1000, 100] } } },
            { "queue": { "with": { "any": ["herd"] }, "gap": 16 } },
        ] }),
    );
    let ahead = world.spawn_with(
        RigidBodyBundle::kinematic(
            Position(Vec2::new(200.0, 100.0)),
            Collider::aabb(Vec2::splat(6.0)),
        )
        .with((TopDownMover::new(60.0), Tags::new(["herd"]))),
    );
    let behind = body(&mut world, Vec2::new(100.0, 100.0), "line");
    steps(&mut world, &mut schedule, 180);
    let gap = at(&world, ahead).x - at(&world, behind).x - 12.0;
    assert!((0.0..=16.0).contains(&gap), "held at the gap: {gap}");
    assert!(movement(&world, behind).length() < 0.05, "it waits");
    let record = explain_steer(&world, behind).expect("a record");
    assert_eq!(record.winner, Some(0), "it still heads east: {record}");
}

#[test]
fn walls_mask_the_way_into_a_wall() {
    let (mut world, mut schedule) = rig();
    arena(
        &mut world,
        &[
            "############",
            "#..........#",
            "#.....#....#",
            "#.....#....#",
            "#..........#",
            "############",
        ],
    );
    entry(
        &mut world,
        "east",
        json!({ "contributors": [{ "seek": { "of": { "point": [170, 48] } } }, { "walls": {} }] }),
    );
    let walker = holder(&mut world, Vec2::new(84.0, 48.0), "east");
    step(&mut world, &mut schedule);
    let record = explain_steer(&world, walker).expect("a record");
    let east = &record.directions[0];
    assert_eq!(east.danger_by, Some("walls"), "{record}");
    assert!(
        (east.danger - (1.0 - 12.0 / 32.0)).abs() < 1.0e-4,
        "{record}"
    );
    assert!(east.masked && record.winner != Some(0), "{record}");
    assert!(record.speed > 0.0);
}

#[test]
fn walls_read_their_grid_brought_up_to_date_without_a_navigator() {
    let (mut world, mut schedule) = rig();
    arena(
        &mut world,
        &[
            "############",
            "#..........#",
            "#.....#....#",
            "#.....#....#",
            "#..........#",
            "############",
        ],
    );
    entry(
        &mut world,
        "east",
        json!({ "contributors": [{ "seek": { "of": { "point": [170, 48] } } }, { "walls": {} }] }),
    );
    let walker = holder(&mut world, Vec2::new(84.0, 48.0), "east");
    step(&mut world, &mut schedule);
    let east = |world: &World| explain_steer(world, walker).expect("a record").directions[0].danger;
    assert!(east(&world) > 0.5, "the wall ahead");
    for row in [2, 3] {
        assert!(
            world
                .resource_mut::<TilemapRegistry>()
                .set_tile("arena", 0, 6, row, EMPTY_TILE)
        );
    }
    step(&mut world, &mut schedule);
    assert_eq!(east(&world), 0.0, "its cells cleared on the grid");
}

#[test]
fn hazards_mask_the_way_onto_a_burning_cell() {
    let (mut world, mut schedule) = rig();
    arena(
        &mut world,
        &[
            "............",
            "............",
            "......~.....",
            "............",
        ],
    );
    entry(
        &mut world,
        "cross",
        json!({ "contributors": [
            { "seek": { "of": { "point": [170, 40] } } },
            { "hazards": { "with": { "any": ["burning"] } } },
        ] }),
    );
    let walker = holder(&mut world, Vec2::new(72.0, 40.0), "cross");
    step(&mut world, &mut schedule);
    let record = explain_steer(&world, walker).expect("a record");
    let east = &record.directions[0];
    assert_eq!(east.danger_by, Some("hazards"), "{record}");
    assert!((east.danger - 0.5).abs() < 1.0e-4, "{record}");
    assert!(east.masked && record.winner != Some(0), "{record}");
}

#[test]
fn areas_lead_a_holder_out_of_a_telegraph_the_short_way() {
    let (mut world, mut schedule) = rig();
    world.spawn_with((
        Position(Vec2::new(100.0, 100.0)),
        Collider::aabb(Vec2::new(40.0, 10.0)),
        Tags::new(["telegraph"]),
    ));
    entry(
        &mut world,
        "dodge",
        json!({ "contributors": [
            { "seek": { "of": { "point": [400, 102] } } },
            { "areas": { "with": { "any": ["telegraph"] } } },
        ] }),
    );
    let walker = holder(&mut world, Vec2::new(100.0, 102.0), "dodge");
    step(&mut world, &mut schedule);
    let record = explain_steer(&world, walker).expect("a record");
    assert_eq!(record.directions[0].danger_by, Some("areas"), "{record}");
    assert!(record.directions[0].masked, "{record}");
    assert_eq!(record.winner, Some(3), "{record}");
    assert!(record.heading.x > 0.0 && record.heading.y > 0.0, "{record}");
}

#[test]
fn a_far_holder_steers_every_slow_step_by_its_far_entry() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(CameraState::new());
    world.insert_resource(WindowSize {
        width: 320,
        height: 240,
    });
    world.insert_resource(AiDetail::new().with_slow(4));
    entry(
        &mut world,
        "cheap",
        json!({ "directions": 4, "contributors": [{ "seek": { "of": { "point": [100, 0] } } }] }),
    );
    entry(
        &mut world,
        "chase",
        json!({ "far": "cheap", "contributors": [{ "seek": { "of": { "point": [600, 2000] } } }] }),
    );
    let near = holder(&mut world, Vec2::new(100.0, 100.0), "chase");
    let far = holder(&mut world, Vec2::new(100.0, 2000.0), "chase");
    steps(&mut world, &mut schedule, 8);
    assert_eq!(ai_band(&world, far), AiBand::Far);
    let steers = counts(&world).steered() + counts(&world).stood();
    assert_eq!(
        steers,
        8 + 2,
        "the near one each step, the far one each fourth"
    );
    let record = explain_steer(&world, far).expect("a record");
    assert_eq!(
        (record.pattern.as_str(), record.directions.len()),
        ("cheap", 4)
    );
    assert_eq!(explain_steer(&world, near).unwrap().pattern, "chase");
    let probed = ScriptHooks::read_probe(&world, "pattern", &json!({ "entity": far.id() }));
    assert_eq!(probed.unwrap()["band"], "far");
}

/// Where the puppet system moves its puppet this step, once.
#[derive(Default)]
struct Puppet(Option<(Entity, Vec2)>);

#[test]
fn a_puppet_moved_in_intent_is_read_from_the_steps_snapshot() {
    let (mut world, mut schedule) = parts(&tags());
    world.insert_resource(Puppet::default());
    schedule.add(
        Phase::Intent.stage(),
        Phase::Intent
            .join(system("puppet", |world: &mut World| {
                if let Some((entity, to)) = world.resource_mut::<Puppet>().0.take() {
                    world.get_mut::<Position>(entity).unwrap().0 = to;
                }
            }))
            .before(STEER),
    );
    schedule.resolve().unwrap();
    entry(
        &mut world,
        "chase",
        json!({ "contributors": [{ "seek": { "of": { "nearest": { "any": ["prey"], "range": 100 } } } }] }),
    );
    let hunter = holder(&mut world, Vec2::new(100.0, 100.0), "chase");
    // A member: its mover puts it in the index.
    let prey = world.spawn_with((
        Position(Vec2::new(180.0, 100.0)),
        TopDownMover::new(60.0),
        Tags::new(["prey"]),
    ));
    step(&mut world, &mut schedule);
    assert!(movement(&world, hunter).x > 0.99, "the prey in range");
    world.resource_mut::<Puppet>().0 = Some((prey, Vec2::new(100.0, 260.0)));
    step(&mut world, &mut schedule);
    assert_eq!(
        at(&world, prey),
        Vec2::new(100.0, 260.0),
        "moved in the intent phase"
    );
    let chased = movement(&world, hunter);
    assert!(
        chased.x > 0.99 && chased.y.abs() < 1.0e-3,
        "still chosen at its snapshot point: {chased}"
    );
    step(&mut world, &mut schedule);
    assert_eq!(
        movement(&world, hunter),
        Vec2::ZERO,
        "dropped: out of range"
    );
    assert_eq!(pattern_of(&world, hunter).speed(), 0.0);
}

#[test]
fn explain_steer_reads_the_map_the_step_used() {
    let (mut world, mut schedule) = rig();
    world.insert_resource(KitExplain::with_capacity(4));
    arena(
        &mut world,
        &[
            "##########",
            "#........#",
            "#....#...#",
            "#........#",
            "##########",
        ],
    );
    entry(
        &mut world,
        "chase",
        json!({ "inertia": 0.2, "contributors": [
            { "seek": { "of": { "nearest": { "any": ["prey"] } } } },
            { "separation": {} },
            { "walls": {} },
        ] }),
    );
    let hunter = holder(&mut world, Vec2::new(40.0, 40.0), "chase");
    holder(&mut world, Vec2::new(40.0, 56.0), "chase");
    world.spawn_with((Position(Vec2::new(130.0, 40.0)), Tags::new(["prey"])));
    steps(&mut world, &mut schedule, 3);
    let counted = counts(&world);
    let record = explain_steer(&world, hunter).expect("a record");
    let pattern = pattern_of(&world, hunter);
    let bits = |heading: Vec2| heading.to_array().map(f32::to_bits);
    assert_eq!(bits(record.heading), bits(pattern.heading().unwrap()));
    assert_eq!(record.speed.to_bits(), pattern.speed().to_bits());
    assert!(movement(&world, hunter).abs_diff_eq(record.heading * record.speed, 1.0e-6));
    assert_eq!(
        (record.pattern.as_str(), record.directions.len()),
        ("chase", 16)
    );
    assert!(
        record
            .directions
            .iter()
            .any(|direction| direction.danger_by == Some("separation")),
        "{record}"
    );
    assert!(
        record
            .directions
            .iter()
            .any(|direction| direction.interest_by == Some("seek"))
    );
    assert_eq!(
        explain_steer(&world, hunter),
        Some(record.clone()),
        "unchanged"
    );
    assert_eq!(counts(&world), counted, "a call counts nothing");
    let kept = world.resource::<KitExplain>().last_steer();
    assert_eq!(kept, Some(record.clone()));
    assert!(record.to_string().contains("by `chase`"), "{record}");
}

#[test]
fn the_probes_read_a_holders_steer_and_pattern() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "chase",
        json!({ "contributors": [{ "seek": { "of": { "point": [300, 100] } } }] }),
    );
    let hunter = world.spawn_with((
        Position(Vec2::new(100.0, 100.0)),
        TopDownMover::new(120.0),
        Pattern::new("chase"),
        Tags::new(["hunter"]),
    ));
    step(&mut world, &mut schedule);
    let probed =
        ScriptHooks::read_probe(&world, "pattern", &json!({ "entity": "hunter" })).unwrap();
    assert_eq!(
        (&probed["pattern"], &probed["band"], &probed["slot"]),
        (&json!("chase"), &json!("near"), &Value::Null)
    );
    assert!(probed["heading"][0].as_f64().unwrap() > 0.999, "{probed}");
    assert_eq!(probed["speed"], json!(1.0));
    let by_slot = ScriptHooks::read_probe(&world, "pattern", &json!({ "entity": hunter.id() }));
    assert_eq!(by_slot.unwrap(), probed);
    let text = ScriptHooks::read_probe(&world, "explain_steer", &json!({ "entity": "hunter" }));
    let text = text.unwrap();
    assert!(text.as_str().unwrap().contains("steer"), "{text}");
    assert!(ScriptHooks::read_probe(&world, "pattern", &json!({ "entity": "nobody" })).is_err());
}

#[test]
fn influence_writes_danger_where_a_layers_level_passes_above() {
    let (mut world, mut schedule) = rig();
    InfluencePlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    arena(&mut world, &["........"; 8]);
    let threat: InfluenceEntry =
        serde_json::from_value(json!({ "from": { "any": ["hunter"] }, "radius": 48 })).unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("threat", threat);
    entry(
        &mut world,
        "wary",
        json!({ "directions": 4, "contributors": [
            { "seek": { "of": { "point": [120, 40] } } },
            { "influence": { "layer": "threat" } },
        ] }),
    );
    world.spawn_with((
        Position(Vec2::new(88.0, 40.0)),
        TopDownMover::new(60.0),
        Tags::new(["hunter"]),
    ));
    step(&mut world, &mut schedule);
    let wary = holder(&mut world, Vec2::new(40.0, 40.0), "wary");
    let record = explain_steer(&world, wary).unwrap();
    // East reads (72, 40), 16 px off the hunter: a level of 1 − 16/48,
    // past `above` 0.25; the other three read nothing.
    let level = 1.0 - 16.0 / 48.0;
    let east = &record.directions[0];
    assert_eq!(east.direction, Vec2::X);
    assert!(
        (east.danger - (level - 0.25) / 0.75).abs() < 1e-6,
        "{east:?}"
    );
    assert_eq!(east.danger_by, Some("influence"));
    assert!(east.masked);
    assert!(
        record.directions[1..]
            .iter()
            .all(|direction| direction.danger == 0.0)
    );
}

/// 200 holders in an arena of walls, burning cells and a telegraph, the
/// prey among them each with a surround that a ring of hunters takes, run
/// 300 steps on `workers`: each holder's position, intent and heading bits.
fn crowd(workers: Option<SystemWorkers>) -> Vec<[u32; 6]> {
    crowd_of(workers, true)
}

/// [`crowd`], its hunters' `pass` left out without `passing`.
fn crowd_of(workers: Option<SystemWorkers>, passing: bool) -> Vec<[u32; 6]> {
    let (mut world, mut schedule) = rig();
    InfluencePlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    if let Some(workers) = workers {
        world.insert_resource(workers);
    }
    arena(
        &mut world,
        &[
            "##########################",
            "#........................#",
            "#........................#",
            "#....~~~.................#",
            "#....~~~......##.........#",
            "#.............##.........#",
            "#........................#",
            "#...##..........~~~......#",
            "#...##..........~~~......#",
            "#........................#",
            "#.........##.............#",
            "#.........##.............#",
            "#........................#",
            "#....~~..................#",
            "#........................#",
            "##########################",
        ],
    );
    world.spawn_with((
        Position(Vec2::new(200.0, 120.0)),
        Collider::aabb(Vec2::new(24.0, 16.0)),
        Tags::new(["telegraph"]),
    ));
    let mut hunt = vec![
        json!({ "seek": { "of": { "nearest": { "any": ["prey"], "range": 200 } }, "lead": 0.5 } }),
        json!({ "separation": { "radius": 12 } }),
        json!({ "walls": {} }),
        json!({ "hazards": { "with": { "any": ["burning"] } } }),
        json!({ "areas": { "with": { "any": ["telegraph"] } } }),
        json!({ "queue": { "with": { "any": ["hunter"] }, "gap": 8 } }),
    ];
    if passing {
        hunt.push(json!({ "pass": { "with": { "any": ["hunter"] } } }));
    }
    entry(&mut world, "hunt", json!({ "contributors": hunt }));
    entry(
        &mut world,
        "graze",
        json!({ "directions": 8, "contributors": [
            { "wander": { "every": 0.5 } },
            { "separation": { "with": { "any": ["herd"] }, "radius": 16 } },
            { "walls": { "reach": 24 } },
            { "hazards": { "with": { "any": ["burning"] } } },
            { "flee": { "of": { "nearest": { "any": ["hunter"], "range": 80 } } } },
            { "influence": { "layer": "hunted", "reach": 24 } },
            { "alignment": { "with": { "any": ["herd"] }, "radius": 48, "weight": 0.5 } },
            { "cohesion": { "with": { "any": ["herd"] }, "radius": 64, "weight": 0.5 } },
        ] }),
    );
    let hunted: InfluenceEntry =
        serde_json::from_value(json!({ "from": { "any": ["hunter"] }, "radius": 48 })).unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("hunted", hunted);
    entry(
        &mut world,
        "circle",
        json!({ "contributors": [
            { "keep_range": { "of": { "nearest": { "any": ["prey"] } }, "near": 24, "far": 64 } },
            { "strafe": { "of": { "nearest": { "any": ["prey"] } }, "switch": 0.5 } },
            { "follow": { "of": { "nearest": { "any": ["hunter"] } }, "weight": 0.5 } },
            { "walls": {} },
        ] }),
    );
    entry(
        &mut world,
        "ring",
        json!({ "contributors": [
            { "surround": { "of": { "nearest": { "any": ["prey"], "range": 160 } }, "wait": 48 } },
            { "separation": { "radius": 8 } },
            { "walls": {} },
        ] }),
    );
    let holders: Vec<Entity> = (0..200_u32)
        .map(|i| {
            let (col, row) = (2 + i % 20, 2 + i / 20);
            let at = Vec2::new(
                col as f32 * 16.0 + 8.0 + (i % 3) as f32,
                row as f32 * 16.0 + 8.0,
            );
            let (id, mut tags) = match i % 8 {
                0 | 4 => ("hunt", vec!["hunter"]),
                3 | 7 => ("circle", vec!["hunter"]),
                2 => ("ring", vec!["hunter"]),
                _ => ("graze", vec!["herd"]),
            };
            if i % 8 == 1 {
                tags.push("prey");
            }
            let mover = TopDownMover::new(80.0 + (i % 5) as f32 * 10.0);
            let pattern = Pattern::new(id).with_radius(5.0);
            let holder = if i % 4 == 1 {
                // A body, so its velocity reaches the index for alignment.
                world.spawn_with(
                    RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(5.0)))
                        .with((mover, pattern, Tags::new(tags))),
                )
            } else {
                world.spawn_with((Position(at), mover, pattern, Tags::new(tags)))
            };
            if i % 8 == 1 {
                world.insert(
                    holder,
                    Surround::new([SurroundRing::new(3, 20.0), SurroundRing::new(6, 36.0)]),
                );
            }
            holder
        })
        .collect();
    steps(&mut world, &mut schedule, 300);
    assert!(counts(&world).steered() > 0);
    assert!(counts(&world).slotted() > 0, "the rings take slots");
    assert!(counts(&world).refreshed() > 0, "the layer refreshes");
    holders
        .iter()
        .map(|&entity| {
            let (at, moved) = (at(&world, entity), movement(&world, entity));
            let heading = pattern_of(&world, entity)
                .heading()
                .map_or([u32::MAX; 2], |heading| {
                    heading.to_array().map(f32::to_bits)
                });
            [
                at.x.to_bits(),
                at.y.to_bits(),
                moved.x.to_bits(),
                moved.y.to_bits(),
                heading[0],
                heading[1],
            ]
        })
        .collect()
}

#[test]
fn a_run_on_the_workers_equals_the_serial_one_bit_for_bit() {
    let serial = crowd(None);
    let moving = serial
        .iter()
        .filter(|bits| bits[2] != 0 || bits[3] != 0)
        .count();
    assert!(moving > 20, "the crowd moves: {moving}");
    assert_ne!(
        serial,
        crowd_of(None, false),
        "the hunters' `pass` acts on the run"
    );
    for participants in [2, 3, 6] {
        for chunk in [1, 7] {
            let forked = crowd(Some(SystemWorkers::forced(participants, chunk)));
            let first = serial.iter().zip(&forked).position(|(a, b)| a != b);
            assert_eq!(
                first, None,
                "{participants} participants, chunks of {chunk}: holder {first:?} differs"
            );
        }
    }
}

// The kit debug pass, slice K: a holder's draws' key in a World that saves,
// and the inputs `explain_steer` reads.

#[test]
#[ignore = "known issue: a saved holder and an unsaved one share a pattern key"]
fn a_saved_holder_and_an_unsaved_one_wander_by_keys_of_their_own() {
    use tungsten_core::save::{Saved, name, take_id};
    let (mut world, mut schedule) = rig();
    // A World that saves: a naming gives it its save state.
    let camp = world.spawn();
    name(&mut world, camp, None, "camp").unwrap();
    entry(
        &mut world,
        "roam",
        json!({ "contributors": [{ "wander": {} }] }),
    );
    let unsaved = holder(&mut world, Vec2::new(100.0, 100.0), "roam");
    let other = holder(&mut world, Vec2::new(300.0, 100.0), "roam");
    let saved = holder(&mut world, Vec2::new(500.0, 100.0), "roam");
    // The run's save IDs count from 0, as entity indices do: the saved
    // holder's is the unsaved one's index.
    let id = loop {
        let id = take_id(&mut world).expect("the run's next ID");
        if id.0 == u64::from(unsaved.id()) {
            break id;
        }
    };
    world.insert(saved, Saved::kept(id));
    // Each one's heading every half period, over four periods.
    let mut headings = [Vec::new(), Vec::new(), Vec::new()];
    for _ in 0..8 {
        steps(&mut world, &mut schedule, 45);
        for (kept, entity) in headings.iter_mut().zip([unsaved, other, saved]) {
            kept.push(pattern_of(&world, entity).heading().expect("it wanders"));
        }
    }
    let [unsaved_headings, other_headings, saved_headings] = headings;
    assert_ne!(
        unsaved_headings, other_headings,
        "two unsaved holders wander apart"
    );
    assert_ne!(
        saved_headings,
        unsaved_headings,
        "the holder saved under ID {} and the unsaved one at index {} wander as one",
        id.0,
        unsaved.id()
    );
}

#[test]
#[ignore = "known issue: explain_steer reads its holder again after the step"]
fn explain_steer_gives_the_speed_the_step_chose_by_an_alignment() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "flock",
        json!({ "contributors": [{ "alignment": {} }] }),
    );
    // At rest, on a 60 px/s mover.
    let follower = world.spawn_with((
        Position(Vec2::new(100.0, 100.0)),
        TopDownMover::new(60.0),
        Pattern::new("flock"),
    ));
    // A member moving east at 30 px/s.
    let mut east = TopDownMover::new(30.0);
    east.set_direction(Vec2::X);
    world.spawn_with((
        Position(Vec2::new(120.0, 100.0)),
        Velocity(Vec2::new(30.0, 0.0)),
        east,
    ));
    step(&mut world, &mut schedule);
    let pattern = pattern_of(&world, follower);
    assert!(
        pattern.heading().is_some_and(|heading| heading.x > 0.999) && pattern.speed() == 1.0,
        "the step read it at rest, so it takes the herd's whole heading: {pattern:?}"
    );
    let record = explain_steer(&world, follower).expect("a record");
    assert_eq!(
        record.speed.to_bits(),
        pattern.speed().to_bits(),
        "the record's speed is {} and the step's {}, its mover at {} px/s since: {record}",
        record.speed,
        pattern.speed(),
        world
            .get::<TopDownMover>(follower)
            .unwrap()
            .velocity()
            .length()
    );
}
