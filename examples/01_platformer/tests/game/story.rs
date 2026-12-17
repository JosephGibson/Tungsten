//! The lamplighter by the cave mouth and the lost lantern: the intro the
//! first talk plays, a talk's greeting, the quest declined and taken, the
//! lantern found in the cellar, its return for two draughts, and the quest
//! through a save.

use example_01_platformer::features::level;
use example_01_platformer::features::level::components::Zoom;
use example_01_platformer::features::player::components::Lantern;
use example_01_platformer::features::spells::components::Spell;
use example_01_platformer::game;
use example_01_platformer::save;
use example_01_platformer::shell::{self as game_shell, RunStart};
use glam::Vec2;
use tungsten::core::ui::UiKey;
use tungsten::core::{CameraController, Entity, KeyCode, SaveId, Saved, Time, Transform};
use tungsten::kit::{
    Barks, Damaged, Dialogue, Flags, Health, Interactable, Inventory, QuestStatus, Quests,
    centre_of, cutscene,
};
use tungsten::story::DIALOGUE_SCREEN;
use tungsten::testing::UiHarness;
use tungsten::{WindowSize, areas};

use crate::{
    body_offset, calm, harness, mana, player_entity, player_half, run, settle, tap, teleport, top,
};

/// The lamplighter's place, its sprite's anchor at its feet.
const PLACE: &str = "prefab.lamplighter";
const QUEST: &str = "lost_lantern";
const ACCEPT: &str = "I'll bring it up.";
const INTRO: &str = "lamplighter_intro";
const HOY: &str = "Hoy! Over here, by the rock!";

/// Registers the art as a load does, so the kit's interact finds the
/// lamplighter's centre where it draws, not at its top-left.
fn art(harness: &mut UiHarness) {
    let sprites = harness.harness_mut().register_sprites(game::MANIFEST);
    sprites.expect("the manifest's sprites");
}

/// A New Game, its art registered and its foes calmed.
fn begin() -> UiHarness {
    let (mut harness, _) = run();
    art(&mut harness);
    calm(&mut harness);
    harness
}

/// Stands the player at the lamplighter, its feet on his place's floor.
fn stand(harness: &mut UiHarness) {
    let feet = level::marker(harness.world(), PLACE).expect("the map places the lamplighter");
    let player = player_entity(harness);
    teleport(
        harness,
        player,
        feet - Vec2::new(0.0, player_half().y + 0.5),
    );
    harness.step(30);
}

/// Stands the player at the lamplighter and presses `interact`.
fn call(harness: &mut UiHarness) {
    stand(harness);
    tap(harness, "interact");
}

/// Calls the lamplighter and waits out the intro the first talk plays.
fn talk(harness: &mut UiHarness) {
    call(harness);
    let talking = |harness: &UiHarness| {
        node(harness).is_some() || cutscene::running(harness.world()).is_none()
    };
    assert!(until(harness, 600, talking), "the intro ends at its talk");
    harness.step(2);
    settle(harness);
}

/// Steps until `done` holds, at most `frames` frames; whether it does.
fn until(harness: &mut UiHarness, frames: u32, done: impl Fn(&UiHarness) -> bool) -> bool {
    for _ in 0..frames {
        if done(harness) {
            return true;
        }
        harness.step(1);
    }
    done(harness)
}

/// The lamplighter, the one interactable that talks.
fn lamplighter(harness: &UiHarness) -> Entity {
    let world = harness.world();
    let found = world
        .query::<(Entity, &Interactable)>()
        .find(|(_, it)| it.verb() == "Talk");
    found.expect("the lamplighter").0
}

/// Whether the last frame drew the lamplighter's prompt, "… Talk".
fn prompted(harness: &UiHarness) -> bool {
    harness.harness().draw().is_some_and(|draw| {
        let mut labels = draw.world_labels.iter();
        labels.any(|label| label.content.ends_with(" Talk"))
    })
}

/// The camera's drawn centre and height.
fn view(harness: &UiHarness) -> (Vec2, f32) {
    let frame = harness.world().resource::<CameraController>().frame();
    (frame.corner + frame.size * 0.5, frame.size.y)
}

/// Whether two views share their centre and height.
fn near(view: (Vec2, f32), other: (Vec2, f32)) -> bool {
    view.0.distance(other.0) < 1.0 && (view.1 - other.1).abs() < 0.5
}

fn met(harness: &UiHarness) -> bool {
    let flags = harness.world().get_resource::<Flags>();
    flags.is_some_and(|flags| flags.has("lamplighter.met"))
}

/// The talk's node and its line.
fn said(harness: &UiHarness) -> Option<(String, String)> {
    let talk = harness.world().get_resource::<Dialogue>()?.current()?;
    let line = talk.line().map_or("", |line| line.text());
    Some((talk.node().to_owned(), line.to_owned()))
}

fn node(harness: &UiHarness) -> Option<String> {
    said(harness).map(|(node, _)| node)
}

/// Reads on to the choice `text` and takes it.
fn choose(harness: &mut UiHarness, text: &str) {
    for _ in 0..8 {
        let talk = harness.world().resource::<Dialogue>().current();
        let talk = talk.expect("a talk to the choice");
        if talk.choosing() {
            let index = talk.choices().find(|&(_, choice)| choice == text);
            let (index, _) = index.unwrap_or_else(|| panic!("no choice `{text}`"));
            assert!(Dialogue::choose(harness.world_mut(), index));
            return;
        }
        assert!(Dialogue::advance(harness.world_mut()));
    }
    panic!("no choice in eight lines");
}

/// Reads the talk to its end and lets the box close.
fn finish(harness: &mut UiHarness) {
    for _ in 0..8 {
        if harness.world().resource::<Dialogue>().current().is_none() {
            break;
        }
        Dialogue::advance(harness.world_mut());
    }
    assert_eq!(node(harness), None, "the talk ended");
    harness.step(2);
    settle(harness);
}

/// The quest's status and stage, on the player.
fn quest(harness: &UiHarness) -> Option<(QuestStatus, String)> {
    let quests = harness.world().get::<Quests>(player_entity(harness))?;
    let state = quests.get(QUEST)?;
    Some((state.status(), state.stage().to_owned()))
}

fn active(stage: &str) -> Option<(QuestStatus, String)> {
    Some((QuestStatus::Active, stage.to_owned()))
}

/// How many of `base` the satchel holds.
fn held(harness: &UiHarness, base: &str) -> u32 {
    let player = player_entity(harness);
    let bag = harness.world().get::<Inventory>(player).unwrap();
    let items = bag.cells().flatten().filter(|item| item.base() == base);
    items.map(|item| item.count()).sum()
}

/// A run whose player took the quest.
fn accepted() -> UiHarness {
    let mut harness = begin();
    talk(&mut harness);
    choose(&mut harness, ACCEPT);
    assert_eq!(node(&harness).as_deref(), Some("accepted"));
    finish(&mut harness);
    harness
}

/// Starts the cellar and walks the player onto its lantern.
fn take_lantern(harness: &mut UiHarness) {
    areas::start(harness.world_mut(), "cellar").expect("the cellar starts");
    let lantern = SaveId::authored("cellar.keepsake");
    let world = harness.world();
    let found = world
        .query::<(Entity, &Saved)>()
        .find(|(_, saved)| saved.id() == lantern);
    let (lantern, _) = found.expect("the lantern on the cellar's floor");
    let foot = world.get::<Transform>(lantern).unwrap().position;
    let player = player_entity(harness);
    teleport(
        harness,
        player,
        foot - Vec2::new(0.0, player_half().y + 0.5),
    );
    harness.step(10);
    assert_eq!(held(harness, "keepsake"), 1, "taken");
}

/// Leaves the cellar through the areas driver, as its exit does, to
/// stand at the lamplighter: a landing is the body's corner, its feet
/// on his place's floor.
fn leave(harness: &mut UiHarness) {
    let feet = level::marker(harness.world(), PLACE).expect("the lamplighter's place");
    let at = feet - Vec2::new(0.0, player_half().y + 0.5) - body_offset();
    let player = player_entity(harness);
    areas::leave(harness.world_mut(), player, at).expect("a leave");
    for _ in 0..300 {
        harness.step(1);
        if !areas::changing(harness.world()) {
            break;
        }
    }
    assert_eq!(harness.world().resource::<areas::Areas>().current(), None);
}

/// Loads `save` into a fresh game as Continue does.
fn loaded(save: save::SaveGame) -> UiHarness {
    let mut fresh = harness();
    fresh.world_mut().resource_mut::<Time>().pause();
    game_shell::start_run(fresh.world_mut(), RunStart::from(save), None);
    settle(&mut fresh);
    art(&mut fresh);
    fresh.world_mut().resource_mut::<Time>().resume();
    fresh.step(2);
    assert_eq!(top(&fresh), Some(game::GAMEPLAY));
    fresh
}

#[test]
fn talking_shows_the_greeting() {
    let mut harness = begin();
    talk(&mut harness);
    assert_eq!(top(&harness), Some(DIALOGUE_SCREEN), "the box up");
    let greeting = "Evening, courier. Mind the water.";
    assert_eq!(said(&harness), Some(("greet".into(), greeting.into())));
    let flags = harness.world().get_resource::<Flags>();
    let called = flags.is_some_and(|flags| flags.has("lamplighter.called"));
    assert!(!called, "the rule took the call");
}

#[test]
fn the_second_greeting_wraps_inside_the_box() {
    let mut harness = begin();
    let window = WindowSize {
        width: 1280,
        height: 720,
    };
    harness.world_mut().insert_resource(window);
    talk(&mut harness);
    assert!(Dialogue::advance(harness.world_mut()), "his second line");
    let line = "My lantern fell down the cellar through that door in the rock, and these knees won't take its steps.";
    assert!(
        until(&mut harness, 600, |harness| harness.shows(line)),
        "the line shown whole"
    );
    harness.step(2);
    let rect = |key: &str| {
        let id = harness.find_key(UiKey::new(key));
        let id = id.unwrap_or_else(|| panic!("no shown widget keyed {key}"));
        harness.rect(id).expect("a laid-out widget")
    };
    let (text, card) = (rect("text"), rect("card"));
    // The shell theme's text line, 22 units tall: a wrapped line takes two.
    let lines = (text.max.y - text.min.y) / 22.0;
    assert!(lines > 1.5, "the line wraps: {lines} lines");
    let inside = text.min.x >= card.min.x
        && text.min.y >= card.min.y
        && text.max.x <= card.max.x
        && text.max.y <= card.max.y;
    assert!(inside, "the line's text {text:?} inside the box {card:?}");
}

/// The frame's hits on `entity`: each its amount and its source's prefab,
/// save ID and body centre.
fn hits_on(harness: &UiHarness, entity: Entity) -> Vec<String> {
    let world = harness.world();
    let source = |source: Entity| {
        let saved = world.get::<Saved>(source);
        let prefab = saved.and_then(Saved::prefab).unwrap_or("?");
        let at = centre_of(world, source);
        format!("{prefab} {:?} at {at:?}", saved.map(Saved::id))
    };
    let hits = harness.harness().events::<Damaged>();
    hits.filter(|hit| hit.entity == entity)
        .map(|hit| format!("{} from {:?}", hit.amount, hit.source.map(source)))
        .collect()
}

#[test]
fn the_intro_plays_out_with_the_courier_whole() {
    // Every foe awake, unlike `begin`'s calm: the courier waits 5 s by the
    // cellar's door, then 5 s at the lamplighter, and calls him.
    let (mut harness, _) = run();
    art(&mut harness);
    let player = player_entity(&harness);
    let mut hits = Vec::new();
    for name in [level::rooms::DOOR, PLACE] {
        let feet = level::marker(harness.world(), name).expect("the map's marker");
        teleport(
            &mut harness,
            player,
            feet - Vec2::new(0.0, player_half().y + 0.5),
        );
        for _ in 0..300 {
            harness.step(1);
            hits.extend(hits_on(&harness, player));
        }
    }
    for frame in 0..900 {
        match frame {
            0 => harness.harness_mut().press_action("interact"),
            1 => harness.harness_mut().release_action("interact"),
            _ if frame > 1 && node(&harness).is_some() => break,
            _ => {}
        }
        harness.step(1);
        hits.extend(hits_on(&harness, player));
    }
    assert_eq!(
        node(&harness).as_deref(),
        Some("greet"),
        "the intro ends at his talk"
    );
    assert!(
        hits.is_empty(),
        "the courier hit by the door, at the lamplighter or in the intro: {hits:?}"
    );
    let health = harness
        .world()
        .get::<Health>(player)
        .expect("the courier's health");
    assert_eq!(health.current(), health.max(), "the courier whole");
}

#[test]
fn the_lamplighters_prompt_hides_while_his_talk_is_open() {
    let mut harness = begin();
    stand(&mut harness);
    assert!(prompted(&harness), "his prompt over him");
    talk(&mut harness);
    assert_eq!(node(&harness).as_deref(), Some("greet"), "his talk open");
    for _ in 0..3 {
        harness.step(1);
        assert!(!prompted(&harness), "no prompt over his open talk");
    }
    choose(&mut harness, "Not tonight.");
    finish(&mut harness);
    let ended = |harness: &UiHarness| cutscene::running(harness.world()).is_none();
    assert!(
        until(&mut harness, 60, ended),
        "the intro ends with the talk"
    );
    harness.step(2);
    assert!(prompted(&harness), "back once the talk ended");
}

#[test]
fn declining_starts_no_quest() {
    let mut harness = begin();
    talk(&mut harness);
    choose(&mut harness, "Not tonight.");
    assert_eq!(node(&harness).as_deref(), Some("declined"));
    finish(&mut harness);
    assert_eq!(quest(&harness), None);
    assert_eq!(top(&harness), Some(game::GAMEPLAY), "the box closed");
}

#[test]
fn accepting_starts_the_lost_lantern_and_a_talk_reminds() {
    let mut harness = accepted();
    assert_eq!(quest(&harness), active("asked"));
    talk(&mut harness);
    assert_eq!(node(&harness).as_deref(), Some("reminder"));
}

#[test]
fn taking_the_lantern_in_the_cellar_reads_found() {
    let mut harness = accepted();
    take_lantern(&mut harness);
    assert_eq!(quest(&harness), active("found"));
}

#[test]
fn the_return_takes_the_lantern_for_two_draughts_and_reads_returned() {
    let mut harness = accepted();
    take_lantern(&mut harness);
    leave(&mut harness);
    assert_eq!(quest(&harness), active("found"), "kept past the leave");
    let draughts = held(&harness, "health_draught");
    talk(&mut harness);
    assert_eq!(node(&harness).as_deref(), Some("return"));
    finish(&mut harness);
    assert_eq!(held(&harness, "keepsake"), 0, "the lantern given back");
    assert_eq!(held(&harness, "health_draught"), draughts + 2);
    let done = Some((QuestStatus::Done, "returned".to_owned()));
    assert_eq!(quest(&harness), done, "done at its last stage");
    talk(&mut harness);
    assert_eq!(node(&harness).as_deref(), Some("thanks"));
}

#[test]
fn a_lantern_taken_first_goes_back_at_the_first_talk() {
    let mut harness = begin();
    take_lantern(&mut harness);
    leave(&mut harness);
    let draughts = held(&harness, "health_draught");
    talk(&mut harness);
    assert_eq!(node(&harness).as_deref(), Some("spotted"));
    finish(&mut harness);
    assert_eq!(held(&harness, "keepsake"), 0);
    assert_eq!(held(&harness, "health_draught"), draughts + 2);
    let done = Some((QuestStatus::Done, "returned".to_owned()));
    assert_eq!(quest(&harness), done);
}

#[test]
fn the_quest_keeps_through_a_save() {
    let harness = accepted();
    let saved = save::capture(harness.world()).expect("a save");
    let mut fresh = loaded(saved);
    assert_eq!(quest(&fresh), active("asked"));
    calm(&mut fresh);
    talk(&mut fresh);
    assert_eq!(node(&fresh).as_deref(), Some("reminder"));
}

#[test]
fn the_first_talk_plays_the_intro_then_the_talk() {
    let mut harness = begin();
    // A zoom other than 1, which the intro's camera keeps.
    harness.world_mut().resource_mut::<Zoom>().0 = 1.25;
    stand(&mut harness);
    let start = view(&harness);
    tap(&mut harness, "interact");
    assert_eq!(cutscene::running(harness.world()), Some(INTRO));
    assert_eq!(node(&harness), None, "no talk yet");
    let lamp = lamplighter(&harness);
    let barked = |harness: &UiHarness| {
        let barks = harness.world().get_resource::<Barks>();
        barks.and_then(|barks| barks.text_of(lamp)) == Some(HOY)
    };
    assert!(until(&mut harness, 120, barked), "the line said");
    let middle = centre_of(harness.world(), lamp).unwrap();
    let on = view(&harness);
    assert!(
        near(on, (middle, start.1)),
        "the pan's point, which `lamplighter_intro.json` restates, on the lamplighter's centre {middle}: {on:?}"
    );
    assert!(until(&mut harness, 300, |harness| node(harness).is_some()));
    assert_eq!(node(&harness).as_deref(), Some("greet"), "then the talk");
    assert_eq!(
        cutscene::running(harness.world()),
        Some(INTRO),
        "its last step"
    );
    assert!(met(&harness));
    harness.step(5);
    assert!(near(view(&harness), start), "back: {:?}", view(&harness));
    choose(&mut harness, "Not tonight.");
    finish(&mut harness);
    let ended = |harness: &UiHarness| cutscene::running(harness.world()).is_none();
    assert!(until(&mut harness, 60, ended), "it ends with the talk");
    harness.step(2);
    assert!(near(view(&harness), start), "no jump: {:?}", view(&harness));
}

#[test]
fn the_second_talk_plays_no_intro() {
    let mut harness = begin();
    talk(&mut harness);
    choose(&mut harness, "Not tonight.");
    finish(&mut harness);
    call(&mut harness);
    assert_eq!(cutscene::running(harness.world()), None);
    assert_eq!(node(&harness).as_deref(), Some("greet"), "the talk at once");
}

#[test]
fn a_cast_pressed_during_the_intro_casts_nothing() {
    let mut harness = begin();
    let player = player_entity(&harness);
    // The staff light off, which would spend mana of its own.
    harness.world_mut().get_mut::<Lantern>(player).unwrap().on = false;
    crate::choose(&mut harness, Spell::ForcePush);
    call(&mut harness);
    let cast = |harness: &mut UiHarness| {
        let before = mana(harness);
        harness.harness_mut().press_action("cast");
        harness.step(3);
        harness.harness_mut().release_action("cast");
        harness.step(1);
        before - mana(harness)
    };
    assert!(cast(&mut harness) <= 0.0, "locked");
    assert_eq!(cutscene::running(harness.world()), Some(INTRO));
    assert!(cutscene::skip(harness.world_mut()));
    harness.step(2);
    assert!(
        cast(&mut harness) > 9.0,
        "the push casts once the intro ends"
    );
}

/// The kit's skip drops a cutscene's talk steps, so a skipped intro ends
/// with no talk; its flag set, the next call talks at once.
#[test]
fn a_skip_ends_the_intro_and_the_next_call_talks() {
    let mut harness = begin();
    stand(&mut harness);
    let start = view(&harness);
    tap(&mut harness, "interact");
    harness.step(30);
    assert!(cutscene::skip(harness.world_mut()));
    harness.step(2);
    assert_eq!(cutscene::running(harness.world()), None);
    assert_eq!(node(&harness), None, "the talk step dropped");
    assert!(met(&harness), "its cue's flag set");
    assert!(near(view(&harness), start), "back: {:?}", view(&harness));
    call(&mut harness);
    assert_eq!(cutscene::running(harness.world()), None);
    assert_eq!(node(&harness).as_deref(), Some("greet"));
}

/// Escape, both the story UI's `ui_cancel` and 01's `state_pause`, skips
/// the intro and opens no pause: the shell's pause key waits out a
/// cutscene.
#[test]
fn escape_during_the_intro_skips_it_and_opens_no_pause() {
    let mut harness = begin();
    call(&mut harness);
    harness.step(30);
    assert_eq!(cutscene::running(harness.world()), Some(INTRO));
    harness.tap_key(KeyCode::Escape);
    settle(&mut harness);
    assert_eq!(cutscene::running(harness.world()), None, "skipped");
    assert_eq!(top(&harness), Some(game::GAMEPLAY), "no pause");
}

#[test]
fn a_new_run_during_the_intro_ends_it_and_plays_it_afresh() {
    let mut harness = begin();
    call(&mut harness);
    harness.step(30);
    assert_eq!(cutscene::running(harness.world()), Some(INTRO));
    game_shell::start_run(harness.world_mut(), RunStart::default(), None);
    settle(&mut harness);
    harness.step(2);
    assert_eq!(
        cutscene::running(harness.world()),
        None,
        "ended with its run"
    );
    assert!(!met(&harness), "a new run's flags start empty");
    calm(&mut harness);
    call(&mut harness);
    assert_eq!(cutscene::running(harness.world()), Some(INTRO));
}
