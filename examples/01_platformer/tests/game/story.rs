//! The lamplighter by the cave mouth and the lost lantern: a talk's
//! greeting, the quest declined and taken, the lantern found in the
//! cellar, its return for two draughts, and the quest through a save.

use example_01_platformer::features::level;
use example_01_platformer::game;
use example_01_platformer::save;
use example_01_platformer::shell::{self as game_shell, RunStart};
use glam::Vec2;
use tungsten::areas;
use tungsten::core::{Entity, SaveId, Saved, Time, Transform};
use tungsten::kit::{Dialogue, Flags, Inventory, QuestStatus, Quests};
use tungsten::story::DIALOGUE_SCREEN;
use tungsten::testing::UiHarness;

use crate::{calm, harness, player_entity, run, settle, tap, teleport, top};

/// The lamplighter's place, its sprite's top-left.
const PLACE: &str = "prefab.lamplighter";
const QUEST: &str = "lost_lantern";
const ACCEPT: &str = "I'll bring it up.";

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

/// Stands the player at the lamplighter and presses `interact`.
fn talk(harness: &mut UiHarness) {
    let at = level::marker(harness.world(), PLACE).expect("the map places the lamplighter");
    let player = player_entity(harness);
    teleport(harness, player, at + Vec2::splat(48.0));
    harness.step(2);
    tap(harness, "interact");
}

/// The talk's node and its line.
fn said(harness: &UiHarness) -> Option<(String, String)> {
    let talk = harness.world().resource::<Dialogue>().current()?;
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
    let at = world.get::<Transform>(lantern).unwrap().position;
    let player = player_entity(harness);
    teleport(harness, player, at + Vec2::new(18.0, 0.0));
    harness.step(10);
    assert_eq!(held(harness, "keepsake"), 1, "taken");
}

/// Leaves the cellar through the areas driver, as its exit does, to
/// stand at the lamplighter.
fn leave(harness: &mut UiHarness) {
    let at = level::marker(harness.world(), PLACE).expect("the lamplighter's place");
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
