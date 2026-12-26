//! Salvage and the dead (SX13, SX26): what a kill at the site leaves and
//! what walking over salvage gives, and a body lifted by a press, laid in
//! the chapel for the engine's tallow or on the square, where it stays
//! the town's through a save.

use example_04_sexton::features::dead::{self, CHAPEL, TALLOW};
use example_04_sexton::features::parish;
use example_04_sexton::features::sexton::{self, INTERACT};
use example_04_sexton::features::town::TOWN;
use example_04_sexton::features::trip::{SITES_AT, YARD, live_place};
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::assets::room::PlaceShape;
use tungsten::core::physics::teleport;
use tungsten::core::save::Saved;
use tungsten::core::{Entity, Position, Transform, Vec2, World};
use tungsten::kit::{Hit, Interactor, Pickup, Tags, carried_by, kill};
use tungsten::testing::UiHarness;

use super::{
    at, body_at, centre, find_named, harness, home, offers, player_entity, start, start_with,
    step_until, to_site, using, value,
};

/// Where `entity` stands: its body's point, else its transform's.
fn point(world: &World, entity: Entity) -> Vec2 {
    world.get::<Position>(entity).map_or_else(
        || world.get::<Transform>(entity).expect("placed").position,
        |at| at.0,
    )
}

/// The room that owns `entity`'s save identity.
fn area(world: &World, entity: Entity) -> Option<String> {
    let saved = world.get::<Saved>(entity);
    saved.and_then(|saved| saved.area().map(str::to_owned))
}

/// Every live body.
fn bodies(world: &World) -> Vec<Entity> {
    let all = world.query::<(Entity, &Saved)>().map(|(entity, _)| entity);
    all.filter(|&entity| dead::is_remains(world, entity))
        .collect()
}

/// Every live foe.
fn foes(world: &World) -> Vec<Entity> {
    let all = world.query::<(Entity, &Tags)>();
    all.filter(|(_, tags)| tags.has("team.foe"))
        .map(|(foe, _)| foe)
        .collect()
}

/// The live pickup within 4 px of `at`.
fn salvage_at(world: &World, at: Vec2) -> Option<Entity> {
    let mut pickups = world.query::<(Entity, &Pickup)>().map(|(pickup, _)| pickup);
    pickups.find(|&pickup| point(world, pickup).distance(at) < 4.0)
}

/// A tap of his `interact` beside what he stands at, and its steps.
fn press(harness: &mut UiHarness) {
    harness.step(2);
    harness.tap_action(INTERACT);
    harness.step(3);
}

#[test]
fn salvage_from_a_kill_fills_his_supply() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    let sexton = player_entity(&harness);
    // The day's own raider, the site's as what it leaves is; every other foe
    // put away.
    let raider = find_named(harness.world(), &format!("{YARD}.raider")).expect("a raider");
    for foe in foes(harness.world()) {
        if foe != raider {
            harness.world_mut().despawn(foe);
        }
    }
    let fell = point(harness.world(), raider);
    let before = bodies(harness.world());
    assert_eq!(kill(harness.world_mut(), raider), Hit::Killed);
    step_until(&mut harness, 120, "the raider's end", |harness| {
        !harness.world().is_alive(raider)
    });
    let world = harness.world();
    let left: Vec<Entity> = bodies(world)
        .into_iter()
        .filter(|body| !before.contains(body))
        .collect();
    let [remains] = left[..] else {
        panic!("one body left by the kill, not {left:?}");
    };
    assert!(point(world, remains).distance(fell) < 1.0, "where it fell");
    let cache = fell + Vec2::new(-10.0, 8.0);
    let salvage = salvage_at(world, cache).expect("salvage beside the body");
    for left in [remains, salvage] {
        assert_eq!(area(world, left).as_deref(), Some(YARD), "the site's");
    }

    // He walks over the salvage: two of his supply, and the pickup gone.
    let supply = value(&harness, sexton, "supply");
    teleport(harness.world_mut(), sexton, cache + Vec2::new(0.0, 30.0));
    harness.step(1);
    assert!(sexton::walk_to(harness.world_mut(), cache));
    step_until(&mut harness, 120, "the pickup", |harness| {
        !harness.world().is_alive(salvage)
    });
    harness.step(3);
    let after = value(&harness, sexton, "supply");
    assert!((after - supply - 2.0).abs() < 1e-6, "{supply} to {after}");

    // Home and back that day: the body lies there, the salvage does not.
    let entry = SITES_AT + Vec2::new(5.5, 12.0) * 32.0;
    teleport(harness.world_mut(), sexton, entry);
    harness.step(1);
    home(&mut harness);
    to_site(&mut harness);
    let world = harness.world();
    let lies = bodies(world);
    let there = lies
        .iter()
        .any(|&body| point(world, body).distance(fell) < 1.0);
    assert!(there, "the body still lies where it fell");
    assert_eq!(salvage_at(world, cache), None, "the salvage stays taken");
}

#[test]
fn a_body_laid_in_the_chapel_feeds_the_engine() {
    let mut harness = harness();
    start(&mut harness);
    let sexton = player_entity(&harness);
    let place = |harness: &UiHarness, id: &str| {
        live_place(harness.world(), TOWN, id).unwrap_or_else(|| panic!("the town's `{id}`"))
    };
    // A body of the town's beside him, lifted by a press.
    let lift = |harness: &mut UiHarness| {
        let beside = at(harness) + Vec2::new(20.0, 0.0);
        let body = body_at(harness, beside);
        press(harness);
        assert_eq!(carried_by(harness.world(), sexton), Some(body), "lifted");
        body
    };
    let body = lift(&mut harness);

    // Inside the chapel, out of his reach of the engine, a press lays it:
    // rendered, for the engine's tallow.
    let PlaceShape::Rect { min, size } = place(&harness, CHAPEL) else {
        panic!("the chapel is a rect");
    };
    let engine = parish::engine(harness.world()).expect("the engine");
    let stood = min + size - Vec2::splat(48.0);
    assert!(stood.distance(point(harness.world(), engine)) > 60.0);
    teleport(harness.world_mut(), sexton, stood);
    harness.step(2);
    let tallow = value(&harness, engine, TALLOW);
    harness.tap_action(INTERACT);
    harness.step(3);
    assert_eq!(bodies(harness.world()), [], "rendered");
    assert!(!harness.world().is_alive(body));
    let fed = value(&harness, engine, TALLOW) - tallow;
    assert!((fed - 3.0).abs() < 0.05, "the tallow rose by {fed}");

    // On the square a body laid stays, the town's, through a save.
    let square = centre(&place(&harness, "square"));
    teleport(harness.world_mut(), sexton, square);
    harness.step(2);
    let second = lift(&mut harness);
    teleport(harness.world_mut(), sexton, square + Vec2::new(0.0, 40.0));
    press(&mut harness);
    let world = harness.world();
    assert_eq!(carried_by(world, sexton), None, "laid down");
    assert_eq!(bodies(world), [second], "it stays");
    assert_eq!(area(world, second).as_deref(), Some(TOWN));
    let lay = point(world, second);
    let saved = save::capture(world).expect("the run saves");
    let mut next = super::harness();
    start_with(&mut next, RunStart::from(saved));
    let world = next.world();
    let [back] = bodies(world)[..] else {
        panic!("one body comes back, not {:?}", bodies(world));
    };
    assert!(point(world, back).distance(lay) < 0.5, "where it lay");
    assert_eq!(area(world, back).as_deref(), Some(TOWN), "the town's");
}

#[test]
fn a_press_that_lays_a_body_uses_nothing_else() {
    let mut harness = harness();
    start(&mut harness);
    let sexton = player_entity(&harness);
    let beside = at(&harness) + Vec2::new(20.0, 0.0);
    let body = body_at(&mut harness, beside);
    press(&mut harness);
    assert_eq!(carried_by(harness.world(), sexton), Some(body), "lifted");

    // On a cot, which is nearer than the body in his hold.
    let cot = offers(&harness, "sleep");
    let on = point(harness.world(), cot);
    teleport(harness.world_mut(), sexton, on);
    harness.step(2);
    let focus = harness.world().get::<Interactor>(sexton);
    assert_eq!(focus.and_then(Interactor::focus), Some(cot));
    press(&mut harness);
    assert_eq!(carried_by(harness.world(), sexton), None, "laid down");
    assert_eq!(using(&harness), None, "the cot is not his");
    // The next press is the cot's.
    press(&mut harness);
    assert_eq!(using(&harness).as_deref(), Some("sleep"));
}
