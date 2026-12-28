//! Each screen at the page's own window, 1280 × 720, which is the smallest
//! viewport a player gets, and at 1920 × 1080, where a unit stays a pixel,
//! each at words of 100 and of 200 %: every shown control, enabled or not,
//! lies inside the viewport; a scroll panel must fit, and its rows scroll
//! inside it. Then a matrix of eight windows and scale extremes, box by box.

use example_04_sexton::features::hud::{Hud, SIGNS};
use example_04_sexton::features::law::eye::EYE;
use example_04_sexton::features::law::report::FAVOUR;
use example_04_sexton::features::law::{HERESY, buy, confession, in_force, near, page};
use example_04_sexton::features::parish;
use example_04_sexton::features::skills::page::listed;
use example_04_sexton::shell::capturing;
use tungsten::core::physics::teleport;
use tungsten::core::ui::{UiKey, Visibility};
use tungsten::core::{KeyCode, ScaleFactor, TextNodeStore, UserFolder, Vec2};
use tungsten::kit::sim::add_delta;
use tungsten::kit::{Counters, centre_of, damage, tell};
use tungsten::testing::UiHarness;

use super::{
    body, eye, harness, harness_with, hud_part, hud_reads, law, law_page, notebook, offers,
    player_entity, press, reads, report, set_scales, set_value, settle, skill_page, skip_to, start,
    stat, tap, user_folder, value, warden,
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
    each_size(&mut harness, "New Game");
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

/// Fails on a shown line that is wider than its box, as one that shrinks to
/// its style's floor and is still too long is: [`UiHarness::assert_fits`]
/// holds the boxes alone.
fn assert_lines_fit(harness: &UiHarness, what: &str) {
    let tree = harness.tree();
    let mut stack = tree.roots().to_vec();
    while let Some(id) = stack.pop() {
        if tree.visibility(id) != Some(Visibility::Visible) {
            continue;
        }
        stack.extend(tree.children(id));
        let line = tree.text_node(id).and_then(|node| {
            let metrics = harness.text().committed(node)?;
            Some((metrics.size.x, harness.rect(id)?.width()))
        });
        if let Some((long, wide)) = line {
            let words = tree.plain_text(id);
            assert!(long <= wide + 0.5, "{what}: '{words}', {long} in {wide}");
        }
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
        // Each screen keeps its name to one line.
        let named = |harness: &mut UiHarness, what: &str| {
            let name = harness.find_key(UiKey::new("name"));
            let name = name.unwrap_or_else(|| panic!("{what}: no name"));
            let what = format!("{what}, {entry}");
            harness.assert_fits_one_line(&what, &[name]);
            assert_lines_fit(harness, &what);
        };
        named(&mut harness, "title");
        press(&mut harness, "New Game");
        named(&mut harness, "New Game");
        press(&mut harness, "Back");
        press(&mut harness, "Load");
        named(&mut harness, "load");
        tap(&mut harness, "ui_cancel");
        press(&mut harness, "Settings");
        for tab in example_04_sexton::shell::settings::TABS {
            press(&mut harness, tab);
            named(&mut harness, tab);
        }
        press(&mut harness, "Controls");
        press(&mut harness, "Key bindings");
        named(&mut harness, "key bindings");
        // A cell says the most while it waits, by the keys and by the pad.
        for cell in ["Move up Primary", "Move up Gamepad"] {
            press(&mut harness, cell);
            assert!(capturing(harness.world()), "{cell} waits");
            named(&mut harness, cell);
            harness.wait(5.1);
        }
        tap(&mut harness, "ui_cancel");
        press(&mut harness, "Back");
        start(&mut harness);
        tap(&mut harness, "state_pause");
        named(&mut harness, "pause");
        press(&mut harness, "Save");
        named(&mut harness, "save");
        press(&mut harness, "Slot 1");
        press(&mut harness, "Slot 1");
        harness.assert_fits_one_line(&format!("a question, {entry}"), &[]);
        press(&mut harness, "Cancel");
        tap(&mut harness, "ui_cancel");
        press(&mut harness, "Resume");
        let player = player_entity(&harness);
        damage(harness.world_mut(), player, 99.0);
        harness.step(1);
        settle(&mut harness);
        named(&mut harness, "game over");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn the_hud_and_the_prompt_fit_with_all_of_them_shown() {
    for (window, scales, ..) in MATRIX {
        let entry = format!("{window:?} at {scales:?}");
        let mut harness = harness();
        set_scales(&mut harness, window, scales);
        start(&mut harness);
        // The law's eye on him, his body with one of each mark of its own,
        // every need in its first band, with the time of its second, his
        // corruption at its cap, and a board in his reach.
        skip_to(&mut harness, 2, 6.0);
        body::ails(&mut harness);
        let sexton = player_entity(&harness);
        let cap = f64::from(stat(&harness, "corruption_cap"));
        for (stat, to) in [
            ("food", 0.2),
            ("rest", 0.2),
            ("mood", 0.2),
            ("supply", 2.05),
            ("corruption", cap),
        ] {
            let by = to - value(&harness, sexton, stat);
            assert!(add_delta(harness.world_mut(), sexton, stat, by), "{stat}");
        }
        let board = offers(&harness, "eat");
        let beside = centre_of(harness.world(), board).expect("it stands") + Vec2::new(0.0, 40.0);
        teleport(harness.world_mut(), sexton, beside);
        harness.step(2);
        // The longest line of the foot, with the news over it.
        harness.tap_action("skill_pit");
        harness.step(20);
        let hud = harness.world().resource::<Hud>().clone();
        let says = |harness: &UiHarness, words: &str| {
            let read = [hud.root, hud.prompt].map(|root| reads(harness, root));
            let said = read.iter().flatten().any(|read| read.starts_with(words));
            assert!(said, "{entry}: no '{words}' in {read:?}");
        };
        for words in ["The wrack: nothing left to give", "Eat at the board"] {
            says(&harness, words);
        }
        assert_eq!(hud.marks.len(), 9, "{:?}", hud.marks);
        assert_eq!(hud.marks[0].stat, EYE, "the law's over them all");
        assert_ne!(hud_reads(&harness, "news"), [""; 0]);
        harness.assert_fits(&format!("the HUD, {entry}"));
        assert_lines_fit(&harness, &format!("the HUD, {entry}"));
        // A mark's own words under the pointer, ahead of the one that speaks.
        for mark in &hud.marks {
            let tile = hud_part(&harness, &format!("marks/{}/tile", mark.stat)).expect("a tile");
            harness.hover(tile);
            harness.step(12);
            let live = harness.world().resource::<Hud>().marks.clone();
            let live = live.iter().find(|live| live.stat == mark.stat);
            says(&harness, &live.expect("it hangs").words);
            harness.assert_fits(&format!("the HUD, over `{}`, {entry}", mark.stat));
            // They hang beside their tile by a shift the fit does not see.
            let said = hud_part(&harness, "said").expect("its words");
            let (at, by) = (harness.rect(said), harness.tree().translation(said));
            let (at, by) = (at.expect("laid"), by.unwrap_or_default().y);
            let foot = harness.rect(hud.root).expect("the page").max.y - 12.0;
            assert!(
                at.min.y + by >= 12.0 && at.max.y + by <= foot,
                "{entry}: `{}` {at:?} by {by}",
                mark.stat
            );
        }
        // And each sign's name, which stands where the news did.
        for page in SIGNS {
            let sign = hud_part(&harness, &format!("sign_{page}")).expect("a sign");
            harness.hover(sign);
            harness.step(12);
            assert_ne!(hud_reads(&harness, &format!("name_{page}")), [""; 0]);
            harness.assert_fits(&format!("the HUD, over `{page}`, {entry}"));
            assert_lines_fit(&harness, &format!("the HUD, over `{page}`, {entry}"));
        }
    }
}

#[test]
fn the_laws_mark_fits_with_its_words() {
    for (window, scales, ..) in MATRIX {
        let entry = format!("{window:?} at {scales:?}");
        let (mut harness, seer) = eye::watched("machine");
        set_scales(&mut harness, window, scales);
        // The longest offence, seen and then sought for, and an arrest's words.
        let sexton = player_entity(&harness);
        let number = law::act_seen(&mut harness, "machine", sexton, seer);
        for says in [
            "Seen: too much machine",
            "Sought for too much machine",
            "Sought for the stocks",
        ] {
            harness.step(20);
            let tile = hud_part(&harness, "marks/eye/tile").expect("the law's mark");
            harness.hover(tile);
            harness.step(12);
            let what = format!("`{says}`, {entry}");
            assert_eq!(hud_reads(&harness, "said"), [says], "{entry}");
            harness.assert_fits(&what);
            assert_lines_fit(&harness, &what);
            let said = hud_part(&harness, "said").expect("its words");
            let (at, by) = (harness.rect(said), harness.tree().translation(said));
            let (at, by) = (at.expect("laid"), by.unwrap_or_default().y);
            assert!(at.min.y + by >= 12.0, "{what}: {at:?} by {by}");
            if says.starts_with("Seen") {
                let warden = warden(&harness);
                assert!(tell(harness.world_mut(), seer, warden, number));
            } else {
                let counters = harness.world_mut().get_mut::<Counters>(sexton);
                counters.expect("counters").set(HERESY, 3);
            }
        }
    }
}

#[test]
fn the_notebook_fits_with_its_causes_standing() {
    for (window, scales, ..) in MATRIX {
        let mut harness = harness();
        set_scales(&mut harness, window, scales);
        let all = notebook::written(&mut harness);
        // The deepest causes, the most, and the longest list.
        for event in [all.confronted, all.starving, all.many[0]] {
            notebook::newest(&mut harness, event);
            notebook::opened(&mut harness);
            for by in ["day", "person"] {
                // Until the last of them is lit.
                harness.step(60);
                let what = format!("event {event} by {by}, {window:?} at {scales:?}");
                harness.assert_fits(&what);
                assert_lines_fit(&harness, &what);
                assert!(notebook::causes_stand(&harness), "{what}");
                tap(&mut harness, "page_sort");
            }
            tap(&mut harness, "notebook");
        }
    }
}

#[test]
fn the_notebook_fits_with_its_deed() {
    for (window, scales, ..) in MATRIX {
        let (mut harness, ..) = report::seen_stealing();
        set_scales(&mut harness, window, scales);
        for price in ["only with a Warden by", "+1 favour"] {
            notebook::opened(&mut harness);
            // Until its cause is lit.
            harness.step(60);
            let what = format!("`{price}`, {window:?} at {scales:?}");
            assert_eq!(notebook::says(&harness, "deeds"), ["Tell the law", price]);
            harness.assert_fits(&what);
            assert_lines_fit(&harness, &what);
            assert!(notebook::causes_stand(&harness), "{what}");
            tap(&mut harness, "notebook");
            report::by_the_law(&mut harness);
        }
    }
}

#[test]
fn the_skills_page_fits_with_each_skill_on_its_glass() {
    for (window, scales, ..) in MATRIX {
        let mut harness = harness();
        set_scales(&mut harness, window, scales);
        start(&mut harness);
        super::to_site(&mut harness);
        super::quiet_site(&mut harness);
        // Its longest: a foe in his sight, which adds why nothing is set.
        super::foe(&mut harness, "starveling", Vec2::new(150.0, 0.0));
        harness.step(30);
        tap(&mut harness, "skills");
        settle(&mut harness);
        harness.step(40);
        for slot in ["gun", "saw", "rite", "pit"] {
            let group = harness.front_modal().and_then(|page| {
                let tree = harness.tree();
                tree.find_key(page, UiKey::new(&format!("groups/{slot}")))
            });
            harness.click(group.expect("a group"));
            harness.step(20);
            let slots = parish::data(harness.world()).expect("it").skills.clone();
            let slot = slots.iter().find(|own| own.slot == slot).expect("a slot");
            for skill in listed(harness.world(), slot) {
                let page = harness.front_modal().expect("the page");
                let entry = UiKey::new(&format!("entries/{skill}"));
                let entry = harness.tree().find_key(page, entry).expect("an entry");
                harness.click(entry);
                harness.step(20);
                let what = format!("{skill}, {window:?} at {scales:?}");
                harness.assert_fits(&what);
                assert_lines_fit(&harness, &what);
            }
        }
    }
}

#[test]
fn the_law_page_fits_with_each_edict_on_its_glass() {
    for (window, scales, ..) in MATRIX {
        let mut harness = harness();
        set_scales(&mut harness, window, scales);
        start(&mut harness);
        harness.step(2);
        // Half of them in force, one with a licence of his for it, and all but
        // enough held against him.
        for edict in ["marks", "gate", "machine", "curfew"] {
            super::edicts::enact(&mut harness, edict);
        }
        let warden = report::by_the_law(&mut harness);
        law_page::owed(&mut harness, FAVOUR, 13);
        law_page::owed(&mut harness, HERESY, 2);
        assert!(buy(harness.world_mut(), "machine"));
        for law_near in [true, false] {
            if !law_near {
                let far = super::at(&harness) + Vec2::new(400.0, 0.0);
                teleport(harness.world_mut(), warden, far);
                harness.step(30);
                assert_eq!(near(harness.world()), None);
            }
            law_page::opened(&mut harness);
            for id in page::listed(harness.world()) {
                // Until its cause is lit.
                harness.step(60);
                let what = format!("{id}, {window:?} at {scales:?}");
                assert_eq!(notebook::on(&harness), format!("entries/{id}"));
                harness.assert_fits(&what);
                assert_lines_fit(&harness, &what);
                let stands = in_force(harness.world(), &id);
                assert_eq!(notebook::causes_stand(&harness), stands, "{what}");
                skill_page::go(&mut harness, KeyCode::ArrowDown);
            }
            tap(&mut harness, "law");
            settle(&mut harness);
        }
    }
}

#[test]
fn confession_fits_with_sixteen_sins() {
    for (window, scales, ..) in MATRIX {
        let mut harness = harness();
        set_scales(&mut harness, window, scales);
        start(&mut harness);
        harness.step(2);
        super::confession::sixteen(&mut harness);
        let entry = format!("{window:?} at {scales:?}");
        // Each on the glass, with none held back and then with every other,
        // one of which was known.
        for held in [false, true] {
            super::confession::opened(&mut harness);
            if held {
                // It opens on the newest he has yet to answer for.
                skill_page::go(&mut harness, KeyCode::ArrowUp);
            }
            for sin in confession::sins(harness.world()) {
                // Until its words have come in.
                harness.step(20);
                let what = format!("{}, {held}, {entry}", sin.key());
                assert_eq!(notebook::on(&harness), format!("entries/{}", sin.key()));
                harness.assert_fits(&what);
                assert_lines_fit(&harness, &what);
                skill_page::go(&mut harness, KeyCode::ArrowDown);
            }
            tap(&mut harness, "ui_cancel");
            if !held {
                super::confession::known(&mut harness);
                for sin in confession::sins(harness.world()).iter().step_by(2) {
                    confession::hold_back(harness.world_mut(), sin);
                }
                assert_eq!(confession::stands(harness.world()), "caught");
            }
        }
        // And with none left, however he stands.
        for sin in confession::sins(harness.world()) {
            assert!(confession::confess(harness.world_mut(), &sin));
        }
        skip_to(&mut harness, 2, 5.0);
        for (bears, stands) in [(0.0, "none"), (0.6, "marks"), (0.4, "absolved")] {
            let sexton = player_entity(&harness);
            set_value(&mut harness, sexton, "corruption", bears);
            super::confession::opened(&mut harness);
            harness.step(20);
            assert_eq!(confession::stands(harness.world()), stands);
            let what = format!("{stands}, {entry}");
            harness.assert_fits(&what);
            assert_lines_fit(&harness, &what);
            tap(&mut harness, "ui_cancel");
        }
    }
}

#[test]
fn the_key_bindings_scroll_no_further_than_their_words_ask() {
    let mut harness = harness();
    set_scales(&mut harness, [1280, 720], [1.0, 1.0, 1.0]);
    press(&mut harness, "Settings");
    press(&mut harness, "Controls");
    press(&mut harness, "Key bindings");
    harness.layout();
    let range = |harness: &UiHarness| {
        let rows = harness.find_key(UiKey::new("keys")).expect("the rows");
        let tree = harness.tree();
        let list = tree.parent(rows).expect("their list");
        tree.scroll_max(list).expect("a scroll")
    };
    let as_shipped = range(&harness);
    set_scales(&mut harness, [1280, 720], [1.75, 1.0, 1.0]);
    assert_eq!(range(&harness), as_shipped, "a page takes no OS scale");
    set_scales(&mut harness, [1280, 720], [1.0, 1.0, 2.0]);
    assert!(range(&harness) > as_shipped, "further at words of 200 %");
}
