//! The trip: the gate to the day's site and the exit back, with the kept
//! town live throughout, what the road costs, hours each leg and supply
//! on the way out, and its saves: one made in the site continues there,
//! its site generated again from the save's record, one made in town
//! continues in town, and a run started straight from gameplay after a
//! run left in the site starts in town, whatever room the areas driver
//! still names.

use example_04_sexton::features::law;
use example_04_sexton::features::sexton::{self, NAME};
use example_04_sexton::features::skills::Refusal;
use example_04_sexton::features::town::{TOWN, Town};
use example_04_sexton::features::trip::{SITES_AT, Trip, YARD};
use example_04_sexton::save::{self, SaveGame};
use example_04_sexton::shell::{Difficulty, RunStart};
use tungsten::areas::Areas;
use tungsten::core::assets::room::RoomRegistry;
use tungsten::core::save::{SaveId, Saved};
use tungsten::core::{Entity, Floors, Vec2, With, World, floor_of};
use tungsten::kit::sim::{Storyteller, add_delta};
use tungsten::kit::{Hit, Tags, Used, kill};
use tungsten::testing::UiHarness;

use super::edicts::enact;
use super::site::first_demon;
use super::{
    at, centre, district, find_named, harness, home, keep, live, player_entity, quiet_site, room,
    set_value, sim_clock, skip_to, start, start_with, step_until, time_at, to_site, value,
};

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
    assert!(live(world, YARD) && live(world, TOWN), "the town is kept");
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
    assert!(!live(world, YARD) && live(world, TOWN));
    assert_eq!(floor_of(world, player_entity(&harness)), 0);
}

#[test]
fn a_save_in_the_site_continues_there_and_one_after_the_trip_in_town() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    let saved_at = at(&harness);
    let in_site = capture(&harness);
    assert_eq!(in_site.room.as_deref(), Some(YARD));
    start_with(&mut harness, RunStart::from(in_site));
    assert_eq!(room(&harness).as_deref(), Some(YARD));
    assert!(at(&harness).distance(saved_at) < 0.5, "where he saved");
    let world = harness.world();
    assert!(live(world, YARD) && live(world, TOWN));
    assert_eq!(world.resource::<Areas>().current(), Some(YARD));
    home(&mut harness);
    let back = at(&harness);
    let in_town = capture(&harness);
    assert_eq!(in_town.room, None);
    start_with(&mut harness, RunStart::from(in_town));
    assert_eq!(room(&harness), None);
    assert!(at(&harness).distance(back) < 0.5, "where he saved");
    assert!(!live(harness.world(), YARD));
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
    assert!(!live(world, YARD) && live(world, TOWN));
    let rooms = world.resource::<RoomRegistry>();
    assert!(
        rooms.room(YARD).is_none(),
        "the last run's site is forgotten"
    );
    assert_eq!(world.resource::<Areas>().current(), None);
    assert_eq!(
        sextons(world),
        [player_entity(&harness)],
        "one Sexton saves"
    );
    assert_eq!(people(world), 15);
    to_site(&mut harness);
    let rooms = harness.world().resource::<RoomRegistry>();
    assert!(rooms.generation(YARD).is_some(), "this run's own site");
    assert_eq!(capture(&harness).room.as_deref(), Some(YARD));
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
    assert!(!live(world, YARD) && live(world, TOWN));
    assert_eq!(world.resource::<Areas>().current(), None);
    assert_eq!(sextons(world), [player_entity(&harness)]);
    assert_eq!(capture(&harness).room, None);
}

/// The world hours the run's clock has counted since `since`.
fn hours_since(harness: &UiHarness, since: u64) -> f64 {
    let hour = (time_at(harness, 1, 8.0) - time_at(harness, 1, 7.0)) as f64;
    (sim_clock(harness).now() - since) as f64 / hour
}

/// The run's refusal as `(what, fuel, why)`.
fn refusal(harness: &UiHarness) -> Option<(String, String, Used)> {
    let refusal = harness.world().get_resource::<Refusal>()?;
    Some((refusal.what.clone(), refusal.fuel.clone(), refusal.why))
}

#[test]
fn the_trip_moves_the_clock_and_the_supply_by_its_cost() {
    // A day on, the storyteller's points banked, and the district dark
    // enough for the edict on the forbidden powers, the lesser three in
    // force: one firing is due on the road.
    let mut harness = harness();
    start(&mut harness);
    skip_to(&mut harness, 2, 8.0);
    keep(&mut harness);
    let district = district(&harness);
    set_value(&mut harness, district, "discord", 0.205);
    for edict in ["theft", "damage", "curfew"] {
        if !law::in_force(harness.world(), edict) {
            enact(&mut harness, edict);
        }
    }
    let sexton = player_entity(&harness);
    let supply = |harness: &UiHarness| value(harness, sexton, "supply");
    assert!((supply(&harness) - 6.0).abs() < 1e-6);
    let (gate, beside) = {
        let town = harness.world().resource::<Town>();
        (centre(&town.gate), town.gate_return)
    };
    tungsten::core::physics::teleport(harness.world_mut(), sexton, beside);
    harness.step(1);

    // Out: two hours on, and the frames walked; the whole trip's supply.
    let left = sim_clock(&harness).now();
    to_site(&mut harness);
    let out = hours_since(&harness, left);
    assert!((2.0..2.3).contains(&out), "{out} hours out");
    let teller = harness.world().resource::<Storyteller>();
    let road = left..left + 2 * (time_at(&harness, 1, 8.0) - time_at(&harness, 1, 7.0));
    let fired: Vec<&str> = teller
        .log()
        .filter(|fired| road.contains(&fired.at()))
        .map(|fired| fired.event())
        .collect();
    assert_eq!(fired, ["enact_pit"]);
    assert!(law::in_force(harness.world(), "pit"));
    assert!(
        (supply(&harness) - 4.0).abs() < 1e-6,
        "{}",
        supply(&harness)
    );

    // Back: two more, and nothing of his supply.
    home(&mut harness);
    let both = hours_since(&harness, left);
    assert!((4.0..4.6).contains(&both), "{both} hours out and back");
    assert!(
        (supply(&harness) - 4.0).abs() < 1e-6,
        "{}",
        supply(&harness)
    );
    assert_eq!(refusal(&harness), None);

    // Under the road's cost he stays, and the gate has answered.
    assert!(add_delta(harness.world_mut(), sexton, "supply", -3.0));
    let asked = sim_clock(&harness).now();
    assert!(sexton::walk_to(harness.world_mut(), gate));
    let frames = step_until(&mut harness, 300, "the gate's answer", |harness| {
        refusal(harness).is_some()
    });
    let named = ("road".to_owned(), "supply".to_owned());
    assert_eq!(refusal(&harness), Some((named.0, named.1, Used::NoCost)));
    harness.step(60);
    assert_eq!(room(&harness), None, "he stays in town");
    let stood = hours_since(&harness, asked);
    assert!(stood < 0.3, "{stood} hours in {frames} frames and 60");
    assert!((supply(&harness) - 1.0).abs() < 1e-6, "nothing paid");

    // Standing in it, the gate asks nothing again, his supply back or not.
    harness.world_mut().remove_resource::<Refusal>();
    assert!(add_delta(harness.world_mut(), sexton, "supply", 5.0));
    harness.step(60);
    let trip = harness.world().resource::<Trip>();
    assert_eq!((trip.want, trip.asked), (None, true));
    assert_eq!((room(&harness), refusal(&harness)), (None, None));
    assert!((supply(&harness) - 6.0).abs() < 1e-6);

    // Once he has left it and come again, it takes him.
    assert!(sexton::walk_to(harness.world_mut(), beside));
    step_until(&mut harness, 300, "his walk out of the gate", |harness| {
        !harness.world().resource::<Trip>().asked
    });
    to_site(&mut harness);
    assert!((supply(&harness) - 4.0).abs() < 1e-6);
}

#[test]
fn a_save_taken_at_the_site_loads_there() {
    let mut first = harness();
    start(&mut first);
    to_site(&mut first);
    let objects: Vec<String> = {
        let rooms = first.world().resource::<RoomRegistry>();
        let room = rooms.room(YARD).expect("the site is generated");
        room.objects
            .iter()
            .map(|object| object.id.clone())
            .collect()
    };
    assert!(objects.len() >= 2, "a foe and a body at the least");
    let name = |id: &str| format!("{YARD}.{id}");
    let dead = first_demon(&first);
    let demon = find_named(first.world(), &dead).expect("the site's demon");
    assert_eq!(kill(first.world_mut(), demon), Hit::Killed);
    step_until(&mut first, 120, "the demon's end", |harness| {
        !harness.world().is_alive(demon)
    });
    let seed = |harness: &UiHarness| {
        let rooms = harness.world().resource::<RoomRegistry>();
        rooms.generation(YARD).map(|generation| generation.seed)
    };
    let (made, saved_at) = (seed(&first), at(&first));
    assert!(made.is_some());
    let in_site = capture(&first);
    assert_eq!(in_site.room.as_deref(), Some(YARD));

    // A fresh game continues it there.
    let mut second = harness();
    start_with(&mut second, RunStart::from(in_site));
    assert_eq!(room(&second).as_deref(), Some(YARD));
    assert!(at(&second).distance(saved_at) < 0.5, "where he saved");
    let world = second.world();
    assert!(live(world, YARD) && live(world, TOWN));
    assert_eq!(seed(&second), made, "the save's site");
    for id in &objects {
        let there = find_named(world, &name(id)).is_some();
        assert_eq!(there, name(id) != dead, "`{id}`");
    }

    // A save taken back in town names no room and loads in town.
    home(&mut second);
    let back = at(&second);
    let in_town = capture(&second);
    assert_eq!(in_town.room, None);
    let mut third = harness();
    start_with(&mut third, RunStart::from(in_town));
    assert_eq!(room(&third), None);
    assert!(at(&third).distance(back) < 0.5, "where he saved");
    assert!(!live(third.world(), YARD) && live(third.world(), TOWN));
    // The kept site came with it, its dead still dead on the way back.
    assert_eq!(seed(&third), made);
    to_site(&mut third);
    assert_eq!(seed(&third), made);
    assert!(find_named(third.world(), &dead).is_none());
}
