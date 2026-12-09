use super::*;
use crate::ai::mind::rethink;
use crate::ai::smart::Advert;
use crate::foundation::tags::{TagFilter, Tags};
use crate::motion::top_down::TopDownMover;
use crate::nav::search::tests::allocations;
use glam::Vec2;
use serde_json::json;
use tungsten_core::physics::Position;
use tungsten_core::{CommandBuffer, Stage, Time};

const DT: f32 = 1.0 / 60.0;

/// The threat tables alone, with the `Damaged` queue.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.register_event::<Damaged>();
    let mut schedule = Schedule::new();
    ThreatPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

/// One fixed step of `dt`, its commands flushed.
fn step_by(world: &mut World, schedule: &mut Schedule, dt: f32) {
    world.resource_mut::<Time>().advance_frame(dt);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    flush(world);
}

/// The rig's command flush, which boxes the buffer again as a resource.
fn flush(world: &mut World) {
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
}

fn step(world: &mut World, schedule: &mut Schedule) {
    step_by(world, schedule, DT);
}

fn steps(world: &mut World, schedule: &mut Schedule, count: usize) {
    for _ in 0..count {
        step(world, schedule);
    }
}

/// A holder of `table` at `at`.
fn holder(world: &mut World, at: Vec2, table: ThreatTable) -> Entity {
    world.spawn_with((Position(at), table))
}

/// An index member at `at`, tagged `tags`: a mover that stands, as no
/// mover runs here.
fn member(world: &mut World, at: Vec2, tags: &[&str]) -> Entity {
    world.spawn_with((
        Position(at),
        TopDownMover::new(100.0),
        Tags::new(tags.iter().copied()),
    ))
}

/// A hit of `amount` on `holder` from `source`, as the pipeline sends it.
fn hit(world: &mut World, holder: Entity, source: Option<Entity>, amount: f32) {
    let mut hit = Damaged::new(holder, amount, false);
    hit.source = source;
    world.resource_mut::<EventQueue<Damaged>>().send(hit);
}

fn table(world: &World, holder: Entity) -> &ThreatTable {
    world.get::<ThreatTable>(holder).unwrap()
}

/// `holder`'s entries, highest first.
fn ranked(world: &World, holder: Entity) -> Vec<Entity> {
    let mut entries: Vec<(Entity, f32)> = table(world, holder).entries().collect();
    entries.sort_by(|a, b| b.1.total_cmp(&a.1));
    entries.into_iter().map(|(entity, _)| entity).collect()
}

fn built(world: &World) -> bool {
    world.resource::<Neighbours>().built()
}

fn foes() -> Who {
    Who::new(TagFilter::new().any(["foe"]))
}

#[test]
fn damage_adds_by_damage_for_its_source() {
    let (mut world, mut schedule) = rig();
    let warden = holder(&mut world, Vec2::ZERO, ThreatTable::new().with_damage(2.0));
    let (a, b) = (world.spawn(), world.spawn());
    hit(&mut world, warden, Some(a), 10.0);
    hit(&mut world, warden, Some(b), 5.0);
    hit(&mut world, warden, None, 50.0);
    hit(&mut world, warden, Some(warden), 50.0);
    hit(&mut world, a, Some(b), 50.0);
    step(&mut world, &mut schedule);
    let table_now = table(&world, warden);
    assert_eq!((table_now.level(a), table_now.level(b)), (20.0, 10.0));
    assert_eq!(
        table_now.entries().count(),
        2,
        "no source, itself or another's hit: none"
    );
    assert_eq!(table_now.top(), Some((a, 20.0)));
    assert_eq!(
        (
            table_now.share(a),
            table_now.share(b),
            table_now.share(warden)
        ),
        (1.0, 0.5, 0.0)
    );
    hit(&mut world, warden, Some(b), 10.0);
    step(&mut world, &mut schedule);
    let decay = 0.5_f32.powf(DT / 4.0);
    let table_now = table(&world, warden);
    assert!((table_now.level(b) - (10.0 * decay + 20.0)).abs() < 1e-4);
    assert_eq!(table_now.top().map(|(top, _)| top), Some(b));
}

#[test]
fn closeness_within_the_radius_passing_with_ranks_the_nearest_first() {
    let (mut world, mut schedule) = rig();
    let spotter = holder(
        &mut world,
        Vec2::ZERO,
        ThreatTable::new()
            .with_near(1.0)
            .with_radius(100.0)
            .with_who(foes()),
    );
    let far = member(&mut world, Vec2::new(0.0, 300.0), &["foe"]);
    let mid = member(&mut world, Vec2::new(-300.0, 0.0), &["foe"]);
    let near = member(&mut world, Vec2::new(300.0, 0.0), &["foe"]);
    let friend = member(&mut world, Vec2::new(0.0, -10.0), &["friend"]);
    let out = member(&mut world, Vec2::new(0.0, -120.0), &["foe"]);
    steps(&mut world, &mut schedule, 3);
    assert!(built(&world));
    assert_eq!(
        table(&world, spotter).entries().count(),
        0,
        "none within the radius passing `with`"
    );
    // The three enter together.
    for (entity, at) in [
        (far, Vec2::new(0.0, 80.0)),
        (mid, Vec2::new(-50.0, 0.0)),
        (near, Vec2::new(20.0, 0.0)),
    ] {
        world.get_mut::<Position>(entity).unwrap().0 = at;
    }
    step(&mut world, &mut schedule);
    assert_eq!(ranked(&world, spotter), vec![near, mid, far]);
    let table_now = table(&world, spotter);
    assert!(
        (table_now.level(near) - 0.8 * DT).abs() < 1e-6,
        "near × (1 − 20 / 100) a second"
    );
    assert!((table_now.level(far) - 0.2 * DT).abs() < 1e-6);
    assert_eq!((table_now.level(friend), table_now.level(out)), (0.0, 0.0));
    steps(&mut world, &mut schedule, 60);
    assert_eq!(ranked(&world, spotter), vec![near, mid, far]);
}

#[test]
fn entries_halve_every_half_life() {
    let (mut world, mut schedule) = rig();
    let warden = holder(
        &mut world,
        Vec2::ZERO,
        ThreatTable::new().with_half_life(1.0),
    );
    let rogue = world.spawn();
    hit(&mut world, warden, Some(rogue), 8.0);
    step(&mut world, &mut schedule);
    assert_eq!(table(&world, warden).level(rogue), 8.0);
    steps(&mut world, &mut schedule, 60);
    assert!((table(&world, warden).level(rogue) - 4.0).abs() < 1e-3);
    steps(&mut world, &mut schedule, 60);
    assert!((table(&world, warden).level(rogue) - 2.0).abs() < 1e-3);
}

#[test]
fn an_entry_under_a_hundredth_goes_once_a_step_adds_it_nothing() {
    let (mut world, mut schedule) = rig();
    // A half-life of 0.1 s: each step keeps 0.891 of a level.
    let warden = holder(
        &mut world,
        Vec2::ZERO,
        ThreatTable::new().with_half_life(0.1),
    );
    let (faint, fading) = (world.spawn(), world.spawn());
    hit(&mut world, warden, Some(faint), 0.005);
    hit(&mut world, warden, Some(fading), 0.012);
    step(&mut world, &mut schedule);
    assert_eq!(
        (
            table(&world, warden).level(faint),
            table(&world, warden).level(fading)
        ),
        (0.005, 0.012),
        "kept the step they land"
    );
    step(&mut world, &mut schedule);
    assert_eq!(table(&world, warden).level(faint), 0.0, "0.0045: gone");
    assert!(table(&world, warden).level(fading) > 0.01, "0.0107: kept");
    step(&mut world, &mut schedule);
    assert_eq!(table(&world, warden).entries().count(), 0, "0.0095: gone");
}

#[test]
fn a_weak_closeness_builds_its_entry_at_both_rates() {
    // `near` 1 at half the radius adds 0.0083 a step at 60 Hz and 0.0042
    // at 120 Hz, each under 0.01: added each step, the entry builds.
    let mut levels = Vec::new();
    for dt in [1.0 / 60.0, 1.0 / 120.0] {
        let (mut world, mut schedule) = rig();
        let spotter = holder(
            &mut world,
            Vec2::ZERO,
            ThreatTable::new().with_near(1.0).with_radius(100.0),
        );
        let runner = member(&mut world, Vec2::new(50.0, 0.0), &[]);
        // The first step tells the index; it builds from the next.
        step_by(&mut world, &mut schedule, dt);
        let mut last = 0.0;
        for _ in 0..(1.0 / dt).round() as usize {
            step_by(&mut world, &mut schedule, dt);
            let level = table(&world, spotter).level(runner);
            assert!(level > last, "dt {dt}: it builds, never dropped");
            last = level;
        }
        levels.push(last);
    }
    // A second at 0.5 a second, halving every 4: about 0.459.
    for level in &levels {
        assert!((level - 0.459).abs() < 0.002, "{levels:?}");
    }
}

#[test]
fn a_full_table_replaces_its_lowest_when_higher_ties_by_key() {
    let (mut world, mut schedule) = rig();
    let warden = holder(&mut world, Vec2::ZERO, ThreatTable::new().with_most(2));
    let (a, b, c) = (world.spawn(), world.spawn(), world.spawn());
    hit(&mut world, warden, Some(a), 5.0);
    hit(&mut world, warden, Some(b), 5.0);
    step(&mut world, &mut schedule);
    hit(&mut world, warden, Some(c), 3.0);
    step(&mut world, &mut schedule);
    assert_eq!(
        (
            table(&world, warden).level(c),
            table(&world, warden).entries().count()
        ),
        (0.0, 2),
        "lower than the lowest: dropped"
    );
    hit(&mut world, warden, Some(c), 6.0);
    step(&mut world, &mut schedule);
    let table_now = table(&world, warden);
    assert_eq!(
        table_now.level(a),
        0.0,
        "a and b tie lowest: a, the lower key, replaced"
    );
    assert!(table_now.level(b) > 4.9);
    assert_eq!(table_now.level(c), 6.0);
}

#[test]
fn without_a_table_it_idles_and_reads_no_old_hits() {
    let (mut world, mut schedule) = rig();
    let (a, b) = (world.spawn(), world.spawn());
    member(&mut world, Vec2::ZERO, &[]);
    hit(&mut world, a, Some(b), 10.0);
    steps(&mut world, &mut schedule, 3);
    assert!(
        !world.resource::<Neighbours>().threats && !built(&world),
        "nothing reads the index"
    );
    world.insert(a, ThreatTable::new());
    step(&mut world, &mut schedule);
    assert_eq!(
        table(&world, a).entries().count(),
        0,
        "the hit before the table was drained"
    );
}

#[test]
fn the_index_builds_while_a_near_table_stands() {
    let (mut world, mut schedule) = rig();
    let runner = member(&mut world, Vec2::new(10.0, 0.0), &[]);
    let spotter = holder(&mut world, Vec2::ZERO, ThreatTable::new());
    steps(&mut world, &mut schedule, 2);
    assert!(!built(&world), "near off: decay alone");
    world.insert(spotter, ThreatTable::new().with_near(1.0));
    step(&mut world, &mut schedule);
    assert!(!built(&world), "told this step, it builds from the next");
    step(&mut world, &mut schedule);
    assert!(built(&world));
    assert!(table(&world, spotter).level(runner) > 0.0);
    world.remove_component::<ThreatTable>(spotter);
    steps(&mut world, &mut schedule, 2);
    assert!(!built(&world));
}

#[test]
fn threat_level_reads_the_objects_share_of_the_top() {
    use crate::ai::mind::tests::{insert_behaviour, insert_mind, mind, object, rig, steps};
    let (mut world, mut schedule) = rig();
    insert_behaviour(
        &mut world,
        "face",
        json!({ "steps": [{ "wait": "rethink" }] }),
    );
    insert_mind(
        &mut world,
        "warden",
        json!({ "considerations": [{ "input": "threat_level" }], "inertia": 0 }),
    );
    let fight = || vec![Advert::new("fight", "face")];
    let a = object(&mut world, Vec2::new(-60.0, 0.0), fight());
    let b = object(&mut world, Vec2::new(60.0, 0.0), fight());
    object(&mut world, Vec2::new(0.0, 30.0), fight());
    let warden = crate::ai::mind::tests::holder(&mut world, Vec2::ZERO, "warden");
    let mut table_of = ThreatTable::new();
    table_of.entries = [(a, 4.0), (b, 8.0)]
        .into_iter()
        .map(|(entity, level)| ThreatEntry {
            entity,
            level,
            added: false,
        })
        .collect();
    world.insert(warden, table_of);
    steps(&mut world, &mut schedule, 2);
    assert_eq!(
        mind(&world, warden).object(),
        Some(b),
        "b's share 1, a's 0.5, the third's 0"
    );
    world.get_mut::<ThreatTable>(warden).unwrap().entries[0].level = 16.0;
    rethink(&mut world, warden);
    steps(&mut world, &mut schedule, 2);
    assert_eq!(mind(&world, warden).object(), Some(a), "a's share now 1");
    let reading = table(&world, warden);
    assert_eq!((reading.share(a), reading.share(b)), (1.0, 0.5));
}

#[test]
fn a_steady_step_allocates_nothing() {
    let (mut world, mut schedule) = rig();
    let wardens: Vec<Entity> = (0..8_u8)
        .map(|i| {
            holder(
                &mut world,
                Vec2::new(f32::from(i) * 40.0, 0.0),
                ThreatTable::new()
                    .with_near(1.0)
                    .with_radius(120.0)
                    .with_who(foes()),
            )
        })
        .collect();
    let crowd: Vec<Entity> = (0..32_u8)
        .map(|i| {
            let at = Vec2::new(f32::from(i % 8) * 40.0, f32::from(i / 8) * 30.0 - 45.0);
            member(&mut world, at, &["foe"])
        })
        .collect();
    let send = |world: &mut World, round: usize| {
        for (i, &warden) in wardens.iter().enumerate() {
            hit(
                world,
                warden,
                Some(crowd[(i * 5 + round) % crowd.len()]),
                1.0,
            );
        }
    };
    for round in 0..6 {
        send(&mut world, round);
        step(&mut world, &mut schedule);
    }
    // The step's systems, the index's build among them; the rig's flush
    // outside it.
    for round in 6..12 {
        send(&mut world, round);
        world.resource_mut::<Time>().advance_frame(DT);
        let before = allocations();
        schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
        assert_eq!(allocations() - before, 0, "round {round}");
        flush(&mut world);
    }
    assert!(
        wardens
            .iter()
            .all(|&warden| table(&world, warden).entries().count() == 8),
        "full tables: hits, closeness and replacements each step"
    );
}

#[test]
fn a_taunt_tops_each_table_in_reach_but_its_own() {
    let (mut world, mut schedule) = rig();
    let near = holder(&mut world, Vec2::new(50.0, 0.0), ThreatTable::new());
    let far = holder(&mut world, Vec2::new(500.0, 0.0), ThreatTable::new());
    let goader = holder(&mut world, Vec2::ZERO, ThreatTable::new());
    let picky = holder(
        &mut world,
        Vec2::new(0.0, 60.0),
        ThreatTable::new().with_who(foes()),
    );
    let rogue = world.spawn();
    hit(&mut world, near, Some(rogue), 10.0);
    hit(&mut world, goader, Some(rogue), 10.0);
    step(&mut world, &mut schedule);
    let top = table(&world, near).level(rogue);
    assert_eq!(
        taunt(&mut world, goader, 100.0),
        1,
        "the near table alone: the picky one's `with` refuses it"
    );
    assert_eq!(table(&world, near).top(), Some((goader, top + 1.0)));
    assert_eq!(table(&world, far).entries().count(), 0);
    assert_eq!(table(&world, picky).entries().count(), 0);
    assert_eq!(table(&world, goader).level(goader), 0.0, "never its own");
    taunt(&mut world, goader, 100.0);
    assert_eq!(
        table(&world, near).level(goader),
        top + 1.0,
        "again on top: nothing added"
    );
    hit(&mut world, near, Some(goader), 5.0);
    step(&mut world, &mut schedule);
    let own = table(&world, near).level(goader);
    assert!(own > table(&world, near).level(rogue) + 1.0);
    taunt(&mut world, goader, 100.0);
    assert_eq!(table(&world, near).level(goader), own, "never lowered");
    // A full table: its lowest replaced.
    world.insert(far, ThreatTable::new().with_most(1));
    hit(&mut world, far, Some(rogue), 3.0);
    step(&mut world, &mut schedule);
    assert_eq!(taunt(&mut world, goader, 600.0), 2);
    assert_eq!(ranked(&world, far), vec![goader]);
    let foe = member(&mut world, Vec2::new(0.0, 80.0), &["foe"]);
    assert_eq!(taunt(&mut world, foe, 30.0), 1, "a foe passes its `with`");
    assert_eq!(ranked(&world, picky), vec![foe]);
    let ghost = world.spawn();
    assert_eq!(taunt(&mut world, ghost, 1000.0), 0, "no centre: none");
}

#[test]
fn a_gone_entitys_entry_goes_at_the_next_step() {
    let (mut world, mut schedule) = rig();
    let warden = holder(&mut world, Vec2::ZERO, ThreatTable::new());
    let rogue = world.spawn();
    hit(&mut world, warden, Some(rogue), 10.0);
    step(&mut world, &mut schedule);
    world.despawn(rogue);
    let late = world.spawn();
    hit(&mut world, warden, Some(late), 1.0);
    step(&mut world, &mut schedule);
    assert_eq!(ranked(&world, warden), vec![late]);
}

#[test]
fn the_table_round_trips_and_refuses_bad_values() {
    let table_of: ThreatTable = serde_json::from_value(json!({
        "near": 1, "radius": 160, "with": { "any": ["foe"] }
    }))
    .unwrap();
    assert_eq!(
        (
            table_of.damage(),
            table_of.near(),
            table_of.radius(),
            table_of.half_life(),
            table_of.most()
        ),
        (1.0, 1.0, 160.0, 4.0, 8)
    );
    assert_eq!(table_of.who(), Some(&foes()));
    let back: ThreatTable =
        serde_json::from_value(serde_json::to_value(&table_of).unwrap()).unwrap();
    assert_eq!(back, table_of);
    assert_eq!(
        serde_json::to_value(ThreatTable::new()).unwrap(),
        json!({ "damage": 1.0, "near": 0.0, "radius": 96.0, "half_life": 4.0, "most": 8 })
    );
    assert_eq!(
        ThreatTable::new().inspect_rows(),
        vec![
            ("top", "none".to_string()),
            ("held", "0 of 8".to_string()),
            (
                "rule",
                "damage 1, near 0, radius 96, half-life 4".to_string()
            ),
        ]
    );
    for (bad, why) in [
        (json!({ "damage": -1 }), "damage"),
        (json!({ "near": -0.5 }), "near"),
        (json!({ "radius": 0 }), "radius"),
        (json!({ "half_life": 0 }), "half_life"),
        (json!({ "most": 0 }), "most"),
        (json!({ "most": 65 }), "most"),
        (json!({ "most": 300 }), "most: must be 1 to 64 (got 300)"),
        (json!({ "pool": 1 }), "unknown field"),
    ] {
        let err = serde_json::from_value::<ThreatTable>(bad.clone())
            .unwrap_err()
            .to_string();
        assert!(err.contains(why), "{bad}: {err}");
    }
}
