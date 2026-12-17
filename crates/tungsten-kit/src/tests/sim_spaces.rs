//! Spaces as kit tests (redo 8.9).

use super::*;
use serde_json::{Value, json};
use tungsten_core::save::{capture_world, restore_world};
use tungsten_core::{
    CommandBuffer, DataRegistry, EventQueue, PrefabData, PrefabRegistry, Room, Stage, Tileset, Time,
};

use crate::damage::effects::EffectsPlugin;
use crate::foundation::spans::Motion;
use crate::foundation::stats::{StatBoundsList, StatId, StatsPlugin};
use crate::foundation::tags::TagsPlugin;
use crate::sim::{Calendar, SimClock, SimPlugin};

const STEP: f32 = 1.0 / 60.0;
const HOUR: u64 = 3_600_000;
const MINUTE: u64 = 60_000;

/// What a restored spawn takes, as a state's marker.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// The declarations the tests read: a space's temperature approaching its
/// target at its exchange, the target its parent's temperature, its
/// occupants crowded above 3, and a holder's felt temperature its space's.
fn declarations() -> Value {
    json!({
        "temperature": { "min": -50, "max": 80, "approach": { "target": "temperature_target", "rate": "exchange" } },
        "temperature_target": { "min": -50, "max": 80, "from": { "space": "temperature" } },
        "exchange": { "min": 0, "max": 10 },
        "occupants": { "min": 0, "max": 1000, "bands": [{ "above": 3, "grant": ["space.crowded"] }] },
        "felt": { "min": -50, "max": 80, "from": { "space": "temperature" } },
        "fuel": { "min": 0, "max": 10, "rate": "burn", "bands": [{ "below": 0, "grant": ["fire.out"] }] },
        "burn": { "min": -10, "max": 10 }
    })
}

/// A World with tags, stats, effects, the sim (`sim` its plugin) and the
/// spaces, a world minute a step on a calendar of a constant 4 °C, the
/// effects `in_enclosed` and `lit`.
fn rig_with(sim: SimPlugin) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new()
        .with_tags([
            "space.enclosed",
            "space.crowded",
            "in.enclosed",
            "fire.lit",
            "fire.out",
        ])
        .build(&mut schedule, &mut world);
    StatsPlugin::new().build(&mut schedule, &mut world);
    EffectsPlugin.build(&mut schedule, &mut world);
    sim.with_calendar("days").build(&mut schedule, &mut world);
    SpacesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let calendar: Calendar = serde_json::from_value(json!({
        "ratio": 3600, "seasons": [{ "name": "winter", "days": 30, "mean": 4 }]
    }))
    .unwrap();
    let list: StatBoundsList = serde_json::from_value(declarations()).unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert("decl", list);
    for (id, effect) in [
        ("in_enclosed", json!({ "grant": ["in.enclosed"] })),
        ("lit", json!({ "grant": ["fire.lit"] })),
    ] {
        let effect: Effect = serde_json::from_value(effect).unwrap();
        world.resource_mut::<DataRegistry>().insert(id, effect);
    }
    (world, schedule)
}

fn rig() -> (World, Schedule) {
    rig_with(SimPlugin::new())
}

fn step(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(STEP);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    world.flush_events();
}

fn now(world: &World) -> u64 {
    world.resource::<SimClock>().now()
}

fn until(world: &mut World, schedule: &mut Schedule, t: u64) {
    while now(world) < t {
        step(world, schedule);
    }
}

/// Stats bounded as the declarations bound them, as a scene's load does.
fn stats(pairs: &[(&str, f32)]) -> Stats {
    let declared = declarations();
    let mut stats = Stats::new();
    for &(name, value) in pairs {
        stats = stats.with(name, value);
        let bound = |key: &str| declared[name][key].as_f64().map(|v| v as f32);
        if let (Some(min), Some(max)) = (bound("min"), bound("max")) {
            stats = stats.with_bounds(name, min, max);
        }
    }
    stats
}

/// A space of `rect` with `pairs` of stats and the occupant status
/// `in_enclosed`.
fn space(world: &mut World, rect: [f32; 4], pairs: &[(&str, f32)]) -> Entity {
    let space =
        Space::new(SpaceShape::Rect(rect)).with_occupant_statuses([DataRef::by_id("in_enclosed")]);
    world.spawn_with((
        space,
        stats(pairs),
        Tags::new(["space.enclosed"]),
        SimState::new(),
    ))
}

/// A holder at `at`, with a felt temperature, on a 0-minute phase.
fn walker(world: &mut World, at: Vec2) -> Entity {
    world.spawn_with((
        Transform::from_position(at),
        stats(&[("felt", 0.0)]),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ))
}

fn put(world: &mut World, entity: Entity, at: Vec2) {
    world.get_mut::<Transform>(entity).unwrap().position = at;
}

fn tagged(world: &World, entity: Entity, tag: &str) -> bool {
    world.get::<Tags>(entity).is_some_and(|tags| tags.has(tag))
}

fn outdoors(world: &World) -> Entity {
    world.resource::<SpaceIndex>().outdoors.unwrap()
}

#[test]
fn the_space_component_checks_its_shape_stats_and_statuses() {
    for (shape, ok) in [
        (json!({ "rect": [0, 0, 64, 48] }), true),
        (json!({ "rect": [0, 0, 0, 48] }), false),
        (json!({ "polygon": [[0, 0], [10, 0], [0, 10]] }), true),
        (json!({ "polygon": [[0, 0], [10, 0]] }), false),
        (json!({ "place": "inn.hall" }), true),
        (json!({ "place": "hall" }), false),
    ] {
        let shape: SpaceShape = serde_json::from_value(shape.clone()).unwrap();
        assert_eq!(shape.check().is_ok(), ok, "{shape:?}");
    }
    assert!(
        serde_json::from_value::<SpaceShape>(json!({ "rect": [0, 0, 1, 1], "place": "a.b" }))
            .is_err()
    );
    assert!(serde_json::from_value::<SpaceShape>(json!({ "circle": 3 })).is_err());
    let (world, _) = rig();
    let def = |value: Value| -> SpaceDef { serde_json::from_value(value).unwrap() };
    let good = def(json!({
        "shape": { "rect": [0, 0, 64, 48] }, "tags": ["space.enclosed"],
        "stats": { "temperature": 6, "exchange": 0.5 }, "occupant_statuses": ["in_enclosed"]
    }));
    assert!(check_space(&good, &world).is_ok());
    for (bad, field) in [
        (json!({ "shape": { "rect": [0, 0, -1, 48] } }), "shape"),
        (
            json!({ "shape": { "rect": [0, 0, 64, 48] }, "tags": ["space.nowhere"] }),
            "tags.0",
        ),
        (
            json!({ "shape": { "rect": [0, 0, 64, 48] }, "stats": { "Heat": 1 } }),
            "stats.Heat",
        ),
        (
            json!({ "shape": { "rect": [0, 0, 64, 48] }, "occupant_statuses": ["in_attic"] }),
            "occupant_statuses.0",
        ),
    ] {
        let error = check_space(&def(bad.clone()), &world).unwrap_err();
        assert_eq!(error.field, field, "{bad}: {error:?}");
    }
    assert!(
        serde_json::from_value::<SpaceDef>(
            json!({ "shape": { "rect": [0, 0, 1, 1] }, "doors": 2 })
        )
        .is_err()
    );
    // A contribution's filter names declared tags.
    let contributes: Contributes = serde_json::from_value(json!({
        "lines": [{ "stat": "temperature_target", "modifier": { "add": 14 }, "while": { "all": ["fire.lit"] } }]
    }))
    .unwrap();
    assert_eq!(contributes.len(), 1);
    // The outdoors comes at the first pass that finds a holder, once.
    let (mut world, mut schedule) = rig();
    walker(&mut world, Vec2::new(-20.0, 10.0));
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    let outdoors: Vec<Entity> = world
        .query::<(Entity, &Space)>()
        .filter(|(_, space)| space.is_outdoors())
        .map(|(entity, _)| entity)
        .collect();
    assert_eq!(outdoors.len(), 1);
}

#[test]
fn space_at_finds_the_innermost_space_by_depth_area_and_id() {
    let (mut world, mut schedule) = rig();
    let hall = space(&mut world, [0.0, 0.0, 200.0, 200.0], &[]);
    let closet = space(&mut world, [10.0, 10.0, 30.0, 30.0], &[]);
    let east = space(&mut world, [100.0, 100.0, 40.0, 40.0], &[]);
    let twin = space(&mut world, [100.0, 100.0, 40.0, 40.0], &[]);
    let nook = space(&mut world, [110.0, 110.0, 10.0, 10.0], &[]);
    let wedge = world.spawn_with((
        Space::new(SpaceShape::Polygon(vec![
            [300.0, 0.0],
            [400.0, 0.0],
            [300.0, 100.0],
        ])),
        Stats::new(),
        Tags::new([] as [&str; 0]),
        SimState::new(),
    ));
    step(&mut world, &mut schedule);
    let at = |world: &World, x: f32, y: f32| space_at(world, Vec2::new(x, y));
    assert_eq!(at(&world, 5.0, 5.0), Some(hall));
    assert_eq!(at(&world, 20.0, 20.0), Some(closet), "deeper wins");
    assert_eq!(
        at(&world, 130.0, 130.0),
        Some(east),
        "an equal shape: the first by save order"
    );
    assert_eq!(at(&world, 115.0, 115.0), Some(nook), "the deepest");
    assert_eq!(at(&world, 310.0, 10.0), Some(wedge));
    assert_eq!(
        at(&world, 390.0, 90.0),
        Some(outdoors(&world)),
        "outside the wedge's slope"
    );
    assert_eq!(at(&world, 199.9, 199.9), Some(hall));
    assert_eq!(
        at(&world, 200.0, 5.0),
        Some(outdoors(&world)),
        "the right edge is out"
    );
    // Parents: the closet's is the hall, the hall's the outdoors.
    let index = world.resource::<SpaceIndex>();
    assert_eq!(index.find(closet).unwrap().parent, Some(hall));
    assert_eq!(
        index.find(nook).unwrap().depth,
        4,
        "inside the hall and both equal rooms"
    );
    assert_eq!(index.find(hall).unwrap().parent, Some(outdoors(&world)));
    let _ = twin;
}

#[test]
fn membership_enters_and_leaves_without_a_body_and_applies_occupant_statuses() {
    let (mut world, mut schedule) = rig();
    let shack = space(&mut world, [0.0, 0.0, 64.0, 48.0], &[]);
    let oda = walker(&mut world, Vec2::new(-20.0, 10.0));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(outdoors(&world)));
    assert!(!tagged(&world, oda, "in.enclosed"));
    put(&mut world, oda, Vec2::new(10.0, 10.0));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(shack));
    assert!(
        tagged(&world, oda, "in.enclosed"),
        "the shack's occupant status"
    );
    let entered: Vec<SpaceEntered> = world
        .resource::<EventQueue<SpaceEntered>>()
        .iter()
        .copied()
        .collect();
    assert!(entered.contains(&SpaceEntered {
        entity: oda,
        space: shack
    }));
    put(&mut world, oda, Vec2::new(80.0, 10.0));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(outdoors(&world)));
    assert!(!tagged(&world, oda, "in.enclosed"), "ended on leaving");
    let exited: Vec<SpaceExited> = world
        .resource::<EventQueue<SpaceExited>>()
        .iter()
        .copied()
        .collect();
    assert!(exited.contains(&SpaceExited {
        entity: oda,
        space: shack
    }));
    assert!(!world.has::<tungsten_core::RigidBody>(oda), "no body");
}

#[test]
fn a_holder_in_a_gone_holders_slot_is_checked_at_once() {
    let (mut world, mut schedule) = rig();
    let shack = space(&mut world, [0.0, 0.0, 64.0, 48.0], &[]);
    let oda = walker(&mut world, Vec2::new(10.0, 10.0));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(shack));
    // Its slot taken by a holder standing where it stood: the slot's last
    // check was another holder's (A17's merge reads the generation).
    world.despawn(oda);
    let ivo = walker(&mut world, Vec2::new(10.0, 10.0));
    assert_eq!(ivo.id(), oda.id(), "the slot reused");
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, ivo), Some(shack));
    assert!(tagged(&world, ivo, "in.enclosed"));
}

#[test]
fn the_outdoors_space_waits_for_a_holder() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    crate::KitPlugins::set().build(&mut schedule, &mut world);
    crate::sim::SimPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    for _ in 0..120 {
        step(&mut world, &mut schedule);
    }
    assert_eq!(world.entity_count(), 0, "no holder, no outdoors");
    assert!(world.resource::<SpaceIndex>().outdoors.is_none());
    let oda = walker(&mut world, Vec2::new(-20.0, 10.0));
    step(&mut world, &mut schedule);
    assert_eq!(world.entity_count(), 2, "the holder and the outdoors");
    assert_eq!(space_of(&world, oda), Some(outdoors(&world)));
}

#[test]
fn crossing_an_edge_inside_one_cell_or_moving_a_space_changes_membership() {
    let (mut world, mut schedule) = rig();
    let shack = space(&mut world, [10.0, 10.0, 20.0, 20.0], &[]);
    let oda = walker(&mut world, Vec2::new(31.0, 15.0));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(outdoors(&world)));
    // Two pixels inside one 64-pixel cell: the exact shape decides.
    put(&mut world, oda, Vec2::new(29.0, 15.0));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(shack));
    // A space moved: every holder looks again, standing still.
    world.get_mut::<Space>(shack).unwrap().shape =
        Some(SpaceShape::Rect([100.0, 100.0, 20.0, 20.0]));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(outdoors(&world)));
    world.get_mut::<Space>(shack).unwrap().shape = Some(SpaceShape::Rect([20.0, 0.0, 20.0, 40.0]));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(shack));
    // A space gone: its holders are outdoors.
    world.despawn(shack);
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(outdoors(&world)));
}

#[test]
fn occupants_count_and_their_bands_grant_crowded() {
    let (mut world, mut schedule) = rig();
    let inn = space(&mut world, [0.0, 0.0, 100.0, 100.0], &[("occupants", 0.0)]);
    let guests: Vec<Entity> = (0..4)
        .map(|i| walker(&mut world, Vec2::new(200.0 + i as f32, 0.0)))
        .collect();
    step(&mut world, &mut schedule);
    let count = |world: &World| world.get::<Stats>(inn).unwrap().base("occupants").unwrap();
    for (i, &guest) in guests.iter().enumerate() {
        put(&mut world, guest, Vec2::new(10.0 + i as f32, 10.0));
        step(&mut world, &mut schedule);
        step(&mut world, &mut schedule);
        assert_eq!(count(&world), (i + 1) as f32);
        assert_eq!(
            tagged(&world, inn, "space.crowded"),
            i + 1 >= 3,
            "{} inside",
            i + 1
        );
    }
    // One leaves: 3 still crowded, 2 not.
    put(&mut world, guests[0], Vec2::new(500.0, 0.0));
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert_eq!(count(&world), 3.0);
    assert!(tagged(&world, inn, "space.crowded"));
    world.despawn(guests[1]);
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert_eq!(count(&world), 2.0);
    assert!(!tagged(&world, inn, "space.crowded"));
}

/// A stove at `at`, with `fuel` burning a fuel an hour and its line on its
/// space's target while it is lit and not out.
fn stove(world: &mut World, at: Vec2, fuel: f32) -> Entity {
    let contributes: Contributes = serde_json::from_value(json!({
        "lines": [{ "stat": "temperature_target", "modifier": { "add": 14 },
                    "while": { "all": ["fire.lit"], "none": ["fire.out"] } }]
    }))
    .unwrap();
    world.spawn_with((
        Transform::from_position(at),
        contributes,
        stats(&[("fuel", fuel), ("burn", -1.0)]),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(0.0),
    ))
}

/// `entity`'s span of `stat`.
fn span(world: &World, entity: Entity, stat: &str) -> crate::foundation::spans::Span {
    *world
        .get::<SimState>(entity)
        .unwrap()
        .span_of(StatId::of(stat))
        .unwrap()
}

#[test]
fn a_spaces_temperature_approaches_its_parents_with_contributions() {
    let (mut world, mut schedule) = rig();
    let shack = space(
        &mut world,
        [0.0, 0.0, 100.0, 100.0],
        &[
            ("temperature", 6.0),
            ("temperature_target", 0.0),
            ("exchange", 0.5),
        ],
    );
    let closet = space(
        &mut world,
        [10.0, 10.0, 20.0, 20.0],
        &[
            ("temperature", 10.0),
            ("temperature_target", 0.0),
            ("exchange", 1.0),
        ],
    );
    let heater = stove(&mut world, Vec2::new(60.0, 60.0), 10.0);
    step(&mut world, &mut schedule);
    // The shack approaches the outdoors' 4 °C at 0.5 an hour.
    until(&mut world, &mut schedule, HOUR);
    step(&mut world, &mut schedule);
    let at_hour = span(&world, shack, "temperature").value_at(HOUR);
    assert!(
        (at_hour - (4.0 + 2.0 * (-0.5_f64).exp())).abs() < 1e-9,
        "{at_hour}"
    );
    // The closet approaches the shack's moving temperature on the grid.
    let closet_span = span(&world, closet, "temperature");
    assert_eq!(closet_span.t0 % (15 * MINUTE), 0, "a grid point");
    assert!(
        matches!(closet_span.motion, Motion::Approach { target, .. } if (target - span(&world, shack, "temperature").value_at(closet_span.t0)).abs() < 1e-9)
    );
    // The stove lit: its line on the shack's target from that minute.
    EffectRequest::new(heater, DataRef::by_id("lit")).apply(&mut world);
    let lit_at = now(&world);
    step(&mut world, &mut schedule);
    let shack_span = span(&world, shack, "temperature");
    assert_eq!(shack_span.t0, lit_at);
    assert!(
        matches!(shack_span.motion, Motion::Approach { target, .. } if target == 18.0),
        "{shack_span:?}"
    );
    assert_eq!(
        world.get::<Stats>(shack).unwrap().get("temperature_target"),
        Some(18.0)
    );
}

#[test]
fn a_contributor_settles_on_a_stat_its_space_lacks_and_lines_in_another_order() {
    let (mut world, mut schedule) = rig();
    let shack = space(
        &mut world,
        [0.0, 0.0, 100.0, 100.0],
        &[("exchange", 0.5), ("burn", 0.0)],
    );
    // Lines in the reverse of the shack's stat order, and a line on a stat
    // the outdoors lacks: each read as a change at every pass, the holder
    // and its space marking each other at one world time forever.
    let inside: Contributes = serde_json::from_value(json!({ "lines": [
        { "stat": "burn", "modifier": { "add": 2 } },
        { "stat": "exchange", "modifier": { "add": 1 } }
    ] }))
    .unwrap();
    let outside: Contributes = serde_json::from_value(json!({ "lines": [
        { "stat": "burn", "modifier": { "add": 2 } }
    ] }))
    .unwrap();
    for (contributes, at) in [
        (inside, Vec2::new(50.0, 50.0)),
        (outside, Vec2::new(-50.0, 50.0)),
    ] {
        world.spawn_with((
            Transform::from_position(at),
            contributes,
            stats(&[]),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(0.0),
        ));
    }
    for _ in 0..3 {
        step(&mut world, &mut schedule);
    }
    let held = world.get::<Stats>(shack).unwrap();
    assert_eq!(held.get("burn"), Some(2.0));
    assert_eq!(held.get("exchange"), Some(1.5));
    let open = world.get::<Stats>(outdoors(&world)).unwrap();
    assert_eq!(open.get("burn"), None, "nothing to take it");
}

#[test]
fn a_contributors_band_reaches_its_space_at_the_crossings_time() {
    let (mut world, mut schedule) = rig();
    let shack = space(
        &mut world,
        [0.0, 0.0, 100.0, 100.0],
        &[
            ("temperature", 6.0),
            ("temperature_target", 0.0),
            ("exchange", 0.5),
        ],
    );
    let heater = stove(&mut world, Vec2::new(50.0, 50.0), 3.0);
    step(&mut world, &mut schedule);
    EffectRequest::new(heater, DataRef::by_id("lit")).apply(&mut world);
    step(&mut world, &mut schedule);
    assert_eq!(
        world.get::<Stats>(shack).unwrap().get("temperature_target"),
        Some(18.0)
    );
    // The fuel, 3 burning 1 an hour from its start at 0, is out at 3:00;
    // the shack's target drops then, not at the next step.
    until(&mut world, &mut schedule, 3 * HOUR + 5 * MINUTE);
    assert!(tagged(&world, heater, "fire.out"));
    let shack_span = span(&world, shack, "temperature");
    assert_eq!(shack_span.t0, 3 * HOUR, "the crossing's time");
    assert!(
        matches!(shack_span.motion, Motion::Approach { target, .. } if target == 4.0),
        "{shack_span:?}"
    );
    assert_eq!(
        world.get::<Stats>(shack).unwrap().get("temperature_target"),
        Some(4.0)
    );
}

#[test]
fn a_deferred_occupant_reads_its_spaces_kept_spans() {
    // One World a holder a step, one with every holder each step: the
    // occupants read the shack at their own events' times either way.
    let run = |sim: SimPlugin| {
        let (mut world, mut schedule) = rig_with(sim);
        let shack = space(
            &mut world,
            [0.0, 0.0, 100.0, 100.0],
            &[
                ("temperature", 20.0),
                ("temperature_target", 0.0),
                ("exchange", 2.0),
            ],
        );
        let heater = stove(&mut world, Vec2::new(90.0, 90.0), 10.0);
        let guests: Vec<Entity> = (0..3)
            .map(|i| walker(&mut world, Vec2::new(10.0 + 10.0 * i as f32, 10.0)))
            .collect();
        step(&mut world, &mut schedule);
        until(&mut world, &mut schedule, 40 * MINUTE);
        EffectRequest::new(heater, DataRef::by_id("lit")).apply(&mut world);
        until(&mut world, &mut schedule, 3 * HOUR);
        crate::sim::settle_all(&mut world);
        let felt: Vec<(u64, u64)> = guests
            .iter()
            .map(|&guest| {
                let held = span(&world, guest, "felt");
                (held.t0, held.x0.to_bits())
            })
            .collect();
        let kept = world.get::<SimState>(shack).unwrap().kept.len();
        (felt, kept, span(&world, shack, "temperature"))
    };
    let (prompt, _, shack) = run(SimPlugin::new());
    let (deferred, kept, deferred_shack) = run(SimPlugin::new().with_budget(1));
    assert_eq!(deferred, prompt, "the same felt temperatures, bit for bit");
    assert_eq!(deferred_shack, shack);
    assert!(kept > 0, "the shack kept spans for them");
}

/// A holder at `at` with `pairs` of stats, on a `phase`-minute grid.
fn guest(world: &mut World, at: Vec2, pairs: &[(&str, f32)], phase: f32) -> Entity {
    world.spawn_with((
        Transform::from_position(at),
        stats(pairs),
        Tags::new([] as [&str; 0]),
        SimState::new().with_phase(phase),
    ))
}

/// A space of `rect` with `pairs` of stats on a `phase`-minute grid and, as
/// the outdoors, no occupant statuses, whose writers would settle a holder
/// again on its way in or out.
fn bare(world: &mut World, rect: [f32; 4], pairs: &[(&str, f32)], phase: f32) -> Entity {
    world.spawn_with((
        Space::new(SpaceShape::Rect(rect)),
        stats(pairs),
        Tags::new(["space.enclosed"]),
        SimState::new().with_phase(phase),
    ))
}

#[test]
fn a_holder_leaving_a_lagging_space_takes_its_event_first() {
    // One holder a step: the closet's 1:05 grid event waits behind two
    // guests' (spawned first, so first at one time) when the guest on the
    // hour leaves at 1:06. Settled before the closet, it took the closet's
    // mark at 1:05 after its last event at 1:00 (debug: `mark`'s assert;
    // release: its temperature approaching the 1:00 sample until 1:06).
    let run = |sim: SimPlugin| {
        let (mut world, mut schedule) = rig_with(sim);
        let warm = [
            ("temperature", 30.0),
            ("temperature_target", 0.0),
            ("exchange", 3.0),
        ];
        let leaving = guest(&mut world, Vec2::new(12.0, 12.0), &warm, 0.0);
        let staying: Vec<Entity> = (0..2)
            .map(|i| guest(&mut world, Vec2::new(14.0 + i as f32, 12.0), &warm, 5.0))
            .collect();
        bare(
            &mut world,
            [0.0, 0.0, 100.0, 100.0],
            &[
                ("temperature", 20.0),
                ("temperature_target", 0.0),
                ("exchange", 2.0),
            ],
            0.0,
        );
        let closet = bare(
            &mut world,
            [10.0, 10.0, 20.0, 20.0],
            &[
                ("temperature", 10.0),
                ("temperature_target", 0.0),
                ("exchange", 1.0),
            ],
            5.0,
        );
        until(&mut world, &mut schedule, HOUR + 5 * MINUTE);
        let lags = world.get::<SimState>(closet).unwrap().due() == Some(HOUR + 5 * MINUTE);
        put(&mut world, leaving, Vec2::new(150.0, 12.0));
        until(&mut world, &mut schedule, 2 * HOUR);
        crate::sim::settle_all(&mut world);
        let spans: Vec<_> = std::iter::once(leaving)
            .chain(staying)
            .map(|held| span(&world, held, "temperature"))
            .collect();
        (spans, lags)
    };
    let (prompt, waited) = run(SimPlugin::new());
    let (deferred, lagged) = run(SimPlugin::new().with_budget(1));
    assert!(lagged && !waited, "the closet's event waits on the budget");
    assert_eq!(deferred, prompt, "the same temperatures, bit for bit");
}

#[test]
fn a_lagging_contributor_leaving_its_space_marks_it_at_its_own_time() {
    // One holder a step: the stove's fuel out at 3:00 waits behind three
    // guests' grid events (spawned first, so first at one time) when it
    // leaves at 3:02. Settled after the shack, its line came off at 3:00
    // after the shack's last event (debug: `mark`'s assert; release: the
    // shack's target dropping at 3:02).
    let run = |sim: SimPlugin| {
        let (mut world, mut schedule) = rig_with(sim);
        let guests: Vec<Entity> = (0..3)
            .map(|i| walker(&mut world, Vec2::new(10.0 + 10.0 * i as f32, 10.0)))
            .collect();
        let shack = bare(
            &mut world,
            [0.0, 0.0, 100.0, 100.0],
            &[
                ("temperature", 6.0),
                ("temperature_target", 0.0),
                ("exchange", 0.5),
            ],
            0.0,
        );
        let heater = stove(&mut world, Vec2::new(50.0, 50.0), 3.0);
        step(&mut world, &mut schedule);
        EffectRequest::new(heater, DataRef::by_id("lit")).apply(&mut world);
        until(&mut world, &mut schedule, 3 * HOUR + MINUTE);
        let lags = world.get::<SimState>(heater).unwrap().due() == Some(3 * HOUR);
        put(&mut world, heater, Vec2::new(150.0, 50.0));
        until(&mut world, &mut schedule, 4 * HOUR);
        crate::sim::settle_all(&mut world);
        assert!(tagged(&world, heater, "fire.out"));
        let felt: Vec<_> = guests
            .iter()
            .map(|&held| span(&world, held, "felt"))
            .collect();
        (felt, span(&world, shack, "temperature"), lags)
    };
    let (prompt, shack, waited) = run(SimPlugin::new());
    let (deferred, deferred_shack, lagged) = run(SimPlugin::new().with_budget(1));
    assert!(lagged && !waited, "the stove's event waits on the budget");
    assert_eq!(
        deferred_shack, shack,
        "the shack's temperature, bit for bit"
    );
    assert_eq!(deferred, prompt, "the same felt temperatures, bit for bit");
}

#[test]
fn a_room_objects_space_takes_its_places_rect() {
    let (mut world, mut schedule) = rig();
    let mut prefabs = PrefabRegistry::new();
    let anchor: PrefabData = serde_json::from_value(json!({ "tag": "hall_anchor" })).unwrap();
    prefabs.insert("hall_anchor".to_string(), anchor);
    world.insert_resource(prefabs);
    let mut rooms = RoomRegistry::new();
    rooms.insert_tileset(
        "cave",
        Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "rock" }] }"#).unwrap(),
    );
    let room = Room::from_json(
        r#"{ "version": 1, "cell": [16, 16], "size": [8, 8], "tileset": "cave",
             "layers": [{ "name": "art" }],
             "objects": [{ "id": "anchor", "prefab": "hall_anchor", "at": [2, 2],
                           "set": { "space": { "shape": { "place": "inn.hall" }, "tags": ["space.enclosed"] } } }],
             "places": [{ "id": "hall", "rect": [1, 1, 4, 3] }] }"#,
    )
    .unwrap();
    world.insert_resource(rooms);
    world.insert_room("inn", room).unwrap();
    world
        .spawn_room("inn", Vec2::new(100.0, 200.0), &(Restored,))
        .unwrap();
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    step(&mut world, &mut schedule);
    let hall = world
        .query::<(Entity, &Space)>()
        .find(|(_, space)| !space.is_outdoors())
        .map(|(entity, _)| entity)
        .unwrap();
    assert!(tagged(&world, hall, "space.enclosed"));
    // The place's cells 1..5 by 1..4 of 16 pixels, from the room's origin.
    assert_eq!(space_at(&world, Vec2::new(116.0, 216.0)), Some(hall));
    assert_eq!(space_at(&world, Vec2::new(179.0, 263.0)), Some(hall));
    assert_eq!(
        space_at(&world, Vec2::new(180.0, 240.0)),
        Some(outdoors(&world))
    );
    assert_eq!(
        space_at(&world, Vec2::new(115.0, 240.0)),
        Some(outdoors(&world))
    );
}

#[test]
fn spaces_and_memberships_survive_a_save() {
    let build = || {
        let (mut world, schedule) = rig();
        let shack = space(
            &mut world,
            [0.0, 0.0, 100.0, 100.0],
            &[
                ("temperature", 6.0),
                ("temperature_target", 0.0),
                ("exchange", 0.5),
                ("occupants", 0.0),
            ],
        );
        let oda = walker(&mut world, Vec2::new(10.0, 10.0));
        tungsten_core::save::name(&mut world, shack, None, "shack").unwrap();
        tungsten_core::save::name(&mut world, oda, None, "oda").unwrap();
        (world, schedule, shack, oda)
    };
    let (mut world, mut schedule, shack, oda) = build();
    until(&mut world, &mut schedule, 2 * HOUR + 7 * MINUTE);
    assert_eq!(space_of(&world, oda), Some(shack));
    let saved = capture_world(&world).unwrap();
    let (mut loaded, mut loaded_schedule, shack_b, oda_b) = build();
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    assert_eq!(
        space_of(&loaded, oda_b),
        Some(shack_b),
        "its space by reference"
    );
    assert_eq!(loaded.get::<Space>(shack_b), world.get::<Space>(shack));
    assert_eq!(
        loaded.get::<SimState>(shack_b).unwrap().kept,
        world.get::<SimState>(shack).unwrap().kept
    );
    assert!(tagged(&loaded, oda_b, "in.enclosed"));
    // Both run on alike.
    until(&mut world, &mut schedule, 4 * HOUR);
    until(&mut loaded, &mut loaded_schedule, 4 * HOUR);
    assert_eq!(span(&loaded, oda_b, "felt"), span(&world, oda, "felt"));
    assert_eq!(
        span(&loaded, shack_b, "temperature"),
        span(&world, shack, "temperature")
    );
    assert_eq!(
        loaded.get::<Stats>(shack_b).unwrap().base("occupants"),
        Some(1.0)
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

/// A bare space of `rect` on `floor`.
fn space_on(world: &mut World, rect: [f32; 4], floor: i8) -> Entity {
    world.spawn_with((
        Space::new(SpaceShape::Rect(rect)).with_floor(floor),
        Stats::new(),
        Tags::new([] as [&str; 0]),
        SimState::new(),
    ))
}

#[test]
fn floored_space_a_member_upstairs_is_not_in_the_downstairs_space_over_it() {
    use tungsten_core::set_floor;
    // A shop downstairs and a loft upstairs over it: under a table a
    // walker upstairs is in the loft, one downstairs in the shop, and the
    // one upstairs, coming down where it stands, moves to the shop. Without
    // a table the floors are unread: both in the shop, the first of two
    // equal spaces.
    for table in [false, true] {
        let (mut world, mut schedule) = rig();
        if table {
            floors_table(&mut world);
        }
        let shop = space(&mut world, [0.0, 0.0, 64.0, 48.0], &[]);
        let loft = space_on(&mut world, [0.0, 0.0, 64.0, 48.0], 1);
        let down = walker(&mut world, Vec2::new(10.0, 10.0));
        let up = walker(&mut world, Vec2::new(20.0, 10.0));
        set_floor(&mut world, up, 1);
        step(&mut world, &mut schedule);
        let (up_in, in_shop) = if table { (loft, 1.0) } else { (shop, 2.0) };
        assert_eq!(space_of(&world, down), Some(shop), "table {table}");
        assert_eq!(space_of(&world, up), Some(up_in), "table {table}");
        assert_eq!(occupant_count(&world, shop), in_shop, "table {table}");
        set_floor(&mut world, up, 0);
        step(&mut world, &mut schedule);
        assert_eq!(space_of(&world, up), Some(shop), "table {table}");
        assert!(occupants_of(&world, loft).is_empty(), "table {table}");
        assert!(tagged(&world, up, "in.enclosed"), "the shop's status");
    }
}

#[test]
fn floored_space_a_place_space_is_on_its_places_floor() {
    use tungsten_core::{PhysicsLayers, set_floor};
    // An inn of two floors, its loft a place on floor 1 holding a space: a
    // walker upstairs in the loft's rect is in it, one downstairs where it
    // stands is the outdoors', as is the point on floor 0.
    let (mut world, mut schedule) = rig();
    world.insert_resource(PhysicsLayers::new([
        ("world".to_owned(), 0),
        ("world_1".to_owned(), 1),
    ]));
    let mut prefabs = PrefabRegistry::new();
    let anchor: PrefabData = serde_json::from_value(json!({ "tag": "loft_anchor" })).unwrap();
    prefabs.insert("loft_anchor".to_string(), anchor);
    world.insert_resource(prefabs);
    world.insert_resource(RoomRegistry::new());
    let room = Room::from_json(
        r#"{ "version": 1, "cell": [16, 16], "size": [8, 8],
             "floors": { "base": ["world"], "levels": [{ "floor": 1, "layers": ["world_1"] }] },
             "objects": [{ "id": "anchor", "prefab": "loft_anchor", "at": [2, 2],
                           "set": { "space": { "shape": { "place": "inn.loft" } } } }],
             "places": [{ "id": "loft", "rect": [1, 1, 4, 3], "floor": 1 }] }"#,
    )
    .unwrap();
    world.insert_room("inn", room).unwrap();
    world.spawn_room("inn", Vec2::ZERO, &(Restored,)).unwrap();
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    assert!(world.has_resource::<Floors>(), "the inn's table");
    let up = walker(&mut world, Vec2::new(40.0, 40.0));
    set_floor(&mut world, up, 1);
    let down = walker(&mut world, Vec2::new(40.0, 40.0));
    step(&mut world, &mut schedule);
    let loft = world
        .query::<(Entity, &Space)>()
        .find(|(_, space)| !space.is_outdoors())
        .map(|(entity, _)| entity)
        .unwrap();
    assert_eq!(space_of(&world, up), Some(loft));
    assert_eq!(space_of(&world, down), Some(outdoors(&world)));
    let point = Vec2::new(40.0, 40.0);
    assert_eq!(space_at(&world, point), Some(outdoors(&world)), "floor 0's");
    let index = world.resource::<SpaceIndex>();
    assert_eq!(index.at(point, Some(1)), Some(loft));
    assert_eq!(index.find(loft).unwrap().floor, 1);
}

#[test]
fn floored_space_a_parent_holds_its_childs_upstairs_member() {
    use tungsten_core::set_floor;
    // A house downstairs and a bedroom upstairs inside it: the bedroom's
    // parent is the house across the floors, which it reads; a sleeper
    // upstairs in the bedroom is the bedroom's, and one upstairs past the
    // bedroom and the hall no space's but the outdoors'.
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    let house = space(&mut world, [0.0, 0.0, 200.0, 200.0], &[]);
    let bedroom = space_on(&mut world, [20.0, 20.0, 60.0, 60.0], 1);
    let hall = space_on(&mut world, [100.0, 0.0, 100.0, 100.0], 1);
    let kitchen = space(&mut world, [120.0, 20.0, 40.0, 40.0], &[]);
    let sleeper = walker(&mut world, Vec2::new(40.0, 40.0));
    let landing = walker(&mut world, Vec2::new(150.0, 150.0));
    for entity in [sleeper, landing] {
        set_floor(&mut world, entity, 1);
    }
    step(&mut world, &mut schedule);
    let index = world.resource::<SpaceIndex>();
    assert_eq!(index.find(bedroom).unwrap().parent, Some(house));
    assert_eq!(index.find(bedroom).unwrap().depth, 2);
    assert_eq!(
        read_space(&world, bedroom),
        Some(house),
        "it reads the house"
    );
    // A ground-floor kitchen under the larger upstairs hall: the house's,
    // never the hall's; the hall the house's too.
    assert_eq!(index.find(kitchen).unwrap().parent, Some(house));
    assert_eq!(index.find(kitchen).unwrap().depth, 2);
    assert_eq!(index.find(hall).unwrap().parent, Some(house));
    assert_eq!(space_of(&world, sleeper), Some(bedroom));
    assert_eq!(read_space(&world, sleeper), Some(bedroom));
    assert_eq!(space_of(&world, landing), Some(outdoors(&world)));
}

#[test]
fn floored_space_the_outdoors_holds_a_body_on_an_unclaimed_floor() {
    use tungsten_core::physics::{Collider, RigidBodyBundle};
    use tungsten_core::{Bundle, set_floor};
    // A shack on floor 0 and no space upstairs: a body upstairs inside the
    // shack's rect is the outdoors', counted there, until it comes down.
    let (mut world, mut schedule) = rig();
    floors_table(&mut world);
    let shack = space(&mut world, [0.0, 0.0, 64.0, 48.0], &[]);
    let body = world.spawn_with(
        RigidBodyBundle::kinematic(
            Position(Vec2::new(10.0, 10.0)),
            Collider::aabb(Vec2::splat(4.0)),
        )
        .with((
            stats(&[("felt", 0.0)]),
            Tags::new([] as [&str; 0]),
            SimState::new().with_phase(0.0),
        )),
    );
    set_floor(&mut world, body, 1);
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, body), Some(outdoors(&world)));
    assert_eq!(occupants_of(&world, outdoors(&world)), [body]);
    assert!(!tagged(&world, body, "in.enclosed"));
    set_floor(&mut world, body, 0);
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, body), Some(shack));
    assert!(tagged(&world, body, "in.enclosed"));
}

#[test]
fn a_despawned_contributors_lines_come_off_its_space() {
    let (mut world, mut schedule) = rig();
    let shack = space(
        &mut world,
        [0.0, 0.0, 100.0, 100.0],
        &[
            ("temperature", 6.0),
            ("temperature_target", 0.0),
            ("exchange", 0.5),
        ],
    );
    let heater = stove(&mut world, Vec2::new(50.0, 50.0), 10.0);
    step(&mut world, &mut schedule);
    EffectRequest::new(heater, DataRef::by_id("lit")).apply(&mut world);
    step(&mut world, &mut schedule);
    let target = |world: &World| world.get::<Stats>(shack).unwrap().get("temperature_target");
    assert_eq!(target(&world), Some(18.0), "the lit stove's line is on");
    // The stove gone: no `while` of its passes, so its line comes off and
    // the shack's target is the outdoors' 4 °C again.
    world.despawn(heater);
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert_eq!(
        target(&world),
        Some(4.0),
        "a gone contributor's line came off its space"
    );
}

#[test]
fn a_holder_whose_spaces_room_unloads_has_its_occupant_statuses_ended() {
    let (mut world, mut schedule) = rig();
    let mut prefabs = PrefabRegistry::new();
    let anchor: PrefabData = serde_json::from_value(json!({ "tag": "hall_anchor" })).unwrap();
    prefabs.insert("hall_anchor".to_string(), anchor);
    world.insert_resource(prefabs);
    world.insert_resource(RoomRegistry::new());
    let room = Room::from_json(
        r#"{ "version": 1, "cell": [16, 16], "size": [8, 8],
             "objects": [{ "id": "anchor", "prefab": "hall_anchor", "at": [2, 2],
                           "set": { "space": { "shape": { "place": "inn.hall" },
                                               "occupant_statuses": ["in_enclosed"] } } }],
             "places": [{ "id": "hall", "rect": [1, 1, 4, 3] }] }"#,
    )
    .unwrap();
    world.insert_room("inn", room).unwrap();
    world.spawn_room("inn", Vec2::ZERO, &(Restored,)).unwrap();
    tungsten_core::save::enter_area(&mut world, "inn", &(Restored,)).unwrap();
    let mut commands = world.remove_resource::<CommandBuffer>().unwrap();
    world.flush_reusing(&mut commands);
    world.insert_resource(commands);
    // A global saved walker inside the hall, cells 1..5 by 1..4 of 16 pixels.
    let oda = walker(&mut world, Vec2::new(40.0, 40.0));
    tungsten_core::save::name(&mut world, oda, None, "oda").unwrap();
    step(&mut world, &mut schedule);
    let hall = world
        .query::<(Entity, &Space)>()
        .find(|(_, space)| !space.is_outdoors())
        .map(|(entity, _)| entity)
        .unwrap();
    assert_eq!(space_of(&world, oda), Some(hall));
    assert!(tagged(&world, oda, "in.enclosed"), "the hall's status");
    // The inn unloaded under it: the walker has left the hall.
    world.unload_room("inn").unwrap();
    assert!(!world.is_alive(hall));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(outdoors(&world)));
    assert!(
        !tagged(&world, oda, "in.enclosed"),
        "the hall's occupant status ended on the holder that left it"
    );
}

#[test]
fn a_space_in_a_gone_spaces_slot_with_its_rect_is_indexed_at_once() {
    let (mut world, mut schedule) = rig();
    let shed = bare(&mut world, [0.0, 0.0, 64.0, 48.0], &[], 0.0);
    let oda = walker(&mut world, Vec2::new(10.0, 10.0));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(shed));
    assert!(
        !tagged(&world, oda, "in.enclosed"),
        "the shed has no status"
    );
    // The shed replaced inside one step by a shack of its rect, which takes
    // its slot: another space, with an occupant status.
    world.despawn(shed);
    let shack = space(&mut world, [0.0, 0.0, 64.0, 48.0], &[]);
    assert_eq!(shack.id(), shed.id(), "the slot reused");
    assert_ne!(shack, shed, "another generation");
    step(&mut world, &mut schedule);
    assert_eq!(
        space_at(&world, Vec2::new(10.0, 10.0)),
        Some(shack),
        "the index rebuilt when a space was removed and one added"
    );
    assert_eq!(space_of(&world, oda), Some(shack));
    assert!(
        tagged(&world, oda, "in.enclosed"),
        "the shack's occupant status"
    );
}

#[test]
fn a_restore_into_a_stepped_world_takes_a_moved_holder_off_its_old_space() {
    /// A walker's `Transform` in a save: its position, as the umbrella's
    /// saved form holds it.
    #[derive(Serialize, Deserialize)]
    struct At([f32; 2]);
    impl From<&Transform> for At {
        fn from(transform: &Transform) -> Self {
            Self(transform.position.to_array())
        }
    }
    impl From<At> for Transform {
        fn from(at: At) -> Self {
            Transform::from_position(at.0.into())
        }
    }
    // A new run: a walker in the barn, beside a shack.
    let build = || {
        let (mut world, schedule) = rig();
        world.register_saved_with(
            "transform",
            tungsten_core::SaveOptions::<Transform>::form::<At>(),
        );
        let counted = [("occupants", 0.0)];
        let shack = bare(&mut world, [0.0, 0.0, 100.0, 100.0], &counted, 0.0);
        let barn = bare(&mut world, [200.0, 0.0, 100.0, 100.0], &counted, 0.0);
        let oda = walker(&mut world, Vec2::new(210.0, 10.0));
        for (entity, called) in [(shack, "shack"), (barn, "barn"), (oda, "oda")] {
            tungsten_core::save::name(&mut world, entity, None, called).unwrap();
        }
        (world, schedule, shack, barn, oda)
    };
    // The save: the walker has moved into the shack.
    let (mut world, mut schedule, shack, _, oda) = build();
    step(&mut world, &mut schedule);
    put(&mut world, oda, Vec2::new(10.0, 10.0));
    step(&mut world, &mut schedule);
    assert_eq!(space_of(&world, oda), Some(shack));
    let saved = capture_world(&world).unwrap();
    // A run that has stepped, its walker counted in its barn.
    let (mut loaded, mut loaded_schedule, shack_b, barn_b, oda_b) = build();
    step(&mut loaded, &mut loaded_schedule);
    assert_eq!(occupants_of(&loaded, barn_b), [oda_b]);
    restore_world(&mut loaded, &saved, &(Restored,)).unwrap();
    assert_eq!(
        space_of(&loaded, oda_b),
        Some(shack_b),
        "its space by reference"
    );
    assert_eq!(
        loaded.get::<Transform>(oda_b).unwrap().position,
        Vec2::new(10.0, 10.0),
        "where the save has it"
    );
    step(&mut loaded, &mut loaded_schedule);
    step(&mut loaded, &mut loaded_schedule);
    assert_eq!(occupants_of(&loaded, shack_b), [oda_b]);
    assert_eq!(
        occupants_of(&loaded, barn_b),
        [] as [Entity; 0],
        "a load checks every holder again: the barn holds no one"
    );
    assert_eq!(
        loaded.get::<Stats>(barn_b).unwrap().base("occupants"),
        Some(0.0)
    );
}

/// A shack at 6 °C and a stove in it, saved as `stove`, lit: its line on.
fn shack_and_saved_stove() -> (World, Schedule, Entity, Entity) {
    let (mut world, mut schedule) = rig();
    let shack = space(
        &mut world,
        [0.0, 0.0, 100.0, 100.0],
        &[
            ("temperature", 6.0),
            ("temperature_target", 0.0),
            ("exchange", 0.5),
        ],
    );
    let heater = stove(&mut world, Vec2::new(50.0, 50.0), 10.0);
    tungsten_core::save::name(&mut world, heater, None, "stove").unwrap();
    step(&mut world, &mut schedule);
    EffectRequest::new(heater, DataRef::by_id("lit")).apply(&mut world);
    step(&mut world, &mut schedule);
    (world, schedule, shack, heater)
}

fn target_of(world: &World, space: Entity) -> Option<f32> {
    world.get::<Stats>(space).unwrap().get("temperature_target")
}

#[test]
fn a_saved_contributors_lines_are_under_its_save_id_and_come_off_with_it() {
    let (mut world, mut schedule, shack, heater) = shack_and_saved_stove();
    assert_eq!(target_of(&world, shack), Some(18.0));
    let id = saved_id(&world, heater).expect("saved");
    let under = |world: &World, source: &str| {
        world
            .get::<Stats>(shack)
            .unwrap()
            .modifiers_from(source)
            .len()
    };
    assert_eq!(under(&world, &saved_source(id)), 1);
    assert_eq!(under(&world, &slot_source(heater)), 0);
    world.despawn(heater);
    step(&mut world, &mut schedule);
    step(&mut world, &mut schedule);
    assert_eq!(target_of(&world, shack), Some(4.0));
    assert_eq!(under(&world, &saved_source(id)), 0);
}

#[test]
fn a_contributor_saved_after_it_wrote_its_lines_holds_them_once() {
    let (mut world, mut schedule) = rig();
    let shack = space(
        &mut world,
        [0.0, 0.0, 100.0, 100.0],
        &[
            ("temperature", 6.0),
            ("temperature_target", 0.0),
            ("exchange", 0.5),
        ],
    );
    let heater = stove(&mut world, Vec2::new(50.0, 50.0), 10.0);
    step(&mut world, &mut schedule);
    EffectRequest::new(heater, DataRef::by_id("lit")).apply(&mut world);
    step(&mut world, &mut schedule);
    assert_eq!(target_of(&world, shack), Some(18.0), "under its slot");
    tungsten_core::save::name(&mut world, heater, None, "stove").unwrap();
    assert_eq!(contribute(&mut world, heater), Some(shack));
    assert_eq!(target_of(&world, shack), Some(18.0), "once");
    let stats = world.get::<Stats>(shack).unwrap();
    assert!(stats.modifiers_from(&slot_source(heater)).is_empty());
}

#[test]
fn a_restore_takes_slot_lines_off_and_leaves_a_saved_contributors() {
    let add: Modifier = serde_json::from_value(json!({ "add": 14 })).unwrap();
    // A line under a slot beside the saved stove's own: off at a restore,
    // the stove's untouched.
    let (mut world, _, shack, heater) = shack_and_saved_stove();
    let id = saved_id(&world, heater).unwrap();
    world
        .get_mut::<Stats>(shack)
        .unwrap()
        .add_modifier("temperature_target", "contrib:99", add);
    assert_eq!(target_of(&world, shack), Some(32.0));
    on_restored(&mut world);
    assert_eq!(target_of(&world, shack), Some(18.0));
    // A save from before the ID named the source: the stove's line is
    // under the slot it had there, and goes back on under its ID.
    let (mut world, _, shack, _) = shack_and_saved_stove();
    let stats = world.get_mut::<Stats>(shack).unwrap();
    stats.remove_modifiers(&saved_source(id));
    stats.add_modifier("temperature_target", "contrib:99", add);
    on_restored(&mut world);
    assert_eq!(target_of(&world, shack), Some(18.0));
    let stats = world.get::<Stats>(shack).unwrap();
    assert_eq!(stats.modifiers_from(&saved_source(id)).len(), 1);
}

/// Each holder's space's list, the lists by their spaces.
fn lists(world: &World) -> Vec<(Entity, Vec<Entity>)> {
    world.resource::<SpaceIndex>().occupants.clone()
}

/// The membership's set and places (the deep perf pass's S1) through each
/// write on the lists: holders entering, crossing and leaving spaces, a
/// holder its state names in its space counted again, a gone holder, a
/// gone space's list, a slot reused by a holder and by a space. The
/// index's own test reference checks each read and, after each pass, an
/// unload and a restore, the whole set and every place against the lists
/// (the unload and restore tests above run it there).
#[test]
fn space_membership_index_mirrors_the_lists_at_every_write() {
    let (mut world, mut schedule) = rig();
    let inn = space(&mut world, [0.0, 0.0, 100.0, 100.0], &[]);
    let shack = space(&mut world, [200.0, 0.0, 64.0, 48.0], &[]);
    let oda = walker(&mut world, Vec2::new(10.0, 10.0));
    let bo = walker(&mut world, Vec2::new(210.0, 10.0));
    let ivo = walker(&mut world, Vec2::new(500.0, 500.0));
    step(&mut world, &mut schedule);
    let out = outdoors(&world);
    assert_eq!(
        lists(&world),
        [(inn, vec![oda]), (shack, vec![bo]), (out, vec![ivo])]
    );
    // Crossings: the lists keep their order, each holder at its new list's
    // end.
    put(&mut world, ivo, Vec2::new(20.0, 20.0));
    put(&mut world, oda, Vec2::new(220.0, 20.0));
    step(&mut world, &mut schedule);
    assert_eq!(
        lists(&world),
        [(inn, vec![ivo]), (shack, vec![bo, oda]), (out, vec![])]
    );
    // A holder its state already names in the inn: counted again, its
    // statuses applied once.
    let eli = walker(&mut world, Vec2::new(30.0, 30.0));
    world.get_mut::<SimState>(eli).unwrap().space = Some(inn);
    step(&mut world, &mut schedule);
    assert_eq!(occupants_of(&world, inn), [ivo, eli]);
    assert!(tagged(&world, eli, "in.enclosed"));
    // A gone holder leaves its list; a holder in its slot is another.
    world.despawn(bo);
    let ada = walker(&mut world, Vec2::new(230.0, 20.0));
    assert_eq!(ada.id(), bo.id(), "the slot reused");
    step(&mut world, &mut schedule);
    assert_eq!(occupants_of(&world, shack), [oda, ada]);
    // A gone space and one in its slot at once: its holders cross to the
    // new space, whose list goes at the end; the gone one's empty list
    // goes, and the lists after it move up, their places with them.
    world.despawn(shack);
    let barn = space(&mut world, [200.0, 0.0, 64.0, 48.0], &[]);
    assert_eq!(barn.id(), shack.id(), "the slot reused");
    step(&mut world, &mut schedule);
    assert_eq!(
        lists(&world),
        [(inn, vec![ivo, eli]), (out, vec![]), (barn, vec![oda, ada])]
    );
    assert_eq!(occupants_of(&world, shack), [] as [Entity; 0]);
    assert_eq!(occupants_of(&world, barn), [oda, ada]);
    // A holder leaving the last list, and back.
    put(&mut world, ada, Vec2::new(500.0, 500.0));
    step(&mut world, &mut schedule);
    put(&mut world, ada, Vec2::new(240.0, 20.0));
    step(&mut world, &mut schedule);
    assert_eq!(occupants_of(&world, barn), [oda, ada]);
    assert_eq!(occupants_of(&world, out), [] as [Entity; 0]);
    world.resource::<SpaceIndex>().check_listed();
}

/// A space's list added empty by a holder its state names there leaving it
/// unlisted, then the space gone: the empty list goes and the lists after
/// it move up, their places with them (S1's places after a list goes).
#[test]
fn space_membership_index_a_gone_spaces_empty_list_moves_the_places_up() {
    let (mut world, mut schedule) = rig();
    let inn = space(&mut world, [0.0, 0.0, 100.0, 100.0], &[]);
    let eli = walker(&mut world, Vec2::new(200.0, 200.0));
    world.get_mut::<SimState>(eli).unwrap().space = Some(inn);
    step(&mut world, &mut schedule);
    let out = outdoors(&world);
    assert_eq!(space_of(&world, eli), Some(out));
    assert_eq!(lists(&world), [(inn, vec![]), (out, vec![eli])]);
    world.despawn(inn);
    step(&mut world, &mut schedule);
    assert_eq!(lists(&world), [(out, vec![eli])]);
    assert_eq!(occupants_of(&world, out), [eli]);
    world.resource::<SpaceIndex>().check_listed();
}

/// The negative control: a holder put on a space's list alone, the set
/// left as it was, fails the membership's comparison when the holder
/// enters that space.
#[test]
#[should_panic(expected = "space membership index")]
fn space_membership_index_a_holder_listed_alone_fails_the_comparison() {
    let (mut world, mut schedule) = rig();
    let inn = space(&mut world, [0.0, 0.0, 100.0, 100.0], &[]);
    let oda = walker(&mut world, Vec2::new(200.0, 0.0));
    step(&mut world, &mut schedule);
    let index = world.resource_mut::<SpaceIndex>();
    let at = index.slot_or_add(inn);
    index.occupants[at].1.push(oda);
    put(&mut world, oda, Vec2::new(10.0, 10.0));
    step(&mut world, &mut schedule);
}

/// The negative control: two spaces' lists swapped alone, their places
/// left as they were, fail the next read's comparison.
#[test]
#[should_panic(expected = "space membership index: the place of")]
fn space_membership_index_lists_moved_alone_fail_the_comparison() {
    let (mut world, mut schedule) = rig();
    let inn = space(&mut world, [0.0, 0.0, 100.0, 100.0], &[]);
    walker(&mut world, Vec2::new(10.0, 10.0));
    walker(&mut world, Vec2::new(200.0, 0.0));
    step(&mut world, &mut schedule);
    world.resource_mut::<SpaceIndex>().occupants.swap(0, 1);
    let _ = occupants_of(&world, inn);
}

/// The membership's holders' order kept (S1): a query that repeats its
/// holders reads their order back while their keys ascend strictly along
/// it, and sorts again when the keys turn or tie or the query changes;
/// ties keep the query's order, as the stable sort does. The index's
/// test reference checks each call against that sort; this test is also
/// the order's negative control, failing on the turned keys when the
/// order kept is taken without its keys' check.
#[test]
fn space_membership_order_kept_follows_the_keys_and_the_query() {
    let mut world = World::new();
    let [a, b, c] = [(); 3].map(|()| world.spawn());
    let mut index = SpaceIndex::default();
    let mut order = |entities: &[Entity], keys: &[u64]| -> Vec<Entity> {
        let holders: Vec<Holder> = entities
            .iter()
            .zip(keys)
            .map(|(&entity, &key)| ((false, key), entity, Vec2::ZERO))
            .collect();
        let sorted = index.in_save_order(&holders);
        sorted.into_iter().map(|(_, entity, _)| entity).collect()
    };
    assert_eq!(order(&[a, b, c], &[5, 1, 3]), [b, c, a]);
    assert_eq!(order(&[a, b, c], &[5, 1, 3]), [b, c, a], "read back");
    assert_eq!(order(&[a, b, c], &[9, 1, 3]), [b, c, a], "read back");
    assert_eq!(order(&[a, b, c], &[1, 5, 3]), [a, c, b], "the keys turned");
    assert_eq!(order(&[a, b, c], &[2, 2, 1]), [c, a, b], "tied");
    assert_eq!(order(&[a, b, c], &[2, 2, 1]), [c, a, b], "tied again");
    assert_eq!(order(&[c, a, b], &[1, 2, 2]), [c, a, b], "the query moved");
    assert_eq!(order(&[b, a, c], &[4, 6, 5]), [b, c, a], "the query moved");
    assert_eq!(order(&[b, a], &[4, 6]), [b, a], "one gone");
    assert_eq!(order(&[], &[]), [] as [Entity; 0]);
    assert_eq!(order(&[a, b, c], &[3, 2, 1]), [c, b, a]);
    assert_eq!(index.kept_order, [2, 1, 0]);
    assert_eq!(index.kept_input, [a, b, c]);
}
