use std::path::PathBuf;

use tungsten_core::save::{capture_world, restore_world};
use tungsten_core::ui::{ScreenFile, UiKey};
use tungsten_core::{Config, Entity, KeyCode};

use super::*;
use crate::App;
use crate::kit::{
    Barks, Counters, Cutscene, Flags, KitPlugins, Quest, Quests, cutscene, talk as start_talk,
};
use crate::screens::ScreensPlugin;
use crate::state::StateStack;
use crate::testing::UiHarness;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/story")
}

/// A harness with the kit, the screens and the box, its portraits interned,
/// the story fixture loaded when `file`, else its data alone; a keeper and
/// a warden.
fn rig(file: bool) -> (UiHarness, Entity, Entity) {
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.add_plugins(KitPlugins::set());
    app.add_plugin(ScreensPlugin);
    app.add_plugin(StoryUiPlugin);
    app.world_mut()
        .resource_mut::<AssetRegistry>()
        .intern_sprites(["keeper_face", "keeper_worried"]);
    let mut harness = UiHarness::new(app);
    harness
        .harness_mut()
        .load_manifest(fixture().join("manifest.json"))
        .expect("the story fixture loads");
    if !file {
        let mut registry = UiScreenRegistry::new();
        std::mem::swap(
            harness.world_mut().resource_mut::<UiScreenRegistry>(),
            &mut registry,
        );
    }
    let world = harness.world_mut();
    let keeper = world.spawn();
    let warden = world.spawn();
    (harness, keeper, warden)
}

/// The talk started and the box's slide in finished.
fn talking(harness: &mut UiHarness, keeper: Entity, warden: Entity) {
    assert!(start_talk(
        harness.world_mut(),
        "keeper.evening",
        keeper,
        warden
    ));
    harness.step(12);
}

fn top(harness: &UiHarness) -> Option<&'static str> {
    harness.world().resource::<StateStack>().active_id()
}

fn line(harness: &UiHarness) -> Option<String> {
    let talk = harness.world().resource::<Dialogue>().current()?;
    Some(talk.line()?.text().to_owned())
}

fn tap(harness: &mut UiHarness, key: KeyCode) {
    harness.key_down(key);
    harness.step(1);
    harness.key_up(key);
    harness.step(1);
}

/// The box's line node, keyed `text`.
fn text_node(harness: &UiHarness) -> WidgetId {
    harness
        .find_key(UiKey::new(TEXT_KEY))
        .expect("the line node")
}

fn shown(harness: &UiHarness) -> Option<u32> {
    harness.world().resource::<DialogueBoxView>().revealing()
}

/// Presses Accept until the line is whole.
fn reveal_whole(harness: &mut UiHarness) {
    if shown(harness).is_some() {
        tap(harness, KeyCode::Enter);
    }
    assert_eq!(shown(harness), None, "whole");
}

#[test]
fn a_talk_opens_the_box_and_its_end_pops_it() {
    let (mut harness, keeper, warden) = rig(true);
    harness.step(2);
    assert_ne!(top(&harness), Some(DIALOGUE_SCREEN), "no talk, no box");
    talking(&mut harness, keeper, warden);
    assert_eq!(top(&harness), Some(DIALOGUE_SCREEN));
    assert!(harness.world().resource::<DialogueBoxView>().up());
    assert!(harness.shows("Old Tamsin"), "the speaker's name bound");
    Dialogue::end(harness.world_mut());
    harness.step(12);
    assert_ne!(top(&harness), Some(DIALOGUE_SCREEN), "the end popped it");
    assert!(!harness.world().resource::<DialogueBoxView>().up());
}

#[test]
fn accept_shows_the_rest_then_advances() {
    let (mut harness, keeper, warden) = rig(true);
    talking(&mut harness, keeper, warden);
    assert_eq!(line(&harness).as_deref(), Some("Evening, warden."));
    assert!(shown(&harness).is_some(), "still revealing after 12 frames");
    tap(&mut harness, KeyCode::Enter);
    assert_eq!(shown(&harness), None, "the rest shown");
    assert_eq!(
        line(&harness).as_deref(),
        Some("Evening, warden."),
        "not advanced yet"
    );
    tap(&mut harness, KeyCode::Enter);
    assert_eq!(line(&harness).as_deref(), Some("Cold tonight."));
    assert!(shown(&harness).is_some(), "a new line reveals again");
}

#[test]
fn the_reveal_climbs_at_the_speakers_pace_and_lays_out_once_a_line() {
    let (mut harness, keeper, warden) = rig(true);
    harness.harness_mut().set_dt(1.0 / 60.0);
    talking(&mut harness, keeper, warden);
    let text = text_node(&harness);
    let before = harness.layout_totals();
    let start = shown(&harness).expect("revealing");
    harness.step(9);
    let after = shown(&harness).expect("still revealing: 16 characters at 40 a second");
    assert!(
        (5..=7).contains(&(after - start)),
        "0.15 s at 40 a second: {start} → {after}"
    );
    let count = harness
        .world()
        .resource::<tungsten_core::ui::UiReveals>()
        .get(text);
    assert_eq!(count, Some(after), "the label's count");
    assert_eq!(
        harness.layout_totals(),
        before,
        "the climb lays nothing out"
    );
    harness.step(60);
    assert_eq!(shown(&harness), None, "whole by its length");
    let whole = harness.layout_totals();
    tap(&mut harness, KeyCode::Enter);
    assert_eq!(line(&harness).as_deref(), Some("Cold tonight."));
    assert_eq!(
        harness.layout_totals().roots_laid_out,
        whole.roots_laid_out + 1,
        "a new line lays its root out once"
    );
}

#[test]
fn a_choice_row_chooses_its_index() {
    let (mut harness, keeper, warden) = rig(true);
    talking(&mut harness, keeper, warden);
    for _ in 0..3 {
        reveal_whole(&mut harness);
        tap(&mut harness, KeyCode::Enter);
    }
    let talk = harness.world().resource::<Dialogue>().current().unwrap();
    assert!(talk.choosing());
    let asked = harness
        .find_key(UiKey::new("choices/1"))
        .expect("the second row");
    assert!(harness.focus(asked));
    tap(&mut harness, KeyCode::Enter);
    assert!(harness.world().resource::<Flags>().has("lamp.asked"));
    assert_eq!(
        line(&harness).as_deref(),
        Some("The lamp by the steps is out again."),
        "back at the offer"
    );
    reveal_whole(&mut harness);
    tap(&mut harness, KeyCode::Enter);
    assert!(
        harness.find_key(UiKey::new("choices/1")).is_none(),
        "the asked choice gone"
    );
    let light = harness
        .find_key(UiKey::new("choices/0"))
        .expect("the first row");
    assert!(harness.focus(light));
    tap(&mut harness, KeyCode::Enter);
    assert!(harness.world().resource::<Flags>().has("lamp.promised"));
    assert_eq!(line(&harness).as_deref(), Some("Bless you."));
}

#[test]
fn cancel_takes_the_back_choice_or_nothing() {
    let (mut harness, keeper, warden) = rig(true);
    talking(&mut harness, keeper, warden);
    tap(&mut harness, KeyCode::Escape);
    assert_eq!(
        top(&harness),
        Some(DIALOGUE_SCREEN),
        "no back choice shows: nothing"
    );
    assert_eq!(line(&harness).as_deref(), Some("Evening, warden."));
    for _ in 0..3 {
        reveal_whole(&mut harness);
        tap(&mut harness, KeyCode::Enter);
    }
    assert!(
        harness
            .world()
            .resource::<Dialogue>()
            .current()
            .unwrap()
            .choosing()
    );
    tap(&mut harness, KeyCode::Escape);
    assert!(
        harness.world().resource::<Dialogue>().current().is_none(),
        "`Not tonight.` ends the talk"
    );
    harness.step(12);
    assert_ne!(top(&harness), Some(DIALOGUE_SCREEN));
}

// 8.1's third plan: Cancel skips a cutscene.

/// The cutscene `turn`: the keeper's evening, then a flag and the
/// keeper's bark, which a skip drops; started with the keeper and the
/// warden and the box's slide in finished.
fn turning(harness: &mut UiHarness, keeper: Entity, warden: Entity) {
    let turn: Cutscene = serde_json::from_value(serde_json::json!({ "steps": [
        { "talk": { "dialogue": "keeper.evening" } },
        { "cue": [{ "flag": { "name": "turned", "target": "game" } }] },
        { "say": "Off you go." }
    ] }))
    .unwrap();
    harness
        .world_mut()
        .resource_mut::<DataRegistry>()
        .insert("turn", turn);
    assert!(cutscene::play(
        harness.world_mut(),
        "turn",
        Some(keeper),
        Some(warden)
    ));
    harness.step(12);
}

fn turned(harness: &UiHarness) -> bool {
    harness.world().resource::<Flags>().has("turned")
}

fn barked(harness: &UiHarness, keeper: Entity) -> bool {
    harness
        .world()
        .get_resource::<Barks>()
        .is_some_and(|barks| barks.text_of(keeper).is_some())
}

#[test]
fn cancel_skips_a_cutscene_with_no_box_up() {
    let (mut harness, keeper, warden) = rig(true);
    let wait: Cutscene = serde_json::from_value(serde_json::json!({ "steps": [
        { "wait": 30.0 },
        { "cue": [{ "flag": { "name": "turned", "target": "game" } }] }
    ] }))
    .unwrap();
    harness
        .world_mut()
        .resource_mut::<DataRegistry>()
        .insert("wait", wait);
    assert!(cutscene::play(
        harness.world_mut(),
        "wait",
        Some(keeper),
        Some(warden)
    ));
    harness.step(2);
    assert_ne!(top(&harness), Some(DIALOGUE_SCREEN), "no box");
    assert_eq!(cutscene::running(harness.world()), Some("wait"));
    tap(&mut harness, KeyCode::Escape);
    assert_eq!(
        cutscene::running(harness.world()),
        None,
        "the raw press skipped it"
    );
    assert!(turned(&harness), "its state steps ran");
}

#[test]
fn cancel_skips_a_cutscene_from_the_box_when_its_node_offers_no_back() {
    let (mut harness, keeper, warden) = rig(true);
    turning(&mut harness, keeper, warden);
    assert_eq!(top(&harness), Some(DIALOGUE_SCREEN));
    assert_eq!(
        line(&harness).as_deref(),
        Some("Evening, warden."),
        "no back here"
    );
    tap(&mut harness, KeyCode::Escape);
    assert_eq!(cutscene::running(harness.world()), None);
    assert!(
        harness.world().resource::<Dialogue>().current().is_none(),
        "the talk ended"
    );
    assert!(
        turned(&harness) && !barked(&harness, keeper),
        "state run, the bark dropped"
    );
    harness.step(12);
    assert_ne!(top(&harness), Some(DIALOGUE_SCREEN), "the box closed");
}

#[test]
fn cancel_skips_a_cutscene_only_after_the_boxs_back() {
    let (mut harness, keeper, warden) = rig(true);
    turning(&mut harness, keeper, warden);
    for _ in 0..3 {
        reveal_whole(&mut harness);
        tap(&mut harness, KeyCode::Enter);
    }
    assert!(
        harness
            .world()
            .resource::<Dialogue>()
            .current()
            .unwrap()
            .choosing()
    );
    tap(&mut harness, KeyCode::Escape);
    assert!(
        harness.world().resource::<Dialogue>().current().is_none(),
        "the back choice ended the talk"
    );
    harness.step(12);
    assert_eq!(cutscene::running(harness.world()), None);
    assert!(
        turned(&harness) && barked(&harness, keeper),
        "it ran on, unskipped"
    );
}

#[test]
fn the_portrait_follows_the_lines_mood() {
    let (mut harness, keeper, warden) = rig(true);
    talking(&mut harness, keeper, warden);
    let image = harness
        .world()
        .resource::<DialogueBoxView>()
        .portrait()
        .expect("the mount's image");
    let sprite = |harness: &UiHarness, name: &str| {
        harness.world().resource::<AssetRegistry>().sprite_id(name)
    };
    let showing = |harness: &UiHarness| {
        let tree = harness.tree();
        (tree.image_sprite(image), tree.visibility(image))
    };
    assert_eq!(
        showing(&harness),
        (sprite(&harness, "keeper_face"), Some(Visibility::Visible)),
        "neutral"
    );
    for _ in 0..2 {
        reveal_whole(&mut harness);
        tap(&mut harness, KeyCode::Enter);
    }
    assert_eq!(
        showing(&harness).0,
        sprite(&harness, "keeper_worried"),
        "worried"
    );
    reveal_whole(&mut harness);
    tap(&mut harness, KeyCode::Enter);
    assert_eq!(
        showing(&harness).1,
        Some(Visibility::Collapsed),
        "choices: no line"
    );
}

#[test]
fn without_a_screen_file_the_box_warns_and_the_talk_stays() {
    let (mut harness, keeper, warden) = rig(false);
    talking(&mut harness, keeper, warden);
    assert_ne!(top(&harness), Some(DIALOGUE_SCREEN));
    assert!(harness.world().resource::<DialogueBoxView>().warned);
    harness.step(30);
    assert_eq!(
        line(&harness).as_deref(),
        Some("Evening, warden."),
        "the talk stays"
    );
    assert!(
        Dialogue::advance(harness.world_mut()),
        "for the game's own Rust"
    );
}

#[test]
fn the_screen_file_checks_with_the_plugins_names() {
    let (harness, ..) = rig(true);
    let json = std::fs::read_to_string(fixture().join("ui/screens/dialogue.json")).unwrap();
    let file = ScreenFile::from_json(&json).unwrap();
    let names = harness.world().resource::<UiBindings>().names();
    assert!(file.check(&names).is_empty(), "{:?}", file.check(&names));
    assert!(file.data_screen_refusal().is_none());
}

#[test]
fn a_restore_pops_the_box() {
    let (mut harness, keeper, warden) = rig(true);
    let saved = capture_world(harness.world()).unwrap();
    talking(&mut harness, keeper, warden);
    assert_eq!(top(&harness), Some(DIALOGUE_SCREEN));
    restore_world(harness.world_mut(), &saved, &(Restored,)).unwrap();
    assert!(harness.world().resource::<Dialogue>().current().is_none());
    harness.step(12);
    assert_ne!(top(&harness), Some(DIALOGUE_SCREEN), "the box closed");
}

/// What a restore's spawns take.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// The warden, holding lamplight at `light`.
fn holder(harness: &mut UiHarness) -> Entity {
    let quests: Quests =
        serde_json::from_value(serde_json::json!({ "lamplight": { "stage": "light" } })).unwrap();
    harness.world_mut().spawn_with((quests,))
}

#[test]
fn the_journal_lists_active_quests_with_their_objectives() {
    let (mut harness, ..) = rig(true);
    let warden = holder(&mut harness);
    let pelts: Quest = serde_json::from_value(serde_json::json!({
        "title": "Wolf pelts", "start": "hunt", "stages": { "hunt": { "journal": "Bring three.",
            "objectives": [{ "text": "Pelts", "when": { "counter": { "name": "pelts", "min": 3 } } }] } } }))
    .unwrap();
    harness
        .world_mut()
        .resource_mut::<DataRegistry>()
        .insert("pelts", pelts);
    harness.world_mut().insert(
        warden,
        serde_json::from_value::<Quests>(serde_json::json!({
            "lamplight": { "stage": "light" }, "pelts": { "stage": "hunt" }, "old": { "stage": "x", "status": "done" }
        }))
        .unwrap(),
    );
    harness
        .world_mut()
        .insert(warden, Counters::new().with("pelts", 5));
    harness.world_mut().resource_mut::<JournalView>().holder = Some(warden);
    let rows = active_rows(harness.world());
    let fields: Vec<(String, String, String)> = rows
        .iter()
        .map(|row| {
            let field = |name: &str| row.fields.get(name).cloned().unwrap_or_default();
            (field("title"), field("journal"), field("objectives"))
        })
        .collect();
    assert_eq!(
        fields,
        [
            (
                "Lamplight".into(),
                "Light the lamp by the steps.".into(),
                "Lamp lit 0/1".into()
            ),
            (
                "Wolf pelts".into(),
                "Bring three.".into(),
                "Pelts 3/3".into()
            ),
        ],
        "a count held to its goal; the done quest with no data left out"
    );
    harness
        .world_mut()
        .resource_mut::<Flags>()
        .set("lamp.lit", true);
    let rows = active_rows(harness.world());
    assert_eq!(rows[0].fields["objectives"], "Lamp lit 1/1");
    // The game's quests while no holder is named.
    harness.world_mut().resource_mut::<JournalView>().holder = None;
    assert!(active_rows(harness.world()).is_empty());
}

#[test]
fn open_journal_shows_the_holders_quests() {
    let (mut harness, ..) = rig(true);
    let warden = holder(&mut harness);
    harness.step(1);
    assert!(open_journal(harness.world_mut(), Some(warden)));
    harness.step(12);
    assert_eq!(top(&harness), Some(JOURNAL_SCREEN));
    assert!(harness.shows("Lamplight"));
    assert!(harness.shows("Lamp lit 0/1"));
    assert_eq!(
        harness.world().resource::<JournalView>().holder(),
        Some(warden)
    );
    let close = harness
        .find_key(UiKey::new("close"))
        .expect("the close button");
    assert!(harness.focus(close));
    tap(&mut harness, KeyCode::Enter);
    harness.step(12);
    assert_ne!(top(&harness), Some(JOURNAL_SCREEN), "closed");
}

#[test]
#[ignore = "kit-debug-pass A2"]
fn a_talk_started_while_the_box_fades_out_gets_a_box_that_takes_accept() {
    let (mut harness, keeper, warden) = rig(true);
    // Half a fixed step a frame, as a 120 Hz display runs: every other
    // frame runs no fixed step, and nothing covered holds the clock.
    harness.harness_mut().set_dt(1.0 / 120.0);
    let fixed = |harness: &UiHarness| harness.world().resource::<Time>().fixed_steps_this_frame();
    let said = |text: &str| {
        serde_json::json!({ "talk": { "dialogue": { "speaker": "keeper", "start": "say",
            "nodes": { "say": { "lines": [text] } } } } })
    };
    let pair: Cutscene = serde_json::from_value(serde_json::json!({ "steps": [
        said("One."),
        said("Two."),
        { "cue": [{ "flag": { "name": "turned", "target": "game" } }] }
    ] }))
    .unwrap();
    harness
        .world_mut()
        .resource_mut::<DataRegistry>()
        .insert("pair", pair);
    assert!(cutscene::play(
        harness.world_mut(),
        "pair",
        Some(keeper),
        Some(warden)
    ));
    harness.step(40);
    assert_eq!(line(&harness).as_deref(), Some("One."));
    assert_eq!(shown(&harness), None, "whole");
    // Accept ends the first talk on a frame that runs no fixed step.
    if fixed(&harness) == 0 {
        harness.step(1);
    }
    harness.key_down(KeyCode::Enter);
    harness.step(1);
    assert_eq!(
        (line(&harness), fixed(&harness)),
        (None, 0),
        "the first talk ended on a frame with no fixed step"
    );
    harness.key_up(KeyCode::Enter);
    // The box starts its fade out, then this frame's fixed step starts the
    // second talk.
    harness.step(1);
    assert_eq!(line(&harness).as_deref(), Some("Two."));
    harness.step(60);
    assert_eq!(top(&harness), Some(DIALOGUE_SCREEN), "a box over it");
    if shown(&harness).is_some() {
        tap(&mut harness, KeyCode::Enter);
    }
    tap(&mut harness, KeyCode::Enter);
    harness.step(4);
    assert_eq!(line(&harness), None, "Accept advances the second talk");
}

#[test]
#[ignore = "kit-debug-pass F7"]
fn a_restore_lifts_the_fade_of_the_cutscene_it_ends() {
    use tungsten_core::post::ScreenFade;

    let (mut harness, keeper, warden) = rig(true);
    harness.harness_mut().set_dt(1.0 / 60.0);
    harness.step(2);
    let saved = capture_world(harness.world()).unwrap();
    let dark: Cutscene = serde_json::from_value(serde_json::json!({ "steps": [
        { "fade": { "to": 1.0, "time": 0.5 } },
        { "wait": 10.0 }
    ] }))
    .unwrap();
    harness
        .world_mut()
        .resource_mut::<DataRegistry>()
        .insert("dark", dark);
    assert!(cutscene::play(
        harness.world_mut(),
        "dark",
        Some(keeper),
        Some(warden)
    ));
    harness.step(60);
    let progress = |harness: &UiHarness| {
        harness
            .world()
            .get_resource::<ScreenFade>()
            .map_or(0.0, |fade| fade.0.progress)
    };
    assert_eq!(cutscene::running(harness.world()), Some("dark"));
    assert_eq!(progress(&harness), 1.0, "the cutscene covered the frame");
    restore_world(harness.world_mut(), &saved, &(Restored,)).unwrap();
    assert_eq!(
        cutscene::running(harness.world()),
        None,
        "the restore ended it"
    );
    harness.step(2);
    assert_eq!(
        progress(&harness),
        0.0,
        "no cutscene is left to lift its fade, so the loaded game shows"
    );
}
