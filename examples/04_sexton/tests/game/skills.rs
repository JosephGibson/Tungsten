//! The four skills (SX12's share): each fuel's cost refusing at empty
//! with its reason on the HUD, the forbidden skill raising his
//! corruption and making its act before a witness, and what the saw, the
//! gun and the litany do. Each press is an action's tap with the cursor
//! on the ground, as a player's is.

use example_04_sexton::features::sexton;
use example_04_sexton::features::skills::{self, Refusal};
use example_04_sexton::features::town::Town;
use example_04_sexton::features::trip::YARD;
use example_04_sexton::game::GAMEPLAY;
use example_04_sexton::shell::{self as game_shell, RunStart, pause::PAUSE};
use tungsten::areas;
use tungsten::core::save::Value;
use tungsten::core::{Entity, EventCursor, EventQueue, Time, Vec2};
use tungsten::kit::sim::{SimState, add_delta, explain_rate};
use tungsten::kit::{AbilityUsed, Damaged, Health, Stats, Used, Witnessed, damage, kill};
use tungsten::testing::UiHarness;

use super::{
    at, centre, foe, harness, hud_reads, mend, player_entity, probe, quiet_site, room, settle,
    sim_clock, start, stat, step_until, tagged, tap, to_site, top, value,
};

/// What a test reads of each frame's events, which a queue keeps for a
/// frame: the abilities he used and the hits that took something from
/// another.
#[derive(Default)]
pub struct Watch {
    used: EventCursor<AbilityUsed>,
    struck: EventCursor<Damaged>,
    /// Each hit on another since [`Watch::hits`] last took them: its
    /// target and its damage types.
    pub hits: Vec<(Entity, Vec<String>)>,
}

impl Watch {
    /// Steps a frame and reads it: the abilities he used in it, by name.
    pub fn step(&mut self, harness: &mut UiHarness) -> Vec<String> {
        harness.step(1);
        let world = harness.world();
        let sexton = player_entity(harness);
        let hits = self.struck.read(world.resource::<EventQueue<Damaged>>());
        for hit in hits.filter(|hit| hit.entity != sexton && hit.amount > 0.0) {
            let kinds = hit.kinds.names(world).into_iter().map(str::to_owned);
            self.hits.push((hit.entity, kinds.collect()));
        }
        let used = self.used.read(world.resource::<EventQueue<AbilityUsed>>());
        let his = used.filter(|used| used.entity == sexton);
        his.map(|used| used.name.clone()).collect()
    }

    /// The hits read so far, taken.
    pub fn hits(&mut self) -> Vec<(Entity, Vec<String>)> {
        std::mem::take(&mut self.hits)
    }
}

/// Puts the cursor on the ground point `ground`, which he aims at.
pub fn aim(harness: &mut UiHarness, ground: Vec2) {
    let args = Value::from_iter([("at", vec![ground.x, ground.y])]);
    let read = probe(harness, "view", args);
    let axis = |i: usize| read["screen"][i].as_f64().expect("a screen point") as f32;
    harness.harness_mut().set_cursor(axis(0), axis(1));
}

/// Presses `actions` together, a frame down and a frame up: the abilities he
/// used in them, by name.
pub fn press_all(harness: &mut UiHarness, watch: &mut Watch, actions: &[&str]) -> Vec<String> {
    for action in actions {
        harness.harness_mut().press_action(action);
    }
    let mut names = watch.step(harness);
    for action in actions {
        harness.harness_mut().release_action(action);
    }
    names.extend(watch.step(harness));
    names
}

/// Presses `action` with the cursor on the ground point `ground`.
pub fn press(
    harness: &mut UiHarness,
    watch: &mut Watch,
    action: &str,
    ground: Vec2,
) -> Vec<String> {
    aim(harness, ground);
    press_all(harness, watch, &[action])
}

/// His `fuel` now: a stat the sim owns by its state, a plain one by his
/// stats.
pub fn level(harness: &UiHarness, fuel: &str) -> f64 {
    let sexton = player_entity(harness);
    let now = sim_clock(harness).now();
    let state = harness.world().get::<SimState>(sexton);
    state
        .and_then(|state| state.value(fuel, now))
        .unwrap_or_else(|| f64::from(stat(harness, fuel)))
}

/// Sets his `fuel` to `to`: the sim's delta for a stat it owns, the base
/// of a plain one.
pub fn set(harness: &mut UiHarness, fuel: &str, to: f64) {
    let sexton = player_entity(harness);
    let by = to - level(harness, fuel);
    if !add_delta(harness.world_mut(), sexton, fuel, by) {
        let stats = harness.world_mut().get_mut::<Stats>(sexton);
        stats.expect("his stats").set_base(fuel, to as f32);
    }
    harness.step(1);
    assert!(
        (level(harness, fuel) - to).abs() < 1e-6,
        "{fuel} set to {to}"
    );
}

/// Starves him, so his flesh regains nothing and reads exactly.
pub fn famish(harness: &mut UiHarness) {
    let sexton = player_entity(harness);
    assert!(add_delta(harness.world_mut(), sexton, "food", -1.0));
    step_until(harness, 120, "the starving band", |harness| {
        tagged(harness, sexton, "need.starving")
    });
}

/// The HUD's line over his beads as it reads.
fn line(harness: &UiHarness) -> String {
    hud_reads(harness, "foot").swap_remove(0)
}

/// The run's refusal as `(what, fuel, why)`.
pub fn refusal(harness: &UiHarness) -> Option<(String, String, Used)> {
    let refusal = harness.world().get_resource::<Refusal>()?;
    Some((refusal.what.clone(), refusal.fuel.clone(), refusal.why))
}

#[test]
fn each_fuels_cost_refuses_at_empty_with_its_reason() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    famish(&mut harness);
    let east = at(&harness) + Vec2::new(60.0, 0.0);
    let mut watch = Watch::default();

    let spent = [
        ("skill_saw", "saw", "stamina", 3.0, "The saw: empty"),
        ("skill_gun", "gun", "supply", 1.0, "The gun: empty"),
        ("skill_rite", "litany", "faith", 0.25, "The litany: empty"),
    ];
    for (action, ability, fuel, cost, said) in spent {
        // Under its cost: nothing used, nothing spent, and why.
        set(&mut harness, fuel, cost * 0.5);
        assert_eq!(press(&mut harness, &mut watch, action, east), [""; 0]);
        assert_eq!(level(&harness, fuel), cost * 0.5, "{fuel} unspent");
        let named = (ability.to_owned(), fuel.to_owned(), Used::NoCost);
        assert_eq!(refusal(&harness), Some(named));
        assert_eq!(skills::shown(harness.world()).as_deref(), Some(said));
        harness.step(1);
        assert_eq!(line(&harness), said);

        // At its cost exactly: used, and the fuel empty.
        set(&mut harness, fuel, cost);
        assert_eq!(press(&mut harness, &mut watch, action, east), [ability]);
        assert!(level(&harness, fuel).abs() < 1e-6, "{fuel} spent whole");
        assert_eq!(refusal(&harness), None, "its use clears its refusal");
    }

    // The forbidden skill spends nothing; at his corruption's cap, and not
    // just under it, he has nothing left to give it.
    let cap = f64::from(stat(&harness, "corruption_cap"));
    set(&mut harness, "corruption", cap - 0.01);
    let used = press(&mut harness, &mut watch, "skill_pit", east);
    assert_eq!((used, refusal(&harness)), (vec!["wrack".to_owned()], None));
    set(&mut harness, "corruption", cap);
    assert_eq!(press(&mut harness, &mut watch, "skill_pit", east), [""; 0]);
    assert_eq!(level(&harness, "corruption"), cap);
    let named = ("wrack".to_owned(), "corruption".to_owned(), Used::Blocked);
    assert_eq!(refusal(&harness), Some(named));
    harness.step(1);
    assert_eq!(line(&harness), "The wrack: nothing left to give");

    // Two game seconds on, no more is said of it.
    harness.step(150);
    assert_eq!(skills::shown(harness.world()), None);
    assert_ne!(line(&harness), "The wrack: nothing left to give");
}

/// Presses his four skills together while the game's clock runs, and wants
/// none used, spent or refused.
fn nothing_comes(harness: &mut UiHarness, watch: &mut Watch, when: &str) {
    let clock = |harness: &UiHarness| harness.world().resource::<Time>().elapsed();
    let fuels = ["stamina", "supply", "faith", "corruption"];
    let levels = |harness: &UiHarness| fuels.map(|fuel| level(harness, fuel));
    let (since, before) = (clock(harness), levels(harness));
    let actions = ["skill_saw", "skill_gun", "skill_rite", "skill_pit"];
    let used = press_all(harness, watch, &actions);
    assert!(clock(harness) > since, "{when}: a step ran");
    assert_eq!(used, [""; 0], "{when}");
    assert_eq!(levels(harness), before, "{when}");
    assert_eq!(refusal(harness), None, "{when}");
}

/// The four times his steps run and a press is not the game's to answer:
/// under a run's curtain, the frame a pushed screen waits, while a change of
/// area fades in, and once he is dead.
#[test]
fn a_press_while_he_is_away_does_nothing_and_says_nothing() {
    let mut harness = harness();
    let mut watch = Watch::default();
    let running = |harness: &UiHarness| {
        let time = harness.world().resource::<Time>();
        top(harness) == Some(GAMEPLAY) && time.game_delta() > 0.0
    };
    game_shell::start_run(harness.world_mut(), RunStart::default(), None);
    step_until(&mut harness, 200, "the run", running);
    let east = at(&harness) + Vec2::new(60.0, 0.0);
    aim(&mut harness, east);
    assert!(game_shell::transitioning(harness.world()));
    nothing_comes(&mut harness, &mut watch, "under the curtain");
    settle(&mut harness);

    harness.harness_mut().press_action("state_pause");
    watch.step(&mut harness);
    harness.harness_mut().release_action("state_pause");
    assert_eq!(top(&harness), Some(GAMEPLAY), "the screen waits");
    nothing_comes(&mut harness, &mut watch, "as a screen opens");
    assert_eq!(top(&harness), Some(PAUSE));
    tap(&mut harness, "state_pause");

    // With his corruption at its cap, which refuses the wrack aloud.
    let cap = f64::from(stat(&harness, "corruption_cap"));
    set(&mut harness, "corruption", cap);
    let gate = centre(&harness.world().resource::<Town>().gate);
    assert!(sexton::walk_to(harness.world_mut(), gate));
    step_until(&mut harness, 900, "the site", |harness| {
        room(harness).as_deref() == Some(YARD) && running(harness)
    });
    quiet_site(&mut harness);
    nothing_comes(&mut harness, &mut watch, "as the site fades in");
    let changing = |harness: &UiHarness| areas::changing(harness.world());
    assert!(changing(&harness), "it fades in still");
    step_until(&mut harness, 60, "the change's end", |harness| {
        !changing(harness)
    });
    let ahead = at(&harness) + Vec2::new(60.0, 0.0);
    let used = press(&mut harness, &mut watch, "skill_gun", ahead);
    assert_eq!(used, ["gun"], "his again");

    let sexton = player_entity(&harness);
    kill(harness.world_mut(), sexton);
    assert_eq!(top(&harness), Some(GAMEPLAY));
    // As in a step after his last, before the shell has seen him dead.
    skills::systems::given(harness.world_mut());
    assert!(tagged(&harness, sexton, skills::AWAY), "dead");
    nothing_comes(&mut harness, &mut watch, "dead");
}

/// Two skills refused in one step: the HUD says the later of the parish's
/// order, whichever his prefab's abilities fire first.
#[test]
fn the_gun_and_the_saw_refused_at_once_say_the_saw() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    famish(&mut harness);
    let mut watch = Watch::default();
    set(&mut harness, "supply", 0.5);
    set(&mut harness, "stamina", 1.5);
    let both = ["skill_gun", "skill_saw"];
    assert_eq!(press_all(&mut harness, &mut watch, &both), [""; 0]);
    let saw = ("saw".to_owned(), "stamina".to_owned(), Used::NoCost);
    assert_eq!(refusal(&harness), Some(saw));
}

/// A slot let go and pressed again between two steps is a second press.
#[test]
fn the_gun_pressed_on_two_steps_running_fires_once_and_says_why() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let east = at(&harness) + Vec2::new(60.0, 0.0);
    aim(&mut harness, east);
    let mut watch = Watch::default();
    let supply = level(&harness, "supply");
    harness.harness_mut().press_action("skill_gun");
    assert_eq!(watch.step(&mut harness), ["gun"]);
    harness.harness_mut().release_action("skill_gun");
    harness.harness_mut().press_action("skill_gun");
    assert_eq!(watch.step(&mut harness), [""; 0]);
    let gun = ("gun".to_owned(), "supply".to_owned(), Used::NotReady);
    assert_eq!(refusal(&harness), Some(gun));
    assert!((level(&harness, "supply") - (supply - 1.0)).abs() < 1e-6);
}

#[test]
fn the_forbidden_skills_use_raises_corruption_and_makes_its_act() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    let sexton = player_entity(&harness);
    // A raider with him in its sight, and his aim the other way.
    let raider = foe(&mut harness, "raider", Vec2::new(120.0, 0.0));
    let west = at(&harness) + Vec2::new(-60.0, 0.0);
    harness.step(30);
    let mut watch = Watch::default();
    let mut seen = EventCursor::<Witnessed>::new();
    let witnessed = |harness: &UiHarness, seen: &mut EventCursor<Witnessed>| {
        let queue = harness.world().resource::<EventQueue<Witnessed>>();
        let all = seen.read(queue);
        all.map(|seen| (seen.witness, seen.act.clone(), seen.actor, seen.told))
            .collect::<Vec<_>>()
    };
    assert_eq!(witnessed(&harness, &mut seen), []);

    let before = value(&harness, sexton, "corruption");
    assert_eq!(
        press(&mut harness, &mut watch, "skill_pit", west),
        ["wrack"]
    );
    let after = value(&harness, sexton, "corruption");
    assert!((after - before - 0.12).abs() < 1e-6, "{before} to {after}");
    let record = explain_rate(harness.world(), sexton, "corruption").expect("its record");
    assert!((record.value - after).abs() < 1e-6, "{}", record.value);
    let mut acts = witnessed(&harness, &mut seen);
    for _ in 0..60 {
        mend(&mut harness);
        harness.step(1);
        acts.extend(witnessed(&harness, &mut seen));
    }
    assert_eq!(acts, [(raider, "heresy".to_owned(), sexton, false)]);

    // With no one to see it: the same rise, and no record.
    kill(harness.world_mut(), raider);
    harness.step(60);
    assert!(!harness.world().is_alive(raider), "the raider is gone");
    let before = value(&harness, sexton, "corruption");
    assert_eq!(
        press(&mut harness, &mut watch, "skill_pit", west),
        ["wrack"]
    );
    let after = value(&harness, sexton, "corruption");
    assert!((after - before - 0.12).abs() < 1e-6, "{before} to {after}");
    harness.step(60);
    assert_eq!(witnessed(&harness, &mut seen), []);
}

#[test]
fn the_saw_cuts_what_he_faces_the_gun_reaches_and_the_litany_mends() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    famish(&mut harness);
    let sexton = player_entity(&harness);
    let here = at(&harness);
    let mut watch = Watch::default();

    // The saw: a starveling each side of him, his aim east.
    let east = foe(&mut harness, "starveling", Vec2::new(30.0, 0.0));
    let west = foe(&mut harness, "starveling", Vec2::new(-30.0, 0.0));
    watch.step(&mut harness);
    watch.hits();
    let flesh = level(&harness, "stamina");
    let aim = here + Vec2::new(60.0, 0.0);
    assert_eq!(press(&mut harness, &mut watch, "skill_saw", aim), ["saw"]);
    assert_eq!(
        watch.hits(),
        [(east, vec!["cut".to_owned()])],
        "the one he faces"
    );
    assert_eq!(level(&harness, "stamina"), flesh - 3.0);
    for starveling in [east, west] {
        kill(harness.world_mut(), starveling);
    }
    harness.step(60);
    mend(&mut harness);

    // The gun: a starveling 200 px north, coming straight at him.
    let far = foe(&mut harness, "starveling", Vec2::new(0.0, -200.0));
    watch.step(&mut harness);
    watch.hits();
    let supply = level(&harness, "supply");
    let aim = here + Vec2::new(0.0, -200.0);
    assert_eq!(press(&mut harness, &mut watch, "skill_gun", aim), ["gun"]);
    assert!((level(&harness, "supply") - (supply - 1.0)).abs() < 1e-6);
    for _ in 0..60 {
        if !watch.hits.is_empty() {
            break;
        }
        watch.step(&mut harness);
    }
    assert_eq!(watch.hits(), [(far, vec!["shot".to_owned()])]);
    kill(harness.world_mut(), far);
    harness.step(60);

    // The litany: two of his health back for a quarter of his faith, and
    // not again inside its cooldown.
    mend(&mut harness);
    damage(harness.world_mut(), sexton, 2.0);
    let health = |harness: &UiHarness| {
        let health = harness.world().get::<Health>(sexton);
        health.expect("his health").current()
    };
    assert_eq!(health(&harness), 3.0);
    let faith = level(&harness, "faith");
    assert_eq!(
        press(&mut harness, &mut watch, "skill_rite", aim),
        ["litany"]
    );
    harness.step(2);
    assert_eq!(health(&harness), 5.0);
    assert!((level(&harness, "faith") - (faith - 0.25)).abs() < 1e-6);
    assert_eq!(press(&mut harness, &mut watch, "skill_rite", aim), [""; 0]);
    let named = ("litany".to_owned(), "faith".to_owned(), Used::NotReady);
    assert_eq!(refusal(&harness), Some(named));
    assert!((level(&harness, "faith") - (faith - 0.25)).abs() < 1e-6);
    harness.step(1);
    assert_eq!(line(&harness), "The litany: not ready");
}
