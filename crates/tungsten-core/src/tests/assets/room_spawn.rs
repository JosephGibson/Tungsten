//! Rooms put away (the level editor's pass): `World::despawn_room` despawns
//! a spawned room and keeps it registered, and never takes a record a
//! restore kept.

use serde_json::json;

use super::*;
use crate::assets::{PrefabData, PrefabRegistry};
use crate::floors::Floor;
use crate::physics::PhysicsPlugin;
use crate::save::{SaveId, capture_world, restore_world};
use crate::schedule::{Plugin, Schedule};

/// What a room's spawn gives its entities.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Marker;

/// A World with the prefab `crate`, a tag, and rooms `cave` and `den`, each
/// 4 by 4 cells with `crate_1` and `crate_2`.
fn world() -> World {
    let mut world = World::new();
    let mut prefabs = PrefabRegistry::new();
    let data: PrefabData = serde_json::from_value(json!({ "tag": "crate" })).unwrap();
    prefabs.insert("crate".into(), data);
    world.insert_resource(prefabs);
    for id in ["cave", "den"] {
        let room = json!({ "version": 1, "cell": [16, 16], "size": [4, 4],
            "objects": [{ "id": "crate_1", "prefab": "crate", "at": [1, 1] },
                        { "id": "crate_2", "prefab": "crate", "at": [2, 1] }] });
        world
            .insert_room(id, Room::from_json(&room.to_string()).unwrap())
            .unwrap();
    }
    world
}

/// The live entity named `name`.
fn named(world: &World, name: &str) -> Option<Entity> {
    world
        .get_resource::<SaveState>()?
        .named_entity(SaveId::authored(name))
        .filter(|&entity| world.is_alive(entity))
}

/// The areas a capture of `world` holds.
fn areas(world: &World) -> Vec<String> {
    capture_world(world)
        .unwrap()
        .area_names()
        .map(str::to_owned)
        .collect()
}

#[test]
fn despawn_room_puts_a_room_away_and_keeps_it_registered() {
    let mut world = world();
    let cave = world.spawn_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Marker,)).unwrap();
    // One of its crates is gone already: the other and the instance go.
    world.despawn(cave.object("crate_2").unwrap());
    assert_eq!(world.despawn_room("cave").unwrap(), 2);
    assert!(!world.is_alive(cave.instance()));
    assert!(!world.is_alive(cave.object("crate_1").unwrap()));
    assert_eq!(named(&world, "cave.crate_1"), None);
    // The room is still a room, not live, out of the loaded areas, its
    // names free; the other room is untouched.
    let rooms = world.resource::<RoomRegistry>();
    assert!(rooms.room("cave").is_some());
    assert_eq!(rooms.live("cave"), None);
    assert!(world.resource::<TilemapRegistry>().get("cave").is_some());
    let state = world.resource::<SaveState>();
    assert!(!state.is_loaded("cave") && state.is_loaded("den"));
    assert_eq!(state.name_of(SaveId::authored("cave.crate_1")), None);
    assert!(named(&world, "den.crate_1").is_some());
    assert_eq!(areas(&world), ["den"]);
    // Away already, it despawns nothing; a room the registry lacks is an
    // error.
    assert_eq!(world.despawn_room("cave").unwrap(), 0);
    assert!(matches!(
        world.despawn_room("attic"),
        Err(AreaError::UnknownRoom { .. })
    ));
}

#[test]
fn despawn_room_leaves_a_kept_record() {
    let mut source = world();
    source.spawn_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    let den = source.spawn_room("den", [100.0, 0.0], &(Marker,)).unwrap();
    // Progress in `den`: one crate destroyed.
    source.despawn(den.object("crate_2").unwrap());
    let save = capture_world(&source).unwrap();

    // A World that has spawned `cave` alone keeps `den`'s record.
    let mut world = world();
    world.spawn_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    restore_world(&mut world, &save, &(Marker,)).unwrap();
    assert!(world.resource::<SaveState>().is_kept("den"));
    // Spawned without entering, the area is loaded beside its kept record;
    // put away, it is kept as before, and a capture still carries it.
    world.spawn_room("den", [100.0, 0.0], &(Marker,)).unwrap();
    assert!(world.resource::<SaveState>().is_loaded("den"));
    assert_eq!(world.despawn_room("den").unwrap(), 3);
    let state = world.resource::<SaveState>();
    assert!(state.is_kept("den"), "the player's progress there");
    assert!(!state.is_loaded("den"));
    assert_eq!(areas(&world), ["cave", "den"]);
    let again = serde_json::to_value(capture_world(&world).unwrap()).unwrap();
    let saved = serde_json::to_value(&save).unwrap();
    assert_eq!(
        again["areas"]["den"], saved["areas"]["den"],
        "the record as the save had it"
    );
    assert!(saved["areas"]["den"].is_object());
}

#[test]
fn a_room_spawns_again_after_despawn_room() {
    let mut world = world();
    world.spawn_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    assert!(matches!(
        world.spawn_room("cave", [0.0, 0.0], &(Marker,)),
        Err(AreaError::Live { .. })
    ));
    world.despawn_room("cave").unwrap();
    let again = world.spawn_room("cave", [50.0, 0.0], &(Marker,)).unwrap();
    assert!(world.is_alive(again.instance()));
    assert_eq!(again.objects().count(), 2);
    assert_eq!(
        named(&world, "cave.crate_1"),
        again.object("crate_1"),
        "named again"
    );
    assert!(world.resource::<SaveState>().is_loaded("cave"));
    assert_eq!(world.get::<Marker>(again.instance()), Some(&Marker));
}

// 8.1's third plan: rooms spawned in slices.

#[test]
fn a_room_spawned_in_slices_matches_one_spawned_at_once() {
    let mut whole = world();
    let at_once = whole.spawn_room("cave", [8.0, 0.0], &(Marker,)).unwrap();
    let mut sliced = world();
    let mut load = sliced.begin_room("cave", [8.0, 0.0], &(Marker,)).unwrap();
    assert_eq!((load.room(), load.left()), ("cave", 2));
    assert_eq!(
        sliced.resource::<RoomRegistry>().live("cave"),
        Some(load.instance()),
        "live from its beginning"
    );
    assert!(!load.spawn_next(&mut sliced, 1, &(Marker,)).unwrap());
    assert!(load.spawn_next(&mut sliced, 1, &(Marker,)).unwrap());
    assert!(
        load.spawn_next(&mut sliced, 4, &(Marker,)).unwrap(),
        "none left"
    );
    let in_slices = load.finish(&mut sliced).unwrap();
    assert_eq!(in_slices, at_once);
    assert_eq!(
        serde_json::to_string(&capture_world(&sliced).unwrap()).unwrap(),
        serde_json::to_string(&capture_world(&whole).unwrap()).unwrap()
    );
    for (_, object) in in_slices.objects() {
        assert_eq!(sliced.get::<Marker>(object), Some(&Marker));
    }
    assert!(!sliced.resource::<SaveState>().is_loading("cave"));
}

#[test]
fn a_capture_refuses_while_a_room_loads_in_slices() {
    use crate::save::CaptureError;
    let mut world = world();
    let mut load = world.begin_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    load.spawn_next(&mut world, 1, &(Marker,)).unwrap();
    assert!(world.resource::<SaveState>().is_loading("cave"));
    assert_eq!(
        capture_world(&world).unwrap_err(),
        CaptureError::Loading {
            area: "cave".to_owned()
        }
    );
    assert!(matches!(
        world.begin_room("cave", [0.0, 0.0], &(Marker,)),
        Err(AreaError::Live { .. })
    ));
    assert!(matches!(
        world.unload_room("cave"),
        Err(AreaError::Loading { .. })
    ));
    load.spawn_next(&mut world, 1, &(Marker,)).unwrap();
    load.finish(&mut world).unwrap();
    assert!(capture_world(&world).is_ok());
    // A load finished with objects left is refused and stays open until
    // the room is put away.
    let load = world.begin_room("den", [64.0, 0.0], &(Marker,)).unwrap();
    assert!(matches!(
        load.finish(&mut world),
        Err(AreaError::Unfinished { left: 2, .. })
    ));
    assert!(capture_world(&world).is_err());
    world.despawn_room("den").unwrap();
    assert!(capture_world(&world).is_ok());
}

#[test]
fn an_abandoned_load_leaves_no_entity_name_or_mark() {
    let mut world = world();
    let before = world.entity_count();
    let mut load = world.begin_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    load.spawn_next(&mut world, 1, &(Marker,)).unwrap();
    let instance = load.instance();
    load.abandon(&mut world);
    assert!(!world.is_alive(instance));
    assert_eq!(world.entity_count(), before);
    assert_eq!(named(&world, "cave.crate_1"), None);
    assert_eq!(world.resource::<RoomRegistry>().live("cave"), None);
    let state = world.resource::<SaveState>();
    assert!(!state.is_loading("cave") && !state.is_loaded("cave"));
    assert_eq!(state.name_of(SaveId::authored("cave.crate_1")), None);
    assert!(areas(&world).is_empty());
    // The room spawns again whole.
    let again = world.spawn_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    assert_eq!(again.objects().count(), 2);
}

/// Room `id`, 2 × 2 cells of 32, with `orientation` when given, inserted.
fn insert_oriented(world: &mut World, id: &str, orientation: Option<&str>) {
    let mut room = json!({ "version": 1, "cell": [32, 32], "size": [2, 2] });
    if let Some(orientation) = orientation {
        room["orientation"] = json!(orientation);
    }
    world
        .insert_room(id, Room::from_json(&room.to_string()).unwrap())
        .unwrap();
}

#[test]
fn orientation_a_room_that_gives_one_sets_the_world_at_its_spawn() {
    let mut whole = world();
    insert_oriented(&mut whole, "crypt", Some("isometric"));
    assert!(!whole.has_resource::<Orientation>());
    whole.spawn_room("crypt", [0.0, 0.0], &(Marker,)).unwrap();
    assert_eq!(
        whole.get_resource::<Orientation>(),
        Some(&Orientation::Isometric)
    );
    // A load in slices sets it at its finish, not before.
    let mut sliced = world();
    insert_oriented(&mut sliced, "crypt", Some("isometric"));
    let load = sliced.begin_room("crypt", [0.0, 0.0], &(Marker,)).unwrap();
    assert!(
        !sliced.has_resource::<Orientation>(),
        "not at its beginning"
    );
    load.finish(&mut sliced).unwrap();
    assert_eq!(Orientation::of(&sliced), Orientation::Isometric);
    // The last room that gives one wins.
    insert_oriented(&mut whole, "yard", Some("orthogonal"));
    whole.spawn_room("yard", [100.0, 0.0], &(Marker,)).unwrap();
    assert_eq!(Orientation::of(&whole), Orientation::Orthogonal);
}

#[test]
fn orientation_equal_to_the_worlds_leaves_the_world_as_it_was() {
    // An orthogonal game holds no resource, and a room saying orthogonal
    // inserts none.
    let mut world = world();
    insert_oriented(&mut world, "yard", Some("orthogonal"));
    world.spawn_room("yard", [0.0, 0.0], &(Marker,)).unwrap();
    assert!(!world.has_resource::<Orientation>());
    // Nor does a room without the field.
    world.spawn_room("cave", [64.0, 0.0], &(Marker,)).unwrap();
    assert!(!world.has_resource::<Orientation>());
}

#[test]
fn orientation_absent_from_a_room_leaves_an_isometric_world_isometric() {
    let mut world = world();
    world.insert_resource(Orientation::Isometric);
    // `cave` has no orientation, as a generated room has none.
    world.spawn_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    assert_eq!(
        world.get_resource::<Orientation>(),
        Some(&Orientation::Isometric)
    );
    let mut load = world.begin_room("den", [64.0, 0.0], &(Marker,)).unwrap();
    load.spawn_next(&mut world, 4, &(Marker,)).unwrap();
    load.finish(&mut world).unwrap();
    assert_eq!(Orientation::of(&world), Orientation::Isometric);
}

// Redo 8.13: rooms on floors.

/// A World with physics, the physics layers `world` 0, `solid` 1,
/// `world_1` 2 and `solid_1` 3, the prefab `crate` (a box), and rooms
/// `cave` and `den`, each on floors with level 1, `crate_1` on floor 1 and
/// `crate_2` on floor 0.
fn storeyed_world() -> World {
    let mut world = World::new();
    PhysicsPlugin.build(&mut Schedule::new(), &mut world);
    world.insert_resource(PhysicsLayers::new([
        ("world".to_owned(), 0),
        ("solid".to_owned(), 1),
        ("world_1".to_owned(), 2),
        ("solid_1".to_owned(), 3),
    ]));
    let mut prefabs = PrefabRegistry::new();
    let data: PrefabData = serde_json::from_value(json!({ "tag": "crate",
        "components": { "rigid_body": { "kind": "dynamic",
            "shape": { "kind": "aabb", "half_extents": [8, 8] } } } }))
    .unwrap();
    prefabs.insert("crate".into(), data);
    world.insert_resource(prefabs);
    for id in ["cave", "den"] {
        let room = json!({ "version": 1, "cell": [16, 16], "size": [4, 4],
            "floors": { "base": ["world", "solid"],
                        "levels": [{ "floor": 1, "layers": ["world_1", "solid_1"] }] },
            "objects": [{ "id": "crate_1", "prefab": "crate", "at": [1, 1], "floor": 1 },
                        { "id": "crate_2", "prefab": "crate", "at": [2, 1] }] });
        world
            .insert_room(id, Room::from_json(&room.to_string()).unwrap())
            .unwrap();
    }
    world
}

fn body(world: &World, entity: Entity) -> RigidBody {
    *world.get::<RigidBody>(entity).unwrap()
}

#[test]
fn storeyed_a_spawn_sets_the_table_and_puts_each_object_on_its_floor() {
    let mut world = storeyed_world();
    assert!(!world.has_resource::<Floors>());
    let cave = world.spawn_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    let compiled = world.resource::<RoomRegistry>().rooms["cave"]
        .compiled
        .floors
        .clone();
    assert_eq!(Some(world.resource::<Floors>()), compiled.as_deref());
    let upstairs = cave.object("crate_1").unwrap();
    assert_eq!(world.get::<Floor>(upstairs), Some(&Floor(1)));
    assert_eq!(body(&world, upstairs).layers, 1 << 2, "floor 1's `world`");
    assert_eq!(body(&world, upstairs).mask, !0b11, "floor 1's copies");
    // Floor 0's object takes no `Floor`, its mask the base's alone, before
    // its naming: a capture finds it as it was named.
    let ground = cave.object("crate_2").unwrap();
    assert_eq!(world.get::<Floor>(ground), None);
    assert_eq!(
        (body(&world, ground).layers, body(&world, ground).mask),
        (1, !0b1100)
    );
    // The pass a step runs first leaves both as named: a capture writes
    // neither body.
    crate::floors::floors_pass(&mut world);
    let text = serde_json::to_string(&capture_world(&world).unwrap()).unwrap();
    assert!(!text.contains("rigid_body"), "{text}");
}

#[test]
fn storeyed_a_second_spawn_of_an_equal_table_leaves_the_world_as_it_was() {
    let mut world = storeyed_world();
    let cave = world.spawn_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    let table = world.resource::<Floors>().clone();
    // A `Floor` code inserted, which only a pass or a table set again takes.
    let ground = cave.object("crate_2").unwrap();
    world.insert(ground, Floor(1));
    let before = body(&world, ground);
    let den = world.spawn_room("den", [100.0, 0.0], &(Marker,)).unwrap();
    assert_eq!(world.resource::<Floors>(), &table);
    assert_eq!(body(&world, ground), before, "no table set again, no pass");
    assert_eq!(body(&world, den.object("crate_1").unwrap()).layers, 1 << 2);
    // A load in slices puts each object on its floor as it spawns.
    world.despawn_room("den").unwrap();
    let mut load = world.begin_room("den", [100.0, 0.0], &(Marker,)).unwrap();
    load.spawn_next(&mut world, 1, &(Marker,)).unwrap();
    let first = named(&world, "den.crate_1").unwrap();
    assert_eq!(body(&world, first).layers, 1 << 2);
    while !load.spawn_next(&mut world, 1, &(Marker,)).unwrap() {}
    load.finish(&mut world).unwrap();
}

#[test]
fn storeyed_a_refused_table_puts_its_objects_on_a_floor_the_world_has() {
    let mut world = storeyed_world();
    world.spawn_room("cave", [0.0, 0.0], &(Marker,)).unwrap();
    let table = world.resource::<Floors>().clone();
    world.insert_resource(PhysicsLayers::new([
        ("world".to_owned(), 0),
        ("solid".to_owned(), 1),
        ("world_1".to_owned(), 2),
        ("solid_1".to_owned(), 3),
        ("attic".to_owned(), 4),
    ]));
    let loft = json!({ "version": 1, "cell": [16, 16], "size": [4, 4],
        "floors": { "base": ["world"], "levels": [{ "floor": 2, "layers": ["attic"] }] },
        "objects": [{ "id": "crate_1", "prefab": "crate", "at": [1, 1], "floor": 2 }] });
    world
        .insert_room("loft", Room::from_json(&loft.to_string()).unwrap())
        .unwrap();
    let loft = world.spawn_room("loft", [100.0, 0.0], &(Marker,)).unwrap();
    assert_eq!(world.resource::<Floors>(), &table, "another base, refused");
    let crate_1 = loft.object("crate_1").unwrap();
    assert_eq!(
        world.get::<Floor>(crate_1),
        None,
        "floor 2 is not the World's"
    );
    assert_eq!(body(&world, crate_1).layers, 1);
}
