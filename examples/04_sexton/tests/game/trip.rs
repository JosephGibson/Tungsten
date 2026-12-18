//! The trip: the gate to the site and the exit back, with the kept town
//! live throughout, and its saves: one made in the site continues there,
//! one made in town continues in town, and a run started straight from
//! gameplay after a run left in the site starts in town, whatever room the
//! areas driver still names.

use example_04_sexton::features::sexton::{self, NAME};
use example_04_sexton::features::town::{TOWN, Town};
use example_04_sexton::features::trip::{EXIT, SITE, SITES_AT, live_place};
use example_04_sexton::save::{self, SaveGame};
use example_04_sexton::shell::{Difficulty, RunStart};
use tungsten::areas::{self, Areas};
use tungsten::core::assets::room::{PlaceShape, RoomRegistry};
use tungsten::core::save::{SaveId, Saved};
use tungsten::core::{Entity, Floors, Vec2, With, World, floor_of};
use tungsten::kit::Tags;
use tungsten::testing::UiHarness;

use super::{at, harness, player_entity, room, start, start_with, step_until};

/// The centre of `shape`, a rect.
fn centre(shape: &PlaceShape) -> Vec2 {
    match shape {
        PlaceShape::Rect { min, size } => *min + *size * 0.5,
        other => panic!("a rect, not {other:?}"),
    }
}

/// Whether room `room`'s last spawn lives.
fn live(world: &World, room: &str) -> bool {
    world
        .resource::<RoomRegistry>()
        .live(room)
        .is_some_and(|instance| world.is_alive(instance))
}

/// Walks him to `to` as a click does, until the trip names `room` and no
/// change runs.
fn walk_until(harness: &mut UiHarness, to: Vec2, room_after: Option<&str>) {
    assert!(sexton::walk_to(harness.world_mut(), to));
    step_until(harness, 900, "the trip's change", |harness| {
        room(harness).as_deref() == room_after && !areas::changing(harness.world())
    });
}

/// Through the town's gate to the site.
fn to_site(harness: &mut UiHarness) {
    let gate = centre(&harness.world().resource::<Town>().gate);
    walk_until(harness, gate, Some(SITE));
}

/// Through the site's exit to the town.
fn home(harness: &mut UiHarness) {
    let exit = live_place(harness.world(), SITE, EXIT).expect("the site is live");
    walk_until(harness, centre(&exit), None);
}

/// The town's people, alive.
fn people(world: &World) -> usize {
    world
        .query::<&Tags>()
        .filter(|tags| tags.has("team.town"))
        .count()
}

/// The live save identities named [`NAME`], globally.
fn sextons(world: &World) -> Vec<Entity> {
    let id = SaveId::authored(NAME);
    world
        .query_filtered::<(Entity, &Saved), With<Saved>>()
        .filter(|(_, saved)| saved.id() == id && saved.area().is_none())
        .map(|(entity, _)| entity)
        .collect()
}

fn capture(harness: &UiHarness) -> SaveGame {
    save::capture(harness.world()).expect("the run saves")
}

#[test]
fn the_sexton_walks_through_the_gate_to_the_site_and_back() {
    let mut harness = harness();
    start(&mut harness);
    let town_floors = harness.world().resource::<Floors>().clone();
    to_site(&mut harness);
    let entry = SITES_AT + Vec2::new(5.5, 12.0) * 32.0;
    assert!(at(&harness).distance(entry) < 0.5, "at the site's entry");
    let world = harness.world();
    assert!(live(world, SITE) && live(world, TOWN), "the town is kept");
    assert_eq!(people(world), 15);
    assert_eq!(
        world.resource::<Floors>(),
        &town_floors,
        "the site gives no floors"
    );
    assert_eq!(floor_of(world, player_entity(&harness)), 0);
    home(&mut harness);
    let back = harness.world().resource::<Town>().gate_return;
    assert!(at(&harness).distance(back) < 0.5, "beside the gate");
    let world = harness.world();
    assert!(!live(world, SITE) && live(world, TOWN));
    assert_eq!(floor_of(world, player_entity(&harness)), 0);
}

#[test]
fn a_save_in_the_site_continues_there_and_one_after_the_trip_in_town() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    let saved_at = at(&harness);
    let in_site = capture(&harness);
    assert_eq!(in_site.room.as_deref(), Some(SITE));
    start_with(&mut harness, RunStart::from(in_site));
    assert_eq!(room(&harness).as_deref(), Some(SITE));
    assert!(at(&harness).distance(saved_at) < 0.5, "where he saved");
    let world = harness.world();
    assert!(live(world, SITE) && live(world, TOWN));
    assert_eq!(world.resource::<Areas>().current(), Some(SITE));
    home(&mut harness);
    let back = at(&harness);
    let in_town = capture(&harness);
    assert_eq!(in_town.room, None);
    start_with(&mut harness, RunStart::from(in_town));
    assert_eq!(room(&harness), None);
    assert!(at(&harness).distance(back) < 0.5, "where he saved");
    assert!(!live(harness.world(), SITE));
}

#[test]
fn a_retry_after_a_run_left_in_the_site_starts_in_town() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    // A Retry, straight from gameplay.
    let difficulty = Difficulty::Normal;
    start_with(
        &mut harness,
        RunStart {
            difficulty,
            save: None,
        },
    );
    let world = harness.world();
    assert_eq!(room(&harness), None);
    assert_eq!(at(&harness), world.resource::<Town>().start);
    assert!(!live(world, SITE) && live(world, TOWN));
    // The driver's room outlives the run, which the game's own `Trip`
    // works around.
    assert_eq!(world.resource::<Areas>().current(), Some(SITE));
    assert_eq!(
        sextons(world),
        [player_entity(&harness)],
        "one Sexton saves"
    );
    assert_eq!(people(world), 15);
    to_site(&mut harness);
    assert_eq!(capture(&harness).room.as_deref(), Some(SITE));
}

#[test]
fn a_town_load_after_a_run_left_in_the_site_saves_no_room() {
    let mut harness = harness();
    start(&mut harness);
    let in_town = capture(&harness);
    let saved_at = at(&harness);
    to_site(&mut harness);
    // A Load, straight from gameplay.
    start_with(&mut harness, RunStart::from(in_town));
    assert_eq!(room(&harness), None);
    assert!(at(&harness).distance(saved_at) < 0.5, "restored in town");
    let world = harness.world();
    assert!(!live(world, SITE) && live(world, TOWN));
    assert_eq!(world.resource::<Areas>().current(), Some(SITE));
    assert_eq!(sextons(world), [player_entity(&harness)]);
    assert_eq!(capture(&harness).room, None);
}
