//! The column lease's oracles: a lease equals the serial call, columns, rows
//! and outputs, over 14 lengths (0, 1, 2, 63, 64 and 65 among them) at 1, 2,
//! 3, 4, 6 and 12 participants over chunks of 1 to 64 and three steps that
//! carry state; a panic puts every column back and fails the lease with the
//! serial call's panic; the workers take chunks of their own.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use super::{SystemWorkers, lease_forks, lease_len, lease_map};
use crate::ecs::lease::LeaseRows;
use crate::ecs::{Entity, Without, World};
use crate::rng::Pcg32;

const COUNTS: [usize; 6] = [1, 2, 3, 4, 6, 12];
const CHUNKS: [usize; 6] = [1, 2, 3, 7, 16, 64];
const STEPS: u64 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Seed(u64);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Value(u64);
/// A written component that owns heap memory: its chunk moves it by value.
#[derive(Clone, Debug, PartialEq)]
struct Heap(Vec<u32>);
#[derive(Clone, Copy, Debug, PartialEq)]
struct Weight(f32);
/// An optional written column.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Spin(f32);
#[derive(Clone, Copy, Debug, PartialEq)]
struct MarkA;
#[derive(Clone, Copy, Debug, PartialEq)]
struct MarkB;

type Lease = (
    Entity,
    &'static Seed,
    &'static mut Value,
    Option<&'static Weight>,
    &'static mut Heap,
    Option<&'static mut Spin>,
);

struct Salt(u64);

/// The shared value of a lease whose rows read nothing else.
struct Bare;

/// Each row's writes and outputs from the row and the salt alone: zero to
/// two outputs, each naming the row's index in the lease's order. The
/// row's own state feeds its next step's writes.
fn step(salt: &Salt, rows: LeaseRows<'_, Lease>, out: &mut Vec<(u32, u64)>) {
    let start = rows.start();
    for (i, (entity, seed, value, weight, heap, spin)) in rows.enumerate() {
        let w = weight.map_or(1.0, |w| w.0);
        let mixed = seed.0.wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ salt.0
            ^ u64::from(entity.id())
            ^ value.0.rotate_left(17);
        value.0 = value.0.wrapping_add(mixed) ^ u64::from((w * 3.5 + 0.25).to_bits());
        heap.0.push((mixed >> 32) as u32);
        if heap.0.len() > 3 {
            heap.0.remove(0);
        }
        if let Some(spin) = spin {
            spin.0 = (spin.0 * 1.000_1 + w).sin();
        }
        for k in 0..(mixed % 3) {
            out.push(((start + i) as u32, mixed.wrapping_add(k)));
        }
    }
}

/// `n` entities over up to 32 archetypes from `seed`, every seventh
/// despawned, so rows have been swapped and handles gone stale.
fn world_of(seed: u64, n: usize) -> (World, Vec<Entity>) {
    let mut rng = Pcg32::seeded(seed);
    let mut world = World::new();
    let mut entities = Vec::with_capacity(n);
    for i in 0..n {
        let entity = world.spawn();
        let bits = rng.next_u32();
        world.insert(entity, Seed(u64::from(rng.next_u32())));
        if bits & 1 != 0 {
            world.insert(entity, Value(i as u64));
            world.insert(entity, Heap(vec![i as u32]));
        }
        if bits & 2 != 0 {
            world.insert(entity, Weight((bits >> 8) as f32 / 4096.0));
        }
        if bits & 4 != 0 {
            world.insert(entity, Spin(0.5));
        }
        if bits & 8 != 0 {
            world.insert(entity, MarkA);
        }
        if bits & 16 != 0 {
            world.insert(entity, MarkB);
        }
        entities.push(entity);
    }
    for i in (0..n).step_by(7) {
        world.despawn(entities[i]);
    }
    (world, entities)
}

type State = Vec<(bool, Option<u64>, Option<Vec<u32>>, Option<u32>)>;

/// Every entity's leased values, in spawn order, floats as bits.
fn state(world: &World, entities: &[Entity]) -> State {
    entities
        .iter()
        .map(|&entity| {
            (
                world.is_alive(entity),
                world.get::<Value>(entity).map(|value| value.0),
                world.get::<Heap>(entity).map(|heap| heap.0.clone()),
                world.get::<Spin>(entity).map(|spin| spin.0.to_bits()),
            )
        })
        .collect()
}

/// The leased rows in the query's order.
fn order(world: &World) -> Vec<Entity> {
    world
        .query::<(Entity, &Value, &Heap)>()
        .map(|(entity, ..)| entity)
        .collect()
}

/// Three steps of two leases, the second over a filter, appending to one
/// output list.
fn run_steps(world: &mut World, seed: u64, out: &mut Vec<(u32, u64)>) {
    for at in 0..STEPS {
        let salt = seed ^ at.wrapping_mul(0x5851_f42d);
        lease_map::<Lease, (), _, _>(world, Salt(salt), 4_096, usize::MAX, out, step);
        lease_map::<Lease, Without<MarkB>, _, _>(
            world,
            Salt(salt ^ 1),
            4_096,
            usize::MAX,
            out,
            step,
        );
    }
}

#[test]
fn a_lease_equals_the_serial_call_at_every_count_and_chunk() {
    let mut rng = Pcg32::seeded(0x1ea5e);
    let sizes: Vec<usize> = (0..8)
        .map(|_| rng.next_u32() as usize % 1_200)
        .chain([0, 1, 2, 63, 64, 65])
        .collect();
    let (mut cases, mut forked) = (0, 0);
    for &n in &sizes {
        let seed = u64::from(rng.next_u32());
        let (mut serial, entities) = world_of(seed, n);
        let mut want = vec![(7, 7)];
        run_steps(&mut serial, seed, &mut want);
        let (want_state, want_order) = (state(&serial, &entities), order(&serial));
        for participants in COUNTS {
            for chunk in CHUNKS {
                let (mut world, entities) = world_of(seed, n);
                world.insert_resource(SystemWorkers::forced(participants, chunk));
                let forks = lease_forks::<Lease, ()>(&world, 4_096, usize::MAX);
                assert_eq!(
                    forks,
                    participants > 1 && lease_len::<Lease, ()>(&world) > chunk,
                    "{n} entities, {participants} participants, chunks of {chunk}: `lease_forks`"
                );
                let mut got = vec![(7, 7)];
                run_steps(&mut world, seed, &mut got);
                let case = format!("{n} entities, {participants} participants, chunks of {chunk}");
                assert_eq!(got, want, "{case}: outputs");
                assert_eq!(state(&world, &entities), want_state, "{case}: columns");
                assert_eq!(order(&world), want_order, "{case}: rows");
                assert_eq!(
                    world.get_resource::<SystemWorkers>().unwrap().started(),
                    forks,
                    "{case}: the lease forked as `lease_forks` said"
                );
                cases += 1;
                forked += usize::from(forks);
            }
        }
    }
    eprintln!("lease: oracle sizes {sizes:?}: {forked} of {cases} cases forked");
    assert!(forked * 2 >= cases, "{forked} of {cases} cases forked");
}

#[test]
fn a_lease_without_workers_or_under_its_minimum_runs_in_place() {
    let (mut want_world, entities) = world_of(3, 500);
    let mut want = Vec::new();
    run_steps(&mut want_world, 3, &mut want);
    for workers in [
        None,
        Some(SystemWorkers::new(1)),
        Some(SystemWorkers::new(4)),
    ] {
        let (mut world, _) = world_of(3, 500);
        let started = workers.is_some();
        if let Some(workers) = workers {
            world.insert_resource(workers);
        }
        assert!(!lease_forks::<Lease, ()>(&world, 64, usize::MAX));
        let mut got = Vec::new();
        run_steps(&mut world, 3, &mut got);
        assert_eq!(got, want);
        assert_eq!(state(&world, &entities), state(&want_world, &entities));
        if started {
            assert!(!world.get_resource::<SystemWorkers>().unwrap().started());
        }
    }
}

/// Rows 40 and 700 of the lease's order panic, each with its own message;
/// the serial call meets row 40 first.
fn fails_at_rows_40_and_700(_: &Salt, rows: LeaseRows<'_, Lease>, _: &mut Vec<(u32, u64)>) {
    let start = rows.start();
    for (i, (_, _, value, ..)) in rows.enumerate() {
        assert!(start + i != 40, "row 40 fails");
        assert!(start + i != 700, "row 700 fails");
        value.0 = value.0.wrapping_add(1);
    }
}

/// The message a lease's panic carries.
fn message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| {
            payload
                .downcast_ref::<&str>()
                .map(|text| (*text).to_owned())
        })
        .unwrap_or_default()
}

#[test]
fn a_share_that_panics_puts_every_column_back_then_fails_the_lease_as_the_serial_call() {
    let (mut serial, _) = world_of(11, 900);
    let want = catch_unwind(AssertUnwindSafe(|| {
        lease_map::<Lease, (), _, _>(
            &mut serial,
            Salt(1),
            8,
            0,
            &mut Vec::new(),
            fails_at_rows_40_and_700,
        );
    }))
    .expect_err("the serial call panics");
    assert_eq!(message(&*want), "row 40 fails");
    for participants in COUNTS {
        for chunk in [1, 8, 64] {
            let case = format!("{participants} participants, chunks of {chunk}");
            let (mut world, entities) = world_of(11, 900);
            let workers = SystemWorkers::forced(participants, chunk);
            let exits = workers.exits();
            world.insert_resource(workers);
            let before: Vec<Option<u64>> = entities
                .iter()
                .map(|&entity| world.get::<Value>(entity).map(|value| value.0))
                .collect();
            let rows = order(&world);
            let failed = catch_unwind(AssertUnwindSafe(|| {
                lease_map::<Lease, (), _, _>(
                    &mut world,
                    Salt(1),
                    8,
                    0,
                    &mut Vec::new(),
                    fails_at_rows_40_and_700,
                );
            }))
            .expect_err("the lease returned");
            assert_eq!(message(&*failed), "row 40 fails", "{case}: the panic");
            // Every row is where it was, each column holds it, and each value
            // was written once or not at all.
            assert_eq!(order(&world), rows, "{case}: rows");
            for (&entity, before) in entities.iter().zip(&before) {
                let now = world.get::<Value>(entity).map(|value| value.0);
                assert!(
                    now == *before || now == before.map(|v| v.wrapping_add(1)),
                    "{case}: {entity:?} {before:?} -> {now:?}"
                );
                assert_eq!(world.get::<Heap>(entity).is_some(), before.is_some());
            }
            // The workers caught it and live on; the same pool leases again as
            // the serial call does.
            assert_eq!(exits.load(Ordering::Relaxed), 0, "{case}: a worker ended");
            let (mut serial, _) = world_of(11, 900);
            let mut want = Vec::new();
            lease_map::<Lease, (), _, _>(&mut serial, Salt(5), 8, 0, &mut want, step);
            let (mut again, _) = world_of(11, 900);
            let workers = world.remove_resource::<SystemWorkers>().unwrap();
            again.insert_resource(workers);
            let mut got = Vec::new();
            lease_map::<Lease, (), _, _>(&mut again, Salt(5), 8, 0, &mut got, step);
            assert_eq!(got, want, "{case}: after a failed lease");
            assert_eq!(state(&again, &entities), state(&serial, &entities));
        }
    }
}

/// Each row spins a microsecond, then names the thread that ran it.
fn named(_: &Bare, rows: LeaseRows<'_, (Entity, &'static mut Value)>, out: &mut Vec<String>) {
    let thread = std::thread::current();
    let name = thread.name().unwrap_or("").to_owned();
    for (_, value) in rows {
        let began = Instant::now();
        while began.elapsed() < Duration::from_micros(1) {
            std::hint::spin_loop();
        }
        value.0 = value.0.wrapping_add(1);
        out.push(name.clone());
    }
}

#[test]
fn the_workers_take_chunks_of_their_own() {
    for participants in [2, 6] {
        let (mut world, _) = world_of(5, 3_000);
        world.insert_resource(SystemWorkers::forced(participants, 16));
        let mut threads = Vec::new();
        for _ in 0..20 {
            threads.clear();
            lease_map::<(Entity, &mut Value), (), _, _>(
                &mut world,
                Bare,
                16,
                0,
                &mut threads,
                named,
            );
            if threads.iter().any(|name| name.starts_with("tungsten-map-")) {
                break;
            }
        }
        assert!(
            threads.iter().any(|name| name.starts_with("tungsten-map-")),
            "{participants} participants: no row ran on a map worker"
        );
    }
}

fn nothing(_: &Bare, _: LeaseRows<'_, (Entity, &'static Seed, Entity)>, _: &mut Vec<()>) {}

fn nothing_twice(_: &Bare, _: LeaseRows<'_, (&'static Seed, &'static mut Seed)>, _: &mut Vec<()>) {}

#[test]
#[should_panic(expected = "a lease names the entity once")]
fn a_lease_that_names_the_entity_twice_is_refused() {
    let (mut world, _) = world_of(1, 50);
    world.insert_resource(SystemWorkers::forced(2, 4));
    lease_map::<_, (), _, _>(&mut world, Bare, 4, 0, &mut Vec::new(), nothing);
}

#[test]
#[should_panic(expected = "component types must be distinct")]
fn a_lease_that_names_a_component_twice_is_refused() {
    let (mut world, _) = world_of(1, 50);
    world.insert_resource(SystemWorkers::forced(2, 4));
    lease_map::<_, (), _, _>(&mut world, Bare, 4, 0, &mut Vec::new(), nothing_twice);
}

#[test]
#[should_panic(expected = "component types must be distinct")]
fn a_lease_that_names_a_component_twice_is_refused_serially_too() {
    let (mut world, _) = world_of(1, 50);
    lease_map::<_, (), _, _>(&mut world, Bare, 4, 0, &mut Vec::new(), nothing_twice);
}

fn bump(_: &Bare, rows: LeaseRows<'_, (&'static Seed, &'static mut Value)>, _: &mut Vec<()>) {
    for (seed, value) in rows {
        value.0 ^= seed.0;
    }
}

#[test]
fn a_lease_names_its_items_as_a_query_does() {
    let (mut world, entities) = world_of(2, 300);
    let (mut serial, _) = world_of(2, 300);
    for (seed, value) in serial.query_mut::<(&Seed, &mut Value)>() {
        value.0 ^= seed.0;
    }
    world.insert_resource(SystemWorkers::forced(3, 5));
    // The items as a query names them; inference takes their lifetimes.
    lease_map::<(&Seed, &mut Value), (), _, _>(&mut world, Bare, 64, 0, &mut Vec::new(), bump);
    assert_eq!(state(&world, &entities), state(&serial, &entities));
}
