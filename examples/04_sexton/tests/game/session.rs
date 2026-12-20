//! Step 8 of the spiral: the session's switches. The truth log, the
//! annals written beside the saves with how each event reached him, is
//! there only while its switch is on; under the tester's, no key opens a
//! debug view, on the title or in a run, and the player's own bindings
//! are saved without a trace of it; and under the seed's, a launch's runs
//! start on the seed it drew, named in a file beside the truth log, where
//! without it they start on the parish's. A test sets the switch's
//! resource, never its variable.

use std::path::Path;

use example_04_sexton::features::annals::Annals;
use example_04_sexton::features::notebook;
use example_04_sexton::features::parish;
use example_04_sexton::features::people::Townsperson;
use example_04_sexton::features::session::{
    DEBUG_ACTIONS, FILE, LOGS, SEED_FILE, Seed, Tester, Truth,
};
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::{
    ActionMap, Binding, InputState, KeyCode, MouseButton, Time, Transform, UiDebug, UserFolder,
    Vec2,
};
use tungsten::kit::KitRng;
use tungsten::kit::sim::SimClock;
use tungsten::testing::UiHarness;
use tungsten::{
    DebugHud, InspectorState, LogConsole, PhysicsDebugOverlay, SystemTimingOverlay, UiInspector,
};

use super::{harness, harness_with, player_entity, set_value, start, step_until, user_folder};

/// The truth log's lines, each parsed.
fn logged(file: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(file).expect("the truth log");
    let lines = text.lines();
    lines
        .map(|line| line.parse().expect("a line of JSON"))
        .collect()
}

#[test]
fn no_switch_no_truth_log() {
    // The engine falls silent out of his sight, the switch off: the annals
    // hold the event, and the user folder no truth log. The engine's own
    // log lands in the same folder.
    let dir = user_folder("truth");
    let file = dir.join(LOGS).join(FILE);
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    let truth = *harness.world().resource::<Truth>();
    assert!(!truth.on, "no variable is set");
    start(&mut harness);
    harness.step(2);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set_value(&mut harness, engine, "tallow", 0.0);
    harness.step(30);
    let events = |harness: &UiHarness| harness.world().resource::<Annals>().events.clone();
    assert_eq!(events(&harness).len(), 1, "{:?}", events(&harness));
    assert!(!file.exists(), "no switch, no truth log");

    // With it on: a line an event, its causes with it, and nothing in
    // `reached` while it has not reached him.
    harness.world_mut().insert_resource(Truth { on: true });
    harness.step(1);
    let lines = logged(&file);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let silence = &lines[0];
    assert_eq!(
        [
            &silence["id"],
            &silence["day"],
            &silence["kind"],
            &silence["subject"]
        ],
        [
            &Value::from(1),
            &1.into(),
            &"engine".into(),
            &"the engine".into()
        ]
    );
    let caused = silence["causes"][0]["word"].as_str();
    assert!(caused.is_some_and(|word| !word.is_empty()), "{silence}");
    assert_eq!(silence["reached"], Value::Null);

    // Once he has it in sight the log is written again, with how.
    let at = harness.world().get::<Transform>(engine).expect("placed");
    let beside = at.position + Vec2::new(0.0, 48.0);
    let sexton = player_entity(&harness);
    teleport(harness.world_mut(), sexton, beside);
    step_until(&mut harness, 120, "his sight of it", |harness| {
        events(harness)[0].reach.is_some()
    });
    harness.step(1);
    let lines = logged(&file);
    assert_eq!(lines.len(), 1, "{lines:?}");
    let reached = &lines[0]["reached"];
    assert_eq!(
        (&reached["how"], &reached["day"], &reached["by"]),
        (&"saw".into(), &1.into(), &Value::Null)
    );
    assert!(reached["hour"].is_string(), "{reached}");

    // His own whispers: a line more, felt at once.
    set_value(&mut harness, sexton, "corruption", 0.3);
    harness.step(3);
    let lines = logged(&file);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[1]["kind"], "stage");
    assert_eq!(lines[1]["reached"]["how"], "felt");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The keys of the debug views, each with its view's name in [`open`].
const VIEWS: [(KeyCode, &str); 9] = [
    (KeyCode::F1, "physics"),
    (KeyCode::F2, "systems"),
    (KeyCode::F3, "inspector"),
    (KeyCode::F4, "hud"),
    (KeyCode::F5, "bounds"),
    (KeyCode::F6, "hidden ui"),
    (KeyCode::F7, "ui inspector"),
    (KeyCode::F8, "console"),
    (KeyCode::F10, "editor"),
];

/// The debug views open now.
fn open(harness: &UiHarness) -> Vec<&'static str> {
    let world = harness.world();
    let ui = world.resource::<UiDebug>();
    let views = [
        ("physics", world.resource::<PhysicsDebugOverlay>().enabled),
        ("systems", world.resource::<SystemTimingOverlay>().enabled),
        ("inspector", world.resource::<InspectorState>().enabled),
        ("hud", world.resource::<DebugHud>().enabled),
        ("bounds", ui.show_bounds),
        ("hidden ui", ui.hide_game_layers),
        ("ui inspector", world.resource::<UiInspector>().enabled),
        ("console", world.resource::<LogConsole>().enabled),
        ("editor", world.resource::<Time>().is_editing()),
    ];
    let open = views.into_iter().filter(|(_, open)| *open);
    open.map(|(view, _)| view).collect()
}

/// Presses the middle button for a frame, the inspector's pick.
fn tap_middle(harness: &mut UiHarness) {
    let press = harness.world_mut().resource_mut::<InputState>();
    press.mouse_down(MouseButton::Middle);
    harness.step(1);
    let press = harness.world_mut().resource_mut::<InputState>();
    press.mouse_up(MouseButton::Middle);
    harness.step(1);
}

#[test]
fn the_testers_keys_open_no_debug_view() {
    // Without the switch each key opens its view, and closes it again; the
    // level editor's only in a build that watches its assets.
    let mut free = harness();
    start(&mut free);
    assert_eq!(open(&free), [""; 0]);
    for (key, view) in VIEWS.into_iter().filter(|&(_, view)| view != "editor") {
        free.tap_key(key);
        assert_eq!(open(&free), [view]);
        free.tap_key(key);
        assert_eq!(open(&free), [""; 0], "{view} closed");
    }

    // With it, none does, on the title or in the run, the pick of the
    // middle button with them. The player has a binding of their own.
    let dir = user_folder("tester");
    let saved = {
        let fresh = harness_with(UserFolder::At(dir.clone()));
        let map = fresh.world().resource::<ActionMap>();
        map.user_layer_path().expect("a user layer").to_path_buf()
    };
    let theirs = r#"{ "actions": { "skill_pit": [{ "kind": "key", "code": "KeyO" }] } }"#;
    std::fs::create_dir_all(saved.parent().expect("its folder")).expect("the folder");
    std::fs::write(&saved, theirs).expect("the player's bindings");
    let mut tester = harness_with(UserFolder::At(dir.clone()));
    tester.world_mut().insert_resource(Tester { on: true });
    tester.step(1);
    for (key, view) in VIEWS {
        tester.tap_key(key);
        assert_eq!(open(&tester), [""; 0], "{view} on the title");
    }
    start(&mut tester);
    for (key, view) in VIEWS {
        tester.tap_key(key);
        assert_eq!(open(&tester), [""; 0], "{view}");
    }
    tap_middle(&mut tester);
    assert_eq!(open(&tester), [""; 0]);
    let selected = tester.world().resource::<InspectorState>().selected;
    assert_eq!(selected, None);
    let map = tester.world().resource::<ActionMap>();
    for action in DEBUG_ACTIONS {
        assert_eq!(map.bindings(action), [], "{action}");
    }
    // The game's own keys are as they were, the player's among them, and a
    // rebinding saves those two alone: a launch without the switch has its
    // debug keys. A reset of every binding gives none back here.
    let key = |code| [Binding::Key { code }];
    assert!(!map.bindings(notebook::ACTION).is_empty());
    assert_eq!(map.bindings("skill_pit"), key(KeyCode::KeyO));
    let map = tester.world_mut().resource_mut::<ActionMap>();
    map.replace_bindings_and_persist(notebook::ACTION, key(KeyCode::KeyM).to_vec())
        .expect("the bindings saved");
    let text = std::fs::read_to_string(&saved).expect("the player's bindings");
    let file: Value = text.parse().expect("a JSON object");
    let actions = file["actions"].as_object().expect("the actions");
    let names: Vec<&str> = actions.keys().map(String::as_str).collect();
    assert_eq!(names, [notebook::ACTION, "skill_pit"], "{text}");
    tester.world_mut().resource_mut::<ActionMap>().reset_all();
    tester.tap_key(KeyCode::F4);
    assert_eq!(open(&tester), [""; 0], "after a reset");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The seeds a run stands on: the parish's entry's, its clock's and the
/// kit's stream's.
fn seeds(harness: &UiHarness) -> [u64; 3] {
    let world = harness.world();
    [
        parish::data(world).expect("the parish").seed,
        world.resource::<SimClock>().seed(),
        world.resource::<KitRng>().seed(),
    ]
}

/// The townspeople's names, sorted.
fn names(harness: &UiHarness) -> Vec<String> {
    let people = harness.world().query::<&Townsperson>();
    let mut names: Vec<String> = people.map(Townsperson::name).collect();
    names.sort();
    names
}

#[test]
fn a_launchs_seed_starts_its_runs_and_is_named_beside_the_truth_log() {
    // No switch: a run on the parish's seed, and no file.
    const DRAWN: u64 = 3_021_977;
    let dir = user_folder("seed");
    let file = dir.join(LOGS).join(SEED_FILE);
    let mut plain = harness_with(UserFolder::At(dir.clone()));
    assert_eq!(*plain.world().resource::<Seed>(), Seed::default());
    let own = parish::data(plain.world()).expect("the parish").seed;
    assert_ne!(own, DRAWN);
    start(&mut plain);
    plain.step(2);
    assert_eq!(seeds(&plain), [own; 3]);
    assert_eq!(names(&plain).len(), 15);
    assert!(!file.exists(), "no switch, no seed's file");

    // A run that is not the launch's keeps its seed under the switch, as
    // a continued save's does, and the file names that one.
    let drawn = Seed { drawn: Some(DRAWN) };
    plain.world_mut().insert_resource(drawn);
    plain.step(1);
    assert_eq!(seeds(&plain), [own; 3]);
    let named = |file: &Path| std::fs::read_to_string(file).expect("the seed's file");
    assert_eq!(named(&file), format!("{own}\n"));

    // A launch under the switch: the file names its seed from the title
    // on, and its run stands on it, the people rolled by it.
    let mut launch = harness_with(UserFolder::At(dir.clone()));
    launch.world_mut().insert_resource(drawn);
    launch.step(1);
    assert_eq!(named(&file), format!("{DRAWN}\n"));
    start(&mut launch);
    launch.step(2);
    assert_eq!(seeds(&launch), [DRAWN; 3]);
    assert_eq!(named(&file), format!("{DRAWN}\n"));
    assert_eq!(names(&launch).len(), 15);
    assert_ne!(names(&launch), names(&plain), "other people");
    let _ = std::fs::remove_dir_all(&dir);
}
