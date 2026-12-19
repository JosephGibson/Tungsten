//! The four skills (SX12's share): each fuel's cost refusing at empty
//! with its reason on its HUD row, the forbidden skill raising his
//! corruption and making its act before a witness, and what the saw, the
//! gun and the litany do. Each press is an action's tap with the cursor
//! on the ground, as a player's is.

use example_04_sexton::features::hud::Hud;
use example_04_sexton::features::parish;
use example_04_sexton::features::skills::{self, Refusal, Why};
use tungsten::core::save::Value;
use tungsten::core::{Entity, EventCursor, EventQueue, Vec2};
use tungsten::kit::sim::{SimState, add_delta, explain_rate};
use tungsten::kit::{AbilityUsed, Damaged, Health, Stats, Used, Witnessed, damage, kill};
use tungsten::testing::UiHarness;

use super::{
    at, foe, harness, mend, player_entity, probe, quiet_site, sim_clock, start, stat, step_until,
    tagged, to_site, value,
};

/// What a test reads of each frame's events, which a queue keeps for a
/// frame: the abilities he used and the hits that took something from
/// another.
#[derive(Default)]
struct Watch {
    used: EventCursor<AbilityUsed>,
    struck: EventCursor<Damaged>,
    /// Each hit on another since [`Watch::hits`] last took them: its
    /// target and its damage types.
    hits: Vec<(Entity, Vec<String>)>,
}

impl Watch {
    /// Steps a frame and reads it: the abilities he used in it, by name.
    fn step(&mut self, harness: &mut UiHarness) -> Vec<String> {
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
    fn hits(&mut self) -> Vec<(Entity, Vec<String>)> {
        std::mem::take(&mut self.hits)
    }
}

/// Presses `action` with the cursor on the ground point `ground`, a frame
/// down and a frame up: the abilities he used in them, by name.
fn press(harness: &mut UiHarness, watch: &mut Watch, action: &str, ground: Vec2) -> Vec<String> {
    let args = Value::from_iter([("at", vec![ground.x, ground.y])]);
    let read = probe(harness, "view", args);
    let axis = |i: usize| read["screen"][i].as_f64().expect("a screen point") as f32;
    harness.harness_mut().set_cursor(axis(0), axis(1));
    harness.harness_mut().press_action(action);
    let mut names = watch.step(harness);
    harness.harness_mut().release_action(action);
    names.extend(watch.step(harness));
    names
}

/// His `fuel` now: a stat the sim owns by its state, a plain one by his
/// stats.
fn level(harness: &UiHarness, fuel: &str) -> f64 {
    let sexton = player_entity(harness);
    let now = sim_clock(harness).now();
    let state = harness.world().get::<SimState>(sexton);
    state
        .and_then(|state| state.value(fuel, now))
        .unwrap_or_else(|| f64::from(stat(harness, fuel)))
}

/// Sets his `fuel` to `to`: the sim's delta for a stat it owns, the base
/// of a plain one.
fn set(harness: &mut UiHarness, fuel: &str, to: f64) {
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
fn famish(harness: &mut UiHarness) {
    let sexton = player_entity(harness);
    assert!(add_delta(harness.world_mut(), sexton, "food", -1.0));
    step_until(harness, 120, "the starving band", |harness| {
        tagged(harness, sexton, "need.starving")
    });
}

/// The line of `fuel`'s HUD row as it reads.
fn line(harness: &UiHarness, fuel: &str) -> String {
    let rows = &parish::data(harness.world()).expect("the parish").hud.rows;
    let row = rows.iter().position(|row| row.stat() == fuel);
    let hud = harness.world().resource::<Hud>();
    harness
        .tree()
        .plain_text(hud.rows[row.expect("the fuel's row")].line)
}

/// The run's refusal as `(what, fuel, why)`.
fn refusal(harness: &UiHarness) -> Option<(String, String, Why)> {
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
        ("skill_saw", "saw", "stamina", 3.0),
        ("skill_gun", "gun", "supply", 1.0),
        ("skill_rite", "litany", "faith", 0.25),
    ];
    for (action, ability, fuel, cost) in spent {
        // Under its cost: nothing used, nothing spent, and why.
        set(&mut harness, fuel, cost * 0.5);
        assert_eq!(press(&mut harness, &mut watch, action, east), [""; 0]);
        assert_eq!(level(&harness, fuel), cost * 0.5, "{fuel} unspent");
        let why = Why::Refused(Used::NoCost);
        let named = (ability.to_owned(), fuel.to_owned(), why);
        assert_eq!(refusal(&harness), Some(named));
        assert_eq!(
            skills::shown(harness.world(), fuel).as_deref(),
            Some("empty")
        );
        harness.step(1);
        assert_eq!(line(&harness, fuel), "empty");

        // At its cost exactly: used, and the fuel empty.
        set(&mut harness, fuel, cost);
        assert_eq!(press(&mut harness, &mut watch, action, east), [ability]);
        assert!(level(&harness, fuel).abs() < 1e-6, "{fuel} spent whole");
        assert_eq!(refusal(&harness), None, "its use clears its refusal");
    }

    // The forbidden skill spends nothing; at his corruption's cap he has
    // nothing left to give it.
    let cap = f64::from(stat(&harness, "corruption_cap"));
    set(&mut harness, "corruption", cap);
    assert_eq!(press(&mut harness, &mut watch, "skill_pit", east), [""; 0]);
    assert_eq!(level(&harness, "corruption"), cap);
    let named = ("wrack".to_owned(), "corruption".to_owned(), Why::Lost);
    assert_eq!(refusal(&harness), Some(named));
    harness.step(1);
    assert_eq!(line(&harness, "corruption"), "nothing left to give");

    // Two game seconds on the row reads its own line again.
    harness.step(150);
    assert_eq!(skills::shown(harness.world(), "corruption"), None);
    assert_ne!(line(&harness, "corruption"), "nothing left to give");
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

    // The saw: a gaunt each side of him, his aim east.
    let east = foe(&mut harness, "gaunt", Vec2::new(30.0, 0.0));
    let west = foe(&mut harness, "gaunt", Vec2::new(-30.0, 0.0));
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
    for gaunt in [east, west] {
        kill(harness.world_mut(), gaunt);
    }
    harness.step(60);
    mend(&mut harness);

    // The gun: a gaunt 200 px north, coming straight at him.
    let far = foe(&mut harness, "gaunt", Vec2::new(0.0, -200.0));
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
    let why = Why::Refused(Used::NotReady);
    let named = ("litany".to_owned(), "faith".to_owned(), why);
    assert_eq!(refusal(&harness), Some(named));
    assert!((level(&harness, "faith") - (faith - 0.25)).abs() < 1e-6);
    harness.step(1);
    assert_eq!(line(&harness, "faith"), "not ready");
}
