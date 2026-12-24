//! Each screen at the page's own window, 1280 × 720, which is the smallest
//! viewport a player gets, and at 1920 × 1080, where a unit stays a pixel,
//! each at words of 100 and of 200 %: every shown control, enabled or not,
//! lies inside the viewport; a scroll panel must fit, and its rows scroll
//! inside it. Then a matrix of eight windows and scale extremes, box by box.

use tungsten::core::ui::{Visibility, WidgetId};
use tungsten::core::{ScaleFactor, UserFolder};
use tungsten::kit::damage;
use tungsten::testing::UiHarness;

use super::{
    harness, harness_with, player_entity, press, set_scales, settle, start, tap, user_folder,
};

const SIZES: [[u32; 2]; 2] = [[1280, 720], [1920, 1080]];

/// Lays the tree out at `size` and checks every focusable widget's box, at
/// the words' own size and at twice it, their most.
fn assert_fits(harness: &mut UiHarness, size: [u32; 2], what: &str) {
    for words in [1.0, 2.0] {
        set_scales(harness, size, [1.0, 1.0, words]);
        let tree = harness.tree();
        let factor = harness.world().resource::<ScaleFactor>().get();
        let [width, height] = size.map(|side| side as f32 / factor);
        let mut checked = 0;
        let mut stack: Vec<_> = tree.roots().to_vec();
        while let Some(id) = stack.pop() {
            // A hidden or collapsed widget takes its subtree off the screen.
            if tree.visibility(id) != Some(Visibility::Visible) {
                continue;
            }
            // A scroll panel clips its rows: the panel must fit, they scroll.
            let scrolls = tree.scroll_max(id).is_some();
            if !scrolls {
                stack.extend(tree.children(id).iter().copied());
            }
            if !tree.focusable(id) && !scrolls {
                continue;
            }
            let rect = harness.rect(id).expect("a focusable widget has a box");
            assert!(
                rect.min.x >= 0.0
                    && rect.min.y >= 0.0
                    && rect.max.x <= width
                    && rect.max.y <= height,
                "{what} at {size:?}, words at {words}: {:?} at {rect:?}",
                tree.accessible_name(id)
            );
            checked += 1;
        }
        assert!(checked > 0, "{what}: nothing focusable");
    }
}

fn each_size(harness: &mut UiHarness, what: &str) {
    for size in SIZES {
        assert_fits(harness, size, what);
    }
}

#[test]
fn the_title_and_its_picker_fit() {
    let mut harness = harness();
    each_size(&mut harness, "title");
    press(&mut harness, "New Game");
    each_size(&mut harness, "difficulty picker");
}

#[test]
fn pause_fits() {
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "state_pause");
    each_size(&mut harness, "pause");
}

#[test]
fn game_over_fits() {
    let mut harness = harness();
    start(&mut harness);
    let player = player_entity(&harness);
    damage(harness.world_mut(), player, 99.0);
    harness.step(1);
    settle(&mut harness);
    each_size(&mut harness, "game over");
}

#[test]
fn the_saves_screen_fits_in_both_modes() {
    let dir = user_folder("fit-saves");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    press(&mut harness, "Load");
    each_size(&mut harness, "load");
    tap(&mut harness, "ui_cancel");
    start(&mut harness);
    tap(&mut harness, "state_pause");
    press(&mut harness, "Save");
    each_size(&mut harness, "save");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_settings_tab_fits() {
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "state_pause");
    press(&mut harness, "Settings");
    for tab in example_04_sexton::shell::settings::TABS {
        press(&mut harness, tab);
        each_size(&mut harness, tab);
    }
}

/// A row of [`MATRIX`].
type Case = ([u32; 2], [f32; 3], [f32; 2], f32);

/// The matrix: the window, the OS, UI and text scales, and what they give
/// under the game's page (`ui.page`, 1280 × 720): the viewport in UI units,
/// where a unit is a whole number of pixels or, in a window smaller than
/// the page, a part of one, whatever the OS scale; and the words' scale,
/// the UI scale times the text scale, held from 0.5 to 2.
const MATRIX: [Case; 8] = [
    ([1280, 720], [1.75, 1.0, 1.0], [1280.0, 720.0], 1.0),
    ([1280, 720], [1.75, 2.0, 2.0], [1280.0, 720.0], 2.0),
    ([1280, 720], [1.0, 0.5, 0.5], [1280.0, 720.0], 0.5),
    ([1024, 576], [1.0, 1.0, 2.0], [1280.0, 720.0], 2.0),
    ([1920, 1080], [1.0, 2.0, 0.5], [1920.0, 1080.0], 1.0),
    ([2560, 1440], [1.75, 0.5, 1.0], [1280.0, 720.0], 0.5),
    ([3840, 2160], [1.0, 1.0, 1.0], [1280.0, 720.0], 1.0),
    ([3840, 2160], [1.0, 2.0, 2.0], [1280.0, 720.0], 2.0),
];

/// The title's name and game over's "YOU DIED": each first in its root's
/// first child (the title's card, game over's band), kept to one line by
/// the fit rules wherever shown.
fn one_liners(harness: &UiHarness) -> Vec<WidgetId> {
    let tree = harness.tree();
    let first = |root: &WidgetId| {
        let card = *tree.children(*root).first()?;
        let label = *tree.children(card).first()?;
        let text = tree.plain_text(label);
        (text == super::info().title || text == "YOU DIED").then_some(label)
    };
    tree.roots().iter().filter_map(first).collect()
}

#[test]
fn every_screen_fits_at_the_scale_extremes() {
    for (window, scales, expected, words) in MATRIX {
        let dir = user_folder("fit-extremes");
        let mut harness = harness_with(UserFolder::At(dir.clone()));
        set_scales(&mut harness, window, scales);
        let viewport = {
            let scale = harness.world().resource::<ScaleFactor>().get();
            [window[0] as f32 / scale, window[1] as f32 / scale]
        };
        let entry = format!("{window:?} at {scales:?}");
        assert!(
            (viewport[0] - expected[0]).abs() < 0.5 && (viewport[1] - expected[1]).abs() < 0.5,
            "{entry}: {viewport:?}"
        );
        assert_eq!(harness.tree().text_scale(), words, "{entry}: the words");
        let check = |harness: &mut UiHarness, what: &str| {
            let labels = one_liners(harness);
            harness.assert_fits_one_line(&format!("{what}, {entry}"), &labels);
        };
        check(&mut harness, "title");
        press(&mut harness, "New Game");
        check(&mut harness, "difficulty picker");
        press(&mut harness, "Back");
        press(&mut harness, "Load");
        check(&mut harness, "load");
        tap(&mut harness, "ui_cancel");
        press(&mut harness, "Settings");
        for tab in example_04_sexton::shell::settings::TABS {
            press(&mut harness, tab);
            check(&mut harness, tab);
        }
        press(&mut harness, "Controls");
        press(&mut harness, "Keybindings…");
        check(&mut harness, "keybindings");
        tap(&mut harness, "ui_cancel");
        press(&mut harness, "Back");
        start(&mut harness);
        tap(&mut harness, "state_pause");
        check(&mut harness, "pause");
        press(&mut harness, "Save");
        check(&mut harness, "save");
        press(&mut harness, "Slot 1");
        press(&mut harness, "Slot 1");
        check(&mut harness, "a confirm");
        press(&mut harness, "Cancel");
        tap(&mut harness, "ui_cancel");
        press(&mut harness, "Resume");
        let player = player_entity(&harness);
        damage(harness.world_mut(), player, 99.0);
        harness.step(1);
        settle(&mut harness);
        check(&mut harness, "game over");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn the_keybindings_card_scrolls_only_when_it_must() {
    let mut harness = harness();
    set_scales(&mut harness, [1280, 720], [1.0, 1.0, 1.0]);
    press(&mut harness, "Settings");
    press(&mut harness, "Controls");
    press(&mut harness, "Keybindings…");
    let card = |harness: &UiHarness| {
        let tree = harness.tree();
        let root = tree
            .roots()
            .iter()
            .rev()
            .copied()
            .find(|root| tree.modal(*root));
        *tree.children(root.unwrap()).first().unwrap()
    };
    harness.layout();
    let range = |harness: &UiHarness| harness.tree().scroll_max(card(harness)).unwrap();
    let as_shipped = range(&harness);
    set_scales(&mut harness, [1280, 720], [1.75, 1.0, 1.0]);
    assert_eq!(range(&harness), as_shipped, "a page takes no OS scale");
    set_scales(&mut harness, [1280, 720], [1.0, 1.0, 2.0]);
    assert!(range(&harness) > as_shipped, "further at words of 200 %");
}
