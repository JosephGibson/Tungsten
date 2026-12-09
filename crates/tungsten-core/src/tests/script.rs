use std::panic::{AssertUnwindSafe, catch_unwind};

use glam::Vec2;
use serde::Deserialize;
use serde_json::json;

use super::*;
use crate::component_registry::SpawnContext;

fn parse(steps: &Value) -> Result<Script, ScriptError> {
    Script::parse(&json!({ "version": 1, "frames": 90, "steps": steps }).to_string())
}

fn assert_of(op: &str, value: &Value) -> Assert {
    serde_json::from_value(json!({ "probe": "p", "op": op, "value": value })).unwrap()
}

fn panic_message(f: impl FnOnce()) -> String {
    let payload = catch_unwind(AssertUnwindSafe(f)).expect_err("must panic");
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
        .unwrap_or_default()
}

#[test]
fn an_unknown_key_fails_naming_its_path() {
    let err = parse(&json!([
        { "frame": 1, "press": "jump" },
        { "frame": 2, "release": "jump" },
        { "frame": 3, "captur": "a.png" },
    ]))
    .unwrap_err();
    assert_eq!(err.field, "steps[2].captur");
    assert!(
        err.to_string()
            .starts_with("steps[2].captur: unknown field `captur`")
    );

    let err = Script::parse(r#"{ "version": 1, "frames": 9, "frame": 3 }"#).unwrap_err();
    assert_eq!(err.field, "frame");

    let err =
        parse(&json!([{ "frame": 1, "sheet": { "items": ["a"], "colums": 2 } }])).unwrap_err();
    assert_eq!(err.field, "steps[0].sheet.colums");
}

#[test]
fn only_version_one_parses() {
    let err =
        Script::parse(r#"{ "version": 2, "frames": 9, "steps": [{ "frame": 1, "new_verb": 1 }] }"#)
            .unwrap_err();
    assert_eq!(err.field, "version");
    assert_eq!(
        err.to_string(),
        "version: version 2 is not supported; this engine reads version 1"
    );
    let err = Script::parse(r#"{ "frames": 9 }"#).unwrap_err();
    assert_eq!(err.field, "version");
    let err = Script::parse("{ not json").unwrap_err();
    assert_eq!(err.field, "");
    assert!(err.message.starts_with("not JSON"));
}

#[test]
fn until_and_every_expand_in_frame_then_file_order() {
    let script = parse(&json!([
        { "frame": 5, "until": 25, "every": 10, "capture": "loop" },
        { "frame": 10, "press": "jump" },
        { "frame": 2, "until": 4, "probe": "frame" },
        { "frame": 15, "release": "jump" },
    ]))
    .unwrap();
    let schedule: Vec<(u32, usize)> = script
        .schedule()
        .iter()
        .map(|at| (at.frame, at.step))
        .collect();
    assert_eq!(
        schedule,
        [
            (2, 2),
            (3, 2),
            (4, 2),
            (5, 0),
            (10, 1),
            (15, 0),
            (15, 3),
            (25, 0)
        ]
    );
    assert_eq!(
        script.steps[0].capture_path(15),
        Some(PathBuf::from("loop").join("0015.png"))
    );
    assert_eq!(script.steps[1].capture_path(10), None);
}

#[test]
fn frames_and_repeats_are_checked() {
    let cases = [
        (
            json!([{ "frame": 0, "press": "a" }]),
            "steps[0]",
            "counts from 1",
        ),
        (
            json!([{ "frame": 91, "press": "a" }]),
            "steps[0].frame",
            "after the last frame",
        ),
        (
            json!([{ "frame": 80, "until": 95, "press": "a" }]),
            "steps[0].until",
            "after the last frame",
        ),
        (
            json!([{ "frame": 9, "until": 3, "press": "a" }]),
            "steps[0]",
            "before `frame`",
        ),
        (
            json!([{ "frame": 1, "every": 3, "press": "a" }]),
            "steps[0]",
            "needs `until`",
        ),
        (
            json!([{ "frame": 1, "until": 5, "every": 0, "press": "a" }]),
            "steps[0]",
            "at least 1",
        ),
        (
            json!([{ "frame": 1, "until": 5, "exit": {} }]),
            "steps[0]",
            "does not repeat",
        ),
        (json!([{ "frame": 1 }]), "steps[0]", "needs a verb"),
        (
            json!([{ "frame": 1, "press": "a", "capture": "x.png" }]),
            "steps[0]",
            "one verb",
        ),
        (
            json!([{ "frame": 1, "press": "a", "args": 1 }]),
            "steps[0]",
            "`args` goes with",
        ),
        (
            json!([{ "frame": 1, "action": "go", "path": "/x" }]),
            "steps[0]",
            "`path` goes with",
        ),
        (
            json!([{ "frame": 1, "capture": "shot" }]),
            "steps[0]",
            "writes a .png",
        ),
        (
            json!([{ "frame": 1, "until": 9, "capture": "a.png" }]),
            "steps[0]",
            "names a folder",
        ),
        (
            json!([{ "frame": 1, "probe": "Bad" }]),
            "steps[0]",
            "must match",
        ),
        (
            json!([{ "frame": 1, "probe": "p", "path": "x" }]),
            "steps[0]",
            "JSON pointer",
        ),
        (
            json!([{ "frame": 1, "overlay": {} }]),
            "steps[0]",
            "`physics`, `kit`",
        ),
        (
            json!([{ "frame": 1, "sheet": { "items": [] } }]),
            "steps[0]",
            "at least one item",
        ),
        (
            json!([{ "frame": 1, "sheet": { "items": ["x:y"] } }]),
            "steps[0].sheet.items[0]",
            "not one of",
        ),
        (
            json!([{ "frame": 1, "camera": { "center": [0, 0] } }]),
            "steps[0].camera",
            "give `center`",
        ),
        (
            json!([{ "frame": 1, "camera": { "center": [0, 0], "zoom": 0 } }]),
            "steps[0].camera",
            "above 0",
        ),
        (
            json!([{ "frame": 1, "cursor": { "screen": [0, 0] } }]),
            "steps[0].cursor",
            "expected [x, y]",
        ),
        (
            json!([{ "frame": 1, "assert": { "probe": "p", "op": "==", "value": 1, "tolerance": 1 } }]),
            "steps[0]",
            "goes with `~=`",
        ),
    ];
    for (steps, field, message) in cases {
        let err = parse(&steps).unwrap_err();
        assert_eq!(err.field, field, "{steps}: {err}");
        assert!(err.message.contains(message), "{steps}: {err}");
    }
    let err = Script::parse(r#"{ "version": 1, "frames": 0 }"#).unwrap_err();
    assert_eq!(err.field, "frames");
    let err =
        Script::parse(r#"{ "version": 1, "frames": 9, "resolution": [0, 720] }"#).unwrap_err();
    assert_eq!(err.field, "resolution");
}

#[test]
fn every_verb_parses_and_round_trips() {
    let steps = json!([
        { "frame": 1, "press": "jump" },
        { "frame": 1, "release": "jump" },
        { "frame": 1, "cursor": [10.0, 20.0] },
        { "frame": 1, "cursor": { "world": [1.5, 2.5] } },
        { "frame": 1, "action": "start_run", "args": { "difficulty": "hard" } },
        { "frame": 1, "action": "pause" },
        { "frame": 1, "spawn": { "prefab": "goblin", "at": [4.0, 8.0] } },
        { "frame": 1, "scene": "assets/scenes/test.json" },
        { "frame": 1, "stage": {} },
        { "frame": 1, "stage": { "ambient": [0.5, 0.5, 0.5] } },
        { "frame": 1, "sheet": { "items": ["goblin", "sprite:icon", "animation:wisp", "particles:spark"], "columns": 2, "cell": [32.0, 48.0], "labels": false } },
        { "frame": 1, "camera": { "center": [1.0, 2.0], "zoom": 2.0 } },
        { "frame": 1, "camera": { "center": [1.0, 2.0], "view_height": 288.0 } },
        { "frame": 1, "camera": { "fit": "staged" } },
        { "frame": 2, "camera": null },
        { "frame": 1, "overlay": { "physics": true } },
        { "frame": 1, "ui": false },
        { "frame": 1, "capture": "a.png" },
        { "frame": 1, "until": 9, "every": 2, "capture": "loop" },
        { "frame": 1, "probe": "player", "args": { "id": 1 }, "path": "/position" },
        { "frame": 1, "assert": { "probe": "player", "path": "/position", "op": "~=", "value": [1.0, 2.0], "tolerance": 0.5 } },
        { "frame": 3, "exit": {} },
    ]);
    let script = parse(&steps).unwrap();
    let verbs: Vec<&str> = script.steps.iter().map(|step| step.verb.name()).collect();
    assert_eq!(
        verbs,
        [
            "press", "release", "cursor", "cursor", "action", "action", "spawn", "scene", "stage",
            "stage", "sheet", "camera", "camera", "camera", "camera", "overlay", "ui", "capture",
            "capture", "probe", "assert", "exit"
        ]
    );
    assert_eq!(
        script.steps[3].verb,
        Verb::Cursor(Cursor::World([1.5, 2.5]))
    );
    assert_eq!(
        script.steps[5].verb,
        Verb::Action(ActionStep {
            name: "pause".to_owned(),
            args: Value::Null
        })
    );
    let Verb::Sheet(sheet) = &script.steps[10].verb else {
        panic!("a sheet");
    };
    let kinds: Vec<SheetKind> = sheet.items.iter().map(|item| item.kind).collect();
    assert_eq!(
        kinds,
        [
            SheetKind::Prefab,
            SheetKind::Sprite,
            SheetKind::Animation,
            SheetKind::Particles
        ]
    );
    assert_eq!(sheet.items[1].id, "icon");
    assert!(!sheet.labels);
    assert_eq!(
        script.steps[12].verb,
        Verb::Camera(Some(CameraView::ViewHeight {
            center: [1.0, 2.0],
            view_height: 288.0
        }))
    );
    assert_eq!(script.steps[14].verb, Verb::Camera(None));

    let written = serde_json::to_string(&script).unwrap();
    assert_eq!(Script::parse(&written).unwrap(), script);
    // `null` stays a camera step; an absent key stays absent.
    assert!(written.contains(r#""camera":null"#));
    assert!(!written.contains(r#""every":1"#));
}

#[test]
fn each_op_holds_on_numbers() {
    let cases = [
        ("==", 2, true),
        ("==", 3, false),
        ("!=", 3, true),
        ("!=", 2, false),
        ("<", 3, true),
        ("<", 2, false),
        ("<=", 2, true),
        ("<=", 1, false),
        (">", 1, true),
        (">", 2, false),
        (">=", 2, true),
        (">=", 3, false),
    ];
    for (op, value, holds) in cases {
        assert_eq!(
            assert_of(op, &json!(value)).check(&json!(2)),
            Ok(holds),
            "2 {op} {value}"
        );
    }
    // Numbers compare by value, whatever their JSON form.
    assert_eq!(assert_of("==", &json!(2.0)).check(&json!(2)), Ok(true));
}

#[test]
fn asserts_compare_large_integers_exactly() {
    // Past 2^53 two distinct integers are one `f64`.
    let low = json!(9_007_199_254_740_992_u64);
    let high = json!(9_007_199_254_740_993_u64);
    let top = json!(u64::MAX);
    let below_top = json!(u64::MAX - 1);
    let cases = [
        ("==", &high, &low, false),
        ("!=", &high, &low, true),
        ("<", &low, &high, true),
        ("<=", &high, &low, false),
        (">", &high, &low, true),
        (">=", &low, &high, false),
        ("==", &below_top, &top, false),
        ("<", &below_top, &top, true),
        (">", &json!(i64::MIN + 1), &json!(i64::MIN), true),
        ("<", &json!(-1), &top, true),
    ];
    for (op, actual, value, holds) in cases {
        assert_eq!(
            assert_of(op, value).check(actual),
            Ok(holds),
            "{actual} {op} {value}"
        );
    }
}

#[test]
fn each_op_holds_on_arrays_and_strings() {
    assert_eq!(
        assert_of("==", &json!([1, 2.0])).check(&json!([1.0, 2])),
        Ok(true)
    );
    assert_eq!(
        assert_of("==", &json!([1, 2])).check(&json!([1, 2, 3])),
        Ok(false)
    );
    assert_eq!(
        assert_of("!=", &json!([1, 2])).check(&json!([2, 1])),
        Ok(true)
    );
    assert_eq!(
        assert_of("==", &json!({ "a": [1] })).check(&json!({ "a": [1.0] })),
        Ok(true)
    );
    assert_eq!(
        assert_of("==", &json!("title")).check(&json!("title")),
        Ok(true)
    );
    assert_eq!(
        assert_of("!=", &json!("title")).check(&json!("run")),
        Ok(true)
    );
    assert_eq!(
        assert_of("<", &json!("run")).check(&json!("menu")),
        Ok(true)
    );
    assert_eq!(
        assert_of(">=", &json!("run")).check(&json!("menu")),
        Ok(false)
    );
    let err = assert_of("<", &json!([1])).check(&json!([0])).unwrap_err();
    assert!(err.contains("two numbers or two strings"), "{err}");
    let err = assert_of(">", &json!("a")).check(&json!(1)).unwrap_err();
    assert!(err.contains("a number and a string"), "{err}");
}

#[test]
fn near_holds_within_its_tolerance() {
    let near = |value: Value, tolerance: Option<f64>| Assert {
        tolerance,
        ..assert_of("~=", &value)
    };
    assert_eq!(near(json!(1.0), Some(0.5)).check(&json!(1.4)), Ok(true));
    assert_eq!(near(json!(1.0), Some(0.5)).check(&json!(1.6)), Ok(false));
    assert_eq!(near(json!(1.0), None).check(&json!(1.0)), Ok(true));
    assert_eq!(near(json!(1.0), None).check(&json!(1.001)), Ok(false));
    assert_eq!(
        near(json!([1.0, 2.0]), Some(0.5)).check(&json!([1.2, 1.7])),
        Ok(true)
    );
    assert_eq!(
        near(json!([1.0, 2.0]), Some(0.5)).check(&json!([1.2, 2.7])),
        Ok(false)
    );
    assert!(
        near(json!([1.0, 2.0]), Some(0.5))
            .check(&json!([1.0]))
            .is_err()
    );
    assert!(near(json!(["a"]), Some(0.5)).check(&json!(["a"])).is_err());
    assert!(near(json!("a"), Some(0.5)).check(&json!("a")).is_err());
}

#[test]
fn a_path_selects_a_field_and_a_missing_one_fails() {
    let player = json!({ "position": [10.0, 20.0], "health": 3 });
    let mut at = Assert {
        path: Some("/position".to_owned()),
        tolerance: Some(0.5),
        ..assert_of("~=", &json!([10.2, 19.9]))
    };
    assert_eq!(at.check(&player), Ok(true));
    at.path = Some("/position/1".to_owned());
    at.value = json!(20);
    assert_eq!(at.check(&player), Ok(true));

    at.path = Some("/speed".to_owned());
    let err = at.check(&player).unwrap_err();
    assert!(err.contains("path `/speed` finds nothing"), "{err}");
    let report = at.evaluate(9, Ok(&player));
    assert!(!report.passed);
    assert_eq!(report.actual, Value::Null);
    assert!(report.error.is_some());

    let health = Assert {
        path: Some("/health".to_owned()),
        ..assert_of(">", &json!(5))
    };
    let report = health.evaluate(9, Ok(&player));
    assert_eq!(
        (report.passed, report.actual.clone(), report.error.clone()),
        (false, json!(3), None)
    );
    let report = health.evaluate(9, Err("unknown probe `player`".to_owned()));
    assert_eq!(report.error.as_deref(), Some("unknown probe `player`"));
    assert!(!report.passed);
}

fn report_with(ended: Ending, f: impl FnOnce(&mut Report)) -> Report {
    let mut report = Report::new("run.json");
    f(&mut report);
    report.finish(ended, None);
    report
}

#[test]
fn report_passes_only_a_clean_ending() {
    let clean = report_with(Ending::Frames, |report| {
        report.frames = 45;
        report.captures.push(CaptureReport {
            frame: 10,
            path: "a.png".to_owned(),
            written: true,
            error: None,
        });
        report
            .asserts
            .push(assert_of("==", &json!(1)).evaluate(45, Ok(&json!(1))));
    });
    assert!(clean.passed);
    assert!(report_with(Ending::Exit, |_| {}).passed);
    assert!(report_with(Ending::GameExit, |_| {}).passed);

    // A fatal ending with nothing recorded.
    let mut failed = Report::new("run.json");
    failed.finish(Ending::Failed, Some("render failed".to_owned()));
    assert!(!failed.passed);
    assert_eq!(failed.error.as_deref(), Some("render failed"));
    assert!(!report_with(Ending::Failed, |_| {}).passed);

    // The game exits before its assert.
    let unreached = report_with(Ending::GameExit, |report| {
        report.unreached.push(Unreached {
            frame: 40,
            index: 2,
            verb: "assert".to_owned(),
        });
    });
    assert!(!unreached.passed);

    let missed_capture = report_with(Ending::Frames, |report| {
        report.captures.push(CaptureReport {
            frame: 10,
            path: "a.png".to_owned(),
            written: false,
            error: Some("frame skipped".to_owned()),
        });
    });
    assert!(!missed_capture.passed);
    let failed_step = report_with(Ending::Frames, |report| {
        report.failed_steps.push(FailedStep {
            frame: 2,
            index: 0,
            verb: "action".to_owned(),
            error: "unknown action `go`".to_owned(),
        });
    });
    assert!(!failed_step.passed);
    let failed_assert = report_with(Ending::Frames, |report| {
        report
            .asserts
            .push(assert_of("==", &json!(1)).evaluate(45, Ok(&json!(2))));
    });
    assert!(!failed_assert.passed);
    // Log lines only count.
    let logged = report_with(Ending::Frames, |report| report.log.errors = 3);
    assert!(logged.passed);

    let text = serde_json::to_string(&clean).unwrap();
    assert!(text.contains(r#""ended":"frames""#), "{text}");
    assert_eq!(serde_json::from_str::<Report>(&text).unwrap(), clean);
}

#[test]
fn hooks_register_once_and_run_by_name() {
    struct Score(u32);
    let mut world = World::new();
    world.insert_resource(Score(1));
    world.add_script_action("double", "Doubles the score.", |world, _| {
        world.resource_mut::<Score>().0 *= 2;
        Ok(())
    });
    world.add_script_action("fail", "Always fails.", |_, _| Err("no".to_owned()));
    world.add_script_probe("score", "The score.", |world, _| {
        Ok(json!(world.resource::<Score>().0))
    });

    ScriptHooks::call_action(&mut world, "double", &Value::Null).unwrap();
    assert_eq!(
        ScriptHooks::read_probe(&world, "score", &Value::Null),
        Ok(json!(2))
    );
    assert_eq!(
        ScriptHooks::call_action(&mut world, "fail", &Value::Null),
        Err("action `fail`: no".to_owned())
    );
    assert_eq!(
        ScriptHooks::call_action(&mut world, "halve", &Value::Null),
        Err("unknown action `halve`".to_owned())
    );
    assert_eq!(
        ScriptHooks::read_probe(&world, "lives", &Value::Null),
        Err("unknown probe `lives`".to_owned())
    );

    let hooks = world.resource::<ScriptHooks>();
    let actions: Vec<_> = hooks.actions().collect();
    assert_eq!(
        actions,
        [("double", "Doubles the score."), ("fail", "Always fails.")]
    );
    let probes: Vec<&str> = hooks.probes().map(|(name, _)| name).collect();
    assert_eq!(
        probes,
        [
            "camera", "count", "entities", "floors", "frame", "place", "room", "score", "view"
        ]
    );
    assert!(hooks.probes().all(|(_, doc)| !doc.is_empty()));

    let message = panic_message(|| {
        world.add_script_probe("score", "Again.", |_, _| Ok(Value::Null));
    });
    assert_eq!(
        message,
        "ScriptHooks::add_probe: `score` is already a probe"
    );
    let message = panic_message(|| {
        ScriptHooks::new().add_action("Go", "Bad name.", |_, _| Ok(()));
    });
    assert!(message.contains("must match"), "{message}");
}

#[derive(Deserialize)]
struct Enemy;

#[derive(Deserialize)]
struct LightDef {}

#[test]
fn core_probes_read_the_world() {
    let mut world = World::new();
    world.insert_resource(ScriptHooks::new());
    world.register_component::<Enemy>("enemy");
    world.register_component_with("glow", |_: LightDef, _: &SpawnContext<'_>| (Enemy,));
    world.spawn_with((Enemy,));
    world.spawn_with((Enemy,));
    world.spawn();
    let read = |world: &World, name: &str, args: Value| ScriptHooks::read_probe(world, name, &args);

    assert_eq!(read(&world, "entities", Value::Null), Ok(json!(3)));
    assert_eq!(read(&world, "frame", Value::Null), Ok(json!(0)));
    assert_eq!(
        read(&world, "count", json!({ "component": "enemy" })),
        Ok(json!(2))
    );
    let err = read(&world, "count", json!({ "component": "ghost" })).unwrap_err();
    assert!(err.contains("unknown component `ghost`"), "{err}");
    let err = read(&world, "count", json!({ "component": "glow" })).unwrap_err();
    assert!(err.contains("registered by a definition"), "{err}");
    assert!(read(&world, "count", json!({ "name": "enemy" })).is_err());

    let mut camera = CameraState::new();
    camera.position = Vec2::new(10.0, 20.0);
    camera.zoom = 2.0;
    world.insert_resource(camera);
    let game = json!({ "position": [10.0, 20.0], "zoom": 2.0, "rotation": 0.0 });
    assert_eq!(read(&world, "camera", Value::Null), Ok(game.clone()));
    // No override in force: the drawn view is the game's.
    assert_eq!(
        read(&world, "camera", json!({ "drawn": true })),
        Ok(game.clone())
    );
    let mut drawn = camera;
    drawn.zoom = 4.0;
    world.insert_resource(ScriptRun {
        frame: 12,
        drawn_camera: Some(drawn),
    });
    assert_eq!(read(&world, "frame", Value::Null), Ok(json!(12)));
    assert_eq!(read(&world, "camera", Value::Null), Ok(game));
    assert_eq!(
        read(&world, "camera", json!({ "drawn": true })),
        Ok(json!({ "position": [10.0, 20.0], "zoom": 4.0, "rotation": 0.0 }))
    );
}

#[test]
fn a_screen_step_parses_and_names_its_field() {
    let script =
        Script::parse(r#"{"version": 1, "frames": 5, "steps": [{"frame": 2, "screen": "pause"}]}"#)
            .unwrap();
    assert_eq!(script.steps[0].verb, Verb::Screen("pause".to_owned()));
    assert_eq!(script.steps[0].verb.name(), "screen");
    let text = serde_json::to_string(&script).unwrap();
    assert!(text.contains(r#""screen":"pause""#), "{text}");
    assert_eq!(Script::parse(&text).unwrap(), script);
    let wrong =
        Script::parse(r#"{"version": 1, "frames": 5, "steps": [{"frame": 2, "screen": 3}]}"#)
            .unwrap_err();
    assert_eq!(wrong.field, "steps[0].screen");
    let empty =
        Script::parse(r#"{"version": 1, "frames": 5, "steps": [{"frame": 2, "screen": ""}]}"#)
            .unwrap_err();
    assert_eq!(empty.field, "steps[0]");
    let two = Script::parse(
        r#"{"version": 1, "frames": 5, "steps": [{"frame": 2, "screen": "a", "scene": "b.json"}]}"#,
    )
    .unwrap_err();
    assert!(two.message.contains("one verb"), "{two}");
}

/// A typed action's arguments.
#[derive(Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Points {
    #[serde(default)]
    points: u32,
}

/// The points the typed `add` action last took.
struct Took(Option<u32>);

fn typed_world() -> World {
    let mut world = World::new();
    world.insert_resource(Took(None));
    world.add_script_action_typed("add", "Adds `{\"points\"?: n}`.", |world, args: Points| {
        world.resource_mut::<Took>().0 = Some(args.points);
        Ok(())
    });
    world
}

#[test]
fn a_typed_action_takes_null_as_default() {
    let mut world = typed_world();
    ScriptHooks::call_action(&mut world, "add", &Value::Null).unwrap();
    assert_eq!(world.resource::<Took>().0, Some(0), "null: the default");
    ScriptHooks::call_action(&mut world, "add", &json!({ "points": 3 })).unwrap();
    assert_eq!(world.resource::<Took>().0, Some(3));
    let hooks = world.resource::<ScriptHooks>();
    assert_eq!(
        hooks.actions().collect::<Vec<_>>(),
        [("add", "Adds `{\"points\"?: n}`.")]
    );
}

#[test]
fn a_typed_action_returns_the_deserialize_error() {
    let mut world = typed_world();
    let error =
        ScriptHooks::call_action(&mut world, "add", &json!({ "points": "three" })).unwrap_err();
    assert!(
        error.starts_with("action `add`: args: invalid type"),
        "{error}"
    );
    let error = ScriptHooks::call_action(&mut world, "add", &json!({ "point": 3 })).unwrap_err();
    assert!(error.contains("unknown field `point`"), "{error}");
    assert_eq!(world.resource::<Took>().0, None, "the action never ran");
}

#[test]
fn a_generate_step_reads_and_refuses_a_repeat() {
    let script = Script::parse(
        r#"{ "version": 1, "frames": 10, "steps": [
            { "frame": 2, "generate": { "generator": "chain", "seed": 7 } },
            { "frame": 3, "generate": { "generator": "chain", "seed": 18446744073709551615, "prefix": "deep" } }
        ] }"#,
    )
    .unwrap();
    assert_eq!(
        script.steps[0].verb,
        Verb::Generate(GenerateStep {
            generator: "chain".into(),
            seed: 7,
            prefix: None
        })
    );
    assert_eq!(script.steps[0].verb.name(), "generate");
    assert!(matches!(&script.steps[1].verb,
        Verb::Generate(GenerateStep { seed: u64::MAX, prefix: Some(prefix), .. }) if prefix == "deep"));
    let text = serde_json::to_string(&script).unwrap();
    assert_eq!(
        Script::parse(&text).unwrap(),
        script,
        "it writes back as it reads"
    );
    assert!(!text.contains("prefix\":null"), "{text}");
    let bad = |steps: &str| {
        Script::parse(&format!(
            r#"{{ "version": 1, "frames": 10, "steps": [{steps}] }}"#
        ))
        .unwrap_err()
        .to_string()
    };
    assert!(
        bad(r#"{ "frame": 2, "until": 4, "generate": { "generator": "chain", "seed": 1 } }"#)
            .contains("`generate` does not repeat; drop `until`"),
        "a generation runs once"
    );
    assert_eq!(
        bad(r#"{ "frame": 2, "generate": { "generator": "Chain", "seed": 1 } }"#),
        "steps[0]: `Chain` must match [a-z][a-z0-9_]*"
    );
    assert_eq!(
        bad(r#"{ "frame": 2, "generate": { "generator": "chain", "seed": 1, "prefix": "a-b" } }"#),
        "steps[0]: `a-b` must match [a-z][a-z0-9_]*"
    );
    assert!(
        bad(r#"{ "frame": 2, "generate": { "generator": "chain" } }"#)
            .contains("missing field `seed`")
    );
    assert!(
        bad(r#"{ "frame": 2, "generate": { "generator": "chain", "seed": -1 } }"#)
            .contains("steps[0].generate.seed")
    );
    assert!(
        bad(r#"{ "frame": 2, "generate": { "generator": "chain", "seed": 1, "rooms": 3 } }"#)
            .contains("unknown field `rooms`")
    );
    assert!(
        bad(r#"{ "frame": 2, "generate": { "generator": "chain", "seed": 1 }, "room": "cave" }"#)
            .contains("one verb")
    );
}

#[test]
fn the_room_verb_and_place_probe_parse_and_name_their_fields() {
    let script = Script::parse(
        r#"{ "version": 1, "frames": 10, "steps": [
            { "frame": 2, "stage": {} },
            { "frame": 2, "room": "cave" },
            { "frame": 5, "probe": "place", "args": { "room": "cave", "id": "start" } }
        ] }"#,
    )
    .unwrap();
    assert_eq!(script.steps[1].verb, Verb::Room("cave".into()));
    assert_eq!(script.steps[1].verb.name(), "room");
    // It writes back as it reads.
    let text = serde_json::to_string(&script).unwrap();
    assert_eq!(Script::parse(&text).unwrap(), script);
    let bad = |steps: &str| {
        Script::parse(&format!(
            r#"{{ "version": 1, "frames": 10, "steps": [{steps}] }}"#
        ))
        .unwrap_err()
        .to_string()
    };
    assert_eq!(
        bad(r#"{ "frame": 2, "room": "Cave" }"#),
        "steps[0]: `Cave` must match [a-z][a-z0-9_]*"
    );
    assert!(
        bad(r#"{ "frame": 2, "until": 4, "room": "cave" }"#).contains("does not repeat"),
        "a room spawns once"
    );
    assert!(bad(r#"{ "frame": 2, "room": "cave", "stage": {} }"#).contains("one verb"));

    // The probe names its arguments and the room it needs live.
    let mut world = World::new();
    world.insert_resource(ScriptHooks::new());
    let read = |args: Value| ScriptHooks::read_probe(&world, "place", &args);
    assert_eq!(
        read(json!({ "room": "cave" })),
        Err("probe `place`: args: missing field `id`".to_owned())
    );
    assert_eq!(
        read(json!({ "room": "cave", "id": "start", "at": 1 })).unwrap_err(),
        "probe `place`: args: unknown field `at`, expected `room` or `id`"
    );
    assert_eq!(
        read(json!({ "room": "cave", "id": "start" })),
        Err("probe `place`: the World has no rooms".to_owned())
    );
}

#[test]
fn the_level_verb_parses_apply_and_undo() {
    let script = Script::parse(
        r#"{ "version": 1, "frames": 10, "steps": [
            { "frame": 3, "level": { "room": "cave", "apply": [{ "move": { "id": "ball_1", "by": [1, 0] } }] } },
            { "frame": 5, "level": { "room": "cave", "undo": true } }
        ] }"#,
    )
    .unwrap();
    let Verb::Level(apply) = &script.steps[0].verb else {
        panic!("a level step: {:?}", script.steps[0].verb);
    };
    assert_eq!(apply.room, "cave");
    let batch =
        RoomCommand::parse_batch(r#"[{ "move": { "id": "ball_1", "by": [1, 0] } }]"#).unwrap();
    assert_eq!(apply.edit, LevelEdit::Apply(batch));
    assert_eq!(
        script.steps[1].verb,
        Verb::Level(LevelStep {
            room: "cave".into(),
            edit: LevelEdit::Undo
        })
    );
    assert_eq!(script.steps[1].verb.name(), "level");
    // It writes back as it reads.
    let text = serde_json::to_string(&script).unwrap();
    assert!(
        text.contains(r#""level":{"room":"cave","undo":true}"#),
        "{text}"
    );
    assert_eq!(Script::parse(&text).unwrap(), script);
    let bad = |level: &str| {
        Script::parse(&format!(
            r#"{{ "version": 1, "frames": 10, "steps": [{{ "frame": 2, "level": {level} }}] }}"#
        ))
        .unwrap_err()
        .to_string()
    };
    assert_eq!(
        bad(r#"{ "room": "cave" }"#),
        "steps[0].level: `level` needs `apply`, `undo` or `redo`"
    );
    assert_eq!(
        bad(r#"{ "room": "cave", "apply": [], "undo": true }"#),
        "steps[0].level: `level` takes one of `apply`, `undo` and `redo`"
    );
    assert_eq!(
        bad(r#"{ "room": "cave", "undo": true, "redo": true }"#),
        "steps[0].level: `level` takes one of `apply`, `undo` and `redo`"
    );
    assert_eq!(
        bad(r#"{ "room": "cave", "redo": false }"#),
        "steps[0].level: `redo` is `true` or left out"
    );
    // Redo reads and writes as undo does.
    let redo = Script::parse(
        r#"{ "version": 1, "frames": 10, "steps": [{ "frame": 2, "level": { "room": "cave", "redo": true } }] }"#,
    )
    .unwrap();
    assert_eq!(
        redo.steps[0].verb,
        Verb::Level(LevelStep {
            room: "cave".into(),
            edit: LevelEdit::Redo
        })
    );
    let text = serde_json::to_string(&redo).unwrap();
    assert!(
        text.contains(r#""level":{"room":"cave","redo":true}"#),
        "{text}"
    );
    assert_eq!(Script::parse(&text).unwrap(), redo);
    assert_eq!(
        bad(r#"{ "room": "cave", "undo": false }"#),
        "steps[0].level: `undo` is `true` or left out"
    );
    assert_eq!(
        bad(r#"{ "room": "cave", "apply": [] }"#),
        "steps[0].level: `apply` needs at least one command"
    );
    assert!(
        bad(r#"{ "room": "cave", "apply": [{ "move": { "id": "a", "by": [1] } }] }"#)
            .starts_with("steps[0].level.apply[0].move.by: "),
        "a command's field is named"
    );
    assert_eq!(
        bad(r#"{ "room": "Cave", "undo": true }"#),
        "steps[0]: `Cave` must match [a-z][a-z0-9_]*"
    );
    assert!(
        Script::parse(
            r#"{ "version": 1, "frames": 10, "steps": [
                { "frame": 2, "until": 4, "level": { "room": "cave", "undo": true } }] }"#
        )
        .unwrap_err()
        .to_string()
        .contains("does not repeat")
    );
}

#[test]
fn the_script_schema_names_every_verb() {
    let schema = json_schema();
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    let step = &schema["$defs"]["step"];
    let properties = step["properties"].as_object().unwrap();
    // The model's own keys, as its reader lists them for an unknown one.
    let err = Script::parse(
        r#"{ "version": 1, "frames": 2, "steps": [{ "frame": 1, "no_such_key": 1 }] }"#,
    )
    .unwrap_err()
    .to_string();
    let listed = err.split("expected one of ").nth(1).expect(&err);
    let mut keys: Vec<&str> = listed.split('`').skip(1).step_by(2).collect();
    keys.sort_unstable();
    let mut described: Vec<&str> = properties.keys().map(String::as_str).collect();
    described.sort_unstable();
    assert_eq!(described, keys, "the schema's step and the model's");
    // Every key is described, and each verb's example parses as that verb.
    let verbs: Vec<&str> = step["oneOf"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["required"][0].as_str().unwrap())
        .collect();
    assert_eq!(verbs.len(), 19);
    for (key, property) in properties {
        assert!(
            property["description"]
                .as_str()
                .is_some_and(|text| !text.is_empty()),
            "`{key}` is described"
        );
    }
    for verb in verbs {
        let examples = properties[verb]["examples"].as_array().unwrap();
        assert!(!examples.is_empty(), "`{verb}` has an example");
        for example in examples {
            let script = parse(&json!([{ "frame": 2, verb: example }]))
                .unwrap_or_else(|err| panic!("`{verb}`'s example {example}: {err}"));
            assert_eq!(script.steps[0].verb.name(), verb);
        }
    }
    for key in ["version", "frames", "resolution", "steps"] {
        assert!(
            schema["properties"][key]["description"].is_string(),
            "`{key}`"
        );
    }
}

#[test]
fn the_room_probe_names_its_fields_and_an_unknown_room() {
    let mut world = World::new();
    world.insert_resource(ScriptHooks::new());
    let read = |world: &World, args: Value| ScriptHooks::read_probe(world, "room", &args);
    assert_eq!(
        read(&world, json!({ "room": "cave" })),
        Err("probe `room`: the World has no rooms".to_owned())
    );
    world.insert_resource(crate::assets::RoomRegistry::new());
    assert_eq!(
        read(&world, json!({ "room": "cave" })),
        Err("probe `room`: unknown room `cave`".to_owned())
    );
    assert!(
        read(&world, json!({ "rom": "cave" }))
            .unwrap_err()
            .starts_with("probe `room`: args: unknown field `rom`"),
    );
}

// Redo 8.12: scripts through the isometric view.

#[test]
fn isometric_the_view_probe_reads_the_orientation_and_where_a_ground_point_draws() {
    let mut world = World::new();
    world.insert_resource(ScriptHooks::new());
    let read = |world: &World, args: Value| ScriptHooks::read_probe(world, "view", &args);
    // A World without the resource is orthogonal; a point needs a camera.
    assert_eq!(
        read(&world, Value::Null),
        Ok(json!({ "orientation": "orthogonal" }))
    );
    assert_eq!(
        read(&world, json!({ "at": [1.0, 2.0] })),
        Err("probe `view`: the World has no CameraState".to_owned())
    );
    let mut camera = CameraState::new();
    camera.position = Vec2::new(-100.0, -50.0);
    camera.zoom = 2.0;
    world.insert_resource(camera);
    // Orthogonal: the view point is the ground point itself.
    assert_eq!(
        read(&world, json!({ "at": [10.0, 20.0] })),
        Ok(json!({ "orientation": "orthogonal", "view": [10.0, 20.0], "screen": [220.0, 140.0] }))
    );
    // Isometric: ground (40, 8) draws at view (40 - 8, (40 + 8) / 2), and
    // on the screen where `screen_at` puts it.
    world.insert_resource(Orientation::Isometric);
    let ground = Vec2::new(40.0, 8.0);
    assert_eq!(
        Orientation::Isometric.to_view(ground),
        Vec2::new(32.0, 24.0)
    );
    let screen = Orientation::Isometric.screen_at(&camera, ground);
    assert_eq!(screen, Vec2::new(264.0, 148.0));
    assert_eq!(
        read(&world, Value::Null),
        Ok(json!({ "orientation": "isometric" }))
    );
    assert_eq!(
        read(&world, json!({ "at": [40.0, 8.0] })),
        Ok(
            json!({ "orientation": "isometric", "view": [32.0, 24.0], "screen": [screen.x, screen.y] })
        )
    );
    assert!(
        read(&world, json!({ "point": [0, 0] }))
            .unwrap_err()
            .starts_with("probe `view`: args: unknown field `point`"),
    );
    // Listed with the others, with its doc, for `describe`.
    let doc = world
        .resource::<ScriptHooks>()
        .probes()
        .find(|(name, _)| *name == "view")
        .map(|(_, doc)| doc);
    assert!(doc.is_some_and(|doc| doc.contains("isometric")), "{doc:?}");

    // The room probe gives a room's own orientation, null without one.
    let room = |text: &str| crate::assets::Room::from_json(text).unwrap();
    world
        .insert_room(
            "crypt",
            room(
                r#"{ "version": 1, "cell": [32, 32], "size": [4, 3], "orientation": "isometric" }"#,
            ),
        )
        .unwrap();
    world
        .insert_room(
            "yard",
            room(r#"{ "version": 1, "cell": [16, 16], "size": [4, 3] }"#),
        )
        .unwrap();
    let orientation = |id: &str| {
        ScriptHooks::read_probe(&world, "room", &json!({ "room": id }))
            .map(|room| room["orientation"].clone())
    };
    assert_eq!(orientation("crypt"), Ok(json!("isometric")));
    assert_eq!(orientation("yard"), Ok(Value::Null));
}

#[test]
fn isometric_an_overlay_step_names_the_view_overlay_and_the_schema_describes_it() {
    let script = parse(&json!([
        { "frame": 1, "overlay": { "view": true } },
        { "frame": 2, "overlay": { "physics": true, "view": false } },
    ]))
    .unwrap();
    assert_eq!(
        script.steps[0].verb,
        Verb::Overlay(OverlayStep {
            view: Some(true),
            ..OverlayStep::default()
        })
    );
    assert_eq!(
        script.steps[1].verb,
        Verb::Overlay(OverlayStep {
            physics: Some(true),
            kit: None,
            view: Some(false),
        })
    );
    // Written back as given: an absent overlay stays absent.
    let written = serde_json::to_string(&script).unwrap();
    assert!(written.contains(r#""overlay":{"view":true}"#), "{written}");
    assert_eq!(Script::parse(&written).unwrap(), script);
    // An empty overlay names the three it takes.
    let err = parse(&json!([{ "frame": 1, "overlay": {} }])).unwrap_err();
    assert!(err.message.contains("`view`"), "{err}");
    let err = parse(&json!([{ "frame": 1, "overlay": { "views": true } }])).unwrap_err();
    assert_eq!(err.field, "steps[0].overlay.views", "{err}");
    assert!(err.message.contains("`view`"), "{err}");

    // The schema's overlay holds `view`, a described flag, and still
    // closes its keys.
    let schema = json_schema();
    let overlay = &schema["$defs"]["step"]["properties"]["overlay"];
    assert_eq!(overlay["properties"]["view"]["type"], "boolean");
    assert!(
        overlay["properties"]["view"]["description"]
            .as_str()
            .is_some_and(|text| text.contains("isometric")),
        "{overlay:#}"
    );
    assert_eq!(overlay["additionalProperties"], false, "{overlay:#}");
}

// Redo 8.13: floors through the agent surface.

/// A World with the core probes, physics layers `world`, `world_1` and
/// `world_2`, and a table of floors 1 and 2 over the base `world`, a
/// storey of 24 apart, cut above the focus.
fn floors_world() -> World {
    let mut world = World::new();
    world.insert_resource(ScriptHooks::new());
    let physics = crate::PhysicsLayers::new(
        [("world", 0), ("world_1", 1), ("world_2", 2)]
            .map(|(name, layer)| (name.to_owned(), layer)),
    );
    // Listed highest first: the probe gives them lowest first.
    let table = Floors::new(
        24.0,
        crate::Above::Cut,
        &["world"],
        &[(2, &["world_2"]), (1, &["world_1"])],
        &physics,
    )
    .unwrap();
    world.insert_resource(physics);
    assert!(crate::insert_floors(&mut world, table));
    world
}

fn read_floors(world: &World, args: &Value) -> Result<Value, String> {
    ScriptHooks::read_probe(world, "floors", args)
}

#[test]
fn floors_probe_reads_the_table_the_floor_the_view_shows_and_a_rooms_floors() {
    let mut world = floors_world();
    let mut table = json!({
        "base": ["world"],
        "levels": [
            { "floor": 1, "layers": ["world_1"] },
            { "floor": 2, "layers": ["world_2"] }
        ],
        "storey": 24.0,
        "above": "cut",
        "focus": null
    });
    // No focus: the view shows no floor above another.
    assert_eq!(read_floors(&world, &Value::Null), Ok(table.clone()));
    assert_eq!(read_floors(&world, &json!({})), Ok(table.clone()));
    // A focus on floor 1 by the view's centre, (640, 360) under the default
    // camera, and one on floor 2 far off: the view shows floor 1.
    world.spawn_with((
        crate::Transform::from_position(Vec2::new(640.0, 384.0)),
        crate::ViewFocus::default(),
        crate::Floor(1),
    ));
    world.spawn_with((
        crate::Transform::from_position(Vec2::new(5000.0, 5000.0)),
        crate::ViewFocus::default(),
        crate::Floor(2),
    ));
    table["focus"] = json!(1);
    assert_eq!(read_floors(&world, &Value::Null), Ok(table));
    // Listed with the others, with its doc, for `describe`.
    let doc = world
        .resource::<ScriptHooks>()
        .probes()
        .find(|(name, _)| *name == "floors")
        .map(|(_, doc)| doc);
    assert!(
        doc.is_some_and(|doc| doc.contains("focus") && doc.contains("climbing")),
        "{doc:?}"
    );

    // The room probe gives a storeyed room's floors, its storey by default
    // twice the cell under its own isometric view; a room without has none.
    let room = |text: &str| crate::assets::Room::from_json(text).unwrap();
    world
        .insert_room(
            "house",
            room(
                r#"{ "version": 1, "cell": [16, 16], "size": [4, 3], "orientation": "isometric",
                     "floors": { "above": "cut", "base": ["world"],
                                 "levels": [{ "floor": 1, "layers": ["world_1"] }] } }"#,
            ),
        )
        .unwrap();
    world
        .insert_room(
            "yard",
            room(r#"{ "version": 1, "cell": [16, 16], "size": [4, 3] }"#),
        )
        .unwrap();
    let read_room = |id: &str| ScriptHooks::read_probe(&world, "room", &json!({ "room": id }));
    assert_eq!(
        read_room("house").map(|room| room["floors"].clone()),
        Ok(json!({
            "base": ["world"],
            "levels": [{ "floor": 1, "layers": ["world_1"] }],
            "storey": 32.0,
            "above": "cut"
        }))
    );
    let yard = read_room("yard").unwrap();
    assert!(yard.get("floors").is_none(), "{yard}");
}

#[test]
fn floors_probe_reads_a_named_bodys_floor_and_whether_it_climbs() {
    let mut world = floors_world();
    let body = world.spawn();
    crate::set_floor(&mut world, body, 1);
    crate::save::name(&mut world, body, None, "keeper").unwrap();
    let of = json!({ "of": "keeper" });
    let read = |world: &World| {
        read_floors(world, &of).map(|value| {
            (
                value["floor"].clone(),
                value["climbing"].clone(),
                value["storey"].clone(),
            )
        })
    };
    // The table beside the body's floor.
    assert_eq!(read(&world), Ok((json!(1), json!(false), json!(24.0))));
    world.insert(
        body,
        Climb {
            to: Vec2::new(8.0, 8.0),
            floor: 2,
            left: 0.5,
        },
    );
    assert_eq!(read(&world), Ok((json!(1), json!(true), json!(24.0))));
    // A name no entity holds, and a dead one's, are refused.
    assert_eq!(
        read_floors(&world, &json!({ "of": "porter" })),
        Err("probe `floors`: no live entity named `porter`".to_owned())
    );
    world.despawn(body);
    assert_eq!(
        read_floors(&world, &of),
        Err("probe `floors`: no live entity named `keeper`".to_owned())
    );
}

#[test]
fn floors_probe_an_unfloored_world_has_no_levels_and_its_bodies_floor_0() {
    let mut world = World::new();
    world.insert_resource(ScriptHooks::new());
    assert_eq!(
        read_floors(&world, &Value::Null),
        Ok(json!({ "levels": [] }))
    );
    let body = world.spawn();
    crate::save::name(&mut world, body, None, "keeper").unwrap();
    assert_eq!(
        read_floors(&world, &json!({ "of": "keeper" })),
        Ok(json!({ "levels": [], "floor": 0, "climbing": false }))
    );
    let err = read_floors(&world, &json!({ "off": "keeper" })).unwrap_err();
    assert!(
        err.starts_with("probe `floors`: args: unknown field `off`"),
        "{err}"
    );
}

#[test]
fn floors_probe_a_cursor_names_its_floor_and_the_schema_describes_it() {
    let script = parse(&json!([
        { "frame": 1, "cursor": { "world": [1.5, 2.5], "floor": 1 } },
        { "frame": 1, "cursor": { "world": [1.5, 2.5] } },
        { "frame": 1, "probe": "floors", "args": { "of": "keeper" } }
    ]))
    .unwrap();
    assert_eq!(
        script.steps[0].verb,
        Verb::Cursor(Cursor::Floor([1.5, 2.5], 1))
    );
    assert_eq!(
        script.steps[1].verb,
        Verb::Cursor(Cursor::World([1.5, 2.5]))
    );
    let written = serde_json::to_string(&script).unwrap();
    assert!(
        written.contains(r#""cursor":{"floor":1,"world":[1.5,2.5]}"#)
            || written.contains(r#""cursor":{"world":[1.5,2.5],"floor":1}"#),
        "{written}"
    );
    assert_eq!(Script::parse(&written).unwrap(), script);
    // A floor past an `i8` and an unknown key are refused at the step.
    for bad in [
        json!({ "world": [1.5, 2.5], "floor": 200 }),
        json!({ "world": [1.5, 2.5], "storey": 1 }),
    ] {
        let err = parse(&json!([{ "frame": 1, "cursor": bad }])).unwrap_err();
        assert_eq!(err.field, "steps[0].cursor", "{err}");
        assert!(err.to_string().contains(r#""floor"?: f"#), "{err}");
    }
    // The schema describes the floor beside the point, with an example.
    let schema = json_schema();
    let cursor = &schema["$defs"]["step"]["properties"]["cursor"];
    let world = &cursor["oneOf"][1];
    assert_eq!(world["required"], json!(["world"]));
    assert_eq!(world["properties"]["floor"]["type"], "integer");
    assert!(
        world["properties"]["floor"]["description"]
            .as_str()
            .is_some_and(|text| text.contains("lift")),
        "{world}"
    );
    assert!(
        cursor["examples"]
            .as_array()
            .unwrap()
            .contains(&json!({ "world": [88, 312], "floor": 1 })),
        "{cursor}"
    );
}
