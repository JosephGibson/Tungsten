//! The outside's foes on the plain site (SX42): starvelings that surround him
//! and strike two at a time under his attack tokens, and a raider that
//! keeps his range and shoots. Each is spawned from its prefab beside him;
//! no townsperson answers a fight advert and no foe his greeting.

use example_04_sexton::features::people::people;
use tungsten::core::{Entity, EventCursor, EventQueue, Position, Vec2};
use tungsten::kit::{AbilityUsed, AttackTokens, Damaged, Surround, reservation_of, slot_of};
use tungsten::testing::UiHarness;

use super::{at, foe, harness, mend, player_entity, quiet_site, start, to_site};

/// How far from him a test's foes start.
const OFF: f32 = 200.0;

/// How far `foe` stands from him.
fn range(harness: &UiHarness, foe: Entity) -> f32 {
    let foe = harness.world().get::<Position>(foe).expect("a body").0;
    foe.distance(at(harness))
}

/// Whether one of `cursor`'s new hits on him carries the damage type
/// `kind`.
fn hit_by(harness: &UiHarness, cursor: &mut EventCursor<Damaged>, kind: &str) -> bool {
    let world = harness.world();
    let sexton = player_entity(harness);
    cursor
        .read(world.resource::<EventQueue<Damaged>>())
        .filter(|hit| hit.entity == sexton && hit.amount > 0.0)
        .any(|hit| hit.kinds.names(world).contains(&kind))
}

/// The advert whose place `holder` has.
fn place(harness: &UiHarness, holder: Entity) -> Option<String> {
    reservation_of(harness.world(), holder).map(|place| place.advert().to_owned())
}

/// No townsperson holds a fight advert's place and no foe his greeting's.
fn each_keeps_its_adverts(harness: &UiHarness, foes: &[Entity]) {
    for (serial, person) in people(harness.world()) {
        let held = place(harness, person);
        assert!(
            held.as_deref()
                .is_none_or(|held| !held.starts_with("fight_")),
            "townsperson {serial} holds {held:?}"
        );
    }
    for &foe in foes {
        assert_ne!(place(harness, foe).as_deref(), Some("greet"), "{foe:?}");
    }
}

#[test]
fn starvelings_surround_him_and_two_strike_while_a_third_waits() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    let sexton = player_entity(&harness);
    // Three sides of him, none through the site's remains.
    let foes = [
        Vec2::from_angle(0.5),
        Vec2::from_angle(2.0),
        Vec2::from_angle(-1.6),
    ]
    .map(|toward| foe(&mut harness, "starveling", toward * OFF));
    let radius = harness
        .world()
        .get::<Surround>(sexton)
        .expect("his surround")
        .rings()[0]
        .radius();

    let mut hits = EventCursor::new();
    let (mut clawed, mut ringed, mut most) = (None, None, 0);
    for frame in 1..=600 {
        mend(&mut harness);
        harness.step(1);
        if clawed.is_none() && hit_by(&harness, &mut hits, "claw") {
            clawed = Some(frame);
        }
        let world = harness.world();
        let melee = world
            .get::<AttackTokens>(sexton)
            .expect("his tokens")
            .held()
            .filter(|&(_, kind, _)| kind == "melee")
            .count();
        most = most.max(melee);
        assert!(melee <= 2, "frame {frame}: {melee} hold a melee token");
        let on_ring = foes
            .iter()
            .filter(|&&foe| {
                slot_of(world, foe).is_some_and(|slot| slot.anchor() == sexton)
                    && (range(&harness, foe) - radius).abs() <= 12.0
            })
            .count();
        if ringed.is_none() && on_ring == 3 {
            ringed = Some(frame);
        }
        each_keeps_its_adverts(&harness, &foes);
    }
    println!(
        "starvelings: clawed at {clawed:?}, three on the ring at {ringed:?}, most tokens {most}"
    );
    assert!(clawed.is_some(), "no claw reached him in 600 frames");
    assert!(ringed.is_some(), "three never held the ring at once");
    assert_eq!(most, 2, "two strike at a time");
}

#[test]
fn a_raider_keeps_his_range_and_shoots() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    let raider = foe(&mut harness, "raider", Vec2::new(OFF, 0.0));

    let (mut hits, mut used) = (EventCursor::new(), EventCursor::new());
    let (mut shot, mut near, mut from) = (None, f32::MAX, Vec::new());
    for frame in 1..=600 {
        mend(&mut harness);
        harness.step(1);
        if shot.is_none() && hit_by(&harness, &mut hits, "shot") {
            shot = Some(frame);
        }
        let range = range(&harness, raider);
        near = near.min(range);
        let queue = harness.world().resource::<EventQueue<AbilityUsed>>();
        let fired = |used: &&AbilityUsed| used.entity == raider && used.name == "gun";
        from.extend(used.read(queue).filter(fired).map(|_| range));
        each_keeps_its_adverts(&harness, &[raider]);
    }
    println!("raider: shot him at {shot:?}, from {from:?}, {near:.0} px off at the least");
    assert!(shot.is_some(), "no shot reached him in 600 frames");
    assert!(from.len() >= 3, "{from:?}");
    assert!(from.iter().all(|range| *range <= 180.0), "{from:?}");
    assert!(near >= 70.0, "{near}");
}
