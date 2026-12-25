//! Areas under their level references: spawned with their objects named,
//! kept while not loaded, entered later, and their tiles.

use serde_json::{Value, json};

use super::*;
use crate::assets::tilemap::{LayerKind, MapObject, ObjectLayer, TileProps};
use crate::assets::{PrefabData, PrefabRegistry, TilemapData};
use crate::save::{
    RefCodec, RefReader, RefWriter, SaveOptions, Saved, WorldSave, capture_world, restore_world,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Health {
    current: f32,
}

/// A hit activation and the targets it has struck.
#[derive(Debug, Clone, PartialEq)]
struct Hits {
    activation: u32,
    targets: Vec<Entity>,
}

#[derive(Serialize, Deserialize)]
struct HitsForm {
    activation: u32,
}

impl From<&Hits> for HitsForm {
    fn from(hits: &Hits) -> Self {
        Self {
            activation: hits.activation,
        }
    }
}

impl From<HitsForm> for Hits {
    fn from(form: HitsForm) -> Self {
        Self {
            activation: form.activation,
            targets: Vec::new(),
        }
    }
}

fn save_hits(hits: &Hits, out: &mut RefWriter<'_>) {
    for &target in &hits.targets {
        out.put(&hits.activation.to_string(), target);
    }
}

fn load_hits(hits: &mut Hits, refs: &RefReader<'_>) {
    let targets = refs.get(&hits.activation.to_string()).to_vec();
    hits.targets.extend(targets);
}

fn hits_keys(hits: &Hits) -> Vec<String> {
    vec![hits.activation.to_string()]
}

#[derive(Debug, Clone, Copy)]
struct Scene;

fn object(id: u32, name: &str, at: [f32; 2]) -> MapObject {
    MapObject {
        id,
        name: name.to_owned(),
        class: "bat".to_owned(),
        position: Vec2::from(at),
        size: Vec2::ZERO,
        properties: BTreeMap::new(),
    }
}

/// A `width` × `height` map of `tiles` (the first with health 10) with
/// layers `ground`, filled with the first, and `walls`, holding `objects`.
fn sized(
    width: u32,
    height: u32,
    tiles: &[&str],
    layers: [&str; 2],
    objects: Vec<MapObject>,
) -> TilemapData {
    let mut map = TilemapData::new(16, 16, width, height);
    for tile in tiles {
        map.add_tile(*tile);
    }
    map.set_tile_props(
        0,
        TileProps {
            health: Some(10.0),
            ..TileProps::default()
        },
    );
    let ground = map.add_layer(layers[0], LayerKind::Render);
    map.add_layer(layers[1], LayerKind::Collision);
    map.fill(ground, 0);
    map.object_layers.push(ObjectLayer {
        name: "things".to_owned(),
        objects,
    });
    map
}

/// An 8 × 4 map of `rock` and `moss`.
fn map(objects: Vec<MapObject>) -> TilemapData {
    sized(8, 4, &["rock", "moss"], ["ground", "walls"], objects)
}

const GROUND: usize = 0;
const WALLS: usize = 1;
const MOSS: TileIndex = 1;

fn world_with(health: SaveOptions<Health>) -> World {
    let mut world = World::new();
    world.register_component::<Health>("health");
    world.register_saved_with("health", health);
    world.register_saved_with(
        "hits",
        SaveOptions::<Hits>::form::<HitsForm>().refs(RefCodec {
            save: save_hits,
            load: load_hits,
            keys: hits_keys,
        }),
    );
    let mut prefabs = PrefabRegistry::new();
    let bat: PrefabData =
        serde_json::from_value(json!({ "components": { "health": { "current": 10.0 } } })).unwrap();
    prefabs.insert("bat".into(), bat);
    world.insert_resource(prefabs);
    let mut maps = TilemapRegistry::new();
    maps.insert(
        "north".into(),
        map(vec![
            object(1, "n_bat", [16.0, 16.0]),
            object(2, "", [32.0, 16.0]),
        ]),
    );
    maps.insert("south".into(), map(vec![object(1, "s_bat", [16.0, 16.0])]));
    maps.insert("east".into(), map(vec![object(1, "e_bat", [16.0, 16.0])]));
    world.insert_resource(maps);
    world
}

fn world() -> World {
    world_with(SaveOptions::new())
}

fn named(world: &World, name: &str) -> Entity {
    let entity = world
        .resource::<SaveState>()
        .named_entity(SaveId::authored(name))
        .unwrap();
    assert!(world.is_alive(entity), "`{name}` is alive");
    entity
}

fn health(world: &World, name: &str) -> f32 {
    world.get::<Health>(named(world, name)).unwrap().current
}

fn set_health(world: &mut World, name: &str, current: f32) {
    let entity = named(world, name);
    world.get_mut::<Health>(entity).unwrap().current = current;
}

fn text(save: &WorldSave) -> String {
    serde_json::to_string(save).unwrap()
}

fn value(save: &WorldSave) -> Value {
    serde_json::to_value(save).unwrap()
}

fn maps(world: &mut World) -> &mut TilemapRegistry {
    world.resource_mut::<TilemapRegistry>()
}

fn tile(world: &World, map: &str, layer: usize, col: u32, row: u32) -> Option<TileIndex> {
    world
        .resource::<TilemapRegistry>()
        .get(map)
        .unwrap()
        .tile_at(layer, col, row)
}

/// A run with `north` and `south` loaded, `n_bat`'s hits holding `s_bat`.
fn north_hits_south() -> WorldSave {
    let mut a = world();
    a.spawn_area("north", [0.0, 0.0]).unwrap();
    a.spawn_area("south", [200.0, 0.0]).unwrap();
    let target = named(&a, "s_bat");
    let bat = named(&a, "n_bat");
    a.insert(
        bat,
        Hits {
            activation: 1,
            targets: vec![target],
        },
    );
    set_health(&mut a, "s_bat", 4.0);
    capture_world(&a).unwrap()
}

#[test]
fn three_areas_restore_each_ones_changes_onto_its_own_objects() {
    let mut a = world();
    for (map, x) in [("north", 0.0), ("south", 200.0), ("east", 400.0)] {
        a.spawn_area(map, [x, 0.0]).unwrap();
    }
    for (bat, current) in [("n_bat", 1.0), ("s_bat", 2.0), ("e_bat", 3.0)] {
        set_health(&mut a, bat, current);
    }
    let saved = capture_world(&a).unwrap();
    assert_eq!(
        saved.area_names().collect::<Vec<_>>(),
        ["east", "north", "south"]
    );

    let mut b = world();
    b.spawn();
    for (map, x) in [("east", 400.0), ("north", 0.0), ("south", 200.0)] {
        b.spawn_area(map, [x, 0.0]).unwrap();
    }
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    for (bat, current) in [("n_bat", 1.0), ("s_bat", 2.0), ("e_bat", 3.0)] {
        assert_eq!(health(&b, bat), current, "{bat}");
        let area = match &bat[..1] {
            "n" => "north",
            "s" => "south",
            _ => "east",
        };
        assert_eq!(b.get::<Saved>(named(&b, bat)).unwrap().area(), Some(area));
    }
    assert_eq!(text(&capture_world(&b).unwrap()), text(&saved));
}

// A migration step's signature.
#[allow(clippy::unnecessary_wraps)]
fn times_ten(mut value: Value) -> Result<Value, String> {
    if let Some(current) = value.get("current").and_then(Value::as_f64) {
        value["current"] = json!(current * 10.0);
    }
    Ok(value)
}

#[test]
fn a_kept_area_is_written_back_at_the_registrys_versions() {
    let mut a = world();
    a.spawn_area("north", [0.0, 0.0]).unwrap();
    a.spawn_area("south", [200.0, 0.0]).unwrap();
    set_health(&mut a, "s_bat", 2.0);
    let saved = capture_world(&a).unwrap();

    let mut b = world_with(SaveOptions::new().version(2).step(1, times_ten));
    b.spawn_area("north", [0.0, 0.0]).unwrap();
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    let again = value(&capture_world(&b).unwrap());
    assert_eq!(again["versions"]["components"]["health"], json!(2));
    assert_eq!(
        again["areas"]["south"]["named"]["s_bat"]["components"]["health"],
        json!({ "current": 20.0 }),
        "kept, migrated to version 2"
    );

    b.spawn_area("south", [200.0, 0.0]).unwrap();
    let report = enter_area(&mut b, "south", &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(health(&b, "s_bat"), 20.0);
}

#[test]
fn entering_a_kept_area_applies_it_and_resolves_references_into_it() {
    let saved = north_hits_south();
    let mut b = world();
    b.spawn_area("north", [0.0, 0.0]).unwrap();
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    let bat = named(&b, "n_bat");
    assert_eq!(b.get::<Hits>(bat).unwrap().targets, [], "its target waits");

    b.spawn_area("south", [200.0, 0.0]).unwrap();
    assert_eq!(health(&b, "s_bat"), 10.0, "fresh until entered");
    let report = enter_area(&mut b, "south", &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(health(&b, "s_bat"), 4.0);
    assert_eq!(
        b.get::<Hits>(bat).unwrap().targets,
        [named(&b, "s_bat")],
        "resolved into the entered area"
    );
    let again = value(&capture_world(&b).unwrap());
    assert_eq!(
        again["areas"]["north"]["named"]["n_bat"]["refs"],
        json!({ "hits": { "1": [SaveId::authored("s_bat").0] } })
    );
}

#[test]
fn a_reference_into_a_kept_area_survives_a_capture_before_it_loads() {
    let saved = north_hits_south();
    let mut b = world();
    b.spawn_area("north", [0.0, 0.0]).unwrap();
    restore_world(&mut b, &saved, &(Scene,)).unwrap();
    let kept = capture_world(&b).unwrap();
    assert_eq!(text(&kept), text(&saved), "written as it came");

    let mut c = world();
    c.spawn_area("north", [0.0, 0.0]).unwrap();
    restore_world(&mut c, &kept, &(Scene,)).unwrap();
    c.spawn_area("south", [200.0, 0.0]).unwrap();
    enter_area(&mut c, "south", &(Scene,)).unwrap();
    assert_eq!(
        c.get::<Hits>(named(&c, "n_bat")).unwrap().targets,
        [named(&c, "s_bat")]
    );
}

#[test]
fn a_pending_reference_drops_once_its_key_is_gone() {
    let saved = north_hits_south();
    let rearm = |world: &mut World| {
        let bat = named(world, "n_bat");
        *world.get_mut::<Hits>(bat).unwrap() = Hits {
            activation: 2,
            targets: Vec::new(),
        };
    };

    // Rearmed before a second capture: the capture leaves it out.
    let mut b = world();
    b.spawn_area("north", [0.0, 0.0]).unwrap();
    restore_world(&mut b, &saved, &(Scene,)).unwrap();
    rearm(&mut b);
    let again = value(&capture_world(&b).unwrap());
    assert_eq!(
        again["areas"]["north"]["named"]["n_bat"]["components"]["hits"],
        json!({ "activation": 2 })
    );
    assert_eq!(again["areas"]["north"]["named"]["n_bat"].get("refs"), None);

    // Rearmed before the entry: the entry drops it.
    let mut c = world();
    c.spawn_area("north", [0.0, 0.0]).unwrap();
    restore_world(&mut c, &saved, &(Scene,)).unwrap();
    rearm(&mut c);
    c.spawn_area("south", [200.0, 0.0]).unwrap();
    enter_area(&mut c, "south", &(Scene,)).unwrap();
    assert_eq!(c.get::<Hits>(named(&c, "n_bat")).unwrap().targets, []);
    assert_eq!(health(&c, "s_bat"), 4.0, "the area itself still applied");
}

#[test]
fn an_object_the_map_dropped_is_reported_and_one_it_gained_starts_fresh() {
    let mut a = world();
    a.spawn_area("north", [0.0, 0.0]).unwrap();
    set_health(&mut a, "n_bat", 3.0);
    let saved = capture_world(&a).unwrap();

    let mut b = world();
    maps(&mut b).insert("north".into(), map(vec![object(3, "n_owl", [48.0, 16.0])]));
    b.spawn_area("north", [0.0, 0.0]).unwrap();
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert_eq!(
        report.dropped,
        ["`n_bat` in area `north`: the level no longer has it"]
    );
    assert_eq!(health(&b, "n_owl"), 10.0);
}

#[test]
fn a_maps_edits_and_damage_come_back_on_the_map_as_loaded() {
    let mut a = world();
    a.spawn_area("north", [0.0, 0.0]).unwrap();
    assert!(maps(&mut a).set_tile("north", WALLS, 2, 1, MOSS));
    assert!(maps(&mut a).set_tile("north", GROUND, 3, 0, EMPTY_TILE));
    maps(&mut a).damage_tile("north", GROUND, 5, 2, 4.0);
    let saved = capture_world(&a).unwrap();
    assert_eq!(
        value(&saved)["areas"]["north"]["tiles"],
        json!({ "north": {
            "layers": ["ground", "walls"],
            "edited": [[0, 3, 0, null], [1, 2, 1, "moss"]],
            "damaged": [[0, 5, 2, 6.0]] } })
    );

    let mut b = world();
    b.spawn_area("north", [0.0, 0.0]).unwrap();
    assert_eq!(tile(&b, "north", WALLS, 2, 1), Some(EMPTY_TILE));
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(tile(&b, "north", WALLS, 2, 1), Some(MOSS));
    assert_eq!(tile(&b, "north", GROUND, 3, 0), Some(EMPTY_TILE));
    assert_eq!(
        b.resource::<TilemapRegistry>()
            .health("north", GROUND, 5, 2),
        Some(6.0)
    );
    assert_eq!(text(&capture_world(&b).unwrap()), text(&saved));
}

#[test]
fn an_edit_past_its_map_or_on_a_renamed_layer_is_dropped_before_anything_changes() {
    let mut a = world();
    maps(&mut a).insert(
        "north".into(),
        sized(8, 4, &["rock", "moss", "ice"], ["ground", "walls"], vec![]),
    );
    a.spawn_area("north", [0.0, 0.0]).unwrap();
    for (layer, col, row, tile) in [
        (WALLS, 7, 3, MOSS),
        (WALLS, 1, 1, 0),
        (GROUND, 2, 2, MOSS),
        (WALLS, 2, 0, 2),
    ] {
        maps(&mut a).set_tile("north", layer, col, row, tile);
    }
    let saved = capture_world(&a).unwrap();

    let mut b = world();
    maps(&mut b).insert(
        "north".into(),
        sized(6, 3, &["rock", "moss"], ["floor", "walls"], vec![]),
    );
    b.spawn_area("north", [0.0, 0.0]).unwrap();
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert_eq!(
        report.dropped,
        [
            "map `north`'s edit at layer 0, (2, 2): the map has no layer `ground`",
            "map `north`'s edit at layer 1, (2, 0): the tileset has no `ice`",
            "map `north`'s edit at layer 1, (7, 3): the map is 6 × 3 cells",
        ]
    );
    assert_eq!(
        tile(&b, "north", WALLS, 1, 1),
        Some(0),
        "the edit that fits"
    );
}

#[test]
fn an_edit_names_its_tile_so_a_tile_added_before_it_restores_the_same_one() {
    let mut a = world();
    a.spawn_area("north", [0.0, 0.0]).unwrap();
    maps(&mut a).set_tile("north", WALLS, 1, 1, MOSS);
    let saved = capture_world(&a).unwrap();

    let mut b = world();
    maps(&mut b).insert(
        "north".into(),
        sized(8, 4, &["rock", "ice", "moss"], ["ground", "walls"], vec![]),
    );
    b.spawn_area("north", [0.0, 0.0]).unwrap();
    restore_world(&mut b, &saved, &(Scene,)).unwrap();
    let written = tile(&b, "north", WALLS, 1, 1).unwrap();
    assert_eq!(written, 2);
    assert_eq!(
        b.resource::<TilemapRegistry>()
            .get("north")
            .unwrap()
            .tileset[written as usize],
        "moss"
    );
}

/// Map `east`'s instance named `east_map` in area `north`: the area's
/// second map, its tiles saved with the area's.
fn name_east_into_north(world: &mut World) {
    let instance = world.spawn_with((TilemapInstance::new("east", Vec2::new(400.0, 0.0)),));
    name(world, instance, Some("north"), "east_map").unwrap();
}

#[test]
fn an_areas_tiles_on_a_map_the_world_lacks_are_dropped_and_the_rest_restores() {
    let mut a = world();
    a.spawn_area("north", [0.0, 0.0]).unwrap();
    name_east_into_north(&mut a);
    assert!(maps(&mut a).set_tile("north", WALLS, 2, 1, MOSS));
    assert!(maps(&mut a).set_tile("east", WALLS, 3, 1, MOSS));
    set_health(&mut a, "n_bat", 3.0);
    let saved = capture_world(&a).unwrap();
    let tiles = &value(&saved)["areas"]["north"]["tiles"];
    assert!(
        tiles.get("north").is_some() && tiles.get("east").is_some(),
        "both maps' edits saved in the area: {tiles}"
    );

    let no_registry = || {
        let mut b = world();
        b.remove_resource::<TilemapRegistry>();
        let bat = b.spawn_with((Health { current: 10.0 },));
        name(&mut b, bat, Some("north"), "n_bat").unwrap();
        name_east_into_north(&mut b);
        b
    };
    let east_unregistered = || {
        let mut b = world();
        maps(&mut b).remove("east").unwrap();
        b.spawn_area("north", [0.0, 0.0]).unwrap();
        name_east_into_north(&mut b);
        b
    };
    // (case, the World restored into, the line, `north`'s edited cell after)
    let cases = [
        (
            "no tilemap registry",
            no_registry as fn() -> World,
            "area `north`'s tiles: the World has no tilemap registry",
            None,
        ),
        (
            "map `east` not registered, sorting before `north`",
            east_unregistered,
            "area `north`'s map `east`: not registered",
            Some(MOSS),
        ),
    ];
    for (case, setup, line, north_cell) in cases {
        let mut b = setup();
        let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
        assert_eq!(report.dropped, [line], "{case}: one line, not an error");
        let cell = b
            .get_resource::<TilemapRegistry>()
            .and_then(|maps| maps.get("north"))
            .and_then(|map| map.tile_at(WALLS, 2, 1));
        assert_eq!(cell, north_cell, "{case}: the known map's edit applies");
        assert_eq!(
            health(&b, "n_bat"),
            3.0,
            "{case}: the area's objects restore"
        );
    }
}

#[test]
fn a_new_runs_area_spawns_on_the_map_as_loaded() {
    let mut world = world();
    let first = world.spawn_area("north", [0.0, 0.0]).unwrap();
    maps(&mut world).set_tile("north", WALLS, 1, 1, MOSS);
    for entity in first {
        world.despawn(entity);
    }
    world.spawn_area("north", [0.0, 0.0]).unwrap();
    assert_eq!(tile(&world, "north", WALLS, 1, 1), Some(EMPTY_TILE));
    assert_eq!(
        world
            .resource::<TilemapRegistry>()
            .edited_cells("north")
            .count(),
        0
    );
    assert_eq!(health(&world, "n_bat"), 10.0, "named again");
}

#[test]
fn an_unnamed_classed_object_spawns_unsaved() {
    let mut world = world();
    let spawned = world.spawn_area("north", [0.0, 0.0]).unwrap();
    assert_eq!(spawned.len(), 3, "the instance, then both objects");
    assert_eq!(
        world.get::<TilemapInstance>(spawned[0]).unwrap().id,
        "north"
    );
    assert!(!world.has::<Saved>(spawned[0]));
    let bat = world.get::<Saved>(spawned[1]).unwrap();
    assert_eq!(
        (bat.id(), bat.area()),
        (SaveId::authored("n_bat"), Some("north"))
    );
    assert!(world.has::<Health>(spawned[2]));
    assert!(!world.has::<Saved>(spawned[2]), "no name, no identity");
    assert!(matches!(
        world.spawn_area("north", [0.0, 0.0]),
        Err(AreaError::Name { .. })
    ));
}

#[test]
fn an_areas_shared_or_clashing_object_names_refuse_it_before_any_change() {
    // A pair `SaveId::authored` maps to one ID (room_generate.rs's search).
    let (a, b) = ("clash_a.jnzvero", "clash_b.xysfyis");
    assert_eq!(SaveId::authored(a), SaveId::authored(b));
    let taken = |name: &str| NameError::Taken { name: name.into() };
    let clash = NameError::Clash {
        name: b.into(),
        other: a.into(),
    };
    // (case, map `cave`'s object names, a name given before and its holder
    // despawned, the refusal)
    let cases: [(&str, &[&str], Option<&str>, NameError); 3] = [
        (
            "two objects of one name",
            &["bat_1", "", "bat_1"],
            None,
            taken("bat_1"),
        ),
        ("two objects of one ID", &[a, b], None, clash.clone()),
        (
            "an object whose ID a dead entity's name keeps",
            &[b],
            Some(a),
            clash,
        ),
    ];
    for (case, names, held, want) in cases {
        let mut world = world();
        if let Some(held) = held {
            let holder = world.spawn();
            name(&mut world, holder, None, held).unwrap();
            world.despawn(holder);
        }
        let objects = (1..)
            .zip(names)
            .map(|(id, name)| object(id, name, [16.0 * id as f32, 16.0]))
            .collect();
        maps(&mut world).insert("cave".into(), map(objects));
        let before = world.entity_count();
        match world.spawn_area("cave", [0.0, 0.0]) {
            Err(AreaError::Name { map, source }) => {
                assert_eq!((map.as_str(), source), ("cave", want), "{case}");
            }
            other => panic!("{case}: {other:?}"),
        }
        assert_eq!(world.entity_count(), before, "{case}: nothing spawned");
        assert!(
            !world
                .get_resource::<SaveState>()
                .is_some_and(|state| state.loaded.contains_key("cave")),
            "{case}: the area is not loaded"
        );
    }
}

/// `world` with room `cave`: two bats on a grid with no layers.
fn with_cave(mut world: World) -> World {
    let room = crate::assets::Room::from_json(
        r#"{ "version": 1, "cell": [16, 16], "size": [8, 4],
             "objects": [{ "id": "bat_1", "prefab": "bat", "at": [1, 1] },
                         { "id": "bat_2", "prefab": "bat", "at": [4, 1] }] }"#,
    )
    .unwrap();
    world.insert_room("cave", room).unwrap();
    world
}

#[test]
fn a_rooms_objects_restore_by_their_names() {
    let mut a = with_cave(world());
    a.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    set_health(&mut a, "cave.bat_2", 2.5);
    let saved = capture_world(&a).unwrap();
    assert_eq!(
        value(&saved)["areas"]["cave"]["named"]["cave.bat_2"]["components"],
        json!({ "health": { "current": 2.5 } }),
        "saved by its room name, in the room's area"
    );

    let mut b = with_cave(world());
    b.spawn();
    let spawned = b.spawn_room("cave", [64.0, 0.0], &(Scene,)).unwrap();
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(health(&b, "cave.bat_2"), 2.5);
    assert_eq!(health(&b, "cave.bat_1"), 10.0, "unchanged, from its prefab");
    assert_eq!(named(&b, "cave.bat_2"), spawned.object("bat_2").unwrap());
    assert_eq!(text(&capture_world(&b).unwrap()), text(&saved));
}

// 8.1's third plan: rooms unloaded into kept records.

/// `world()` with rooms `cave` and `den`, each 4 by 4 cells holding the
/// bats `bat_1` and `bat_2`.
fn with_rooms() -> World {
    let mut world = world();
    add_rooms(&mut world);
    world
}

/// Rooms `cave` and `den` in `world`, as [`with_rooms`] has them.
fn add_rooms(world: &mut World) {
    for id in ["cave", "den"] {
        let room = json!({ "version": 1, "cell": [16, 16], "size": [4, 4],
            "objects": [{ "id": "bat_1", "prefab": "bat", "at": [1, 1] },
                        { "id": "bat_2", "prefab": "bat", "at": [2, 1] }] });
        world
            .insert_room(
                id,
                crate::assets::Room::from_json(&room.to_string()).unwrap(),
            )
            .unwrap();
    }
}

/// The live entity named `name`, if any.
fn live(world: &World, name: &str) -> Option<Entity> {
    world
        .get_resource::<SaveState>()?
        .named_entity(SaveId::authored(name))
        .filter(|&entity| world.is_alive(entity))
}

/// A run's spawn of `bat` from `source`, through the command buffer, as a
/// game's system spawns one: saved in `source`'s area under the run's next
/// ID.
fn spawn_from(world: &mut World, source: Entity) -> Entity {
    let prepared = world.prepare_prefab("bat", [40.0, 40.0]).unwrap();
    let mut commands = crate::ecs::CommandBuffer::new();
    commands.spawn_prefab_from(source, prepared);
    let before: Vec<Entity> = world.query::<(Entity, &Saved)>().map(|(e, _)| e).collect();
    world.flush(commands);
    world
        .query::<(Entity, &Saved)>()
        .map(|(entity, _)| entity)
        .find(|entity| !before.contains(entity))
        .unwrap()
}

/// What the area hooks heard, a resource the tests' hooks write.
#[derive(Debug, Default)]
struct Heard(Vec<String>);

fn heard(world: &World) -> Vec<String> {
    world.resource::<Heard>().0.clone()
}

/// An unload hook: notes the area, then sets its `bat_1`'s health to 5,
/// which the record captured after it must hold.
fn note_unload(world: &mut World, area: &str) {
    world
        .resource_mut::<Heard>()
        .0
        .push(format!("unload {area}"));
    if let Some(bat) = live(world, &format!("{area}.bat_1")) {
        world.get_mut::<Health>(bat).unwrap().current = 5.0;
    }
}

/// A load hook: notes the area and its `bat_1`'s health as it finds it.
fn note_load(world: &mut World, area: &str) {
    let health = live(world, &format!("{area}.bat_1"))
        .and_then(|bat| world.get::<Health>(bat))
        .map(|health| health.current);
    world
        .resource_mut::<Heard>()
        .0
        .push(format!("load {area} {health:?}"));
}

/// An unload hook that queues a command, which fails the unload.
fn queue_a_spawn(world: &mut World, area: &str) {
    world
        .resource_mut::<Heard>()
        .0
        .push(format!("queue {area}"));
    world.resource_mut::<crate::ecs::CommandBuffer>().spawn();
}

/// A global holder named `hunter` whose hits hold `targets`.
fn hunter(world: &mut World, targets: Vec<Entity>) -> Entity {
    let hunter = world.spawn();
    name(world, hunter, None, "hunter").unwrap();
    world.insert(
        hunter,
        Hits {
            activation: 1,
            targets,
        },
    );
    hunter
}

fn targets(world: &World, holder: Entity) -> Vec<Entity> {
    world.get::<Hits>(holder).unwrap().targets.clone()
}

#[test]
fn an_unloaded_room_keeps_its_changes_for_its_next_entry() {
    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    // The run's changes in the cave: a bat hurt, a bat gone, a spawn.
    set_health(&mut world, "cave.bat_1", 3.0);
    let gone = named(&world, "cave.bat_2");
    world.despawn(gone);
    let source = named(&world, "cave.bat_1");
    let pup = spawn_from(&mut world, source);
    world.get_mut::<Health>(pup).unwrap().current = 7.0;
    let pup_id = world.get::<Saved>(pup).unwrap().id();
    assert_eq!(world.get::<Saved>(pup).unwrap().area(), Some("cave"));

    // The instance, the hurt bat and the spawn go; the den stays.
    assert_eq!(world.unload_room("cave").unwrap(), 3);
    assert!(!world.is_alive(pup));
    assert_eq!(live(&world, "cave.bat_1"), None);
    let state = world.resource::<SaveState>();
    assert!(!state.is_loaded("cave") && state.is_kept("cave"));
    assert!(state.is_loaded("den") && !state.is_kept("den"));
    assert_eq!(health(&world, "den.bat_2"), 10.0);
    assert_eq!(
        world.resource::<crate::assets::RoomRegistry>().live("cave"),
        None
    );

    // Spawned again it is fresh; entered, every change is back.
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    assert_eq!(health(&world, "cave.bat_1"), 10.0, "fresh until entered");
    let report = enter_area(&mut world, "cave", &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(health(&world, "cave.bat_1"), 3.0);
    assert_eq!(live(&world, "cave.bat_2"), None, "gone again");
    let back: Vec<(SaveId, f32)> = world
        .query::<(&Saved, &Health)>()
        .filter(|(saved, _)| saved.prefab() == Some("bat"))
        .map(|(saved, health)| (saved.id(), health.current))
        .collect();
    assert_eq!(back, [(pup_id, 7.0)], "the run's spawn, whole");
    assert!(!world.resource::<SaveState>().is_kept("cave"));
}

#[test]
fn an_unload_waits_for_an_empty_command_buffer() {
    let mut world = with_rooms();
    world.insert_resource(Heard::default());
    crate::save::on_area_unload(&mut world, "note", note_unload);
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    let mut commands = crate::ecs::CommandBuffer::new();
    commands.spawn();
    world.insert_resource(commands);
    assert!(matches!(
        world.unload_room("cave"),
        Err(AreaError::Queued { commands: 1 })
    ));
    assert!(heard(&world).is_empty(), "no hook ran");
    assert!(live(&world, "cave.bat_1").is_some());
    assert!(world.resource::<SaveState>().is_loaded("cave"));
    // Flushed, it unloads.
    let commands = world
        .remove_resource::<crate::ecs::CommandBuffer>()
        .unwrap();
    world.flush(commands);
    world.insert_resource(crate::ecs::CommandBuffer::new());
    assert_eq!(world.unload_room("cave").unwrap(), 3);
    assert_eq!(heard(&world), ["unload cave"]);
}

#[test]
fn an_unloaded_room_is_captured_as_kept_and_restored_as_kept() {
    let mut a = with_rooms();
    a.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    a.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    set_health(&mut a, "cave.bat_1", 3.0);
    let loaded = value(&capture_world(&a).unwrap());
    a.unload_room("cave").unwrap();
    let saved = capture_world(&a).unwrap();
    // The kept record is the one a capture wrote while the room was loaded.
    assert_eq!(value(&saved)["areas"]["cave"], loaded["areas"]["cave"]);
    assert_eq!(
        value(&saved)["areas"]["cave"]["named"]["cave.bat_1"]["components"]["health"],
        json!({ "current": 3.0 })
    );

    // Restored into a run that spawned the den alone, the cave is kept.
    let mut b = with_rooms();
    b.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert!(b.resource::<SaveState>().is_kept("cave"));
    assert_eq!(text(&capture_world(&b).unwrap()), text(&saved));
    b.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    enter_area(&mut b, "cave", &(Scene,)).unwrap();
    assert_eq!(health(&b, "cave.bat_1"), 3.0);
}

#[test]
fn the_area_hooks_run_around_an_unload_and_an_entry() {
    let mut world = with_rooms();
    world.insert_resource(Heard::default());
    // A second registration under a name replaces the first in its place.
    crate::save::on_area_unload(&mut world, "note", queue_a_spawn);
    crate::save::on_area_unload(&mut world, "note", note_unload);
    crate::save::on_area_load(&mut world, "note", note_load);
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    // The unload hook runs before the capture: the record holds its 5.
    world.unload_room("cave").unwrap();
    assert_eq!(heard(&world), ["unload cave"]);
    assert_eq!(
        value(&capture_world(&world).unwrap())["areas"]["cave"]["named"]["cave.bat_1"]["components"]
            ["health"],
        json!({ "current": 5.0 })
    );
    // The load hook runs after the record applied, with a record or none.
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    enter_area(&mut world, "cave", &(Scene,)).unwrap();
    enter_area(&mut world, "den", &(Scene,)).unwrap();
    assert_eq!(
        heard(&world),
        ["unload cave", "load cave Some(5.0)", "load den Some(10.0)"]
    );
    // Not after a restore, whose own hooks serve.
    let saved = capture_world(&world).unwrap();
    restore_world(&mut world, &saved, &(Scene,)).unwrap();
    assert_eq!(heard(&world).len(), 3);
}

#[test]
fn a_live_reference_into_an_unloaded_room_waits_and_resolves_at_its_entry() {
    let mut a = with_rooms();
    a.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    let bat = named(&a, "cave.bat_1");
    let holder = hunter(&mut a, vec![bat]);
    a.unload_room("cave").unwrap();
    // Detached: no dead handle in the holder, the reference waiting.
    assert_eq!(targets(&a, holder), []);
    let saved = capture_world(&a).unwrap();
    assert_eq!(
        value(&saved)["global"]["named"]["hunter"]["refs"],
        json!({ "hits": { "1": [SaveId::authored("cave.bat_1").0] } }),
        "written as it waits"
    );

    // Restored into a World whose allocations differ, it waits for the
    // cave, and its entry resolves it to the cave's bat.
    let mut b = with_rooms();
    for _ in 0..5 {
        let spare = b.spawn();
        b.despawn(spare);
    }
    b.spawn();
    let other = hunter(&mut b, Vec::new());
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(targets(&b, other), [], "waiting");
    b.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    enter_area(&mut b, "cave", &(Scene,)).unwrap();
    assert_eq!(targets(&b, other), [named(&b, "cave.bat_1")]);

    // And with no save between: the unload, then the entry.
    a.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    enter_area(&mut a, "cave", &(Scene,)).unwrap();
    let again = named(&a, "cave.bat_1");
    assert_ne!(again, bat);
    assert_eq!(targets(&a, holder), [again]);
}

/// A saved resource holding a list of entities, which its codec's `load`
/// appends to.
#[derive(Debug, Clone, Default, PartialEq)]
struct Quarry {
    targets: Vec<Entity>,
}

#[derive(Serialize, Deserialize)]
struct QuarryForm {}

impl From<&Quarry> for QuarryForm {
    fn from(_: &Quarry) -> Self {
        Self {}
    }
}

impl From<QuarryForm> for Quarry {
    fn from(_: QuarryForm) -> Self {
        Self::default()
    }
}

fn save_quarry(quarry: &Quarry, out: &mut RefWriter<'_>) {
    for &target in &quarry.targets {
        out.put("q", target);
    }
}

fn load_quarry(quarry: &mut Quarry, refs: &RefReader<'_>) {
    quarry.targets.extend(refs.get("q"));
}

fn quarry_keys(_: &Quarry) -> Vec<String> {
    vec!["q".to_owned()]
}

#[test]
fn repeated_unloads_and_entries_keep_one_handle_per_reference() {
    let mut world = with_rooms();
    world.register_saved_resource_with(
        "quarry",
        SaveOptions::<Quarry>::form::<QuarryForm>().refs(RefCodec {
            save: save_quarry,
            load: load_quarry,
            keys: quarry_keys,
        }),
    );
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let bat = named(&world, "cave.bat_1");
    let den_bat = named(&world, "den.bat_1");
    // A list holding a bat in each room, and the resource the cave's.
    let holder = hunter(&mut world, vec![den_bat, bat]);
    world.insert_resource(Quarry { targets: vec![bat] });
    for cycle in 0..3 {
        world.unload_room("cave").unwrap();
        assert_eq!(targets(&world, holder), [den_bat], "cycle {cycle}");
        assert_eq!(world.resource::<Quarry>().targets, [], "cycle {cycle}");
        world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
        enter_area(&mut world, "cave", &(Scene,)).unwrap();
        let bat = named(&world, "cave.bat_1");
        // One live handle a reference: the outside one loaded again first,
        // the cave's after it at the entry.
        assert_eq!(targets(&world, holder), [den_bat, bat], "cycle {cycle}");
        assert_eq!(world.resource::<Quarry>().targets, [bat], "cycle {cycle}");
    }
}

#[test]
fn an_unload_that_fails_after_its_hooks_leaves_the_room_loaded() {
    let mut world = with_rooms();
    world.insert_resource(Heard::default());
    world.insert_resource(crate::ecs::CommandBuffer::new());
    crate::save::on_area_unload(&mut world, "queue", queue_a_spawn);
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    let bat = named(&world, "cave.bat_1");
    let holder = hunter(&mut world, vec![bat]);
    let instance = world
        .resource::<crate::assets::RoomRegistry>()
        .live("cave")
        .unwrap();
    // The hook queues a command, so the capture refuses: the room stays.
    assert!(matches!(
        world.unload_room("cave"),
        Err(AreaError::Queued { commands: 1 })
    ));
    assert_eq!(heard(&world), ["queue cave"]);
    assert!(world.is_alive(instance) && world.is_alive(bat));
    assert!(live(&world, "cave.bat_2").is_some());
    assert_eq!(targets(&world, holder), [bat], "nothing detached");
    let state = world.resource::<SaveState>();
    assert!(state.is_loaded("cave") && !state.is_kept("cave"));
    // The command flushed and the hook replaced, it unloads.
    let commands = world
        .remove_resource::<crate::ecs::CommandBuffer>()
        .unwrap();
    world.flush(commands);
    world.insert_resource(crate::ecs::CommandBuffer::new());
    crate::save::on_area_unload(&mut world, "queue", note_unload);
    assert_eq!(world.unload_room("cave").unwrap(), 3);
    assert_eq!(targets(&world, holder), []);
}

// 8.1's third plan: saved entities taken out whole and put back.

#[test]
fn a_taken_entity_put_in_another_area_keeps_its_id_and_components() {
    use crate::save::{TakenEntity, put_entity, take_entity};
    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let source = named(&world, "cave.bat_1");
    let pup = spawn_from(&mut world, source);
    world.get_mut::<Health>(pup).unwrap().current = 7.0;
    let id = world.get::<Saved>(pup).unwrap().id();
    let taken = take_entity(&mut world, pup).unwrap();
    assert_eq!((taken.id(), taken.prefab()), (id, "bat"));
    assert!(!world.is_alive(pup), "despawned at once");
    let out = value(&capture_world(&world).unwrap());
    assert_eq!(out["areas"]["cave"]["spawns"], json!([]), "out of the save");
    // A game's own save holds it; put in the den it comes back whole.
    let held: TakenEntity = serde_json::from_value(serde_json::to_value(&taken).unwrap()).unwrap();
    assert_eq!(held, taken);
    let back = put_entity(&mut world, Some("den"), &held, &(Scene,)).unwrap();
    let saved = world.get::<Saved>(back).unwrap();
    assert_eq!(
        (saved.id(), saved.area(), saved.prefab()),
        (id, Some("den"), Some("bat"))
    );
    assert_eq!(world.get::<Health>(back).unwrap().current, 7.0);
    assert!(world.has::<Scene>(back), "with the spawn's bundle");
    let again = value(&capture_world(&world).unwrap());
    let spawns = again["areas"]["den"]["spawns"].as_array().unwrap();
    assert_eq!(spawns.len(), 1);
    assert_eq!(spawns[0]["id"], json!(id.0));
    assert_eq!(spawns[0]["components"]["health"], json!({ "current": 7.0 }));
}

#[test]
fn a_taken_entity_migrates_to_the_registrys_versions_when_put() {
    use crate::save::{TakenEntity, put_entity, take_entity};
    let mut a = with_rooms();
    a.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    let source = named(&a, "cave.bat_1");
    let pup = spawn_from(&mut a, source);
    a.get_mut::<Health>(pup).unwrap().current = 2.0;
    let text = serde_json::to_string(&take_entity(&mut a, pup).unwrap()).unwrap();

    // A newer build saves `health` at version 2, ten times the value.
    let mut b = world_with(SaveOptions::new().version(2).step(1, times_ten));
    add_rooms(&mut b);
    b.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let taken: TakenEntity = serde_json::from_str(&text).unwrap();
    let back = put_entity(&mut b, Some("den"), &taken, &(Scene,)).unwrap();
    assert_eq!(b.get::<Health>(back).unwrap().current, 20.0);
}

#[test]
fn take_refuses_a_named_entity_a_kept_identity_and_a_queued_buffer() {
    use crate::save::{RestoreError, TakeError, put_entity, take_entity};
    let mut bare = World::new();
    let loose = bare.spawn();
    assert_eq!(take_entity(&mut bare, loose), Err(TakeError::NoSaveState));

    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    let bat = named(&world, "cave.bat_1");
    assert_eq!(
        take_entity(&mut world, bat),
        Err(TakeError::Named {
            name: "cave.bat_1".to_owned()
        })
    );
    let kept = world.spawn();
    let id = crate::save::take_id(&mut world).unwrap();
    world.insert(kept, Saved::kept(id));
    assert_eq!(take_entity(&mut world, kept), Err(TakeError::Kept { id }));
    let unsaved = world.spawn();
    assert_eq!(take_entity(&mut world, unsaved), Err(TakeError::Unsaved));
    let pup = spawn_from(&mut world, bat);
    let mut commands = crate::ecs::CommandBuffer::new();
    commands.spawn();
    world.insert_resource(commands);
    assert_eq!(
        take_entity(&mut world, pup),
        Err(TakeError::Queued { commands: 1 })
    );
    assert!(world.is_alive(pup), "nothing changed");
    world.insert_resource(crate::ecs::CommandBuffer::new());
    let taken = take_entity(&mut world, pup).unwrap();
    // Put refuses an area not loaded and a save ID a live entity holds.
    assert_eq!(
        put_entity(&mut world, Some("den"), &taken, &(Scene,)),
        Err(RestoreError::NotLoaded {
            area: "den".to_owned()
        })
    );
    put_entity(&mut world, Some("cave"), &taken, &(Scene,)).unwrap();
    assert_eq!(
        put_entity(&mut world, None, &taken, &(Scene,)),
        Err(RestoreError::Duplicate { id: taken.id() })
    );
}

#[test]
fn a_taken_entitys_references_resolve_when_it_is_put() {
    use crate::save::{put_entity, take_entity};
    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let source = named(&world, "cave.bat_1");
    let pup = spawn_from(&mut world, source);
    let (den_1, den_2) = (named(&world, "den.bat_1"), named(&world, "den.bat_2"));
    world.insert(
        pup,
        Hits {
            activation: 3,
            targets: vec![den_1],
        },
    );
    // Its reference to a live bat resolves in its second pass.
    let taken = take_entity(&mut world, pup).unwrap();
    let back = put_entity(&mut world, Some("cave"), &taken, &(Scene,)).unwrap();
    assert_eq!(targets(&world, back), [den_1]);
    // One into a room unloaded while it was out waits for that room.
    world.get_mut::<Hits>(back).unwrap().targets = vec![den_2];
    let taken = take_entity(&mut world, back).unwrap();
    world.unload_room("den").unwrap();
    let back = put_entity(&mut world, Some("cave"), &taken, &(Scene,)).unwrap();
    assert_eq!(targets(&world, back), [], "waiting on the den");
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    enter_area(&mut world, "den", &(Scene,)).unwrap();
    assert_eq!(targets(&world, back), [named(&world, "den.bat_2")]);
}

#[test]
fn a_restore_then_a_move_into_the_kept_area_resolves_the_waiting_reference() {
    // §5.5's acceptance: a global holder's reference to an entity named in
    // a room visited and left, saved.
    let mut a = with_rooms();
    a.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    a.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let den_bat = named(&a, "den.bat_1");
    hunter(&mut a, vec![den_bat]);
    a.unload_room("den").unwrap();
    let saved = capture_world(&a).unwrap();

    // Restored into a World whose allocations differ, in the cave.
    let mut b = with_rooms();
    for _ in 0..7 {
        let spare = b.spawn();
        b.despawn(spare);
    }
    b.spawn();
    b.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    let holder = hunter(&mut b, Vec::new());
    let report = restore_world(&mut b, &saved, &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert!(b.resource::<SaveState>().is_kept("den"));
    assert_eq!(targets(&b, holder), [], "it waits while the den is kept");
    // The move: the cave unloaded, the den spawned and entered.
    b.unload_room("cave").unwrap();
    b.spawn_room("den", [0.0, 0.0], &(Scene,)).unwrap();
    let report = enter_area(&mut b, "den", &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert_eq!(targets(&b, holder), [named(&b, "den.bat_1")]);
}

#[test]
#[ignore = "known issue: an unload drops an outside holder's references to live unsaved entities"]
fn an_unload_keeps_an_outside_holders_reference_to_a_live_unsaved_entity() {
    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    let bat = named(&world, "cave.bat_1");
    // Unsaved, and none of the room's: the unload leaves it.
    let stray = world.spawn();
    let holder = hunter(&mut world, vec![bat, stray]);
    world.unload_room("cave").unwrap();
    assert!(world.is_alive(stray), "the unsaved entity stays");
    assert_eq!(
        targets(&world, holder),
        [stray],
        "the reference outside the room is kept, the one into it waiting"
    );
}

#[test]
#[ignore = "known issue: a restore is not refused while a room loads in slices"]
fn a_restore_while_a_room_loads_in_slices_refuses_or_reaches_every_object() {
    let mut a = with_rooms();
    a.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    set_health(&mut a, "cave.bat_1", 3.0);
    set_health(&mut a, "cave.bat_2", 2.5);
    let saved = capture_world(&a).unwrap();

    // The cave half loaded: `bat_1` spawned, `bat_2` not yet.
    let mut b = with_rooms();
    let mut load = b.begin_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    assert!(!load.spawn_next(&mut b, 1, &(Scene,)).unwrap());
    assert!(b.resource::<SaveState>().is_loading("cave"));
    assert_eq!(live(&b, "cave.bat_2"), None);
    let restored = restore_world(&mut b, &saved, &(Scene,));
    assert!(load.spawn_next(&mut b, 1, &(Scene,)).unwrap());
    load.finish(&mut b).unwrap();
    if let Ok(report) = restored {
        assert_eq!(
            (health(&b, "cave.bat_1"), health(&b, "cave.bat_2")),
            (3.0, 2.5),
            "not refused, so each object's record applies: {:?}",
            report.dropped
        );
    }
}

// Sexton's step 8f: a saved entity given to another area where it stands.

#[test]
fn a_rooms_object_moved_out_saves_there_and_is_gone_from_its_rooms_record() {
    use crate::save::move_entity;
    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let bat = named(&world, "cave.bat_1");
    world.get_mut::<Health>(bat).unwrap().current = 7.0;
    // One that names it, and what it names itself.
    let holder = hunter(&mut world, vec![bat]);
    let den_bat = named(&world, "den.bat_1");
    world.insert(
        bat,
        Hits {
            activation: 1,
            targets: vec![den_bat],
        },
    );
    let moved = move_entity(&mut world, bat, None).unwrap();
    assert_eq!((moved.entity(), moved.was().area()), (bat, Some("cave")));
    let id = world.get::<Saved>(bat).unwrap().id();
    assert!(!id.is_authored(), "the name's ID is the room's");
    let saved = world.get::<Saved>(bat).unwrap();
    assert_eq!(
        (saved.id(), saved.area(), saved.prefab()),
        (id, None, Some("bat"))
    );
    // The room unloads without it, and its record says the name is gone.
    world.unload_room("cave").unwrap();
    assert!(world.is_alive(bat));
    assert_eq!(targets(&world, holder), [bat]);
    let out = value(&capture_world(&world).unwrap());
    assert_eq!(out["areas"]["cave"]["gone"], json!(["cave.bat_1"]));
    let spawns = out["global"]["spawns"].as_array().unwrap();
    assert_eq!(spawns.len(), 1);
    assert_eq!(spawns[0]["id"], json!(id.0));
    assert_eq!(spawns[0]["components"]["health"], json!({ "current": 7.0 }));
    // The room comes back without it; it goes to the den under its own ID.
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    enter_area(&mut world, "cave", &(Scene,)).unwrap();
    assert!(live(&world, "cave.bat_1").is_none());
    assert!(live(&world, "cave.bat_2").is_some());
    for _ in ["out of none", "there already"] {
        move_entity(&mut world, bat, Some("den")).unwrap();
        let saved = world.get::<Saved>(bat).unwrap();
        assert_eq!((saved.id(), saved.area()), (id, Some("den")));
    }
    // A save made there loads it in the den, once, with its references.
    let save = capture_world(&world).unwrap();
    let mut again = with_rooms();
    again.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    again.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let holder = hunter(&mut again, Vec::new());
    let report = restore_world(&mut again, &save, &(Scene,)).unwrap();
    assert!(report.is_clean(), "{report:?}");
    assert!(live(&again, "cave.bat_1").is_none());
    let back = again
        .query::<(Entity, &Saved)>()
        .find(|(_, saved)| saved.id() == id)
        .map(|(entity, _)| entity)
        .expect("in the save");
    assert_eq!(again.get::<Saved>(back).unwrap().area(), Some("den"));
    assert_eq!(again.get::<Health>(back).unwrap().current, 7.0);
    assert_eq!(targets(&again, back), [named(&again, "den.bat_1")]);
    assert_eq!(targets(&again, holder), [back]);
}

#[test]
fn a_moved_object_keeps_the_references_it_waits_on() {
    use crate::save::move_entity;
    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let (bat, den_bat) = (named(&world, "cave.bat_1"), named(&world, "den.bat_1"));
    world.insert(
        bat,
        Hits {
            activation: 1,
            targets: vec![den_bat],
        },
    );
    // The den away: the bat's reference waits by the bat's ID.
    world.unload_room("den").unwrap();
    assert_eq!(targets(&world, bat), []);
    move_entity(&mut world, bat, None).unwrap();
    world.unload_room("cave").unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    enter_area(&mut world, "den", &(Scene,)).unwrap();
    assert_eq!(targets(&world, bat), [named(&world, "den.bat_1")]);
}

#[test]
fn a_moved_object_is_given_back_its_name_and_its_record() {
    use crate::save::{move_back, move_entity};
    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    let (bat, den_bat) = (named(&world, "cave.bat_1"), named(&world, "den.bat_1"));
    world.get_mut::<Health>(bat).unwrap().current = 7.0;
    world.insert(
        bat,
        Hits {
            activation: 1,
            targets: vec![den_bat],
        },
    );
    // A reference that waits, by the name's ID.
    world.unload_room("den").unwrap();
    let own = world.get::<Saved>(bat).unwrap().clone();
    let mut before = value(&capture_world(&world).unwrap());
    for unloads in [false, true] {
        let moved = move_entity(&mut world, bat, None).unwrap();
        assert_eq!((moved.entity(), moved.was()), (bat, &own));
        if unloads {
            world.unload_room("cave").unwrap();
            assert!(!move_back(&mut world, &moved), "no such area");
            world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
            assert!(!move_back(&mut world, &moved), "its name is held");
            enter_area(&mut world, "cave", &(Scene,)).unwrap();
        }
        assert!(move_back(&mut world, &moved));
        assert!(!move_back(&mut world, &moved), "undone once");
        assert_eq!(world.get::<Saved>(bat), Some(&own));
        assert_eq!(named(&world, "cave.bat_1"), bat);
        // The whole save as before the move, but the one ID it took.
        before["next_id"] = json!(before["next_id"].as_u64().unwrap() + 1);
        let after = value(&capture_world(&world).unwrap());
        assert_eq!(after, before, "unloads: {unloads}");
    }
    world.spawn_room("den", [100.0, 0.0], &(Scene,)).unwrap();
    enter_area(&mut world, "den", &(Scene,)).unwrap();
    assert_eq!(targets(&world, bat), [named(&world, "den.bat_1")]);
    // Two out at once and a spawn between them: each comes back as itself,
    // and the spawn keeps the ID it was given.
    let other = named(&world, "cave.bat_2");
    let moves = [bat, other].map(|bat| move_entity(&mut world, bat, None).unwrap());
    let between = spawn_from(&mut world, bat);
    let theirs = world.get::<Saved>(between).unwrap().clone();
    assert!(!theirs.id().is_authored() && theirs.area().is_none());
    assert!(moves.iter().rev().all(|moved| move_back(&mut world, moved)));
    assert_eq!(
        ["cave.bat_1", "cave.bat_2"].map(|name| named(&world, name)),
        [bat, other]
    );
    assert_eq!(world.get::<Saved>(between), Some(&theirs));
    // A move undone and made again: the first's answer is stale.
    let again = move_entity(&mut world, bat, None).unwrap();
    assert!(!move_back(&mut world, &moves[0]));
    assert!(move_back(&mut world, &again));
    // To where it is already, and back; and a run's spawn, which keeps its ID.
    let still = move_entity(&mut world, bat, Some("cave")).unwrap();
    assert!(move_back(&mut world, &still));
    assert_eq!(world.get::<Saved>(bat), Some(&own));
    let away = move_entity(&mut world, between, Some("cave")).unwrap();
    assert!(move_back(&mut world, &away));
    assert_eq!(world.get::<Saved>(between), Some(&theirs));
    world.despawn(between);
    assert!(!move_back(&mut world, &away), "gone");
}

#[test]
fn a_replacement_given_back_leaves_the_name_of_what_it_replaced_gone() {
    use crate::save::{move_back, move_entity};
    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    // One in a room's object's place holds its ID, and the name reads gone.
    let bat = named(&world, "cave.bat_1");
    let id = world.get::<Saved>(bat).unwrap().id();
    let prepared = world.prepare_prefab("bat", [16.0, 16.0]).unwrap();
    let mut commands = crate::ecs::CommandBuffer::new();
    commands.replace_prefab(bat, prepared);
    world.flush(commands);
    let (stand_in, own) = world
        .query::<(Entity, &Saved)>()
        .find(|(_, saved)| saved.id() == id)
        .map(|(entity, saved)| (entity, saved.clone()))
        .unwrap();
    assert_eq!((own.prefab(), world.is_alive(bat)), (Some("bat"), false));
    let mut before = value(&capture_world(&world).unwrap());
    let cave = &before["areas"]["cave"];
    assert_eq!(cave["gone"], json!(["cave.bat_1"]));
    assert_eq!(cave["spawns"].as_array().unwrap().len(), 1);
    for unloads in [false, true] {
        let moved = move_entity(&mut world, stand_in, None).unwrap();
        if unloads {
            world.unload_room("cave").unwrap();
            world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
            enter_area(&mut world, "cave", &(Scene,)).unwrap();
        }
        assert!(move_back(&mut world, &moved), "unloads: {unloads}");
        assert_eq!(world.get::<Saved>(stand_in), Some(&own));
        before["next_id"] = json!(before["next_id"].as_u64().unwrap() + 1);
        let after = value(&capture_world(&world).unwrap());
        assert_eq!(after, before, "unloads: {unloads}");
    }
}

#[test]
fn move_entity_refuses_what_it_cannot_move() {
    use crate::save::{TakeError, move_entity, name};
    let mut bare = World::new();
    let loose = bare.spawn();
    assert_eq!(
        move_entity(&mut bare, loose, None),
        Err(TakeError::NoSaveState)
    );
    let mut world = with_rooms();
    world.spawn_room("cave", [0.0, 0.0], &(Scene,)).unwrap();
    let bat = named(&world, "cave.bat_1");
    let before = world.get::<Saved>(bat).unwrap().clone();
    assert_eq!(
        move_entity(&mut world, bat, Some("den")),
        Err(TakeError::NotLoaded {
            area: "den".to_owned()
        })
    );
    // One the game named itself has no prefab to come back from.
    let mine = world.spawn();
    name(&mut world, mine, Some("cave"), "cave.mine").unwrap();
    assert_eq!(
        move_entity(&mut world, mine, None),
        Err(TakeError::Named {
            name: "cave.mine".to_owned()
        })
    );
    let kept = world.spawn();
    let id = crate::save::take_id(&mut world).unwrap();
    world.insert(kept, Saved::kept(id));
    assert_eq!(
        move_entity(&mut world, kept, Some("cave")),
        Err(TakeError::Kept { id })
    );
    let unsaved = world.spawn();
    assert_eq!(
        move_entity(&mut world, unsaved, None),
        Err(TakeError::Unsaved)
    );
    assert_eq!(world.get::<Saved>(bat), Some(&before), "nothing changed");
    // It stays alive, so a command queued beside it refuses nothing.
    let mut commands = crate::ecs::CommandBuffer::new();
    commands.spawn();
    world.insert_resource(commands);
    assert!(move_entity(&mut world, bat, None).is_ok());
}
