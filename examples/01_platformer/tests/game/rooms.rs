//! The cellar: a room the areas driver spawns past the map's east edge. Its
//! door at the ravine's cave mouth travels there behind a fade, the camera
//! keeping to the room and no banner naming it; its exit leaves for the
//! door; a keepsake taken there stays taken, through a save too; a save in it
//! continues there.

use example_01_platformer::features::level::{self, rooms};
use example_01_platformer::features::run::{Run, banner};
use example_01_platformer::game;
use example_01_platformer::save;
use example_01_platformer::shell::{self as game_shell, RunStart};
use glam::Vec2;
use tungsten::WindowSize;
use tungsten::areas::{self, Areas};
use tungsten::core::assets::room::{PlaceShape, RoomRegistry};
use tungsten::core::post::ScreenFade;
use tungsten::core::{
    CameraBounds, CameraRig, CameraState, Entity, Position, SaveId, Saved, Time, Transform,
};
use tungsten::kit::{GroundItem, Interactor, Inventory};
use tungsten::testing::UiHarness;

use crate::{calm, centre, harness, player_entity, player_half, run, settle, tap, teleport, top};

/// The cellar's box in the world.
const CELLAR: (Vec2, Vec2) = (rooms::ROOMS_AT, Vec2::new(29_568.0 + 1_280.0, 640.0));

fn room(harness: &UiHarness) -> Option<String> {
    let areas = harness.world().resource::<Areas>();
    areas.current().map(str::to_owned)
}

fn bounds(harness: &UiHarness) -> Option<CameraBounds> {
    let player = player_entity(harness);
    harness.world().get::<CameraRig>(player).unwrap().bounds
}

fn point(harness: &UiHarness) -> Vec2 {
    let player = player_entity(harness);
    harness.world().get::<Position>(player).unwrap().0
}

/// Steps until no change is in flight, at most 300 frames, and returns the
/// most the fade covered and each name the banner began to show.
fn travelled(harness: &mut UiHarness) -> (f32, Vec<String>) {
    let (mut covered, mut seen) = (0.0_f32, Vec::new());
    for _ in 0..300 {
        let before = banner::shown(harness.world()).map(str::to_owned);
        harness.step(1);
        let after = banner::shown(harness.world()).map(str::to_owned);
        if after.is_some() && after != before {
            seen.extend(after);
        }
        let fade = harness.world().get_resource::<ScreenFade>();
        covered = covered.max(fade.map_or(0.0, |fade| fade.0.progress));
        if !areas::changing(harness.world()) {
            break;
        }
    }
    assert!(!areas::changing(harness.world()), "the change ended");
    harness.step(1);
    (covered, seen)
}

/// Stands the player's feet at `feet` and presses `interact` once its
/// interactor focuses `what`.
fn press_at(harness: &mut UiHarness, feet: Vec2, what: &str) {
    let player = player_entity(harness);
    teleport(
        harness,
        player,
        feet - Vec2::new(0.0, player_half().y + 0.5),
    );
    harness.step(2);
    let focus = harness.world().get::<Interactor>(player).unwrap().focus();
    assert!(focus.is_some(), "the player stands at the {what}");
    tap(harness, "interact");
}

/// The door's feet on the map.
fn door(harness: &UiHarness) -> Vec2 {
    level::marker(harness.world(), rooms::DOOR).expect("the map places the cellar's door")
}

/// A run at the door, travelled into the cellar.
fn in_cellar() -> UiHarness {
    let (mut harness, _) = run();
    calm(&mut harness);
    let feet = door(&harness);
    press_at(&mut harness, feet, "door");
    travelled(&mut harness);
    assert_eq!(room(&harness).as_deref(), Some("cellar"));
    harness
}

/// The cellar's object `id`, live.
fn object(harness: &UiHarness, id: &str) -> Option<Entity> {
    let world = harness.world();
    world
        .query::<(Entity, &Saved)>()
        .find(|(_, saved)| saved.id() == SaveId::authored(id))
        .map(|(entity, _)| entity)
}

/// Out of the cellar by its exit, to the door.
fn leave(harness: &mut UiHarness) {
    let exit = object(harness, rooms::EXIT).expect("the exit");
    let at = harness.world().get::<Transform>(exit).unwrap().position;
    press_at(harness, at + Vec2::new(0.0, player_half().y), "exit");
    travelled(harness);
}

/// Loads `save` into a fresh game as Continue does.
fn loaded(save: save::SaveGame) -> UiHarness {
    let mut fresh = harness();
    fresh.world_mut().resource_mut::<Time>().pause();
    game_shell::start_run(fresh.world_mut(), RunStart::from(save), None);
    settle(&mut fresh);
    fresh.world_mut().resource_mut::<Time>().resume();
    fresh.step(2);
    assert_eq!(top(&fresh), Some(game::GAMEPLAY));
    fresh
}

#[test]
fn the_door_travels_to_the_cellar_behind_a_fade_with_no_banner() {
    let (mut harness, _) = run();
    calm(&mut harness);
    let feet = door(&harness);
    press_at(&mut harness, feet, "door");
    let area = harness.world().resource::<Run>().area.clone();
    let (covered, seen) = travelled(&mut harness);
    assert_eq!(covered, 1.0, "the fade covered the change");
    assert_eq!(room(&harness).as_deref(), Some("cellar"));
    let registry = harness.world().resource::<RoomRegistry>();
    let entry = match registry.place("cellar", "entry").map(|place| &place.shape) {
        Some(PlaceShape::Point(point)) => rooms::ROOMS_AT + *point,
        other => panic!("the cellar's entry is a point, not {other:?}"),
    };
    let at = point(&harness);
    assert_eq!(at.x, entry.x, "the player at the entry");
    assert!((at.y - entry.y).abs() < 4.0, "{at} at {entry}");
    assert_eq!(
        bounds(&harness),
        Some(CameraBounds::new(CELLAR.0, CELLAR.1))
    );
    let exit = object(&harness, rooms::EXIT).expect("the room's exit, live");
    let exit_at = harness.world().get::<Transform>(exit).unwrap().position;
    assert_eq!(
        exit_at,
        rooms::ROOMS_AT + Vec2::new(2.5, 8.5) * 64.0,
        "the room at its origin"
    );
    assert!(seen.is_empty(), "no banner: {seen:?}");
    let now = harness.world().resource::<Run>().area.clone();
    assert_eq!(now, area, "the run's area stays the ravine's");
}

#[test]
fn the_cellars_view_keeps_inside_its_box() {
    // 16:9, the height's fit; 32:9, the width's; and a tall window.
    let mut harness = in_cellar();
    for (width, height) in [(1280, 720), (2560, 720), (720, 1280)] {
        harness
            .world_mut()
            .insert_resource(WindowSize { width, height });
        harness.step(60);
        let camera = *harness.world().resource::<CameraState>();
        let (min, max) = camera.visible_world_aabb(width as f32, height as f32);
        let (low, high) = CELLAR;
        let inside = min.cmpge(low - 0.5).all() && max.cmple(high + 0.5).all();
        assert!(
            inside,
            "at {width}x{height} the view {min}..{max} inside the cellar's box {low}..{high}"
        );
    }
}

#[test]
fn the_exit_leaves_for_the_door() {
    let mut harness = in_cellar();
    leave(&mut harness);
    assert_eq!(room(&harness), None);
    let feet = door(&harness);
    let player = player_entity(&harness);
    let centre = centre(&harness, player);
    assert_eq!(centre.x, feet.x, "at the door");
    assert!(
        (centre.y - (feet.y - player_half().y)).abs() < 4.0,
        "{centre} by {feet}"
    );
    let map = Vec2::new(430.0, 72.0) * level::TILE;
    assert_eq!(bounds(&harness), Some(CameraBounds::new(Vec2::ZERO, map)));
}

/// The keepsakes the satchel holds.
fn held(harness: &UiHarness) -> usize {
    let player = player_entity(harness);
    let bag = harness.world().get::<Inventory>(player).unwrap();
    bag.cells()
        .flatten()
        .filter(|item| item.base() == "keepsake")
        .count()
}

/// Walks onto the cellar's keepsake, which goes into the satchel.
fn take_keepsake(harness: &mut UiHarness) {
    let keepsake = object(harness, "cellar.keepsake").expect("the keepsake on the floor");
    let foot = harness.world().get::<Transform>(keepsake).unwrap().position;
    let player = player_entity(harness);
    teleport(
        harness,
        player,
        foot - Vec2::new(0.0, player_half().y + 0.5),
    );
    harness.step(10);
    assert_eq!(held(harness), 1, "taken");
}

#[test]
fn a_taken_keepsake_stays_taken_after_leaving_and_coming_back() {
    let mut harness = in_cellar();
    take_keepsake(&mut harness);
    leave(&mut harness);
    let feet = door(&harness);
    press_at(&mut harness, feet, "door");
    travelled(&mut harness);
    assert_eq!(room(&harness).as_deref(), Some("cellar"));
    assert!(object(&harness, rooms::EXIT).is_some(), "the room back");
    assert!(
        object(&harness, "cellar.keepsake").is_none(),
        "its keepsake still taken"
    );
    assert_eq!(harness.world().query::<&GroundItem>().count(), 0);
    assert_eq!(held(&harness), 1);
}

#[test]
fn a_save_in_the_cellar_continues_there_and_one_outside_outside() {
    let mut harness = in_cellar();
    take_keepsake(&mut harness);
    harness.step(5);
    let inside = save::capture(harness.world()).expect("a save in the cellar");
    let fresh = loaded(inside);
    assert_eq!(
        room(&fresh).as_deref(),
        Some("cellar"),
        "the cellar started"
    );
    assert!(
        rooms::room_at(fresh.world(), point(&fresh)).is_some(),
        "the player in it"
    );
    assert!(object(&fresh, rooms::EXIT).is_some(), "its exit live");
    assert!(
        object(&fresh, "cellar.keepsake").is_none(),
        "its keepsake taken"
    );
    assert_eq!(held(&fresh), 1);
    assert_eq!(bounds(&fresh), Some(CameraBounds::new(CELLAR.0, CELLAR.1)));

    leave(&mut harness);
    harness.step(5);
    let outside = save::capture(harness.world()).expect("a save at the door");
    let fresh = loaded(outside);
    assert_eq!(room(&fresh), None);
    assert!(
        rooms::room_at(fresh.world(), point(&fresh)).is_none(),
        "the player on the map"
    );
    assert!(object(&fresh, rooms::EXIT).is_none(), "no room live");
}
