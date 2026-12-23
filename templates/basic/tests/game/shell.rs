//! The shell's screens and run: the title and its difficulty picker, pause,
//! game over and Retry, quitting, the exit's and the close's last frame,
//! focus loss, the HUD, the theme and the toasts.

use std::path::Path;

use tungsten::core::post::{ColorAdjustParams, PostPass, PostStack, PostTail, VignetteParams};
use tungsten::core::text::{TextAlign, TextNodeStore};
use tungsten::core::ui::{ThemeFile, UiTree, Visibility, WidgetId, contrast_ratio, widgets};
use tungsten::core::{
    InputState, KeyCode, SaveSlots, Schedule, Stage, StagedLoad, Time, UserFolder, World, system,
};
use tungsten::kit::{Health, Hit, cutscene, damage};
use tungsten::screens::{CONFIRM, POP_SECS, RESET_SECS, TOAST_SECS, Toasts, toast};
use tungsten::story::StoryUiPlugin;
use tungsten::testing::UiHarness;
use tungsten::{App, Plugin, StateStack};
use tungsten_template_basic::game;
use tungsten_template_basic::sample::hud::Hud;
use tungsten_template_basic::sample::{GEM_STARTS, PLAYER_START, SampleRun};
use tungsten_template_basic::save::{self, SaveGame};
use tungsten_template_basic::shell::game_over::GAME_OVER;
use tungsten_template_basic::shell::options::GameOptions;
use tungsten_template_basic::shell::pause::PAUSE;
use tungsten_template_basic::shell::title::TITLE;
use tungsten_template_basic::shell::{
    AUTOSAVES, Difficulty, RunStart, RunState, request_autosave, theme,
};

use super::saves::{gems_left, newer_slot, player_of, set_gems, set_player};
use super::{
    config, harness, harness_with, health, info, player_entity, player_position, press, settle,
    slot_file, start, start_at, tap, top, user_folder,
};

fn depth(harness: &UiHarness) -> usize {
    harness.world().resource::<StateStack>().depth()
}

/// Whether the game clock holds: gameplay holds it while a screen covers
/// it (`GameState::holds_clock`).
fn paused(harness: &UiHarness) -> bool {
    harness.world().resource::<Time>().is_held()
}

fn read(dir: &Path, slot: &str) -> SaveGame {
    SaveSlots::new(Some(dir.join("saves")))
        .load::<SaveGame>(slot)
        .unwrap_or_else(|error| panic!("{slot}: {error}"))
}

/// Moves the player right for `frames` frames, then lets it slide to a
/// stop.
fn walk(harness: &mut UiHarness, frames: u32) {
    harness.harness_mut().press_action("move_right");
    harness.step(frames);
    super::release_and_settle(harness, "move_right");
}

/// Kills the player and steps into game over.
fn kill(harness: &mut UiHarness) {
    let player = player_entity(harness);
    assert_eq!(damage(harness.world_mut(), player, 99.0), Hit::Killed);
    harness.step(1);
    settle(harness);
    assert_eq!(top(harness), Some(GAME_OVER));
}

fn focused(harness: &UiHarness) -> Option<WidgetId> {
    harness.tree().focused()
}

/// A run in `dir` that leaves two autosaves: started, which writes the
/// first, walked, then paused, which writes the second, returned.
fn leave_autosave(dir: &Path) -> SaveGame {
    let mut harness = harness_with(UserFolder::At(dir.to_path_buf()));
    start(&mut harness);
    walk(&mut harness, 20);
    tap(&mut harness, "state_pause");
    harness.step(1);
    read(dir, AUTOSAVES[1])
}

/// Each autosave's bytes in `dir`, `None` without a file.
fn autosave_bytes(dir: &Path) -> [Option<Vec<u8>>; 3] {
    AUTOSAVES.map(|slot| std::fs::read(slot_file(dir, slot)).ok())
}

#[test]
fn title_focuses_continue_only_with_a_save() {
    let harness = harness();
    assert_eq!(top(&harness), Some(TITLE));
    assert_eq!(harness.find("Continue"), None, "disabled with no save");
    assert_eq!(focused(&harness), harness.find("New Game"));

    let dir = user_folder("title-continue");
    leave_autosave(&dir);
    let harness = harness_with(UserFolder::At(dir.clone()));
    let resume = harness.find("Continue").expect("enabled over a save");
    assert_eq!(focused(&harness), Some(resume));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn new_game_picks_a_difficulty_and_writes_a_fresh_autosave() {
    let dir = user_folder("new-game");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    press(&mut harness, "New Game");
    assert_eq!(focused(&harness), harness.find("Normal"), "Normal first");
    press(&mut harness, "Hard");
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    assert_eq!(health(&harness, player_entity(&harness)), (3.0, 3.0));
    let save = read(&dir, AUTOSAVES[0]);
    assert_eq!(save.meta.difficulty, Difficulty::Hard);
    assert_eq!(player_of(&save), PLAYER_START);
    assert_eq!(gems_left(&save), [0, 1, 2]);
    assert_eq!(save.gems, 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn new_game_asks_first_over_an_autosave() {
    let dir = user_folder("new-game-asks");
    let old = leave_autosave(&dir);
    let bytes = autosave_bytes(&dir);
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    press(&mut harness, "New Game");
    press(&mut harness, "Normal");
    assert_eq!(top(&harness), Some(CONFIRM));
    assert!(harness.shows("Start a new game? Its autosaves will replace the oldest ones."));
    assert_eq!(focused(&harness), harness.find("Cancel"), "the safe answer");
    press(&mut harness, "Cancel");
    assert_eq!(top(&harness), Some(TITLE));
    assert_eq!(autosave_bytes(&dir), bytes, "the autosaves stay");
    assert_eq!(
        focused(&harness),
        harness.find("Normal"),
        "focus comes back"
    );

    press(&mut harness, "Normal");
    press(&mut harness, "Start");
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    let fresh = read(&dir, AUTOSAVES[2]);
    assert_eq!(
        player_of(&fresh),
        PLAYER_START,
        "the empty autosave takes it"
    );
    assert_eq!(
        player_of(&read(&dir, AUTOSAVES[1])),
        player_of(&old),
        "the rest stay"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn state_pause_opens_pause_and_holds_the_game_clock() {
    let mut harness = harness();
    start(&mut harness);
    assert!(!paused(&harness));
    tap(&mut harness, "state_pause");
    assert_eq!(top(&harness), Some(PAUSE));
    assert!(paused(&harness), "gameplay holds the clock while covered");
    assert_eq!(focused(&harness), harness.find("Resume"));
    assert!(harness.world().has_resource::<Hud>(), "the HUD stays");
}

#[test]
fn pause_closes_once_on_escape_resume_or_state_pause() {
    let mut harness = harness();
    start(&mut harness);
    for way in ["Escape", "Resume", "state_pause"] {
        tap(&mut harness, "state_pause");
        assert_eq!(top(&harness), Some(PAUSE), "{way}");
        match way {
            "Escape" => {
                // Both `ui_cancel` and `state_pause`: one pop.
                harness.tap_key(KeyCode::Escape);
                settle(&mut harness);
            }
            "Resume" => press(&mut harness, "Resume"),
            _ => tap(&mut harness, "state_pause"),
        }
        assert_eq!(top(&harness), Some(game::GAMEPLAY), "{way}");
        assert_eq!(depth(&harness), 1, "{way}");
        assert!(!paused(&harness), "{way}");
    }
}

/// A run of the game with `StoryUiPlugin` added before `game::register`,
/// so the story UI's `cutscene_cancel` registers ahead of `shell_frame` and
/// only the shell's constraint orders the pause key first; with two
/// skippable cutscenes staged from files as a load reads them, `long` a
/// 30-second wait and `short` a quarter-second one, in a folder of the
/// test's own `tag`.
fn with_story(tag: &str) -> UiHarness {
    let mut app = App::new(config(UserFolder::Off)).expect("App::new failed");
    app.set_exit_on_escape(false);
    app.add_plugin(StoryUiPlugin);
    game::register(&mut app, info());
    let mut harness = UiHarness::new(app);
    let loaded = harness.harness_mut().load_manifest(game::MANIFEST);
    loaded.expect("the manifest loads");
    harness.step(1);
    let dir = user_folder(tag);
    std::fs::create_dir_all(&dir).unwrap();
    let mut staged = StagedLoad::new();
    for (id, seconds) in [("long", "30"), ("short", "0.25")] {
        let file = dir.join(format!("{id}.json"));
        let text = format!(r#"{{ "steps": [{{ "wait": {seconds} }}] }}"#);
        std::fs::write(&file, text).unwrap();
        let added = staged.add_data(harness.world(), "cutscenes", id, file);
        added.expect("the cutscene parses");
    }
    staged
        .commit(harness.world_mut())
        .expect("the cutscenes commit");
    let _ = std::fs::remove_dir_all(&dir);
    start(&mut harness);
    harness
}

/// Plays cutscene `id` and steps into it.
fn play(harness: &mut UiHarness, id: &str) {
    assert!(cutscene::play(harness.world_mut(), id, None, None));
    harness.step(2);
    assert_eq!(cutscene::running(harness.world()), Some(id));
}

#[test]
fn escape_skips_a_cutscene_and_opens_no_pause() {
    let mut harness = with_story("cutscene-escape");
    play(&mut harness, "long");
    // Escape is both `ui_cancel`, the story UI's skip, and `state_pause`.
    harness.tap_key(KeyCode::Escape);
    settle(&mut harness);
    assert_eq!(cutscene::running(harness.world()), None, "skipped");
    assert_eq!(top(&harness), Some(game::GAMEPLAY), "no pause");
    assert_eq!(depth(&harness), 1);
}

#[test]
fn p_opens_no_pause_while_a_cutscene_runs() {
    let mut harness = with_story("cutscene-p-runs");
    play(&mut harness, "long");
    harness.tap_key(KeyCode::KeyP);
    settle(&mut harness);
    assert_eq!(top(&harness), Some(game::GAMEPLAY), "no pause");
    assert_eq!(cutscene::running(harness.world()), Some("long"), "still on");
}

#[test]
fn p_opens_the_pause_once_a_cutscene_has_ended() {
    let mut harness = with_story("cutscene-p-ended");
    play(&mut harness, "short");
    for _ in 0..120 {
        if cutscene::running(harness.world()).is_none() {
            break;
        }
        harness.step(1);
    }
    assert_eq!(cutscene::running(harness.world()), None, "it ran out");
    harness.tap_key(KeyCode::KeyP);
    settle(&mut harness);
    assert_eq!(top(&harness), Some(PAUSE));
}

#[test]
fn quit_to_title_autosaves_and_returns_to_the_title() {
    let dir = user_folder("quit-to-title");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    walk(&mut harness, 20);
    let walked = player_position(&harness).unwrap();
    // Pause's autosave, on its first frame with no step, which Quit to
    // Title's rewrites, with no step between.
    tap(&mut harness, "state_pause");
    harness.step(1);
    std::fs::remove_file(slot_file(&dir, AUTOSAVES[1])).unwrap();
    press(&mut harness, "Quit to Title");
    assert!(harness.shows("Quit to the title?"), "one question");
    press(&mut harness, "Quit");
    assert_eq!(top(&harness), Some(TITLE));
    assert_eq!(depth(&harness), 1);
    assert!(!harness.world().has_resource::<RunState>(), "the run ended");
    assert_eq!(player_of(&read(&dir, AUTOSAVES[1])), walked);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn quit_to_title_asks_once_and_names_lost_progress_only_when_the_autosave_failed() {
    let lost = "Quit to the title? Progress since your last save will be lost.";
    // An autosave that works: one plain question, the save already written.
    let dir = user_folder("quit-asks");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    tap(&mut harness, "state_pause");
    harness.step(1);
    std::fs::remove_file(slot_file(&dir, AUTOSAVES[1])).unwrap();
    press(&mut harness, "Quit to Title");
    assert_eq!(top(&harness), Some(CONFIRM));
    assert!(harness.shows("Quit to the title?") && !harness.shows(lost));
    assert!(
        slot_file(&dir, AUTOSAVES[1]).is_file(),
        "saved before asking"
    );
    assert_eq!(focused(&harness), harness.find("Stay"), "the safe answer");
    press(&mut harness, "Stay");
    assert_eq!(top(&harness), Some(PAUSE));
    assert_eq!(focused(&harness), harness.find("Quit to Title"));
    let _ = std::fs::remove_dir_all(&dir);

    // No user folder: the autosave fails, so the question names the loss.
    let mut harness = super::harness();
    start(&mut harness);
    tap(&mut harness, "state_pause");
    press(&mut harness, "Quit to Title");
    assert!(harness.shows(lost), "no user folder");
    press(&mut harness, "Stay");

    // Read-only autosaves: three from a newer build.
    let dir = user_folder("quit-read-only");
    std::fs::create_dir_all(dir.join("saves")).unwrap();
    let newer: Vec<String> = AUTOSAVES
        .iter()
        .map(|slot| newer_slot(&dir, slot))
        .collect();
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    tap(&mut harness, "state_pause");
    press(&mut harness, "Quit to Title");
    assert!(harness.shows(lost), "read-only autosaves");
    for (slot, newer) in AUTOSAVES.into_iter().zip(&newer) {
        assert_eq!(
            &std::fs::read_to_string(slot_file(&dir, slot)).unwrap(),
            newer
        );
    }
    press(&mut harness, "Quit");
    assert_eq!(top(&harness), Some(TITLE));
    assert_eq!(depth(&harness), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn quit_game_asks_first_from_pause_and_title() {
    // From pause: one question, after the autosave; Stay keeps playing.
    let dir = user_folder("quit-game-asks");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    tap(&mut harness, "state_pause");
    harness.step(1);
    std::fs::remove_file(slot_file(&dir, AUTOSAVES[1])).unwrap();
    press(&mut harness, "Quit Game");
    assert!(harness.shows("Quit the game?"));
    assert!(
        slot_file(&dir, AUTOSAVES[1]).is_file(),
        "saved before asking"
    );
    assert!(!harness.harness().exit_requested());
    press(&mut harness, "Stay");
    assert_eq!(top(&harness), Some(PAUSE));
    press(&mut harness, "Quit Game");
    press(&mut harness, "Quit");
    assert!(harness.harness().exit_requested());
    let _ = std::fs::remove_dir_all(&dir);

    // From the title: the same question; Stay stays.
    let mut harness = super::harness();
    press(&mut harness, "Quit");
    assert!(harness.shows("Quit the game?"));
    assert!(!harness.harness().exit_requested());
    press(&mut harness, "Stay");
    assert_eq!(top(&harness), Some(TITLE));
    press(&mut harness, "Quit");
    press(&mut harness, "Quit");
    assert!(harness.harness().exit_requested());
}

#[test]
fn game_over_quits_to_the_title_without_asking() {
    let mut harness = harness();
    start(&mut harness);
    kill(&mut harness);
    press(&mut harness, "Quit to Title");
    assert_eq!(top(&harness), Some(TITLE));
    assert_eq!(depth(&harness), 1);
    assert!(!harness.world().has_resource::<RunState>());
}

#[test]
fn continue_names_its_slot_and_age() {
    let dir = user_folder("continue-names");
    leave_autosave(&dir);
    let harness = harness_with(UserFolder::At(dir.clone()));
    let tree = harness.tree();
    let resume = harness.find("Continue").unwrap();
    // The button's own label, then the line under it.
    let texts: Vec<String> = descendants(tree, resume)[1..]
        .iter()
        .map(|id| tree.plain_text(*id))
        .filter(|text| !text.is_empty())
        .collect();
    assert_eq!(texts, ["Continue", "Autosave 2 ·", "just now"]);
    let age = descendants(tree, resume)
        .into_iter()
        .find(|id| tree.plain_text(*id) == "just now")
        .unwrap();
    let style = &tree.resolved_style(age).unwrap().text;
    assert_eq!(style.family, "engine_mono", "the age in mono");
    assert_eq!(style.color, tree.theme().tokens.colors.text_muted, "muted");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A save in `dir`'s `slot_1` that version 0.0.1 wrote, at (41, 42).
fn older_slot(dir: &Path) -> SaveGame {
    let mut harness = harness();
    start(&mut harness);
    let mut save = save::capture(harness.world()).unwrap();
    save.meta.game_version = "0.0.1".into();
    set_player(&mut save, [41.0, 42.0]);
    SaveSlots::new(Some(dir.join("saves")))
        .save("slot_1", &save)
        .unwrap();
    save
}

#[test]
fn continue_asks_before_an_older_save() {
    let dir = user_folder("continue-older");
    older_slot(&dir);
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    press(&mut harness, "Continue");
    assert_eq!(top(&harness), Some(CONFIRM));
    assert!(harness.shows("Slot 1 was saved by an older version, 0.0.1. Load it?"));
    press(&mut harness, "Load");
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    assert_eq!(player_position(&harness), Some([41.0, 42.0]));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn retry_reloads_an_older_save_without_asking() {
    let dir = user_folder("retry-older");
    older_slot(&dir);
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    press(&mut harness, "Continue");
    press(&mut harness, "Load");
    // The run's first autosave took this version; Retry from the old save.
    harness.world_mut().resource_mut::<RunState>().retry_from = Some("slot_1");
    kill(&mut harness);
    press(&mut harness, "Retry");
    assert_eq!(top(&harness), Some(game::GAMEPLAY), "no question");
    assert_eq!(player_position(&harness), Some([41.0, 42.0]));
    let _ = std::fs::remove_dir_all(&dir);
}

/// `id` and everything under it, depth first./// `id` and everything under it, depth first.
fn descendants(tree: &UiTree, id: WidgetId) -> Vec<WidgetId> {
    let mut out = Vec::new();
    let mut stack = vec![id];
    while let Some(id) = stack.pop() {
        out.push(id);
        stack.extend(tree.children(id).iter().rev().copied());
    }
    out
}

#[test]
fn the_picker_shows_a_card_for_each_difficulty() {
    let mut harness = harness();
    press(&mut harness, "New Game");
    let tree = harness.tree();
    assert_eq!(
        tree.focused(),
        harness.find("Normal"),
        "Normal has the focus"
    );
    let accent = tree.theme().tokens.colors.accent;
    for (rank, (difficulty, note)) in [
        (Difficulty::Easy, "8 health"),
        (Difficulty::Normal, "5 health"),
        (Difficulty::Hard, "3 health"),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(game::difficulty_note(difficulty), note);
        // The card is the difficulty's button: its name, its rank and the
        // note's facts, a line each.
        let card = harness.find(difficulty.label()).unwrap();
        let [name, pips, facts] = tree.children(card) else {
            panic!("{difficulty:?}: a name, a rank and the facts");
        };
        assert_eq!(tree.plain_text(*name), difficulty.label());
        let filled = tree
            .children(*pips)
            .iter()
            .filter(|pip| tree.overrides(**pip).and_then(|o| o.background) == Some(accent))
            .count();
        let squares = tree.children(*pips).len();
        assert_eq!((squares, filled), (3, rank + 1), "{difficulty:?}'s rank");
        let lines: Vec<String> = tree
            .children(*facts)
            .iter()
            .map(|id| tree.plain_text(*id))
            .collect();
        assert_eq!(lines, [note], "{difficulty:?}");
    }
}

#[test]
fn game_over_reads_you_died_on_a_crimson_band() {
    let mut harness = harness();
    start(&mut harness);
    let player = player_entity(&harness);
    kill(&mut harness);
    assert!(paused(&harness));
    assert!(harness.world().is_alive(player), "the dead stay under it");
    assert_eq!(focused(&harness), harness.find("Retry"));
    // "YOU DIED" in spaced crimson serif on a dark band across the screen.
    let root = harness.front_modal().expect("game over's root");
    let tree = harness.tree();
    let heading = labelled(tree, root, "YOU DIED").expect("the heading");
    let text = &tree.resolved_style(heading).unwrap().text;
    assert_eq!(text.color, theme::DIED_RED);
    assert_eq!(text.layout.letter_spacing, theme::DIED_SPACING);
    assert_eq!(text.family, tree.theme().tokens.fonts.heading);
    let band = tree.parent(heading).unwrap();
    let style = tree.resolved_style(band).unwrap();
    assert_eq!(style.background, theme::DIED_BAND);
    let (band, root) = (harness.rect(band).unwrap(), harness.rect(root).unwrap());
    assert_eq!(band.width(), root.width(), "as wide as the root");
}

#[test]
fn game_overs_buttons_wait_for_its_entrance() {
    let mut harness = harness();
    start(&mut harness);
    let player = player_entity(&harness);
    assert_eq!(damage(harness.world_mut(), player, 99.0), Hit::Killed);
    harness.step(2);
    assert_eq!(top(&harness), Some(GAME_OVER));
    for frame in 0..60 {
        assert!(tungsten_template_basic::shell::transitioning(
            harness.world()
        ));
        assert_eq!(harness.find("Retry"), None, "frame {frame}");
        harness.step(1);
    }
    settle(&mut harness);
    let retry = harness.find("Retry");
    assert!(retry.is_some());
    assert_eq!(focused(&harness), retry, "Retry, once the entrance ends");
}

#[test]
fn game_over_pixelates_and_dims_and_removes_exactly_its_passes() {
    let dir = user_folder("game-over-passes");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    let vignette = PostPass::Vignette(VignetteParams::default());
    // What the last frame drew: the game's stack, then the shell's tail.
    let stack = |harness: &UiHarness| {
        let draw = harness.harness().draw().expect("a frame drew");
        draw.post.clone()
    };
    harness
        .world_mut()
        .insert_resource(PostStack(vec![vignette]));
    harness.step(1);
    kill(&mut harness);
    let dead = stack(&harness);
    assert_eq!(dead[..2], [vignette, PostPass::Pixelate(48.0)], "{dead:?}");
    let dim = matches!(dead[2..], [PostPass::Fade(fade)] if (fade.progress - 0.8).abs() < 1e-5);
    assert!(dim, "{dead:?}");
    harness.step(10);
    assert_eq!(stack(&harness), dead, "held across frames");
    press(&mut harness, "Load");
    assert_eq!(stack(&harness), dead, "under the Load screen");
    tap(&mut harness, "ui_cancel");
    assert_eq!(stack(&harness), dead, "and back");
    press(&mut harness, "Retry");
    let after = stack(&harness);
    let left = after
        .iter()
        .any(|pass| matches!(pass, PostPass::Pixelate(_) | PostPass::Fade(_)));
    assert!(!left, "none of its passes after Retry: {after:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_shell_keeps_to_its_share_of_the_tail() {
    let mut harness = harness();
    start(&mut harness);
    let tail = |harness: &UiHarness| harness.world().resource::<PostTail>().0.clone();
    // Two passes of a screen of the game's own, one as the brightness's.
    let own = PostPass::Vignette(VignetteParams::default());
    let same = PostPass::ColorAdjust(ColorAdjustParams {
        gamma: 1.5,
        ..ColorAdjustParams::default()
    });
    let game = harness.world_mut().resource_mut::<PostTail>();
    game.0.extend([own, same]);
    harness.step(1);
    assert_eq!(tail(&harness), [own, same], "the default adds none");
    let options = harness.world_mut().resource_mut::<GameOptions>();
    options.set_brightness(1.5);
    let bright = options.pass().expect("off its default");
    harness.step(3);
    assert_eq!(tail(&harness), [own, same, bright], "after three frames");
    kill(&mut harness);
    let dead = tail(&harness);
    let [
        first,
        second,
        PostPass::Pixelate(_),
        PostPass::Fade(_),
        last,
    ] = dead[..]
    else {
        panic!("{dead:?}");
    };
    assert_eq!([first, second, last], [own, same, bright], "over the dead");
    press(&mut harness, "Retry");
    assert_eq!(tail(&harness), [own, same, bright]);
    let options = harness.world_mut().resource_mut::<GameOptions>();
    options.set_brightness(1.0);
    harness.step(1);
    assert_eq!(tail(&harness), [own, same]);
}

#[test]
fn retry_loads_the_runs_last_good_save() {
    let dir = user_folder("retry-save");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    walk(&mut harness, 20);
    let walked = player_position(&harness).unwrap();
    tap(&mut harness, "state_pause");
    press(&mut harness, "Resume");
    walk(&mut harness, 20);
    kill(&mut harness);
    press(&mut harness, "Retry");
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    assert_eq!(depth(&harness), 1);
    assert_eq!(player_position(&harness), Some(walked), "the pause's save");
    assert_eq!(health(&harness, player_entity(&harness)), (5.0, 5.0));
    let _ = std::fs::remove_dir_all(&dir);
}

/// Makes `dir` read-only; returns its permissions before, to put back. Unix
/// only: Windows does not honor the read-only attribute on folders.
fn make_read_only(dir: &Path) -> std::fs::Permissions {
    let writable = std::fs::metadata(dir).unwrap().permissions();
    let mut read_only = writable.clone();
    read_only.set_readonly(true);
    std::fs::set_permissions(dir, read_only).unwrap();
    writable
}

#[test]
#[cfg_attr(not(unix), ignore = "Windows does not honor read-only on folders")]
fn retry_starts_fresh_when_the_runs_first_autosave_failed() {
    let dir = user_folder("retry-fresh");
    // An earlier run's readable autosave, with a gem taken.
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    let gem = harness.world().resource::<SampleRun>().gems[0].1;
    harness.world_mut().despawn(gem);
    harness
        .world_mut()
        .resource_mut::<tungsten::kit::Counters>()
        .set("gems", 1);
    tap(&mut harness, "state_pause");
    harness.step(1);
    assert_eq!(gems_left(&read(&dir, AUTOSAVES[1])).len(), 2);

    let writable = make_read_only(&dir.join("saves"));
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    press(&mut harness, "New Game");
    press(&mut harness, "Normal");
    press(&mut harness, "Start");
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    assert_eq!(
        harness.world().resource::<RunState>().retry_from,
        None,
        "the first autosave failed"
    );
    kill(&mut harness);
    press(&mut harness, "Retry");
    assert_eq!(harness.world().resource::<SampleRun>().gems.len(), 3);
    assert_eq!(health(&harness, player_entity(&harness)), (5.0, 5.0));
    std::fs::set_permissions(dir.join("saves"), writable).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn retry_with_the_old_dead_player_still_queued_stays_in_gameplay() {
    let mut harness = harness();
    start(&mut harness);
    kill(&mut harness);
    let retry = harness.find("Retry").unwrap();
    assert!(harness.focus(retry));
    harness.harness_mut().press_action("ui_accept");
    harness.step(1);
    harness.harness_mut().release_action("ui_accept");
    // The frame of the replace, under the curtain: the old, dead player is
    // despawned at its end, after the new gameplay's update ran beside it.
    for _ in 0..30 {
        if top(&harness) == Some(game::GAMEPLAY) {
            break;
        }
        harness.step(1);
    }
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    harness.step(1);
    assert_eq!(top(&harness), Some(game::GAMEPLAY), "and the next");
    settle(&mut harness);
    assert_eq!(top(&harness), Some(game::GAMEPLAY), "and once settled");
    assert!(!tungsten_template_basic::shell::transitioning(
        harness.world()
    ));
    assert_eq!(depth(&harness), 1);
}

#[test]
fn retry_autosaves_only_the_new_runs_gems() {
    let dir = user_folder("retry-gems");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    // A save with one gem left, which the run's Retry loads.
    let mut one = save::capture(harness.world()).expect("a live run");
    let gems = one.gems;
    set_gems(&mut one, &[2], gems);
    SaveSlots::new(Some(dir.join("saves")))
        .save("slot_1", &one)
        .unwrap();
    harness.world_mut().resource_mut::<RunState>().retry_from = Some("slot_1");
    assert_eq!(harness.world().resource::<SampleRun>().gems.len(), 3);
    kill(&mut harness);
    press(&mut harness, "Retry");
    assert_eq!(
        gems_left(&read(&dir, AUTOSAVES[1])),
        [2],
        "the new run's gem alone, in the next autosave"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn quit_game_requests_exit_and_the_last_frame_autosaves() {
    let dir = user_folder("quit-game");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    tap(&mut harness, "state_pause");
    harness.step(1);
    std::fs::remove_file(slot_file(&dir, AUTOSAVES[1])).unwrap();
    press(&mut harness, "Quit Game");
    std::fs::remove_file(slot_file(&dir, AUTOSAVES[1])).unwrap();
    press(&mut harness, "Quit");
    assert!(harness.harness().exit_requested());
    assert!(
        slot_file(&dir, AUTOSAVES[1]).is_file(),
        "saved in the last frame, over pause's"
    );
    assert_eq!(harness.step(1), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_close_in_gameplay_autosaves_in_the_last_frame() {
    let dir = user_folder("close");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    walk(&mut harness, 20);
    let walked = player_position(&harness).unwrap();
    assert_ne!(player_of(&read(&dir, AUTOSAVES[0])), walked);
    harness.harness_mut().request_close();
    assert_eq!(harness.step(1), 1, "the last frame runs");
    assert!(harness.harness().exit_requested());
    assert_eq!(player_of(&read(&dir, AUTOSAVES[1])), walked);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn no_autosave_on_the_title_or_while_dead() {
    let dir = user_folder("no-autosave");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    harness.harness_mut().request_close();
    harness.step(1);
    assert_eq!(autosave_bytes(&dir), [None, None, None], "the title");

    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    std::fs::remove_file(slot_file(&dir, AUTOSAVES[0])).unwrap();
    kill(&mut harness);
    harness.harness_mut().request_close();
    harness.step(1);
    assert_eq!(autosave_bytes(&dir), [None, None, None], "the dead");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn losing_focus_pauses_gameplay() {
    let mut harness = harness();
    start(&mut harness);
    harness
        .world_mut()
        .resource_mut::<InputState>()
        .set_focused(false);
    harness.step(1);
    settle(&mut harness);
    assert_eq!(top(&harness), Some(PAUSE));
    harness
        .world_mut()
        .resource_mut::<InputState>()
        .set_focused(true);
    harness.step(2);
    assert_eq!(top(&harness), Some(PAUSE), "focus back keeps the pause");
}

#[test]
fn losing_focus_during_a_screen_change_pauses_after_it() {
    let set_focused = |harness: &mut UiHarness, focused: bool| {
        let input = harness.world_mut().resource_mut::<InputState>();
        input.set_focused(focused);
    };
    // Under a run's curtain: the run starts paused.
    let mut harness = harness();
    let start = RunStart::default();
    tungsten_template_basic::shell::start_run(harness.world_mut(), start, None);
    harness.step(1);
    assert!(tungsten_template_basic::shell::transitioning(
        harness.world()
    ));
    set_focused(&mut harness, false);
    for _ in 0..3 {
        harness.step(1);
        settle(&mut harness);
    }
    assert_eq!(top(&harness), Some(PAUSE), "paused once the curtain ends");
    // While pause closes: it opens again over gameplay, once.
    set_focused(&mut harness, true);
    harness.step(1);
    let resume = harness.find("Resume").unwrap();
    assert!(harness.focus(resume));
    harness.harness_mut().press_action("ui_accept");
    harness.step(1);
    harness.harness_mut().release_action("ui_accept");
    set_focused(&mut harness, false);
    for _ in 0..3 {
        harness.step(1);
        settle(&mut harness);
    }
    assert_eq!(top(&harness), Some(PAUSE), "paused again after the close");
    assert_eq!(depth(&harness), 2, "one pause");
}

#[test]
fn the_hud_shows_health_gems_and_the_bound_pause_key() {
    let mut harness = harness();
    start(&mut harness);
    let player = player_entity(&harness);
    assert_eq!(damage(harness.world_mut(), player, 1.0), Hit::Hurt);
    harness.step(1);
    let hud = *harness.world().resource::<Hud>();
    let tree = harness.tree();
    assert_eq!(tree.plain_text(hud.health), "4 / 5");
    assert_eq!(
        tree.plain_text(hud.gems),
        format!("Gems 0 / {}", GEM_STARTS.len())
    );
    let prompt = tree.plain_text(hud.prompt);
    assert!(
        prompt.contains("P Pause") && !prompt.contains("Mute"),
        "{prompt:?}"
    );
}

#[test]
fn the_theme_meets_contrast_and_has_square_corners() {
    let theme = ThemeFile::load("assets/ui/themes/shell.json")
        .expect("the theme parses")
        .into_theme();
    let colors = theme.tokens.colors;
    let surface = colors.surface;
    for (name, color, against, least) in [
        ("text", colors.text, surface, 15.0),
        ("text_muted", colors.text_muted, surface, 7.6),
        ("accent", colors.accent, surface, 8.8),
        ("accent_text", colors.accent_text, colors.accent, 9.6),
        ("focus", colors.focus, surface, 12.6),
        ("border", colors.border, surface, 3.35),
        ("disabled_text", colors.disabled_text, surface, 3.7),
        ("danger", colors.danger, surface, 6.4),
        (
            "danger on the background",
            colors.danger,
            colors.background,
            7.0,
        ),
        (
            "danger on a hovered fill",
            colors.danger,
            [0x1e, 0x21, 0x29, 255],
            5.8,
        ),
    ] {
        let ratio = contrast_ratio(color, against);
        assert!(ratio >= least - 0.01, "{name}: {ratio:.2} < {least}");
        assert_eq!(color[3], 255, "{name} is opaque");
    }
    let kinds = &theme.kinds;
    for (name, kind) in [
        ("panel", &kinds.panel),
        ("label", &kinds.label),
        ("button", &kinds.button),
        ("image", &kinds.image),
        ("toggle", &kinds.toggle),
        ("slider", &kinds.slider),
    ] {
        assert_eq!(kind.normal.corner_radius, 0.0, "{name}");
        for state in [&kind.focused, &kind.disabled, &kind.hovered, &kind.pressed] {
            assert!(
                state.corner_radius.is_none_or(|radius| radius == 0.0),
                "{name}"
            );
        }
    }
}

#[test]
fn a_toast_leaves_on_the_real_clock_under_a_pause() {
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "state_pause");
    assert!(paused(&harness));
    toast(harness.world_mut(), "Saved to Slot 1");
    harness.step(1);
    let shown = |harness: &UiHarness| harness.world().resource::<Toasts>().texts(harness.tree());
    assert_eq!(shown(&harness), ["Saved to Slot 1"]);
    let frames = (TOAST_SECS * 60.0) as u32;
    harness.step(frames - 2);
    assert_eq!(shown(&harness).len(), 1, "still up under the pause");
    harness.step(4);
    assert!(shown(&harness).is_empty(), "gone on the real clock");
}

/// The run's start difficulty reaches the HUD's max.
#[test]
fn a_hard_run_shows_its_max_health() {
    let mut harness = harness();
    start_at(&mut harness, Difficulty::Hard);
    harness.step(1);
    let hud = *harness.world().resource::<Hud>();
    assert_eq!(harness.tree().plain_text(hud.health), "3 / 3");
}

/// The first widget under `root` whose text reads `text`.
fn labelled(tree: &UiTree, root: WidgetId, text: &str) -> Option<WidgetId> {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if tree.plain_text(id) == text {
            return Some(id);
        }
        stack.extend(tree.children(id).iter().copied());
    }
    None
}

/// Steps until no screen change runs, counting the steps.
fn steps_to_idle(harness: &mut UiHarness) -> u32 {
    let mut steps = 0;
    while tungsten_template_basic::shell::transitioning(harness.world()) {
        harness.step(1);
        steps += 1;
        assert!(steps < 100, "the change never ended");
    }
    steps
}

#[test]
fn the_title_is_one_serif_line_above_the_menu() {
    let harness = harness();
    let tree = harness.tree();
    let root = harness.front_modal().expect("the title's root");
    let title = labelled(tree, root, &super::info().title).expect("the game's name");
    let text = &tree.resolved_style(title).unwrap().text;
    assert_eq!(text.family, "serif");
    let style = &tree
        .theme()
        .text_style("title")
        .expect("the title style")
        .text;
    assert_eq!(
        [Some(text.size), Some(text.line_height)],
        [style.size, style.line_height]
    );
    let node = tree.text_node(title).unwrap();
    assert_eq!(harness.text().committed(node).unwrap().line_count, 1);
    let menu = harness.rect(harness.find("New Game").unwrap()).unwrap();
    assert!(
        harness.rect(title).unwrap().max.y + widgets::size(tree, "title_space") <= menu.min.y,
        "well above the menu"
    );
    let width = menu.max.x - menu.min.x;
    assert!(
        (width - widgets::size(tree, "title_menu_width")).abs() < 0.5,
        "narrower: {width}"
    );
    // The version and "Saving is off", small in the corner.
    let viewport = harness.rect(root).unwrap();
    let margin = tree.theme().tokens.spacing.lg;
    let small = &tree
        .theme()
        .text_style("small")
        .expect("the small style")
        .text;
    let version = format!("Version {}", super::info().version);
    for (line, caption) in [version.as_str(), "Saving is off"].iter().enumerate() {
        let label = labelled(tree, root, caption).expect("a corner line");
        let rect = harness.rect(label).unwrap();
        assert_eq!(rect.min.x, margin, "{caption}");
        assert!(rect.min.y > menu.max.y, "{caption} below the menu");
        let style = &tree.resolved_style(label).unwrap().text;
        assert_eq!(
            (Some(style.size), Some(style.line_height)),
            (small.size, small.line_height)
        );
        if line == 1 {
            assert_eq!(rect.max.y, viewport.max.y - margin, "at the bottom");
        }
    }
}

#[test]
fn pause_and_dialogs_show_over_a_scrim_with_the_screen_below_drawn() {
    let mut harness = harness();
    start(&mut harness);
    let hud = harness.world().resource::<Hud>().root;
    tap(&mut harness, "state_pause");
    let pause = harness.front_modal().unwrap();
    let colors = harness.tree().theme().tokens.colors;
    let [r, g, b, _] = colors.background;
    assert_eq!(colors.scrim, [r, g, b, 184], "the background at 72 %");
    let scrim = |harness: &UiHarness, root| {
        let style = harness.tree().resolved_style(root).unwrap();
        let rect = harness.rect(root).unwrap();
        (
            style.background,
            [rect.min.x, rect.min.y, rect.width(), rect.height()],
        )
    };
    let window = *harness.world().resource::<tungsten::WindowSize>();
    let scale = harness
        .world()
        .resource::<tungsten::core::ScaleFactor>()
        .get();
    let viewport = [
        0.0,
        0.0,
        window.width as f32 / scale,
        window.height as f32 / scale,
    ];
    assert_eq!(
        scrim(&harness, pause),
        (colors.scrim, viewport),
        "pause dims the whole window"
    );
    let tree = harness.tree();
    assert_eq!(
        tree.visibility(hud),
        Some(Visibility::Visible),
        "the HUD under it"
    );
    assert!(tree.frozen(hud));
    let heading = labelled(tree, pause, "Paused").unwrap();
    let text = &tree.resolved_style(heading).unwrap().text;
    assert_eq!(text.family, "serif");
    assert_eq!(
        text.layout.align,
        TextAlign::Center,
        "a menu centres its heading"
    );
    // No user folder, so Quit to Title asks over the pause card.
    press(&mut harness, "Quit to Title");
    assert_eq!(top(&harness), Some(CONFIRM));
    let confirm = harness.front_modal().unwrap();
    assert_ne!(confirm, pause);
    let tree = harness.tree();
    assert_eq!(
        tree.visibility(pause),
        Some(Visibility::Visible),
        "pause stays drawn"
    );
    assert!(tree.frozen(pause), "and takes no input");
    assert_eq!(scrim(&harness, confirm).0, colors.scrim);
    press(&mut harness, "Stay");
    assert_eq!(harness.front_modal(), Some(pause));
    assert!(!harness.tree().frozen(pause));
}

#[test]
fn menu_changes_take_their_times() {
    let dir = user_folder("change-times");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    let dt = 1.0 / 60.0;
    harness.harness_mut().set_dt(dt);
    // A push acts on its first frame: pause opens with no change waiting.
    harness.tap_action("state_pause");
    assert_eq!(top(&harness), Some(PAUSE));
    assert!(tungsten_template_basic::shell::idle(harness.world()));
    // A pop: the card fades out over 0.08 s, then the stack pops it and the
    // screen below acts the frame after.
    let resume = harness.find("Resume").unwrap();
    assert!(harness.focus(resume));
    harness.harness_mut().press_action("ui_accept");
    harness.step(1);
    harness.harness_mut().release_action("ui_accept");
    let pop = steps_to_idle(&mut harness);
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    assert!(
        ((pop - 1) as f32 * dt - POP_SECS).abs() <= dt + 1e-4,
        "{pop} steps"
    );
    // A run change: the curtain's 0.24 s, from the question's Quit.
    tap(&mut harness, "state_pause");
    press(&mut harness, "Quit to Title");
    let quit = harness.find("Quit").unwrap();
    assert!(harness.focus(quit));
    harness.harness_mut().press_action("ui_accept");
    harness.step(1);
    harness.harness_mut().release_action("ui_accept");
    let run = steps_to_idle(&mut harness);
    assert_eq!(top(&harness), Some(TITLE));
    let curtain = RESET_SECS[0] + RESET_SECS[1];
    assert!(
        (run as f32 * dt - curtain).abs() <= dt + 1e-4,
        "{run} steps"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_run_change_fades_through_the_curtain_and_autosaves_the_new_run_once() {
    let dir = user_folder("curtain-autosave");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    press(&mut harness, "New Game");
    let normal = harness.find("Normal").unwrap();
    assert!(harness.focus(normal));
    harness.harness_mut().press_action("ui_accept");
    harness.step(1);
    harness.harness_mut().release_action("ui_accept");
    // The fade: `tungsten::screens::reset`'s pass in the theme's background.
    fn stack(harness: &UiHarness) -> &StateStack {
        harness.world().resource::<StateStack>()
    }
    let background = harness.tree().theme().tokens.colors.background;
    let background = background.map(|channel| f32::from(channel) / 255.0);
    let (mut peak, mut saves, mut written) = (0.0_f32, 0, None);
    for _ in 0..60 {
        harness.step(1);
        let Some(pass) = stack(&harness).transition_pass() else {
            break;
        };
        let faded = matches!(pass, PostPass::Fade(fade) if fade.color == background);
        assert!(faded, "the theme's background: {pass:?}");
        peak = peak.max(stack(&harness).transition_cover());
        if top(&harness) == Some(TITLE) {
            assert!(
                !slot_file(&dir, AUTOSAVES[0]).exists(),
                "nothing saved before the swap"
            );
        }
        let bytes = std::fs::read(slot_file(&dir, AUTOSAVES[0])).ok();
        if bytes.is_some() && bytes != written {
            saves += 1;
            written = bytes;
        }
    }
    assert!(
        stack(&harness).transition_pass().is_none(),
        "gone once faded"
    );
    assert_eq!(peak, 1.0, "opaque at the swap");
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    harness.step(10);
    assert_eq!(saves, 1, "the first frame's autosave, once");
    assert_eq!(std::fs::read(slot_file(&dir, AUTOSAVES[0])).ok(), written);
    assert_eq!(autosave_bytes(&dir)[1..], [None, None], "in one slot");
    let save = read(&dir, AUTOSAVES[0]);
    assert_eq!(save.meta.difficulty, Difficulty::Normal);
    assert_eq!(player_of(&save), PLAYER_START, "the new run's");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A run in `dir`, walked, then paused with `slot_1` holding a Hard run at
/// (50, 60), and Slot 1 activated on the Load screen.
fn load_under_the_curtain(dir: &Path) -> (UiHarness, [f32; 2]) {
    let mut harness = harness_with(UserFolder::At(dir.to_path_buf()));
    start(&mut harness);
    walk(&mut harness, 20);
    let walked = player_position(&harness).unwrap();
    let mut hard = save::capture(harness.world()).unwrap();
    hard.meta.difficulty = Difficulty::Hard;
    set_player(&mut hard, [50.0, 60.0]);
    SaveSlots::new(Some(dir.join("saves")))
        .save("slot_1", &hard)
        .unwrap();
    tap(&mut harness, "state_pause");
    press(&mut harness, "Load");
    let slot = harness.find("Slot 1").unwrap();
    assert!(harness.focus(slot));
    harness.harness_mut().press_action("ui_accept");
    harness.step(1);
    harness.harness_mut().release_action("ui_accept");
    assert!(tungsten_template_basic::shell::flow_pending(
        harness.world()
    ));
    (harness, walked)
}

/// How many more frames the sample player's `Health` stays hidden, and the
/// hidden `Health`.
struct Hidden(u32, Option<Health>);

/// A system before `shell_save` that hides the player's `Health` while
/// [`Hidden`] counts, so `capture` returns `None`, then gives it back.
struct HideHealth;

impl Plugin for HideHealth {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        world.insert_resource(Hidden(0, None));
        let hide = system("test_hide_health", hide_health).before("shell_save");
        schedule.add(Stage::PreUpdate, hide);
    }
}

fn hide_health(world: &mut World) {
    let Some(player) = world.get_resource::<SampleRun>().map(|run| run.player) else {
        return;
    };
    let Hidden(left, held) = world.remove_resource::<Hidden>().unwrap();
    let held = match left {
        0 => {
            if let Some(health) = held {
                world.insert(player, health);
            }
            None
        }
        _ => world.remove_component::<Health>(player).or(held),
    };
    world.insert_resource(Hidden(left.saturating_sub(1), held));
}

/// The game in `dir` with [`HideHealth`], hiding for `frames` frames of a
/// run once it starts.
fn hiding(dir: &Path, frames: u32) -> UiHarness {
    let mut app = super::app(UserFolder::At(dir.to_path_buf()));
    app.add_plugin(HideHealth);
    let mut harness = UiHarness::new(app);
    let manifest = harness.harness_mut().load_manifest(game::MANIFEST);
    manifest.expect("the manifest loads");
    harness.world_mut().insert_resource(Hidden(frames, None));
    harness.step(1);
    harness
}

/// The autosaves' writes over `frames` frames, as changes of their bytes.
fn autosaves(harness: &mut UiHarness, dir: &Path, frames: u32) -> usize {
    let mut bytes = autosave_bytes(dir);
    let mut writes = 0;
    for _ in 0..frames {
        harness.step(1);
        let now = autosave_bytes(dir);
        writes += now.iter().zip(&bytes).filter(|(a, b)| a != b).count();
        bytes = now;
    }
    writes
}

#[test]
fn a_first_autosave_waits_for_a_capture() {
    let dir = user_folder("first-autosave-waits");
    let mut harness = hiding(&dir, u32::MAX);
    start(&mut harness);
    assert_eq!(autosaves(&mut harness, &dir, 10), 0, "none while hidden");
    assert_eq!(autosave_bytes(&dir), [None, None, None]);
    harness.world_mut().resource_mut::<Hidden>().0 = 0;
    assert_eq!(
        autosaves(&mut harness, &dir, 20),
        1,
        "one, once it has a save"
    );
    assert_eq!(player_of(&read(&dir, AUTOSAVES[0])), PLAYER_START);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_requested_autosave_waits_for_a_capture() {
    let dir = user_folder("requested-autosave-waits");
    let mut harness = hiding(&dir, 0);
    start(&mut harness);
    assert_eq!(
        autosaves(&mut harness, &dir, 5),
        0,
        "the first came already"
    );
    assert!(slot_file(&dir, AUTOSAVES[0]).exists());
    harness.world_mut().resource_mut::<Hidden>().0 = u32::MAX;
    harness.step(1);
    request_autosave(harness.world_mut());
    assert_eq!(autosaves(&mut harness, &dir, 10), 0, "none while hidden");
    harness.world_mut().resource_mut::<Hidden>().0 = 0;
    assert_eq!(autosaves(&mut harness, &dir, 20), 1, "one for the request");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_close_during_a_run_change_saves_one_run_whole() {
    // Before the swap: the old run, whole.
    let dir = user_folder("close-curtain-before");
    let (mut harness, walked) = load_under_the_curtain(&dir);
    harness.step(2);
    assert_eq!(
        harness.world().resource::<RunState>().difficulty,
        Difficulty::Normal
    );
    harness.harness_mut().request_close();
    assert_eq!(harness.step(1), 1, "the last frame runs");
    // Over pause's autosave: the clock held, so no step ran since.
    let save = read(&dir, AUTOSAVES[1]);
    assert_eq!(
        (save.meta.difficulty, player_of(&save)),
        (Difficulty::Normal, walked)
    );
    let _ = std::fs::remove_dir_all(&dir);

    // Right after the swap, before the replace: the loaded run, whole.
    let dir = user_folder("close-curtain-after");
    let (mut harness, _) = load_under_the_curtain(&dir);
    while harness.world().resource::<RunState>().difficulty != Difficulty::Hard {
        assert_eq!(harness.step(1), 1);
    }
    harness.harness_mut().request_close();
    assert_eq!(harness.step(1), 1);
    // The loaded run's first autosave, in the slot left empty.
    let save = read(&dir, AUTOSAVES[2]);
    assert_eq!(
        (save.meta.difficulty, player_of(&save)),
        (Difficulty::Hard, [50.0, 60.0])
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pause_then_quit_game_keeps_the_earlier_autosaves() {
    let dir = user_folder("pause-quit-one-slot");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    walk(&mut harness, 20);
    request_autosave(harness.world_mut());
    harness.step(1);
    let earlier = autosave_bytes(&dir);
    assert!(earlier[0].is_some() && earlier[1].is_some() && earlier[2].is_none());
    assert_ne!(
        player_of(&read(&dir, AUTOSAVES[0])),
        player_of(&read(&dir, AUTOSAVES[1]))
    );
    walk(&mut harness, 20);
    let walked = player_position(&harness).unwrap();
    // Pause, Quit Game's question and the exit's last frame: one slot.
    tap(&mut harness, "state_pause");
    harness.step(1);
    press(&mut harness, "Quit Game");
    press(&mut harness, "Quit");
    assert!(harness.harness().exit_requested());
    assert_eq!(harness.step(1), 0, "the last frame ran");
    let now = autosave_bytes(&dir);
    assert_eq!(now[..2], earlier[..2], "the earlier autosaves stay");
    assert_eq!(player_of(&read(&dir, AUTOSAVES[2])), walked);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn autosave_off_writes_no_automatic_or_requested_save() {
    let dir = user_folder("autosave-off");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    let set = |harness: &mut UiHarness, on: bool| {
        harness.world_mut().resource_mut::<GameOptions>().autosave = on;
    };
    set(&mut harness, false);
    let none = [None, None, None];
    start(&mut harness);
    harness.step(5);
    assert_eq!(autosave_bytes(&dir), none, "the run's start");
    request_autosave(harness.world_mut());
    harness.step(5);
    assert_eq!(autosave_bytes(&dir), none, "request_autosave");
    tap(&mut harness, "state_pause");
    harness.step(1);
    assert_eq!(autosave_bytes(&dir), none, "pause");
    press(&mut harness, "Quit to Title");
    let lost = "Quit to the title? Progress since your last save will be lost.";
    assert!(harness.shows(lost), "quitting names the loss");
    assert_eq!(autosave_bytes(&dir), none, "quit");
    press(&mut harness, "Stay");
    press(&mut harness, "Resume");
    // On again: the dropped autosaves stay dropped; the next pause writes.
    set(&mut harness, true);
    harness.step(5);
    assert_eq!(autosave_bytes(&dir), none, "nothing kept for later");
    tap(&mut harness, "state_pause");
    harness.step(1);
    let paused = autosave_bytes(&dir);
    assert!(paused[0].is_some(), "a pause with the option on");
    press(&mut harness, "Resume");
    set(&mut harness, false);
    harness.harness_mut().request_close();
    assert_eq!(harness.step(1), 1, "the last frame runs");
    assert_eq!(autosave_bytes(&dir), paused, "the exit");
    // New Game asks over a ready autosave only while the option is on.
    tungsten_template_basic::shell::options::save(harness.world_mut());
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    assert!(!harness.world().resource::<GameOptions>().autosave);
    press(&mut harness, "New Game");
    press(&mut harness, "Normal");
    assert_eq!(top(&harness), Some(game::GAMEPLAY), "no question");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn one_screen_change_at_a_time() {
    let mut harness = harness();
    start(&mut harness);
    // Escape and a focus loss in one frame: one pause.
    harness.key_down(KeyCode::Escape);
    harness
        .world_mut()
        .resource_mut::<InputState>()
        .set_focused(false);
    harness.step(1);
    harness.key_up(KeyCode::Escape);
    settle(&mut harness);
    assert_eq!(top(&harness), Some(PAUSE));
    assert_eq!(depth(&harness), 2, "one pause");
    // A closing pause takes no second change: Resume twice pops once.
    let resume = harness.find("Resume").unwrap();
    assert!(harness.focus(resume));
    harness.harness_mut().press_action("ui_accept");
    harness.step(1);
    tungsten_template_basic::shell::push(
        harness.world_mut(),
        tungsten_template_basic::shell::pause::PauseState::default(),
    );
    harness.harness_mut().release_action("ui_accept");
    settle(&mut harness);
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    assert_eq!(depth(&harness), 1);
}

#[test]
fn delete_buttons_and_low_health_use_danger() {
    let dir = user_folder("danger");
    leave_autosave(&dir);
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    let danger = harness.tree().theme().tokens.colors.danger;
    press(&mut harness, "Load");
    let delete = harness.find("Delete Autosave 2").expect("a save to delete");
    assert_eq!(
        harness.tree().resolved_style(delete).unwrap().text.color,
        danger
    );
    tap(&mut harness, "ui_cancel");
    let _ = std::fs::remove_dir_all(&dir);

    let mut harness = super::harness();
    start(&mut harness);
    let accent = harness.tree().theme().tokens.colors.accent;
    let fill = |harness: &UiHarness| {
        let hud = harness.world().resource::<Hud>().bar.fill;
        harness.tree().resolved_style(hud).unwrap().background
    };
    assert_eq!(fill(&harness), accent, "full health");
    let player = player_entity(&harness);
    for (hurt, color) in [(3.0, accent), (1.0, danger)] {
        // 5 → 2, above a third; 2 → 1, a third or less.
        harness.step(31);
        assert_eq!(damage(harness.world_mut(), player, hurt), Hit::Hurt);
        harness.step(1);
        assert_eq!(fill(&harness), color, "after {hurt}");
    }
}

/// How many times each of the theme's menu sounds played, focus, activate
/// and back, over the audio the harness logged since `clear_audio_log`.
fn menu_sounds(harness: &UiHarness) -> [usize; 3] {
    let sounds = harness.tree().theme().sounds().clone();
    [sounds.focus, sounds.activate, sounds.back].map(|name| {
        let name = name.expect("a theme sound");
        harness.harness().plays(&name).len()
    })
}

#[test]
fn menu_sounds_play_on_move_activate_and_back() {
    let mut harness = harness();
    let once = |harness: &mut UiHarness, action: &str| {
        harness.harness_mut().clear_audio_log();
        tap(harness, action);
        menu_sounds(harness)
    };
    assert_eq!(
        once(&mut harness, "ui_down"),
        [1, 0, 0],
        "a press that moves focus"
    );
    let settings = harness.find("Settings").unwrap();
    assert!(harness.focus(settings));
    assert_eq!(once(&mut harness, "ui_accept"), [0, 1, 0], "an activation");
    assert_eq!(
        top(&harness),
        Some(tungsten_template_basic::shell::settings::SETTINGS)
    );
    assert_eq!(once(&mut harness, "ui_cancel"), [0, 0, 1], "a cancel");
    assert_eq!(top(&harness), Some(TITLE));
    press(&mut harness, "Settings");
    let leave = harness.find("Back").unwrap();
    assert!(harness.focus(leave));
    assert_eq!(once(&mut harness, "ui_accept"), [0, 0, 1], "Back is a back");
    // Focus a screen moves itself makes no sound: New Game's activation
    // alone, though the picker focuses its first difficulty.
    let new_game = harness.find("New Game").unwrap();
    assert!(harness.focus(new_game));
    assert_eq!(once(&mut harness, "ui_accept"), [0, 1, 0]);
    harness.harness_mut().clear_audio_log();
    harness.step(1);
    assert_eq!(menu_sounds(&harness), [0, 0, 0]);
}

#[test]
fn the_title_plays_its_song_until_a_run_starts() {
    let mut harness = harness();
    // The title came on the first frame, with its song.
    let song = harness.harness().plays(theme::TITLE_MUSIC);
    assert_eq!(song.len(), 1, "the title's song");
    let (song, looping, fade) = song[0];
    assert!(looping && fade == theme::TITLE_FADE);
    harness.harness_mut().clear_audio_log();
    tungsten_template_basic::shell::start_run(harness.world_mut(), RunStart::default(), None);
    settle(&mut harness);
    let stopped = harness.harness().stops();
    assert!(
        stopped.contains(&(song, theme::TITLE_FADE)),
        "a run fades it out: {stopped:?}"
    );
    tap(&mut harness, "state_pause");
    press(&mut harness, "Quit to Title");
    harness.harness_mut().clear_audio_log();
    press(&mut harness, "Quit");
    assert_eq!(
        harness.harness().plays(theme::TITLE_MUSIC).len(),
        1,
        "back again"
    );
}

#[test]
fn game_over_plays_its_sting_and_music_until_the_run_ends() {
    let mut harness = harness();
    start(&mut harness);
    harness.harness_mut().clear_audio_log();
    let player = player_entity(&harness);
    assert_eq!(damage(harness.world_mut(), player, 99.0), Hit::Killed);
    harness.step(1);
    settle(&mut harness);
    harness.step(30);
    assert_eq!(top(&harness), Some(GAME_OVER));
    let [sting, music] = theme::GAME_OVER_SOUNDS;
    let audio = harness.harness();
    assert_eq!(audio.plays(sting).len(), 1, "the sting, once");
    let music = audio.plays(music);
    assert_eq!(music.len(), 1, "game over's music");
    let (music, looping, fade) = music[0];
    assert!(looping && fade == theme::GAME_OVER_FADE);
    harness.harness_mut().clear_audio_log();
    press(&mut harness, "Quit to Title");
    assert!(
        harness
            .harness()
            .stops()
            .contains(&(music, theme::GAME_OVER_FADE)),
        "its music stops with the run"
    );
}

/// The game clock's elapsed game seconds.
fn game_clock(harness: &UiHarness) -> f64 {
    harness.world().resource::<Time>().elapsed()
}

/// Steps 10 frames and whether the game clock ran through them, neither
/// held nor paused.
fn clock_runs(harness: &mut UiHarness) -> bool {
    let at = game_clock(harness);
    harness.step(10);
    let time = harness.world().resource::<Time>();
    !time.is_held() && !time.is_paused() && game_clock(harness) > at
}

/// A run at Hard, started through the shell.
fn start_hard(harness: &mut UiHarness) {
    let difficulty = Difficulty::Hard;
    let start = RunStart {
        difficulty,
        save: None,
    };
    tungsten_template_basic::shell::start_run(harness.world_mut(), start, None);
}

#[test]
fn a_change_of_run_saves_the_old_run_whole_and_enters_with_its_run_state() {
    let difficulty = |harness: &UiHarness| {
        let run = harness.world().get_resource::<RunState>();
        run.map(|run| run.difficulty)
    };
    // The frames from a change of run's request to its swap, measured.
    let mut probe = harness();
    start(&mut probe);
    start_hard(&mut probe);
    let mut swap = 0;
    while difficulty(&probe) != Some(Difficulty::Hard) {
        probe.step(1);
        swap += 1;
        assert!(swap < 60, "the swap never came");
    }
    // An autosave the old run asked for that first captures on the swap's
    // frame, its player hidden until then.
    let dir = user_folder("change-of-run-save");
    let mut harness = hiding(&dir, 0);
    start(&mut harness);
    walk(&mut harness, 20);
    let walked = player_position(&harness).unwrap();
    harness.step(30);
    let before = autosave_bytes(&dir);
    request_autosave(harness.world_mut());
    harness.world_mut().resource_mut::<Hidden>().0 = swap - 1;
    start_hard(&mut harness);
    for frame in 1..swap {
        harness.step(1);
        assert_eq!(autosave_bytes(&dir), before, "frame {frame}: none yet");
    }
    harness.step(1);
    assert_eq!(top(&harness), Some(game::GAMEPLAY), "the swap's frame");
    assert_eq!(
        difficulty(&harness),
        Some(Difficulty::Hard),
        "entered with its run state"
    );
    let now = autosave_bytes(&dir);
    let changed: Vec<_> = (0..now.len())
        .filter(|at| now[*at] != before[*at])
        .collect();
    assert_eq!(changed.len(), 1, "one save on the swap's frame");
    let old = read(&dir, AUTOSAVES[changed[0]]);
    assert_eq!(
        old.meta.difficulty,
        Difficulty::Normal,
        "the old run's state"
    );
    assert_eq!(player_of(&old), walked, "and its world");
    harness.step(2);
    let new = autosave_bytes(&dir);
    let next = (0..new.len()).find(|at| new[*at] != now[*at]);
    let first = read(&dir, AUTOSAVES[next.expect("the new run's first autosave")]);
    assert_eq!(first.meta.difficulty, Difficulty::Hard);
    assert_eq!(player_of(&first), PLAYER_START);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_clock_holds_under_pause() {
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "state_pause");
    assert_eq!(top(&harness), Some(PAUSE));
    let time = harness.world().resource::<Time>();
    assert!(time.is_held(), "the stack's hold");
    assert!(!time.is_paused(), "not the game's own pause");
    let at = game_clock(&harness);
    harness.step(30);
    assert_eq!(game_clock(&harness), at, "held");
    tap(&mut harness, "state_pause");
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    assert!(clock_runs(&mut harness), "runs again");
}

#[test]
fn a_load_from_pause_runs_the_game_clock() {
    let dir = user_folder("load-from-pause-clock");
    let (mut harness, _) = load_under_the_curtain(&dir);
    settle(&mut harness);
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    assert!(clock_runs(&mut harness), "the loaded run's clock");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_retry_from_game_over_runs_the_game_clock() {
    let mut harness = harness();
    start(&mut harness);
    kill(&mut harness);
    assert!(harness.world().resource::<Time>().is_held());
    press(&mut harness, "Retry");
    settle(&mut harness);
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    assert!(clock_runs(&mut harness), "the new run's clock");
}
