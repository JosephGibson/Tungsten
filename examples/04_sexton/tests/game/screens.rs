//! The shell's screen files (`assets/ui/screens/`): each fits opened alone
//! as a data screen, the keybindings and the saves are built from theirs,
//! and game over keeps its entrance through a reload.

use tungsten::core::UserFolder;
use tungsten::core::ui::{ScreenFile, UiKey, UiScreenRegistry, Visibility, screen_build};
use tungsten::kit::{Hit, damage};
use tungsten::testing::UiHarness;

use example_04_sexton::shell::keybindings::KEYBINDINGS;
use example_04_sexton::shell::saves::SAVES;
use example_04_sexton::shell::settings::{SETTINGS, SettingsView, TABS};

use super::{
    harness, harness_with, player_entity, press, set_scales, settle, start, tap, top, user_folder,
};

/// Each file a data screen opens, alone over the title, fits at the page's
/// own window and at a 1920 × 1080 one, at words of 100 and 200 %. The
/// HUD's four are none, and `fit.rs` holds them in play.
#[test]
fn every_screen_file_fits() {
    let title = harness();
    let files = title.world().resource::<UiScreenRegistry>().ids();
    let (screens, others): (Vec<&str>, Vec<&str>) = files
        .into_iter()
        .partition(|id| tungsten::screens::refusal(title.world(), id).is_none());
    assert_eq!(others, ["foe", "hud", "prompt", "windows"]);
    assert!(!screens.is_empty());
    for id in screens {
        let mut harness = harness();
        assert!(tungsten::screens::open(harness.world_mut(), id), "{id}");
        harness.step(12);
        for window in [[1280, 720], [1920, 1080]] {
            for words in [1.0, 2.0] {
                set_scales(&mut harness, window, [1.0, 1.0, words]);
                harness.assert_fits(&format!("{id} at {window:?}, words at {words}"));
            }
        }
    }
}

/// Screen file `id` with `from` written as `to`, reloaded into its open
/// screens as a save of it would be.
fn reload_file(harness: &mut UiHarness, id: &str, from: &str, to: &str) {
    let text = std::fs::read_to_string(format!("assets/ui/screens/{id}.json")).unwrap();
    let file = ScreenFile::from_json(&text.replace(from, to)).expect("still a screen");
    let world = harness.world_mut();
    world.resource_mut::<UiScreenRegistry>().insert(id, file);
    screen_build::reload(world, id);
}

fn reload(harness: &mut UiHarness, from: &str, to: &str) {
    reload_file(harness, "game_over", from, to);
}

/// The visibility of game over's card, shown or hidden.
fn card(harness: &UiHarness) -> Option<Visibility> {
    let tree = harness.tree();
    tree.visibility(tree.find_key(harness.front_modal()?, UiKey::new("card"))?)
}

#[test]
fn a_game_over_reload_during_its_entrance_still_reveals_its_buttons() {
    let mut harness = harness();
    start(&mut harness);
    let player = player_entity(&harness);
    assert_eq!(damage(harness.world_mut(), player, 99.0), Hit::Killed);
    harness.step(30);
    assert_eq!(
        card(&harness),
        Some(Visibility::Hidden),
        "the entrance runs"
    );
    reload(&mut harness, "Retry", "Try Again");
    harness.step(1);
    assert_eq!(
        card(&harness),
        Some(Visibility::Hidden),
        "the new card waits"
    );
    settle(&mut harness);
    assert_eq!(card(&harness), Some(Visibility::Visible));
    let again = harness.find("Try Again").expect("the reloaded button");
    assert_eq!(harness.tree().focused(), Some(again));

    // After the entrance a reload keeps the buttons shown.
    reload(&mut harness, "Retry", "Retry once more");
    harness.step(1);
    assert_eq!(card(&harness), Some(Visibility::Visible));
    assert!(harness.find("Retry once more").is_some());
}

#[test]
fn the_key_bindings_and_the_saves_are_built_from_their_files() {
    let dir = user_folder("from-files");
    let ways: [(&str, &[&str]); 2] = [
        (KEYBINDINGS, &["Settings", "Controls", "Key bindings"]),
        (SAVES, &["Load"]),
    ];
    for (id, way) in ways {
        let mut harness = harness_with(UserFolder::At(dir.clone()));
        for name in way {
            press(&mut harness, name);
        }
        assert_eq!(top(&harness), Some(id));
        let root = harness.front_modal().expect("a screen");
        assert_eq!(
            screen_build::revision(harness.world(), root),
            Some(0),
            "{id}: a file's"
        );
        // A save of the file shows on the open screen, and its keys act.
        reload_file(&mut harness, id, "\"Back\"", "\"Leave\"");
        harness.step(1);
        press(&mut harness, "Leave");
        assert_ne!(top(&harness), Some(id), "{id}: closed");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The settings screen's tabs, in the rail's order, and whether each wears
/// the open one's look.
fn tabs(harness: &UiHarness) -> Vec<(String, bool)> {
    let tree = harness.tree();
    let first = harness.find_key(UiKey::new("display")).expect("the tabs");
    let rail = tree.parent(first).unwrap();
    tree.children(rail)
        .iter()
        .map(|tab| (tree.plain_text(*tab), tree.look(*tab) == Some("tab_open")))
        .collect()
}

#[test]
fn the_settings_files_tabs_are_the_shells_tabs() {
    let mut harness = harness();
    press(&mut harness, "Settings");
    let captions: Vec<String> = tabs(&harness)
        .into_iter()
        .map(|(caption, _)| caption)
        .collect();
    assert_eq!(captions, TABS);
}

#[test]
fn a_settings_reload_keeps_its_tab_and_focus() {
    let mut harness = harness();
    press(&mut harness, "Settings");
    tap(&mut harness, "ui_next");
    let master = harness
        .find_key(UiKey::new("master"))
        .expect("the Audio tab");
    assert!(harness.focus(master));
    reload_file(&mut harness, "settings", "\"Master\"", "\"Main\"");
    harness.step(1);
    let reloaded = harness
        .find_key(UiKey::new("master"))
        .expect("the Audio tab still");
    assert_ne!(reloaded, master, "rebuilt");
    assert_eq!(harness.tree().focused(), Some(reloaded), "focus by its key");
    assert_eq!(harness.tree().accessible_name(reloaded), Some("Main"));
    assert!(
        harness.find_key(UiKey::new("window_mode")).is_none(),
        "Display hides"
    );
    let open: Vec<bool> = tabs(&harness).into_iter().map(|(_, open)| open).collect();
    assert_eq!(open, [false, true, false, false, false], "Audio is open");
}

#[test]
fn a_settings_file_opens_alone_on_its_first_tab() {
    let mut harness = harness();
    assert!(tungsten::screens::open(harness.world_mut(), "settings"));
    harness.step(12);
    assert!(
        !harness.world().has_resource::<SettingsView>(),
        "no SettingsState entered"
    );
    let stack = harness.world().resource::<tungsten::StateStack>();
    assert_eq!(
        stack.active_id(),
        Some(SETTINGS),
        "a data screen, by the file's ID"
    );
    assert!(harness.find_key(UiKey::new("window_mode")).is_some());
    for hidden in ["master", "ui_scale", "keybindings", "difficulty"] {
        assert!(harness.find_key(UiKey::new(hidden)).is_none(), "{hidden}");
    }
    let open: Vec<bool> = tabs(&harness).into_iter().map(|(_, open)| open).collect();
    assert_eq!(open, [true, false, false, false, false]);
}
