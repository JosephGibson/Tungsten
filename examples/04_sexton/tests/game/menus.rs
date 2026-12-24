//! Pause, game over, the saves and the questions in the game's own look
//! (`assets/ui/`, `tools/ui.md`): each opens from the game's file,
//! on the control it should, with every control in the D-pad's reach.

use tungsten::core::UserFolder;
use tungsten::core::ui::{UiKey, Visibility, WidgetId, screen_build};
use tungsten::kit::damage;
use tungsten::testing::UiHarness;

use example_04_sexton::shell::pause::PAUSE;

use super::{
    by_pad, controls, harness, harness_with, in_view, player_entity, press, reached_by_the_pad,
    settle, start, tap, top, user_folder,
};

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
fn with_saving_off_pause_says_why_it_cannot_save() {
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "state_pause");
    for key in ["save", "load"] {
        let slip = keyed(&harness, key);
        assert!(!harness.tree().enabled(slip), "{key}");
        let tree = harness.tree();
        let shown = |id: &&WidgetId| tree.visibility(**id) == Some(Visibility::Visible);
        let says = tree.children(slip).iter().rfind(shown);
        let says = says.map(|id| tree.plain_text(*id));
        assert_eq!(says.as_deref(), Some("saving is off"), "{key}");
        harness.click(slip);
        settle(&mut harness);
        assert_eq!(top(&harness), Some(PAUSE), "{key}: nothing opens");
    }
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
