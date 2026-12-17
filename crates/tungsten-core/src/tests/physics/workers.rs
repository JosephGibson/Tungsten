//! The step's forked stages against its serial step, in lockstep (`D-298`):
//! every participant count must step to the serial step's bodies, sleep
//! states, events and pair list, bit for bit.

use super::*;
use crate::Pcg32;
use crate::assets::tilemap::TerrainProps;
use crate::assets::{
    EMPTY_TILE, LayerKind, TileProps, TilemapData, TilemapInstance, TilemapLayer, TilemapRegistry,
};
use crate::ecs::{Entity, EventQueue, World};
use crate::physics::broadphase::{ProxyId, SpatialGrid};
use crate::physics::step::{PhysicsBuffers, apply_radial_impulse, physics_step, wake};
use crate::physics::{
    Aabb, Collider, CollisionEvent, ContactBegan, ContactEnded, PhysicsConfig, PhysicsWorkers,
    Position, RigidBody, SensorEntered, SensorExited, SpatialFilter, Spin, Velocity,
};
use crate::time::Time;
use glam::Vec2;

/// The participant counts every lockstep runs beside the serial step.
const COUNTS: [usize; 5] = [2, 3, 4, 6, 12];

/// The spins every lockstep runs each count at: parked workers, and workers
/// that spin for their step's next fork (`D-300`).
const SPINS: [Duration; 2] = [Duration::ZERO, Duration::from_millis(1)];

fn seed_world(gravity: f32) -> World {
    let mut world = World::new();
    let mut time = Time::new();
    time.advance_frame(1.0 / 60.0);
    world.insert_resource(time);
    world.insert_resource(EventQueue::<CollisionEvent>::new());
    world.insert_resource(EventQueue::<SensorEntered>::new());
    world.insert_resource(EventQueue::<SensorExited>::new());
    world.insert_resource(PhysicsConfig {
        gravity: Vec2::new(0.0, gravity),
        ..PhysicsConfig::default()
    });
    world.insert_resource(TilemapRegistry::new());
    world.insert_resource(PhysicsBuffers::default());
    world
}

/// What a lockstep compares after a step: each body's position and velocity
/// bits and its sleep state, then the step's events as they print and the
/// bodies its kinematic movers kept awake, in the order the pair loops kept
/// them.
fn state(world: &World, bodies: &[Entity]) -> (Vec<[u32; 5]>, Vec<String>) {
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    let rows = bodies
        .iter()
        .map(|&entity| {
            let position = world.get::<Position>(entity).map_or(Vec2::NAN, |p| p.0);
            let velocity = world.get::<Velocity>(entity).map_or(Vec2::NAN, |v| v.0);
            [
                position.x.to_bits(),
                position.y.to_bits(),
                velocity.x.to_bits(),
                velocity.y.to_bits(),
                u32::from(buffers.is_sleeping(entity)),
            ]
        })
        .collect();
    let mut events = Vec::new();
    let collisions = world.get_resource::<EventQueue<CollisionEvent>>().unwrap();
    events.extend(collisions.iter_current().map(|event| format!("{event:?}")));
    let entered = world.get_resource::<EventQueue<SensorEntered>>().unwrap();
    events.extend(entered.iter_current().map(|event| format!("{event:?}")));
    let exited = world.get_resource::<EventQueue<SensorExited>>().unwrap();
    events.extend(exited.iter_current().map(|event| format!("{event:?}")));
    // The contact record's, in a world that keeps it.
    if let Some(began) = world.get_resource::<EventQueue<ContactBegan>>() {
        events.extend(began.iter_current().map(|event| format!("{event:?}")));
    }
    if let Some(ended) = world.get_resource::<EventQueue<ContactEnded>>() {
        events.extend(ended.iter_current().map(|event| format!("{event:?}")));
    }
    events.push(format!("kept {:?}", buffers.kept));
    (rows, events)
}

/// The pair list after a step, as a forked build or repair laid it out,
/// which bodies do not show where a pair makes no contact: each column by
/// name, an entry a pair, its pair, sent flag and impulse and tangent bits.
fn pair_columns(world: &World) -> [(&'static str, Vec<u64>); 4] {
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    let bits = |values: &[f32]| {
        values
            .iter()
            .map(|value| u64::from(value.to_bits()))
            .collect()
    };
    [
        (
            "pairs",
            buffers
                .pairs
                .iter()
                .map(|&(a, b)| (u64::from(a) << 32) | u64::from(b))
                .collect(),
        ),
        (
            "sent flags",
            buffers
                .extra
                .sent
                .pairs
                .iter()
                .map(|&sent| u64::from(sent))
                .collect(),
        ),
        ("impulses", bits(&buffers.pair_impulses)),
        ("tangents", bits(&buffers.extra.pair_tangents)),
    ]
}

fn flush(world: &mut World) {
    world
        .get_resource_mut::<EventQueue<CollisionEvent>>()
        .unwrap()
        .flush();
    world
        .get_resource_mut::<EventQueue<SensorEntered>>()
        .unwrap()
        .flush();
    world
        .get_resource_mut::<EventQueue<SensorExited>>()
        .unwrap()
        .flush();
    if let Some(began) = world.get_resource_mut::<EventQueue<ContactBegan>>() {
        began.flush();
    }
    if let Some(ended) = world.get_resource_mut::<EventQueue<ContactEnded>>() {
        ended.flush();
    }
}

/// What a forced world's pool ran: its forks, and the arrival rounds and the
/// narrow phases among them; the narrow chunks the pair loop's own thread
/// computed and those it waited for; the wakes and keeps its byte decided;
/// the builds whose carry remap ran beside the walks; the repairs whose walks
/// forked, and those whose removal did; the forked removals with tangents
/// and the forked walks with carried tangents or an oversize proxy's pair;
/// the substeps whose unions a worker made (UNION-OFF), and the island reads
/// that made the unions listed before them; and the builds that kept the
/// tiles apart by their cells alone.
#[derive(Debug, Default, Clone, Copy)]
struct Forked {
    forks: usize,
    rounds: usize,
    narrow: usize,
    claims: usize,
    waits: usize,
    woken: usize,
    kept: usize,
    remaps: usize,
    repairs: usize,
    removals: usize,
    tangent_removals: usize,
    tangent_repairs: usize,
    oversize_repairs: usize,
    unions: usize,
    flushes: usize,
    apart_by_cells: usize,
}

/// Steps one serial world and one forced world a count of [`COUNTS`] and a
/// spin of [`SPINS`] side by side, each built by `build` and driven by `drive`
/// before every step, and compares them after every step. Returns what each
/// forced world's pool ran.
fn lockstep(
    name: &str,
    steps: usize,
    build: impl Fn(&mut World) -> Vec<Entity>,
    drive: impl Fn(&mut World, usize, &mut Vec<Entity>),
) -> Vec<Forked> {
    let forced = SPINS
        .into_iter()
        .flat_map(|spin| COUNTS.map(|count| (count, Some(spin))));
    let mut worlds: Vec<(usize, World, Vec<Entity>)> = std::iter::once((1, None))
        .chain(forced)
        .map(|(count, spin)| {
            let mut world = seed_world(900.0);
            if let Some(spin) = spin {
                world.insert_resource(PhysicsWorkers::forced(count).with_spin(spin));
            }
            let bodies = build(&mut world);
            (count, world, bodies)
        })
        .collect();
    for step in 0..steps {
        for (_, world, bodies) in &mut worlds {
            drive(world, step, bodies);
            physics_step(world);
        }
        let (rows, events) = state(&worlds[0].1, &worlds[0].2);
        let columns = pair_columns(&worlds[0].1);
        for (count, world, bodies) in &worlds[1..] {
            for ((column, got), (_, want)) in pair_columns(world).iter().zip(&columns) {
                if got != want {
                    let at = got
                        .iter()
                        .zip(want)
                        .position(|(got, want)| got != want)
                        .unwrap_or(got.len().min(want.len()));
                    panic!(
                        "{name}: {column} at step {step}, {count} participants: entry {at} of {} \
                         reads {:?}, the serial step's {:?} of {}",
                        got.len(),
                        got.get(at),
                        want.get(at),
                        want.len(),
                    );
                }
            }
            let (got_rows, got_events) = state(world, bodies);
            assert_eq!(
                got_rows.len(),
                rows.len(),
                "{name}: step {step}, {count} participants"
            );
            for (index, (got, want)) in got_rows.iter().zip(&rows).enumerate() {
                assert_eq!(
                    got, want,
                    "{name}: body {index} at step {step}, {count} participants"
                );
            }
            assert_eq!(
                got_events, events,
                "{name}: events at step {step}, {count} participants"
            );
        }
        for (_, world, _) in &mut worlds {
            flush(world);
        }
    }
    worlds[1..]
        .iter()
        .map(|(_, world, _)| {
            let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
            buffers
                .extra
                .fork
                .pool()
                .map_or(Forked::default(), |pool| Forked {
                    forks: pool.forks,
                    rounds: pool.arrival_forks,
                    narrow: pool.narrow_forks,
                    claims: pool.caller_claims,
                    waits: pool.caller_waits,
                    woken: pool.woken_by_byte,
                    kept: pool.kept_by_byte,
                    remaps: pool.remaps_overlapped,
                    repairs: pool.repair_forks,
                    removals: pool.removal_forks,
                    tangent_removals: pool.tangent_removals,
                    tangent_repairs: pool.tangent_repairs,
                    oversize_repairs: pool.oversize_repairs,
                    unions: pool.lends,
                    flushes: buffers.extra.unions_flushed,
                    apart_by_cells: buffers.grid.apart_by_cells,
                })
        })
        .collect()
}

fn spawn_body(
    world: &mut World,
    at: Vec2,
    velocity: Vec2,
    body: RigidBody,
    collider: Collider,
) -> Entity {
    let entity = world.spawn();
    world.insert(entity, Position(at));
    world.insert(entity, Velocity(velocity));
    world.insert(entity, body);
    world.insert(entity, collider);
    entity
}

/// A pit of solid tiles, `fill` rows deep under its floor, 40 cells wide.
fn spawn_pit(world: &mut World, fill: u32) {
    let (width, height) = (40u32, 20 + fill);
    let mut tiles = vec![-1i32; (width * height) as usize];
    for y in 0..height {
        for x in 0..width {
            if x == 0 || x == width - 1 || y >= 19 {
                tiles[(y * width + x) as usize] = 0;
            }
        }
    }
    world.get_resource_mut::<TilemapRegistry>().unwrap().insert(
        "pit".into(),
        TilemapData {
            tile_width: 16,
            tile_height: 16,
            width,
            height,
            tileset: vec!["solid".into()],
            object_layers: Vec::new(),
            terrain: TerrainProps::default(),
            layers: vec![TilemapLayer {
                name: "solid".into(),
                kind: LayerKind::Collision,
                tiles,
            }],
        },
    );
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("pit", Vec2::ZERO));
}

fn spawn_mixed(world: &mut World, rng: &mut Pcg32, count: usize) -> Vec<Entity> {
    (0..count)
        .map(|i| {
            let at = Vec2::new(
                30.0 + (i % 28) as f32 * 20.0 + rng.next_range(-3.0, 3.0),
                250.0 - (i / 28) as f32 * 18.0 + rng.next_range(-3.0, 3.0),
            );
            let velocity = rng.next_unit_vec2() * rng.next_range(0.0, 120.0);
            let body = RigidBody::dynamic().with_restitution(rng.next_range(0.0, 0.6));
            let collider = if i % 4 == 0 {
                Collider::aabb(Vec2::splat(5.0 + (i % 3) as f32))
            } else {
                Collider::circle(4.0 + (i % 5) as f32)
            };
            spawn_body(world, at, velocity, body, collider)
        })
        .collect()
}

#[test]
fn a_pile_in_a_tile_pit_steps_alike_at_every_count_split_merged_and_as_built() {
    for (name, fill, split) in [
        ("as built, tiles past the movers", 12, None),
        ("as built, movers past the tiles", 0, None),
        ("forced split", 0, Some(true)),
        ("forced merged", 12, Some(false)),
    ] {
        let forks = lockstep(
            name,
            90,
            |world| {
                world
                    .get_resource_mut::<PhysicsBuffers>()
                    .unwrap()
                    .grid
                    .force_split = split;
                spawn_pit(world, fill);
                spawn_mixed(world, &mut Pcg32::seeded(0xD298), 260)
            },
            |world, step, _| {
                if step == 60 {
                    apply_radial_impulse(
                        world,
                        Vec2::new(320.0, 280.0),
                        200.0,
                        9_000.0,
                        &SpatialFilter::default(),
                    );
                }
            },
        );
        // The blast knocks bodies into neighbours no contact admitted, so
        // the arrival pass lists them and its rounds fork too; the pile's
        // trips repair, and each repair's walks and removal fork.
        assert!(
            forks.iter().all(|f| {
                f.forks > f.rounds + f.narrow
                    && f.rounds > 0
                    && f.narrow > 0
                    && f.remaps > 0
                    && f.repairs > 0
                    && f.removals > 0
                    && f.unions > 0
            }),
            "{name}: {forks:?}"
        );
    }
}

/// The kinematic sweeper's speed: 2,500 px a step, past the 2,048 px of
/// 64 cells that makes a proxy oversize.
const SWEEP: f32 = 150_000.0;

#[test]
fn a_pile_whose_tiles_stay_apart_at_six_participants_steps_alike_at_every_count() {
    // 78 tiles over 312 cells beside 100 bodies: the serial step and four
    // participants or fewer stage the tiles with the bodies, six and twelve
    // keep them apart while they move (`keeps_tiles_apart`), and every
    // count steps as the serial step does.
    let forks = lockstep(
        "tiles apart by their cells",
        90,
        |world| {
            spawn_pit(world, 0);
            spawn_mixed(world, &mut Pcg32::seeded(0xA9A7), 100)
        },
        |world, step, _| {
            if step == 60 {
                apply_radial_impulse(
                    world,
                    Vec2::new(320.0, 280.0),
                    200.0,
                    9_000.0,
                    &SpatialFilter::default(),
                );
            }
        },
    );
    let counts = SPINS.into_iter().flat_map(|_| COUNTS);
    for (count, forked) in counts.zip(&forks) {
        assert_eq!(
            forked.apart_by_cells > 0,
            count >= 6,
            "{count} participants: {forked:?}"
        );
    }
}

#[test]
fn a_pile_with_friction_and_an_oversize_sweeper_steps_alike_at_every_count() {
    let forks = lockstep(
        "friction",
        90,
        |world| {
            spawn_pit(world, 12);
            let mut bodies = spawn_mixed(world, &mut Pcg32::seeded(0xF41C), 260);
            for &body in &bodies {
                world.get_mut::<RigidBody>(body).unwrap().friction = 0.6;
            }
            // High over the pit, its inflated box over every body in it.
            bodies.push(spawn_body(
                world,
                Vec2::new(0.0, -1_600.0),
                Vec2::new(SWEEP, 0.0),
                RigidBody::kinematic(),
                Collider::aabb(Vec2::new(20.0, 4.0)),
            ));
            bodies
        },
        |world, step, bodies| {
            // It turns back each step, so it stays over the pit.
            let sweeper = *bodies.last().unwrap();
            world.get_mut::<Velocity>(sweeper).unwrap().0.x =
                if step % 2 == 0 { SWEEP } else { -SWEEP };
            if step == 60 {
                apply_radial_impulse(
                    world,
                    Vec2::new(320.0, 280.0),
                    200.0,
                    9_000.0,
                    &SpatialFilter::default(),
                );
            }
        },
    );
    // The pile's trips repair with tangents to carry, and the walks of a
    // repair after the frame's first build meet the sweeper through the
    // oversize list (a later build's shorter time leaves it in the grid).
    assert!(
        forks.iter().all(|f| {
            f.repairs > 0
                && f.removals > 0
                && f.tangent_removals > 0
                && f.tangent_repairs > 0
                && f.oversize_repairs > 0
        }),
        "{forks:?}"
    );
}

/// A pit like [`spawn_pit`]'s, 12 rows deep under its floor, with a ledge of
/// one-way tiles across its middle at row 12, from column 4 to 35.
fn spawn_ledged_pit(world: &mut World) {
    let (width, height) = (40u32, 32u32);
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
    for y in 0..height {
        for x in 0..width {
            if x == 0 || x == width - 1 || y >= 19 {
                data.set_tile(layer, x, y, solid);
            } else if y == 12 && (4..36).contains(&x) {
                data.set_tile(layer, x, y, ledge);
            }
        }
    }
    world
        .get_resource_mut::<TilemapRegistry>()
        .unwrap()
        .insert("ledged".into(), data);
    let map = world.spawn();
    world.insert(map, TilemapInstance::new("ledged", Vec2::ZERO));
}

#[test]
fn one_way_ledges_spinners_a_contact_record_and_a_cut_tile_step_alike_at_every_count() {
    // CONSUME-1: the forked narrow phase's records carry the pair loop's
    // reads of each pair, the one-way decision and the seeds among them.
    // Bodies land on a one-way ledge, which holds them by their carried
    // impulses, and fall past its ends; a blast from below throws others up
    // through it. A third of the circles roll and spin with friction, the
    // contact record runs, and a ledge tile under the pile is cut at step 40,
    // so the next build seeds from the keyed maps.
    let forks = lockstep(
        "ledges",
        80,
        |world| {
            world.insert_resource(EventQueue::<ContactBegan>::new());
            world.insert_resource(EventQueue::<ContactEnded>::new());
            spawn_ledged_pit(world);
            let bodies = spawn_mixed(world, &mut Pcg32::seeded(0x0C0_5E1), 260);
            for (i, &body) in bodies.iter().enumerate() {
                if i % 4 != 0 && i % 3 == 0 {
                    let mut rigid = *world.get::<RigidBody>(body).unwrap();
                    rigid.friction = 0.5;
                    rigid.rolling = 0.2;
                    rigid.rolls = true;
                    world.insert(body, rigid);
                    world.insert(body, Spin::default());
                }
            }
            bodies
        },
        |world, step, _| {
            if step == 30 {
                apply_radial_impulse(
                    world,
                    Vec2::new(320.0, 330.0),
                    260.0,
                    14_000.0,
                    &SpatialFilter::default(),
                );
            }
            if step == 40 {
                assert!(
                    world
                        .get_resource_mut::<TilemapRegistry>()
                        .unwrap()
                        .set_tile("ledged", 0, 20, 12, EMPTY_TILE)
                );
            }
        },
    );
    assert!(forks.iter().all(|f| f.narrow > 0), "{forks:?}");
}

/// The same scene on one forced world: its one-way ledge leaves contacts out
/// and holds others, its record and spins run, and the cut tile keys a build.
#[test]
fn the_ledged_scene_reaches_its_one_way_keyed_and_spinning_paths() {
    let mut world = seed_world(900.0);
    world.insert_resource(PhysicsWorkers::forced(3));
    world.insert_resource(EventQueue::<ContactBegan>::new());
    spawn_ledged_pit(&mut world);
    let bodies = spawn_mixed(&mut world, &mut Pcg32::seeded(0x0C0_5E1), 260);
    for (i, &body) in bodies.iter().enumerate() {
        if i % 4 != 0 && i % 3 == 0 {
            let mut rigid = *world.get::<RigidBody>(body).unwrap();
            rigid.friction = 0.5;
            rigid.rolling = 0.2;
            rigid.rolls = true;
            world.insert(body, rigid);
            world.insert(body, Spin::default());
        }
    }
    let (mut ledge_contacts, mut ledge_pairs, mut spins, mut keyed_before) = (0, 0, 0, 0);
    for step in 0..44 {
        if step == 40 {
            keyed_before = world
                .get_resource::<PhysicsBuffers>()
                .unwrap()
                .extra
                .carry
                .rekeyed;
            assert!(
                world
                    .get_resource_mut::<TilemapRegistry>()
                    .unwrap()
                    .set_tile("ledged", 0, 20, 12, EMPTY_TILE)
            );
        }
        physics_step(&mut world);
        flush(&mut world);
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        let ledge = |index: u32| {
            let proxy = &buffers.proxies[index as usize];
            proxy.face_mask & crate::physics::collision::FACE_ONE_WAY != 0
        };
        ledge_pairs += buffers.pairs.iter().filter(|&&(_, b)| ledge(b)).count();
        ledge_contacts += buffers.contacts.iter().filter(|c| ledge(c.b)).count();
        spins += usize::from(!buffers.extra.spins.is_empty());
    }
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    let forks = buffers
        .extra
        .fork
        .pool()
        .map_or(0, |pool| pool.narrow_forks);
    assert!(
        forks > 0
            && ledge_contacts > 0
            && ledge_pairs > ledge_contacts
            && spins > 0
            && buffers.extra.record_on
            && buffers.extra.carry.rekeyed > keyed_before,
        "narrow forks {forks}, ledge pairs {ledge_pairs}, ledge contacts {ledge_contacts}, \
         spinning steps {spins}, record {}, keyed builds {} after {keyed_before}",
        buffers.extra.record_on,
        buffers.extra.carry.rekeyed
    );
}

#[test]
fn bullets_sleepers_spawns_and_despawns_step_alike_at_every_count() {
    for seed in 0..4u64 {
        let forks = lockstep(
            &format!("seed {seed}"),
            70,
            |world| {
                let config = world.get_resource_mut::<PhysicsConfig>().unwrap();
                config.substeps = [1, 2, 4, 8][seed as usize % 4];
                config.broadphase_cell_size = [8.0, 16.0, 32.0, 64.0][seed as usize % 4];
                let floor = world.spawn();
                world.insert(floor, Position(Vec2::new(-400.0, 300.0)));
                world.insert(floor, RigidBody::r#static());
                world.insert(
                    floor,
                    Collider::aabb(Vec2::new(900.0, 20.0)).with_offset(Vec2::new(900.0, 20.0)),
                );
                let mut rng = Pcg32::seeded(0x00B0_11E7 + seed);
                let mut bodies = spawn_mixed(world, &mut rng, 120);
                // A bullet of up to 15,000 px/s, many cells a step.
                bodies.push(spawn_body(
                    world,
                    Vec2::new(-300.0, 240.0),
                    Vec2::new(rng.next_range(2_400.0, 15_000.0), 0.0),
                    RigidBody::dynamic().with_restitution(0.8),
                    Collider::circle(4.0),
                ));
                bodies
            },
            |world, step, bodies| match step {
                // The pile sleeps in places by now; wake one, shove one,
                // take one away and bring new ones in.
                40 => wake(world, bodies[3]),
                46 => world.get_mut::<Velocity>(bodies[17]).unwrap().0 = Vec2::new(0.0, -260.0),
                50 => {
                    let gone = bodies.remove(5);
                    world.despawn(gone);
                }
                54 => {
                    let mut rng = Pcg32::seeded(0x5EED + seed);
                    for i in 0..12 {
                        bodies.push(spawn_body(
                            world,
                            Vec2::new(60.0 + i as f32 * 30.0, 40.0),
                            rng.next_unit_vec2() * 300.0,
                            RigidBody::dynamic(),
                            Collider::circle(6.0),
                        ));
                    }
                }
                _ => {}
            },
        );
        // Seed 0 never repairs: each of its refreshes rebuilds. The others'
        // trips and wakes repair, and each repair's walks and removal fork.
        assert!(
            forks.iter().all(|f| {
                f.forks > f.rounds + f.narrow
                    && f.rounds > 0
                    && f.narrow > 0
                    && f.remaps > 0
                    && (seed == 0 || f.repairs > 0 && f.removals > 0)
            }),
            "seed {seed}: {forks:?}"
        );
    }
}

#[test]
fn layers_sensors_and_a_kinematic_mover_step_alike_at_every_count() {
    let forks = lockstep(
        "layers",
        80,
        |world| {
            spawn_pit(world, 0);
            let mut rng = Pcg32::seeded(0x0001_A7E5);
            let mut bodies = Vec::new();
            for i in 0..160 {
                // Two layers that meet themselves and the tiles' layer 1,
                // never each other.
                let (layers, mask) = if i % 2 == 0 {
                    (0b010, 0b011)
                } else {
                    (0b100, 0b101)
                };
                bodies.push(spawn_body(
                    world,
                    Vec2::new(
                        40.0 + (i % 20) as f32 * 27.0 + rng.next_range(-2.0, 2.0),
                        260.0 - (i / 20) as f32 * 16.0,
                    ),
                    rng.next_unit_vec2() * 60.0,
                    RigidBody::dynamic().with_layers(layers).with_mask(mask),
                    Collider::circle(6.0),
                ));
            }
            bodies.push(spawn_body(
                world,
                Vec2::new(200.0, 200.0),
                Vec2::ZERO,
                RigidBody::sensor(),
                Collider::aabb(Vec2::new(120.0, 60.0)),
            ));
            // Two movers side by side, so a body between them meets both in
            // one substep and is kept awake once.
            for x in [60.0, 122.0] {
                bodies.push(spawn_body(
                    world,
                    Vec2::new(x, 285.0),
                    Vec2::new(180.0, 0.0),
                    RigidBody::kinematic().with_layers(0b110).with_mask(0b110),
                    Collider::aabb(Vec2::new(30.0, 8.0)),
                ));
            }
            bodies
        },
        |_, _, _| {},
    );
    assert!(
        forks
            .iter()
            .all(|f| f.forks > f.narrow && f.narrow > 0 && f.remaps > 0 && f.kept > 0),
        "{forks:?}"
    );
}

#[test]
fn a_world_without_the_resource_or_with_one_participant_starts_no_thread() {
    for workers in [
        None,
        Some(PhysicsWorkers::SERIAL),
        Some(PhysicsWorkers::forced(1)),
    ] {
        let mut world = seed_world(900.0);
        if let Some(workers) = workers {
            world.insert_resource(workers);
        }
        spawn_pit(&mut world, 0);
        spawn_mixed(&mut world, &mut Pcg32::seeded(7), 60);
        for _ in 0..20 {
            physics_step(&mut world);
        }
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        assert!(buffers.extra.fork.pool().is_none(), "{workers:?}");
    }
}

#[test]
fn a_small_world_under_the_thresholds_never_forks() {
    let mut world = seed_world(900.0);
    world.insert_resource(PhysicsWorkers::new(4));
    spawn_pit(&mut world, 0);
    spawn_mixed(&mut world, &mut Pcg32::seeded(7), 200);
    for _ in 0..30 {
        physics_step(&mut world);
    }
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    assert!(
        buffers.extra.fork.pool().is_none(),
        "200 bodies are under every stage's threshold"
    );
}

#[test]
fn a_changed_participant_count_remakes_the_pool() {
    let mut world = seed_world(900.0);
    world.insert_resource(PhysicsWorkers::forced(2));
    spawn_pit(&mut world, 0);
    spawn_mixed(&mut world, &mut Pcg32::seeded(7), 60);
    physics_step(&mut world);
    let scratches = |world: &World| {
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        buffers.extra.fork.pool().map(|pool| pool.scratches.len())
    };
    assert_eq!(scratches(&world), Some(2));
    world.insert_resource(PhysicsWorkers::forced(5));
    physics_step(&mut world);
    assert_eq!(scratches(&world), Some(5));
}

/// Waits up to two seconds for `done`; a spinning worker parks within
/// microseconds of its step's end.
fn wait_for(done: impl Fn() -> bool) -> bool {
    let started = Instant::now();
    while !done() {
        if started.elapsed() > Duration::from_secs(2) {
            return false;
        }
        std::thread::yield_now();
    }
    true
}

#[test]
fn a_changed_spin_remakes_the_pool() {
    let mut world = seed_world(900.0);
    world.insert_resource(PhysicsWorkers::forced(2));
    spawn_pit(&mut world, 0);
    spawn_mixed(&mut world, &mut Pcg32::seeded(7), 60);
    physics_step(&mut world);
    let spin = |world: &World| {
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        buffers.extra.fork.pool().map(|pool| pool.spin)
    };
    assert_eq!(spin(&world), Some(Duration::ZERO));
    let millisecond = Duration::from_millis(1);
    world.insert_resource(PhysicsWorkers::forced(2).with_spin(millisecond));
    physics_step(&mut world);
    assert_eq!(spin(&world), Some(millisecond));
}

#[test]
fn a_spinning_worker_takes_its_steps_next_fork_and_parks_when_the_step_ends() {
    let idle = ForkData::default;
    // Far longer than the test: only the step's end parks these workers.
    let mut fork = Fork {
        participants: 3,
        ..Fork::default()
    };
    let long = Duration::from_secs(30);
    let workers = Workers::of(&mut fork.workers, 3, long);
    let shared = Arc::clone(&workers.shared);
    let (spun, parked) = (
        || shared.spun.load(Ordering::Relaxed),
        || shared.parked.load(Ordering::Relaxed),
    );
    workers.fork(idle());
    assert_eq!(
        (spun(), parked()),
        (0, 0),
        "the first fork wakes parked workers"
    );
    let workers = Workers::of(&mut fork.workers, 3, long);
    workers.fork(idle());
    workers.fork(idle());
    assert_eq!(spun(), 4, "two workers took two forks out of their spin");
    assert_eq!(parked(), 0, "and none parked while the step ran");
    // The step ends: both park, long before their spin time is up.
    fork.rest();
    assert!(wait_for(|| parked() == 2), "{} parked", parked());
    // The next step's first fork finds them parked, and they spin again.
    let workers = Workers::of(&mut fork.workers, 3, long);
    workers.fork(idle());
    assert_eq!(spun(), 4);
    workers.fork(idle());
    assert_eq!(spun(), 6);
    fork.rest();
    assert!(wait_for(|| parked() == 4), "{} parked", parked());
}

#[test]
fn a_worker_past_its_spin_time_parks_inside_the_step() {
    let mut workers = Workers::new(3, Duration::from_millis(1));
    let shared = Arc::clone(&workers.shared);
    workers.fork(ForkData::default());
    // No step end: the spin time alone parks them.
    assert!(
        wait_for(|| shared.parked.load(Ordering::Relaxed) == 2),
        "{} parked",
        shared.parked.load(Ordering::Relaxed)
    );
    workers.fork(ForkData::default());
    assert_eq!(shared.spun.load(Ordering::Relaxed), 0);
}

#[test]
fn workers_without_a_spin_never_spin() {
    let mut workers = Workers::new(3, Duration::ZERO);
    let shared = Arc::clone(&workers.shared);
    for _ in 0..4 {
        workers.fork(ForkData::default());
    }
    assert_eq!(shared.spun.load(Ordering::Relaxed), 0);
    assert_eq!(shared.parked.load(Ordering::Relaxed), 0);
}

#[test]
fn the_step_rests_its_workers_when_its_last_fork_has_run() {
    let mut world = seed_world(900.0);
    world.insert_resource(PhysicsWorkers::forced(3).with_spin(PhysicsWorkers::SPIN_MAX));
    spawn_pit(&mut world, 0);
    spawn_mixed(&mut world, &mut Pcg32::seeded(7), 60);
    physics_step(&mut world);
    let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
    let pool = buffers.extra.fork.pool().expect("the forced step forked");
    assert!(pool.forks > 1, "{} forks", pool.forks);
    // Each fork set the flag its workers spin under; the step's end cleared
    // it, so they park now and not when their spin time is up.
    assert!(!pool.shared.stepping.load(Ordering::Acquire));
    let shared = Arc::clone(&pool.shared);
    assert!(wait_for(|| shared.parked.load(Ordering::Relaxed) >= 2));
}

#[test]
fn a_share_that_panics_fails_the_fork_instead_of_hanging_it() {
    let mut workers = Workers::new(3, Duration::ZERO);
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        workers.fork(ForkData {
            stage: Stage::Fail { participant: 2 },
            ..ForkData::default()
        })
    }));
    let message = caught
        .unwrap_err()
        .downcast_ref::<&str>()
        .map(ToString::to_string)
        .unwrap_or_default();
    assert_eq!(message, "a physics worker's share of the step panicked");
    // Dropping the pool joins its threads, the one that panicked included.
    drop(workers);
}

/// A pile of `count` mixed bodies on a floor, `seed`'s.
fn mixed_pile(world: &mut World, seed: u64, count: usize) -> Vec<Entity> {
    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(-400.0, 300.0)));
    world.insert(floor, RigidBody::r#static());
    world.insert(
        floor,
        Collider::aabb(Vec2::new(900.0, 20.0)).with_offset(Vec2::new(900.0, 20.0)),
    );
    let mut rng = Pcg32::seeded(seed);
    spawn_mixed(world, &mut rng, count)
}

/// A floor and a row of `count` resting balls on it, a ball's width apart,
/// each its own island.
fn sleepers(world: &mut World, count: usize) -> Vec<Entity> {
    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(-400.0, 300.0)));
    world.insert(floor, RigidBody::r#static());
    world.insert(
        floor,
        Collider::aabb(Vec2::new(900.0, 20.0)).with_offset(Vec2::new(900.0, 20.0)),
    );
    (0..count)
        .map(|i| {
            spawn_body(
                world,
                Vec2::new(100.0 + i as f32 * 14.0, 295.0),
                Vec2::ZERO,
                RigidBody::dynamic(),
                Collider::circle(5.0),
            )
        })
        .collect()
}

/// Two balls falling onto each sleeper together, one either side of its top.
fn rain(world: &mut World, sleepers: &[Entity]) -> Vec<Entity> {
    let mut drops = Vec::new();
    for &sleeper in sleepers {
        let x = world.get::<Position>(sleeper).unwrap().0.x;
        for side in [-4.0, 4.0] {
            drops.push(spawn_body(
                world,
                Vec2::new(x + side, 270.0),
                Vec2::new(0.0, 700.0),
                RigidBody::dynamic().with_restitution(0.2),
                Collider::circle(5.0),
            ));
        }
    }
    drops
}

#[test]
fn a_rain_on_sleeping_balls_steps_alike_at_every_count() {
    // A sleeper two drops reach in one substep is woken by the first pair and
    // must read awake in the second, as the forked pair loop keeps it in a
    // byte until the fork ends.
    let forks = lockstep(
        "rain",
        90,
        |world| sleepers(world, 36),
        |world, step, bodies| {
            if step == RAIN_AT {
                let sleeping = world
                    .get_resource::<PhysicsBuffers>()
                    .map_or(0, PhysicsBuffers::sleeping_count);
                assert!(sleeping >= 30, "{sleeping} balls sleep under the rain");
                let sleepers: Vec<Entity> = bodies.clone();
                bodies.extend(rain(world, &sleepers));
            }
        },
    );
    assert!(
        forks
            .iter()
            .all(|f| f.forks > f.narrow && f.narrow > 0 && f.woken > 0),
        "{forks:?}"
    );
}

/// The step the rain starts at, once the row sleeps.
const RAIN_AT: usize = 60;

/// A floor and a row of `count` resting balls on it, far enough apart that a
/// ball beside one or on its top touches no other.
fn spaced_sleepers(world: &mut World, count: usize) -> Vec<Entity> {
    let floor = world.spawn();
    world.insert(floor, Position(Vec2::new(-400.0, 300.0)));
    world.insert(floor, RigidBody::r#static());
    world.insert(
        floor,
        Collider::aabb(Vec2::new(900.0, 20.0)).with_offset(Vec2::new(900.0, 20.0)),
    );
    (0..count)
        .map(|i| {
            spawn_body(
                world,
                Vec2::new(100.0 + i as f32 * 36.0, 295.0),
                Vec2::ZERO,
                RigidBody::dynamic(),
                Collider::circle(5.0),
            )
        })
        .collect()
}

/// For each sleeper, with `fast`, a ball on the floor a pixel from its side
/// rolling in fast enough to wake it; then, for each, a still ball sunk a
/// pixel into its top, past the slop, which the solver pushes out slower than
/// the wake threshold: alone it wakes nothing, and its push depends on
/// whether the sleeper is awake.
/// Every fast ball is spawned before every slow one: each sleeper's fast
/// pair comes first in the pairs' proxy order.
fn wake_then_meet(world: &mut World, sleepers: &[Entity], fast: bool) -> Vec<Entity> {
    let places: Vec<Vec2> = sleepers
        .iter()
        .map(|&sleeper| world.get::<Position>(sleeper).unwrap().0)
        .collect();
    let mut balls = Vec::new();
    if fast {
        for &at in &places {
            balls.push(spawn_body(
                world,
                at - Vec2::new(11.0, 0.0),
                Vec2::new(400.0, 0.0),
                RigidBody::dynamic(),
                Collider::circle(5.0),
            ));
        }
    }
    for &at in &places {
        balls.push(spawn_body(
            world,
            at - Vec2::new(0.0, 9.0),
            Vec2::ZERO,
            RigidBody::dynamic(),
            Collider::circle(5.0),
        ));
    }
    balls
}

#[test]
fn a_sleeper_woken_by_one_pair_and_met_by_a_later_one_steps_alike_at_every_count() {
    // CONSUME-1's one re-read: a sleeper a fast ball wakes in a substep's
    // forked pair loop is met later in the same loop by a still ball sunk
    // into its top, which the solver pushes out slower than the wake
    // threshold. That pair's record says the sleeper slept as the loop
    // started, and its own wake test fails: only the loop's byte says the
    // sleeper woke, so the pair must push it too, as the serial loop does,
    // not hold it frozen at inverse mass 0.
    const ROW: usize = 32;
    // The slow balls alone wake no sleeper in their step: one woken in a
    // pair loop would take its share of its ball's push and move. So the
    // woken reads the forked loops count in the balls' step are slow balls'
    // pairs, after their fast balls'.
    let mut world = seed_world(900.0);
    let row = spaced_sleepers(&mut world, ROW);
    for _ in 0..WAKE_MEET_AT {
        physics_step(&mut world);
        flush(&mut world);
    }
    let sleeping = world
        .get_resource::<PhysicsBuffers>()
        .map_or(0, PhysicsBuffers::sleeping_count);
    assert_eq!(sleeping, ROW, "the row sleeps before the balls come");
    let places = |world: &World| -> Vec<[u32; 2]> {
        row.iter()
            .map(|&sleeper| world.get::<Position>(sleeper).unwrap().0.to_array())
            .map(|at| at.map(f32::to_bits))
            .collect()
    };
    let before = places(&world);
    wake_then_meet(&mut world, &row, false);
    physics_step(&mut world);
    assert_eq!(
        places(&world),
        before,
        "the slow balls alone move no sleeper in their step"
    );
    let forks = lockstep(
        "wake then meet",
        WAKE_MEET_AT + 30,
        |world| spaced_sleepers(world, ROW),
        |world, step, bodies| {
            // A forked world's woken reads: none before the balls come, some
            // in the step they come in.
            let woken = world
                .get_resource::<PhysicsBuffers>()
                .and_then(|buffers| buffers.extra.fork.pool())
                .map(|pool| (pool.narrow_forks, pool.woken_by_byte));
            if step == WAKE_MEET_AT {
                let sleeping = world
                    .get_resource::<PhysicsBuffers>()
                    .map_or(0, PhysicsBuffers::sleeping_count);
                assert_eq!(sleeping, ROW, "the row sleeps before the balls come");
                if let Some((narrow, woken)) = woken {
                    assert!(
                        narrow > 0 && woken == 0,
                        "{narrow} narrow forks, {woken} woken"
                    );
                }
                let row: Vec<Entity> = bodies.clone();
                bodies.extend(wake_then_meet(world, &row, true));
            }
            if step == WAKE_MEET_AT + 1
                && let Some((_, woken)) = woken
            {
                assert!(woken > 0, "the balls' step met no woken sleeper");
            }
        },
    );
    assert!(
        forks
            .iter()
            .all(|f| f.forks > f.narrow && f.narrow > 0 && f.woken > 0),
        "{forks:?}"
    );
}

/// The step the balls come in at, once the row sleeps.
const WAKE_MEET_AT: usize = 60;

#[test]
fn a_kinematic_press_into_a_block_of_sleepers_steps_alike_at_every_count() {
    // A kinematic wall walks at half the sleep threshold into a block of
    // balls asleep a pixel apart. The balls it presses are kept awake, and
    // a ball one of them pushes wakes the sleeper ahead of it only through
    // the island the loop's unions have built so far: the forked loop, which
    // lists them, must make them before it reads that island. At one
    // substep a frame every such read is in a frame's first substep, where
    // the islands start again and only this substep's unions join them.
    for substeps in [1, 4] {
        let forks = lockstep(
            &format!("press, {substeps} substeps"),
            170,
            |world| {
                let config = world.get_resource_mut::<PhysicsConfig>().unwrap();
                config.gravity = Vec2::ZERO;
                config.substeps = substeps;
                let mut bodies = vec![spawn_body(
                    world,
                    Vec2::ZERO,
                    Vec2::ZERO,
                    RigidBody::kinematic(),
                    Collider::aabb(Vec2::new(12.0, 60.0)),
                )];
                for column in 0..5 {
                    for row in 0..5 {
                        bodies.push(spawn_body(
                            world,
                            Vec2::new(23.0 + 21.0 * column as f32, 21.0 * row as f32 - 42.0),
                            Vec2::ZERO,
                            RigidBody::dynamic(),
                            Collider::circle(10.0),
                        ));
                    }
                }
                bodies
            },
            |world, step, bodies| {
                if step == PRESS_AT {
                    let sleeping = world
                        .get_resource::<PhysicsBuffers>()
                        .map_or(0, PhysicsBuffers::sleeping_count);
                    assert_eq!(sleeping, 25, "the block sleeps before the press");
                    world.get_mut::<Velocity>(bodies[0]).unwrap().0 = Vec2::new(10.0, 0.0);
                }
            },
        );
        assert!(
            forks.iter().all(|f| f.unions > 0 && f.flushes > 0),
            "{substeps} substeps: {forks:?}"
        );
    }
}

/// The step the press starts at, once the block sleeps.
const PRESS_AT: usize = 70;

#[test]
fn the_pair_loop_consumes_chunks_it_takes_and_chunks_it_waits_for_alike() {
    // Workers held until the pair loop's own thread claims the first chunk,
    // then slow to claim: that thread takes chunks itself, however late the
    // scheduler starts it. Its thread starting only once every chunk is
    // claimed, the workers slow to fill them: it takes none and waits for
    // chunks taken but not whole.
    let regimes = [
        (
            "the loop takes chunks",
            super::super::NarrowTest {
                claim_delay: Duration::from_micros(300),
                workers_after: Some(1),
                ..Default::default()
            },
        ),
        (
            "the loop waits for chunks",
            super::super::NarrowTest {
                publish_delay: Duration::from_micros(200),
                caller_after: Some(usize::MAX),
                ..Default::default()
            },
        ),
    ];
    for (name, test) in regimes {
        let forks = lockstep(
            name,
            16,
            |world| mixed_pile(world, 0x0C1A_1F00, 140),
            |world, _, _| {
                if let Some(buffers) = world.get_resource_mut::<PhysicsBuffers>() {
                    buffers.extra.narrow_test = test;
                }
            },
        );
        for f in &forks {
            assert!(f.narrow > 0, "{name}: {forks:?}");
            if test.caller_after.is_some() {
                assert!(f.claims == 0 && f.waits > 0, "{name}: {forks:?}");
            } else {
                assert!(f.claims > 0, "{name}: {forks:?}");
            }
        }
    }
}

#[test]
fn a_worker_that_panics_after_taking_a_narrow_chunk_fails_the_step() {
    let mut world = seed_world(900.0);
    world.insert_resource(PhysicsWorkers::forced(3));
    mixed_pile(&mut world, 0x0FA1_1ED0, 140);
    physics_step(&mut world);
    // The pair loop's thread starts once chunk 1 is claimed, by a worker,
    // which panics before its slot is marked whole.
    world
        .get_resource_mut::<PhysicsBuffers>()
        .unwrap()
        .extra
        .narrow_test = super::super::NarrowTest {
        fail: Some(1),
        caller_after: Some(2),
        ..Default::default()
    };
    // A hang is a failure too: a watchdog ends the run past twenty seconds.
    let finished = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let watched = std::sync::Arc::clone(&finished);
    std::thread::spawn(move || {
        let started = std::time::Instant::now();
        while !watched.load(std::sync::atomic::Ordering::Acquire) {
            if started.elapsed() > Duration::from_secs(20) {
                eprintln!("a worker's panic hung the step");
                std::process::abort();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });
    let started = std::time::Instant::now();
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        physics_step(&mut world);
    }));
    let message = caught
        .expect_err("a worker's panic returned")
        .downcast_ref::<&str>()
        .map(ToString::to_string)
        .unwrap_or_default();
    finished.store(true, std::sync::atomic::Ordering::Release);
    assert_eq!(message, "a physics worker's share of the step panicked");
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "the step waited {:?}",
        started.elapsed()
    );
}

/// The ids a walk visits for `query`, in order.
/// The panic message a caught step left, as a string.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(ToString::to_string))
        .unwrap_or_default()
}

#[test]
fn a_forked_narrow_slot_holds_its_chunks_contacts_alone() {
    // COMPACT: a slot holds a pair's contact with its index, in pair order,
    // and no entry for a pair without one. The pile has both kinds, so the
    // locksteps' pair loops walk compacted chunks; the reference the loop
    // asserts every chunk against holds each to its pairs' contacts.
    let mut world = seed_world(900.0);
    world.insert_resource(PhysicsWorkers::forced(3));
    mixed_pile(&mut world, 0x0C1A_1F00, 140);
    let mut seen = (0, 0);
    for _ in 0..12 {
        physics_step(&mut world);
        let buffers = world.get_resource::<PhysicsBuffers>().unwrap();
        let chunk = super::super::solver::NARROW_CHUNK_FORCED;
        let chunks = buffers.pairs.len().div_ceil(chunk);
        let mut last = None;
        let mut entries = 0;
        for (k, slot) in buffers.extra.narrow_slots[..chunks].iter().enumerate() {
            let contacts = slot.contacts.lock().unwrap();
            for record in contacts.iter() {
                let index = record.pair as usize;
                assert!(
                    (k * chunk..(k + 1) * chunk).contains(&index),
                    "pair {index} in chunk {k}'s slot"
                );
                assert!(last < Some(index), "pair {index} after {last:?}");
                last = Some(index);
            }
            entries += contacts.len();
        }
        seen.0 += entries;
        seen.1 += buffers.pairs.len() - entries;
    }
    assert!(
        seen.0 > 0 && seen.1 > 0,
        "contacts and pairs without one: {seen:?}"
    );
}

#[test]
fn a_stale_narrow_slot_fails_the_pair_loops_reference() {
    // D-342's negative control for COMPACT: a slot that keeps the contacts it
    // held before its chunk's is caught by the reference before the pair loop
    // consumes it.
    let mut world = seed_world(900.0);
    world.insert_resource(PhysicsWorkers::forced(3));
    mixed_pile(&mut world, 0x0C1A_1F00, 140);
    physics_step(&mut world);
    world
        .get_resource_mut::<PhysicsBuffers>()
        .unwrap()
        .extra
        .narrow_test = super::super::NarrowTest {
        stale: true,
        ..Default::default()
    };
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        for _ in 0..12 {
            physics_step(&mut world);
        }
    }));
    let message = panic_message(&*caught.expect_err("a stale narrow slot stepped"));
    assert!(
        message.starts_with("narrow chunk ") && message.contains("slot left its pairs' contacts"),
        "{message}"
    );
}

#[test]
fn an_unfilled_pair_loop_leaves_the_serial_steps_impulses() {
    // D-342's negative control for COMPACT's fill: a forked pair loop that
    // reads its contacts' impulses and forgets none leaves pairs without a
    // contact their impulses, which the lockstep reads against the serial
    // step's, a pair at a time forgotten.
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        lockstep(
            "unfilled",
            16,
            |world| mixed_pile(world, 0x0C1A_1F00, 140),
            |world, _, _| {
                if let Some(buffers) = world.get_resource_mut::<PhysicsBuffers>() {
                    buffers.extra.narrow_test = super::super::NarrowTest {
                        unfilled: true,
                        ..Default::default()
                    };
                }
            },
        )
    }));
    let message = panic_message(&*caught.expect_err("an unfilled pair loop stepped alike"));
    assert!(message.contains("unfilled: "), "{message}");
}

fn own_walk(grid: &mut SpatialGrid, query: &Aabb) -> Vec<ProxyId> {
    let mut out = Vec::new();
    grid.for_each_run_in(query, 0, |mut run| {
        run.each_copied(None, |id| out.push(id));
    });
    out
}

fn shared_walk(grid: &SpatialGrid, query: &Aabb) -> Vec<ProxyId> {
    let mut out = Vec::new();
    grid.for_each_distinct_run_in(query, 0, |mut run| run.each(None, |id| out.push(id)));
    out
}

#[test]
fn a_shared_walk_visits_what_the_grids_own_walk_visits_in_its_order() {
    // The participants walk a distinct grid together through `&`, keeping
    // each entry in its first cell; the grid's own walk marks the ids it
    // met. Dense boxes over a few cells, then the same with one far
    // outlier, which changes the grid's layout; single-cell boxes alone,
    // which need no marks.
    for (name, spread, outlier, half) in [
        ("dense", 300.0, false, 30.0),
        ("with an outlier", 300.0, true, 30.0),
        ("single cells", 300.0, false, 2.0),
        ("sparse", 60_000.0, false, 40.0),
    ] {
        let mut rng = Pcg32::seeded(0x6A1D);
        let mut grid = SpatialGrid::new(32.0);
        let mut twin = SpatialGrid::new(32.0);
        twin.set_distinct();
        for id in 0..400 {
            let center = Vec2::new(rng.next_range(0.0, spread), rng.next_range(0.0, spread));
            let half = Vec2::new(rng.next_range(1.0, half), rng.next_range(1.0, half));
            grid.insert(id, &Aabb::new(center, half));
            twin.insert(id, &Aabb::new(center, half));
        }
        if outlier {
            grid.insert(400, &Aabb::new(Vec2::splat(90_000.0), Vec2::splat(8.0)));
            twin.insert(400, &Aabb::new(Vec2::splat(90_000.0), Vec2::splat(8.0)));
        }
        twin.prepare();
        for _ in 0..200 {
            let query = Aabb::new(
                Vec2::new(
                    rng.next_range(-50.0, spread + 50.0),
                    rng.next_range(-50.0, spread + 50.0),
                ),
                Vec2::new(rng.next_range(1.0, 120.0), rng.next_range(1.0, 120.0)),
            );
            assert_eq!(
                shared_walk(&twin, &query),
                own_walk(&mut grid, &query),
                "{name}: {query:?}"
            );
        }
    }
}

#[test]
fn the_steps_buffers_keep_their_auto_traits_with_a_pool_inside() {
    fn shared<T: Send + Sync + std::panic::UnwindSafe + std::panic::RefUnwindSafe>() {}
    shared::<PhysicsBuffers>();
}

#[test]
fn a_stages_chunks_cover_its_items_in_order_and_end_fine() {
    // Every item once, in index order, chunk after chunk: the usual chunk,
    // then from where fewer than the usual chunk's worth stand before the
    // last `participants` chunks' worth, chunks TAPER times finer, the last
    // of which may be short.
    for len in [
        0, 1, 3, 7, 8, 9, 63, 64, 65, 100, 255, 256, 257, 1000, 4096, 12_345,
    ] {
        for size in [1, 2, 4, 8, 16, 32, 64, 256, 4096] {
            for participants in [1, 2, 3, 6, 12] {
                let chunks = Chunks::new(len, size, participants);
                let fine = (size / 8).max(1);
                let tail = (size * participants).min(len);
                let fine_from = (len - tail) / size * size;
                assert!(len - fine_from >= tail && len - fine_from < tail + size);
                let mut next = 0;
                for chunk in 0..chunks.count {
                    let range = chunks.range(chunk);
                    let at = (len, size, participants, chunk);
                    assert_eq!(range.start, next, "{at:?}: chunks in order, none skipped");
                    assert!(!range.is_empty(), "{at:?}: an empty chunk");
                    if range.start < fine_from {
                        assert_eq!(range.len(), size, "{at:?}: a usual chunk");
                    } else {
                        assert!(
                            range.len() == fine || (range.end == len && range.len() < fine),
                            "{at:?}: a fine chunk of {}",
                            range.len()
                        );
                    }
                    next = range.end;
                }
                assert_eq!(next, len, "{len} {size} {participants}: every item");
            }
        }
    }
}
