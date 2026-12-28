//! The four fuels (SX12's share): supply, faith and corruption on the
//! sim's clock and flesh by the game second, each from his prefab; faith
//! rising where he hears the hymn; and the save's schema, which refuses a
//! run from before them. What the HUD shows of them is `hud.rs`'s.

use example_04_sexton::features::hud::windows;
use example_04_sexton::features::parish::{self, SILENT};
use example_04_sexton::features::people::{self, Townsperson};
use example_04_sexton::features::sexton;
use example_04_sexton::features::town::{TOWN, Town};
use example_04_sexton::features::trip::live_place;
use example_04_sexton::save::{self, SaveGame};
use example_04_sexton::shell::RunStart;
use tungsten::areas;
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::{Entity, SaveData, SaveSlots, Vec2};
use tungsten::kit::sim::{add_delta, explain_rate};
use tungsten::kit::{LineOutcome, Modifier, Navigator, Stats};
use tungsten::testing::UiHarness;

use super::{
    at, centre, click_ground, harness, player_entity, skip_hours, start, start_with, stat,
    step_until, tagged, user_folder, value,
};

/// Stands him at the centre of the town's place `place` and steps until
/// he hears the hymn as `heard`, by his next event there.
fn stand_in(harness: &mut UiHarness, place: &str, heard: f32) {
    let shape = live_place(harness.world(), TOWN, place).expect("the town is live");
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, centre(&shape));
    harness.step(1);
    step_until(harness, 1000, "what he hears there", |harness| {
        (stat(harness, "heard") - heard).abs() < 1e-6
    });
}

#[test]
fn the_four_fuels_start_at_his_prefabs() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);

    // His prefab's: half his supply and his faith, no corruption, his
    // flesh whole.
    for (fuel, at) in [("supply", 6.0), ("faith", 0.5), ("corruption", 0.0)] {
        let level = value(&harness, sexton, fuel);
        assert!((level - at).abs() < 1e-6, "{fuel}: {level} of {at}");
    }
    let stats = harness.world().get::<Stats>(sexton).expect("his stats");
    assert_eq!(stats.base("stamina"), Some(10.0));
    assert_eq!(stats.get("max_stamina"), Some(10.0));
}

#[test]
fn faith_rises_where_he_hears_the_hymn() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);
    assert!(add_delta(harness.world_mut(), sexton, "faith", -0.3));
    let faith = |harness: &UiHarness| value(harness, sexton, "faith");
    assert!((faith(&harness) - 0.2).abs() < 1e-6);

    // On the square he hears nothing: two hours leave his faith.
    stand_in(&mut harness, "square", 0.0);
    skip_hours(&mut harness, 2.0);
    harness.step(1);
    assert!((faith(&harness) - 0.2).abs() < 1e-6, "{}", faith(&harness));

    // In the chapel, by the engine's hymn: 0.3 an hour, the stat's own
    // line on its rate.
    stand_in(&mut harness, "chapel", 1.0);
    let record = explain_rate(harness.world(), sexton, "faith").expect("his faith's rate");
    let input = record.inputs.first().expect("its rate");
    assert_eq!(input.role, "rate");
    assert_eq!(input.stat, "faith_rate");
    assert!((input.value - 0.3).abs() < 1e-6, "{input:?}");
    let own: Vec<_> = input
        .lines
        .iter()
        .filter(|line| line.source == "stat")
        .map(|line| (line.modifier, line.outcome.clone()))
        .collect();
    assert_eq!(own, [(Modifier::Add(0.3), LineOutcome::Applied)]);
    let before = faith(&harness);
    skip_hours(&mut harness, 2.0);
    harness.step(1);
    let risen = faith(&harness) - before;
    assert!((risen - 0.6).abs() < 0.02, "two hours gave {risen}");

    // The engine out of tallow and unfed, the chapel is as silent as the
    // square.
    let stokers: Vec<Entity> = people::people(harness.world())
        .into_iter()
        .map(|(_, person)| person)
        .filter(|&person| {
            let rolled = harness.world().get::<Townsperson>(person);
            rolled.is_some_and(|rolled| rolled.post.as_deref() == Some("stoker"))
        })
        .collect();
    for stoker in stokers {
        harness.world_mut().despawn(stoker);
    }
    let engine = parish::engine(harness.world()).expect("the town's engine");
    assert!(add_delta(harness.world_mut(), engine, "tallow", -10.0));
    step_until(&mut harness, 120, "the engine's silence", |harness| {
        tagged(harness, engine, SILENT)
    });
    stand_in(&mut harness, "chapel", 0.0);
    let before = faith(&harness);
    skip_hours(&mut harness, 2.0);
    harness.step(1);
    assert!(tagged(&harness, engine, SILENT));
    let risen = faith(&harness) - before;
    assert!(risen.abs() < 1e-6, "silent, two hours gave {risen}");
}

#[test]
fn flesh_comes_back_by_the_second_and_not_by_the_hour() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);
    let spend = |harness: &mut UiHarness| {
        let stats = harness.world_mut().get_mut::<Stats>(sexton);
        stats.expect("his stats").set_base("stamina", 0.0);
    };

    // A game second gives 2 of his 10.
    spend(&mut harness);
    harness.step(60);
    let regained = stat(&harness, "stamina");
    assert!(
        (regained - 2.0).abs() < 0.3,
        "a game second gave {regained}"
    );

    // World hours give none: a skip steps nothing.
    skip_hours(&mut harness, 2.0);
    assert_eq!(stat(&harness, "stamina"), regained);

    // A starving body regains nothing.
    assert!(add_delta(harness.world_mut(), sexton, "food", -1.0));
    step_until(&mut harness, 120, "the starving band", |harness| {
        tagged(harness, sexton, "need.starving")
    });
    spend(&mut harness);
    harness.step(60);
    assert_eq!(stat(&harness, "stamina"), 0.0);
}

/// Sets his `fuel` to `to`: his flesh by its base, the sim's by its delta.
fn set_fuel(harness: &mut UiHarness, fuel: &str, to: f64) {
    let sexton = player_entity(harness);
    if fuel == "stamina" {
        let stats = harness.world_mut().get_mut::<Stats>(sexton);
        stats.expect("his stats").set_base(fuel, to as f32);
    } else {
        let by = to - value(harness, sexton, fuel);
        add_delta(harness.world_mut(), sexton, fuel, by);
    }
}

#[test]
fn each_skills_window_is_full_where_its_fuel_is() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);
    let skills = parish::data(harness.world()).expect("the parish");
    let skills = skills.skills.clone();
    for (ability, full) in [
        ("gun", 12.0),
        ("saw", 10.0),
        ("litany", 1.0),
        ("wrack", 1.0),
    ] {
        let slot = skills.iter().find(|slot| slot.first == ability);
        let slot = slot.expect("one of his four");
        for (share, reads) in [(1.0, 1.0), (0.5, 0.5), (0.0, 0.0)] {
            set_fuel(&mut harness, &slot.fuel, full * share);
            let shown = windows::fuel(harness.world(), sexton, slot, ability).expect("his fuel");
            assert!(
                (shown.level - reads).abs() < 1e-5,
                "{ability}: {} at {} of {full}",
                shown.level,
                full * share
            );
        }
    }
    // A wounded arm lowers what his flesh is full at, and the window's.
    set_fuel(&mut harness, "stamina", 5.0);
    let stats = harness.world_mut().get_mut::<Stats>(sexton);
    stats.expect("his stats").set_base("max_stamina", 5.0);
    let shown = windows::fuel(harness.world(), sexton, &skills[1], "saw").expect("his flesh");
    assert_eq!((skills[1].first.as_str(), shown.level), ("saw", 1.0));
}

/// `saved` through its file, whose text `edit` changes, as an older build
/// wrote it.
fn rewritten(saved: &SaveGame, tag: &str, edit: impl FnOnce(&mut Value)) -> SaveGame {
    let dir = user_folder(tag);
    let slots = SaveSlots::new(Some(dir.clone()));
    slots.save("old", saved).expect("written");
    let file = dir.join("old.json");
    let text = std::fs::read_to_string(&file).expect("its file");
    let mut old: Value = text.parse().expect("its JSON");
    edit(&mut old);
    std::fs::write(&file, old.to_string()).expect("written again");
    let old = slots.load("old").expect("an old save reads");
    let _ = std::fs::remove_dir_all(&dir);
    old
}

/// His own `name` component in a save's text: what differs from his
/// prefab's.
fn his<'v>(save: &'v mut Value, name: &str) -> &'v mut Value {
    let named = &mut save["data"]["world"]["global"]["named"];
    let components = named["sexton"].get_mut("components").expect("his record");
    components.get_mut(name).expect("one of his")
}

#[test]
fn a_save_that_holds_a_faith_cap_loads() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    set_fuel(&mut harness, "faith", 0.4);
    let saved = save::capture(harness.world()).expect("the run saves");
    // His stats as a build before Step 8f saved them, with the cap his
    // faith had beside its own bounds.
    let old = rewritten(&saved, "faith-cap", |save| {
        let stats = his(save, "stats");
        assert!(stats.get("faith_cap").is_none(), "this build has none");
        stats["faith_cap"] = stats["faith"].clone();
        stats["faith_cap"]["base"] = Value::from(1.0);
    });
    start_with(&mut harness, RunStart::from(old));
    let sexton = player_entity(&harness);
    assert!((value(&harness, sexton, "faith") - 0.4).abs() < 0.01);
    let skills = parish::data(harness.world()).expect("the parish");
    let rite = skills.skills.iter().find(|slot| slot.first == "litany");
    let shown = windows::fuel(harness.world(), sexton, rite.expect("his rite"), "litany");
    assert!((shown.expect("his faith").level - 0.4).abs() < 0.01);
    assert!(save::capture(harness.world()).is_some(), "and saves again");
}

/// Holds his `keys` down, or lets go of them.
fn hold(harness: &mut UiHarness, keys: &[&str], down: bool) {
    for key in keys {
        if down {
            harness.harness_mut().press_action(key);
        } else {
            harness.harness_mut().release_action(key);
        }
    }
}

/// `state.winded` reads his stamina and nothing else: it comes as a run
/// takes it under 0.5 and goes as his rest brings it to 3, in the step it
/// crosses or the next, with no skill used and no hour passed.
#[test]
fn he_is_winded_as_his_stamina_runs_out_and_has_his_breath_again_at_rest() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);
    let until = |harness: &mut UiHarness, what: &str, under: f32, comes: bool| {
        let mut before = stat(harness, "stamina");
        step_until(harness, 240, what, |harness| {
            let winded = tagged(harness, sexton, "state.winded");
            let now = stat(harness, "stamina");
            let reads = [before, now].map(|stamina| stamina < under);
            assert!(
                reads.contains(&winded),
                "{what}: {winded}, {before} to {now}"
            );
            before = now;
            winded == comes
        });
    };
    set_fuel(&mut harness, "stamina", 1.5);
    let run = ["move_right", "sprint"];
    hold(&mut harness, &run, true);
    until(&mut harness, "the last of his stamina", 0.5, true);
    hold(&mut harness, &run, false);
    until(&mut harness, "his breath again", 3.0, false);
}

/// The sprint, its key down throughout, spends his stamina as he goes, by
/// the keys or after a click, and nothing as he stands, leans on a wall or
/// changes areas.
#[test]
fn a_sprint_spends_only_as_he_goes() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    let sexton = player_entity(&harness);
    let runs = |harness: &UiHarness| tagged(harness, sexton, "state.sprinting");
    let from = at(&harness);
    hold(&mut harness, &["sprint"], true);
    harness.step(30);
    assert!(!runs(&harness), "standing");
    assert_eq!(stat(&harness, "stamina"), 10.0, "standing");

    // By the keys: 4 a second, less the 2 his rest gives.
    hold(&mut harness, &["move_down"], true);
    harness.step(30);
    let left = stat(&harness, "stamina");
    assert!(runs(&harness) && left < 9.5, "by the keys: {left}");
    hold(&mut harness, &["move_down"], false);
    harness.step(12);
    assert!(!runs(&harness), "let go");

    // After a click, until he is there.
    teleport(harness.world_mut(), sexton, from);
    set_fuel(&mut harness, "stamina", 10.0);
    click_ground(&mut harness, from + Vec2::new(96.0, 64.0));
    harness.step(20);
    let left = stat(&harness, "stamina");
    assert!(runs(&harness) && left < 9.7, "after a click: {left}");
    step_until(&mut harness, 120, "his arrival", |harness| {
        let navigator = harness.world().get::<Navigator>(sexton);
        !navigator.expect("he has one").is_on()
    });
    harness.step(12);
    assert!(!runs(&harness), "there");

    // Against the town's west edge.
    teleport(harness.world_mut(), sexton, Vec2::new(60.0, 1470.0));
    set_fuel(&mut harness, "stamina", 5.0);
    hold(&mut harness, &["move_left"], true);
    harness.step(40);
    let (left, wall) = (stat(&harness, "stamina"), at(&harness));
    harness.step(30);
    assert_eq!(at(&harness), wall, "it stops him");
    assert!(!runs(&harness), "against it");
    assert!(stat(&harness, "stamina") > left, "he rests against it");
    hold(&mut harness, &["sprint", "move_left"], false);

    // Through the gate, his keys down from the change's first frame.
    let gate = centre(&harness.world().resource::<Town>().gate);
    assert!(sexton::walk_to(harness.world_mut(), gate));
    step_until(&mut harness, 900, "the gate", |harness| {
        areas::changing(harness.world())
    });
    hold(&mut harness, &["sprint", "move_right"], true);
    let mut left = stat(&harness, "stamina");
    step_until(&mut harness, 600, "the site", |harness| {
        let now = stat(harness, "stamina");
        let changing = areas::changing(harness.world());
        assert!(
            !changing || (now >= left && !runs(harness)),
            "{now} of {left}"
        );
        left = now;
        !changing
    });
    harness.step(20);
    assert!(runs(&harness), "and he runs on once it is over");
}

#[test]
fn a_save_with_a_strain_running_loads() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    set_fuel(&mut harness, "stamina", 6.0);
    let saved = save::capture(harness.world()).expect("the run saves");
    // As a build before Step 8f saved him a moment into a sprint: a
    // `strain` beside his own effects, for the rest of its 0.1 s.
    let old = rewritten(&saved, "strain", |save| {
        let effects = his(save, "effects");
        let serial = effects["next_serial"].as_u64().expect("the next's number");
        effects["next_serial"] = Value::from(serial + 1);
        let running = effects["instances"].as_array_mut().expect("his effects");
        let mut strain = running.first().expect("his rest").clone();
        for (field, value) in [
            ("effect", Value::from("strain")),
            ("left", Value::from(0.05)),
            ("period_left", Value::Null),
            ("serial", Value::from(serial)),
        ] {
            assert!(strain.get(field).is_some(), "an effect's {field}");
            strain[field] = value;
        }
        running.push(strain);
    });
    start_with(&mut harness, RunStart::from(old));
    let back = stat(&harness, "stamina");
    assert!((6.0..7.0).contains(&back), "{back}");
    // His rest still lands, and he saves again.
    step_until(&mut harness, 240, "his stamina whole", |harness| {
        (stat(harness, "stamina") - 10.0).abs() < 1e-3
    });
    assert!(save::capture(harness.world()).is_some());
}

#[test]
fn a_save_that_counts_its_last_firing_loads() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(1);
    set_fuel(&mut harness, "faith", 0.4);
    let saved = save::capture(harness.world()).expect("the run saves");
    // As a build before Step 11 saved the spiral: the last firing it had
    // answered, at version 1.
    let old = rewritten(&saved, "handled", |save| {
        let world = &mut save["data"]["world"];
        let spiral = &mut world["resources"]["spiral"];
        assert!(spiral.get("handled").is_none(), "this build has none");
        spiral["handled"] = Value::from(21_600_000);
        world["versions"]["resources"]["spiral"] = Value::from(1);
    });
    start_with(&mut harness, RunStart::from(old));
    let sexton = player_entity(&harness);
    assert!((value(&harness, sexton, "faith") - 0.4).abs() < 0.01);
    harness.step(2);
    assert!(save::capture(harness.world()).is_some(), "and saves again");
}

#[test]
fn a_save_from_before_the_fuels_is_refused() {
    assert_eq!(SaveGame::SCHEMA, 11);
    assert!(SaveGame::migrate_step(6, Value::Null).is_err());
    assert!(SaveGame::migrate_step(7, Value::Null).is_err());
    assert!(SaveGame::migrate_step(8, Value::Null).is_err());
    assert!(SaveGame::migrate_step(9, Value::Null).is_err());
    assert!(SaveGame::migrate_step(10, Value::Null).is_err());
}
