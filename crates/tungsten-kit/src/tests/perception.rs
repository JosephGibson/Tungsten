use super::*;
use crate::ai::acts::{ActEntry, make_act};
use crate::ai::noise::make_noise;
use crate::ai::relations::{Relations, RelationsPlugin, opinion};
use crate::chemistry::ChemistryPlugin;
use crate::chemistry::tiles::{Cell, apply};
use crate::damage::effects::{Effect, EffectsPlugin};
use crate::react::cues::{CUES, CuesPlugin, SensedCues};
use serde_json::json;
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

/// The `heard` cues the cue system found: subject, other, point.
#[derive(Default)]
struct Heard(Vec<(Entity, Option<Entity>, Vec2)>);

fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(Spotted::default());
    world.insert_resource(Heard::default());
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
                let sensed = |event: &str| -> Vec<(Entity, Option<Entity>, Vec2)> {
                    world
                        .resource::<SensedCues>()
                        .0
                        .iter()
                        .filter(|cue| cue.event == event)
                        .map(|cue| (cue.subject, cue.other, cue.at))
                        .collect()
                };
                let (seen, heard) = (sensed(SPOTTED), sensed(HEARD));
                world.resource_mut::<Spotted>().0.extend(seen);
                world.resource_mut::<Heard>().0.extend(heard);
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

/// A perceiver at `at` tagged `team.enemy` hearing what `hear` passes
/// within `scale` times a noise's radius, with cues naming `heard`.
fn listener(world: &mut World, at: Vec2, hear: Option<TagFilter>, scale: f32) -> Entity {
    let cues = crate::Cues::new().on(
        HEARD,
        [crate::CueAction::counter_add("heard", 1).for_game()],
    );
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0))).with((
            Perception::new().with_hearing(hear, scale),
            Tags::new(["team.enemy"]),
            cues,
        )),
    )
}

/// A squad member at `at`, tagged `team.enemy`, with `perception`.
fn ally(world: &mut World, at: Vec2, perception: Perception) -> Entity {
    world.spawn_with(
        RigidBodyBundle::kinematic(Position(at), Collider::aabb(Vec2::splat(6.0)))
            .with((perception, Tags::new(["team.enemy"]))),
    )
}

/// What `entity` remembers: target, point and sense, in its order.
fn memory(world: &World, entity: Entity) -> Vec<(Option<Entity>, Vec2, Sense)> {
    world
        .get::<Perception>(entity)
        .unwrap()
        .memory()
        .iter()
        .map(|record| (record.target(), record.point(), record.sense()))
        .collect()
}

fn enemies() -> TagFilter {
    TagFilter::new().any(["team.enemy"])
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

#[test]
fn a_noise_is_heard_within_its_radius_by_the_filter() {
    let (mut world, mut schedule) = rig();
    let ear = listener(&mut world, Vec2::ZERO, Some(players()), 1.0);
    let keen = listener(&mut world, Vec2::ZERO, None, 2.0);
    let sneak = target(&mut world, Vec2::new(500.0, 0.0));
    let guard = world.spawn_with((Tags::new(["team.enemy"]),));
    // A player's within 120 px; a sourceless one at 200 px, within only
    // a doubled reach; a guard's, which the filter does not pass; one past
    // both reaches; and the listener's own, which only the other hears.
    make_noise(&mut world, Vec2::new(100.0, 0.0), 120.0, Some(sneak));
    make_noise(&mut world, Vec2::new(0.0, 200.0), 120.0, None);
    make_noise(&mut world, Vec2::new(50.0, 0.0), 120.0, Some(guard));
    make_noise(&mut world, Vec2::new(0.0, -300.0), 120.0, Some(sneak));
    make_noise(&mut world, Vec2::ZERO, 120.0, Some(ear));
    step(&mut world, &mut schedule);
    assert_eq!(
        memory(&world, ear),
        [(Some(sneak), Vec2::new(100.0, 0.0), Sense::Heard)]
    );
    assert_eq!(
        memory(&world, keen),
        [
            (Some(sneak), Vec2::new(100.0, 0.0), Sense::Heard),
            (None, Vec2::new(0.0, 200.0), Sense::Heard),
            (Some(guard), Vec2::new(50.0, 0.0), Sense::Heard),
            (Some(ear), Vec2::ZERO, Sense::Heard),
        ]
    );
    assert_eq!(world.resource::<PerceptionCounts>().heard(), 5);
    assert_eq!(world.resource::<Noises>().waiting(), 0, "heard once");
    // Walls are not read: a noise behind one is heard as in the open.
    map(&mut world, &["....", "....", "####"]);
    make_noise(&mut world, Vec2::new(8.0, 72.0), 120.0, Some(sneak));
    step(&mut world, &mut schedule);
    assert_eq!(memory(&world, ear)[0].1, Vec2::new(8.0, 72.0));
}

#[test]
fn a_despawned_sources_noise_is_heard_by_its_kept_tags() {
    // A pebble's noise made as it expires; it is gone at the pass.
    let (mut world, mut schedule) = rig();
    let ear = listener(&mut world, Vec2::ZERO, Some(players()), 1.0);
    let pebble = world.spawn_with((Tags::new(["team.player"]),));
    make_noise(&mut world, Vec2::new(40.0, 0.0), 120.0, Some(pebble));
    world.despawn(pebble);
    step(&mut world, &mut schedule);
    assert_eq!(
        memory(&world, ear),
        [(None, Vec2::new(40.0, 0.0), Sense::Heard)],
        "by its kept tags, the source gone"
    );
    assert_eq!(
        world.resource::<Heard>().0,
        [(ear, None, Vec2::new(40.0, 0.0))]
    );
}

#[test]
fn noises_past_the_bound_drop_the_oldest() {
    let (mut world, mut schedule) = rig();
    for at in 0..260 {
        make_noise(&mut world, Vec2::new(at as f32, 0.0), 10.0, None);
    }
    // None of no reach or at no finite point.
    make_noise(&mut world, Vec2::ZERO, 0.0, None);
    make_noise(&mut world, Vec2::NAN, 10.0, None);
    let noises = world.resource::<Noises>();
    assert_eq!((noises.waiting(), noises.dropped()), (256, 4));
    assert_eq!(
        noises.waiting[0].point,
        Vec2::new(4.0, 0.0),
        "the oldest gone"
    );
    // A pass with no one to hear them lets them go, uncounted.
    step(&mut world, &mut schedule);
    let noises = world.resource::<Noises>();
    assert_eq!((noises.waiting(), noises.dropped()), (0, 4));
    // With no `Noises`, a noise is nothing.
    let mut bare = World::new();
    make_noise(&mut bare, Vec2::ZERO, 10.0, None);
    assert!(!bare.has_resource::<Noises>());
}

#[test]
fn heard_is_pushed_once_a_noise() {
    let (mut world, mut schedule) = rig();
    let ear = listener(&mut world, Vec2::ZERO, None, 1.0);
    let sneak = target(&mut world, Vec2::new(30.0, 0.0));
    make_noise(&mut world, Vec2::new(30.0, 0.0), 60.0, Some(sneak));
    steps(&mut world, &mut schedule, 10);
    let heard = |world: &World| world.resource::<Heard>().0.clone();
    assert_eq!(heard(&world), [(ear, Some(sneak), Vec2::new(30.0, 0.0))]);
    make_noise(&mut world, Vec2::new(0.0, 40.0), 60.0, None);
    step(&mut world, &mut schedule);
    assert_eq!(
        heard(&world),
        [
            (ear, Some(sneak), Vec2::new(30.0, 0.0)),
            (ear, None, Vec2::new(0.0, 40.0)),
        ]
    );
    assert_eq!(world.resource::<PerceptionCounts>().heard(), 2);
    // A seen record as fresh is kept over a hearing of its target.
    let eye = watcher(
        &mut world,
        Vec2::new(0.0, 300.0),
        Perception::new()
            .with_sight(100.0, players())
            .with_hearing(None, 1.0),
    );
    world.get_mut::<Position>(sneak).unwrap().0 = Vec2::new(50.0, 300.0);
    make_noise(&mut world, Vec2::new(90.0, 300.0), 120.0, Some(sneak));
    step(&mut world, &mut schedule);
    assert_eq!(
        memory(&world, eye),
        [(Some(sneak), Vec2::new(50.0, 300.0), Sense::Seen)]
    );
}

#[test]
fn a_sighting_is_told_to_allies_within_reach() {
    let (mut world, mut schedule) = rig();
    let eye = watcher(
        &mut world,
        Vec2::ZERO,
        Perception::new()
            .with_sight(100.0, players())
            .with_share(120.0, enemies()),
    );
    let near = ally(&mut world, Vec2::new(-100.0, 0.0), Perception::new());
    let far = ally(&mut world, Vec2::new(-200.0, 0.0), Perception::new());
    let stranger = world.spawn_with(
        RigidBodyBundle::kinematic(Position(Vec2::new(-50.0, 0.0)), Collider::aabb(Vec2::ONE))
            .with((Perception::new(), Tags::new(["bystander"]))),
    );
    let quarry = target(&mut world, Vec2::new(50.0, 0.0));
    step(&mut world, &mut schedule);
    assert_eq!(
        memory(&world, near),
        [(Some(quarry), Vec2::new(50.0, 0.0), Sense::Told)]
    );
    assert_eq!(
        world.get::<Perception>(near).unwrap().memory()[0].age(),
        0.0,
        "its age kept"
    );
    assert_eq!(memory(&world, eye)[0].2, Sense::Seen);
    assert!(memory(&world, far).is_empty(), "past its reach");
    assert!(memory(&world, stranger).is_empty(), "not its filter's");
    // A telling never replaces a fresher record, nor a sighting as fresh;
    // a fresher one replaces it.
    let mut heard = Perception::new();
    heard.remember(Some(quarry), Vec2::X, Sense::Heard, 0.1);
    heard.remember(Some(quarry), Vec2::Y, Sense::Told, 0.2);
    let mut seen = Perception::new();
    seen.remember(Some(quarry), Vec2::X, Sense::Seen, 0.0);
    seen.remember(Some(quarry), Vec2::Y, Sense::Told, 0.0);
    for perception in [&heard, &seen] {
        assert_eq!(perception.memory()[0].point(), Vec2::X);
    }
    heard.remember(Some(quarry), Vec2::Y, Sense::Told, 0.05);
    assert_eq!(heard.memory()[0].sense(), Sense::Told);
}

#[test]
fn told_memories_are_not_told_on() {
    // The eye tells the near ally; the near ally, who sees and shares too,
    // tells the far one only what it saw itself.
    let (mut world, mut schedule) = rig();
    let eye = ally(
        &mut world,
        Vec2::ZERO,
        Perception::new()
            .with_sight(100.0, players())
            .with_share(120.0, enemies()),
    );
    let near = ally(
        &mut world,
        Vec2::new(-100.0, 0.0),
        Perception::new()
            .with_sight(50.0, players())
            .with_share(120.0, enemies()),
    );
    let far = ally(&mut world, Vec2::new(-200.0, 0.0), Perception::new());
    let quarry = target(&mut world, Vec2::new(50.0, 0.0));
    steps(&mut world, &mut schedule, 60);
    assert_eq!(memory(&world, near)[0].2, Sense::Told);
    assert!(memory(&world, far).is_empty(), "one hop");
    assert_eq!(memory(&world, eye)[0].2, Sense::Seen);
    world.get_mut::<Position>(quarry).unwrap().0 = Vec2::new(-130.0, 0.0);
    steps(&mut world, &mut schedule, 12);
    assert_eq!(
        memory(&world, far),
        [(Some(quarry), Vec2::new(-130.0, 0.0), Sense::Told)],
        "what the near ally saw"
    );
}

#[test]
fn an_act_is_told_once_with_the_sightings_and_never_told_on() {
    // The eye witnesses a theft and tells the near ally within its reach;
    // the near ally, sharing too, never tells the far one its told record.
    let (mut world, mut schedule) = rig();
    RelationsPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let entry: ActEntry = serde_json::from_value(json!({ "opinion": -40, "told": 0.5 })).unwrap();
    world.resource_mut::<DataRegistry>().insert("theft", entry);
    let eye = ally(
        &mut world,
        Vec2::ZERO,
        Perception::new()
            .with_sight(100.0, players())
            .with_share(120.0, enemies()),
    );
    let near = ally(
        &mut world,
        Vec2::new(-100.0, 0.0),
        Perception::new().with_share(120.0, enemies()),
    );
    let far = ally(&mut world, Vec2::new(-200.0, 0.0), Perception::new());
    for entity in [eye, near, far] {
        world.insert(entity, Relations::default());
    }
    let thief = target(&mut world, Vec2::new(50.0, 0.0));
    index(&mut world);
    assert!(make_act(&mut world, "theft", thief, None));
    step(&mut world, &mut schedule);
    let kept = |world: &World, holder: Entity| -> Vec<(Entity, bool)> {
        world
            .get::<Relations>(holder)
            .unwrap()
            .records
            .iter()
            .map(|record| (record.actor, record.told))
            .collect()
    };
    assert_eq!(kept(&world, eye), [(thief, false)]);
    assert_eq!(kept(&world, near), [(thief, true)], "told the same step");
    assert_eq!(
        (opinion(&world, eye, thief), opinion(&world, near, thief)),
        (-40, -20),
        "the told one by `told`"
    );
    steps(&mut world, &mut schedule, 60);
    assert_eq!(kept(&world, near), [(thief, true)], "once");
    assert_eq!(opinion(&world, near, thief), -20, "moved once");
    assert!(
        kept(&world, far).is_empty(),
        "a told record is never told on"
    );
    // Its sightings still told: the near ally remembers the thief as told.
    assert_eq!(memory(&world, near)[0].2, Sense::Told);
    assert!(memory(&world, far).is_empty());
}

/// Marks a World whose perception lists sharing's listeners and hearing's
/// noises by the scans the neighbour index replaced (8.14's first plan,
/// Step 1), the reference its test compares against.
pub(super) struct ByScan;

/// The reference for sharing's listeners: every other perceiver, in the
/// World's order, whose tags pass the share's filter and whose centre lies
/// within its radius, as `tell` scanned them before the index.
pub(super) fn listeners_by_scan(
    runner: &mut Runner,
    world: &World,
    entity: Entity,
    centre: Vec2,
    share: &ShareRules,
) {
    let floor = world
        .has_resource::<Floors>()
        .then(|| floor_of(world, entity));
    for &other in &runner.perceivers {
        if other == entity
            || floor.is_some_and(|floor| floor_of(world, other) != floor)
            || !share.with.matches(world.get::<Tags>(other))
            || !share.stance.passes(world, entity, other)
            || centre_of(world, other).is_none_or(|at| at.distance(centre) > share.radius)
        {
            continue;
        }
        runner.listeners.push(other);
    }
}

/// The reference for hearing: every noise tested against `entity`, as
/// `hear` scanned them before the index.
pub(super) fn hear_by_scan(
    runner: &mut Runner,
    world: &World,
    entity: Entity,
    noises: &VecDeque<Noise>,
) {
    let Some(hearing) = world
        .get::<Perception>(entity)
        .and_then(|perception| perception.hearing.as_ref())
    else {
        return;
    };
    let Some(centre) = centre_of(world, entity) else {
        return;
    };
    let floor = world
        .has_resource::<Floors>()
        .then(|| floor_of(world, entity));
    for noise in noises {
        if noise.source == Some(entity)
            || floor.is_some_and(|floor| noise.floor != floor)
            || noise.point.distance(centre) > noise.radius * hearing.scale
        {
            continue;
        }
        let heard = match &hearing.hear {
            None => true,
            Some(filter) => noise
                .tags
                .as_ref()
                .is_some_and(|tags| filter.matches(Some(tags))),
        };
        if heard {
            let source = noise
                .source
                .filter(|&source| world.is_alive(source))
                .unwrap_or(Entity::PLACEHOLDER);
            runner.heard.push((source, noise.point, noise.floor));
        }
    }
}

/// A test's seeded draws (xorshift64*).
struct Draws(u64);

impl Draws {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    /// A draw in `0..below`.
    fn below(&mut self, below: u64) -> u64 {
        self.next() % below
    }

    /// A draw in `low..high`, in steps of 1/64.
    fn within(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * (self.below(4096) as f32 / 4096.0)
    }

    fn point(&mut self) -> Vec2 {
        Vec2::new(self.within(-320.0, 320.0), self.within(-240.0, 240.0))
    }
}

/// One crowd member as drawn: where, with a body or only a `Transform`,
/// its tags and, for a perceiver, its perception.
struct Drawn {
    at: Vec2,
    body: bool,
    team: &'static str,
    perception: Option<Perception>,
}

fn draw_crowd(draws: &mut Draws, perceivers: usize) -> Vec<Drawn> {
    const TEAMS: [&str; 3] = ["team.enemy", "team.player", "team.beast"];
    let filter = |draws: &mut Draws| match draws.below(3) {
        0 => enemies(),
        1 => players(),
        _ => TagFilter::new().any(["team.enemy", "team.beast"]),
    };
    let mut crowd = Vec::new();
    for _ in 0..perceivers {
        let mut perception = Perception::new()
            .with_sight(draws.within(60.0, 260.0), filter(draws))
            .with_look_every(0.05 * (1 + draws.below(3)) as f32);
        if draws.below(4) != 0 {
            perception = perception.with_share(draws.within(30.0, 220.0), filter(draws));
        }
        if draws.below(4) != 0 {
            let hear = (draws.below(3) == 0).then(|| filter(draws));
            perception = perception.with_hearing(hear, draws.within(0.25, 2.0));
        }
        crowd.push(Drawn {
            at: draws.point(),
            body: draws.below(3) != 0,
            team: TEAMS[draws.below(3) as usize],
            perception: Some(perception),
        });
    }
    for _ in 0..=perceivers / 2 {
        crowd.push(Drawn {
            at: draws.point(),
            body: true,
            team: TEAMS[draws.below(3) as usize],
            perception: None,
        });
    }
    crowd
}

fn spawn_crowd(world: &mut World, crowd: &[Drawn]) -> Vec<Entity> {
    crowd
        .iter()
        .map(|drawn| {
            let cues = crate::Cues::new()
                .on(
                    SPOTTED,
                    [crate::CueAction::counter_add("spots", 1).for_game()],
                )
                .on(
                    HEARD,
                    [crate::CueAction::counter_add("heard", 1).for_game()],
                );
            let tags = Tags::new([drawn.team]);
            let entity = if drawn.body {
                world.spawn_with(
                    RigidBodyBundle::kinematic(
                        Position(drawn.at),
                        Collider::aabb(Vec2::splat(5.0)),
                    )
                    .with((tags, cues)),
                )
            } else {
                world.spawn_with((Transform::from_position(drawn.at), tags, cues))
            };
            if let Some(perception) = &drawn.perception {
                world.insert(entity, perception.clone());
            }
            entity
        })
        .collect()
}

/// Everything perception wrote that the index could change: each
/// perceiver's records in order, by their bits, its last look's sightings,
/// the counts and the cues pushed.
fn perceived(world: &World, crowd: &[Entity]) -> Vec<String> {
    let mut out: Vec<String> = crowd
        .iter()
        .filter_map(|&entity| Some((entity, world.get::<Perception>(entity)?)))
        .map(|(entity, perception)| {
            let records: Vec<_> = perception
                .memory()
                .iter()
                .map(|record| {
                    (
                        record.target(),
                        record.point().to_array().map(f32::to_bits),
                        record.sense(),
                        record.age().to_bits(),
                    )
                })
                .collect();
            format!("{entity:?} {records:?} {:?}", perception.saw)
        })
        .collect();
    let counts = world.resource::<PerceptionCounts>();
    out.push(format!("looks {} heard {}", counts.looks(), counts.heard()));
    out.push(format!("{:?}", world.resource::<Spotted>().0));
    out.push(format!("{:?}", world.resource::<Heard>().0));
    out
}

#[test]
fn sharing_and_hearing_on_the_index_match_the_scans_they_replace() {
    let (mut told, mut heard) = (0, 0);
    for seed in 0..8_u64 {
        let perceivers = 2 + (seed as usize * 62) / 7;
        let mut draws = Draws(0x9e37_79b9_7f4a_7c15 ^ (seed + 1));
        let crowd = draw_crowd(&mut draws, perceivers);
        let (mut by_index, mut index_schedule) = rig();
        let (mut by_scan, mut scan_schedule) = rig();
        by_scan.insert_resource(ByScan);
        let entities = spawn_crowd(&mut by_index, &crowd);
        assert_eq!(spawn_crowd(&mut by_scan, &crowd), entities);
        for at in 0..200 {
            // A few move, some across cells; noises from members and from
            // nowhere; one source despawned with its noise waiting.
            let mut moves = Vec::new();
            for _ in 0..=entities.len() / 4 {
                let who = draws.below(entities.len() as u64) as usize;
                let step = Vec2::new(draws.within(-40.0, 40.0), draws.within(-40.0, 40.0));
                moves.push((who, step));
            }
            let mut noises = Vec::new();
            for _ in 0..draws.below(4) {
                let source = (draws.below(3) != 0)
                    .then(|| entities[draws.below(entities.len() as u64) as usize]);
                noises.push((draws.point(), draws.within(20.0, 240.0), source));
            }
            for world in [&mut by_index, &mut by_scan] {
                for &(who, step) in &moves {
                    let entity = entities[who];
                    if let Some(position) = world.get_mut::<Position>(entity) {
                        position.0 += step;
                    } else if let Some(transform) = world.get_mut::<Transform>(entity) {
                        transform.position += step;
                    }
                }
                for &(point, radius, source) in &noises {
                    make_noise(world, point, radius, source);
                }
                if at == 100 {
                    let last = *entities.last().unwrap();
                    make_noise(world, Vec2::ZERO, 400.0, Some(last));
                    world.despawn(last);
                }
            }
            step(&mut by_index, &mut index_schedule);
            step(&mut by_scan, &mut scan_schedule);
            assert_eq!(
                perceived(&by_index, &entities),
                perceived(&by_scan, &entities),
                "seed {seed}, {perceivers} perceivers, step {at}"
            );
        }
        heard += by_index.resource::<PerceptionCounts>().heard();
        told += entities
            .iter()
            .filter_map(|&entity| by_index.get::<Perception>(entity))
            .flat_map(Perception::memory)
            .filter(|record| record.sense() == Sense::Told)
            .count();
    }
    assert!(
        heard > 1000 && told > 50,
        "heard {heard}, told {told} remembered"
    );
}

#[test]
fn sight_and_sharing_take_a_stance() {
    use crate::ai::relations::Relations;
    let (mut world, mut schedule) = rig();
    crate::ai::relations::tests::add_relations(&mut world, &mut schedule);
    let eye = watcher(
        &mut world,
        Vec2::ZERO,
        Perception::new()
            .with_sight(100.0, players())
            .with_sight_stance(Stance::Hostile)
            .with_share(120.0, enemies())
            .with_share_stance(Stance::Friendly),
    );
    world.insert(eye, Relations::new("watch"));
    let brigand = target(&mut world, Vec2::new(50.0, 0.0));
    world.insert(brigand, Relations::new("brigands"));
    let townsman = target(&mut world, Vec2::new(60.0, 10.0));
    let comrade = ally(&mut world, Vec2::new(-60.0, 0.0), Perception::new());
    world.insert(comrade, Relations::new("watch"));
    let turncoat = ally(&mut world, Vec2::new(-80.0, 0.0), Perception::new());
    world.insert(turncoat, Relations::new("brigands"));
    step(&mut world, &mut schedule);
    assert!(sees(&world, eye, brigand), "hostile, its tags passing");
    assert!(
        !sees(&world, eye, townsman),
        "neutral: its tags pass, its stance does not"
    );
    assert_eq!(
        memory(&world, comrade),
        [(Some(brigand), Vec2::new(50.0, 0.0), Sense::Told)]
    );
    assert!(
        memory(&world, turncoat).is_empty(),
        "held hostile, not friendly"
    );
    // A new sight takes no stance from the one it replaces.
    assert_eq!(
        Perception::new()
            .with_sight(100.0, players())
            .with_sight_stance(Stance::Hostile)
            .with_sight(100.0, players()),
        Perception::new().with_sight(100.0, players())
    );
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
fn across_floors_sight_sees_its_floors_targets_alone() {
    use tungsten_core::set_floor;
    // A target on each floor 50 px ahead: under a table a watcher on floor
    // 0 sees floor 0's alone, and upstairs floor 1's alone; without one it
    // sees both.
    for table in [false, true] {
        let (mut world, mut schedule) = rig();
        if table {
            floors_table(&mut world);
        }
        let eye = watcher(
            &mut world,
            Vec2::ZERO,
            Perception::new().with_sight(200.0, players()),
        );
        let below = target(&mut world, Vec2::new(50.0, 0.0));
        let above = target(&mut world, Vec2::new(50.0, 10.0));
        set_floor(&mut world, above, 1);
        steps(&mut world, &mut schedule, 2);
        assert!(sees(&world, eye, below), "table {table}");
        assert_eq!(sees(&world, eye, above), !table, "table {table}");
        if table {
            set_floor(&mut world, eye, 1);
            steps(&mut world, &mut schedule, 15);
            assert!(sees(&world, eye, above) && !sees(&world, eye, below));
        }
    }
}

#[test]
fn across_floors_a_sight_line_from_floor_1_passes_floor_0s_walls() {
    use tungsten_core::set_floor;
    // An eye and its targets upstairs: floor 0's tile wall and static post
    // hide nothing there; a static post on floor 1 hides what is past it.
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    map(&mut world, &["..........", ".....#....", ".........."]);
    let eye = watcher(
        &mut world,
        Vec2::new(24.0, 24.0),
        Perception::new().with_sight(300.0, players()),
    );
    let past_wall = target(&mut world, Vec2::new(150.0, 24.0));
    world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(60.0, 40.0)),
        Collider::aabb(Vec2::splat(4.0)),
    ));
    let past_post = target(&mut world, Vec2::new(96.0, 56.0));
    let upper_post = world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(24.0, 60.0)),
        Collider::aabb(Vec2::splat(4.0)),
    ));
    let past_upper_post = target(&mut world, Vec2::new(24.0, 96.0));
    for entity in [eye, past_wall, past_post, upper_post, past_upper_post] {
        set_floor(&mut world, entity, 1);
    }
    index(&mut world);
    steps(&mut world, &mut schedule, 2);
    assert!(sees(&world, eye, past_wall), "floor 0's wall hides nothing");
    assert!(sees(&world, eye, past_post), "nor floor 0's post");
    assert!(
        !sees(&world, eye, past_upper_post),
        "floor 1's post hides it"
    );
}

#[test]
fn across_floors_a_target_is_lit_by_its_floors_lamps_alone() {
    use tungsten_core::set_floor;
    // In the dark, a lamp on floor 1 by a target 100 px off: from floor 1
    // the target there is seen; from floor 0, the one there is not.
    for floor in [0, 1] {
        let (mut world, mut schedule) = rig();
        floors_table(&mut world);
        let eye = watcher(
            &mut world,
            Vec2::ZERO,
            Perception::new()
                .with_sight(300.0, players())
                .with_dark(0.2, 48.0),
        );
        let far = target(&mut world, Vec2::new(100.0, 0.0));
        let lamp = world.spawn_with((
            Transform::from_position(Vec2::new(110.0, 0.0)),
            Light::point(glam::Vec3::ONE, 80.0),
        ));
        set_floor(&mut world, lamp, 1);
        for entity in [eye, far] {
            set_floor(&mut world, entity, floor);
        }
        steps(&mut world, &mut schedule, 2);
        assert_eq!(sees(&world, eye, far), floor == 1, "floor {floor}");
    }
}

#[test]
fn across_floors_a_noise_is_heard_on_its_floor_alone() {
    use tungsten_core::set_floor;
    // A sneak upstairs makes a noise by two listeners, one on each floor:
    // under a table floor 1's hears it, its record on floor 1; without one
    // both hear it, on floor 0.
    for table in [false, true] {
        let (mut world, mut schedule) = rig();
        if table {
            floors_table(&mut world);
        }
        let below = listener(&mut world, Vec2::ZERO, Some(players()), 1.0);
        let above = listener(&mut world, Vec2::new(0.0, 20.0), Some(players()), 1.0);
        let sneak = target(&mut world, Vec2::new(100.0, 0.0));
        for entity in [above, sneak] {
            set_floor(&mut world, entity, 1);
        }
        make_noise(&mut world, Vec2::new(60.0, 0.0), 120.0, Some(sneak));
        step(&mut world, &mut schedule);
        let records = |world: &World, who: Entity| -> Vec<(Option<Entity>, Sense, i8)> {
            world
                .get::<Perception>(who)
                .unwrap()
                .memory()
                .iter()
                .map(|record| (record.target(), record.sense(), record.floor()))
                .collect()
        };
        let floor = i8::from(table);
        assert_eq!(
            records(&world, above),
            [(Some(sneak), Sense::Heard, floor)],
            "table {table}"
        );
        let below_heard = if table {
            vec![]
        } else {
            vec![(Some(sneak), Sense::Heard, 0)]
        };
        assert_eq!(records(&world, below), below_heard, "table {table}");
    }
}

#[test]
fn across_floors_a_noise_is_heard_where_it_was_made_after_its_source_despawned() {
    use tungsten_core::set_floor;
    // A pebble upstairs makes a noise and is gone at the pass: floor 1's
    // listener hears it, floor 0's does not.
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    let below = listener(&mut world, Vec2::ZERO, Some(players()), 1.0);
    let above = listener(&mut world, Vec2::new(0.0, 20.0), Some(players()), 1.0);
    set_floor(&mut world, above, 1);
    let pebble = world.spawn_with((Tags::new(["team.player"]),));
    set_floor(&mut world, pebble, 1);
    make_noise(&mut world, Vec2::new(40.0, 0.0), 120.0, Some(pebble));
    world.despawn(pebble);
    step(&mut world, &mut schedule);
    assert_eq!(
        memory(&world, above),
        [(None, Vec2::new(40.0, 0.0), Sense::Heard)]
    );
    assert_eq!(
        world.get::<Perception>(above).unwrap().memory()[0].floor(),
        1
    );
    assert!(memory(&world, below).is_empty());
}

#[test]
fn across_floors_a_noise_is_heard_where_it_was_made_after_its_source_climbed() {
    use tungsten_core::set_floor;
    // A bell-ringer upstairs makes a noise and climbs down before the pass:
    // floor 1's listener hears it, floor 0's does not. A noise named on
    // floor 0 by `make_noise_on` is heard there alone.
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    let below = listener(&mut world, Vec2::ZERO, Some(players()), 1.0);
    let above = listener(&mut world, Vec2::new(0.0, 20.0), Some(players()), 1.0);
    set_floor(&mut world, above, 1);
    let ringer = target(&mut world, Vec2::new(-40.0, 0.0));
    set_floor(&mut world, ringer, 1);
    make_noise(&mut world, Vec2::new(-40.0, 0.0), 120.0, Some(ringer));
    set_floor(&mut world, ringer, 0);
    step(&mut world, &mut schedule);
    assert_eq!(
        memory(&world, above),
        [(Some(ringer), Vec2::new(-40.0, 0.0), Sense::Heard)]
    );
    assert!(memory(&world, below).is_empty());
    crate::ai::noise::make_noise_on(&mut world, Vec2::new(40.0, 0.0), 120.0, Some(ringer), 0);
    step(&mut world, &mut schedule);
    assert_eq!(
        memory(&world, below),
        [(Some(ringer), Vec2::new(40.0, 0.0), Sense::Heard)]
    );
    assert_eq!(memory(&world, above).len(), 1, "floor 1's heard it not");
}

#[test]
fn across_floors_a_sighting_is_told_on_its_floor_alone() {
    use tungsten_core::set_floor;
    // An eye upstairs sees a quarry there and tells its ally upstairs, not
    // a nearer ally downstairs, the told record on floor 1. Without a
    // table both are told, on floor 0.
    for table in [false, true] {
        let (mut world, mut schedule) = rig();
        if table {
            floors_table(&mut world);
        }
        let eye = watcher(
            &mut world,
            Vec2::ZERO,
            Perception::new()
                .with_sight(100.0, players())
                .with_share(120.0, enemies()),
        );
        let below = ally(&mut world, Vec2::new(-50.0, 0.0), Perception::new());
        let above = ally(&mut world, Vec2::new(-100.0, 0.0), Perception::new());
        let quarry = target(&mut world, Vec2::new(50.0, 0.0));
        for entity in [eye, above, quarry] {
            set_floor(&mut world, entity, 1);
        }
        step(&mut world, &mut schedule);
        let records = |world: &World, who: Entity| -> Vec<(Option<Entity>, Sense, i8)> {
            world
                .get::<Perception>(who)
                .unwrap()
                .memory()
                .iter()
                .map(|record| (record.target(), record.sense(), record.floor()))
                .collect()
        };
        let floor = i8::from(table);
        assert_eq!(
            records(&world, eye),
            [(Some(quarry), Sense::Seen, floor)],
            "table {table}"
        );
        assert_eq!(
            records(&world, above),
            [(Some(quarry), Sense::Told, floor)],
            "table {table}"
        );
        let below_told = if table {
            vec![]
        } else {
            vec![(Some(quarry), Sense::Told, 0)]
        };
        assert_eq!(records(&world, below), below_told, "table {table}");
    }
}

#[test]
fn across_floors_a_recall_keeps_the_floor_it_was_sensed_on() {
    use tungsten_core::set_floor;
    // An eye upstairs sees a quarry there: its record is on floor 1, and
    // stays there once the quarry climbs down out of its sight.
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    let eye = watcher(
        &mut world,
        Vec2::ZERO,
        Perception::new().with_sight(100.0, players()),
    );
    let quarry = target(&mut world, Vec2::new(50.0, 0.0));
    for entity in [eye, quarry] {
        set_floor(&mut world, entity, 1);
    }
    step(&mut world, &mut schedule);
    let record = |world: &World| {
        let record = world.get::<Perception>(eye).unwrap().memory()[0];
        (record.target(), record.floor())
    };
    assert_eq!(record(&world), (Some(quarry), 1));
    set_floor(&mut world, quarry, 0);
    steps(&mut world, &mut schedule, 30);
    assert!(!sees(&world, eye, quarry), "out of its sight downstairs");
    assert_eq!(record(&world), (Some(quarry), 1), "kept where it was seen");
}

#[test]
fn across_floors_the_probe_gives_a_records_floor_under_a_table() {
    use tungsten_core::script::ScriptHooks;
    use tungsten_core::set_floor;
    // A listener upstairs hears a sneak there: the probe gives its record's
    // floor under a table, and no floor without one.
    for table in [false, true] {
        let (mut world, mut schedule) = rig();
        if table {
            floors_table(&mut world);
        }
        let ear = listener(&mut world, Vec2::ZERO, Some(players()), 1.0);
        let sneak = target(&mut world, Vec2::new(60.0, 0.0));
        for entity in [ear, sneak] {
            set_floor(&mut world, entity, 1);
        }
        make_noise(&mut world, Vec2::new(60.0, 0.0), 120.0, Some(sneak));
        step(&mut world, &mut schedule);
        let probe =
            ScriptHooks::read_probe(&world, PERCEPTION, &json!({ "tag": "team.enemy" })).unwrap();
        let record = &probe["records"][0];
        assert_eq!(record["sense"], "heard", "table {table}");
        assert_eq!(
            record.get("floor"),
            table.then(|| json!(1)).as_ref(),
            "table {table}"
        );
    }
}

#[test]
#[ignore = "known issue: a late look tells only the records younger than its unslowed interval"]
fn a_far_perceivers_look_tells_what_it_heard_since_its_last() {
    use crate::ai::detail::{AiBand, AiDetail, ai_band};
    use tungsten_core::{CameraState, WindowSize};
    // Far from a 320 × 240 view, the eye looks every 0.2 s × 4, 48 steps. A
    // noise the step after its first look, in its reach and out of its
    // ally's, is 47 steps old at its next look, which tells it.
    let (mut world, mut schedule) = rig();
    world.insert_resource(AiDetail::new());
    world.insert_resource(CameraState::new());
    world.insert_resource(WindowSize {
        width: 320,
        height: 240,
    });
    let eye = ally(
        &mut world,
        Vec2::new(3_000.0, 0.0),
        Perception::new()
            .with_sight(100.0, players())
            .with_hearing(None, 1.0)
            .with_share(120.0, enemies()),
    );
    let near = ally(&mut world, Vec2::new(2_900.0, 0.0), Perception::new());
    let pebble = world.spawn_with((Tags::new(["pebble"]),));
    step(&mut world, &mut schedule);
    assert_eq!(ai_band(&world, eye), AiBand::Far);
    assert_eq!(world.resource::<PerceptionCounts>().looks(), 1);
    let at = Vec2::new(3_040.0, 0.0);
    make_noise(&mut world, at, 60.0, Some(pebble));
    step(&mut world, &mut schedule);
    assert_eq!(memory(&world, eye), [(Some(pebble), at, Sense::Heard)]);
    assert!(memory(&world, near).is_empty(), "out of the noise's reach");
    steps(&mut world, &mut schedule, 46);
    assert_eq!(world.resource::<PerceptionCounts>().looks(), 1);
    step(&mut world, &mut schedule);
    assert_eq!(
        world.resource::<PerceptionCounts>().looks(),
        2,
        "its next look, 48 steps on"
    );
    assert_eq!(
        memory(&world, near),
        [(Some(pebble), at, Sense::Told)],
        "heard since its last look, {} s before this one, so told at it",
        world.get::<Perception>(eye).unwrap().memory()[0].age()
    );
}

#[test]
#[ignore = "known issue: a record as old as the interval is told again"]
fn a_record_as_old_as_the_interval_is_not_told_again() {
    // A sourceless noise heard on the step of the teller's look is told at
    // it; at the next look, 60 steps on, it is as old as the 1 s interval,
    // not younger, whatever the sum of the steps rounds to.
    let (mut world, mut schedule) = rig();
    let teller = ally(
        &mut world,
        Vec2::ZERO,
        Perception::new()
            .with_sight(100.0, players())
            .with_look_every(1.0)
            .with_hearing(None, 1.0)
            .with_share(120.0, enemies()),
    );
    let near = ally(&mut world, Vec2::new(-100.0, 0.0), Perception::new());
    let at = Vec2::new(40.0, 0.0);
    make_noise(&mut world, at, 120.0, None);
    step(&mut world, &mut schedule);
    assert_eq!(memory(&world, near), [(None, at, Sense::Told)]);
    steps(&mut world, &mut schedule, 60);
    assert_eq!(world.resource::<PerceptionCounts>().looks(), 2);
    assert_eq!(
        memory(&world, near),
        [(None, at, Sense::Told)],
        "told once: at the second look the teller's record is {} s old",
        world.get::<Perception>(teller).unwrap().memory()[0].age()
    );
}

#[test]
#[ignore = "known issue: a sourceless noise is a record a teller"]
fn one_sourceless_noise_is_one_record_and_evicts_no_sighting() {
    // Five perceivers, each hearing every noise and sharing with the rest,
    // 4 slots each, each remembering a sighting of the quarry 1 s old. One
    // sourceless noise in reach of all: each keeps its sighting and holds
    // one record of the noise.
    let (mut world, mut schedule) = rig();
    let quarry = target(&mut world, Vec2::new(900.0, 0.0));
    let squad: Vec<Entity> = (0..5)
        .map(|at| {
            let mut perception = Perception::new()
                .with_sight(100.0, players())
                .with_hearing(None, 1.0)
                .with_share(200.0, enemies());
            perception.remember(Some(quarry), Vec2::new(50.0, 0.0), Sense::Seen, 1.0);
            ally(&mut world, Vec2::new(at as f32 * 20.0, 0.0), perception)
        })
        .collect();
    make_noise(&mut world, Vec2::new(40.0, 50.0), 200.0, None);
    steps(&mut world, &mut schedule, 12);
    let held: Vec<(bool, usize)> = squad
        .iter()
        .map(|&member| {
            let records = memory(&world, member);
            (
                records.iter().any(|record| record.0 == Some(quarry)),
                records.iter().filter(|record| record.0.is_none()).count(),
            )
        })
        .collect();
    assert_eq!(
        held,
        [(true, 1); 5],
        "each member's (keeps its sighting, records of the one noise)"
    );
}

#[test]
#[ignore = "known issue: a full memory drops a fresh sighting for an older telling"]
fn a_full_memory_keeps_a_fresh_sighting_over_an_older_telling() {
    // The keeper, first in the World's order, keeps one record and sees the
    // quarry at every step's look. The teller looks at steps 2 and 14 and
    // hears a pebble at step 8: at step 14 it tells a record 0.1 s old,
    // the older of the two, so the keeper's sighting stays.
    let (mut world, mut schedule) = rig();
    let keeper = ally(
        &mut world,
        Vec2::ZERO,
        Perception::new()
            .with_sight(100.0, players())
            .with_look_every(DT)
            .with_memory(6.0, 1),
    );
    let teller = ally(
        &mut world,
        Vec2::new(0.0, 60.0),
        Perception::new()
            .with_sight(10.0, players())
            .with_hearing(None, 1.0)
            .with_share(120.0, enemies()),
    );
    let quarry = target(&mut world, Vec2::new(50.0, 0.0));
    let pebble = world.spawn_with((Tags::new(["pebble"]),));
    steps(&mut world, &mut schedule, 7);
    let at = Vec2::new(0.0, 100.0);
    make_noise(&mut world, at, 60.0, Some(pebble));
    steps(&mut world, &mut schedule, 6);
    let seen = [(Some(quarry), Vec2::new(50.0, 0.0), Sense::Seen)];
    assert_eq!(memory(&world, teller), [(Some(pebble), at, Sense::Heard)]);
    assert_eq!(memory(&world, keeper), seen);
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<PerceptionCounts>().looks(), 14 + 2);
    assert_eq!(
        memory(&world, keeper),
        seen,
        "its sighting is 0 s old and the telling {} s: the older goes",
        world.get::<Perception>(teller).unwrap().memory()[0].age()
    );
}

#[test]
#[ignore = "known issue: a perceiver is told a record of itself"]
fn a_perceiver_is_told_no_record_of_itself() {
    // Two guards of one team: the hearer hears the noise the other made and
    // shares with its team; the one that made it is told nothing of itself.
    let (mut world, mut schedule) = rig();
    let hearer = ally(
        &mut world,
        Vec2::ZERO,
        Perception::new()
            .with_sight(100.0, players())
            .with_hearing(None, 1.0)
            .with_share(120.0, enemies()),
    );
    let at = Vec2::new(-100.0, 0.0);
    let noisy = ally(&mut world, at, Perception::new());
    make_noise(&mut world, at, 150.0, Some(noisy));
    step(&mut world, &mut schedule);
    assert_eq!(memory(&world, hearer), [(Some(noisy), at, Sense::Heard)]);
    let own: Vec<_> = memory(&world, noisy)
        .into_iter()
        .filter(|record| record.0 == Some(noisy))
        .collect();
    assert!(own.is_empty(), "told of itself: {own:?}");
}
