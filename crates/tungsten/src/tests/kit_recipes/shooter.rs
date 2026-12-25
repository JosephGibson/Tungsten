//! The shooter fixture, Static Front's genre (the paper designs' G3): a
//! bodiless ship under the move actions, bullets that expire or leave the
//! view, raiders from a wave on a path, and a walker on a floor under the
//! same actions; M64's fighter, drifter, asteroid, mine and gun; M65's
//! interceptor, lasers, carrier and bulwark; M66's sci-fi damage types: a
//! hacker, its payloads and a mainframe; M67's corruption build, the
//! ship's cannon and the turret's pulse; M74's acid named after a load, the
//! acid's held build and a game's own damage numbers; M75's drone
//! saved mid-volley; 7.10c's breacher, Static Front's: its SMG held, its
//! dodge along the move stick and its reload's sweep; a lobber's grenade
//! and its blast where it lands; a cryo trooper's cone; an escort carrier's
//! escorts, held to three by their cap; a sapper's mines, a fourth refused
//! at their cap with a blip; 7.10g's missile, turning back right side up,
//! a stray drone killed past the world's bounds, a sentry whose patrol
//! waits at each end, two turrets cycling half a second apart, a charger
//! whose ring grows over its tell, and a frigate's health bar; 7.13c's
//! frag grenade, sparing its thrower, about half its damage at its edge.
//! 8.2's third plan: the scattergun's eight pellets fanned across 20°,
//! each turned by its draw, and its recoil's kick; the pulse carbine's
//! three-run burst, its bloom, kick and reload, and the minigun's
//! spin-up; the ricochet round, chaining through three drones and
//! sparing the fourth; the heavy round, whose hit stops a plated drone;
//! the vault, whose zone locks its door and runs three waves from its pads
//! in turn, the door opening once they clear. 8.14's first plan: under a
//! step cap, the troopers in view choosing before those far past it.
//! 8.14's second plan: a spotter's threat table ranking the nearest of
//! three runners first, its entries fading as they leave. Sexton's step 8:
//! a jam that locks the pulse carbine's held trigger, its magazine whole,
//! until it clears. Its step 8f: a sweeper that walks to a shot it heard and
//! breaks off to fight.

use glam::Vec2;
use tungsten_core::RigidBody;
use tungsten_core::physics::{Position, PrevPosition, Velocity};
use tungsten_core::{
    AudioCommand, CameraController, DataRef, Entity, EventCursor, EventQueue, Plugin, SaveData,
    SaveSlots, Schedule, Transform, World, system,
};

use super::{
    DTS, Recipe, body_at, drawn_at, frames_for, point_of, recipe, spawn, tagged, traced_steps,
};
use crate::kit::{
    Abilities, AbilityUsed, Aim, Children, ContactDamage, ContactTouch, CooldownElapsed, Counters,
    DamagePart, DamageRequest, Damaged, DamagedPart, Effect, EffectInstance, EffectRequest,
    Effects, Health, Hit, HitShape, Hitbox, Hurtbox, KitPlugins, KitTrace, LabelStyle,
    LinearMotion, Phase, PlatformerController, Projectile, ProjectileExpired, Shield, Source,
    StateMachine, StateMachinePlugin, Steering, Struck, TagFilter, Tags, TopDownMover, TraceKind,
    damage, float_label,
};
use crate::kit::{Mind, Stats, reservation_of};
use crate::testing::Harness;

const GENRE: &str = "shooter";

#[test]
fn the_ship_moves_by_position_and_draws_by_transform() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let ship = spawn(&mut harness, "ship", [640.0, 600.0]);
        assert!(!harness.world().has::<RigidBody>(ship), "bodiless");
        harness.press_action("move_left");
        harness.step(frames_for(0.5, dt));
        let at = body_at(&harness, ship);
        assert!(at.x < 640.0 - 100.0, "dt {dt}: 300 px/s: {at}");
        let drawn = drawn_at(&harness, ship);
        assert!(
            (drawn.x - at.x).abs() <= 300.0 * dt + 1e-3,
            "dt {dt}: drawn within a step of the body: {drawn} vs {at}"
        );
        assert!((drawn.y - 600.0).abs() < 1e-3);
    }
}

#[test]
fn bullets_expire_and_leave_the_view() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let flying = spawn(&mut harness, "bullet", [640.0, 300.0]);
        let stuck = spawn(&mut harness, "bullet", [640.0, 300.0]);
        harness.world_mut().get_mut::<Velocity>(stuck).unwrap().0 = glam::Vec2::ZERO;
        harness.step(frames_for(0.5, dt));
        assert!(
            !harness.world().is_alive(flying),
            "dt {dt}: 900 px/s up leaves the view's 32 px margin"
        );
        assert!(harness.world().is_alive(stuck), "dt {dt}: 0.5 of 1.5 s");
        harness.step(frames_for(1.2, dt));
        assert!(!harness.world().is_alive(stuck), "dt {dt}: expired");
    }
}

#[test]
fn the_waves_raiders_follow_their_path() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "wave", [300.0, 0.0]);
        harness.step(frames_for(0.8, dt));
        let raiders = tagged(&harness, "raider");
        assert_eq!(raiders.len(), 3, "dt {dt}: the wave's three");
        let before: Vec<f32> = raiders
            .iter()
            .map(|&raider| body_at(&harness, raider).y)
            .collect();
        harness.step(frames_for(0.5, dt));
        for (i, &raider) in raiders.iter().enumerate() {
            let at = body_at(&harness, raider);
            assert!(at.y > before[i] + 50.0, "dt {dt}: down its path: {at}");
            assert!((at.x - 300.0).abs() < 1e-3);
        }
        assert!(
            harness.world().get::<Position>(raiders[0]).unwrap().0.y
                > harness.world().get::<Position>(raiders[2]).unwrap().0.y,
            "dt {dt}: the first spawned is furthest along"
        );
    }
}

#[test]
fn the_walker_runs_on_its_floor() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        // The floor's top at y 392; the walker's feet on it.
        spawn(&mut harness, "floor", [0.0, 400.0]);
        let walker = spawn(&mut harness, "walker", [0.0, 380.0]);
        harness.step(2);
        harness.press_action("move_right");
        harness.step(frames_for(0.5, dt));
        let at = body_at(&harness, walker);
        assert!(at.x > 30.0, "dt {dt}: it ran: {at}");
        assert!((at.y - 380.0).abs() < 0.1, "dt {dt}: on the floor: {at}");
        assert!(
            harness
                .world()
                .get::<PlatformerController>(walker)
                .unwrap()
                .grounded()
        );
    }
}

#[test]
fn the_turret_fires_at_jittered_intervals_with_a_sound() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let turret = spawn(&mut harness, "turret", [200.0, 300.0]);
        let mut shots = Vec::new();
        for frame in 0..frames_for(2.0, dt) {
            harness.step(1);
            let fired = harness
                .events::<CooldownElapsed>()
                .filter(|event| event.entity == turret)
                .count();
            let played = harness
                .audio()
                .iter()
                .filter(|command| matches!(command, AudioCommand::Play { .. }))
                .count();
            assert_eq!(played, fired, "dt {dt}: a sound per shot");
            if fired > 0 {
                shots.push(frame);
                let bullets = tagged(&harness, "bullet");
                assert!(
                    bullets
                        .iter()
                        .any(|&bullet| harness.world().get::<Source>(bullet)
                            == Some(&Source::new(turret))),
                    "dt {dt}: the shot's bullet"
                );
            }
        }
        assert!(
            (4..=5).contains(&shots.len()),
            "dt {dt}: 0.4 to 0.5 s apart: {shots:?}"
        );
        let (low, high) = (frames_for(0.4, dt) - 1, frames_for(0.5, dt) + 1);
        for pair in shots.windows(2) {
            assert!(
                (low..=high).contains(&(pair[1] - pair[0])),
                "dt {dt}: {shots:?}"
            );
        }
    }
}

#[test]
fn the_gunships_wings_follow_it() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let gunship = spawn(&mut harness, "gunship", [100.0, 100.0]);
        harness.step(2);
        let wings: Vec<_> = harness
            .world()
            .get::<Children>(gunship)
            .unwrap()
            .iter()
            .collect();
        assert_eq!(wings, tagged(&harness, "wing"), "dt {dt}");
        for _ in 0..frames_for(1.0, dt) {
            harness.step(1);
            let at = drawn_at(&harness, gunship);
            for (&wing, dx) in wings.iter().zip([-24.0, 24.0]) {
                let offset = drawn_at(&harness, wing) - at;
                assert!(
                    (offset - glam::Vec2::new(dx, 0.0)).length() < 1e-3,
                    "dt {dt}: {offset}"
                );
            }
        }
        assert!(
            body_at(&harness, gunship).x > 150.0,
            "dt {dt}: it flew its path"
        );
    }
}

#[test]
fn a_score_rule_counts_each_kill_and_shakes_the_camera() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let wings = [
            spawn(&mut harness, "wing", [300.0, 300.0]),
            spawn(&mut harness, "wing", [340.0, 300.0]),
        ];
        harness.step(1);
        assert_eq!(
            harness.world().resource::<CameraController>().shake_trauma,
            0.0
        );
        for wing in wings {
            assert_eq!(damage(harness.world_mut(), wing, 1.0), Hit::Killed);
        }
        harness.step(1);
        assert_eq!(
            harness.world().resource::<Counters>().get("score"),
            2,
            "dt {dt}"
        );
        let trauma = harness.world().resource::<CameraController>().shake_trauma;
        assert!(trauma > 0.5, "dt {dt}: two kills of 0.3 each: {trauma}");
        harness.step(1);
        assert_eq!(
            harness.world().resource::<Counters>().get("score"),
            2,
            "dt {dt}: once each"
        );
    }
}

#[test]
fn a_fighter_held_against_the_views_edge_stays_in_and_a_drifter_tops_out() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let fighter = spawn(&mut harness, "fighter", [600.0, 300.0]);
        harness
            .world_mut()
            .get_mut::<TopDownMover>(fighter)
            .unwrap()
            .set_direction(Vec2::new(1.0, -0.2));
        let drifter = spawn(&mut harness, "drifter", [100.0, 0.0]);
        for _ in 0..frames_for(3.0, dt) {
            let before = body_at(&harness, drifter);
            harness.step(1);
            let step = body_at(&harness, drifter) - before;
            assert!(
                step.length() <= 150.0 * dt + 1e-3,
                "dt {dt}: under its cap: {step}"
            );
            // The 1280-wide view less its margin and the 24 px box.
            assert!(body_at(&harness, fighter).x <= 1248.0, "dt {dt}");
        }
        let held = body_at(&harness, fighter);
        assert_eq!(held.x, 1248.0, "dt {dt}: against the edge");
        assert!(held.y < 300.0, "dt {dt}: and still free along it: {held}");
        assert_eq!(
            harness
                .world()
                .get::<LinearMotion>(drifter)
                .unwrap()
                .velocity(),
            Vec2::new(0.0, 150.0),
            "dt {dt}: it topped out"
        );
    }
}

#[test]
fn an_asteroid_drifts_and_wraps_the_arena() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let rock = spawn(&mut harness, "asteroid", [600.0, 100.0]);
        let mut wrapped = false;
        for n in 1..=frames_for(1.0, dt) {
            harness.step(1);
            let drawn = drawn_at(&harness, rock).x;
            assert!(
                drawn > 560.0 || drawn < 40.0,
                "dt {dt}: never between: {drawn}"
            );
            wrapped |= drawn < 40.0;
            let t = n as f32 * dt;
            assert!((body_at(&harness, rock).y - (100.0 + 30.0 * t)).abs() < 1e-2);
        }
        assert!(wrapped, "dt {dt}: back in from the left");
        let prev = harness.world().get::<PrevPosition>(rock).unwrap().0;
        assert!(prev.x < 40.0, "dt {dt}: its history moved with it");
    }
}

#[test]
fn a_mine_arrives_at_the_ship_and_a_gun_aims_and_turns_to_it() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let ship = spawn(&mut harness, "ship", [640.0, 600.0]);
        let mine = spawn(&mut harness, "mine", [200.0, 200.0]);
        let gun = spawn(&mut harness, "gun", [640.0, 100.0]);
        harness.step(frames_for(15.0, dt));
        let settled = body_at(&harness, mine).distance(body_at(&harness, ship));
        assert!(settled < 0.5, "dt {dt}: on the ship: {settled}");
        let steering = harness.world().get::<Steering>(mine).unwrap();
        assert!(steering.velocity().length() < 0.5, "dt {dt}");
        assert_eq!(steering.target_entity(), Some(ship));
        // The gun has no body: its point is its `Transform`'s.
        let origin = drawn_at(&harness, gun) + Vec2::new(8.0, 8.0);
        let toward = (body_at(&harness, ship) - origin).normalize();
        let aim = harness.world().get::<Aim>(gun).unwrap();
        assert!(
            (aim.direction().unwrap() - toward).length() < 1e-4,
            "dt {dt}"
        );
        let turned = harness.world().get::<Transform>(gun).unwrap().rotation;
        let heading = toward.to_angle() + std::f32::consts::FRAC_PI_2;
        assert!(
            (turned - heading).abs() < 1e-4,
            "dt {dt}: {turned} vs {heading}"
        );
    }
}

/// Runs `frames` frames, collecting each one's hits and projectile ends.
fn fire(
    harness: &mut super::Harness,
    frames: u32,
) -> (
    Vec<(tungsten_core::Entity, tungsten_core::Entity)>,
    Vec<ProjectileExpired>,
) {
    let (mut hits, mut expired) = (Vec::new(), Vec::new());
    for _ in 0..frames {
        harness.step(1);
        hits.extend(
            harness
                .events::<Struck>()
                .map(|event| (event.entity, event.target)),
        );
        expired.extend(harness.events::<ProjectileExpired>().copied());
    }
    (hits, expired)
}

#[test]
fn a_laser_hits_once_and_ends_at_its_range() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        // The carrier's bottom face at y 310; one laser into it, one into
        // the open.
        let carrier = spawn(&mut harness, "carrier", [100.0, 300.0]);
        let into = spawn(&mut harness, "laser", [100.0, 600.0]);
        let open = spawn(&mut harness, "laser", [400.0, 600.0]);
        let (hits, expired) = fire(&mut harness, frames_for(1.0, dt));
        assert_eq!(hits, [(into, carrier)], "dt {dt}: once");
        let at = |laser| {
            expired
                .iter()
                .find(|end| end.entity == laser)
                .unwrap()
                .position
        };
        assert!(
            at(into).distance(Vec2::new(100.0, 316.0)) < 1e-3,
            "dt {dt}: {}",
            at(into)
        );
        assert!(
            at(open).distance(Vec2::new(400.0, 100.0)) < 1e-3,
            "dt {dt}: {}",
            at(open)
        );
        assert_eq!(
            harness.world().get::<Shield>(carrier).unwrap().current(),
            1.0
        );
    }
}

#[test]
fn a_carriers_shield_recharges_after_its_delay() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let carrier = spawn(&mut harness, "carrier", [100.0, 100.0]);
        harness.step(1);
        assert_eq!(
            damage(harness.world_mut(), carrier, 2.0),
            Hit::Absorbed,
            "dt {dt}"
        );
        let shield =
            |harness: &super::Harness| harness.world().get::<Shield>(carrier).unwrap().current();
        harness.step(frames_for(1.0, dt));
        assert!(
            shield(&harness) < 1e-3,
            "dt {dt}: its delay: {}",
            shield(&harness)
        );
        harness.step(frames_for(0.5, dt));
        assert!(
            (shield(&harness) - 0.5).abs() < 1e-3,
            "dt {dt}: {}",
            shield(&harness)
        );
        harness.step(frames_for(2.0, dt));
        assert_eq!(shield(&harness), 2.0, "dt {dt}: full");
        assert_eq!(
            harness.world().get::<Health>(carrier).unwrap().current(),
            4.0
        );
    }
}

#[test]
fn a_bulwark_ignores_lasers() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let bulwark = spawn(&mut harness, "bulwark", [100.0, 300.0]);
        let laser = spawn(&mut harness, "laser", [100.0, 600.0]);
        let mut damaged = 0;
        let mut hits = Vec::new();
        for _ in 0..frames_for(1.0, dt) {
            harness.step(1);
            hits.extend(
                harness
                    .events::<Struck>()
                    .map(|event| (event.entity, event.target)),
            );
            damaged += harness
                .events::<Damaged>()
                .filter(|event| event.entity == bulwark)
                .count();
        }
        assert_eq!(hits, [(laser, bulwark)], "dt {dt}: hit");
        assert_eq!(damaged, 0, "dt {dt}: immune");
        assert_eq!(
            harness.world().get::<Health>(bulwark).unwrap().current(),
            3.0
        );
        assert!(
            !harness.world().is_alive(laser),
            "dt {dt}: the hit ended it"
        );
    }
}

/// The world labels the last frame drew: each text with its colour, sorted.
fn typed_labels(harness: &Harness) -> Vec<(String, [u8; 4])> {
    let mut drawn: Vec<(String, [u8; 4])> = harness
        .draw()
        .unwrap()
        .world_labels
        .iter()
        .map(|run| (run.content.clone(), run.color))
        .collect();
    drawn.sort();
    drawn
}

/// The parts of `entity`'s hits the last frame sent: each amount with its
/// kinds by name.
fn parts_on(harness: &Harness, entity: Entity) -> Vec<(f32, Vec<String>)> {
    harness
        .events::<DamagedPart>()
        .filter(|part| part.entity == entity)
        .map(|part| {
            let kinds = part.kinds.names(harness.world());
            (part.amount, kinds.into_iter().map(str::to_owned).collect())
        })
        .collect()
}

/// Steps until `entity` is hit, at most `seconds` of game time; the frame
/// that hit it is the last.
fn step_until_hit(harness: &mut Harness, entity: Entity, seconds: f32, dt: f32) {
    for _ in 0..frames_for(seconds, dt) {
        harness.step(1);
        if harness
            .events::<DamagedPart>()
            .any(|part| part.entity == entity)
        {
            return;
        }
    }
    panic!("dt {dt}: no hit within {seconds} s");
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

/// `parts` match `expected` amount for amount, within 1e-4, kinds exactly.
fn parts_match(parts: &[(f32, Vec<String>)], expected: &[(f32, &[&str])]) -> bool {
    parts.len() == expected.len()
        && parts
            .iter()
            .zip(expected)
            .all(|((amount, kinds), (want, names))| {
                close(*amount, *want) && kinds.iter().map(String::as_str).eq(names.iter().copied())
            })
}

#[test]
fn a_hackers_payload_converts_to_a_virus_and_an_exploit_immunity_holds() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let hacker = spawn(&mut harness, "hacker", [640.0, 600.0]);
        let mainframe = spawn(&mut harness, "mainframe", [640.0, 300.0]);
        step_until_hit(&mut harness, mainframe, 1.6, dt);
        // Exploit 2 and overload 8, half the overload to virus: exploit
        // immune at a base of 0, which no point pierces; overload and virus
        // 4 each at 0.5 + 0.25.
        let parts = parts_on(&harness, mainframe);
        assert!(
            parts_match(
                &parts,
                &[
                    (3.0, &["digital", "digital.overload"]),
                    (3.0, &["digital", "digital.virus"]),
                ]
            ),
            "dt {dt}: {parts:?}"
        );
        let hit = harness
            .events::<Damaged>()
            .find(|event| event.entity == mainframe)
            .copied()
            .unwrap();
        assert_eq!((hit.amount, hit.source), (6.0, Some(hacker)));
        assert!(!hit.kinds.has(harness.world(), "digital.exploit"));
        assert!(hit.kinds.has(harness.world(), "digital"));
        let world = harness.world();
        assert_eq!(world.get::<Shield>(mainframe).unwrap().current(), 0.0);
        assert_eq!(world.get::<Health>(mainframe).unwrap().current(), 96.0);
        assert_eq!(world.resource::<Counters>().get("virus_hits"), 1, "dt {dt}");
        assert_eq!(
            typed_labels(&harness),
            [
                ("3".to_string(), [0, 255, 0, 255]),
                ("3".to_string(), [0, 255, 255, 255]),
            ],
            "dt {dt}: overload in `digital`'s cyan, virus in its own green"
        );
    }
}

#[test]
fn an_untyped_laser_sends_one_part_of_no_kind_and_its_label_skips() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "interceptor", [640.0, 600.0]);
        let mainframe = spawn(&mut harness, "mainframe", [640.0, 300.0]);
        step_until_hit(&mut harness, mainframe, 1.0, dt);
        let parts: Vec<DamagedPart> = harness
            .events::<DamagedPart>()
            .filter(|part| part.entity == mainframe)
            .copied()
            .collect();
        assert_eq!(parts.len(), 1, "dt {dt}");
        assert_eq!(parts[0].amount, 1.0);
        assert!(
            parts[0].kinds.is_empty(),
            "dt {dt}: `damage.laser` is no damage type"
        );
        let world = harness.world();
        assert_eq!(
            world.get::<Shield>(mainframe).unwrap().current(),
            1.0,
            "absorbed"
        );
        assert_eq!(world.get::<Health>(mainframe).unwrap().current(), 100.0);
        assert_eq!(world.resource::<Counters>().get("virus_hits"), 0);
        assert!(typed_labels(&harness).is_empty(), "dt {dt}: no label");
        let skipped = world.resource::<KitTrace>().about(mainframe).any(|entry| {
            matches!(
                entry.kind,
                TraceKind::Skipped {
                    event: "damaged_part",
                    action: "label",
                    why: "the part's types set no label style"
                }
            )
        });
        assert!(skipped, "dt {dt}: the trace says why");
    }
}

// M67: effects, abilities and ailments.

fn digital(target: Entity, kind: &str, amount: f32) -> DamageRequest {
    DamageRequest::from_parts(
        target,
        [DamagePart::new(amount).with_tags(Tags::new([kind]))],
    )
}

#[test]
fn a_corrupted_mainframe_takes_more_digital_damage_until_its_wither_expires() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let mainframe = spawn(&mut harness, "mainframe", [640.0, 300.0]);
        harness.step(1);
        // The mainframe's `status_threshold` is 30, 20 plus a tenth of its
        // 100; a corruption hit of 60 lands 30 at the half resistance: a full
        // build corrupts, its band's effect at chemistry's run after the
        // hit's.
        assert_eq!(
            digital(mainframe, "digital.corruption", 60.0).apply(harness.world_mut()),
            Hit::Hurt
        );
        harness.step(frames_for(2.0 / 60.0, dt));
        let world = harness.world();
        assert!(
            world.get::<Effects>(mainframe).unwrap().has("corrupted"),
            "dt {dt}"
        );
        assert!(
            world
                .get::<Tags>(mainframe)
                .unwrap()
                .has("status.corrupted")
        );
        let health = world.get::<Health>(mainframe).unwrap().current();
        assert_eq!(health, 72.0, "dt {dt}: 30, two of it into the shield");
        // Withered, the digital factor doubles: an overload of 10 lands whole.
        digital(mainframe, "digital.overload", 10.0).apply(harness.world_mut());
        assert_eq!(
            harness.world().get::<Health>(mainframe).unwrap().current(),
            62.0,
            "dt {dt}"
        );
        harness.step(frames_for(3.1, dt));
        assert!(
            !harness
                .world()
                .get::<Effects>(mainframe)
                .unwrap()
                .has("corrupted")
        );
        digital(mainframe, "digital.overload", 10.0).apply(harness.world_mut());
        assert_eq!(
            harness.world().get::<Health>(mainframe).unwrap().current(),
            57.0,
            "dt {dt}: halved again"
        );
    }
}

#[test]
fn the_ships_cannon_fires_on_fire_and_reloads() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let ship = spawn(&mut harness, "ship", [640.0, 600.0]);
        harness.step(1);
        // A press every tenth of a second, the cannon's cooldown: four
        // charges, then none until one comes back half a second later.
        for _ in 0..5 {
            harness.press_action("fire");
            harness.step(1);
            harness.release_action("fire");
            harness.step(frames_for(0.1, dt) - 1);
        }
        assert_eq!(
            traced_steps(&harness, ship, "ability_used").len(),
            4,
            "dt {dt}: four charges: {:?}",
            traced_steps(&harness, ship, "ability_used")
        );
        // The first bullet has already flown out of the view and gone; the
        // rest carry the ship as their source.
        let bullets = tagged(&harness, "bullet");
        assert!(bullets.len() >= 3, "dt {dt}: {}", bullets.len());
        for bullet in bullets {
            assert_eq!(
                harness.world().get::<Source>(bullet),
                Some(&Source::new(ship))
            );
        }
        let abilities = harness.world().get::<Abilities>(ship).unwrap();
        assert_eq!(abilities.charges("cannon"), Some(0), "dt {dt}");
        harness.step(frames_for(0.5, dt));
        assert!(
            harness
                .world()
                .get::<Abilities>(ship)
                .unwrap()
                .ready("cannon"),
            "dt {dt}"
        );
        harness.press_action("fire");
        harness.step(1);
        harness.release_action("fire");
        assert_eq!(
            traced_steps(&harness, ship, "ability_used").len(),
            5,
            "dt {dt}: reloaded"
        );
    }
}

#[test]
fn the_turrets_pulse_hits_once_per_window() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let turret = spawn(&mut harness, "turret", [200.0, 100.0]);
        // A player's hurtbox inside the pulse's circle, clear of the
        // turret's bullets, which fly down from it.
        let target = harness.world_mut().spawn_with((
            Position(Vec2::new(230.0, 100.0)),
            PrevPosition(Vec2::new(230.0, 100.0)),
            Transform::from_position(Vec2::new(230.0, 100.0)),
            Hurtbox::new(HitShape::circle(4.0)),
            Health::new(10.0),
            Tags::new(["team.player"]),
        ));
        harness.step(frames_for(2.5, dt));
        let hits = traced_steps(&harness, target, "damaged");
        assert_eq!(hits.len(), 2, "dt {dt}: once per window: {hits:?}");
        // Fixed steps, sixty a second at either frame length.
        let expected = [61_u64, 121];
        assert!(
            hits.iter()
                .zip(expected)
                .all(|(&hit, at)| hit.abs_diff(at) <= 1),
            "dt {dt}: on the interval: {hits:?} vs {expected:?}"
        );
        assert_eq!(
            harness.world().get::<Health>(target).unwrap().current(),
            8.0
        );
        assert_eq!(traced_steps(&harness, turret, "ability_used").len(), 2);
    }
}

// M74: an effect's source named after a load, a rung a tag skips, and a
// game's own damage numbers.

/// A game's save of one target's effects, with the game's own ID for their
/// source: the serials the drone applied.
#[derive(serde::Serialize, serde::Deserialize)]
struct Etched {
    effects: Effects,
    from_drone: Vec<u64>,
}

impl SaveData for Etched {
    const SCHEMA: u32 = 1;
}

#[test]
fn a_drones_acid_named_after_a_load_credits_the_drone() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let drone = harness.world_mut().spawn_with((Tags::new(["team.enemy"]),));
        let mainframe = spawn(&mut harness, "mainframe", [640.0, 300.0]);
        harness.step(1);
        // Acid eating in, 2 each half second for two seconds.
        let acid = Effect::new()
            .with_duration(2.0)
            .with_period(0.5)
            .with_typed_damage("biological.acid", 2.0);
        EffectRequest::new(mainframe, DataRef::inline(acid))
            .with_source(drone)
            .apply(harness.world_mut());
        // The game's save holds the effects and its own ID for the source.
        let effects = harness.world().get::<Effects>(mainframe).unwrap().clone();
        let from_drone = effects
            .instances()
            .filter(|instance| instance.source() == Some(drone))
            .map(EffectInstance::serial)
            .collect();
        let dir = std::env::temp_dir().join(format!(
            "tungsten_recipe_acid_{}_{}",
            std::process::id(),
            frames_for(1.0, dt)
        ));
        let slots = SaveSlots::new(Some(dir.clone()));
        slots
            .save(
                "acid",
                &Etched {
                    effects,
                    from_drone,
                },
            )
            .unwrap();
        let loaded: Etched = slots.load("acid").unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        // A save holds no entity: its load names the source again.
        let mut effects = loaded.effects;
        assert!(
            effects
                .instances()
                .all(|instance| instance.source().is_none()),
            "dt {dt}"
        );
        for serial in loaded.from_drone {
            assert!(effects.set_source(serial, Some(drone)), "dt {dt}");
        }
        harness.world_mut().insert(mainframe, effects);
        let mut ticks = Vec::new();
        for _ in 0..frames_for(1.1, dt) {
            harness.step(1);
            ticks.extend(
                harness
                    .events::<Damaged>()
                    .filter(|hit| hit.entity == mainframe && hit.periodic)
                    .map(|hit| {
                        (
                            hit.source,
                            hit.kinds.has(harness.world(), "biological.acid"),
                        )
                    }),
            );
        }
        assert_eq!(
            ticks,
            [(Some(drone), true); 2],
            "dt {dt}: an acid tick each half second, each the drone's"
        );
    }
}

#[test]
fn an_acid_stream_builds_through_a_blocked_rung_to_its_top() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let mainframe = spawn(&mut harness, "mainframe", [640.0, 300.0]);
        harness.step(1);
        // Acid 4 a frame against the threshold of 30: `eaten` takes the
        // bucket at half, then its `blocked_by` skips it while the mainframe
        // is eaten, so the acid fills on to the top rung's whole threshold.
        let tagged_with = |harness: &Harness, tag: &str| {
            harness
                .world()
                .get::<Tags>(mainframe)
                .is_some_and(|tags| tags.has(tag))
        };
        let (mut eaten_at, mut dissolved_at) = (None, None);
        for frame in 0..frames_for(1.5, dt) {
            DamageRequest::from_parts(
                mainframe,
                [DamagePart::new(4.0).with_tags(Tags::new(["biological.acid"]))],
            )
            .queue(harness.world_mut());
            harness.step(1);
            if eaten_at.is_none() && tagged_with(&harness, "status.eaten") {
                eaten_at = Some(frame);
            }
            if tagged_with(&harness, "status.dissolved") {
                dissolved_at = Some(frame);
                break;
            }
        }
        let eaten_at = eaten_at.expect("eaten");
        let dissolved_at = dissolved_at.unwrap_or_else(|| panic!("dt {dt}: never dissolved"));
        assert!(
            eaten_at < dissolved_at,
            "dt {dt}: eaten at {eaten_at}, dissolved at {dissolved_at}"
        );
        assert!(tagged_with(&harness, "status.eaten"), "dt {dt}: it held");
    }
}

/// Gold, the game's crit colour, and the virus type's green.
const GOLD: [u8; 4] = [255, 218, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];

/// A game's own damage numbers, as its Rust floats them in the react
/// phase: each part in its type's style, but one target's crit parts in a
/// step summed into one gold number, larger, where the first landed.
struct GameNumbers;

impl Plugin for GameNumbers {
    fn build(&self, schedule: &mut Schedule, _: &mut World) {
        let mut cursor = EventCursor::<DamagedPart>::default();
        let gold = LabelStyle::new("sans")
            .with_size(24.0)
            .with_color([1.0, 0.7, 0.0, 1.0]);
        let run = move |world: &mut World| {
            let Some(queue) = world.get_resource::<EventQueue<DamagedPart>>() else {
                return;
            };
            let parts: Vec<DamagedPart> = cursor.read(queue).copied().collect();
            let mut crits: Vec<(Entity, Vec2, f32)> = Vec::new();
            for part in parts {
                let at = part.position.unwrap_or_default();
                if part.crit {
                    match crits.iter_mut().find(|(entity, ..)| *entity == part.entity) {
                        Some((_, _, sum)) => *sum += part.amount,
                        None => crits.push((part.entity, at, part.amount)),
                    }
                } else if let Some(style) = part.kinds.label_style(world) {
                    float_label(world, &style, at, part.amount);
                }
            }
            for (_, at, sum) in crits {
                float_label(world, &gold, at, sum);
            }
        };
        schedule.add(
            Phase::React.stage(),
            Phase::React.join(system("game_numbers", run)),
        );
    }
}

#[test]
fn a_crits_parts_float_gold_from_the_games_code() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set().with(GameNumbers), dt);
        // No cues of its own: the game's numbers alone.
        let target = harness.world_mut().spawn_with((Health::new(100.0),));
        let hacker = harness.world_mut().spawn();
        harness.step(1);
        // One step: a crit of virus 4 and exploit 2, and a plain virus 3.
        let part = |amount: f32, kind: &str| DamagePart::new(amount).with_tags(Tags::new([kind]));
        let world = harness.world_mut();
        DamageRequest::from_parts(
            target,
            [part(4.0, "digital.virus"), part(2.0, "digital.exploit")],
        )
        .with_source(hacker)
        .with_position(Vec2::new(640.0, 200.0))
        .with_crit(true)
        .queue(world);
        DamageRequest::from_parts(target, [part(3.0, "digital.virus")])
            .with_position(Vec2::new(680.0, 200.0))
            .queue(world);
        harness.step(1);
        assert_eq!(
            typed_labels(&harness),
            [("3".to_string(), GREEN), ("6".to_string(), GOLD)],
            "dt {dt}: the plain part in the virus style, the crit's two summed in gold"
        );
        let mut sizes: Vec<(String, f32)> = harness
            .draw()
            .unwrap()
            .world_labels
            .iter()
            .map(|run| (run.content.clone(), run.font_size))
            .collect();
        sizes.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(
            sizes,
            [("3".to_string(), 16.0), ("6".to_string(), 24.0)],
            "dt {dt}"
        );
    }
}

// M75: a drone saved mid-volley: its state machine, its piercing beam's
// passed targets, its ram's touches and its mover's turn, the targets named
// again after the load by the game's own IDs.

/// The dts M75's save recipes run at: one step a frame, two, and under one.
const SAVE_DTS: [f32; 3] = [1.0 / 60.0, 1.0 / 30.0, 1.0 / 144.0];

/// A drone's states: its approach, its volley, which turns it down and
/// fires a beam, and its retreat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Drone {
    Approach,
    Volley,
    Retreat,
}

fn drone_approach(world: &mut World, drone: Entity) {
    let machine = world.get_mut::<StateMachine<Drone>>(drone).unwrap();
    if machine.elapsed() > 0.2 {
        machine.go(Drone::Volley);
    }
}

/// The volley's beam: a piercing bolt four times as long as its step.
fn drone_volley(world: &mut World, drone: Entity) {
    world
        .get_mut::<TopDownMover>(drone)
        .unwrap()
        .set_direction(Vec2::Y);
    let at = world.get::<Position>(drone).unwrap().0;
    world.spawn_with((
        Position(at),
        PrevPosition(at),
        Transform::from_position(at),
        LinearMotion::new(Vec2::new(0.0, 600.0)),
        Hitbox::new(HitShape::aabb(Vec2::new(3.0, 40.0)), 1.0)
            .with_filter(TagFilter::new().all(["team.player"])),
        Projectile::new().with_pierce(3).with_range(600.0),
    ));
}

fn drone_retreat(world: &mut World, drone: Entity) {
    world
        .get_mut::<TopDownMover>(drone)
        .unwrap()
        .set_direction(-Vec2::Y);
    world.resource_mut::<DroneTrail>().retreats += 1;
}

/// One fixed step of the drone and its beam, after the kit's react phase.
#[derive(Debug, Clone, PartialEq)]
struct DroneStep {
    /// State, previous, pending, held and elapsed.
    machine: (Drone, Option<Drone>, Option<Drone>, bool, f32),
    /// The step's hits: (hitter, target).
    struck: Vec<(Entity, Entity)>,
    at: Vec2,
    beam: Option<Vec2>,
}

#[derive(Default)]
struct DroneTrail {
    steps: Vec<DroneStep>,
    retreats: u32,
}

/// The game's drone: its machine's hooks and its trail.
struct DroneGame;

impl Plugin for DroneGame {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        StateMachinePlugin::<Drone>::new("drone_states")
            .on_update(Drone::Approach, drone_approach)
            .on_enter(Drone::Volley, drone_volley)
            .on_enter(Drone::Retreat, drone_retreat)
            .build(schedule, world);
        world.insert_resource(DroneTrail::default());
        let mut cursor = EventCursor::<Struck>::default();
        let run = move |world: &mut World| {
            let struck = world
                .get_resource::<EventQueue<Struck>>()
                .map(|queue| {
                    cursor
                        .read(queue)
                        .map(|hit| (hit.entity, hit.target))
                        .collect()
                })
                .unwrap_or_default();
            let Some((drone, machine)) = world
                .query::<(Entity, &StateMachine<Drone>)>()
                .next()
                .map(|(drone, m)| {
                    let at = (
                        m.state(),
                        m.previous(),
                        m.pending(),
                        m.is_held(),
                        m.elapsed(),
                    );
                    (drone, at)
                })
            else {
                return;
            };
            let at = world.get::<Position>(drone).unwrap().0;
            let beam = world
                .query::<(&Projectile, &Position)>()
                .next()
                .map(|(_, at)| at.0);
            world.resource_mut::<DroneTrail>().steps.push(DroneStep {
                machine,
                struck,
                at,
                beam,
            });
        };
        schedule.add(
            Phase::React.stage(),
            Phase::React.join(system("drone_trail", run)),
        );
    }
}

/// The game's save of its drone and its beam in flight: the kit items, and
/// its own IDs, an index into its targets, for the entities they name.
#[derive(serde::Serialize, serde::Deserialize)]
struct DroneSave {
    machine: StateMachine<Drone>,
    mover: TopDownMover,
    ram: ContactDamage,
    ram_touches: Vec<(usize, f32, f32)>,
    beam: Hitbox,
    beam_passed: Vec<usize>,
    beam_flight: Projectile,
}

impl SaveData for DroneSave {
    const SCHEMA: u32 = 1;
}

/// A drone run at `dt` from its save point on: its trail, its retreats and
/// its targets. With `load`, the game saves it there and loads it back,
/// naming its targets again or not.
fn drone_run(dt: f32, load: Option<bool>) -> (Vec<DroneStep>, u32, Vec<Entity>) {
    let mut harness = recipe(GENRE, KitPlugins::set().with(DroneGame), dt);
    let world = harness.world_mut();
    let mut mover = TopDownMover::new(150.0).with_acceleration(450.0);
    mover.set_direction(Vec2::X);
    let drone = world.spawn_with((
        Position(Vec2::ZERO),
        PrevPosition(Vec2::ZERO),
        Transform::from_position(Vec2::ZERO),
        Tags::new(["team.enemy"]),
        mover,
        ContactDamage::new(1.0)
            .with_interval(0.2)
            .with_shape(HitShape::circle(20.0), Vec2::ZERO)
            .with_filter(TagFilter::new().all(["team.player"])),
        StateMachine::new(Drone::Approach),
    ));
    // Two targets down the beam's line, and one on the drone's path, in its
    // ram's reach from before the volley to the end.
    let targets: Vec<Entity> = [
        Vec2::new(10.0, 80.0),
        Vec2::new(10.0, 200.0),
        Vec2::new(32.0, 8.0),
    ]
    .into_iter()
    .map(|at| {
        world.spawn_with((
            Transform::from_position(at),
            Tags::new(["team.player"]),
            Hurtbox::new(HitShape::circle(8.0)),
            Health::new(1000.0),
        ))
    })
    .collect();
    // Mid-volley: the beam inside the first target, the ram between two
    // touches and the turn under way. The game stuns it with a retreat
    // asked for: a transition pending, and the machine held.
    harness.step(frames_for(0.38, dt));
    let world = harness.world_mut();
    let machine = world.get_mut::<StateMachine<Drone>>(drone).unwrap();
    assert_eq!(machine.state(), Drone::Volley, "dt {dt}");
    machine.go(Drone::Retreat);
    machine.set_held(true);
    if let Some(named_again) = load {
        let id = |entity: &Entity| targets.iter().position(|target| target == entity).unwrap();
        let (beam, beam_hitbox) = world
            .query::<(Entity, &Hitbox)>()
            .next()
            .map(|(beam, hitbox)| (beam, hitbox.clone()))
            .unwrap();
        let ram = world.get::<ContactDamage>(drone).unwrap().clone();
        assert_eq!(beam_hitbox.hit_targets(), &targets[..1], "dt {dt}");
        assert_eq!(ram.touches().count(), 1, "dt {dt}");
        let save = DroneSave {
            machine: world.get::<StateMachine<Drone>>(drone).unwrap().clone(),
            mover: world.get::<TopDownMover>(drone).unwrap().clone(),
            ram_touches: ram
                .touches()
                .map(|touch| (id(&touch.target()), touch.since_hit(), touch.since_met()))
                .collect(),
            ram,
            beam_passed: beam_hitbox.hit_targets().iter().map(id).collect(),
            beam: beam_hitbox,
            beam_flight: world.get::<Projectile>(beam).unwrap().clone(),
        };
        let dir = std::env::temp_dir().join(format!(
            "tungsten_recipe_drone_{}_{}_{named_again}",
            std::process::id(),
            frames_for(1.0, dt)
        ));
        let slots = SaveSlots::new(Some(dir.clone()));
        slots.save("drone", &save).unwrap();
        let loaded: DroneSave = slots.load("drone").unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let (mut ram, mut beam_hitbox) = (loaded.ram, loaded.beam);
        assert_eq!(loaded.beam_flight.hits(), 1, "dt {dt}");
        if named_again {
            ram.set_touches(
                loaded
                    .ram_touches
                    .iter()
                    .map(|&(id, hit, met)| ContactTouch::new(targets[id], hit, met)),
            );
            beam_hitbox.set_hit_targets(loaded.beam_passed.iter().map(|&id| targets[id]));
        }
        world.insert(drone, loaded.machine);
        world.insert(drone, loaded.mover);
        world.insert(drone, ram);
        world.insert(beam, beam_hitbox);
        world.insert(beam, loaded.beam_flight);
    }
    let start = world.resource::<DroneTrail>().steps.len();
    harness.step(frames_for(0.1, dt));
    harness
        .world_mut()
        .get_mut::<StateMachine<Drone>>(drone)
        .unwrap()
        .set_held(false);
    harness.step(frames_for(0.5, dt));
    let trail = harness.world().resource::<DroneTrail>();
    (trail.steps[start..].to_vec(), trail.retreats, targets)
}

#[test]
fn a_drone_saved_mid_volley_resumes_exactly() {
    for dt in SAVE_DTS {
        let (kept, retreats, targets) = drone_run(dt, None);
        let (loaded, loaded_retreats, _) = drone_run(dt, Some(true));
        assert!(kept.len() > 30, "dt {dt}");
        assert_eq!((retreats, loaded_retreats), (1, 1), "dt {dt}: once");
        // A bodiless mover takes no still step: all of it, exactly.
        assert_eq!(loaded, kept, "dt {dt}");
        let passed = |steps: &[DroneStep]| {
            steps
                .iter()
                .flat_map(|step| step.struck.iter().map(|&(_, target)| target))
                .collect::<Vec<_>>()
        };
        let hits = passed(&kept);
        assert!(
            hits.contains(&targets[1]) && hits.contains(&targets[2]),
            "dt {dt}: the beam and the ram went on: {hits:?}"
        );
        assert!(kept.iter().any(|step| step.beam.is_some()), "dt {dt}");
        assert!(kept[0].struck.is_empty(), "dt {dt}");
        // Loaded without its targets named, the beam and the ram hit at once.
        let (unnamed, _, _) = drone_run(dt, Some(false));
        assert_eq!(unnamed[0].struck.len(), 2, "dt {dt}: {:?}", unnamed[0]);
    }
}

// 7.10c, Step 2: Static Front's breacher (SF2, SF6, SF25).

/// The uses of `name` by `breacher` in the last frame.
fn used(harness: &Harness, breacher: Entity, name: &str) -> usize {
    harness
        .events::<AbilityUsed>()
        .filter(|used| used.entity == breacher && used.name == name)
        .count()
}

/// The breacher, aiming at a wing to its left.
fn breacher(dt: f32) -> (Recipe, Entity) {
    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    let breacher = spawn(&mut harness, "breacher", [0.0, 0.0]);
    spawn(&mut harness, "wing", [-200.0, 0.0]);
    harness.step(1);
    (harness, breacher)
}

/// The velocities of the entities tagged `tag`.
fn velocities(harness: &Harness, tag: &str) -> Vec<Vec2> {
    tagged(harness, tag)
        .iter()
        .map(|&entity| {
            harness
                .world()
                .get::<LinearMotion>(entity)
                .unwrap()
                .velocity()
        })
        .collect()
}

#[test]
fn the_smg_fires_five_rounds_in_half_a_second_held() {
    for dt in DTS {
        let (mut harness, breacher) = breacher(dt);
        harness.press_action("fire");
        let mut rounds = 0;
        for _ in 0..frames_for(0.5, dt) {
            harness.step(1);
            rounds += used(&harness, breacher, "smg");
        }
        assert_eq!(rounds, 5, "dt {dt}: a round each 0.1 s held");
        let flown = velocities(&harness, "round");
        assert!(
            flown.len() == 5
                && flown
                    .iter()
                    .all(|v| (*v - Vec2::new(-900.0, 0.0)).length() < 1e-2),
            "dt {dt}: each along the aim, at the wing: {flown:?}"
        );
        harness.release_action("fire");
        for _ in 0..frames_for(0.5, dt) {
            harness.step(1);
            rounds += used(&harness, breacher, "smg");
        }
        assert_eq!(rounds, 5, "dt {dt}: none after the release");
    }
}

#[test]
fn the_dodge_follows_the_move_stick_not_the_aim() {
    for dt in DTS {
        let (mut harness, breacher) = breacher(dt);
        harness.press_action("move_right");
        harness.press_action("dash");
        harness.step(1);
        harness.release_action("dash");
        let aim = harness
            .world()
            .get::<Aim>(breacher)
            .and_then(Aim::direction)
            .unwrap();
        assert!(aim.x < -0.99, "dt {dt}: aiming at the wing: {aim}");
        let [along] = velocities(&harness, "dodge_dust")[..] else {
            panic!("dt {dt}: one dodge");
        };
        assert!(
            (along - Vec2::new(400.0, 0.0)).length() < 1e-2,
            "dt {dt}: along the move stick: {along}"
        );
        // At rest, past its cooldown and the dust's life, it takes the aim.
        harness.release_action("move_right");
        harness.step(frames_for(1.0, dt));
        harness.press_action("dash");
        harness.step(1);
        let [still] = velocities(&harness, "dodge_dust")[..] else {
            panic!("dt {dt}: one dodge at rest");
        };
        assert!(
            (still - Vec2::new(-400.0, 0.0)).length() < 1e-2,
            "dt {dt}: the aim at rest: {still}"
        );
    }
}

#[test]
fn the_reload_sweep_reads_the_refill() {
    for dt in DTS {
        let (mut harness, breacher) = breacher(dt);
        let smg = |harness: &Harness| {
            let abilities = harness.world().get::<Abilities>(breacher).unwrap();
            (abilities.charges("smg"), abilities.refill_left("smg"))
        };
        harness.press_action("fire");
        let mut rounds = 0;
        for _ in 0..frames_for(4.0, dt) {
            if smg(&harness).0 == Some(0) {
                break;
            }
            harness.step(1);
            rounds += used(&harness, breacher, "smg");
        }
        harness.release_action("fire");
        assert_eq!(rounds, 24, "dt {dt}: the magazine");
        // From 1.6 after the last round, down each frame, to every round back.
        let first = smg(&harness).1.unwrap();
        assert!(
            first <= 1.6 && first >= 1.6 - dt - 1e-4,
            "dt {dt}: the sweep starts at the refill: {first}"
        );
        let (mut left, mut frames) = (first, 0);
        loop {
            harness.step(1);
            frames += 1;
            assert!(frames <= frames_for(2.0, dt), "dt {dt}: no reload");
            match smg(&harness) {
                (_, Some(now)) => {
                    assert!(
                        now < left,
                        "dt {dt}: the sweep runs down: {now} after {left}"
                    );
                    left = now;
                }
                (charges, None) => {
                    assert_eq!(charges, Some(24), "dt {dt}: every round back");
                    break;
                }
            }
        }
        let elapsed = frames as f32 * dt;
        assert!(
            (elapsed - first).abs() <= dt + 1e-4,
            "dt {dt}: back after {elapsed} s of {first}"
        );
    }
}

// 7.10c, Step 3: a dry fire on `no_charge` (SF6).

#[test]
fn a_dry_fire_clicks_on_no_charge() {
    for dt in DTS {
        let (mut harness, breacher) = breacher(dt);
        let clicks = |harness: &Harness| {
            harness
                .audio()
                .iter()
                .filter(|command| matches!(command, AudioCommand::Play { .. }))
                .count()
        };
        harness.press_action("fire");
        let mut rounds = 0;
        for _ in 0..frames_for(4.0, dt) {
            if rounds == 24 {
                break;
            }
            harness.step(1);
            rounds += used(&harness, breacher, "smg");
            assert_eq!(clicks(&harness), 0, "dt {dt}: no click while rounds remain");
        }
        assert_eq!(rounds, 24, "dt {dt}: the magazine");
        // Held through the reload: a click once the 0.1 s cooldown is out,
        // then each 0.25 s, the rule's `min_interval`.
        let mut heard = Vec::new();
        for frame in 0..frames_for(1.5, dt) {
            harness.step(1);
            assert_eq!(used(&harness, breacher, "smg"), 0, "dt {dt}: reloading");
            for _ in 0..clicks(&harness) {
                heard.push(frame);
            }
        }
        assert_eq!(heard.len(), 6, "dt {dt}: {heard:?}");
        // Fifteen steps apart, a frame's two steps rounding at dt 1/30.
        let steps = (dt * 60.0).round() as u32;
        assert!(
            heard
                .windows(2)
                .all(|pair| (14..=16).contains(&((pair[1] - pair[0]) * steps))),
            "dt {dt}: each 0.25 s: {heard:?}"
        );
    }
}

// 7.10c, Step 4: Static Front's lobber, its grenade's arc kept (S-53, S-186).

#[test]
fn a_lobbed_grenade_lands_on_the_breacher() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let breacher = spawn(&mut harness, "breacher", [300.0, 0.0]);
        spawn(&mut harness, "lobber", [0.0, 0.0]);
        let target = point_of(&harness, breacher);
        let mut thrown = None;
        for _ in 0..frames_for(1.5, dt) {
            harness.step(1);
            if let Some(&grenade) = tagged(&harness, "grenade").first() {
                thrown = Some(grenade);
                break;
            }
        }
        let grenade = thrown.unwrap_or_else(|| panic!("dt {dt}: a lob each second"));
        assert_eq!(
            harness
                .world()
                .get::<LinearMotion>(grenade)
                .unwrap()
                .acceleration(),
            Vec2::new(0.0, 600.0),
            "dt {dt}: its prefab's arc kept"
        );
        // 300 px at 375 px/s: a 0.8 s flight, 48 fixed steps, rising 48 px.
        let steps = (dt * 60.0).round() as u32;
        let mut highest = 0.0_f32;
        for _ in 0..48 / steps {
            harness.step(1);
            highest = highest.min(point_of(&harness, grenade).y);
        }
        let landed = point_of(&harness, grenade);
        assert!(
            (landed - target).length() < 0.5,
            "dt {dt}: on the breacher at its last step: {landed}"
        );
        assert!(highest < -45.0, "dt {dt}: an arc: {highest}");
    }
}

// 7.10c, Step 6: Static Front's cryo sprayer, a cone stopped by walls (SF30, S-15).

#[test]
fn the_cryo_sprayer_hits_the_drones_its_rays_reach() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "cryo_trooper", [0.0, 0.0]);
        // Seven rays at 0, ±4.7, ±9.3 and ±14 degrees along +x; the
        // bulkhead covers y 30 to 70 at x 150, across the upper ray.
        let near = spawn(&mut harness, "drone", [200.0, 10.0]);
        let far = spawn(&mut harness, "drone", [320.0, -30.0]);
        let walled = spawn(&mut harness, "drone", [260.0, 60.0]);
        spawn(&mut harness, "bulkhead", [150.0, 50.0]);
        harness.step(1);
        harness.press_action("fire");
        harness.step(1);
        harness.release_action("fire");
        let mut struck: Vec<Entity> = harness.events::<Struck>().map(|hit| hit.target).collect();
        struck.sort_by_key(|entity| entity.id());
        assert_eq!(
            struck,
            [near, far],
            "dt {dt}: each once, none behind the wall"
        );
        harness.step(frames_for(0.2, dt));
        let health = |entity: Entity| harness.world().get::<Health>(entity).unwrap().current();
        assert_eq!(
            [near, far, walled].map(health),
            [17.0, 17.0, 20.0],
            "dt {dt}: 3 each where the rays reach"
        );
    }
}

// 7.10c, Step 8: Static Front's lobber, its grenade's blast where it lands
// (S-73).

#[test]
fn the_lobbers_grenade_blasts_where_it_lands() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        // The floor's top at y 8, under the breacher the lob lands on.
        let floor = spawn(&mut harness, "floor", [300.0, 16.0]);
        spawn(&mut harness, "breacher", [300.0, 0.0]);
        let lobber = spawn(&mut harness, "lobber", [0.0, 0.0]);
        let near = spawn(&mut harness, "sandbag", [340.0, 0.0]);
        let far = spawn(&mut harness, "sandbag", [420.0, 0.0]);
        let mut hits = Vec::new();
        let mut collect = |harness: &Harness| {
            hits.extend(
                harness
                    .events::<Damaged>()
                    .filter(|hit| hit.entity == near || hit.entity == far)
                    .map(|hit| (hit.entity, hit.amount, hit.source)),
            );
        };
        let mut landed = None;
        for _ in 0..frames_for(2.5, dt) {
            harness.step(1);
            collect(&harness);
            if let Some(expired) = harness.events::<ProjectileExpired>().next().copied() {
                let played = harness
                    .audio()
                    .iter()
                    .filter(|command| matches!(command, AudioCommand::Play { .. }))
                    .count();
                landed = Some((expired, played));
                break;
            }
        }
        let (expired, played) = landed.unwrap_or_else(|| panic!("dt {dt}: the grenade lands"));
        // Past the breacher's point, on the floor's top.
        let at = expired.position;
        assert!(
            (at.y - 8.0).abs() < 1e-3 && at.x > 305.0 && at.x < 320.0,
            "dt {dt}: on the floor: {at}"
        );
        assert_eq!(
            expired.wall.and_then(|wall| wall.entity),
            Some(floor),
            "dt {dt}"
        );
        // Its look, the `expired` cue: a burst where it landed and a blip.
        let bursts = tagged(&harness, "burst");
        assert_eq!(bursts.len(), 1, "dt {dt}");
        assert!(
            (point_of(&harness, bursts[0]) - at).length() < 1e-3,
            "dt {dt}"
        );
        assert_eq!(played, 1, "dt {dt}: a blip");
        // Its blast, at the next step's resolve: 20 at 1 - d / 64 on the
        // near sandbag, from the lobber; the far one out of its reach.
        for _ in 0..2 {
            harness.step(1);
            collect(&harness);
        }
        let d = (Vec2::new(340.0, 0.0) - at).length();
        let want = 20.0 * (1.0 - d / 64.0);
        assert_eq!(hits.len(), 1, "dt {dt}: {hits:?}");
        assert_eq!((hits[0].0, hits[0].2), (near, Some(lobber)), "dt {dt}");
        assert!(
            (hits[0].1 - want).abs() < 1e-3,
            "dt {dt}: {hits:?} of {want}"
        );
        let health = |entity: Entity| harness.world().get::<Health>(entity).unwrap().current();
        assert!((health(near) - (40.0 - want)).abs() < 1e-3, "dt {dt}");
        assert_eq!(health(far), 40.0, "dt {dt}");
    }
}

// 7.10c, Step 5 (place-and-caps): a carrier's escorts, three at most (S-18).

#[test]
fn a_carrier_launches_no_more_than_its_cap() {
    use crate::kit::Spawner;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let carrier = spawn(&mut harness, "escort_carrier", [200.0, 100.0]);
        let remaining =
            |harness: &Harness| harness.world().get::<Spawner>(carrier).unwrap().remaining();
        // Due at 0.25, 0.5 and 0.75 s: three.
        harness.step(frames_for(0.9, dt));
        assert_eq!(tagged(&harness, "escort").len(), 3, "dt {dt}: three live");
        assert_eq!(remaining(&harness), Some(2), "dt {dt}");
        // The fourth, due at 1 s, refused while full and kept in the count.
        harness.step(frames_for(0.25, dt));
        assert_eq!(tagged(&harness, "escort").len(), 3, "dt {dt}: refused");
        assert_eq!(remaining(&harness), Some(2), "dt {dt}: kept");
        // Two destroyed, gone 0.1 s after: two more, then none.
        for escort in tagged(&harness, "escort").into_iter().take(2) {
            damage(harness.world_mut(), escort, 1.0);
        }
        harness.step(frames_for(1.0, dt));
        assert_eq!(tagged(&harness, "escort").len(), 3, "dt {dt}: two more");
        assert_eq!(remaining(&harness), Some(0), "dt {dt}: five in all");
        harness.step(frames_for(1.0, dt));
        assert_eq!(tagged(&harness, "escort").len(), 3, "dt {dt}: then none");
    }
}

// place-and-caps, Step 2: a sapper's mines, three at most (S-17, S-18).

#[test]
fn a_fourth_mine_is_refused_at_its_cap() {
    use crate::kit::{Used, use_ability};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let sapper = spawn(&mut harness, "sapper", [100.0, 100.0]);
        spawn(&mut harness, "wing", [300.0, 100.0]);
        harness.step(1);
        let blips = |harness: &Harness| {
            harness
                .audio()
                .iter()
                .filter(|command| matches!(command, AudioCommand::Play { .. }))
                .count()
        };
        for laid in 1..=3 {
            assert_eq!(
                use_ability(harness.world_mut(), sapper, "lay_mine"),
                Used::Used,
                "dt {dt}: mine {laid}"
            );
            harness.step(frames_for(0.3, dt));
        }
        assert_eq!(tagged(&harness, "claymore").len(), 3, "dt {dt}: three laid");
        assert_eq!(
            use_ability(harness.world_mut(), sapper, "lay_mine"),
            Used::Capped,
            "dt {dt}: the fourth"
        );
        assert!(
            harness
                .world()
                .get::<Abilities>(sapper)
                .unwrap()
                .ready("lay_mine"),
            "dt {dt}: nothing spent"
        );
        harness.step(1);
        assert_eq!(blips(&harness), 1, "dt {dt}: its blip");
        assert_eq!(tagged(&harness, "claymore").len(), 3, "dt {dt}");
    }
}

/// 7.10g: a missile drawn facing right turns back under its acceleration:
/// its facing turns it with the heading, and past the vertical its mirror
/// flips it so the art stays right side up.
#[test]
fn a_missile_turns_back_right_side_up() {
    use tungsten_core::components::SpriteFlip;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let missile = spawn(&mut harness, "missile", [0.0, 4000.0]);
        let seen = |harness: &Harness| {
            let world = harness.world();
            let heading = world.get::<Velocity>(missile).unwrap().0;
            let rotation = world.get::<Transform>(missile).unwrap().rotation;
            let flipped = world.get::<SpriteFlip>(missile).is_some_and(|flip| flip.0);
            (heading, Vec2::from_angle(rotation), flipped)
        };
        harness.step(frames_for(0.1, dt));
        let (heading, nose, flipped) = seen(&harness);
        assert!(heading.x > 0.0 && !flipped, "dt {dt}: outbound, unflipped");
        assert!(
            (nose - heading.normalize()).length() < 1e-3,
            "dt {dt}: turned to its heading"
        );
        harness.step(frames_for(0.9, dt));
        let (heading, nose, flipped) = seen(&harness);
        assert!(heading.x < 0.0 && flipped, "dt {dt}: back, flipped");
        assert!(nose.x > 0.0, "dt {dt}: right side up, not upside down");
        let mirrored = Vec2::new(-heading.x, heading.y).normalize();
        assert!(
            (Vec2::new(nose.x, -nose.y) - mirrored).length() < 1e-3,
            "dt {dt}: the flipped nose along the heading"
        );
    }
}

/// 7.10g: the stray drone flies off the arena's right edge; past the
/// `WorldBounds` it is killed, and its death policy takes it at once.
#[test]
fn a_drone_past_the_world_dies() {
    use crate::kit::WorldBounds;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .insert_resource(WorldBounds::new(Vec2::ZERO, Vec2::new(640.0, 360.0)));
        let drone = spawn(&mut harness, "stray_drone", [600.0, 100.0]);
        let mut killed_at = None;
        let mut last = Vec2::ZERO;
        for frame in 0..frames_for(1.0, dt) {
            harness.step(1);
            if let Some(position) = harness.world().get::<Position>(drone) {
                last = position.0;
            }
            if harness
                .events::<Damaged>()
                .any(|hit| hit.entity == drone && hit.killed)
            {
                killed_at = Some(frame);
                break;
            }
        }
        assert!(killed_at.is_some(), "dt {dt}: killed past the edge");
        assert!(last.x > 630.0, "dt {dt}: at the edge: {last}");
        harness.step(2);
        assert!(
            !harness.world().is_alive(drone),
            "dt {dt}: its policy took it"
        );
    }
}

/// 7.10g: the patrol sentry holds 1 s at each end of its beat: still for
/// its first second, out over the next, held at the far end its third,
/// and back.
#[test]
fn a_sentry_waits_at_each_end() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let sentry = spawn(&mut harness, "patrol_sentry", [0.0, 6000.0]);
        let x = |harness: &Harness| body_at(harness, sentry).x;
        harness.step(frames_for(0.9, dt));
        assert_eq!(x(&harness), 0.0, "dt {dt}: waiting at its start");
        harness.step(frames_for(0.6, dt));
        assert!(
            (x(&harness) - 60.0).abs() < 4.0,
            "dt {dt}: half way out: {}",
            x(&harness)
        );
        harness.step(frames_for(1.0, dt));
        assert!((x(&harness) - 120.0).abs() < 1e-3, "dt {dt}: arrived");
        harness.step(frames_for(0.4, dt));
        assert!((x(&harness) - 120.0).abs() < 1e-3, "dt {dt}: still waiting");
        harness.step(frames_for(0.4, dt));
        assert!(x(&harness) < 119.0, "dt {dt}: and back: {}", x(&harness));
    }
}

/// A turret's phases, which `two_turrets_cycle_half_a_second_apart` times.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Cycle {
    Charge,
    Fire,
}

/// 7.10g: the turrets charge 1 s and fire 0.5 s on timed transitions; the
/// second starts half a second into its charge, so it fires half a second
/// before the first, every cycle.
#[test]
fn two_turrets_cycle_half_a_second_apart() {
    use crate::kit::StateMachinePlugin;
    for dt in DTS {
        let cycle = StateMachinePlugin::<Cycle>::new("turret_cycle")
            .after(Cycle::Charge, 1.0, Cycle::Fire)
            .after(Cycle::Fire, 0.5, Cycle::Charge);
        let mut harness = recipe(GENRE, KitPlugins::set().with(cycle), dt);
        let first = spawn(&mut harness, "cycle_turret", [0.0, 7000.0]);
        let second = spawn(&mut harness, "cycle_turret", [100.0, 7000.0]);
        harness
            .world_mut()
            .insert(first, StateMachine::new(Cycle::Charge));
        harness
            .world_mut()
            .insert(second, StateMachine::new(Cycle::Charge).starting_at(0.5));
        let state = |harness: &Harness, turret| {
            harness
                .world()
                .get::<StateMachine<Cycle>>(turret)
                .unwrap()
                .state()
        };
        let mut fired = [Vec::new(), Vec::new()];
        let mut was = [Cycle::Charge; 2];
        for frame in 0..frames_for(4.0, dt) {
            harness.step(1);
            for (i, turret) in [first, second].into_iter().enumerate() {
                let now = state(&harness, turret);
                if now == Cycle::Fire && was[i] == Cycle::Charge {
                    fired[i].push(frame);
                }
                was[i] = now;
            }
        }
        let apart = frames_for(0.5, dt);
        assert_eq!(fired[0].len(), 2, "dt {dt}: {fired:?}");
        for (first_fired, second_fired) in fired[0].iter().zip(&fired[1]) {
            assert_eq!(first_fired - second_fired, apart, "dt {dt}: {fired:?}");
        }
        assert_eq!(
            fired[1][1] - fired[1][0],
            frames_for(1.5, dt),
            "dt {dt}: a 1.5 s cycle"
        );
    }
}

/// 7.10g: the charger's tell is a game's `state.charging` tag; its looks
/// show a ring that grows from a quarter of its size to its whole over the
/// tell's 0.5 s, and goes when the tag does.
#[test]
fn a_chargers_ring_grows_over_its_tell() {
    use tungsten_core::AnimationState;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let charger = spawn(&mut harness, "charger", [800.0, 3000.0]);
        let ring = |harness: &Harness| {
            harness
                .world()
                .query::<(&AnimationState, &Transform)>()
                .find(|(state, _)| state.animation_id == "charge_ring")
                .map(|(_, transform)| transform.scale.x)
        };
        let charging = |harness: &mut Harness, on: bool| {
            let tags = harness.world_mut().get_mut::<Tags>(charger).unwrap();
            if on {
                tags.insert("state.charging");
            } else {
                tags.remove("state.charging");
            }
        };
        harness.step(1);
        assert_eq!(ring(&harness), None, "dt {dt}: no tell, no ring");
        charging(&mut harness, true);
        harness.step(1);
        assert_eq!(ring(&harness), Some(0.25), "dt {dt}: from a quarter");
        harness.step(frames_for(0.2, dt));
        let grown = ring(&harness).unwrap();
        assert!(
            (grown - 0.55).abs() < 1e-3,
            "dt {dt}: 0.2 s of 0.5: {grown}"
        );
        harness.step(frames_for(0.3, dt));
        assert!(
            (ring(&harness).unwrap() - 1.0).abs() < 1e-4,
            "dt {dt}: whole"
        );
        harness.step(frames_for(0.5, dt));
        assert!(
            (ring(&harness).unwrap() - 1.0).abs() < 1e-4,
            "dt {dt}: held"
        );
        charging(&mut harness, false);
        harness.step(1);
        assert_eq!(ring(&harness), None, "dt {dt}: gone with the tag");
    }
}

/// 7.10g: the frigate's health bar sits over its point, its fill falling
/// with each hit, and goes with the frigate at its death.
#[test]
fn a_frigates_bar_falls_and_goes() {
    use tungsten_core::{Sprite, Visibility};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let white = super::register_sprite(&mut harness, "engine_white", 1, 1);
        let frigate = spawn(&mut harness, "frigate", [400.0, 3000.0]);
        let bar = |harness: &Harness| {
            let mut parts: Vec<(i32, Vec2, Vec2, bool)> = harness
                .world()
                .query::<(&Transform, &Sprite, &Visibility)>()
                .filter(|(_, sprite, _)| sprite.asset_id == white)
                .map(|(transform, sprite, visibility)| {
                    (
                        sprite.z_order,
                        transform.position,
                        transform.scale,
                        visibility.visible,
                    )
                })
                .collect();
            parts.sort_by_key(|part| part.0);
            parts
        };
        harness.step(1);
        let parts = bar(&harness);
        assert_eq!(parts.len(), 2, "dt {dt}: a back and a fill");
        assert!(parts.iter().all(|part| part.3), "dt {dt}: shown");
        // No sprite: centred over its point, 6 px over it, 6 tall.
        assert_eq!(parts[0].1, Vec2::new(368.0, 2988.0), "dt {dt}");
        assert_eq!(parts[1].2, Vec2::new(62.0, 4.0), "dt {dt}: full");
        damage(harness.world_mut(), frigate, 10.0);
        harness.step(1);
        assert_eq!(bar(&harness)[1].2, Vec2::new(31.0, 4.0), "dt {dt}: half");
        damage(harness.world_mut(), frigate, 10.0);
        let mut frames = 0;
        while !bar(&harness).is_empty() {
            assert!(frames < 4, "dt {dt}: the bar goes with its frigate");
            harness.step(1);
            frames += 1;
        }
        assert!(!harness.world().is_alive(frigate), "dt {dt}");
    }
}

// 7.18, Step 2: rigs as data (SF29).

#[test]
fn the_pointmans_camera_leads_its_aim_by_96_px() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let pointman = spawn(&mut harness, "pointman", [640.0, 360.0]);
        spawn(&mut harness, "turret", [1040.0, 360.0]);
        harness.step(1);
        let lead = |harness: &Harness| {
            let frame = harness.world().resource::<CameraController>().frame();
            frame.lead.unwrap() - frame.anchor.unwrap()
        };
        assert_eq!(
            harness.world().resource::<CameraController>().winner(),
            Some(pointman)
        );
        let first = lead(&harness);
        assert!(
            first.x > 0.0 && first.x < 48.0 && first.y.abs() < 1e-3,
            "dt {dt}: eased in toward the turret: {first}"
        );
        harness.step(frames_for(1.0, dt));
        let led = lead(&harness);
        assert!(
            (led - Vec2::new(96.0, 0.0)).length() < 0.5,
            "dt {dt}: 96 px along its aim: {led}"
        );
        // The view keeps the led point centred, ahead of the pointman.
        let frame = harness.world().resource::<CameraController>().frame();
        let centre = frame.corner + frame.size * 0.5;
        let ahead = centre - drawn_at(&harness, pointman);
        assert!(
            (ahead - Vec2::new(96.0, 0.0)).length() < 0.5,
            "dt {dt}: {ahead}"
        );
        // The aim swings up; the lead follows, never past 96.
        let turret = tagged(&harness, "turret")[0];
        harness
            .world_mut()
            .get_mut::<Transform>(turret)
            .unwrap()
            .position = Vec2::new(640.0, -40.0);
        for _ in 0..frames_for(1.0, dt) {
            harness.step(1);
            assert!(lead(&harness).length() <= 96.0 + 1e-3, "dt {dt}");
        }
        let led = lead(&harness);
        assert!(
            (led - Vec2::new(0.0, -96.0)).length() < 1.0,
            "dt {dt}: up at the turret: {led}"
        );
    }
}

// 7.13c, Step 1: a frag grenade's blast, about half its damage at its edge
// and its thrower spared.

#[test]
fn a_frag_grenade_spares_its_thrower_and_keeps_half_at_its_edge() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        // The floor's top at y 8; the grenade dropped onto it, thrown by a
        // sandbag beside where it lands.
        spawn(&mut harness, "floor", [300.0, 16.0]);
        let thrower = spawn(&mut harness, "sandbag", [320.0, 0.0]);
        let near = spawn(&mut harness, "sandbag", [340.0, 0.0]);
        let edge = spawn(&mut harness, "sandbag", [362.0, 8.0]);
        let grenade = spawn(&mut harness, "frag_grenade", [300.0, -40.0]);
        harness.world_mut().insert(grenade, Source::new(thrower));
        let mut landed = None;
        for _ in 0..frames_for(1.5, dt) {
            harness.step(1);
            if let Some(expired) = harness.events::<ProjectileExpired>().next().copied() {
                landed = Some(expired.position);
                break;
            }
        }
        let at = landed.unwrap_or_else(|| panic!("dt {dt}: the grenade lands"));
        assert!((at.y - 8.0).abs() < 1e-3, "dt {dt}: on the floor: {at}");
        // Its blast in the step it landed: 20 by 1 - 0.5 d / 64, and no
        // more two steps on.
        harness.step(2);
        let world = harness.world();
        let lost = |entity| 40.0 - world.get::<Health>(entity).unwrap().current();
        let share = |x: f32, y: f32| 1.0 - 0.5 * (Vec2::new(x, y) - at).length() / 64.0;
        assert_eq!(lost(thrower), 0.0, "dt {dt}: its thrower spared");
        for (entity, x, y) in [(near, 340.0, 0.0), (edge, 362.0, 8.0)] {
            assert!(
                (lost(entity) - 20.0 * share(x, y)).abs() < 1e-3,
                "dt {dt}: at {x}: {}",
                lost(entity)
            );
        }
        assert!(
            (0.5..0.52).contains(&share(362.0, 8.0)),
            "dt {dt}: about half at its edge"
        );
    }
}

/// What the deck's spawn gives its instance in the navigation recipe.
#[derive(Debug, Clone, Copy)]
struct OnDeck;

/// 8.2's first plan: the rifleman walks the deck's open middle toward the
/// breacher; a blast rebuilds two plates across its way, its navigator
/// searches again and it goes round the cover to arrive.
#[test]
fn a_rifleman_finds_a_way_round_a_new_wall() {
    use crate::kit::{NavGrids, Navigator};
    use tungsten_core::TilemapRegistry;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
            .unwrap();
        let breacher = spawn(&mut harness, "breacher", [464.0, 160.0]);
        let rifleman = spawn(&mut harness, "rifleman", [48.0, 160.0]);
        harness.step(frames_for(0.5, dt));
        assert_eq!(
            body_at(&harness, rifleman).y,
            160.0,
            "dt {dt}: down the middle"
        );
        let searched = harness.world().resource::<NavGrids>().searches();
        // The blast: plates rebuilt at column 8, rows 4 and 5.
        let registry = harness.world_mut().resource_mut::<TilemapRegistry>();
        for row in [4, 5] {
            assert!(registry.set_tile("deck", 0, 8, row, 0), "dt {dt}");
        }
        let mut off_middle: f32 = 0.0;
        for _ in 0..frames_for(10.0, dt) {
            harness.step(1);
            off_middle = off_middle.max((body_at(&harness, rifleman).y - 160.0).abs());
            if harness
                .world()
                .get::<Navigator>(rifleman)
                .unwrap()
                .arrived()
            {
                break;
            }
        }
        let navigator = harness.world().get::<Navigator>(rifleman).unwrap();
        assert!(navigator.arrived(), "dt {dt}");
        assert!(
            harness.world().resource::<NavGrids>().searches() > searched,
            "dt {dt}: searched again"
        );
        assert!(
            off_middle > 32.0,
            "dt {dt}: round the new wall, {off_middle}"
        );
        let apart = body_at(&harness, rifleman).distance(point_of(&harness, breacher));
        assert!(apart <= 6.0, "dt {dt}: {apart}");
    }
}

/// 8.2's first plan: the rifleman heads for the breacher through the
/// bulkhead's blast door; the door jams shut, its path through the door
/// searches again, and it goes the long way, under the bulkhead's foot.
#[test]
fn a_jammed_blast_door_turns_the_rifleman_the_long_way() {
    use crate::kit::{Flags, NavGrids, Navigator};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
            .unwrap();
        let door = tagged(&harness, "blast_door")[0];
        let breacher = spawn(&mut harness, "breacher", [464.0, 160.0]);
        let rifleman = spawn(&mut harness, "rifleman", [48.0, 160.0]);
        harness.step(frames_for(0.5, dt));
        let searched = harness.world().resource::<NavGrids>().searches();
        // Open unless its own flag `jammed` is set.
        harness
            .world_mut()
            .insert(door, Flags::new().with("jammed"));
        let mut lowest: f32 = 0.0;
        for _ in 0..frames_for(10.0, dt) {
            harness.step(1);
            lowest = lowest.max(body_at(&harness, rifleman).y);
            if harness
                .world()
                .get::<Navigator>(rifleman)
                .unwrap()
                .arrived()
            {
                break;
            }
        }
        assert!(
            harness
                .world()
                .get::<Navigator>(rifleman)
                .unwrap()
                .arrived(),
            "dt {dt}"
        );
        assert!(
            harness.world().resource::<NavGrids>().searches() > searched,
            "dt {dt}"
        );
        // Row 9, under the bulkhead, starts at y 288.
        assert!(lowest > 288.0, "dt {dt}: the long way, lowest {lowest}");
        let apart = body_at(&harness, rifleman).distance(point_of(&harness, breacher));
        assert!(apart <= 6.0, "dt {dt}: {apart}");
    }
}

/// 8.2's first plan, PS-18's flow fields: three hounds, flowing navigators
/// after the breacher, share one field round the bulkhead, the blast door
/// jammed, through its foot, and close on the breacher, the first arriving
/// and the others queued behind it.
#[test]
fn the_hounds_flow_round_the_bulkhead_to_the_breacher() {
    use crate::kit::{Flags, NavGrids, Navigator};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
            .unwrap();
        let door = tagged(&harness, "blast_door")[0];
        harness
            .world_mut()
            .insert(door, Flags::new().with("jammed"));
        let breacher = spawn(&mut harness, "breacher", [464.0, 160.0]);
        let hounds: Vec<Entity> = [48.0, 112.0, 208.0]
            .into_iter()
            .map(|y| spawn(&mut harness, "hound", [48.0, y]))
            .collect();
        let mut lowest = [0.0_f32; 3];
        for _ in 0..frames_for(10.0, dt) {
            harness.step(1);
            for (low, &hound) in lowest.iter_mut().zip(&hounds) {
                *low = low.max(body_at(&harness, hound).y);
            }
        }
        // Bodies, they queue up the last cells behind the first, which
        // arrives; each within three body lengths.
        let mut arrived = 0;
        for (i, &hound) in hounds.iter().enumerate() {
            let navigator = harness.world().get::<Navigator>(hound).unwrap();
            arrived += usize::from(navigator.arrived());
            assert!(
                lowest[i] > 288.0,
                "dt {dt}: hound {i} round the foot, {}",
                lowest[i]
            );
            let apart = body_at(&harness, hound).distance(point_of(&harness, breacher));
            assert!(apart <= 72.0, "dt {dt}: hound {i} {apart}");
        }
        assert!(arrived >= 1, "dt {dt}: the first arrives");
        assert_eq!(
            harness.world().resource::<NavGrids>().fields(),
            1,
            "dt {dt}"
        );
    }
}

/// 8.2's first plan, S-6: the strider, a walker with a hop on the floor,
/// hops the sandbag in its way, a dynamic body, and walks on past it.
#[test]
fn a_strider_hops_the_sandbag() {
    use crate::kit::{Ahead, Walker};
    use tungsten_core::physics::{Collider, RigidBodyBundle};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        // The floor's top at 292.
        spawn(&mut harness, "floor", [0.0, 300.0]);
        let bag = spawn(&mut harness, "sandbag", [200.0, 284.0]);
        // The sandbag on a dynamic body, as a game's sandbags fall.
        harness.world_mut().insert_bundle(
            bag,
            RigidBodyBundle::dynamic(
                Position(Vec2::new(200.0, 284.0)),
                Collider::aabb(Vec2::splat(8.0)),
            ),
        );
        let strider = spawn(&mut harness, "strider", [50.0, 280.0]);
        let mut hopped = false;
        for _ in 0..frames_for(4.0, dt) {
            harness.step(1);
            hopped |= harness.world().get::<Walker>(strider).unwrap().ahead() == Some(Ahead::Hop);
        }
        assert!(hopped, "dt {dt}");
        let at = body_at(&harness, strider);
        assert!(
            at.x > body_at(&harness, bag).x + 20.0,
            "dt {dt}: past it, {at}"
        );
    }
}

/// 8.2's first plan, P8-9: the sentry post, a perceiver whose cues set the
/// game's `alarm` flag on `spotted`, raises it once the breacher walks
/// within its 400 px.
#[test]
fn a_sentry_spotting_the_breacher_raises_the_alarm() {
    use crate::kit::Flags;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "sentry_post", [100.0, 100.0]);
        let breacher = spawn(&mut harness, "breacher", [900.0, 100.0]);
        harness.step(frames_for(0.5, dt));
        assert!(!harness.world().resource::<Flags>().has("alarm"), "dt {dt}");
        harness.world_mut().get_mut::<Position>(breacher).unwrap().0 = Vec2::new(300.0, 100.0);
        harness.step(frames_for(0.3, dt));
        assert!(harness.world().resource::<Flags>().has("alarm"), "dt {dt}");
    }
}

/// 8.2's first plan, P8-9's sharing and noise: the rifleman, at its post,
/// spots the breacher and tells the gunner 200 px off, past its own 240 px sight,
/// whose `told` goal walks it to where the breacher was seen, till it sees
/// it itself; the rifleman's shout, a 600 px noise on `spotted`, reaches a
/// gunner 540 px off, past the telling's 320, who walks toward it.
#[test]
fn a_rifleman_tells_the_squad_and_a_far_trooper_hears_the_shot() {
    use crate::kit::{Navigator, Perception, Sense};
    let goal = |harness: &Harness, entity: Entity| {
        harness
            .world()
            .get::<Navigator>(entity)
            .unwrap()
            .goal_point()
    };
    let memory = |harness: &Harness, entity: Entity| -> Vec<(Option<Entity>, Vec2, Sense)> {
        harness
            .world()
            .get::<Perception>(entity)
            .unwrap()
            .memory()
            .iter()
            .map(|record| (record.target(), record.point(), record.sense()))
            .collect()
    };
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let rifleman = spawn(&mut harness, "rifleman", [100.0, 100.0]);
        // It holds its post.
        harness
            .world_mut()
            .get_mut::<Navigator>(rifleman)
            .unwrap()
            .set_on(false);
        let near = spawn(&mut harness, "gunner", [100.0, 300.0]);
        let far = spawn(&mut harness, "gunner", [100.0, 640.0]);
        let breacher = spawn(&mut harness, "breacher", [300.0, 100.0]);
        harness.step(frames_for(0.1, dt));
        let seen_at = Vec2::new(300.0, 100.0);
        assert!(
            memory(&harness, near).contains(&(Some(breacher), seen_at, Sense::Told)),
            "dt {dt}: told, {:?}",
            memory(&harness, near)
        );
        assert_eq!(goal(&harness, near), Some(seen_at), "dt {dt}");
        let far_memory = memory(&harness, far);
        assert_eq!(far_memory.len(), 1, "dt {dt}: {far_memory:?}");
        let (source, shout, sense) = far_memory[0];
        assert_eq!((source, sense), (Some(rifleman), Sense::Heard), "dt {dt}");
        assert_eq!(shout, Vec2::new(100.0, 100.0), "dt {dt}");
        assert_eq!(goal(&harness, far), Some(shout), "dt {dt}");
        let start = body_at(&harness, far);
        harness.step(frames_for(1.0, dt));
        let walked = start.distance(shout) - body_at(&harness, far).distance(shout);
        assert!(walked > 100.0, "dt {dt}: walked {walked} toward it");
        harness.step(frames_for(1.0, dt));
        let at = body_at(&harness, near);
        assert!(at.distance(seen_at) <= 12.0, "dt {dt}: near at {at}");
        assert_eq!(memory(&harness, near)[0].2, Sense::Seen, "dt {dt}");
    }
}

/// Sexton's step 8f: a sweeper hears a marksman's shot past its sight and
/// walks to where it rang out by its behaviour's own `go`; the marksman
/// seen on the way, its mind turns to a behaviour with no `go`, and it
/// stands and fights from there.
#[test]
fn a_sweeper_walks_to_the_shot_it_heard_and_breaks_off_to_fight() {
    use crate::kit::{Navigator, Perception, Sense};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let sweeper = spawn(&mut harness, "sweeper", [0.0, 0.0]);
        let marksman = spawn(&mut harness, "marksman", [600.0, 0.0]);
        let runs = |harness: &Harness| {
            let world = harness.world();
            let on = world.get::<Navigator>(sweeper).unwrap().is_on();
            let mind = world.get::<Mind>(sweeper).unwrap();
            (mind.behaviour().map(str::to_owned), on)
        };
        let sees = |harness: &Harness| {
            let perception = harness.world().get::<Perception>(sweeper).unwrap();
            perception.sees(marksman)
        };
        harness.step(frames_for(0.5, dt));
        assert_eq!(runs(&harness), (None, false), "dt {dt}: all quiet");
        harness.tap_action("fire");
        harness.step(frames_for(1.2, dt));
        let perception = harness.world().get::<Perception>(sweeper).unwrap();
        let heard = perception.freshest().expect("the shot");
        assert_eq!(heard.sense(), Sense::Heard, "dt {dt}");
        assert_eq!(heard.point(), Vec2::new(600.0, 0.0), "dt {dt}");
        assert_eq!(runs(&harness), (Some("sweep".to_owned()), true), "dt {dt}");
        let mut met = false;
        for _ in 0..frames_for(4.0, dt) {
            harness.step(1);
            met |= sees(&harness);
            if met && runs(&harness).0.as_deref() == Some("stand_and_fight") {
                break;
            }
        }
        let fights = (Some("stand_and_fight".to_owned()), false);
        assert_eq!(runs(&harness), fights, "dt {dt}: it breaks off");
        let from = body_at(&harness, sweeper);
        assert!(from.x > 340.0 && from.x < 480.0, "dt {dt}: met at {from}");
        harness.step(frames_for(1.5, dt));
        assert_eq!(runs(&harness), fights, "dt {dt}");
        let walked = body_at(&harness, sweeper).distance(from);
        assert!(walked <= 1.0, "dt {dt}: it stands: {walked}");
    }
}

/// 8.2's second plan: a trooper short on rounds weighs the ammo crate's
/// advert by its `rounds` through a curve, walks to the crate's spot,
/// uses it as a press would, and its `interacted` cue resupplies it; full
/// again, the crate no longer draws it.
#[test]
fn a_trooper_short_on_rounds_resupplies_at_the_crate() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let crate_ = spawn(&mut harness, "ammo_crate", [300.0, 100.0]);
        let trooper = spawn(&mut harness, "trooper", [100.0, 100.0]);
        harness.step(1);
        assert_eq!(
            harness.world().get::<Mind>(trooper).unwrap().behaviour(),
            None,
            "dt {dt}: full on rounds, the crate draws nothing"
        );
        harness
            .world_mut()
            .get_mut::<Stats>(trooper)
            .unwrap()
            .set_base("rounds", 0.1);
        crate::kit::rethink(harness.world_mut(), trooper);
        harness.step(1);
        let held = reservation_of(harness.world(), trooper).expect("the crate's place");
        assert_eq!(
            (held.object(), held.advert()),
            (crate_, "resupply"),
            "dt {dt}"
        );
        let mut resupplied = false;
        for _ in 0..frames_for(3.0, dt) {
            harness.step(1);
            if harness
                .world()
                .get::<Effects>(trooper)
                .is_some_and(|effects| effects.has("resupplied"))
            {
                resupplied = true;
                break;
            }
        }
        assert!(resupplied, "dt {dt}: used, its cue resupplies it");
        assert!(
            body_at(&harness, trooper).distance(Vec2::new(300.0, 120.0)) <= 8.0,
            "dt {dt}: at the spot: {}",
            body_at(&harness, trooper)
        );
        harness.step(2);
        let rounds = harness.world().get::<Stats>(trooper).unwrap().get("rounds");
        assert_eq!(rounds, Some(1.0), "dt {dt}: clamped full");
        assert_eq!(
            harness.world().get::<Mind>(trooper).unwrap().behaviour(),
            None,
            "dt {dt}: full, it stands"
        );
        assert_eq!(reservation_of(harness.world(), trooper), None, "dt {dt}");
    }
}

/// The cover points the troopers hold, by trooper.
fn cover_held(harness: &Harness, troopers: &[Entity]) -> Vec<Option<Vec2>> {
    troopers
        .iter()
        .map(|&trooper| {
            reservation_of(harness.world(), trooper)
                .filter(|held| held.advert() == "cover")
                .map(|held| held.spot())
        })
        .collect()
}

/// 8.2's second plan: three troopers on the deck see the breacher and
/// each takes its own cover point, a place beside a plate that blocks the
/// line to it.
#[test]
fn three_troopers_take_three_cover_points_from_the_breacher() {
    use crate::kit::cover_points;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
            .unwrap();
        let breacher = spawn(&mut harness, "breacher", [16.0, 176.0]);
        let troopers: Vec<Entity> = [[272.0, 112.0], [272.0, 144.0], [272.0, 176.0]]
            .into_iter()
            .map(|at| spawn(&mut harness, "trooper", at))
            .collect();
        let mut held = Vec::new();
        for _ in 0..frames_for(3.0, dt) {
            harness.step(1);
            held = cover_held(&harness, &troopers);
            if held.iter().all(Option::is_some) {
                break;
            }
        }
        let spots: Vec<Vec2> = held
            .iter()
            .map(|spot| spot.expect("a point each"))
            .collect();
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                assert_ne!(a, b, "dt {dt}: three distinct points");
            }
        }
        let at = point_of(&harness, breacher);
        for (&trooper, spot) in troopers.iter().zip(&spots) {
            assert!(
                cover_points(harness.world(), trooper, at, 256.0).contains(spot),
                "dt {dt}: {spot} blocks the line to the breacher"
            );
        }
    }
}

/// 8.2's second plan: a trooper in cover loses it when a blast clears the
/// plate beside it, and takes another point.
#[test]
fn a_broken_cover_cell_sends_its_trooper_to_another() {
    use crate::kit::MindCounts;
    use tungsten_core::{EMPTY_TILE, TilemapRegistry};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
            .unwrap();
        spawn(&mut harness, "breacher", [16.0, 176.0]);
        let trooper = spawn(&mut harness, "trooper", [272.0, 176.0]);
        let mut first = None;
        for _ in 0..frames_for(4.0, dt) {
            harness.step(1);
            let mind = harness.world().get::<Mind>(trooper).unwrap();
            if mind.behaviour() == Some("take_cover") && mind.step() == Some(1) {
                first = cover_held(&harness, &[trooper])[0];
                break;
            }
        }
        let first = first.expect("in cover");
        // The blast clears the block beside its cell: each plate joined to
        // one beside it.
        let (col, row) = ((first.x / 32.0) as i64, (first.y / 32.0) as i64);
        let registry = harness.world_mut().resource_mut::<TilemapRegistry>();
        let plate = |registry: &TilemapRegistry, (c, r): (i64, i64)| {
            let (Ok(c), Ok(r)) = (u32::try_from(c), u32::try_from(r)) else {
                return false;
            };
            registry
                .get("deck")
                .and_then(|map| map.tile_at(0, c, r))
                .is_some_and(|tile| tile >= 0)
        };
        let beside = |(c, r): (i64, i64)| [(c - 1, r), (c + 1, r), (c, r - 1), (c, r + 1)];
        let mut block: Vec<(i64, i64)> = beside((col, row))
            .into_iter()
            .filter(|&cell| plate(registry, cell))
            .collect();
        let mut at = 0;
        while at < block.len() && block.len() < 16 {
            for next in beside(block[at]) {
                if !block.contains(&next) && plate(registry, next) {
                    block.push(next);
                }
            }
            at += 1;
        }
        assert!(!block.is_empty(), "dt {dt}: a plate beside {first}");
        for &(c, r) in &block {
            assert!(registry.set_tile("deck", 0, c as u32, r as u32, EMPTY_TILE));
        }
        let mut second = None;
        for _ in 0..frames_for(3.0, dt) {
            harness.step(1);
            second = cover_held(&harness, &[trooper])[0].filter(|spot| *spot != first);
            if second.is_some() {
                break;
            }
        }
        assert!(second.is_some(), "dt {dt}: another point");
        assert!(
            harness.world().resource::<MindCounts>().lost() >= 1,
            "dt {dt}: its cover lost"
        );
    }
}

/// Squad `id`'s board.
fn board_of<'h>(harness: &'h Harness, id: &str) -> &'h crate::kit::SquadBoard {
    harness
        .world()
        .resource::<crate::kit::Squads>()
        .board(id)
        .expect("a board")
}

/// 8.14's first plan: the `hostile` layer spreads 160 px of influence
/// about the breacher, and the wary trooper's mind scores each cover point
/// by 1 less the layer's level there. From the same post the trooper takes
/// the nearest cover, 143 px from the breacher and under its influence, and
/// the wary trooper the next, 160 px off and out of it.
#[test]
fn a_trooper_scores_cover_out_of_hostile_influence() {
    use crate::kit::{cover_points, influence_at};
    for dt in DTS {
        let [(plain, under), (wary, out)] = ["trooper", "wary_trooper"].map(|prefab| {
            let mut harness = recipe(GENRE, KitPlugins::set(), dt);
            harness
                .world_mut()
                .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
                .unwrap();
            let breacher = spawn(&mut harness, "breacher", [16.0, 176.0]);
            let trooper = spawn(&mut harness, prefab, [176.0, 112.0]);
            let spot = into_cover(&mut harness, &[trooper], 3.0, dt)[0];
            let at = point_of(&harness, breacher);
            assert!(
                cover_points(harness.world(), trooper, at, 256.0).contains(&spot),
                "dt {dt}: the {prefab}'s {spot} blocks the line"
            );
            (spot, influence_at(harness.world(), "hostile", spot))
        });
        assert!(
            under > 0.0,
            "dt {dt}: the trooper's {plain} lies under the breacher's influence"
        );
        assert_ne!(plain, wary, "dt {dt}");
        assert_eq!(
            out, 0.0,
            "dt {dt}: the wary trooper's {wary} lies out of it"
        );
    }
}

/// Steps until every one of `troopers` holds a cover point, at most
/// `seconds`: their spots.
fn into_cover(harness: &mut Harness, troopers: &[Entity], seconds: f32, dt: f32) -> Vec<Vec2> {
    let mut held = Vec::new();
    for _ in 0..frames_for(seconds, dt) {
        harness.step(1);
        held = cover_held(harness, troopers);
        if held.iter().all(Option::is_some) {
            break;
        }
    }
    held.into_iter()
        .map(|spot| spot.expect("a point each"))
        .collect()
}

/// 8.2's second plan, the simulation design's §17 check: squad A sees the
/// breacher and takes cover through adverts of one place: three distinct
/// places, each its point's only reservation, each blocking the line.
#[test]
fn the_squad_takes_cover_through_adverts_of_capacity_one() {
    use crate::kit::{Reservations, cover_points};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
            .unwrap();
        let breacher = spawn(&mut harness, "breacher", [16.0, 176.0]);
        let squad: Vec<Entity> = [[272.0, 112.0], [272.0, 144.0], [272.0, 176.0]]
            .into_iter()
            .map(|at| spawn(&mut harness, "trooper_a", at))
            .collect();
        let spots = into_cover(&mut harness, &squad, 3.0, dt);
        let board = board_of(&harness, "a");
        assert_eq!(board.members(), squad.as_slice(), "dt {dt}");
        assert_eq!(
            board.threat().and_then(|threat| threat.target()),
            Some(breacher),
            "dt {dt}"
        );
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                assert_ne!(a, b, "dt {dt}: three distinct places");
            }
        }
        assert_eq!(
            harness.world().resource::<Reservations>().len(),
            3,
            "dt {dt}: one holder a point"
        );
        let at = point_of(&harness, breacher);
        for (&trooper, spot) in squad.iter().zip(&spots) {
            assert!(
                cover_points(harness.world(), trooper, at, 256.0).contains(spot),
                "dt {dt}: {spot} blocks the line"
            );
        }
    }
}

/// The angle in degrees at `at` between the lines to `from` and `to`.
fn angle_at(at: Vec2, from: Vec2, to: Vec2) -> f32 {
    (from - at).angle_to(to - at).abs().to_degrees()
}

/// 8.2's second plan: squad A's flanker weighs only points past 60° off
/// the line from the breacher to the squad's centre, and takes one.
#[test]
fn a_flanker_takes_a_point_past_sixty_degrees_off_the_squads_line() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
            .unwrap();
        let breacher = spawn(&mut harness, "breacher", [240.0, 144.0]);
        spawn(&mut harness, "trooper_a", [368.0, 144.0]);
        spawn(&mut harness, "trooper_a", [368.0, 176.0]);
        let flanker = spawn(&mut harness, "flanker", [400.0, 176.0]);
        let spot = into_cover(&mut harness, &[flanker], 3.0, dt)[0];
        let at = point_of(&harness, breacher);
        let centre = board_of(&harness, "a").centre();
        let off = angle_at(at, centre, spot);
        assert!(off > 60.0, "dt {dt}: {spot} is {off}° off the squad's line");
    }
}

/// 8.2's second plan: squad B loses two of three: its morale falls to 0.2,
/// under its 0.3, it breaks, and its survivor, routed, falls back to the
/// rally post.
#[test]
fn squad_b_breaks_after_two_losses_and_falls_back_to_its_rally() {
    use crate::kit::{Effects, kill};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
            .unwrap();
        let rally = spawn(&mut harness, "rally_post", [400.0, 304.0]);
        spawn(&mut harness, "breacher", [16.0, 176.0]);
        let squad: Vec<Entity> = [[272.0, 112.0], [272.0, 144.0], [272.0, 176.0]]
            .into_iter()
            .map(|at| spawn(&mut harness, "trooper_b", at))
            .collect();
        into_cover(&mut harness, &squad, 3.0, dt);
        kill(harness.world_mut(), squad[0]);
        kill(harness.world_mut(), squad[1]);
        harness.step(2);
        let board = board_of(&harness, "b");
        assert_eq!((board.losses(), board.broken()), (2, true), "dt {dt}");
        assert!(
            (board.morale() - 0.2).abs() < 1e-6,
            "dt {dt}: {}",
            board.morale()
        );
        let survivor = squad[2];
        let mut fell_back = false;
        for _ in 0..frames_for(6.0, dt) {
            harness.step(1);
            let held = reservation_of(harness.world(), survivor);
            if held.as_ref().is_some_and(|held| held.object() == rally)
                && body_at(&harness, survivor).distance(point_of(&harness, rally)) <= 8.0
            {
                fell_back = true;
                break;
            }
        }
        assert!(fell_back, "dt {dt}: at the rally post");
        let world = harness.world();
        assert!(world.get::<Effects>(survivor).unwrap().has("routed"));
        assert!(world.get::<Tags>(survivor).unwrap().has("squad.routed"));
    }
}

/// 8.2's second plan: an EMP jams squad A for 3 s: its minds hold, its
/// troopers stand where they were, and they go on once it wears off.
#[test]
fn a_jammed_squad_holds_until_the_jam_wears_off() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness
            .world_mut()
            .spawn_room("deck", Vec2::ZERO, &(OnDeck,))
            .unwrap();
        spawn(&mut harness, "breacher", [16.0, 176.0]);
        let squad: Vec<Entity> = [[272.0, 112.0], [272.0, 144.0], [272.0, 176.0]]
            .into_iter()
            .map(|at| spawn(&mut harness, "trooper_a", at))
            .collect();
        // Once they are on their way to cover, the jam.
        for _ in 0..frames_for(3.0, dt) {
            harness.step(1);
            if squad.iter().all(|&trooper| {
                harness.world().get::<Mind>(trooper).unwrap().behaviour() == Some("take_cover")
            }) {
                break;
            }
        }
        for &trooper in &squad {
            EffectRequest::new(trooper, DataRef::by_id("jammed")).queue(harness.world_mut());
        }
        harness.step(2);
        let held: Vec<Vec2> = squad
            .iter()
            .map(|&trooper| body_at(&harness, trooper))
            .collect();
        assert!(
            squad
                .iter()
                .all(|&trooper| harness.world().get::<Mind>(trooper).unwrap().is_held()),
            "dt {dt}: held"
        );
        harness.step(frames_for(2.5, dt));
        for (&trooper, at) in squad.iter().zip(&held) {
            assert_eq!(body_at(&harness, trooper), *at, "dt {dt}: it stands");
        }
        harness.step(frames_for(2.0, dt));
        assert!(
            squad
                .iter()
                .any(|&trooper| !harness.world().get::<Mind>(trooper).unwrap().is_held()),
            "dt {dt}: the jam wore off"
        );
        let moved = squad
            .iter()
            .zip(&held)
            .any(|(&trooper, at)| body_at(&harness, trooper).distance(*at) > 4.0);
        assert!(moved, "dt {dt}: on to cover again");
    }
}

// Redo 8.2's third plan, Step 1: the scattergun's fan and its kick.

/// The heading in degrees of each velocity in `velocities`, sorted.
fn headings(velocities: &[Vec2]) -> Vec<f32> {
    let mut headings: Vec<f32> = velocities
        .iter()
        .map(|velocity| velocity.y.atan2(velocity.x).to_degrees())
        .collect();
    headings.sort_by(f32::total_cmp);
    headings
}

#[test]
fn the_scattergun_fans_eight_pellets_and_kicks_its_holder_back() {
    use crate::kit::KitRng;

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().insert_resource(KitRng::seeded(5));
        let scatterer = spawn(&mut harness, "scatterer", [0.0, 0.0]);
        spawn(&mut harness, "wing", [200.0, 0.0]);
        harness.step(1);
        harness.press_action("fire");
        harness.step(1);
        harness.release_action("fire");
        assert_eq!(used(&harness, scatterer, "scattergun"), 1, "dt {dt}");
        let pellets = velocities(&harness, "pellet");
        assert_eq!(pellets.len(), 8, "dt {dt}: {pellets:?}");
        assert!(
            pellets
                .iter()
                .all(|velocity| (velocity.length() - 700.0).abs() < 1e-2),
            "dt {dt}: {pellets:?}"
        );
        // Eight across 20° about the aim at the wing, each turned by its
        // draw within 4° either side.
        let fan = headings(&pellets);
        assert!(
            fan.iter().all(|heading| heading.abs() <= 14.0 + 1e-3) && fan[7] - fan[0] > 12.0,
            "dt {dt}: {fan:?}"
        );
        // The −120 impulse pushes it back against its aim.
        harness.step(frames_for(0.2, dt));
        let x = point_of(&harness, scatterer).x;
        assert!(x < -5.0, "dt {dt}: kicked back to {x}");
    }
}

// Redo 8.2's third plan, Step 2: the pulse carbine's burst, bloom, kick
// and reload, and the minigun's spin-up.

/// The rounds tagged `tag`, the farthest along first: each one's heading in
/// degrees.
fn headings_by_reach(harness: &Harness, tag: &str) -> Vec<f32> {
    let mut rounds: Vec<(f32, f32)> = tagged(harness, tag)
        .iter()
        .map(|&round| {
            let velocity = harness
                .world()
                .get::<LinearMotion>(round)
                .unwrap()
                .velocity();
            (
                point_of(harness, round).x,
                velocity.y.atan2(velocity.x).to_degrees(),
            )
        })
        .collect();
    rounds.sort_by(|a, b| b.0.total_cmp(&a.0));
    rounds.into_iter().map(|(_, heading)| heading).collect()
}

#[test]
fn the_pulse_carbine_bursts_three_and_reloads_its_magazine() {
    use crate::kit::Abilities;

    let charges = |harness: &Harness, carbineer: Entity| {
        harness
            .world()
            .get::<Abilities>(carbineer)
            .unwrap()
            .charges("pulse_carbine")
    };
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let carbineer = spawn(&mut harness, "carbineer", [0.0, 0.0]);
        spawn(&mut harness, "wing", [300.0, 0.0]);
        harness.step(1);
        harness.press_action("fire");
        harness.step(1);
        harness.release_action("fire");
        // One use: three runs 0.08 s apart, a charge each.
        harness.step(frames_for(0.25, dt));
        let fan = headings_by_reach(&harness, "pulse_round");
        assert_eq!(fan.len(), 3, "dt {dt}: {fan:?}");
        assert_eq!(charges(&harness, carbineer), Some(21), "dt {dt}");
        // The bloom: the first run along the aim at the wing, each later
        // one widened by 1.5° a run, less what it recovered.
        assert!(
            fan[0].abs() < 1e-3
                && fan[1].abs() <= 1.5 + 1e-3
                && fan[2].abs() <= 3.0 + 1e-3
                && fan[1..].iter().any(|heading| heading.abs() > 1e-4),
            "dt {dt}: {fan:?}"
        );
        // Each run's −40 impulse kicked it back.
        let x = point_of(&harness, carbineer).x;
        assert!(x < -1.0, "dt {dt}: kicked back to {x}");
        // Its `reload` slot, on `interact`, empties the magazine; 1.6 s on,
        // it is full.
        harness.press_action("interact");
        harness.step(1);
        harness.release_action("interact");
        assert_eq!(charges(&harness, carbineer), Some(0), "dt {dt}: emptied");
        harness.press_action("fire");
        harness.step(1);
        harness.release_action("fire");
        assert_eq!(
            used(&harness, carbineer, "pulse_carbine"),
            0,
            "dt {dt}: refused while reloading"
        );
        harness.step(frames_for(1.4, dt));
        assert_eq!(charges(&harness, carbineer), Some(0), "dt {dt}: reloading");
        harness.step(frames_for(0.3, dt));
        assert_eq!(charges(&harness, carbineer), Some(24), "dt {dt}: full");
    }
}

/// Sexton's step 8, an ability's `blocked_by`: the jam that holds a squad
/// locks a carbine too. Its trigger, held down through the 3 s, fires
/// nothing and keeps the magazine whole, then fires as the jam clears.
#[test]
fn a_jammed_carbine_refuses_its_trigger_until_it_clears() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let carbineer = spawn(&mut harness, "carbineer", [0.0, 0.0]);
        spawn(&mut harness, "wing", [300.0, 0.0]);
        let charges = |harness: &Harness| {
            let abilities = harness.world().get::<Abilities>(carbineer).unwrap();
            abilities.charges("pulse_carbine")
        };
        let jammed = |harness: &Harness| {
            let tags = harness.world().get::<Tags>(carbineer).unwrap();
            tags.has("status.jammed")
        };
        EffectRequest::new(carbineer, DataRef::by_id("jammed")).queue(harness.world_mut());
        harness.step(1);
        assert!(jammed(&harness), "dt {dt}");
        harness.press_action("fire");
        let mut frames = 0;
        while jammed(&harness) {
            assert_eq!(used(&harness, carbineer, "pulse_carbine"), 0, "dt {dt}");
            assert_eq!(charges(&harness), Some(24), "dt {dt}: none spent");
            harness.step(1);
            frames += 1;
            assert!(frames < frames_for(4.0, dt), "dt {dt}: a 3 s jam");
        }
        assert!(frames >= frames_for(2.8, dt), "dt {dt}: {frames} frames");
        // Held still, it fires within two frames of the jam's end.
        let mut fired = used(&harness, carbineer, "pulse_carbine");
        for _ in 0..2 {
            harness.step(1);
            fired += used(&harness, carbineer, "pulse_carbine");
        }
        assert!(fired > 0, "dt {dt}: cleared, it fires");
        assert!(charges(&harness) < Some(24), "dt {dt}");
    }
}

#[test]
fn the_minigun_spins_up_before_its_first_round() {
    use crate::kit::Abilities;

    let held = |harness: &Harness, gunner: Entity| {
        harness
            .world()
            .get::<Abilities>(gunner)
            .unwrap()
            .held_for("minigun")
            .unwrap()
    };
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let gunner = spawn(&mut harness, "minigunner", [0.0, 0.0]);
        spawn(&mut harness, "wing", [300.0, 0.0]);
        harness.step(1);
        harness.press_action("fire");
        let mut first = None;
        for frame in 1..=frames_for(1.0, dt) {
            harness.step(1);
            if first.is_none() && used(&harness, gunner, "minigun") > 0 {
                first = Some(frame);
            }
        }
        // Its first round once the slot has been down 0.6 s, to a frame.
        let first = first.expect("it fired");
        let due = frames_for(0.6, dt);
        assert!(first.abs_diff(due) <= 1, "dt {dt}: frame {first} for {due}");
        let spun = held(&harness, gunner);
        assert!((spun - 1.0).abs() <= dt + 1e-3, "dt {dt}: held {spun}");
        // A release starts it over: half a second held again fires nothing.
        harness.release_action("fire");
        harness.step(1);
        assert_eq!(held(&harness, gunner), 0.0, "dt {dt}");
        harness.press_action("fire");
        let mut again = 0;
        for _ in 0..frames_for(0.5, dt) {
            harness.step(1);
            again += used(&harness, gunner, "minigun");
        }
        assert_eq!(again, 0, "dt {dt}: spinning up again");
        harness.step(frames_for(0.2, dt));
        assert!(!velocities(&harness, "pulse_round").is_empty(), "dt {dt}");
    }
}

// Redo 8.2's third plan, Step 3: the ricochet round's chain.

#[test]
fn a_ricochet_round_chains_through_three_drones() {
    use crate::kit::{Used, use_ability};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let ricocheter = spawn(&mut harness, "ricocheter", [0.0, 0.0]);
        let drones: Vec<Entity> = [[150.0, 0.0], [230.0, 60.0], [310.0, 0.0], [390.0, 60.0]]
            .into_iter()
            .map(|at| spawn(&mut harness, "drone", at))
            .collect();
        harness.step(1);
        assert_eq!(
            use_ability(harness.world_mut(), ricocheter, "ricochet"),
            Used::Used
        );
        let mut struck = Vec::new();
        for _ in 0..frames_for(1.5, dt) {
            harness.step(1);
            struck.extend(
                harness
                    .events::<Struck>()
                    .map(|hit| (hit.entity, hit.target)),
            );
        }
        // One round: the nearest drone, then its two chains, each to the
        // nearest drone left within 160 px; with none left it ends, and
        // the fourth drone is never struck.
        let targets: Vec<Entity> = struck.iter().map(|&(_, target)| target).collect();
        assert_eq!(targets, drones[..3], "dt {dt}: {struck:?}");
        assert!(
            struck.iter().all(|&(round, _)| round == struck[0].0),
            "dt {dt}: one round"
        );
        assert!(tagged(&harness, "ricochet_round").is_empty(), "dt {dt}");
    }
}

// Redo 8.2's third plan, Step 4: a round's hit that stops its target.

/// The heavy round's `hit` cue stops the plated drone it pierces for 0.1 s
/// from the next step while the round flies on; the drone's invulnerability
/// window waits out the stop and keeps its 0.25 s, ending 0.1 s after the
/// window of a twin hit by hand in the same frame.
#[test]
fn a_heavy_round_stops_a_plated_drone_and_its_window_keeps_its_length() {
    use crate::kit::{Used, stopped, use_ability};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let gunner = spawn(&mut harness, "heavy_gunner", [0.0, 0.0]);
        let drone = spawn(&mut harness, "plated_drone", [150.0, 0.0]);
        let twin = spawn(&mut harness, "plated_drone", [-300.0, 200.0]);
        harness.step(1);
        assert_eq!(
            use_ability(harness.world_mut(), gunner, "heavy_shot"),
            Used::Used
        );
        let mut frames = 0;
        while !harness.events::<Damaged>().any(|hit| hit.entity == drone) {
            harness.step(1);
            frames += 1;
            assert!(frames < 60, "dt {dt}: the round struck");
        }
        damage(harness.world_mut(), twin, 5.0);
        let round = tagged(&harness, "heavy_round");
        assert_eq!(round.len(), 1, "dt {dt}: it pierced on");
        let open = |harness: &Harness, entity: Entity| {
            harness
                .world()
                .get::<Health>(entity)
                .unwrap()
                .is_invulnerable()
        };
        // At two steps a frame, the hit's frame can run the stop's first.
        let mut stopped_frames = u32::from(stopped(harness.world(), drone));
        let mut closed = [None, None];
        for frame in 0..frames_for(1.0, dt) {
            harness.step(1);
            if stopped(harness.world(), drone) {
                stopped_frames += 1;
                assert!(open(&harness, drone), "dt {dt}: open through the stop");
                assert!(!stopped(harness.world(), round[0]), "dt {dt}");
            }
            for (closed, entity) in closed.iter_mut().zip([drone, twin]) {
                if closed.is_none() && !open(&harness, entity) {
                    *closed = Some(frame);
                }
            }
        }
        assert_eq!(stopped_frames, frames_for(0.1, dt), "dt {dt}");
        let [Some(drone_closed), Some(twin_closed)] = closed else {
            panic!("dt {dt}: both windows close: {closed:?}");
        };
        // At two steps a frame, the twin's hit by hand can land a step
        // after the round's.
        let lag = drone_closed - twin_closed;
        let stop = frames_for(0.1, dt);
        assert!(
            lag == stop || (dt > 1.0 / 60.0 && lag + 1 == stop),
            "dt {dt}: closed {lag} frames after the twin's"
        );
        assert!(
            twin_closed + 1 >= frames_for(0.25, dt),
            "dt {dt}: the twin's whole window, {twin_closed}"
        );
    }
}

/// 8.2's third plan: the player in the vault's zone starts its waves and
/// sets the game's `vault.locked`, which shuts the blast door; three waves
/// of drones come from the two pads in turn, each half a second after the
/// last is gone; `waves_cleared` clears the flag, the door opens, and the
/// vault's zone goes.
#[test]
fn a_vault_locks_runs_three_waves_and_opens_on_waves_cleared() {
    use super::teleport;
    use crate::kit::{Condition, Door, Flags};
    use tungsten_core::physics::{Collider, RigidBodyBundle};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let pads = [
            spawn(&mut harness, "spawn_pad", [400.0, 100.0]),
            spawn(&mut harness, "spawn_pad", [500.0, 100.0]),
        ]
        .map(|pad| point_of(&harness, pad));
        let vault = spawn(&mut harness, "vault", [300.0, 300.0]);
        // The blast door, here shut while the game's `vault.locked` is set.
        let door = spawn(&mut harness, "blast_door", [600.0, 268.0]);
        harness.world_mut().insert(
            door,
            Door::new(Condition::not(Condition::flag("vault.locked").for_game())),
        );
        let player = harness
            .world_mut()
            .spawn_with((Tags::new(["team.player"]),));
        harness.world_mut().insert_bundle(
            player,
            RigidBodyBundle::kinematic(
                Position(Vec2::new(100.0, 300.0)),
                Collider::aabb(Vec2::splat(8.0)),
            ),
        );
        let open = |harness: &Harness| harness.world().get::<Door>(door).unwrap().is_open();
        let locked = |harness: &Harness| harness.world().resource::<Flags>().has("vault.locked");
        harness.step(frames_for(0.5, dt));
        assert!(tagged(&harness, "vault_drone").is_empty(), "dt {dt}");
        assert!(open(&harness) && !locked(&harness), "dt {dt}");

        teleport(&mut harness, player, Vec2::new(300.0, 300.0));
        // The player kills each drone the frame it is seen; the door stays
        // shut while any lives.
        let mut at_pads = [0; 2];
        for _ in 0..frames_for(4.0, dt) {
            harness.step(1);
            for drone in tagged(&harness, "vault_drone") {
                if harness.world().get::<Health>(drone).unwrap().is_dead() {
                    continue;
                }
                assert!(!open(&harness) && locked(&harness), "dt {dt}: locked");
                let at = point_of(&harness, drone);
                let pad = pads.iter().position(|&pad| pad == at);
                at_pads[pad.unwrap_or_else(|| panic!("dt {dt}: off the pads at {at}"))] += 1;
                assert_eq!(damage(harness.world_mut(), drone, 100.0), Hit::Killed);
            }
        }
        assert_eq!(at_pads, [4, 4], "dt {dt}: eight drones, the pads in turn");
        let started = traced_steps(&harness, vault, "wave_started");
        let cleared = traced_steps(&harness, vault, "wave_cleared");
        assert_eq!((started.len(), cleared.len()), (3, 3), "dt {dt}");
        // Each wave half a second, thirty fixed steps, after the last's
        // clear.
        for k in 0..2 {
            assert_eq!(
                started[k + 1] - cleared[k],
                30,
                "dt {dt}: {started:?} {cleared:?}"
            );
        }
        assert_eq!(
            traced_steps(&harness, vault, "waves_cleared"),
            [cleared[2]],
            "dt {dt}"
        );
        assert!(open(&harness) && !locked(&harness), "dt {dt}: open again");
        assert!(!harness.world().is_alive(vault), "dt {dt}: its zone gone");
    }
}

/// 8.14's first plan: under a step cap of two, the AI's level of detail
/// on, the three troopers in view take their first choices before the
/// three far past its edge, though the far ones lead the world's order.
#[test]
fn under_a_step_cap_near_troopers_choose_before_far_ones() {
    use crate::kit::{AiBand, AiBudget, AiDetail, ExplainRecord, KitExplain, ai_band};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let world = harness.world_mut();
        world.insert_resource(AiDetail::new());
        world.insert_resource(AiBudget::new().with_cap(2));
        world.insert_resource(KitExplain::with_capacity(1024));
        let mut troopers = |x: f32| -> Vec<Entity> {
            [100.0, 160.0, 220.0]
                .into_iter()
                .map(|y| spawn(&mut harness, "trooper", [x, y]))
                .collect()
        };
        // Spawned first, 1,720 px past the view's right edge.
        let far = troopers(3000.0);
        let near = troopers(200.0);
        harness.step(frames_for(1.0, dt));
        let mut first = Vec::new();
        for record in harness.world().resource::<KitExplain>().records() {
            if let ExplainRecord::Choice(choice) = record
                && !first.contains(&choice.entity)
            {
                first.push(choice.entity);
            }
        }
        let expected: Vec<Entity> = near.iter().chain(&far).copied().collect();
        assert_eq!(
            first, expected,
            "dt {dt}: near first, each in the world's order"
        );
        assert_eq!(
            (
                ai_band(harness.world(), near[0]),
                ai_band(harness.world(), far[0])
            ),
            (AiBand::Near, AiBand::Far),
            "dt {dt}"
        );
    }
}

/// 8.14's first plan: four troopers whose `wedge` takes a slot in their
/// source's formation fall in behind their leader as it marches east, and
/// hold the wedge through its turn south: one trooper a slot, each by its
/// slot's point and behind the leader along its heading.
#[test]
fn a_squad_holds_its_wedge_behind_its_leader() {
    use crate::kit::slot_of;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let lead = spawn(&mut harness, "wedge_lead", [300.0, 300.0]);
        let troopers: Vec<Entity> = [
            [200.0, 200.0],
            [220.0, 420.0],
            [120.0, 260.0],
            [140.0, 380.0],
        ]
        .into_iter()
        .map(|at| {
            let trooper = spawn(&mut harness, "wedge_trooper", at);
            harness.world_mut().insert(trooper, Source::new(lead));
            trooper
        })
        .collect();
        let hold = |harness: &Harness, heading: Vec2| {
            let ahead = body_at(harness, lead);
            let mut slots = Vec::new();
            for &trooper in &troopers {
                let held = slot_of(harness.world(), trooper)
                    .unwrap_or_else(|| panic!("dt {dt}: {trooper:?} holds no slot"));
                assert_eq!(held.anchor(), lead, "dt {dt}");
                slots.push(held.slot());
                let at = body_at(harness, trooper);
                assert!(
                    at.distance(held.point()) < 12.0,
                    "dt {dt}: {at} off its slot {} heading {heading}",
                    held.point()
                );
                assert!(
                    (at - ahead).dot(heading) < -24.0,
                    "dt {dt}: {at} behind {ahead} heading {heading}"
                );
            }
            slots.sort_unstable();
            assert_eq!(slots, [0, 1, 2, 3], "dt {dt}: one trooper a slot");
        };
        harness
            .world_mut()
            .get_mut::<TopDownMover>(lead)
            .unwrap()
            .set_direction(Vec2::X);
        harness.step(frames_for(3.0, dt));
        hold(&harness, Vec2::X);
        harness
            .world_mut()
            .get_mut::<TopDownMover>(lead)
            .unwrap()
            .set_direction(Vec2::Y);
        harness.step(frames_for(2.5, dt));
        hold(&harness, Vec2::Y);
    }
}

/// 8.14's second plan, factions: the blue picket's sight sees and its aim
/// takes only what it holds hostile, so it remembers the red runner and not
/// the blue one, and aims past the nearer blue runner at the red.
#[test]
fn a_picket_sees_only_the_hostile() {
    use crate::kit::{Perception, Stance, hostile, stance};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let picket = spawn(&mut harness, "picket", [100.0, 100.0]);
        let blue = spawn(&mut harness, "blue_runner", [140.0, 130.0]);
        let red = spawn(&mut harness, "red_runner", [220.0, 100.0]);
        harness.step(frames_for(0.5, dt));
        let world = harness.world();
        assert_eq!(stance(world, picket, blue), Stance::Friendly, "dt {dt}");
        assert!(hostile(world, picket, red), "dt {dt}");
        let perception = world.get::<Perception>(picket).unwrap();
        assert!(perception.sees(red), "dt {dt}: hostile");
        assert!(!perception.sees(blue), "dt {dt}: its own faction");
        assert_eq!(perception.memory().len(), 1, "dt {dt}");
        let aim = world.get::<Aim>(picket).unwrap();
        assert_eq!(
            aim.target_entity(),
            Some(red),
            "dt {dt}: past the nearer blue runner"
        );
    }
}

/// 8.14's second plan, threat: the red spotter's table, closeness on for
/// those it holds hostile, ranks the nearest of three blue runners first
/// while they stand within its reach, and its entries halve each second
/// once they leave, until none is left.
#[test]
fn a_spotter_ranks_the_nearest_runner() {
    use crate::kit::{ThreatTable, TopDownMover};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let spotter = spawn(&mut harness, "spotter", [320.0, 240.0]);
        let runners: Vec<Entity> = [[320.0, 0.0], [600.0, 240.0], [40.0, 240.0]]
            .iter()
            .map(|&at| spawn(&mut harness, "blue_runner", at))
            .collect();
        // Movers here, so the index takes the runners as its members.
        for &runner in &runners {
            harness.world_mut().insert(runner, TopDownMover::new(150.0));
        }
        harness.step(frames_for(0.5, dt));
        let levels = |harness: &Harness| -> Vec<f32> {
            let table = harness.world().get::<ThreatTable>(spotter).unwrap();
            runners.iter().map(|&runner| table.level(runner)).collect()
        };
        assert_eq!(levels(&harness), vec![0.0; 3], "dt {dt}: beyond its reach");
        // They enter together, 140, 40 and 90 px out.
        for (&runner, at) in runners
            .iter()
            .zip([[320.0, 100.0], [360.0, 240.0], [230.0, 240.0]])
        {
            super::teleport(&mut harness, runner, Vec2::from(at));
        }
        harness.step(frames_for(1.0, dt));
        let held = levels(&harness);
        let table = harness.world().get::<ThreatTable>(spotter).unwrap();
        assert_eq!(
            table.top().map(|(top, _)| top),
            Some(runners[1]),
            "dt {dt}: the nearest first, {held:?}"
        );
        assert!(
            held[1] > held[2] && held[2] > held[0] && held[0] > 0.0,
            "dt {dt}: {held:?}"
        );
        // They leave: each entry halves in a second, then goes.
        for (&runner, at) in runners
            .iter()
            .zip([[320.0, -400.0], [900.0, 240.0], [-300.0, 240.0]])
        {
            super::teleport(&mut harness, runner, Vec2::from(at));
        }
        harness.step(frames_for(1.0, dt));
        let fading = levels(&harness);
        for (now, before) in fading.iter().zip(&held) {
            assert!(
                (now - before * 0.5).abs() < 0.02 * before,
                "dt {dt}: {fading:?} from {held:?}"
            );
        }
        harness.step(frames_for(8.0, dt));
        let table = harness.world().get::<ThreatTable>(spotter).unwrap();
        assert_eq!(table.entries().count(), 0, "dt {dt}: all gone");
    }
}
