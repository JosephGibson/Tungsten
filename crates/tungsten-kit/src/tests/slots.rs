use super::*;
use crate::ai::pattern::{CrowdCounts, Pattern, PatternEntry, PatternPlugin, explain_steer};
use crate::damage::health::Health;
use crate::foundation::tags::{Tags, TagsPlugin};
use crate::lifecycle::ended::Despawning;
use crate::lifecycle::hit_stop::{HitStopPlugin, hit_stop};
use crate::motion::top_down::{TopDownMover, TopDownMoverPlugin};
use crate::nav::navigator::NavPlugin;
use crate::present::facing::Facing;
use serde_json::json;
use tungsten_core::physics::{PhysicsPlugin, Position, Velocity};
use tungsten_core::script::ScriptHooks;
use tungsten_core::{CommandBuffer, DataRegistry, Plugin, Schedule, Stage, TilemapRegistry, Time};

const DT: f32 = 1.0 / 60.0;

fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TagsPlugin::new()
        .with_tags(["prey", "hunter", "lead"].map(String::from))
        .build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    NavPlugin.build(&mut schedule, &mut world);
    PatternPlugin.build(&mut schedule, &mut world);
    HitStopPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    entry(
        &mut world,
        "ring",
        json!({ "contributors": [
            { "surround": { "of": { "nearest": { "any": ["prey"] } }, "wait": 100 } },
        ] }),
    );
    entry(
        &mut world,
        "rank",
        json!({ "contributors": [{ "formation": { "of": { "nearest": { "any": ["lead"] } } } }] }),
    );
    entry(
        &mut world,
        "chase",
        json!({ "contributors": [{ "seek": { "of": { "nearest": { "any": ["prey"] } } } }] }),
    );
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

/// A bodiless 120 px/s hunter at `at` of the `patterns` entry `id`.
fn holder(world: &mut World, at: Vec2, id: &str) -> Entity {
    world.spawn_with((
        Position(at),
        TopDownMover::new(120.0),
        Pattern::new(id),
        Tags::new(["hunter"]),
    ))
}

/// Prey at `at` with `surround`.
fn prey(world: &mut World, at: Vec2, surround: Surround) -> Entity {
    world.spawn_with((Position(at), Tags::new(["prey"]), surround))
}

fn at(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).unwrap().0
}

/// `holder`'s (anchor, ring, slot).
fn held(world: &World, holder: Entity) -> Option<(Entity, u8, u16)> {
    slot_of(world, holder).map(|held| (held.anchor(), held.ring(), held.slot()))
}

#[test]
fn a_holder_takes_the_free_slot_nearest_it_and_seeks_its_point() {
    let (mut world, mut schedule) = rig();
    let target = prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(4, 40.0)]),
    );
    // Slot 1 stands south (+y) of the target, slot 0 east.
    let south = holder(&mut world, Vec2::new(200.0, 320.0), "ring");
    let east = holder(&mut world, Vec2::new(330.0, 200.0), "ring");
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, south), Some((target, 0, 1)));
    assert_eq!(held(&world, east), Some((target, 0, 0)));
    let slot = slot_of(&world, south).unwrap();
    assert_eq!(slot.kind(), SlotKind::Surround);
    assert!(
        slot.point().abs_diff_eq(Vec2::new(200.0, 240.0), 1e-3),
        "{slot:?}"
    );
    steps(&mut world, &mut schedule, 180);
    assert!(at(&world, south).distance(Vec2::new(200.0, 240.0)) < 2.0);
    assert!(at(&world, east).distance(Vec2::new(240.0, 200.0)) < 2.0);
    assert_eq!(held(&world, south), Some((target, 0, 1)), "kept");
    let probed = ScriptHooks::read_probe(&world, "pattern", &json!({ "entity": south.id() }));
    let probed = probed.unwrap();
    assert_eq!(
        (
            &probed["slot"]["of"],
            &probed["slot"]["ring"],
            &probed["slot"]["slot"]
        ),
        (&json!("surround"), &json!(0), &json!(1)),
        "{probed}"
    );
}

#[test]
fn ties_go_to_the_inner_ring_and_then_the_lower_index() {
    let (mut world, mut schedule) = rig();
    // The outer ring first: the tie goes by radius, not by place.
    let target = prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(4, 60.0), SurroundRing::new(4, 20.0)]),
    );
    // 20 px from both rings' slot 0.
    let between = holder(&mut world, Vec2::new(240.0, 200.0), "ring");
    // At the centre: the inner ring's free slots 1 to 3 all 20 px off.
    let centre = holder(&mut world, Vec2::new(200.0, 200.0), "ring");
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, between), Some((target, 1, 0)));
    assert_eq!(held(&world, centre), Some((target, 1, 1)));
}

#[test]
fn a_holder_holds_one_slot_in_all() {
    let (mut world, mut schedule) = rig();
    entry(
        &mut world,
        "both",
        json!({ "contributors": [
            { "surround": { "of": { "nearest": { "any": ["prey"] } } } },
            { "formation": { "of": { "nearest": { "any": ["lead"] } } } },
        ] }),
    );
    let target = prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(4, 40.0)]),
    );
    let lead = world.spawn_with((
        Position(Vec2::new(100.0, 100.0)),
        Tags::new(["lead"]),
        Formation::new([Vec2::new(-24.0, 0.0), Vec2::new(-48.0, 0.0)]),
    ));
    let both = holder(&mut world, Vec2::new(150.0, 150.0), "both");
    step(&mut world, &mut schedule);
    let slots = world.resource::<Slots>();
    assert_eq!(
        (slots.len(), slots.about(target), slots.about(lead)),
        (1, 1, 0)
    );
    assert_eq!(slot_of(&world, both).unwrap().kind(), SlotKind::Surround);
    // The same holder switched to a formation: its surround's slot goes.
    world.get_mut::<Pattern>(both).unwrap().set_entry("rank");
    step(&mut world, &mut schedule);
    let slots = world.resource::<Slots>();
    assert_eq!(
        (slots.len(), slots.about(target), slots.about(lead)),
        (1, 0, 1)
    );
    assert_eq!(held(&world, both), Some((lead, 0, 0)));
}

#[test]
fn a_holder_or_an_anchor_that_leaves_drops_its_slots() {
    let (mut world, mut schedule) = rig();
    let target = prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(4, 40.0)]),
    );
    let ending = holder(&mut world, Vec2::new(300.0, 200.0), "ring");
    let dying = holder(&mut world, Vec2::new(200.0, 300.0), "ring");
    let staying = holder(&mut world, Vec2::new(100.0, 200.0), "ring");
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Slots>().len(), 3);
    world.insert(ending, Despawning);
    let dead: Health = serde_json::from_value(json!({ "max": 10.0, "current": 0.0 })).unwrap();
    world.insert(dying, dead);
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, ending), None);
    assert_eq!(held(&world, dying), None);
    assert!(held(&world, staying).is_some());
    // The anchor without its surround: the slot goes, and the holder
    // keeps its range.
    let surround = world.remove_component::<Surround>(target).unwrap();
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, staying), None);
    world.insert(target, surround);
    step(&mut world, &mut schedule);
    assert!(held(&world, staying).is_some(), "taken again");
    // The anchor gone.
    world.despawn(target);
    step(&mut world, &mut schedule);
    assert!(world.resource::<Slots>().is_empty());
}

#[test]
fn a_slot_past_its_anchors_shrunken_ring_drops() {
    let (mut world, mut schedule) = rig();
    let target = prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(4, 40.0)]),
    );
    let north = holder(&mut world, Vec2::new(200.0, 80.0), "ring");
    let west = holder(&mut world, Vec2::new(80.0, 200.0), "ring");
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, north), Some((target, 0, 3)));
    assert_eq!(held(&world, west), Some((target, 0, 2)));
    // Stopped, the west one is not gathered: the drop alone frees it.
    hit_stop(&mut world, west, 1.0);
    world.insert(target, Surround::new([SurroundRing::new(2, 40.0)]));
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, west), None);
    assert_eq!(
        held(&world, north),
        Some((target, 0, 0)),
        "east and west tie: the lower"
    );
}

#[test]
fn a_holder_whose_pattern_stops_naming_a_surround_drops_its_slot() {
    let (mut world, mut schedule) = rig();
    prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(4, 40.0)]),
    );
    let switched = holder(&mut world, Vec2::new(300.0, 200.0), "ring");
    let stripped = holder(&mut world, Vec2::new(100.0, 200.0), "ring");
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Slots>().len(), 2);
    world
        .get_mut::<Pattern>(switched)
        .unwrap()
        .set_entry("chase");
    world.remove_component::<Pattern>(stripped);
    step(&mut world, &mut schedule);
    assert!(world.resource::<Slots>().is_empty());
}

#[test]
fn a_holder_whose_target_resolves_elsewhere_moves_its_slot() {
    let (mut world, mut schedule) = rig();
    let near = prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(4, 40.0)]),
    );
    let far = prey(
        &mut world,
        Vec2::new(900.0, 200.0),
        Surround::new([SurroundRing::new(4, 40.0)]),
    );
    let hunter = holder(&mut world, Vec2::new(300.0, 200.0), "ring");
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, hunter).map(|(anchor, ..)| anchor), Some(near));
    world.get_mut::<Position>(near).unwrap().0 = Vec2::new(-900.0, 200.0);
    world.get_mut::<Position>(far).unwrap().0 = Vec2::new(400.0, 200.0);
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, hunter).map(|(anchor, ..)| anchor), Some(far));
    let slots = world.resource::<Slots>();
    assert_eq!((slots.len(), slots.about(near)), (1, 0));
}

#[test]
fn a_stopped_holder_keeps_its_slot() {
    let (mut world, mut schedule) = rig();
    let target = prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(2, 40.0)]),
    );
    let stopped = holder(&mut world, Vec2::new(300.0, 200.0), "ring");
    step(&mut world, &mut schedule);
    assert_eq!(held(&world, stopped), Some((target, 0, 0)));
    hit_stop(&mut world, stopped, 1.0);
    // Nearer the stopped holder's slot than it, and still not given it.
    let late = holder(&mut world, Vec2::new(250.0, 200.0), "ring");
    steps(&mut world, &mut schedule, 30);
    assert_eq!(held(&world, stopped), Some((target, 0, 0)));
    assert_eq!(held(&world, late), Some((target, 0, 1)));
}

#[test]
fn a_formation_turns_with_its_anchors_heading() {
    let (mut world, mut schedule) = rig();
    let lead = world.spawn_with((
        Position(Vec2::new(200.0, 100.0)),
        Velocity(Vec2::new(60.0, 0.0)),
        Tags::new(["lead"]),
        Formation::new([Vec2::new(-30.0, 0.0)]),
    ));
    let follower = holder(&mut world, Vec2::new(100.0, 100.0), "rank");
    let point = |world: &World| slot_of(world, follower).unwrap().point();
    step(&mut world, &mut schedule);
    assert!(
        point(&world).abs_diff_eq(Vec2::new(170.0, 100.0), 1e-3),
        "east"
    );
    world.get_mut::<Velocity>(lead).unwrap().0 = Vec2::new(0.0, 60.0);
    step(&mut world, &mut schedule);
    assert!(
        point(&world).abs_diff_eq(Vec2::new(200.0, 70.0), 1e-3),
        "south"
    );
    // Standing, it turns by its facing; its last heading stays after.
    world.get_mut::<Velocity>(lead).unwrap().0 = Vec2::ZERO;
    let mut facing = Facing::new();
    facing.face(Vec2::new(-1.0, 0.0));
    world.insert(lead, facing);
    step(&mut world, &mut schedule);
    assert!(
        point(&world).abs_diff_eq(Vec2::new(230.0, 100.0), 1e-3),
        "west"
    );
    world.remove_component::<Facing>(lead);
    step(&mut world, &mut schedule);
    assert!(
        point(&world).abs_diff_eq(Vec2::new(230.0, 100.0), 1e-3),
        "kept"
    );
    assert_eq!(held(&world, follower), Some((lead, 0, 0)));
}

#[test]
fn a_holder_with_no_free_slot_keeps_its_range_at_wait() {
    let (mut world, mut schedule) = rig();
    let target = prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(1, 30.0)]),
    );
    let first = holder(&mut world, Vec2::new(260.0, 200.0), "ring");
    let waiting = holder(&mut world, Vec2::new(600.0, 200.0), "ring");
    steps(&mut world, &mut schedule, 240);
    assert_eq!(held(&world, first), Some((target, 0, 0)));
    assert_eq!(held(&world, waiting), None);
    let away = at(&world, waiting).distance(Vec2::new(200.0, 200.0));
    // `wait` 100, kept within 16 px either way.
    assert!((80.0..=120.0).contains(&away), "{away}");
    assert!(at(&world, first).distance(Vec2::new(230.0, 200.0)) < 2.0);
}

#[test]
fn a_restore_drops_every_slot() {
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Marker;

    let (mut world, mut schedule) = rig();
    let target = prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(4, 40.0)]),
    );
    save::name(&mut world, target, None, "target").unwrap();
    let hunter = holder(&mut world, Vec2::new(300.0, 200.0), "ring");
    save::name(&mut world, hunter, None, "hunter").unwrap();
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<Slots>().len(), 1);
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Marker,)).unwrap();
    assert!(world.resource::<Slots>().is_empty());
}

#[test]
fn explain_steer_reserves_nothing_and_slotted_counts_the_slots_held() {
    let (mut world, mut schedule) = rig();
    prey(
        &mut world,
        Vec2::new(200.0, 200.0),
        Surround::new([SurroundRing::new(2, 40.0)]),
    );
    let first = holder(&mut world, Vec2::new(300.0, 200.0), "ring");
    let record = explain_steer(&world, first).unwrap();
    assert!(record.winner.is_some(), "it would seek its slot");
    assert!(world.resource::<Slots>().is_empty());
    holder(&mut world, Vec2::new(100.0, 200.0), "ring");
    let third = holder(&mut world, Vec2::new(200.0, 400.0), "ring");
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<CrowdCounts>().slotted(), 2);
    assert_eq!(held(&world, third), None);
    world.despawn(first);
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<CrowdCounts>().slotted(), 2);
    assert!(held(&world, third).is_some(), "the freed slot taken");
    let holders: Vec<Entity> = world
        .query::<(Entity, &Pattern)>()
        .map(|(entity, _)| entity)
        .collect();
    for entity in holders {
        world.despawn(entity);
    }
    step(&mut world, &mut schedule);
    assert_eq!(world.resource::<CrowdCounts>().slotted(), 0);
    assert!(world.resource::<Slots>().is_empty());
}

#[test]
fn the_data_forms_refuse_past_their_bounds() {
    let ring = |value: serde_json::Value| serde_json::from_value::<SurroundRing>(value);
    assert_eq!(
        ring(json!({ "slots": 8, "radius": 40 })).unwrap(),
        SurroundRing::new(8, 40.0)
    );
    assert!(ring(json!({ "slots": 0, "radius": 40 })).is_err());
    assert!(ring(json!({ "slots": 65, "radius": 40 })).is_err());
    assert!(ring(json!({ "slots": 8, "radius": 0 })).is_err());
    assert!(ring(json!({ "slots": 8, "radius": 40, "spin": 1 })).is_err());
    let surround = |rings: usize| {
        serde_json::from_value::<Surround>(json!({
            "rings": vec![json!({ "slots": 4, "radius": 40 }); rings],
        }))
    };
    assert!(surround(0).is_err());
    assert_eq!(surround(4).unwrap().rings().len(), 4);
    assert!(surround(5).is_err());
    let formation = |slots: usize| {
        serde_json::from_value::<Formation>(json!({ "slots": vec![[-24.0, 0.0]; slots] }))
    };
    assert!(formation(0).is_err());
    assert_eq!(formation(32).unwrap().slots().len(), 32);
    assert!(formation(33).is_err());
    let entry = |contributor: serde_json::Value| {
        serde_json::from_value::<PatternEntry>(json!({ "contributors": [contributor] }))
    };
    assert!(entry(json!({ "surround": { "of": { "source": {} } } })).is_ok());
    assert!(entry(json!({ "surround": { "of": { "source": {} }, "wait": 0 } })).is_err());
    assert!(entry(json!({ "formation": { "of": { "source": {} }, "arrive": -1 } })).is_err());
}
