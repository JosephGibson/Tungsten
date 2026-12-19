//! The walking skeleton: the game's files, the rooms' view and floors, the
//! Sexton's WASD and click-to-move.

use std::path::Path;

use example_04_sexton::features::sexton::MOVE_TO;
use example_04_sexton::features::town::{TOWN, Town, floors_check};
use example_04_sexton::features::trip::SITE;
use example_04_sexton::game;
use tungsten::core::assets::manifest::ResolvedManifest;
use tungsten::core::assets::room::RoomRegistry;
use tungsten::core::{ActionMap, Binding, Floors, MouseButton, Orientation, UserFolder, Vec2};
use tungsten::kit::Navigator;
use tungsten::testing::UiHarness;

use super::{at, click_ground, config, harness, player_entity, room, start, step_until};

/// The Sexton's navigator.
fn navigator(harness: &UiHarness) -> &Navigator {
    let sexton = player_entity(harness);
    harness
        .world()
        .get::<Navigator>(sexton)
        .expect("the Sexton has a navigator")
}

/// Holds `action` for `frames`, then lets go; how far he moved.
fn hold(harness: &mut UiHarness, action: &str, frames: u32) -> Vec2 {
    let from = at(harness);
    harness.harness_mut().press_action(action);
    harness.step(frames);
    harness.harness_mut().release_action(action);
    harness.step(1);
    at(harness) - from
}

#[test]
fn the_manifest_loads_every_data_file() {
    let config = config(UserFolder::Off);
    // Config::load validates the ID; the user folder is named by it.
    assert_eq!(config.game.id.as_deref(), Some("sexton"));
    let actions = ActionMap::load(Path::new("input.json")).expect("input.json loads");
    for action in [
        "move_left",
        "move_right",
        "move_up",
        "move_down",
        "state_pause",
    ] {
        assert!(
            actions.bindings(action).iter().any(|binding| matches!(
                binding,
                Binding::GamepadAxis { .. } | Binding::GamepadButton { .. }
            )),
            "{action} has no gamepad binding"
        );
    }
    assert_eq!(
        actions.bindings(MOVE_TO),
        [Binding::Mouse {
            button: MouseButton::Left
        }]
    );
    let manifest = ResolvedManifest::load(game::MANIFEST).expect("the manifest loads");
    let data = manifest
        .data
        .values()
        .flat_map(|kind| kind.values().map(|entry| &entry.path));
    let files = data
        .chain(manifest.prefabs.values().map(|prefab| &prefab.path))
        .chain(manifest.rooms.values().map(|room| &room.path))
        .chain(manifest.tilesets.values().map(|tileset| &tileset.path))
        .chain(manifest.sprites.values().map(|sprite| &sprite.path));
    let mut count = 0;
    for path in files {
        assert!(path.is_file(), "{} is a file", path.display());
        count += 1;
    }
    assert!(count > 0);
    for (section, id) in [
        (&manifest.rooms.contains_key(TOWN), "room town"),
        (&manifest.rooms.contains_key(SITE), "room site"),
    ] {
        assert!(*section, "the manifest lists {id}");
    }
    for prefab in [
        "sexton",
        "person",
        "bench",
        "lamp",
        "cot",
        "board",
        "engine",
        "chapel",
        "gaunt",
        "raider",
        "raider_slug",
        "slug",
        "remains",
        "salvage",
    ] {
        assert!(manifest.prefabs.contains_key(prefab), "prefab {prefab}");
    }
    let kinds: &[(&str, &[&str])] = &[
        ("tags", &["game"]),
        ("body_plans", &["humanoid"]),
        ("calendar", &["parish"]),
        ("parish", &["parish"]),
        ("stats", &["needs", "engine", "fuels", "body"]),
        ("curves", &["hunger", "tiredness", "maimed", "limp"]),
        ("damage_types", &["harm"]),
        ("interactions", &["claw_wounds_flesh", "shot_wounds_flesh"]),
        (
            "abilities",
            &["claw", "raider_shot", "saw", "gun", "litany", "wrack"],
        ),
        ("acts", &["heresy"]),
        ("cue_rules", &["skills"]),
        ("loot_tables", &["raider_drops", "gaunt_drops"]),
        ("patterns", &["stalk", "lunge", "skirmish"]),
        (
            "effects",
            &[
                "eating",
                "sleeping",
                "glutton",
                "sleepless",
                "hardy",
                "devout",
                "sour",
                "diligent",
                "idle",
                "stamina_regen",
                "wound",
                "mend",
                "taint",
                "salvaged",
            ],
        ),
        ("schedules", &["townsfolk"]),
        ("minds", &["townsfolk", "gaunt", "raider"]),
        ("behaviours", &["use", "sit", "greet", "maul", "harry"]),
    ];
    assert_eq!(manifest.data.len(), kinds.len(), "every kind is listed");
    for (kind, ids) in kinds {
        let entries = &manifest.data[*kind];
        assert_eq!(entries.len(), ids.len(), "the `{kind}` entries");
        for id in *ids {
            assert!(entries.contains_key(*id), "the manifest lists {kind} {id}");
        }
    }
    // The game's load ran every kind's check: the harness loads it whole.
    let harness = harness();
    let rooms = harness.world().resource::<RoomRegistry>();
    assert_eq!(rooms.ids().collect::<Vec<_>>(), [SITE, TOWN]);
}

#[test]
fn every_room_is_isometric_and_only_the_town_gives_floors() {
    let mut harness = harness();
    assert_eq!(floors_check(harness.world()), Ok(()));
    // The check finds a room that breaks either rule.
    {
        let world = harness.world_mut();
        let rooms = world.resource::<RoomRegistry>();
        let mut flat = rooms.room(SITE).expect("the site").clone();
        flat.orientation = None;
        let mut floored = rooms.room(SITE).expect("the site").clone();
        floored.floors = rooms.room(TOWN).expect("the town").floors.clone();
        world.insert_room("flat", flat).expect("a room");
        world.insert_room("floored", floored).expect("a room");
        assert_eq!(
            floors_check(world),
            Err("room `flat` is not isometric; room `floored` gives floors".to_owned())
        );
        world.remove_room("flat").expect("the room");
        world.remove_room("floored").expect("the room");
        assert_eq!(floors_check(world), Ok(()));
    }
    // A run's town sets the World's view and its floors table.
    start(&mut harness);
    let world = harness.world();
    assert!(Orientation::of(world).is_isometric());
    let floors = world.resource::<Floors>();
    assert_eq!(floors.base(), ["world"]);
    assert_eq!(floors.levels().collect::<Vec<_>>(), [-1, 1, 2, 3]);
    for (floor, layer) in [
        (-1, "world_b1"),
        (1, "world_1"),
        (2, "world_2"),
        (3, "world_3"),
    ] {
        assert_eq!(floors.copies(floor), Some([layer.to_owned()].as_slice()));
    }
}

#[test]
fn wasd_walks_the_sexton_along_the_ground_diagonal() {
    let mut harness = harness();
    start(&mut harness);
    let start_at = harness.world().resource::<Town>().start;
    assert_eq!(at(&harness), start_at, "a new run stands him on the start");
    // Up the screen is ground (-1, -1)/√2; right is (1, -1)/√2, at his
    // 120 px/s.
    for (action, along) in [
        ("move_up", Vec2::new(-1.0, -1.0)),
        ("move_right", Vec2::new(1.0, -1.0)),
    ] {
        let moved = hold(&mut harness, action, 30);
        let along = along.normalize();
        assert!(
            moved.perp_dot(along).abs() < 0.5,
            "{action} walks along {along}: {moved}"
        );
        assert!(
            (55.0..=62.0).contains(&moved.dot(along)),
            "{action} walks half a second at 120 px/s: {moved}"
        );
    }
    assert_eq!(room(&harness), None, "still in town");
}

#[test]
fn a_click_walks_the_sexton_there_and_wasd_takes_over() {
    let mut harness = harness();
    start(&mut harness);
    let from = at(&harness);
    let goal = from + Vec2::new(96.0, 64.0);
    click_ground(&mut harness, goal);
    assert!(
        navigator(&harness).is_on(),
        "the click turned his navigator on"
    );
    let frames = step_until(&mut harness, 300, "the arrival", |harness| {
        !navigator(harness).is_on()
    });
    let off = at(&harness).distance(goal);
    assert!(off <= 4.0, "{off} px off the click after {frames} frames");
    // A second click sends him off; WASD takes over from the navigator,
    // which goes off and leaves him walking where WASD says.
    click_ground(&mut harness, from);
    harness.step(10);
    assert!(navigator(&harness).is_on());
    let moved = hold(&mut harness, "move_right", 30);
    assert!(
        !navigator(&harness).is_on(),
        "WASD turned the navigator off"
    );
    let along = Vec2::new(1.0, -1.0).normalize();
    assert!(
        moved.perp_dot(along).abs() < 2.5 && moved.dot(along) > 50.0,
        "WASD's way, not the click's: {moved}"
    );
    let still = at(&harness);
    harness.step(30);
    assert_eq!(at(&harness), still, "the click's goal is dropped");
}
