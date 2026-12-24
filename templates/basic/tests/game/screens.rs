//! The shell's screen files (`assets/ui/screens/`): each fits opened alone
//! as a data screen, the keybindings and the saves are built from theirs,
//! game over keeps its entrance through a reload, and `reads.rs`' table is
//! what the shell's screens hold.

use std::collections::BTreeSet;

use tungsten::WindowSize;
use tungsten::core::ui::{ScreenFile, UiKey, UiScreenRegistry, Visibility, screen_build};
use tungsten::core::{ScaleFactor, UserFolder};
use tungsten::kit::{Hit, damage};
use tungsten::testing::UiHarness;

use tungsten_template_basic::shell::keybindings::KEYBINDINGS;
use tungsten_template_basic::shell::reads::READS;
use tungsten_template_basic::shell::saves::SAVES;
use tungsten_template_basic::shell::settings::{SETTINGS, SettingsView, TABS};

use super::{harness, harness_with, player_entity, press, settle, start, tap, top, user_folder};

/// Each file, opened alone over the title as a data screen, fits at the
/// smallest window a player gets and at a 1920 × 1080 one, at the UI
/// scale 1 and the shell's 75 %.
#[test]
fn every_screen_file_fits() {
    let ids: Vec<String> = harness()
        .world()
        .resource::<UiScreenRegistry>()
        .ids()
        .into_iter()
        .map(str::to_owned)
        .collect();
    assert!(!ids.is_empty());
    for id in ids {
        let mut harness = harness();
        assert!(tungsten::screens::open(harness.world_mut(), &id), "{id}");
        harness.step(12);
        for [width, height] in [[731, 411], [1920, 1080]] {
            harness
                .world_mut()
                .insert_resource(WindowSize { width, height });
            for ui in [1.0, super::shipped_ui_scale()] {
                let world = harness.world_mut();
                world.resource_mut::<ScaleFactor>().set_ui_scale(ui);
                harness.assert_fits(&format!("{id} at {width}x{height}, UI scale {ui}"));
            }
        }
    }
}

/// The keys the front screen's tree holds, and those of its controls, a
/// repeat's row key as `<repeat>/<key>`.
fn keys(harness: &UiHarness) -> [BTreeSet<String>; 2] {
    let tree = harness.tree();
    let mut stack = vec![harness.front_modal().expect("a screen shows")];
    let [mut all, mut controls] = [BTreeSet::new(), BTreeSet::new()];
    while let Some(id) = stack.pop() {
        stack.extend(tree.children(id));
        let Some(key) = tree.key_name(id) else {
            continue;
        };
        let key = match key.split('/').collect::<Vec<_>>()[..] {
            [repeat, _, key] => format!("{repeat}/{key}"),
            _ => key.to_owned(),
        };
        if tree.focusable(id) {
            controls.insert(key.clone());
        }
        all.insert(key);
    }
    [all, controls]
}

/// The keyed controls of the game's own in the shell's screens, which its own
/// Rust acts on: the shell passes them over.
const OWN: [&str; 0] = [];

/// `READS` is what the shell finds in each screen it opens, both ways: each
/// key of a row is in the tree, and each control with a key is in the row or
/// one of [`OWN`]. The game's theme has every name of the last three.
#[test]
fn the_table_of_what_the_shell_reads_is_what_its_screens_hold() {
    let dir = user_folder("reads");
    for (id, reads) in READS {
        let mut harness = harness_with(UserFolder::At(dir.clone()));
        match id {
            "title" => {}
            "settings" => press(&mut harness, "Settings"),
            "keybindings" => {
                press(&mut harness, "Settings");
                press(&mut harness, "Controls");
                press(&mut harness, "Keybindings…");
            }
            "saves" => press(&mut harness, "Load"),
            "pause" => {
                start(&mut harness);
                tap(&mut harness, "state_pause");
            }
            "game_over" => {
                start(&mut harness);
                let player = player_entity(&harness);
                assert_eq!(damage(harness.world_mut(), player, 99.0), Hit::Killed);
                harness.step(30);
                settle(&mut harness);
            }
            _ => {
                let theme = harness.tree().theme();
                for name in reads {
                    let named = match id {
                        "sizes" => !theme.size(name, f32::NAN).is_nan(),
                        "text_styles" => theme.text_style(name).is_some(),
                        _ => theme.look(name).is_some(),
                    };
                    assert!(named, "the theme's {id}: {name}");
                }
                continue;
            }
        }
        let [all, controls] = keys(&harness);
        let read: BTreeSet<String> = reads
            .iter()
            .map(|key| key.split('|').next().unwrap().to_owned())
            .collect();
        let missing: Vec<_> = read.difference(&all).collect();
        assert!(missing.is_empty(), "{id} holds no {missing:?}");
        let unread = controls.difference(&read);
        let unread: Vec<_> = unread.filter(|key| !OWN.contains(&key.as_str())).collect();
        assert!(
            unread.is_empty(),
            "neither {id}'s row nor OWN has {unread:?}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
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
        (KEYBINDINGS, &["Settings", "Controls", "Keybindings…"]),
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

/// The settings screen's tab buttons, in the rail's order, and their bars'
/// visibility.
fn tabs(harness: &UiHarness) -> Vec<(String, Option<Visibility>)> {
    let tree = harness.tree();
    let first = harness.find_key(UiKey::new("display")).expect("the tabs");
    let rail = tree.parent(first).unwrap();
    let bar =
        |tab: &tungsten::core::ui::WidgetId| tree.visibility(*tree.children(*tab).last().unwrap());
    tree.children(rail)
        .iter()
        .map(|tab| (tree.plain_text(*tab), bar(tab)))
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
    let bars: Vec<_> = tabs(&harness).into_iter().map(|(_, bar)| bar).collect();
    assert_eq!(bars[1], Some(Visibility::Visible), "the Audio bar shows");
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
    let bars: Vec<_> = tabs(&harness).into_iter().map(|(_, bar)| bar).collect();
    let (shown, hidden) = (Some(Visibility::Visible), Some(Visibility::Hidden));
    assert_eq!(bars, [shown, hidden, hidden, hidden, hidden]);
}
