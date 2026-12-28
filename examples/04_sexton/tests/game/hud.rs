//! The HUD (SX52's share), as `tools/ui.md` has it in the world: a window a
//! skill, lit as high as its fuel, with the uses it holds; a bead a point of
//! his health; a mark for what is wrong and none for what is well; the signs
//! of the pages, what he has just learned, and beside a thing in his reach
//! what a press would do. What brings each part and how long it stays, and
//! that a click goes through all of them but the signs.

use example_04_sexton::features::hud::{Hud, SIGNS, marks::Mark, prompt::Press};
use example_04_sexton::features::law::eye::EYE;
use example_04_sexton::features::notebook::{self, NOTEBOOK, Notebook};
use example_04_sexton::features::sexton::MOVE_TO;
use example_04_sexton::game;
use example_04_sexton::shell as game_shell;
use example_04_sexton::shell::title::{TITLE, TitleState};
use tungsten::core::assets::AssetRegistry;
use tungsten::core::physics::teleport;
use tungsten::core::ui::{Visibility, WidgetId};
use tungsten::core::{Entity, Transform, Vec2, WorldLabel, WorldLabels};
use tungsten::kit::sim::{add_delta, explain_rate};
use tungsten::kit::{Navigator, Perception, damage};
use tungsten::testing::UiHarness;

use super::{
    at, foe, harness, hud_part, hud_reads, offers, player_entity, press_at, set_value, settle,
    skip_to, start, step_until, tap, top, using, value,
};

/// The name of the picture in the HUD's part `key`: its own or its first.
pub(super) fn picture(harness: &UiHarness, key: &str) -> String {
    let tree = harness.tree();
    let mut stack = vec![hud_part(harness, key).unwrap_or_else(|| panic!("no `{key}`"))];
    while let Some(id) = stack.pop() {
        if let Some(sprite) = tree.image_sprite(id) {
            let sprites = harness.world().resource::<AssetRegistry>();
            return sprites.sprite_name(sprite).unwrap_or_default().to_owned();
        }
        stack.extend(tree.children(id).iter().rev().copied());
    }
    panic!("`{key}` holds no picture");
}

/// The look the HUD's part `key` wears.
pub(super) fn look(harness: &UiHarness, key: &str) -> String {
    let id = hud_part(harness, key).unwrap_or_else(|| panic!("no `{key}`"));
    harness.tree().look(id).unwrap_or_default().to_owned()
}

/// How much of the HUD's part `key` shows, 0 to 1.
fn shown(harness: &UiHarness, key: &str) -> f32 {
    let id = hud_part(harness, key).unwrap_or_else(|| panic!("no `{key}`"));
    let tree = harness.tree();
    match tree.visibility(id) {
        Some(Visibility::Visible) => tree.opacity(id).unwrap_or(1.0),
        _ => 0.0,
    }
}

/// How high the light in the window of the skill in `slot` stands, 0 to 1.
fn light(harness: &UiHarness, slot: &str) -> f32 {
    let cut = hud_part(harness, &format!("skills/{slot}/light")).expect("a light");
    let down = harness.tree().translation(cut).expect("a node").y;
    1.0 - (down - 3.0) / 68.0
}

/// The middle of the HUD's part `key`, in UI units.
fn middle(harness: &UiHarness, key: &str) -> Vec2 {
    let id = hud_part(harness, key).unwrap_or_else(|| panic!("no `{key}`"));
    let rect = harness.rect(id).expect("a box");
    (rect.min + rect.max) * 0.5
}

/// The marks that hang under the law's eye, which has tests of its own: each
/// one's stat, its tile's look and its words.
fn marks(harness: &UiHarness) -> Vec<(String, String, String)> {
    let marks = harness.world().resource::<Hud>().marks.iter();
    let marks = marks.filter(|mark| mark.stat != EYE);
    let row = |mark: &Mark| {
        let tile = look(harness, &format!("marks/{}/tile", mark.stat));
        (mark.stat.clone(), tile, mark.words.clone())
    };
    marks.map(row).collect()
}

/// The words beside a mark, once they stand there whole.
pub(super) fn said(harness: &UiHarness) -> Option<String> {
    let words = hud_part(harness, "said").expect("the words");
    let words = harness.tree().children(words)[0];
    (shown(harness, "said") == 1.0).then(|| harness.tree().plain_text(words))
}

/// Whether he is on his way somewhere.
fn walks(harness: &UiHarness) -> bool {
    let sexton = player_entity(harness);
    let navigator = harness.world().get::<Navigator>(sexton);
    navigator.is_some_and(Navigator::is_on)
}

/// Clicks the HUD's part `key` as he walks by a click: with the mouse's
/// left button.
fn click(harness: &mut UiHarness, key: &str) {
    let at = middle(harness, key);
    harness.pointer_to(at.x, at.y);
    harness.tap_action(MOVE_TO);
}

/// A run a few frames in, all of it well, with the pictures' names known.
fn run() -> UiHarness {
    let mut harness = harness();
    harness
        .harness_mut()
        .note_sprite_sizes(game::MANIFEST)
        .expect("the manifest's pictures");
    start(&mut harness);
    harness.step(10);
    harness
}

#[test]
fn each_fuel_has_a_light_and_a_count_of_its_uses() {
    let mut harness = run();
    // Half his supply and his faith, his flesh whole, no corruption.
    let skills = [
        ("gun", 0.5, vec!["the gun", "6", "Q"]),
        ("saw", 1.0, vec!["the saw", "3", "RMB"]),
        ("rite", 0.5, vec!["the litany", "2", "R"]),
        ("pit", 0.0, vec!["the wrack", "F"]),
    ];
    for (slot, high, says) in &skills {
        assert_eq!(hud_reads(&harness, &format!("skills/{slot}")), *says);
        let light = light(&harness, slot);
        assert!((light - high).abs() < 0.01, "{slot}: {light} of {high}");
    }
    // The hairline of a use: what it leaves, or for the wrack what it adds.
    let left = |harness: &UiHarness, slot: &str| {
        let line = hud_part(harness, &format!("skills/{slot}/next")).expect("a hairline");
        -harness.tree().translation(line).expect("a node").y / 68.0
    };
    assert!((left(&harness, "gun") - 5.0 / 12.0).abs() < 0.01);
    assert!((left(&harness, "pit") - 0.12).abs() < 0.01);

    // A shot: its frame flashes, its light falls and its count with it.
    harness.pointer_to(400.0, 300.0);
    harness.tap_action("skill_gun");
    harness.step(6);
    assert_eq!(look(&harness, "skills/gun/window"), "skill_lit");
    harness.step(40);
    assert_eq!(look(&harness, "skills/gun/window"), "skill");
    assert_eq!(hud_reads(&harness, "skills/gun"), ["the gun", "5", "Q"]);
    assert!((light(&harness, "gun") - 5.0 / 12.0).abs() < 0.01);

    // Not enough: its count red on a dim sign, and no hairline.
    let sexton = player_entity(&harness);
    assert!(add_delta(harness.world_mut(), sexton, "supply", -4.5));
    harness.step(10);
    assert_eq!(hud_reads(&harness, "skills/gun"), ["the gun", "0", "Q"]);
    assert_eq!(look(&harness, "skills/gun/window"), "skill_none");
    let line = hud_part(&harness, "skills/gun/next").expect("a hairline");
    assert_eq!(harness.tree().opacity(line), Some(0.0));
}

#[test]
fn a_refused_skill_says_why() {
    let mut harness = run();
    let sexton = player_entity(&harness);
    assert!(add_delta(harness.world_mut(), sexton, "supply", -6.0));
    harness.step(10);
    assert_eq!(shown(&harness, "foot"), 0.0, "he has not pressed it");
    harness.tap_action("skill_gun");
    harness.step(12);
    assert_eq!(look(&harness, "skills/gun/window"), "skill_no");
    assert_eq!(shown(&harness, "foot"), 1.0);
    assert_eq!(hud_reads(&harness, "foot")[0], "The gun: empty");
    // Its frame stays red for 0.9 s, the line for two.
    harness.step(60);
    assert_eq!(look(&harness, "skills/gun/window"), "skill_none");
    assert_eq!(hud_reads(&harness, "foot")[0], "The gun: empty");
    harness.step(60);
    assert_ne!(hud_reads(&harness, "foot")[0], "The gun: empty");

    // A shot that comes while the frame is red flashes over it.
    harness.tap_action("skill_gun");
    harness.step(6);
    assert_eq!(look(&harness, "skills/gun/window"), "skill_no");
    assert!(add_delta(harness.world_mut(), sexton, "supply", 6.0));
    harness.pointer_to(400.0, 300.0);
    harness.tap_action("skill_gun");
    harness.step(6);
    assert_eq!(look(&harness, "skills/gun/window"), "skill_lit");
}

#[test]
fn a_blow_empties_a_bead_and_the_last_two_are_red() {
    let mut harness = run();
    let sexton = player_entity(&harness);
    let beads = |harness: &UiHarness| {
        let bead = |at| picture(harness, &format!("beads/{at}/bead"));
        (0..5).map(bead).collect::<Vec<_>>()
    };
    assert_eq!(beads(&harness), ["ui_bead"; 5]);
    assert_eq!(shown(&harness, "foot"), 0.0, "all is well");

    damage(harness.world_mut(), sexton, 1.0);
    harness.step(14);
    assert_eq!(shown(&harness, "foot"), 1.0, "a blow brings the foot");
    let [lit, low, off] = ["ui_bead", "ui_bead_low", "ui_bead_off"];
    assert_eq!(beads(&harness), [lit, lit, lit, lit, off]);
    assert_eq!(picture(&harness, "heart"), "ui_sign_body");
    harness.step(60);
    damage(harness.world_mut(), sexton, 2.0);
    harness.step(14);
    assert_eq!(beads(&harness), [low, low, off, off, off]);
    assert_eq!(picture(&harness, "heart"), "ui_sign_body_low");
    // The heart is lit as far as he is whole.
    let heart = hud_part(&harness, "heart").expect("the heart");
    let down = harness.tree().translation(heart).expect("a node").y;
    assert!((down - (2.0 + 0.6 * 38.0)).abs() < 0.01, "{down}");
}

#[test]
fn a_need_is_marked_at_its_band_with_its_time() {
    let mut harness = run();
    let sexton = player_entity(&harness);
    assert_eq!(marks(&harness), [], "what is well has no mark");
    // Hungry at 14:20 as he fasts: said from six hours before.
    skip_to(&mut harness, 1, 8.0);
    harness.step(10);
    assert_eq!(marks(&harness), []);
    skip_to(&mut harness, 1, 8.5);
    harness.step(20);
    let mark = |look: &str, words: &str| ("food".to_owned(), look.to_owned(), words.to_owned());
    assert_eq!(marks(&harness), [mark("mark_noted", "Hungry at 14:20")]);

    // Its words come with it, go after 3.6 s, and come back under the
    // pointer; the tile stays.
    assert_eq!(said(&harness).as_deref(), Some("Hungry at 14:20"));
    harness.step(250);
    assert_eq!(shown(&harness, "said"), 0.0);
    assert_eq!(shown(&harness, "marks/food/tile"), 1.0);
    let at = middle(&harness, "marks/food/tile");
    harness.pointer_to(at.x, at.y);
    harness.step(20);
    assert_eq!(said(&harness).as_deref(), Some("Hungry at 14:20"));
    harness.pointer_to(400.0, 300.0);
    harness.step(30);
    assert_eq!(shown(&harness, "said"), 0.0);

    // In its band: worse, with the time of the next.
    skip_to(&mut harness, 1, 15.0);
    harness.step(20);
    let record = explain_rate(harness.world(), sexton, "food").expect("his food's rate");
    let starving = record.bands[1].at.expect("as he fasts, he starves");
    let (day, hour, minute) = notebook::dated(harness.world(), starving);
    assert_eq!(day, 1);
    let words = format!("Hungry, starving at {hour:02}:{minute:02}");
    let hungry = marks(&harness);
    assert_eq!(hungry[0], mark("mark_mind", &words));
    assert_eq!(said(&harness), Some(words), "it worsened");

    // His corruption by its stage, without a time.
    assert!(add_delta(harness.world_mut(), sexton, "corruption", 0.3));
    harness.step(20);
    let last = marks(&harness).pop().expect("a mark");
    assert_eq!(last.0, "corruption");
    assert_eq!(
        (last.1.as_str(), last.2.as_str()),
        ("mark_mind", "Whispers")
    );
}

#[test]
fn marks_that_come_together_say_their_words_in_turn() {
    let mut harness = run();
    let sexton = player_entity(&harness);
    for need in ["food", "rest"] {
        set_value(&mut harness, sexton, need, 0.2);
    }
    harness.step(30);
    let words = |harness: &UiHarness, at: usize| {
        let mark = marks(harness).get(at).cloned();
        Some(mark.expect("it hangs").2)
    };
    let count = marks(&harness).len();
    assert!(count >= 2, "his spirit's may follow");
    for at in 0..count {
        assert_eq!(said(&harness), words(&harness, at));
        harness.step(228);
    }
    assert_eq!(shown(&harness, "said"), 0.0);
    // One under the pointer speaks at once, though another's turn is on.
    set_value(&mut harness, sexton, "corruption", 0.3);
    harness.step(20);
    assert_eq!(said(&harness).as_deref(), Some("Whispers"));
    // It worsens as it speaks: its new words follow at once.
    set_value(&mut harness, sexton, "corruption", 0.6);
    harness.step(20);
    assert_eq!(shown(&harness, "said"), 1.0);
    assert_ne!(said(&harness).as_deref(), Some("Whispers"));
    let tile = middle(&harness, "marks/rest/tile");
    harness.pointer_to(tile.x, tile.y);
    harness.step(20);
    assert_eq!(said(&harness), words(&harness, 1));
    // And once it heals, the one whose turn it is. The column closes up, so
    // the pointer goes from it, or it would be over the next one's tile.
    harness.pointer_to(400.0, 300.0);
    set_value(&mut harness, sexton, "rest", 1.0);
    harness.step(8);
    assert_eq!(shown(&harness, "said"), 1.0);
    assert_eq!(said(&harness), words(&harness, marks(&harness).len() - 1));
}

#[test]
fn the_foot_comes_with_a_foe_in_sight_and_goes_four_seconds_after() {
    let mut harness = run();
    assert_eq!(shown(&harness, "foot"), 0.0, "at rest the foot is empty");
    let sexton = player_entity(&harness);
    let raider = foe(&mut harness, "raider", Vec2::new(90.0, 0.0));
    step_until(&mut harness, 120, "he sees it", |harness| {
        let sight = harness.world().get::<Perception>(sexton);
        sight.is_some_and(|sight| sight.sees(raider))
    });
    harness.step(20);
    assert_eq!(shown(&harness, "foot"), 1.0);
    harness.world_mut().despawn(raider);
    // No blow of its own keeps the foot.
    super::mend(&mut harness);
    let stayed = step_until(&mut harness, 600, "the foot goes", |harness| {
        shown(harness, "foot") == 0.0
    });
    let secs = stayed as f32 / 60.0;
    assert!((4.0..5.0).contains(&secs), "it stayed {secs} s");

    // The pointer over its place brings it too.
    let at = middle(&harness, "skills/saw/window");
    harness.pointer_to(at.x, at.y);
    harness.step(20);
    assert_eq!(shown(&harness, "foot"), 1.0);
    assert_eq!(look(&harness, "skills/saw/window"), "skill_lit");
}

#[test]
fn a_click_goes_through_to_the_ground_but_on_a_sign() {
    let mut harness = run();
    skip_to(&mut harness, 1, 15.0);
    harness.step(20);
    for key in ["marks/food/tile", "skills/gun/window", "beads"] {
        assert!(!walks(&harness));
        click(&mut harness, key);
        assert!(walks(&harness), "a click over `{key}` walks him");
        example_04_sexton::features::sexton::stop(harness.world_mut());
        harness.step(1);
    }
    // Of the whole HUD the signs alone are the pointer's, and no key is
    // theirs.
    let hud = harness.world().resource::<Hud>().clone();
    let signs = SIGNS.map(|page| hud_part(&harness, &format!("sign_{page}")).expect("a sign"));
    let mut all = vec![hud.root];
    let mut at = 0;
    while let Some(&id) = all.get(at) {
        at += 1;
        all.extend(harness.tree().children(id));
        assert!(!harness.tree().focusable(id), "{id:?} takes the focus");
        // What is hidden has no box.
        let Some(rect) = harness.rect(id) else {
            continue;
        };
        let middle = (rect.min + rect.max) * 0.5;
        let hit = harness.hit(middle.x, middle.y);
        assert!(hit.is_none_or(|hit| signs.contains(&hit)), "{id:?}");
    }
    assert!(at > 60, "every part of it: {at}");

    // Two of them open nothing yet, and none walks him.
    let sign = |page: &str| signs[SIGNS.iter().position(|own| *own == page).unwrap()];
    for page in ["map", "law"] {
        harness.click(sign(page));
        harness.step(12);
        assert_eq!(top(&harness), Some("gameplay"), "{page}");
        assert_eq!(shown(&harness, &format!("name_{page}")), 1.0);
    }
    for (page, state) in [("skills", "skills"), ("notebook", NOTEBOOK)] {
        harness.click(sign(page));
        harness.step(2);
        settle(&mut harness);
        assert_eq!(top(&harness), Some(state));
        assert!(!walks(&harness));
        tap(&mut harness, "ui_cancel");
        settle(&mut harness);
    }
}

/// What the prompt reads, nothing while it does not show.
fn prompt(harness: &UiHarness) -> Vec<String> {
    super::reads(harness, harness.world().resource::<Hud>().prompt)
}

#[test]
fn the_prompt_says_the_deed_and_its_price_or_why_not() {
    let mut harness = run();
    assert_eq!(prompt(&harness), [""; 0], "nothing in his reach");
    let board = offers(&harness, "eat");
    let sexton = player_entity(&harness);
    let by = |harness: &UiHarness, thing: Entity| {
        let centre = tungsten::kit::centre_of(harness.world(), thing).expect("it stands");
        centre + Vec2::new(0.0, 40.0)
    };
    let to = by(&harness, board);
    teleport(harness.world_mut(), sexton, to);
    harness.step(12);
    assert_eq!(
        prompt(&harness),
        ["E", "Eat at the board", "1 meal, 1 hour"]
    );
    // The kit words nothing over the thing, and a tool's words stay.
    let tools = WorldLabel::new("a sheet's", to, "engine_mono", 14.0);
    harness
        .world_mut()
        .resource_mut::<WorldLabels>()
        .push(tools);
    harness.step(1);
    let labels = &harness.harness().draw().expect("a frame").world_labels;
    let words: Vec<&str> = labels.iter().map(|label| &*label.content).collect();
    assert_eq!(words, ["a sheet's"]);

    // An empty board: no deed, and why; the press does nothing.
    let meals = value(&harness, board, "meals");
    assert!(add_delta(harness.world_mut(), board, "meals", -meals));
    harness.step(12);
    assert_eq!(
        prompt(&harness),
        ["E", "Eat at the board", "the board is empty"]
    );
    let offer = harness.world().resource::<Hud>().offer.clone();
    assert_eq!(offer.expect("an offer").press, Press::Cannot);
    harness.tap_action("interact");
    harness.step(2);
    assert_eq!(using(&harness), None);

    // At it, the deed alone; and by the engine its own.
    assert!(add_delta(harness.world_mut(), board, "meals", 5.0));
    harness.step(2);
    press_at(&mut harness, board, "eat");
    harness.step(12);
    assert_eq!(prompt(&harness), ["Eat at the board"]);
    let engine = offers(&harness, "feed");
    let to = by(&harness, engine);
    teleport(harness.world_mut(), sexton, to);
    harness.step(12);
    assert_eq!(prompt(&harness), ["E", "Feed the engine", "2 hours"]);

    // What is owned says whose it is before he takes it.
    let casks = offers(&harness, "take");
    let to = harness.world().get::<Transform>(casks).expect("placed");
    let to = to.position + Vec2::new(0.0, 12.0);
    teleport(harness.world_mut(), sexton, to);
    harness.step(12);
    let take = "Take the engine's tallow";
    assert_eq!(prompt(&harness), ["E", take, "the parish's, 3 supply"]);
    assert!(add_delta(harness.world_mut(), casks, "supply", -4.0));
    harness.step(12);
    let left = ["E", take, "the parish's, nothing is left"];
    assert_eq!(prompt(&harness), left);
    let away = at(&harness) + Vec2::new(300.0, 0.0);
    teleport(harness.world_mut(), sexton, away);
    harness.step(12);
    assert_eq!(prompt(&harness), [""; 0]);
}

#[test]
fn news_comes_with_an_entry_and_its_sign_stays_bright_until_it_is_read() {
    let mut harness = run();
    let sexton = player_entity(&harness);
    assert_eq!(hud_reads(&harness, "news"), [""; 0]);
    assert_eq!(picture(&harness, "sign_notebook"), "ui_sign_notebook_rest");
    assert!(add_delta(harness.world_mut(), sexton, "food", -1.0));
    step_until(&mut harness, 120, "an entry", |harness| {
        !harness.world().resource::<Notebook>().entries.is_empty()
    });
    harness.step(20);
    assert_eq!(
        hud_reads(&harness, "news"),
        ["N", "The Sexton is starving", "felt"]
    );
    assert_eq!(picture(&harness, "sign_notebook"), "ui_sign_notebook");
    harness.step(320);
    assert_eq!(hud_reads(&harness, "news"), [""; 0]);
    assert_eq!(picture(&harness, "sign_notebook"), "ui_sign_notebook");
    super::tap(&mut harness, "notebook");
    super::tap(&mut harness, "notebook");
    assert_eq!(top(&harness), Some("gameplay"));
    harness.step(10);
    assert_eq!(picture(&harness, "sign_notebook"), "ui_sign_notebook_rest");
}

#[test]
fn the_hud_goes_with_the_run() {
    let mut harness = run();
    let hud = harness.world().resource::<Hud>().clone();
    let roots: [WidgetId; 2] = [hud.root, hud.prompt];
    assert!(roots.iter().all(|root| harness.tree().contains(*root)));
    game_shell::goto(harness.world_mut(), TitleState::default());
    settle(&mut harness);
    assert_eq!(top(&harness), Some(TITLE));
    assert!(roots.iter().all(|root| !harness.tree().contains(*root)));
    assert!(harness.world().get_resource::<Hud>().is_none());
}
