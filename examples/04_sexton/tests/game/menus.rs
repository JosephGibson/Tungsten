//! The menus in the game's own look (`assets/ui/`, `tools/ui.md`):
//! the title with New Game, the settings, the key bindings, pause, game
//! over, the saves and the questions. Each opens from the game's file, on
//! the control it should, with every control in the D-pad's reach.

use tungsten::core::ui::{UiKey, Visibility, WidgetId, WidgetKind, screen_build};
use tungsten::core::{
    ActionMap, Binding, GamepadButton, GamepadId, InputState, KeyCode, UserFolder,
};
use tungsten::kit::damage;
use tungsten::screens::CONFIRM;
use tungsten::testing::UiHarness;

use example_04_sexton::shell::keybindings::KEYBINDINGS;
use example_04_sexton::shell::pause::PAUSE;
use example_04_sexton::shell::settings::TABS;
use example_04_sexton::shell::title::TITLE;
use example_04_sexton::shell::{Difficulty, capturing, run};

use super::{
    by_pad, controls, harness, harness_with, in_view, player_entity, press, reached_by_the_pad,
    settle, start, tap, top, user_folder,
};

/// Each tab of the settings by its key, in the rail's order.
const TAB_KEYS: [&str; 5] = ["display", "audio", "interface", "controls", "gameplay"];

/// The front screen is a file's, wears `look` and has each of its controls
/// in the D-pad's reach.
fn own(harness: &mut UiHarness, look: &str, what: &str) {
    let root = harness.front_modal().expect("a screen");
    let revision = screen_build::revision(harness.world(), root);
    assert_eq!(revision, Some(0), "{what}: from its file");
    let tree = harness.tree();
    let mut under = vec![root];
    let mut worn = false;
    while let Some(id) = under.pop() {
        worn |= tree.look(id) == Some(look);
        under.extend(tree.children(id));
    }
    assert!(worn, "{what}: the game's own, on its `{look}`");
    reached_by_the_pad(harness, what);
}

fn keyed(harness: &UiHarness, key: &'static str) -> WidgetId {
    let id = harness.find_key(UiKey::new(key));
    id.unwrap_or_else(|| panic!("nothing keyed '{key}' shows"))
}

/// The words that show in the control keyed `key`, its caption first.
fn words(harness: &UiHarness, key: &'static str) -> Vec<String> {
    let tree = harness.tree();
    let mut under = vec![keyed(harness, key)];
    let mut words = Vec::new();
    while let Some(id) = under.pop() {
        if tree.visibility(id) != Some(Visibility::Visible) {
            continue;
        }
        if tree.kind(id) == Some(WidgetKind::Label) {
            words.push(tree.plain_text(id));
        }
        under.extend(tree.children(id).iter().rev());
    }
    words
}

/// The settings' open tab, the one in the open tab's look.
fn open_tab(harness: &UiHarness) -> usize {
    let open = |key: &&'static str| harness.tree().look(keyed(harness, key)) == Some("tab_open");
    let mut tabs = TAB_KEYS.iter().enumerate();
    let (at, _) = tabs.find(|(_, key)| open(key)).expect("an open tab");
    at
}

/// Presses and lets go of `button` on a pad.
pub(super) fn pad(harness: &mut UiHarness, button: GamepadButton) {
    let (world, pad) = (harness.world_mut(), GamepadId::new(0));
    world
        .resource_mut::<InputState>()
        .gamepad_button_down(pad, button);
    harness.step(1);
    let input = harness.world_mut().resource_mut::<InputState>();
    input.gamepad_button_up(pad, button);
    harness.step(1);
}

/// Opens the key bindings from the title.
fn key_bindings(harness: &mut UiHarness) {
    for name in ["Settings", "Controls", "Key bindings"] {
        press(harness, name);
    }
    assert_eq!(top(harness), Some(KEYBINDINGS));
}

#[test]
fn each_menu_is_the_games_own_and_all_of_it_in_the_pads_reach() {
    let dir = user_folder("own-menus");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    tap(&mut harness, "state_pause");
    own(&mut harness, "column", "pause");
    press(&mut harness, "Save");
    own(&mut harness, "page_menus", "the saves, empty");

    // Up from the deed is the last save in view, wherever the list stands.
    let saves = |harness: &UiHarness| -> Vec<WidgetId> {
        let tree = harness.tree();
        let save = |id: &WidgetId| tree.key_name(*id).is_some_and(|key| key.ends_with("/use"));
        controls(harness).into_iter().filter(save).collect()
    };
    let back = keyed(&harness, "back");
    for first in [0, 9] {
        assert!(harness.focus(saves(&harness)[first]));
        harness.step(1);
        assert!(harness.focus(back));
        harness.tap_action("ui_up");
        let up = harness.tree().focused().expect("a save");
        assert!(in_view(&harness, up));
        let all = saves(&harness);
        let at = all.iter().position(|id| *id == up).expect("a save");
        let under = all.get(at + 1);
        assert!(under.is_none_or(|id| !in_view(&harness, *id)), "row {at}");
    }

    press(&mut harness, "Slot 1");
    own(&mut harness, "page_menus", "the saves, one written");
    press(&mut harness, "Slot 1");
    own(&mut harness, "pane", "a question");
    press(&mut harness, "Cancel");
    tap(&mut harness, "ui_cancel");
    press(&mut harness, "Load");
    own(&mut harness, "page_menus", "the saves to load");
    tap(&mut harness, "ui_cancel");
    press(&mut harness, "Resume");
    let player = player_entity(&harness);
    damage(harness.world_mut(), player, 99.0);
    harness.step(1);
    settle(&mut harness);
    own(&mut harness, "column", "game over");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_title_and_the_settings_are_the_games_own_and_in_the_pads_reach() {
    let mut harness = harness();
    assert_eq!(top(&harness), Some(TITLE));
    own(&mut harness, "page_title", "the title, saving off");
    press(&mut harness, "New Game");
    own(&mut harness, "page_title", "New Game");
    let normal = keyed(&harness, "normal");
    assert_eq!(harness.tree().focused(), Some(normal), "on Normal");
    press(&mut harness, "Back");
    press(&mut harness, "Settings");
    for (tab, key) in TABS.into_iter().zip(TAB_KEYS) {
        press(&mut harness, tab);
        assert_eq!(words(&harness, key), [tab]);
        own(&mut harness, "page_menus", tab);
    }
    press(&mut harness, "Controls");
    press(&mut harness, "Key bindings");
    own(&mut harness, "page_menus", "the key bindings");
}

#[test]
fn a_difficulty_says_its_health_and_starts_the_run_with_it() {
    let mut harness = harness();
    press(&mut harness, "New Game");
    let notes = [
        ("easy", "8 health"),
        ("normal", "5 health"),
        ("hard", "3 health"),
    ];
    for (key, note) in notes {
        assert_eq!(words(&harness, key).last().map(String::as_str), Some(note));
    }
    press(&mut harness, "Hard");
    let difficulty = run(harness.world()).map(|run| run.difficulty);
    assert_eq!(difficulty, Some(Difficulty::Hard));
}

/// Fails unless the slip keyed `key` cannot be pressed and says `why`.
fn refused(harness: &mut UiHarness, key: &'static str, why: &str) {
    let slip = keyed(harness, key);
    assert!(!harness.tree().enabled(slip), "{key}");
    assert_eq!(words(harness, key).last().map(String::as_str), Some(why));
    let before = top(harness);
    harness.click(slip);
    settle(harness);
    assert_eq!(top(harness), before, "{key}: nothing opens");
}

#[test]
fn a_slip_that_cannot_be_pressed_says_why() {
    let mut off = harness();
    refused(&mut off, "continue", "saving is off");
    refused(&mut off, "load", "saving is off");
    start(&mut off);
    tap(&mut off, "state_pause");
    assert_eq!(top(&off), Some(PAUSE));
    refused(&mut off, "save", "saving is off");
    refused(&mut off, "load", "saving is off");

    let dir = user_folder("no-save-yet");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    refused(&mut harness, "continue", "no save yet");
    assert!(harness.tree().enabled(keyed(&harness, "load")));
    let new_game = keyed(&harness, "new_game");
    assert_eq!(harness.tree().focused(), Some(new_game), "the first it can");
    start(&mut harness);
    tap(&mut harness, "state_pause");
    press(&mut harness, "Save");
    press(&mut harness, "Slot 1");
    drop(harness);
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    let first = keyed(&harness, "continue");
    assert_eq!(harness.tree().focused(), Some(first));
    let says = words(&harness, "continue");
    assert_eq!(says, ["Continue", "Slot 1 · just now"]);
    tap(&mut harness, "ui_accept");
    assert!(run(harness.world()).is_some(), "it goes on");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn q_and_e_and_the_shoulders_turn_the_settings_tabs() {
    let mut harness = harness();
    press(&mut harness, "Settings");
    assert_eq!(open_tab(&harness), 0);
    for (key, tab) in [
        (KeyCode::KeyE, 1),
        (KeyCode::KeyE, 2),
        (KeyCode::KeyQ, 1),
        (KeyCode::KeyQ, 0),
        (KeyCode::KeyQ, 4),
    ] {
        harness.tap_key(key);
        assert_eq!(open_tab(&harness), tab, "by {key:?}");
        assert_eq!(
            harness.tree().focused(),
            Some(keyed(&harness, TAB_KEYS[tab]))
        );
    }
    for (button, tab) in [
        (GamepadButton::RightShoulder, 0),
        (GamepadButton::RightShoulder, 1),
        (GamepadButton::LeftShoulder, 0),
    ] {
        pad(&mut harness, button);
        assert_eq!(open_tab(&harness), tab, "by {button:?}");
    }
}

#[test]
fn a_binding_waits_swaps_after_a_question_and_resets() {
    let mut harness = harness();
    key_bindings(&mut harness);
    let bound = |harness: &UiHarness, action: &str| {
        let map = harness.world().resource::<ActionMap>();
        (map.bindings(action).to_vec(), map.shipped(action).to_vec())
    };
    let first = |harness: &UiHarness, action| bound(harness, action).0[0];
    let key = |code| Binding::Key { code };
    let cell = harness.named("Move up Primary").expect("a cell");
    assert_eq!(harness.tree().focused(), Some(cell), "on its first row");
    tap(&mut harness, "ui_accept");
    assert!(capturing(harness.world()));
    let waits = |harness: &UiHarness| harness.tree().look(cell) == Some("key_waiting");
    assert!(waits(&harness), "it looks it");
    assert!(harness.tree().plain_text(cell).starts_with("Press a key"));

    harness.tap_key(KeyCode::ArrowDown);
    settle(&mut harness);
    assert_eq!(top(&harness), Some(CONFIRM), "Move down has it");
    assert_eq!(harness.tree().focused(), Some(keyed(&harness, "no")));
    press(&mut harness, "Swap");
    assert_eq!(top(&harness), Some(KEYBINDINGS));
    assert!(!waits(&harness));
    assert_eq!(first(&harness, "move_up"), key(KeyCode::ArrowDown));
    assert_eq!(first(&harness, "move_down"), key(KeyCode::ArrowUp));
    assert_eq!(harness.tree().plain_text(cell), "Down");

    press(&mut harness, "Reset Move up");
    let (now, shipped) = bound(&harness, "move_up");
    assert_eq!(now, shipped);
    press(&mut harness, "Reset all");
    let (now, shipped) = bound(&harness, "move_down");
    assert_eq!(now, shipped);
}

#[test]
fn a_question_stands_on_its_safe_answer_by_keys_and_by_pad() {
    let ask = |harness: &mut UiHarness| {
        press(harness, "Quit to Title");
        let tree = harness.tree();
        let question = tree.plain_text(keyed(harness, "question"));
        assert!(question.starts_with("Quit to the title?"), "{question}");
        assert_eq!(tree.focused(), Some(keyed(harness, "no")));
        assert!(tree.focus_visible());
        tap(harness, "ui_accept");
        assert_eq!(top(harness), Some(PAUSE), "it was `Stay`");
    };
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "state_pause");
    ask(&mut harness);
    by_pad(&mut harness, ask);
}

#[test]
fn game_overs_slips_slide_in_as_they_appear_and_not_before() {
    let mut harness = harness();
    start(&mut harness);
    let player = player_entity(&harness);
    damage(harness.world_mut(), player, 99.0);
    let retry = UiKey::new("retry");
    let mut frames = 0;
    while harness.find_key(retry).is_none() {
        harness.step(1);
        frames += 1;
        assert!(frames < 200, "the slips never show");
    }
    assert!(frames > 60, "the name comes through first, {frames} frames");
    let from = |harness: &UiHarness| {
        let slip = keyed(harness, "retry");
        harness.tree().translation(slip).expect("a slip").x
    };
    assert!(from(&harness) < -10.0, "{} at first", from(&harness));
    harness.step(30);
    assert_eq!(from(&harness), 0.0, "in place half a second later");
}
