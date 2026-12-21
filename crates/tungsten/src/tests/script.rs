use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use glam::Vec2;
use serde_json::{Value, json};
use tungsten_core::assets::{FilterMode, ResolvedManifest, ResolvedPrefab, TextureHandle, UvRect};
use tungsten_core::script::{Ending, SheetItem, SheetKind, SheetStep};
use tungsten_core::ui::{LayoutStyle, UiLayer};
use tungsten_core::{
    ActionMap, AssetRegistry, CameraState, Config, InputState, Stage, Time, system,
};

use super::*;
use crate::App;
use crate::testing::{Harness, UiHarness};

static COUNTER: AtomicU32 = AtomicU32::new(0);

fn app() -> App {
    App::new(Config::default()).expect("App::new failed")
}

fn script(frames: u32, steps: &Value) -> Script {
    Script::parse(&json!({ "version": 1, "frames": frames, "steps": steps }).to_string())
        .expect("a valid script")
}

fn tempdir() -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("tungsten_script_{}_{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A 16 × 16 sprite `name`, registered with no atlas behind it.
fn register_sprite(world: &mut World, name: &str) {
    world.resource_mut::<AssetRegistry>().register_sprite(
        name.to_string(),
        FilterMode::Nearest,
        16,
        16,
        PathBuf::from(format!("__test__/{name}.png")),
        TextureHandle(0),
        UvRect::FULL,
        None,
        None,
        None,
    );
}

/// A state that spawns one entity it owns when it enters.
struct Owning(StateId);

impl GameState for Owning {
    fn id(&self) -> StateId {
        self.0
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let id = ctx.state_id;
        ctx.world.spawn_with((SceneEntity { state_id: id },));
    }

    fn on_exit(&mut self, _ctx: &mut StateContext) {}

    fn update(&mut self, _world: &mut World) {}
}

/// `owned` `{"state": id}`: how many live entities `id` owns.
fn add_owned_probe(world: &mut World) {
    world.add_script_probe("owned", "Entities a state owns.", |world, args| {
        let id = args["state"].as_str().ok_or("`state` names a state")?;
        let owned = world
            .query::<&SceneEntity>()
            .filter(|owner| owner.state_id == id)
            .count();
        Ok(json!(owned))
    });
}

/// An app whose `Startup` pushes the states `ids`, bottom first, each
/// owning one entity, as the shell pushes its title.
fn app_pushing(ids: &'static [StateId]) -> App {
    let mut app = app();
    add_owned_probe(app.world_mut());
    app.add_system_to(
        Stage::Startup,
        system("push_states", move |world: &mut World| {
            let stack = world.resource_mut::<StateStack>();
            for id in ids {
                stack.request_push(Owning(id));
            }
        }),
    );
    app
}

fn probes<'r>(report: &'r Report, name: &str) -> Vec<(u32, &'r Value)> {
    report
        .probes
        .iter()
        .filter(|probe| probe.name == name)
        .map(|probe| (probe.frame, &probe.value))
        .collect()
}

#[derive(Default)]
struct Edges(Vec<(bool, bool)>);

#[test]
fn a_press_and_a_release_reach_the_action_map_as_edges_on_their_frames() {
    let mut app = app();
    app.world_mut().insert_resource(Edges::default());
    app.add_system(|world| {
        let input = world.resource::<InputState>();
        let actions = world.resource::<ActionMap>();
        let edge = (
            actions.just_pressed(input, "jump"),
            actions.just_released(input, "jump"),
        );
        world.resource_mut::<Edges>().0.push(edge);
    });
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        5,
        &json!([
            { "frame": 2, "press": "jump" },
            { "frame": 4, "release": "jump" },
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    assert_eq!(report.ended, Ending::Frames);
    assert_eq!(report.frames, 5);
    assert_eq!(
        harness.world().resource::<Edges>().0,
        [
            (false, false),
            (true, false),
            (false, false),
            (false, true),
            (false, false)
        ]
    );
}

#[test]
fn an_actions_error_and_an_unknown_action_fail_their_steps_and_the_run() {
    let mut app = app();
    app.world_mut()
        .add_script_action("boom", "Always fails.", |_, _| Err("no".to_owned()));
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        3,
        &json!([
            { "frame": 1, "action": "boom" },
            { "frame": 2, "action": "vanish" },
            { "frame": 2, "press": "no_such_action" },
        ]),
    ));
    assert!(!report.passed);
    assert_eq!(report.ended, Ending::Frames);
    let failed: Vec<(u32, usize, &str, &str)> = report
        .failed_steps
        .iter()
        .map(|f| (f.frame, f.index, f.verb.as_str(), f.error.as_str()))
        .collect();
    assert_eq!(
        failed,
        [
            (1, 0, "action", "action `boom`: no"),
            (2, 1, "action", "unknown action `vanish`"),
            (2, 2, "press", "action `no_such_action` has no binding"),
        ]
    );
}

#[test]
fn a_failed_assert_reports_its_actual_value() {
    let mut harness = Harness::new(app());
    let report = harness.run_script(&script(
        4,
        &json!([
            { "frame": 3, "assert": { "probe": "frame", "op": "==", "value": 2 } },
            { "frame": 4, "assert": { "probe": "frame", "op": ">=", "value": 4 } },
        ]),
    ));
    assert!(!report.passed);
    let asserts: Vec<(u32, bool, &Value)> = report
        .asserts
        .iter()
        .map(|a| (a.frame, a.passed, &a.actual))
        .collect();
    assert_eq!(asserts, [(3, false, &json!(3)), (4, true, &json!(4))]);
}

#[test]
fn repeated_probes_land_on_their_frames() {
    let mut harness = Harness::new(app());
    let report = harness.run_script(&script(
        9,
        &json!([
            { "frame": 2, "until": 8, "every": 3, "probe": "frame" },
            { "frame": 9, "probe": "states" },
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    assert_eq!(
        probes(&report, "frame"),
        [(2, &json!(2)), (5, &json!(5)), (8, &json!(8))]
    );
    assert_eq!(probes(&report, "states"), [(9, &json!([]))]);
}

#[test]
fn a_frame_one_stage_clears_a_startup_push_and_holds_its_sheet() {
    let mut app = app_pushing(&["title"]);
    register_sprite(app.world_mut(), "dot");
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(60, &json!([
            { "frame": 1, "stage": { "ambient": [0.5, 0.5, 0.5] } },
            { "frame": 1, "sheet": { "items": ["sprite:dot", "sprite:dot"] } },
            { "frame": 1, "until": 60, "probe": "states" },
            { "frame": 1, "until": 60, "probe": "owned", "args": { "state": "script_stage" } },
            { "frame": 3, "assert": { "probe": "owned", "args": { "state": "title" }, "op": "==", "value": 0 } },
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    let states = probes(&report, "states");
    assert_eq!(
        states[0],
        (1, &json!(["title"])),
        "Startup's push applies first"
    );
    assert!(
        states[2..]
            .iter()
            .all(|(_, stack)| **stack == json!(["script_stage"])),
        "the stage alone from frame 3: {states:?}"
    );
    // The sheet spawns once the stage is alone, and its items live to frame
    // 60: an exit of the stage would have despawned them.
    let owned = probes(&report, "owned");
    assert_eq!(owned.len(), 60);
    assert!(
        owned
            .iter()
            .all(|(frame, n)| **n == json!(if *frame >= 3 { 2 } else { 0 })),
        "{owned:?}"
    );
    assert_eq!(
        harness.world().resource::<AmbientLight>().0,
        glam::Vec3::splat(0.5)
    );
}

#[test]
fn a_stage_over_two_states_leaves_itself_alone_and_their_entities_gone() {
    let mut harness = Harness::new(app_pushing(&["game", "pause"]));
    let report = harness.run_script(&script(
        4,
        &json!([
            { "frame": 1, "stage": {} },
            { "frame": 1, "probe": "states" },
            { "frame": 4, "probe": "states" },
            { "frame": 4, "probe": "owned", "args": { "state": "game" } },
            { "frame": 4, "probe": "owned", "args": { "state": "pause" } },
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    assert_eq!(
        probes(&report, "states"),
        [
            (1, &json!(["game", "pause"])),
            (4, &json!(["script_stage"]))
        ]
    );
    assert_eq!(probes(&report, "owned"), [(4, &json!(0)), (4, &json!(0))]);
}

#[test]
fn an_engine_exit_leaves_its_frames_assert_unreached_and_the_run_failed() {
    let mut harness = Harness::new(app());
    let report = harness.run_script(&script(
        5,
        &json!([
            { "frame": 2, "press": "engine_exit" },
            { "frame": 2, "assert": { "probe": "frame", "op": "==", "value": 99 } },
            { "frame": 4, "probe": "frame" },
        ]),
    ));
    assert_eq!(report.ended, Ending::GameExit);
    assert!(!report.passed);
    assert!(report.asserts.is_empty());
    let unreached: Vec<(u32, usize, &str)> = report
        .unreached
        .iter()
        .map(|u| (u.frame, u.index, u.verb.as_str()))
        .collect();
    assert_eq!(unreached, [(2, 1, "assert"), (4, 2, "probe")]);
    assert_eq!(report.frames, 2);
}

/// Three prefabs of the 16 × 16 sprite `dot` with dynamic bodies moving
/// apart, loaded headless.
fn app_with_moving_prefabs() -> App {
    let mut app = app();
    let world = app.world_mut();
    register_sprite(world, "dot");
    let dir = tempdir();
    let mut manifest = ResolvedManifest::default();
    for (id, velocity) in [("a", [120, 0]), ("b", [0, -90]), ("c", [-60, 60])] {
        let path = dir.join(format!("{id}.json"));
        let prefab = json!({
            "sprite": { "asset_id": "dot" },
            "components": {
                "rigid_body": {
                    "kind": "dynamic",
                    "shape": { "kind": "aabb", "half_extents": [4, 4] },
                    "velocity": velocity
                }
            }
        });
        fs::write(&path, prefab.to_string()).unwrap();
        manifest
            .prefabs
            .insert(id.to_string(), ResolvedPrefab::new(path));
    }
    asset_loader::load_prefabs(&manifest, world).expect("the prefabs load");
    app
}

fn drawn_positions(harness: &Harness) -> Vec<Vec2> {
    let mut positions: Vec<Vec2> = harness
        .draw()
        .expect("a frame ran")
        .sprites
        .iter()
        .flat_map(|batch| batch.instances.iter())
        .map(|instance| Vec2::from_array(instance.position))
        .collect();
    positions.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    positions
}

#[test]
fn a_sheet_holds_moving_prefabs_at_their_cells_with_interpolation_on_and_off() {
    let sheet = SheetStep {
        items: ["a", "b", "c"]
            .map(|id| SheetItem {
                kind: SheetKind::Prefab,
                id: id.to_owned(),
            })
            .to_vec(),
        columns: None,
        cell: None,
        labels: true,
    };
    let layout = SheetLayout::new(&sheet, &[Some(Vec2::splat(16.0)); 3]);
    // Each 16 × 16 sprite's top-left, so the sprite centres on its cell.
    let mut cells: Vec<Vec2> = (0..3)
        .map(|index| layout.center(index) - Vec2::splat(8.0))
        .collect();
    cells.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    for interpolate in [true, false] {
        let mut app = app_with_moving_prefabs();
        app.world_mut()
            .resource_mut::<Time>()
            .set_interpolate(interpolate);
        let mut harness = Harness::new(app);
        let report = harness.run_script(&script(
            60,
            &json!([{ "frame": 1, "sheet": { "items": ["a", "prefab:b", "c"] } }]),
        ));
        assert!(report.passed, "{report:#?}");
        assert_eq!(
            drawn_positions(&harness),
            cells,
            "interpolate {interpolate}"
        );
    }
}

/// Registers a `size` sprite `name` anchored at `anchor`.
fn register_anchored(world: &mut World, name: &str, size: [u32; 2], anchor: [f32; 2]) {
    let registry = world.resource_mut::<AssetRegistry>();
    registry.register_sprite(
        name.to_string(),
        FilterMode::Nearest,
        size[0],
        size[1],
        PathBuf::from(format!("__test__/{name}.png")),
        TextureHandle(0),
        UvRect::FULL,
        None,
        None,
        None,
    );
    registry.set_sprite_frame(name, None, Some(anchor));
}

/// Each drawn quad's top-left and size.
fn drawn_quads(harness: &Harness) -> Vec<(Vec2, Vec2)> {
    harness
        .draw()
        .expect("a frame ran")
        .sprites
        .iter()
        .flat_map(|batch| batch.instances.iter())
        .map(|instance| (instance.position.into(), instance.size.into()))
        .collect()
}

/// A sheet of `items`, for its layout.
fn sheet_of(items: &[(SheetKind, &str)]) -> SheetStep {
    SheetStep {
        items: (items.iter())
            .map(|(kind, id)| SheetItem {
                kind: *kind,
                id: (*id).to_owned(),
            })
            .collect(),
        columns: None,
        cell: None,
        labels: true,
    }
}

fn near(a: Vec2, b: Vec2) -> bool {
    (a - b).abs().max_element() < 1e-3
}

#[test]
fn a_sheet_lays_an_anchored_item_inside_its_cell() {
    let mut app = app();
    // A 16 × 32 post anchored at its foot, near its frame's bottom.
    register_anchored(app.world_mut(), "post", [16, 32], [8.0, 30.0]);
    register_sprite(app.world_mut(), "dot");
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        5,
        &json!([{ "frame": 1, "sheet": { "items": ["sprite:post", "sprite:dot"] } }]),
    ));
    assert!(report.passed, "{report:#?}");
    let sheet = sheet_of(&[(SheetKind::Sprite, "post"), (SheetKind::Sprite, "dot")]);
    let post = Vec2::new(16.0, 32.0);
    let layout = SheetLayout::new(&sheet, &[Some(post), Some(Vec2::splat(16.0))]);
    let quads = drawn_quads(&harness);
    let &(top_left, size) = (quads.iter())
        .find(|(_, size)| *size == post)
        .expect("the post draws");
    // Its frame's box, not its anchor, centres on its cell's centre, so the
    // whole frame lies inside its cell, which is the grid's first.
    assert!(near(top_left, layout.center(0) - post * 0.5), "{quads:?}");
    assert!(
        top_left.cmpge(Vec2::ZERO).all() && (top_left + size).cmple(layout.cell).all(),
        "{top_left} + {size} inside {}",
        layout.cell
    );
}

#[test]
fn a_sheet_lays_a_prefab_at_a_third_scale_at_a_third_of_its_sprite() {
    let mut app = app();
    let world = app.world_mut();
    register_anchored(world, "post", [48, 96], [24.0, 90.0]);
    let dir = tempdir();
    let path = dir.join("small.json");
    let prefab = json!({ "sprite": { "asset_id": "post" }, "scale": [0.333_333_34, 0.333_333_34] });
    fs::write(&path, prefab.to_string()).unwrap();
    let mut manifest = ResolvedManifest::default();
    (manifest.prefabs).insert("small".to_owned(), ResolvedPrefab::new(path));
    asset_loader::load_prefabs(&manifest, world).expect("the prefab loads");
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        5,
        &json!([{ "frame": 1, "sheet": { "items": ["prefab:small"] } }]),
    ));
    assert!(report.passed, "{report:#?}");
    let third = Vec2::new(48.0, 96.0) * Vec2::splat(1.0 / 3.0);
    let layout = SheetLayout::new(&sheet_of(&[(SheetKind::Prefab, "small")]), &[Some(third)]);
    // The cell fits a third of the sprite, which draws centred in it.
    assert_eq!(layout.cell, (third * 1.25 + Vec2::splat(8.0)).round());
    let quads = drawn_quads(&harness);
    assert_eq!(quads.len(), 1, "{quads:?}");
    assert_eq!(quads[0].1, third);
    assert!(
        near(quads[0].0, layout.center(0) - third * 0.5),
        "{quads:?}"
    );
}

#[test]
fn the_game_camera_reads_the_same_after_an_overridden_run() {
    let steps = json!([
        { "frame": 1, "camera": { "center": [500.0, 300.0], "zoom": 3.0 } },
        { "frame": 5, "probe": "camera", "path": "/zoom" },
        { "frame": 5, "probe": "camera", "args": { "drawn": true }, "path": "/zoom" },
    ]);
    let mut overridden = Harness::new(app());
    let report = overridden.run_script(&script(10, &steps));
    assert!(report.passed, "{report:#?}");
    assert_eq!(
        probes(&report, "camera"),
        [(5, &json!(1.0)), (5, &json!(3.0))]
    );

    let mut plain = Harness::new(app());
    let report = plain.run_script(&script(10, &json!([])));
    assert!(report.passed, "{report:#?}");
    let camera = |harness: &Harness| {
        let camera = harness.world().resource::<CameraState>();
        (camera.position, camera.zoom, camera.rotation)
    };
    assert_eq!(camera(&overridden), camera(&plain));
}

#[test]
fn a_world_cursor_maps_through_a_turned_camera() {
    let camera = CameraState {
        position: Vec2::new(5.0, 5.0),
        zoom: 2.0,
        rotation: 0.5,
        ..CameraState::new()
    };
    let mut app = app();
    // No controller writes the view, so the state stays the game's own.
    app.world_mut()
        .remove_resource::<tungsten_core::CameraController>();
    app.world_mut().insert_resource(camera);
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        1,
        &json!([{ "frame": 1, "cursor": { "world": [20.0, 10.0] } }]),
    ));
    assert!(report.passed, "{report:#?}");
    let expected = camera.world_to_screen(Vec2::new(20.0, 10.0));
    let (x, y) = harness
        .world()
        .resource::<InputState>()
        .cursor_position()
        .expect("the cursor step placed the cursor");
    assert!(
        (Vec2::new(x, y) - expected).length() < 1e-4,
        "a world cursor on a camera turned 0.5 rad: at ({x}, {y}), the point drawn at {expected}"
    );
}

#[test]
fn ui_false_leaves_the_frames_paint_list_empty() {
    let painted = |ui: bool| {
        let mut harness = UiHarness::new(app());
        let tree = harness.tree_mut();
        let root = tree.add_root(UiLayer::Game, LayoutStyle::column().with_padding(10.0));
        tree.button(root, "Start");
        harness.step(2);
        let report = harness
            .harness_mut()
            .run_script(&script(2, &json!([{ "frame": 1, "ui": ui }])));
        assert!(report.passed, "{report:#?}");
        assert!(harness.world().has_resource::<UiTree>(), "the tree is back");
        harness
            .harness()
            .draw()
            .expect("a frame ran")
            .ui
            .commands
            .len()
    };
    assert!(painted(true) > 0, "the menu paints with the UI on");
    assert_eq!(painted(false), 0);
}

#[test]
fn a_capture_in_the_harness_is_recorded_as_not_written() {
    let mut harness = Harness::new(app());
    let report = harness.run_script(&script(
        3,
        &json!([
            { "frame": 2, "capture": "shot.png" },
            { "frame": 1, "until": 3, "every": 2, "capture": "loop" },
        ]),
    ));
    assert!(!report.passed);
    let captures: Vec<(u32, &str, bool)> = report
        .captures
        .iter()
        .map(|c| (c.frame, c.path.as_str(), c.written))
        .collect();
    let loop_frame = |frame: &str| Path::new("loop").join(frame).display().to_string();
    let (first, last) = (loop_frame("0001.png"), loop_frame("0003.png"));
    assert_eq!(
        captures,
        [
            (1, first.as_str(), false),
            (2, "shot.png", false),
            (3, last.as_str(), false)
        ]
    );
}

#[test]
fn a_fatal_error_ends_the_report_failed_and_the_report_round_trips() {
    let script = script(3, &json!([{ "frame": 1, "probe": "frame" }]));
    let mut harness = Harness::new(app());
    let report = harness.run_script(&script);
    assert!(report.passed);
    assert_eq!(verdict(&report), "script 'harness' passed");

    // A render that fails after the script's own end still fails the run.
    let mut runner = ScriptRunner::new(script.clone(), "run.json", false);
    runner.ended = Some(Ending::Frames);
    let failed = runner.finish(
        harness.world_mut(),
        Ending::GameExit,
        Some("render failed at frame 3".to_owned()),
    );
    assert_eq!(failed.ended, Ending::Failed);
    assert!(!failed.passed);
    assert_eq!(
        verdict(&failed),
        "script 'run.json' did not pass: render failed at frame 3, 1 step unreached"
    );

    let dir = tempdir();
    let path = dir.join("out/report.json");
    write_report(&failed, &path).unwrap();
    let read: Report = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(read, failed);

    let setup = dir.join("setup.json");
    report_setup_failure(
        Path::new("run.json"),
        &setup,
        &anyhow::anyhow!("Invalid script 'run.json': steps[0].captur: unknown field"),
    );
    let read: Report = serde_json::from_str(&fs::read_to_string(&setup).unwrap()).unwrap();
    assert_eq!(
        (read.ended, read.passed, read.frames),
        (Ending::Failed, false, 0)
    );
    assert!(read.error.unwrap().contains("steps[0].captur"));

    let bad = dir.join("bad.json");
    fs::write(
        &bad,
        r#"{ "version": 1, "frames": 5, "steps": [{ "frame": 1, "captur": "a.png" }] }"#,
    )
    .unwrap();
    let err = load_script(&bad).unwrap_err().to_string();
    assert!(err.contains("steps[0].captur"), "{err}");
}

#[test]
fn the_startup_probe_reads_the_timings() {
    // Headless, no window started: null.
    let mut harness = Harness::new(app());
    let report = harness.run_script(&script(1, &json!([{ "frame": 1, "probe": "startup" }])));
    assert_eq!(probes(&report, "startup"), [(1, &Value::Null)]);

    let timings = crate::StartupTimings {
        load: 12.5,
        first_frame: Some(45.0),
        loaded: 40.0,
        ..Default::default()
    };
    let mut app = app();
    app.world_mut().insert_resource(timings);
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        1,
        &json!([
            { "frame": 1, "probe": "startup" },
            { "frame": 1, "assert": { "probe": "startup", "path": "/loaded", "op": "==", "value": 40.0 } },
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    assert_eq!(probes(&report, "startup"), [(1, &json!(timings))]);
}

/// An app whose `ui_screens` are `files` (ID, JSON).
fn screen_app(files: &[(&str, &str)]) -> App {
    let mut app = app();
    let mut registry = tungsten_core::ui::UiScreenRegistry::new();
    for (id, json) in files {
        let file = tungsten_core::ui::ScreenFile::from_json(json).expect("a screen file");
        registry.insert(*id, file);
    }
    app.world_mut().insert_resource(registry);
    app
}

#[test]
fn a_screen_step_opens_a_screen_file() {
    let pause = r#"{"version": 1, "root": {"kind": "screen", "width": 260,
        "children": [{"kind": "button", "key": "resume", "text": "Resume", "on": "pop"}]}}"#;
    let mut harness = Harness::new(screen_app(&[("pause", pause)]));
    let report = harness.run_script(&script(
        20,
        &json!([
            { "frame": 2, "screen": "pause" },
            { "frame": 20, "assert": { "probe": "states", "op": "==", "value": ["pause"] } },
        ]),
    ));
    assert!(report.passed, "{report:#?}");
}

#[test]
fn a_refused_screen_step_fails_with_its_reason() {
    let hud = r#"{"version": 1, "root": {"kind": "root", "layer": "game"}}"#;
    let mut harness = Harness::new(screen_app(&[("hud", hud)]));
    let report = harness.run_script(&script(
        3,
        &json!([
            { "frame": 2, "screen": "hud" },
            { "frame": 3, "screen": "nowhere" },
        ]),
    ));
    assert!(!report.passed);
    let failed: Vec<(u32, &str, &str)> = report
        .failed_steps
        .iter()
        .map(|f| (f.frame, f.verb.as_str(), f.error.as_str()))
        .collect();
    assert_eq!(
        failed,
        [
            (
                2,
                "screen",
                "ui screen 'hud': its root is not modal on the popup layer"
            ),
            (
                3,
                "screen",
                "no registered screen or ui_screens file is named 'nowhere'"
            ),
        ]
    );
}

#[test]
fn a_room_step_spawns_the_room_and_the_place_probe_reads_a_marker() {
    use tungsten_core::assets::{PrefabData, PrefabRegistry, Room, RoomRegistry, Tileset};
    let mut app = app();
    add_owned_probe(app.world_mut());
    let world = app.world_mut();
    register_sprite(world, "rock");
    let crate_prefab: PrefabData = serde_json::from_value(json!({ "tag": "crate" })).unwrap();
    world
        .resource_mut::<PrefabRegistry>()
        .insert("crate".into(), crate_prefab);
    let mut rooms = RoomRegistry::new();
    rooms.insert_tileset(
        "cave",
        Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "rock" }] }"#).unwrap(),
    );
    world.insert_resource(rooms);
    let room = Room::from_json(
        r#"{ "version": 1, "cell": [16, 16], "size": [10, 4], "tileset": "cave",
             "layers": [{ "name": "solid", "kind": "collision" }],
             "shapes": [{ "id": "floor", "rect": [0, 3, 10, 1], "tile": "rock", "layers": ["solid"] }],
             "objects": [{ "id": "crate_1", "prefab": "crate", "at": [2, 2] }],
             "places": [{ "id": "start", "point": [1.5, 2] }] }"#,
    )
    .unwrap();
    world.insert_room("cave", room).unwrap();
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        10,
        &json!([
            { "frame": 2, "stage": {} },
            { "frame": 2, "room": "cave" },
            { "frame": 2, "camera": { "fit": "staged" } },
            { "frame": 5, "probe": "place", "args": { "room": "cave", "id": "start" } },
            { "frame": 5, "assert": { "probe": "owned", "args": { "state": "script_stage" }, "op": "==", "value": 2 } },
            { "frame": 6, "assert": { "probe": "place", "args": { "room": "cave", "id": "start" }, "path": "/0", "op": "==", "value": 24 } }
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    assert_eq!(
        probes(&report, "place"),
        [(5, &json!([24.0, 32.0]))],
        "the marker in world pixels"
    );
    // The room spawned once, its crate named for its room.
    let world = harness.world();
    let crates = world
        .query::<&tungsten_core::Tag>()
        .filter(|tag| tag.name == "crate")
        .count();
    assert_eq!(crates, 1);
    assert!(world.resource::<RoomRegistry>().live("cave").is_some());
    // An unknown room fails its step and the run.
    let mut harness = Harness::new(crate::App::new(Config::default()).unwrap());
    let report = harness.run_script(&script(
        4,
        &json!([{ "frame": 2, "stage": {} }, { "frame": 2, "room": "cove" }]),
    ));
    assert!(!report.passed);
}

/// An app with the sprite `rock`, the prefab `crate`, the cave tileset and
/// the template `cave`: a floor, a crate and the place `start`.
fn cave_app() -> crate::App {
    use tungsten_core::assets::{PrefabData, PrefabRegistry, Room, RoomRegistry, Tileset};
    let mut app = app();
    add_owned_probe(app.world_mut());
    let world = app.world_mut();
    register_sprite(world, "rock");
    let crate_prefab: PrefabData = serde_json::from_value(json!({ "tag": "crate" })).unwrap();
    world
        .resource_mut::<PrefabRegistry>()
        .insert("crate".into(), crate_prefab);
    let mut rooms = RoomRegistry::new();
    rooms.insert_tileset(
        "cave",
        Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "rock" }] }"#).unwrap(),
    );
    world.insert_resource(rooms);
    let room = Room::from_json(
        r#"{ "version": 1, "cell": [16, 16], "size": [10, 4], "tileset": "cave",
             "layers": [{ "name": "solid", "kind": "collision" }],
             "shapes": [{ "id": "floor", "rect": [0, 3, 10, 1], "tile": "rock", "layers": ["solid"] }],
             "objects": [{ "id": "crate_1", "prefab": "crate", "at": [2, 2] }],
             "places": [{ "id": "start", "point": [1.5, 2] }] }"#,
    )
    .unwrap();
    world.insert_room("cave", room).unwrap();
    app
}

/// Two copies of `cave`, 160 px apart; failing at seed 3.
struct Pair;

impl tungsten_core::assets::RoomGenerator for Pair {
    fn version(&self) -> u32 {
        1
    }

    fn generate(&self, generation: &mut tungsten_core::assets::Generate<'_>) -> Result<(), String> {
        if generation.seed() == 3 {
            return Err("no exit fits".to_owned());
        }
        let cave = generation.template("cave")?;
        generation.add("a", cave.clone(), [0.0, 0.0])?;
        generation.add("b", cave, [160.0, 0.0])
    }
}

#[test]
fn a_generate_step_spawns_each_room_at_its_origin() {
    use tungsten_core::assets::RoomRegistry;
    let mut app = cave_app();
    app.register_generator("pair", Pair);
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        10,
        &json!([
            { "frame": 2, "stage": {} },
            { "frame": 2, "generate": { "generator": "pair", "seed": 7 } },
            { "frame": 2, "camera": { "fit": "staged" } },
            { "frame": 5, "probe": "place", "args": { "room": "pair_b", "id": "start" } },
            { "frame": 5, "assert": { "probe": "owned", "args": { "state": "script_stage" }, "op": "==", "value": 4 } },
            { "frame": 6, "generate": { "generator": "pair", "seed": 8, "prefix": "deep" } },
            { "frame": 8, "probe": "place", "args": { "room": "deep_a", "id": "start" } },
            { "frame": 8, "assert": { "probe": "owned", "args": { "state": "script_stage" }, "op": "==", "value": 8 } }
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    assert_eq!(
        probes(&report, "place"),
        [(5, &json!([184.0, 32.0])), (8, &json!([24.0, 32.0]))],
        "each room at its origin: `b` 160 px over"
    );
    let rooms = harness.world().resource::<RoomRegistry>();
    for room in ["pair_a", "pair_b", "deep_a", "deep_b"] {
        assert!(rooms.live(room).is_some(), "{room}");
        assert!(rooms.generation(room).is_some(), "{room}");
    }
}

#[test]
fn a_generate_step_that_fails_fails_the_script() {
    let mut app = cave_app();
    app.register_generator("pair", Pair);
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        6,
        &json!([
            { "frame": 2, "stage": {} },
            { "frame": 2, "generate": { "generator": "pair", "seed": 3 } },
            { "frame": 4, "generate": { "generator": "chain", "seed": 1 } }
        ]),
    ));
    assert!(!report.passed);
    let failed: Vec<(u32, &str, &str)> = report
        .failed_steps
        .iter()
        .map(|f| (f.frame, f.verb.as_str(), f.error.as_str()))
        .collect();
    assert_eq!(
        failed,
        [
            (2, "generate", "generator `pair` at seed 3: no exit fits"),
            (4, "generate", "no room generator `chain`"),
        ]
    );
    let rooms = harness
        .world()
        .resource::<tungsten_core::assets::RoomRegistry>();
    assert_eq!(
        rooms.ids().collect::<Vec<_>>(),
        ["cave"],
        "nothing registered"
    );
}

#[test]
fn a_level_step_patches_the_live_room_and_undo_restores_it() {
    use tungsten_core::assets::{
        PrefabData, PrefabRegistry, Room, RoomJournal, RoomRegistry, Tileset,
    };
    use tungsten_core::save::{SaveId, SaveState};
    let mut app = app();
    add_owned_probe(app.world_mut());
    let world = app.world_mut();
    world.add_script_probe("named_x", "A named entity's x.", |world, args| {
        let name = args["name"].as_str().ok_or("`name` names an entity")?;
        let entity = world
            .get_resource::<SaveState>()
            .and_then(|state| state.named_entity(SaveId::authored(name)))
            .filter(|&entity| world.is_alive(entity))
            .ok_or("no such entity")?;
        Ok(json!(world.get::<Transform>(entity).unwrap().position.x))
    });
    register_sprite(world, "rock");
    register_sprite(world, "plank");
    let crate_prefab: PrefabData = serde_json::from_value(json!({ "tag": "crate" })).unwrap();
    world
        .resource_mut::<PrefabRegistry>()
        .insert("crate".into(), crate_prefab);
    let mut rooms = RoomRegistry::new();
    rooms.insert_tileset(
        "cave",
        Tileset::from_json(
            r#"{ "version": 1, "tiles": [{ "sprite": "rock" }, { "sprite": "plank" }] }"#,
        )
        .unwrap(),
    );
    world.insert_resource(rooms);
    let room = Room::from_json(
        r#"{ "version": 1, "cell": [16, 16], "size": [10, 4], "tileset": "cave",
             "layers": [{ "name": "solid", "kind": "collision" }],
             "shapes": [{ "id": "floor", "rect": [0, 3, 10, 1], "tile": "rock", "layers": ["solid"] }],
             "objects": [{ "id": "crate_1", "prefab": "crate", "at": [2, 2] }] }"#,
    )
    .unwrap();
    world.insert_room("cave", room.clone()).unwrap();
    let mut harness = Harness::new(app);
    let crate_x = json!({ "name": "cave.crate_1" });
    let report = harness.run_script(&script(
        8,
        &json!([
            { "frame": 2, "stage": {} },
            { "frame": 2, "room": "cave" },
            { "frame": 3, "level": { "room": "cave", "apply": [
                { "move": { "id": "crate_1", "by": [3, 0] } },
                { "paint": { "layer": "solid", "cells": [[5, 1]], "tile": "plank" } }
            ] } },
            { "frame": 4, "probe": "named_x", "args": crate_x },
            { "frame": 4, "probe": "owned", "args": { "state": "script_stage" } },
            { "frame": 5, "level": { "room": "cave", "undo": true } },
            { "frame": 6, "probe": "named_x", "args": crate_x },
            { "frame": 7, "level": { "room": "cave", "undo": true } }
        ]),
    ));
    assert_eq!(
        probes(&report, "named_x"),
        [(4, &json!(80.0)), (6, &json!(32.0))],
        "moved by the batch, back by the undo"
    );
    assert_eq!(
        probes(&report, "owned"),
        [(4, &json!(2))],
        "the respawned crate takes the instance's state"
    );
    let failed: Vec<(u32, &str, &str)> = report
        .failed_steps
        .iter()
        .map(|f| (f.frame, f.verb.as_str(), f.error.as_str()))
        .collect();
    assert_eq!(failed, [(7, "level", "room `cave` has nothing to undo")]);
    let world = harness.world();
    assert_eq!(
        world.resource::<RoomRegistry>().room("cave"),
        Some(&room),
        "the document as it was"
    );
    let map = world.resource::<TilemapRegistry>().get("cave").unwrap();
    assert_eq!(map.tile_at(0, 5, 1), Some(-1), "the paint undone");
    let journal = world.resource::<RoomJournal>();
    assert_eq!((journal.undo_len("cave"), journal.redo_len("cave")), (0, 1));
}

#[test]
fn a_level_step_redoes_what_it_undid() {
    let mut harness = Harness::new(cave_app());
    let crate_at = json!({ "room": "cave", "id": "crate_1" });
    let report = harness.run_script(&script(
        10,
        &json!([
            { "frame": 2, "stage": {} },
            { "frame": 2, "room": "cave" },
            { "frame": 3, "level": { "room": "cave", "apply": [{ "move": { "id": "crate_1", "by": [3, 0] } }] } },
            { "frame": 4, "level": { "room": "cave", "undo": true } },
            { "frame": 5, "probe": "room", "args": crate_at, "path": "/entry/at" },
            { "frame": 6, "level": { "room": "cave", "redo": true } },
            { "frame": 7, "probe": "room", "args": crate_at, "path": "/entry/at" },
            { "frame": 7, "probe": "room", "args": { "room": "cave" }, "path": "/undo" },
            { "frame": 7, "probe": "room", "args": { "room": "cave" }, "path": "/redo" },
            { "frame": 8, "level": { "room": "cave", "redo": true } }
        ]),
    ));
    assert_eq!(
        probes(&report, "room"),
        [
            (5, &json!([2.0, 2.0])),
            (7, &json!([5.0, 2.0])),
            (7, &json!(1)),
            (7, &json!(0)),
        ],
        "back by the undo, moved again by the redo, the journal one batch deep"
    );
    let failed: Vec<(u32, &str, &str)> = report
        .failed_steps
        .iter()
        .map(|f| (f.frame, f.verb.as_str(), f.error.as_str()))
        .collect();
    assert_eq!(failed, [(8, "level", "room `cave` has nothing to redo")]);
}

#[test]
fn the_room_probe_reads_a_live_rooms_entries() {
    let mut harness = Harness::new(cave_app());
    let all = json!({ "room": "cave" });
    let report = harness.run_script(&script(
        8,
        &json!([
            { "frame": 1, "probe": "room", "args": all, "path": "/live" },
            { "frame": 2, "stage": {} },
            { "frame": 2, "room": "cave" },
            { "frame": 4, "probe": "room", "args": all },
            { "frame": 4, "probe": "room", "args": { "room": "cave", "id": "crate_1" } },
            { "frame": 4, "probe": "room", "args": { "room": "cave", "id": "start" } },
            { "frame": 4, "probe": "room", "args": { "room": "cave", "id": "floor" }, "path": "/kind" },
            { "frame": 5, "level": { "room": "cave", "apply": [
                { "place": { "objects": { "id": "crate_2", "prefab": "crate", "at": [6, 2] } } }
            ] } },
            { "frame": 6, "assert": { "probe": "room", "args": { "room": "cave", "id": "crate_2" }, "path": "/entry/world", "op": "==", "value": [96, 32] } },
            { "frame": 6, "assert": { "probe": "room", "args": { "room": "cave", "id": "crate_2" }, "path": "/entry/alive", "op": "==", "value": true } },
            { "frame": 7, "probe": "room", "args": { "room": "cave", "id": "crate_9" } },
            { "frame": 7, "assert": { "probe": "room", "args": { "room": "cave", "id": "crate_9" }, "path": "/kind", "op": "==", "value": null } },
            { "frame": 7, "assert": { "probe": "room", "args": { "room": "cave", "id": "crate_9" }, "path": "/entry/at", "op": "==", "value": [2, 2] } },
            { "frame": 7, "probe": "room", "args": { "room": "cove" } }
        ]),
    ));
    let read = probes(&report, "room");
    assert_eq!(read[0], (1, &json!(false)), "registered, not live yet");
    assert_eq!(
        read[1],
        (
            4,
            &json!({
                "room": "cave",
                "live": true,
                "origin": [0.0, 0.0],
                "cell": [16, 16],
                "size": [10, 4],
                "orientation": null,
                "tileset": "cave",
                "layers": [{ "name": "solid", "kind": "collision", "cells": 0 }],
                "shapes": [{ "id": "floor", "rect": [0, 3, 10, 1], "tile": "rock", "layers": ["solid"] }],
                "objects": [{ "id": "crate_1", "prefab": "crate", "at": [2.0, 2.0], "world": [32.0, 32.0], "alive": true }],
                "places": [{ "id": "start", "point": [1.5, 2.0] }],
                "undo": 0,
                "redo": 0,
            })
        )
    );
    assert_eq!(
        read[2],
        (
            4,
            &json!({ "kind": "object", "index": 0, "entry": {
                "id": "crate_1", "prefab": "crate", "at": [2.0, 2.0], "world": [32.0, 32.0], "alive": true
            } })
        )
    );
    assert_eq!(
        read[3],
        (
            4,
            &json!({ "kind": "place", "index": 0, "entry": { "id": "start", "point": [1.5, 2.0] } })
        )
    );
    assert_eq!(read[4], (4, &json!("shape")));
    // An ID the room lacks reads `null` under each key, with the nearest
    // ID: a script asserts an entry is gone by `/kind == null`, and a
    // misspelt ID's assert fails showing what it may have meant.
    assert_eq!(
        read[5],
        (
            7,
            &json!({ "kind": null, "index": null, "entry": null, "nearest": "crate_1" })
        )
    );
    let passed: Vec<bool> = report.asserts.iter().map(|assert| assert.passed).collect();
    assert_eq!(passed, [true, true, true, false], "{report:#?}");
    let failed: Vec<&str> = report
        .failed_steps
        .iter()
        .map(|f| f.error.as_str())
        .collect();
    assert_eq!(
        failed,
        ["probe `room`: unknown room `cove`; did you mean `cave`?"]
    );
    let misspelt = report.asserts[3].error.as_deref().unwrap_or_default();
    assert!(
        misspelt.contains("/entry/at") && misspelt.contains("\"nearest\":\"crate_1\""),
        "{misspelt}"
    );
}

// Redo 8.12: scripts through the isometric view.

/// An app under the isometric view with a 1280 x 720 window and `camera`,
/// which no controller writes.
fn isometric_app(camera: CameraState) -> App {
    let mut app = app();
    let world = app.world_mut();
    world.remove_resource::<tungsten_core::CameraController>();
    world.insert_resource(camera);
    world.insert_resource(WindowSize {
        width: 1280,
        height: 720,
    });
    world.insert_resource(Orientation::Isometric);
    app
}

/// The camera a `camera` probe read.
fn probed_camera(value: &Value) -> CameraState {
    let number = |path: &str| value.pointer(path).and_then(Value::as_f64).unwrap() as f32;
    CameraState {
        position: Vec2::new(number("/position/0"), number("/position/1")),
        zoom: number("/zoom"),
        ..CameraState::new()
    }
}

#[test]
fn isometric_a_world_cursor_lands_on_the_screen_point_of_its_ground_point() {
    let camera = CameraState {
        position: Vec2::new(-200.0, -40.0),
        zoom: 2.0,
        ..CameraState::new()
    };
    let mut harness = Harness::new(isometric_app(camera));
    let report = harness.run_script(&script(
        1,
        &json!([
            { "frame": 1, "cursor": { "world": [96.0, 32.0] } },
            { "frame": 1, "probe": "view", "args": { "at": [96.0, 32.0] } }
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    let ground = Vec2::new(96.0, 32.0);
    let expected = Orientation::Isometric.screen_at(&camera, ground);
    assert!(
        (expected - camera.world_to_screen(ground)).length() > 1.0,
        "the view moves the point: {expected}"
    );
    let (x, y) = harness
        .world()
        .resource::<InputState>()
        .cursor_position()
        .expect("the cursor step placed the cursor");
    assert!(
        (Vec2::new(x, y) - expected).length() < 1e-4,
        "a world cursor under the view: at ({x}, {y}), the ground point drawn at {expected}"
    );
    // The `view` probe names the same screen point.
    assert_eq!(
        probes(&report, "view"),
        [(
            1,
            &json!({ "orientation": "isometric", "view": [64.0, 64.0], "screen": [expected.x, expected.y] })
        )]
    );
}

#[test]
fn isometric_a_camera_centre_is_a_ground_point_drawn_at_the_windows_centre() {
    let mut harness = Harness::new(isometric_app(CameraState::new()));
    let report = harness.run_script(&script(
        4,
        &json!([
            { "frame": 1, "camera": { "center": [160.0, 32.0], "zoom": 2.0 } },
            { "frame": 2, "probe": "camera", "args": { "drawn": true } },
            { "frame": 3, "camera": { "center": [-40.0, 120.0], "view_height": 360.0 } },
            { "frame": 4, "probe": "camera", "args": { "drawn": true } }
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    let drawn = probes(&report, "camera");
    // (160, 32) draws at view (128, 96): a 640 x 360 view about it.
    assert_eq!(
        drawn[0],
        (
            2,
            &json!({ "position": [-192.0, -84.0], "zoom": 2.0, "rotation": 0.0 })
        )
    );
    for ((_, value), ground) in drawn
        .iter()
        .zip([Vec2::new(160.0, 32.0), Vec2::new(-40.0, 120.0)])
    {
        let camera = probed_camera(value);
        assert_eq!(camera.zoom, 2.0, "720 px over a view 360 tall");
        let screen = Orientation::Isometric.screen_at(&camera, ground);
        assert!(
            (screen - Vec2::new(640.0, 360.0)).length() < 1e-3,
            "{ground} draws at {screen}"
        );
    }
}

#[test]
fn isometric_a_staged_rooms_fit_covers_its_diamond() {
    use tungsten_core::assets::{Room, RoomRegistry, Tileset};
    let mut app = isometric_app(CameraState::new());
    let world = app.world_mut();
    // The room, not the app, sets the view.
    world.remove_resource::<Orientation>();
    register_sprite(world, "rock");
    let mut rooms = RoomRegistry::new();
    rooms.insert_tileset(
        "crypt",
        Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "rock" }] }"#).unwrap(),
    );
    world.insert_resource(rooms);
    // 30 x 10 cells of 32 px: the ground 960 x 320, drawn as a diamond
    // whose view rect is (-320, 0) to (960, 640).
    let room = Room::from_json(
        r#"{ "version": 1, "cell": [32, 32], "size": [30, 10], "orientation": "isometric",
             "tileset": "crypt", "layers": [{ "name": "floor" }],
             "shapes": [{ "id": "floor", "rect": [0, 0, 30, 10], "tile": "rock", "layers": ["floor"] }] }"#,
    )
    .unwrap();
    world.insert_room("crypt", room).unwrap();
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        4,
        &json!([
            { "frame": 2, "stage": {} },
            { "frame": 2, "room": "crypt" },
            { "frame": 2, "camera": { "fit": "staged" } },
            { "frame": 4, "probe": "camera", "args": { "drawn": true } },
            { "frame": 4, "probe": "view" },
            { "frame": 4, "probe": "room", "args": { "room": "crypt" }, "path": "/orientation" }
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    assert_eq!(
        probes(&report, "view"),
        [(4, &json!({ "orientation": "isometric" }))],
        "the staged room set the view"
    );
    assert_eq!(probes(&report, "room"), [(4, &json!("isometric"))]);
    let camera = probed_camera(probes(&report, "camera")[0].1);
    // The view rect's 1280 x 640 at 0.9 of the window's fit, centred.
    assert!((camera.zoom - 0.9).abs() < 1e-5, "{}", camera.zoom);
    let centre = camera.position + Vec2::new(640.0, 360.0) / camera.zoom;
    assert!(
        (centre - Vec2::new(320.0, 320.0)).length() < 1e-3,
        "{centre}"
    );
    let (min, max) = camera.visible_world_aabb(1280.0, 720.0);
    for corner in [
        Vec2::ZERO,
        Vec2::new(960.0, 0.0),
        Vec2::new(0.0, 320.0),
        Vec2::new(960.0, 320.0),
    ] {
        let at = Orientation::Isometric.to_view(corner);
        assert!(
            at.cmpge(min).all() && at.cmple(max).all(),
            "the corner {corner} draws at {at}, outside the view {min}..{max}"
        );
    }
}

#[test]
fn isometric_a_staged_rooms_fit_holds_its_tallest_tile() {
    use tungsten_core::assets::{Room, RoomRegistry, Tileset};
    let mut app = isometric_app(CameraState::new());
    let world = app.world_mut();
    world.resource_mut::<AssetRegistry>().register_sprite(
        "wall".to_string(),
        FilterMode::Nearest,
        64,
        160,
        PathBuf::from("__test__/wall.png"),
        TextureHandle(0),
        UvRect::FULL,
        None,
        None,
        None,
    );
    let mut rooms = RoomRegistry::new();
    rooms.insert_tileset(
        "crypt",
        Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "wall" }] }"#).unwrap(),
    );
    world.insert_resource(rooms);
    // A wall on cell (0, 0) stands from its bottom vertex, view y 32, to
    // 32 - 160 = -128: 128 above the diamond's top, past the -80 a fit of
    // the 30 x 10 diamond alone reaches.
    let room = Room::from_json(
        r#"{ "version": 1, "cell": [32, 32], "size": [30, 10], "orientation": "isometric",
             "tileset": "crypt", "layers": [{ "name": "walls", "z": 0 }],
             "shapes": [{ "id": "wall", "rect": [0, 0, 1, 1], "tile": "wall", "layers": ["walls"] }] }"#,
    )
    .unwrap();
    world.insert_room("crypt", room).unwrap();
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        4,
        &json!([
            { "frame": 2, "stage": {} },
            { "frame": 2, "room": "crypt" },
            { "frame": 2, "camera": { "fit": "staged" } },
            { "frame": 4, "probe": "camera", "args": { "drawn": true } }
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    let camera = probed_camera(probes(&report, "camera")[0].1);
    let (min, _) = camera.visible_world_aabb(1280.0, 720.0);
    assert!(
        min.y <= -128.0,
        "the wall's top at -128 is above the view's {min}"
    );
}

/// Whether `lines` hold a cross on the ground at `ground`: one line along
/// each ground axis, through the view, centred on its view point.
fn has_cross(lines: &[tungsten_render::DebugLineInstance], ground: Vec2) -> bool {
    const ISO: Orientation = Orientation::Isometric;
    let centre = ISO.to_view(ground);
    let along = |axis: Vec2| {
        let axis = ISO.to_view(axis).normalize();
        lines.iter().any(|line| {
            let (a, b) = (Vec2::from(line.a), Vec2::from(line.b));
            ((a + b) * 0.5 - centre).length() < 1e-3
                && (b - a).length() > 1.0
                && (b - a).normalize().perp_dot(axis).abs() < 1e-4
        })
    };
    along(Vec2::X) && along(Vec2::Y)
}

#[test]
fn isometric_the_view_overlay_marks_a_parallax_sprite_where_it_draws_and_no_unresolved_tile() {
    use tungsten_core::assets::tilemap::LayerDraw;
    use tungsten_core::assets::{LayerKind, TilemapData, TilemapLayer};
    let camera = CameraState {
        position: Vec2::new(-640.0, -360.0),
        ..CameraState::new()
    };
    let mut app = isometric_app(camera);
    let world = app.world_mut();
    register_sprite(world, "rock");
    let rock = world.resource::<AssetRegistry>().sprite_id("rock").unwrap();
    // Ground (340, 20) is view (320, 180); a scroll factor of 0.5 under the
    // camera at (-640, -360) draws it at view (0, 0), ground (0, 0).
    let at = Vec2::new(340.0, 20.0);
    world.spawn_with((
        Transform::from_position(at),
        Sprite::new(rock),
        Visibility::default(),
        tungsten_core::ParallaxLayer::new(Vec2::splat(0.5)),
    ));
    // A standing tile whose sprite no registry holds: the extract draws
    // nothing there, so the overlay marks nothing.
    let mut map = TilemapData::new(32, 32, 3, 3);
    map.tileset = vec!["missing".to_owned()];
    map.layers = vec![TilemapLayer {
        name: "walls".to_owned(),
        kind: LayerKind::Render,
        tiles: vec![0; 9],
    }];
    map.set_layer_draw(
        0,
        LayerDraw {
            z: Some(10),
            ..LayerDraw::DEFAULT
        },
    );
    world
        .resource_mut::<TilemapRegistry>()
        .insert("vault".to_owned(), map);
    world.spawn_with((tungsten_core::TilemapInstance::new("vault", Vec2::ZERO),));
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        1,
        &json!([{ "frame": 1, "overlay": { "view": true } }]),
    ));
    assert!(report.passed, "{report:#?}");
    let draw = harness.draw().expect("a frame drew");
    assert!(
        has_cross(&draw.debug_lines, Vec2::ZERO),
        "{:?}",
        draw.debug_lines
    );
    assert_eq!(
        draw.debug_lines.len(),
        2,
        "one cross: {:?}",
        draw.debug_lines
    );
}

#[test]
fn isometric_the_view_overlay_marks_a_sprite_and_a_standing_tile_with_their_z() {
    use tungsten_core::assets::tilemap::LayerDraw;
    use tungsten_core::assets::{LayerKind, TilemapData, TilemapLayer};
    // The origin at the window's centre.
    let camera = CameraState {
        position: Vec2::new(-640.0, -360.0),
        ..CameraState::new()
    };
    let mut app = isometric_app(camera);
    let world = app.world_mut();
    register_sprite(world, "rock");
    let rock = world.resource::<AssetRegistry>().sprite_id("rock").unwrap();
    let mut sprite = Sprite::new(rock);
    sprite.z_order = 7;
    world.spawn_with((
        Transform::from_position(Vec2::new(64.0, 32.0)),
        sprite,
        Visibility::default(),
    ));
    // A 3 x 3 map of 32 px cells, one tile at (1, 2) in a layer standing at
    // z 10: its foot (48, 80) draws 64 down, so it sorts at 74.
    let mut tiles = vec![-1; 9];
    tiles[2 * 3 + 1] = 0;
    let mut map = TilemapData::new(32, 32, 3, 3);
    map.tileset = vec!["rock".to_owned()];
    map.layers = vec![TilemapLayer {
        name: "walls".to_owned(),
        kind: LayerKind::Render,
        tiles,
    }];
    map.set_layer_draw(
        0,
        LayerDraw {
            z: Some(10),
            ..LayerDraw::DEFAULT
        },
    );
    world
        .resource_mut::<TilemapRegistry>()
        .insert("vault".to_owned(), map);
    world.spawn_with((tungsten_core::TilemapInstance::new("vault", Vec2::ZERO),));
    let mut harness = Harness::new(app);
    harness.step(1);
    let draw = harness.draw().expect("a frame drew");
    assert!(
        draw.debug_lines.is_empty() && draw.world_labels.is_empty(),
        "off by default"
    );

    let report = harness.run_script(&script(
        1,
        &json!([{ "frame": 1, "overlay": { "view": true } }]),
    ));
    assert!(report.passed, "{report:#?}");
    assert!(harness.world().resource::<ViewOverlay>().enabled);
    let draw = harness.draw().expect("a frame drew");
    let (sprite_at, foot) = (Vec2::new(64.0, 32.0), Vec2::new(48.0, 80.0));
    assert!(
        has_cross(&draw.debug_lines, sprite_at),
        "{:?}",
        draw.debug_lines
    );
    assert!(has_cross(&draw.debug_lines, foot), "{:?}", draw.debug_lines);
    assert_eq!(draw.debug_lines.len(), 4, "two crosses, two lines each");
    // Each label names the z over its point.
    let labels: Vec<(&str, [f32; 2])> = draw
        .world_labels
        .iter()
        .map(|label| (label.content.as_str(), label.position))
        .collect();
    assert_eq!(labels.len(), 2, "{labels:?}");
    for (text, ground) in [("7", sprite_at), ("74", foot)] {
        let screen = Orientation::Isometric.screen_at(&camera, ground);
        assert!(
            labels.iter().any(|&(content, [x, y])| content == text
                && (x - screen.x).abs() < 1e-3
                && y < screen.y),
            "`{text}` over {screen}: {labels:?}"
        );
    }

    // An orthogonal frame draws nothing of it, on or not.
    harness.world_mut().remove_resource::<Orientation>();
    harness.step(1);
    let draw = harness.draw().expect("a frame drew");
    assert!(draw.debug_lines.is_empty() && draw.world_labels.is_empty());
}

// Redo 8.13: floors through the script and the view overlay.

/// Physics layers `world` and `world_N` for each level `N`, and a `Floors`
/// table of those levels over the base `world`, `storey` apart, hiding the
/// floors above the focus's.
fn floors_table(world: &mut World, storey: f32, levels: &[i8]) {
    use tungsten_core::{Above, Floors, PhysicsLayers};
    let names: Vec<String> = levels
        .iter()
        .map(|floor| format!("world_{floor}"))
        .collect();
    let physics = PhysicsLayers::new(
        std::iter::once(("world".to_owned(), 0)).chain(names.iter().cloned().zip(1..)),
    );
    let copies: Vec<[&str; 1]> = names.iter().map(|name| [name.as_str()]).collect();
    let levels: Vec<(i8, &[&str])> = (levels.iter().copied())
        .zip(copies.iter().map(|copy| &copy[..]))
        .collect();
    let table = Floors::new(storey, Above::Hide, &["world"], &levels, &physics).expect("a table");
    world.insert_resource(physics);
    world.insert_resource(table);
}

/// Where the cursor stands after `harness` ran a script.
fn cursor_at(harness: &Harness) -> Vec2 {
    let (x, y) = harness
        .world()
        .resource::<InputState>()
        .cursor_position()
        .expect("the cursor step placed the cursor");
    Vec2::new(x, y)
}

#[test]
fn floors_probe_a_world_cursor_on_floor_1_lands_where_the_floor_draws_it() {
    let camera = CameraState {
        position: Vec2::new(-200.0, -40.0),
        zoom: 2.0,
        ..CameraState::new()
    };
    let steps = json!([
        { "frame": 1, "cursor": { "world": [96.0, 32.0], "floor": 1 } },
        { "frame": 1, "probe": "floors" }
    ]);
    let mut app = isometric_app(camera);
    floors_table(app.world_mut(), 32.0, &[1]);
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(1, &steps));
    assert!(report.passed, "{report:#?}");
    // Ground (96, 32) draws at view (64, 64), and on floor 1 a storey of 32
    // up the screen.
    let ground = Vec2::new(96.0, 32.0);
    let lifted =
        camera.world_to_screen(Orientation::Isometric.to_view(ground) - Vec2::new(0.0, 32.0));
    assert_eq!(lifted, Vec2::new(528.0, 144.0));
    let at = cursor_at(&harness);
    assert!(
        (at - lifted).length() < 1e-4,
        "a cursor on floor 1 at {at}, the floor drawing its point at {lifted}"
    );
    // The `floors` probe reads the table; no focus, so no floor shown.
    assert_eq!(
        probes(&report, "floors"),
        [(
            1,
            &json!({
                "base": ["world"],
                "levels": [{ "floor": 1, "layers": ["world_1"] }],
                "storey": 32.0,
                "above": "hide",
                "focus": null
            })
        )]
    );
    // Without a table the floor lifts nothing: the ground point's own.
    let mut harness = Harness::new(isometric_app(camera));
    let report = harness.run_script(&script(1, &steps));
    assert!(report.passed, "{report:#?}");
    let ground_point = Orientation::Isometric.screen_at(&camera, ground);
    assert!(
        (cursor_at(&harness) - ground_point).length() < 1e-4,
        "{ground_point}"
    );
    assert_eq!(probes(&report, "floors"), [(1, &json!({ "levels": [] }))]);
}

/// A staged fit of a 30 x 10 isometric crypt of 32 px cells, whose
/// diamond's view rect is (-320, 0) to (960, 640), with `floors` and its
/// own `layers` beside a ground layer, under a World table of floors 1 and
/// 2 when `table`: the report and the drawn camera.
fn staged_crypt(floors: &Value, layers: &Value, table: bool) -> (Report, CameraState) {
    use tungsten_core::PhysicsLayers;
    use tungsten_core::assets::{Room, RoomRegistry, Tileset};
    let mut app = isometric_app(CameraState::new());
    let world = app.world_mut();
    world.remove_resource::<Orientation>();
    register_sprite(world, "rock");
    if table {
        floors_table(world, 64.0, &[1, 2]);
    } else {
        world.insert_resource(PhysicsLayers::new(
            [("world", 0), ("world_1", 1), ("world_2", 2)]
                .map(|(name, layer)| (name.to_owned(), layer)),
        ));
    }
    let mut rooms = RoomRegistry::new();
    rooms.insert_tileset(
        "crypt",
        Tileset::from_json(r#"{ "version": 1, "tiles": [{ "sprite": "rock" }] }"#).unwrap(),
    );
    world.insert_resource(rooms);
    let mut room = json!({
        "version": 1, "cell": [32, 32], "size": [30, 10], "orientation": "isometric",
        "tileset": "crypt",
        "layers": [{ "name": "floor" }],
        "shapes": [{ "id": "floor", "rect": [0, 0, 30, 10], "tile": "rock", "layers": ["floor"] }]
    });
    if !floors.is_null() {
        room["floors"] = floors.clone();
    }
    for layer in layers.as_array().into_iter().flatten() {
        room["layers"].as_array_mut().unwrap().push(layer.clone());
    }
    let room = Room::from_json(&room.to_string()).unwrap();
    world.insert_room("crypt", room).unwrap();
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        4,
        &json!([
            { "frame": 2, "stage": {} },
            { "frame": 2, "room": "crypt" },
            { "frame": 2, "camera": { "fit": "staged" } },
            { "frame": 4, "probe": "camera", "args": { "drawn": true } },
            { "frame": 4, "probe": "floors" },
            { "frame": 4, "probe": "room", "args": { "room": "crypt" } }
        ]),
    ));
    assert!(report.passed, "{report:#?}");
    let camera = probed_camera(probes(&report, "camera")[0].1);
    (report, camera)
}

/// Whether `camera`'s 1280 x 720 view holds each ground corner of the crypt
/// drawn `lift` up the screen.
fn holds_lifted(camera: &CameraState, corners: &[(Vec2, f32)]) {
    let (min, max) = camera.visible_world_aabb(1280.0, 720.0);
    for &(corner, lift) in corners {
        let at = Orientation::Isometric.to_view(corner) - Vec2::new(0.0, lift);
        assert!(
            at.cmpge(min).all() && at.cmple(max).all(),
            "the corner {corner} lifted {lift} draws at {at}, outside the view {min}..{max}"
        );
    }
}

#[test]
fn floors_probe_a_staged_rooms_fit_holds_its_highest_floor() {
    // Floors 0 to 2 a storey of twice the 32 px cell apart: floor 2 draws
    // 128 up the screen, so the rect grows to (-320, -128).
    let floors = json!({ "base": ["world"], "levels": [
        { "floor": 1, "layers": ["world_1"] },
        { "floor": 2, "layers": ["world_2"] }
    ] });
    let (report, camera) = staged_crypt(&floors, &Value::Null, false);
    assert_eq!(probes(&report, "room")[0].1["floors"]["storey"], 64.0);
    assert_eq!(
        probes(&report, "floors")[0].1["levels"],
        json!([
            { "floor": 1, "layers": ["world_1"] },
            { "floor": 2, "layers": ["world_2"] }
        ]),
        "the staged room set the table"
    );
    // The rect's 1280 x 768 at 0.9 of the window's fit, 0.9 x 720 / 768,
    // centred.
    assert!((camera.zoom - 0.84375).abs() < 1e-5, "{}", camera.zoom);
    let centre = camera.position + Vec2::new(640.0, 360.0) / camera.zoom;
    assert!(
        (centre - Vec2::new(320.0, 256.0)).length() < 1e-3,
        "{centre}"
    );
    holds_lifted(
        &camera,
        &[
            (Vec2::ZERO, 128.0),
            (Vec2::new(960.0, 0.0), 128.0),
            (Vec2::new(0.0, 320.0), 128.0),
            (Vec2::new(960.0, 320.0), 0.0),
        ],
    );

    // A roof's render layer on floor 3, above the top level, draws 192 up:
    // the rect's 1280 x 832, its centre (320, 224).
    let roof = json!([{ "name": "roof", "floor": 3 }]);
    let (_, camera) = staged_crypt(&floors, &roof, false);
    assert!(
        (camera.zoom - 0.9 * 720.0 / 832.0).abs() < 1e-5,
        "{}",
        camera.zoom
    );
    let centre = camera.position + Vec2::new(640.0, 360.0) / camera.zoom;
    assert!(
        (centre - Vec2::new(320.0, 224.0)).length() < 1e-3,
        "{centre}"
    );
    holds_lifted(
        &camera,
        &[(Vec2::ZERO, 192.0), (Vec2::new(960.0, 0.0), 192.0)],
    );

    // A flat room staged under a table the World kept from another: its
    // fit is the diamond's alone, 0.9 about (320, 320).
    let (report, camera) = staged_crypt(&Value::Null, &Value::Null, true);
    assert!(probes(&report, "room")[0].1.get("floors").is_none());
    assert_eq!(
        probes(&report, "floors")[0].1["storey"],
        64.0,
        "the World kept its table"
    );
    assert!((camera.zoom - 0.9).abs() < 1e-5, "{}", camera.zoom);
    let centre = camera.position + Vec2::new(640.0, 360.0) / camera.zoom;
    assert!(
        (centre - Vec2::new(320.0, 320.0)).length() < 1e-3,
        "{centre}"
    );
}

#[test]
fn floor_marks_the_view_overlay_lifts_and_labels_each_mark_by_its_floor() {
    use tungsten_core::assets::tilemap::LayerDraw;
    use tungsten_core::assets::{LayerKind, TilemapData, TilemapLayer};
    use tungsten_core::{Floor, ViewFocus};
    const ISO: Orientation = Orientation::Isometric;
    // The origin at the window's centre.
    let camera = CameraState {
        position: Vec2::new(-640.0, -360.0),
        ..CameraState::new()
    };
    let mut app = isometric_app(camera);
    let world = app.world_mut();
    floors_table(world, 32.0, &[1]);
    register_sprite(world, "rock");
    let rock = world.resource::<AssetRegistry>().sprite_id("rock").unwrap();
    // A sprite of z 7 on floor 1 and one of z 3 with no `Floor`, on 0.
    for (at, z, floor) in [
        (Vec2::new(64.0, 32.0), 7, Some(1)),
        (Vec2::new(-64.0, 32.0), 3, None),
    ] {
        let mut sprite = Sprite::new(rock);
        sprite.z_order = z;
        let entity =
            world.spawn_with((Transform::from_position(at), sprite, Visibility::default()));
        if let Some(floor) = floor {
            world.insert(entity, Floor(floor));
        }
    }
    // The z test's tile at (1, 2) in a layer standing at z 10, on floor 1:
    // its foot (48, 80) sorts at 74 in its floor's band.
    let mut tiles = vec![-1; 9];
    tiles[2 * 3 + 1] = 0;
    let mut map = TilemapData::new(32, 32, 3, 3);
    map.tileset = vec!["rock".to_owned()];
    map.layers = vec![TilemapLayer {
        name: "walls".to_owned(),
        kind: LayerKind::Render,
        tiles,
    }];
    map.set_layer_draw(
        0,
        LayerDraw {
            z: Some(10),
            floor: 1,
            ..LayerDraw::DEFAULT
        },
    );
    world
        .resource_mut::<TilemapRegistry>()
        .insert("vault".to_owned(), map);
    world.spawn_with((tungsten_core::TilemapInstance::new("vault", Vec2::ZERO),));
    let mut harness = Harness::new(app);
    let report = harness.run_script(&script(
        1,
        &json!([{ "frame": 1, "overlay": { "view": true } }]),
    ));
    assert!(report.passed, "{report:#?}");
    // Floor 1 draws a storey of 32 up the screen: its marks stand on the
    // ground points drawn there.
    let lifted = |ground: Vec2| ISO.to_ground(ISO.to_view(ground) - Vec2::new(0.0, 32.0));
    let (upstairs, downstairs, foot) = (
        lifted(Vec2::new(64.0, 32.0)),
        Vec2::new(-64.0, 32.0),
        lifted(Vec2::new(48.0, 80.0)),
    );
    assert_eq!(
        (upstairs, foot),
        (Vec2::new(32.0, 0.0), Vec2::new(16.0, 48.0))
    );
    let draw = harness.draw().expect("a frame drew");
    for ground in [upstairs, downstairs, foot] {
        assert!(
            has_cross(&draw.debug_lines, ground),
            "{ground}: {:?}",
            draw.debug_lines
        );
    }
    assert_eq!(draw.debug_lines.len(), 6, "three crosses, two lines each");
    // Each label names the z and the floor over its point.
    let labels: Vec<(&str, [f32; 2])> = draw
        .world_labels
        .iter()
        .map(|label| (label.content.as_str(), label.position))
        .collect();
    assert_eq!(labels.len(), 3, "{labels:?}");
    for (text, ground) in [("7 f1", upstairs), ("3 f0", downstairs), ("74 f1", foot)] {
        let screen = ISO.screen_at(&camera, ground);
        assert!(
            labels.iter().any(|&(content, [x, y])| content == text
                && (x - screen.x).abs() < 1e-3
                && y < screen.y),
            "`{text}` over {screen}: {labels:?}"
        );
    }

    // A focus on floor 0 under `hide`: floor 1's marks go with what they
    // mark.
    harness
        .world_mut()
        .spawn_with((Transform::from_position(Vec2::ZERO), ViewFocus::default()));
    harness.step(1);
    let draw = harness.draw().expect("a frame drew");
    assert!(
        has_cross(&draw.debug_lines, downstairs),
        "{:?}",
        draw.debug_lines
    );
    assert_eq!(draw.debug_lines.len(), 2, "one cross");
    let labels: Vec<&str> = (draw.world_labels.iter())
        .map(|label| label.content.as_str())
        .collect();
    assert_eq!(labels, ["3 f0"]);
}
