//! Harm (SX9's share): a wound takes what its site gives, his flesh for an
//! arm and his speed for a leg, and mends by the world hour; `Health`
//! alone kills him, however he is wounded; and a starving body pays the
//! same for a night ticked or slept.

use example_04_sexton::features::harm::{self, LastHarm, Starving};
use example_04_sexton::features::town::Town;
use example_04_sexton::game::GAMEPLAY;
use example_04_sexton::save;
use example_04_sexton::shell::game_over::GAME_OVER;
use tungsten::core::{Entity, Vec2};
use tungsten::kit::sim::{Body, SimClock, SimState, add_delta};
use tungsten::kit::{DamagePart, DamageRequest, Effects, Health, SmartObject, Tags};
use tungsten::testing::UiHarness;

use super::{
    at, foe, harness, mend, player_entity, press, press_at, quiet_site, room, settle, sim_clock,
    skip_hours, start, stat, step_until, tagged, time_at, to_site, top, using, value,
};

/// What a wound takes from its site, the `wound` effect's `impair`, and
/// each arm's and leg's share of its capacity, the body plan's.
const IMPAIR: f32 = 0.6;
const SHARE: f32 = 0.5;

/// The curves' ends: `limp` at no `moving`, `maimed` at no `working`.
const LIMP: f32 = -0.4;
const MAIMED: f32 = -0.5;

/// One claw on him as a starveling's hitbox asks for it, the kit's public
/// request: a part of the `claw` type, its site his body plan's draw. A
/// frame on its wound has built, and one more on the sim's pass has read
/// its site's capacity.
fn claw(harness: &mut UiHarness) {
    let sexton = player_entity(harness);
    let part = DamagePart::new(1.0).with_tags(Tags::new(["claw"]));
    DamageRequest::from_parts(sexton, [part]).apply(harness.world_mut());
    harness.step(2);
}

/// His wounds: each `wound` instance's site and its intensity now.
fn wounds(harness: &UiHarness) -> Vec<(String, f64)> {
    let world = harness.world();
    let sexton = player_entity(harness);
    let now = sim_clock(harness).now();
    let body = world.get::<Body>(sexton).expect("his body");
    let state = world.get::<SimState>(sexton).expect("his sim state");
    let Some(effects) = world.get::<Effects>(sexton) else {
        return Vec::new();
    };
    effects
        .instances()
        .filter(|instance| instance.effect().id() == Some("wound"))
        .filter_map(|instance| {
            let serial = instance.serial();
            let site = body.site_of(serial)?.to_owned();
            Some((site, state.status_value(serial, now)?))
        })
        .collect()
}

/// His health now.
fn health(harness: &UiHarness) -> f32 {
    let health = harness.world().get::<Health>(player_entity(harness));
    health.expect("his health").current()
}

/// The living foes.
fn foes(harness: &UiHarness) -> usize {
    harness
        .world()
        .query::<&Tags>()
        .filter(|tags| tags.has("team.foe"))
        .count()
}

#[test]
fn a_wound_takes_what_its_site_gives() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let whole = (stat(&harness, "move_speed"), stat(&harness, "max_stamina"));
    assert_eq!(whole, (168.0, 10.0));

    // Claws until a leg, an arm and a site with neither have each held a
    // wound; after each, what the wounded sites give and no more.
    let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
    let (mut leg, mut arm, mut other) = (None, None, None);
    let (mut claws, mut held, mut was) = (0, 0, whole);
    while leg.is_none() || arm.is_none() || other.is_none() {
        assert!(claws < 40, "40 claws: {:?}", wounds(&harness));
        mend(&mut harness);
        claw(&mut harness);
        claws += 1;
        let wounds = wounds(&harness);
        let on = |limb: &str| {
            let sites = wounds.iter().filter(|(site, _)| site.starts_with(limb));
            sites.count() as f32
        };
        let (legs, arms) = (on("leg."), on("arm."));
        let moving = 1.0 - SHARE * IMPAIR * legs;
        let working = 1.0 - SHARE * IMPAIR * arms;
        let speed = whole.0 * (1.0 + LIMP * (1.0 - moving));
        let flesh = whole.1 * (1.0 + MAIMED * (1.0 - working));
        let read = ["moving", "working", "move_speed", "max_stamina"].map(|s| stat(&harness, s));
        for (read, want) in read.into_iter().zip([moving, working, speed, flesh]) {
            assert!(close(read, want), "{read} for {want}: {wounds:?}");
        }
        if legs > 0.0 && leg.is_none() {
            assert!(read[2] < whole.0, "a wounded leg slows him");
            leg = Some((claws, read[2]));
        }
        let held_flesh = stat(&harness, "stamina");
        assert!(held_flesh <= read[3] + 1e-4, "{held_flesh} of {}", read[3]);
        if arms > 0.0 && arm.is_none() {
            assert!(read[3] < whole.1, "a wounded arm shortens his flesh");
            arm = Some((claws, read[3]));
        }
        // A new wound on a site with neither leaves both as they were.
        let limb = |site: &str| site.starts_with("leg.") || site.starts_with("arm.");
        let new = wounds.get(held..).unwrap_or_default();
        if new.iter().any(|(site, _)| !limb(site)) && other.is_none() {
            assert_eq!((read[2], read[3]), was, "neither arm nor leg: {new:?}");
            other = Some(claws);
        }
        (held, was) = (wounds.len(), (read[2], read[3]));
    }
    println!(
        "wounds: {claws} claws; a leg at {leg:?}, an arm at {arm:?}, neither at {other:?}: {:?}",
        wounds(&harness)
    );

    // Six world hours on each has mended by its rate, 0.02 an hour.
    let before = wounds(&harness);
    skip_hours(&mut harness, 6.0);
    harness.step(1);
    let after = wounds(&harness);
    assert_eq!(before.len(), after.len());
    for ((site, was), (still, is)) in before.iter().zip(&after) {
        assert_eq!(site, still);
        let fallen = was - is;
        assert!((fallen - 0.12).abs() < 0.01, "{site}: {was} to {is}");
    }
}

#[test]
fn health_alone_kills_him() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    let sexton = player_entity(&harness);
    let sites = {
        let world = harness.world();
        let body = world.get::<Body>(sexton).expect("his body");
        let plans = world.resource::<tungsten::core::DataRegistry>();
        let plan = plans.get::<tungsten::kit::sim::BodyPlan>(body.plan());
        plan.expect("his plan").sites().count()
    };

    // Every site wounded to its full, his health topped up between: he
    // lives, slowed and short of flesh.
    let mut claws = 0;
    loop {
        let wounds = wounds(&harness);
        if wounds.len() == sites && wounds.iter().all(|(_, wound)| *wound > 0.95) {
            break;
        }
        assert!(claws < 400, "400 claws: {wounds:?}");
        mend(&mut harness);
        claw(&mut harness);
        claws += 1;
    }
    mend(&mut harness);
    harness.step(30);
    println!(
        "every site of {sites} full after {claws} claws: move_speed {}, max_stamina {}",
        stat(&harness, "move_speed"),
        stat(&harness, "max_stamina")
    );
    assert_eq!(health(&harness), 5.0);
    assert_eq!(top(&harness), Some(GAMEPLAY));
    assert!(save::capture(harness.world()).is_some(), "a live run saves");

    // A starveling's claws take his health to nothing: game over, and no save.
    foe(&mut harness, "starveling", Vec2::new(0.0, 40.0));
    let frames = step_until(&mut harness, 1500, "his death", |harness| {
        top(harness) == Some(GAME_OVER)
    });
    assert_eq!(health(&harness), 0.0);
    let last = harness.world().resource::<LastHarm>().clone();
    println!("dead by a starveling in {frames} frames: {last:?}");
    assert_eq!(last.kinds, ["claw"]);
    assert_eq!(last.by.as_deref(), Some("kind.demon"));
    assert!(
        save::capture(harness.world()).is_none(),
        "the dead save none"
    );

    // Retry: a run in town, each fuel at its start, no foe alive.
    settle(&mut harness);
    press(&mut harness, "Retry");
    assert_eq!(top(&harness), Some(GAMEPLAY));
    harness.step(1);
    let sexton = player_entity(&harness);
    assert_eq!(room(&harness), None);
    assert_eq!(at(&harness), harness.world().resource::<Town>().start);
    assert_eq!(health(&harness), 5.0);
    assert!(wounds(&harness).is_empty());
    let fuels = ["supply", "faith", "corruption"].map(|fuel| value(&harness, sexton, fuel));
    assert_eq!(fuels, [6.0, 0.5, 0.0]);
    let flesh = (stat(&harness, "stamina"), stat(&harness, "max_stamina"));
    assert_eq!(flesh, (10.0, 10.0));
    assert_eq!(foes(&harness), 0, "the starveling left with its run");
    assert!(harness.world().get_resource::<LastHarm>().is_none());
}

/// A fresh run, his food emptied: the world time twelve and a half hours
/// on, two of the parish's six-hour charges past the band's entry at the
/// next pass, and his health now.
fn starved(harness: &mut UiHarness) -> (u64, f32) {
    start(harness);
    harness.step(1);
    let sexton = player_entity(harness);
    assert!(add_delta(harness.world_mut(), sexton, "food", -1.0));
    let hour = time_at(harness, 1, 8.0) - time_at(harness, 1, 7.0);
    let until = sim_clock(harness).now() + 12 * hour + hour / 2;
    (until, health(harness))
}

/// Whether `holder` carries a starving charge.
fn charged(harness: &UiHarness, holder: Entity) -> bool {
    harness.world().has::<Starving>(holder)
}

#[test]
fn starving_wears_his_health_ticked_or_slept() {
    // Ticked: twelve hours of steps, ten a frame.
    let mut ticked = harness();
    let (until, whole) = starved(&mut ticked);
    SimClock::set_speed(ticked.world_mut(), 10.0);
    while sim_clock(&ticked).now() < until {
        ticked.step(1);
    }
    SimClock::set_speed(ticked.world_mut(), 1.0);
    let sexton = player_entity(&ticked);
    assert!(tagged(&ticked, sexton, "need.starving") && charged(&ticked, sexton));
    assert_eq!(health(&ticked), whole - 2.0, "two charges, ticked");
    let last = ticked.world().resource::<LastHarm>();
    assert_eq!(
        (last.amount, &last.kinds, &last.by),
        (1.0, &vec!["hunger".to_owned()], &None)
    );

    // Slept: the band entered inside the skip, its charges at waking.
    let mut slept = harness();
    let (until, whole) = starved(&mut slept);
    tungsten::sim::skip(slept.world_mut(), until, &[]).expect("the skip runs");
    assert_eq!(health(&slept), whole, "no step yet");
    slept.step(1);
    let sexton = player_entity(&slept);
    assert!(tagged(&slept, sexton, "need.starving") && charged(&slept, sexton));
    assert_eq!(health(&slept), whole - 2.0, "two charges, slept");
    let last = slept.world().resource::<LastHarm>().clone();
    assert_eq!(last.kinds, ["hunger"]);
    assert_eq!(harm::shown(slept.world()).as_deref(), Some("Hunger"));

    // A meal leaves the band, and twelve more hours take nothing.
    let board = slept
        .world()
        .query::<(Entity, &SmartObject)>()
        .find(|(_, smart)| smart.advert("eat").is_some())
        .map(|(board, _)| board)
        .expect("a board");
    press_at(&mut slept, board, "eat");
    assert_eq!(using(&slept).as_deref(), Some("eat"));
    step_until(&mut slept, 900, "the meal", |slept| {
        value(slept, sexton, "food") > 0.8
    });
    assert!(!tagged(&slept, sexton, "need.starving") && !charged(&slept, sexton));
    let fed = health(&slept);
    skip_hours(&mut slept, 12.0);
    slept.step(1);
    assert!(!charged(&slept, sexton), "fed, he is charged nothing");
    assert_eq!(health(&slept), fed);
    println!(
        "starving: {whole} to {} ticked and slept; fed at {fed}, {} twelve hours on, food {:.2}",
        whole - 2.0,
        health(&slept),
        value(&slept, sexton, "food")
    );
}
