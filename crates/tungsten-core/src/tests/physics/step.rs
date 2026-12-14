use super::pairs::{
    PAIR_AWAKE, PAIR_MARGIN_SLOPS, bounds_overlap, box_bounds, build_pairs, collect_tripped,
    gravity_allowance, query_bounds,
};
use super::*;
use crate::assets::tilemap::TerrainProps;
use crate::assets::{
    EMPTY_TILE, TileDamage, TileProps, TilemapData, TilemapLayer, TilemapRegistry,
};
use crate::assets::{LayerKind, TilemapInstance};
use crate::ecs::World;
use crate::physics::components::RigidBodyBundle;

fn seed_world() -> World {
    let mut world = World::new();
    let mut time = Time::new();
    time.advance_frame(1.0 / 60.0);
    world.insert_resource(time);
    world.insert_resource(EventQueue::<CollisionEvent>::new());
    world.insert_resource(EventQueue::<SensorEntered>::new());
    world.insert_resource(EventQueue::<SensorExited>::new());
    world.insert_resource(PhysicsConfig::default());
    world.insert_resource(TilemapRegistry::new());
    world
}

#[test]
fn dynamic_aabb_resolves_against_static_aabb() {
    let mut world = seed_world();

    let dynamic = world.spawn();
    world.insert(dynamic, Position(Vec2::new(0.0, 0.0)));
    world.insert(dynamic, Velocity(Vec2::new(600.0, 0.0)));
    world.insert(dynamic, Collider::aabb(Vec2::new(8.0, 8.0)));
    world.insert(dynamic, RigidBody::dynamic());

    let wall = world.spawn();
    world.insert(wall, Position(Vec2::new(32.0, 0.0)));
    world.insert(wall, Collider::aabb(Vec2::new(8.0, 32.0)));
    world.insert(wall, RigidBody::r#static());

    if let Some(time) = world.get_resource_mut::<Time>() {
        time.advance_frame(0.1);
    }
    physics_step(&mut world);

    // Soft solver (D-063): approach velocity dies immediately; the residual
    // overlap recovers at the bias rate over subsequent steps instead of one
    // MTV push, settling at ~linear_slop.
    if let Some(time) = world.get_resource_mut::<Time>() {
        time.advance_frame(1.0 / 60.0);
    }
    for _ in 0..120 {
        physics_step(&mut world);
    }

    let pos = world.get::<Position>(dynamic).unwrap();
    assert!(pos.0.x + 8.0 <= 32.0 - 8.0 + 0.5, "penetrated: {:?}", pos.0);
    let events = world.get_resource::<EventQueue<CollisionEvent>>().unwrap();
    assert!(!events.is_empty(), "expected at least one collision event");
}

#[test]
fn tilemap_collision_layer_blocks_dynamic_body() {
    let mut world = seed_world();

    let registry = world.get_resource_mut::<TilemapRegistry>().unwrap();
    registry.insert(
        "test".into(),
        TilemapData {
            tile_width: 16,
            tile_height: 16,
            width: 3,
            height: 1,
            tileset: vec!["solid".into()],
            object_layers: Vec::new(),
            terrain: TerrainProps::default(),
            layers: vec![TilemapLayer {
                name: "solid".into(),
                kind: LayerKind::Collision,
                tiles: vec![-1, -1, 0],
            }],
        },
    );

    let map_e = world.spawn();
    world.insert(map_e, TilemapInstance::new("test", Vec2::ZERO));

    let player = world.spawn();
    world.insert(player, Position(Vec2::new(8.0 + 7.0, 8.0)));
    world.insert(player, Velocity(Vec2::new(600.0, 0.0)));
    world.insert(player, Collider::aabb(Vec2::new(7.0, 7.0)));
    world.insert(player, RigidBody::dynamic());

    if let Some(time) = world.get_resource_mut::<Time>() {
        time.advance_frame(0.05);
    }
    // First step kills the approach; the soft bias then recovers the
    // residual overlap toward linear_slop over subsequent steps (D-063).
    for _ in 0..30 {
        physics_step(&mut world);
    }

    let pos = world.get::<Position>(player).unwrap();
    // Solid tile x=[32,48]; player center <= 25 plus recovering overlap.
    assert!(pos.0.x <= 25.0 + 1.0, "penetrated tile: {:?}", pos.0);
    let events = world.get_resource::<EventQueue<CollisionEvent>>().unwrap();
    assert!(events.iter_any_tile(), "expected a tile collision event");
}

#[test]
fn circle_against_static_aabb_pushes_out() {
    let mut world = seed_world();

    let circle = world.spawn();
    world.insert(circle, Position(Vec2::new(0.0, 0.0)));
    world.insert(circle, Velocity(Vec2::new(-200.0, 0.0)));
    world.insert(circle, Collider::circle(4.0));
    world.insert(circle, RigidBody::dynamic());

    let wall = world.spawn();
    world.insert(wall, Position(Vec2::new(-8.0, 0.0)));
    world.insert(wall, Collider::aabb(Vec2::new(4.0, 16.0)));
    world.insert(wall, RigidBody::r#static());

    // Soft solver: push-out is bias-rate-limited and rests at ~linear_slop
    // instead of resolving in one MTV step (D-063).
    for _ in 0..90 {
        physics_step(&mut world);
    }

    let pos = world.get::<Position>(circle).unwrap();
    assert!(pos.0.x >= -0.5, "penetrated wall: {:?}", pos.0);
    assert!(pos.0.x <= 1.0, "overshot push-out: {:?}", pos.0);
}

#[test]
fn fast_body_stops_at_wall_under_fixed_substeps() {
    // Speculative contacts (D-064): 2000 px/s at dt 1/30 travels ~16.7 px per
    // fixed substep — well past the 4 px half-extent the old heuristic keyed
    // on. The gap contact clamps arrival at touching (rest ~linear_slop).
    let mut world = seed_world();
    if let Some(time) = world.get_resource_mut::<Time>() {
        time.advance_frame(1.0 / 30.0);
    }
    let dynamic = world.spawn();
    world.insert(dynamic, Position(Vec2::new(0.0, 0.0)));
    world.insert(dynamic, Velocity(Vec2::new(2000.0, 0.0)));
    world.insert(dynamic, Collider::aabb(Vec2::new(4.0, 4.0)));
    world.insert(dynamic, RigidBody::dynamic());

    let wall = world.spawn();
    world.insert(wall, Position(Vec2::new(40.0, 0.0)));
    world.insert(wall, Collider::aabb(Vec2::new(4.0, 32.0)));
    world.insert(wall, RigidBody::r#static());

    physics_step(&mut world);

    let pos = world.get::<Position>(dynamic).unwrap();
    assert!(pos.0.x + 4.0 <= 40.0 - 4.0 + 0.5, "tunneled: {:?}", pos.0);
}

#[test]
fn inflated_broadphase_catches_resolution_slip_into_unpaired_wall() {
    // Regression: GS slip crosses cell boundary before re-pairing; half-cell margin catches it.
    let mut world = seed_world();
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.broadphase_cell_size = 16.0;
        cfg.substeps = 1;
    }

    // Wall x=[18,22], cell 1.
    let wall = world.spawn();
    world.insert(wall, Position(Vec2::new(20.0, 0.0)));
    world.insert(wall, Collider::aabb(Vec2::new(2.0, 8.0)));
    world.insert(wall, RigidBody::r#static());

    // Heavy shover travels 500/60 px in one capped substep.
    let shover = world.spawn();
    world.insert(shover, Position(Vec2::new(0.0, 0.0)));
    world.insert(shover, Velocity(Vec2::new(500.0, 0.0)));
    world.insert(shover, Collider::circle(4.0));
    world.insert(
        shover,
        RigidBody {
            kind: BodyKind::Dynamic,
            inv_mass: 0.1,
            restitution: 0.0,
            ..RigidBody::dynamic()
        },
    );

    // Target ball x=[6,14], cell 0.
    let ball = world.spawn();
    world.insert(ball, Position(Vec2::new(10.0, 0.0)));
    world.insert(ball, Velocity(Vec2::ZERO));
    world.insert(ball, Collider::circle(4.0));
    world.insert(ball, RigidBody::dynamic().with_restitution(0.0));

    if let Some(time) = world.get_resource_mut::<Time>() {
        time.advance_frame(1.0 / 60.0);
    }
    // The heavy shover squeezes the ball against the wall over many steps.
    // The soft solver tolerates a few px of transient overlap, but the ball
    // must never cross the wall centerline x=20 — past it, the narrow-phase
    // normal flips and ejects it out the far side.
    for step in 0..30 {
        physics_step(&mut world);
        let ball_pos = world.get::<Position>(ball).unwrap().0;
        assert!(
            ball_pos.x < 20.0,
            "ball slipped through wall at step {step}: {ball_pos:?}"
        );
    }
}

#[test]
fn speculative_contact_stops_extreme_bullet_in_one_substep() {
    // 4000 px/s at one 1/30 s substep travels ~133 px against an 8 px-thick
    // wall. The positive-gap contact (D-064) clamps arrival at touching and
    // the stored-approach restitution still reflects at e=0.5.
    let mut world = seed_world();
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.substeps = 1;
    }
    if let Some(time) = world.get_resource_mut::<Time>() {
        time.advance_frame(1.0 / 30.0);
    }

    let ball = world.spawn();
    world.insert(ball, Position(Vec2::new(0.0, 0.0)));
    world.insert(ball, Velocity(Vec2::new(4000.0, 0.0)));
    world.insert(ball, Collider::circle(4.0));
    world.insert(ball, RigidBody::dynamic().with_restitution(0.5));

    let wall = world.spawn();
    world.insert(wall, Position(Vec2::new(40.0, 0.0)));
    world.insert(wall, Collider::aabb(Vec2::new(4.0, 32.0)));
    world.insert(wall, RigidBody::r#static());

    physics_step(&mut world);

    let pos = world.get::<Position>(ball).unwrap();
    // Wall left face x=36; ball must not clear right face x=44.
    assert!(
        pos.0.x <= 36.0 + 0.5,
        "ball tunneled through wall despite speculative contact: {:?}",
        pos.0
    );
    let vel = world.get::<Velocity>(ball).unwrap().0;
    assert!(
        vel.x < 0.0,
        "velocity should reflect off wall under speculative restitution: {vel:?}"
    );
}

/// Diagonal shover rig: a massive body moving +x hits the origin target
/// through a 45-degree contact normal, injecting ~(15k, 15k) px/s the pair
/// admission never saw (the shover's own path stays clear of the downrange
/// static). Returns the launched target entity.
fn spawn_diagonal_shover_rig(world: &mut World) -> Entity {
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.substeps = 1;
    }

    let target = world.spawn();
    world.insert(target, Position(Vec2::new(0.0, 0.0)));
    world.insert(target, Velocity(Vec2::ZERO));
    world.insert(target, Collider::circle(4.0));
    world.insert(target, RigidBody::dynamic());

    // Center distance 9 at 45 degrees: 1 px gap, admitted speculatively.
    let shover = world.spawn();
    world.insert(shover, Position(Vec2::new(-6.364, -6.364)));
    world.insert(shover, Velocity(Vec2::new(30_000.0, 0.0)));
    world.insert(shover, Collider::circle(4.0));
    world.insert(shover, RigidBody::dynamic().with_mass(1_000.0));

    target
}

#[test]
fn sweep_net_catches_solver_injected_velocity_through_static_wall() {
    // The speculative pair admission sees pre-solve velocities; velocity
    // injected mid-substep by the solver sends the target through a slab it
    // was never paired with. The slab-sweep safety net must clamp it.
    let mut world = seed_world();
    let target = spawn_diagonal_shover_rig(&mut world);

    // Thin floor slab across the target's diagonal path (top face y=54),
    // outside the shover's horizontal travel band.
    let slab = world.spawn();
    world.insert(slab, Position(Vec2::new(250.0, 56.0)));
    world.insert(slab, Collider::aabb(Vec2::new(250.0, 2.0)));
    world.insert(slab, RigidBody::r#static());

    physics_step(&mut world);

    let pos = world.get::<Position>(target).unwrap();
    assert!(
        pos.0.y + 4.0 <= 54.0 + 0.5,
        "solver-injected velocity tunneled the static slab: {:?}",
        pos.0
    );
}

#[test]
fn sweep_net_covers_static_circles_via_bounding_square() {
    // Same solver-injected velocity spike, but the downrange static is a
    // circle: the safety net promotes it to its bounding square (D-064).
    let mut world = seed_world();
    let target = spawn_diagonal_shover_rig(&mut world);

    // Static circle centered on the diagonal path; bounding square [46,62]^2.
    let pillar = world.spawn();
    world.insert(pillar, Position(Vec2::new(54.0, 54.0)));
    world.insert(pillar, Collider::circle(8.0));
    world.insert(pillar, RigidBody::r#static());

    physics_step(&mut world);

    let pos = world.get::<Position>(target).unwrap();
    // Bounding-square near faces at 46; the target must stop at or before
    // them instead of passing through the pillar center.
    assert!(
        pos.0.x + 4.0 <= 46.0 + 0.5 || pos.0.y + 4.0 <= 46.0 + 0.5,
        "solver-injected velocity tunneled the static circle: {:?}",
        pos.0
    );
}

#[test]
fn sweep_net_lets_a_fast_body_slide_along_a_floor_it_touches() {
    // A body faster than its smallest half extent a substep, launched along
    // a floor it rests on at exactly 0 px: the net's sweep starts touching
    // the floor, which is no hit, as an overlapping start is none, so the
    // body slides instead of being held where it started. A static box and
    // a tile row, a box and two circles, gravity 900 and 3,600, steps of
    // 1/60 and 1/30 s.
    for tiles in [false, true] {
        for collider in [
            Collider::aabb(Vec2::splat(4.0)),
            Collider::circle(4.0),
            Collider::circle(10.0),
        ] {
            for gravity in [900.0, 3_600.0] {
                for (speed, dt) in [
                    (1_200.0, 1.0 / 60.0),
                    (3_000.0, 1.0 / 60.0),
                    (600.0, 1.0 / 30.0),
                ] {
                    let mut world = seed_world();
                    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, gravity);
                    world.resource_mut::<Time>().advance_frame(dt);
                    if tiles {
                        let floor = vec![vec![0; 64]];
                        spawn_map(&mut world, "floor", Vec2::new(-512.0, 90.0), 64, floor);
                    } else {
                        let floor = Collider::aabb(Vec2::new(600.0, 10.0));
                        spawn_static(&mut world, floor, Vec2::new(0.0, 100.0));
                    }
                    let start = Vec2::new(-400.0, 90.0 - collider.shape.half_extents().y);
                    let launch = Vec2::new(speed, 0.0);
                    let body =
                        spawn_body(&mut world, RigidBody::dynamic(), collider, start, launch);
                    for _ in 0..30 {
                        physics_step(&mut world);
                        drain_events(&mut world);
                    }
                    let slid = world.get::<Position>(body).unwrap().0.x - start.x;
                    let expected = speed * dt * 30.0;
                    assert!(
                        slid > 0.9 * expected,
                        "{collider:?} on {} at {speed} px/s, dt {dt}, gravity {gravity}: \
                         slid {slid} of {expected} px",
                        if tiles { "tiles" } else { "a static box" }
                    );
                }
            }
        }
    }
}

#[test]
fn sweep_net_lets_a_fast_body_slide_along_a_face_it_lands_on() {
    // A frictionless box faster than its smallest half extent a substep,
    // let go 4 px over a floor while moving along it, or 4 px over the
    // 45° ramp of `a_box_slides_down_a_frictionless_slope` while falling:
    // the net's clamp at landing leaves it a hair over the face, where the
    // next substep's clamp undoes its whole move, so it would hold there
    // with its velocity and never sleep. It slides on instead.
    let mut frozen = Vec::new();
    let mut runs = 0;
    for tiles in [false, true] {
        for gravity in [900.0, 3_600.0] {
            for dt in [1.0 / 60.0, 1.0 / 30.0] {
                for (half, speed) in [(Vec2::splat(2.0), 500.0), (Vec2::splat(4.0), 1_000.0)] {
                    let mut world = seed_world();
                    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, gravity);
                    world.resource_mut::<Time>().advance_frame(dt);
                    if tiles {
                        let floor = vec![vec![0; 1_024]];
                        spawn_map(&mut world, "floor", Vec2::new(-512.0, 100.0), 1_024, floor);
                    } else {
                        let floor = Collider::aabb(Vec2::new(8_000.0, 10.0));
                        spawn_static(&mut world, floor, Vec2::new(0.0, 110.0));
                    }
                    let start = Vec2::new(0.0, 100.0 - half.y - 4.0);
                    let launch = Vec2::new(speed, 0.0);
                    let body = spawn_body(
                        &mut world,
                        RigidBody::dynamic(),
                        Collider::aabb(half),
                        start,
                        launch,
                    );
                    let steps = (1.0 / dt).round() as usize;
                    let mut half_way = 0.0;
                    for step in 1..=steps {
                        physics_step(&mut world);
                        drain_events(&mut world);
                        if step == steps / 2 {
                            half_way = world.get::<Position>(body).unwrap().0.x;
                        }
                    }
                    runs += 1;
                    let at = world.get::<Position>(body).unwrap().0;
                    if at.x - half_way < 0.4 * speed {
                        frozen.push(format!(
                            "{} g {gravity} dt {dt:.4} half {half} at {speed} px/s: x {half_way} \
                             at 0.5 s, {} at 1 s, velocity {}, {} px over the face",
                            if tiles { "tiles" } else { "static box" },
                            at.x,
                            world.get::<Velocity>(body).unwrap().0,
                            100.0 - (at.y + half.y),
                        ));
                    }
                }
            }
        }
    }
    let rows: Vec<String> = (0..12)
        .map(|row| {
            (0..12)
                .map(|col| match (col + row).cmp(&11) {
                    std::cmp::Ordering::Equal => 'a',
                    std::cmp::Ordering::Greater => '#',
                    std::cmp::Ordering::Less => '.',
                })
                .collect()
        })
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    for gravity in [900.0, 3_600.0] {
        for half in [Vec2::new(4.0, 1.0), Vec2::splat(4.0)] {
            let mut world = one_way_world(slope_map(&rows));
            world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, gravity);
            let start = Vec2::new(150.0, 192.0 - (150.0 + half.x) - half.y - 4.0);
            let launch = Vec2::new(0.0, 1_600.0);
            let body = spawn_body(
                &mut world,
                RigidBody::dynamic(),
                Collider::aabb(half),
                start,
                launch,
            );
            let mut at20 = Vec2::ZERO;
            for step in 1..=40 {
                physics_step(&mut world);
                drain_events(&mut world);
                if step == 20 {
                    at20 = world.get::<Position>(body).unwrap().0;
                }
            }
            runs += 1;
            let at = world.get::<Position>(body).unwrap().0;
            // Still sliding between steps 20 and 40, or off the ramp's foot.
            if at.distance(at20) < 4.0 && at.x > 8.0 {
                frozen.push(format!(
                    "ramp g {gravity} half {half} at 1600 px/s: {at20} after 20 steps, {at} after \
                     40, velocity {}",
                    world.get::<Velocity>(body).unwrap().0,
                ));
            }
        }
    }
    assert!(
        frozen.is_empty(),
        "{} of {runs} runs froze on the face:\n{}",
        frozen.len(),
        frozen.join("\n")
    );
}

#[test]
fn sweep_net_restages_statics_when_the_proxy_set_changes() {
    // The sweep grid is staged per frame (D-080). After a static despawns and
    // two spawn, proxy indices shift: the old slab must stop clamping and the
    // new one must clamp.
    let mut world = seed_world();
    world.get_resource_mut::<PhysicsConfig>().unwrap().substeps = 1;
    // Three stray bullets sweep first every frame, so the statics-only grid
    // is staged before the target's query.
    for i in 0..3 {
        let bullet = world.spawn();
        world.insert(bullet, Position(Vec2::new(i as f32 * 100.0, -2_000.0)));
        world.insert(bullet, Velocity(Vec2::new(30_000.0, 0.0)));
        world.insert(bullet, Collider::circle(4.0));
        world.insert(bullet, RigidBody::dynamic());
    }
    let target = world.spawn();
    world.insert(target, Position(Vec2::ZERO));
    world.insert(target, Velocity(Vec2::ZERO));
    world.insert(target, Collider::circle(4.0));
    world.insert(target, RigidBody::dynamic());
    let shover = world.spawn();
    world.insert(shover, Position(Vec2::ZERO));
    world.insert(shover, Velocity(Vec2::ZERO));
    world.insert(shover, Collider::circle(4.0));
    world.insert(shover, RigidBody::dynamic().with_mass(1_000.0));
    // Same geometry as `spawn_diagonal_shover_rig`, re-armed every frame.
    let arm = |world: &mut World| {
        world.get_mut::<Position>(target).unwrap().0 = Vec2::ZERO;
        world.get_mut::<Velocity>(target).unwrap().0 = Vec2::ZERO;
        world.get_mut::<Position>(shover).unwrap().0 = Vec2::new(-6.364, -6.364);
        world.get_mut::<Velocity>(shover).unwrap().0 = Vec2::new(30_000.0, 0.0);
    };
    let spawn_static = |world: &mut World, center: Vec2, half: Vec2| {
        let e = world.spawn();
        world.insert(e, Position(center));
        world.insert(e, Collider::aabb(half));
        world.insert(e, RigidBody::r#static());
        e
    };

    let staged = |world: &World| {
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        buffers.static_grid.staged
    };

    let near = spawn_static(&mut world, Vec2::new(250.0, 56.0), Vec2::new(250.0, 2.0));
    arm(&mut world);
    physics_step(&mut world);
    assert!(staged(&world), "frame 1 never used the statics-only grid");
    let y = world.get::<Position>(target).unwrap().0.y;
    assert!(y + 4.0 <= 54.5, "near slab did not clamp: y={y}");

    world.despawn(near);
    spawn_static(&mut world, Vec2::splat(-5_000.0), Vec2::splat(4.0));
    spawn_static(&mut world, Vec2::new(250.0, 156.0), Vec2::new(250.0, 2.0));
    arm(&mut world);
    physics_step(&mut world);
    assert!(staged(&world), "frame 2 never used the statics-only grid");
    let y = world.get::<Position>(target).unwrap().0.y;
    assert!(y + 4.0 > 60.0, "despawned slab still clamps: y={y}");
    assert!(y + 4.0 <= 154.5, "new slab did not clamp: y={y}");
}

#[test]
fn sweep_rents_the_pair_grid_until_queries_reach_the_static_count() {
    // D-080's rent-or-buy rule: with three statics, a frame's first three
    // sweep queries go to the pair grid and the fourth stages the
    // statics-only grid. A frame with fewer queries never stages it.
    let mut world = seed_world();
    world.get_resource_mut::<PhysicsConfig>().unwrap().substeps = 1;
    for i in 0..3 {
        let wall = world.spawn();
        world.insert(wall, Position(Vec2::new(-1_000.0, i as f32 * 100.0)));
        world.insert(wall, Collider::aabb(Vec2::splat(4.0)));
        world.insert(wall, RigidBody::r#static());
    }
    let spawn_bullet = |world: &mut World, y: f32| {
        let bullet = world.spawn();
        world.insert(bullet, Position(Vec2::new(0.0, y)));
        world.insert(bullet, Velocity(Vec2::new(30_000.0, 0.0)));
        world.insert(bullet, Collider::circle(4.0));
        world.insert(bullet, RigidBody::dynamic());
    };
    let sweep_state = |world: &World| {
        let sweep = &world.get_resource::<PhysicsBuffers>().unwrap().static_grid;
        (sweep.statics, sweep.pair_queries, sweep.staged)
    };

    spawn_bullet(&mut world, 0.0);
    spawn_bullet(&mut world, 100.0);
    physics_step(&mut world);
    assert_eq!(sweep_state(&world), (3, 2, false));

    spawn_bullet(&mut world, 200.0);
    spawn_bullet(&mut world, 300.0);
    physics_step(&mut world);
    assert_eq!(sweep_state(&world), (3, 3, true));
}

#[test]
fn sweep_grid_returns_the_pair_grids_statics_in_order() {
    // D-080: for any query the statics-only grid returns the static
    // candidates the pair grid returns, in the same order, so the sweep's
    // first hit cannot change. Covers tiles, body-less colliders, sleepers
    // (staged in the pair grid, never a sweep target) and three cell sizes.
    use crate::Pcg32;

    for (seed, cell) in [8.0, 16.0, 32.0].into_iter().enumerate() {
        let mut rng = Pcg32::seeded(0xD080 + seed as u64);
        let mut world = seed_world();
        world
            .get_resource_mut::<PhysicsConfig>()
            .unwrap()
            .broadphase_cell_size = cell;
        world.get_resource_mut::<TilemapRegistry>().unwrap().insert(
            "tiles".into(),
            TilemapData {
                tile_width: 16,
                tile_height: 16,
                width: 12,
                height: 2,
                tileset: vec!["solid".into()],
                object_layers: Vec::new(),
                terrain: TerrainProps::default(),
                layers: vec![TilemapLayer {
                    name: "collision".into(),
                    kind: LayerKind::Collision,
                    tiles: (0..24).map(|i| if i % 5 == 0 { -1 } else { 0 }).collect(),
                }],
            },
        );
        let map = world.spawn();
        world.insert(map, TilemapInstance::new("tiles", Vec2::new(-96.0, 40.0)));
        for i in 0..60 {
            let e = world.spawn();
            world.insert(
                e,
                Position(Vec2::new(
                    rng.next_range(-120.0, 120.0),
                    rng.next_range(-80.0, 80.0),
                )),
            );
            world.insert(
                e,
                if i % 2 == 0 {
                    Collider::aabb(Vec2::new(
                        rng.next_range(1.0, 30.0),
                        rng.next_range(1.0, 30.0),
                    ))
                } else {
                    Collider::circle(rng.next_range(1.0, 20.0))
                },
            );
            match i % 3 {
                0 => world.insert(e, RigidBody::r#static()),
                1 => {
                    world.insert(
                        e,
                        Velocity(rng.next_unit_vec2() * rng.next_range(0.0, 400.0)),
                    );
                    world.insert(e, RigidBody::dynamic());
                }
                _ => {}
            }
        }
        let config = *world.get_resource::<PhysicsConfig>().unwrap();
        let mut buffers = PhysicsBuffers::default();
        gather_proxies(
            &world,
            &mut buffers.proxies,
            &mut buffers.layers,
            &mut buffers.sensors,
            &mut buffers.tile_ids,
            &mut buffers.tiles,
            &mut buffers.extra,
        );
        buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
        for proxy in buffers.proxies.iter_mut().step_by(4) {
            proxy.sleeping = proxy.is_dynamic;
        }
        build_pairs(&config, 1.0 / 240.0, 1.0 / 60.0, &mut buffers);
        buffers.static_grid.stage(&config, &buffers.proxies);

        let mut from_pair_grid = Vec::new();
        let mut from_static_grid = Vec::new();
        let mut returned = 0;
        for _ in 0..200 {
            let probe = Aabb::new(
                Vec2::new(rng.next_range(-140.0, 140.0), rng.next_range(-100.0, 100.0)),
                Vec2::new(rng.next_range(0.0, 40.0), rng.next_range(0.0, 40.0)),
            );
            buffers.grid.query(&probe, None, &mut from_pair_grid);
            from_pair_grid.retain(|&id| !buffers.proxies[id as usize].is_dynamic);
            // The statics-only grid is a distinct one, walked as the sweep
            // walks it.
            from_static_grid.clear();
            buffers.static_grid.grid.prepare();
            buffers
                .static_grid
                .grid
                .for_each_distinct_run_in(&probe, 0, |mut run| {
                    run.each(None, |id| from_static_grid.push(id));
                });
            assert_eq!(from_static_grid, from_pair_grid, "cell {cell}, {probe:?}");
            returned += from_static_grid.len();
        }
        assert!(returned > 400, "probes met too few statics: {returned}");
    }
}

#[test]
fn speculative_gap_contact_emits_no_event_until_touch() {
    // Event gate (D-064): a positive-gap speculative contact enters the
    // solver but must not emit a CollisionEvent until actually penetrating.
    let mut world = seed_world();

    // 240 px/s = 1 px per default substep; start 3.5 px from touching so the
    // whole first frame stays separated while the last substeps admit the
    // gap contact.
    let ball = world.spawn();
    world.insert(ball, Position(Vec2::new(32.5, 0.0)));
    world.insert(ball, Velocity(Vec2::new(240.0, 0.0)));
    world.insert(ball, Collider::circle(4.0));
    world.insert(ball, RigidBody::dynamic());

    let wall = world.spawn();
    world.insert(wall, Position(Vec2::new(44.0, 0.0)));
    world.insert(wall, Collider::aabb(Vec2::new(4.0, 32.0)));
    world.insert(wall, RigidBody::r#static());

    physics_step(&mut world);
    {
        let events = world.get_resource::<EventQueue<CollisionEvent>>().unwrap();
        assert!(
            !events.iter_current().any(|e| e.a == ball),
            "speculative gap contact emitted an event before touch"
        );
    }
    world
        .get_resource_mut::<EventQueue<CollisionEvent>>()
        .unwrap()
        .flush();

    physics_step(&mut world);
    let events = world.get_resource::<EventQueue<CollisionEvent>>().unwrap();
    assert!(
        events
            .iter_current()
            .any(|e| e.a == ball && e.penetration > 0.0),
        "touching contact must emit with positive penetration"
    );
}

#[test]
fn zero_restitution_body_does_not_bounce_off_multi_tile_floor() {
    // Regression: multi-tile contact must not sum duplicate impulses.
    let mut world = seed_world();
    world.get_resource_mut::<TilemapRegistry>().unwrap().insert(
        "floor".into(),
        TilemapData {
            tile_width: 16,
            tile_height: 16,
            width: 4,
            height: 1,
            tileset: vec!["solid".into()],
            object_layers: Vec::new(),
            terrain: TerrainProps::default(),
            layers: vec![TilemapLayer {
                name: "collision".into(),
                kind: LayerKind::Collision,
                tiles: vec![0, 0, 0, 0],
            }],
        },
    );
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("floor", Vec2::new(0.0, 16.0)));

    let player = world.spawn();
    world.insert(player, Position(Vec2::new(16.0, 9.0)));
    world.insert(player, Velocity(Vec2::new(0.0, 50.0)));
    world.insert(player, Collider::aabb(Vec2::new(6.0, 7.0)));
    world.insert(player, RigidBody::dynamic().with_restitution(0.0));

    // Contacts are measured pre-solve, so the impact lands on step 2; run a
    // few steps so the multi-tile contact actually resolves.
    for _ in 0..3 {
        physics_step(&mut world);
        let vel = world.get::<Velocity>(player).unwrap().0;
        assert!(
            vel.y >= -1e-3,
            "zero-restitution body bounced upward off flat floor: {vel:?}"
        );
    }
}

#[test]
fn bouncy_ball_does_not_double_impulse_on_multi_tile_seam() {
    // Regression: restitution applies once across tile seam contacts.
    let mut world = seed_world();
    world.get_resource_mut::<TilemapRegistry>().unwrap().insert(
        "floor".into(),
        TilemapData {
            tile_width: 16,
            tile_height: 16,
            width: 4,
            height: 1,
            tileset: vec!["solid".into()],
            object_layers: Vec::new(),
            terrain: TerrainProps::default(),
            layers: vec![TilemapLayer {
                name: "collision".into(),
                kind: LayerKind::Collision,
                tiles: vec![0, 0, 0, 0],
            }],
        },
    );
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("floor", Vec2::new(0.0, 16.0)));

    let ball = world.spawn();
    world.insert(ball, Position(Vec2::new(16.0, 9.0)));
    world.insert(ball, Velocity(Vec2::new(0.0, 50.0)));
    world.insert(ball, Collider::aabb(Vec2::new(6.0, 6.0)));
    world.insert(ball, RigidBody::dynamic().with_restitution(0.85));

    // Contacts are measured pre-solve, so the impact lands on step 2.
    for _ in 0..3 {
        physics_step(&mut world);
    }

    let vel = world.get::<Velocity>(ball).unwrap().0;
    // Bound catches old 2x-3x seam amplification.
    assert!(
        vel.y > -60.0,
        "ball impulse was doubled — rebounded too fast: {vel:?}"
    );
    // The restitution pass must still fire once: stored approach ~-50 px/s
    // at e=0.85 rebounds near -42 px/s.
    assert!(
        vel.y < -20.0,
        "restitution was lost across the tile seam: {vel:?}"
    );
}

#[test]
fn stack_of_dynamic_bodies_does_not_tunnel_static_floor() {
    // Regression: multi-iteration GS propagates stack pressure to floor contacts.
    let mut world = seed_world();
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.gravity = Vec2::new(0.0, 900.0);
    }

    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(64.0, 108.0)));
    world.insert(floor, Collider::aabb(Vec2::new(64.0, 8.0)));
    world.insert(floor, RigidBody::r#static());

    // Pre-separated stack above floor.
    const BALLS: u32 = 4;
    const RADIUS: f32 = 4.0;
    let mut ball_entities = Vec::new();
    for i in 0..BALLS {
        let e = world.spawn();
        let y = 100.0 - 8.0 - RADIUS - (i as f32) * (RADIUS * 2.0 + 0.5);
        world.insert(e, Position(Vec2::new(64.0, y)));
        world.insert(e, Velocity(Vec2::ZERO));
        world.insert(e, Collider::circle(RADIUS));
        world.insert(e, RigidBody::dynamic().with_restitution(0.3));
        ball_entities.push(e);
    }

    for _ in 0..120 {
        physics_step(&mut world);
        world
            .get_resource_mut::<EventQueue<CollisionEvent>>()
            .unwrap()
            .flush();
    }

    // Floor top y=100; ball top <= 100 plus rest tolerance. The soft solver
    // rests at linear_slop plus a small load-dependent sink for the bottom
    // of a column (D-063); step 3's fixed substeps lift the hertz cap and
    // tighten this again.
    let floor_top = 100.0;
    for (i, &ball) in ball_entities.iter().enumerate() {
        let pos = world.get::<Position>(ball).unwrap().0;
        assert!(
            pos.y + RADIUS <= floor_top + 1.0,
            "ball {i} clipped through floor: y={} (top={})",
            pos.y,
            pos.y + RADIUS
        );
    }
}

#[test]
fn pile_of_balls_does_not_escape_bottom_right_corner() {
    // Regression: pile pressure at L-corner seam must not escape tilemap.
    let mut world = seed_world();
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.gravity = Vec2::new(0.0, 900.0);
        cfg.broadphase_cell_size = 16.0;
    }

    const W: u32 = 48;
    const H: u32 = 18;
    let mut tiles = vec![-1i32; (W * H) as usize];
    for row in 0..H {
        for col in 0..W {
            let solid = col == 0 || col == W - 1 || row == H - 2 || row == H - 1;
            if solid {
                tiles[(row * W + col) as usize] = 0;
            }
        }
    }
    world.get_resource_mut::<TilemapRegistry>().unwrap().insert(
        "level".into(),
        TilemapData {
            tile_width: 16,
            tile_height: 16,
            width: W,
            height: H,
            tileset: vec!["solid".into()],
            object_layers: Vec::new(),
            terrain: TerrainProps::default(),
            layers: vec![TilemapLayer {
                name: "collision".into(),
                kind: LayerKind::Collision,
                tiles,
            }],
        },
    );
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("level", Vec2::ZERO));

    // Dense pile above bottom-right inside corner.
    const RADIUS: f32 = 6.0;
    const COLS: u32 = 6;
    const ROWS: u32 = 8;
    let wall_inner_x = (W - 1) as f32 * 16.0;
    let floor_top_y = (H - 2) as f32 * 16.0;
    let mut ball_entities = Vec::new();
    for row in 0..ROWS {
        for col in 0..COLS {
            let x = wall_inner_x - RADIUS - (col as f32) * (RADIUS * 2.0 + 0.25);
            let y = floor_top_y - RADIUS - (row as f32) * (RADIUS * 2.0 + 0.25);
            let e = world.spawn();
            world.insert(e, Position(Vec2::new(x, y)));
            world.insert(e, Velocity(Vec2::ZERO));
            world.insert(e, Collider::circle(RADIUS));
            world.insert(e, RigidBody::dynamic().with_restitution(0.85));
            ball_entities.push(e);
        }
    }

    for _ in 0..240 {
        physics_step(&mut world);
        world
            .get_resource_mut::<EventQueue<CollisionEvent>>()
            .unwrap()
            .flush();
    }

    for (i, &ball) in ball_entities.iter().enumerate() {
        let pos = world.get::<Position>(ball).unwrap().0;
        assert!(
            pos.x <= wall_inner_x + 0.5,
            "ball {i} escaped past right wall (x = {}, wall = {}), full pos {:?}",
            pos.x,
            wall_inner_x,
            pos,
        );
        assert!(
            pos.y <= floor_top_y + 0.5,
            "ball {i} escaped below floor (y = {}, floor = {})",
            pos.y,
            floor_top_y,
        );
    }
}

#[test]
fn settled_bodies_calm_below_jitter_floor() {
    // D-063: warm-started accumulated impulses + soft bias + the inelastic
    // restitution threshold must collapse the old solver's jitter floor
    // (~97 px/s at pile scale) to near-zero rest speeds — the prerequisite
    // for the sleep criterion (D-065).
    let mut world = seed_world();
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.gravity = Vec2::new(0.0, 900.0);
        // Sleeping would zero velocities and mask the raw jitter floor this
        // test pins (D-063); measure with it disabled.
        cfg.sleep_threshold = 0.0;
    }

    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(0.0, 110.0)));
    world.insert(floor, Collider::aabb(Vec2::new(64.0, 8.0)));
    world.insert(floor, RigidBody::r#static());

    // Small column: floor top y=102, balls stacked with slim gaps.
    const RADIUS: f32 = 6.0;
    let mut balls = Vec::new();
    for i in 0..3 {
        let e = world.spawn();
        let y = 102.0 - RADIUS - (i as f32) * (RADIUS * 2.0 + 0.5);
        world.insert(e, Position(Vec2::new(0.0, y)));
        world.insert(e, Velocity(Vec2::ZERO));
        world.insert(e, Collider::circle(RADIUS));
        world.insert(e, RigidBody::dynamic().with_restitution(0.1));
        balls.push(e);
    }

    for _ in 0..180 {
        physics_step(&mut world);
        world
            .get_resource_mut::<EventQueue<CollisionEvent>>()
            .unwrap()
            .flush();
    }

    for (i, &ball) in balls.iter().enumerate() {
        let speed = world.get::<Velocity>(ball).unwrap().0.length();
        assert!(
            speed < 2.0,
            "ball {i} still jitters after settling: {speed} px/s"
        );
    }
}

#[test]
fn resting_contact_emits_until_asleep_and_resumes_on_wake() {
    // Event semantics (D-065, Box2D precedent): a resting contact keeps
    // emitting an event every step *while awake* (pre-solve contact set,
    // D-063 unchanged), goes silent once its island sleeps (sleeping bodies
    // never enter the narrow phase), and resumes emitting when woken.
    let mut world = seed_world();
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.gravity = Vec2::new(0.0, 900.0);
    }

    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(0.0, 20.0)));
    world.insert(floor, Collider::aabb(Vec2::new(64.0, 8.0)));
    world.insert(floor, RigidBody::r#static());

    let ball = world.spawn();
    world.insert(ball, Position(Vec2::new(0.0, 9.0)));
    world.insert(ball, Velocity(Vec2::ZERO));
    world.insert(ball, Collider::circle(4.0));
    world.insert(ball, RigidBody::dynamic());

    // Land; rest penetration stays ~linear_slop, keeping the contact alive.
    for _ in 0..10 {
        physics_step(&mut world);
        world
            .get_resource_mut::<EventQueue<CollisionEvent>>()
            .unwrap()
            .flush();
    }

    // Awake resting contact: emits every step (still inside the 0.5 s
    // sleep window).
    for step in 0..5 {
        physics_step(&mut world);
        {
            let events = world.get_resource::<EventQueue<CollisionEvent>>().unwrap();
            assert!(
                events
                    .iter_current()
                    .any(|e| e.a == ball && e.penetration > 0.0),
                "awake resting contact stopped emitting events at step {step}"
            );
        }
        world
            .get_resource_mut::<EventQueue<CollisionEvent>>()
            .unwrap()
            .flush();
    }

    // Past time_to_sleep: the island sleeps and emission stops.
    for _ in 0..60 {
        physics_step(&mut world);
        world
            .get_resource_mut::<EventQueue<CollisionEvent>>()
            .unwrap()
            .flush();
    }
    assert!(
        world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .is_sleeping(ball),
        "resting ball never fell asleep"
    );
    for step in 0..5 {
        physics_step(&mut world);
        {
            let events = world.get_resource::<EventQueue<CollisionEvent>>().unwrap();
            assert!(
                !events.iter_current().any(|e| e.a == ball),
                "sleeping resting contact emitted an event at step {step}"
            );
        }
        world
            .get_resource_mut::<EventQueue<CollisionEvent>>()
            .unwrap()
            .flush();
    }

    // Waking resumes emission on the next step.
    wake(&mut world, ball);
    physics_step(&mut world);
    let events = world.get_resource::<EventQueue<CollisionEvent>>().unwrap();
    assert!(
        events
            .iter_current()
            .any(|e| e.a == ball && e.penetration > 0.0),
        "woken resting contact did not resume emitting events"
    );
}

/// Spawn the shared sleep rig: static floor (top y=102) with a two-ball
/// column resting on it; settles and sleeps well within 150 steps.
fn spawn_sleeping_stack(world: &mut World) -> (Entity, Entity) {
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.gravity = Vec2::new(0.0, 900.0);
    }

    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(0.0, 110.0)));
    world.insert(floor, Collider::aabb(Vec2::new(64.0, 8.0)));
    world.insert(floor, RigidBody::r#static());

    const RADIUS: f32 = 6.0;
    let mut balls = Vec::with_capacity(2);
    for i in 0..2 {
        let e = world.spawn();
        let y = 102.0 - RADIUS - (i as f32) * (RADIUS * 2.0 + 0.5);
        world.insert(e, Position(Vec2::new(0.0, y)));
        world.insert(e, Velocity(Vec2::ZERO));
        world.insert(e, Collider::circle(RADIUS));
        world.insert(e, RigidBody::dynamic().with_restitution(0.1));
        balls.push(e);
    }
    (balls[0], balls[1])
}

fn settle_to_sleep(world: &mut World, entities: &[Entity]) {
    for _ in 0..150 {
        physics_step(world);
        world
            .get_resource_mut::<EventQueue<CollisionEvent>>()
            .unwrap()
            .flush();
    }
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    for (i, &e) in entities.iter().enumerate() {
        assert!(buffers.is_sleeping(e), "body {i} never fell asleep");
    }
}

#[test]
fn settled_island_sleeps_and_freezes() {
    // D-065: a settled island sleeps (velocities zeroed) and its members are
    // bit-frozen — no integration, narrow phase, or writeback touches them.
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    settle_to_sleep(&mut world, &[bottom, top]);

    for &e in &[bottom, top] {
        assert_eq!(
            world.get::<Velocity>(e).unwrap().0,
            Vec2::ZERO,
            "sleeping body kept a nonzero velocity"
        );
    }
    let frozen: Vec<Vec2> = [bottom, top]
        .iter()
        .map(|&e| world.get::<Position>(e).unwrap().0)
        .collect();
    for _ in 0..30 {
        physics_step(&mut world);
    }
    for (i, &e) in [bottom, top].iter().enumerate() {
        assert_eq!(
            world.get::<Position>(e).unwrap().0,
            frozen[i],
            "sleeping body {i} moved"
        );
    }
}

#[test]
fn bullet_wakes_sleeping_body_through_speculative_gap() {
    // D-065 wake path: a fast body approaching a sleeper is admitted as a
    // speculative gap contact and wakes it before touch resolves — the
    // sleeper must not be tunneled through while frozen.
    let mut world = seed_world();

    let target = world.spawn();
    world.insert(target, Position(Vec2::new(200.0, 0.0)));
    world.insert(target, Velocity(Vec2::ZERO));
    world.insert(target, Collider::circle(4.0));
    world.insert(target, RigidBody::dynamic());

    for _ in 0..40 {
        physics_step(&mut world);
    }
    assert!(
        world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .is_sleeping(target),
        "idle zero-gravity body never slept"
    );

    let bullet = world.spawn();
    world.insert(bullet, Position(Vec2::new(0.0, 0.0)));
    world.insert(bullet, Velocity(Vec2::new(3_000.0, 0.0)));
    world.insert(bullet, Collider::circle(4.0));
    world.insert(bullet, RigidBody::dynamic());

    for _ in 0..6 {
        physics_step(&mut world);
    }

    assert!(
        !world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .is_sleeping(target),
        "bullet impact did not wake the sleeping target"
    );
    let target_vel = world.get::<Velocity>(target).unwrap().0;
    assert!(
        target_vel.x > 0.0,
        "no momentum transferred to woken target: {target_vel:?}"
    );
    let bullet_x = world.get::<Position>(bullet).unwrap().0.x;
    let target_x = world.get::<Position>(target).unwrap().0.x;
    assert!(
        bullet_x < target_x,
        "bullet passed through the sleeping target: bullet {bullet_x}, target {target_x}"
    );
}

#[test]
fn external_velocity_write_wakes_island() {
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    settle_to_sleep(&mut world, &[bottom, top]);

    world.get_mut::<Velocity>(top).unwrap().0 = Vec2::new(0.0, -300.0);
    physics_step(&mut world);

    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert!(!buffers.is_sleeping(top), "written body stayed asleep");
    assert!(
        !buffers.is_sleeping(bottom),
        "island member of written body stayed asleep"
    );
    assert!(
        world.get::<Position>(top).unwrap().0.y < 102.0 - 6.0 - 6.5,
        "woken body did not integrate its written velocity"
    );
}

#[test]
fn external_position_write_wakes_island() {
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    settle_to_sleep(&mut world, &[bottom, top]);

    // Teleport the top ball into free air above the floor.
    world.get_mut::<Position>(top).unwrap().0 = Vec2::new(200.0, 0.0);
    physics_step(&mut world);

    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert!(!buffers.is_sleeping(top), "teleported body stayed asleep");
    assert!(
        !buffers.is_sleeping(bottom),
        "island member of teleported body stayed asleep"
    );
    for _ in 0..5 {
        physics_step(&mut world);
    }
    assert!(
        world.get::<Velocity>(top).unwrap().0.y > 0.0,
        "teleported body is not falling under gravity"
    );
}

#[test]
fn despawn_in_sleeping_island_wakes_the_rest() {
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    settle_to_sleep(&mut world, &[bottom, top]);

    let top_y = world.get::<Position>(top).unwrap().0.y;
    world.despawn(bottom);
    for _ in 0..20 {
        physics_step(&mut world);
    }

    assert!(
        !world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .is_sleeping(top),
        "island survivor stayed asleep after member despawn"
    );
    assert!(
        world.get::<Position>(top).unwrap().0.y > top_y + 5.0,
        "unsupported body did not fall after its support despawned"
    );
}

#[test]
fn wake_api_wakes_whole_island_and_it_can_resleep() {
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    settle_to_sleep(&mut world, &[bottom, top]);

    wake(&mut world, top);
    {
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        assert!(!buffers.is_sleeping(top), "wake() left the target asleep");
        assert!(
            !buffers.is_sleeping(bottom),
            "wake() did not wake the rest of the island"
        );
    }

    // Undisturbed, the island sleeps again after time_to_sleep.
    for _ in 0..40 {
        physics_step(&mut world);
        world
            .get_resource_mut::<EventQueue<CollisionEvent>>()
            .unwrap()
            .flush();
    }
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert!(
        buffers.is_sleeping(top) && buffers.is_sleeping(bottom),
        "woken island never re-slept"
    );
}

#[test]
fn late_sleeper_adopts_supporting_island_for_despawn_wake() {
    // D-065 tag adoption: a body that settles on an already sleeping island
    // joins that island's tag, so an island wake (despawn deep below) also
    // lifts it — otherwise it would float frozen in the air.
    let mut world = seed_world();
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.gravity = Vec2::new(0.0, 900.0);
    }

    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(0.0, 110.0)));
    world.insert(floor, Collider::aabb(Vec2::new(64.0, 8.0)));
    world.insert(floor, RigidBody::r#static());

    const RADIUS: f32 = 6.0;
    let base = world.spawn();
    world.insert(base, Position(Vec2::new(0.0, 102.0 - RADIUS)));
    world.insert(base, Velocity(Vec2::ZERO));
    world.insert(base, Collider::circle(RADIUS));
    world.insert(base, RigidBody::dynamic());
    for _ in 0..60 {
        physics_step(&mut world);
    }
    assert!(
        world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .is_sleeping(base),
        "base ball never slept"
    );

    // Lower a second ball gently onto the sleeper: the approach speed stays
    // under the wake tolerance, so the base stays asleep while the newcomer
    // settles on it and sleeps as a later island.
    let base_top = world.get::<Position>(base).unwrap().0.y - RADIUS;
    let rider = world.spawn();
    world.insert(rider, Position(Vec2::new(0.0, base_top - RADIUS - 0.3)));
    world.insert(rider, Velocity(Vec2::ZERO));
    world.insert(rider, Collider::circle(RADIUS));
    world.insert(rider, RigidBody::dynamic());
    for _ in 0..60 {
        physics_step(&mut world);
    }
    {
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        assert!(buffers.is_sleeping(base), "gentle rider woke the base");
        assert!(buffers.is_sleeping(rider), "rider never slept");
    }

    let rider_y = world.get::<Position>(rider).unwrap().0.y;
    world.despawn(base);
    for _ in 0..20 {
        physics_step(&mut world);
    }
    assert!(
        world.get::<Position>(rider).unwrap().0.y > rider_y + 5.0,
        "rider stayed frozen in the air after its support despawned"
    );
}

#[test]
fn sleeper_that_stops_being_a_dynamic_body_wakes_its_island() {
    // D-065 wake path 3 without a despawn: the entity and its key stay, but
    // it no longer has a sleep entry, so the rest of its island must wake.
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    settle_to_sleep(&mut world, &[bottom, top]);

    world.insert(bottom, RigidBody::r#static());
    physics_step(&mut world);

    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert!(!buffers.is_sleeping(bottom), "a static body cannot sleep");
    assert!(!buffers.is_sleeping(top), "island survivor stayed asleep");
}

#[test]
fn sleep_table_is_rebuilt_only_when_the_body_sequence_changes() {
    // D-082: with the same bodies in the same order the entries stay at
    // their proxies' indices. A spawn or despawn shifts the sequence, and
    // the rebuild carries sleepers over by entity key.
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    settle_to_sleep(&mut world, &[bottom, top]);
    let rebuilds = |world: &World| {
        world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .sleep
            .rebuilds
    };
    let index_of = |world: &World, entity: Entity| {
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        buffers
            .proxies
            .iter()
            .position(|proxy| proxy.entity == Some(entity))
    };
    assert_eq!(
        rebuilds(&world),
        1,
        "only the first frame lines the table up"
    );
    let bottom_index = index_of(&world, bottom);

    // A body-less collider gathers before every body and shifts the sleepers'
    // indices; a new dynamic body gathers after them.
    let pillar = world.spawn();
    world.insert(pillar, Position(Vec2::new(500.0, 0.0)));
    world.insert(pillar, Collider::circle(4.0));
    let drifter = world.spawn();
    world.insert(drifter, Position(Vec2::new(-500.0, 0.0)));
    world.insert(drifter, Velocity(Vec2::new(40.0, 0.0)));
    world.insert(drifter, Collider::circle(4.0));
    world.insert(drifter, RigidBody::dynamic());
    for _ in 0..3 {
        physics_step(&mut world);
    }
    assert_eq!(rebuilds(&world), 2);
    assert_ne!(
        index_of(&world, bottom),
        bottom_index,
        "sleeper kept its index"
    );
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert!(buffers.is_sleeping(bottom) && buffers.is_sleeping(top));
    assert!(!buffers.is_sleeping(drifter) && !buffers.is_sleeping(pillar));
    assert_eq!(buffers.sleeping_count(), 2);
    assert_eq!(buffers.sleep.entries.len(), buffers.proxy_count());

    // `wake` still finds a body after its index moved.
    wake(&mut world, top);
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert!(!buffers.is_sleeping(bottom) && !buffers.is_sleeping(top));

    world.despawn(pillar);
    physics_step(&mut world);
    assert_eq!(rebuilds(&world), 3);
    physics_step(&mut world);
    assert_eq!(rebuilds(&world), 3);
}

#[test]
fn contact_wake_stays_local_to_the_disturbance() {
    // D-065 locality: waking spreads through contacts only while motion
    // exceeds the threshold, so a gentle poke on one end of a sleeping row
    // must not wake the far end (no whole-island wake on contact).
    let mut world = seed_world();
    if let Some(cfg) = world.get_resource_mut::<PhysicsConfig>() {
        cfg.gravity = Vec2::new(0.0, 900.0);
    }

    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(0.0, 110.0)));
    world.insert(floor, Collider::aabb(Vec2::new(256.0, 8.0)));
    world.insert(floor, RigidBody::r#static());

    const RADIUS: f32 = 6.0;
    const COUNT: usize = 16;
    let mut row = Vec::with_capacity(COUNT);
    for i in 0..COUNT {
        let e = world.spawn();
        world.insert(
            e,
            Position(Vec2::new(i as f32 * (RADIUS * 2.0), 102.0 - RADIUS)),
        );
        world.insert(e, Velocity(Vec2::ZERO));
        world.insert(e, Collider::circle(RADIUS));
        world.insert(e, RigidBody::dynamic());
        row.push(e);
    }
    for _ in 0..60 {
        physics_step(&mut world);
    }
    {
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        for (i, &e) in row.iter().enumerate() {
            assert!(buffers.is_sleeping(e), "row ball {i} never slept");
        }
    }

    // Gentle poke: drop a ball a short distance onto the leftmost member.
    let poke = world.spawn();
    world.insert(poke, Position(Vec2::new(0.0, 102.0 - RADIUS * 3.0 - 8.0)));
    world.insert(poke, Velocity(Vec2::ZERO));
    world.insert(poke, Collider::circle(RADIUS));
    world.insert(poke, RigidBody::dynamic());
    for _ in 0..5 {
        physics_step(&mut world);
    }

    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    for (i, &e) in row.iter().enumerate().skip(COUNT / 2) {
        assert!(
            buffers.is_sleeping(e),
            "poke on ball 0 woke distant ball {i}"
        );
    }
}

trait CollisionEventQueueExt {
    fn iter_any_tile(&self) -> bool;
}

impl CollisionEventQueueExt for EventQueue<CollisionEvent> {
    fn iter_any_tile(&self) -> bool {
        self.iter_current().any(|e| e.b.is_none())
    }
}

#[test]
fn diagnostic_counts_track_the_last_step() {
    let mut world = seed_world();
    assert_eq!(PhysicsBuffers::default().proxy_count(), 0);
    let (bottom, top) = spawn_sleeping_stack(&mut world);

    physics_step(&mut world);
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert_eq!(buffers.proxy_count(), 3, "floor plus two balls");
    assert_eq!(
        buffers.dynamic_count(),
        2,
        "the static floor is not dynamic"
    );
    assert_eq!(buffers.sleeping_count(), 0);
    assert!(buffers.pair_count() >= 2, "ball-ball and ball-floor pair");
    assert!(buffers.contact_count() >= 1);

    settle_to_sleep(&mut world, &[bottom, top]);
    physics_step(&mut world);
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert_eq!(buffers.dynamic_count(), 2);
    assert_eq!(buffers.sleeping_count(), 2);
    assert_eq!(buffers.pair_count(), 0, "sleeping bodies never initiate");
}

/// Compare the persistent list with fresh per-substep pair finding and an
/// exhaustive oracle, before any contact wakes mutate the snapshot. The
/// oracle prevents a bug shared by both broadphases from hiding a missed pair.
pub(super) fn assert_pair_contacts(config: &PhysicsConfig, sub_dt: f32, buffers: &PhysicsBuffers) {
    use std::collections::BTreeSet;

    // The pair tests read the boxes' bounds, which follow every box.
    let pair_bounds = &buffers.extra.pair_bounds;
    assert_eq!(pair_bounds.len(), buffers.pair_aabbs.len());
    for (aabb, bounds) in buffers.pair_aabbs.iter().zip(pair_bounds) {
        assert_eq!(
            bounds.to_array().map(f32::to_bits),
            box_bounds(aabb).to_array().map(f32::to_bits),
            "stale pair bounds"
        );
    }
    let proxies = &buffers.proxies;
    // A pair whose layers do not meet is never a contact.
    let contact_key = |a: usize, b: usize| {
        let margin = (proxies[a].velocity - proxies[b].velocity).length() * sub_dt
            + 4.0 * config.linear_slop;
        narrow_phase(&proxies[a], &proxies[b], margin)
            .filter(|_| buffers.layers.meet(a, b))
            .map(|_| pair_key(proxies[a].key, proxies[b].key))
    };
    let mut persistent = BTreeSet::new();
    for &(a, b) in &buffers.pairs {
        if let Some(key) = contact_key(a as usize, b as usize) {
            assert!(persistent.insert(key), "duplicate persistent contact");
        }
    }

    let mut fresh_grid = SpatialGrid::new(config.broadphase_cell_size);
    let bounds: Vec<_> = proxies
        .iter()
        .enumerate()
        .map(|(i, proxy)| {
            let mut aabb = proxy.world_aabb();
            aabb.half_extents +=
                Vec2::splat(proxy.velocity.length() * sub_dt + 2.0 * config.linear_slop);
            fresh_grid.insert(i as u32, &aabb);
            aabb
        })
        .collect();
    let mut fresh = BTreeSet::new();
    let mut exhaustive = BTreeSet::new();
    // A kinematic proxy initiates as an awake dynamic one does.
    for (a, proxy) in proxies.iter().enumerate() {
        if !proxy.moves() {
            continue;
        }
        let eligible = |b: usize| a != b && (!proxies[b].moves() || b > a);
        fresh_grid.for_each_in(&bounds[a], Some(a as u32), |b| {
            let b = b as usize;
            if eligible(b)
                && bounds[a].overlaps(&bounds[b])
                && let Some(key) = contact_key(a, b)
            {
                assert!(fresh.insert(key), "duplicate fresh contact");
            }
        });
        for b in 0..proxies.len() {
            if eligible(b)
                && let Some(key) = contact_key(a, b)
            {
                exhaustive.insert(key);
            }
        }
    }
    assert_eq!(fresh, exhaustive, "fresh pair finding missed a contact");
    assert_eq!(
        persistent, exhaustive,
        "persistent pair list missed a contact"
    );
}

#[test]
fn pair_bounds_answer_as_aabb_overlaps() {
    // For every pair of these boxes, apart, touching, crossing or nested, at
    // signed zeros, infinite or NaN, the one compare of the pair tests
    // answers as `Aabb::overlaps` does.
    let centers = [-0.5_f32, -0.0, 0.0, 1.0, f32::INFINITY, f32::NAN];
    let extents = [0.0_f32, 0.5, 1.0, f32::NAN];
    let axis: Vec<_> = centers
        .iter()
        .flat_map(|&c| extents.iter().map(move |&h| (c, h)))
        .collect();
    let boxes: Vec<_> = axis
        .iter()
        .flat_map(|&(cx, hx)| {
            axis.iter()
                .map(move |&(cy, hy)| Aabb::new(Vec2::new(cx, cy), Vec2::new(hx, hy)))
        })
        .collect();
    for a in &boxes {
        let query = query_bounds(a);
        for b in &boxes {
            assert_eq!(
                bounds_overlap(query, box_bounds(b)),
                a.overlaps(b),
                "{a:?} against {b:?}"
            );
        }
    }
}

#[test]
fn persistent_pairs_match_fresh_contacts_on_randomized_piles_bullets_and_wakes() {
    use crate::Pcg32;

    let mut checked = 0;
    let mut repairs = 0;
    for seed in 0..8 {
        let mut rng = Pcg32::seeded(0xD075 + seed);
        let mut world = seed_world();
        let (bottom, top) = spawn_sleeping_stack(&mut world);
        settle_to_sleep(&mut world, &[bottom, top]);
        let buffers = world.get_resource_mut::<PhysicsBuffers>().unwrap();
        buffers.check_pair_contacts = true;
        buffers.check_warm_starts();
        // Cover differing substep counts and cell boundaries, mixed shape
        // pairs, sleepers and fast bullets in the same evolving snapshot.
        let config = world.get_resource_mut::<PhysicsConfig>().unwrap();
        config.substeps = [1, 2, 4, 8][seed as usize % 4];
        config.broadphase_cell_size = [8.0, 16.0, 32.0][seed as usize % 3];
        for i in 0..36 {
            let e = world.spawn();
            world.insert(
                e,
                Position(Vec2::new(
                    (i % 6) as f32 * 11.0 - 28.0 + rng.next_range(-1.0, 1.0),
                    65.0 - (i / 6) as f32 * 11.0 + rng.next_range(-1.0, 1.0),
                )),
            );
            world.insert(
                e,
                Velocity(rng.next_unit_vec2() * rng.next_range(0.0, 80.0)),
            );
            world.insert(
                e,
                RigidBody::dynamic().with_restitution(rng.next_range(0.0, 0.5)),
            );
            world.insert(
                e,
                if i % 3 == 0 {
                    Collider::aabb(Vec2::splat(5.0))
                } else {
                    Collider::circle(5.0)
                },
            );
        }
        let bullet = world.spawn();
        world.insert(bullet, Position(Vec2::new(-90.0, 95.0)));
        world.insert(
            bullet,
            Velocity(Vec2::new(rng.next_range(2400.0, 15000.0), 0.0)),
        );
        world.insert(bullet, Collider::circle(4.0));
        world.insert(bullet, RigidBody::dynamic().with_restitution(0.8));
        for frame in 0..40 {
            match frame {
                8 => wake(&mut world, top),
                16 => world.get_mut::<Velocity>(bottom).unwrap().0 = Vec2::new(0.0, -180.0),
                24 => {
                    world.despawn(top);
                }
                _ => {}
            }
            physics_step(&mut world);
            world
                .get_resource_mut::<EventQueue<CollisionEvent>>()
                .unwrap()
                .flush();
        }
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        assert!(
            !buffers.is_sleeping(bottom),
            "wake cases never disturbed the sleeper"
        );
        checked += buffers.checked_substeps;
        repairs += buffers.pair_repairs;
    }
    assert_eq!(
        checked, 1200,
        "every substep must run the equivalence oracle"
    );
    assert!(repairs > 0, "the oracle never checked a repaired list");
}

#[test]
fn a_new_materials_resource_restamps_the_tiles() {
    // `PhysicsMaterials::new` starts at version 0, as the default does, so a
    // new resource over one at the same version once kept the tiles'
    // coefficients: a box of friction 1 slid on at 100 px/s on a floor whose
    // material went from friction 0 to 1. Over a new resource or the
    // default, the map spawned before the box or after it, the new one
    // stops the box (μ · g = 900 px/s² stops it in 0.11 s).
    use crate::physics::{PhysicsMaterial, PhysicsMaterials};
    let ice = |friction: f32| {
        PhysicsMaterials::new([(
            "ice".to_owned(),
            PhysicsMaterial {
                friction,
                ..Default::default()
            },
        )])
    };
    for (old, first) in [("new", ice(0.0)), ("default", PhysicsMaterials::default())] {
        for map_first in [true, false] {
            let mut world = seed_world();
            world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
            world.insert_resource(first.clone());
            let mut data = map_data(64, vec![vec![0; 64]]);
            data.set_tile_props(
                0,
                TileProps {
                    material: Some("ice".into()),
                    ..TileProps::default()
                },
            );
            world
                .resource_mut::<TilemapRegistry>()
                .insert("floor".into(), data);
            let spawn_map = |world: &mut World| {
                let map = world.spawn();
                world.insert(map, TilemapInstance::new("floor", Vec2::new(-512.0, 90.0)));
            };
            if map_first {
                spawn_map(&mut world);
            }
            let body = spawn_body(
                &mut world,
                RigidBody::dynamic().with_friction(1.0),
                Collider::aabb(Vec2::splat(8.0)),
                Vec2::new(-400.0, 82.0),
                Vec2::new(100.0, 0.0),
            );
            if !map_first {
                spawn_map(&mut world);
            }
            physics_step(&mut world);
            world.insert_resource(ice(1.0));
            for _ in 0..30 {
                physics_step(&mut world);
            }
            let velocity = world.get::<Velocity>(body).unwrap().0;
            assert!(
                velocity.x.abs() < 1.0,
                "over the {old} materials, map first {map_first}: still sliding at {velocity}"
            );
        }
    }
}

#[test]
fn a_nan_material_restamps_the_tiles_once() {
    // The cache compares the World's materials with the ones it resolved
    // against; a NaN coefficient in code-built materials, equal to nothing,
    // once made every step see new materials and restamp the tiles.
    use crate::physics::{PhysicsMaterial, PhysicsMaterials};
    let mut world = seed_world();
    world.insert_resource(PhysicsMaterials::new([(
        "mud".to_owned(),
        PhysicsMaterial {
            friction: f32::NAN,
            ..Default::default()
        },
    )]));
    spawn_map(
        &mut world,
        "floor",
        Vec2::new(0.0, 90.0),
        8,
        vec![vec![0; 8]],
    );
    physics_step(&mut world);
    let version = world.resource::<PhysicsBuffers>().tiles_version();
    for _ in 0..3 {
        physics_step(&mut world);
    }
    assert_eq!(world.resource::<PhysicsBuffers>().tiles_version(), version);
}

/// How far a box of friction 0.5 launched at 300 px/s along a floor of
/// friction 0.5 slides under gravity 900 before it stops: a static box's
/// top, or a row of tiles whose material `stone` has friction 0.5.
fn slide_distance(tiles: bool) -> f32 {
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    if tiles {
        world.insert_resource(crate::physics::PhysicsMaterials::new([(
            "stone".to_owned(),
            crate::physics::PhysicsMaterial {
                friction: 0.5,
                ..Default::default()
            },
        )]));
        let mut data = map_data(64, vec![vec![0; 64]]);
        data.set_tile_props(
            0,
            TileProps {
                material: Some("stone".into()),
                ..TileProps::default()
            },
        );
        world
            .resource_mut::<TilemapRegistry>()
            .insert("floor".into(), data);
        let map = world.spawn();
        world.insert(map, TilemapInstance::new("floor", Vec2::new(-512.0, 90.0)));
    } else {
        let floor = spawn_static(
            &mut world,
            Collider::aabb(Vec2::new(600.0, 10.0)),
            Vec2::new(0.0, 100.0),
        );
        world.insert(floor, RigidBody::r#static().with_friction(0.5));
    }
    let start = Vec2::new(-400.0, 90.0 - 8.0);
    let body = spawn_body(
        &mut world,
        RigidBody::dynamic().with_friction(0.5),
        Collider::aabb(Vec2::splat(8.0)),
        start,
        Vec2::new(300.0, 0.0),
    );
    for _ in 0..120 {
        physics_step(&mut world);
    }
    let velocity = world.get::<Velocity>(body).unwrap().0;
    assert!(velocity.length() < 1.0, "still sliding at {velocity}");
    world.get::<Position>(body).unwrap().0.x - start.x
}

#[test]
fn a_sliding_box_stops_where_coulomb_friction_says() {
    // Decelerated at μ·g = 450 px/s², 300 px/s stops after v² / 2a = 100 px.
    let distance = slide_distance(false);
    assert!(
        (distance - 100.0).abs() <= 3.0,
        "slid {distance} px, Coulomb says 100"
    );
}

#[test]
fn a_tile_floor_takes_its_materials_friction() {
    let (tiles, floor) = (slide_distance(true), slide_distance(false));
    assert!(
        (tiles - floor).abs() <= 0.01 * floor,
        "slid {tiles} px on the tiles, {floor} px on the static floor"
    );
}

#[test]
fn a_box_rides_a_moving_platform_by_friction() {
    for (friction, rides) in [(1.0, true), (0.0, false)] {
        let mut world = seed_world();
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
        spawn_body(
            &mut world,
            RigidBody::kinematic().with_friction(friction),
            Collider::aabb(Vec2::new(300.0, 10.0)),
            Vec2::new(0.0, 100.0),
            Vec2::new(100.0, 0.0),
        );
        let start = Vec2::new(0.0, 90.0 - 8.0);
        let body = spawn_body(
            &mut world,
            RigidBody::dynamic().with_friction(friction),
            Collider::aabb(Vec2::splat(8.0)),
            start,
            Vec2::ZERO,
        );
        for _ in 0..30 {
            physics_step(&mut world);
        }
        let velocity = world.get::<Velocity>(body).unwrap().0;
        let moved = world.get::<Position>(body).unwrap().0.x - start.x;
        if rides {
            assert!(
                (velocity.x - 100.0).abs() < 1.0,
                "friction 1: the box moves at {velocity} on a 100 px/s platform"
            );
        } else {
            assert!(
                velocity.x.abs() < 1.0 && moved.abs() < 1.0,
                "no friction: the box moves at {velocity}, {moved} px on"
            );
        }
    }
}

/// One 1/60 s step of `world` driven substep by substep as `physics_step`
/// drives a world without sleep, sensors or loose bodies, with a pair
/// rebuild forced before substep `rebuild`, when given.
fn step_by_substeps(world: &mut World, rebuild: Option<u32>) {
    let config = *world.resource::<PhysicsConfig>();
    assert!(config.sleep_threshold <= 0.0, "the driver runs no sleep");
    let dt = 1.0 / 60.0;
    let mut buffers = world
        .remove_resource::<PhysicsBuffers>()
        .unwrap_or_default();
    let kinematics = gather_proxies(
        world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    let substeps = substep_count(&config, dt, kinematics > 0);
    let sub_dt = dt / substeps as f32;
    buffers.pairs_invalidated = true;
    buffers.static_grid.begin_frame();
    buffers.island_parent = (0..buffers.proxies.len() as u32).collect();
    buffers.kept.clear();
    buffers.events.clear();
    for step in 0..substeps {
        if rebuild == Some(step) {
            buffers.pairs_invalidated = true;
        }
        let time_left = (dt - step as f32 * sub_dt).max(sub_dt);
        substep(&config, sub_dt, time_left, &mut buffers, false);
    }
    sync_impulses(&mut buffers);
    write_back(
        world,
        &buffers.proxies,
        &mut buffers.sensors,
        &buffers.extra,
        dt,
    );
    world.insert_resource(buffers);
}

#[test]
fn tangent_impulses_warm_start_across_a_rebuild() {
    // A box slides on a belt at 10 px/s until friction 0.05 has it moving
    // with the belt: its tangent impulse sits at its bound, warm-started
    // each substep. A pair rebuild mid-step carries it by key, the
    // impulse's bits as the pair index carries them.
    let rig = || {
        let mut world = seed_world();
        let config = world.resource_mut::<PhysicsConfig>();
        config.gravity = Vec2::new(0.0, 900.0);
        config.sleep_threshold = 0.0;
        spawn_body(
            &mut world,
            RigidBody::kinematic().with_friction(0.05),
            Collider::aabb(Vec2::new(300.0, 10.0)),
            Vec2::new(0.0, 100.0),
            Vec2::new(10.0, 0.0),
        );
        let body = spawn_body(
            &mut world,
            RigidBody::dynamic().with_friction(0.05),
            Collider::aabb(Vec2::splat(8.0)),
            Vec2::new(0.0, 90.0 - 8.0),
            Vec2::ZERO,
        );
        (world, body)
    };
    let ((mut kept, body), (mut rebuilt, _)) = (rig(), rig());
    let tangent = |world: &World| {
        let friction = &world.resource::<PhysicsBuffers>().extra.friction;
        assert_eq!(friction.len(), 1, "one contact with friction");
        friction[0].impulse
    };
    let mut sliding = 0;
    for step in 0..20 {
        step_by_substeps(&mut kept, None);
        step_by_substeps(&mut rebuilt, Some(2));
        assert_eq!(
            body_bits(&kept, &[body]),
            body_bits(&rebuilt, &[body]),
            "step {step}: the rebuild moved the box"
        );
        let (a, b) = (tangent(&kept), tangent(&rebuilt));
        assert_eq!(a.to_bits(), b.to_bits(), "step {step}: {a} against {b}");
        sliding += usize::from(a != 0.0);
    }
    assert!(sliding >= 5, "the box slid for {sliding} steps");
    assert!(
        (kept.get::<Velocity>(body).unwrap().0.x - 10.0).abs() < 0.5,
        "the box rides the belt"
    );
}

/// A world under gravity 900 with a static floor of `friction` whose top
/// is y = 90, and a rolling ball of radius 10 with `friction` and
/// `rolling` resting on it, launched at `speed` px/s along it.
fn rolling_rig(friction: f32, rolling: f32, speed: f32) -> (World, Entity) {
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let floor = spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(2000.0, 10.0)),
        Vec2::new(0.0, 100.0),
    );
    world.insert(floor, RigidBody::r#static().with_friction(friction));
    let ball = world.spawn_with(
        RigidBodyBundle::dynamic(Position::new(-1500.0, 80.0), Collider::circle(10.0))
            .with_body(
                RigidBody::dynamic()
                    .with_friction(friction)
                    .with_rolling(rolling),
            )
            .with_velocity(Velocity::new(speed, 0.0))
            .with_spin(),
    );
    (world, ball)
}

/// A ball's speed along the floor and its rim speed, `ω · r`.
fn roll_of(world: &World, ball: Entity) -> (f32, f32) {
    let spin = world.get::<Spin>(ball).unwrap();
    (
        world.get::<Velocity>(ball).unwrap().0.x,
        spin.angular_velocity * 10.0,
    )
}

#[test]
fn friction_and_rolling_bounds_that_overflow_stay_finite() {
    // Frictions of 2e19 on both sides make a contact's `mu` overflow to
    // infinity, and rolling of 1e38 on a ball of radius 10 its bound, which
    // a contact without normal impulse once multiplied by 0 into NaN, so
    // the solver's clamp panicked on the first step. Like a frictionless
    // contact, one without normal impulse holds nothing; 1.8e19, the largest
    // that does not overflow, is the control.
    for (friction, rolling) in [(2.0e19, 0.0), (1.0, 1.0e38), (1.8e19, 0.0)] {
        let (mut world, ball) = rolling_rig(friction, rolling, 100.0);
        for _ in 0..60 {
            physics_step(&mut world);
        }
        let at = world.get::<Position>(ball).unwrap().0;
        assert!(
            at.is_finite(),
            "friction {friction}, rolling {rolling}: {at}"
        );
    }
    // A body of friction `f32::MAX` on a static of friction 2.
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let floor = spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(200.0, 10.0)),
        Vec2::new(0.0, 100.0),
    );
    world.insert(floor, RigidBody::r#static().with_friction(2.0));
    let body = spawn_body(
        &mut world,
        RigidBody::dynamic().with_friction(f32::MAX),
        Collider::aabb(Vec2::splat(8.0)),
        Vec2::new(0.0, 82.0),
        Vec2::new(50.0, 0.0),
    );
    for _ in 0..60 {
        physics_step(&mut world);
    }
    let at = world.get::<Position>(body).unwrap().0;
    assert!(at.is_finite(), "friction f32::MAX on 2: {at}");
}

#[test]
fn a_rolling_ball_rolls_without_slipping() {
    // Friction slows the slide and spins the disc until its rim keeps pace,
    // at two thirds of the launch speed.
    let (mut world, ball) = rolling_rig(0.5, 0.0, 200.0);
    for _ in 0..30 {
        physics_step(&mut world);
    }
    let (speed, rim) = roll_of(&world, ball);
    assert!(
        (rim - speed).abs() <= 0.02 * speed,
        "rolling at {speed} px/s with its rim at {rim}"
    );
    assert!(
        (speed - 200.0 * 2.0 / 3.0).abs() < 2.0,
        "a disc rolls on at two thirds of 200 px/s, not {speed}"
    );
}

#[test]
fn rolling_resistance_brings_a_ball_to_rest() {
    // Rolling resistance 0.05 stops a roll; without it the roll goes on,
    // and without friction the ball slides on unturned.
    let (mut resisted, ball) = rolling_rig(0.5, 0.05, 60.0);
    let (mut free, free_ball) = rolling_rig(0.5, 0.0, 60.0);
    let (mut frictionless, slider) = rolling_rig(0.0, 0.05, 60.0);
    for _ in 0..180 {
        physics_step(&mut resisted);
        physics_step(&mut free);
        physics_step(&mut frictionless);
    }
    let (speed, rim) = roll_of(&resisted, ball);
    assert!(
        speed.abs() < 0.5 && rim.abs() < 0.5,
        "still rolling at {speed} px/s, rim {rim}, after 3 s"
    );
    let (speed, rim) = roll_of(&free, free_ball);
    assert!(
        speed > 30.0 && (rim - speed).abs() < 1.0,
        "free: {speed}, {rim}"
    );
    let (speed, rim) = roll_of(&frictionless, slider);
    assert!(speed > 59.0 && rim == 0.0, "frictionless: {speed}, {rim}");
}

#[test]
fn a_spinner_on_a_frictionless_floor_keeps_its_spin() {
    // Its rim at 50 px/s keeps it awake past the sleep delay though it
    // stands still: no friction couples the spin to the floor. Its angle
    // stays in [0, 2π), so a step's turn is read across the wrap.
    let (mut world, ball) = rolling_rig(0.0, 0.0, 0.0);
    world.get_mut::<Spin>(ball).unwrap().angular_velocity = 5.0;
    let (mut last, mut angle) = (0.0, 0.0);
    for step in 0..120 {
        physics_step(&mut world);
        let spin = *world.get::<Spin>(ball).unwrap();
        let turn = (spin.angle - last).rem_euclid(std::f32::consts::TAU);
        assert!(turn > 0.0, "step {step}: the angle stopped at {last}");
        (last, angle) = (spin.angle, angle + turn);
    }
    assert!(
        !is_sleeping(&world, ball),
        "a spinner sleeps while its rim turns"
    );
    let speed = world.get::<Velocity>(ball).unwrap().0;
    assert!(speed.length() < 1.0, "the spinner moved at {speed}");
    assert!(
        (angle - 10.0).abs() < 0.05,
        "two seconds at 5 rad/s turned {angle}"
    );
}

#[test]
fn contact_woken_body_pairs_with_its_static_floor_in_waking_frame() {
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    settle_to_sleep(&mut world, &[bottom, top]);
    // Hit the bottom body horizontally, below the top body: the first
    // build must omit sleeper-floor, and the refresh after the wake must
    // pair it (D-234).
    let y = world.get::<Position>(bottom).unwrap().0.y;
    let bullet = world.spawn();
    world.insert(bullet, Position(Vec2::new(-20.0, y)));
    world.insert(bullet, Velocity(Vec2::new(2400.0, 0.0)));
    world.insert(bullet, Collider::circle(4.0));
    world.insert(bullet, RigidBody::dynamic());
    let config = *world.get_resource::<PhysicsConfig>().unwrap();
    let dt = 1.0 / 60.0;
    let sub_dt = dt / config.substeps as f32;
    let mut buffers = world.remove_resource::<PhysicsBuffers>().unwrap();
    gather_proxies(
        &world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    sleep_frame_start(&mut buffers, 4.0 * config.linear_slop);
    buffers.island_parent = (0..buffers.proxies.len() as u32).collect();
    buffers.events.clear();
    buffers.pairs_invalidated = true;
    buffers.static_grid.begin_frame();
    buffers.check_pair_contacts = true;
    let bottom_idx = buffers
        .proxies
        .iter()
        .position(|p| p.entity == Some(bottom))
        .unwrap();
    let floor_idx = buffers.proxies.iter().position(|p| !p.is_dynamic).unwrap();
    let floor_pair = |pairs: &[(u32, u32)]| {
        pairs
            .iter()
            .any(|&(a, b)| a as usize == bottom_idx && b as usize == floor_idx)
    };
    build_pairs(&config, sub_dt, dt, &mut buffers);
    assert!(!floor_pair(&buffers.pairs), "sleepers must not initiate");
    substep(&config, sub_dt, dt, &mut buffers, true);
    assert!(
        !buffers.proxies[bottom_idx].sleeping,
        "impact must wake this substep"
    );
    assert!(
        !buffers.pairs_invalidated,
        "a wake leaves the list to the next refresh"
    );
    let refreshes = buffers.pair_builds + buffers.pair_repairs;
    for step in 1..config.substeps {
        substep(
            &config,
            sub_dt,
            dt - step as f32 * sub_dt,
            &mut buffers,
            true,
        );
        assert!(
            floor_pair(&buffers.pairs),
            "woken body missing its static floor"
        );
        assert!(
            buffers.proxies[bottom_idx].center.y + 6.0 < 103.0,
            "woken body fell through its floor"
        );
    }
    assert!(buffers.pair_builds + buffers.pair_repairs > refreshes);
    assert!(
        buffers
            .contacts
            .iter()
            .any(|c| c.a as usize == bottom_idx && c.b as usize == floor_idx)
    );
}

/// A settled pile of 18 balls asleep on a floor and a ball dropped on its
/// top at 600 px/s from 1 px above; with `diluted`, forty still kinematic
/// boxes far off, which count among the awake bodies and touch nothing.
/// Returns the next frame gathered by hand as `physics_step` starts one,
/// both oracles armed.
fn dropped_on_a_sleeping_pile(diluted: bool) -> (PhysicsConfig, PhysicsBuffers) {
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(0.0, 110.0)));
    world.insert(floor, Collider::aabb(Vec2::new(80.0, 8.0)));
    world.insert(floor, RigidBody::r#static());
    let mut pile = Vec::new();
    for i in 0..18 {
        let (col, row) = ((i % 6) as f32, (i / 6) as f32);
        let ball = world.spawn();
        world.insert(
            ball,
            Position(Vec2::new(col * 12.5 - 31.25, 96.0 - row * 12.5)),
        );
        world.insert(ball, Velocity(Vec2::ZERO));
        world.insert(ball, Collider::circle(6.0));
        world.insert(ball, RigidBody::dynamic());
        pile.push(ball);
    }
    if diluted {
        for i in 0..40 {
            let still = world.spawn();
            world.insert(still, Position(Vec2::new(2000.0 + 20.0 * i as f32, 0.0)));
            world.insert(still, Collider::aabb(Vec2::splat(4.0)));
            world.insert(still, RigidBody::kinematic());
        }
    }
    settle_to_sleep(&mut world, &pile);
    let top = pile
        .iter()
        .map(|&ball| world.get::<Position>(ball).unwrap().0)
        .min_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap();
    let dropped = world.spawn();
    world.insert(dropped, Position(Vec2::new(top.x, top.y - 11.0)));
    world.insert(dropped, Velocity(Vec2::new(0.0, 600.0)));
    world.insert(dropped, Collider::circle(4.0));
    world.insert(dropped, RigidBody::dynamic());
    let config = *world.get_resource::<PhysicsConfig>().unwrap();
    let mut buffers = world.remove_resource::<PhysicsBuffers>().unwrap();
    gather_proxies(
        &world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    sleep_frame_start(&mut buffers, 4.0 * config.linear_slop);
    buffers.island_parent = (0..buffers.proxies.len() as u32).collect();
    buffers.events.clear();
    buffers.pairs_invalidated = true;
    buffers.static_grid.begin_frame();
    buffers.check_pair_contacts = true;
    buffers.check_warm_starts();
    (config, buffers)
}

/// Runs the frame `buffers` holds by hand, substep after substep as
/// `physics_step` does, and returns, for each substep after the first, the
/// sleepers the substep before woke and the builds and repairs its refresh
/// ran.
fn run_woken_frame(config: &PhysicsConfig, buffers: &mut PhysicsBuffers) -> Vec<[usize; 3]> {
    let dt = 1.0 / 60.0;
    let sub_dt = dt / config.substeps as f32;
    let mut refreshes = Vec::new();
    let mut woken = 0;
    for step in 0..config.substeps {
        let (builds, repairs) = (buffers.pair_builds, buffers.pair_repairs);
        let asleep: Vec<bool> = buffers.proxies[..buffers.bodies]
            .iter()
            .map(|proxy| proxy.sleeping)
            .collect();
        substep(config, sub_dt, dt - step as f32 * sub_dt, buffers, true);
        if step > 0 {
            refreshes.push([
                woken,
                buffers.pair_builds - builds,
                buffers.pair_repairs - repairs,
            ]);
        }
        woken = asleep
            .iter()
            .zip(&buffers.proxies)
            .filter(|&(&was, proxy)| was && !proxy.sleeping)
            .count();
    }
    refreshes
}

#[test]
fn a_contact_woken_sleeper_is_repaired_instead_of_rebuilt() {
    // D-234: a ball dropped on a sleeping pile wakes it contact by contact.
    // The refresh after each wake repairs the woken balls, the frame keeps
    // its one build, and both oracles hold every substep.
    let (config, mut buffers) = dropped_on_a_sleeping_pile(true);
    let builds = buffers.pair_builds;
    let refreshes = run_woken_frame(&config, &mut buffers);
    assert!(
        refreshes.iter().any(|&[woken, ..]| woken > 0),
        "the drop woke no sleeper: {refreshes:?}"
    );
    for &[woken, builds, repairs] in &refreshes {
        assert_eq!(builds, 0, "a refresh rebuilt: {refreshes:?}");
        if woken > 0 {
            assert_eq!(repairs, 1, "a wake went unrepaired: {refreshes:?}");
        }
    }
    assert_eq!(buffers.pair_builds - builds, 1, "one build a frame");
    assert_eq!(buffers.checked_substeps, config.substeps as usize);
}

#[test]
fn a_wake_past_a_quarter_of_the_awake_bodies_rebuilds() {
    // Without the kinematic boxes the dropped ball is the only awake body,
    // so the ball it wakes is more than a quarter of them: the refresh after
    // the wake rebuilds, D-081's fall-back over D-234's union.
    let (config, mut buffers) = dropped_on_a_sleeping_pile(false);
    let refreshes = run_woken_frame(&config, &mut buffers);
    let &[woken, builds, repairs] = refreshes
        .iter()
        .find(|&&[woken, ..]| woken > 0)
        .expect("the drop woke no sleeper");
    assert_eq!((builds, repairs), (1, 0), "{woken} woken: {refreshes:?}");
    assert_eq!(buffers.checked_substeps, config.substeps as usize);
}

#[test]
fn lone_fast_body_trips_its_budget_and_rebuilds_before_narrow_phase() {
    let mut world = seed_world();
    let bullet = world.spawn();
    world.insert(bullet, Position(Vec2::ZERO));
    world.insert(bullet, Velocity(Vec2::new(240.0, 0.0)));
    world.insert(bullet, Collider::circle(4.0));
    world.insert(bullet, RigidBody::dynamic());
    let wall = world.spawn();
    world.insert(wall, Position(Vec2::new(48.0, 0.0)));
    world.insert(wall, Collider::aabb(Vec2::new(2.0, 32.0)));
    world.insert(wall, RigidBody::r#static());
    let config = *world.get_resource::<PhysicsConfig>().unwrap();
    let dt = 1.0 / 60.0;
    let sub_dt = dt / config.substeps as f32;
    let mut buffers = PhysicsBuffers::default();
    gather_proxies(
        &world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    buffers.island_parent = (0..buffers.proxies.len() as u32).collect();
    buffers.check_pair_contacts = true;
    build_pairs(&config, sub_dt, dt, &mut buffers);
    assert!(
        buffers.pairs.is_empty(),
        "wall should start outside the budget"
    );
    let idx = buffers
        .proxies
        .iter()
        .position(|p| p.entity == Some(bullet))
        .unwrap();
    substep(&config, sub_dt, dt, &mut buffers, false);
    assert_eq!(
        (buffers.pair_builds, buffers.pair_repairs),
        (1, 0),
        "unspent budget should reuse pairs"
    );
    assert!(buffers.pair_budgets[idx].travel > 0.0);
    // Model an impulse spike after the first build. The next admission must
    // see the wall even though it wasn't a candidate in the old list. The
    // only awake body tripped, which is more than a quarter of them, so the
    // list is rebuilt (D-081).
    buffers.proxies[idx].velocity = Vec2::new(15000.0, 0.0);
    assert_eq!(collect_tripped(&config, sub_dt, &mut buffers), 1);
    assert_eq!(buffers.tripped, [idx as u32]);
    substep(&config, sub_dt, dt - sub_dt, &mut buffers, false);
    assert_eq!((buffers.pair_builds, buffers.pair_repairs), (2, 0));
    assert!(buffers.contacts.iter().any(|c| c.a as usize == idx));
    assert!(
        buffers.proxies[idx].center.x + 4.0 <= 46.5,
        "budget trip tunneled wall"
    );
    let radius = 15000.0 * (dt - sub_dt) + (PAIR_MARGIN_SLOPS + 2.0) * config.linear_slop;
    assert!(
        (buffers.pair_budgets[idx].radius - radius).abs() < 1e-4,
        "rebuild must use the remaining frame time"
    );
    // Accumulated travel is independently sufficient to trip even after
    // velocity drops to zero (e.g. a solver/sweep clamp).
    buffers.proxies[idx].velocity = Vec2::ZERO;
    buffers.pair_budgets[idx].travel = buffers.pair_budgets[idx].radius;
    collect_tripped(&config, sub_dt, &mut buffers);
    assert_eq!(buffers.tripped, [idx as u32]);
}

#[test]
fn gravity_allowance_is_the_exact_worst_case_of_a_falling_body() {
    // D-081: replay the integrator (velocity first, then position) for a
    // body falling along gravity. Before every substep the budget check adds
    // one substep of travel at the current speed to the travel so far; the
    // allowance must cover each check and be tight at the frame's last one.
    let config = PhysicsConfig {
        gravity: Vec2::new(0.0, 900.0),
        ..PhysicsConfig::default()
    };
    let (speed, dt) = (350.0_f32, 1.0_f32 / 60.0);
    for substeps in 1..=8 {
        let h = dt / substeps as f32;
        let allowance = gravity_allowance(&config, h, dt);
        let (mut velocity, mut travel, mut worst) = (speed, 0.0_f32, 0.0_f32);
        for _ in 0..substeps {
            let needed = travel + velocity * h - speed * dt;
            assert!(needed <= allowance + 1e-4, "{substeps} substeps: {needed}");
            worst = needed;
            velocity += 900.0 * h;
            travel += velocity * h;
        }
        assert!(
            (worst - allowance).abs() < 1e-4,
            "{substeps} substeps: last check needs {worst}, allowance {allowance}"
        );
        // D-075's `g t^2 / 2` differs by `g h^2 (n - 2) / 2`: one `g h^2`
        // short at four substeps, which tripped every falling body.
        let old = 0.5 * 900.0 * dt * dt;
        let shortfall = 900.0 * h * h * (substeps as f32 - 2.0) / 2.0;
        assert!((allowance - old - shortfall).abs() < 1e-4, "{substeps}");
    }
    // A repair late in the frame predicts only what is left.
    let h = dt / 4.0;
    assert_eq!(gravity_allowance(&config, h, h), 0.0);
    assert!((gravity_allowance(&config, h, 2.0 * h) - 2.0 * 900.0 * h * h).abs() < 1e-6);
}

/// `cols` by `rows` dynamic circles of radius 5 on a 9.5 px lattice, in
/// proxy order row by row. Neighbours overlap by 0.5 px, so every contact
/// carries a small impulse while the bodies creep apart at about 2 px/s, far
/// below what a budget needs to trip.
fn spawn_lattice(world: &mut World, cols: usize, rows: usize) {
    for i in 0..cols * rows {
        let e = world.spawn();
        world.insert(
            e,
            Position(Vec2::new((i % cols) as f32, (i / cols) as f32) * 9.5),
        );
        world.insert(e, Velocity(Vec2::ZERO));
        world.insert(e, Collider::circle(5.0));
        world.insert(e, RigidBody::dynamic());
    }
}

/// Gathered buffers with both oracles armed, for driving substeps by hand:
/// the contact set against per-substep pair finding (D-075) and every warm
/// start against the per-substep keyed map (D-076).
fn oracle_buffers(world: &World) -> PhysicsBuffers {
    let mut buffers = PhysicsBuffers::default();
    gather_proxies(
        world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    buffers.island_parent = (0..buffers.proxies.len() as u32).collect();
    buffers.pairs_invalidated = true;
    buffers.check_pair_contacts = true;
    buffers.reference_impulses = Some(ImpulseMap::default());
    buffers
}

/// The carried impulse of pair `(a, b)`, which must be in the list once and
/// in that orientation.
fn carried_impulse(buffers: &PhysicsBuffers, a: u32, b: u32) -> f32 {
    let mut found = buffers
        .pairs
        .iter()
        .zip(&buffers.pair_impulses)
        .filter(|&(&(x, y), _)| (x, y) == (a, b) || (x, y) == (b, a));
    let (&pair, &impulse) = found.next().expect("pair missing from the list");
    assert_eq!(pair, (a, b), "pair stored in the wrong orientation");
    assert!(found.next().is_none(), "pair ({a}, {b}) listed twice");
    impulse
}

#[test]
fn tripped_bodies_are_repaired_without_a_rebuild() {
    // D-081 on a 5 by 4 lattice (index = row * 5 + column), one frame driven
    // by hand with both oracles checking every substep.
    let mut world = seed_world();
    spawn_lattice(&mut world, 5, 4);
    let config = *world.get_resource::<PhysicsConfig>().unwrap();
    let dt = 1.0 / 60.0;
    let sub_dt = dt / 4.0;
    let mut buffers = oracle_buffers(&world);
    substep(&config, sub_dt, dt, &mut buffers, false);
    assert_eq!((buffers.pair_builds, buffers.pair_repairs), (1, 0));
    let before = buffers.pairs.clone();
    let kept_impulse = carried_impulse(&buffers, 7, 8);
    let left_impulse = carried_impulse(&buffers, 8, 9);
    let above_impulse = carried_impulse(&buffers, 4, 9);
    let member_impulse = carried_impulse(&buffers, 9, 14);
    let below_impulse = carried_impulse(&buffers, 14, 19);
    for impulse in [kept_impulse, left_impulse, above_impulse, member_impulse] {
        assert!(impulse > 0.0, "lattice contacts must carry an impulse");
    }

    // Two neighbours on the right edge speed up and leave. Two of twenty
    // awake bodies tripped, so their pairs are repaired.
    buffers.proxies[9].velocity = Vec2::new(300.0, 0.0);
    buffers.proxies[14].velocity = Vec2::new(300.0, 0.0);
    refresh_pairs(&config, sub_dt, dt - sub_dt, &mut buffers);
    assert_eq!((buffers.pair_builds, buffers.pair_repairs), (1, 1));
    assert_eq!(buffers.tripped, [9, 14]);
    assert_eq!(buffers.repaired, [9, 14]);
    // Pairs without a member keep their order at the front of the list.
    let kept: Vec<_> = before
        .iter()
        .copied()
        .filter(|&(a, b)| ![9, 14].contains(&a) && ![9, 14].contains(&b))
        .collect();
    assert_eq!(buffers.pairs[..kept.len()], kept[..]);
    assert_eq!(carried_impulse(&buffers, 7, 8), kept_impulse);
    // An untripped awake neighbour of lower index: the build's initiator
    // rule would drop these two pairs, since only the members query.
    assert_eq!(carried_impulse(&buffers, 8, 9), left_impulse);
    assert_eq!(carried_impulse(&buffers, 4, 9), above_impulse);
    // A pair between two members is added once, by the lower one.
    assert_eq!(carried_impulse(&buffers, 9, 14), member_impulse);
    assert_eq!(carried_impulse(&buffers, 14, 19), below_impulse);
    let radius = 300.0 * (dt - sub_dt) + (PAIR_MARGIN_SLOPS + 2.0) * config.linear_slop;
    assert!((buffers.pair_budgets[9].radius - radius).abs() < 1e-4);
    assert_eq!(buffers.pair_budgets[9].travel, 0.0);
    substep(&config, sub_dt, dt - sub_dt, &mut buffers, false);
    assert_eq!((buffers.pair_builds, buffers.pair_repairs), (1, 1));

    // A pair between bodies repaired in different substeps: 13 trips now,
    // and finds 14 and 9 through the repair grid.
    buffers.proxies[13].velocity = Vec2::new(300.0, 0.0);
    refresh_pairs(&config, sub_dt, dt - 2.0 * sub_dt, &mut buffers);
    assert_eq!(buffers.tripped, [13]);
    assert_eq!(buffers.repaired, [9, 14, 13]);
    carried_impulse(&buffers, 13, 14);
    carried_impulse(&buffers, 9, 13);
    carried_impulse(&buffers, 12, 13);
    substep(&config, sub_dt, dt - 2.0 * sub_dt, &mut buffers, false);

    // A body repaired twice in one frame stays in the repaired list once.
    buffers.proxies[9].velocity = Vec2::new(900.0, 0.0);
    refresh_pairs(&config, sub_dt, dt - 3.0 * sub_dt, &mut buffers);
    assert_eq!(buffers.tripped, [9]);
    assert_eq!(buffers.repaired, [9, 14, 13]);
    substep(&config, sub_dt, dt - 3.0 * sub_dt, &mut buffers, false);
    assert_eq!((buffers.pair_builds, buffers.pair_repairs), (1, 3));
    assert_eq!(buffers.checked_substeps, 4);
}

#[test]
fn more_than_a_quarter_tripped_rebuilds_instead_of_repairing() {
    let mut world = seed_world();
    spawn_lattice(&mut world, 4, 2);
    let config = *world.get_resource::<PhysicsConfig>().unwrap();
    let dt = 1.0 / 60.0;
    let sub_dt = dt / 4.0;
    let mut buffers = oracle_buffers(&world);
    substep(&config, sub_dt, dt, &mut buffers, false);

    // Two of eight is a quarter: still a repair.
    for index in [3, 7] {
        buffers.proxies[index].velocity = Vec2::new(300.0, 0.0);
    }
    substep(&config, sub_dt, dt - sub_dt, &mut buffers, false);
    assert_eq!((buffers.pair_builds, buffers.pair_repairs), (1, 1));

    // Three of eight is more: the list is rebuilt, and the build forgets
    // which proxies were repaired.
    for index in [0, 3, 4] {
        buffers.proxies[index].velocity = Vec2::new(-900.0, 0.0);
    }
    substep(&config, sub_dt, dt - 2.0 * sub_dt, &mut buffers, false);
    assert_eq!((buffers.pair_builds, buffers.pair_repairs), (2, 1));
    assert!(buffers.repaired.is_empty());
    assert!(buffers.pair_flags.iter().all(|&flags| flags == PAIR_AWAKE));
}

#[test]
fn warm_start_forgets_disappearing_contacts_and_syncs_empty_final_substep() {
    let mut world = seed_world();
    let body = world.spawn();
    world.insert(body, Position(Vec2::ZERO));
    world.insert(body, Velocity(Vec2::new(100.0, 0.0)));
    world.insert(body, Collider::circle(5.0));
    world.insert(body, RigidBody::dynamic());
    let wall = world.spawn();
    world.insert(wall, Position(Vec2::new(8.0, 0.0)));
    world.insert(wall, Collider::circle(5.0));
    let config = PhysicsConfig {
        gravity: Vec2::ZERO,
        ..PhysicsConfig::default()
    };
    let mut buffers = PhysicsBuffers::default();
    gather_proxies(
        &world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    buffers.reference_impulses = Some(ImpulseMap::default());
    let body_index = buffers
        .proxies
        .iter()
        .position(|p| p.entity == Some(body))
        .unwrap();
    let key = pair_key(entity_key(body), entity_key(wall));
    // A generous real travel budget keeps the candidate present while the
    // exact contact disappears and returns. The reference map checks the
    // warm-start value before every solve, not only the final result.
    build_pairs(&config, 1.0 / 240.0, 1.0, &mut buffers);
    substep(&config, 1.0 / 240.0, 1.0, &mut buffers, false);
    assert!(buffers.contacts.iter().any(|c| c.impulse > 0.0));
    let builds = buffers.pair_builds;
    for (x, rebuild) in [
        (-30.0, false),
        (0.0, false),
        (-30.0, true),
        (0.0, true),
        (-30.0, false),
    ] {
        buffers.proxies[body_index].center = Vec2::new(x, 0.0);
        buffers.proxies[body_index].velocity = Vec2::ZERO;
        if rebuild {
            buffers.pairs_invalidated = true;
        }
        substep(&config, 1.0 / 240.0, 1.0, &mut buffers, false);
        if x < 0.0 {
            assert!(buffers.contacts.is_empty());
        }
    }
    assert!(
        buffers.pair_builds > builds,
        "exercise reordered pair-cache boundary"
    );
    sync_impulses(&mut buffers);
    assert_eq!(buffers.extra.carry.by_key().0.get(key), 0.0);
    assert!(buffers.extra.carry.is_empty());
    assert!(!buffers.impulses_dirty);
}

fn arrival_counts(world: &World) -> (usize, usize) {
    let buffers = world
        .get_resource::<PhysicsBuffers>()
        .expect("physics buffers");
    (buffers.arrival.listed, buffers.arrival.clamps)
}

#[test]
fn a_knocked_body_keeps_its_side_of_a_neighbour_listed_first() {
    // Q (radius 6) at x 24, R (6) at 10 moving at 840 px/s, P (10) at 45
    // and a heavy S (6, mass 1,000) at 63 closing at 5,800 px/s: S knocks P
    // toward Q, and both are listed in one arrival round. With Q listed
    // first and its own reach short of P's pair box, P once skipped their
    // pair as Q's and passed through Q. In every spawn order, at 1/60 and
    // 1/30 s, P ends on its side of Q.
    const Q: usize = 0;
    const P: usize = 2;
    let spec = [
        (24.0, 0.0, 6.0, 1.0),
        (10.0, 840.0, 6.0, 1.0),
        (45.0, 0.0, 10.0, 1.0),
        (63.0, -5_800.0, 6.0, 1_000.0),
    ];
    let mut orders = Vec::new();
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for d in 0..4 {
                    let order = [a, b, c, d];
                    if (0..4).all(|i| order.contains(&i)) {
                        orders.push(order);
                    }
                }
            }
        }
    }
    for dt in [1.0 / 60.0, 1.0 / 30.0] {
        for order in &orders {
            let mut world = seed_world();
            world.resource_mut::<Time>().advance_frame(dt);
            let mut bodies = [None; 4];
            for &which in order {
                let (x, vx, radius, mass) = spec[which];
                bodies[which] = Some(spawn_body(
                    &mut world,
                    RigidBody::dynamic().with_mass(mass),
                    Collider::circle(radius),
                    Vec2::new(x, 0.0),
                    Vec2::new(vx, 0.0),
                ));
            }
            physics_step(&mut world);
            let x = |which: usize| world.get::<Position>(bodies[which].unwrap()).unwrap().0.x;
            assert!(
                x(P) > x(Q),
                "dt {dt}, spawn order {order:?}: P at {} past Q at {}",
                x(P),
                x(Q)
            );
        }
    }
}

#[test]
fn settled_stack_never_enters_the_arrival_pass() {
    // Warm starts and gravity cancel in a resting pile, so no body's velocity
    // moves by the arrival threshold and the pass lists nobody (D-092).
    let mut world = seed_world();
    {
        let config = world.get_resource_mut::<PhysicsConfig>().unwrap();
        config.gravity = Vec2::new(0.0, 900.0);
        config.sleep_threshold = 0.0;
    }
    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(0.0, 500.0)));
    world.insert(floor, Collider::aabb(Vec2::new(400.0, 20.0)));
    world.insert(floor, RigidBody::r#static());
    for i in 0..5 {
        let body = world.spawn();
        world.insert(body, Position(Vec2::new(0.0, 464.0 - 32.0 * i as f32)));
        world.insert(body, Velocity(Vec2::ZERO));
        world.insert(body, Collider::aabb(Vec2::splat(16.0)));
        world.insert(body, RigidBody::dynamic());
    }

    for _ in 0..240 {
        physics_step(&mut world);
    }
    let settled = arrival_counts(&world);
    for _ in 0..120 {
        physics_step(&mut world);
    }
    assert_eq!(arrival_counts(&world), settled);
}

#[test]
fn pushed_body_arrives_at_a_static_wall_and_stops_its_pusher() {
    // A heavy pusher drives a light body at a thin static wall. The wall
    // contact is solved before or after the push depending on spawn order;
    // either way the body ends against the wall and the pusher behind it.
    const RADIUS: f32 = 8.0;
    const WALL_FACE: f32 = 798.0;
    for wall_first in [false, true] {
        let mut world = seed_world();
        let spawn_wall = |world: &mut World| {
            let wall = world.spawn();
            world.insert(wall, Position(Vec2::new(WALL_FACE + 2.0, 0.0)));
            world.insert(wall, Collider::aabb(Vec2::new(2.0, 400.0)));
            world.insert(wall, RigidBody::r#static());
        };
        let spawn_ball = |world: &mut World, x: f32, speed: f32, mass: f32| {
            let ball = world.spawn();
            world.insert(ball, Position(Vec2::new(x, 0.0)));
            world.insert(ball, Velocity(Vec2::new(speed, 0.0)));
            world.insert(ball, Collider::circle(RADIUS));
            world.insert(ball, RigidBody::dynamic().with_mass(mass));
            ball
        };
        if wall_first {
            spawn_wall(&mut world);
        }
        let pushed = spawn_ball(&mut world, WALL_FACE - RADIUS - 3.0, 0.0, 1.0);
        if !wall_first {
            spawn_wall(&mut world);
        }
        let pusher = spawn_ball(&mut world, WALL_FACE - RADIUS - 3.0 - 46.0, 1_920.0, 100.0);

        for _ in 0..60 {
            physics_step(&mut world);
        }

        let pushed_x = world.get::<Position>(pushed).unwrap().0.x;
        let pusher_x = world.get::<Position>(pusher).unwrap().0.x;
        assert!(
            pushed_x + RADIUS <= WALL_FACE + 1.0,
            "wall_first={wall_first}: pushed body sits {} px into the wall",
            pushed_x + RADIUS - WALL_FACE
        );
        assert!(
            pusher_x + 2.0 * RADIUS <= pushed_x + 1.0,
            "wall_first={wall_first}: pusher at {pusher_x} overlaps the pushed body at {pushed_x}"
        );
        let (listed, clamps) = arrival_counts(&world);
        assert!(listed > 0 && clamps > 0, "the arrival pass did not run");
    }
}

/// Two bodies in free fall with nothing in reach, one per integration path:
/// a collider body (substeps) and a collider-less one (`integrate_loose_bodies`).
fn spawn_free_fallers(world: &mut World, x: f32) -> [Entity; 2] {
    let ball = world.spawn();
    world.insert(ball, Position(Vec2::new(x, 0.0)));
    world.insert(ball, Velocity(Vec2::new(60.0, 0.0)));
    world.insert(ball, Collider::circle(7.5));
    world.insert(ball, RigidBody::dynamic());
    let loose = world.spawn();
    world.insert(loose, Position(Vec2::new(x + 200.0, 0.0)));
    world.insert(loose, Velocity(Vec2::new(60.0, 0.0)));
    world.insert(loose, RigidBody::dynamic());
    [ball, loose]
}

fn body_bits(world: &World, bodies: &[Entity]) -> Vec<u32> {
    bodies
        .iter()
        .flat_map(|&body| {
            let position = world.get::<Position>(body).unwrap().0;
            let velocity = world.get::<Velocity>(body).unwrap().0;
            [position.x, position.y, velocity.x, velocity.y].map(f32::to_bits)
        })
        .collect()
}

/// Step-bound scene (D-094): a five-ball column on a static floor under
/// gravity, still awake when the measured steps begin, with the two free
/// fallers beside it. Ten steps at 1/60 s, then 20 of `dt`; returns every
/// body's position and velocity bits.
fn step_bound_scene(max_step_dt: f32, dt: f32) -> Vec<u32> {
    const RADIUS: f32 = 7.5;
    let mut world = seed_world();
    {
        let config = world.get_resource_mut::<PhysicsConfig>().unwrap();
        config.gravity = Vec2::new(0.0, 900.0);
        config.max_step_dt = max_step_dt;
    }
    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(0.0, 520.0)));
    world.insert(floor, Collider::aabb(Vec2::new(100.0, 20.0)));
    world.insert(floor, RigidBody::r#static());
    let mut bodies: Vec<Entity> = (0..5)
        .map(|i| {
            let body = world.spawn();
            let y = 500.0 - RADIUS - 2.0 * RADIUS * i as f32;
            world.insert(body, Position(Vec2::new(0.0, y)));
            world.insert(body, Velocity(Vec2::ZERO));
            world.insert(body, Collider::circle(RADIUS));
            world.insert(body, RigidBody::dynamic());
            body
        })
        .collect();
    bodies.extend(spawn_free_fallers(&mut world, 300.0));

    for _ in 0..10 {
        physics_step(&mut world);
    }
    world.get_resource_mut::<Time>().unwrap().advance_frame(dt);
    for _ in 0..20 {
        physics_step(&mut world);
    }
    body_bits(&world, &bodies)
}

#[test]
fn slow_frame_advances_only_the_step_bound() {
    // D-094: handed the 0.1 s dt cap of D-088, each call advances
    // `max_step_dt` and drops the rest, on both integration paths.
    const STEPS: usize = 3;
    let bound = PhysicsConfig::default().max_step_dt;
    let run = |dt: f32| {
        let mut world = seed_world();
        world.get_resource_mut::<PhysicsConfig>().unwrap().gravity = Vec2::new(0.0, 900.0);
        let fallers = spawn_free_fallers(&mut world, 0.0);
        world.get_resource_mut::<Time>().unwrap().advance_frame(dt);
        for _ in 0..STEPS {
            physics_step(&mut world);
        }
        let state = fallers.map(|body| {
            (
                world.get::<Position>(body).unwrap().0,
                world.get::<Velocity>(body).unwrap().0,
            )
        });
        (state, body_bits(&world, &fallers))
    };

    let (slow, slow_bits) = run(0.1);
    let (_, bound_bits) = run(bound);
    assert_eq!(slow_bits, bound_bits, "a 0.1 s dt is not a {bound} s step");

    let elapsed = STEPS as f32 * bound;
    for (start_x, (position, velocity)) in [0.0, 200.0].into_iter().zip(slow) {
        assert!(
            (position.x - start_x - 60.0 * elapsed).abs() < 1.0e-3,
            "advanced {} px in x, not {elapsed} s of 60 px/s",
            position.x - start_x
        );
        assert!(
            (velocity.y - 900.0 * elapsed).abs() < 1.0e-2,
            "fell to {} px/s, not {elapsed} s of gravity",
            velocity.y
        );
    }
}

#[test]
fn step_bound_off_takes_the_whole_dt_as_before() {
    // `max_step_dt <= 0` is unbounded. The hash (FNV-1a over the scene's
    // position and velocity bits) is from the tree before the bound existed.
    const BEFORE_D094: u64 = 0x070b_6b82_ad91_b1fb;
    let hash = |bits: &[u32]| {
        bits.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, &bits| {
            (hash ^ u64::from(bits)).wrapping_mul(0x0000_0100_0000_01b3)
        })
    };
    for off in [0.0, -1.0] {
        let unbounded = hash(&step_bound_scene(off, 0.1));
        assert_eq!(
            unbounded, BEFORE_D094,
            "max_step_dt = {off}: {unbounded:#018x}"
        );
    }
    let bounded = hash(&step_bound_scene(PhysicsConfig::default().max_step_dt, 0.1));
    assert_ne!(
        bounded, BEFORE_D094,
        "the default bound left a 0.1 s step alone"
    );
}

#[test]
fn step_bound_is_invisible_at_a_sixtieth() {
    // The pinned 1/60 s step of benchmarks, smoke runs and the pixel test
    // (D-088) must not see the bound: default and off agree bit for bit.
    let bound = PhysicsConfig::default().max_step_dt;
    assert_eq!(
        step_bound_scene(bound, 1.0 / 60.0),
        step_bound_scene(0.0, 1.0 / 60.0)
    );
}

/// A body with `Position`, `Velocity`, `Collider` and `RigidBody`, so
/// kinematic and dynamic bodies share one archetype and proxy order is spawn
/// order.
fn spawn_body(
    world: &mut World,
    body: RigidBody,
    collider: Collider,
    position: Vec2,
    velocity: Vec2,
) -> Entity {
    let entity = world.spawn();
    world.insert(entity, Position(position));
    world.insert(entity, Velocity(velocity));
    world.insert(entity, collider);
    world.insert(entity, body);
    entity
}

fn spawn_kinematic(
    world: &mut World,
    collider: Collider,
    position: Vec2,
    velocity: Vec2,
) -> Entity {
    spawn_body(world, RigidBody::kinematic(), collider, position, velocity)
}

fn spawn_ball(world: &mut World, position: Vec2) -> Entity {
    spawn_body(
        world,
        RigidBody::dynamic(),
        Collider::circle(10.0),
        position,
        Vec2::ZERO,
    )
}

fn position_bits(world: &World, body: Entity) -> [u32; 2] {
    world
        .get::<Position>(body)
        .unwrap()
        .0
        .to_array()
        .map(f32::to_bits)
}

fn is_sleeping(world: &World, body: Entity) -> bool {
    world
        .get_resource::<PhysicsBuffers>()
        .unwrap()
        .is_sleeping(body)
}

/// Position bits of a kinematic body after `steps` steps of 1/60 s in a
/// world that holds nothing else, under `gravity`.
fn kinematic_alone(
    collider: Collider,
    start: Vec2,
    velocity: Vec2,
    gravity: Vec2,
    steps: usize,
) -> [u32; 2] {
    let mut world = seed_world();
    world.get_resource_mut::<PhysicsConfig>().unwrap().gravity = gravity;
    let body = spawn_kinematic(&mut world, collider, start, velocity);
    for _ in 0..steps {
        physics_step(&mut world);
    }
    position_bits(&world, body)
}

/// Every collision event sent by the last step, flushing the queue.
fn drain_events(world: &mut World) -> Vec<CollisionEvent> {
    let events = world
        .get_resource_mut::<EventQueue<CollisionEvent>>()
        .unwrap();
    let sent = events.iter_current().copied().collect();
    events.flush();
    sent
}

#[test]
fn kinematic_body_moves_by_its_velocity_without_gravity() {
    // Gravity, falling bodies and a floor elsewhere leave its path alone.
    let gravity = Vec2::new(0.0, 900.0);
    let velocity = Vec2::new(60.0, -30.0);
    let collider = Collider::aabb(Vec2::splat(12.0));
    let mut world = seed_world();
    world.get_resource_mut::<PhysicsConfig>().unwrap().gravity = gravity;
    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(0.0, 400.0)));
    world.insert(floor, Collider::aabb(Vec2::new(200.0, 8.0)));
    world.insert(floor, RigidBody::r#static());
    for i in 0..4 {
        spawn_ball(&mut world, Vec2::new(-150.0 + 30.0 * i as f32, 300.0));
    }
    let body = spawn_kinematic(&mut world, collider, Vec2::ZERO, velocity);
    for _ in 0..60 {
        physics_step(&mut world);
    }
    let position = world.get::<Position>(body).unwrap().0;
    assert!(
        (position - velocity).length() < 1.0e-3,
        "one second at {velocity:?} ended at {position:?}"
    );
    assert_eq!(
        world.get::<Velocity>(body).unwrap().0,
        velocity,
        "the step changed a kinematic velocity"
    );
    assert_eq!(
        position_bits(&world, body),
        kinematic_alone(collider, Vec2::ZERO, velocity, gravity, 60),
        "the kinematic body left the path it takes alone"
    );
}

#[test]
fn kinematic_body_pushes_a_dynamic_body_and_is_never_pushed() {
    let collider = Collider::aabb(Vec2::splat(12.0));
    let velocity = Vec2::new(150.0, 0.0);
    let mut world = seed_world();
    let body = spawn_kinematic(&mut world, collider, Vec2::ZERO, velocity);
    let ball = spawn_ball(&mut world, Vec2::new(40.0, 0.0));
    let heavy = spawn_body(
        &mut world,
        RigidBody::dynamic().with_mass(1.0e6),
        Collider::circle(10.0),
        Vec2::new(40.0, 60.0),
        Vec2::ZERO,
    );
    // A second kinematic body drives into the heavy one from below.
    let lifter = spawn_kinematic(
        &mut world,
        collider,
        Vec2::new(40.0, 100.0),
        Vec2::new(0.0, -60.0),
    );
    for _ in 0..60 {
        physics_step(&mut world);
    }
    assert_eq!(
        position_bits(&world, body),
        kinematic_alone(collider, Vec2::ZERO, velocity, Vec2::ZERO, 60),
        "the pushed ball moved the kinematic body"
    );
    assert_eq!(
        position_bits(&world, lifter),
        kinematic_alone(
            collider,
            Vec2::new(40.0, 100.0),
            Vec2::new(0.0, -60.0),
            Vec2::ZERO,
            60
        ),
        "a heavy body moved the kinematic body"
    );
    let face = world.get::<Position>(body).unwrap().0.x + 12.0;
    let ball_x = world.get::<Position>(ball).unwrap().0.x;
    assert!(
        ball_x - 10.0 > face - 1.0,
        "the ball sank into the kinematic body: ball {ball_x}, face {face}"
    );
    assert!(
        world.get::<Velocity>(ball).unwrap().0.x > 100.0,
        "the ball was not pushed along"
    );
    let heavy_y = world.get::<Position>(heavy).unwrap().0.y;
    let top = world.get::<Position>(lifter).unwrap().0.y - 12.0;
    assert!(
        heavy_y + 10.0 < top + 1.0,
        "the heavy body sank into the lifter: heavy {heavy_y}, top {top}"
    );
}

#[test]
fn kinematic_contact_event_names_the_dynamic_body_as_a() {
    for kinematic_first in [true, false] {
        let mut world = seed_world();
        let spawn = |world: &mut World| {
            spawn_kinematic(
                world,
                Collider::aabb(Vec2::splat(12.0)),
                Vec2::ZERO,
                Vec2::new(150.0, 0.0),
            )
        };
        let (body, ball) = if kinematic_first {
            let body = spawn(&mut world);
            (body, spawn_ball(&mut world, Vec2::new(40.0, 0.0)))
        } else {
            let ball = spawn_ball(&mut world, Vec2::new(40.0, 0.0));
            (spawn(&mut world), ball)
        };
        let mut seen = 0;
        for _ in 0..30 {
            physics_step(&mut world);
            for event in drain_events(&mut world) {
                assert_eq!(
                    event.a, ball,
                    "a is not the pushed body (kinematic first: {kinematic_first})"
                );
                assert_eq!(event.b, Some(body));
                assert!(
                    event.normal.x > 0.99,
                    "normal {:?} is not the push (kinematic first: {kinematic_first})",
                    event.normal
                );
                seen += 1;
            }
        }
        assert!(
            seen > 0,
            "no contact event (kinematic first: {kinematic_first})"
        );
    }
}

#[test]
fn kinematic_body_passes_static_bodies_tiles_and_kinematic_bodies() {
    let mut world = seed_world();
    world.get_resource_mut::<TilemapRegistry>().unwrap().insert(
        "strip".into(),
        TilemapData {
            tile_width: 16,
            tile_height: 16,
            width: 10,
            height: 1,
            tileset: vec!["solid".into()],
            object_layers: Vec::new(),
            terrain: TerrainProps::default(),
            layers: vec![TilemapLayer {
                name: "solid".into(),
                kind: LayerKind::Collision,
                tiles: vec![-1, -1, -1, -1, -1, 0, -1, -1, -1, -1],
            }],
        },
    );
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("strip", Vec2::ZERO));
    let wall = world.spawn();
    world.insert(wall, Position(Vec2::new(40.0, 8.0)));
    world.insert(wall, Collider::aabb(Vec2::splat(8.0)));
    world.insert(wall, RigidBody::r#static());
    let collider = Collider::aabb(Vec2::splat(6.0));
    let mover = (Vec2::new(0.0, 8.0), Vec2::new(150.0, 0.0));
    let other = (Vec2::new(120.0, 8.0), Vec2::new(-50.0, 0.0));
    let body = spawn_kinematic(&mut world, collider, mover.0, mover.1);
    let oncoming = spawn_kinematic(&mut world, Collider::circle(6.0), other.0, other.1);
    for step in 0..60 {
        physics_step(&mut world);
        assert!(
            drain_events(&mut world).is_empty(),
            "a kinematic body sent an event at step {step}"
        );
        assert_eq!(
            world
                .get_resource::<PhysicsBuffers>()
                .unwrap()
                .contact_count(),
            0,
            "a kinematic body made a contact at step {step}"
        );
    }
    assert_eq!(
        position_bits(&world, body),
        kinematic_alone(collider, mover.0, mover.1, Vec2::ZERO, 60)
    );
    assert_eq!(
        position_bits(&world, oncoming),
        kinematic_alone(Collider::circle(6.0), other.0, other.1, Vec2::ZERO, 60)
    );
    assert!(
        world.get::<Position>(body).unwrap().0.x > 140.0,
        "the kinematic body stopped"
    );
}

#[test]
fn kinematic_body_moving_into_a_sleeping_body_wakes_it() {
    let mut world = seed_world();
    let body = spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::splat(12.0)),
        Vec2::ZERO,
        Vec2::ZERO,
    );
    let ball = spawn_ball(&mut world, Vec2::new(60.0, 0.0));
    for _ in 0..60 {
        physics_step(&mut world);
    }
    assert!(is_sleeping(&world, ball), "the idle ball never slept");
    world.get_mut::<Velocity>(body).unwrap().0 = Vec2::new(150.0, 0.0);
    let mut woke = false;
    for step in 0..60 {
        physics_step(&mut world);
        woke |= !is_sleeping(&world, ball);
        let face = world.get::<Position>(body).unwrap().0.x + 12.0;
        let ball_x = world.get::<Position>(ball).unwrap().0.x;
        assert!(
            ball_x > face,
            "passed the ball at step {step}: ball {ball_x}, face {face}"
        );
    }
    assert!(woke, "the kinematic body never woke the ball");
    assert!(
        world.get::<Position>(ball).unwrap().0.x > 150.0,
        "the ball was not pushed"
    );
}

#[test]
fn kinematic_body_moving_away_from_a_resting_body_wakes_it() {
    let mut world = seed_world();
    world.get_resource_mut::<PhysicsConfig>().unwrap().gravity = Vec2::new(0.0, 900.0);
    let platform = spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::new(40.0, 8.0)),
        Vec2::new(0.0, 100.0),
        Vec2::ZERO,
    );
    let rider = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::aabb(Vec2::splat(8.0)),
        Vec2::new(0.0, 84.2),
        Vec2::ZERO,
    );
    for _ in 0..150 {
        physics_step(&mut world);
    }
    assert!(
        is_sleeping(&world, rider),
        "the rider never slept on the still platform"
    );
    let rest_y = world.get::<Position>(rider).unwrap().0.y;
    // The platform drops away, below the sleep threshold.
    world.get_mut::<Velocity>(platform).unwrap().0 = Vec2::new(0.0, 10.0);
    physics_step(&mut world);
    assert!(
        !is_sleeping(&world, rider),
        "the platform left without waking the rider"
    );
    for _ in 0..59 {
        physics_step(&mut world);
    }
    let rider_y = world.get::<Position>(rider).unwrap().0.y;
    assert!(
        rider_y > rest_y + 9.0,
        "the rider stayed behind: {rest_y} to {rider_y}"
    );
}

/// A kinematic box at `speed` walks into a ball asleep 2 px ahead of it; the
/// ball's centre stays ahead of the box's leading face throughout.
fn kinematic_walks_into_a_sleeper(speed: f32) {
    let mut world = seed_world();
    let body = spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::splat(12.0)),
        Vec2::ZERO,
        Vec2::ZERO,
    );
    let ball = spawn_ball(&mut world, Vec2::new(24.0, 0.0));
    for _ in 0..60 {
        physics_step(&mut world);
    }
    assert!(is_sleeping(&world, ball), "the idle ball never slept");
    world.get_mut::<Velocity>(body).unwrap().0 = Vec2::new(speed, 0.0);
    let mut woke = false;
    for step in 0..240 {
        physics_step(&mut world);
        woke |= !is_sleeping(&world, ball);
        let face = world.get::<Position>(body).unwrap().0.x + 12.0;
        let ball_x = world.get::<Position>(ball).unwrap().0.x;
        assert!(
            ball_x > face,
            "at {speed} px/s the box passed the ball at step {step}: ball {ball_x}, face {face}"
        );
    }
    assert!(woke, "at {speed} px/s the box never woke the ball");
    let ball_x = world.get::<Position>(ball).unwrap().0.x;
    assert!(
        ball_x > 24.0 + 4.0 * speed - 4.0,
        "at {speed} px/s the ball was not pushed: {ball_x}"
    );
}

#[test]
fn kinematic_body_wakes_a_sleeper_at_and_under_the_sleep_threshold() {
    assert_eq!(PhysicsConfig::default().sleep_threshold, 20.0);
    // half the threshold, then the threshold itself; the helper's messages name the speed
    for speed in [10.0, 20.0] {
        kinematic_walks_into_a_sleeper(speed);
    }
}

/// A box resting on a kinematic platform that rises at 10 px/s under
/// gravity stays awake for 2 s at `time_to_sleep`.
fn rides_a_rising_platform(time_to_sleep: f32) {
    let mut world = seed_world();
    {
        let config = world.get_resource_mut::<PhysicsConfig>().unwrap();
        config.gravity = Vec2::new(0.0, 900.0);
        config.time_to_sleep = time_to_sleep;
    }
    let platform = spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::new(40.0, 8.0)),
        Vec2::new(0.0, 100.0),
        Vec2::new(0.0, -10.0),
    );
    let rider = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::aabb(Vec2::splat(8.0)),
        Vec2::new(0.0, 84.2),
        Vec2::ZERO,
    );
    for step in 0..120 {
        physics_step(&mut world);
        assert!(
            !is_sleeping(&world, rider),
            "slept on the rising platform at step {step} (time_to_sleep {time_to_sleep})"
        );
    }
    let top = world.get::<Position>(platform).unwrap().0.y - 8.0;
    let bottom = world.get::<Position>(rider).unwrap().0.y + 8.0;
    assert!(
        (top - bottom).abs() < 1.0,
        "the rider left the platform: top {top}, bottom {bottom}"
    );
}

#[test]
fn body_on_a_rising_kinematic_platform_stays_awake() {
    rides_a_rising_platform(PhysicsConfig::default().time_to_sleep);
}

#[test]
fn body_on_a_rising_kinematic_platform_stays_awake_when_time_to_sleep_is_under_a_step() {
    rides_a_rising_platform(0.01);
}

#[test]
fn body_on_a_rising_kinematic_platform_stays_awake_when_time_to_sleep_is_zero() {
    rides_a_rising_platform(0.0);
}

#[test]
fn persistent_pairs_match_fresh_contacts_with_kinematic_bodies() {
    use crate::Pcg32;

    let mut checked = 0;
    for seed in 0..4 {
        let mut rng = Pcg32::seeded(0x0049 + seed);
        let mut world = seed_world();
        let (bottom, top) = spawn_sleeping_stack(&mut world);
        settle_to_sleep(&mut world, &[bottom, top]);
        let buffers = world.get_resource_mut::<PhysicsBuffers>().unwrap();
        buffers.check_pair_contacts = true;
        buffers.check_warm_starts();
        let config = world.get_resource_mut::<PhysicsConfig>().unwrap();
        config.substeps = [1, 2, 4, 8][seed as usize % 4];
        config.broadphase_cell_size = [8.0, 16.0, 32.0][seed as usize % 3];
        for i in 0..30 {
            let position = Vec2::new(
                (i % 6) as f32 * 11.0 - 28.0 + rng.next_range(-1.0, 1.0),
                65.0 - (i / 6) as f32 * 11.0 + rng.next_range(-1.0, 1.0),
            );
            let collider = if i % 3 == 0 {
                Collider::aabb(Vec2::splat(5.0))
            } else {
                Collider::circle(5.0)
            };
            let speed = rng.next_range(0.0, 80.0);
            spawn_body(
                &mut world,
                RigidBody::dynamic(),
                collider,
                position,
                rng.next_unit_vec2() * speed,
            );
        }
        // Kinematic bodies cross the pile and the sleeping stack, one still.
        for i in 0..5 {
            let velocity = if i == 0 {
                Vec2::ZERO
            } else {
                rng.next_unit_vec2() * rng.next_range(20.0, 240.0)
            };
            let collider = if i % 2 == 0 {
                Collider::aabb(Vec2::new(12.0, 4.0))
            } else {
                Collider::circle(7.0)
            };
            let start = Vec2::new(rng.next_range(-60.0, 60.0), rng.next_range(0.0, 110.0));
            spawn_kinematic(&mut world, collider, start, velocity);
        }
        for _ in 0..40 {
            physics_step(&mut world);
            drain_events(&mut world);
        }
        checked += world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .checked_substeps;
    }
    assert_eq!(
        checked, 600,
        "every substep must run the equivalence oracle"
    );
}

#[test]
fn collider_less_kinematic_and_sensor_bodies_move_by_their_velocity() {
    for (kind, body) in [
        ("kinematic", RigidBody::kinematic()),
        ("sensor", RigidBody::sensor()),
    ] {
        let mut world = seed_world();
        world.get_resource_mut::<PhysicsConfig>().unwrap().gravity = Vec2::new(0.0, 900.0);
        let velocity = Vec2::new(60.0, -30.0);
        let loose = world.spawn();
        world.insert(loose, Position(Vec2::ZERO));
        world.insert(loose, Velocity(velocity));
        world.insert(loose, body);
        for _ in 0..30 {
            physics_step(&mut world);
        }
        let position = world.get::<Position>(loose).unwrap().0;
        assert!(
            (position - velocity * 0.5).length() < 1.0e-3,
            "{kind}: half a second at {velocity:?} ended at {position:?}"
        );
        assert_eq!(
            world.get::<Velocity>(loose).unwrap().0,
            velocity,
            "{kind}: its velocity"
        );
    }
}

#[test]
fn teleport_moves_a_body_without_a_slide() {
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    let start = world.get::<Position>(top).unwrap().0;
    world.insert(top, PrevPosition(start));
    world.insert(top, Transform::from_position(start));
    settle_to_sleep(&mut world, &[bottom, top]);
    let at = Vec2::new(40.0, -50.0);
    teleport(&mut world, top, at);
    assert_eq!(world.get::<Position>(top).unwrap().0, at);
    assert_eq!(world.get::<PrevPosition>(top).unwrap().0, at);
    assert_eq!(world.get::<Transform>(top).unwrap().position, at);
    assert_eq!(world.get::<Velocity>(top).unwrap().0, Vec2::ZERO);
    assert!(!is_sleeping(&world, top), "a teleported sleeper wakes");
    // Drawn at the point half a step on, and after the next step near it,
    // never between the old point and the new.
    let mut time = Time::new();
    time.advance_frame(0.5 / 60.0);
    assert_eq!(time.alpha(), 0.5);
    world.insert_resource(time);
    crate::physics::physics_sync(&mut world);
    assert_eq!(world.get::<Transform>(top).unwrap().position, at);
    world.resource_mut::<Time>().advance_frame(0.5 / 60.0);
    crate::physics::physics_prev_snapshot(&mut world);
    physics_step(&mut world);
    crate::physics::physics_sync(&mut world);
    let drawn = world.get::<Transform>(top).unwrap().position;
    assert!(
        drawn.distance(at) < 1.0,
        "drawn at {drawn} a step after a teleport to {at}"
    );
}

#[test]
fn gravity_scale_scales_a_fall() {
    const G: f32 = 900.0;
    const STEPS: usize = 60;
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, G);
    let substeps = world.resource::<PhysicsConfig>().substeps as usize;
    let bodies: Vec<(f32, Entity, Entity)> = [0.0, 0.5, 1.0, 2.0, -1.0]
        .into_iter()
        .enumerate()
        .map(|(i, scale)| {
            let at = Vec2::new(100.0 * i as f32, 0.0);
            let body = RigidBody::dynamic().with_gravity_scale(scale);
            let solid = spawn_body(&mut world, body, Collider::circle(4.0), at, Vec2::ZERO);
            let loose = world.spawn_with((Position(at), Velocity(Vec2::ZERO), body));
            (scale, solid, loose)
        })
        .collect();
    for _ in 0..STEPS {
        physics_step(&mut world);
    }
    // Each integration adds the scaled gravity, then moves: n of them of
    // `h` from rest fall `g · s · h² · n (n + 1) / 2`. A body with a
    // collider is integrated each substep, a loose one once a step.
    let fall =
        |scale: f32, n: usize, h: f64| f64::from(G * scale) * h * h * (n * (n + 1)) as f64 / 2.0;
    let dt = 1.0 / 60.0;
    for (scale, solid, loose) in bodies {
        for (entity, expected, what) in [
            (
                solid,
                fall(scale, STEPS * substeps, dt / substeps as f64),
                "body",
            ),
            (loose, fall(scale, STEPS, dt), "loose body"),
        ] {
            let y = f64::from(world.get::<Position>(entity).unwrap().0.y);
            assert!(
                (y - expected).abs() <= 1e-3 * expected.abs(),
                "a {what} at scale {scale} fell {y}, the closed form {expected}"
            );
        }
    }
}

#[test]
fn proxy_stays_80_bytes_with_the_kinematic_flag() {
    assert_eq!(std::mem::size_of::<Proxy>(), 80);
}

/// Every sensor entry sent by the last step, flushing the queue, as
/// `(sensor, other, tile)`: its point set to the origin.
fn drain_sensor_events(world: &mut World) -> Vec<SensorEntered> {
    let events = world
        .get_resource_mut::<EventQueue<SensorEntered>>()
        .unwrap();
    let sent = events
        .iter_current()
        .map(|event| event.with_point(Vec2::ZERO))
        .collect();
    events.flush();
    sent
}

/// Every sensor entry sent by the last step, its point kept, flushing the
/// queue.
fn drain_sensor_entries(world: &mut World) -> Vec<SensorEntered> {
    let events = world.resource_mut::<EventQueue<SensorEntered>>();
    let sent = events.iter_current().copied().collect();
    events.flush();
    sent
}

/// Every sensor exit sent by the last step, flushing the queue.
fn drain_sensor_exits(world: &mut World) -> Vec<SensorExited> {
    let events = world.resource_mut::<EventQueue<SensorExited>>();
    let sent = events.iter_current().copied().collect();
    events.flush();
    sent
}

fn spawn_sensor(world: &mut World, collider: Collider, position: Vec2, velocity: Vec2) -> Entity {
    spawn_body(world, RigidBody::sensor(), collider, position, velocity)
}

fn spawn_static(world: &mut World, collider: Collider, position: Vec2) -> Entity {
    let entity = world.spawn();
    world.insert(entity, Position(position));
    world.insert(entity, collider);
    world.insert(entity, RigidBody::r#static());
    entity
}

/// 16 px tiles, `width` wide, every layer a collision layer.
fn map_data(width: u32, layers: Vec<Vec<i32>>) -> TilemapData {
    TilemapData {
        tile_width: 16,
        tile_height: 16,
        width,
        height: layers[0].len() as u32 / width,
        tileset: vec!["solid".into()],
        object_layers: Vec::new(),
        terrain: TerrainProps::default(),
        layers: layers
            .into_iter()
            .enumerate()
            .map(|(index, tiles)| TilemapLayer {
                name: format!("solid{index}"),
                kind: LayerKind::Collision,
                tiles,
            })
            .collect(),
    }
}

fn spawn_map(
    world: &mut World,
    id: &str,
    origin: Vec2,
    width: u32,
    layers: Vec<Vec<i32>>,
) -> Entity {
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert(id.into(), map_data(width, layers));
    let map = world.spawn();
    world.insert(map, TilemapInstance::new(id, origin));
    map
}

#[test]
fn sensor_moves_by_its_velocity_and_bodies_pass_through_it() {
    let collider = Collider::aabb(Vec2::splat(12.0));
    let velocity = Vec2::new(60.0, 0.0);
    let alone = {
        let mut world = seed_world();
        let sensor = spawn_sensor(&mut world, collider, Vec2::ZERO, velocity);
        for _ in 0..60 {
            physics_step(&mut world);
        }
        position_bits(&world, sensor)
    };
    let mut world = seed_world();
    let sensor = spawn_sensor(&mut world, collider, Vec2::ZERO, velocity);
    let ball = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(10.0),
        Vec2::new(100.0, 0.0),
        Vec2::new(-150.0, 0.0),
    );
    let mut entered = Vec::new();
    for step in 0..60 {
        physics_step(&mut world);
        assert!(
            drain_events(&mut world).is_empty(),
            "a sensor made a contact at step {step}"
        );
        entered.extend(drain_sensor_events(&mut world));
    }
    assert_eq!(
        position_bits(&world, sensor),
        alone,
        "the ball moved the sensor"
    );
    assert_eq!(entered, [SensorEntered::new(sensor, Some(ball))]);
    let ball_x = world.get::<Position>(ball).unwrap().0.x;
    assert!(
        (ball_x + 50.0).abs() < 1.0e-2,
        "the ball did not pass through: {ball_x}"
    );
    assert_eq!(
        world.get::<Velocity>(ball).unwrap().0,
        Vec2::new(-150.0, 0.0)
    );
}

#[test]
fn sensor_enters_once_per_overlap_with_every_body_kind_and_a_tile() {
    let mut world = seed_world();
    let sensor = spawn_sensor(
        &mut world,
        Collider::aabb(Vec2::splat(6.0)),
        Vec2::new(-20.0, 0.0),
        Vec2::new(120.0, 0.0),
    );
    let dynamic = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(5.0),
        Vec2::new(20.0, 0.0),
        Vec2::ZERO,
    );
    let kinematic = spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(50.0, 0.0),
        Vec2::ZERO,
    );
    let fixed = spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(80.0, 0.0),
    );
    let sleeper = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(5.0),
        Vec2::new(110.0, 0.0),
        Vec2::ZERO,
    );
    // One solid tile, x 144 to 160 and y -8 to 8.
    let mut strip = vec![-1; 10];
    strip[9] = 0;
    spawn_map(&mut world, "strip", Vec2::new(0.0, -8.0), 10, vec![strip]);
    let mut entered = Vec::new();
    let mut asleep_at_entry = false;
    for _ in 0..120 {
        physics_step(&mut world);
        for event in drain_sensor_events(&mut world) {
            if event.other == Some(sleeper) {
                asleep_at_entry = is_sleeping(&world, sleeper);
            }
            entered.push(event);
        }
    }
    assert_eq!(
        entered.iter().map(|event| event.other).collect::<Vec<_>>(),
        [
            Some(dynamic),
            Some(kinematic),
            Some(fixed),
            Some(sleeper),
            None
        ]
    );
    assert!(entered.iter().all(|event| event.sensor == sensor));
    assert!(
        asleep_at_entry,
        "the sleeper woke before the sensor reached it"
    );
}

#[test]
fn sensor_enters_again_after_separating() {
    let mut world = seed_world();
    let sensor = spawn_sensor(
        &mut world,
        Collider::aabb(Vec2::splat(6.0)),
        Vec2::ZERO,
        Vec2::new(60.0, 0.0),
    );
    let target = spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(20.0, 0.0),
    );
    let mut entered = Vec::new();
    for step in 0..120 {
        if step == 60 {
            world.get_mut::<Velocity>(sensor).unwrap().0 = Vec2::new(-60.0, 0.0);
        }
        physics_step(&mut world);
        entered.extend(drain_sensor_events(&mut world));
    }
    assert_eq!(entered, [SensorEntered::new(sensor, Some(target)); 2]);
}

#[test]
fn sensor_does_not_detect_sensors() {
    let mut world = seed_world();
    let first = spawn_sensor(&mut world, Collider::circle(10.0), Vec2::ZERO, Vec2::ZERO);
    let second = spawn_sensor(
        &mut world,
        Collider::aabb(Vec2::splat(8.0)),
        Vec2::new(5.0, 0.0),
        Vec2::ZERO,
    );
    let body = spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(2.0, 0.0),
    );
    physics_step(&mut world);
    assert_eq!(
        drain_sensor_events(&mut world),
        [
            SensorEntered::new(first, Some(body)),
            SensorEntered::new(second, Some(body))
        ]
    );
    for _ in 0..10 {
        physics_step(&mut world);
        assert!(drain_sensor_events(&mut world).is_empty());
    }
}

#[test]
fn sensor_spawned_overlapping_a_body_reports_it_on_the_first_step() {
    let mut world = seed_world();
    let body = spawn_ball(&mut world, Vec2::ZERO);
    let sensor = world.spawn_with(RigidBodyBundle::sensor(
        Position::new(3.0, 0.0),
        Collider::circle(4.0),
    ));
    physics_step(&mut world);
    assert_eq!(
        drain_sensor_events(&mut world),
        [SensorEntered::new(sensor, Some(body))]
    );
}

#[test]
fn swapping_which_entity_is_the_sensor_sends_one_event_for_the_new_sensor() {
    let mut world = seed_world();
    let a = spawn_sensor(
        &mut world,
        Collider::aabb(Vec2::splat(8.0)),
        Vec2::ZERO,
        Vec2::ZERO,
    );
    let b = spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(8.0)),
        Vec2::new(4.0, 0.0),
    );
    physics_step(&mut world);
    assert_eq!(
        drain_sensor_events(&mut world),
        [SensorEntered::new(a, Some(b))]
    );
    *world.get_mut::<RigidBody>(a).unwrap() = RigidBody::r#static();
    *world.get_mut::<RigidBody>(b).unwrap() = RigidBody::sensor();
    physics_step(&mut world);
    assert_eq!(
        drain_sensor_events(&mut world),
        [SensorEntered::new(b, Some(a))]
    );
    physics_step(&mut world);
    assert!(drain_sensor_events(&mut world).is_empty());
}

#[test]
fn the_only_sensor_turned_into_a_body_and_back_reports_again() {
    let mut world = seed_world();
    let sensor = spawn_sensor(&mut world, Collider::circle(6.0), Vec2::ZERO, Vec2::ZERO);
    let target = spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(5.0, 0.0),
    );
    let overlap = [SensorEntered::new(sensor, Some(target))];
    physics_step(&mut world);
    assert_eq!(drain_sensor_events(&mut world), overlap);
    *world.get_mut::<RigidBody>(sensor).unwrap() = RigidBody::r#static();
    physics_step(&mut world);
    assert!(drain_sensor_events(&mut world).is_empty());
    *world.get_mut::<RigidBody>(sensor).unwrap() = RigidBody::sensor();
    physics_step(&mut world);
    assert_eq!(drain_sensor_events(&mut world), overlap);
}

#[test]
fn sensor_on_a_tile_of_a_moving_map_sends_one_event() {
    let mut world = seed_world();
    let map = spawn_map(&mut world, "moving", Vec2::ZERO, 1, vec![vec![0]]);
    let sensor = spawn_sensor(
        &mut world,
        Collider::aabb(Vec2::new(20.0, 4.0)),
        Vec2::new(8.0, 8.0),
        Vec2::ZERO,
    );
    let mut entered = Vec::new();
    for _ in 0..10 {
        physics_step(&mut world);
        entered.extend(drain_sensor_events(&mut world));
        world.get_mut::<TilemapInstance>(map).unwrap().origin.x += 0.5;
    }
    let cell = TileHit {
        map,
        layer: 0,
        col: 0,
        row: 0,
    };
    assert_eq!(entered, [SensorEntered::new(sensor, None).with_tile(cell)]);
}

#[test]
fn sensor_sees_another_layers_tile_at_the_same_cell_as_new() {
    let mut world = seed_world();
    let map = spawn_map(&mut world, "layers", Vec2::ZERO, 1, vec![vec![0], vec![-1]]);
    let sensor = spawn_sensor(
        &mut world,
        Collider::circle(4.0),
        Vec2::new(8.0, 8.0),
        Vec2::ZERO,
    );
    let tile = |layer: usize| {
        [SensorEntered::new(sensor, None).with_tile(TileHit {
            map,
            layer,
            col: 0,
            row: 0,
        })]
    };
    physics_step(&mut world);
    assert_eq!(drain_sensor_events(&mut world), tile(0));
    physics_step(&mut world);
    assert!(drain_sensor_events(&mut world).is_empty());
    // The cell's solid tile now comes from the other layer.
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert("layers".into(), map_data(1, vec![vec![-1], vec![0]]));
    physics_step(&mut world);
    assert_eq!(drain_sensor_events(&mut world), tile(1));
}

#[test]
fn paused_clock_sends_no_sensor_events() {
    let mut world = seed_world();
    let sensor = spawn_sensor(
        &mut world,
        Collider::circle(6.0),
        Vec2::ZERO,
        Vec2::new(30.0, 0.0),
    );
    let target = spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(5.0, 0.0),
    );
    physics_step(&mut world);
    assert_eq!(
        drain_sensor_events(&mut world),
        [SensorEntered::new(sensor, Some(target))]
    );
    let position = position_bits(&world, sensor);
    world.get_resource_mut::<Time>().unwrap().advance_frame(0.0);
    for _ in 0..5 {
        physics_step(&mut world);
        assert!(drain_sensor_events(&mut world).is_empty());
    }
    assert_eq!(
        position_bits(&world, sensor),
        position,
        "a paused step moved the sensor"
    );
    world
        .get_resource_mut::<Time>()
        .unwrap()
        .advance_frame(1.0 / 60.0);
    physics_step(&mut world);
    assert!(
        drain_sensor_events(&mut world).is_empty(),
        "the pause forgot the pair"
    );
}

#[test]
fn sensor_events_follow_sensor_order_then_index_order() {
    let mut world = seed_world();
    let first = spawn_sensor(
        &mut world,
        Collider::aabb(Vec2::splat(30.0)),
        Vec2::new(8.0, 8.0),
        Vec2::ZERO,
    );
    let second = spawn_sensor(
        &mut world,
        Collider::circle(30.0),
        Vec2::new(8.0, 8.0),
        Vec2::ZERO,
    );
    let left = spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(-10.0, 0.0),
    );
    let right = spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(20.0, 0.0),
    );
    let map = spawn_map(&mut world, "pair", Vec2::ZERO, 2, vec![vec![0, 0]]);
    physics_step(&mut world);
    let cell = |col: u32| TileHit {
        map,
        layer: 0,
        col,
        row: 0,
    };
    let expected: Vec<_> = [first, second]
        .into_iter()
        .flat_map(|sensor| {
            [
                SensorEntered::new(sensor, Some(left)),
                SensorEntered::new(sensor, Some(right)),
                SensorEntered::new(sensor, None).with_tile(cell(0)),
                SensorEntered::new(sensor, None).with_tile(cell(1)),
            ]
        })
        .collect();
    assert_eq!(drain_sensor_events(&mut world), expected);
}

#[test]
fn identical_runs_send_identical_sensor_events() {
    use crate::Pcg32;

    let run = || {
        let mut world = seed_world();
        world.get_resource_mut::<PhysicsConfig>().unwrap().gravity = Vec2::new(0.0, 900.0);
        let mut rng = Pcg32::seeded(0x5E);
        spawn_map(
            &mut world,
            "ground",
            Vec2::new(-80.0, 100.0),
            10,
            vec![vec![0; 10]],
        );
        for _ in 0..20 {
            let position = Vec2::new(rng.next_range(-70.0, 70.0), rng.next_range(-60.0, 60.0));
            let velocity = rng.next_unit_vec2() * rng.next_range(0.0, 120.0);
            let collider = Collider::circle(rng.next_range(3.0, 7.0));
            spawn_body(
                &mut world,
                RigidBody::dynamic(),
                collider,
                position,
                velocity,
            );
        }
        for _ in 0..4 {
            let position = Vec2::new(rng.next_range(-70.0, 70.0), rng.next_range(-60.0, 90.0));
            let velocity = rng.next_unit_vec2() * rng.next_range(20.0, 90.0);
            let collider = Collider::aabb(Vec2::splat(rng.next_range(6.0, 20.0)));
            spawn_sensor(&mut world, collider, position, velocity);
        }
        let mut entered = Vec::new();
        for _ in 0..90 {
            physics_step(&mut world);
            entered.extend(drain_sensor_events(&mut world));
            drain_events(&mut world);
        }
        entered
    };
    let first = run();
    assert!(first.len() > 4, "only {} sensor events", first.len());
    assert_eq!(first, run());
}

/// Substeps run by one step of a frame of `dt` under `config`, in a world
/// `spawn` fills.
fn substeps_in_one_step(config: PhysicsConfig, dt: f32, spawn: impl Fn(&mut World)) -> usize {
    let mut world = seed_world();
    *world.get_resource_mut::<PhysicsConfig>().unwrap() = config;
    spawn(&mut world);
    world.get_resource_mut::<Time>().unwrap().advance_frame(dt);
    physics_step(&mut world);
    world.get_resource::<PhysicsBuffers>().unwrap().substeps_run
}

#[test]
fn kinematic_world_runs_more_substeps_on_steps_over_a_sixtieth() {
    let default = PhysicsConfig::default();
    assert_eq!(default.substeps, 4);
    let bounded = PhysicsConfig {
        max_step_dt: 0.05,
        ..default
    };
    let single = PhysicsConfig {
        substeps: 1,
        ..default
    };
    // A still kinematic body counts as a moving one does.
    for velocity in [Vec2::new(30.0, 0.0), Vec2::ZERO] {
        let spawn = |world: &mut World| {
            spawn_ball(world, Vec2::new(60.0, 0.0));
            spawn_kinematic(
                world,
                Collider::aabb(Vec2::splat(12.0)),
                Vec2::ZERO,
                velocity,
            );
        };
        for (config, dt, expected) in [
            (default, 1.0 / 120.0, 4),
            (default, 1.0 / 60.0, 4),
            (default, 1.0 / 45.0, 6),
            (default, 1.0 / 30.0, 8),
            (default, 0.1, 8),
            (bounded, 0.05, 8),
            (single, 1.0 / 30.0, 2),
        ] {
            assert_eq!(
                substeps_in_one_step(config, dt, spawn),
                expected,
                "{} substeps, bound {}, dt {dt}, kinematic velocity {velocity:?}",
                config.substeps,
                config.max_step_dt
            );
        }
    }
}

#[test]
fn world_without_a_kinematic_proxy_keeps_its_substeps_on_long_steps() {
    let spawn = |world: &mut World| {
        spawn_static(
            world,
            Collider::aabb(Vec2::new(100.0, 8.0)),
            Vec2::new(0.0, 50.0),
        );
        spawn_map(world, "floor", Vec2::new(-32.0, 70.0), 4, vec![vec![0; 4]]);
        spawn_ball(world, Vec2::ZERO);
        spawn_sensor(
            world,
            Collider::circle(8.0),
            Vec2::new(40.0, 0.0),
            Vec2::new(30.0, 0.0),
        );
        // A kinematic body without a collider is no proxy.
        let loose = world.spawn();
        world.insert(loose, Position(Vec2::new(-40.0, 0.0)));
        world.insert(loose, Velocity(Vec2::new(30.0, 0.0)));
        world.insert(loose, RigidBody::kinematic());
    };
    for dt in [1.0 / 30.0, 0.1] {
        assert_eq!(
            substeps_in_one_step(PhysicsConfig::default(), dt, spawn),
            4,
            "dt {dt}"
        );
    }
}

/// A kinematic box walks at 10 px/s for 4 s, at frame dt `dt`, into a ball
/// asleep 1 px ahead of it with a row of `sleepers` more ahead of that ball,
/// each asleep 1 px from the last. The pressed ball never sinks more than
/// 1 px into the box; returns the step at which each of the row first woke.
fn kinematic_press_into_sleepers(dt: f32, sleepers: usize) -> Vec<Option<usize>> {
    let mut world = seed_world();
    let body = spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::splat(12.0)),
        Vec2::ZERO,
        Vec2::ZERO,
    );
    let pressed = spawn_ball(&mut world, Vec2::new(23.0, 0.0));
    let row: Vec<Entity> = (1..=sleepers)
        .map(|i| spawn_ball(&mut world, Vec2::new(23.0 + 21.0 * i as f32, 0.0)))
        .collect();
    for _ in 0..60 {
        physics_step(&mut world);
    }
    assert!(
        is_sleeping(&world, pressed) && row.iter().all(|&ball| is_sleeping(&world, ball)),
        "the idle row never slept"
    );
    world.get_mut::<Velocity>(body).unwrap().0 = Vec2::new(10.0, 0.0);
    world.get_resource_mut::<Time>().unwrap().advance_frame(dt);
    let mut woke = vec![None; sleepers];
    for step in 0..(4.0 / dt).round() as usize {
        physics_step(&mut world);
        drain_events(&mut world);
        let face = world.get::<Position>(body).unwrap().0.x + 12.0;
        let sink = face - (world.get::<Position>(pressed).unwrap().0.x - 10.0);
        assert!(
            sink <= 1.0,
            "at dt {dt} the pressed ball sank {sink} px into the box at step {step}"
        );
        for (first, &ball) in woke.iter_mut().zip(&row) {
            if first.is_none() && !is_sleeping(&world, ball) {
                *first = Some(step);
            }
        }
    }
    woke
}

#[test]
fn kinematic_press_wakes_the_sleeper_ahead_of_the_pressed_body() {
    for dt in [1.0 / 60.0, 1.0 / 30.0] {
        let woke = kinematic_press_into_sleepers(dt, 1);
        assert!(woke[0].is_some(), "at dt {dt} the sleeper ahead never woke");
    }
}

#[test]
fn kinematic_press_wakes_a_row_of_sleepers_in_order() {
    for dt in [1.0 / 60.0, 1.0 / 30.0] {
        let woke = kinematic_press_into_sleepers(dt, 3);
        assert!(
            woke.iter().all(Option::is_some),
            "at dt {dt} a sleeper never woke: {woke:?}"
        );
        assert!(
            woke.windows(2).all(|pair| pair[0] <= pair[1]),
            "at dt {dt} the row woke out of order: {woke:?}"
        );
    }
}

/// A ball moving at 10 px/s, half the sleep threshold, arrives at a ball
/// asleep ahead of it; the sleeper stays asleep for 2 s.
fn slow_arrival_leaves_the_sleeper_asleep(world: &mut World, mover: Entity, sleeper: Entity) {
    for _ in 0..60 {
        physics_step(world);
    }
    assert!(
        is_sleeping(world, mover) && is_sleeping(world, sleeper),
        "the idle bodies never slept"
    );
    world.get_mut::<Velocity>(mover).unwrap().0 = Vec2::new(10.0, 0.0);
    let start = world.get::<Position>(mover).unwrap().0.x;
    for step in 0..120 {
        physics_step(world);
        drain_events(world);
        assert!(
            is_sleeping(world, sleeper),
            "the slow arrival woke the sleeper at step {step}"
        );
    }
    assert!(
        world.get::<Position>(mover).unwrap().0.x > start + 0.5,
        "the slow body never moved"
    );
}

#[test]
fn slow_body_without_a_kinematic_press_leaves_a_sleeper_asleep() {
    let mut world = seed_world();
    let mover = spawn_ball(&mut world, Vec2::new(23.0, 0.0));
    let sleeper = spawn_ball(&mut world, Vec2::new(44.0, 0.0));
    slow_arrival_leaves_the_sleeper_asleep(&mut world, mover, sleeper);
}

#[test]
fn still_kinematic_body_carries_no_wake_through_a_body_touching_it() {
    // Both boxes rest on a still kinematic platform under gravity.
    let mut world = seed_world();
    world.get_resource_mut::<PhysicsConfig>().unwrap().gravity = Vec2::new(0.0, 900.0);
    spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::new(100.0, 8.0)),
        Vec2::new(0.0, 100.0),
        Vec2::ZERO,
    );
    let rest = |world: &mut World, x: f32| {
        spawn_body(
            world,
            RigidBody::dynamic(),
            Collider::aabb(Vec2::splat(8.0)),
            Vec2::new(x, 84.2),
            Vec2::ZERO,
        )
    };
    let mover = rest(&mut world, 0.0);
    let sleeper = rest(&mut world, 17.0);
    slow_arrival_leaves_the_sleeper_asleep(&mut world, mover, sleeper);
}

/// The static floor `spawn_sleeping_stack` rests its balls on.
fn stack_floor(world: &World) -> Entity {
    world
        .query_filtered::<Entity, (crate::ecs::With<Collider>, crate::ecs::Without<Velocity>)>()
        .next()
        .expect("the stack's floor")
}

#[test]
fn a_static_support_that_goes_or_moves_wakes_the_islands_on_it() {
    // D-065's wake paths run through dynamic members: statics hold no sleep
    // entry, so a floor could go or move under a frozen island, which then
    // hung in the air.
    for change in 0..3 {
        let mut world = seed_world();
        let (bottom, top) = spawn_sleeping_stack(&mut world);
        let far = world.spawn();
        world.insert(far, Position(Vec2::new(900.0, 110.0)));
        world.insert(far, Collider::aabb(Vec2::new(16.0, 8.0)));
        world.insert(far, RigidBody::r#static());
        settle_to_sleep(&mut world, &[bottom, top]);

        // A support far from the island moving wakes nothing.
        world.get_mut::<Position>(far).unwrap().0.x += 50.0;
        physics_step(&mut world);
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        assert!(buffers.is_sleeping(bottom) && buffers.is_sleeping(top));

        let floor = stack_floor(&world);
        match change {
            0 => world.despawn(floor),
            1 => world.get_mut::<Position>(floor).unwrap().0.y += 40.0,
            _ => world.get_mut::<Position>(floor).unwrap().0.x += 500.0,
        }
        let resting = world.get::<Position>(bottom).unwrap().0.y;
        for _ in 0..10 {
            physics_step(&mut world);
        }
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        assert!(
            !buffers.is_sleeping(bottom) && !buffers.is_sleeping(top),
            "change {change}: the island stayed asleep"
        );
        assert!(
            world.get::<Position>(bottom).unwrap().0.y > resting + 1.0,
            "change {change}: the bottom ball did not fall"
        );
    }
}

#[test]
fn a_tile_support_removed_wakes_the_island_on_it() {
    let mut world = seed_world();
    world.get_resource_mut::<PhysicsConfig>().unwrap().gravity = Vec2::new(0.0, 900.0);
    let floor = |tiles: Vec<i32>| TilemapData {
        tile_width: 16,
        tile_height: 16,
        width: 4,
        height: 1,
        tileset: vec!["solid".into()],
        object_layers: Vec::new(),
        terrain: TerrainProps::default(),
        layers: vec![TilemapLayer {
            name: "collision".into(),
            kind: LayerKind::Collision,
            tiles,
        }],
    };
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert("floor".into(), floor(vec![0, 0, 0, 0]));
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("floor", Vec2::new(0.0, 16.0)));
    let ball = world.spawn();
    world.insert(ball, Position(Vec2::new(24.0, 9.0)));
    world.insert(ball, Velocity(Vec2::ZERO));
    world.insert(ball, Collider::circle(6.0));
    world.insert(ball, RigidBody::dynamic().with_restitution(0.0));
    settle_to_sleep(&mut world, &[ball]);

    // The map replaced without the tiles under the ball.
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert("floor".into(), floor(vec![0, -1, -1, 0]));
    let resting = world.get::<Position>(ball).unwrap().0.y;
    for _ in 0..10 {
        physics_step(&mut world);
    }
    assert!(
        !world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .is_sleeping(ball),
        "the ball stayed asleep over the gap"
    );
    assert!(world.get::<Position>(ball).unwrap().0.y > resting + 1.0);
}

#[test]
fn a_time_to_sleep_of_zero_never_sleeps_a_moving_body() {
    // A body above the threshold has a timer of 0, and `0 < 0` is false: at
    // `time_to_sleep` 0 a body at 1,000 px/s slept mid-flight.
    let mut world = seed_world();
    world
        .get_resource_mut::<PhysicsConfig>()
        .unwrap()
        .time_to_sleep = 0.0;
    let moving = world.spawn();
    world.insert(moving, Position(Vec2::ZERO));
    world.insert(moving, Velocity(Vec2::new(1_000.0, 0.0)));
    world.insert(moving, Collider::circle(4.0));
    world.insert(moving, RigidBody::dynamic());
    let still = world.spawn();
    world.insert(still, Position(Vec2::new(0.0, 500.0)));
    world.insert(still, Velocity(Vec2::ZERO));
    world.insert(still, Collider::circle(4.0));
    world.insert(still, RigidBody::dynamic());
    physics_step(&mut world);
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert!(!buffers.is_sleeping(moving), "a moving body fell asleep");
    assert!(buffers.is_sleeping(still), "a still body sleeps at once");
    assert_eq!(world.get::<Velocity>(moving).unwrap().0.x, 1_000.0);
}

/// Layer 1 alone, meeting only layer 1: a body that meets nothing at the
/// defaults.
fn layer_one(body: RigidBody) -> RigidBody {
    body.with_layers(1 << 1).with_mask(1 << 1)
}

/// A 10 px ball moving at 150 px/s for 1 s at a ball at rest 60 px ahead:
/// the collision events sent and where the mover and the resting ball end.
fn layered_crossing(mover: RigidBody, rest: RigidBody) -> (usize, f32, f32) {
    let mut world = seed_world();
    let ball = spawn_body(
        &mut world,
        mover,
        Collider::circle(10.0),
        Vec2::ZERO,
        Vec2::new(150.0, 0.0),
    );
    let target = spawn_body(
        &mut world,
        rest,
        Collider::circle(10.0),
        Vec2::new(60.0, 0.0),
        Vec2::ZERO,
    );
    let mut events = 0;
    for _ in 0..60 {
        physics_step(&mut world);
        events += drain_events(&mut world).len();
    }
    let x = |entity: Entity| world.get::<Position>(entity).unwrap().0.x;
    (events, x(ball), x(target))
}

/// The crossing passed: no event, the mover kept its speed and the resting
/// ball stayed.
fn assert_passed(mover: RigidBody, rest: RigidBody) {
    let (events, mover_x, rest_x) = layered_crossing(mover, rest);
    assert_eq!(events, 0, "{mover:?} met {rest:?}");
    assert!(
        (mover_x - 150.0).abs() < 1.0e-2,
        "the mover was held at {mover_x}"
    );
    assert_eq!(rest_x, 60.0, "the resting ball moved");
}

#[test]
fn layers_bodies_whose_layers_do_not_meet_pass_through_each_other() {
    let (events, mover_x, rest_x) = layered_crossing(RigidBody::dynamic(), RigidBody::dynamic());
    assert!(
        events > 0 && mover_x < rest_x,
        "the default balls did not meet"
    );
    assert_passed(layer_one(RigidBody::dynamic()), RigidBody::dynamic());
    assert_passed(RigidBody::dynamic(), layer_one(RigidBody::dynamic()));
}

#[test]
fn layers_an_asymmetric_pair_does_not_touch() {
    // The default ball's mask holds layer 1; the layer-1 ball's lacks layer 0.
    let default = RigidBody::dynamic();
    let one_sided = layer_one(RigidBody::dynamic());
    assert!(default.mask & one_sided.layers != 0 && !default.meets(&one_sided));
    assert_passed(default, one_sided);
    assert_passed(one_sided, default);
    // Both masks holding the other's layer is a contact.
    let both = RigidBody::dynamic().with_layers(1 << 1);
    assert!(both.meets(&default));
    let (events, mover_x, rest_x) = layered_crossing(both, default);
    assert!(events > 0 && mover_x < rest_x);
}

/// A 4 px box falling at `speed`, from y 0 for 0.5 s, toward a tile floor at
/// y 96 and a static box at y 292: its end height and the events sent.
fn fall_through_floors(body: RigidBody, speed: f32) -> (f32, usize) {
    let mut world = seed_world();
    spawn_map(
        &mut world,
        "floor",
        Vec2::new(0.0, 96.0),
        6,
        vec![vec![0; 6]],
    );
    spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(50.0, 8.0)),
        Vec2::new(40.0, 300.0),
    );
    let faller = spawn_body(
        &mut world,
        body,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(40.0, 0.0),
        Vec2::new(0.0, speed),
    );
    let mut events = 0;
    for _ in 0..30 {
        physics_step(&mut world);
        events += drain_events(&mut world).len();
    }
    (world.get::<Position>(faller).unwrap().0.y, events)
}

#[test]
fn layers_a_mask_without_layer_0_falls_through_tiles_and_a_static_box() {
    // 1,200 px/s is 5 px a substep, past the 4 px half extent, so the safety
    // net sweeps the body against every static it reaches.
    let speed = 1_200.0;
    let substep_travel = speed / 60.0 / PhysicsConfig::default().substeps as f32;
    assert!(substep_travel > 4.0);
    let (y, events) = fall_through_floors(RigidBody::dynamic(), speed);
    assert!(
        y + 4.0 <= 96.5 && events > 0,
        "the default body ended at {y}"
    );
    let ghost = RigidBody::dynamic().with_mask(RigidBody::ALL_LAYERS & !RigidBody::DEFAULT_LAYERS);
    let (y, events) = fall_through_floors(ghost, speed);
    assert_eq!(events, 0);
    assert!((y - speed * 0.5).abs() < 1.0e-2, "the body was held at {y}");
}

/// A 6 × 10 map of 16 px tiles: an upper floor on row 2 in collision layer
/// `solid1`, in physics layer 1 meeting layer 1 alone, and a lower floor on
/// row 8 in `solid0`, at the defaults.
fn two_floor_map(world: &mut World) {
    let mut lower = vec![-1; 60];
    lower[48..54].fill(0);
    let mut upper = vec![-1; 60];
    upper[12..18].fill(0);
    let mut map = map_data(6, vec![lower, upper]);
    map.set_layer_physics(
        1,
        crate::assets::LayerPhysics {
            layers: 1 << 1,
            mask: 1 << 1,
        },
    );
    world
        .resource_mut::<TilemapRegistry>()
        .insert("floors".into(), map);
    let instance = world.spawn();
    world.insert(instance, TilemapInstance::new("floors", Vec2::ZERO));
}

#[test]
fn a_tile_layer_meets_bodies_by_its_layers_and_mask() {
    // Each 8 px box falls at 120 px/s for 2 s from y 8: it stops on the upper
    // floor's top (y 32) when the two meet, else on the lower's (y 128).
    let cases = [
        ("the default body", RigidBody::dynamic(), 128.0),
        (
            "a body in layer 1",
            RigidBody::dynamic().with_layers(1 << 1),
            32.0,
        ),
        (
            "a layer-1 body meeting layer 1",
            layer_one(RigidBody::dynamic()),
            32.0,
        ),
        (
            "a body in layer 2",
            RigidBody::dynamic().with_layers(1 << 2),
            128.0,
        ),
    ];
    for (name, body, floor) in cases {
        let mut world = seed_world();
        two_floor_map(&mut world);
        let faller = spawn_body(
            &mut world,
            body,
            Collider::aabb(Vec2::splat(4.0)),
            Vec2::new(40.0, 8.0),
            Vec2::new(0.0, 120.0),
        );
        for _ in 0..120 {
            physics_step(&mut world);
        }
        let bottom = world.get::<Position>(faller).unwrap().0.y + 4.0;
        assert!((bottom - floor).abs() < 0.5, "{name} ended at {bottom}");
    }
    // A layer-1 body whose mask lacks layer 0 passes the lower floor too.
    let mut world = seed_world();
    two_floor_map(&mut world);
    let ghost = spawn_body(
        &mut world,
        layer_one(RigidBody::dynamic()),
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(40.0, 56.0),
        Vec2::new(0.0, 120.0),
    );
    for _ in 0..120 {
        physics_step(&mut world);
    }
    let y = world.get::<Position>(ghost).unwrap().0.y;
    assert!((y - 296.0).abs() < 1.0e-2, "the body was held at {y}");
    // A sensor over both floors reports the tiles in a layer its mask
    // holds: both by default, the upper floor's for layer 1.
    for (mask, cells) in [
        (RigidBody::ALL_LAYERS, &[(0, 8), (1, 2)][..]),
        (1 << 1, &[(1, 2)][..]),
        (1 << 2, &[][..]),
    ] {
        let mut world = seed_world();
        two_floor_map(&mut world);
        let map = world
            .query::<(Entity, &TilemapInstance)>()
            .next()
            .unwrap()
            .0;
        let sensor = spawn_body(
            &mut world,
            RigidBody::sensor().with_mask(mask),
            Collider::aabb(Vec2::new(4.0, 60.0)),
            Vec2::new(40.0, 80.0),
            Vec2::ZERO,
        );
        physics_step(&mut world);
        let entered = drain_sensor_events(&mut world);
        let expected: Vec<SensorEntered> = cells
            .iter()
            .map(|&(layer, row)| {
                SensorEntered::new(sensor, None).with_tile(TileHit {
                    map,
                    layer,
                    col: 2,
                    row,
                })
            })
            .collect();
        assert_eq!(entered, expected, "mask {mask:#x}");
    }
}

/// `pushed_body_arrives_at_a_static_wall_and_stops_its_pusher`'s rig, with
/// `wall` for the wall (none without it) and `ball` for both balls: the
/// arrival pass's listed and clamp counts, and the balls' position bits.
fn arrival_rig(wall: Option<RigidBody>, ball: RigidBody) -> (usize, usize, [[u32; 2]; 2]) {
    const RADIUS: f32 = 8.0;
    const WALL_FACE: f32 = 798.0;
    let mut world = seed_world();
    if let Some(wall) = wall {
        let entity = world.spawn();
        world.insert(entity, Position(Vec2::new(WALL_FACE + 2.0, 0.0)));
        world.insert(entity, Collider::aabb(Vec2::new(2.0, 400.0)));
        world.insert(entity, wall);
    }
    let pushed = spawn_body(
        &mut world,
        ball,
        Collider::circle(RADIUS),
        Vec2::new(WALL_FACE - RADIUS - 3.0, 0.0),
        Vec2::ZERO,
    );
    let pusher = spawn_body(
        &mut world,
        ball.with_mass(100.0),
        Collider::circle(RADIUS),
        Vec2::new(WALL_FACE - RADIUS - 3.0 - 46.0, 0.0),
        Vec2::new(1_920.0, 0.0),
    );
    for _ in 0..60 {
        physics_step(&mut world);
    }
    let (listed, clamps) = arrival_counts(&world);
    let at = [position_bits(&world, pushed), position_bits(&world, pusher)];
    (listed, clamps, at)
}

#[test]
fn layers_the_arrival_pass_clamps_only_against_a_wall_the_body_meets() {
    // Without a wall, the pass clamps the pusher's own contact alone.
    let ball = RigidBody::dynamic().with_mask(RigidBody::DEFAULT_LAYERS);
    let (listed, alone, free) = arrival_rig(None, ball);
    assert!(listed > 0, "the arrival pass never ran");
    // A wall in layer 1, which the balls' masks lack: no clamp against it,
    // and the balls move as they do without it.
    let (_, clamps, passed) = arrival_rig(Some(RigidBody::r#static().with_layers(1 << 1)), ball);
    assert_eq!(clamps, alone, "the pass clamped against the wall");
    assert_eq!(passed, free);
    assert!(f32::from_bits(passed[0][0]) - 8.0 > 802.0);
    // A wall they meet: at least one clamp against it, and the pushed body
    // stops at its face.
    let (_, clamps, held) = arrival_rig(Some(RigidBody::r#static()), ball);
    assert!(clamps > alone, "clamps {clamps}, {alone} without the wall");
    let x = f32::from_bits(held[0][0]);
    assert!(x + 8.0 <= 799.0, "the pushed body sits in the wall at {x}");
}

#[test]
fn layers_a_kinematic_body_pushes_and_wakes_only_the_bodies_it_meets() {
    // A tall box, its face at x 12, with two balls asleep 1 px ahead of it:
    // one at the defaults and one in layer 1 alone.
    let mut world = seed_world();
    let body = spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::new(12.0, 60.0)),
        Vec2::ZERO,
        Vec2::ZERO,
    );
    let met = spawn_ball(&mut world, Vec2::new(23.0, -30.0));
    let passed = spawn_body(
        &mut world,
        layer_one(RigidBody::dynamic()),
        Collider::circle(10.0),
        Vec2::new(23.0, 30.0),
        Vec2::ZERO,
    );
    for _ in 0..60 {
        physics_step(&mut world);
    }
    assert!(
        is_sleeping(&world, met) && is_sleeping(&world, passed),
        "the idle balls never slept"
    );
    let passed_at = position_bits(&world, passed);
    world.get_mut::<Velocity>(body).unwrap().0 = Vec2::new(60.0, 0.0);
    for step in 0..60 {
        physics_step(&mut world);
        assert!(
            drain_events(&mut world)
                .iter()
                .all(|event| event.a != passed && event.b != Some(passed)),
            "a contact named the passed ball at step {step}"
        );
        assert!(
            is_sleeping(&world, passed),
            "the kinematic body woke the passed ball at step {step}"
        );
    }
    assert_eq!(position_bits(&world, passed), passed_at);
    let face = world.get::<Position>(body).unwrap().0.x + 12.0;
    let met_left = world.get::<Position>(met).unwrap().0.x - 10.0;
    assert!(
        face > 70.0 && met_left >= face - 1.0,
        "face {face}, ball {met_left}"
    );
    assert!(!is_sleeping(&world, met));
}

#[test]
fn layers_a_sensor_reports_what_its_mask_holds_whatever_the_others_mask() {
    let mut world = seed_world();
    let sensor_with = |world: &mut World, mask: u32| {
        spawn_body(
            world,
            RigidBody::sensor().with_mask(mask),
            Collider::circle(30.0),
            Vec2::ZERO,
            Vec2::ZERO,
        )
    };
    let world_sensor = sensor_with(&mut world, RigidBody::DEFAULT_LAYERS);
    let layer_sensor = sensor_with(&mut world, 1 << 2);
    let blind = sensor_with(&mut world, 0);
    // Layer 0 meeting only layer 3, and layer 2 meeting nothing.
    let plain = spawn_body(
        &mut world,
        RigidBody::r#static().with_mask(1 << 3),
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(-10.0, 0.0),
        Vec2::ZERO,
    );
    let layered = spawn_body(
        &mut world,
        RigidBody::r#static().with_layers(1 << 2).with_mask(0),
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(10.0, 0.0),
        Vec2::ZERO,
    );
    spawn_map(&mut world, "tile", Vec2::new(-8.0, 8.0), 1, vec![vec![0]]);
    physics_step(&mut world);
    let events = drain_sensor_events(&mut world);
    let seen = |sensor: Entity| {
        events
            .iter()
            .filter(|event| event.sensor == sensor)
            .map(|event| event.other)
            .collect::<Vec<_>>()
    };
    assert_eq!(seen(world_sensor), [Some(plain), None]);
    assert_eq!(seen(layer_sensor), [Some(layered)]);
    assert!(seen(blind).is_empty());
}

#[test]
fn layers_a_sensor_whose_mask_grows_reports_a_body_it_already_overlaps() {
    let mut world = seed_world();
    let sensor = spawn_body(
        &mut world,
        RigidBody::sensor().with_mask(RigidBody::DEFAULT_LAYERS),
        Collider::circle(8.0),
        Vec2::ZERO,
        Vec2::ZERO,
    );
    let body = spawn_body(
        &mut world,
        RigidBody::r#static().with_layers(1 << 3),
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(4.0, 0.0),
        Vec2::ZERO,
    );
    let entered = [SensorEntered::new(sensor, Some(body))];
    for _ in 0..3 {
        physics_step(&mut world);
        assert!(drain_sensor_events(&mut world).is_empty());
    }
    world.get_mut::<RigidBody>(sensor).unwrap().mask |= 1 << 3;
    physics_step(&mut world);
    assert_eq!(drain_sensor_events(&mut world), entered);
    physics_step(&mut world);
    assert!(drain_sensor_events(&mut world).is_empty());
    // A mask that shrinks forgets the pair, so it grows into a new one.
    world.get_mut::<RigidBody>(sensor).unwrap().mask = RigidBody::DEFAULT_LAYERS;
    physics_step(&mut world);
    assert!(drain_sensor_events(&mut world).is_empty());
    world.get_mut::<RigidBody>(sensor).unwrap().mask |= 1 << 3;
    physics_step(&mut world);
    assert_eq!(drain_sensor_events(&mut world), entered);
}

#[test]
fn layers_a_sleeper_whose_layers_or_mask_change_wakes_its_island() {
    for change in 0..2 {
        let mut world = seed_world();
        let (bottom, top) = spawn_sleeping_stack(&mut world);
        settle_to_sleep(&mut world, &[bottom, top]);
        let resting = world.get::<Position>(top).unwrap().0.y;
        let body = world.get_mut::<RigidBody>(top).unwrap();
        match change {
            // Still meeting everything it met.
            0 => body.layers = 0b11,
            // Meeting nothing: it falls through the ball and the floor.
            _ => body.mask = 0,
        }
        physics_step(&mut world);
        assert!(
            !is_sleeping(&world, bottom) && !is_sleeping(&world, top),
            "change {change}: the island stayed asleep"
        );
        if change == 1 {
            for _ in 0..30 {
                physics_step(&mut world);
            }
            assert!(world.get::<Position>(top).unwrap().0.y > resting + 30.0);
        }
    }
}

#[test]
fn layers_a_static_support_whose_layers_or_mask_change_wakes_the_island_on_it() {
    for change in 0..2 {
        let mut world = seed_world();
        let (bottom, top) = spawn_sleeping_stack(&mut world);
        settle_to_sleep(&mut world, &[bottom, top]);
        let floor = stack_floor(&world);
        let resting = world.get::<Position>(bottom).unwrap().0.y;
        let body = world.get_mut::<RigidBody>(floor).unwrap();
        match change {
            // Still meeting both balls.
            0 => body.layers = 0b11,
            // A door that stops meeting them: they fall.
            _ => body.mask = 1 << 4,
        }
        physics_step(&mut world);
        assert!(
            !is_sleeping(&world, bottom) && !is_sleeping(&world, top),
            "change {change}: the island stayed asleep"
        );
        if change == 1 {
            for _ in 0..30 {
                physics_step(&mut world);
            }
            assert!(world.get::<Position>(bottom).unwrap().0.y > resting + 30.0);
        }
    }
}

#[test]
fn layers_constructors_and_bundles_give_the_defaults_and_a_default_world_is_not_layered() {
    let defaults = (RigidBody::DEFAULT_LAYERS, RigidBody::ALL_LAYERS);
    assert_eq!(defaults, (1, u32::MAX));
    for body in [
        RigidBody::dynamic(),
        RigidBody::r#static(),
        RigidBody::kinematic(),
        RigidBody::sensor(),
    ] {
        assert_eq!((body.layers, body.mask), defaults, "{:?}", body.kind);
        let set = body.with_layers(0b101).with_mask(0b110);
        assert_eq!(
            set,
            RigidBody {
                layers: 0b101,
                mask: 0b110,
                ..body
            }
        );
    }
    let at = Position::new(1.0, 2.0);
    let collider = Collider::circle(4.0);
    for bundle in [
        RigidBodyBundle::dynamic(at, collider),
        RigidBodyBundle::r#static(at, collider),
        RigidBodyBundle::kinematic(at, collider),
        RigidBodyBundle::sensor(at, collider),
    ] {
        assert_eq!((bundle.body.layers, bundle.body.mask), defaults);
        let set = bundle.with_layers(0b101).with_mask(0b110);
        assert_eq!(set.body, bundle.body.with_layers(0b101).with_mask(0b110));
        assert_eq!(
            (set.position, set.velocity),
            (bundle.position, bundle.velocity)
        );
    }
    // The rule: each mask holds a layer the other is in.
    let a = RigidBody::dynamic().with_layers(0b01).with_mask(0b10);
    let b = RigidBody::dynamic().with_layers(0b10).with_mask(0b01);
    assert!(a.meets(&b) && b.meets(&a));
    assert!(!a.meets(&a));
    assert!(
        !RigidBody::dynamic()
            .with_mask(0)
            .meets(&RigidBody::dynamic())
    );

    // Every kind, a tile and a collider without a body, all at the defaults.
    let mut world = seed_world();
    spawn_ball(&mut world, Vec2::ZERO);
    spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(4.0)),
        Vec2::new(40.0, 0.0),
    );
    spawn_kinematic(&mut world, collider, Vec2::new(80.0, 0.0), Vec2::ZERO);
    let sensor = spawn_sensor(&mut world, collider, Vec2::new(120.0, 0.0), Vec2::ZERO);
    spawn_map(&mut world, "tile", Vec2::new(160.0, 0.0), 1, vec![vec![0]]);
    let bare = world.spawn();
    world.insert(bare, Position(Vec2::new(200.0, 0.0)));
    world.insert(bare, collider);
    let layered = |world: &World| {
        world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .layers
            .layered
    };
    for _ in 0..3 {
        physics_step(&mut world);
        assert!(!layered(&world));
    }
    // A sensor off the defaults is enough.
    world.get_mut::<RigidBody>(sensor).unwrap().layers = 0b10;
    physics_step(&mut world);
    assert!(layered(&world));
}

#[test]
fn layers_persistent_pairs_match_fresh_contacts_with_masks() {
    use crate::Pcg32;

    let mut checked = 0;
    let mut repairs = 0;
    let mut unmet = 0;
    for seed in 0..8 {
        let mut rng = Pcg32::seeded(0x1A7E + seed);
        let mut world = seed_world();
        world.get_resource_mut::<PhysicsConfig>().unwrap().gravity = Vec2::new(0.0, 900.0);
        // A static floor: a tile row's seams would admit contacts the
        // oracle's exhaustive pass finds along the whole row.
        spawn_static(
            &mut world,
            Collider::aabb(Vec2::new(80.0, 8.0)),
            Vec2::new(0.0, 104.0),
        );
        let buffers = PhysicsBuffers {
            check_pair_contacts: true,
            ..PhysicsBuffers::default()
        };
        world.insert_resource(buffers);
        let config = world.get_resource_mut::<PhysicsConfig>().unwrap();
        config.substeps = [1, 2, 4, 8][seed as usize % 4];
        config.broadphase_cell_size = [8.0, 16.0, 32.0][seed as usize % 3];
        let mut bodies = Vec::new();
        for i in 0..30 {
            let body = RigidBody::dynamic()
                .with_layers(1 << (rng.next_u32() % 3))
                .with_mask([0b111, 0b011, 0b101, 0b001, 0b110][rng.next_u32() as usize % 5]);
            let position = Vec2::new(
                (i % 6) as f32 * 11.0 - 28.0 + rng.next_range(-1.0, 1.0),
                60.0 - (i / 6) as f32 * 11.0 + rng.next_range(-1.0, 1.0),
            );
            let velocity = rng.next_unit_vec2() * rng.next_range(0.0, 80.0);
            let collider = if i % 3 == 0 {
                Collider::aabb(Vec2::splat(5.0))
            } else {
                Collider::circle(5.0)
            };
            bodies.push(spawn_body(&mut world, body, collider, position, velocity));
        }
        // A bullet in layer 1 meeting layers 0 and 1 trips budgets.
        spawn_body(
            &mut world,
            RigidBody::dynamic().with_layers(0b10).with_mask(0b11),
            Collider::circle(4.0),
            Vec2::new(-90.0, 40.0),
            Vec2::new(rng.next_range(2_400.0, 9_000.0), 0.0),
        );
        for _ in 0..40 {
            physics_step(&mut world);
            drain_events(&mut world);
        }
        // Some overlapping bodies must not meet, or the masks were idle.
        for (index, &a) in bodies.iter().enumerate() {
            for &b in &bodies[index + 1..] {
                let (pa, pb) = (
                    world.get::<Position>(a).unwrap().0,
                    world.get::<Position>(b).unwrap().0,
                );
                let (ba, bb) = (
                    world.get::<RigidBody>(a).unwrap(),
                    world.get::<RigidBody>(b).unwrap(),
                );
                if pa.distance(pb) < 9.0 && !ba.meets(bb) {
                    unmet += 1;
                }
            }
        }
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        assert!(buffers.layers.layered);
        checked += buffers.checked_substeps;
        repairs += buffers.pair_repairs;
    }
    assert_eq!(
        checked,
        40 * (1 + 2 + 4 + 8) * 2,
        "every substep runs the oracle"
    );
    assert!(repairs > 0, "the oracle never checked a repaired list");
    assert!(unmet > 0, "no pair that does not meet ever overlapped");
}

/// A 6 × 3 map of 16 px tiles: `tiles` in its collision layer, after a
/// render layer when `decor`.
fn cache_map(tiles: Vec<i32>, decor: bool) -> TilemapData {
    let mut layers = Vec::new();
    if decor {
        layers.push(TilemapLayer {
            name: "decor".into(),
            kind: LayerKind::Render,
            tiles: vec![0; 18],
        });
    }
    layers.push(TilemapLayer {
        name: "collision".into(),
        kind: LayerKind::Collision,
        tiles,
    });
    TilemapData {
        tile_width: 16,
        tile_height: 16,
        width: 6,
        height: 3,
        tileset: vec!["solid".into()],
        object_layers: Vec::new(),
        terrain: TerrainProps::default(),
        layers,
    }
}

/// Gathers `world` into `buffers`, then asserts the tile proxies after the
/// entity proxies, and their layers and identities, are a fresh scan's,
/// and the outline's runs a fresh trace's.
fn assert_tiles_fresh(world: &World, buffers: &mut PhysicsBuffers, when: &str) {
    gather_proxies(
        world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    let mut fresh = super::gather::TileArrays::default();
    super::gather::gather_tilemap_proxies(world, &mut fresh);
    let tail = &buffers.proxies[buffers.bodies..];
    assert_eq!(tail.len(), fresh.proxies.len(), "{when}: tile count");
    for (at, (kept, scanned)) in tail.iter().zip(&fresh.proxies).enumerate() {
        assert!(
            kept.key == scanned.key
                && kept.center == scanned.center
                && kept.half_extents() == scanned.half_extents()
                && kept.face_mask == scanned.face_mask
                && kept.entity.is_none()
                && !kept.is_dynamic,
            "{when}: tile {at} differs"
        );
    }
    // Identities are gathered in a frame with sensors only.
    if buffers.sensors.is_empty() {
        assert!(buffers.tile_ids.is_empty(), "{when}: no identities");
    } else {
        assert_eq!(buffers.tile_ids, fresh.ids, "{when}: identities");
    }
    assert_eq!(buffers.tiles.ids, fresh.ids, "{when}: cached identities");
    assert_eq!(
        buffers.tiles.runs(),
        super::gather::trace_tilemaps(world).runs(),
        "{when}: runs"
    );
    assert_eq!(
        buffers.layers.of[buffers.bodies..],
        fresh.layers[..],
        "{when}: tile layers"
    );
}

#[test]
fn the_tile_cache_matches_a_fresh_scan_after_every_change() {
    // Edited by a registry insert and in place, broken, moved, joined by a
    // second map, given a render layer before its collision layer (which
    // moves every identity), its registry replaced by one of equal and of
    // different content, and despawned: after each the gathered tiles are a
    // fresh scan's, only the maps that changed are scanned, and a frame
    // with no change scans nothing.
    let mut world = seed_world();
    let solid = |gaps: &[usize]| {
        (0..18)
            .map(|i| if gaps.contains(&i) { -1 } else { 0 })
            .collect()
    };
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert("a".into(), cache_map(solid(&[2, 9]), false));
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("a", Vec2::new(-48.0, 0.0)));
    // A sensor, so the gather keeps the tiles' identities.
    world.spawn_with(RigidBodyBundle::sensor(
        Position(Vec2::ZERO),
        Collider::aabb(Vec2::splat(4.0)),
    ));
    let mut buffers = PhysicsBuffers::default();
    assert_tiles_fresh(&world, &mut buffers, "first");
    assert_eq!(buffers.tiles.scans(), 1);
    assert_tiles_fresh(&world, &mut buffers, "unchanged");
    assert_eq!(buffers.tiles.scans(), 1, "an unchanged frame scans nothing");

    fn registry(world: &mut World) -> &mut TilemapRegistry {
        world.get_resource_mut::<TilemapRegistry>().unwrap()
    }
    let breakable = |gaps: &[usize]| {
        let mut data = cache_map(solid(gaps), false);
        data.set_tile_props(
            0,
            TileProps {
                health: Some(1.0),
                ..TileProps::default()
            },
        );
        data
    };
    type Change<'a> = (&'static str, usize, Box<dyn Fn(&mut World) + 'a>);
    let changes: [Change<'_>; 13] = [
        (
            "edited by an insert",
            1,
            Box::new(move |world: &mut World| {
                registry(world).insert("a".into(), cache_map(solid(&[2, 9, 13]), false));
            }),
        ),
        (
            "edited in place",
            1,
            Box::new(move |world: &mut World| {
                assert!(registry(world).set_tile("a", 0, 4, 1, EMPTY_TILE));
            }),
        ),
        (
            "written and written back",
            0,
            Box::new(move |world: &mut World| {
                registry(world).set_tile("a", 0, 2, 0, 0);
                registry(world).set_tile("a", 0, 2, 0, EMPTY_TILE);
            }),
        ),
        (
            "made breakable",
            1,
            Box::new(move |world: &mut World| {
                registry(world).insert("a".into(), breakable(&[2, 9, 13]));
            }),
        ),
        (
            "damaged",
            0,
            Box::new(move |world: &mut World| {
                let damage = registry(world).damage_tile("a", 0, 0, 2, 0.5);
                assert_eq!(damage, TileDamage::Damaged { health: 0.5 });
            }),
        ),
        (
            "broken",
            1,
            Box::new(move |world: &mut World| {
                let damage = registry(world).damage_tile("a", 0, 0, 2, 0.5);
                assert_eq!(damage, TileDamage::Broken { tile: EMPTY_TILE });
            }),
        ),
        (
            "moved",
            1,
            Box::new(move |world: &mut World| {
                world.get_mut::<TilemapInstance>(map).unwrap().origin = Vec2::new(-40.0, 8.0);
            }),
        ),
        (
            "joined",
            1,
            Box::new(|world: &mut World| {
                registry(world).insert("b".into(), cache_map(solid(&[0]), false));
                let second = world.spawn();
                world.insert(second, TilemapInstance::new("b", Vec2::new(64.0, 0.0)));
            }),
        ),
        (
            "the second edited in place",
            1,
            Box::new(move |world: &mut World| {
                assert!(registry(world).set_tile("b", 0, 0, 0, 0));
            }),
        ),
        (
            "decor before collision",
            1,
            Box::new(move |world: &mut World| {
                registry(world).insert("a".into(), cache_map(solid(&[2, 9, 13]), true));
            }),
        ),
        (
            "a registry of equal content",
            0,
            Box::new(|world: &mut World| {
                let old = world.get_resource::<TilemapRegistry>().unwrap();
                let mut equal = TilemapRegistry::new();
                for id in ["b", "a"] {
                    equal.insert(id.into(), old.get(id).unwrap().clone());
                }
                world.insert_resource(equal);
            }),
        ),
        (
            "a registry of different content",
            1,
            Box::new(|world: &mut World| {
                let old = world.get_resource::<TilemapRegistry>().unwrap();
                let mut other = TilemapRegistry::new();
                other.insert("a".into(), cache_map(solid(&[1]), true));
                other.insert("b".into(), old.get("b").unwrap().clone());
                world.insert_resource(other);
            }),
        ),
        (
            "despawned",
            0,
            Box::new(move |world: &mut World| {
                world.despawn(map);
            }),
        ),
    ];
    let mut scans = 1;
    let mut version = buffers.tiles.version();
    for (when, scanned, change) in changes {
        let ids_before = buffers.tile_ids.clone();
        let tiles_before = buffers.tiles.len();
        change(&mut world);
        assert_tiles_fresh(&world, &mut buffers, when);
        scans += scanned;
        assert_eq!(buffers.tiles.scans(), scans, "{when}: maps scanned");
        let changed = scanned > 0 || buffers.tiles.len() != tiles_before;
        assert_eq!(
            buffers.tiles.version() > version,
            changed,
            "{when}: a new version only for a change"
        );
        version = buffers.tiles.version();
        if when == "decor before collision" {
            assert_ne!(
                buffers.tile_ids, ids_before,
                "the layer index is in each identity"
            );
        }
        assert_tiles_fresh(&world, &mut buffers, when);
        assert_eq!(buffers.tiles.scans(), scans, "{when}: then no more");
    }
}

#[test]
fn an_edit_rescans_its_map_alone() {
    let mut world = seed_world();
    let full = || vec![0; 18];
    for (id, x) in [("a", 0.0), ("b", 200.0)] {
        world
            .get_resource_mut::<TilemapRegistry>()
            .unwrap()
            .insert(id.into(), cache_map(full(), false));
        let map = world.spawn();
        world.insert(map, TilemapInstance::new(id, Vec2::new(x, 0.0)));
    }
    let mut buffers = PhysicsBuffers::default();
    assert_tiles_fresh(&world, &mut buffers, "first");
    assert_eq!(buffers.tiles.scans(), 2);
    let b_before: Vec<[u32; 2]> = buffers.tiles.proxies[18..]
        .iter()
        .map(|proxy| proxy.center.to_array().map(f32::to_bits))
        .collect();
    let version = buffers.tiles.version();
    assert!(
        world
            .get_resource_mut::<TilemapRegistry>()
            .unwrap()
            .set_tile("a", 0, 3, 1, EMPTY_TILE)
    );
    assert_tiles_fresh(&world, &mut buffers, "a edited");
    assert_eq!(buffers.tiles.scans(), 3, "map a alone scanned again");
    assert!(buffers.tiles.version() > version);
    assert_eq!(buffers.tiles.len(), 35);
    let b_after: Vec<[u32; 2]> = buffers.tiles.proxies[17..]
        .iter()
        .map(|proxy| proxy.center.to_array().map(f32::to_bits))
        .collect();
    assert_eq!(b_after, b_before, "map b's proxies kept");
    assert_tiles_fresh(&world, &mut buffers, "unchanged");
    assert_eq!(buffers.tiles.scans(), 3);
}

#[test]
fn an_edited_cell_collides_at_the_next_step() {
    // A 6 px box rests on a 3-cell floor of 16 px tiles, its top at y 32;
    // the cell under it is cleared, then filled again under a second box
    // falling through the gap.
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let mut tiles = vec![-1; 9];
    tiles[6..9].fill(0);
    world
        .resource_mut::<TilemapRegistry>()
        .insert("floor".into(), map_data(3, vec![tiles]));
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("floor", Vec2::ZERO));
    let resting = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::aabb(Vec2::splat(6.0)),
        Vec2::new(24.0, 20.0),
        Vec2::ZERO,
    );
    for _ in 0..120 {
        physics_step(&mut world);
    }
    let y = |world: &World, body: Entity| world.get::<Position>(body).unwrap().0.y;
    let rest = y(&world, resting);
    assert!((rest + 6.0 - 32.0).abs() < 0.5, "resting at {rest}");
    assert!(
        world
            .resource_mut::<TilemapRegistry>()
            .set_tile("floor", 0, 1, 2, EMPTY_TILE)
    );
    physics_step(&mut world);
    assert!(y(&world, resting) > rest, "it falls at the next step");
    for _ in 0..30 {
        physics_step(&mut world);
    }
    assert!(y(&world, resting) > 48.0, "through the gap");
    // A box falling through the gap meets the cell filled before it gets
    // there.
    let falling = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::aabb(Vec2::splat(6.0)),
        Vec2::new(24.0, -40.0),
        Vec2::ZERO,
    );
    for _ in 0..5 {
        physics_step(&mut world);
    }
    assert!(y(&world, falling) + 6.0 < 32.0, "still above the floor");
    assert!(
        world
            .resource_mut::<TilemapRegistry>()
            .set_tile("floor", 0, 1, 2, 0)
    );
    for _ in 0..120 {
        physics_step(&mut world);
    }
    let landed = y(&world, falling);
    assert!((landed + 6.0 - 32.0).abs() < 0.5, "landed at {landed}");
}

#[test]
fn a_changed_linear_slop_restages_the_tile_grid() {
    // The tile grid's boxes are grown by 2·linear_slop: a new slop with the
    // same map stages them again, so the pair boxes are a fresh build's.
    let mut world = seed_world();
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert("a".into(), cache_map(vec![0; 18], false));
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("a", Vec2::ZERO));
    world.spawn_with(
        RigidBodyBundle::dynamic(
            Position(Vec2::new(40.0, -20.0)),
            Collider::aabb(Vec2::splat(4.0)),
        )
        .with_velocity(Velocity(Vec2::new(0.0, 30.0))),
    );
    let mut buffers = PhysicsBuffers::default();
    for slop in [0.25_f32, 1.5, 0.25] {
        world
            .get_resource_mut::<PhysicsConfig>()
            .unwrap()
            .linear_slop = slop;
        let config = *world.get_resource::<PhysicsConfig>().unwrap();
        assert_tiles_fresh(&world, &mut buffers, "gathered");
        build_pairs(&config, 1.0 / 240.0, 1.0 / 60.0, &mut buffers);
        for (at, proxy) in buffers.proxies.iter().enumerate().skip(buffers.bodies) {
            let mut want = proxy.world_aabb();
            want.half_extents += Vec2::splat(2.0 * slop);
            let got = buffers.pair_aabbs[at];
            assert!(
                got.center == want.center && got.half_extents == want.half_extents,
                "slop {slop}: tile {at}'s pair box"
            );
        }
    }
}

/// The step's sensor pairs and new pairs as a test of every proxy and tile
/// finds them, from the world after the step: each sensor in gather order
/// against the entity proxies, then a fresh scan's tile cells, in a layer
/// its mask holds.
fn sensor_oracle(world: &World) -> (Vec<u128>, Vec<(u64, u64)>) {
    use crate::physics::query::shapes_overlap;
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    let mut fresh = super::gather::TileArrays::default();
    super::gather::gather_tilemap_proxies(world, &mut fresh);
    let mut pairs = Vec::new();
    let mut order = Vec::new();
    for sensor in &buffers.sensors {
        let others = buffers.proxies[..buffers.bodies]
            .iter()
            .zip(&buffers.layers.of)
            .map(|(proxy, layers)| (proxy, proxy.key, layers.layers));
        let tiles = fresh
            .proxies
            .iter()
            .zip(&fresh.ids)
            .zip(&fresh.layers)
            .map(|((proxy, &id), layers)| (proxy, id, layers.layers));
        for (proxy, identity, layers) in others.chain(tiles) {
            if sensor.layers.mask & layers != 0
                && shapes_overlap(sensor.shape, sensor.center, proxy.shape, proxy.center)
            {
                pairs.push((u128::from(sensor.key) << 64) | u128::from(identity));
                order.push((sensor.key, identity));
            }
        }
    }
    pairs.sort_unstable();
    (pairs, order)
}

#[test]
fn a_sensor_retests_only_the_cells_an_edit_changed() {
    // A still sensor over 15 cells of a 6 × 3 map of 16 px tiles, its
    // collision layer after a render layer: the first pass tests the 15, an
    // unchanged step none, an edit the solid cells it wrote under the
    // sensor, and a moved map every cell under it.
    let mut world = seed_world();
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert("a".into(), cache_map(vec![0; 18], true));
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("a", Vec2::ZERO));
    let sensor = world.spawn_with(RigidBodyBundle::sensor(
        Position(Vec2::new(40.0, 24.0)),
        Collider::aabb(Vec2::new(28.0, 20.0)),
    ));
    let step = |world: &mut World| {
        physics_step(world);
        let entered = drain_sensor_events(world).len();
        let (want, _) = sensor_oracle(world);
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        assert_eq!(buffers.sensor_pairs, want, "the pairs");
        (buffers.sensor_cells, entered, buffers.sensor_pairs.len())
    };
    assert_eq!(step(&mut world), (15, 15, 15), "the first pass");
    assert_eq!(step(&mut world), (0, 0, 15), "an unchanged step");
    let edit = |world: &mut World, layer: usize, col: u32, row: u32, tile: i32| {
        assert!(
            world
                .get_resource_mut::<TilemapRegistry>()
                .unwrap()
                .set_tile("a", layer, col, row, tile)
        );
    };
    edit(&mut world, 1, 2, 1, EMPTY_TILE);
    assert_eq!(
        step(&mut world),
        (0, 0, 14),
        "a cleared cell drops its pair"
    );
    edit(&mut world, 1, 2, 1, 0);
    assert_eq!(step(&mut world), (1, 1, 15), "a filled cell is tested");
    edit(&mut world, 1, 5, 0, EMPTY_TILE);
    edit(&mut world, 1, 5, 0, 0);
    edit(&mut world, 1, 5, 2, EMPTY_TILE);
    assert_eq!(step(&mut world), (0, 0, 15), "edits outside the sensor");
    edit(&mut world, 0, 2, 1, EMPTY_TILE);
    assert_eq!(step(&mut world), (0, 0, 15), "a render layer's edit");
    edit(&mut world, 1, 1, 1, EMPTY_TILE);
    edit(&mut world, 1, 3, 1, EMPTY_TILE);
    edit(&mut world, 1, 3, 1, 0);
    assert_eq!(
        step(&mut world),
        (1, 0, 14),
        "a cell written twice is tested once"
    );
    world.get_mut::<TilemapInstance>(map).unwrap().origin.x = 8.0;
    let (tested, _, pairs) = step(&mut world);
    assert_eq!(
        (tested, pairs),
        (pairs, 11),
        "a moved map's cells, all tested"
    );
    assert_eq!(step(&mut world), (0, 0, 11));
    // A sensor that moved tests every cell under it.
    world.get_mut::<Position>(sensor).unwrap().0.x += 1.0;
    let (tested, entered, pairs) = step(&mut world);
    assert_eq!((tested, entered), (pairs, 0));
}

#[test]
fn kept_sensor_tile_pairs_are_what_testing_every_tile_finds() {
    // A still sensor keeps its tile pairs from step to step, one that moves
    // every third step and one whose mask leaves out the tiles' layer test
    // again; a body falls through them, the map is replaced and edited in
    // place and a step runs without sensors. Every step's pairs and new-pair
    // events are a full test's (`sensor_oracle`).
    let mut world = seed_world();
    let gaps = |gaps: &[usize]| {
        (0..18)
            .map(|i| if gaps.contains(&i) { -1 } else { 0 })
            .collect()
    };
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert("a".into(), cache_map(gaps(&[3, 8]), false));
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("a", Vec2::new(-48.0, 0.0)));
    let still = world.spawn_with(RigidBodyBundle::sensor(
        Position(Vec2::new(0.0, 16.0)),
        Collider::aabb(Vec2::new(30.0, 20.0)),
    ));
    let mover = world.spawn_with(RigidBodyBundle::sensor(
        Position(Vec2::new(-30.0, 8.0)),
        Collider::aabb(Vec2::splat(10.0)),
    ));
    let masked = world.spawn_with(
        RigidBodyBundle::sensor(Position(Vec2::new(10.0, 20.0)), Collider::circle(14.0))
            .with_mask(!RigidBody::DEFAULT_LAYERS),
    );
    world.spawn_with(
        RigidBodyBundle::dynamic(Position(Vec2::new(4.0, -40.0)), Collider::circle(5.0))
            .with_velocity(Velocity(Vec2::new(0.0, 60.0))),
    );
    let mut previous: Vec<u128> = Vec::new();
    let mut kept_steps = 0;
    for step in 0..48 {
        if step % 3 == 0 {
            world.get_mut::<Position>(mover).unwrap().0.x += 8.0;
        }
        if step == 20 {
            world
                .get_resource_mut::<TilemapRegistry>()
                .unwrap()
                .insert("a".into(), cache_map(gaps(&[3, 8, 14]), false));
        }
        // Registry edits under the still sensor, under the mover's path and
        // outside both.
        let edit = match step {
            8 => Some((3, 1, EMPTY_TILE)),
            10 => Some((3, 1, 0)),
            12 => Some((0, 2, EMPTY_TILE)),
            24 => Some((2, 0, EMPTY_TILE)),
            25 => Some((5, 0, EMPTY_TILE)),
            26 => Some((2, 0, 0)),
            36 => Some((4, 2, EMPTY_TILE)),
            _ => None,
        };
        if let Some((col, row, tile)) = edit {
            assert!(
                world
                    .get_resource_mut::<TilemapRegistry>()
                    .unwrap()
                    .set_tile("a", 0, col, row, tile)
            );
        }
        let sensorless = step == 30;
        if sensorless {
            for sensor in [still, mover, masked] {
                world.get_mut::<RigidBody>(sensor).unwrap().kind = BodyKind::Static;
            }
            previous.clear();
        }
        if step == 31 {
            for sensor in [still, mover, masked] {
                world.get_mut::<RigidBody>(sensor).unwrap().kind = BodyKind::Sensor;
            }
        }
        physics_step(&mut world);
        let events: Vec<SensorEntered> = {
            let queue = world
                .get_resource_mut::<EventQueue<SensorEntered>>()
                .unwrap();
            let sent = queue.iter_current().copied().collect();
            queue.flush();
            sent
        };
        if sensorless {
            continue;
        }
        let (want, order) = sensor_oracle(&world);
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        assert_eq!(buffers.sensor_pairs, want, "step {step}: the pairs");
        let new: Vec<(u64, u64)> = order
            .into_iter()
            .filter(|&(sensor, other)| {
                previous
                    .binary_search(&((u128::from(sensor) << 64) | u128::from(other)))
                    .is_err()
            })
            .collect();
        assert_eq!(events.len(), new.len(), "step {step}: the new pairs");
        for (event, (sensor, _)) in events.iter().zip(&new) {
            assert_eq!(
                entity_key(event.sensor),
                *sensor,
                "step {step}: event order"
            );
        }
        kept_steps += buffers
            .sensor_tiles
            .iter()
            .filter(|kept| kept.used == buffers.sensor_passes && !kept.pairs.is_empty())
            .count();
        previous = want;
    }
    assert!(
        kept_steps > 40,
        "the still sensor's pairs were kept: {kept_steps}"
    );
}

#[test]
fn the_tiles_stay_apart_where_staging_them_costs_the_build_more() {
    use super::pairs::keeps_tiles_apart;
    // Tiles past the moving proxies stay apart, as before: the terrain
    // row's map, and example 01's pit asleep.
    assert!(keeps_tiles_apart(29_489, 29_489, 1_029, 6));
    assert!(keeps_tiles_apart(10_093, 90_837, 9_885, 1));
    // Example 01's awake pit (11,907 balls moving beside 10,093 tiles over
    // 90,837 cells) keeps them apart while three participants or more walk,
    // and stages them at one or two, as before.
    assert!(keeps_tiles_apart(10_093, 90_837, 11_907, 6));
    assert!(keeps_tiles_apart(10_093, 90_837, 11_907, 3));
    assert!(!keeps_tiles_apart(10_093, 90_837, 11_907, 2));
    assert!(!keeps_tiles_apart(10_093, 90_837, 11_907, 1));
    // The bins of `blast`, `friction` and `slopes` stay staged with their
    // bodies at six participants, as before.
    assert!(!keeps_tiles_apart(480, 1_224, 12_000, 6));
    assert!(!keeps_tiles_apart(174, 696, 3_000, 6));
    assert!(!keeps_tiles_apart(782, 3_128, 2_000, 6));
}

#[test]
fn both_pair_grid_layouts_build_the_same_pairs() {
    // The tiles in a grid of their own or staged with the entity proxies:
    // a matter of cost, so a build's pair list is the same, pair for pair
    // and in order, with sleepers, statics, kinematic bodies and tiles.
    use crate::Pcg32;
    for seed in 0..4_u64 {
        let mut rng = Pcg32::seeded(0x5917 + seed);
        let mut world = seed_world();
        let tiles = (0..72).map(|i| if i % 7 == 3 { -1 } else { 0 }).collect();
        let mut map = cache_map(tiles, seed % 2 == 1);
        (map.width, map.height) = (12, 6);
        world
            .get_resource_mut::<TilemapRegistry>()
            .unwrap()
            .insert("a".into(), map);
        let map = world.spawn();
        world.insert(map, TilemapInstance::new("a", Vec2::new(-96.0, 20.0)));
        for i in 0..80 {
            let at = Position(Vec2::new(
                rng.next_range(-120.0, 120.0),
                rng.next_range(-60.0, 140.0),
            ));
            let collider = if i % 2 == 0 {
                Collider::aabb(Vec2::splat(rng.next_range(2.0, 14.0)))
            } else {
                Collider::circle(rng.next_range(2.0, 10.0))
            };
            let velocity = Velocity(rng.next_unit_vec2() * rng.next_range(0.0, 500.0));
            let bundle = match i % 4 {
                0 => RigidBodyBundle::r#static(at, collider),
                1 => RigidBodyBundle::kinematic(at, collider).with_velocity(velocity),
                _ => RigidBodyBundle::dynamic(at, collider).with_velocity(velocity),
            };
            world.spawn_with(bundle);
        }
        let config = *world.get_resource::<PhysicsConfig>().unwrap();
        let mut built = Vec::new();
        for split in [true, false] {
            let mut buffers = PhysicsBuffers::default();
            assert_tiles_fresh(&world, &mut buffers, "gathered");
            for proxy in buffers.proxies.iter_mut().step_by(5) {
                proxy.sleeping = proxy.is_dynamic;
            }
            buffers.grid.force_split = Some(split);
            build_pairs(&config, 1.0 / 240.0, 1.0 / 60.0, &mut buffers);
            built.push(buffers.pairs.clone());
        }
        assert_eq!(built[0], built[1], "seed {seed}");
        assert!(built[0].len() > 40, "seed {seed}: too few pairs");
    }
}

/// A seeded map for the outline's oracles: a render layer, then two
/// collision layers of 16 or 64 px cells, 8 to 40 across and 6 to 30 down,
/// filling toward the bottom in three materials, `stone` breakable at
/// health 2, none one-way; the second collision layer in physics layer 1.
fn outline_map(rng: &mut crate::Pcg32) -> TilemapData {
    let tile = if rng.next_u32().is_multiple_of(2) {
        16
    } else {
        64
    };
    let (width, height) = (8 + rng.next_u32() % 33, 6 + rng.next_u32() % 25);
    let mut data = TilemapData::new(tile, tile, width, height);
    let plain = data.add_tile("plain");
    let sand = data.add_tile("sand");
    let stone = data.add_tile("stone");
    data.set_tile_props(
        sand,
        TileProps {
            material: Some("sand".into()),
            ..TileProps::default()
        },
    );
    data.set_tile_props(
        stone,
        TileProps {
            material: Some("stone".into()),
            health: Some(2.0),
            ..TileProps::default()
        },
    );
    let decor = data.add_layer("decor", LayerKind::Render);
    data.fill(decor, plain);
    for index in 0..2 {
        let layer = data.add_layer(format!("solid{index}"), LayerKind::Collision);
        for row in 0..height {
            for col in 0..width {
                // Rows fill more toward the bottom, so floors and walls form.
                if rng.next_f32_unit() < 0.25 + 0.5 * (row as f32 / height as f32) {
                    let tile = [plain, plain, sand, stone][rng.next_u32() as usize % 4];
                    data.set_tile(layer, col, row, tile);
                }
            }
        }
        if index == 1 {
            data.set_layer_physics(
                layer,
                crate::assets::LayerPhysics {
                    layers: 1 << 1,
                    mask: RigidBody::ALL_LAYERS,
                },
            );
        }
    }
    data
}

/// Every field of a proxy as bits, in declaration order.
fn proxy_bits(proxy: &Proxy) -> [u64; 19] {
    let bits = |v: Vec2| [u64::from(v.x.to_bits()), u64::from(v.y.to_bits())];
    let (kind, extent) = match proxy.shape {
        Shape::Aabb { half_extents } => (0, half_extents),
        Shape::Circle { radius } => (1, Vec2::splat(radius)),
    };
    let entity = proxy.entity.map_or(u64::MAX, |entity| {
        (u64::from(entity.generation) << 32) | u64::from(entity.index)
    });
    let [cx, cy] = bits(proxy.center);
    let [px, py] = bits(proxy.prev_center);
    let [vx, vy] = bits(proxy.velocity);
    let [ox, oy] = bits(proxy.offset);
    let [ex, ey] = bits(extent);
    [
        entity,
        proxy.key,
        cx,
        cy,
        px,
        py,
        vx,
        vy,
        ox,
        oy,
        kind,
        ex,
        ey,
        u64::from(proxy.is_dynamic),
        u64::from(proxy.has_velocity),
        u64::from(proxy.inv_mass.to_bits()),
        u64::from(proxy.restitution.to_bits()),
        u64::from(proxy.face_mask),
        u64::from(proxy.sleeping)
            | u64::from(proxy.kinematic) << 1
            | u64::from(proxy.kept_awake) << 2,
    ]
}

/// Gathers `world` into `buffers`, then asserts the step's tile proxies,
/// their layers and their sensor identities are the per-cell gather's,
/// field by field and in order.
fn assert_tiles_today(world: &World, buffers: &mut PhysicsBuffers, when: &str) {
    gather_proxies(
        world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    let mut today = super::gather::TileArrays::default();
    super::gather::gather_tilemap_proxies(world, &mut today);
    let kept: Vec<_> = buffers.proxies[buffers.bodies..]
        .iter()
        .map(proxy_bits)
        .collect();
    let want: Vec<_> = today.proxies.iter().map(proxy_bits).collect();
    assert_eq!(kept.len(), want.len(), "{when}: tile count");
    for (at, (kept, want)) in kept.iter().zip(&want).enumerate() {
        assert_eq!(kept, want, "{when}: tile {at}");
    }
    assert_eq!(
        buffers.layers.of[buffers.bodies..],
        today.layers[..],
        "{when}: layers"
    );
    assert_eq!(buffers.tiles.ids, today.ids, "{when}: identities");
}

#[test]
fn the_step_keeps_todays_tile_proxies() {
    // Two maps of two collision layers each, edited through the registry in
    // runs of one to four writes, a cell broken, one map replaced and one
    // moved: after each change the step's tile proxies, their layers and
    // their sensor identities are the per-cell gather's.
    for seed in 0..200 {
        let mut rng = crate::Pcg32::seeded(0x0B0C_5000 + seed);
        let mut world = seed_world();
        let mut maps = Vec::new();
        for (id, x) in [("a", -900.0), ("b", 1_800.0)] {
            let data = outline_map(&mut rng);
            world
                .resource_mut::<TilemapRegistry>()
                .insert(id.into(), data);
            let map = world.spawn();
            let origin = Vec2::new(
                x + rng.next_range(-64.0, 64.0),
                rng.next_range(-200.0, 200.0),
            );
            world.insert(map, TilemapInstance::new(id, origin.round()));
            maps.push(map);
        }
        let mut buffers = PhysicsBuffers::default();
        assert_tiles_today(&world, &mut buffers, &format!("seed {seed}: first"));
        for run in 0..10 {
            for _ in 0..=rng.next_u32() % 4 {
                let id = ["a", "b"][rng.next_u32() as usize % 2];
                let data = world.resource::<TilemapRegistry>().get(id).unwrap();
                let (width, height) = (data.width, data.height);
                let (layer, col, row) = (
                    rng.next_u32() as usize % 3,
                    rng.next_u32() % width,
                    rng.next_u32() % height,
                );
                let tile = [EMPTY_TILE, EMPTY_TILE, 0, 1, 2][rng.next_u32() as usize % 5];
                assert!(
                    world
                        .resource_mut::<TilemapRegistry>()
                        .set_tile(id, layer, col, row, tile)
                );
            }
            assert_tiles_today(&world, &mut buffers, &format!("seed {seed}: run {run}"));
        }
        // A stone cell broken, when the map has one.
        let data = world.resource::<TilemapRegistry>().get("a").unwrap();
        let stone = (1..3).find_map(|layer| {
            (0..data.height).find_map(|row| {
                (0..data.width)
                    .find(|&col| data.tile_at(layer, col, row) == Some(2))
                    .map(|col| (layer, col, row))
            })
        });
        if let Some((layer, col, row)) = stone {
            let damage = world
                .resource_mut::<TilemapRegistry>()
                .damage_tile("a", layer, col, row, 2.0);
            assert_eq!(damage, TileDamage::Broken { tile: EMPTY_TILE });
            assert_tiles_today(&world, &mut buffers, &format!("seed {seed}: broken"));
        }
        let replacement = outline_map(&mut rng);
        world
            .resource_mut::<TilemapRegistry>()
            .insert("b".into(), replacement);
        assert_tiles_today(&world, &mut buffers, &format!("seed {seed}: replaced"));
        world.get_mut::<TilemapInstance>(maps[0]).unwrap().origin += Vec2::new(16.0, -64.0);
        assert_tiles_today(&world, &mut buffers, &format!("seed {seed}: moved"));
    }
}

#[test]
fn an_edit_retraces_its_chunk_and_neighbours_only() {
    // A 48 × 48 block of 16 px cells, 3 × 3 chunks, under a render layer: a
    // write re-traces the chunk of the cell and those of its four
    // neighbours, and a render or same-tile write none.
    let mut world = seed_world();
    let mut data = TilemapData::new(16, 16, 48, 48);
    let solid = data.add_tile("solid");
    let decor = data.add_layer("decor", LayerKind::Render);
    let layer = data.add_layer("solid", LayerKind::Collision);
    data.fill(layer, solid);
    data.fill(decor, solid);
    world
        .resource_mut::<TilemapRegistry>()
        .insert("block".into(), data);
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("block", Vec2::ZERO));
    physics_step(&mut world);
    let traces = |world: &World| world.resource::<PhysicsBuffers>().terrain_traces();
    assert_eq!(traces(&world), 9, "every chunk at first");
    let cases = [
        ("a chunk's interior cell", 1, 24, 24, 1),
        ("a cell on a chunk's right edge", 1, 31, 24, 2),
        ("a cell on a chunk's top edge", 1, 20, 16, 2),
        ("a chunk's corner cell", 1, 31, 31, 3),
        ("the map's corner cell", 1, 47, 47, 1),
        ("a cell of the render layer", 0, 31, 31, 0),
    ];
    for (name, layer, col, row, chunks) in cases {
        let before = traces(&world);
        for tile in [EMPTY_TILE, solid] {
            assert!(
                world
                    .resource_mut::<TilemapRegistry>()
                    .set_tile("block", layer, col, row, tile)
            );
            physics_step(&mut world);
        }
        assert_eq!(traces(&world) - before, 2 * chunks, "{name}");
    }
    // A write that changes no tile journals nothing and traces nothing.
    let before = traces(&world);
    world
        .resource_mut::<TilemapRegistry>()
        .set_tile("block", 1, 5, 5, solid);
    physics_step(&mut world);
    assert_eq!(traces(&world), before);
}

/// A map of 16 px cells drawn by rows of letters, `#` solid, `=` one-way
/// and `.` empty, in one collision layer.
fn one_way_map(rows: &[&str]) -> TilemapData {
    let (width, height) = (rows[0].len() as u32, rows.len() as u32);
    let mut data = TilemapData::new(16, 16, width, height);
    let solid = data.add_tile("solid");
    let ledge = data.add_tile("ledge");
    data.set_tile_props(
        ledge,
        TileProps {
            one_way: true,
            ..TileProps::default()
        },
    );
    let layer = data.add_layer("solid", LayerKind::Collision);
    for (row, letters) in rows.iter().enumerate() {
        for (col, letter) in letters.chars().enumerate() {
            let tile = match letter {
                '#' => solid,
                '=' => ledge,
                _ => continue,
            };
            data.set_tile(layer, col as u32, row as u32, tile);
        }
    }
    data
}

/// `world` under 900 px/s² of gravity with `data` placed at the origin.
fn one_way_world(data: TilemapData) -> World {
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    world
        .resource_mut::<TilemapRegistry>()
        .insert("ledges".into(), data);
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("ledges", Vec2::ZERO));
    world
}

#[test]
fn a_body_lands_on_a_one_way_edge_and_passes_it_from_below() {
    // A one-way ledge from x 48 to 160, its top face at y 80, over a floor
    // whose top is at y 144, with one-way cells on the floor from x 192 to
    // 256: a ball dropped on the ledge rests on it, one launched up from the
    // floor passes it and lands on it, and a box sliding along the floor
    // passes the cells on it at its speed.
    let mut world = one_way_world(one_way_map(&[
        "..............................",
        "..............................",
        "..............................",
        "..............................",
        "..............................",
        "...=======....................",
        "..............................",
        "..............................",
        "............====..............",
        "##############################",
    ]));
    let dropped = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(6.0),
        Vec2::new(136.0, 20.0),
        Vec2::ZERO,
    );
    let launched = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(6.0),
        Vec2::new(72.0, 138.0),
        Vec2::new(0.0, -500.0),
    );
    let slider = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::aabb(Vec2::splat(5.0)),
        Vec2::new(150.0, 139.0),
        Vec2::new(60.0, 0.0),
    );
    let at = |world: &World, body: Entity| world.get::<Position>(body).unwrap().0;
    let mut highest = f32::MAX;
    for _ in 0..180 {
        physics_step(&mut world);
        highest = highest.min(at(&world, launched).y);
        let slid = at(&world, slider);
        assert!(
            (slid.y - 139.0).abs() < 0.5,
            "the box left the floor at {slid}"
        );
    }
    let rest = at(&world, dropped).y + 6.0;
    assert!(
        (rest - 80.0).abs() < 0.5,
        "the dropped ball rests at {rest}"
    );
    assert!(
        highest + 6.0 < 80.0,
        "the launched ball rose past the ledge: {highest}"
    );
    let landed = at(&world, launched).y + 6.0;
    assert!((landed - 80.0).abs() < 0.5, "and landed on it at {landed}");
    let slid = at(&world, slider);
    let speed = world.get::<Velocity>(slider).unwrap().0;
    assert!(slid.x > 261.0, "the box passed the cells: {slid}");
    assert!((speed.x - 60.0).abs() < 1.0e-3, "at its speed: {speed}");
}

#[test]
fn a_stack_rests_on_a_one_way_edge() {
    // Ten 12 px boxes dropped in a column onto a one-way ledge whose top face
    // is at y 160, nothing under it: after 600 steps every box rests above
    // the face.
    let mut rows = vec!["...................."; 16];
    rows[10] = ".....==========.....";
    let mut world = one_way_world(one_way_map(&rows));
    let boxes: Vec<Entity> = (0..10)
        .map(|i| {
            spawn_body(
                &mut world,
                RigidBody::dynamic(),
                Collider::aabb(Vec2::splat(6.0)),
                Vec2::new(160.0, 150.0 - 14.0 * i as f32),
                Vec2::ZERO,
            )
        })
        .collect();
    let mut deepest = f32::MIN;
    for _ in 0..600 {
        physics_step(&mut world);
        for &body in &boxes {
            let bottom = world.get::<Position>(body).unwrap().0.y + 6.0;
            deepest = deepest.max(bottom);
        }
    }
    assert!(deepest < 160.0 + 1.0, "a box sank to {deepest}");
    let bottom = world.get::<Position>(boxes[0]).unwrap().0.y + 6.0;
    assert!(
        (bottom - 160.0).abs() < 1.0,
        "the stack stands on the face: {bottom}"
    );
}

#[test]
fn a_cell_turned_one_way_wakes_its_sleepers() {
    // A 6 px box asleep on a solid cell's top inside the one-way cell over
    // it, and a 12 px box asleep on the floor against a solid cell's side:
    // each cell set one-way through the registry, both boxes are awake at
    // the next step, and the first falls through its cell, now covered, to
    // the floor.
    let mut world = one_way_world(one_way_map(&[
        "............",
        "............",
        "............",
        "............",
        "..=.........",
        "..#.........",
        "........#...",
        "############",
    ]));
    let small = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::aabb(Vec2::splat(3.0)),
        Vec2::new(40.0, 77.0),
        Vec2::ZERO,
    );
    let beside = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::aabb(Vec2::splat(6.0)),
        Vec2::new(122.0, 106.0),
        Vec2::ZERO,
    );
    for _ in 0..90 {
        physics_step(&mut world);
    }
    let sleeping = |world: &World, body: Entity| {
        world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .is_sleeping(body)
    };
    assert!(
        sleeping(&world, small) && sleeping(&world, beside),
        "both asleep"
    );
    let small_y = world.get::<Position>(small).unwrap().0.y;
    assert!(
        (small_y + 3.0 - 80.0).abs() < 0.5,
        "on the cell at {small_y}"
    );
    for (col, row) in [(2, 5), (8, 6)] {
        assert!(
            world
                .resource_mut::<TilemapRegistry>()
                .set_tile("ledges", 0, col, row, 1)
        );
    }
    physics_step(&mut world);
    assert!(!sleeping(&world, small), "the small box woke");
    assert!(!sleeping(&world, beside), "the box beside the cell woke");
    for _ in 0..60 {
        physics_step(&mut world);
    }
    let fallen = world.get::<Position>(small).unwrap().0.y + 3.0;
    assert!(
        (fallen - 112.0).abs() < 0.5,
        "it fell to the floor: {fallen}"
    );
}

/// [`seed_world`] with the contact record's queues, so the step keeps it.
fn record_world() -> World {
    let mut world = seed_world();
    world.insert_resource(EventQueue::<ContactBegan>::new());
    world.insert_resource(EventQueue::<ContactEnded>::new());
    world
}

/// Every begin and end the last step sent, flushing both queues.
fn drain_contacts(world: &mut World) -> (Vec<ContactBegan>, Vec<ContactEnded>) {
    let began = world.resource_mut::<EventQueue<ContactBegan>>();
    let sent_began: Vec<ContactBegan> = began.iter_current().copied().collect();
    began.flush();
    let ended = world.resource_mut::<EventQueue<ContactEnded>>();
    let sent_ended: Vec<ContactEnded> = ended.iter_current().copied().collect();
    ended.flush();
    (sent_began, sent_ended)
}

/// Steps `world` `steps` times, gathering every begin and end.
fn step_contacts(world: &mut World, steps: usize) -> (Vec<ContactBegan>, Vec<ContactEnded>) {
    let (mut began, mut ended) = (Vec::new(), Vec::new());
    for _ in 0..steps {
        physics_step(world);
        let (b, e) = drain_contacts(world);
        began.extend(b);
        ended.extend(e);
        world.resource_mut::<EventQueue<CollisionEvent>>().flush();
    }
    (began, ended)
}

#[test]
fn contacts_begin_and_end_once_per_touch() {
    let mut world = record_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let floor = spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(200.0, 10.0)),
        Vec2::new(0.0, 100.0),
    );
    let ball = spawn_ball(&mut world, Vec2::new(0.0, 40.0));
    let (began, ended) = step_contacts(&mut world, 200);
    assert_eq!(began.len(), 1, "{began:?}");
    let begin = began[0];
    assert_eq!((begin.a, begin.b, begin.tile), (ball, Some(floor), None));
    assert!((begin.normal - Vec2::NEG_Y).length() < 1e-6, "{begin:?}");
    assert!(begin.speed > 100.0, "a 30 px fall lands at {}", begin.speed);
    assert!(ended.is_empty(), "{ended:?}");
    assert!(is_sleeping(&world, ball), "the ball rests asleep");
    // Launched off: one end, and nothing while it flies.
    world.get_mut::<Velocity>(ball).unwrap().0 = Vec2::new(0.0, -600.0);
    wake(&mut world, ball);
    let (began, ended) = step_contacts(&mut world, 30);
    assert!(began.is_empty(), "{began:?}");
    assert_eq!(ended, [ContactEnded::new(ball, Some(floor))]);
}

/// A ball dropped 30 px onto a static floor in a World built with
/// `PhysicsPlugin`, whose game registers `ContactBegan` when `listens`: the
/// World after 60 steps, the ball, the floor and the begins sent.
fn plugin_landing(listens: bool) -> (World, Entity, Entity, Vec<ContactBegan>) {
    use crate::physics::PhysicsPlugin;
    use crate::schedule::{Plugin, Schedule};

    let mut world = seed_world();
    PhysicsPlugin.build(&mut Schedule::new(), &mut world);
    if listens {
        world.register_event::<ContactBegan>();
    }
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let floor = spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(200.0, 10.0)),
        Vec2::new(0.0, 100.0),
    );
    let ball = spawn_ball(&mut world, Vec2::new(0.0, 40.0));
    let mut began = Vec::new();
    for _ in 0..60 {
        physics_step(&mut world);
        if let Some(queue) = world.get_resource_mut::<EventQueue<ContactBegan>>() {
            began.extend(queue.iter_current().copied());
            queue.flush();
        }
        world.resource_mut::<EventQueue<CollisionEvent>>().flush();
    }
    (world, ball, floor, began)
}

#[test]
fn the_record_waits_for_a_game_to_register_a_contact_queue() {
    let (world, ..) = plugin_landing(false);
    assert!(!world.has_resource::<EventQueue<ContactBegan>>());
    assert!(!world.has_resource::<EventQueue<ContactEnded>>());
    let extra = &world.resource::<PhysicsBuffers>().extra;
    assert!(!extra.record_on, "nothing listens");
    assert!(extra.record.entries.is_empty(), "the landing left no pair");
    let (world, ball, floor, began) = plugin_landing(true);
    assert!(world.resource::<PhysicsBuffers>().extra.record_on);
    assert_eq!(began.len(), 1, "{began:?}");
    assert_eq!((began[0].a, began[0].b), (ball, Some(floor)));
}

/// A ball of radius 10 at 300 px/s along x, `gap` px short of a static
/// wall at the step's start, with `restitution`: its begins and ends over
/// 60 steps without gravity.
fn impact(gap: f32, restitution: f32) -> (Entity, Entity, Vec<ContactBegan>, Vec<ContactEnded>) {
    let mut world = record_world();
    let wall = spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(10.0, 100.0)),
        Vec2::new(100.0, 0.0),
    );
    let ball = spawn_body(
        &mut world,
        RigidBody::dynamic().with_restitution(restitution),
        Collider::circle(10.0),
        Vec2::new(90.0 - 10.0 - gap, 0.0),
        Vec2::new(300.0, 0.0),
    );
    let (began, ended) = step_contacts(&mut world, 60);
    (ball, wall, began, ended)
}

#[test]
fn a_contact_begins_at_its_impact_speed() {
    for restitution in [0.0, 0.5] {
        for gap in [0.5, 3.0, 12.0] {
            let (ball, wall, began, ended) = impact(gap, restitution);
            assert_eq!(
                began.len(),
                1,
                "gap {gap}, restitution {restitution}: {began:?}"
            );
            let begin = began[0];
            assert_eq!((begin.a, begin.b), (ball, Some(wall)));
            assert!(
                (begin.speed - 300.0).abs() <= 3.0,
                "gap {gap}, restitution {restitution}: began at {}",
                begin.speed
            );
            // The bounced ball leaves once; the inelastic one stays.
            let ends = usize::from(restitution > 0.0);
            assert_eq!(ended.len(), ends, "gap {gap}, restitution {restitution}");
        }
    }
}

#[test]
fn a_knocked_ball_begins_at_its_knock_speed() {
    // A ball resting `gap` px from a wall is struck by an equal one at
    // `speed`; the pair's begin reads the knock, not the rest its contact
    // was built in. At 0.5 px the at-rest margin holds the wall's contact;
    // at 1.5 px only the arrival pass meets the wall in time.
    for (gap, speed) in [(0.5, 600.0), (1.5, 1_200.0)] {
        let mut world = record_world();
        let wall = spawn_static(
            &mut world,
            Collider::aabb(Vec2::new(10.0, 100.0)),
            Vec2::new(100.0, 0.0),
        );
        let target = spawn_ball(&mut world, Vec2::new(90.0 - 10.0 - gap, 0.0));
        let striker = spawn_body(
            &mut world,
            RigidBody::dynamic(),
            Collider::circle(10.0),
            Vec2::new(90.0 - 10.0 - gap - 22.0, 0.0),
            Vec2::new(speed, 0.0),
        );
        let (began, _) = step_contacts(&mut world, 10);
        let wall_begins: Vec<&ContactBegan> = began.iter().filter(|b| b.b == Some(wall)).collect();
        assert_eq!(wall_begins.len(), 1, "gap {gap}: {began:?}");
        let begin = wall_begins[0];
        assert_eq!(begin.a, target, "gap {gap}");
        assert!(
            begin.speed > 100.0 && begin.speed <= speed / 2.0 * 1.03,
            "gap {gap}: struck at {speed}, the wall's begin at {}",
            begin.speed
        );
        assert!(began.iter().any(|b| b.a == striker || b.b == Some(striker)));
        if gap > 1.0 {
            let clamps = world.resource::<PhysicsBuffers>().arrival.clamps;
            assert!(clamps > 0, "the arrival pass clamped nothing");
        }
    }
}

#[test]
fn a_sleeping_pile_neither_ends_nor_begins() {
    let mut world = record_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    let (began, _) = step_contacts(&mut world, 150);
    assert_eq!(began.len(), 2, "floor and stack: {began:?}");
    assert!(is_sleeping(&world, bottom) && is_sleeping(&world, top));
    // Woken, it settles and sleeps again, touching throughout.
    wake(&mut world, bottom);
    assert!(!is_sleeping(&world, bottom));
    let (began, ended) = step_contacts(&mut world, 150);
    assert!(began.is_empty() && ended.is_empty(), "{began:?} {ended:?}");
    assert!(is_sleeping(&world, bottom), "the pile sleeps again");

    // A ball asleep on a still kinematic deck keeps its contact while the
    // deck is written a hair aside, and ends it when the deck goes.
    let mut world = record_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let deck = spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::new(60.0, 8.0)),
        Vec2::new(0.0, 108.0),
        Vec2::ZERO,
    );
    let ball = spawn_ball(&mut world, Vec2::new(0.0, 90.0));
    let (began, _) = step_contacts(&mut world, 120);
    assert_eq!(began.len(), 1, "{began:?}");
    assert!(is_sleeping(&world, ball), "the ball sleeps on the deck");
    let at = world.get::<Position>(deck).unwrap().0;
    teleport(&mut world, deck, at + Vec2::new(0.25, 0.0));
    let (began, ended) = step_contacts(&mut world, 2);
    assert!(began.is_empty() && ended.is_empty(), "{began:?} {ended:?}");
    assert!(is_sleeping(&world, ball), "a kinematic write wakes nothing");
    teleport(&mut world, deck, at + Vec2::new(0.0, 400.0));
    let (began, ended) = step_contacts(&mut world, 2);
    assert!(began.is_empty(), "{began:?}");
    assert_eq!(ended, [ContactEnded::new(ball, Some(deck))]);
}

#[test]
fn a_body_leaving_a_sleeper_ends_their_contact() {
    // Below the wake threshold the sleeper stays asleep, so only the
    // awake body's solve can tell the touch is over.
    let mut world = record_world();
    let sleeper = spawn_ball(&mut world, Vec2::ZERO);
    for _ in 0..60 {
        physics_step(&mut world);
    }
    assert!(is_sleeping(&world, sleeper));
    let mover = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(10.0),
        Vec2::new(20.0, 0.0),
        Vec2::new(-5.0, 0.0),
    );
    let (began, ended) = step_contacts(&mut world, 3);
    assert_eq!(began.len(), 1, "{began:?}");
    assert!(ended.is_empty(), "{ended:?}");
    world.get_mut::<Velocity>(mover).unwrap().0 = Vec2::new(10.0, 0.0);
    let (began, ended) = step_contacts(&mut world, 20);
    assert!(began.is_empty(), "{began:?}");
    assert_eq!(ended.len(), 1, "{ended:?}");
    let end = ended[0];
    assert!(
        (end.a, end.b) == (mover, Some(sleeper)) || (end.a, end.b) == (sleeper, Some(mover)),
        "{end:?}"
    );
    assert!(is_sleeping(&world, sleeper), "the sleeper never woke");
}

/// The ends the record sends over 10 steps for a crate (half 8) resting on a
/// static box floor or a tile row (top y 90), spawned before or after it,
/// turned static after `settle` steps and then `change`d (0 moved away, 1
/// shrunk, 2 its floor moved away), and the begins it owes them for.
fn frozen_crate_ends(
    tiles: bool,
    crate_first: bool,
    settle: usize,
    change: u8,
) -> (Vec<ContactEnded>, Vec<ContactBegan>) {
    let mut world = record_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let spawn_crate = |world: &mut World| {
        let collider = Collider::aabb(Vec2::splat(8.0));
        spawn_body(
            world,
            RigidBody::dynamic(),
            collider,
            Vec2::new(0.0, 81.0),
            Vec2::ZERO,
        )
    };
    let early = crate_first.then(|| spawn_crate(&mut world));
    let floor = if tiles {
        spawn_map(
            &mut world,
            "floor",
            Vec2::new(-512.0, 90.0),
            64,
            vec![vec![0; 64]],
        );
        None
    } else {
        let collider = Collider::aabb(Vec2::new(200.0, 10.0));
        Some(spawn_static(&mut world, collider, Vec2::new(0.0, 100.0)))
    };
    let crate_ = early.unwrap_or_else(|| spawn_crate(&mut world));
    let (began, ended) = step_contacts(&mut world, settle);
    assert!(!began.is_empty() && ended.is_empty(), "{began:?} {ended:?}");
    world.get_mut::<RigidBody>(crate_).unwrap().kind = BodyKind::Static;
    let (b, e) = step_contacts(&mut world, 2);
    assert!(
        b.is_empty() && e.is_empty(),
        "the freeze alone sent {b:?} {e:?}"
    );
    match change {
        0 => world.get_mut::<Position>(crate_).unwrap().0 = Vec2::new(0.0, -500.0),
        1 => *world.get_mut::<Collider>(crate_).unwrap() = Collider::aabb(Vec2::splat(2.0)),
        _ => world.get_mut::<Position>(floor.unwrap()).unwrap().0 = Vec2::new(0.0, 700.0),
    }
    let (_, ended) = step_contacts(&mut world, 10);
    (ended, began)
}

#[test]
fn a_body_turned_static_ends_its_contacts_once_apart() {
    // A crate resting on a floor, turned static: no substep solves its
    // pairs, so the record once kept them touching while it or its floor
    // moved away or it shrank, and sent no `ContactEnded`. Asleep or awake
    // at the freeze, each begun pair ends once its sides no longer overlap.
    for tiles in [false, true] {
        for crate_first in [false, true] {
            for settle in [60, 6] {
                for change in 0..3u8 {
                    if tiles && change == 2 {
                        continue;
                    }
                    let (ended, began) = frozen_crate_ends(tiles, crate_first, settle, change);
                    let owed: Vec<ContactEnded> = began
                        .iter()
                        .map(|b| {
                            let end = ContactEnded::new(b.a, b.b);
                            match b.tile {
                                Some(tile) => end.with_tile(tile),
                                None => end,
                            }
                        })
                        .collect();
                    assert_eq!(
                        ended, owed,
                        "tiles {tiles}, crate first {crate_first}, settle {settle}, change {change}"
                    );
                }
            }
        }
    }
}

/// The ends and begins of a ball's floor contact over 30 steps after a
/// striker closing at 240 px/s from `gap` px off wakes it, the ball asleep
/// on a floor wide enough that it never leaves it, at 1/60 s and gravity
/// 900. `order`: 0 the floor spawned first, 1 the ball first, 2 a far
/// static first. `striker`: 0 a dynamic ball spawned at the strike, 1 one
/// spawned first and parked asleep, then written into place, 2 a kinematic
/// box.
fn late_woken_floor_contact(order: u8, striker: u8, gap: f32) -> (usize, usize) {
    let mut world = record_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let floor_collider = Collider::aabb(Vec2::new(1_200.0, 10.0));
    let floor_at = Vec2::new(0.0, 100.0);
    let parked = (striker == 1).then(|| spawn_ball(&mut world, Vec2::new(-150.0, 80.0)));
    let (floor, ball) = match order {
        0 => {
            let floor = spawn_static(&mut world, floor_collider, floor_at);
            (floor, spawn_ball(&mut world, Vec2::new(0.0, 80.0)))
        }
        1 => {
            let ball = spawn_ball(&mut world, Vec2::new(0.0, 80.0));
            (spawn_static(&mut world, floor_collider, floor_at), ball)
        }
        _ => {
            let far = Collider::aabb(Vec2::splat(10.0));
            spawn_static(&mut world, far, Vec2::new(5_000.0, -5_000.0));
            let floor = spawn_static(&mut world, floor_collider, floor_at);
            (floor, spawn_ball(&mut world, Vec2::new(0.0, 80.0)))
        }
    };
    let _ = step_contacts(&mut world, 120);
    assert!(
        is_sleeping(&world, ball),
        "the ball sleeps before the strike"
    );
    let rest = world.get::<Position>(ball).unwrap().0;
    let at = Vec2::new(rest.x - 20.0 - gap, rest.y);
    let velocity = Vec2::new(240.0, 0.0);
    match (striker, parked) {
        (1, Some(parked)) => {
            world.get_mut::<Position>(parked).unwrap().0 = at;
            world.get_mut::<Velocity>(parked).unwrap().0 = velocity;
        }
        (2, _) => {
            spawn_kinematic(&mut world, Collider::aabb(Vec2::splat(10.0)), at, velocity);
        }
        _ => {
            spawn_body(
                &mut world,
                RigidBody::dynamic(),
                Collider::circle(10.0),
                at,
                velocity,
            );
        }
    }
    let (began, ended) = step_contacts(&mut world, 30);
    let names = |a: Entity, b: Option<Entity>| {
        (a == ball && b == Some(floor)) || (a == floor && b == Some(ball))
    };
    assert!(
        (world.get::<Position>(ball).unwrap().0.y - rest.y).abs() < 0.5,
        "the ball stays on the floor"
    );
    (
        ended.iter().filter(|e| names(e.a, e.b)).count(),
        began.iter().filter(|b| names(b.a, b.b)).count(),
    )
}

#[test]
fn a_sleeper_woken_in_the_last_substep_keeps_its_floor_contact() {
    // A substep moves the striker 1 px and the speculative margin is 1 px
    // plus 4 · slop, so a gap in [4, 5) or [8, 9) wakes the ball in a
    // step's last substep, the others earlier. No pair of the ball's was
    // built while it slept, so none was solved in that step; the floor
    // contact it still rests on neither ends nor begins again.
    let mut failures = Vec::new();
    for striker in 0..3_u8 {
        for order in 0..3_u8 {
            for gap in [3.5_f32, 4.0, 4.5, 4.75, 5.5, 6.5, 8.25, 9.5] {
                let (ends, begins) = late_woken_floor_contact(order, striker, gap);
                if ends + begins > 0 {
                    failures.push((striker, order, gap, ends, begins));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "(striker, order, gap, ends, begins) of a floor contact that never parted: {failures:?}"
    );
}

#[test]
fn a_late_woken_stack_keeps_its_resting_contacts() {
    // A two-ball stack asleep on a floor; a ball 4.5 px off the bottom one
    // at 240 px/s wakes it in the strike's last substep. Its floor contact
    // and the top ball's on it do not end at the wake and begin again.
    let mut world = record_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    let _ = step_contacts(&mut world, 150);
    assert!(is_sleeping(&world, bottom) && is_sleeping(&world, top));
    let rest = world.get::<Position>(bottom).unwrap().0;
    spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(6.0),
        Vec2::new(rest.x - 12.0 - 4.5, rest.y),
        Vec2::new(240.0, 0.0),
    );
    let (_, ended) = step_contacts(&mut world, 1);
    let (began, _) = step_contacts(&mut world, 1);
    let rebegun: Vec<(Entity, Option<Entity>)> = ended
        .iter()
        .filter(|e| {
            began
                .iter()
                .any(|b| (b.a, b.b) == (e.a, e.b) || (Some(b.a), b.b) == (e.b, Some(e.a)))
        })
        .map(|e| (e.a, e.b))
        .collect();
    assert!(
        rebegun.is_empty(),
        "pairs ended at the wake and begun the next step: {rebegun:?}"
    );
}

#[test]
fn a_despawned_body_ends_its_contacts() {
    let mut world = record_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    let floor = spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(200.0, 10.0)),
        Vec2::new(0.0, 100.0),
    );
    let ball = spawn_ball(&mut world, Vec2::new(0.0, 79.0));
    let (began, _) = step_contacts(&mut world, 30);
    assert_eq!(began.len(), 1);
    world.despawn(ball);
    let (began, ended) = step_contacts(&mut world, 2);
    assert!(began.is_empty());
    assert_eq!(ended, [ContactEnded::new(ball, Some(floor))]);
}

#[test]
fn contact_events_name_the_tile_cell() {
    let mut world = record_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    // Two collision layers of a 3 × 3 map, each solid at column 1, row 2
    // alone, so the ball's pairs are that cell's in each layer.
    let mut cell_row = vec![-1; 9];
    cell_row[7] = 0;
    let layers = || vec![cell_row.clone(), cell_row.clone()];
    let map = spawn_map(&mut world, "two", Vec2::ZERO, 3, layers());
    // A ball of radius 6 over the cell's middle (x 16..32).
    let ball = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(6.0),
        Vec2::new(24.0, 20.0),
        Vec2::ZERO,
    );
    let mut collisions = Vec::new();
    let (mut began, mut ended) = (Vec::new(), Vec::new());
    for _ in 0..120 {
        physics_step(&mut world);
        collisions.extend(drain_events(&mut world));
        let (b, e) = drain_contacts(&mut world);
        began.extend(b);
        ended.extend(e);
    }
    let cell = |map: Entity, layer: usize| TileHit {
        map,
        layer,
        col: 1,
        row: 2,
    };
    assert!(ended.is_empty(), "{ended:?}");
    let begun: Vec<Option<TileHit>> = began.iter().map(|b| b.tile).collect();
    assert_eq!(
        begun,
        [Some(cell(map, 0)), Some(cell(map, 1))],
        "a pair a layer"
    );
    assert!(began.iter().all(|b| b.a == ball && b.b.is_none()));
    assert!(
        collisions
            .iter()
            .any(|c| c.a == ball && c.tile == Some(cell(map, 1))),
        "the collision events name the cell"
    );
    // The map replaced in place, layer 1 emptied: its pair ends, layer 0's
    // stands.
    world.resource_mut::<TilemapRegistry>().insert(
        "two".into(),
        map_data(3, vec![cell_row.clone(), vec![-1; 9]]),
    );
    let (began, ended) = step_contacts(&mut world, 3);
    assert!(began.is_empty(), "{began:?}");
    assert_eq!(
        ended,
        [ContactEnded::new(ball, None).with_tile(cell(map, 1))]
    );
    // Another map in its place: the old pair ends, the new ones begin.
    world.despawn(map);
    let other = spawn_map(&mut world, "two", Vec2::ZERO, 3, layers());
    let (began, ended) = step_contacts(&mut world, 3);
    assert_eq!(
        ended,
        [ContactEnded::new(ball, None).with_tile(cell(map, 0))]
    );
    let begun: Vec<Option<TileHit>> = began.iter().map(|b| b.tile).collect();
    assert_eq!(begun, [Some(cell(other, 0)), Some(cell(other, 1))]);
}

#[test]
fn collision_events_carry_their_builds_speed() {
    // A resting ball's contact is built at rest.
    let mut world = record_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(200.0, 10.0)),
        Vec2::new(0.0, 100.0),
    );
    let ball = spawn_ball(&mut world, Vec2::new(0.0, 79.0));
    for _ in 0..20 {
        physics_step(&mut world);
        drain_events(&mut world);
    }
    world.get_mut::<Velocity>(ball).unwrap().0 = Vec2::ZERO;
    physics_step(&mut world);
    let resting = drain_events(&mut world);
    assert!(!resting.is_empty());
    assert!(resting.iter().all(|event| event.speed < 1.0), "{resting:?}");
    // The safety net's clamp names the speed it stopped.
    let mut world = record_world();
    spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(2.0, 50.0)),
        Vec2::new(50.0, 0.0),
    );
    spawn_ball(&mut world, Vec2::ZERO);
    let config = *world.resource::<PhysicsConfig>();
    let mut buffers = PhysicsBuffers::default();
    gather_proxies(
        &world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    buffers.static_grid.begin_frame();
    build_pairs(&config, 1.0 / 240.0, 1.0 / 60.0, &mut buffers);
    let ball_index = buffers.proxies.iter().position(|p| p.is_dynamic).unwrap();
    let proxy = &mut buffers.proxies[ball_index];
    proxy.prev_center = Vec2::ZERO;
    proxy.center = Vec2::new(100.0, 0.0);
    proxy.velocity = Vec2::new(6_000.0, 0.0);
    let PhysicsBuffers {
        proxies,
        bodies,
        layers,
        grid,
        static_grid,
        candidates,
        events,
        tiles,
        extra,
        ..
    } = &mut buffers;
    speculative_pass(
        &config,
        proxies,
        *bodies,
        layers,
        grid,
        static_grid,
        candidates,
        events,
        &mut extra.sent.found,
        tiles,
        None,
    );
    assert_eq!(events.len(), 1, "{events:?}");
    assert_eq!((events[0].penetration, events[0].speed), (0.0, 6_000.0));
}

#[test]
fn a_sensor_reports_each_exit() {
    let mut world = seed_world();
    let map = spawn_map(&mut world, "floor", Vec2::new(-8.0, 30.0), 1, vec![vec![0]]);
    let sensor = spawn_sensor(
        &mut world,
        Collider::aabb(Vec2::new(20.0, 30.0)),
        Vec2::new(0.0, 10.0),
        Vec2::ZERO,
    );
    let small = Collider::aabb(Vec2::splat(2.0));
    let leaving = spawn_static(&mut world, small, Vec2::new(-10.0, 0.0));
    let doomed = spawn_static(&mut world, small, Vec2::ZERO);
    let masked = spawn_body(
        &mut world,
        RigidBody::r#static().with_layers(1 << 1),
        small,
        Vec2::new(10.0, 0.0),
        Vec2::ZERO,
    );
    physics_step(&mut world);
    assert_eq!(
        drain_sensor_events(&mut world).len(),
        4,
        "three bodies and a cell"
    );
    assert!(drain_sensor_exits(&mut world).is_empty());
    let mut exits = Vec::new();
    world.get_mut::<Position>(leaving).unwrap().0 = Vec2::new(500.0, 0.0);
    physics_step(&mut world);
    exits.push(drain_sensor_exits(&mut world));
    world.despawn(doomed);
    physics_step(&mut world);
    exits.push(drain_sensor_exits(&mut world));
    world.get_mut::<RigidBody>(sensor).unwrap().mask = RigidBody::ALL_LAYERS & !(1 << 1);
    physics_step(&mut world);
    exits.push(drain_sensor_exits(&mut world));
    assert!(
        world
            .resource_mut::<TilemapRegistry>()
            .set_tile("floor", 0, 0, 0, EMPTY_TILE)
    );
    physics_step(&mut world);
    exits.push(drain_sensor_exits(&mut world));
    let cell = TileHit {
        map,
        layer: 0,
        col: 0,
        row: 0,
    };
    assert_eq!(
        exits,
        [
            vec![SensorExited::new(sensor, Some(leaving))],
            vec![SensorExited::new(sensor, Some(doomed))],
            vec![SensorExited::new(sensor, Some(masked))],
            vec![SensorExited::new(sensor, None).with_tile(cell)],
        ]
    );
    assert!(
        drain_sensor_events(&mut world).is_empty(),
        "no entry on the way"
    );
}

/// A sensor circle of radius 4, swept or plain, at `at` moving at
/// `velocity`, without gravity.
fn spawn_sweeper(world: &mut World, swept: bool, at: Vec2, velocity: Vec2) -> Entity {
    let body = if swept {
        RigidBody::sensor().with_swept()
    } else {
        RigidBody::sensor()
    };
    spawn_body(world, body, Collider::circle(4.0), at, velocity)
}

#[test]
fn a_swept_sensor_meets_what_it_passes() {
    // At 3,000 px/s it moves 50 px a step, from x -25 past a ball at the
    // origin to 25: they first touch with the sensor at x -8.
    for swept in [true, false] {
        let mut world = seed_world();
        let ball = spawn_body(
            &mut world,
            RigidBody::dynamic(),
            Collider::circle(4.0),
            Vec2::ZERO,
            Vec2::ZERO,
        );
        let sensor = spawn_sweeper(
            &mut world,
            swept,
            Vec2::new(-25.0, 0.0),
            Vec2::new(3_000.0, 0.0),
        );
        physics_step(&mut world);
        let entered = drain_sensor_entries(&mut world);
        physics_step(&mut world);
        let exited = drain_sensor_exits(&mut world);
        if swept {
            assert_eq!(
                entered,
                [SensorEntered::new(sensor, Some(ball)).with_point(Vec2::ZERO)]
            );
            assert_eq!(exited, [SensorExited::new(sensor, Some(ball))]);
        } else {
            assert!(
                entered.is_empty() && exited.is_empty(),
                "a plain sensor saw it"
            );
        }
    }
}

#[test]
fn a_swept_sensor_follows_a_bounce() {
    // A ball at 3,000 px/s crosses a still sensor, bounces off the wall
    // beyond and crosses back within one step, outside the sensor at both
    // of the step's ends.
    for swept in [true, false] {
        let mut world = seed_world();
        spawn_static(
            &mut world,
            Collider::aabb(Vec2::new(10.0, 50.0)),
            Vec2::new(100.0, 0.0),
        );
        let ball = spawn_body(
            &mut world,
            RigidBody::dynamic().with_restitution(1.0),
            Collider::circle(4.0),
            Vec2::new(60.0, 0.0),
            Vec2::new(3_000.0, 0.0),
        );
        let sensor = spawn_body(
            &mut world,
            if swept {
                RigidBody::sensor().with_swept()
            } else {
                RigidBody::sensor()
            },
            Collider::aabb(Vec2::splat(1.0)),
            Vec2::new(80.0, 0.0),
            Vec2::ZERO,
        );
        physics_step(&mut world);
        let at = world.get::<Position>(ball).unwrap().0;
        let velocity = world.get::<Velocity>(ball).unwrap().0;
        assert!(
            at.x + 4.0 < 79.0 && velocity.x < 0.0,
            "the ball came back: at {at}, {velocity}"
        );
        let entered = drain_sensor_entries(&mut world);
        if swept {
            assert_eq!(entered.len(), 1, "{entered:?}");
            assert_eq!((entered[0].sensor, entered[0].other), (sensor, Some(ball)));
        } else {
            assert!(entered.is_empty(), "a plain sensor saw it");
        }
    }
}

#[test]
fn a_swept_sensor_meets_a_body_knocked_through_it() {
    // A resting ball struck at 3,000 px/s flies across a still sensor 12 px
    // on within the step, past the box its pairs were staged with.
    let mut world = seed_world();
    let target = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(4.0),
        Vec2::ZERO,
        Vec2::ZERO,
    );
    spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(4.0),
        Vec2::new(-10.0, 0.0),
        Vec2::new(3_000.0, 0.0),
    );
    let sensor = spawn_body(
        &mut world,
        RigidBody::sensor().with_swept(),
        Collider::aabb(Vec2::splat(1.0)),
        Vec2::new(12.0, 0.0),
        Vec2::ZERO,
    );
    physics_step(&mut world);
    let at = world.get::<Position>(target).unwrap().0;
    assert!(
        at.x - 4.0 > 13.0,
        "the ball stopped short of the far side, at {at}"
    );
    let entered = drain_sensor_entries(&mut world);
    assert!(
        entered
            .iter()
            .any(|e| (e.sensor, e.other) == (sensor, Some(target))),
        "{entered:?}"
    );
}

#[test]
fn a_swept_sensor_counts_a_start_overlap() {
    // Overlapping a ball and a static box where its step starts: met at
    // once, each at its centre.
    let mut world = seed_world();
    let ball = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(4.0),
        Vec2::new(2.0, 0.0),
        Vec2::ZERO,
    );
    let post = spawn_static(
        &mut world,
        Collider::aabb(Vec2::splat(3.0)),
        Vec2::new(-3.0, 2.0),
    );
    let sensor = spawn_sweeper(&mut world, true, Vec2::ZERO, Vec2::new(0.0, 3_000.0));
    physics_step(&mut world);
    let entered = drain_sensor_entries(&mut world);
    assert_eq!(
        entered,
        [
            SensorEntered::new(sensor, Some(ball)).with_point(Vec2::new(2.0, 0.0)),
            SensorEntered::new(sensor, Some(post)).with_point(Vec2::new(-3.0, 2.0)),
        ]
    );
}

#[test]
fn sensor_events_name_their_cells() {
    // A plain sensor over two cells names each at its centre, and both on
    // its way out; a swept one names the cell it crosses within a step.
    let mut world = seed_world();
    let map = spawn_map(&mut world, "pair", Vec2::ZERO, 2, vec![vec![0, 0]]);
    let cell = |col: u32| TileHit {
        map,
        layer: 0,
        col,
        row: 0,
    };
    let plain = spawn_sensor(
        &mut world,
        Collider::aabb(Vec2::new(12.0, 4.0)),
        Vec2::new(16.0, 8.0),
        Vec2::ZERO,
    );
    physics_step(&mut world);
    assert_eq!(
        drain_sensor_entries(&mut world),
        [
            SensorEntered::new(plain, None)
                .with_tile(cell(0))
                .with_point(Vec2::new(8.0, 8.0)),
            SensorEntered::new(plain, None)
                .with_tile(cell(1))
                .with_point(Vec2::new(24.0, 8.0)),
        ]
    );
    world.get_mut::<Position>(plain).unwrap().0 = Vec2::new(16.0, 400.0);
    physics_step(&mut world);
    // Exits come in pair order, which a tile's identity hash sets.
    let mut exits = drain_sensor_exits(&mut world);
    exits.sort_by_key(|exit| exit.tile.map(|tile| tile.col));
    assert_eq!(
        exits,
        [
            SensorExited::new(plain, None).with_tile(cell(0)),
            SensorExited::new(plain, None).with_tile(cell(1)),
        ]
    );
    // From above the map to below it within one step, over column 1.
    let swept = spawn_sweeper(
        &mut world,
        true,
        Vec2::new(24.0, -20.0),
        Vec2::new(0.0, 3_000.0),
    );
    physics_step(&mut world);
    assert_eq!(
        drain_sensor_entries(&mut world),
        [SensorEntered::new(swept, None)
            .with_tile(cell(1))
            .with_point(Vec2::new(24.0, 8.0))]
    );
    physics_step(&mut world);
    assert_eq!(
        drain_sensor_exits(&mut world),
        [SensorExited::new(swept, None).with_tile(cell(1))]
    );
}

/// The slope of kind `code`, 1 to 12: its rise times four plus its corner,
/// plus 1.
fn slope_kind(code: u8) -> crate::assets::Slope {
    use crate::assets::{SlopeCorner, SlopeRise};
    let rises = [SlopeRise::Full, SlopeRise::Low, SlopeRise::High];
    let corners = [
        SlopeCorner::BottomRight,
        SlopeCorner::BottomLeft,
        SlopeCorner::TopRight,
        SlopeCorner::TopLeft,
    ];
    let at = usize::from(code - 1);
    crate::assets::Slope {
        rise: rises[at / 4],
        corner: corners[at % 4],
    }
}

/// A map of 16 px cells drawn by rows of letters in one collision layer:
/// `#` solid, `a` to `l` slope kinds 1 to 12 (tiles 1 to 12) and `.` empty.
fn slope_map(rows: &[&str]) -> TilemapData {
    let (width, height) = (rows[0].len() as u32, rows.len() as u32);
    let mut data = TilemapData::new(16, 16, width, height);
    data.add_tile("solid");
    for code in 1..=12 {
        let tile = data.add_tile(format!("slope{code}"));
        data.set_tile_props(
            tile,
            TileProps {
                slope: Some(slope_kind(code)),
                ..TileProps::default()
            },
        );
    }
    let layer = data.add_layer("solid", LayerKind::Collision);
    for (row, letters) in rows.iter().enumerate() {
        for (col, letter) in letters.chars().enumerate() {
            let tile = match letter {
                '#' => 0,
                'a'..='l' => i32::from(letter as u8 - b'a') + 1,
                _ => continue,
            };
            data.set_tile(layer, col as u32, row as u32, tile);
        }
    }
    data
}

/// How deep a body overlaps slope kind `code`'s cell centred at `cell`: a
/// box's least overlap by SAT on x, y and the slope's normal, a circle's
/// radius past its centre's signed distance to the polygon; 0 or less when
/// apart. Whether its centre is inside comes with it.
fn slope_depth(code: u8, cell: Vec2, collider: Collider, center: Vec2) -> (f32, bool) {
    let poly = slope::polygon(code, cell, Vec2::splat(8.0));
    let points = &poly.points[..poly.len];
    let inside = (0..poly.len).all(|i| (center - points[i]).dot(poly.normals[i]) < 0.0);
    let depth = match collider.shape {
        Shape::Circle { radius } => {
            let distance = (0..poly.len)
                .map(|i| {
                    let (p, q) = (points[i], points[(i + 1) % poly.len]);
                    let t = ((center - p).dot(q - p) / (q - p).length_squared()).clamp(0.0, 1.0);
                    center.distance(p + (q - p) * t)
                })
                .fold(f32::INFINITY, f32::min);
            radius + if inside { distance } else { -distance }
        }
        Shape::Aabb { half_extents } => [Vec2::X, Vec2::Y, poly.normal]
            .into_iter()
            .map(|axis| {
                let reach = half_extents.x * axis.x.abs() + half_extents.y * axis.y.abs();
                let along = points.iter().map(|p| p.dot(axis));
                let low = along.clone().fold(f32::INFINITY, f32::min);
                let high = along.fold(f32::NEG_INFINITY, f32::max);
                (center.dot(axis) + reach).min(high) - (center.dot(axis) - reach).max(low)
            })
            .fold(f32::INFINITY, f32::min),
    };
    (depth, inside)
}

#[test]
fn piles_stay_out_of_slopes() {
    // For each kind, 500 boxes and circles of 2.5 to 5 px poured five at a
    // time every other step from a spout 116 px over a 20-cell bin's field
    // of that kind's cells, staggered so the pile presses on every side of
    // them: over 600 steps no centre enters a polygon and no body sinks
    // 2 px into one. Full cells in their place read 1.21 px at most.
    std::thread::scope(|scope| {
        let runs: Vec<_> = (1..=12u8)
            .map(|code| {
                scope.spawn(move || {
                    let letter = char::from(b'a' + code - 1);
                    let mut rows = vec![format!("#{}#", ".".repeat(20)); 40];
                    for row in (26..39).step_by(3) {
                        let shift = (row / 3) % 2;
                        rows[row] = (0..22)
                            .map(|col| match col {
                                0 | 21 => '#',
                                _ if col % 4 == 1 + shift * 2 => letter,
                                _ => '.',
                            })
                            .collect();
                    }
                    rows.push("#".repeat(22));
                    let mut cells = Vec::new();
                    for (row, line) in rows.iter().enumerate() {
                        for (col, tile) in line.chars().enumerate() {
                            if tile == letter {
                                cells.push(Vec2::new(col as f32, row as f32) * 16.0 + 8.0);
                            }
                        }
                    }
                    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
                    let mut world = one_way_world(slope_map(&rows));
                    let mut rng = crate::Pcg32::seeded(0x5_1095 + u64::from(code));
                    let mut bodies: Vec<(Entity, Collider)> = Vec::new();
                    let mut deepest = (f32::MIN, 0, Vec2::ZERO);
                    for step in 0..600 {
                        if bodies.len() < 500 && step % 2 == 0 {
                            for lane in 0..5 {
                                let size = rng.next_range(2.5, 5.0);
                                let collider = if bodies.len().is_multiple_of(2) {
                                    Collider::aabb(Vec2::new(size, rng.next_range(2.5, 5.0)))
                                } else {
                                    Collider::circle(size)
                                };
                                let x = 28.0 + 59.2 * (lane as f32 + rng.next_range(0.2, 0.8));
                                let body = spawn_body(
                                    &mut world,
                                    RigidBody::dynamic(),
                                    collider,
                                    Vec2::new(x, 300.0),
                                    Vec2::ZERO,
                                );
                                bodies.push((body, collider));
                            }
                        }
                        physics_step(&mut world);
                        for &(body, collider) in &bodies {
                            let center = world.get::<Position>(body).unwrap().0;
                            for &cell in &cells {
                                if (center - cell).abs().max_element() > 16.0 {
                                    continue;
                                }
                                let (depth, inside) = slope_depth(code, cell, collider, center);
                                assert!(!inside, "kind {code}, step {step}: {center} in {cell}");
                                if depth > deepest.0 {
                                    deepest = (depth, step, center);
                                }
                            }
                        }
                    }
                    let low = bodies
                        .iter()
                        .filter(|&&(body, _)| world.get::<Position>(body).unwrap().0.y > 400.0)
                        .count();
                    (code, deepest, low)
                })
            })
            .collect();
        for run in runs {
            let (code, (depth, step, center), low) = run.join().unwrap();
            assert!(
                depth < 2.0,
                "kind {code}: {depth} px deep at step {step}, {center}"
            );
            assert!(low > 450, "kind {code}: {low} bodies reached the field");
        }
    });
}

#[test]
fn a_box_slides_down_a_frictionless_slope() {
    // A ramp of twelve 45° cells, its face y = 192 − x: an 8 px box let go
    // on it at x 150 slides down at g · sin 45° along the face, crossing
    // the cells' seams without a bump.
    let rows: Vec<String> = (0..12)
        .map(|row| {
            (0..12)
                .map(|col| match (col + row).cmp(&11) {
                    std::cmp::Ordering::Equal => 'a',
                    std::cmp::Ordering::Greater => '#',
                    std::cmp::Ordering::Less => '.',
                })
                .collect()
        })
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut world = one_way_world(slope_map(&rows));
    let start = Vec2::new(150.0, 192.0 - 150.0 - 8.0);
    let body = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::aabb(Vec2::splat(4.0)),
        start,
        Vec2::ZERO,
    );
    let along = Vec2::new(-1.0, 1.0).normalize();
    let mut slowest = f32::MAX;
    for step in 1..=30 {
        physics_step(&mut world);
        let at = world.get::<Position>(body).unwrap().0;
        let corner = at + Vec2::splat(4.0);
        assert!(
            (corner.x + corner.y - 192.0).abs() / 2f32.sqrt() < 0.5,
            "step {step}: the box left the face at {at}"
        );
        let velocity = world.get::<Velocity>(body).unwrap().0;
        let expected = 900.0 * std::f32::consts::FRAC_1_SQRT_2 * step as f32 / 60.0;
        slowest = slowest.min(velocity.dot(along) / expected);
    }
    let velocity = world.get::<Velocity>(body).unwrap().0;
    let speed = velocity.dot(along);
    let expected = 900.0 * std::f32::consts::FRAC_1_SQRT_2 * 0.5;
    assert!(
        (speed - expected).abs() <= 0.03 * expected,
        "{speed} px/s along the face after 0.5 s, g · sin 45° gives {expected}"
    );
    assert!(
        velocity.perp_dot(along).abs() < 0.01 * expected,
        "off the face's line: {velocity}"
    );
    assert!(slowest > 0.9, "a seam slowed it to {slowest} of its speed");
    let moved = start.x - world.get::<Position>(body).unwrap().0.x;
    assert!(moved > 50.0, "it crossed cells: {moved} px");
}

#[test]
fn a_fast_flat_box_stops_on_a_slope_over_a_floor() {
    // A 45 bl cell (x 16..32, y 64..80) over a floor row whose top under it
    // is masked. A box of half (4, 0), or (4, 1), falling onto the face at
    // 2,400 or 4,800 px/s: the safety net skips a body of zero extent, so
    // the slope's speculative contact is all that stops it, and it does.
    let rows = ["....", "....", "....", "....", ".b..", "####"];
    for half in [Vec2::new(4.0, 0.0), Vec2::new(4.0, 1.0)] {
        for speed in [2_400.0, 4_800.0] {
            let mut world = one_way_world(slope_map(&rows));
            let body = spawn_body(
                &mut world,
                RigidBody::dynamic(),
                Collider::aabb(half),
                Vec2::new(26.0, 20.0),
                Vec2::new(0.0, speed),
            );
            for _ in 0..20 {
                physics_step(&mut world);
            }
            let at = world.get::<Position>(body).unwrap().0;
            assert!(
                !(at.y > 96.0 && at.x > 0.0 && at.x < 64.0),
                "half {half} at {speed} px/s passed through the cells to {at}"
            );
        }
    }
}

#[test]
fn a_flat_box_flying_into_a_ramps_foot_stays_out_of_it() {
    // A 45 br cell (x 64..80, y 32..48) on a floor row: a box of half
    // (4, 0) flying right 0.5 px over the floor into the ramp's foot, with
    // no gravity. The safety net skips a body of zero extent, so the slope's
    // speculative contact alone stops it, at 30 px a substep (3,600 px/s at
    // 1/30 s) and at 0.1 s unbounded, the box spawned before or after
    // another body.
    let rows = ["........", "........", "....a...", "########"];
    for (speed, dt, bound) in [(3_600.0, 1.0 / 30.0, 1.0 / 30.0), (2_400.0, 0.1, 0.0)] {
        for other_first in [false, true] {
            let mut world = one_way_world(slope_map(&rows));
            {
                let config = &mut *world.resource_mut::<PhysicsConfig>();
                config.gravity = Vec2::ZERO;
                config.max_step_dt = bound;
            }
            world.resource_mut::<Time>().advance_frame(dt);
            let other = |world: &mut World| {
                let collider = Collider::aabb(Vec2::splat(4.0));
                spawn_body(
                    world,
                    RigidBody::dynamic(),
                    collider,
                    Vec2::splat(-400.0),
                    Vec2::ZERO,
                )
            };
            if other_first {
                other(&mut world);
            }
            let collider = Collider::aabb(Vec2::new(4.0, 0.0));
            let start = Vec2::new(20.0, 47.5);
            let launch = Vec2::new(speed, 0.0);
            let body = spawn_body(&mut world, RigidBody::dynamic(), collider, start, launch);
            if !other_first {
                other(&mut world);
            }
            for step in 0..12 {
                physics_step(&mut world);
                let at = world.get::<Position>(body).unwrap().0;
                assert!(
                    !(at.x > 84.0 && at.y > 32.0),
                    "{speed} px/s at dt {dt}, other first {other_first}: \
                     through the ramp to {at} at step {step}"
                );
            }
        }
    }
}

#[test]
fn a_body_lands_on_a_wide_cells_slope_face() {
    // The outline test's 2:1 floor on cells `width` x 16: row 0 [., .,
    // 2:1 low, 2:1 high], row 1 [low, high, #, #]. A box or circle of half 4
    // let go 12 px over the middle of cell (0, 1)'s face, which runs from
    // (width, 24) down to (0, 32), lands on it and never sinks 2 px under
    // it while over the cell; widths 16 to 56 read the face's normal as a
    // face, 57 and 64 did not.
    for width in [16u32, 32, 56, 57, 64] {
        for collider in [Collider::aabb(Vec2::splat(4.0)), Collider::circle(4.0)] {
            let mut data = TilemapData::new(width, 16, 4, 2);
            let solid = data.add_tile("solid");
            let low = data.add_tile("low");
            let high = data.add_tile("high");
            for (tile, code) in [(low, 5), (high, 9)] {
                data.set_tile_props(
                    tile,
                    TileProps {
                        slope: Some(slope_kind(code)),
                        ..TileProps::default()
                    },
                );
            }
            let layer = data.add_layer("solid", LayerKind::Collision);
            for (col, row, tile) in [
                (2, 0, low),
                (3, 0, high),
                (0, 1, low),
                (1, 1, high),
                (2, 1, solid),
                (3, 1, solid),
            ] {
                data.set_tile(layer, col, row, tile);
            }
            let mut world = one_way_world(data);
            let w = width as f32;
            let face = |x: f32| 32.0 - 8.0 * x / w;
            let start = Vec2::new(w * 0.5, face(w * 0.5) - 16.0);
            let body = spawn_body(
                &mut world,
                RigidBody::dynamic(),
                collider,
                start,
                Vec2::ZERO,
            );
            let mut deepest = f32::MIN;
            for _ in 0..60 {
                physics_step(&mut world);
                let at = world.get::<Position>(body).unwrap().0;
                if at.x > 4.0 && at.x < w - 4.0 {
                    deepest = deepest.max(at.y + 4.0 - face(at.x));
                }
            }
            assert!(
                deepest < 2.0,
                "cells {width} x 16, {:?}: {deepest} px under the face, at {}",
                collider.shape,
                world.get::<Position>(body).unwrap().0
            );
        }
    }
}

#[test]
fn a_crate_on_a_ramps_apex_stays_finite() {
    // A box of friction 0.5 with its corner on the apex of a 45° ramp top
    // of friction 0.5 meets the slope cell's vertex at distance 0. Alone, or
    // beside a ball resting on the floor spawned before or after it, at
    // 900 and 3,600 px/s² and steps of 1/60 and 1/30 s, every body stays
    // finite.
    let rows = ["....", "....", "....", "a###", "####"];
    for gravity in [900.0, 3_600.0] {
        for dt in [1.0 / 60.0, 1.0 / 30.0] {
            for ball_first in [None, Some(true), Some(false)] {
                let mut data = slope_map(&rows);
                data.set_tile_props(
                    1,
                    TileProps {
                        slope: Some(slope_kind(1)),
                        material: Some("stone".into()),
                        ..TileProps::default()
                    },
                );
                let mut world = one_way_world(data);
                world.insert_resource(crate::physics::PhysicsMaterials::new([(
                    "stone".to_owned(),
                    crate::physics::PhysicsMaterial {
                        friction: 0.5,
                        ..Default::default()
                    },
                )]));
                world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, gravity);
                world.resource_mut::<Time>().advance_frame(dt);
                let ball = |world: &mut World| {
                    spawn_body(
                        world,
                        RigidBody::dynamic().with_friction(0.5),
                        Collider::circle(4.0),
                        Vec2::new(56.0, 43.99),
                        Vec2::ZERO,
                    )
                };
                let mut bodies = Vec::new();
                if ball_first == Some(true) {
                    bodies.push(ball(&mut world));
                }
                bodies.push(spawn_body(
                    &mut world,
                    RigidBody::dynamic().with_friction(0.5),
                    Collider::aabb(Vec2::splat(8.0)),
                    Vec2::new(8.0, 40.0),
                    Vec2::ZERO,
                ));
                if ball_first == Some(false) {
                    bodies.push(ball(&mut world));
                }
                physics_step(&mut world);
                for body in bodies {
                    let at = world.get::<Position>(body).unwrap().0;
                    assert!(
                        at.is_finite(),
                        "gravity {gravity}, dt {dt}, ball first {ball_first:?}: {at}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_cell_changing_slope_wakes_its_sleepers() {
    // A box asleep on a full cell and one asleep on a 45° cell's foot: the
    // first cell turned to a 45° slope and the second to a 2:1 one, each
    // through the registry, both boxes are awake at the next step and the
    // first slides off its cell.
    let mut world = one_way_world(slope_map(&[
        "............",
        "............",
        "............",
        "..#.....a...",
        "############",
    ]));
    let on_full = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::aabb(Vec2::splat(3.0)),
        Vec2::new(40.0, 45.0),
        Vec2::ZERO,
    );
    // The 45° cell's foot: its face meets the floor at x 128, so a box
    // left of it rests on the floor against the face's lower end.
    let on_slope = spawn_body(
        &mut world,
        RigidBody::dynamic(),
        Collider::circle(3.0),
        Vec2::new(141.0, 54.0),
        Vec2::ZERO,
    );
    for _ in 0..120 {
        physics_step(&mut world);
    }
    let sleeping = |world: &World, body: Entity| {
        world
            .get_resource::<PhysicsBuffers>()
            .unwrap()
            .is_sleeping(body)
    };
    assert!(
        sleeping(&world, on_full) && sleeping(&world, on_slope),
        "both asleep: {:?}, {:?}",
        world.get::<Position>(on_full).unwrap().0,
        world.get::<Position>(on_slope).unwrap().0
    );
    let rested = world.get::<Position>(on_full).unwrap().0;
    assert!(
        (rested.y + 3.0 - 48.0).abs() < 0.5,
        "on the cell at {rested}"
    );
    for (col, row, tile) in [(2, 3, 1), (8, 3, 5)] {
        assert!(
            world
                .resource_mut::<TilemapRegistry>()
                .set_tile("ledges", 0, col, row, tile)
        );
    }
    physics_step(&mut world);
    assert!(!sleeping(&world, on_full), "the box on the full cell woke");
    assert!(!sleeping(&world, on_slope), "the ball on the slope woke");
    for _ in 0..60 {
        physics_step(&mut world);
    }
    let slid = world.get::<Position>(on_full).unwrap().0;
    assert!(slid.x < rested.x - 8.0, "it slid off its cell: {slid}");
}

#[test]
fn a_map_inserted_again_with_a_tile_turned_slope_reaches_the_step() {
    // A box resting on a full cell (x 16..32, y 32..48); the map inserted
    // again under its ID with only that tile turned a 45° slope, whose face
    // runs from (32, 32) to (16, 48). The insert is another map to the
    // step's cache, so the box drops onto the face and slides down it.
    for gravity in [900.0, 3_600.0] {
        let mut data = TilemapData::new(16, 16, 4, 4);
        let ramp = data.add_tile("ramp");
        let layer = data.add_layer("solid", LayerKind::Collision);
        data.set_tile(layer, 1, 2, ramp);
        let mut world = one_way_world(data.clone());
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, gravity);
        let body = spawn_body(
            &mut world,
            RigidBody::dynamic(),
            Collider::aabb(Vec2::splat(4.0)),
            Vec2::new(24.0, 27.9),
            Vec2::ZERO,
        );
        for _ in 0..10 {
            physics_step(&mut world);
        }
        let rested = world.get::<Position>(body).unwrap().0;
        data.set_tile_props(
            ramp,
            TileProps {
                slope: Some(slope_kind(1)),
                ..TileProps::default()
            },
        );
        world
            .resource_mut::<TilemapRegistry>()
            .insert("ledges".into(), data);
        for _ in 0..60 {
            physics_step(&mut world);
        }
        let end = world.get::<Position>(body).unwrap().0;
        assert!(
            end.y > 30.0,
            "gravity {gravity}: rested at {rested}, still at {end} on the old full cell"
        );
    }
}

/// A dynamic ball of `radius` and `mass` at `at`, moving at `velocity`.
fn push_ball(
    world: &mut World,
    at: Vec2,
    radius: f32,
    mass: f32,
    velocity: Vec2,
    restitution: f32,
) -> Entity {
    world.spawn_with(
        RigidBodyBundle::dynamic(Position(at), Collider::circle(radius))
            .with_body(
                RigidBody::dynamic()
                    .with_mass(mass)
                    .with_restitution(restitution),
            )
            .with_velocity(Velocity(velocity)),
    )
}

/// A still kinematic box of `half` at `at`, with a mass when given.
fn push_box(world: &mut World, at: Vec2, half: Vec2, mass: Option<f32>) -> Entity {
    let body = mass.map_or(RigidBody::kinematic(), |mass| {
        RigidBody::kinematic().with_mass(mass)
    });
    world.spawn_with(RigidBodyBundle::kinematic(Position(at), Collider::aabb(half)).with_body(body))
}

/// Each step's push on `kinematic` over `steps` steps.
fn pushes(world: &mut World, kinematic: Entity, steps: usize) -> Vec<Vec2> {
    (0..steps)
        .map(|_| {
            physics_step(world);
            take_push(world, kinematic)
        })
        .collect()
}

/// The six orders of three spawns.
const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

#[test]
fn an_impulse_moves_a_body_by_its_mass() {
    // A dynamic body's velocity changes by the impulse over its mass at
    // once; a static body, a sensor, a kinematic body without a mass and a
    // non-finite impulse take none.
    let mut world = seed_world();
    let light = push_ball(&mut world, Vec2::ZERO, 4.0, 1.0, Vec2::ZERO, 0.0);
    let heavy = push_ball(&mut world, Vec2::new(100.0, 0.0), 4.0, 2.0, Vec2::ZERO, 0.0);
    let impulse = Vec2::new(30.0, -12.0);
    assert!(apply_impulse(&mut world, light, impulse));
    assert!(apply_impulse(&mut world, heavy, impulse));
    assert_eq!(world.get::<Velocity>(light).unwrap().0, impulse);
    assert_eq!(world.get::<Velocity>(heavy).unwrap().0, impulse / 2.0);
    let wall = world.spawn_with(RigidBodyBundle::r#static(
        Position(Vec2::new(0.0, 200.0)),
        Collider::aabb(Vec2::splat(8.0)),
    ));
    let sensor = world.spawn_with(RigidBodyBundle::sensor(
        Position(Vec2::new(200.0, 0.0)),
        Collider::circle(8.0),
    ));
    let platform = push_box(&mut world, Vec2::new(-200.0, 0.0), Vec2::splat(8.0), None);
    for (name, entity) in [
        ("static", wall),
        ("sensor", sensor),
        ("kinematic", platform),
    ] {
        assert!(!apply_impulse(&mut world, entity, impulse), "{name}");
    }
    assert_eq!(world.get::<Velocity>(sensor).unwrap().0, Vec2::ZERO);
    assert_eq!(world.get::<Velocity>(platform).unwrap().0, Vec2::ZERO);
    assert_eq!(take_push(&mut world, platform), Vec2::ZERO);
    for bad in [Vec2::new(f32::NAN, 0.0), Vec2::new(0.0, f32::INFINITY)] {
        assert!(!apply_impulse(&mut world, light, bad));
    }
    assert_eq!(world.get::<Velocity>(light).unwrap().0, impulse);
    let gone = world.spawn();
    assert!(!apply_impulse(&mut world, gone, impulse));

    // A sleeper wakes and moves.
    let mut world = seed_world();
    let (bottom, top) = spawn_sleeping_stack(&mut world);
    settle_to_sleep(&mut world, &[bottom, top]);
    let before = world.get::<Position>(top).unwrap().0;
    assert!(apply_impulse(&mut world, top, Vec2::new(0.0, -600.0)));
    assert!(!world.resource::<PhysicsBuffers>().is_sleeping(top));
    physics_step(&mut world);
    let after = world.get::<Position>(top).unwrap().0;
    assert!(after.y < before.y - 5.0, "{before} -> {after}");
}

#[test]
fn a_radial_impulse_falls_off_with_distance() {
    // Balls whose surfaces lie 0.25, 0.5 and 1.25 radii out: the first two
    // take `impulse · (1 − d / r) / m` from the centre toward theirs, the
    // third nothing.
    let mut world = seed_world();
    let (radius, impulse) = (100.0, 600.0);
    let near = push_ball(&mut world, Vec2::new(29.0, 0.0), 4.0, 1.0, Vec2::ZERO, 0.0);
    let mid = push_ball(&mut world, Vec2::new(0.0, 54.0), 4.0, 2.0, Vec2::ZERO, 0.0);
    let far = push_ball(
        &mut world,
        Vec2::new(-129.0, 0.0),
        4.0,
        1.0,
        Vec2::ZERO,
        0.0,
    );
    physics_step(&mut world);
    let took = apply_radial_impulse(
        &mut world,
        Vec2::ZERO,
        radius,
        impulse,
        &crate::physics::SpatialFilter::new(),
    );
    assert_eq!(took, 2);
    let velocity = |world: &World, entity| world.get::<Velocity>(entity).unwrap().0;
    assert!(velocity(&world, near).abs_diff_eq(Vec2::new(450.0, 0.0), 1e-4));
    assert!(velocity(&world, mid).abs_diff_eq(Vec2::new(0.0, 150.0), 1e-4));
    assert_eq!(velocity(&world, far), Vec2::ZERO);

    // A centre on the blast's goes straight up; a kinematic body with a mass
    // keeps its share as a push, one without takes none.
    let mut world = seed_world();
    let center = push_ball(&mut world, Vec2::ZERO, 4.0, 3.0, Vec2::ZERO, 0.0);
    let heavy = push_box(
        &mut world,
        Vec2::new(0.0, -60.0),
        Vec2::splat(4.0),
        Some(4.0),
    );
    let bare = push_box(&mut world, Vec2::new(60.0, 0.0), Vec2::splat(4.0), None);
    physics_step(&mut world);
    let took = apply_radial_impulse(
        &mut world,
        Vec2::ZERO,
        radius,
        impulse,
        &crate::physics::SpatialFilter::new(),
    );
    assert_eq!(took, 2);
    assert!(velocity(&world, center).abs_diff_eq(Vec2::new(0.0, -200.0), 1e-4));
    let push = take_push(&mut world, heavy);
    assert!(push.abs_diff_eq(Vec2::new(0.0, -66.0), 1e-4), "{push}");
    assert_eq!(take_push(&mut world, heavy), Vec2::ZERO);
    assert_eq!(take_push(&mut world, bare), Vec2::ZERO);
    assert_eq!(
        apply_radial_impulse(
            &mut world,
            Vec2::ZERO,
            0.0,
            impulse,
            &crate::physics::SpatialFilter::new()
        ),
        0
    );
}

#[test]
fn a_kinematic_body_keeps_a_hits_push() {
    // A ball of mass 3 at 200 px/s into a still kinematic box of mass 6:
    // its begin pushes the box by 3 · 200 / 9 px/s along the normal into
    // it, all at one step, whatever the gap it starts from and the
    // restitution; without a mass the box keeps nothing.
    for mass in [Some(6.0), None] {
        for restitution in [0.0, 1.0] {
            for gap in [0.0, 3.0, 6.0, 12.0] {
                let mut world = seed_world();
                let target = push_box(&mut world, Vec2::new(100.0, 0.0), Vec2::splat(10.0), mass);
                let x = 100.0 - 10.0 - 5.0 - gap;
                push_ball(
                    &mut world,
                    Vec2::new(x, 0.0),
                    5.0,
                    3.0,
                    Vec2::new(200.0, 0.0),
                    restitution,
                );
                let steps = pushes(&mut world, target, 60);
                let at = format!("mass {mass:?}, restitution {restitution}, gap {gap}");
                let moved: Vec<_> = steps.iter().filter(|push| **push != Vec2::ZERO).collect();
                if mass.is_none() {
                    assert!(moved.is_empty(), "{at}: {moved:?}");
                    continue;
                }
                assert_eq!(moved.len(), 1, "{at}: {steps:?}");
                let expected = 600.0 / 9.0;
                assert!(
                    (moved[0].x - expected).abs() < expected * 0.01 && moved[0].y.abs() < 1e-3,
                    "{at}: {}",
                    moved[0]
                );
            }
        }
    }
}

#[test]
fn a_light_kinematic_body_is_never_launched() {
    // A kinematic box of mass 1 hit by a ball of mass 10 at 100 px/s: its
    // push is the inelastic share, 1,000 / 11 px/s, never the ball's speed
    // or more, at either restitution.
    for restitution in [0.0, 1.0] {
        let mut world = seed_world();
        let target = push_box(
            &mut world,
            Vec2::new(100.0, 0.0),
            Vec2::splat(10.0),
            Some(1.0),
        );
        push_ball(
            &mut world,
            Vec2::new(80.0, 0.0),
            5.0,
            10.0,
            Vec2::new(100.0, 0.0),
            restitution,
        );
        let steps = pushes(&mut world, target, 60);
        let total: Vec2 = steps.iter().copied().sum();
        let expected = 1_000.0 / 11.0;
        assert!(
            (total.x - expected).abs() < expected * 0.01,
            "restitution {restitution}: {total}"
        );
        assert!(
            steps.iter().all(|push| push.length() <= 100.0),
            "restitution {restitution}: {steps:?}"
        );
    }
}

#[test]
fn push_out_and_rest_push_nothing() {
    // A ball inside a kinematic box with a mass, at rest, is pushed out by
    // the solver's bias, which the relax strips before the record samples.
    for depth in [2.0, 4.0] {
        let mut world = seed_world();
        let target = push_box(&mut world, Vec2::ZERO, Vec2::splat(10.0), Some(6.0));
        let ball = push_ball(
            &mut world,
            Vec2::new(-15.0 + depth, 0.0),
            5.0,
            3.0,
            Vec2::ZERO,
            0.0,
        );
        let total: f32 = pushes(&mut world, target, 60)
            .iter()
            .map(|push| push.length())
            .sum();
        assert!(total < 1e-3, "depth {depth}: {total}");
        let x = world.get::<Position>(ball).unwrap().0.x;
        assert!(x < -15.0 + 0.5, "depth {depth}: still inside at {x}");
    }
    // A box landing on a kinematic platform with a mass pushes it once by
    // its landing; resting on it under gravity pushes nothing.
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 1_000.0);
    let platform = push_box(
        &mut world,
        Vec2::new(0.0, 100.0),
        Vec2::new(50.0, 5.0),
        Some(10.0),
    );
    world.spawn_with(
        RigidBodyBundle::dynamic(
            Position(Vec2::new(0.0, 50.0)),
            Collider::aabb(Vec2::splat(5.0)),
        )
        .with_body(RigidBody::dynamic().with_mass(2.0)),
    );
    let steps = pushes(&mut world, platform, 90);
    let landing = steps
        .iter()
        .position(|push| *push != Vec2::ZERO)
        .expect("the landing pushes");
    // It falls 40 px: at most sqrt(2 · 1,000 · 40) px/s and a step's gravity.
    let speed = (2.0f32 * 1_000.0 * 40.0).sqrt() + 1_000.0 / 60.0;
    let push = steps[landing];
    assert!(
        push.x.abs() < 1e-3 && push.y > 0.0 && push.y <= 2.0 * speed / 12.0,
        "{push}"
    );
    let rest: f32 = steps[landing + 1..].iter().map(|push| push.length()).sum();
    assert!(
        steps.len() - landing > 60 && rest < 1e-3,
        "{rest} after step {landing}"
    );
}

/// A kinematic box of mass 6, a ball of mass 3 a gap from it and a second
/// ball of mass 3 overlapping that one by 2 px, at rest, no gravity,
/// spawned in `order`; with a static wall touching the far ball at the slop
/// when `walled`. Each step's push on the box over 60 steps.
fn depenetrating_pushes(order: [usize; 3], walled: bool) -> Vec<Vec2> {
    let mut world = seed_world();
    if walled {
        world.spawn_with(RigidBodyBundle::r#static(
            Position(Vec2::new(-38.25, 0.0)),
            Collider::aabb(Vec2::new(10.0, 20.0)),
        ));
    }
    let mut target = None;
    for which in order {
        match which {
            0 => {
                target = Some(push_box(
                    &mut world,
                    Vec2::ZERO,
                    Vec2::splat(10.0),
                    Some(6.0),
                ));
            }
            1 => {
                push_ball(&mut world, Vec2::new(-15.5, 0.0), 5.0, 3.0, Vec2::ZERO, 0.0);
            }
            _ => {
                push_ball(&mut world, Vec2::new(-23.5, 0.0), 5.0, 3.0, Vec2::ZERO, 0.0);
            }
        }
    }
    pushes(&mut world, target.unwrap(), 60)
}

#[test]
fn a_depenetrating_pair_pushes_nothing() {
    // Two balls pushed apart by the solver's bias, one toward the box: the
    // record samples where the relax has stripped the bias, so their
    // push-out pushes nothing, in every spawn order.
    for order in ORDERS {
        let total: f32 = depenetrating_pushes(order, false)
            .iter()
            .map(|push| push.length())
            .sum();
        assert!(total < 1.0, "order {order:?}: {total}");
    }
}

#[test]
fn confined_push_out_is_bounded() {
    // The far ball rests on a static wall at the slop, so the relax's one
    // pass leaves part of the push-out the near ball took toward the box:
    // a begin can read it, at most `max_push_speed` (Q3), so each push is
    // at most 3 · 120 / 9 px/s.
    for order in ORDERS {
        let steps = depenetrating_pushes(order, true);
        let total: Vec2 = steps.iter().copied().sum();
        eprintln!(
            "confined push-out, order {order:?}: {:.3} px/s",
            total.length()
        );
        for push in &steps {
            assert!(push.length() <= 40.0 + 1e-3, "order {order:?}: {steps:?}");
        }
    }
}

#[test]
fn a_chain_pushes_through_the_touching_body() {
    // A striker of mass 3 at 1,200 px/s into a ball of mass 3 resting 1.5 px
    // from a kinematic box of mass 6: the box takes the touching ball's own
    // approach at the record's samples, above 0 and never the whole chain's
    // 3 · 1,200 / 9 = 400 px/s, in every spawn order and from every gap.
    for order in ORDERS {
        for gap in [0.0, 0.25, 0.5, 1.0, 2.0, 4.0] {
            let mut world = seed_world();
            let mut target = None;
            for which in order {
                match which {
                    0 => {
                        target = Some(push_box(
                            &mut world,
                            Vec2::ZERO,
                            Vec2::splat(10.0),
                            Some(6.0),
                        ));
                    }
                    1 => {
                        push_ball(&mut world, Vec2::new(-16.5, 0.0), 5.0, 3.0, Vec2::ZERO, 0.0);
                    }
                    _ => {
                        let x = -26.5 - gap;
                        push_ball(
                            &mut world,
                            Vec2::new(x, 0.0),
                            5.0,
                            3.0,
                            Vec2::new(1_200.0, 0.0),
                            0.0,
                        );
                    }
                }
            }
            let steps = pushes(&mut world, target.unwrap(), 60);
            let total: Vec2 = steps.iter().copied().sum();
            eprintln!(
                "chain, order {order:?}, gap {gap}: {:.3} px/s",
                total.length()
            );
            assert!(
                total.x > 0.0 && total.length() <= 400.0,
                "order {order:?}, gap {gap}: {steps:?}"
            );
        }
    }
}

#[test]
fn a_world_without_a_kinematic_mass_keeps_no_push_state() {
    // Balls hitting a kinematic box without a mass: the record never runs,
    // so none of its vectors ever holds or allocates anything.
    let mut world = seed_world();
    let target = push_box(&mut world, Vec2::ZERO, Vec2::splat(10.0), None);
    push_ball(
        &mut world,
        Vec2::new(-40.0, 0.0),
        5.0,
        3.0,
        Vec2::new(300.0, 0.0),
        0.0,
    );
    push_ball(
        &mut world,
        Vec2::new(40.0, 0.0),
        5.0,
        1.0,
        Vec2::new(-300.0, 0.0),
        1.0,
    );
    for _ in 0..60 {
        physics_step(&mut world);
        assert_eq!(take_push(&mut world, target), Vec2::ZERO);
    }
    let push = &world.resource::<PhysicsBuffers>().extra.push;
    let capacities = [
        push.reaction.capacity(),
        push.pairs.capacity(),
        push.contacts.capacity(),
        push.touched.capacity(),
        push.touching.capacity(),
        push.touching_next.capacity(),
        push.step.capacity(),
        push.kept.capacity(),
        push.kept_next.capacity(),
        push.by_key.capacity(),
        push.found.capacity(),
    ];
    assert_eq!(capacities, [0; 11]);
}

#[test]
fn a_fast_bodys_pair_staging_stays_bounded() {
    // D-081: one 1/60 s step of a lone circle at the speeds 60 s and 600 s
    // of fall at gravity 3,600 give it. Its pair box grows by its speed on
    // both axes, so the pair grid should stage a bounded number of cells.
    let staged = |speed: f32| {
        let mut world = seed_world();
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 3600.0);
        let (body, shape) = (RigidBody::dynamic(), Collider::circle(8.0));
        spawn_body(&mut world, body, shape, Vec2::ZERO, Vec2::new(0.0, speed));
        physics_step(&mut world);
        world.resource::<PhysicsBuffers>().grid.bodies.cell_refs()
    };
    let cells = [staged(216_000.0), staged(2_160_000.0)];
    assert!(
        cells.iter().all(|&refs| refs <= 64 * 64),
        "the pair grid staged {cells:?} cell refs for one body"
    );
}

#[test]
fn oversize_bodies_keep_every_contact_and_warm_start() {
    // D-081: at 8 px cells a moving body inflated past `OVERSIZE_CELLS`
    // cells (512 px) stays out of the pair grid. Two balls and a kinematic
    // box at about 40,000 px/s cross a pile on a floor; the oracle checks
    // every substep's contacts and carried impulses against a fresh search.
    use crate::Pcg32;
    let mut rng = Pcg32::seeded(0x0081);
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().broadphase_cell_size = 8.0;
    let floor = Collider::aabb(Vec2::new(400.0, 8.0));
    spawn_static(&mut world, floor, Vec2::new(0.0, 80.0));
    for i in 0..30 {
        let at = Vec2::new(
            (i % 6) as f32 * 11.0 - 28.0 + rng.next_range(-1.0, 1.0),
            65.0 - (i / 6) as f32 * 11.0 + rng.next_range(-1.0, 1.0),
        );
        let shape = if i % 3 == 0 {
            Collider::aabb(Vec2::splat(5.0))
        } else {
            Collider::circle(5.0)
        };
        spawn_body(&mut world, RigidBody::dynamic(), shape, at, Vec2::ZERO);
    }
    physics_step(&mut world);
    let buffers = world.resource_mut::<PhysicsBuffers>();
    buffers.check_pair_contacts = true;
    buffers.check_warm_starts();
    let (body, ball) = (RigidBody::dynamic(), Collider::circle(4.0));
    let fast = [
        spawn_body(
            &mut world,
            body,
            ball,
            Vec2::new(-700.0, 40.0),
            Vec2::new(42_000.0, 0.0),
        ),
        spawn_body(
            &mut world,
            body,
            ball,
            Vec2::new(700.0, 20.0),
            Vec2::new(-42_000.0, 0.0),
        ),
        spawn_kinematic(
            &mut world,
            Collider::aabb(Vec2::new(6.0, 3.0)),
            Vec2::new(-700.0, 60.0),
            Vec2::new(40_000.0, 0.0),
        ),
    ];
    let (mut oversize_steps, mut oversize_pairs) = (0, 0);
    for _ in 0..40 {
        physics_step(&mut world);
        drain_events(&mut world);
        let buffers = world.resource::<PhysicsBuffers>();
        let oversize = &buffers.extra.oversize;
        oversize_steps += usize::from(!oversize.is_empty());
        oversize_pairs += buffers
            .pairs
            .iter()
            .filter(|(a, b)| oversize.contains(a) || oversize.contains(b))
            .count();
    }
    let buffers = world.resource::<PhysicsBuffers>();
    let substeps = world.resource::<PhysicsConfig>().substeps as usize;
    assert_eq!(buffers.checked_substeps, 40 * substeps);
    assert!(
        oversize_steps > 0 && oversize_pairs > 0,
        "{oversize_steps} steps listed an oversize body, with {oversize_pairs} pairs"
    );
    assert!(fast.iter().all(|&e| world.get::<Position>(e).is_some()));
}

#[test]
fn a_repair_pairs_its_members_with_an_oversize_body() {
    // D-081 at 8 px cells: a kinematic box passing a 5 by 4 lattice's side
    // at 40,000 px/s is oversize (index 20) and in no grid. Two lattice
    // bodies trip; their repair finds it in the oversize list, and both
    // oracles check the substep.
    let mut world = seed_world();
    spawn_lattice(&mut world, 5, 4);
    let mover = Collider::aabb(Vec2::new(6.0, 20.0));
    spawn_kinematic(
        &mut world,
        mover,
        Vec2::new(58.0, 14.0),
        Vec2::new(0.0, 40_000.0),
    );
    let mut config = *world.get_resource::<PhysicsConfig>().unwrap();
    config.broadphase_cell_size = 8.0;
    let dt = 1.0 / 60.0;
    let sub_dt = dt / 4.0;
    let mut buffers = oracle_buffers(&world);
    substep(&config, sub_dt, dt, &mut buffers, false);
    assert_eq!((buffers.pair_builds, buffers.pair_repairs), (1, 0));
    assert_eq!(buffers.extra.oversize, [20]);
    buffers.proxies[9].velocity = Vec2::new(300.0, 0.0);
    buffers.proxies[14].velocity = Vec2::new(300.0, 0.0);
    substep(&config, sub_dt, dt - sub_dt, &mut buffers, false);
    assert_eq!((buffers.pair_builds, buffers.pair_repairs), (1, 1));
    assert_eq!(buffers.repaired, [9, 14]);
    carried_impulse(&buffers, 9, 20);
    carried_impulse(&buffers, 14, 20);
}

#[test]
fn the_arrival_pass_meets_an_oversize_body_a_push_reaches() {
    // D-081 and D-092 at 8 px cells: a box, a ball and a thin kinematic wall
    // move together at 150,000 px/s, so each is oversize (past 512 px of
    // pair inflation) at every substep and in no grid. The ball, 6,000 px/s
    // faster toward the box, hits it, their contact solved before the
    // ball's with the wall (pairs run in proxy order), so the solve sends
    // the box toward the wall, 2 px off, which the narrow phase did not
    // admit at their zero closing speed. The arrival pass must clamp the box
    // against the wall, found only in the oversize list, or the box passes
    // through it in one substep.
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().broadphase_cell_size = 8.0;
    let along = Vec2::new(0.0, 150_000.0);
    let (body, block) = (RigidBody::dynamic(), Collider::aabb(Vec2::splat(2.0)));
    let pushed = spawn_body(&mut world, body, block, Vec2::new(5.0, 0.0), along);
    let ball = Collider::circle(2.0);
    let hit = Vec2::new(6_000.0, 0.0);
    spawn_body(&mut world, body, ball, Vec2::new(0.9, 0.0), along + hit);
    let wall = spawn_kinematic(
        &mut world,
        Collider::aabb(Vec2::new(1.0, 30.0)),
        Vec2::new(10.0, 0.0),
        along,
    );
    physics_step(&mut world);
    drain_events(&mut world);
    let buffers = world.resource::<PhysicsBuffers>();
    assert_eq!(buffers.extra.oversize.len(), 3, "every body is oversize");
    let wall_left = world.get::<Position>(wall).unwrap().0.x - 1.0;
    let box_right = world.get::<Position>(pushed).unwrap().0.x + 2.0;
    assert!(
        box_right <= wall_left + 1.0,
        "the pushed box's right edge at x {box_right}, the wall's left face at x {wall_left}"
    );
}

/// ch-kinematic-support (`D-156`): a box asleep on a still kinematic
/// platform falls when the platform goes, turns sensor, loses its collider
/// or stops meeting it, as one on a static platform does; and when it goes
/// after carrying the box 100 px and stopping, while a floater far off kept
/// an island asleep throughout. Flattened to a quarter of its height under
/// the box (the oracle's deck reshape), it lets the box drop onto it.
#[test]
fn a_sleeper_on_a_still_kinematic_platform_falls_when_it_goes() {
    let mut hung = Vec::new();
    for platform_first in [true, false] {
        for change in [
            "despawn",
            "mask 0",
            "sensor",
            "no collider",
            "moved, despawn",
            "flattened",
        ] {
            let mut world = seed_world();
            world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
            let spawn = |world: &mut World, body: RigidBody, half: Vec2, y: f32| {
                spawn_body(
                    world,
                    body.with_friction(1.0),
                    Collider::aabb(half),
                    Vec2::new(0.0, y),
                    Vec2::ZERO,
                )
            };
            let platform = |world: &mut World| {
                spawn(world, RigidBody::kinematic(), Vec2::new(40.0, 8.0), 100.0)
            };
            let rider =
                |world: &mut World| spawn(world, RigidBody::dynamic(), Vec2::splat(8.0), 84.2);
            let (platform, rider) = if platform_first {
                let platform = platform(&mut world);
                (platform, rider(&mut world))
            } else {
                let rider = rider(&mut world);
                (platform(&mut world), rider)
            };
            let floater = RigidBody::dynamic().with_gravity_scale(0.0);
            spawn_body(
                &mut world,
                floater,
                Collider::circle(4.0),
                Vec2::new(1000.0, -500.0),
                Vec2::ZERO,
            );
            let run = |world: &mut World, steps: usize| {
                for _ in 0..steps {
                    physics_step(world);
                    drain_events(world);
                }
            };
            run(&mut world, 150);
            if change == "moved, despawn" {
                world.get_mut::<Velocity>(platform).unwrap().0 = Vec2::new(120.0, 0.0);
                run(&mut world, 50);
                world.get_mut::<Velocity>(platform).unwrap().0 = Vec2::ZERO;
                run(&mut world, 150);
            }
            assert!(
                is_sleeping(&world, rider),
                "{change}: the rider never slept"
            );
            let y0 = world.get::<Position>(rider).unwrap().0.y;
            match change {
                "mask 0" => world.get_mut::<RigidBody>(platform).unwrap().mask = 0,
                "sensor" => world.get_mut::<RigidBody>(platform).unwrap().kind = BodyKind::Sensor,
                "no collider" => {
                    world.remove_component::<Collider>(platform);
                }
                "flattened" => {
                    world.get_mut::<Collider>(platform).unwrap().shape = Shape::Aabb {
                        half_extents: Vec2::new(40.0, 2.0),
                    };
                }
                _ => {
                    world.despawn(platform);
                }
            }
            run(&mut world, 60);
            let fell = world.get::<Position>(rider).unwrap().0.y - y0;
            // Flattened, the deck's top drops 6 px and the box lands on it,
            // where it may sleep again; otherwise nothing holds it.
            let hangs = if change == "flattened" {
                fell < 5.0
            } else {
                is_sleeping(&world, rider) || fell < 100.0
            };
            if hangs {
                let asleep = is_sleeping(&world, rider);
                hung.push(format!(
                    "platform first {platform_first}, {change}: asleep {asleep}, fell {fell}"
                ));
            }
        }
    }
    assert!(
        hung.is_empty(),
        "{} riders hang:\n{}",
        hung.len(),
        hung.join("\n")
    );
}

/// ch-write-wake (`D-065`, `D-156`): a box held asleep by friction on its
/// floor under a tilted gravity moves once its collider shrinks or grows, its
/// gravity scale or friction changes, its floor's friction goes or its tile
/// floor's material loses its friction.
#[test]
#[ignore = "7.21 step 8: fails until its fix"]
fn a_write_to_a_sleeper_or_its_support_wakes_it() {
    use crate::physics::{PhysicsMaterial, PhysicsMaterials};
    let rubber = |friction| PhysicsMaterial {
        friction,
        ..PhysicsMaterial::default()
    };
    let mut held = Vec::new();
    for write in [
        "shrunk",
        "grown",
        "gravity scale -1",
        "own friction 0",
        "floor friction 0",
        "material",
    ] {
        let mut world = seed_world();
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(450.0, 900.0);
        // Either floor's top is at y 90.
        let floor = if write == "material" {
            let mut data = TilemapData::new(16, 16, 32, 8);
            let tile = data.add_tile("rubber");
            let material = Some("rubber".into());
            data.set_tile_props(
                tile,
                TileProps {
                    material,
                    ..TileProps::default()
                },
            );
            let layer = data.add_layer("solid", LayerKind::Collision);
            for col in 0..32 {
                data.set_tile(layer, col, 6, tile);
            }
            world
                .resource_mut::<TilemapRegistry>()
                .insert("floor".into(), data);
            world.insert_resource(PhysicsMaterials::new([("rubber".to_owned(), rubber(2.0))]));
            let map = world.spawn();
            world.insert(map, TilemapInstance::new("floor", Vec2::new(-256.0, -6.0)));
            map
        } else {
            let floor = spawn_static(
                &mut world,
                Collider::aabb(Vec2::new(400.0, 10.0)),
                Vec2::new(0.0, 100.0),
            );
            world.insert(floor, RigidBody::r#static().with_friction(2.0));
            floor
        };
        let body = RigidBody::dynamic().with_friction(2.0);
        let body = spawn_body(
            &mut world,
            body,
            Collider::aabb(Vec2::splat(8.0)),
            Vec2::new(0.0, 82.0),
            Vec2::ZERO,
        );
        for _ in 0..120 {
            physics_step(&mut world);
            drain_events(&mut world);
        }
        assert!(
            is_sleeping(&world, body),
            "{write}: the held box never slept"
        );
        let at = world.get::<Position>(body).unwrap().0;
        match write {
            "shrunk" => {
                *world.get_mut::<Collider>(body).unwrap() = Collider::aabb(Vec2::splat(4.0));
            }
            "grown" => {
                *world.get_mut::<Collider>(body).unwrap() = Collider::aabb(Vec2::splat(16.0));
            }
            "gravity scale -1" => world.get_mut::<RigidBody>(body).unwrap().gravity_scale = -1.0,
            "own friction 0" => world.get_mut::<RigidBody>(body).unwrap().friction = 0.0,
            "floor friction 0" => world.get_mut::<RigidBody>(floor).unwrap().friction = 0.0,
            _ => world
                .resource_mut::<PhysicsMaterials>()
                .replace([("rubber".to_owned(), rubber(0.0))]),
        }
        physics_step(&mut world);
        let asleep = is_sleeping(&world, body);
        for _ in 0..29 {
            physics_step(&mut world);
            drain_events(&mut world);
        }
        let moved = world.get::<Position>(body).unwrap().0.distance(at);
        if asleep || moved < 2.0 {
            held.push(format!(
                "{write}: asleep after the write {asleep}, moved {moved} px"
            ));
        }
    }
    assert!(
        held.is_empty(),
        "{} sleepers held:\n{}",
        held.len(),
        held.join("\n")
    );
}

/// ch-island-tags (`D-065`): a light hit wakes the bottom ball of a sleeping
/// two-ball stack alone; despawning, removing the collider of, turning
/// sensor, teleporting, masking or waking that ball then wakes the top one,
/// which falls, as it does when the stack is struck while still asleep.
#[test]
#[ignore = "7.21 step 9: fails until its fix"]
fn removing_a_contact_woken_support_wakes_the_sleepers_it_held() {
    let mut stranded = Vec::new();
    for removal in [
        "despawn",
        "no collider",
        "sensor",
        "teleport",
        "mask 0",
        "wake",
    ] {
        let mut world = seed_world();
        let (bottom, top) = spawn_sleeping_stack(&mut world);
        settle_to_sleep(&mut world, &[bottom, top]);
        let at = world.get::<Position>(bottom).unwrap().0 - Vec2::new(9.0, 0.0);
        let light = RigidBody::dynamic().with_mass(0.01).with_gravity_scale(0.0);
        let hitter = spawn_body(
            &mut world,
            light,
            Collider::circle(2.0),
            at,
            Vec2::new(60.0, 0.0),
        );
        physics_step(&mut world);
        drain_events(&mut world);
        assert!(
            !is_sleeping(&world, bottom) && is_sleeping(&world, top),
            "{removal}: the hit did not wake the bottom ball alone"
        );
        world.despawn(hitter);
        let top_y = world.get::<Position>(top).unwrap().0.y;
        match removal {
            "despawn" => world.despawn(bottom),
            "no collider" => {
                world.remove_component::<Collider>(bottom);
            }
            "sensor" => world.get_mut::<RigidBody>(bottom).unwrap().kind = BodyKind::Sensor,
            "teleport" => teleport(&mut world, bottom, Vec2::new(300.0, 0.0)),
            "mask 0" => world.get_mut::<RigidBody>(bottom).unwrap().mask = 0,
            _ => wake(&mut world, bottom),
        }
        let asleep_at_once = is_sleeping(&world, top);
        for _ in 0..20 {
            physics_step(&mut world);
            drain_events(&mut world);
        }
        let dy = world.get::<Position>(top).unwrap().0.y - top_y;
        let asleep = is_sleeping(&world, top);
        if (removal == "wake" && asleep_at_once) || (removal != "wake" && (asleep || dy <= 5.0)) {
            stranded.push(format!(
                "{removal}: top asleep at once {asleep_at_once}, after 20 steps {asleep}, fell {dy} px"
            ));
        }
    }
    assert!(
        stranded.is_empty(),
        "{} tops stranded:\n{}",
        stranded.len(),
        stranded.join("\n")
    );
}

#[test]
fn a_ball_by_a_ramp_top_or_a_peak_meets_no_false_overlap() {
    // ch-slope-clamp (`D-229`): a frictionless circle of radius 4 resting on
    // the floor 1 or 2 px right of a ramp top's apex (80, 16), or on a
    // peak's bl face 1 px past its apex (32, 16), met the br cell's face
    // line beside its covered right leg as a deep overlap, so it was thrown
    // over the apex and down the ramp or held on the peak. After 1 s at
    // 1/60 s each stays right of the ramp's apex or rolls past x 36, as a box
    // of half 4 does, and a circle cast from the floor beside the apex,
    // moving right, away from the ramp, never meets its top cell.
    let ramp = ["........", "....a###", "...a####", "..a#####", "########"];
    let peak = ["....", ".ab.", "####"];
    let (ball, crate_) = (Collider::circle(4.0), Collider::aabb(Vec2::splat(4.0)));
    let mut bad = Vec::new();
    for (rows, collider, start, past) in [
        (&ramp[..], ball, Vec2::new(82.0, 11.99), 80.0),
        (&ramp[..], ball, Vec2::new(81.0, 12.0), 80.0),
        (&ramp[..], crate_, Vec2::new(82.0, 11.99), 80.0),
        (&peak[..], ball, Vec2::new(35.83, 14.17), 36.0),
        (&peak[..], crate_, Vec2::new(37.0, 11.0), 36.0),
    ] {
        let mut world = one_way_world(slope_map(rows));
        let body = spawn_body(
            &mut world,
            RigidBody::dynamic(),
            collider,
            start,
            Vec2::ZERO,
        );
        for _ in 0..60 {
            physics_step(&mut world);
        }
        let end = world.get::<Position>(body).unwrap().0;
        if end.x < past {
            let shape = collider.shape;
            bad.push(format!(
                "{shape:?} from {start}: at {end}, not past x {past}"
            ));
        }
    }
    let mut world = one_way_world(slope_map(&ramp));
    physics_step(&mut world);
    let (origin, shape) = (Vec2::new(82.0, 12.05), Shape::Circle { radius: 4.0 });
    let filter = crate::physics::SpatialFilter::new();
    let hit = crate::physics::cast_shape(&world, shape, origin, Vec2::X, 8.0, &filter);
    if hit.is_some_and(|hit| hit.tile.is_some_and(|tile| (tile.col, tile.row) == (4, 1))) {
        bad.push(format!("cast from {origin} along +x: {hit:?}"));
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A map of 16 px cells from rows of letters: `#` solid (tile 0), `a` a 45°
/// slope of kind 1 (tile 1), `=` one-way (tile 2) and `.` empty.
fn joined_map(rows: &[&str]) -> TilemapData {
    let mut data = TilemapData::new(16, 16, rows[0].len() as u32, rows.len() as u32);
    data.add_tile("solid");
    for (tile, props) in [
        (
            data.add_tile("ramp"),
            TileProps {
                slope: Some(slope_kind(1)),
                ..TileProps::default()
            },
        ),
        (
            data.add_tile("ledge"),
            TileProps {
                one_way: true,
                ..TileProps::default()
            },
        ),
    ] {
        data.set_tile_props(tile, props);
    }
    let layer = data.add_layer("solid", LayerKind::Collision);
    for (row, letters) in rows.iter().enumerate() {
        for (col, letter) in letters.chars().enumerate() {
            if let Some(tile) = "#a=".find(letter) {
                data.set_tile(layer, col as u32, row as u32, tile as i32);
            }
        }
    }
    data
}

#[test]
#[ignore = "7.21 step 11: fails until its fix"]
fn a_box_walks_off_one_way_cells_onto_the_solid_beside_them() {
    // ch-one-way-join (physics review r2 a2-1, D-228): row 4's top at y 64.
    // A box of half 6 let go at 0 px on one-way cells walks left at 120
    // px/s for two seconds onto solid cells at their height, or over the
    // apex of a ramp beside them: it crosses as it does on solid cells.
    let walk = |rows: &[&str]| {
        let mut world = one_way_world(joined_map(rows));
        let body = spawn_body(
            &mut world,
            RigidBody::dynamic(),
            Collider::aabb(Vec2::splat(6.0)),
            Vec2::new(400.0, 58.0),
            Vec2::new(-120.0, 0.0),
        );
        for _ in 0..120 {
            physics_step(&mut world);
        }
        world.get::<Position>(body).unwrap().0
    };
    let sky = "..............................";
    let at = walk(&[sky, sky, sky, sky, "####################=========="]);
    assert!(
        at.x < 300.0,
        "off the one-way cells onto the solid: at {at}"
    );
    let floor = "##############################";
    let at = walk(&[sky, sky, sky, sky, "...................a==========", floor]);
    assert!(
        at.x < 300.0,
        "off the one-way cells over the ramp's apex: at {at}"
    );
}

#[test]
#[ignore = "7.21 step 12: fails until its fix"]
fn a_hit_on_a_body_pressed_on_a_sleeper_wakes_the_sleeper() {
    // D-065, D-092: P (radius 10) at 1,000 or 3,000 px/s into X, which rests
    // 0.25 px into a sleeping S (both settled asleep, or S alone and X
    // spawned 0.5 px into it beside P), zero gravity, at 40 offsets of P's
    // arrival within a substep, at 1/60 and 1/30 s. With sleeping off S takes
    // about a third of the hit; asleep at inverse mass 0 it must wake and
    // take its share, and the x momentum stays.
    let mut absorbed = Vec::new();
    for (speed, dt, x_awake) in [1000.0_f32, 3000.0]
        .into_iter()
        .flat_map(|v| [(v, 1.0 / 60.0), (v, 1.0 / 30.0)])
        .flat_map(|(v, dt)| [(v, dt, false), (v, dt, true)])
    {
        for k in 0..40 {
            let mut world = seed_world();
            let run = |world: &mut World, steps: usize| {
                for _ in 0..steps {
                    physics_step(world);
                    drain_events(world);
                }
            };
            let x = (!x_awake).then(|| spawn_ball(&mut world, Vec2::ZERO));
            let s = spawn_ball(&mut world, Vec2::new(19.5, 0.0));
            run(&mut world, 90);
            assert!(is_sleeping(&world, s), "S never slept");
            let x = x.unwrap_or_else(|| spawn_ball(&mut world, Vec2::ZERO));
            world.resource_mut::<Time>().advance_frame(dt);
            let gap = 30.0 + k as f32 * speed * (dt / 4.0) / 40.0;
            let x0 = world.get::<Position>(x).unwrap().0.x;
            let at = Vec2::new(x0 - 20.0 - gap, 0.0);
            let p = spawn_body(
                &mut world,
                RigidBody::dynamic(),
                Collider::circle(10.0),
                at,
                Vec2::new(speed, 0.0),
            );
            run(&mut world, 30);
            let vx = |e: Entity| world.get::<Velocity>(e).unwrap().0.x;
            let momentum = vx(p) + vx(x) + vx(s);
            if is_sleeping(&world, s) || vx(s) <= 0.0 || momentum < 0.95 * speed {
                let case = (speed, dt.recip().round(), x_awake, k);
                absorbed.push((case, vx(s), momentum));
            }
        }
    }
    assert!(
        absorbed.is_empty(),
        "{} of 320 hits left S asleep, still or under 95 % of the x momentum \
         ((speed, 1/dt, X awake, offset), S vx, momentum; the first 3): {:?}",
        absorbed.len(),
        &absorbed[..absorbed.len().min(3)]
    );
}

// Evidence for oracle new-1 (core hardening 2026-11-07, physics oracle).

/// new-1's rig: a light body of mass 0.25 at rest on a static floor whose
/// top is at y 100 and whose half height is `half_y`, and a body `ratio`
/// times its mass falling onto it at `speed`, under gravity 3,600 for 40
/// steps of `dt`. Returns the light body's centre y at the end; the floor's
/// bottom face is at 100 + 2 · `half_y`.
fn oracle_new_1_crush(
    victim: Collider,
    pusher: Collider,
    ratio: f32,
    speed: f32,
    half_y: f32,
    dt: f32,
) -> f32 {
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 3600.0);
    world.resource_mut::<Time>().advance_frame(dt);
    spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(600.0, half_y)),
        Vec2::new(0.0, 100.0 + half_y),
    );
    let (vh, ph) = (victim.shape.half_extents().y, pusher.shape.half_extents().y);
    let rest = 100.0 - vh - 0.25;
    let light = spawn_body(
        &mut world,
        RigidBody::dynamic().with_mass(0.25),
        victim,
        Vec2::new(0.0, rest),
        Vec2::ZERO,
    );
    spawn_body(
        &mut world,
        RigidBody::dynamic().with_mass(0.25 * ratio),
        pusher,
        Vec2::new(0.0, rest - vh - ph - 0.5 - speed * dt),
        Vec2::new(0.0, speed),
    );
    for _ in 0..40 {
        physics_step(&mut world);
        drain_events(&mut world);
    }
    world.get::<Position>(light).unwrap().0.y
}

#[test]
#[ignore = "7.21 step 13: fails until its fix"]
fn oracle_new_1_a_heavy_body_never_drives_a_light_one_through_a_static_floor() {
    let victims = [
        ("circle 6", Collider::circle(6.0)),
        ("circle 19", Collider::circle(19.0)),
        ("box 6", Collider::aabb(Vec2::splat(6.0))),
    ];
    let pushers = [
        ("circle 30", Collider::circle(30.0)),
        ("box 20", Collider::aabb(Vec2::splat(20.0))),
    ];
    let mut failed = Vec::new();
    let mut cases = 0;
    for (victim_name, victim) in victims {
        for (pusher_name, pusher) in pushers {
            for ratio in [4.0, 10.0, 30.0, 100.0, 300.0, 1000.0] {
                for speed in [500.0, 1000.0, 2000.0, 5000.0] {
                    for half_y in [4.0, 8.0, 13.0] {
                        for dt in [1.0 / 60.0, 1.0 / 30.0] {
                            cases += 1;
                            let y = oracle_new_1_crush(victim, pusher, ratio, speed, half_y, dt);
                            if y > 100.0 + 2.0 * half_y {
                                failed.push(format!(
                                    "{victim_name} under {pusher_name}, ratio {ratio}, {speed} px/s, \
                                     floor {} px, dt 1/{}: centre at y {y:.2}",
                                    2.0 * half_y,
                                    (1.0 / dt).round()
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(
        failed.is_empty(),
        "{} of {cases} cases end below the floor:\n{}",
        failed.len(),
        failed.join("\n")
    );
}

#[test]
fn a_static_bodys_velocity_moves_nothing_on_it() {
    // ch-static-velocity (physics review a1-5): a box of half 8 resting at
    // 0 px on a static floor of half (64, 8). A static body never moves, so
    // its `Velocity` must leave the box where a floor with Velocity zero
    // leaves it: up, down, and along with friction 1.
    let run = |velocity: Vec2, friction: f32| {
        let mut world = seed_world();
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
        let body = spawn_body(
            &mut world,
            RigidBody::dynamic().with_friction(friction),
            Collider::aabb(Vec2::splat(8.0)),
            Vec2::new(0.0, -16.0),
            Vec2::ZERO,
        );
        spawn_body(
            &mut world,
            RigidBody::r#static().with_friction(friction),
            Collider::aabb(Vec2::new(64.0, 8.0)),
            Vec2::ZERO,
            velocity,
        );
        for _ in 0..60 {
            physics_step(&mut world);
        }
        world.get::<Position>(body).unwrap().0
    };
    for (velocity, friction) in [
        (Vec2::new(0.0, -200.0), 0.0),
        (Vec2::new(0.0, 200.0), 0.0),
        (Vec2::new(100.0, 0.0), 1.0),
    ] {
        assert_eq!(
            run(velocity, friction),
            run(Vec2::ZERO, friction),
            "the box on a static floor of velocity {velocity}"
        );
    }
}

#[test]
fn a_box_slides_over_the_join_of_two_touching_static_boxes() {
    // ch-static-join: two static decks of half (64, 8) touching at x 64,
    // their tops at y -8. A box of half 6 let go on one at 0 px and sliding
    // at 120 px/s for a second crosses the join at its speed, as it does on
    // one deck of their union, both ways.
    let slide = |decks: &[(f32, f32)], start: f32, speed: f32| {
        let mut world = seed_world();
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
        for &(x, half) in decks {
            spawn_static(
                &mut world,
                Collider::aabb(Vec2::new(half, 8.0)),
                Vec2::new(x, 0.0),
            );
        }
        let body = spawn_body(
            &mut world,
            RigidBody::dynamic(),
            Collider::aabb(Vec2::splat(6.0)),
            Vec2::new(start, -14.0),
            Vec2::new(speed, 0.0),
        );
        for _ in 0..60 {
            physics_step(&mut world);
        }
        world.get::<Position>(body).unwrap().0
    };
    let (one, two) = (&[(64.0, 128.0)][..], &[(0.0, 64.0), (128.0, 64.0)][..]);
    for (start, speed) in [(0.0, 120.0), (128.0, -120.0)] {
        let control = slide(one, start, speed);
        let joined = slide(two, start, speed);
        assert!(
            (control.x - start).abs() > 100.0,
            "on one deck at {control}"
        );
        assert!(
            (joined.x - control.x).abs() < 0.01,
            "from x {start} at {speed} px/s over the join: at {joined}, on one deck at {control}"
        );
    }
}

#[test]
fn static_joins_scale_with_their_faces() {
    // D-259: 2,048 static boxes of one height in a row share their top and
    // bottom planes. Separated or touching, the join pass checks each face
    // a bounded number of times; touching, every inner side is masked.
    use crate::physics::collision::{FACE_ALL, FACE_LEFT, FACE_RIGHT};
    const BOXES: usize = 2_048;
    for (gap, touching) in [(4.0, false), (0.0, true)] {
        let mut world = seed_world();
        for i in 0..BOXES {
            let at = Vec2::new(i as f32 * (16.0 + gap), 0.0);
            spawn_static(&mut world, Collider::aabb(Vec2::splat(8.0)), at);
        }
        spawn_body(
            &mut world,
            RigidBody::dynamic(),
            Collider::circle(4.0),
            Vec2::new(0.0, -500.0),
            Vec2::ZERO,
        );
        physics_step(&mut world);
        let buffers = world.resource::<PhysicsBuffers>();
        let faces = 4 * BOXES;
        let checks = buffers.extra.static_join_checks;
        assert!(
            checks < 4 * faces,
            "gap {gap}: {checks} checks for {faces} faces"
        );
        let statics: Vec<u8> = buffers.proxies[..buffers.bodies]
            .iter()
            .filter(|proxy| !proxy.is_dynamic)
            .map(|proxy| proxy.face_mask)
            .collect();
        assert_eq!(statics.len(), BOXES);
        for (i, &mask) in statics.iter().enumerate() {
            let mut expected = FACE_ALL;
            if touching && i > 0 {
                expected &= !FACE_LEFT;
            }
            if touching && i + 1 < BOXES {
                expected &= !FACE_RIGHT;
            }
            assert_eq!(mask, expected, "gap {gap}: box {i}");
        }
    }
}

#[test]
fn a_box_crosses_two_maps_placed_edge_to_edge() {
    // ch-map-edges (physics review r2 a2-2, D-228): maps of 10 × 3 cells of
    // 16 px, row 2 solid (its top at y 32), at x 0 and 160, against one map
    // of 20 × 3 as the control. A box of half 6 let go at 0 px and sliding
    // at 120 px/s for a second crosses the seam at its speed, both ways.
    let floor = |width: u32| {
        let mut data = TilemapData::new(16, 16, width, 3);
        let solid = data.add_tile("solid");
        let layer = data.add_layer("solid", LayerKind::Collision);
        for col in 0..width {
            data.set_tile(layer, col, 2, solid);
        }
        data
    };
    let slide = |maps: &[(&str, u32, f32)], start: f32, speed: f32| {
        let mut world = seed_world();
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
        for &(id, width, x) in maps {
            world
                .resource_mut::<TilemapRegistry>()
                .insert(id.into(), floor(width));
            let map = world.spawn();
            world.insert(map, TilemapInstance::new(id, Vec2::new(x, 0.0)));
        }
        let body = spawn_body(
            &mut world,
            RigidBody::dynamic(),
            Collider::aabb(Vec2::splat(6.0)),
            Vec2::new(start, 26.0),
            Vec2::new(speed, 0.0),
        );
        for _ in 0..60 {
            physics_step(&mut world);
        }
        world.get::<Position>(body).unwrap().0
    };
    for (start, speed) in [(100.0, 120.0), (220.0, -120.0)] {
        let control = slide(&[("one", 20, 0.0)], start, speed);
        let seam = slide(&[("a", 10, 0.0), ("b", 10, 160.0)], start, speed);
        assert!((control.x - start).abs() > 100.0, "on one map at {control}");
        assert!(
            (seam.x - control.x).abs() < 0.01,
            "from x {start} at {speed} px/s over the seam: at {seam}, on one map at {control}"
        );
    }
}

#[test]
fn one_bodys_gravity_scale_leaves_the_other_pair_boxes_alone() {
    // D-081's budget is per proxy: two resting boxes 16 px apart at gravity
    // 3,600 take their own fall's allowance and no pair, whatever the
    // gravity scale of a far box that never falls (it has no `Velocity`),
    // and that box keeps its own scaled allowance.
    let run = |scale: f32| {
        let mut world = seed_world();
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 3600.0);
        let far = world.spawn_with((
            Position(Vec2::new(1.0e6, 0.0)),
            Collider::aabb(Vec2::splat(8.0)),
            RigidBody::dynamic().with_gravity_scale(scale),
        ));
        let boxes = [0.0, 32.0].map(|x| {
            let (body, shape) = (RigidBody::dynamic(), Collider::aabb(Vec2::splat(8.0)));
            spawn_body(&mut world, body, shape, Vec2::new(x, 0.0), Vec2::ZERO)
        });
        physics_step(&mut world);
        let buffers = world.resource::<PhysicsBuffers>();
        let radius = |entity: Entity| {
            let index = buffers
                .proxies
                .iter()
                .position(|p| p.entity == Some(entity));
            buffers.pair_budgets[index.unwrap()].radius
        };
        (buffers.pairs.len(), radius(boxes[0]), radius(far))
    };
    let (_, unit, _) = run(1.0);
    let (pairs, near, far) = run(100.0);
    assert_eq!(
        (pairs, near),
        (0, unit),
        "a far box of gravity scale 100 lifted the near boxes' allowance"
    );
    let margin = (PAIR_MARGIN_SLOPS + 2.0) * PhysicsConfig::default().linear_slop;
    let own = 100.0 * (unit - margin) + margin;
    assert!(
        (far - own).abs() < 1e-3,
        "the scaled box's radius {far}, its own fall's {own}"
    );
}

/// ch-midair-sleep (`D-065`): under gravity 900 a free circle of gravity
/// scale 0.04 dropped from rest, or of scale 0.08 tossed up at 20 px/s, keeps
/// falling instead of sleeping in mid-air while slower than the threshold.
#[test]
fn a_free_body_under_a_small_gravity_scale_never_sleeps_in_the_air() {
    let mut hung = Vec::new();
    for (scale, toss) in [(0.04, 0.0), (0.08, -20.0)] {
        let mut world = seed_world();
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
        let body = RigidBody::dynamic().with_gravity_scale(scale);
        let ball = spawn_body(
            &mut world,
            body,
            Collider::circle(4.0),
            Vec2::ZERO,
            Vec2::new(0.0, toss),
        );
        let mut slept = None;
        for step in 1..=630 {
            physics_step(&mut world);
            if slept.is_none() && is_sleeping(&world, ball) {
                slept = Some((step, world.get::<Position>(ball).unwrap().0.y));
            }
        }
        let y = world.get::<Position>(ball).unwrap().0.y;
        if y < 1000.0 {
            hung.push(format!(
                "scale {scale}, toss {toss}: slept at (step, y) {slept:?}, y after 630 steps {y}"
            ));
        }
    }
    assert!(
        hung.is_empty(),
        "{} bodies hang:\n{}",
        hung.len(),
        hung.join("\n")
    );
}

#[test]
fn a_spinner_far_from_angle_zero_keeps_its_rate() {
    // Physics review a3-4: the angle grew without bound in f32, so each turn
    // rounded: 60 steps at 100 rad/s from the angles a spinner reaches after
    // 1 h, 4.85 h and 23.3 h turned 97.5, 90 and 0 rad. The step keeps the
    // angle in [0, 2π) and turns it at its rate from any angle.
    let turn = f64::from(std::f32::consts::TAU);
    for start in [360_000.0_f32, 1_746_000.0, 8_388_608.0] {
        let (mut world, ball) = rolling_rig(0.0, 0.0, 0.0);
        *world.get_mut::<Spin>(ball).unwrap() = Spin {
            angle: start,
            angular_velocity: 100.0,
            prev_angle: start,
        };
        let (mut turned, mut last) = (0.0_f64, start);
        for _ in 0..60 {
            physics_step(&mut world);
            let angle = world.get::<Spin>(ball).unwrap().angle;
            // A step turns 100/60 rad, under half a turn.
            let half = turn / 2.0;
            turned += (f64::from(angle) - f64::from(last) + half).rem_euclid(turn) - half;
            last = angle;
        }
        assert!(
            (turned - 100.0).abs() < 0.01 && (0.0..std::f32::consts::TAU).contains(&last),
            "from {start}: turned {turned} rad of 100, angle {last}"
        );
    }
}

// Evidence for oracle new-2 (core hardening 2026-11-07, physics oracle).

/// A map of 16 px cells drawn by rows of letters in one collision layer:
/// `#` solid, `=` one-way, `a` to `l` slope kinds 1 to 12 (`slope_kind`'s)
/// and `.` empty, placed at `origin`.
fn spawn_oracle_map(world: &mut World, rows: &[&str], origin: Vec2) -> Entity {
    let (width, height) = (rows[0].len() as u32, rows.len() as u32);
    let mut data = TilemapData::new(16, 16, width, height);
    let solid = data.add_tile("solid");
    let ledge = data.add_tile("ledge");
    data.set_tile_props(
        ledge,
        TileProps {
            one_way: true,
            ..TileProps::default()
        },
    );
    let slopes: Vec<_> = (1..=12)
        .map(|code| {
            let tile = data.add_tile(format!("slope{code}"));
            data.set_tile_props(
                tile,
                TileProps {
                    slope: Some(slope_kind(code)),
                    ..TileProps::default()
                },
            );
            tile
        })
        .collect();
    let layer = data.add_layer("solid", LayerKind::Collision);
    for (row, letters) in rows.iter().enumerate() {
        for (col, letter) in letters.chars().enumerate() {
            let tile = match letter {
                '#' => solid,
                '=' => ledge,
                'a'..='l' => slopes[usize::from(letter as u8 - b'a')],
                _ => continue,
            };
            data.set_tile(layer, col as u32, row as u32, tile);
        }
    }
    world
        .resource_mut::<TilemapRegistry>()
        .insert("oracle".into(), data);
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("oracle", origin));
    map
}

#[test]
#[ignore = "7.21 step 24: fails until its fix"]
// The scene's values are the oracle's, as it printed them, so it
// reproduces bit for bit.
#[allow(clippy::unreadable_literal)]
fn oracle_new_2_a_thin_box_never_falls_through_a_solid_cell() {
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    world.resource_mut::<Time>().advance_frame(0.033333335);
    spawn_static(
        &mut world,
        Collider::aabb(Vec2::new(10.655905, 280.0)),
        Vec2::new(-410.6559, 0.0),
    );
    // Row 0, column 6 is the solid cell the box falls through; under it,
    // row 1 column 6 is a 2:1 high top-right ceiling slope (`k`).
    let rows = [
        "......#.......",
        ".....#k.......",
        "..............",
        "..............",
    ];
    let origin = Vec2::new(-331.63654, 164.18094);
    spawn_oracle_map(&mut world, &rows, origin);
    spawn_body(
        &mut world,
        RigidBody::kinematic(),
        Collider::aabb(Vec2::new(43.784332, 4.9526196)),
        Vec2::new(-203.39116, -106.263565),
        Vec2::new(36.15542, 0.0),
    );
    let thin = spawn_body(
        &mut world,
        RigidBody::dynamic().with_mass(4.37329),
        Collider::aabb(Vec2::new(4.423781, 19.343067)),
        Vec2::new(-302.789, 97.07454),
        Vec2::new(-89.312225, 115.71345),
    );
    spawn_body(
        &mut world,
        RigidBody::dynamic()
            .with_mass(1.838235)
            .with_gravity_scale(0.07977821),
        Collider::circle(18.590725),
        Vec2::new(-247.52002, 114.40555),
        Vec2::new(-15087.362, 504.69916),
    );
    spawn_body(
        &mut world,
        RigidBody::dynamic().with_mass(0.15357432),
        Collider::aabb(Vec2::new(30.40907, 14.215732)),
        Vec2::new(-356.38452, 125.57388),
        Vec2::new(-62.5766, 98.43069),
    );
    let cell_x = origin.x + 6.0 * 16.0..origin.x + 7.0 * 16.0;
    let cell_bottom = origin.y + 16.0;
    for step in 0..40 {
        physics_step(&mut world);
        drain_events(&mut world);
        let at = world.get::<Position>(thin).unwrap().0;
        assert!(
            !(cell_x.contains(&at.x) && at.y > cell_bottom),
            "step {step}: the thin box's centre {at} passed the solid cell's bottom face (y {cell_bottom})"
        );
    }
}

/// A pile of 600 balls in a walled box, settled, for the blast probes: the
/// `blast` row's gravity, restitution and broadphase cell.
fn settled_pile_of_600() -> World {
    settled_pile_of_600_massing(|_| 1.0)
}

/// [`settled_pile_of_600`] with each ball's mass from its index.
fn settled_pile_of_600_massing(mass: fn(usize) -> f32) -> World {
    let mut world = seed_world();
    {
        let config = world.resource_mut::<PhysicsConfig>();
        config.gravity = Vec2::new(0.0, 3_600.0);
        config.broadphase_cell_size = 64.0;
    }
    for (at, half) in [
        (Vec2::new(0.0, 520.0), Vec2::new(400.0, 20.0)),
        (Vec2::new(-210.0, 300.0), Vec2::new(20.0, 240.0)),
        (Vec2::new(210.0, 300.0), Vec2::new(20.0, 240.0)),
    ] {
        spawn_body(
            &mut world,
            RigidBody::r#static(),
            Collider::aabb(half),
            at,
            Vec2::ZERO,
        );
    }
    for row in 0..20 {
        for col in 0..30 {
            spawn_body(
                &mut world,
                RigidBody::dynamic()
                    .with_restitution(0.85)
                    .with_mass(mass(row * 30 + col)),
                Collider::circle(6.0),
                Vec2::new(-181.25 + 12.5 * col as f32, 493.0 - 12.5 * row as f32),
                Vec2::ZERO,
            );
        }
    }
    for _ in 0..240 {
        physics_step(&mut world);
        drain_events(&mut world);
    }
    world
}

/// The `blast` row's impulse on the pile's top, at its middle; returns the
/// bodies that took it.
fn blast_the_pile(world: &mut World) -> usize {
    let top = world
        .query::<(&Position, &Velocity)>()
        .filter(|(position, _)| position.0.x.abs() <= 12.0)
        .map(|(position, _)| position.0.y)
        .fold(f32::INFINITY, f32::min);
    apply_radial_impulse(
        world,
        Vec2::new(0.0, top),
        288.0,
        2_500.0,
        &crate::physics::SpatialFilter::new(),
    )
}

/// The arrival pass's counts: bodies listed, clamps, candidates walked,
/// candidates past the cut, searches for another body's pair, pairs built.
fn arrival_probe(world: &World) -> [usize; 6] {
    let arrival = &world.resource::<PhysicsBuffers>().arrival;
    [
        arrival.listed,
        arrival.clamps,
        arrival.walked,
        arrival.survivors,
        arrival.searches,
        arrival.built,
    ]
}

#[test]
fn a_blasted_pile_prints_the_arrival_passes_counts() {
    // The probe of the arrival pass's search costs: the `blast` row's
    // radial impulse on the top of a settled pile of 600, then twelve
    // frames. A listed body walks whole cells, so it walks several
    // candidates a pair built.
    let mut world = settled_pile_of_600();
    let before = arrival_probe(&world);
    let depth_before = depth_visits(&world);
    let took = blast_the_pile(&mut world);
    assert!(took > 50, "the blast reached {took} balls");
    for _ in 0..12 {
        physics_step(&mut world);
        drain_events(&mut world);
    }
    let after = arrival_probe(&world);
    let [listed, clamps, walked, survivors, searches, built] =
        std::array::from_fn(|i| after[i] - before[i]);
    let [swept, full] = {
        let depth_after = depth_visits(&world);
        [0, 1].map(|i| depth_after[i] - depth_before[i])
    };
    println!(
        "arrival probe: took {took}, listed {listed}, clamps {clamps}, walked {walked}, \
         past the cut {survivors}, searches {searches}, pairs built {built}, \
         {:.1} walked a pair built; depth pass {swept} pairs swept of the full sweeps' {full}",
        walked as f64 / built.max(1) as f64
    );
    assert!(listed > 0 && built > 0, "the blast lists bodies");
    assert!(walked >= survivors && survivors >= built);
    assert!(searches <= survivors);
    assert!(swept <= full && full >= built, "{swept} swept, {full} full");
}

/// The pairs the arrival pass's depth pass swept, and the pairs the full
/// sweeps would have.
fn depth_visits(world: &World) -> [usize; 2] {
    world
        .resource::<PhysicsBuffers>()
        .extra
        .arrival_reach
        .depth_visits
}

#[test]
fn an_inverse_masss_rank_orders_as_total_cmp_does_reversed() {
    // The arrival pass orders a round's pairs by this rank where it once
    // compared the inverse masses themselves.
    let values = [
        0.0,
        -0.0,
        f32::MIN_POSITIVE,
        1.0e-3,
        0.5,
        1.0,
        1.000_000_1,
        1.0e9,
        f32::INFINITY,
        f32::NAN,
        -1.0,
        f32::NEG_INFINITY,
    ];
    for a in values {
        for b in values {
            assert_eq!(
                arrival::inv_rank(a).cmp(&arrival::inv_rank(b)),
                b.total_cmp(&a),
                "{a} against {b}"
            );
        }
    }
}

#[test]
fn a_blasted_piles_arrival_rounds_keep_the_stable_sorts_order() {
    // A large round is ordered by class, or in place when its pairs have
    // too many depths and target masses for that; a small one in place.
    // The pass checks each against a stable sort (`arrival::sort_pairs`),
    // so this test only brings every path up: a pile of one mass, and one
    // of twenty.
    let sorts = |mut world: World| {
        blast_the_pile(&mut world);
        for _ in 0..12 {
            physics_step(&mut world);
            drain_events(&mut world);
        }
        world.resource::<PhysicsBuffers>().extra.arrival_reach.sorts
    };
    let [small, by_class, _] = sorts(settled_pile_of_600());
    assert!(
        small > 0 && by_class > 0,
        "{small} small, {by_class} by class"
    );
    let [_, _, in_place] = sorts(settled_pile_of_600_massing(|index| {
        1.0 + 0.25 * (index % 20) as f32
    }));
    assert!(in_place > 0, "no large round of many masses");
}

#[test]
fn the_depth_pass_keeps_the_full_sweeps_levels() {
    // `arrival::depth_pass` sweeps the pairs that can still lift a level
    // and clears every level at once in a large round; it checks each
    // round's levels and sweeps against the full sweeps itself, so these
    // cases bring its paths up: a chain built in order and backwards, one
    // past the last level, a cycle, movers on either side, then random
    // rounds of up to 120 pairs, their ends on the stack and off it, over
    // few and many proxies from stale levels.
    let probe = |built: &[(u32, u32, bool)], len: usize| arrival::depth_pass_probe(built, len, 7);
    let chain: Vec<(u32, u32, bool)> = (0..6).map(|at| (at, at + 1, false)).collect();
    let (levels, _) = probe(&chain, 7);
    // Built in order, the first sweep sets them; 5 stays at 0 behind 4,
    // which is at the last level.
    assert_eq!(levels, [0, 1, 2, 3, 4, 0, 1]);
    let backwards: Vec<(u32, u32, bool)> = chain.iter().rev().copied().collect();
    let (levels, [swept, full]) = probe(&backwards, 1_000);
    // Built backwards, each sweep lifts the chain's tail a level, and the
    // fourth still lifts some when the sweeps stop.
    assert_eq!(levels[..7], [0, 1, 2, 3, 4, 4, 4]);
    assert!(
        swept < full,
        "the later sweeps kept every pair: {swept} of {full}"
    );
    let (levels, _) = probe(&[(0, 1, false), (1, 0, false)], 2);
    assert_eq!(levels, [4, 3], "a cycle ends at the last level");
    let (levels, _) = probe(&[(1, 0, true), (2, 1, true), (3, 2, false)], 4);
    // `y` moved: 0 pushes 1, 1 pushes 2, then 3 pushes 2.
    assert_eq!(levels, [0, 1, 2, 0]);
    let mut stream = 0x5EED_DE97;
    let (mut swept_all, mut full_all) = (0, 0);
    for round in 0..400 {
        let proxies = 2 + (splitmix(&mut stream) % 40) as u32;
        let pairs = 1 + (splitmix(&mut stream) % 120) as usize;
        let built: Vec<(u32, u32, bool)> = (0..pairs)
            .map(|_| {
                let x = (splitmix(&mut stream) % u64::from(proxies)) as u32;
                let y = (x + 1 + (splitmix(&mut stream) % u64::from(proxies - 1)) as u32) % proxies;
                (x, y, splitmix(&mut stream) & 1 == 1)
            })
            .collect();
        // Every other round over many more proxies than its members, so it
        // clears its members alone.
        let len = if round % 2 == 0 {
            proxies as usize
        } else {
            proxies as usize * 100
        };
        let (_, [swept, full]) = probe(&built, len);
        swept_all += swept;
        full_all += full;
    }
    assert!(
        swept_all < full_all,
        "the later sweeps never left a pair: {swept_all} of {full_all}"
    );
}

/// A heap of boxes and balls with friction on a tile floor, stepped once
/// with the reference model of warm starts switched on after it: the world
/// of the carry's tests. `maps` instances of the floor's map lie on each
/// other, so two give every tile proxy a twin with its key; the reference
/// model keys its impulses, so it cannot tell twins apart and stays off
/// there.
fn carry_heap(maps: usize) -> (World, Vec<Entity>) {
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    const W: u32 = 40;
    let tiles = (0..W * 4)
        .map(|at| {
            let (row, col) = (at / W, at % W);
            if row >= 2 || col == 0 || col == W - 1 {
                0
            } else {
                -1
            }
        })
        .collect();
    world.resource_mut::<TilemapRegistry>().insert(
        "floor".into(),
        TilemapData {
            tile_width: 16,
            tile_height: 16,
            width: W,
            height: 4,
            tileset: vec!["solid".into()],
            object_layers: Vec::new(),
            terrain: TerrainProps::default(),
            layers: vec![TilemapLayer {
                name: "collision".into(),
                kind: LayerKind::Collision,
                tiles,
            }],
        },
    );
    for _ in 0..maps {
        let map = world.spawn();
        world.insert(map, TilemapInstance::new("floor", Vec2::new(0.0, 200.0)));
    }
    let bodies = (0..60).map(|index| carry_body(&mut world, index)).collect();
    physics_step(&mut world);
    if maps == 1 {
        world.resource_mut::<PhysicsBuffers>().check_warm_starts();
    }
    (world, bodies)
}

/// The `index`-th body of [`carry_heap`]'s heap, thrown sideways, so the
/// heap slides and rubs as it lands.
fn carry_body(world: &mut World, index: usize) -> Entity {
    let at = Vec2::new(
        200.0 + 13.0 * (index % 12) as f32,
        210.0 - 13.0 * (index / 12) as f32,
    );
    let collider = if index.is_multiple_of(3) {
        Collider::circle(6.0)
    } else {
        Collider::aabb(Vec2::splat(6.0))
    };
    let thrown = Vec2::new(if index.is_multiple_of(2) { 90.0 } else { -90.0 }, 0.0);
    let friction = RigidBody::dynamic().with_friction(0.6);
    spawn_body(world, friction, collider, at, thrown)
}

/// The carry's pair builds so far: those that found the proxies as they
/// were, those that moved the entries to the keyed maps, and those that
/// rewrote their indices.
fn carry_counts(world: &World) -> (usize, usize, usize) {
    let carry = &world.resource::<PhysicsBuffers>().extra.carry;
    (carry.kept, carry.rekeyed, carry.remapped)
}

/// Steps the carry's world; returns the most tangent impulses a step carried.
fn carry_run(world: &mut World, steps: usize) -> usize {
    let mut tangents = 0;
    for _ in 0..steps {
        physics_step(world);
        drain_events(world);
        let carry = &world.resource::<PhysicsBuffers>().extra.carry;
        tangents = tangents.max(carry.tangents());
    }
    tangents
}

#[test]
fn seeds_by_proxy_index_equal_the_keyed_carry_through_every_change() {
    // D-269, D-299: a build's first substep seeds each contact from the last
    // synchronized contacts by proxy index: as they are while the proxies
    // are the ones those were taken from, with their indices rewritten when
    // the bodies changed, and by key in the frame the tiles changed. The
    // reference model compares every seed, normal and tangent, with a map
    // by key; here over a heap of boxes and balls with friction on a tile
    // floor, while nothing changes, when a body leaves and another comes
    // (every later index shifts), and when a tile is cut (the tiles'
    // version moves).
    let (mut world, mut bodies) = carry_heap(1);

    // The first frame took the proxies' keys; from there nothing changes.
    assert_eq!(carry_counts(&world), (0, 1, 0));
    let tangents = carry_run(&mut world, 40);
    let (kept, rekeyed, remapped) = carry_counts(&world);
    assert!(
        kept >= 40 && rekeyed == 1 && remapped == 0,
        "{kept} kept, {rekeyed} rekeyed, {remapped} remapped"
    );
    assert!(tangents > 0, "the heap carried no tangent impulse");

    // A body leaves the heap's middle and another lands on it: the entries
    // follow their bodies to their new indices.
    world.despawn(bodies.remove(17));
    bodies.push(carry_body(&mut world, 64));
    carry_run(&mut world, 1);
    let (_, rekeyed, remapped) = carry_counts(&world);
    assert_eq!(
        (rekeyed, remapped),
        (1, 1),
        "the changed bodies were not seen"
    );
    carry_run(&mut world, 20);
    let (_, rekeyed, remapped) = carry_counts(&world);
    assert_eq!((rekeyed, remapped), (1, 1));

    // A tile under no body is cut: the tile proxies after it shift, and the
    // entries go through the keyed maps.
    assert!(
        world
            .resource_mut::<TilemapRegistry>()
            .set_tile("floor", 0, 3, 2, EMPTY_TILE)
    );
    carry_run(&mut world, 1);
    let (_, rekeyed, remapped) = carry_counts(&world);
    assert_eq!(
        (rekeyed, remapped),
        (2, 1),
        "the changed tiles were not seen"
    );
    carry_run(&mut world, 20);
    let (kept_after, rekeyed, remapped) = carry_counts(&world);
    assert!(kept_after >= kept + 40 && rekeyed == 2 && remapped == 1);
}

/// A marker whose insert and removal move a body between archetypes, and
/// with that between places in the gathered proxies.
#[derive(Debug, Clone, Copy)]
struct CarryMarker;

#[test]
fn the_carry_follows_bodies_that_leave_come_and_change_archetype_every_frame() {
    // D-299 under the churn `e01-stress` runs every frame: a body despawned,
    // one spawned and one moved to another archetype, each step, for 60
    // steps. The reference model compares every seed, normal and tangent,
    // with a map by key, so one entry sent to a wrong proxy fails the step
    // (the next test); the entries never go through the keyed maps.
    let (mut world, mut bodies) = carry_heap(1);
    carry_run(&mut world, 30);
    let mut tangents = 0;
    for step in 0..60 {
        world.despawn(bodies.remove((step * 7) % bodies.len()));
        bodies.push(carry_body(&mut world, 60 + step));
        let moved = bodies[(step * 11) % bodies.len()];
        if world.get::<CarryMarker>(moved).is_some() {
            world.remove_component::<CarryMarker>(moved);
        } else {
            world.insert(moved, CarryMarker);
        }
        tangents += carry_run(&mut world, 1);
    }
    let (_, rekeyed, remapped) = carry_counts(&world);
    assert_eq!((rekeyed, remapped), (1, 60));
    assert!(tangents > 0, "the churned heap carried no tangent impulse");
}

#[test]
#[should_panic(expected = "warm-start diverged")]
fn an_entry_remapped_to_the_wrong_proxy_fails_the_reference_model() {
    // The negative control of the test above: the remap's first surviving
    // entry lands one proxy off, and the reference model sees its seed.
    let (mut world, mut bodies) = carry_heap(1);
    carry_run(&mut world, 30);
    world
        .resource_mut::<PhysicsBuffers>()
        .extra
        .carry
        .remap_wrong = true;
    for step in 0..60 {
        world.despawn(bodies.remove((step * 7) % bodies.len()));
        bodies.push(carry_body(&mut world, 60 + step));
        world
            .resource_mut::<PhysicsBuffers>()
            .extra
            .carry
            .remap_wrong = true;
        carry_run(&mut world, 1);
    }
}

#[test]
fn tiles_that_share_a_key_keep_the_carry_on_the_keyed_maps() {
    // Two instances of the floor's map on each other give every tile proxy
    // a twin with its key, which the keyed maps fold into one entry: a seed
    // by index would read each twin its own impulse, so the changed bodies
    // go through the keyed maps as before D-299.
    let (mut world, mut bodies) = carry_heap(2);
    carry_run(&mut world, 30);
    for step in 0..10 {
        world.despawn(bodies.remove((step * 7) % bodies.len()));
        bodies.push(carry_body(&mut world, 60 + step));
        carry_run(&mut world, 1);
    }
    let (_, rekeyed, remapped) = carry_counts(&world);
    assert_eq!((rekeyed, remapped), (11, 0));
}

#[test]
fn a_sleep_table_rebuilt_by_cursor_equals_one_rebuilt_by_key() {
    // The rebuild carries an entry over where the one after the last found
    // sat, and probes the key index only where another key sits there. Two
    // worlds take the same churn, one of them probing every body as before
    // the cursor: a pile that sleeps in places while bodies leave from its
    // middle, others land on it and one changes archetype, every third step.
    // Their bodies and their sleepers must stay the same at every step.
    let world_of = |probe_only: bool| {
        let (mut world, bodies) = carry_heap(1);
        world.resource_mut::<PhysicsBuffers>().sleep.probe_only = probe_only;
        (world, bodies)
    };
    let (mut by_cursor, mut cursor_bodies) = world_of(false);
    let (mut by_key, mut key_bodies) = world_of(true);
    let mut slept = 0;
    for step in 0..240 {
        for (world, bodies) in [
            (&mut by_cursor, &mut cursor_bodies),
            (&mut by_key, &mut key_bodies),
        ] {
            if step > 60 && step % 3 == 0 {
                world.despawn(bodies.remove((step * 7) % bodies.len()));
                bodies.push(carry_body(world, 60 + step));
                let moved = bodies[(step * 11) % bodies.len()];
                if world.get::<CarryMarker>(moved).is_some() {
                    world.remove_component::<CarryMarker>(moved);
                } else {
                    world.insert(moved, CarryMarker);
                }
            }
            physics_step(world);
            drain_events(world);
        }
        let state = |world: &World, bodies: &[Entity]| -> Vec<([u32; 4], bool)> {
            let buffers = world.resource::<PhysicsBuffers>();
            bodies
                .iter()
                .map(|&body| {
                    let (at, velocity) = (
                        world.get::<Position>(body).unwrap().0,
                        world.get::<Velocity>(body).unwrap().0,
                    );
                    (
                        [
                            at.x.to_bits(),
                            at.y.to_bits(),
                            velocity.x.to_bits(),
                            velocity.y.to_bits(),
                        ],
                        buffers.is_sleeping(body),
                    )
                })
                .collect()
        };
        let (cursor_state, key_state) = (
            state(&by_cursor, &cursor_bodies),
            state(&by_key, &key_bodies),
        );
        assert_eq!(cursor_state, key_state, "step {step}");
        slept = slept.max(cursor_state.iter().filter(|(_, asleep)| *asleep).count());
    }
    assert!(slept > 0, "no body slept through the churn");
    let hits = |world: &World| world.resource::<PhysicsBuffers>().sleep.cursor_hits;
    assert!(hits(&by_cursor) > 1_000, "{} cursor hits", hits(&by_cursor));
    assert_eq!(hits(&by_key), 0);
}

#[test]
fn supports_compared_without_the_tiles_wake_what_a_full_comparison_wakes() {
    // While the tile cache's version holds and the entity supports keep
    // their count, the frame start's comparison leaves the tiles' supports
    // out: they are the record's. Two worlds take the same changes under a
    // heap that sleeps, one of them comparing every tile every frame as
    // before: a tile cut under the heap while another is placed elsewhere
    // (the tiles keep their count, so only the version tells), the two put
    // back, a static box spawned on the heap and taken away, the map
    // reloaded, and a kinematic bar pushed through. Their bodies and their
    // sleepers must stay the same.
    let world_of = |walk_tiles: bool| {
        let (mut world, bodies) = carry_heap(1);
        world.resource_mut::<PhysicsBuffers>().sleep.walk_tiles = walk_tiles;
        (world, bodies)
    };
    let (mut skipping, skip_bodies) = world_of(false);
    let (mut walking, walk_bodies) = world_of(true);
    let mut boxes: [Option<Entity>; 2] = [None; 2];
    let (mut most_asleep, mut woken) = (0, 0);
    let mut asleep_before = 0;
    for step in 0..520 {
        for (at, world) in [&mut skipping, &mut walking].into_iter().enumerate() {
            match step {
                // The heap lies between columns 12 and 24 on row 2.
                200 => {
                    let maps = world.resource_mut::<TilemapRegistry>();
                    assert!(maps.set_tile("floor", 0, 16, 2, EMPTY_TILE));
                    assert!(maps.set_tile("floor", 0, 5, 1, 0));
                }
                260 => {
                    let maps = world.resource_mut::<TilemapRegistry>();
                    assert!(maps.set_tile("floor", 0, 16, 2, 0));
                    assert!(maps.set_tile("floor", 0, 5, 1, EMPTY_TILE));
                }
                320 => {
                    let static_box = world.spawn();
                    world.insert(static_box, Position(Vec2::new(250.0, 150.0)));
                    world.insert(static_box, Collider::aabb(Vec2::new(20.0, 4.0)));
                    world.insert(static_box, RigidBody::r#static());
                    boxes[at] = Some(static_box);
                }
                380 => {
                    world.despawn(boxes[at].take().unwrap());
                }
                420 => {
                    // The same map again: every tile proxy is rebuilt.
                    let data = world
                        .resource::<TilemapRegistry>()
                        .get("floor")
                        .unwrap()
                        .clone();
                    world
                        .resource_mut::<TilemapRegistry>()
                        .insert("floor".into(), data);
                }
                460 => {
                    let bar = world.spawn();
                    world.insert(bar, Position(Vec2::new(150.0, 222.0)));
                    world.insert(bar, Velocity(Vec2::new(120.0, 0.0)));
                    world.insert(bar, Collider::aabb(Vec2::new(8.0, 8.0)));
                    world.insert(bar, RigidBody::kinematic());
                }
                _ => {}
            }
            physics_step(world);
            drain_events(world);
        }
        let state = |world: &World, bodies: &[Entity]| -> Vec<([u32; 4], bool)> {
            let buffers = world.resource::<PhysicsBuffers>();
            bodies
                .iter()
                .map(|&body| {
                    let (at, velocity) = (
                        world.get::<Position>(body).unwrap().0,
                        world.get::<Velocity>(body).unwrap().0,
                    );
                    (
                        [
                            at.x.to_bits(),
                            at.y.to_bits(),
                            velocity.x.to_bits(),
                            velocity.y.to_bits(),
                        ],
                        buffers.is_sleeping(body),
                    )
                })
                .collect()
        };
        let (skip_state, walk_state) = (
            state(&skipping, &skip_bodies),
            state(&walking, &walk_bodies),
        );
        assert_eq!(skip_state, walk_state, "step {step}");
        let asleep = skip_state.iter().filter(|(_, asleep)| *asleep).count();
        most_asleep = most_asleep.max(asleep);
        woken += usize::from(asleep < asleep_before);
        asleep_before = asleep;
    }
    assert!(most_asleep >= 30, "{most_asleep} bodies slept at most");
    assert!(woken >= 2, "the changes woke sleepers {woken} times");
    let skipped = |world: &World| world.resource::<PhysicsBuffers>().sleep.tiles_skipped;
    assert!(
        skipped(&skipping) > 200,
        "{} frames left the tiles out",
        skipped(&skipping)
    );
    assert_eq!(skipped(&walking), 0);
}

#[test]
fn a_pair_that_joins_once_builds_the_islands_every_union_builds() {
    // A touching pair joins its two bodies' islands in its first substep
    // under a pair list and no more until a build or a repair changes the
    // list. Two worlds take the same heap and the same disturbances, one of
    // them joining in every substep as before: fast balls thrown through
    // the heap trip its bodies' budgets, so the list is repaired while
    // islands sleep and wake. Their bodies and their sleepers must stay the
    // same at every step.
    let world_of = |join_always: bool| {
        let (mut world, bodies) = carry_heap(1);
        world.resource_mut::<PhysicsBuffers>().extra.join_always = join_always;
        (world, bodies)
    };
    let (mut once, mut once_bodies) = world_of(false);
    let (mut always, mut always_bodies) = world_of(true);
    let skipped = |world: &World| world.resource::<PhysicsBuffers>().extra.joins_skipped;
    // The heap's first step ran before the switch.
    let before = skipped(&always);
    let (mut most_asleep, mut repairs) = (0, 0);
    for step in 0..420 {
        for (world, bodies) in [
            (&mut once, &mut once_bodies),
            (&mut always, &mut always_bodies),
        ] {
            if step >= 120 && step % 45 == 0 {
                // A fast ball along the heap's top, then one dropped on it.
                let thrown = RigidBody::dynamic().with_restitution(0.3);
                bodies.push(spawn_body(
                    world,
                    thrown,
                    Collider::circle(5.0),
                    Vec2::new(60.0, 175.0),
                    Vec2::new(1_400.0, 40.0),
                ));
            }
            if step >= 150 && step % 60 == 0 {
                world.despawn(bodies.remove((step * 7) % 40));
            }
            physics_step(world);
            drain_events(world);
        }
        let state = |world: &World, bodies: &[Entity]| -> Vec<([u32; 4], bool)> {
            let buffers = world.resource::<PhysicsBuffers>();
            bodies
                .iter()
                .map(|&body| {
                    let (at, velocity) = (
                        world.get::<Position>(body).unwrap().0,
                        world.get::<Velocity>(body).unwrap().0,
                    );
                    (
                        [
                            at.x.to_bits(),
                            at.y.to_bits(),
                            velocity.x.to_bits(),
                            velocity.y.to_bits(),
                        ],
                        buffers.is_sleeping(body),
                    )
                })
                .collect()
        };
        let (once_state, always_state) =
            (state(&once, &once_bodies), state(&always, &always_bodies));
        assert_eq!(once_state, always_state, "step {step}");
        most_asleep = most_asleep.max(once_state.iter().filter(|(_, asleep)| *asleep).count());
        repairs = once.resource::<PhysicsBuffers>().pair_repairs;
    }
    assert!(most_asleep >= 30, "{most_asleep} bodies slept at most");
    assert!(repairs >= 20, "{repairs} repairs moved the pair list");
    assert!(skipped(&once) > 5_000, "{} unions left out", skipped(&once));
    assert_eq!(skipped(&always), before);
}

/// A step's collision events and the distinct pairs among them, a tile side
/// told by its cell.
fn events_and_pairs(events: &[CollisionEvent]) -> (usize, usize) {
    let mut pairs: Vec<_> = events
        .iter()
        .map(|event| {
            let b = event.b.map(Entity::id);
            let cell = event.tile.map(|tile| (tile.layer, tile.col, tile.row));
            (event.a.id(), b, cell)
        })
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    (events.len(), pairs.len())
}

#[test]
fn a_resting_pile_prints_its_events_and_their_pairs() {
    // The probe of the step's event volume: a pile of 600 at rest and
    // awake, one step. Its contacts rest inside the slop, so each one
    // penetrates in every substep, and before D-270 sent an event in each:
    // 2,400 events of 600 pairs.
    let mut world = settled_pile_of_600_massing(|_| 1.0);
    world.resource_mut::<PhysicsConfig>().sleep_threshold = 0.0;
    for _ in 0..30 {
        physics_step(&mut world);
        drain_events(&mut world);
    }
    physics_step(&mut world);
    let (events, pairs) = events_and_pairs(&drain_events(&mut world));
    println!(
        "event probe: {events} events of {pairs} pairs in one step, {:.2} a pair",
        events as f64 / pairs.max(1) as f64
    );
    assert!(pairs >= 500, "the pile rests on {pairs} pairs");
    assert_eq!(events, pairs, "a pair sends one event a step");
}

/// Buffers gathered from `world` for substeps run by hand, as one step's:
/// the frame's first pair build still to come.
fn buffers_for_one_step(world: &World) -> PhysicsBuffers {
    let mut buffers = PhysicsBuffers::default();
    gather_proxies(
        world,
        &mut buffers.proxies,
        &mut buffers.layers,
        &mut buffers.sensors,
        &mut buffers.tile_ids,
        &mut buffers.tiles,
        &mut buffers.extra,
    );
    buffers.bodies = buffers.proxies.len() - buffers.tiles.len();
    buffers.island_parent = (0..buffers.proxies.len() as u32).collect();
    buffers.pairs_invalidated = true;
    buffers.static_grid.begin_frame();
    buffers
}

#[test]
fn a_pair_whose_contact_leaves_and_returns_sends_one_event_a_step() {
    // D-270: a ball overlapping a partner sends their event in the substep
    // its contact first penetrates, and no other in the step: not while the
    // contact stays, not when it leaves and returns, and not after the
    // pair leaves the list at a rebuild or at the ball's repair and comes
    // back. The partner is a static circle, which the record finds by its
    // proxies, and then a dynamic one, which it finds by its place in the
    // list. A new step sends again.
    let config = PhysicsConfig {
        gravity: Vec2::ZERO,
        ..PhysicsConfig::default()
    };
    let (sub_dt, dt) = (1.0 / 240.0, 1.0 / 60.0);
    for dynamic_partner in [false, true] {
        let mut world = seed_world();
        let ball = spawn_ball(&mut world, Vec2::ZERO);
        let partner = if dynamic_partner {
            spawn_ball(&mut world, Vec2::new(18.0, 0.0))
        } else {
            spawn_static(&mut world, Collider::circle(10.0), Vec2::new(18.0, 0.0))
        };
        // Four more awake bodies far off, so that one tripped ball is a
        // repair's and no rebuild's.
        for index in 0..4 {
            spawn_ball(&mut world, Vec2::new(500.0 + 40.0 * index as f32, 300.0));
        }
        let mut buffers = buffers_for_one_step(&world);
        let index_of = |buffers: &PhysicsBuffers, entity| {
            buffers
                .proxies
                .iter()
                .position(|proxy| proxy.entity == Some(entity))
                .unwrap()
        };
        let (ball, partner) = (index_of(&buffers, ball), index_of(&buffers, partner));
        // Put the pair where it overlaps by 2 px, or far apart, at rest.
        let place = |buffers: &mut PhysicsBuffers, apart: bool| {
            let x = if apart { -60.0 } else { 0.0 };
            for (index, at) in [(ball, Vec2::new(x, 0.0)), (partner, Vec2::new(18.0, 0.0))] {
                buffers.proxies[index].center = at;
                buffers.proxies[index].velocity = Vec2::ZERO;
            }
        };
        let step = |buffers: &mut PhysicsBuffers| {
            substep(&config, sub_dt, dt, buffers, false);
            buffers.events.len()
        };

        assert_eq!(step(&mut buffers), 1, "the first penetrating substep");
        place(&mut buffers, false);
        assert_eq!(step(&mut buffers), 1, "the contact stays");
        place(&mut buffers, true);
        assert_eq!(step(&mut buffers), 1);
        assert!(buffers.contacts.is_empty(), "the contact left");
        place(&mut buffers, false);
        assert_eq!(step(&mut buffers), 1, "the contact returned");

        // A rebuild: the pair leaves the list and comes back.
        let builds = buffers.pair_builds;
        place(&mut buffers, false);
        buffers.pairs_invalidated = true;
        assert_eq!(step(&mut buffers), 1, "after a rebuild");
        assert_eq!(buffers.pair_builds, builds + 1);

        // A repair: the ball outruns its budget along the partner's side.
        let repairs = buffers.pair_repairs;
        place(&mut buffers, false);
        buffers.proxies[ball].velocity = Vec2::new(0.0, 2_400.0);
        assert_eq!(step(&mut buffers), 1, "after the ball's repair");
        assert_eq!(buffers.pair_repairs, repairs + 1);
        assert_eq!(buffers.pair_builds, builds + 1);

        // The next step's first penetrating substep sends again.
        buffers.extra.sent.begin_step(buffers.proxies.len());
        place(&mut buffers, false);
        assert_eq!(step(&mut buffers), 2, "a new step");
        assert_eq!(step(&mut buffers), 2);
    }
}

#[test]
fn a_pair_the_safety_net_clamps_and_the_pair_loop_meets_sends_one_event_a_step() {
    // D-270: the safety net's clamp and the pair loop send the same pair's
    // event, whichever comes first in the step, once. A ball and a static
    // wall: the net clamps the ball's move through the wall and the loop
    // then finds the two overlapping, and the other way round.
    let config = PhysicsConfig {
        gravity: Vec2::ZERO,
        ..PhysicsConfig::default()
    };
    let (sub_dt, dt) = (1.0 / 240.0, 1.0 / 60.0);
    for net_first in [true, false] {
        let mut world = seed_world();
        spawn_static(
            &mut world,
            Collider::aabb(Vec2::new(2.0, 50.0)),
            Vec2::new(50.0, 0.0),
        );
        spawn_ball(&mut world, Vec2::ZERO);
        let mut buffers = buffers_for_one_step(&world);
        build_pairs(&config, sub_dt, dt, &mut buffers);
        let ball = buffers.proxies.iter().position(|p| p.is_dynamic).unwrap();
        // The ball's move from the origin through the wall, for the net.
        let clamp = |buffers: &mut PhysicsBuffers| {
            let proxy = &mut buffers.proxies[ball];
            proxy.prev_center = Vec2::ZERO;
            proxy.center = Vec2::new(100.0, 0.0);
            proxy.velocity = Vec2::new(6_000.0, 0.0);
            let PhysicsBuffers {
                proxies,
                bodies,
                layers,
                grid,
                static_grid,
                candidates,
                events,
                tiles,
                extra,
                ..
            } = buffers;
            speculative_pass(
                &config,
                proxies,
                *bodies,
                layers,
                grid,
                static_grid,
                candidates,
                events,
                &mut extra.sent.found,
                tiles,
                None,
            );
            events.len()
        };
        // The ball at rest 1 px into the wall's near face, for the loop.
        let overlap = |buffers: &mut PhysicsBuffers| {
            let proxy = &mut buffers.proxies[ball];
            proxy.center = Vec2::new(39.0, 0.0);
            proxy.prev_center = proxy.center;
            proxy.velocity = Vec2::ZERO;
            buffers.pairs_invalidated = true;
            substep(&config, sub_dt, dt, buffers, false);
            buffers.events.len()
        };
        if net_first {
            assert_eq!(clamp(&mut buffers), 1, "the clamp sends");
            assert_eq!(overlap(&mut buffers), 1, "the loop meets a pair that sent");
            assert_eq!(clamp(&mut buffers), 1, "a second clamp");
        } else {
            assert_eq!(overlap(&mut buffers), 1, "the loop sends");
            assert_eq!(clamp(&mut buffers), 1, "the net clamps a pair that sent");
            assert_eq!(overlap(&mut buffers), 1);
        }
        buffers.extra.sent.begin_step(buffers.proxies.len());
        assert_eq!(clamp(&mut buffers), 2, "a new step's clamp");
        assert_eq!(overlap(&mut buffers), 2);
    }
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "release-scale step test; run with --release"
)]
fn a_blasted_pile_of_12_000_prints_the_frame_starts_that_could_keep_their_pairs() {
    // The gate of the pair list kept across frames: the `blast` row's pile,
    // 12,000 balls on its lattice in a bin, asleep, then a blast every 20
    // frames. A shadow of each body's budget carries its travel from frame
    // to frame as a kept list would: a frame start keeps the list when at
    // most one awake body in four has outrun its budget, as the repair's
    // rule has it, and those bodies alone take a fresh one.
    const BODIES: usize = 12_000;
    const COLUMNS: usize = 98;
    const PITCH: f32 = 15.5;
    let mut world = seed_world();
    {
        let config = world.resource_mut::<PhysicsConfig>();
        config.gravity = Vec2::new(0.0, 3_600.0);
        config.broadphase_cell_size = 64.0;
    }
    let (width, height) = (1_536.0, 2_272.0);
    for (at, half) in [
        (
            Vec2::new(width * 0.5, height + 200.0),
            Vec2::new(width, 200.0),
        ),
        (Vec2::new(width * 0.5, -200.0), Vec2::new(width, 200.0)),
        (Vec2::new(-200.0, height * 0.5), Vec2::new(200.0, height)),
        (
            Vec2::new(width + 200.0, height * 0.5),
            Vec2::new(200.0, height),
        ),
    ] {
        spawn_static(&mut world, Collider::aabb(half), at);
    }
    let mut rng = crate::Pcg32::seeded(0xB1A5_7000);
    let balls: Vec<Entity> = (0..BODIES)
        .map(|index| {
            let (column, row) = (index % COLUMNS, index / COLUMNS);
            let shift = if row % 2 == 1 { 0.5 * PITCH } else { 0.0 };
            let at = Vec2::new(
                0.5 + 7.5 + shift + column as f32 * PITCH,
                height - 0.5 - 7.5 - row as f32 * PITCH * 0.866_025_4,
            ) + Vec2::new(rng.next_range(-0.2, 0.2), rng.next_range(-0.2, 0.2));
            spawn_body(
                &mut world,
                RigidBody::dynamic().with_restitution(0.85),
                Collider::circle(7.5),
                at,
                Vec2::ZERO,
            )
        })
        .collect();
    for _ in 0..480 {
        physics_step(&mut world);
        drain_events(&mut world);
    }
    let config = *world.resource::<PhysicsConfig>();
    let sub_dt = 1.0 / 60.0 / config.substeps as f32;
    let slack = 2.0 * config.linear_slop;
    // Each ball's proxy, and its carried budget: radius and travel.
    let proxy_of: Vec<usize> = {
        let buffers = world.resource::<PhysicsBuffers>();
        balls
            .iter()
            .map(|&ball| {
                buffers
                    .proxies
                    .iter()
                    .position(|proxy| proxy.entity == Some(ball))
                    .unwrap()
            })
            .collect()
    };
    let mut carried = vec![(0.0_f32, f32::INFINITY); BODIES];
    let mut blast_rng = crate::Pcg32::seeded(7);
    let (mut steady, mut steady_kept, mut all_kept, mut frames) = (0, 0, 0, 0);
    // The row's window: 300 frames, a blast every 20.
    for frame in 0..300 {
        if frame % 20 == 0 {
            let x = blast_rng.next_range(300.0, width - 300.0);
            let top = balls
                .iter()
                .map(|&ball| world.get::<Position>(ball).unwrap().0)
                .filter(|at| (at.x - x).abs() <= 15.0)
                .map(|at| at.y)
                .fold(f32::INFINITY, f32::min);
            apply_radial_impulse(
                &mut world,
                Vec2::new(x, top),
                288.0,
                2_500.0,
                &crate::physics::SpatialFilter::new(),
            );
        }
        // The frame's start: who is awake, and who has outrun its budget.
        let (mut awake, mut tripped) = (0, Vec::new());
        {
            let buffers = world.resource::<PhysicsBuffers>();
            for (index, &ball) in balls.iter().enumerate() {
                let asleep = buffers
                    .sleep
                    .get(entity_key(ball))
                    .is_some_and(|entry| entry.sleeping);
                if asleep {
                    continue;
                }
                awake += 1;
                let speed = world.get::<Velocity>(ball).unwrap().0.length();
                let (radius, travel) = carried[index];
                if travel + speed * sub_dt + slack > radius {
                    tripped.push(index);
                }
            }
        }
        let kept = awake > 0 && tripped.len() * 4 <= awake;
        physics_step(&mut world);
        drain_events(&mut world);
        let buffers = world.resource::<PhysicsBuffers>();
        if kept {
            for (index, &proxy) in proxy_of.iter().enumerate() {
                carried[index].1 += buffers.pair_budgets[proxy].travel;
            }
            for index in tripped {
                let budget = buffers.pair_budgets[proxy_of[index]];
                carried[index] = (budget.radius, budget.travel);
            }
        } else {
            for (index, &proxy) in proxy_of.iter().enumerate() {
                let budget = buffers.pair_budgets[proxy];
                carried[index] = (budget.radius, budget.travel);
            }
        }
        frames += 1;
        all_kept += usize::from(kept);
        // The eight frames before each blast, the row's steady ones.
        if frame >= 20 && frame % 20 >= 12 {
            steady += 1;
            steady_kept += usize::from(kept);
        }
    }
    println!(
        "pair list probe: {steady_kept} of {steady} steady frame starts keep the list, \
         {all_kept} of {frames} in all"
    );
    assert!(steady > 0);
}

#[test]
fn a_tile_cut_under_a_sleeping_pile_prints_the_supports_sorted() {
    // The probe of the support record's comparison (D-254): a pile asleep
    // on a floor of 600 tiles, and one tile cut a frame far from it. A cut
    // shifts every later tile's place; the record once sorted every
    // support to compare them (1,199 at the first cut, then 598, 597, ...)
    // and now sorts the stretch between the entries that stayed, the cut
    // tile alone.
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    const W: u32 = 300;
    world.resource_mut::<TilemapRegistry>().insert(
        "floor".into(),
        TilemapData {
            tile_width: 16,
            tile_height: 16,
            width: W,
            height: 2,
            tileset: vec!["solid".into()],
            object_layers: Vec::new(),
            terrain: TerrainProps::default(),
            layers: vec![TilemapLayer {
                name: "collision".into(),
                kind: LayerKind::Collision,
                tiles: vec![0; (W * 2) as usize],
            }],
        },
    );
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("floor", Vec2::new(0.0, 200.0)));
    let pile: Vec<Entity> = (0..12)
        .map(|index| {
            let at = Vec2::new(
                40.0 + 21.0 * (index % 6) as f32,
                189.0 - 21.0 * (index / 6) as f32,
            );
            spawn_ball(&mut world, at)
        })
        .collect();
    settle_to_sleep(&mut world, &pile);
    let supports = world.resource::<PhysicsBuffers>().sleep.supports();
    assert_eq!(supports, 600, "one support a tile");

    let mut sorted = Vec::new();
    for frame in 0..8 {
        let before = world.resource::<PhysicsBuffers>().sleep.sorted;
        assert!(world.resource_mut::<TilemapRegistry>().set_tile(
            "floor",
            0,
            200 + frame,
            0,
            EMPTY_TILE
        ));
        physics_step(&mut world);
        drain_events(&mut world);
        let buffers = world.resource::<PhysicsBuffers>();
        sorted.push(buffers.sleep.sorted - before);
        assert_eq!(buffers.sleep.supports(), 599 - frame as usize);
        assert!(
            pile.iter().all(|&ball| buffers.is_sleeping(ball)),
            "a far cut woke the pile at frame {frame}"
        );
    }
    println!("support probe: {supports} supports, sorted a frame {sorted:?}");
    assert!(sorted.iter().all(|&count| count == 1), "{sorted:?}");
}

#[test]
fn supports_that_go_and_come_wake_the_sleepers_beside_them_alone() {
    // The comparison's stretches, held to its outcome: tiles cut and put
    // back at both ends of a floor and under a pile asleep on it. A change
    // far from the pile leaves it asleep, whatever else changed that
    // frame; one under it wakes it.
    let mut world = seed_world();
    world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 900.0);
    const W: u32 = 60;
    world.resource_mut::<TilemapRegistry>().insert(
        "floor".into(),
        TilemapData {
            tile_width: 16,
            tile_height: 16,
            width: W,
            height: 2,
            tileset: vec!["solid".into()],
            object_layers: Vec::new(),
            terrain: TerrainProps::default(),
            layers: vec![TilemapLayer {
                name: "collision".into(),
                kind: LayerKind::Collision,
                tiles: vec![0; (W * 2) as usize],
            }],
        },
    );
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("floor", Vec2::new(0.0, 200.0)));
    // The pile rests on columns 28 to 31.
    let pile: Vec<Entity> = (0..3)
        .map(|index| spawn_ball(&mut world, Vec2::new(460.0 + 21.0 * index as f32, 189.0)))
        .collect();
    let asleep = |world: &World| {
        let buffers = world.resource::<PhysicsBuffers>();
        pile.iter().all(|&ball| buffers.is_sleeping(ball))
    };
    let edit = |world: &mut World, cells: &[(u32, u32, bool)]| {
        for &(col, row, solid) in cells {
            let tile = if solid { 0 } else { EMPTY_TILE };
            world
                .resource_mut::<TilemapRegistry>()
                .set_tile("floor", 0, col, row, tile);
        }
        physics_step(world);
        drain_events(world);
    };
    settle_to_sleep(&mut world, &pile);

    // Far cuts at both ends in one frame, then one put back while another
    // goes: the stretch between them holds every support, the pile's too.
    edit(&mut world, &[(1, 0, false), (58, 1, false)]);
    assert!(asleep(&world), "cuts at both ends woke the pile");
    edit(&mut world, &[(1, 0, true), (57, 0, false)]);
    assert!(asleep(&world), "a tile put back and one cut woke the pile");
    edit(&mut world, &[]);
    assert!(asleep(&world));

    // A cut under the pile wakes it, among far ones.
    edit(&mut world, &[(2, 1, false), (29, 0, false), (55, 1, false)]);
    assert!(!asleep(&world), "a cut under the pile left it asleep");
}

// The sensor pass's paths (phase 7's C1): its pairs compared in visit order,
// an unchanged pass kept whole and its candidates read by bit, against the
// pass as it stood (`SensorPath::Search`).

/// splitmix64 over `stream`.
fn splitmix(stream: &mut u64) -> u64 {
    *stream = stream.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *stream;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// A draw of `stream` in `[0, 1)`.
fn unit_draw(stream: &mut u64) -> f32 {
    (splitmix(stream) >> 40) as f32 / (1_u64 << 24) as f32
}

/// A seeded scene for the sensor pass: a pit of tiles under gravity, resting
/// sensors (one over everything, two whose boxes overlap), a moving and a
/// swept one for the run's first and last thirds, a static box, a kinematic
/// one that crosses them, and bodies that spawn, land, sleep, teleport and
/// despawn while tiles are written under the sensors.
struct SensorScene {
    world: World,
    stream: u64,
    /// The pit's cells, as the registry holds them.
    tiles: Vec<i32>,
    /// The dynamic bodies alive.
    bodies: Vec<Entity>,
    kinematic: Entity,
    mover: Option<Entity>,
    sweeper: Option<Entity>,
    guest: Option<Entity>,
    steps: u32,
    /// How many times rarer than one in 6, 8 and 10 steps a body spawns,
    /// despawns and teleports: 1, or more for a pile that sleeps.
    calm: u64,
}

/// What a step's sensor pass sent and kept, and where the bodies are.
#[derive(Debug, PartialEq)]
struct SensorOutputs {
    entered: Vec<SensorEntered>,
    exited: Vec<SensorExited>,
    pairs: Vec<u128>,
    cells: TilePairs,
    tiles: Vec<(Option<SensorKey>, TilePairs)>,
    positions: Vec<[u32; 2]>,
}

/// Tile pairs with their cells, as the sensor pass keeps them.
type TilePairs = Vec<(u128, TileHit)>;

impl SensorScene {
    const COLS: u32 = 24;
    const ROWS: u32 = 10;

    fn new(path: SensorPath, seed: u64) -> Self {
        let mut world = seed_world();
        world.resource_mut::<PhysicsConfig>().gravity = Vec2::new(0.0, 600.0);
        let mut buffers = PhysicsBuffers::default();
        buffers.extra.sensor_path = path;
        world.insert_resource(buffers);
        // 16 px tiles: a floor two rows deep and a wall down each side.
        let tiles: Vec<i32> = (0..Self::COLS * Self::ROWS)
            .map(|at| {
                let (col, row) = (at % Self::COLS, at / Self::COLS);
                if row >= Self::ROWS - 2 || col == 0 || col == Self::COLS - 1 {
                    0
                } else {
                    EMPTY_TILE
                }
            })
            .collect();
        spawn_map(
            &mut world,
            "pit",
            Vec2::ZERO,
            Self::COLS,
            vec![tiles.clone()],
        );
        spawn_sensor(
            &mut world,
            Collider::aabb(Vec2::new(300.0, 200.0)),
            Vec2::new(192.0, 80.0),
            Vec2::ZERO,
        );
        spawn_sensor(
            &mut world,
            Collider::aabb(Vec2::new(40.0, 30.0)),
            Vec2::new(100.0, 100.0),
            Vec2::ZERO,
        );
        spawn_sensor(
            &mut world,
            Collider::circle(36.0),
            Vec2::new(130.0, 96.0),
            Vec2::ZERO,
        );
        spawn_static(
            &mut world,
            Collider::aabb(Vec2::splat(6.0)),
            Vec2::new(96.0, 120.0),
        );
        let kinematic = spawn_kinematic(
            &mut world,
            Collider::aabb(Vec2::new(10.0, 4.0)),
            Vec2::new(200.0, 70.0),
            Vec2::new(60.0, 0.0),
        );
        let mut scene = Self {
            world,
            stream: seed,
            tiles,
            bodies: Vec::new(),
            kinematic,
            mover: None,
            sweeper: None,
            guest: None,
            steps: 0,
            calm: 1,
        };
        scene.spawn_movers();
        for _ in 0..40 {
            scene.spawn_body();
        }
        scene
    }

    fn draw(&mut self) -> u64 {
        splitmix(&mut self.stream)
    }

    /// A draw in `[0, 1)`.
    fn unit(&mut self) -> f32 {
        unit_draw(&mut self.stream)
    }

    fn spawn_body(&mut self) {
        let at = Vec2::new(30.0 + 320.0 * self.unit(), 10.0 + 50.0 * self.unit());
        let collider = if self.draw().is_multiple_of(2) {
            Collider::circle(5.0)
        } else {
            Collider::aabb(Vec2::splat(5.0))
        };
        let body = spawn_body(
            &mut self.world,
            RigidBody::dynamic(),
            collider,
            at,
            Vec2::ZERO,
        );
        self.bodies.push(body);
    }

    /// The moving sensor and the swept one, which runs just over the floor.
    fn spawn_movers(&mut self) {
        self.mover = Some(spawn_sensor(
            &mut self.world,
            Collider::aabb(Vec2::splat(20.0)),
            Vec2::new(60.0, 110.0),
            Vec2::new(45.0, 0.0),
        ));
        self.sweeper = Some(spawn_body(
            &mut self.world,
            RigidBody::sensor().with_swept(),
            Collider::circle(6.0),
            Vec2::new(30.0, 118.0),
            Vec2::new(900.0, 0.0),
        ));
    }

    /// One step's changes, then the step.
    fn step(&mut self) {
        let step = self.steps;
        self.steps += 1;
        if self.draw().is_multiple_of(6 * self.calm) && self.bodies.len() < 80 {
            self.spawn_body();
        }
        if self.draw().is_multiple_of(8 * self.calm) && !self.bodies.is_empty() {
            let at = (self.draw() % self.bodies.len() as u64) as usize;
            let body = self.bodies.swap_remove(at);
            self.world.despawn(body);
        }
        if self.draw().is_multiple_of(10 * self.calm) && !self.bodies.is_empty() {
            let at = (self.draw() % self.bodies.len() as u64) as usize;
            let to = Vec2::new(30.0 + 320.0 * self.unit(), 10.0 + 90.0 * self.unit());
            self.world.get_mut::<Position>(self.bodies[at]).unwrap().0 = to;
        }
        // A cell written every 25 steps, in the floor's top row or the three
        // above it: cleared when solid, filled when empty.
        if step % 25 == 24 {
            let col = 1 + (self.draw() % u64::from(Self::COLS - 2)) as u32;
            let row = 5 + (self.draw() % 4) as u32;
            let cell = &mut self.tiles[(row * Self::COLS + col) as usize];
            *cell = if *cell == EMPTY_TILE { 0 } else { EMPTY_TILE };
            let tile = *cell;
            assert!(
                self.world
                    .resource_mut::<TilemapRegistry>()
                    .set_tile("pit", 0, col, row, tile)
            );
        }
        // The moving sensor and the kinematic box turn back, and the swept
        // sensor starts over at the far wall.
        if step % 100 == 99
            && let Some(mover) = self.mover
        {
            let velocity = self.world.get_mut::<Velocity>(mover).unwrap();
            velocity.0.x = -velocity.0.x;
        }
        if step % 90 == 89 {
            let velocity = self.world.get_mut::<Velocity>(self.kinematic).unwrap();
            velocity.0.x = -velocity.0.x;
        }
        if let Some(sweeper) = self.sweeper {
            let position = self.world.get_mut::<Position>(sweeper).unwrap();
            if position.0.x > 350.0 {
                position.0.x = 30.0;
            }
        }
        // The moving and the swept sensor leave for the middle third, where
        // resting sensors alone leave passes with nothing new, and a guest
        // sensor joins for a while.
        match step {
            200 => {
                for sensor in [self.mover.take(), self.sweeper.take()] {
                    self.world.despawn(sensor.unwrap());
                }
            }
            260 => {
                self.guest = Some(spawn_sensor(
                    &mut self.world,
                    Collider::circle(30.0),
                    Vec2::new(250.0, 100.0),
                    Vec2::ZERO,
                ));
            }
            330 => {
                let guest = self.guest.take().unwrap();
                self.world.despawn(guest);
            }
            400 => self.spawn_movers(),
            _ => {}
        }
        physics_step(&mut self.world);
    }

    fn outputs(&mut self) -> SensorOutputs {
        drain_events(&mut self.world);
        let entered = drain_sensor_entries(&mut self.world);
        let exited = drain_sensor_exits(&mut self.world);
        let buffers = self.world.resource::<PhysicsBuffers>();
        SensorOutputs {
            entered,
            exited,
            pairs: buffers.sensor_pairs.clone(),
            cells: buffers.extra.sensor_cells.clone(),
            tiles: buffers
                .sensor_tiles
                .iter()
                .map(|entry| (entry.key, entry.pairs.clone()))
                .collect(),
            positions: self
                .bodies
                .iter()
                .map(|&body| {
                    self.world
                        .get::<Position>(body)
                        .unwrap()
                        .0
                        .to_array()
                        .map(f32::to_bits)
                })
                .collect(),
        }
    }
}

#[test]
fn the_sensor_pass_in_visit_order_sends_what_a_search_of_every_pair_does() {
    for seed in [3_u64, 14] {
        // Twin Worlds under one script: `old` on the pass as it stood, `new`
        // on the visit-order pass, and `broken`, whose pass takes a pair
        // that is not the cursor's as new without the search.
        let mut old = SensorScene::new(SensorPath::Search, seed);
        let mut new = SensorScene::new(SensorPath::InOrder, seed);
        let mut broken = SensorScene::new(SensorPath::TrustCursor, seed);
        let mut total = SensorStats::default();
        let (mut unchanged, mut entered, mut exited, mut asleep, mut wrong) = (0, 0, 0, 0, 0);
        for step in 0..600 {
            old.step();
            new.step();
            broken.step();
            let want = old.outputs();
            let got = new.outputs();
            assert_eq!(got, want, "seed {seed}, step {step}");
            entered += want.entered.len();
            exited += want.exited.len();
            let buffers = new.world.resource::<PhysicsBuffers>();
            let stats = buffers.extra.sensor_stats;
            unchanged += usize::from(stats.unchanged);
            total.in_turn += stats.in_turn;
            total.searched += stats.searched;
            total.caught_up += stats.caught_up;
            asleep += usize::from(buffers.sleeping_count() > 0);
            // The broken pass keeps the same pairs and sends other events.
            let other = broken.outputs();
            assert_eq!(other.pairs, want.pairs);
            assert_eq!(other.positions, want.positions);
            wrong += usize::from(other.entered != want.entered);
        }
        // The run held what the paths differ on: passes kept whole and
        // passes rebuilt, pairs at the cursor, pairs searched, the cursor
        // caught up after pairs left, sleepers, and the steps where trusting
        // the cursor sends an entry the search does not.
        let seen = format!(
            "seed {seed}: unchanged {unchanged}, {total:?}, entered {entered}, exited {exited}, \
             asleep {asleep}, wrong {wrong}"
        );
        assert!((40..560).contains(&unchanged), "{seen}");
        assert!(total.in_turn > 10_000, "{seen}");
        assert!(total.searched > 500, "{seen}");
        assert!(total.caught_up > 20, "{seen}");
        assert!(entered > 200 && exited > 200, "{seen}");
        assert!(asleep > 100, "{seen}");
        assert!(wrong > 20, "{seen}");
    }
}

// The query index's grid kept while its entries hold (phase 7's C1, K14),
// against an index staged whole at every refresh (`IndexPath::Restage`).

/// A round of seeded queries of `world`'s last step, each answer printed:
/// rays and shape casts with and without a predicate, overlaps and nearest
/// surfaces, over bodies and tiles, with the sensors and without the tiles
/// by turns; then an overlap and a ray at `mover`, a body that moves every
/// step.
fn query_answers(world: &World, stream: &mut u64, mover: Entity) -> Vec<String> {
    use crate::physics::query::{
        SpatialFilter, cast_ray, cast_ray_where, cast_shape, cast_shape_where, nearest, overlap,
    };
    let mut answers = Vec::new();
    let mut out = Vec::new();
    for round in 0..6 {
        let origin = Vec2::new(
            400.0 * unit_draw(stream) - 8.0,
            170.0 * unit_draw(stream) - 5.0,
        );
        let angle = std::f32::consts::TAU * unit_draw(stream);
        let direction = Vec2::new(angle.cos(), angle.sin());
        let reach = [6.0, 40.0, 150.0, 500.0][(splitmix(stream) % 4) as usize] * unit_draw(stream);
        let filter = match round % 3 {
            0 => SpatialFilter::new(),
            1 => SpatialFilter::new().with_sensors(true),
            _ => SpatialFilter::new().with_tiles(false),
        };
        let circle = Shape::Circle { radius: 4.0 };
        let wide = Shape::Aabb {
            half_extents: Vec2::new(12.0, 3.0),
        };
        answers.push(format!(
            "{:?}",
            cast_ray(world, origin, direction, reach, &filter)
        ));
        answers.push(format!(
            "{:?}",
            cast_ray_where(world, origin, direction, reach, &filter, |hit| {
                hit.entity.is_some()
            })
        ));
        answers.push(format!(
            "{:?}",
            cast_shape(world, circle, origin, direction, reach, &filter)
        ));
        answers.push(format!(
            "{:?}",
            cast_shape_where(world, wide, origin, direction, reach, &filter, |hit| {
                hit.distance > 1.0
            })
        ));
        overlap(world, wide, origin, &filter, &mut out);
        answers.push(format!("{out:?}"));
        overlap(
            world,
            Shape::Circle { radius: reach },
            origin,
            &filter,
            &mut out,
        );
        answers.push(format!("{out:?}"));
        answers.push(format!("{:?}", nearest(world, origin, reach, &filter)));
    }
    let at = world.get::<Position>(mover).unwrap().0;
    let all = SpatialFilter::new();
    overlap(world, Shape::Circle { radius: 3.0 }, at, &all, &mut out);
    answers.push(format!("{out:?}"));
    let above = at - Vec2::Y * 30.0;
    answers.push(format!("{:?}", cast_ray(world, above, Vec2::Y, 60.0, &all)));
    answers
}

#[test]
fn a_kept_query_grid_answers_as_one_staged_every_step() {
    use crate::physics::query::{IndexPath, SpatialIndex};
    for seed in [5_u64, 21] {
        // The sensor scene three times under one script and one stream of
        // queries: `whole` stages its grid at every refresh, as the index
        // did; `kept` keeps it while the boxes hold; `broken` keeps it and
        // leaves the moved proxies out of its gathers.
        // A calmer pit, so most of its bodies sleep, beside 120 static boxes
        // outside its walls: the boxes that hold from step to step.
        let scene = |path| {
            let mut scene = SensorScene::new(SensorPath::InOrder, seed);
            scene.calm = 8;
            for _ in 0..120 {
                let side = if scene.draw().is_multiple_of(2) {
                    400.0
                } else {
                    -90.0
                };
                let at = Vec2::new(side + 70.0 * scene.unit(), 150.0 * scene.unit());
                spawn_static(&mut scene.world, Collider::aabb(Vec2::splat(3.0)), at);
            }
            scene.world.insert_resource(SpatialIndex::with_path(path));
            scene
        };
        let mut whole = scene(IndexPath::Restage);
        let mut kept = scene(IndexPath::Kept);
        let mut broken = scene(IndexPath::Unmarked);
        let (mut found, mut wrong) = (0, 0);
        for step in 0..600_u32 {
            whole.step();
            kept.step();
            broken.step();
            assert_eq!(kept.outputs(), whole.outputs(), "seed {seed}, step {step}");
            broken.outputs();
            let mut stream = seed ^ (u64::from(step) << 20);
            let mover = whole.kinematic;
            let want = query_answers(&whole.world, &mut stream.clone(), mover);
            let got = query_answers(&kept.world, &mut stream.clone(), mover);
            assert_eq!(got, want, "seed {seed}, step {step}");
            found += want
                .iter()
                .filter(|answer| answer.starts_with("Some") || answer.contains("[Some"))
                .count();
            wrong += usize::from(query_answers(&broken.world, &mut stream, mover) != want);
        }
        // The kept index staged its grid whole some steps and kept it with
        // moved proxies listed in others, the queries found bodies, and the
        // index that leaves moved proxies unlisted answered wrongly.
        let (builds, kept_refreshes, moved) = SpatialIndex::grid_counts(&kept.world);
        let seen = format!(
            "seed {seed}: staged {builds}, kept {kept_refreshes} with {moved} moved, found \
             {found}, wrong {wrong}"
        );
        assert_eq!(
            SpatialIndex::grid_counts(&whole.world),
            (600, 0, 0),
            "{seen}"
        );
        assert_eq!(builds + kept_refreshes, 600, "{seen}");
        assert!(builds > 20 && kept_refreshes > 100, "{seen}");
        assert!(moved > 200, "{seen}");
        assert!(found > 5_000, "{seen}");
        assert!(wrong > 30, "{seen}");
    }
}
