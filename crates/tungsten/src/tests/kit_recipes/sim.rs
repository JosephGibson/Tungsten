//! The sim fixture (redo 8.9's second part), a colony's staples: colonists
//! whose needs fall in world time, a larder whose meals each use draws, a
//! work bench and cots, each use holding its status while it runs. Two
//! colonists choose the larder or the bench by hunger; the larder's last
//! meal goes to the first in save order and the second chooses elsewhere;
//! a `hungry` band's `choose` breaks a worker's work. Hauling (§2.4): a
//! hauler stocks the yard with logs, a cell each; `Never` on `haul` leaves
//! them; a hunger break mid-walk drops the log at its feet. Food that
//! spoils (§2.5): bread fresh, stale and bad gives three outcomes.
//! Construction (§2.6): a hauler hauls two logs to a wall's blueprint and
//! builds it, and a walker sent through its cell walks round the wall. A
//! storyteller (§2.7): 60 world days replay their log from the seed across
//! a save at day 30. Population rows (§2.8): a hamlet's colonists leave
//! with the green as rows and come back with their state. Abstract mode
//! (§2.9): a night skip sleeps two colonists on the cots. Near and far
//! tiers (§2.11): a villager far from the view walks bodiless, and its body
//! returns at the edge. 8.12's isometric view, from the cellar's data: a
//! lodger draws before a wall behind it and after it in front; a wall in
//! front of it draws its cut tile, and a pillar without one fades; a
//! lamp's cue to the listener's screen right pans right. 8.13's floors,
//! from the tenement's data: a tenant whose bed is upstairs walks to the
//! stairs, climbs them and walks on to its bed, counted in the parlour's
//! space downstairs and then in the attic's alone; a save mid-climb loads
//! and finishes the climb. Sexton's grey-box kit: a colonist at the keys
//! eats at the larder by `use_advert` as a mind's use does, until its
//! place is released; a sleeper's hunger is one `BandCrossed`, its time
//! and lines the same ticked or skipped, read once by a cursor. Its step
//! 11, the law's kit: a colony's second run, with nothing of the first;
//! and 52 hours slept in one call, through each of the watch's firings,
//! under the colony's own rule for them.

use glam::Vec2;
use tungsten_core::physics::Position;
use tungsten_core::{
    CameraController, CameraRig, DataRef, Entity, EventCursor, EventQueue, FixedRig, Plugin,
    Schedule, TilemapRegistry, World, system,
};
use tungsten_render::SpriteInstance;

use super::{
    DTS, Recipe, body_at, drawn_at, frames_for, point_of, recipe, register_sprite, spawn, tagged,
    teleport,
};
use crate::kit::sim::{
    BandCrossed, CrossedBand, Hauling, Priority, SimClock, SimState, SkipReason, Storyteller,
    explain_rate, set_priority, skip, start_storyteller,
};
use crate::kit::{
    ActionInput, Counters, EffectInstance, EffectRequest, Effects, GroundItem, Intent, Inventory,
    KitPlugins, Mind, Modifier, NavGoal, Navigator, Phase, Stats, Tags, TopDownMover, freshness,
    give, release_place, reservation_of, rethink, use_advert, use_item,
};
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

/// The source of each `eating` status `entity` holds, and the lines that
/// move its food as `explain_rate` lists them: each line's stat and
/// modifier.
fn eating(harness: &Harness, entity: Entity) -> (Vec<Option<Entity>>, Vec<(String, Modifier)>) {
    let world = harness.world();
    let statuses = world
        .get::<Effects>(entity)
        .map(|effects| {
            effects
                .instances()
                .filter(|instance| instance.effect().id() == Some("eating"))
                .map(EffectInstance::source)
                .collect()
        })
        .unwrap_or_default();
    let lines = explain_rate(world, entity, "food")
        .map(|rate| {
            rate.inputs
                .iter()
                .flat_map(|input| &input.lines)
                .map(|line| (line.stat.clone(), line.modifier))
                .collect()
        })
        .unwrap_or_default();
    (statuses, lines)
}

/// Sexton's grey-box kit (SX16): a player's use by name runs its advert as
/// a mind's use does. A colonist whose mind is taken for `action_input`
/// eats at the larder by `use_advert`: a meal drawn, `eating` on it with
/// the larder its source and the line on its `food_rate` a minded
/// colonist's use of the same advert holds; `release_place` ends the
/// status and the line at once, the meal staying drawn.
#[test]
fn a_colonist_at_the_keys_eats_at_the_larder_as_a_mind_does() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let larder = spawn(&mut harness, "larder", [100.0, 40.0]);
        // The colonist a mind runs walks to its place and eats.
        let minded = colonist(&mut harness, [88.0, 96.0], 0.2);
        for _ in 0..(2.0 / dt).round() as u32 {
            harness.step(1);
            if has_tag(&harness, minded, "status.eating") {
                break;
            }
        }
        assert_eq!(meals(&harness, larder), 5.0, "dt {dt}: the mind's meal");
        let by_mind = eating(&harness, minded);
        assert_eq!(by_mind.0, [Some(larder)], "dt {dt}");
        assert_eq!(
            by_mind.1,
            [("food_rate".to_owned(), Modifier::Add(0.9))],
            "dt {dt}: eating's line"
        );
        // The colonist at the keys: no mind, its moves an action's.
        let keyed = colonist(&mut harness, [112.0, 56.0], 0.2);
        let world = harness.world_mut();
        world.remove_component::<Mind>(keyed);
        world.insert(
            keyed,
            ActionInput::new("move_left", "move_right").with_vertical("move_up", "move_down"),
        );
        assert_eq!(eating(&harness, keyed), (Vec::new(), Vec::new()));
        assert_eq!(
            use_advert(harness.world_mut(), larder, "eat", keyed),
            Ok(1),
            "dt {dt}: the larder's second place"
        );
        assert_eq!(meals(&harness, larder), 4.0, "dt {dt}: its meal drawn");
        assert_eq!(eating(&harness, keyed), by_mind, "dt {dt}: as the mind's");
        harness.step(frames_for(0.25, dt));
        assert!(has_tag(&harness, keyed, "status.eating"), "dt {dt}");
        assert_eq!(
            place(&harness, keyed),
            Some((larder, "eat".to_owned())),
            "dt {dt}: held with no focus"
        );
        let fed = sim_value(&harness, keyed, "food");
        assert!(fed > 0.2, "dt {dt}: food rises while it eats, {fed}");
        // The release ends the status and its line at once.
        assert!(release_place(harness.world_mut(), keyed), "dt {dt}");
        assert_eq!(eating(&harness, keyed), (Vec::new(), Vec::new()), "dt {dt}");
        assert!(!has_tag(&harness, keyed, "status.eating"), "dt {dt}");
        assert_eq!(meals(&harness, larder), 4.0, "dt {dt}: not put back");
        harness.step(1);
        assert_eq!(eating(&harness, keyed), (Vec::new(), Vec::new()), "dt {dt}");
    }
}

/// A recipe's reader of band crossings: the game's opt-in, and a system
/// after the pass whose cursor keeps each crossing it reads.
struct HearCrossings;

/// The crossings [`HearCrossings`]' cursor read, in the order it read them.
#[derive(Debug, Default)]
struct Heard(Vec<BandCrossed>);

impl Plugin for HearCrossings {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        world.register_event::<BandCrossed>();
        world.insert_resource(Heard::default());
        let mut cursor = EventCursor::<BandCrossed>::new();
        let hear = system("recipe_crossings", move |world: &mut World| {
            let read: Vec<BandCrossed> = cursor
                .read(world.resource::<EventQueue<BandCrossed>>())
                .cloned()
                .collect();
            world.resource_mut::<Heard>().0.extend(read);
        });
        schedule.add(tungsten_core::Stage::FixedUpdate, Phase::React.join(hear));
    }
}

/// Sexton's grey-box kit: a colonist asleep, its food falling at half its
/// rate, in two colonies from one seed, one ticked eight world hours and
/// one skipping them with nobody watched. Its hunger is the same
/// `BandCrossed` in both, its time, band and lines, and the reader's cursor
/// reads the skip's once over the frames after it, at one fixed step a
/// frame and at two.
#[test]
fn a_hunger_crossing_reads_once_alike_ticked_or_skipped() {
    for dt in DTS {
        let run = |skipped: bool| {
            let mut harness = recipe(GENRE, KitPlugins::set().with(HearCrossings), dt);
            let sleeper = colonist(&mut harness, [80.0, 120.0], 0.45);
            harness.step(1);
            EffectRequest::new(sleeper, DataRef::by_id("sleeping")).apply(harness.world_mut());
            let serial = harness
                .world()
                .get::<Effects>(sleeper)
                .unwrap()
                .instances()
                .find(|instance| instance.effect().id() == Some("sleeping"))
                .map(EffectInstance::serial)
                .unwrap();
            let start = sim_now(&harness);
            let food = sim_value(&harness, sleeper, "food");
            if skipped {
                skip(harness.world_mut(), start + 8 * HOUR, &[]).unwrap();
                assert!(
                    harness.world().resource::<Heard>().0.is_empty(),
                    "dt {dt}: a skip sends none itself"
                );
            }
            // To the same world time, and a few frames past it.
            while sim_now(&harness) < start + 8 * HOUR {
                harness.step(1);
            }
            harness.step(4);
            let heard = harness.world().resource::<Heard>().0.clone();
            (sleeper, serial, start, food, heard)
        };
        let (sleeper, serial, start, food, ticked) = run(false);
        let (.., skipped) = run(true);
        assert_eq!(ticked.len(), 1, "dt {dt}: {ticked:?}");
        assert_eq!(skipped, ticked, "dt {dt}: read once, the same crossing");
        let crossed = &ticked[0];
        assert_eq!(
            (
                crossed.holder,
                crossed.entered,
                crossed.delta,
                crossed.source
            ),
            (sleeper, true, None, None),
            "dt {dt}"
        );
        assert!(
            matches!(&crossed.band, CrossedBand::Stat { stat, index: 0 } if stat == "food"),
            "dt {dt}: {:?}",
            crossed.band
        );
        // Falling 0.03335 a world hour asleep, half its rate, from the
        // 0.45 less a frame awake it lay down at: 0.3 some four and a half
        // hours on, at its own world time whatever the frame's length.
        let after = (crossed.at - start) as f64 / HOUR as f64;
        let due = (food - 0.3) / 0.03335;
        assert!(
            (after - due).abs() < 0.01 && (4.4..4.5).contains(&after),
            "dt {dt}: {after} hours against {due}"
        );
        let lines: Vec<(&str, &str, Modifier)> = crossed
            .lines
            .iter()
            .map(|line| (line.stat.as_str(), line.source.as_str(), line.modifier))
            .collect();
        assert_eq!(
            lines,
            [(
                "food_rate",
                format!("effect#{serial}").as_str(),
                Modifier::Pct(-0.5)
            )],
            "dt {dt}: sleeping's line on its rate"
        );
    }
}

/// The yard's cells' centres: `[200, 0, 96, 64]` in 32 px squares.
const YARD_CELLS: [[f32; 2]; 6] = [
    [216.0, 16.0],
    [248.0, 16.0],
    [280.0, 16.0],
    [216.0, 48.0],
    [248.0, 48.0],
    [280.0, 48.0],
];

/// The logs lying: each one's point and whether it is stored, by point.
fn logs(harness: &Harness) -> Vec<(Vec2, bool)> {
    let mut lying: Vec<(Vec2, bool)> = harness
        .world()
        .query::<(Entity, &GroundItem)>()
        .map(|(entity, _)| {
            (
                point_of(harness, entity),
                has_tag(harness, entity, "hauling.stored"),
            )
        })
        .collect();
    lying.sort_by(|a, b| a.0.x.total_cmp(&b.0.x).then(a.0.y.total_cmp(&b.0.y)));
    lying
}

#[test]
fn a_hauler_stocks_the_yard() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "yard", [0.0, 0.0]);
        let piles = [[40.0, 140.0], [100.0, 160.0], [160.0, 140.0]]
            .map(|at| spawn(&mut harness, "log_pile", at));
        let hauler = spawn(&mut harness, "hauler", [100.0, 100.0]);
        let mut frames = 0;
        while logs(&harness).iter().filter(|(_, stored)| *stored).count() < 3 {
            harness.step(1);
            frames += 1;
            assert!(
                frames <= frames_for(30.0, dt),
                "dt {dt}: the yard stocked: {:?}",
                logs(&harness)
            );
        }
        let lying = logs(&harness);
        assert_eq!(lying.len(), 3, "dt {dt}: {lying:?}");
        for (at, _) in &lying {
            assert!(
                YARD_CELLS.contains(&[at.x, at.y]),
                "dt {dt}: {at} lies at a cell's centre"
            );
        }
        assert!(
            lying.windows(2).all(|pair| pair[0].0 != pair[1].0),
            "dt {dt}: a cell each"
        );
        assert!(piles.iter().all(|&pile| !harness.world().is_alive(pile)));
        assert!(!harness.world().has::<Hauling>(hauler), "dt {dt}");
    }
}

#[test]
fn never_leaves_the_logs() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "yard", [0.0, 0.0]);
        for at in [[40.0, 140.0], [100.0, 160.0]] {
            spawn(&mut harness, "log_pile", at);
        }
        let hauler = spawn(&mut harness, "hauler", [100.0, 100.0]);
        assert!(set_priority(
            harness.world_mut(),
            hauler,
            "haul",
            Priority::Never
        ));
        harness.step(frames_for(5.0, dt));
        assert_eq!(
            logs(&harness),
            [
                (Vec2::new(40.0, 140.0), false),
                (Vec2::new(100.0, 160.0), false)
            ],
            "dt {dt}: left where they lie"
        );
        assert_eq!(behaviour(&harness, hauler), None, "dt {dt}");
        // Its priority raised, the haul is its again.
        assert!(set_priority(
            harness.world_mut(),
            hauler,
            "haul",
            Priority::Top
        ));
        rethink(harness.world_mut(), hauler);
        let mut frames = 0;
        while !harness.world().has::<Hauling>(hauler) {
            harness.step(1);
            frames += 1;
            assert!(frames <= frames_for(3.0, dt), "dt {dt}: it hauls");
        }
    }
}

#[test]
fn a_hunger_break_drops_the_log_at_its_feet() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "yard", [0.0, 0.0]);
        spawn(&mut harness, "log_pile", [100.0, 140.0]);
        let hauler = spawn(&mut harness, "hauler", [100.0, 100.0]);
        // Under 0.3, its `hungry` band's `choose`, 1.5 world hours on: past
        // its pick-up, before its drop.
        let stats = harness.world_mut().get_mut::<Stats>(hauler).unwrap();
        stats.set_base("food", 0.4);
        stats.set_base("food_rate", -0.0667);
        let mut frames = 0;
        while !harness.world().has::<Hauling>(hauler) {
            harness.step(1);
            frames += 1;
            assert!(
                frames <= frames_for(2.0, dt),
                "dt {dt}: it picks the log up"
            );
        }
        let mut dropped = None;
        for _ in 0..frames_for(4.0, dt) {
            let at = body_at(&harness, hauler);
            harness.step(1);
            if !harness.world().has::<Hauling>(hauler) {
                dropped = Some(at);
                break;
            }
        }
        let at = dropped.unwrap_or_else(|| panic!("dt {dt}: the break drops it"));
        assert!(has_tag(&harness, hauler, "need.hungry"), "dt {dt}");
        assert_eq!(
            logs(&harness),
            [(at, false)],
            "dt {dt}: at its feet, short of the yard"
        );
        assert!(at.x < 200.0, "dt {dt}: {at}");
    }
}

/// `value` to two places.
fn hundredths(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Bread at three ages (§2.5), each eater's given at once and eaten later:
/// fresh, it restores 0.8 of its eater's food; 40 world hours on, stale
/// under its 0.5 stage, 0.3; 60 hours on, bad under 0.2, the lowest stage,
/// nothing, and its eater turns queasy.
#[test]
fn bread_is_fresh_stale_then_bad() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.step(1);
        // Haulers' needs hold still: food at 0.2, rate 0.
        let eaters = [0.0, 40.0, 80.0].map(|x| {
            let eater = spawn(&mut harness, "hauler", [x, 200.0]);
            let world = harness.world_mut();
            world.insert(eater, Inventory::new(1));
            let stats = world.get_mut::<Stats>(eater).unwrap();
            stats.set_base("food", 0.2);
            // The cap the bread's restore reads, its game's to set.
            stats.set_base("food_max", 1.0);
            assert_eq!(give(world, eater, "bread", 1), 1, "dt {dt}");
            eater
        });
        harness.step(1);
        let start = sim_now(&harness);
        let mut outcomes = Vec::new();
        for (eater, hours) in eaters.into_iter().zip([0, 40, 60]) {
            if hours > 0 {
                skip(harness.world_mut(), start + hours * HOUR, &[]).unwrap();
            }
            let bread = harness
                .world()
                .get::<Inventory>(eater)
                .unwrap()
                .cell(0)
                .unwrap()
                .clone();
            let fresh = freshness(harness.world(), &bread).unwrap();
            let before = sim_value(&harness, eater, "food");
            assert!(use_item(harness.world_mut(), eater, 0), "dt {dt}");
            // The use queues its effect; the step applies it.
            harness.step(1);
            let gained = sim_value(&harness, eater, "food") - before;
            outcomes.push((
                hundredths(f64::from(fresh)),
                hundredths(gained),
                has_tag(&harness, eater, "status.queasy"),
            ));
        }
        assert_eq!(
            outcomes,
            [(1.0, 0.8, false), (0.44, 0.3, false), (0.17, 0.0, true)],
            "dt {dt}"
        );
    }
}

/// What the yard's spawn gives its map's instance.
#[derive(Debug, Clone, Copy)]
struct InYard;

/// The yard map's tile at `(col, row)` of its `walls` layer.
fn wall_tile(harness: &Harness, col: u32, row: u32) -> Option<i32> {
    harness
        .world()
        .resource::<TilemapRegistry>()
        .get("yard")
        .unwrap()
        .tile_at(0, col, row)
}

#[test]
fn a_colonist_builds_a_hauled_wall() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("yard", Vec2::ZERO, &(InYard,))
            .unwrap();
        // The yard's cell (8, 4), 16 px a side.
        let plan = spawn(&mut harness, "wall_plan", [136.0, 72.0]);
        let piles = [[40.0, 120.0], [72.0, 136.0]].map(|at| spawn(&mut harness, "log_pile", at));
        let hauler = spawn(&mut harness, "hauler", [56.0, 72.0]);
        let mut frames = 0;
        while harness.world().is_alive(plan) {
            harness.step(1);
            frames += 1;
            assert!(
                frames <= frames_for(30.0, dt),
                "dt {dt}: built, the hauler at {} running {:?}",
                body_at(&harness, hauler),
                behaviour(&harness, hauler)
            );
        }
        assert_eq!(wall_tile(&harness, 8, 4), Some(0), "dt {dt}: a log wall");
        assert!(piles.iter().all(|&pile| !harness.world().is_alive(pile)));
        assert!(logs(&harness).is_empty(), "dt {dt}: both logs went into it");
        assert!(!harness.world().has::<Hauling>(hauler), "dt {dt}");
        // A walker sent through the wall's cell walks round it.
        let walker = harness.world_mut().spawn_with((
            Position(Vec2::new(96.0, 72.0)),
            TopDownMover::new(80.0),
            Navigator::new(NavGoal::point(Vec2::new(176.0, 72.0))),
            Intent::default(),
        ));
        let mut widest: f32 = 0.0;
        let mut arrived = false;
        for _ in 0..frames_for(10.0, dt) {
            harness.step(1);
            let at = body_at(&harness, walker);
            assert!(
                !((128.0..144.0).contains(&at.x) && (64.0..80.0).contains(&at.y)),
                "dt {dt}: {at} inside the wall"
            );
            widest = widest.max((at.y - 72.0).abs());
            arrived = harness.world().get::<Navigator>(walker).unwrap().arrived();
            if arrived {
                break;
            }
        }
        assert!(arrived, "dt {dt}: at {}", body_at(&harness, walker));
        assert!(widest >= 8.0, "dt {dt}: round it, {widest} px off its line");
    }
}

/// A spawn's context when a save restores it.
#[derive(Debug, Clone, Copy)]
struct Restored;

/// The storyteller's log: each firing's world hours since its start, and
/// its event.
fn story(harness: &Harness) -> Vec<(u64, String)> {
    let teller = harness.world().resource::<Storyteller>();
    teller
        .log()
        .map(|firing| {
            (
                (firing.at() - teller.start()) / HOUR,
                firing.event().to_owned(),
            )
        })
        .collect()
}

/// The game's own count of `name`.
fn game_count(harness: &Harness, name: &str) -> i64 {
    harness.world().resource::<Counters>().get(name)
}

/// World time to `until` by the game's skip, a step after each firing so
/// its cue plays.
fn skip_to(harness: &mut Harness, until: u64) {
    while sim_now(harness) < until {
        let done = crate::sim::skip(harness.world_mut(), until, &[]).unwrap();
        if done.reason == SkipReason::Story {
            harness.step(1);
        }
    }
}

/// §2.7's recipe: the colony's `steady` storyteller at wealth 50 runs 60
/// world days by skips, each trader's cue laying a log pile; a save at day
/// 30, loaded into a fresh colony, runs on to the same log and counts. A
/// world cue's spawns have no source, so the save keeps no pile.
#[test]
fn sixty_days_replay_from_the_seed() {
    use tungsten_core::save::{capture_world, restore_world};

    const DAY: u64 = 24 * HOUR;
    let counts = |harness: &Harness| {
        ["traders", "cold_snaps", "alarms"].map(|name| game_count(harness, name))
    };
    for dt in DTS {
        let mut kept = recipe(GENRE, KitPlugins::set(), dt);
        kept.step(1);
        kept.world_mut()
            .resource_mut::<Counters>()
            .set("wealth", 50);
        assert!(start_storyteller(kept.world_mut(), "steady", 2026));
        let start = kept.world().resource::<Storyteller>().start();
        skip_to(&mut kept, start + 30 * DAY);
        let saved = capture_world(kept.world()).unwrap();
        let at_save = (story(&kept), counts(&kept));
        skip_to(&mut kept, start + 60 * DAY);
        let whole = (story(&kept), counts(&kept));
        let mut loaded = recipe(GENRE, KitPlugins::set(), dt);
        restore_world(loaded.world_mut(), &saved, &(Restored,)).unwrap();
        assert_eq!((story(&loaded), counts(&loaded)), at_save, "dt {dt}");
        skip_to(&mut loaded, start + 60 * DAY);
        assert_eq!((story(&loaded), counts(&loaded)), whole, "dt {dt}");
        let fired = |id: &str| whole.0.iter().filter(|(_, event)| event == id).count();
        assert_eq!(
            (at_save.0.len(), whole.0.len()),
            (16, 33),
            "dt {dt}: {:?}",
            whole.0
        );
        assert_eq!(
            [fired("trader"), fired("cold_snap"), fired("alarm")],
            [18, 7, 8],
            "dt {dt}"
        );
        assert_eq!(whole.1, [18, 7, 8], "dt {dt}: each firing's cue played");
        assert_eq!(
            tagged(&kept, "log_pile").len(),
            18,
            "dt {dt}: a pile a trader"
        );
        // The first trader at day 1, its `after`.
        assert_eq!(whole.0[0], (24, "trader".to_owned()), "dt {dt}");
    }
}

/// Sexton's grey-box kit: the `watch` storyteller's events gate on the
/// clock and a space. Its checks come every three world hours from 06:00 of
/// day 0, each run live as world time reaches it: `night_alarm` from 21:00
/// to 04:00, across midnight; `second_morning` at day 1's 06:00 alone;
/// `hall_trade` from 08:00 to 19:00 once the mess hall, the space tagged
/// `space.mess`, is nine tenths built. The hall is given its `progress`
/// and `build_rate` at its spawn: 0.04 a world hour, read at the check's
/// time by its span, so the trade opens at day 1's 09:00. One gate at most
/// holds at a check, so the seed draws nothing.
#[test]
fn the_watch_storyteller_fires_by_hour_day_and_the_mess_halls_stat() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let hall = spawn(&mut harness, "mess_hall", [0.0, 0.0]);
        harness.world_mut().insert(
            hall,
            Stats::new()
                .with("progress", 0.0)
                .with_bounds("progress", 0.0, 1.0)
                .with("build_rate", 0.04)
                .with_bounds("build_rate", 0.0, 100.0),
        );
        harness.step(1);
        assert!(start_storyteller(harness.world_mut(), "watch", 7));
        let start = harness.world().resource::<Storyteller>().start();
        assert_eq!(start / HOUR, 6, "dt {dt}: 06:00 of day 0");
        // Fifty-two world hours, a game second each: to day 2's 10:00.
        while sim_now(&harness) < start + 52 * HOUR {
            harness.step(1);
        }
        let fired = story(&harness);
        let expected: Vec<(u64, String)> = [
            (15, "night_alarm"),
            (18, "night_alarm"),
            (21, "night_alarm"),
            (24, "second_morning"),
            (27, "hall_trade"),
            (30, "hall_trade"),
            (33, "hall_trade"),
            (36, "hall_trade"),
            (39, "night_alarm"),
            (42, "night_alarm"),
            (45, "night_alarm"),
            (51, "hall_trade"),
        ]
        .map(|(hours, event)| (hours, event.to_owned()))
        .into();
        assert_eq!(fired, expected, "dt {dt}");
        // Day 0's daytime checks fired nothing: the hall was unbuilt, and
        // day 2's 06:00 is no second morning.
        assert_eq!(
            ["alarms", "cold_snaps", "traders"].map(|name| game_count(&harness, name)),
            [6, 1, 5],
            "dt {dt}: each firing's cue played"
        );
        assert_eq!(tagged(&harness, "log_pile").len(), 5, "dt {dt}");
        assert!(
            has_tag(&harness, hall, "construction.built"),
            "dt {dt}: the hall's own band, crossed at day 1's 07:00"
        );
        assert_eq!(sim_value(&harness, hall, "progress"), 1.0, "dt {dt}");
    }
}

/// Sexton's spiral: a check reads its conditions at its own time
/// ([`Condition::holds_at`](crate::kit::Condition::holds_at)), so the
/// `watch` storyteller fires through a slept span what it fires through a
/// ticked one. Two colonies with the mess hall building: one ticks the 52
/// world hours, one sleeps them by the game's skip, which goes on from each
/// firing after a step that plays its cue. The two logs are equal, event
/// for event and time for time, with each cue played once.
#[test]
fn the_watch_storyteller_fires_through_a_slept_span_as_ticked() {
    for dt in DTS {
        let colony = || {
            let mut harness = recipe(GENRE, KitPlugins::set(), dt);
            let hall = spawn(&mut harness, "mess_hall", [0.0, 0.0]);
            harness.world_mut().insert(
                hall,
                Stats::new()
                    .with("progress", 0.0)
                    .with_bounds("progress", 0.0, 1.0)
                    .with("build_rate", 0.04)
                    .with_bounds("build_rate", 0.0, 100.0),
            );
            harness.step(1);
            assert!(start_storyteller(harness.world_mut(), "watch", 7));
            harness
        };
        let counts = |harness: &Harness| {
            ["alarms", "cold_snaps", "traders"].map(|name| game_count(harness, name))
        };
        let mut ticked = colony();
        let start = ticked.world().resource::<Storyteller>().start();
        while sim_now(&ticked) < start + 52 * HOUR {
            ticked.step(1);
        }
        let mut slept = colony();
        skip_to(&mut slept, start + 52 * HOUR);
        assert_eq!(story(&ticked).len(), 12, "dt {dt}: {:?}", story(&ticked));
        let times = |harness: &Harness| -> Vec<(u64, String)> {
            let teller = harness.world().resource::<Storyteller>();
            teller
                .log()
                .map(|firing| (firing.at(), firing.event().to_owned()))
                .collect()
        };
        assert_eq!(times(&slept), times(&ticked), "dt {dt}");
        // The night's alarms, the second morning and the hall's trade, each
        // in the slept span: none of them read the hour the sleep began.
        for event in ["night_alarm", "second_morning", "hall_trade"] {
            assert!(
                story(&slept).iter().any(|(_, fired)| fired == event),
                "dt {dt}: no `{event}` slept through"
            );
        }
        assert_eq!(counts(&slept), [6, 1, 5], "dt {dt}: a cue a firing");
        assert_eq!(counts(&slept), counts(&ticked), "dt {dt}");
        assert_eq!(
            slept.world().resource::<Storyteller>().checks(),
            ticked.world().resource::<Storyteller>().checks(),
            "dt {dt}"
        );
    }
}

/// What a room's spawn gives its entities in the hamlet's recipe.
#[derive(Debug, Clone, Copy)]
struct InRoom;

/// Sexton's grey-box kit: a tile status waits with its room. The yard's
/// `blight`, a status with no duration that a game's Rust lays on three
/// cells at 1, 2 and 3, leaves the loaded cells when a walk to the lane
/// unloads the yard, `kept` giving there what `iter` gave; a second in the
/// lane on, the way back puts the same three on the same cells.
#[test]
fn the_yards_blight_waits_out_a_walk_down_the_lane() {
    use crate::areas::{AreasPlugin, changing, start, travel};
    use crate::kit::{TileCell, TileStatuses, apply_tile_status};

    let settle = |harness: &mut Harness| {
        for _ in 0..60 {
            harness.step(1);
            if !changing(harness.world()) {
                return;
            }
        }
        panic!("the change never ended");
    };
    // Each status's column, row, effect and intensity: the loaded cells',
    // or those kept for `away`.
    let rows = |harness: &Harness, away: Option<&str>| {
        let statuses = harness.world().resource::<TileStatuses>();
        let views: Vec<_> = match away {
            Some(area) => statuses.kept(area).collect(),
            None => statuses.iter().collect(),
        };
        views
            .into_iter()
            .map(|view| {
                assert_eq!((view.cell.map, view.cell.origin), ("yard", Vec2::ZERO));
                (
                    view.cell.col,
                    view.cell.row,
                    view.status.map(str::to_owned),
                    view.intensity,
                )
            })
            .collect::<Vec<_>>()
    };
    for dt in DTS {
        let areas = AreasPlugin::new((InRoom,)).fade(0.0, 0.0, [0.0, 0.0, 0.0, 1.0]);
        let mut harness = recipe(GENRE, KitPlugins::set().with(areas), dt);
        harness.step(1);
        start(harness.world_mut(), "yard").unwrap();
        for (col, amount) in [(5, 1.0), (6, 2.0), (7, 3.0)] {
            let cell = TileCell {
                map: "yard",
                origin: Vec2::ZERO,
                layer: 0,
                col,
                row: 4,
            };
            assert!(
                apply_tile_status(harness.world_mut(), cell, "blight", amount),
                "dt {dt}"
            );
        }
        harness.step(frames_for(1.0, dt));
        let blighted = rows(&harness, None);
        let blight = Some("blight".to_owned());
        assert_eq!(
            blighted,
            [
                (5, 4, blight.clone(), Some(1.0)),
                (6, 4, blight.clone(), Some(2.0)),
                (7, 4, blight, Some(3.0))
            ],
            "dt {dt}"
        );
        let walker = harness
            .world_mut()
            .spawn_with((tungsten_core::Transform::from_position(Vec2::new(
                56.0, 120.0,
            )),));
        travel(harness.world_mut(), walker, "lane.post").unwrap();
        settle(&mut harness);
        assert_eq!(rows(&harness, None), [], "dt {dt}: none on a loaded cell");
        assert_eq!(rows(&harness, Some("yard")), blighted, "dt {dt}: kept");
        harness.step(frames_for(1.0, dt));
        assert_eq!(
            rows(&harness, Some("yard")),
            blighted,
            "dt {dt}: a second in the lane"
        );
        travel(harness.world_mut(), walker, "yard.bench").unwrap();
        settle(&mut harness);
        harness.step(1);
        assert_eq!(rows(&harness, None), blighted, "dt {dt}: back on its cells");
        assert_eq!(rows(&harness, Some("yard")), [], "dt {dt}");
    }
}

/// Population rows (§2.8): the hamlet's six colonists made at the green's
/// first entry, at home at its cottages; a travel to the lane takes them
/// out into rows, the green's departure time kept; two world hours on, the
/// way back promotes the same six with their state, each one's food on the
/// span it left with.
#[test]
fn a_hamlet_demotes_and_promotes() {
    use crate::areas::{AreasPlugin, changing, start, travel};
    use crate::kit::sim::{Member, Population};

    let settle = |harness: &mut Harness| {
        for _ in 0..60 {
            harness.step(1);
            if !changing(harness.world()) {
                return;
            }
        }
        panic!("the change never ended");
    };
    let hamlet = |harness: &Harness| -> Vec<(String, Entity)> {
        let mut all: Vec<(String, Entity)> = harness
            .world()
            .query::<(Entity, &Member)>()
            .map(|(entity, member)| (member.key().to_owned(), entity))
            .collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    };
    let keys: Vec<String> = (0..6).map(|n| format!("green.0.{n}")).collect();
    for dt in DTS {
        let areas = AreasPlugin::new((InRoom,))
            .fade(0.0, 0.0, [0.0, 0.0, 0.0, 1.0])
            .slice_objects(4);
        let mut harness = recipe(GENRE, KitPlugins::set().with(areas), dt);
        harness.step(1);
        start(harness.world_mut(), "green").unwrap();
        let first = hamlet(&harness);
        let made: Vec<String> = first.iter().map(|(key, _)| key.clone()).collect();
        assert_eq!(made, keys, "dt {dt}");
        for &(_, colonist) in &first {
            assert_eq!(
                drawn_at(&harness, colonist),
                Vec2::new(48.0, 48.0),
                "dt {dt}: the cottages"
            );
        }
        harness.step(frames_for(1.0, dt));
        let before: Vec<SimState> = first
            .iter()
            .map(|&(_, colonist)| harness.world().get::<SimState>(colonist).unwrap().clone())
            .collect();
        let walker = harness
            .world_mut()
            .spawn_with((tungsten_core::Transform::from_position(Vec2::new(
                176.0, 48.0,
            )),));
        travel(harness.world_mut(), walker, "lane.gate").unwrap();
        settle(&mut harness);
        assert!(hamlet(&harness).is_empty(), "dt {dt}: out with the green");
        let table = harness.world().resource::<Population>();
        assert_eq!(table.keys().collect::<Vec<_>>(), keys, "dt {dt}");
        let left = table.departed("green").expect("the green's departure");
        assert!(left > 6 * HOUR && left <= sim_now(&harness), "dt {dt}");
        harness.step(frames_for(2.0, dt));
        travel(harness.world_mut(), walker, "green.gate").unwrap();
        settle(&mut harness);
        let back = hamlet(&harness);
        let returned: Vec<String> = back.iter().map(|(key, _)| key.clone()).collect();
        assert_eq!(returned, keys, "dt {dt}: the same six");
        assert!(harness.world().resource::<Population>().is_empty());
        let now = sim_now(&harness);
        assert!(now >= left + 2 * HOUR, "dt {dt}");
        for ((key, colonist), was) in back.iter().zip(&before) {
            let state = harness.world().get::<SimState>(*colonist).unwrap();
            assert_eq!(state.seed(), was.seed(), "dt {dt}: {key}'s seed");
            let food = state.value("food", now).unwrap();
            let on_span = was.value("food", now).unwrap();
            assert!(
                (food - on_span).abs() < 1e-9,
                "dt {dt}: {key}: {food} beside {on_span}"
            );
            assert!(
                food < 0.8 - 0.0667 * 3.0,
                "dt {dt}: {key}'s food fell: {food}"
            );
        }
    }
}

#[test]
fn a_night_skip_sleeps_the_colony() {
    // Abstract mode (§2.9): two colonists spawned at 22:00 choose the cots
    // at 22:05, the first grid time after, sleep to 06:00, their block's
    // end, and stand at the cots' spots in the morning: rested, food fallen
    // at half its rate asleep, their statuses ended.
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.step(1);
        let night = 22 * HOUR;
        skip(harness.world_mut(), night, &[]).unwrap();
        let cots = [
            spawn(&mut harness, "cot", [60.0, 40.0]),
            spawn(&mut harness, "cot", [120.0, 40.0]),
        ];
        let colonists = [
            colonist(&mut harness, [80.0, 120.0], 0.9),
            colonist(&mut harness, [100.0, 120.0], 0.9),
        ];
        let morning = 30 * HOUR;
        let done = skip(harness.world_mut(), morning, &[]).unwrap();
        assert_eq!(
            (done.reached, done.reason),
            (morning, SkipReason::Until),
            "dt {dt}"
        );
        let spots: Vec<Vec2> = cots
            .iter()
            .map(|&cot| point_of(&harness, cot) + Vec2::new(0.0, 12.0))
            .collect();
        let mut stood: Vec<Vec2> = colonists
            .iter()
            .map(|&colonist| body_at(&harness, colonist))
            .collect();
        stood.sort_by(|a, b| a.x.total_cmp(&b.x));
        assert_eq!(stood, spots, "dt {dt}: each at a cot's spot");
        let food = 0.9 - 0.0667 * 5.0 / 60.0 - 0.0667 * 0.5 * 475.0 / 60.0;
        for colonist in colonists {
            let fed = sim_value(&harness, colonist, "food");
            assert!(
                (fed - food).abs() < 1e-4,
                "dt {dt}: food {fed} against {food}"
            );
            let rest = sim_value(&harness, colonist, "rest");
            assert!((rest - 1.0).abs() < 1e-9, "dt {dt}: rest {rest}");
            assert!(!has_tag(&harness, colonist, "status.sleeping"), "dt {dt}");
            assert_eq!(place(&harness, colonist), None, "dt {dt}: released");
        }
    }
}

/// Near and far tiers (§2.11): with the AI's level of detail on, a villager
/// 400 px past the view's right edge loses its body, walks bodiless toward
/// its goal in the view, and takes its body back where it stands once
/// within near's 160 px of the edge.
#[test]
fn a_far_villager_walks_bodiless() {
    use crate::kit::AiDetail;
    use tungsten_core::physics::RigidBody;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().insert_resource(AiDetail::new());
        let villager = spawn(&mut harness, "villager", [1680.0, 300.0]);
        let bodied = |harness: &Harness| harness.world().has::<RigidBody>(villager);
        harness.step(1);
        assert!(!bodied(&harness), "dt {dt}: far, bodiless");
        let mut last = body_at(&harness, villager);
        let mut back = None;
        for _ in 0..frames_for(4.0, dt) {
            harness.step(1);
            let now = body_at(&harness, villager);
            if bodied(&harness) {
                back = Some(now);
                break;
            }
            assert!(now.x < last.x, "dt {dt}: it walks, {now} after {last}");
            last = now;
        }
        let back = back.unwrap_or_else(|| panic!("dt {dt}: its body never came back"));
        let frame = 120.0 * dt;
        assert!(
            back.x <= 1440.0 && back.x > 1440.0 - 3.0 * frame,
            "dt {dt}: at the edge, {back}"
        );
        assert!(
            back.distance(last) <= frame + 1e-3,
            "dt {dt}: where it stood, {back} after {last}"
        );
        harness.step(1);
        assert!(bodied(&harness), "dt {dt}: near, it walks on bodied");
        assert!(body_at(&harness, villager).x < back.x, "dt {dt}");
    }
}

// Redo 8.12: the isometric view in the cellar. The cellar is an 8 x 6 room
// of 32 px cells that says `isometric`: a ground layer, and a `walls` layer
// standing at z 0 with a wall over cells (1, 3) to (3, 3), whose tile has a
// `cut`, and a pillar on (6, 3), whose tile has none. A cell (col, row)'s
// far corner draws at view (32 (col − row), 16 (col + row + 2)), and a
// standing tile on it sorts at its centre's view height, 16 (col + row + 1).
// The lodger sorts at its point's view height from the walls' z of 0 and
// carries a view focus, 48 x 64 with a fade of 0.35.

/// What the cellar's spawn gives its map's instance.
#[derive(Debug, Clone, Copy)]
struct InCellar;

/// A harness at `dt` with the cellar spawned at the ground's origin, which
/// makes the view isometric; its tiles and the lodger sized as they draw,
/// and the view shown from its top-left at view (−320, −64), so the whole
/// room draws.
fn cellar(dt: f32) -> Recipe {
    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    harness
        .world_mut()
        .spawn_room("cellar", Vec2::ZERO, &(InCellar,))
        .unwrap();
    for (id, width, height) in [
        ("cellar_floor", 64, 32),
        ("cellar_wall", 64, 64),
        ("cellar_wall_low", 64, 40),
        ("cellar_pillar", 64, 64),
        ("lodger", 16, 32),
    ] {
        register_sprite(&mut harness, id, width, height);
    }
    harness.world_mut().resource_mut::<CameraController>().rig =
        CameraRig::fixed(FixedRig::Corner(Vec2::new(-320.0, -64.0)));
    harness
}

/// The last frame's sprite quads, in the order they draw.
fn drawn_quads(harness: &Harness) -> Vec<SpriteInstance> {
    harness
        .draw()
        .expect("a completed frame")
        .sprites
        .iter()
        .flat_map(|batch| batch.instances.iter().copied())
        .collect()
}

/// The standing tile drawn on the cellar's cell (`col`, `row`) in `quads`:
/// its place in the draw order, its height and its alpha. It stands on the
/// cell's far corner as drawn, taller than the floor drawn there.
fn standing_tile(quads: &[SpriteInstance], col: u32, row: u32) -> (usize, f32, u8) {
    let (x, y) = (col as f32, row as f32);
    let corner = [32.0 * (x - y), 16.0 * (x + y + 2.0)];
    let (place, quad) = quads
        .iter()
        .enumerate()
        .find(|(_, quad)| {
            let [width, height] = quad.size;
            height > 32.0 && [quad.position[0] + width / 2.0, quad.position[1] + height] == corner
        })
        .unwrap_or_else(|| panic!("no standing tile drawn on ({col}, {row})"));
    (place, quad.size[1], quad.color[3])
}

/// The lodger's place in `quads`' draw order: the one 16 x 32 quad.
fn lodger_place(quads: &[SpriteInstance]) -> usize {
    quads
        .iter()
        .position(|quad| quad.size == [16.0, 32.0])
        .expect("the lodger drawn")
}

/// A lodger behind a wall draws before it, and in front after it, read
/// from the frame's draw as `DepthSort`'s own recipe reads it: the wall on
/// cell (2, 3) sorts at 96; the lodger at the centre of cell (2, 2) behind
/// it sorts at 80, and at the centre of cell (2, 4) in front at 112.
#[test]
fn isometric_a_lodger_behind_a_wall_draws_before_it_and_in_front_after_it() {
    use tungsten_core::Sprite;

    for dt in DTS {
        let mut harness = cellar(dt);
        let lodger = spawn(&mut harness, "lodger", [80.0, 80.0]);
        let z = |harness: &Harness| harness.world().get::<Sprite>(lodger).unwrap().z_order;
        harness.step(1);
        let quads = drawn_quads(&harness);
        let (wall, _, _) = standing_tile(&quads, 2, 3);
        assert_eq!(z(&harness), 80, "dt {dt}");
        assert!(lodger_place(&quads) < wall, "dt {dt}: behind, before it");
        teleport(&mut harness, lodger, Vec2::new(80.0, 144.0));
        harness.step(1);
        let quads = drawn_quads(&harness);
        let (wall, _, _) = standing_tile(&quads, 2, 3);
        assert_eq!(z(&harness), 112, "dt {dt}");
        assert!(lodger_place(&quads) > wall, "dt {dt}: in front, after it");
    }
}

/// A standing tile in front of the lodger gives way: behind the wall on
/// cell (2, 3), the wall's `cut` tile draws in its place, 40 high on the
/// same corner and whole; behind the pillar on cell (6, 3), whose tile has
/// no cut, the pillar draws at its alpha times the lodger's fade, 89 of
/// 255; in front of both, each draws whole. The draw alone gives way: the
/// map's cells stay as they are.
#[test]
fn isometric_a_wall_in_front_of_the_lodger_draws_its_cut_or_fades() {
    // Each tile's height and alpha: the wall's on (2, 3), the pillar's.
    let seen = |harness: &Harness| {
        let quads = drawn_quads(harness);
        [(2, 3), (6, 3)].map(|(col, row)| {
            let (_, height, alpha) = standing_tile(&quads, col, row);
            (height, alpha)
        })
    };
    for dt in DTS {
        let mut harness = cellar(dt);
        let lodger = spawn(&mut harness, "lodger", [80.0, 80.0]);
        harness.step(1);
        assert_eq!(
            seen(&harness),
            [(40.0, 255), (64.0, 255)],
            "dt {dt}: behind the wall"
        );
        teleport(&mut harness, lodger, Vec2::new(208.0, 80.0));
        harness.step(1);
        assert_eq!(
            seen(&harness),
            [(64.0, 255), (64.0, 89)],
            "dt {dt}: behind the pillar"
        );
        teleport(&mut harness, lodger, Vec2::new(80.0, 144.0));
        harness.step(1);
        assert_eq!(
            seen(&harness),
            [(64.0, 255), (64.0, 255)],
            "dt {dt}: in front of both"
        );
        let map = harness
            .world()
            .resource::<TilemapRegistry>()
            .get("cellar")
            .unwrap();
        assert_eq!(
            (map.tile_at(1, 2, 3), map.tile_at(1, 6, 3)),
            (Some(1), Some(3)),
            "dt {dt}: the wall and the pillar, unchanged"
        );
    }
}

/// A game's event that lights a lamp, which its cue hears.
struct Lit(Entity);

#[allow(clippy::unnecessary_wraps)]
fn lit(event: &Lit) -> Option<crate::kit::CueEvent> {
    Some(crate::kit::CueEvent::of(event.0))
}

/// A cue pans by where it draws: the listener follows the lodger, panning
/// over 192 px; lit, a lamp 48 px right of it and 48 up the ground's y,
/// which draws 96 px to its right on the screen, hisses at pan 0.5, and
/// one 48 right and 48 down, which draws straight below it, hisses
/// centred. The plain view would pan both at 0.25.
#[test]
fn isometric_a_cue_to_the_listeners_screen_right_pans_right() {
    use crate::kit::{CueAction, CueListener, Cues, CuesOnEvent};
    use tungsten_core::{AudioCommand, EventQueue, SoundData, SoundRegistry};

    for dt in DTS {
        let plugins = KitPlugins::set().with(CuesOnEvent::<Lit>::new("lit", lit));
        let mut harness = recipe(GENRE, plugins, dt);
        let world = harness.world_mut();
        world
            .spawn_room("cellar", Vec2::ZERO, &(InCellar,))
            .unwrap();
        let hiss = SoundData {
            samples: vec![0.0; 4],
            sample_rate: 44_100,
            channels: 1,
        };
        world
            .resource_mut::<SoundRegistry>()
            .register("hiss".to_owned(), hiss, 1.0, false);
        let lodger = spawn(&mut harness, "lodger", [96.0, 96.0]);
        harness.world_mut().insert_resource(
            CueListener::new(100.0, 400.0)
                .with_pan(192.0)
                .following(lodger),
        );
        let lamps = [[144.0, 48.0], [144.0, 144.0]].map(|at| {
            let lamp = spawn(&mut harness, "lamp", at);
            let hisses = Cues::new().on("lit", [CueAction::sound("hiss")]);
            harness.world_mut().insert(lamp, hisses);
            lamp
        });
        harness.step(1);
        for lamp in lamps {
            harness
                .world_mut()
                .resource_mut::<EventQueue<Lit>>()
                .send(Lit(lamp));
        }
        harness.step(1);
        let pans: Vec<f32> = harness
            .audio()
            .iter()
            .filter_map(|command| match command {
                AudioCommand::Play { pan, .. } => Some(pan.get()),
                _ => None,
            })
            .collect();
        assert_eq!(pans, [0.5, 0.0], "dt {dt}");
    }
}

// 8.13's floors, from the tenement's data.

/// What the tenement's spawn gives its entities.
#[derive(Debug, Clone, Copy)]
struct InTenement;

/// A harness at `dt` with the tenement spawned at the origin and stepped
/// once: its tenant at the door, sent by its prefab to its bed on floor 1,
/// and its parlour's space on floor 0 and its attic's on floor 1.
fn tenement(dt: f32) -> (Recipe, Entity, Entity, Entity) {
    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    let room = harness
        .world_mut()
        .spawn_room("tenement", Vec2::ZERO, &(InTenement,))
        .unwrap();
    let object = |id: &str| room.object(id).unwrap();
    let (tenant, parlour, attic) = (object("tenant"), object("parlour"), object("attic"));
    harness.step(1);
    (harness, tenant, parlour, attic)
}

/// The spaces `tenant` left and entered in `harness`'s last frame, in
/// order.
fn moves(harness: &Harness, tenant: Entity) -> Vec<(&'static str, Entity)> {
    use crate::kit::sim::{SpaceEntered, SpaceExited};
    let left = (harness.events::<SpaceExited>())
        .filter(|moved| moved.entity == tenant)
        .map(|moved| ("left", moved.space));
    let entered = (harness.events::<SpaceEntered>())
        .filter(|moved| moved.entity == tenant)
        .map(|moved| ("entered", moved.space));
    left.chain(entered).collect()
}

fn arrived(harness: &Harness, entity: Entity) -> bool {
    (harness.world().get::<Navigator>(entity)).is_some_and(Navigator::arrived)
}

/// Steps `harness` until `entity`'s navigator arrives, within `seconds`,
/// handing `each` every frame: the frames it held a climb.
fn until_arrived(
    harness: &mut Harness,
    entity: Entity,
    seconds: f32,
    dt: f32,
    mut each: impl FnMut(&Harness),
) -> u32 {
    let (mut frames, mut held) = (0, 0);
    while !arrived(harness, entity) {
        assert!(
            frames < frames_for(seconds, dt),
            "dt {dt}: arrives within {seconds} s"
        );
        harness.step(1);
        frames += 1;
        held += u32::from(harness.world().has::<tungsten_core::Climb>(entity));
        each(harness);
    }
    held
}

/// The tenant's bed is upstairs: from the door it walks to the stairs,
/// the parlour's member, climbs them in half a second, held still, and
/// walks on to its bed on floor 1, leaving the parlour's space for the
/// attic's over it, which alone holds it there.
#[test]
fn tenement_a_tenant_whose_bed_is_upstairs_walks_up_and_is_counted_there_alone() {
    use crate::kit::sim::space_of;
    use tungsten_core::floor_of;

    let bed = Vec2::new(48.0, 32.0);
    for dt in DTS {
        let (mut harness, tenant, parlour, attic) = tenement(dt);
        harness.step(frames_for(0.5, dt));
        assert_eq!(floor_of(harness.world(), tenant), 0, "dt {dt}");
        assert_eq!(space_of(harness.world(), tenant), Some(parlour), "dt {dt}");
        let mut moved = Vec::new();
        let held = until_arrived(&mut harness, tenant, 10.0, dt, |harness| {
            moved.extend(moves(harness, tenant));
        });
        assert!(
            (held as f32 * dt - 0.5).abs() <= dt + 1e-4,
            "dt {dt}: held {held} frames on the stairs"
        );
        assert_eq!(floor_of(harness.world(), tenant), 1, "dt {dt}");
        assert!(
            body_at(&harness, tenant).distance(bed) <= 4.0,
            "dt {dt}: at {}",
            body_at(&harness, tenant)
        );
        for _ in 0..frames_for(0.5, dt) {
            harness.step(1);
            moved.extend(moves(&harness, tenant));
        }
        assert_eq!(space_of(harness.world(), tenant), Some(attic), "dt {dt}");
        assert_eq!(
            moved,
            [("left", parlour), ("entered", attic)],
            "dt {dt}: once, at the climb"
        );
    }
}

/// A save a quarter second into the tenant's half-second climb loads with
/// it standing on the stairs, its climb's time left; it finishes the climb
/// onto floor 1 and walks on to its bed, as the run it was saved from does.
#[test]
fn tenement_a_save_mid_climb_loads_and_finishes_the_climb() {
    use tungsten_core::save::{capture_world, restore_world};
    use tungsten_core::{Climb, floor_of};

    let bed = Vec2::new(48.0, 32.0);
    for dt in DTS {
        let (mut kept, tenant, ..) = tenement(dt);
        let mut frames = 0;
        while !kept.world().has::<Climb>(tenant) {
            assert!(frames < frames_for(10.0, dt), "dt {dt}: climbs within 10 s");
            kept.step(1);
            frames += 1;
        }
        kept.step(frames_for(0.25, dt));
        let left = kept.world().get::<Climb>(tenant).map(|climb| climb.left);
        let at = body_at(&kept, tenant);
        let saved = capture_world(kept.world()).unwrap();

        let (mut loaded, again, ..) = tenement(dt);
        restore_world(loaded.world_mut(), &saved, &(Restored,)).unwrap();
        let climb = loaded.world().get::<Climb>(again).map(|climb| climb.left);
        assert!(
            climb.is_some() && climb == left,
            "dt {dt}: {climb:?}, saved {left:?}"
        );
        assert_eq!(body_at(&loaded, again), at, "dt {dt}");
        assert_eq!(floor_of(loaded.world(), again), 0, "dt {dt}");
        let held = until_arrived(&mut loaded, again, 10.0, dt, |_| {});
        assert!(
            (held as f32 * dt - 0.25).abs() <= dt + 1e-4,
            "dt {dt}: held {held} frames more"
        );
        assert_eq!(floor_of(loaded.world(), again), 1, "dt {dt}");
        assert!(
            body_at(&loaded, again).distance(bed) <= 4.0,
            "dt {dt}: at {}",
            body_at(&loaded, again)
        );
        until_arrived(&mut kept, tenant, 10.0, dt, |_| {});
        assert_eq!(
            body_at(&loaded, again),
            body_at(&kept, tenant),
            "dt {dt}: as the kept run"
        );
    }
}

/// Sexton's step 11, a game's rule for a firing: the watch's second
/// morning halves the mess hall's builders and each night alarm is counted,
/// at the firing's own hour. A colony that ticks the 52 world hours and one
/// that sleeps them in one call of the kit's skip, which runs through every
/// firing to its end, log the same firings and come to the same hall, the
/// hours after the morning run under what the rule changed.
#[test]
fn a_slept_span_runs_through_the_watchs_firings_under_its_rule() {
    use crate::kit::sim::{Firing, changed, on_firing};

    /// Each firing the rule heard, with the hour the clock read.
    #[derive(Debug, Default)]
    struct Heard(Vec<(String, u64, u64)>);

    fn rule(world: &mut tungsten_core::World, firing: &Firing) -> bool {
        let now = world.resource::<SimClock>().now();
        world
            .resource_mut::<Heard>()
            .0
            .push((firing.event().to_owned(), firing.at(), now));
        if firing.event() == "second_morning" {
            let hall = world
                .query::<(Entity, &Stats)>()
                .find(|(_, stats)| stats.get("build_rate").is_some())
                .map(|(entity, _)| entity)
                .expect("the hall");
            world
                .get_mut::<Stats>(hall)
                .unwrap()
                .set_base("build_rate", 0.005);
            changed(world, hall);
        }
        true
    }

    for dt in DTS {
        let colony = || {
            let mut harness = recipe(GENRE, KitPlugins::set(), dt);
            let hall = spawn(&mut harness, "mess_hall", [0.0, 0.0]);
            harness.world_mut().insert(
                hall,
                Stats::new()
                    .with("progress", 0.0)
                    .with_bounds("progress", 0.0, 1.0)
                    .with("build_rate", 0.02)
                    .with_bounds("build_rate", 0.0, 100.0),
            );
            harness.world_mut().insert_resource(Heard::default());
            on_firing(harness.world_mut(), "colony", rule);
            harness.step(1);
            assert!(start_storyteller(harness.world_mut(), "watch", 7));
            (harness, hall)
        };
        let (mut ticked, ticked_hall) = colony();
        let start = ticked.world().resource::<Storyteller>().start();
        let until = start + 52 * HOUR;
        while sim_now(&ticked) < until {
            ticked.step(1);
        }
        let (mut slept, slept_hall) = colony();
        let done = skip(slept.world_mut(), until, &[]).unwrap();
        assert_eq!(
            (done.reached, done.reason),
            (until, SkipReason::Until),
            "dt {dt}: one call"
        );
        let heard = |harness: &Harness| harness.world().resource::<Heard>().0.clone();
        assert_eq!(heard(&slept), heard(&ticked), "dt {dt}");
        assert!(
            heard(&slept).iter().all(|(_, at, now)| at == now),
            "dt {dt}"
        );
        assert!(
            heard(&slept)
                .iter()
                .any(|(event, ..)| event == "second_morning"),
            "dt {dt}"
        );
        // 24 hours at 0.02, then 28 at 0.005: 0.62, where 52 at 0.02 are 1.
        for (harness, hall) in [(&ticked, ticked_hall), (&slept, slept_hall)] {
            let built = sim_value(harness, hall, "progress");
            assert!((built - 0.62).abs() < 0.01, "dt {dt}: {built}");
        }
    }
}

/// Sexton's step 11, a run's clock: a colony's second run begins at its
/// calendar's start with no storyteller and no outdoors of the first's, and
/// no world time passes between the two.
#[test]
fn a_colonys_second_run_begins_with_nothing_of_the_first() {
    use crate::kit::sim::{begin_run, end_run};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        begin_run(harness.world_mut(), Some(7));
        harness.step(1);
        let first = sim_now(&harness);
        assert!(start_storyteller(harness.world_mut(), "watch", 7));
        skip_to(&mut harness, first + 30 * HOUR);
        assert!(!story(&harness).is_empty(), "dt {dt}");
        end_run(harness.world_mut());
        harness.step(60);
        assert!(
            !harness.world().has_resource::<SimClock>()
                && !harness.world().has_resource::<Storyteller>(),
            "dt {dt}: between runs"
        );
        begin_run(harness.world_mut(), Some(7));
        harness.step(1);
        assert_eq!(sim_now(&harness), first, "dt {dt}: from its start");
        assert!(start_storyteller(harness.world_mut(), "watch", 7));
        assert!(story(&harness).is_empty(), "dt {dt}: a log of its own");
    }
}
