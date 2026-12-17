//! Schedules and residents as kit tests (8.1's third plan).

use super::*;
use serde_json::{Value, json};
use tungsten_core::assets::room::Room;
use tungsten_core::save::{capture_world, enter_area, restore_world};
use tungsten_core::{PrefabData, Time, Transform};

use crate::sim::SimPlugin;

const HOUR: u64 = 3_600_000;
const MINUTE: u64 = 60_000;

/// What a room's spawn gives its entities.
#[derive(Debug, Clone, Copy)]
struct Spawned;

/// The ferryman's day: the quay's nets 06:00 to 18:00, at work; the inn's
/// bed 18:00 to 06:00, asleep.
fn ferryman_day() -> Value {
    json!({ "blocks": [
        { "from": 6, "to": 18, "at": "quay.nets", "activity": "work" },
        { "from": 18, "to": 6, "at": "inn.bed", "activity": "sleep" }
    ] })
}

/// A World with the sim clock a world minute a step from `hour`, the
/// residents, the prefab `ferryman`, rooms `quay` (its place `nets`) and
/// `inn` (`bed`), the ferryman's day and the `vale`'s ferryman.
fn rig(hour: f32) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    SimPlugin::new().build(&mut schedule, &mut world);
    ResidentsPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let mut prefabs = PrefabRegistry::new();
    for (id, value) in [
        ("ferryman", json!({ "tag": "ferryman" })),
        ("post", json!({ "tag": "post" })),
    ] {
        prefabs.insert(
            id.to_owned(),
            serde_json::from_value::<PrefabData>(value).unwrap(),
        );
    }
    world.insert_resource(prefabs);
    for (id, place) in [
        ("quay", json!({ "id": "nets", "point": [3, 2] })),
        ("inn", json!({ "id": "bed", "rect": [1, 1, 2, 2] })),
    ] {
        let room = json!({ "version": 1, "cell": [16, 16], "size": [8, 4],
            "objects": [{ "id": "post", "prefab": "post", "at": [0, 0] }], "places": [place] });
        world
            .insert_room(id, Room::from_json(&room.to_string()).unwrap())
            .unwrap();
    }
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": hour }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert(
        "ferryman",
        serde_json::from_value::<DaySchedule>(ferryman_day()).unwrap(),
    );
    data.insert(
        "vale",
        serde_json::from_value::<ResidentList>(
            json!({ "ferryman": { "prefab": "ferryman", "schedule": "ferryman" } }),
        )
        .unwrap(),
    );
    (world, schedule)
}

/// A frame of one fixed step: the residents' tick in `PreUpdate`, the
/// clock's step, the commands flushed.
fn frame(world: &mut World, schedule: &mut Schedule) {
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::PreUpdate, world, |_, _| {});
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
        frame(world, schedule);
    }
}

/// `room` spawned at `origin` and entered.
fn enter(world: &mut World, room: &str, origin: Vec2) {
    world.spawn_room(room, origin, &(Spawned,)).unwrap();
    enter_area(world, room, &(Spawned,)).unwrap();
}

/// The ferryman's live entity and its room.
fn ferryman(world: &World) -> Option<(Entity, Option<String>)> {
    live(world, "ferryman")
}

fn position(world: &World, entity: Entity) -> Vec2 {
    world.get::<Transform>(entity).unwrap().position
}

#[test]
fn a_block_names_the_place_and_activity_at_any_world_time() {
    let schedule: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 6, "to": 18, "at": "quay.nets", "activity": "work" },
        { "from": 19.5, "to": 2, "at": "inn.hall", "activity": "leisure" }
    ] }))
    .unwrap();
    let day = 24 * HOUR;
    let at = |t: u64| {
        schedule
            .block_at(t, day)
            .map(|block| (block.at().to_owned(), block.activity().to_owned()))
    };
    let work = Some(("quay.nets".to_owned(), "work".to_owned()));
    let leisure = Some(("inn.hall".to_owned(), "leisure".to_owned()));
    // Held, then a gap keeping the last place, then past midnight.
    assert_eq!(at(day + 10 * HOUR), work);
    assert_eq!(
        at(day + 18 * HOUR + 30 * MINUTE),
        work,
        "a gap keeps the last"
    );
    assert_eq!(
        at(day + 19 * HOUR + 30 * MINUTE),
        leisure,
        "fractional hours"
    );
    assert_eq!(at(day + HOUR), leisure, "past midnight");
    assert_eq!(at(day + 3 * HOUR), leisure, "the gap after it");
    // The first day, before any block ended: none, where `home` serves.
    let late: DaySchedule = serde_json::from_value(json!({ "blocks": [
        { "from": 6, "to": 18, "at": "quay.nets" }
    ] }))
    .unwrap();
    assert_eq!(late.block_at(HOUR, day), None);
    assert_eq!(late.block_at(day + HOUR, day).unwrap().activity(), "any");
    // Through the World: by the `schedules` entry's ID.
    let (world, _) = rig(6.0);
    assert_eq!(
        block_at(&world, "ferryman", 23 * HOUR).map(ScheduleBlock::at),
        Some("inn.bed")
    );
}

#[test]
fn blocks_that_overlap_or_leave_the_day_are_refused() {
    let bad = |blocks: Value| {
        serde_json::from_value::<DaySchedule>(json!({ "blocks": blocks }))
            .unwrap_err()
            .to_string()
    };
    for (blocks, why) in [
        (
            json!([{ "from": 6, "to": 18, "at": "a.b" }, { "from": 12, "to": 20, "at": "a.c" }]),
            "blocks.1: it overlaps block 0",
        ),
        (
            json!([{ "from": 22, "to": 6, "at": "a.b" }, { "from": 5, "to": 7, "at": "a.c" }]),
            "blocks.1: it overlaps block 0",
        ),
        (json!([{ "from": 6, "to": 6, "at": "a.b" }]), "blocks.0.to"),
        (
            json!([{ "from": -1, "to": 6, "at": "a.b" }]),
            "blocks.0.from",
        ),
        (json!([{ "from": 6, "to": 8, "at": "nets" }]), "blocks.0.at"),
        (
            json!([{ "from": 6, "to": 8, "at": "a.b", "activity": "Work" }]),
            "blocks.0.activity",
        ),
        (json!([]), "1 to 24 blocks"),
    ] {
        let error = bad(blocks.clone());
        assert!(error.contains(why), "{blocks}: {error}");
    }
    // The load holds the hours to the calendar's day and the places to the
    // World's rooms.
    let (mut world, mut schedule) = rig(6.0);
    frame(&mut world, &mut schedule);
    let past: DaySchedule =
        serde_json::from_value(json!({ "blocks": [{ "from": 6, "to": 24, "at": "quay.nets" }] }))
            .unwrap();
    let missing = check_schedule(&past, &world).unwrap_err();
    assert_eq!(missing.field, "blocks.0.to");
    let nowhere: DaySchedule =
        serde_json::from_value(json!({ "blocks": [{ "from": 6, "to": 8, "at": "quay.attic" }] }))
            .unwrap();
    let missing = check_schedule(&nowhere, &world).unwrap_err();
    assert_eq!(
        (missing.field.as_str(), missing.id.as_str()),
        ("blocks.0.at", "quay.attic")
    );
}

#[test]
fn a_resident_is_placed_by_its_schedule_while_its_room_is_unloaded() {
    // §17's check: at 10:00 the ferryman belongs at the quay's nets, the
    // quay never loaded; entering it promotes him at his spot.
    let (mut world, mut schedule) = rig(9.9);
    until(&mut world, &mut schedule, 10 * HOUR);
    frame(&mut world, &mut schedule);
    let at = belongs(&world, "ferryman", now(&world)).unwrap();
    assert_eq!(
        (
            at.room.as_str(),
            at.place.as_str(),
            at.activity.as_str(),
            at.spot
        ),
        ("quay", "nets", "work", None)
    );
    assert!(ferryman(&world).is_none());
    assert!(world.resource::<Residents>().is_row("ferryman"));
    enter(&mut world, "quay", Vec2::new(200.0, 0.0));
    let (entity, room) = ferryman(&world).expect("promoted at the quay's load");
    assert_eq!(room.as_deref(), Some("quay"));
    assert_eq!(position(&world, entity), Vec2::new(248.0, 32.0), "the nets");
    assert!(!world.resource::<Residents>().is_row("ferryman"));
}

#[test]
fn a_resident_leaves_a_loaded_room_when_its_block_names_another() {
    let (mut world, mut schedule) = rig(17.9);
    enter(&mut world, "quay", Vec2::ZERO);
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    assert!(ferryman(&world).is_some(), "at work");
    until(&mut world, &mut schedule, 18 * HOUR + MINUTE);
    frame(&mut world, &mut schedule);
    assert!(ferryman(&world).is_none(), "gone from the quay at 18:00");
    let rows: Vec<(&str, bool)> = world.resource::<Residents>().rows().collect();
    assert_eq!(rows, [("ferryman", true)], "a row, his entity taken whole");
    assert!(world.resource::<SaveState>().is_loaded("quay"));
}

#[test]
fn a_resident_arrives_in_a_loaded_room_at_its_block() {
    let (mut world, mut schedule) = rig(17.9);
    enter(&mut world, "quay", Vec2::ZERO);
    enter(&mut world, "inn", Vec2::new(0.0, 100.0));
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    let (before, _) = ferryman(&world).unwrap();
    let id = world.get::<Saved>(before).unwrap().id();
    until(&mut world, &mut schedule, 18 * HOUR + MINUTE);
    frame(&mut world, &mut schedule);
    let (entity, room) = ferryman(&world).expect("promoted into the inn");
    assert_eq!(room.as_deref(), Some("inn"));
    assert_ne!(entity, before);
    // The bed's rect, cells 1 to 3, its centre, from the inn's origin.
    assert_eq!(position(&world, entity), Vec2::new(32.0, 132.0));
    assert_eq!(
        world.get::<Saved>(entity).unwrap().id(),
        id,
        "his save ID kept from room to room"
    );
    assert!(world.resource::<Residents>().rows().next().is_none());
}

/// A promotion hook that gives the resident a `SimState`, as a game's own
/// component might.
fn simulate(world: &mut World, entity: Entity) {
    world.insert(entity, SimState::new());
}

#[test]
fn a_resident_prefab_with_sim_is_allowed_and_space_or_contributes_refused() {
    let (mut world, _) = rig(10.0);
    let prefabs = world.resource_mut::<PrefabRegistry>();
    for (id, value) in [
        ("thinker", json!({ "components": { "sim": {} } })),
        (
            "cottage",
            json!({ "components": { "space": { "shape": { "rect": [0, 0, 8, 8] } } } }),
        ),
        (
            "stove",
            json!({ "components": { "contributes": { "lines": [] } } }),
        ),
        ("heir", json!({ "extends": "stove" })),
    ] {
        prefabs.insert(
            id.to_owned(),
            serde_json::from_value::<PrefabData>(value).unwrap(),
        );
    }
    // A resident is a character: its `sim` is caught up (redo 8.9's second
    // part, §2.9).
    let thinker: ResidentList =
        serde_json::from_value(json!({ "maren": { "prefab": "thinker", "schedule": "ferryman" } }))
            .unwrap();
    assert!(check_residents(&thinker, &world).is_ok());
    for (prefab, component) in [
        ("cottage", "space"),
        ("stove", "contributes"),
        ("heir", "contributes"),
    ] {
        let list: ResidentList = serde_json::from_value(
            json!({ "maren": { "prefab": prefab, "schedule": "ferryman" } }),
        )
        .unwrap();
        let missing = check_residents(&list, &world).unwrap_err();
        assert_eq!(missing.field, "maren.prefab", "{prefab}");
        assert!(missing.id.contains(component), "{prefab}: {}", missing.id);
    }
    // One that holds a `SimState` at its promotion stays live.
    let (mut world, mut schedule) = rig(9.9);
    world.insert_resource(ResidentSettings {
        on_promote: Some(simulate),
    });
    until(&mut world, &mut schedule, 10 * HOUR);
    enter(&mut world, "quay", Vec2::ZERO);
    let live = ferryman(&world).expect("live").0;
    assert!(world.has::<SimState>(live));
    assert!(!world.resource::<Residents>().is_row("ferryman"));
}

#[test]
fn residents_and_rows_round_trip_through_a_save() {
    let (mut a, mut schedule) = rig(17.9);
    enter(&mut a, "quay", Vec2::ZERO);
    frame(&mut a, &mut schedule);
    frame(&mut a, &mut schedule);
    let live_save = capture_world(&a).unwrap();
    until(&mut a, &mut schedule, 18 * HOUR + MINUTE);
    frame(&mut a, &mut schedule);
    let row_save = capture_world(&a).unwrap();
    // The live one: a resident spawn of the quay; the row: the resource.
    let live_text = serde_json::to_string(&live_save).unwrap();
    assert!(
        live_text.contains(r#""resident":{"key":"ferryman"}"#),
        "{live_text}"
    );
    let (mut b, _) = rig(17.9);
    enter(&mut b, "quay", Vec2::ZERO);
    restore_world(&mut b, &row_save, &(Spawned,)).unwrap();
    assert_eq!(b.resource::<Residents>(), a.resource::<Residents>());
    assert!(ferryman(&b).is_none());
    let (mut c, _) = rig(17.9);
    enter(&mut c, "quay", Vec2::ZERO);
    restore_world(&mut c, &live_save, &(Spawned,)).unwrap();
    let (entity, room) = ferryman(&c).expect("the live one back");
    assert_eq!(room.as_deref(), Some("quay"));
    assert_eq!(c.get::<Resident>(entity).unwrap().key(), "ferryman");
}

#[test]
fn a_restore_keeps_the_live_resident_over_its_row() {
    let (mut a, mut schedule) = rig(17.9);
    enter(&mut a, "quay", Vec2::ZERO);
    frame(&mut a, &mut schedule);
    frame(&mut a, &mut schedule);
    let live_save = serde_json::to_value(capture_world(&a).unwrap()).unwrap();
    until(&mut a, &mut schedule, 18 * HOUR + MINUTE);
    frame(&mut a, &mut schedule);
    let row_save = serde_json::to_value(capture_world(&a).unwrap()).unwrap();
    // A save with the ferryman both live in the quay and a row.
    let mut both = live_save;
    both["resources"]["residents"] = row_save["resources"]["residents"].clone();
    let both: tungsten_core::save::WorldSave = serde_json::from_value(both).unwrap();
    let (mut b, _) = rig(17.9);
    enter(&mut b, "quay", Vec2::ZERO);
    restore_world(&mut b, &both, &(Spawned,)).unwrap();
    assert!(ferryman(&b).is_some(), "the live one stays");
    assert!(!b.resource::<Residents>().is_row("ferryman"));
}

#[test]
fn the_unload_hook_demotes_before_the_capture() {
    let (mut world, mut schedule) = rig(9.9);
    until(&mut world, &mut schedule, 10 * HOUR);
    enter(&mut world, "quay", Vec2::ZERO);
    let (entity, _) = ferryman(&world).unwrap();
    let id = world.get::<Saved>(entity).unwrap().id();
    world.unload_room("quay").unwrap();
    let rows: Vec<(&str, bool)> = world.resource::<Residents>().rows().collect();
    assert_eq!(rows, [("ferryman", true)]);
    // The quay's kept record holds no spawn of him: the hook took him first.
    let save = serde_json::to_value(capture_world(&world).unwrap()).unwrap();
    assert_eq!(save["areas"]["quay"]["spawns"], json!([]));
    let row = &save["resources"]["residents"]["rows"]["ferryman"];
    assert_eq!(
        row["record"]["id"],
        json!(id.0),
        "his whole entity, his ID kept"
    );
}

/// An unload hook after the residents' that queues a command, so the
/// unload's capture fails with the room still loaded.
fn queue_a_spawn(world: &mut World, _: &str) {
    world.resource_mut::<CommandBuffer>().spawn();
}

#[test]
fn rows_a_failed_unload_left_return_at_the_next_tick() {
    let (mut world, mut schedule) = rig(9.9);
    until(&mut world, &mut schedule, 10 * HOUR);
    enter(&mut world, "quay", Vec2::ZERO);
    tungsten_core::save::on_area_unload(&mut world, "queue", queue_a_spawn);
    assert!(world.unload_room("quay").is_err());
    assert!(ferryman(&world).is_none(), "the residents' hook ran first");
    assert!(
        world.resource::<SaveState>().is_loaded("quay"),
        "the quay stayed"
    );
    // The next tick, the buffer flushed, promotes him back into the quay.
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    let (_, room) = ferryman(&world).expect("back at the nets");
    assert_eq!(room.as_deref(), Some("quay"));
}

/// The lamplighter's day: the yard's lamp 06:00 to 12:00, its post 12:00
/// to 18:00, the hut's bench 18:00 to 06:00.
fn lamplighter_day() -> Value {
    json!({ "blocks": [
        { "from": 6, "to": 12, "at": "yard.lamp" },
        { "from": 12, "to": 18, "at": "yard.post" },
        { "from": 18, "to": 6, "at": "hut.bench" }
    ] })
}

/// The walking residents' World: physics, the top-down mover and the
/// navigators beside the residents, the lamplighter (a kinematic mover
/// with a navigator) and the keeper (no navigator) by the same day, rooms
/// `yard` (its lamp, post and a gate linked to the hut's door, `walled`
/// boxing the gate in) and `hut` (its door and bench).
fn walk_rig(hour: f32, walled: bool) -> (World, Schedule) {
    use crate::motion::top_down::TopDownMoverPlugin;
    use crate::nav::navigator::NavPlugin;
    use tungsten_core::TilemapRegistry;
    use tungsten_core::assets::room::Tileset;
    use tungsten_core::physics::PhysicsPlugin;
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    world.insert_resource(TilemapRegistry::new());
    let mut schedule = Schedule::new();
    PhysicsPlugin.build(&mut schedule, &mut world);
    TopDownMoverPlugin.build(&mut schedule, &mut world);
    NavPlugin.build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    ResidentsPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let mut prefabs = PrefabRegistry::new();
    for (id, value) in [
        (
            "lamplighter",
            json!({ "tag": "lamplighter", "components": {
                "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] } },
                "top_down_mover": { "speed": 120 },
                "navigator": { "goals": [{ "place": "yard.lamp" }] } } }),
        ),
        ("keeper", json!({ "tag": "keeper" })),
    ] {
        prefabs.insert(
            id.to_owned(),
            serde_json::from_value::<PrefabData>(value).unwrap(),
        );
    }
    world.insert_resource(prefabs);
    if !world.has_resource::<RoomRegistry>() {
        world.insert_resource(RoomRegistry::new());
    }
    world.resource_mut::<RoomRegistry>().insert_tileset(
        "stone",
        Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "stone" }] }"#).unwrap(),
    );
    let mut cells = serde_json::Map::new();
    if walled {
        for (col, row) in [(9, 2), (9, 3), (9, 4), (10, 2), (11, 2), (10, 4), (11, 4)] {
            cells.insert(format!("{col},{row}"), json!("stone"));
        }
    }
    let yard = json!({ "version": 1, "cell": [16, 16], "size": [12, 6], "tileset": "stone",
        "layers": [{ "name": "walls", "kind": "collision", "cells": cells }],
        "places": [
            { "id": "lamp", "point": [2, 2] },
            { "id": "post", "point": [6, 4] },
            { "id": "gate", "rect": [10, 3, 2, 1], "to": "hut.door" }
        ] });
    let hut = json!({ "version": 1, "cell": [16, 16], "size": [8, 4],
        "places": [
            { "id": "door", "point": [0, 2], "to": "yard.gate" },
            { "id": "bench", "point": [5, 2] }
        ] });
    for (id, room) in [("yard", yard), ("hut", hut)] {
        world
            .insert_room(id, Room::from_json(&room.to_string()).unwrap())
            .unwrap();
    }
    let calendar: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "start": { "hour": hour }, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("days", calendar);
    data.insert(
        "lamplighter",
        serde_json::from_value::<DaySchedule>(lamplighter_day()).unwrap(),
    );
    data.insert(
        "lamplit",
        serde_json::from_value::<ResidentList>(json!({
            "lamplighter": { "prefab": "lamplighter", "schedule": "lamplighter" },
            "keeper": { "prefab": "keeper", "schedule": "lamplighter" }
        }))
        .unwrap(),
    );
    (world, schedule)
}

fn body(world: &World, entity: Entity) -> Vec2 {
    world
        .get::<tungsten_core::physics::Position>(entity)
        .unwrap()
        .0
}

fn navigator(world: &World, entity: Entity) -> &crate::nav::navigator::Navigator {
    world
        .get::<crate::nav::navigator::Navigator>(entity)
        .unwrap()
}

#[test]
fn a_resident_walks_to_its_place_in_its_room() {
    // At noon the lamplighter's block moves from the lamp to the post in
    // the same yard: it walks there, a step at a time, and arrives.
    let (mut world, mut schedule) = walk_rig(11.9, false);
    enter(&mut world, "yard", Vec2::ZERO);
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    let (lamplighter, _) = live(&world, "lamplighter").unwrap();
    assert_eq!(
        body(&world, lamplighter),
        Vec2::new(32.0, 32.0),
        "at the lamp"
    );
    until(&mut world, &mut schedule, 12 * HOUR + MINUTE);
    let mut last = body(&world, lamplighter);
    for _ in 0..5 {
        frame(&mut world, &mut schedule);
        let now = body(&world, lamplighter);
        assert!(
            now.distance(last) <= 2.0 + 1e-3,
            "walks, never teleports: {last} to {now}"
        );
        last = now;
    }
    for _ in 0..240 {
        frame(&mut world, &mut schedule);
        if navigator(&world, lamplighter).arrived() {
            break;
        }
    }
    assert!(navigator(&world, lamplighter).arrived());
    assert!(body(&world, lamplighter).distance(Vec2::new(96.0, 64.0)) <= 4.0);
    assert_eq!(live(&world, "lamplighter").unwrap().0, lamplighter);
}

#[test]
fn a_leaving_resident_walks_to_the_door_and_is_demoted_there() {
    // At 18:00 its block names the hut's bench: it walks to the yard's
    // gate, live all the way, is demoted there, and the loaded hut takes
    // it at the bench.
    let (mut world, mut schedule) = walk_rig(17.9, false);
    enter(&mut world, "yard", Vec2::ZERO);
    enter(&mut world, "hut", Vec2::new(300.0, 0.0));
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    let (lamplighter, _) = live(&world, "lamplighter").unwrap();
    until(&mut world, &mut schedule, 18 * HOUR + MINUTE);
    frame(&mut world, &mut schedule);
    let (walking, room) = live(&world, "lamplighter").expect("live while it walks");
    assert_eq!((walking, room.as_deref()), (lamplighter, Some("yard")));
    let mut steps = 0;
    while live(&world, "lamplighter").is_some_and(|(_, room)| room.as_deref() == Some("yard")) {
        frame(&mut world, &mut schedule);
        steps += 1;
        assert!(steps < 300, "it reaches the gate");
    }
    assert!(steps > 20, "it walked, {steps} frames");
    let (entity, room) = live(&world, "lamplighter").expect("promoted into the hut");
    assert_eq!(room.as_deref(), Some("hut"));
    assert_eq!(body(&world, entity), Vec2::new(380.0, 32.0), "at the bench");
}

#[test]
fn a_resident_short_of_a_door_it_cannot_reach_stays_live() {
    // The gate walled in, its path ends unreachable short of it: no door
    // arrival, and it stays live in the yard.
    let (mut world, mut schedule) = walk_rig(17.9, true);
    enter(&mut world, "yard", Vec2::ZERO);
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    until(&mut world, &mut schedule, 20 * HOUR);
    let (lamplighter, room) = live(&world, "lamplighter").expect("still live");
    assert_eq!(room.as_deref(), Some("yard"));
    let navigator = navigator(&world, lamplighter);
    assert!(!navigator.arrived() && !navigator.reachable());
    assert_eq!(navigator.door(), None);
}

#[test]
fn a_resident_without_a_navigator_is_placed_as_before() {
    // The keeper keeps the same day with no navigator: placed at its spot
    // at once at noon, and demoted at once at 18:00.
    let (mut world, mut schedule) = walk_rig(11.9, false);
    enter(&mut world, "yard", Vec2::ZERO);
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    let (keeper, _) = live(&world, "keeper").unwrap();
    assert_eq!(position(&world, keeper), Vec2::new(32.0, 32.0));
    until(&mut world, &mut schedule, 12 * HOUR + MINUTE);
    assert_eq!(position(&world, keeper), Vec2::new(96.0, 64.0), "at once");
    until(&mut world, &mut schedule, 18 * HOUR + MINUTE);
    frame(&mut world, &mut schedule);
    assert!(live(&world, "keeper").is_none(), "demoted at once");
    assert!(
        live(&world, "lamplighter").is_some(),
        "the walker still walks"
    );
}

#[test]
fn a_walking_resident_round_trips_through_a_save() {
    // Saved mid-walk to the gate and loaded: its navigator's saved goal
    // walks it on, and it leaves by the gate as the uninterrupted one does.
    let (mut a, mut schedule) = walk_rig(17.9, false);
    enter(&mut a, "yard", Vec2::ZERO);
    frame(&mut a, &mut schedule);
    frame(&mut a, &mut schedule);
    until(&mut a, &mut schedule, 18 * HOUR + 10 * MINUTE);
    let (walking, _) = live(&a, "lamplighter").expect("walking");
    assert_eq!(
        navigator(&a, walking).goals(),
        [crate::nav::navigator::NavGoal::place("hut.bench")]
    );
    let saved = capture_world(&a).unwrap();
    let (mut b, mut schedule_b) = walk_rig(18.0 + 10.0 / 60.0, false);
    enter(&mut b, "yard", Vec2::ZERO);
    restore_world(&mut b, &saved, &(Spawned,)).unwrap();
    let (loaded, _) = live(&b, "lamplighter").expect("live after the load");
    assert_eq!(
        navigator(&b, loaded).goals(),
        navigator(&a, walking).goals()
    );
    assert_eq!(body(&b, loaded), body(&a, walking));
    let mut frames = 0;
    while live(&b, "lamplighter").is_some() {
        frame(&mut b, &mut schedule_b);
        frames += 1;
        assert!(frames < 300, "it leaves by the gate");
    }
    let rows: Vec<(&str, bool)> = b.resource::<Residents>().rows().collect();
    assert!(rows.contains(&("lamplighter", true)), "{rows:?}");
}

#[test]
fn a_resident_taken_out_mid_use_holds_one_using_status_at_a_time() {
    use crate::ai::behaviour::in_use;
    use crate::damage::effects::Effects;
    use crate::sim::activity::tests as village;
    // The activity tests' village at 22:06, its keeper a minded resident on
    // the villagers' day: asleep in the cots from then, their `using`
    // status `sleeping` for eight hours.
    let (mut world, mut schedule) = village::village(22.1);
    let people: ResidentList = serde_json::from_value(
        json!({ "keeper": { "prefab": "villager", "schedule": "villager" } }),
    )
    .unwrap();
    world
        .resource_mut::<DataRegistry>()
        .insert("people", people);
    village::frame(&mut world, &mut schedule);
    village::enter(&mut world, "village");
    let sleeping = |world: &World| {
        let (keeper, _) = live(world, "keeper").expect("live in the village");
        world.get::<Effects>(keeper).map_or(0, |effects| {
            effects
                .instances()
                .filter(|instance| instance.effect().id() == Some("sleeping"))
                .count()
        })
    };
    village::until(&mut world, &mut schedule, 23 * HOUR + 10 * MINUTE);
    let (keeper, _) = live(&world, "keeper").unwrap();
    assert!(in_use(&world, keeper), "an hour into its sleep");
    assert_eq!(sleeping(&world), 1);
    // Its area unloaded, and loaded an hour later: it sleeps on in the
    // cots, one `using` status at a time.
    world.unload_room("village").unwrap();
    assert!(world.resource::<Residents>().is_row("keeper"));
    village::until(&mut world, &mut schedule, 24 * HOUR + 10 * MINUTE);
    village::enter(&mut world, "village");
    for minute in 0..30 {
        assert!(
            sleeping(&world) <= 1,
            "one `using` status at a time: {} of `sleeping` {minute} minutes after the load",
            sleeping(&world)
        );
        village::frame(&mut world, &mut schedule);
    }
}

#[test]
fn a_schedules_load_check_holds_its_hours_to_the_worlds_calendar_before_the_first_step() {
    // A World whose calendar has a 20-hour day, its clock not yet stepped,
    // as at a load: a block from hour 21 is outside the day.
    let (mut world, _) = rig(6.0);
    let short: crate::sim::Calendar = serde_json::from_value(json!({
        "ratio": 3600, "hours_per_day": 20, "seasons": [{ "name": "year", "days": 360 }]
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("days", short);
    let late: DaySchedule =
        serde_json::from_value(json!({ "blocks": [{ "from": 21, "to": 22, "at": "quay.nets" }] }))
            .unwrap();
    assert_eq!(
        check_schedule(&late, &world)
            .err()
            .map(|missing| missing.field),
        Some("blocks.0.from".to_owned()),
        "hour 21 of a 20-hour day is refused at the load"
    );
}

#[test]
#[ignore = "known issue: a flowing navigator names no door, so a flow resident never leaves by one"]
fn a_leaving_flow_resident_is_demoted_at_the_door_as_a_path_one_is() {
    // The lamplighter's navigator flows: at 18:00 its block names the hut's
    // bench, it walks to the yard's gate as a path one does, is demoted
    // there, and the loaded hut takes it.
    let (mut world, mut schedule) = walk_rig(17.9, false);
    let flowing = json!({ "tag": "lamplighter", "components": {
        "rigid_body": { "kind": "kinematic", "shape": { "kind": "aabb", "half_extents": [6, 6] } },
        "top_down_mover": { "speed": 120 },
        "navigator": { "goals": [{ "place": "yard.lamp" }], "mode": "flow" } } });
    world.resource_mut::<PrefabRegistry>().insert(
        "lamplighter".to_owned(),
        serde_json::from_value::<PrefabData>(flowing).unwrap(),
    );
    enter(&mut world, "yard", Vec2::ZERO);
    enter(&mut world, "hut", Vec2::new(300.0, 0.0));
    frame(&mut world, &mut schedule);
    frame(&mut world, &mut schedule);
    let (lamplighter, _) = live(&world, "lamplighter").unwrap();
    assert!(navigator(&world, lamplighter).is_flowing());
    until(&mut world, &mut schedule, 18 * HOUR + MINUTE);
    let in_yard = |world: &World| {
        live(world, "lamplighter").is_some_and(|(_, room)| room.as_deref() == Some("yard"))
    };
    let mut steps = 0;
    while in_yard(&world) && steps < 300 {
        frame(&mut world, &mut schedule);
        steps += 1;
    }
    let stands = world
        .get::<crate::nav::navigator::Navigator>(lamplighter)
        .map(|navigator| (navigator.arrived(), navigator.door().map(str::to_owned)));
    let room = live(&world, "lamplighter").and_then(|(_, room)| room);
    assert_eq!(
        room.as_deref(),
        Some("hut"),
        "at the yard's gate it is demoted and the hut takes it: after {steps} frames, its \
         navigator's (arrived, door) {stands:?}"
    );
}
