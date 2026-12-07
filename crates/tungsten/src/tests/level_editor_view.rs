//! The level editor through the isometric view and floors (redo 8.3): an
//! 8 x 8 isometric room, `tower`, with a base and level 1 and a render
//! layer on floor 1, picked, painted, fitted and focused through the view;
//! and the floor tables the editor's opened rooms install, refused or put
//! back.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tungsten_core::assets::{ResolvedManifest, Room, RoomJournal, RoomRegistry};
use tungsten_core::components::ViewFocus;
use tungsten_core::physics::RigidBody;
use tungsten_core::save::{SaveId, SaveState};
use tungsten_core::{CameraState, Config, Floor, Floors, Orientation, Transform, World};

use super::*;
use crate::App;
use crate::asset_loader::room::tests::fixture_copy;
use crate::asset_loader::{HeadlessTarget, LoadPlan};
use crate::testing::UiHarness;
use crate::tilemap_extract::{EditorFocus, FloorView, extract_tilemap_layers};

const ISO: Orientation = Orientation::Isometric;
/// The rooms' cell, and the isometric room's storey: twice it.
const CELL: f32 = 16.0;
const STOREY: f32 = 32.0;

/// What a room spawns its objects with.
#[derive(Debug, Clone, Copy)]
struct Marker;

fn write(dir: &Path, path: &str, value: &Value) {
    fs::write(dir.join(path), serde_json::to_string_pretty(value).unwrap()).unwrap();
}

/// The rooms fixture with the view's rooms beside cave and hall:
/// - `tower`, isometric, 8 x 8: `ground` (a rect of rock) and the
///   collision layer `solid` on floor 0, `upper` on floor 1 with three
///   tiles, `post_1` at 5, 3, a 16 x 16 sprite anchored at its feet, and
///   `post_2` at 2, 5 on floor 1;
/// - `keep`, plain, with levels 1 and 2 and `guard_1`, a body on `world`,
///   on floor 2;
/// - `annex`, whose level 2 copies `world_3` where keep's copies
///   `world_2`, and `loft`, with level 1 alone.
fn prepare(dir: &Path) {
    let path = dir.join("manifest.json");
    let mut manifest: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let layers = manifest["physics_layers"].as_object_mut().unwrap();
    for (name, layer) in [
        ("world", 0),
        ("world_1", 20),
        ("world_2", 21),
        ("world_3", 22),
    ] {
        layers.insert(name.to_owned(), json!(layer));
    }
    manifest["sprites"]["post"] = json!({ "path": "sprites/crate.png", "anchor": [8, 16] });
    for prefab in ["post", "guard"] {
        manifest["prefabs"][prefab] = json!({ "path": format!("prefabs/{prefab}.json") });
    }
    for room in ["tower", "keep", "annex", "loft"] {
        manifest["rooms"][room] = json!({ "path": format!("rooms/{room}.json") });
    }
    fs::write(&path, manifest.to_string()).unwrap();
    write(
        dir,
        "prefabs/post.json",
        &json!({ "sprite": { "asset_id": "post" }, "tag": "post" }),
    );
    write(
        dir,
        "prefabs/guard.json",
        &json!({
            "sprite": { "asset_id": "post" },
            "tag": "guard",
            "components": {
                "rigid_body": {
                    "kind": "kinematic",
                    "shape": { "kind": "aabb", "half_extents": [4, 4] },
                    "layers": ["world"],
                    "mask": ["world"]
                }
            }
        }),
    );
    write(
        dir,
        "rooms/tower.json",
        &json!({
            "version": 1,
            "cell": [16, 16],
            "size": [8, 8],
            "tileset": "cave",
            "orientation": "isometric",
            "floors": { "base": ["world"], "levels": [{ "floor": 1, "layers": ["world_1"] }] },
            "layers": [
                { "name": "ground" },
                { "name": "solid", "kind": "collision" },
                { "name": "upper", "floor": 1, "cells": { "6,1": "rock", "6,2": "rock", "6,3": "rock" } }
            ],
            "shapes": [{ "id": "floor", "rect": [0, 0, 8, 8], "tile": "rock", "layers": ["ground"] }],
            "objects": [
                { "id": "post_1", "prefab": "post", "at": [5, 3] },
                { "id": "post_2", "prefab": "post", "at": [2, 5], "floor": 1 }
            ]
        }),
    );
    let plain = |levels: Value, objects: Value| {
        json!({
            "version": 1,
            "cell": [16, 16],
            "size": [8, 8],
            "tileset": "cave",
            "floors": { "base": ["world"], "levels": levels },
            "layers": [{ "name": "ground" }],
            "objects": objects
        })
    };
    write(
        dir,
        "rooms/keep.json",
        &plain(
            json!([
                { "floor": 1, "layers": ["world_1"] },
                { "floor": 2, "layers": ["world_2"] }
            ]),
            json!([{ "id": "guard_1", "prefab": "guard", "at": [2, 2], "floor": 2 }]),
        ),
    );
    write(
        dir,
        "rooms/annex.json",
        &plain(
            json!([
                { "floor": 1, "layers": ["world_1"] },
                { "floor": 2, "layers": ["world_3"] }
            ]),
            json!([]),
        ),
    );
    write(
        dir,
        "rooms/loft.json",
        &plain(json!([{ "floor": 1, "layers": ["world_1"] }]), json!([])),
    );
}

/// The prepared fixture loaded, `spawn` spawned at the origin as the
/// game's room.
fn editor_on(spawn: &str) -> (PathBuf, UiHarness) {
    let dir = fixture_copy();
    prepare(&dir);
    let mut harness = UiHarness::new(App::new(Config::default()).unwrap());
    let world = harness.world_mut();
    let manifest = ResolvedManifest::load(dir.join("manifest.json")).unwrap();
    let mut plan = LoadPlan::new(manifest, world);
    let mut target = HeadlessTarget::default();
    while plan.run_next_into(world, &mut target).unwrap() {}
    world.spawn_room(spawn, [0.0, 0.0], &(Marker,)).unwrap();
    harness.step(2);
    (dir, harness)
}

/// The editor open on `tower`, fitted beside its panel.
fn fitted() -> (PathBuf, UiHarness) {
    let (dir, mut harness) = editor_on("tower");
    harness.tap_action(TOGGLE);
    script(&mut harness, &json!({ "do": "fit" })).unwrap();
    harness.step(2);
    (dir, harness)
}

fn state(harness: &UiHarness) -> &LevelEditor {
    harness.world().resource::<LevelEditor>()
}

/// Calls the `editor` script action with `args`; an error is the editor's
/// own.
fn script(harness: &mut UiHarness, args: &Value) -> Result<(), String> {
    tungsten_core::script::ScriptHooks::call_action(harness.world_mut(), "editor", args).map_err(
        |err| match err.strip_prefix("action `editor`: ") {
            Some(own) => own.to_owned(),
            None => err,
        },
    )
}

fn document(world: &World, room: &str) -> Room {
    world.resource::<RoomRegistry>().room(room).unwrap().clone()
}

fn named(world: &World, name: &str) -> Option<Entity> {
    world
        .get_resource::<SaveState>()?
        .named_entity(SaveId::authored(name))
        .filter(|&entity| world.is_alive(entity))
}

fn undo_steps(world: &World, room: &str) -> usize {
    world
        .get_resource::<RoomJournal>()
        .map_or(0, |journal| journal.undo_len(room))
}

/// The middle of cell `[col, row]` of a room at the origin, on the ground.
fn middle(col: u32, row: u32) -> Vec2 {
    (Vec2::new(col as f32, row as f32) + 0.5) * CELL
}

/// Where ground point `ground` on floor `floor` draws in the window,
/// through the editor's view.
fn screen(harness: &UiHarness, ground: Vec2, floor: i8) -> Vec2 {
    let view = ISO.to_view(ground) - Vec2::new(0.0, f32::from(floor) * STOREY);
    state(harness)
        .drawn(CameraState::new())
        .world_to_screen(view)
}

/// The window point 3 px below the top of `post_1`'s upright sprite, which
/// stands 16 px up from its feet: 13 px above its spawn point in the view,
/// cell 4, 2 on the ground and outside its marker's pick radius.
fn post_top(harness: &UiHarness) -> Vec2 {
    sprite_top(harness, "tower.post_1", 0, Vec2::new(80.0, 48.0))
}

/// The window point 3 px below the top of entity `name`'s upright sprite,
/// on floor `floor`, its feet at ground point `feet`.
fn sprite_top(harness: &UiHarness, name: &str, floor: i8, feet: Vec2) -> Vec2 {
    let world = harness.world();
    let post = named(world, name).unwrap_or_else(|| panic!("{name} is live"));
    assert_eq!(world.get::<Transform>(post).unwrap().position, feet);
    let view = ISO.to_view(feet) - Vec2::new(0.0, 13.0 + f32::from(floor) * STOREY);
    state(harness)
        .drawn(CameraState::new())
        .world_to_screen(view)
}

fn hover(harness: &mut UiHarness, at: Vec2) {
    harness.pointer_to(at.x, at.y);
    harness.step(1);
}

/// A press at `points[0]`, a move through the rest and the release, a
/// frame each.
fn stroke(harness: &mut UiHarness, points: &[Vec2]) {
    harness.pointer_to(points[0].x, points[0].y);
    harness.pointer_down();
    harness.step(1);
    for at in &points[1..] {
        harness.pointer_to(at.x, at.y);
        harness.step(1);
    }
    harness.pointer_up();
    harness.step(1);
}

#[test]
fn the_cursor_reads_the_cell_whose_drawn_diamond_it_is_on() {
    let (_dir, mut harness) = fitted();
    for [col, row] in [[0, 0], [7, 0], [0, 7], [5, 3]] {
        let at = screen(&harness, middle(col, row), 0);
        hover(&mut harness, at);
        let cell = [i64::from(col), i64::from(row)];
        assert_eq!(
            state(&harness).cursor,
            Some(("tower".to_owned(), cell)),
            "cell {col}, {row}"
        );
    }
    // With the floor-1 layer the target, a cell's diamond lifted a storey,
    // where floor 0's plane is another cell or none.
    script(&mut harness, &json!({ "layer": "upper" })).unwrap();
    for [col, row] in [[0, 7], [7, 7], [5, 3]] {
        let at = screen(&harness, middle(col, row), 1);
        hover(&mut harness, at);
        let cell = [i64::from(col), i64::from(row)];
        assert_eq!(
            state(&harness).cursor,
            Some(("tower".to_owned(), cell)),
            "lifted cell {col}, {row}"
        );
        assert_eq!(state(&harness).plane, 1);
    }
}

#[test]
fn a_dragged_stroke_paints_the_cells_under_the_cursor_on_its_layers_floor() {
    let (dir, mut harness) = fitted();
    script(
        &mut harness,
        &json!({ "tool": "paint", "tile": "rock", "layer": "upper" }),
    )
    .unwrap();
    let points: Vec<Vec2> = [[1, 1], [2, 1], [3, 1]]
        .into_iter()
        .map(|[col, row]| screen(&harness, middle(col, row), 1))
        .collect();
    stroke(&mut harness, &points);
    assert_eq!(
        state(&harness).status,
        "Painted 3 cells of upper with `rock`."
    );
    let room = document(harness.world(), "tower");
    let upper = &room.layers[2];
    for key in ["1,1", "2,1", "3,1"] {
        assert_eq!(
            upper.cells.get(key),
            Some(&Some("rock".to_owned())),
            "{key}"
        );
    }
    assert_eq!(upper.cells.len(), 6, "beside the three it had");
    assert!(room.layers[0].cells.is_empty(), "the target layer alone");
    assert_eq!(
        fs::read_to_string(dir.join("rooms/tower.json")).unwrap(),
        room.to_canonical()
    );
}

#[test]
fn a_click_on_an_objects_upright_sprite_picks_it_and_a_drag_moves_it_by_ground_cells() {
    let (dir, mut harness) = fitted();
    let top = post_top(&harness);
    hover(&mut harness, top);
    assert_eq!(
        state(&harness).cursor,
        Some(("tower".to_owned(), [4, 2])),
        "another cell on the ground"
    );
    assert_eq!(
        state(&harness).hover,
        Some(("tower".to_owned(), "post_1".to_owned()))
    );
    // Two cells along x and one along y on the ground, in the view.
    let zoom = state(&harness).drawn(CameraState::new()).zoom;
    let to = top + ISO.to_view(Vec2::new(2.0, 1.0) * CELL) * zoom;
    harness.pointer_down();
    harness.step(1);
    assert_eq!(state(&harness).selection.as_deref(), Some("post_1"));
    harness.pointer_to(to.x, to.y);
    harness.step(1);
    harness.pointer_up();
    harness.step(1);
    assert_eq!(state(&harness).status, "Moved `post_1` by 2, 1.");
    let room = document(harness.world(), "tower");
    assert_eq!(room.objects[0].at, [7.0, 4.0]);
    assert_eq!(
        fs::read_to_string(dir.join("rooms/tower.json")).unwrap(),
        room.to_canonical()
    );
}

#[test]
fn fit_frames_every_cell_the_tallest_tile_and_the_lift() {
    let (_dir, harness) = fitted();
    let editor = state(&harness);
    let camera = editor.drawn(CameraState::new());
    let (panel_min, panel_max) = editor.panel_rect.expect("the panel is laid out");
    let window = harness
        .world()
        .get_resource::<crate::app::WindowSize>()
        .map_or(Vec2::new(1280.0, 720.0), |size| {
            Vec2::new(size.width as f32, size.height as f32)
        });
    // Every cell corner on floor 0 and lifted to floor 1, and the top of
    // the tallest tile, the 32 px arch, 16 px above floor 1's top vertex.
    let mut points = vec![Vec2::new(0.0, -STOREY - 16.0)];
    for col in 0..=8 {
        for row in 0..=8 {
            let view = ISO.to_view(Vec2::new(col as f32, row as f32) * CELL);
            points.extend([view, view - Vec2::new(0.0, STOREY)]);
        }
    }
    for view in points {
        let at = camera.world_to_screen(view);
        assert!(
            at.cmpge(Vec2::ZERO).all() && at.cmple(window).all(),
            "{view} on screen at {at}"
        );
        assert!(
            !(at.cmpge(panel_min).all() && at.cmple(panel_max).all()),
            "{view} clear of the panel at {at}"
        );
    }
    assert!(camera.zoom >= 1.0, "a whole zoom: {}", camera.zoom);
}

#[test]
fn with_every_layer_targeted_a_stroke_across_floors_is_refused_and_a_click_still_picks() {
    let (_dir, mut harness) = fitted();
    script(&mut harness, &json!({ "tool": "paint", "tile": "rock" })).unwrap();
    assert_eq!(state(&harness).layer, None);
    let at = screen(&harness, middle(2, 2), 0);
    stroke(&mut harness, &[at, at]);
    assert!(state(&harness).refused);
    assert_eq!(
        state(&harness).status,
        "Can't paint every layer of `tower` at once: they stand on floors 0 and 1, where the cursor is a different cell on each. Pick a layer (L) to paint on its floor."
    );
    assert_eq!(undo_steps(harness.world(), "tower"), 0, "nothing painted");
    script(&mut harness, &json!({ "tool": "select" })).unwrap();
    let top = post_top(&harness);
    stroke(&mut harness, &[top]);
    assert_eq!(state(&harness).selection.as_deref(), Some("post_1"));
}

#[test]
fn the_editor_holds_the_floor_focus_over_a_live_view_focus_and_gives_it_back() {
    let (_dir, mut harness) = editor_on("tower");
    // The game's camera on the whole room, and a focus on floor 0, under
    // `above: hide`.
    let world = harness.world_mut();
    world.resource_mut::<CameraState>().position = Vec2::new(-300.0, -200.0);
    world.spawn_with((Transform::from_position(middle(3, 3)), ViewFocus::default()));
    harness.step(1);
    let upper = |harness: &UiHarness| -> usize {
        extract_tilemap_layers(harness.world(), &["upper"])
            .iter()
            .map(|batch| batch.instances.len())
            .sum()
    };
    let focus = |harness: &UiHarness| FloorView::of(harness.world()).unwrap().focus;
    assert_eq!((focus(&harness), upper(&harness)), (Some(0), 0), "hidden");
    harness.tap_action(TOGGLE);
    script(&mut harness, &json!({ "layer": "upper" })).unwrap();
    harness.step(1);
    assert_eq!(
        (focus(&harness), upper(&harness)),
        (Some(1), 3),
        "the target layer's floor"
    );
    script(&mut harness, &json!({ "layer": null })).unwrap();
    harness.step(1);
    assert_eq!((focus(&harness), upper(&harness)), (None, 3), "every floor");
    harness.tap_action(TOGGLE);
    assert!(!state(&harness).open);
    assert_eq!(harness.world().get_resource::<EditorFocus>(), None);
    assert_eq!(
        (focus(&harness), upper(&harness)),
        (Some(0), 0),
        "the ViewFocus's again"
    );
}

#[test]
fn a_room_whose_floors_lack_a_live_level_is_refused_and_one_that_keeps_them_comes_back() {
    let (_dir, mut harness) = editor_on("keep");
    let guard = named(harness.world(), "keep.guard_1").expect("guard_1 is live");
    let body = |harness: &UiHarness| {
        let world = harness.world();
        let body = world.get::<RigidBody>(guard).unwrap();
        (world.get::<Floor>(guard).copied(), body.layers, body.mask)
    };
    let before = body(&harness);
    assert_eq!(before, (Some(Floor(2)), 1 << 21, 1 << 21), "on world_2");
    let table = harness.world().get_resource::<Floors>().cloned();
    assert!(table.is_some());

    // `loft` lacks level 2: refused, nothing spawned or moved.
    assert_eq!(
        script(&mut harness, &json!({ "open": true, "room": "loft" })),
        Err("Can't open `loft`: a live body stands on floor 2, which its floors lack, and opening it would put that body on floor 0 for good.".to_owned())
    );
    assert!(state(&harness).opened.is_empty());
    assert_eq!(body(&harness), before);
    assert_eq!(harness.world().get_resource::<Floors>().cloned(), table);

    // `annex` keeps level 2 on `world_3`: the body goes there while it is
    // open, and back with the game's table when it closes.
    script(&mut harness, &json!({ "room": "annex" })).unwrap();
    assert_eq!(state(&harness).opened, ["annex"]);
    assert_eq!(body(&harness), (Some(Floor(2)), 1 << 22, 1 << 22));
    script(&mut harness, &json!({ "open": false })).unwrap();
    assert_eq!(body(&harness), before);
    assert_eq!(harness.world().get_resource::<Floors>().cloned(), table);
}

#[test]
fn closing_puts_back_an_orthogonal_world_with_no_floors() {
    let (_dir, mut harness) = editor_on("cave");
    script(&mut harness, &json!({ "open": true, "room": "tower" })).unwrap();
    harness.step(1);
    let world = harness.world();
    assert_eq!(world.get_resource::<Orientation>(), Some(&ISO));
    assert!(world.get_resource::<Floors>().is_some());
    assert_eq!(
        world.get_resource::<EditorFocus>(),
        Some(&EditorFocus(None))
    );
    script(&mut harness, &json!({ "open": false })).unwrap();
    let world = harness.world();
    assert_eq!(world.get_resource::<Orientation>(), None, "orthogonal");
    assert_eq!(world.get_resource::<Floors>(), None, "no floors");
    assert_eq!(world.get_resource::<EditorFocus>(), None);
    let tower = world.resource::<RoomRegistry>().live("tower");
    assert!(tower.is_none_or(|instance| !world.is_alive(instance)));
}

#[test]
fn what_the_view_hides_is_neither_picked_nor_taken() {
    let (_dir, mut harness) = fitted();
    // The ground layer the target: floor 1 hides under `above: hide`.
    script(&mut harness, &json!({ "layer": "ground" })).unwrap();
    harness.step(1);
    let top = sprite_top(&harness, "tower.post_2", 1, Vec2::new(32.0, 80.0));
    stroke(&mut harness, &[top]);
    assert_eq!(state(&harness).selection, None, "post_2 hides on floor 1");
    // The eyedropper over upper's lifted tile at 6, 3 takes the ground's
    // there on floor 0's plane, cell 4, 1.
    script(&mut harness, &json!({ "tool": "pick" })).unwrap();
    let tile = screen(&harness, middle(6, 3), 1);
    stroke(&mut harness, &[tile]);
    assert_eq!(
        state(&harness).status,
        "Took tile `rock` and layer `ground`: Paint writes there."
    );
    // With upper the target, floor 1 shows: both are taken.
    script(&mut harness, &json!({ "tool": "select", "layer": "upper" })).unwrap();
    harness.step(1);
    stroke(&mut harness, &[top]);
    assert_eq!(state(&harness).selection.as_deref(), Some("post_2"));
    script(&mut harness, &json!({ "tool": "pick" })).unwrap();
    stroke(&mut harness, &[tile]);
    assert_eq!(
        state(&harness).status,
        "Took tile `rock` and layer `upper`: Paint writes there."
    );
}
