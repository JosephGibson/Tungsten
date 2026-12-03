//! The sim fixture (redo 8.9's second part), a colony's staples: colonists
//! whose needs fall in world time, a larder whose meals each use draws, a
//! work bench and cots, each use holding its status while it runs. Two
//! colonists choose the larder or the bench by hunger; the larder's last
//! meal goes to the first in save order and the second chooses elsewhere;
//! a `hungry` band's `choose` breaks a worker's work.

use tungsten_core::Entity;

use super::{DTS, recipe, spawn};
use crate::kit::sim::{SimClock, SimState};
use crate::kit::{Effects, KitPlugins, Mind, Stats, Tags, reservation_of};
use crate::testing::Harness;

const GENRE: &str = "sim";

/// A world hour in world milliseconds: a game second on the colony's
/// calendar.
const HOUR: u64 = 3_600_000;

/// The sim clock's world time now.
fn sim_now(harness: &Harness) -> u64 {
    harness.world().resource::<SimClock>().now()
}

/// `entity`'s `stat` at world time now, by its span.
fn sim_value(harness: &Harness, entity: Entity, stat: &str) -> f64 {
    harness
        .world()
        .get::<SimState>(entity)
        .unwrap()
        .value(stat, sim_now(harness))
        .unwrap_or_else(|| panic!("no {stat}"))
}

/// A colonist at `at` whose food stands at `food`.
fn colonist(harness: &mut Harness, at: [f32; 2], food: f32) -> Entity {
    let colonist = spawn(harness, "colonist", at);
    harness
        .world_mut()
        .get_mut::<Stats>(colonist)
        .unwrap()
        .set_base("food", food);
    colonist
}

/// The object and advert `entity` holds a place of.
fn place(harness: &Harness, entity: Entity) -> Option<(Entity, String)> {
    reservation_of(harness.world(), entity).map(|held| (held.object(), held.advert().to_owned()))
}

/// The behaviour `entity`'s mind runs.
fn behaviour(harness: &Harness, entity: Entity) -> Option<String> {
    harness
        .world()
        .get::<Mind>(entity)
        .unwrap()
        .behaviour()
        .map(str::to_owned)
}

fn meals(harness: &Harness, larder: Entity) -> f32 {
    harness
        .world()
        .get::<Stats>(larder)
        .unwrap()
        .base("meals")
        .unwrap()
}

fn has_tag(harness: &Harness, entity: Entity, tag: &str) -> bool {
    harness
        .world()
        .get::<Tags>(entity)
        .is_some_and(|tags| tags.has(tag))
}

#[test]
fn two_colonists_choose_the_larder_or_the_bench_by_hunger() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let larder = spawn(&mut harness, "larder", [60.0, 40.0]);
        let bench = spawn(&mut harness, "bench_work", [220.0, 40.0]);
        let hungry = colonist(&mut harness, [140.0, 120.0], 0.2);
        let fed = colonist(&mut harness, [140.0, 120.0], 0.9);
        harness.step(1);
        assert_eq!(
            place(&harness, hungry),
            Some((larder, "eat".to_owned())),
            "dt {dt}"
        );
        assert_eq!(
            place(&harness, fed),
            Some((bench, "work".to_owned())),
            "dt {dt}"
        );
        // Each walks to its spot and uses it: a meal drawn, each status
        // held while its use runs.
        for _ in 0..(1.5 / dt).round() as u32 {
            harness.step(1);
        }
        assert_eq!(meals(&harness, larder), 5.0, "dt {dt}: one meal drawn");
        assert!(has_tag(&harness, hungry, "status.eating"), "dt {dt}");
        assert!(has_tag(&harness, fed, "status.working"), "dt {dt}");
        let rate = harness
            .world()
            .get::<Stats>(hungry)
            .unwrap()
            .get("food_rate")
            .unwrap();
        assert!(
            (rate - (0.9 - 0.0667)).abs() < 1e-4,
            "dt {dt}: eating's rate {rate}"
        );
    }
}

#[test]
fn the_larders_last_meal_goes_to_the_first_in_save_order() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let larder = spawn(&mut harness, "larder", [100.0, 40.0]);
        let far = spawn(&mut harness, "larder", [100.0, 400.0]);
        harness
            .world_mut()
            .get_mut::<Stats>(larder)
            .unwrap()
            .set_base("meals", 1.0);
        // Each stands as far below its place's spot: they arrive together.
        let first = colonist(&mut harness, [88.0, 96.0], 0.2);
        let second = colonist(&mut harness, [112.0, 96.0], 0.2);
        harness.step(1);
        assert_eq!(place(&harness, first).map(|held| held.0), Some(larder));
        assert_eq!(place(&harness, second).map(|held| held.0), Some(larder));
        // The first draws the last meal; the second's use fails and it
        // chooses again.
        for _ in 0..(2.0 / dt).round() as u32 {
            harness.step(1);
            if place(&harness, second).is_some_and(|held| held.0 == far) {
                break;
            }
        }
        assert_eq!(meals(&harness, larder), 0.0, "dt {dt}: the last meal");
        assert!(has_tag(&harness, first, "status.eating"), "dt {dt}");
        assert!(!has_tag(&harness, second, "status.eating"), "dt {dt}");
        // The empty larder is no candidate: the second eats at the far one.
        assert_eq!(
            place(&harness, second),
            Some((far, "eat".to_owned())),
            "dt {dt}"
        );
        for _ in 0..(6.0 / dt).round() as u32 {
            harness.step(1);
            if meals(&harness, far) < 6.0 {
                break;
            }
        }
        assert_eq!(meals(&harness, far), 5.0, "dt {dt}");
        assert!(has_tag(&harness, second, "status.eating"), "dt {dt}");
        assert_eq!(meals(&harness, larder), 0.0, "dt {dt}: never run free");
    }
}

#[test]
fn a_hungry_band_breaks_the_seconds_work() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let larder = spawn(&mut harness, "larder", [60.0, 40.0]);
        let bench = spawn(&mut harness, "bench_work", [220.0, 40.0]);
        let fed = colonist(&mut harness, [200.0, 60.0], 0.9);
        let worker = colonist(&mut harness, [240.0, 60.0], 0.45);
        harness.step(1);
        assert_eq!(place(&harness, fed).map(|held| held.0), Some(bench));
        assert_eq!(place(&harness, worker).map(|held| held.0), Some(bench));
        // Food falls 0.0667 a world hour: under 0.3 in 2.25 hours, before
        // its shift's four or its 30 s recheck, 30 world hours.
        let start = sim_now(&harness);
        while sim_now(&harness) < start + 3 * HOUR {
            harness.step(1);
            if behaviour(&harness, worker).as_deref() == Some("eat") {
                break;
            }
        }
        assert_eq!(
            behaviour(&harness, worker).as_deref(),
            Some("eat"),
            "dt {dt}: food {}",
            sim_value(&harness, worker, "food")
        );
        assert!(has_tag(&harness, worker, "need.hungry"), "dt {dt}");
        assert_eq!(place(&harness, worker).map(|held| held.0), Some(larder));
        assert!(
            !has_tag(&harness, worker, "status.working"),
            "dt {dt}: its work's status ended with it"
        );
        assert_eq!(behaviour(&harness, fed).as_deref(), Some("work"), "dt {dt}");
        let left = harness
            .world()
            .get::<Effects>(worker)
            .unwrap()
            .instances()
            .filter(|instance| instance.effect().id() == Some("working"))
            .count();
        assert_eq!(left, 0, "dt {dt}");
    }
}
