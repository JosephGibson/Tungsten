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
fn a_resident_prefab_with_sim_space_or_contributes_is_refused() {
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
    for (prefab, component) in [
        ("thinker", "sim"),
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
    // One that holds a `SimState` anyway at its promotion goes back to its
    // row.
    let (mut world, mut schedule) = rig(9.9);
    world.insert_resource(ResidentSettings {
        on_promote: Some(simulate),
    });
    until(&mut world, &mut schedule, 10 * HOUR);
    enter(&mut world, "quay", Vec2::ZERO);
    assert!(ferryman(&world).is_none(), "taken back");
    assert!(world.resource::<Residents>().is_row("ferryman"));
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
