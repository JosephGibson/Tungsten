//! Rooms and tilesets: reading, checks, the canonical form and schemas.

use super::*;

/// A room setting every field the format has.
pub(crate) const FULL: &str = r#"{
  "version": 1,
  "cell": [16, 16],
  "size": [40, 24],
  "orientation": "isometric",
  "floors": { "storey": 40, "above": "cut", "base": ["world", "terrain"],
    "levels": [{ "floor": 1, "layers": ["world_1", "terrain_1"] }] },
  "tileset": "cave",
  "layers": [
    { "name": "art", "z": 1, "unlit": true, "tint": [200, 220, 255, 255], "floor": 1 },
    { "name": "solid", "kind": "collision", "layers": ["terrain"], "mask": ["player", "enemy"],
      "cells": { "7,19": "rock_crack", "8,19": null } }
  ],
  "shapes": [
    { "id": "floor", "rect": [0, 20, 40, 4], "tile": "rock", "layers": ["art", "solid"] },
    { "id": "ramp", "polygon": [[10, 20], [14, 16], [14, 20]], "tile": "rock", "layers": ["art", "solid"] },
    { "id": "bridge", "line": [[18, 12], [26, 12]], "tile": "plank", "layers": ["art", "solid"] },
    { "id": "pit", "rect": [30, 20, 3, 4], "tile": null, "layers": ["art", "solid"] }
  ],
  "objects": [
    { "id": "crate_1", "prefab": "crate", "at": [12, 19], "on": "floor", "floor": 1 },
    { "id": "crawler_2", "prefab": "crawler", "at": [22.5, 11], "set": { "health.max": 30 }, "generator": "caves" }
  ],
  "places": [
    { "id": "player_start", "point": [2, 19] },
    { "id": "arena", "rect": [20, 4, 16, 16], "to": "hall.arena", "floor": 1, "cutaway": true },
    { "id": "main", "route": ["player_start", [16, 15], "exit"], "by": "player" },
    { "id": "exit", "point": [39, 19], "to": "hall.west_door", "climb": 0.5 }
  ],
  "post": [{ "kind": "bloom", "params": { "threshold": 0.8, "knee": 0.2, "intensity": 0.6, "radius": 1.0 } }],
  "ambient": [0.1, 0.1, 0.16],
  "budget": { "lights": 16, "objects": 1024 }
}"#;

/// A tileset setting every field the format has.
pub(crate) const FULL_TILESET: &str = r#"{
  "version": 1,
  "tiles": [
    { "sprite": "rock", "style": "rock" },
    { "sprite": "rock_1", "style": "rock", "mask": 1, "weight": 2 },
    { "sprite": "rock_45_br", "style": "rock", "slope": "45 br" },
    { "sprite": "rock_crack", "material": "stone", "health": 10, "broken": "rubble" },
    { "sprite": "rubble" },
    { "sprite": "plank", "one_way": true },
    { "sprite": "arch", "whole": true, "cut": "rubble" }
  ]
}"#;

fn error(json: &str) -> RoomError {
    Room::from_json(json).expect_err("the room fails")
}

#[test]
fn a_room_reads_its_version_first() {
    let err = error(r#"{ "version": 2, "cell": "nonsense", "colour": 1 }"#);
    assert_eq!(err.field, "version");
    assert_eq!(
        err.message,
        "version 2 is not supported; this engine reads version 1"
    );
    let err = error(r#"{ "cell": [16, 16], "size": [4, 4] }"#);
    assert_eq!(
        (err.field.as_str(), err.message.as_str()),
        ("version", "missing; this engine reads version 1")
    );
    let err = error(r#"{ "version": "1", "cell": [16, 16], "size": [4, 4] }"#);
    assert_eq!(err.field, "version");
    assert_eq!(error("[]").message, "a room file is a JSON object");
    assert!(error("{ not json").message.starts_with("not JSON"));
    let err = Tileset::from_json(r#"{ "version": 3, "tiles": 7 }"#).unwrap_err();
    assert_eq!(
        err.to_string(),
        "version: version 3 is not supported; this engine reads version 1"
    );
}

#[test]
fn an_unknown_field_fails_with_its_path() {
    let err = error(
        r#"{ "version": 1, "cell": [16, 16], "size": [4, 4],
             "objects": [{ "id": "a", "prefab": "p", "at": [0, 0] },
                         { "id": "b", "prefab": "p", "at": [1, 1], "colour": 1 }] }"#,
    );
    assert_eq!(err.field, "objects[1].colour");
    assert!(err.message.starts_with("unknown field `colour`"), "{err}");
    let err = error(r#"{ "version": 1, "cell": [16, 16], "size": [4, 4], "sizes": [1, 1] }"#);
    assert_eq!(err.field, "sizes");
    let err = error(r#"{ "version": 1, "cell": [16, 16], "size": [4, "x"] }"#);
    assert_eq!(err.field, "size[1]");
    // A check past the model names its path too.
    let err = error(
        r#"{ "version": 1, "cell": [16, 16], "size": [4, 4],
             "objects": [{ "id": "a", "prefab": "p", "at": [9, 0] }] }"#,
    );
    assert_eq!(
        err.to_string(),
        "objects[0].at: [9, 0] is past the room's 4 \u{d7} 4 cells"
    );
    let err = Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "a", "shape": 1 }] }"#)
        .unwrap_err();
    assert_eq!(err.field, "tiles[0].shape");
}

#[test]
fn the_canonical_form_reads_back_as_the_same_room() {
    let room = Room::from_json(FULL).unwrap();
    let canonical = room.to_canonical();
    assert_eq!(Room::from_json(&canonical).unwrap(), room);
    assert!(canonical.ends_with("}\n"));
    // Arrays of numbers on one line, a polygon's points one a line, keys
    // sorted, whole numbers without a fraction.
    assert!(
        canonical.contains("\n  \"cell\": [16, 16],\n"),
        "{canonical}"
    );
    assert!(
        canonical.contains(
            "\"polygon\": [\n        [10, 20],\n        [14, 16],\n        [14, 20]\n      ],"
        ),
        "{canonical}"
    );
    assert!(canonical.contains("\"at\": [22.5, 11]"), "{canonical}");
    assert!(
        canonical.contains("\"tile\": null"),
        "a shape's tile is always given"
    );
    assert!(
        canonical.find("\"ambient\"").unwrap() < canonical.find("\"budget\"").unwrap(),
        "keys sorted"
    );
    // Defaults are left out.
    let bare = Room::from_json(
        r#"{ "version": 1, "cell": [8, 8], "size": [2, 2], "layers": [], "budget": {} }"#,
    )
    .unwrap();
    assert_eq!(
        bare.to_canonical(),
        "{\n  \"budget\": {},\n  \"cell\": [8, 8],\n  \"size\": [2, 2],\n  \"version\": 1\n}\n"
    );
    let tileset = Tileset::from_json(FULL_TILESET).unwrap();
    assert_eq!(
        Tileset::from_json(&tileset.to_canonical()).unwrap(),
        tileset
    );
}

#[test]
fn the_canonical_form_is_its_own_canonical_form() {
    let canonical = Room::from_json(FULL).unwrap().to_canonical();
    assert_ne!(canonical, FULL, "the file is not canonical as written");
    assert_eq!(
        Room::from_json(&canonical).unwrap().to_canonical(),
        canonical
    );
    let tileset = Tileset::from_json(FULL_TILESET).unwrap().to_canonical();
    assert_eq!(
        Tileset::from_json(&tileset).unwrap().to_canonical(),
        tileset
    );
}

#[test]
fn ids_are_unique_across_shapes_objects_and_places() {
    let room = |places: &str| {
        format!(
            r#"{{ "version": 1, "cell": [16, 16], "size": [8, 8], "tileset": "cave",
                 "layers": [{{ "name": "art" }}],
                 "shapes": [{{ "id": "floor", "rect": [0, 6, 8, 2], "tile": "rock", "layers": ["art"] }}],
                 "objects": [{{ "id": "crate_1", "prefab": "crate", "at": [1, 5] }}],
                 "places": {places} }}"#
        )
    };
    let err = error(&room(
        r#"[{ "id": "start", "point": [1, 1] }, { "id": "floor", "point": [2, 2] }]"#,
    ));
    assert_eq!(
        err.to_string(),
        "places[1].id: `floor` is also shapes[0]'s ID"
    );
    let err = error(&room(r#"[{ "id": "crate_1", "point": [1, 1] }]"#));
    assert_eq!(
        err.to_string(),
        "places[0].id: `crate_1` is also objects[0]'s ID"
    );
    let err = error(&room(r#"[{ "id": "Start", "point": [1, 1] }]"#));
    assert_eq!(err.field, "places[0].id");
    assert!(err.message.contains("[a-z][a-z0-9_]*"), "{err}");
    assert!(Room::from_json(&room(r#"[{ "id": "start", "point": [1, 1] }]"#)).is_ok());
}

#[test]
fn a_sprite_given_twice_in_a_tileset_fails_the_load() {
    let err = Tileset::from_json(
        r#"{ "version": 1, "tiles": [{ "sprite": "rock" }, { "sprite": "moss" }, { "sprite": "rock", "one_way": true }] }"#,
    )
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        "tiles[2].sprite: sprite `rock` is also tiles[0]'s; a sprite names one tile"
    );
    // The tile properties' own rules, and one brush a style.
    let err = Tileset::from_json(
        r#"{ "version": 1, "tiles": [{ "sprite": "rock", "broken": "rubbl", "health": 2 }, { "sprite": "rubble" }] }"#,
    )
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        "tiles[0].broken: no tile `rubbl`; did you mean `rubble`?"
    );
    let err = Tileset::from_json(
        r#"{ "version": 1, "tiles": [{ "sprite": "a", "style": "s" }, { "sprite": "b", "style": "s" }] }"#,
    )
    .unwrap_err();
    assert_eq!(err.field, "tiles[1].style");
    let err = Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "a", "weight": 2 }] }"#)
        .unwrap_err();
    assert_eq!(err.to_string(), "tiles[0]: `weight` needs `mask`");
    let err =
        Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "a", "slope": "46 br" }] }"#)
            .unwrap_err();
    assert_eq!(err.field, "tiles[0].slope");
}

/// Each key of `value`, an instance of `schema` within `root`, against the
/// schema's properties, recursively; and each property the schema names
/// against the instance, so neither has a field the other lacks.
fn same_fields(value: &Value, schema: &Value, root: &Value, path: &str, seen: &mut Vec<String>) {
    let schema = match schema.get("$ref").and_then(Value::as_str) {
        Some(reference) => {
            let name = reference.trim_start_matches("#/$defs/");
            &root["$defs"][name]
        }
        None => schema,
    };
    match value {
        Value::Object(fields) => {
            let Some(properties) = schema.get("properties").and_then(Value::as_object) else {
                return;
            };
            for (key, field) in fields {
                let property = properties
                    .get(key)
                    .unwrap_or_else(|| panic!("{path}.{key}: not in the schema"));
                seen.push(format!("{path}.{key}"));
                same_fields(field, property, root, &format!("{path}.{key}"), seen);
            }
            for key in properties.keys() {
                assert!(
                    fields.contains_key(key) || path.contains('[') || path.is_empty(),
                    "{path}.{key}: the schema names a field the model lacks"
                );
            }
        }
        Value::Array(items) => {
            if let Some(items_schema) = schema.get("items") {
                for (at, item) in items.iter().enumerate() {
                    same_fields(item, items_schema, root, &format!("{path}[{at}]"), seen);
                }
            }
        }
        _ => {}
    }
}

/// Every property under `schema`, by its path, that has no `description`.
fn undescribed(schema: &Value, path: &str, missing: &mut Vec<String>) {
    if let Some(properties) = schema.get("properties").and_then(Value::as_object) {
        for (name, property) in properties {
            let at = format!("{path}.{name}");
            let described = property["description"]
                .as_str()
                .is_some_and(|text| !text.is_empty());
            if !described {
                missing.push(at.clone());
            }
            undescribed(property, &at, missing);
        }
    }
    if let Some(definitions) = schema.get("$defs").and_then(Value::as_object) {
        for (name, definition) in definitions {
            undescribed(definition, &format!("$defs.{name}"), missing);
        }
    }
}

#[test]
fn the_schemas_describe_every_property() {
    for (name, schema) in [("room", json_schema()), ("tileset", tileset::json_schema())] {
        let mut missing = Vec::new();
        undescribed(&schema, name, &mut missing);
        assert!(missing.is_empty(), "no description: {missing:?}");
        assert!(schema["description"].is_string(), "{name}");
    }
    // The conventions an author needs are in the text itself.
    let room = json_schema();
    let at = room["$defs"]["object"]["properties"]["at"]["description"]
        .as_str()
        .unwrap();
    assert!(at.contains("in cells") && at.contains("y down"), "{at}");
    let rect = room["$defs"]["shape"]["properties"]["rect"]["description"]
        .as_str()
        .unwrap();
    assert!(rect.contains("[col, row, width, height]"), "{rect}");
}

#[test]
fn the_schemas_name_every_field() {
    let room: Value = serde_json::from_str(&Room::from_json(FULL).unwrap().to_canonical()).unwrap();
    let schema = json_schema();
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    let mut seen = Vec::new();
    same_fields(&room, &schema, &schema, "", &mut seen);
    // Every property of the room and of each item's definition appears in
    // the full room, so the schema lists no field the model lacks.
    let top: Vec<&String> = schema["properties"].as_object().unwrap().keys().collect();
    for key in top {
        assert!(room.get(key).is_some(), "the full room sets `{key}`");
    }
    for (definition, list) in [
        ("layer", "layers"),
        ("shape", "shapes"),
        ("object", "objects"),
        ("place", "places"),
    ] {
        for key in schema["$defs"][definition]["properties"]
            .as_object()
            .unwrap()
            .keys()
        {
            let set = room[list]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item.get(key).is_some());
            assert!(set, "some {definition} in the full room sets `{key}`");
        }
    }
    let tileset: Value =
        serde_json::from_str(&Tileset::from_json(FULL_TILESET).unwrap().to_canonical()).unwrap();
    let schema = tileset::json_schema();
    same_fields(&tileset, &schema, &schema, "", &mut seen);
    for key in schema["$defs"]["tile"]["properties"]
        .as_object()
        .unwrap()
        .keys()
    {
        let set = tileset["tiles"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tile| tile.get(key).is_some());
        assert!(set, "some tile in the full tileset sets `{key}`");
    }
    assert!(seen.iter().any(|path| path == ".places[2].by"), "{seen:?}");
}

mod spawning {
    use glam::{Vec2, Vec3};
    use serde::Deserialize;
    use serde_json::json;

    use super::*;
    use crate::assets::{PrefabData, PrefabRegistry, TilemapRegistry};
    use crate::ecs::{Entity, World};
    use crate::lighting::AmbientLight;
    use crate::post::{PostPass, PostStack};
    use crate::save::{AreaError, SaveId, SaveState, Saved};

    #[derive(Debug, Clone, PartialEq, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Health {
        max: u32,
    }

    /// What a spawn's `with` gives.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Marker(u32);

    /// A World with the prefab `crate` and the cave tileset.
    fn world() -> World {
        let mut world = World::new();
        world.register_component::<Health>("health");
        let mut prefabs = PrefabRegistry::new();
        let crate_prefab: PrefabData = serde_json::from_value(
            json!({ "tag": "crate", "components": { "health": { "max": 3 } } }),
        )
        .unwrap();
        prefabs.insert("crate".into(), crate_prefab);
        world.insert_resource(prefabs);
        let mut rooms = RoomRegistry::new();
        rooms.insert_tileset("cave", Tileset::from_json(FULL_TILESET).unwrap());
        world.insert_resource(rooms);
        world
    }

    /// An 8 × 4 room on the cave tileset with two crates.
    fn crates(extra: &str) -> Room {
        Room::from_json(&format!(
            r#"{{ "version": 1, "cell": [16, 16], "size": [8, 4], "tileset": "cave",
                 "layers": [{{ "name": "solid", "kind": "collision" }}],
                 "shapes": [{{ "id": "floor", "rect": [0, 3, 8, 1], "tile": "rock", "layers": ["solid"] }}],
                 "objects": [{{ "id": "crate_1", "prefab": "crate", "at": [1, 2] }},
                             {{ "id": "crate_2", "prefab": "crate", "at": [5.5, 2] }}],
                 "places": [{{ "id": "start", "point": [0.5, 2] }}] {extra} }}"#
        ))
        .unwrap()
    }

    fn name_of(world: &World, entity: Entity) -> String {
        let saved = world.get::<Saved>(entity).expect("named");
        world
            .resource::<SaveState>()
            .name_of(saved.id())
            .unwrap()
            .to_owned()
    }

    #[test]
    fn spawn_room_names_each_object_room_dot_id_and_returns_them_by_id() {
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        assert!(world.resource::<TilemapRegistry>().get("cave").is_some());
        let spawned = world
            .spawn_room("cave", [100.0, 50.0], &(Marker(1),))
            .unwrap();
        let ids: Vec<&str> = spawned.objects().map(|(id, _)| id).collect();
        assert_eq!(ids, ["crate_1", "crate_2"]);
        let first = spawned.object("crate_1").unwrap();
        assert_eq!(name_of(&world, first), "cave.crate_1");
        assert_eq!(world.get::<Saved>(first).unwrap().area(), Some("cave"));
        assert_eq!(
            world
                .get::<crate::components::Transform>(first)
                .unwrap()
                .position,
            Vec2::new(116.0, 82.0),
            "the origin plus at × cell"
        );
        assert_eq!(
            world.get::<Health>(spawned.object("crate_2").unwrap()),
            Some(&Health { max: 3 })
        );
        assert_eq!(
            spawned.place("start").unwrap().shape,
            PlaceShape::Point(Vec2::new(108.0, 82.0)),
            "a place in world pixels"
        );
        assert_eq!(
            world
                .resource::<RoomRegistry>()
                .place("cave", "start")
                .unwrap()
                .shape,
            PlaceShape::Point(Vec2::new(8.0, 32.0)),
            "in the room's own"
        );
        assert_eq!(
            world.resource::<RoomRegistry>().live("cave"),
            Some(spawned.instance())
        );
        assert!(world.resource::<SaveState>().is_loaded("cave"));
    }

    #[test]
    fn two_rooms_with_the_same_ids_spawn_side_by_side() {
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        world.insert_room("den", crates("")).unwrap();
        let cave = world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        let den = world
            .spawn_room("den", [200.0, 0.0], &(Marker(2),))
            .unwrap();
        let (a, b) = (
            cave.object("crate_1").unwrap(),
            den.object("crate_1").unwrap(),
        );
        assert_ne!(a, b);
        assert_eq!(name_of(&world, a), "cave.crate_1");
        assert_eq!(name_of(&world, b), "den.crate_1");
        assert_ne!(
            world.get::<Saved>(a).unwrap().id(),
            world.get::<Saved>(b).unwrap().id()
        );
        assert!(world.is_alive(a) && world.is_alive(b));
    }

    #[test]
    fn spawning_a_live_room_again_fails_and_spawns_nothing() {
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        let count = world.entity_count();
        let err = world
            .spawn_room("cave", [300.0, 0.0], &(Marker(1),))
            .unwrap_err();
        assert!(
            matches!(err, AreaError::Live { ref room } if room == "cave"),
            "{err}"
        );
        assert_eq!(world.entity_count(), count, "nothing spawned");
        assert!(matches!(
            world.spawn_room("cove", [0.0, 0.0], &(Marker(1),)),
            Err(AreaError::UnknownRoom { .. })
        ));
    }

    #[test]
    fn a_room_whose_objects_all_died_still_refuses_a_second_spawn() {
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        let spawned = world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        for (_, entity) in spawned.objects() {
            world.despawn(entity);
        }
        assert!(matches!(
            world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)),
            Err(AreaError::Live { .. })
        ));
    }

    #[test]
    fn a_room_spawns_again_once_its_instance_is_gone() {
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        let first = world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        world.despawn(first.instance());
        for (_, entity) in first.objects() {
            world.despawn(entity);
        }
        let second = world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        assert_ne!(second.instance(), first.instance());
        let again = second.object("crate_1").unwrap();
        assert_eq!(
            name_of(&world, again),
            "cave.crate_1",
            "the name taken again"
        );
        assert_eq!(
            world
                .resource::<SaveState>()
                .named_entity(SaveId::authored("cave.crate_1")),
            Some(again)
        );
    }

    #[test]
    fn spawn_room_sets_the_rooms_post_stack_and_ambient_light() {
        let mut world = world();
        let lit =
            crates(r#", "post": [{ "kind": "pixelate", "params": 4 }], "ambient": [0.25, 0.5, 1]"#);
        world.insert_room("lit", lit).unwrap();
        world.insert_room("plain", crates("")).unwrap();
        world.insert_resource(AmbientLight(Vec3::ONE));
        world
            .spawn_room("plain", [0.0, 0.0], &(Marker(1),))
            .unwrap();
        assert!(
            !world.has_resource::<PostStack>(),
            "a room without them leaves them"
        );
        assert_eq!(world.resource::<AmbientLight>().0, Vec3::ONE);
        world.spawn_room("lit", [0.0, 0.0], &(Marker(1),)).unwrap();
        assert_eq!(world.resource::<PostStack>().0, [PostPass::Pixelate(4.0)]);
        assert_eq!(
            world.resource::<AmbientLight>().0,
            Vec3::new(0.25, 0.5, 1.0)
        );
    }

    #[test]
    fn spawn_room_gives_its_bundle_to_the_instance_and_each_object() {
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        world.insert_room("den", crates("")).unwrap();
        let before = world.counters().archetype_moves;
        let spawned = world.spawn_room("cave", [0.0, 0.0], &(Marker(7),)).unwrap();
        let with = world.counters().archetype_moves - before;
        assert_eq!(world.get::<Marker>(spawned.instance()), Some(&Marker(7)));
        for (id, entity) in spawned.objects() {
            assert_eq!(world.get::<Marker>(entity), Some(&Marker(7)), "{id}");
        }
        // The bundle rides each spawn's own move: a spawn with a bundle of
        // two moves as many times as one with a bundle of one.
        let before = world.counters().archetype_moves;
        world
            .spawn_room("den", [0.0, 0.0], &(Marker(7), Health { max: 9 }))
            .unwrap();
        assert_eq!(world.counters().archetype_moves - before, with);
    }

    /// Despawns `spawned`'s instance and each of its objects.
    fn despawn_all(world: &mut World, spawned: &SpawnedRoom) {
        world.despawn(spawned.instance());
        for (_, entity) in spawned.objects() {
            world.despawn(entity);
        }
    }

    #[test]
    fn remove_room_refuses_a_live_room() {
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        let spawned = world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        for (_, entity) in spawned.objects() {
            world.despawn(entity);
        }
        let err = world.remove_room("cave").unwrap_err();
        assert!(
            matches!(err, AreaError::Live { ref room } if room == "cave"),
            "{err}"
        );
        assert_eq!(
            err.to_string(),
            "room `cave` is live; despawn its instance first"
        );
        assert!(world.resource::<RoomRegistry>().room("cave").is_some());
        assert!(world.resource::<TilemapRegistry>().get("cave").is_some());
        assert!(world.resource::<SaveState>().is_loaded("cave"));
        // An unknown room, and a tilemap's ID that no room registered.
        let map = world
            .resource::<TilemapRegistry>()
            .get("cave")
            .unwrap()
            .clone();
        world
            .resource_mut::<TilemapRegistry>()
            .insert("level".into(), map);
        for id in ["cove", "level"] {
            assert!(matches!(
                world.remove_room(id),
                Err(AreaError::UnknownRoom { ref room }) if room == id
            ));
        }
        assert!(world.resource::<TilemapRegistry>().get("level").is_some());
    }

    #[test]
    fn remove_room_refuses_while_an_entity_named_in_it_lives() {
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        let spawned = world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        world.despawn(spawned.instance());
        let held = |world: &mut World| match world.remove_room("cave") {
            Err(AreaError::Held { room, name }) => {
                assert_eq!(room, "cave");
                name
            }
            other => panic!("expected Held, got {other:?}"),
        };
        assert_eq!(held(&mut world), "cave.crate_1", "the first by name");
        world.despawn(spawned.object("crate_1").unwrap());
        assert_eq!(held(&mut world), "cave.crate_2");
        let err = world.remove_room("cave").unwrap_err();
        assert_eq!(
            err.to_string(),
            "room `cave`'s area names `cave.crate_2`, which lives; despawn it before removing the room"
        );
        assert!(world.resource::<RoomRegistry>().room("cave").is_some());
        assert!(world.resource::<TilemapRegistry>().get("cave").is_some());
        // An entity named in another area holds nothing here.
        let other = world.spawn_with((Marker(2),));
        crate::save::name(&mut world, other, Some("den"), "den.lamp").unwrap();
        world.despawn(spawned.object("crate_2").unwrap());
        assert!(world.remove_room("cave").is_ok());
        assert_eq!(
            world
                .resource::<SaveState>()
                .named_entity(SaveId::authored("den.lamp")),
            Some(other)
        );
    }

    #[test]
    fn remove_room_drops_the_room_its_map_and_its_journal() {
        let mut world = world();
        let room = crates("");
        world
            .insert_room_with_path("cave", room.clone(), "rooms/cave.json".into())
            .unwrap();
        world.insert_room("den", crates("")).unwrap();
        let mut journal = RoomJournal::new();
        journal.record("cave", Vec::new(), Vec::new());
        journal.record("den", Vec::new(), Vec::new());
        world.insert_resource(journal);
        let spawned = world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        despawn_all(&mut world, &spawned);
        assert_eq!(world.remove_room("cave").unwrap(), room, "its document");
        let rooms = world.resource::<RoomRegistry>();
        assert!(rooms.room("cave").is_none() && rooms.compiled("cave").is_none());
        assert!(rooms.path("cave").is_none() && rooms.live("cave").is_none());
        assert_eq!(rooms.ids().collect::<Vec<_>>(), ["den"]);
        assert!(rooms.tileset("cave").is_some(), "its tileset stays");
        assert!(world.resource::<TilemapRegistry>().get("cave").is_none());
        assert!(world.resource::<TilemapRegistry>().get("den").is_some());
        let journal = world.resource::<RoomJournal>();
        assert_eq!((journal.undo_len("cave"), journal.undo_len("den")), (0, 1));
        assert!(matches!(
            world.remove_room("cave"),
            Err(AreaError::UnknownRoom { .. })
        ));
    }

    #[test]
    fn remove_room_forgets_its_areas_names() {
        use crate::save::{capture_world, restore_world};
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        world.insert_room("den", crates("")).unwrap();
        let cave = world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        world
            .spawn_room("den", [200.0, 0.0], &(Marker(1),))
            .unwrap();
        let save = capture_world(&world).unwrap();
        despawn_all(&mut world, &cave);
        let areas = |world: &World| -> Vec<String> {
            capture_world(world)
                .unwrap()
                .area_names()
                .map(str::to_owned)
                .collect()
        };
        assert_eq!(
            areas(&world),
            ["cave", "den"],
            "the dead crates read as gone"
        );
        world.remove_room("cave").unwrap();
        let state = world.resource::<SaveState>();
        assert!(!state.is_loaded("cave") && state.is_loaded("den"));
        for name in ["cave.crate_1", "cave.crate_2"] {
            assert_eq!(state.name_of(SaveId::authored(name)), None, "{name}");
        }
        assert!(state.name_of(SaveId::authored("den.crate_1")).is_some());
        assert_eq!(areas(&world), ["den"]);
        // A kept area goes too: a restore keeps `den`, which this World has
        // not spawned, and its removal forgets the record.
        let mut other = self::world();
        assert!(!other.has_resource::<SaveState>());
        other.insert_room("cave", crates("")).unwrap();
        other.insert_room("den", crates("")).unwrap();
        other.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        restore_world(&mut other, &save, &(Marker(1),)).unwrap();
        assert!(other.resource::<SaveState>().is_kept("den"));
        assert_eq!(areas(&other), ["cave", "den"]);
        other.remove_room("den").unwrap();
        assert!(!other.resource::<SaveState>().is_kept("den"));
        assert_eq!(areas(&other), ["cave"]);
    }

    #[test]
    fn a_removed_room_inserts_and_spawns_again() {
        let mut world = world();
        world.insert_room("cave", crates("")).unwrap();
        let first = world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)).unwrap();
        despawn_all(&mut world, &first);
        world.remove_room("cave").unwrap();
        assert!(matches!(
            world.spawn_room("cave", [0.0, 0.0], &(Marker(1),)),
            Err(AreaError::UnknownRoom { .. })
        ));
        world.insert_room("cave", crates("")).unwrap();
        assert!(world.resource::<TilemapRegistry>().get("cave").is_some());
        let second = world
            .spawn_room("cave", [64.0, 0.0], &(Marker(1),))
            .unwrap();
        let again = second.object("crate_1").unwrap();
        assert_eq!(name_of(&world, again), "cave.crate_1");
        assert_eq!(
            world.resource::<RoomRegistry>().live("cave"),
            Some(second.instance())
        );
        assert!(world.resource::<SaveState>().is_loaded("cave"));
    }
}

#[test]
fn a_mark_that_is_no_id_fails_naming_its_field() {
    let room = |mark: &str| {
        format!(
            r#"{{ "version": 1, "cell": [16, 16], "size": [8, 8],
                 "objects": [{{ "id": "a", "prefab": "crate", "at": [1, 1] }},
                             {{ "id": "b", "prefab": "crate", "at": [2, 1], "generator": {mark} }}] }}"#
        )
    };
    let err = error(&room(r#""Chain""#));
    assert_eq!(err.field, "objects[1].generator");
    assert!(err.message.contains("[a-z][a-z0-9_]*"), "{err}");
    assert_eq!(error(&room(r#""""#)).field, "objects[1].generator");
    assert_eq!(error(&room("3")).field, "objects[1].generator");
    assert!(Room::from_json(&room(r#""chain""#)).is_ok());
}

#[test]
fn the_mark_reads_and_writes_canonically_and_is_skipped_when_absent() {
    let room = Room::from_json(FULL).unwrap();
    assert_eq!(room.objects[1].generator.as_deref(), Some("caves"));
    assert_eq!(room.objects[0].generator, None);
    let canonical = room.to_canonical();
    assert!(
        canonical.contains("\"generator\": \"caves\""),
        "{canonical}"
    );
    assert_eq!(
        canonical.matches("\"generator\"").count(),
        1,
        "absent, not written"
    );
    assert_eq!(Room::from_json(&canonical).unwrap(), room);
}

/// Every fixture room writes the fields it wrote before the mark: no
/// object of theirs carries one, so their canonical text is unchanged.
#[test]
fn the_fixture_rooms_write_no_mark() {
    for text in [
        include_str!("../../../../tungsten/tests/fixtures/rooms/rooms/cave.json"),
        include_str!("../../../../tungsten/tests/fixtures/rooms/rooms/hall.json"),
    ] {
        let room = Room::from_json(text).unwrap();
        let canonical = room.to_canonical();
        let value: Value = serde_json::from_str(&canonical).unwrap();
        for object in value["objects"].as_array().into_iter().flatten() {
            for key in object.as_object().unwrap().keys() {
                assert!(
                    ["id", "prefab", "at", "set", "on"].contains(&key.as_str()),
                    "{key}"
                );
            }
        }
        assert_eq!(
            Room::from_json(&canonical).unwrap().to_canonical(),
            canonical
        );
    }
}

#[test]
fn orientation_absent_keeps_a_room_byte_for_byte_and_given_round_trips() {
    // Every room file today has no orientation: its canonical text holds.
    let bare = r#"{ "version": 1, "cell": [8, 8], "size": [2, 2] }"#;
    let room = Room::from_json(bare).unwrap();
    assert_eq!(room.orientation, None);
    assert_eq!(Room::new([8, 8], [2, 2]), room);
    assert_eq!(
        room.to_canonical(),
        "{\n  \"cell\": [8, 8],\n  \"size\": [2, 2],\n  \"version\": 1\n}\n"
    );
    for text in [
        include_str!("../../../../tungsten/tests/fixtures/rooms/rooms/cave.json"),
        include_str!("../../../../tungsten/tests/fixtures/rooms/rooms/hall.json"),
    ] {
        let room = Room::from_json(text).unwrap();
        assert_eq!(room.orientation, None);
        let canonical = room.to_canonical();
        assert!(!canonical.contains("orientation"), "{canonical}");
        assert_eq!(Room::from_json(&canonical).unwrap(), room);
    }
    // Given, it reads, writes and reads back as itself.
    for (name, orientation) in [
        ("isometric", Orientation::Isometric),
        ("orthogonal", Orientation::Orthogonal),
    ] {
        let text = format!(
            r#"{{ "version": 1, "cell": [32, 32], "size": [4, 4], "orientation": "{name}" }}"#
        );
        let room = Room::from_json(&text).unwrap();
        assert_eq!(room.orientation, Some(orientation));
        let canonical = room.to_canonical();
        assert!(
            canonical.contains(&format!("\"orientation\": \"{name}\"")),
            "{canonical}"
        );
        assert_eq!(Room::from_json(&canonical).unwrap(), room);
    }
    // An unknown one names its field.
    let err = Room::from_json(
        r#"{ "version": 1, "cell": [8, 8], "size": [2, 2], "orientation": "staggered" }"#,
    )
    .unwrap_err();
    assert_eq!(err.field, "orientation", "{err}");
}

#[test]
fn orientation_isometric_refuses_a_room_whose_cells_are_not_square() {
    let err = Room::from_json(
        r#"{ "version": 1, "cell": [32, 16], "size": [4, 4], "orientation": "isometric" }"#,
    )
    .unwrap_err();
    assert_eq!(
        err.to_string(),
        "cell: an isometric room's cells are square (got [32, 16])"
    );
    // Orthogonal, or no orientation, takes any cell.
    for orientation in [r#", "orientation": "orthogonal""#, ""] {
        let text = format!(r#"{{ "version": 1, "cell": [32, 16], "size": [4, 4]{orientation} }}"#);
        assert!(Room::from_json(&text).is_ok(), "{text}");
    }
    // A room built in code is checked alike.
    let mut room = Room::new([32, 16], [4, 4]);
    room.orientation = Some(Orientation::Isometric);
    assert_eq!(room.validate().unwrap_err().field, "cell");
}

#[test]
fn orientation_the_schema_names_its_two_values() {
    let schema = json_schema();
    let field = &schema["properties"]["orientation"];
    assert_eq!(field["enum"], json!(["orthogonal", "isometric"]));
    assert!(
        field["description"].as_str().unwrap().contains("square"),
        "{field}"
    );
    let room = Room::from_json(FULL).unwrap();
    assert_eq!(room.orientation, Some(Orientation::Isometric));
}

// Redo 8.12: a tile's `cut` variant.

#[test]
fn cut_variant_the_tileset_resolves_its_sprite_to_a_tile() {
    let tileset = Tileset::from_json(
        r#"{ "version": 1, "tiles": [
            { "sprite": "wall", "cut": "wall_cut" },
            { "sprite": "wall_cut" },
            { "sprite": "pillar" }
        ] }"#,
    )
    .unwrap();
    let props = tileset.props().unwrap();
    let cuts: Vec<crate::assets::TileIndex> = props.iter().map(|props| props.cut).collect();
    assert_eq!(
        cuts,
        [
            1,
            crate::assets::tilemap::EMPTY_TILE,
            crate::assets::tilemap::EMPTY_TILE
        ]
    );
    let canonical = tileset.to_canonical();
    assert!(canonical.contains(r#""cut": "wall_cut""#), "{canonical}");
    assert_eq!(Tileset::from_json(&canonical).unwrap(), tileset);
}

#[test]
fn cut_variant_naming_a_sprite_no_tile_has_is_refused() {
    let err = Tileset::from_json(
        r#"{ "version": 1, "tiles": [
            { "sprite": "wall", "cut": "wall_cutt" },
            { "sprite": "wall_cut" }
        ] }"#,
    )
    .unwrap_err();
    assert_eq!(err.field, "tiles[0].cut");
    assert!(
        err.message.starts_with("no tile `wall_cutt`"),
        "{}",
        err.message
    );
}

#[test]
fn cut_variant_the_schema_names_it() {
    let schema = tileset::json_schema();
    let cut = &schema["$defs"]["tile"]["properties"]["cut"];
    assert_eq!(cut["type"], "string");
    let description = cut["description"].as_str().unwrap();
    assert!(description.contains("view focus"), "{description}");
}

// Redo 8.13: rooms on floors.

/// A room without `floors`, as 3c5f2f0c wrote it.
const UNFLOORED: &str = r#"{
  "cell": [16, 16],
  "layers": [
    {
      "name": "art",
      "z": 2
    },
    {
      "kind": "collision",
      "layers": [
        "terrain"
      ],
      "name": "solid"
    }
  ],
  "objects": [
    {
      "at": [1, 2],
      "id": "crate_1",
      "prefab": "crate"
    }
  ],
  "places": [
    {
      "id": "door",
      "rect": [0, 0, 1, 1],
      "to": "hall.door"
    },
    {
      "id": "start",
      "point": [2, 2]
    }
  ],
  "shapes": [
    {
      "id": "ground",
      "layers": [
        "art",
        "solid"
      ],
      "rect": [0, 3, 4, 1],
      "tile": "rock"
    }
  ],
  "size": [4, 4],
  "tileset": "cave",
  "version": 1
}
"#;

/// An 8 × 8 room on floors (base `world` and `solid`, floor 1's copies),
/// `extra` its further fields, each after a comma.
fn floored(extra: &str) -> String {
    format!(
        r#"{{ "version": 1, "cell": [16, 16], "size": [8, 8],
             "floors": {{ "base": ["world", "solid"],
                          "levels": [{{ "floor": 1, "layers": ["world_1", "solid_1"] }}] }}
             {extra} }}"#
    )
}

fn field_and_message(err: &RoomError) -> (&str, &str) {
    (err.field.as_str(), err.message.as_str())
}

#[test]
fn storeyed_a_room_without_floors_writes_as_it_did() {
    let room = Room::from_json(
        r#"{ "version": 1, "cell": [16, 16], "size": [4, 4], "tileset": "cave",
             "layers": [{ "name": "art", "z": 2 }, { "name": "solid", "kind": "collision", "layers": ["terrain"] }],
             "shapes": [{ "id": "ground", "rect": [0, 3, 4, 1], "tile": "rock", "layers": ["art", "solid"] }],
             "objects": [{ "id": "crate_1", "prefab": "crate", "at": [1, 2] }],
             "places": [{ "id": "door", "rect": [0, 0, 1, 1], "to": "hall.door" },
                        { "id": "start", "point": [2, 2] }] }"#,
    )
    .unwrap();
    assert_eq!(room.to_canonical(), UNFLOORED);
    assert_eq!(room.floors, None);
    assert!(room.layers.iter().all(|layer| layer.floor == 0));
    assert_eq!(room.objects[0].floor, 0);
    for place in &room.places {
        assert_eq!((place.floor, place.climb, place.cutaway), (0, 0.0, false));
    }
}

#[test]
fn storeyed_every_new_field_round_trips_and_the_full_room_sets_them() {
    let room = Room::from_json(FULL).unwrap();
    let floors = room.floors.as_deref().unwrap();
    assert_eq!(floors.storey, Some(40.0));
    assert_eq!(floors.above, Some(Above::Cut));
    assert_eq!(floors.base, ["world", "terrain"]);
    assert_eq!(
        floors.levels,
        [RoomLevel::new(
            1,
            vec!["world_1".to_owned(), "terrain_1".to_owned()]
        )]
    );
    assert_eq!((room.layers[0].floor, room.layers[1].floor), (1, 0));
    assert_eq!(room.objects[0].floor, 1);
    let arena = &room.places[1];
    assert_eq!((arena.floor, arena.cutaway), (1, true));
    assert_eq!(room.places[3].climb, 0.5);
    let canonical = room.to_canonical();
    assert_eq!(Room::from_json(&canonical).unwrap(), room);
    for written in [
        "\"floors\": {",
        "\"floor\": 1",
        "\"climb\": 0.5",
        "\"cutaway\": true",
        "\"above\": \"cut\"",
        "\"storey\": 40",
    ] {
        assert!(canonical.contains(written), "{written}: {canonical}");
    }
}

#[test]
fn storeyed_each_refusal_names_its_field() {
    let err = error(
        r#"{ "version": 1, "cell": [16, 16], "size": [8, 8],
             "objects": [{ "id": "crate_1", "prefab": "crate", "at": [1, 1], "floor": 1 }] }"#,
    );
    assert_eq!(
        err.to_string(),
        "objects[0].floor: floor 1: a room without `floors` puts everything on floor 0"
    );
    let err = error(
        r#"{ "version": 1, "cell": [16, 16], "size": [8, 8],
             "places": [{ "id": "hall", "rect": [0, 0, 2, 2], "cutaway": true }] }"#,
    );
    assert_eq!(
        err.to_string(),
        "places[0].cutaway: a cutaway needs `floors`: a room without them has no floor above to cut away"
    );
    for (extra, field, message) in [
        (
            r#", "objects": [{ "id": "crate_1", "prefab": "crate", "at": [1, 1], "floor": 2 }]"#,
            "objects[0].floor",
            "floor 2 is no level of `floors`",
        ),
        (
            r#", "places": [{ "id": "door", "point": [1, 1], "floor": -1 }]"#,
            "places[0].floor",
            "floor -1 is no level of `floors`",
        ),
        (
            r#", "places": [{ "id": "door", "point": [1, 1], "climb": 0.5 }]"#,
            "places[0].climb",
            "only a link takes `climb`: the place has no `to`",
        ),
        (
            r#", "places": [{ "id": "door", "point": [1, 1], "to": "hall.door", "climb": -1 }]"#,
            "places[0].climb",
            "a climb is finite seconds, at least 0",
        ),
        (
            r#", "places": [{ "id": "door", "point": [1, 1], "cutaway": true }]"#,
            "places[0].cutaway",
            "only an area, a `rect`, is a cutaway",
        ),
    ] {
        let err = error(&floored(extra));
        assert_eq!(field_and_message(&err), (field, message), "{extra}");
    }
    // A bad table, by its field.
    for (floors, field, message) in [
        (
            r#"{ "storey": -1, "base": ["world"] }"#,
            "floors.storey",
            "a storey is finite and at least 0 (got -1)",
        ),
        (
            r#"{ "base": [] }"#,
            "floors.base",
            "the base names at least one physics layer, layer 0's among them",
        ),
        (
            r#"{ "base": ["world"], "levels": [{ "floor": 0, "layers": ["world_1"] }] }"#,
            "floors.levels[0].floor",
            "a level is nonzero: floor 0 is the base",
        ),
        (
            r#"{ "base": ["world"], "levels": [{ "floor": 1, "layers": ["a"] }, { "floor": 1, "layers": ["b"] }] }"#,
            "floors.levels[1].floor",
            "floor 1 is given twice",
        ),
        (
            r#"{ "base": ["world"], "levels": [{ "floor": 17, "layers": ["a"] }] }"#,
            "floors.levels[0].floor",
            "floor 17 is out of range: levels are -16 to 16",
        ),
        (
            r#"{ "base": ["world", "solid"], "levels": [{ "floor": 1, "layers": ["world_1"] }] }"#,
            "floors.levels[0].layers",
            "floor 1 copies 1 layers where the base names 2",
        ),
    ] {
        let text =
            format!(r#"{{ "version": 1, "cell": [16, 16], "size": [8, 8], "floors": {floors} }}"#);
        let err = error(&text);
        assert_eq!(field_and_message(&err), (field, message), "{floors}");
    }
}

#[test]
fn storeyed_a_draw_only_render_floor_is_accepted_and_a_collision_one_refused() {
    let layer = |kind: &str, floor: i32| {
        floored(&format!(
            r#", "tileset": "cave", "layers": [{{ "name": "roof", "kind": "{kind}", "floor": {floor} }}]"#
        ))
    };
    let roof = Room::from_json(&layer("render", 2)).unwrap();
    assert_eq!(roof.layers[0].floor, 2, "a roof above the top storey");
    let err = error(&layer("collision", 2));
    assert_eq!(
        field_and_message(&err),
        ("layers[0].floor", "floor 2 is no level of `floors`")
    );
    let err = error(&layer("render", 17));
    assert_eq!(
        field_and_message(&err),
        (
            "layers[0].floor",
            "floor 17 is out of range: floors are -16 to 16"
        )
    );
    let err = error(&layer("render", -1));
    assert_eq!(
        field_and_message(&err),
        (
            "layers[0].floor",
            "floor -1 is no level of `floors`; a render layer's own floor is above the top one, 1"
        )
    );
    // Without a table, a render layer is on floor 0 too.
    let err = error(
        r#"{ "version": 1, "cell": [16, 16], "size": [8, 8], "tileset": "cave",
             "layers": [{ "name": "roof", "floor": 2 }] }"#,
    );
    assert_eq!(
        err.to_string(),
        "layers[0].floor: floor 2: a room without `floors` puts everything on floor 0"
    );
}

// Sexton's look: a tileset's `texels`.

#[test]
fn texels_a_tileset_reads_its_texels_defaults_to_one_and_refuses_zero() {
    let tileset =
        Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "rock" }] }"#).unwrap();
    assert_eq!(tileset.texels, 1);
    // At 1 a written file leaves it out.
    assert!(!tileset.to_canonical().contains("texels"));
    let tileset =
        Tileset::from_json(r#"{ "version": 1, "texels": 3, "tiles": [{ "sprite": "rock" }] }"#)
            .unwrap();
    assert_eq!(tileset.texels, 3);
    let canonical = tileset.to_canonical();
    assert!(canonical.contains(r#""texels": 3"#), "{canonical}");
    assert_eq!(Tileset::from_json(&canonical).unwrap(), tileset);
    let err = Tileset::from_json(r#"{ "version": 1, "texels": 0 }"#).unwrap_err();
    assert_eq!(err.field, "texels");
    assert!(err.message.contains("whole number from 1"), "{err}");
    let err = Tileset::from_json(r#"{ "version": 1, "texels": 1.5 }"#).unwrap_err();
    assert_eq!(err.field, "texels");
    let texels = &tileset::json_schema()["properties"]["texels"];
    assert_eq!(texels["minimum"], 1);
}
