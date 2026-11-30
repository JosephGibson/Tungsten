use super::*;
use crate::chemistry::ChemistryPlugin;
use crate::chemistry::tiles::{Cell, apply};
use crate::damage::effects::{Effect, EffectsPlugin};
use crate::react::cues::{CUES, CuesPlugin, SensedCues};
use std::rc::Rc;
use tungsten_core::physics::{Collider, PhysicsPlugin, Position, RigidBodyBundle, physics_step};
use tungsten_core::{
    Bundle, CommandBuffer, DataRef, DataRegistry, LayerKind, Light, Stage, TileProps, TilemapData,
    TilemapInstance, TilemapRegistry, Time, Transform,
};

const DT: f32 = 1.0 / 60.0;

/// The `spotted` cues the cue system found: subject, other, point.
#[derive(Default)]
struct Spotted(Vec<(Entity, Option<Entity>, Vec2)>);

fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(Spotted::default());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    ChemistryPlugin::new().build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    PerceptionPlugin.build(&mut schedule, &mut world);
    schedule.add(
        Phase::React.stage(),
        Phase::React
            .join(system("spotted", |world: &mut World| {
                let seen: Vec<(Entity, Option<Entity>, Vec2)> = world
                    .resource::<SensedCues>()
                    .0
                    .iter()
                    .filter(|cue| cue.event == SPOTTED)
                    .map(|cue| (cue.subject, cue.other, cue.at))
                    .collect();
                world.resource_mut::<Spotted>().0.extend(seen);
            }))
            .before(CUES),
    );
    schedule.resolve().unwrap();
    (world, schedule)
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(DT);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

/// The physics index built from where everything stands, as a step
/// builds it, so the first look's casts meet the walls.
fn index(world: &mut World) {
    world.resource_mut::<Time>().advance_frame(DT);
    physics_step(world);
}

fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule);
    }
}

fn players() -> TagFilter {
    TagFilter::new().any(["team.player"])
}

/// A target tagged `team.player` at `at`, a 12 px kinematic body.
fn target(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0)))
            .with((Tags::new(["team.player"]),)),
    )
}

/// A perceiver at `at` facing right, with `perception` and cues naming
/// `spotted`.
fn watcher(world: &mut World, at: Vec2, perception: Perception) -> Entity {
    let cues = crate::Cues::new().on(
        SPOTTED,
        [crate::CueAction::counter_add("spots", 1).for_game()],
    );
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0))).with((
            perception,
            Facing::new(),
            cues,
        )),
    )
}

fn sees(world: &World, watcher: Entity, target: Entity) -> bool {
    world.get::<Perception>(watcher).unwrap().sees(target)
}

/// `rows` as a map of 16 px cells at the origin: `#` a wall, `~` a carpet
/// tile with a material on a render layer.
fn map(world: &mut World, rows: &[&str]) {
    let (width, height) = (rows[0].len() as u32, rows.len() as u32);
    let mut data = TilemapData::new(16, 16, width, height);
    let wall = data.add_tile("wall");
    let carpet = data.add_tile("carpet");
    let mut props = TileProps::default();
    props.material = Some("carpet".to_owned());
    data.set_tile_props(carpet, props);
    let walls = data.add_layer("walls", LayerKind::Collision);
    let floor = data.add_layer("floor", LayerKind::Render);
    for (row, text) in rows.iter().enumerate() {
        for (col, mark) in text.chars().enumerate() {
            match mark {
                '#' => data.set_tile(walls, col as u32, row as u32, wall),
                '~' => data.set_tile(floor, col as u32, row as u32, carpet),
                _ => {}
            }
        }
    }
    world
        .resource_mut::<TilemapRegistry>()
        .insert("room".into(), data);
    let placed = world.spawn();
    world.insert(placed, TilemapInstance::new("room", Vec2::ZERO));
}

#[test]
fn sight_sees_a_target_inside_its_cone_and_range() {
    // A 90° cone facing right, 200 px: ahead and near, seen; ahead and far,
    // behind, or wide of the cone, not.
    let (mut world, mut schedule) = rig();
    let eye = watcher(
        &mut world,
        Vec2::new(100.0, 100.0),
        Perception::new()
            .with_sight(200.0, players())
            .with_cone(90.0),
    );
    let ahead = target(&mut world, Vec2::new(250.0, 120.0));
    let far = target(&mut world, Vec2::new(340.0, 100.0));
    let behind = target(&mut world, Vec2::new(20.0, 100.0));
    let wide = target(&mut world, Vec2::new(140.0, 180.0));
    steps(&mut world, &mut schedule, 2);
    assert!(sees(&world, eye, ahead));
    for unseen in [far, behind, wide] {
        assert!(!sees(&world, eye, unseen));
    }
    // All round, the one behind is seen too.
    let around = watcher(
        &mut world,
        Vec2::new(100.0, 300.0),
        Perception::new().with_sight(200.0, players()),
    );
    let below = target(&mut world, Vec2::new(30.0, 330.0));
    steps(&mut world, &mut schedule, 2);
    assert!(sees(&world, around, below));
}

#[test]
fn a_wall_or_a_static_body_hides_a_target() {
    let (mut world, mut schedule) = rig();
    map(&mut world, &["..........", ".....#....", ".........."]);
    let eye = watcher(
        &mut world,
        Vec2::new(24.0, 24.0),
        Perception::new().with_sight(300.0, players()),
    );
    let past_wall = target(&mut world, Vec2::new(150.0, 24.0));
    let clear = target(&mut world, Vec2::new(60.0, 8.0));
    world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(60.0, 40.0)),
        Collider::aabb(Vec2::splat(4.0)),
    ));
    let past_post = target(&mut world, Vec2::new(96.0, 56.0));
    index(&mut world);
    steps(&mut world, &mut schedule, 2);
    assert!(!sees(&world, eye, past_wall), "the wall hides it");
    assert!(sees(&world, eye, clear));
    assert!(!sees(&world, eye, past_post), "the static body hides it");
}

#[test]
fn a_body_hides_only_when_its_tags_pass() {
    // A crate between: tagged `cover`, it hides the target from a sight that
    // names cover; untagged, it hides nothing.
    let (mut world, mut schedule) = rig();
    let named = watcher(
        &mut world,
        Vec2::new(20.0, 20.0),
        Perception::new()
            .with_sight(300.0, players())
            .hidden_by(TagFilter::new().any(["cover"])),
    );
    let cover = world.spawn_with(
        RigidBodyBundle::kinematic(
            Position(Vec2::new(80.0, 20.0)),
            Collider::aabb(Vec2::splat(8.0)),
        )
        .with((Tags::new(["cover"]),)),
    );
    let behind = target(&mut world, Vec2::new(150.0, 20.0));
    let plain = watcher(
        &mut world,
        Vec2::new(20.0, 120.0),
        Perception::new()
            .with_sight(300.0, players())
            .hidden_by(TagFilter::new().any(["cover"])),
    );
    world.spawn_with(RigidBodyBundle::kinematic(
        Position(Vec2::new(80.0, 120.0)),
        Collider::aabb(Vec2::splat(8.0)),
    ));
    let open = target(&mut world, Vec2::new(150.0, 120.0));
    index(&mut world);
    steps(&mut world, &mut schedule, 2);
    assert!(!sees(&world, named, behind), "cover hides it");
    assert!(sees(&world, plain, open), "an untagged body does not");
    let _ = cover;
}

#[test]
fn a_target_in_the_dark_is_seen_only_near() {
    // No ambient and no light: a target 100 px off stands in the dark and is
    // not seen, one 40 px off is; a lamp by the far one shows it.
    let (mut world, mut schedule) = rig();
    let eye = watcher(
        &mut world,
        Vec2::new(0.0, 0.0),
        Perception::new()
            .with_sight(300.0, players())
            .with_dark(0.2, 48.0),
    );
    let far = target(&mut world, Vec2::new(100.0, 0.0));
    let near = target(&mut world, Vec2::new(0.0, 40.0));
    steps(&mut world, &mut schedule, 2);
    assert!(!sees(&world, eye, far) && sees(&world, eye, near));
    world.spawn_with((
        Transform::from_position(Vec2::new(110.0, 0.0)),
        Light::point(glam::Vec3::ONE, 80.0),
    ));
    steps(&mut world, &mut schedule, 15);
    assert!(sees(&world, eye, far), "lit, it is seen");
    // A bright ambient shows it too, the lamp gone.
    world.insert_resource(AmbientLight(glam::Vec3::splat(0.5)));
    steps(&mut world, &mut schedule, 15);
    assert!(sees(&world, eye, far));
}

#[test]
fn smoke_cells_on_the_ray_hide_a_target() {
    // Smoke on a carpet cell between: a status granting `tile.smoke`; the
    // sight that names smoke does not see past it, one that names none
    // does.
    let (mut world, mut schedule) = rig();
    map(&mut world, &["~~~~~~~~~~", "~~~~~~~~~~"]);
    world
        .resource_mut::<DataRegistry>()
        .insert("smoke", Effect::new().with_grant(["tile.smoke"]));
    let smoky = watcher(
        &mut world,
        Vec2::new(8.0, 8.0),
        Perception::new()
            .with_sight(300.0, players())
            .with_smoke(TagFilter::new().any(["tile.smoke"])),
    );
    let clear_eyed = watcher(
        &mut world,
        Vec2::new(8.0, 24.0),
        Perception::new().with_sight(300.0, players()),
    );
    let quarry = target(&mut world, Vec2::new(150.0, 8.0));
    let other = target(&mut world, Vec2::new(150.0, 24.0));
    steps(&mut world, &mut schedule, 2);
    assert!(sees(&world, smoky, quarry));
    let cell = Cell::new(Rc::from("room"), Vec2::ZERO, 1, 5, 0);
    assert!(apply(
        &mut world,
        &cell,
        &DataRef::by_id("smoke"),
        1.0,
        1.0,
        None,
        0
    ));
    steps(&mut world, &mut schedule, 15);
    assert!(!sees(&world, smoky, quarry), "the smoke hides it");
    assert!(sees(&world, clear_eyed, other), "a row below, no smoke");
    let blind = Perception::new().with_sight(300.0, players());
    world.insert(smoky, blind);
    steps(&mut world, &mut schedule, 15);
    assert!(sees(&world, smoky, quarry), "a sight naming no smoke");
}

#[test]
fn looks_are_throttled_and_staggered() {
    // Twenty-four perceivers looking every 0.2 s at 60 steps a second: two
    // looks a step, each perceiver once in twelve steps.
    let (mut world, mut schedule) = rig();
    for i in 0..24 {
        watcher(
            &mut world,
            Vec2::new(i as f32 * 40.0, 0.0),
            Perception::new().with_sight(100.0, players()),
        );
    }
    let mut looks = Vec::new();
    for _ in 0..24 {
        let before = world.resource::<PerceptionCounts>().looks();
        step(&mut world, &mut schedule);
        looks.push(world.resource::<PerceptionCounts>().looks() - before);
    }
    assert_eq!(looks, [2; 24]);
}

#[test]
fn memory_ages_and_forgets_at_its_time() {
    // Seen, then gone out of range: its record ages and goes at 1 s.
    let (mut world, mut schedule) = rig();
    let eye = watcher(
        &mut world,
        Vec2::ZERO,
        Perception::new()
            .with_sight(100.0, players())
            .with_memory(1.0, 4),
    );
    let quarry = target(&mut world, Vec2::new(50.0, 0.0));
    steps(&mut world, &mut schedule, 2);
    let memory = |world: &World| world.get::<Perception>(eye).unwrap().memory().to_vec();
    assert_eq!(memory(&world).len(), 1);
    assert_eq!(memory(&world)[0].target(), Some(quarry));
    assert_eq!(memory(&world)[0].sense(), Sense::Seen);
    world.get_mut::<Position>(quarry).unwrap().0 = Vec2::new(500.0, 0.0);
    steps(&mut world, &mut schedule, 30);
    let aging = memory(&world);
    assert_eq!(aging.len(), 1);
    assert!(aging[0].age() > 0.4 && aging[0].point() == Vec2::new(50.0, 0.0));
    steps(&mut world, &mut schedule, 40);
    assert!(memory(&world).is_empty(), "forgotten at 1 s");
    // Past its slots, the oldest goes first.
    let crowd = watcher(
        &mut world,
        Vec2::new(0.0, 400.0),
        Perception::new()
            .with_sight(100.0, players())
            .with_memory(10.0, 2),
    );
    let first = target(&mut world, Vec2::new(30.0, 400.0));
    steps(&mut world, &mut schedule, 13);
    world.get_mut::<Position>(first).unwrap().0 = Vec2::new(900.0, 900.0);
    let second = target(&mut world, Vec2::new(30.0, 430.0));
    steps(&mut world, &mut schedule, 13);
    world.get_mut::<Position>(second).unwrap().0 = Vec2::new(900.0, 950.0);
    let third = target(&mut world, Vec2::new(30.0, 370.0));
    steps(&mut world, &mut schedule, 13);
    let kept: Vec<Option<Entity>> = world
        .get::<Perception>(crowd)
        .unwrap()
        .memory()
        .iter()
        .map(Recall::target)
        .collect();
    assert_eq!(kept, [Some(second), Some(third)]);
}

#[test]
fn spotted_is_pushed_once_a_sighting() {
    // In sight for a second: one `spotted`; out and back: one more.
    let (mut world, mut schedule) = rig();
    let eye = watcher(
        &mut world,
        Vec2::ZERO,
        Perception::new().with_sight(100.0, players()),
    );
    let quarry = target(&mut world, Vec2::new(50.0, 0.0));
    steps(&mut world, &mut schedule, 60);
    let spotted = |world: &World| world.resource::<Spotted>().0.clone();
    assert_eq!(spotted(&world), [(eye, Some(quarry), Vec2::new(50.0, 0.0))]);
    world.get_mut::<Position>(quarry).unwrap().0 = Vec2::new(500.0, 0.0);
    steps(&mut world, &mut schedule, 30);
    world.get_mut::<Position>(quarry).unwrap().0 = Vec2::new(0.0, 60.0);
    steps(&mut world, &mut schedule, 30);
    assert_eq!(spotted(&world).len(), 2);
    assert_eq!(
        spotted(&world)[1],
        (eye, Some(quarry), Vec2::new(0.0, 60.0))
    );
}

#[test]
fn a_load_forgets_what_a_perceiver_remembered() {
    // Unsaved: the save names no perception, and a perceiver's prefab
    // spawned afresh, as a load's is, remembers nothing until it looks.
    let (mut world, mut schedule) = rig();
    assert!(
        world
            .resource::<tungsten_core::save::SaveRegistry>()
            .component_names()
            .all(|name| name != "perception")
    );
    assert!(
        crate::UNSAVED_COMPONENTS
            .iter()
            .any(|&(name, _)| name == "perception")
    );
    let def: PerceptionDef = serde_json::from_value(json!({
        "sight": { "range": 100, "see": { "any": ["team.player"] } },
        "memory": { "forget": 4, "slots": 2 }
    }))
    .unwrap();
    let eye = watcher(&mut world, Vec2::ZERO, Perception::from(def.clone()));
    target(&mut world, Vec2::new(50.0, 0.0));
    steps(&mut world, &mut schedule, 2);
    assert_eq!(world.get::<Perception>(eye).unwrap().memory().len(), 1);
    let loaded = Perception::from(def);
    assert!(loaded.memory().is_empty() && loaded.freshest().is_none());
    assert_eq!(loaded.memory, world.get::<Perception>(eye).unwrap().memory);
}
