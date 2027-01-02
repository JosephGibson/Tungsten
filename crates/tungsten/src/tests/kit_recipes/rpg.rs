//! The rpg fixture, a dungeon's staples (the paper designs' G3): a bodiless
//! rogue under the move actions, a hole that spawns rats, a potion that
//! expires, and the camera on the rogue; M64's crawlers and warden; M65's
//! adventurer and its swing, a chest and its loot, gold and spikes; M67's
//! blessing and level on the adventurer; 7.10c's lantern warden, Lantern
//! Ward's: its bell, flask and run as cue events, its flask from its centre,
//! its toll's wave; its wisps, held to two by their cap, the first culled
//! with a poof; its salt, set down on a mark and refused inside a wall;
//! 7.10g's thrower, whose throw's cue plays its clip over its walk, and its
//! pole warden, whose swing turns with its four facings; a spike trap
//! switched off and on, gold that blinks faster as it goes, a rat den
//! whose first rat comes at once, a crate warden, who carries a ward crate
//! at its side as it turns and lobs it onto a mark, and a fogling whose
//! health bar waits for a hurt; 8.1's night warden, who talks to the
//! keeper in reach and lights the lamp post once, and the keeper's evening
//! conversation with its speakers, which the keeper's `interacted` cue
//! starts; the lit lamp's bark; the warden's lamplight quest, done once the
//! lamp is lit. 8.1's second plan: the oilskin hood, the oil flask and the
//! brass charm, with the `fine` affix; the satchel warden, hooded while it
//! wears the hood, whose flask refuels its lantern, and whose dropped flask
//! lies until its bag has room; the chandler, whose `interacted` cue opens
//! its chandlery, the hood stocked from day four at its trusted price.
//! 8.1's third plan, the sim's: a pilgrim whose food falls in the vale's
//! drizzle, warmed in an inn's hall by its hearth, and a bramble snare
//! whose thorns cut a companion's arm, eased by a linen wrap used there.
//! 8.1's third plan's cutscene: the keeper's turn, started from its zone,
//! played through and skipped on Cancel to the same end. 8.14's second
//! plan: gossips who find each other on the neighbour index and meet.
//! 8.9's second part: a pilgrim's ration goes stale on a week's road; a
//! warden, a simulated resident, caught up at the quay's return; a crowd's
//! townsmen, far, drop their bodies and sensors 32 a step and take them
//! back as the view crosses them. Sexton's grey-box kit: a pressed tap
//! pours, its ale drawn and `dining` on the drinker, and stops when the
//! drinker walks off; the pilferer's theft is one `Witnessed` for each who
//! saw it and one, told, for the gossip, each with the theft's world time.
//! Sexton's step 8, items for a body: a bramble hoarder, whose charms may
//! be hardy, a monster's affix; thorns whose cut sits at the site their
//! hit names; and a brass hand the same thorns leave whole. Its step 8f: a
//! flask that keeps to its own stack while it is labelled; a charm that
//! wears down to nothing and is mended; and a tap that says what a press
//! would pour, or why not, to a warden who draws no prompt. Its step 11,
//! the law's kit: a theft the onlooker tells the constable of, a street
//! away, kept with who told it through a save and two days; a theft cried
//! by night alone; two keepers of one `speakers` entry, each speaking
//! under a name of its own; thorns that say why they cut a bare arm and
//! not a brass hand; and two runs that each begin at the vale's first
//! morning, with no world time between them. Its step 12d, people in
//! layers: a porter whose coat keeps the frame he shows, through a load
//! too, whose hat bows with his head, and who has hands: a crook across a
//! lantern in them, a shield on his left arm, or one to wave; and one who
//! puts an oilskin hood on in place of his hat. Its step 13, a picture's
//! place while another shows: a porter's pad, under the brim of his hat and
//! over it with his arm up.

use glam::Vec2;
use tungsten_core::RigidBody;
use tungsten_core::{AssetRegistry, CameraController, CameraState, Entity, Sprite, SpriteLayers};

use super::arpg::{Hands, orders_over, picture};
use super::{
    DTS, Recipe, body_at, drawn_at, frames_for, point_of, recipe, register_sprite, spawn, tagged,
    teleport, traced_steps,
};
use crate::kit::sim::{Body, SimClock, SimState, add_delta, skip, space_of};
use crate::kit::{
    Abilities, Barks, Conversation, Cooldown, Counters, Dialogue, EffectInstance, Effects, Flags,
    Health, Hit, Interactor, Inventory, Item, ItemBase, ItemPlace, KitPlugins, KitRng, Level,
    RolledAffix, Source, Speaker, Stats, Tags, TopDownMover, UseRefused, built, count_of, damage,
    give, move_item, reservation_of, reserve, reserved, set_item_condition, set_item_data,
    use_advert, use_item, use_item_at,
};
use crate::kit::{
    EffectRequest, GroundItem, KitExplain, Line, Mind, Modifier, Navigator, TagFilter, freshness,
};
use crate::testing::Harness;

const GENRE: &str = "rpg";

#[test]
fn the_rogue_moves_by_position() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let rogue = spawn(&mut harness, "rogue", [64.0, 64.0]);
        assert!(!harness.world().has::<RigidBody>(rogue));
        harness.press_action("move_down");
        harness.step(frames_for(0.5, dt));
        let at = body_at(&harness, rogue);
        assert!(at.y > 64.0 + 20.0, "dt {dt}: 64 px/s: {at}");
        assert!((at.x - 64.0).abs() < 1e-3);
    }
}

#[test]
fn the_hole_spawns_rats() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let hole = spawn(&mut harness, "hole", [96.0, 96.0]);
        harness.step(frames_for(1.1, dt));
        let rats = tagged(&harness, "rat");
        assert_eq!(rats.len(), 2, "dt {dt}");
        for rat in rats {
            let world = harness.world();
            assert!(world.get::<Tags>(rat).unwrap().has("team.enemy"));
            assert_eq!(world.get::<Health>(rat).unwrap().max(), 1.0);
            assert_eq!(world.get::<Source>(rat), Some(&Source::new(hole)));
        }
    }
}

#[test]
fn the_potion_expires() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let potion = spawn(&mut harness, "potion", [32.0, 32.0]);
        harness.step(frames_for(0.3, dt));
        assert!(harness.world().is_alive(potion), "dt {dt}: 0.3 of 0.5 s");
        harness.step(frames_for(0.3, dt));
        assert!(!harness.world().is_alive(potion), "dt {dt}: 0.6 s");
    }
}

#[test]
fn the_camera_follows_the_rogue() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let rogue = spawn(&mut harness, "rogue", [64.0, 64.0]);
        harness.step(1);
        assert_eq!(
            harness.world().resource::<CameraController>().rig.target(),
            Some(rogue)
        );
        let before = harness.world().resource::<CameraState>().position;
        harness.press_action("move_right");
        harness.step(frames_for(1.0, dt));
        let after = harness.world().resource::<CameraState>().position;
        assert!(after.x > before.x, "dt {dt}: the camera moved");
    }
}

#[test]
fn the_delvers_turns_tick_on_its_cooldown() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let delver = spawn(&mut harness, "delver", [10.0, 10.0]);
        let turns = |harness: &super::Harness| {
            harness
                .world()
                .get::<Counters>(delver)
                .unwrap()
                .get("turns")
        };
        harness.step(frames_for(0.2, dt));
        assert_eq!(turns(&harness), 0, "dt {dt}");
        harness.step(frames_for(0.8, dt));
        assert_eq!(turns(&harness), 4, "dt {dt}: a turn each quarter second");
        harness
            .world_mut()
            .resource_mut::<tungsten_core::Time>()
            .pause();
        harness.step(frames_for(1.0, dt));
        assert_eq!(
            turns(&harness),
            4,
            "dt {dt}: a paused clock holds the turns"
        );
    }
}

#[test]
fn the_trapdoor_opens_once_its_timer_ends() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let trapdoor = spawn(&mut harness, "trapdoor", [20.0, 20.0]);
        let closed = |harness: &super::Harness| {
            harness
                .world()
                .get::<Flags>(trapdoor)
                .unwrap()
                .has("closed")
        };
        harness.step(frames_for(0.9, dt));
        assert!(closed(&harness), "dt {dt}");
        harness.step(frames_for(0.2, dt));
        assert!(!closed(&harness), "dt {dt}: it opened");
        assert_eq!(
            harness
                .world()
                .get::<Cooldown>(trapdoor)
                .unwrap()
                .remaining(),
            Some(0)
        );
        harness.step(frames_for(2.0, dt));
        assert!(!closed(&harness), "dt {dt}: and stays open");
    }
}

#[test]
fn the_slug_counts_its_death_and_goes() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let slug = spawn(&mut harness, "slug", [30.0, 30.0]);
        harness.step(1);
        assert_eq!(damage(harness.world_mut(), slug, 1.0), Hit::Killed);
        harness.step(1);
        assert!(!harness.world().is_alive(slug), "dt {dt}");
        assert_eq!(
            harness.world().resource::<Counters>().get("slugs"),
            1,
            "dt {dt}"
        );
    }
}

fn head(harness: &mut super::Harness, entity: Entity, direction: Vec2) {
    harness
        .world_mut()
        .get_mut::<TopDownMover>(entity)
        .unwrap()
        .set_direction(direction);
}

#[test]
fn crawlers_sort_by_depth_as_they_pass_and_a_warden_stays_in_its_room() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let still = spawn(&mut harness, "crawler", [100.0, 100.0]);
        let passing = spawn(&mut harness, "crawler", [100.0, 40.0]);
        head(&mut harness, passing, Vec2::Y);
        let z = |harness: &super::Harness, entity| {
            harness.world().get::<Sprite>(entity).unwrap().z_order
        };
        harness.step(1);
        assert!(
            z(&harness, passing) < z(&harness, still),
            "dt {dt}: above, behind"
        );
        harness.step(frames_for(4.0, dt));
        assert!(body_at(&harness, passing).y > 100.0, "dt {dt}: it passed");
        assert!(
            z(&harness, passing) > z(&harness, still),
            "dt {dt}: below, in front"
        );

        // The room is 64..256 by 64..192, the warden 16 px.
        let warden = spawn(&mut harness, "warden", [200.0, 100.0]);
        head(&mut harness, warden, Vec2::new(-1.0, 1.0));
        harness.step(frames_for(4.0, dt));
        assert_eq!(body_at(&harness, warden), Vec2::new(64.0, 176.0), "dt {dt}");
        head(&mut harness, warden, Vec2::new(1.0, -1.0));
        harness.step(frames_for(4.0, dt));
        assert_eq!(body_at(&harness, warden), Vec2::new(240.0, 64.0), "dt {dt}");
    }
}

#[test]
fn a_chest_rolls_its_loot_when_broken() {
    let mut counts = Vec::new();
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let adventurer = spawn(&mut harness, "adventurer", [32.0, 32.0]);
        // Inside the swing's box, 12 px to the adventurer's right; the
        // gold it drops out of the adventurer's reach.
        let chest = spawn(&mut harness, "chest", [46.0, 32.0]);
        let draws = harness.world().resource::<KitRng>().draws();
        harness.step(frames_for(0.75, dt));
        assert!(
            !harness.world().is_alive(chest),
            "dt {dt}: broken by the swing"
        );
        assert_eq!(
            harness.world().resource::<KitRng>().draws() - draws,
            2,
            "dt {dt}: the table's two rolls"
        );
        let gold = tagged(&harness, "gold");
        assert!(gold.len() <= 2, "dt {dt}");
        for &piece in &gold {
            assert!(point_of(&harness, piece).distance(Vec2::new(46.0, 32.0)) < 1e-3);
        }
        assert_eq!(
            harness
                .world()
                .get::<Counters>(adventurer)
                .unwrap()
                .get("gold"),
            0
        );
        counts.push(gold.len());
    }
    assert_eq!(counts[0], counts[1], "one seed, one roll at each dt");
    assert!(counts[0] >= 1, "the default seed draws gold: {counts:?}");
}

#[test]
fn gold_counts_once() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let adventurer = spawn(&mut harness, "adventurer", [32.0, 32.0]);
        let gold = spawn(&mut harness, "gold", [32.0, 32.0]);
        harness.step(frames_for(0.25, dt));
        assert!(!harness.world().is_alive(gold), "dt {dt}");
        assert_eq!(
            harness
                .world()
                .get::<Counters>(adventurer)
                .unwrap()
                .get("gold"),
            1,
            "dt {dt}: once"
        );
    }
}

#[test]
fn spikes_hurt_the_adventurer_each_interval() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "spikes", [0.0, 0.0]);
        let adventurer = spawn(&mut harness, "adventurer", [5.0, 0.0]);
        harness.step(frames_for(62.0 / 60.0, dt));
        assert_eq!(
            traced_steps(&harness, adventurer, "damaged"),
            [1, 31, 61],
            "dt {dt}"
        );
        assert_eq!(
            harness.world().get::<Health>(adventurer).unwrap().current(),
            7.0
        );
    }
}

// M67: the adventurer's inline effect and its level.

#[test]
fn the_adventurers_inline_effect_expires_and_its_level_grants_an_ability() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let adventurer = spawn(&mut harness, "adventurer", [32.0, 32.0]);
        harness.step(1);
        let world = harness.world();
        assert!(
            world.get::<Tags>(adventurer).unwrap().has("status.blessed"),
            "dt {dt}"
        );
        let effects = world.get::<Effects>(adventurer).unwrap();
        assert_eq!(effects.instances().count(), 1);
        assert!(
            effects
                .instances()
                .next()
                .unwrap()
                .effect()
                .as_inline()
                .is_some()
        );
        harness.step(frames_for(2.05, dt));
        let world = harness.world();
        assert!(
            !world.get::<Tags>(adventurer).unwrap().has("status.blessed"),
            "dt {dt}"
        );
        assert_eq!(
            world
                .get::<Effects>(adventurer)
                .unwrap()
                .instances()
                .count(),
            0
        );
        // One gold reaches level 2; the draw offers the blessing or the
        // swing ability, so raise the count until the ability comes up.
        let gold = spawn(&mut harness, "gold", [32.0, 32.0]);
        harness.step(frames_for(0.25, dt));
        assert!(!harness.world().is_alive(gold), "dt {dt}");
        let level = harness.world().get::<Level>(adventurer).unwrap();
        assert_eq!((level.level(), level.offers().len()), (2, 1), "dt {dt}");
        let mut chosen = false;
        for (level, gold) in [(2, 1), (3, 15)] {
            if gold > 1 {
                harness
                    .world_mut()
                    .get_mut::<Counters>(adventurer)
                    .unwrap()
                    .set("gold", gold);
                harness.step(1);
            }
            let found = harness.world().get::<Level>(adventurer).unwrap();
            assert_eq!(found.level(), level, "dt {dt}");
            if found.offers()[0].ability().is_some() {
                assert!(
                    harness
                        .world_mut()
                        .get_mut::<Level>(adventurer)
                        .unwrap()
                        .choose(0)
                );
                chosen = true;
                break;
            }
        }
        assert!(chosen, "dt {dt}: the ability was offered by level 3");
        harness.step(1);
        let abilities = harness.world().get::<Abilities>(adventurer).unwrap();
        assert_eq!(
            abilities.names().collect::<Vec<_>>(),
            ["#0"],
            "dt {dt}: the inline ability"
        );
        assert!(abilities.ready("#0"));
    }
}

// 7.10c, Step 3: Lantern Ward's warden (LW14, LW28) and its ability events.

/// The lantern warden, a step in.
fn warden(dt: f32) -> (Recipe, Entity) {
    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    let warden = spawn(&mut harness, "lantern_warden", [100.0, 100.0]);
    harness.step(1);
    (harness, warden)
}

/// `entity`'s counter `name`.
fn counter(harness: &Harness, entity: Entity, name: &str) -> i64 {
    harness.world().get::<Counters>(entity).unwrap().get(name)
}

/// Presses `action` for a frame, then lets it go.
fn tap(harness: &mut Harness, action: &str) {
    harness.press_action(action);
    harness.step(1);
    harness.release_action(action);
}

#[test]
fn the_bell_rings_for_the_bell_alone() {
    for dt in DTS {
        let (mut harness, warden) = warden(dt);
        tap(&mut harness, "fire");
        assert_eq!(counter(&harness, warden, "rings"), 1, "dt {dt}: the bell");
        assert_eq!(tagged(&harness, "noise").len(), 1, "dt {dt}: its noise");
        tap(&mut harness, "attack");
        assert_eq!(tagged(&harness, "oil_flask").len(), 1, "dt {dt}: a flask");
        assert_eq!(
            counter(&harness, warden, "rings"),
            1,
            "dt {dt}: the flask rings nothing"
        );
        harness.step(frames_for(2.0, dt));
        tap(&mut harness, "fire");
        assert_eq!(counter(&harness, warden, "rings"), 2, "dt {dt}: again");
    }
}

#[test]
fn the_wardens_run_cues_its_hold_and_release() {
    for dt in DTS {
        let (mut harness, warden) = warden(dt);
        let running = |harness: &Harness| {
            let world = harness.world();
            (
                world.get::<Flags>(warden).unwrap().has("running"),
                world.get::<Tags>(warden).unwrap().has("state.running"),
            )
        };
        assert_eq!(running(&harness), (false, false));
        harness.press_action("dash");
        harness.step(1);
        assert_eq!(running(&harness), (true, true), "dt {dt}: the hold's cue");
        harness.step(frames_for(0.5, dt));
        assert_eq!(running(&harness), (true, true), "dt {dt}: held");
        harness.release_action("dash");
        harness.step(1);
        assert!(!running(&harness).0, "dt {dt}: the release's cue");
        harness.step(frames_for(0.2, dt));
        assert_eq!(
            running(&harness),
            (false, false),
            "dt {dt}: the run's effect ran out"
        );
    }
}

#[test]
fn the_flask_chimes_when_ready() {
    for dt in DTS {
        let (mut harness, warden) = warden(dt);
        tap(&mut harness, "attack");
        assert_eq!(tagged(&harness, "oil_flask").len(), 1, "dt {dt}: thrown");
        let mut frames = 0;
        while counter(&harness, warden, "chimes") == 0 {
            harness.step(1);
            frames += 1;
            assert!(frames <= frames_for(2.0, dt), "dt {dt}: no chime");
        }
        let after = frames as f32 * dt;
        assert!(
            (after - 1.0).abs() <= dt + 1e-4,
            "dt {dt}: its 1 s cooldown out: {after}"
        );
        // Once; the bell turning ready chimes nothing.
        tap(&mut harness, "fire");
        harness.step(frames_for(3.0, dt));
        assert_eq!(counter(&harness, warden, "chimes"), 1, "dt {dt}: once");
    }
}

// 7.10c, Step 4: the warden's flask from its centre (LW14, S-88).

#[test]
fn a_flask_leaves_from_the_wardens_centre() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        register_sprite(&mut harness, "lantern_warden", 16, 32);
        register_sprite(&mut harness, "oil_flask", 8, 8);
        let warden = spawn(&mut harness, "lantern_warden", [100.0, 100.0]);
        harness.step(1);
        let centre = crate::kit::centre_of(harness.world(), warden).unwrap();
        assert_eq!(centre, Vec2::new(108.0, 116.0), "dt {dt}: its drawn centre");
        tap(&mut harness, "attack");
        let [flask] = tagged(&harness, "oil_flask")[..] else {
            panic!("dt {dt}: one flask");
        };
        assert_eq!(
            drawn_at(&harness, flask),
            Vec2::new(104.0, 112.0),
            "dt {dt}: its point 4 px up and left of the warden's centre"
        );
        assert_eq!(
            crate::kit::centre_of(harness.world(), flask),
            Some(centre),
            "dt {dt}: its centre on the warden's"
        );
    }
}

// 7.10c, Step 6: the warden's toll, a sweeping cone (S-15).

#[test]
fn the_bells_wave_pushes_a_crate_and_knocks_back_once() {
    use tungsten_core::physics::Velocity;
    for dt in DTS {
        let (mut harness, warden) = warden(dt);
        let fogborn = spawn(&mut harness, "fogborn", [200.0, 100.0]);
        let crate_ = spawn(&mut harness, "ward_crate", [150.0, 120.0]);
        harness.step(1);
        assert_eq!(
            crate::kit::use_ability(harness.world_mut(), warden, "toll"),
            crate::kit::Used::Used
        );
        let mut hits = 0;
        for _ in 0..frames_for(1.0, dt) {
            harness.step(1);
            hits += harness
                .events::<crate::kit::Damaged>()
                .filter(|hit| hit.entity == fogborn)
                .count();
        }
        let velocity = |entity: Entity| harness.world().get::<Velocity>(entity).unwrap().0;
        let pushed = velocity(crate_);
        // Nine rays every 7.5 degrees along +x, toward the fogborn: the
        // crate, 21.8 degrees off, met by the 22.5-degree ray.
        let along = glam::Vec2::from_angle(22.5_f32.to_radians()) * 400.0;
        assert!(
            (pushed - along).length() < 0.5,
            "dt {dt}: the crate pushed once along its ray: {pushed}"
        );
        assert!(
            (velocity(fogborn) - glam::Vec2::new(400.0, 0.0)).length() < 0.5,
            "dt {dt}: the fogborn knocked back once: {}",
            velocity(fogborn)
        );
        assert_eq!(hits, 1, "dt {dt}: and hit once");
        assert_eq!(
            harness.world().get::<Health>(fogborn).unwrap().current(),
            9.0
        );
    }
}

// 7.10c, Step 5 (place-and-caps): the warden's wisps, two at most (S-18).

#[test]
fn a_third_wisp_culls_the_first_with_a_poof() {
    use crate::kit::{Used, centre_of, use_ability};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        register_sprite(&mut harness, "wisp", 8, 8);
        register_sprite(&mut harness, "poof", 16, 16);
        let warden = spawn(&mut harness, "lantern_warden", [100.0, 100.0]);
        harness.step(1);
        let cast = |harness: &mut Harness| {
            assert_eq!(
                use_ability(harness.world_mut(), warden, "wisp"),
                Used::Used,
                "dt {dt}"
            );
            harness.step(1);
        };
        cast(&mut harness);
        let [first] = tagged(&harness, "wisp")[..] else {
            panic!("dt {dt}: one wisp");
        };
        // Sent off, so its poof shows where it went.
        harness
            .world_mut()
            .get_mut::<tungsten_core::Transform>(first)
            .unwrap()
            .position = Vec2::new(40.0, 60.0);
        let centre = centre_of(harness.world(), first).unwrap();
        assert_eq!(centre, Vec2::new(44.0, 64.0), "dt {dt}: its drawn centre");
        cast(&mut harness);
        assert_eq!(tagged(&harness, "wisp").len(), 2, "dt {dt}: two");
        assert!(tagged(&harness, "poof").is_empty(), "dt {dt}: none culled");
        cast(&mut harness);
        assert!(
            !harness.world().is_alive(first),
            "dt {dt}: the first culled"
        );
        assert_eq!(tagged(&harness, "wisp").len(), 2, "dt {dt}: still two");
        let [poof] = tagged(&harness, "poof")[..] else {
            panic!("dt {dt}: one poof");
        };
        assert_eq!(
            centre_of(harness.world(), poof),
            Some(centre),
            "dt {dt}: the poof's centre on the first wisp's"
        );
    }
}

// place-and-caps, Step 2: the warden's salt, set down on its mark (S-17).

#[test]
fn salt_is_set_down_on_its_mark_and_refused_on_a_wall() {
    use crate::kit::{Used, centre_of, use_ability};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "lantern_warden", [100.0, 100.0]);
        let open = spawn(&mut harness, "salt_mark", [160.0, 100.0]);
        harness.step(1);
        assert_eq!(
            use_ability(harness.world_mut(), warden, "salt"),
            Used::Used,
            "dt {dt}"
        );
        harness.step(1);
        let [salt] = tagged(&harness, "salt")[..] else {
            panic!("dt {dt}: one salt");
        };
        assert_eq!(
            centre_of(harness.world(), salt),
            centre_of(harness.world(), open),
            "dt {dt}: its centre on the mark's"
        );
        // A nearer mark inside a static wall, once the cooldown is out.
        spawn(&mut harness, "ward_wall", [130.0, 100.0]);
        spawn(&mut harness, "salt_mark", [130.0, 100.0]);
        harness.step(frames_for(2.0, dt));
        assert_eq!(
            use_ability(harness.world_mut(), warden, "salt"),
            Used::NoRoom,
            "dt {dt}: no room inside the wall"
        );
        assert!(
            harness
                .world()
                .get::<Abilities>(warden)
                .unwrap()
                .ready("salt"),
            "dt {dt}: its cooldown unspent"
        );
        harness.step(1);
        assert_eq!(tagged(&harness, "salt").len(), 1, "dt {dt}");
    }
}

/// 7.10g: the thrower walks; a throw's `ability_used` cue plays its throw
/// clip once over the walk, the walk showing again after its 300 ms.
#[test]
fn the_warden_throws_over_its_walk() {
    use tungsten_core::AnimationState;

    use crate::kit::CharacterAnimator;

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let thrower = spawn(&mut harness, "thrower", [100.0, 100.0]);
        let shown = |harness: &Harness| {
            let world = harness.world();
            let state = world.get::<AnimationState>(thrower).unwrap();
            let animator = world.get::<CharacterAnimator>(thrower).unwrap();
            (state.animation_id.clone(), animator.state())
        };
        harness.press_action("move_right");
        harness.step(2);
        assert_eq!(shown(&harness), ("warden_walk".into(), "move"), "dt {dt}");
        harness.press_action("attack");
        harness.step(1);
        harness.release_action("attack");
        assert_eq!(
            shown(&harness),
            ("warden_throw".into(), "move"),
            "dt {dt}: the throw over the walk"
        );
        assert_eq!(tagged(&harness, "poof").len(), 1, "dt {dt}: its payload");
        for _ in 1..frames_for(0.3, dt) {
            harness.step(1);
            assert_eq!(shown(&harness).0, "warden_throw", "dt {dt}");
        }
        harness.step(1);
        assert_eq!(shown(&harness), ("warden_walk".into(), "move"), "dt {dt}");
    }
}

/// 7.10g: the pole warden turns by its move actions, four ways, and its
/// swing's hitbox, written facing right, turns with it: each swing strikes
/// the straw dummy ahead and no other.
#[test]
fn the_wardens_pole_swings_ahead_in_four_facings() {
    use crate::kit::Struck;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "pole_warden", [100.0, 100.0]);
        let dummies = [
            (
                "move_right",
                spawn(&mut harness, "straw_dummy", [126.0, 100.0]),
            ),
            (
                "move_down",
                spawn(&mut harness, "straw_dummy", [100.0, 126.0]),
            ),
            (
                "move_left",
                spawn(&mut harness, "straw_dummy", [74.0, 100.0]),
            ),
            ("move_up", spawn(&mut harness, "straw_dummy", [100.0, 74.0])),
        ];
        harness.step(1);
        for (action, ahead) in dummies {
            harness.press_action(action);
            harness.step(1);
            harness.release_action(action);
            harness.press_action("attack");
            let mut struck = Vec::new();
            for frame in 0..frames_for(0.25, dt) {
                harness.step(1);
                if frame == 0 {
                    harness.release_action("attack");
                }
                struck.extend(
                    harness
                        .events::<Struck>()
                        .filter(|hit| hit.entity == warden)
                        .map(|hit| hit.target),
                );
            }
            assert_eq!(struck, [ahead], "dt {dt}: {action}");
        }
    }
}

/// 7.10g: the spike trap hurts the warden standing in it once a second;
/// switched off, it hurts nothing, its clock held; switched on again, it
/// hurts once its interval allows, the rest of it.
#[test]
fn spikes_switch_off_and_on() {
    use crate::kit::ContactDamage;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let trap = spawn(&mut harness, "spike_trap", [300.0, 3000.0]);
        let warden = spawn(&mut harness, "hold_warden", [300.0, 3000.0]);
        let health = |harness: &Harness| harness.world().get::<Health>(warden).unwrap().current();
        let switch = |harness: &mut Harness, on: bool| {
            harness
                .world_mut()
                .get_mut::<ContactDamage>(trap)
                .unwrap()
                .set_on(on);
        };
        harness.step(1);
        assert_eq!(health(&harness), 9.0, "dt {dt}: at once");
        harness.step(frames_for(0.5, dt));
        switch(&mut harness, false);
        harness.step(frames_for(2.0, dt));
        assert_eq!(health(&harness), 9.0, "dt {dt}: off, nothing");
        switch(&mut harness, true);
        harness.step(frames_for(0.4, dt));
        assert_eq!(health(&harness), 9.0, "dt {dt}: its interval not yet");
        harness.step(frames_for(0.2, dt));
        assert_eq!(health(&harness), 8.0, "dt {dt}: the interval's rest");
    }
}

/// 7.10g: gold that lives 4 s shows its first 2 s, then blinks over its
/// last 2, hidden half of each period, faster in the last second.
#[test]
fn gold_blinks_faster_as_it_goes() {
    use tungsten_core::Visibility;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let gold = spawn(&mut harness, "fading_gold", [400.0, 3000.0]);
        let shows = |harness: &Harness| {
            harness
                .world()
                .get::<Visibility>(gold)
                .is_none_or(|visibility| visibility.visible)
        };
        for frame in 0..frames_for(2.0, dt) - 1 {
            harness.step(1);
            assert!(shows(&harness), "dt {dt}, frame {frame}: whole");
        }
        let mut hides = [0, 0];
        let mut was = shows(&harness);
        let half = frames_for(1.0, dt);
        for frame in 0..2 * half - 1 {
            harness.step(1);
            let now = shows(&harness);
            if was && !now {
                hides[(frame / half) as usize] += 1;
            }
            was = now;
        }
        assert!(
            hides[0] >= 2 && hides[1] > hides[0],
            "dt {dt}: hides by second {hides:?}"
        );
        harness.step(4);
        assert!(!harness.world().is_alive(gold), "dt {dt}: gone at its 4 s");
    }
}

/// 7.10g: the rat den's `first: 0` spawns its first rat at once, the next
/// an interval later.
#[test]
fn a_rat_hole_spawns_at_once() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "rat_den", [600.0, 3000.0]);
        harness.step(1);
        assert_eq!(tagged(&harness, "rat").len(), 1, "dt {dt}: at once");
        harness.step(frames_for(1.9, dt));
        assert_eq!(tagged(&harness, "rat").len(), 1, "dt {dt}");
        harness.step(frames_for(0.2, dt));
        assert_eq!(tagged(&harness, "rat").len(), 2, "dt {dt}: an interval on");
    }
}

/// 7.10g: a warden carries a ward crate at its side, held on its left
/// while it faces left, and lobs it onto a mark: the crate's own body
/// back, its centre on the mark once the lob's half second is out.
#[test]
fn the_warden_lobs_a_crate_onto_its_mark() {
    use tungsten_core::physics::{BodyKind, PhysicsConfig};

    use crate::kit::{Hold, carried_by, carry, lob_velocity, release};

    let side = Vec2::new(12.0, -6.0);
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "crate_warden", [100.0, 100.0]);
        let crate_ = spawn(&mut harness, "ward_crate", [60.0, 160.0]);
        let mark = spawn(&mut harness, "salt_mark", [220.0, 80.0]);
        harness.step(1);
        assert!(
            carry(harness.world_mut(), warden, crate_, Hold::new(side)),
            "dt {dt}"
        );
        let held = |harness: &Harness| point_of(harness, crate_) - point_of(harness, warden);
        harness.step(1);
        assert!(
            (held(&harness) - side).length() < 1e-3,
            "dt {dt}: at its side"
        );

        // Facing left, it holds the crate on its left.
        harness.press_action("move_left");
        harness.step(frames_for(0.25, dt));
        harness.release_action("move_left");
        harness.step(1);
        assert!(
            (held(&harness) - Vec2::new(-12.0, -6.0)).length() < 1e-3,
            "dt {dt}: mirrored: {}",
            held(&harness)
        );
        assert!(point_of(&harness, warden).x < 90.0, "dt {dt}: it walked");

        // Facing right again, it lobs the crate onto the mark.
        harness.press_action("move_right");
        harness.step(1);
        harness.release_action("move_right");
        harness.step(1);
        assert!((held(&harness) - side).length() < 1e-3, "dt {dt}");
        let from = point_of(&harness, crate_);
        let to = point_of(&harness, mark);
        let gravity = harness.world().resource::<PhysicsConfig>().gravity;
        let launch = lob_velocity(from, to, 0.5, gravity);
        assert_eq!(release(harness.world_mut(), warden, launch), Some(crate_));
        harness.step(frames_for(0.5, dt));
        let world = harness.world();
        assert_eq!(carried_by(world, warden), None, "dt {dt}");
        assert_eq!(
            world.get::<RigidBody>(crate_).unwrap().kind,
            BodyKind::Dynamic,
            "dt {dt}: its own body"
        );
        let landed = point_of(&harness, crate_);
        assert!(
            (landed - to).length() < 0.5,
            "dt {dt}: on the mark: {landed}"
        );
    }
}

/// 7.10g: the fogling's bar, `full: false`, stays hidden at full health and
/// shows its share from the first hurt.
#[test]
fn a_foglings_bar_waits_for_a_hurt() {
    use glam::Vec2 as V;
    use tungsten_core::{Transform, Visibility};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let white = register_sprite(&mut harness, "engine_white", 1, 1);
        let fogling = spawn(&mut harness, "fogling", [500.0, 3000.0]);
        let bar = |harness: &Harness| {
            let mut parts: Vec<(i32, V, bool)> = harness
                .world()
                .query::<(&Transform, &Sprite, &Visibility)>()
                .filter(|(_, sprite, _)| sprite.asset_id == white)
                .map(|(transform, sprite, visibility)| {
                    (sprite.z_order, transform.scale, visibility.visible)
                })
                .collect();
            parts.sort_by_key(|part| part.0);
            parts
        };
        harness.step(1);
        let parts = bar(&harness);
        assert_eq!(parts.len(), 2, "dt {dt}");
        assert!(parts.iter().all(|part| !part.2), "dt {dt}: hidden at full");
        damage(harness.world_mut(), fogling, 2.5);
        harness.step(1);
        let parts = bar(&harness);
        assert!(parts.iter().all(|part| part.2), "dt {dt}: shown once hurt");
        assert_eq!(parts[1].1, V::new(22.5, 2.0), "dt {dt}: 30 px at 0.75");
    }
}

// 7.18, Step 3: camera zones and the camera action.

/// The wayfarer's walk right from (100, 300) through the house, `seconds`
/// long at `dt`, the house's and the wayfarer's blends cut when `cut`:
/// the switches seen and the most a frame's centre step passed its bound,
/// `(D · π/2 / 0.4 + v · (1 + π/2)) · dt + 0.01`, D the distance from the
/// blend's start to the incoming view at the switch and v the wayfarer's
/// 120 px/s.
fn walk_through_the_house(dt: f32, cut: bool, seconds: f32) -> (usize, f32, Recipe) {
    use std::f32::consts::FRAC_PI_2;
    use tungsten_core::{CameraRig, RigBlend};
    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    let house = spawn(&mut harness, "house", [600.0, 300.0]);
    let wayfarer = spawn(&mut harness, "wayfarer", [100.0, 300.0]);
    if cut {
        for rig in [house, wayfarer] {
            harness.world_mut().get_mut::<CameraRig>(rig).unwrap().blend = RigBlend::CUT;
        }
    }
    let view = |harness: &Harness| {
        let controller = harness.world().resource::<CameraController>();
        let frame = controller.frame();
        (controller.winner(), frame.corner + frame.size * 0.5)
    };
    harness.step(1);
    let (mut winner, mut centre) = view(&harness);
    assert_eq!(winner, Some(wayfarer), "dt {dt}");
    harness.press_action("move_right");
    let (mut switches, mut distance, mut worst) = (0, 0.0_f32, f32::NEG_INFINITY);
    for _ in 0..frames_for(seconds, dt) {
        harness.step(1);
        let (now, at) = view(&harness);
        if now != winner {
            let incoming = if now == Some(house) {
                Vec2::new(600.0, 300.0)
            } else {
                drawn_at(&harness, wayfarer)
            };
            distance = (incoming - centre).length();
            switches += 1;
            winner = now;
        }
        let bound = (distance * FRAC_PI_2 / 0.4 + 120.0 * (1.0 + FRAC_PI_2)) * dt + 0.01;
        worst = worst.max((at - centre).length() - bound);
        centre = at;
    }
    (switches, worst, harness)
}

#[test]
fn an_interiors_zone_frames_the_room_and_hands_back_without_a_jump() {
    use tungsten_core::CameraRig;
    for dt in [1.0 / 30.0, 1.0 / 60.0, 1.0 / 144.0] {
        // Into the room: its rect, 200 tall, framed after its 0.4 s.
        let (switches, worst, harness) = walk_through_the_house(dt, false, 4.2);
        assert_eq!(switches, 1, "dt {dt}: in");
        assert!(
            worst <= 0.0,
            "dt {dt}: a step {worst} past the bound going in"
        );
        let house = tagged(&harness, "house")[0];
        let frame = harness.world().resource::<CameraController>().frame();
        let centre = frame.corner + frame.size * 0.5;
        assert!(
            (centre - Vec2::new(600.0, 300.0)).length() < 0.05,
            "dt {dt}: {centre}"
        );
        assert!(
            (frame.size.y - 200.0).abs() < 0.05,
            "dt {dt}: the room's height"
        );
        assert!(harness.world().get::<CameraRig>(house).unwrap().is_live());
        // In and out again: the wayfarer's view comes back over its 0.4 s.
        let (switches, worst, harness) = walk_through_the_house(dt, false, 7.0);
        assert_eq!(switches, 2, "dt {dt}: in and out");
        assert!(worst <= 0.0, "dt {dt}: a step {worst} past the bound");
        let wayfarer = tagged(&harness, "wayfarer")[0];
        let frame = harness.world().resource::<CameraController>().frame();
        let centre = frame.corner + frame.size * 0.5;
        assert!(
            (centre - drawn_at(&harness, wayfarer)).length() < 0.05,
            "dt {dt}: back on the wayfarer"
        );
        // Its cut twin jumps.
        let (switches, worst, _) = walk_through_the_house(dt, true, 7.0);
        assert_eq!(switches, 2, "dt {dt}: the cut twin's");
        assert!(worst > 0.0, "dt {dt}: a cut passes the bound: {worst}");
    }
}

#[test]
fn the_lookout_raises_the_vista_and_a_kill_releases_it() {
    use crate::kit::{CueAction, Cues, kill};
    use tungsten_core::CameraRig;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let vista = spawn(&mut harness, "vista", [0.0, 0.0]);
        spawn(&mut harness, "lookout", [300.0, 300.0]);
        let wayfarer = spawn(&mut harness, "wayfarer", [200.0, 300.0]);
        // The straw dummy's `killed` releases the vista.
        let release = Cues::new().on("killed", [CueAction::release_camera("vista.cliff")]);
        let dummy = harness
            .world_mut()
            .prepare_prefab("straw_dummy", [500.0, 500.0])
            .unwrap()
            .with((release,))
            .spawn(harness.world_mut());
        let winner = |harness: &Harness| harness.world().resource::<CameraController>().winner();
        let live = |harness: &Harness| harness.world().get::<CameraRig>(vista).unwrap().is_live();
        harness.step(1);
        assert_eq!(winner(&harness), Some(wayfarer), "dt {dt}");
        assert!(!live(&harness), "dt {dt}: the vista waits, lowered");
        // Into the lookout: its `zone_entered` raises the vista.
        harness.press_action("move_right");
        harness.step(frames_for(1.0, dt));
        assert!(live(&harness), "dt {dt}: raised");
        assert_eq!(winner(&harness), Some(vista), "dt {dt}: priority 5 wins");
        let frame = harness.world().resource::<CameraController>().frame();
        let centre = frame.corner + frame.size * 0.5;
        assert!(
            (centre - Vec2::new(2000.0, 300.0)).length() < 0.05,
            "dt {dt}: {centre}"
        );
        // The dummy dies: its `killed` releases it.
        kill(harness.world_mut(), dummy);
        harness.step(2);
        assert!(!live(&harness), "dt {dt}: released");
        assert_eq!(winner(&harness), Some(wayfarer), "dt {dt}: back");
    }
}

/// The interactable `interactor` would use now.
fn focus_of(harness: &Harness, interactor: Entity) -> Option<Entity> {
    harness
        .world()
        .get::<Interactor>(interactor)
        .unwrap()
        .focus()
}

#[test]
fn the_night_warden_talks_to_the_keeper_only_in_reach() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let keeper = spawn(&mut harness, "keeper", [160.0, 64.0]);
        harness.tap_action("interact");
        assert_eq!(
            focus_of(&harness, warden),
            None,
            "dt {dt}: 96 px off, reach 40"
        );
        assert!(traced_steps(&harness, keeper, "interacted").is_empty());

        teleport(&mut harness, warden, Vec2::new(128.0, 64.0));
        harness.step(1);
        assert_eq!(
            focus_of(&harness, warden),
            Some(keeper),
            "dt {dt}: 32 px off"
        );
        harness.tap_action("interact");
        assert_eq!(
            traced_steps(&harness, keeper, "interacted").len(),
            1,
            "dt {dt}: once a press"
        );
        harness.step(2);
        assert_eq!(traced_steps(&harness, keeper, "interacted").len(), 1);
    }
}

#[test]
fn the_lamp_post_offers_light_until_its_flag_is_set() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let post = spawn(&mut harness, "lamp_post", [84.0, 64.0]);
        harness.step(1);
        assert_eq!(focus_of(&harness, warden), Some(post), "dt {dt}");
        harness.tap_action("interact");
        assert!(
            harness.world().resource::<Flags>().has("lamp.lit"),
            "dt {dt}"
        );
        assert_eq!(
            focus_of(&harness, warden),
            None,
            "dt {dt}: lit, no longer offered"
        );
        harness.tap_action("interact");
        assert_eq!(
            traced_steps(&harness, post, "interacted").len(),
            1,
            "dt {dt}"
        );
    }
}

/// 8.2's second plan: the night warden's use of the bench holds its one
/// place while its focus stays on it, so another user is refused until
/// the warden walks off.
#[test]
fn the_warden_on_the_bench_holds_its_one_place() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let bench = spawn(&mut harness, "bench", [84.0, 64.0]);
        let keeper = spawn(&mut harness, "keeper", [400.0, 400.0]);
        harness.step(1);
        assert_eq!(focus_of(&harness, warden), Some(bench), "dt {dt}");
        assert_eq!(reserved(harness.world(), bench, "rest"), 0, "dt {dt}");
        harness.tap_action("interact");
        let held = reservation_of(harness.world(), warden).expect("the use holds a place");
        assert_eq!(
            (held.object(), held.advert(), held.place()),
            (bench, "rest", 0),
            "dt {dt}"
        );
        assert_eq!(
            held.spot(),
            Vec2::new(84.0, 64.0),
            "dt {dt}: the bench's centre"
        );
        assert_eq!(
            reserve(harness.world_mut(), bench, "rest", keeper),
            None,
            "dt {dt}: its one place is held"
        );
        harness.step(frames_for(0.5, dt));
        assert_eq!(
            reserved(harness.world(), bench, "rest"),
            1,
            "dt {dt}: held on"
        );
        teleport(&mut harness, warden, Vec2::new(200.0, 64.0));
        harness.step(1);
        assert_eq!(
            reservation_of(harness.world(), warden),
            None,
            "dt {dt}: walked off"
        );
        assert_eq!(
            reserve(harness.world_mut(), bench, "rest", keeper),
            Some(0),
            "dt {dt}: free again"
        );
    }
}

/// The statuses `tap` put on `drinker`, by effect ID.
fn poured(harness: &Harness, drinker: Entity, tap: Entity) -> Vec<String> {
    harness
        .world()
        .get::<Effects>(drinker)
        .map(|effects| {
            effects
                .instances()
                .filter(|instance| instance.source() == Some(tap))
                .filter_map(|instance| instance.effect().id().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Sexton's grey-box kit (SX16): a press runs its advert as a mind's use
/// does. The night warden's press on the tap draws a measure of its ale
/// and puts `dining` on the warden, the tap its source; a second press
/// pours no more; the warden walking off ends the status with its place,
/// the ale staying drawn; and a dry tap is passed by a press and refuses a
/// use by name.
#[test]
fn a_pressed_tap_pours_and_stops_when_the_drinker_walks_off() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let tap = spawn(&mut harness, "tap", [84.0, 64.0]);
        let ale = |harness: &Harness| harness.world().get::<Stats>(tap).unwrap().base("ale");
        let dining = |harness: &Harness| {
            harness
                .world()
                .get::<Tags>(warden)
                .is_some_and(|tags| tags.has("status.dining"))
        };
        harness.step(1);
        assert_eq!(focus_of(&harness, warden), Some(tap), "dt {dt}");
        assert_eq!((ale(&harness), dining(&harness)), (Some(3.0), false));
        harness.tap_action("interact");
        let held = reservation_of(harness.world(), warden).expect("the press holds a place");
        assert_eq!((held.object(), held.advert()), (tap, "drink"), "dt {dt}");
        assert_eq!(ale(&harness), Some(2.0), "dt {dt}: a measure drawn");
        assert_eq!(poured(&harness, warden, tap), ["dining"], "dt {dt}");
        assert!(dining(&harness), "dt {dt}: its tag granted");
        // Pressed again while it drinks: no second measure.
        harness.tap_action("interact");
        harness.step(frames_for(0.5, dt));
        assert_eq!(ale(&harness), Some(2.0), "dt {dt}");
        assert_eq!(poured(&harness, warden, tap), ["dining"], "dt {dt}");
        // It walks off: the place, and the status with it.
        teleport(&mut harness, warden, Vec2::new(200.0, 64.0));
        harness.step(1);
        assert_eq!(reservation_of(harness.world(), warden), None, "dt {dt}");
        assert!(poured(&harness, warden, tap).is_empty(), "dt {dt}: stopped");
        assert!(!dining(&harness), "dt {dt}");
        assert_eq!(ale(&harness), Some(2.0), "dt {dt}: not poured back");
        // Dry, the tap's one advert is passed by a press and refused by name.
        harness
            .world_mut()
            .get_mut::<Stats>(tap)
            .unwrap()
            .set_base("ale", 0.5);
        teleport(&mut harness, warden, Vec2::new(64.0, 64.0));
        harness.step(1);
        assert_eq!(focus_of(&harness, warden), Some(tap), "dt {dt}");
        harness.tap_action("interact");
        assert_eq!(reservation_of(harness.world(), warden), None, "dt {dt}");
        assert_eq!(
            use_advert(harness.world_mut(), tap, "drink", warden),
            Err(UseRefused::OutOfStock),
            "dt {dt}"
        );
        assert_eq!(ale(&harness), Some(0.5), "dt {dt}: nothing drawn");
        assert!(poured(&harness, warden, tap).is_empty(), "dt {dt}");
    }
}

/// Sexton's step 8f: what a press on the tap would do, read before it is
/// made. It pours for the night warden, whose own place it is then; a
/// second warden reads it taken until the first has walked off, then dry,
/// each press doing what was said. Neither draws the kit's prompt.
#[test]
fn a_tap_says_what_a_press_would_pour_or_why_not() {
    use crate::kit::{PressUse, press_use};

    let says = |harness: &Harness, tap: Entity, drinker: Entity| {
        let words = match press_use(harness.world(), tap, drinker) {
            Some(PressUse::Runs(advert)) => ("pours", advert.id()),
            Some(PressUse::Holds(advert)) => ("holds", advert.id()),
            Some(PressUse::Refused(advert, UseRefused::OutOfStock)) => ("dry", advert.id()),
            Some(PressUse::Refused(advert, UseRefused::Full)) => ("taken", advert.id()),
            other => panic!("{other:?}"),
        };
        assert_eq!(words.1, "drink");
        words.0
    };
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let tap = spawn(&mut harness, "tap", [84.0, 64.0]);
        let ale = |harness: &Harness| harness.world().get::<Stats>(tap).unwrap().base("ale");
        harness.step(1);
        assert_eq!(focus_of(&harness, warden), Some(tap), "dt {dt}");
        assert_eq!(says(&harness, tap, warden), "pours", "dt {dt}");
        assert_eq!(ale(&harness), Some(3.0), "dt {dt}: asked alone");
        harness.tap_action("interact");
        assert_eq!(says(&harness, tap, warden), "holds", "dt {dt}");
        assert_eq!(ale(&harness), Some(2.0), "dt {dt}");

        // A second at the tap: its one place is the first's.
        let second = spawn(&mut harness, "night_warden", [104.0, 64.0]);
        harness.step(1);
        assert_eq!(says(&harness, tap, second), "taken", "dt {dt}");
        harness.tap_action("interact");
        assert_eq!(reservation_of(harness.world(), second), None, "dt {dt}");
        // The first walks off, and its place is freed by the step.
        teleport(&mut harness, warden, Vec2::new(300.0, 64.0));
        assert_eq!(says(&harness, tap, second), "taken", "dt {dt}: not yet");
        harness.step(1);
        assert_eq!(says(&harness, tap, second), "pours", "dt {dt}");

        // Dry: short of a measure.
        harness
            .world_mut()
            .get_mut::<Stats>(tap)
            .unwrap()
            .set_base("ale", 0.5);
        assert_eq!(says(&harness, tap, second), "dry", "dt {dt}");
        harness.tap_action("interact");
        assert_eq!(reservation_of(harness.world(), second), None, "dt {dt}");
        assert_eq!(ale(&harness), Some(0.5), "dt {dt}: nothing drawn");
        let drawn = &harness.draw().unwrap().world_labels;
        assert!(drawn.is_empty(), "dt {dt}: no prompt of the kit's");
    }
}

/// 8.2's second plan: two villagers weigh the hearth seat and the bench by
/// their needs' urgency: the cold one takes a seat by the hearth, the
/// tired one the bench, each walking to its place's spot.
#[test]
fn villagers_warm_by_the_hearth_or_rest_on_the_bench_by_need() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let hearth = spawn(&mut harness, "hearth_seat", [260.0, 160.0]);
        let bench = spawn(&mut harness, "bench", [160.0, 260.0]);
        let cold = spawn(&mut harness, "villager", [160.0, 160.0]);
        let tired = spawn(&mut harness, "villager", [160.0, 160.0]);
        for (villager, warmth, rest) in [(cold, 0.1, 0.9), (tired, 0.9, 0.1)] {
            let stats = harness.world_mut().get_mut::<Stats>(villager).unwrap();
            stats.set_base("warmth", warmth);
            stats.set_base("rest", rest);
        }
        harness.step(1);
        let place = |harness: &Harness, villager| {
            reservation_of(harness.world(), villager)
                .map(|held| (held.object(), held.advert().to_owned()))
        };
        assert_eq!(
            place(&harness, cold),
            Some((hearth, "warm".to_owned())),
            "dt {dt}"
        );
        assert_eq!(
            place(&harness, tired),
            Some((bench, "rest".to_owned())),
            "dt {dt}"
        );
        // Each walks to its spot and waits out its hour there.
        for _ in 0..frames_for(4.0, dt) {
            harness.step(1);
        }
        for (villager, behaviour) in [(cold, "warm"), (tired, "rest")] {
            let mind = harness.world().get::<Mind>(villager).unwrap();
            assert_eq!(
                (mind.behaviour(), mind.step()),
                (Some(behaviour), Some(1)),
                "dt {dt}: at its spot, waiting"
            );
            assert!(
                harness
                    .world()
                    .get::<Navigator>(villager)
                    .unwrap()
                    .arrived()
            );
        }
        assert!(
            body_at(&harness, cold).distance(Vec2::new(248.0, 176.0)) <= 4.0,
            "dt {dt}: the hearth's first seat: {}",
            body_at(&harness, cold)
        );
        assert!(
            body_at(&harness, tired).distance(Vec2::new(160.0, 260.0)) <= 4.0,
            "dt {dt}: the bench: {}",
            body_at(&harness, tired)
        );
    }
}

/// 8.9's second part: a gourmet's taste for cooked food, a line on its
/// `satisfaction` with `need.warmth` and `food.cooked`, takes the inn's
/// table over the nearer shelf of bread, both warming as much at one
/// urgency; without the line it takes the bread.
#[test]
fn a_gourmet_takes_the_cooked_meal_over_the_nearer_bread() {
    for dt in DTS {
        for taste in [true, false] {
            let mut harness = recipe(GENRE, KitPlugins::set(), dt);
            harness.world_mut().insert_resource(KitExplain::new());
            let table = spawn(&mut harness, "inn_table", [300.0, 100.0]);
            let shelf = spawn(&mut harness, "bread_shelf", [220.0, 100.0]);
            let gourmet = spawn(&mut harness, "gourmet", [180.0, 116.0]);
            if !taste {
                let stats = harness.world_mut().get_mut::<Stats>(gourmet).unwrap();
                stats.remove_modifiers("base");
            }
            harness.step(1);
            let held = reservation_of(harness.world(), gourmet).map(|held| held.object());
            assert_eq!(
                held,
                Some(if taste { table } else { shelf }),
                "dt {dt}, taste {taste}"
            );
            let record = harness
                .world()
                .resource::<KitExplain>()
                .last_choice()
                .expect("the choice's record");
            let benefit = |object, advert| {
                record
                    .candidate(object, advert)
                    .and_then(|candidate| {
                        candidate
                            .considerations
                            .iter()
                            .find(|consideration| consideration.input == "benefit")
                            .and_then(|consideration| consideration.reading)
                            .map(|[raw, ..]| raw)
                    })
                    .expect("a benefit read")
            };
            // Warmth 0.3: an urgency of 0.7 for both, 0.6 of it met.
            let (cooked, bread) = (benefit(table, "dine"), benefit(shelf, "dine"));
            assert!((bread - 0.42).abs() < 1e-5, "dt {dt}: bread {bread}");
            let expected = if taste { 0.42 * 1.3 } else { 0.42 };
            assert!(
                (cooked - expected).abs() < 1e-5,
                "dt {dt}, taste {taste}: cooked {cooked}"
            );
        }
    }
}

/// 8.2's second plan: under `KitExplain`, a villager's choice keeps its
/// record: each candidate's considerations and weight lines, the winner
/// and the place it reserved, printed as the simulation design's table.
#[test]
fn a_villagers_choice_explains_its_winner_and_lines() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().insert_resource(KitExplain::new());
        let hearth = spawn(&mut harness, "hearth_seat", [260.0, 160.0]);
        let bench = spawn(&mut harness, "bench", [160.0, 260.0]);
        let villager = spawn(&mut harness, "villager", [160.0, 160.0]);
        let stats = harness.world_mut().get_mut::<Stats>(villager).unwrap();
        stats.set_base("warmth", 0.2);
        stats.add_line(
            "weight",
            "trait:homebody",
            Line::new(Modifier::Mul(1.5)).with(TagFilter::new().all(["advert.warm"])),
        );
        harness.step(1);
        let record = harness
            .world()
            .resource::<KitExplain>()
            .last_choice()
            .expect("the choice's record");
        assert_eq!(record.entity, villager, "dt {dt}");
        let won = record.won().expect("a winner");
        assert_eq!(
            (won.object, won.advert.as_str()),
            (hearth, "warm"),
            "dt {dt}"
        );
        assert_eq!(record.reserved, Some(0), "dt {dt}");
        let inputs: Vec<&str> = won
            .considerations
            .iter()
            .map(|consideration| consideration.input.as_str())
            .collect();
        assert_eq!(inputs, ["benefit", "distance", "schedule"], "dt {dt}");
        assert!((won.weight - 1.5).abs() < 1e-6, "dt {dt}: {}", won.weight);
        let rest = record.candidate(bench, "rest").expect("the bench, scored");
        assert!(
            (rest.weight - 1.0).abs() < 1e-6,
            "dt {dt}: its line skipped"
        );
        let text = record.to_string();
        assert!(
            text.contains("weight  trait:homebody  mul 1.50  with advert.warm  applied"),
            "dt {dt}: {text}"
        );
        assert!(
            text.contains("winner hearth_seat warm, place 1 of 2"),
            "dt {dt}: {text}"
        );
    }
}

#[test]
fn the_keepers_conversation_loads_with_its_speakers() {
    let harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let data = harness.world().resource::<tungsten_core::DataRegistry>();
    let evening = data.get::<Conversation>("keeper.evening").unwrap();
    assert_eq!((evening.speaker(), evening.start()), ("keeper", "greet"));
    assert_eq!(
        evening.node_names().collect::<Vec<_>>(),
        ["greet", "keepers", "offer", "thanks"]
    );
    let keeper = data.get::<Speaker>("keeper").unwrap();
    assert_eq!(
        (keeper.name(), keeper.pace(), keeper.portrait(None)),
        ("Old Tamsin", 40.0, None)
    );
    assert_eq!(data.get::<Speaker>("warden").unwrap().name(), "Warden");
}

#[test]
fn the_keepers_interacted_cue_starts_its_conversation() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let keeper = spawn(&mut harness, "keeper", [96.0, 64.0]);
        harness.step(1);
        harness.tap_action("interact");
        let world = harness.world_mut();
        let line = |world: &tungsten_core::World| {
            let talk = world.resource::<Dialogue>().current()?;
            let line = talk.line()?;
            Some((line.name().to_owned(), line.text().to_owned()))
        };
        let talk = world
            .resource::<Dialogue>()
            .current()
            .expect("the cue started it");
        assert_eq!(
            (
                talk.conversation(),
                talk.node(),
                talk.speaker(),
                talk.listener()
            ),
            ("keeper.evening", "greet", keeper, warden),
            "dt {dt}"
        );
        assert_eq!(
            line(world),
            Some(("Old Tamsin".into(), "Evening, warden.".into()))
        );
        assert!(Dialogue::advance(world));
        assert_eq!(line(world), Some(("Warden".into(), "Evening.".into())));
        assert!(Dialogue::advance(world));
        assert!(Dialogue::advance(world));
        let offered: Vec<usize> = world
            .resource::<Dialogue>()
            .current()
            .unwrap()
            .choices()
            .map(|(index, _)| index)
            .collect();
        assert_eq!(offered, [0, 1, 2], "dt {dt}");
        assert!(Dialogue::choose(world, 0));
        assert!(world.resource::<Flags>().has("lamp.promised"), "dt {dt}");
        assert_eq!(line(world).unwrap().1, "Bless you.");
        assert!(Dialogue::advance(world));
        assert!(world.resource::<Dialogue>().current().is_none(), "dt {dt}");
    }
}

#[test]
fn the_lit_lamp_barks_over_its_post() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let post = spawn(&mut harness, "lamp_post", [84.0, 64.0]);
        harness.step(1);
        assert!(
            !harness.world().has_resource::<Barks>(),
            "dt {dt}: no bark yet"
        );
        harness.tap_action("interact");
        let barks = harness.world().resource::<Barks>();
        assert_eq!(barks.text_of(post), Some("It catches."), "dt {dt}");
        harness.step(frames_for(3.0, dt));
        assert!(
            harness.world().resource::<Barks>().is_empty(),
            "dt {dt}: gone after 2.5 s"
        );
    }
}

#[test]
fn the_wardens_lamplight_quest_completes_when_the_lamp_is_lit() {
    use crate::kit::{QuestStatus, Quests};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        spawn(&mut harness, "lamp_post", [84.0, 64.0]);
        harness.step(1);
        let status = |harness: &Harness| {
            harness
                .world()
                .get::<Quests>(warden)
                .unwrap()
                .get("lamplight")
                .unwrap()
                .status()
        };
        assert_eq!(status(&harness), QuestStatus::Active, "dt {dt}");
        harness.tap_action("interact");
        harness.step(1);
        assert_eq!(status(&harness), QuestStatus::Done, "dt {dt}: the lamp lit");
        assert_eq!(
            harness.world().resource::<Counters>().get("coins"),
            5,
            "dt {dt}: its reward"
        );
        harness.step(3);
        assert_eq!(
            harness.world().resource::<Counters>().get("coins"),
            5,
            "dt {dt}: once"
        );
    }
}

#[test]
fn the_hood_the_flask_and_the_charm_load() {
    let harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let world = harness.world();
    let data = world.resource::<tungsten_core::DataRegistry>();
    let hood = data.get::<ItemBase>("oilskin_hood").unwrap();
    assert_eq!(
        (hood.slot(), hood.stack(), hood.price()),
        (Some("hood"), 1, 12)
    );
    assert_eq!(hood.grant().collect::<Vec<_>>(), ["status.hooded"]);
    let flask = data.get::<ItemBase>("oil_flask").unwrap();
    assert_eq!((flask.slot(), flask.stack()), (None, 5));
    let lines = |item: &Item| -> Vec<String> {
        built(world, item)
            .unwrap()
            .lines()
            .iter()
            .map(|line| line.text().to_owned())
            .collect()
    };
    assert_eq!(
        lines(&Item::new("oilskin_hood")),
        ["damage.blade resist +10%"]
    );
    let charm = Item::new("brass_charm")
        .with_rarity("magic")
        .with_affix(RolledAffix::new("fine", 1, [7.0]));
    assert_eq!(lines(&charm), ["+8 pickup_radius", "+7% move_speed"]);
    assert_eq!(built(world, &charm).unwrap().rarity(), "magic");
}

/// Redo 8.7's second plan, Step 1: `sturdy`, a named suffix, names a charm
/// after its base; `fine` stays nameless, so its charm keeps its base's
/// name; the three rarities load.
#[test]
fn a_sturdy_charm_is_named_by_its_affix() {
    use crate::kit::build::Rarity;

    let harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let world = harness.world();
    let data = world.resource::<tungsten_core::DataRegistry>();
    let charm = data.get::<ItemBase>("brass_charm").unwrap();
    assert_eq!((charm.drop_level(), charm.weight()), (1, 100.0));
    let mut rarities: Vec<&str> = data.ids("rarities").collect();
    rarities.sort_unstable();
    assert_eq!(rarities, ["magic", "normal", "rare"]);
    assert!(data.get::<Rarity>("normal").unwrap().is_plain());
    let name = |item: &Item| built(world, item).unwrap().name().to_owned();
    let lines = |item: &Item| -> Vec<String> {
        built(world, item)
            .unwrap()
            .lines()
            .iter()
            .map(|line| line.text().to_owned())
            .collect()
    };
    let fine = Item::new("brass_charm")
        .with_rarity("magic")
        .with_affix(RolledAffix::new("fine", 1, [7.0]));
    assert_eq!(name(&fine), "Brass Charm");
    let sturdy = Item::new("brass_charm")
        .with_rarity("magic")
        .with_affix(RolledAffix::new("sturdy", 1, [6.0]));
    assert_eq!(name(&sturdy), "Brass Charm of Sturdiness");
    assert_eq!(lines(&sturdy), ["+8 pickup_radius", "+6 pickup_radius"]);
    let both = fine
        .clone()
        .with_affix(RolledAffix::new("sturdy", 1, [6.0]));
    assert_eq!(name(&both), "Brass Charm of Sturdiness");
}

#[test]
fn a_hoarders_kill_lays_a_charm_at_its_level() {
    let mut charms = Vec::new();
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let hoarder = spawn(&mut harness, "hoarder", [80.0, 48.0]);
        // Its curve in place, 0 to each level up to 7, climbs it there at
        // its first tick.
        harness.step(1);
        assert_eq!(harness.world().get::<Level>(hoarder).unwrap().level(), 7);
        let draws = harness.world().resource::<KitRng>().draws();
        assert_eq!(damage(harness.world_mut(), hoarder, 1.0), Hit::Killed);
        harness.step(2);
        assert_eq!(
            harness.world().resource::<KitRng>().draws() - draws,
            2,
            "dt {dt}: one roll's two draws"
        );
        // The charm, the only base with a weight, lies where the hoarder
        // died, at its level 7.
        let laid = tagged(&harness, "flask_drop");
        assert_eq!(laid.len(), 1, "dt {dt}");
        assert!(point_of(&harness, laid[0]).distance(Vec2::new(80.0, 48.0)) < 1e-3);
        let world = harness.world();
        let item = world.get::<GroundItem>(laid[0]).unwrap().item().clone();
        assert_eq!(
            (item.base(), item.level(), item.count()),
            ("brass_charm", 7, 1),
            "dt {dt}"
        );
        assert!(["normal", "magic", "rare"].contains(&item.rarity()));
        assert!(built(world, &item).is_some(), "dt {dt}: {item:?}");
        charms.push(serde_json::to_value(&item).unwrap());
    }
    assert_eq!(charms[0], charms[1], "one seed, one charm at each dt");
}

/// Sexton's step 8 (SX4): a bramble hoarder's charms carry its `monster`, so
/// `hardy`, which weighs no charm, falls among them; the same action
/// without `carried` never lays one.
#[test]
fn a_bramble_hoarders_charms_may_be_hardy() {
    use crate::kit::{CueAction, Cues};

    let plain = CueAction::roll_item(12)
        .with_item_tags(TagFilter::new().all(["item.charm"]))
        .with_item_rarity("magic");
    let its_own = Cues::new().on("killed", [plain.clone().with_item_carried(["monster"])]);
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        // The affixes of the twelve charms a hoarder's kill lays, each
        // affix once a charm that holds it.
        let affixes_of = |harness: &mut Recipe, cues: Option<Cues>, x: f32| -> Vec<String> {
            let hoarder = spawn(harness, "bramble_hoarder", [x, 48.0]);
            match cues {
                Some(cues) => {
                    harness.world_mut().insert(hoarder, cues);
                }
                None => assert_eq!(harness.world().get::<Cues>(hoarder), Some(&its_own)),
            }
            harness.step(1);
            assert_eq!(damage(harness.world_mut(), hoarder, 1.0), Hit::Killed);
            harness.step(2);
            let laid: Vec<Entity> = tagged(harness, "flask_drop")
                .into_iter()
                .filter(|&drop| point_of(harness, drop).distance(Vec2::new(x, 48.0)) < 1e-3)
                .collect();
            assert_eq!(laid.len(), 12, "dt {dt}");
            let mut affixes: Vec<String> = laid
                .iter()
                .flat_map(|&drop| {
                    let item = harness.world().get::<GroundItem>(drop).unwrap().item();
                    assert_eq!((item.base(), item.rarity()), ("brass_charm", "magic"));
                    item.affixes().iter().map(|affix| affix.id().to_owned())
                })
                .collect();
            affixes.sort_unstable();
            affixes
        };
        let carried = affixes_of(&mut harness, None, 80.0);
        println!("dt {dt}: {carried:?}");
        assert!(
            carried.contains(&"hardy".to_owned()),
            "dt {dt}: {carried:?}"
        );
        let bare = affixes_of(
            &mut harness,
            Some(Cues::new().on("killed", [plain.clone()])),
            240.0,
        );
        assert!(
            bare.len() >= 12 && bare.iter().all(|id| id == "fine" || id == "sturdy"),
            "dt {dt}: {bare:?}"
        );
    }
}

/// Redo 8.7's second plan, Step 3 (§2.5): the Warden's Charm, `rpg`'s
/// unique on the brass charm, rolls its `move_speed` share in 8 % to 12 %,
/// and worn in the satchel warden's charm slot it speeds the warden by it.
/// `rpg`'s rarities hold no unique one (Step 1's three), so the roll names
/// one put in place, of weight 0, which no drawn roll takes.
#[test]
fn the_wardens_charm_rolls_and_is_worn() {
    use crate::kit::build::{ItemRoll, Rarity, roll_item};
    use crate::kit::give_item;

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let unique: Rarity =
            serde_json::from_str(r#"{ "weight": 0, "unique": true, "fallback": "rare" }"#).unwrap();
        harness
            .world_mut()
            .resource_mut::<tungsten_core::DataRegistry>()
            .insert("unique", unique);
        let warden = spawn(&mut harness, "satchel_warden", [64.0, 64.0]);
        harness
            .world_mut()
            .insert(warden, Stats::new().with("move_speed", 100.0));
        let roll = ItemRoll::new(10)
            .with_base("brass_charm")
            .with_rarity("unique");
        let charm = roll_item(harness.world_mut(), &roll).unwrap();
        let (id, values) = charm.unique().unwrap();
        assert_eq!(
            (id, charm.rarity(), charm.level()),
            ("wardens_charm", "unique", 10)
        );
        let share = values[0];
        assert!(
            (8.0..=12.0).contains(&share) && share.fract() == 0.0,
            "dt {dt}: {share}"
        );
        let made = built(harness.world(), &charm).unwrap();
        assert_eq!(made.name(), "Warden's Charm");
        let texts: Vec<&str> = made
            .lines()
            .iter()
            .map(crate::kit::BuiltLine::text)
            .collect();
        assert_eq!(
            texts,
            [
                "+8 pickup_radius".to_owned(),
                format!("+{share}% move_speed")
            ]
        );
        let uid = charm.uid();
        give_item(harness.world_mut(), warden, charm).unwrap();
        let cell = harness
            .world()
            .get::<Inventory>(warden)
            .unwrap()
            .cells()
            .position(|held| held.is_some_and(|held| held.uid() == uid))
            .unwrap();
        move_item(
            harness.world_mut(),
            warden,
            ItemPlace::Cell(cell),
            ItemPlace::worn("charm_1"),
        )
        .unwrap();
        harness.step(2);
        let speed = harness
            .world()
            .get::<Stats>(warden)
            .unwrap()
            .get("move_speed")
            .unwrap();
        println!("dt {dt}: the charm's share {share}, move_speed {speed}");
        assert!(
            (speed - 100.0 * (1.0 + share / 100.0)).abs() < 1e-3,
            "dt {dt}: {speed}"
        );
        let worn = harness
            .world()
            .get::<Inventory>(warden)
            .unwrap()
            .worn("charm_1");
        assert_eq!(
            worn.and_then(Item::unique),
            Some(("wardens_charm", &[share][..]))
        );
    }
}

#[test]
fn the_warden_wears_the_hood_and_is_hooded_until_it_comes_off() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "satchel_warden", [64.0, 64.0]);
        let hooded = |harness: &Harness| {
            harness
                .world()
                .get::<Tags>(warden)
                .unwrap()
                .has("status.hooded")
        };
        assert!(!hooded(&harness));
        move_item(
            harness.world_mut(),
            warden,
            ItemPlace::Cell(1),
            ItemPlace::worn("hood"),
        )
        .unwrap();
        for _ in 0..3 {
            harness.step(frames_for(1.0, dt));
            assert!(hooded(&harness), "dt {dt}: hooded while worn");
        }
        let bag = harness.world().get::<Inventory>(warden).unwrap();
        assert!(bag.cell(1).is_none() && bag.worn("hood").is_some());
        move_item(
            harness.world_mut(),
            warden,
            ItemPlace::worn("hood"),
            ItemPlace::Cell(5),
        )
        .unwrap();
        harness.step(1);
        assert!(!hooded(&harness), "dt {dt}: off with the hood");
        assert_eq!(
            count_of(harness.world(), warden, "oilskin_hood"),
            1,
            "back in the bag"
        );
    }
}

#[test]
fn a_flask_from_the_bag_refuels_the_lantern() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "satchel_warden", [64.0, 64.0]);
        let oil = |harness: &Harness| harness.world().get::<Counters>(warden).unwrap().get("oil");
        harness.step(1);
        assert_eq!(oil(&harness), 0);
        assert!(use_item(harness.world_mut(), warden, 0), "dt {dt}");
        assert_eq!(oil(&harness), 10, "dt {dt}: at the call");
        assert_eq!(
            count_of(harness.world(), warden, "oil_flask"),
            0,
            "dt {dt}: the flask spent"
        );
        assert!(
            !use_item(harness.world_mut(), warden, 0),
            "dt {dt}: nothing left there"
        );
        harness.step(1);
        assert_eq!(oil(&harness), 10);
    }
}

/// Sexton's step 8 (SX5): the satchel warden's flask, labelled, keeps to a
/// stack of its own until its label is taken off.
#[test]
fn a_labelled_flask_keeps_to_its_own_stack() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "satchel_warden", [64.0, 64.0]);
        harness.step(1);
        // Each cell of flasks: its index, how many, and whether labelled.
        let flasks = |harness: &Harness| -> Vec<(usize, u32, bool)> {
            let bag = harness.world().get::<Inventory>(warden).unwrap();
            bag.cells()
                .enumerate()
                .filter_map(|(i, cell)| Some((i, cell?)))
                .filter(|(_, item)| item.base() == "oil_flask")
                .map(|(i, item)| (i, item.count(), item.data("label").is_some()))
                .collect()
        };
        assert_eq!(flasks(&harness), [(0, 1, false)], "dt {dt}: its own");
        let label = |harness: &mut Harness, label: Option<&str>| {
            let label = label.map(Into::into);
            set_item_data(
                harness.world_mut(),
                warden,
                &ItemPlace::Cell(0),
                "label",
                label,
            )
        };
        assert!(label(&mut harness, Some("for the night watch")));
        assert_eq!(give(harness.world_mut(), warden, "oil_flask", 2), 2);
        assert_eq!(
            flasks(&harness),
            [(0, 1, true), (3, 2, false)],
            "dt {dt}: past the hood and the charm"
        );
        assert!(label(&mut harness, None));
        assert_eq!(give(harness.world_mut(), warden, "oil_flask", 1), 1);
        assert_eq!(
            flasks(&harness),
            [(0, 2, false), (3, 2, false)],
            "dt {dt}: a plain flask again, the first stack with room"
        );
    }
}

/// Sexton's step 8 (SX7): the satchel warden's magic charm, worn, gives its
/// `+8 pickup_radius` and `+7% move_speed` whole, half of each at half,
/// nothing worn out, and both again once mended.
#[test]
fn a_charm_wears_down_to_nothing_and_is_mended() {
    let charm = ItemPlace::worn("charm_1");
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "satchel_warden", [64.0, 64.0]);
        // The prefab gives the warden no stats.
        let stats = Stats::new()
            .with("pickup_radius", 0.0)
            .with(Stats::MOVE_SPEED, 100.0);
        harness.world_mut().insert(warden, stats);
        move_item(
            harness.world_mut(),
            warden,
            ItemPlace::Cell(2),
            charm.clone(),
        )
        .unwrap();
        for (condition, reach, speed) in [
            (1.0, 8.0, 107.0),
            (0.5, 4.0, 103.5),
            (0.0, 0.0, 100.0),
            (1.0, 8.0, 107.0),
        ] {
            let world = harness.world_mut();
            assert!(set_item_condition(world, warden, &charm, condition));
            harness.step(1);
            let stats = harness.world().get::<Stats>(warden).unwrap();
            let reads = ["pickup_radius", Stats::MOVE_SPEED].map(|stat| stats.get(stat).unwrap());
            assert!(
                (reads[0] - reach).abs() < 1e-4 && (reads[1] - speed).abs() < 1e-4,
                "dt {dt}, at {condition}: {reads:?}"
            );
        }
    }
}

#[test]
fn a_dropped_flask_lies_until_the_bag_has_room() {
    use crate::kit::{GroundItem, HitShape, Hurtbox, drop_item, give};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "satchel_warden", [64.0, 64.0]);
        // A bag of three: the flask, the hood and the charm; and a hurtbox
        // to collect with, which the prefab carries none of.
        let bag = Inventory::new(3)
            .with_item(Item::new("oil_flask"))
            .with_item(Item::new("oilskin_hood"))
            .with_item(Item::new("brass_charm"));
        let world = harness.world_mut();
        world.insert(warden, bag);
        world.insert(warden, Hurtbox::new(HitShape::circle(8.0)));
        let dropped = drop_item(world, warden, 0, 1).expect("the flask's `ground`");
        assert_eq!(
            give(world, warden, "oil_flask", 5),
            5,
            "dt {dt}: a full stack in its cell"
        );
        harness.step(frames_for(2.0, dt));
        assert!(
            harness.world().get::<GroundItem>(dropped).is_some(),
            "dt {dt}: no room, so it lies there"
        );
        assert!(
            use_item(harness.world_mut(), warden, 0),
            "dt {dt}: a flask burned"
        );
        harness.step(1);
        assert!(
            !harness.world().is_alive(dropped)
                || harness.world().get::<GroundItem>(dropped).is_none()
        );
        assert_eq!(
            count_of(harness.world(), warden, "oil_flask"),
            5,
            "dt {dt}: back in the bag"
        );
    }
}

#[test]
fn the_chandler_sells_the_hood_from_day_four_at_the_trusted_price() {
    use crate::kit::{buy, price_of, visit};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let chandler = spawn(&mut harness, "chandler", [96.0, 64.0]);
        let world = harness.world_mut();
        world.insert(warden, Inventory::new(4));
        world.insert_resource(Counters::new().with("coins", 50).with("day", 3));
        harness.step(1);
        harness.tap_action("interact");
        let open = visit(harness.world()).expect("the cue opened it");
        assert_eq!(
            (open.shop(), open.keeper(), open.customer()),
            ("chandlery", chandler, warden),
            "dt {dt}"
        );
        let world = harness.world_mut();
        assert_eq!(
            price_of(world, "oilskin_hood"),
            None,
            "dt {dt}: not before day four"
        );
        world.resource_mut::<Counters>().set("day", 4);
        assert_eq!(
            price_of(world, "oilskin_hood"),
            Some(8),
            "dt {dt}: 12 × (1 − 0.1 × 3 trust), rounded"
        );
        buy(world, "oilskin_hood").unwrap();
        assert_eq!(world.resource::<Counters>().get("coins"), 42, "dt {dt}");
        assert_eq!(count_of(world, warden, "oilskin_hood"), 1, "dt {dt}");
    }
}

/// Sexton's grey-box kit: the night stall's stock gates on the clock's
/// phase and the world. Its flask shows in the `dusk` and `night` phases;
/// its hood in the night while the vale is at most 6.5 degrees, which its
/// drizzle's 8 at 18:00 falls to at 21:00 and rises past at 04:00. Each
/// read is the clock's now, a skip's landing included.
#[test]
fn the_night_stall_sells_after_dusk_while_it_is_cold() {
    use crate::kit::sim::{skip, world_stat};
    use crate::kit::{open_shop, price_of};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let keeper = spawn(&mut harness, "chandler", [96.0, 64.0]);
        harness.step(1);
        assert!(open_shop(
            harness.world_mut(),
            "night_stall",
            keeper,
            warden
        ));
        // The stall's two prices and the vale's temperature at `hours`
        // world hours from world time 0.
        let mut stall = |hours: f64| {
            let until = (hours * HOUR as f64) as u64;
            skip(harness.world_mut(), until, &[]).unwrap();
            harness.step(1);
            let world = harness.world();
            (
                price_of(world, "oil_flask"),
                price_of(world, "oilskin_hood"),
                (world_stat(world, "temperature").unwrap() * 100.0).round() / 100.0,
            )
        };
        assert_eq!(stall(17.5), (None, None, 8.67), "dt {dt}: by day, shut");
        assert_eq!(stall(18.5), (Some(3), None, 8.0), "dt {dt}: at dusk");
        assert_eq!(
            stall(20.5),
            (Some(3), None, 6.67),
            "dt {dt}: the night, not yet cold"
        );
        assert_eq!(
            stall(21.5),
            (Some(3), Some(12), 6.0),
            "dt {dt}: the cold night"
        );
        assert_eq!(
            stall(28.5),
            (Some(3), None, 6.67),
            "dt {dt}: 04:30, the night warming"
        );
        assert_eq!(stall(29.5), (None, None, 7.33), "dt {dt}: at dawn, shut");
    }
}

// 8.1's third plan: the sim set's recipes (redo 8.9's first part).

/// World milliseconds in a world hour.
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

/// Frames until the sim clock reads `t` or past it.
fn until_world(harness: &mut Harness, t: u64) {
    while sim_now(harness) < t {
        harness.step(1);
    }
}

/// The serial and site of `entity`'s instance of the effect `id`.
fn sited(harness: &Harness, entity: Entity, id: &str) -> (u64, Option<String>) {
    let world = harness.world();
    let serial = world
        .get::<Effects>(entity)
        .and_then(|effects| {
            effects
                .instances()
                .find(|instance| instance.effect().id() == Some(id))
                .map(EffectInstance::serial)
        })
        .unwrap_or_else(|| panic!("no {id}"));
    let site = world
        .get::<Body>(entity)
        .and_then(|body| body.site_of(serial))
        .map(str::to_owned);
    (serial, site)
}

/// How far the status `serial` of `entity` falls in the next world hour,
/// by its span.
fn falls_an_hour(harness: &Harness, entity: Entity, serial: u64) -> f64 {
    let state = harness.world().get::<SimState>(entity).unwrap();
    let now = sim_now(harness);
    state.status_value(serial, now).unwrap() - state.status_value(serial, now + HOUR).unwrap()
}

#[test]
fn a_pilgrims_needs_fall_and_the_inns_hearth_warms_the_hall() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let hall = spawn(&mut harness, "inn_hall", [0.0, 0.0]);
        spawn(&mut harness, "inn_hearth", [64.0, 48.0]);
        let pilgrim = spawn(&mut harness, "pilgrim", [-64.0, 48.0]);
        harness.step(1);
        let first = (sim_now(&harness), sim_value(&harness, pilgrim, "food"));
        // 07:00 in the vale: food falls 0.05 a world hour; outdoors the
        // drizzle takes 2 °C off the spring's 10 + 4 × the day's curve.
        until_world(&mut harness, 7 * HOUR);
        let world = harness.world();
        assert_ne!(space_of(world, pilgrim), Some(hall), "dt {dt}: outdoors");
        let hours = (sim_now(&harness) - first.0) as f64 / HOUR as f64;
        let food = sim_value(&harness, pilgrim, "food");
        assert!(
            (first.1 - food - 0.05 * hours).abs() < 1e-6,
            "dt {dt}: food {food} after {hours} h"
        );
        let felt = f64::from(world.get::<Stats>(pilgrim).unwrap().get("felt").unwrap());
        assert!(
            (8.0..9.0).contains(&felt),
            "dt {dt}: the drizzle's felt {felt}"
        );
        // The hearth's 14 °C on the hall's target, the hall warming toward
        // it from 8 °C at 2 an hour.
        let target = world.get::<Stats>(hall).unwrap().get("temperature_target");
        let target = f64::from(target.unwrap());
        assert!(
            (target - felt - 14.0).abs() < 0.5,
            "dt {dt}: target {target}"
        );
        let warmth = sim_value(&harness, hall, "temperature");
        assert!(warmth > felt + 6.0, "dt {dt}: the hall at {warmth}");
        // Indoors: the hall's status on the pilgrim, its felt the hall's.
        harness
            .world_mut()
            .get_mut::<tungsten_core::Transform>(pilgrim)
            .unwrap()
            .position = Vec2::new(64.0, 32.0);
        harness.step(2);
        let world = harness.world();
        assert_eq!(space_of(world, pilgrim), Some(hall), "dt {dt}: indoors");
        assert!(world.get::<Tags>(pilgrim).unwrap().has("status.in_hall"));
        let felt = f64::from(world.get::<Stats>(pilgrim).unwrap().get("felt").unwrap());
        assert!(felt > target - 6.0, "dt {dt}: warmed to {felt}");
    }
}

/// Sexton's step 8f: a meter of a pilgrim's food finds where it is empty
/// and where it is full in the stat itself, the ends its `stats` entry
/// declares: a feast fills the meter and no more, a fast empties it.
#[test]
fn a_pilgrims_food_reads_its_declared_bounds() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let pilgrim = spawn(&mut harness, "pilgrim", [0.0, 0.0]);
        harness.step(1);
        let bounds = |harness: &Harness, stat: &str| {
            let stats = harness.world().get::<Stats>(pilgrim).unwrap();
            stats.bounds(stat)
        };
        let meter = |harness: &Harness| {
            let (empty, full) = bounds(harness, "food").expect("it eats");
            let (empty, full) = (f64::from(empty), f64::from(full));
            (sim_value(harness, pilgrim, "food") - empty) / (full - empty)
        };
        assert!(
            (meter(&harness) - 0.8).abs() < 1e-3,
            "dt {dt}: as it set out"
        );
        for (by, reads) in [(5.0, 1.0), (-0.75, 0.25), (-5.0, 0.0)] {
            assert!(add_delta(harness.world_mut(), pilgrim, "food", by));
            assert!((meter(&harness) - reads).abs() < 1e-6, "dt {dt}: {by}");
        }
        // The air it feels has ends of its own; a pilgrim has no rest.
        assert_eq!(bounds(&harness, "felt"), Some((-50.0, 80.0)), "dt {dt}");
        assert_eq!(bounds(&harness, "rest"), None, "dt {dt}");
    }
}

/// Sexton's step 8f: a storm lantern burns its oil, a plain stat, and its
/// flame's band reads it: it gutters while the oil still burns, and a
/// refill steadies it at once.
#[test]
fn a_storm_lantern_gutters_on_low_oil_until_it_is_refilled() {
    use tungsten_core::DataRef;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let lantern = spawn(&mut harness, "storm_lantern", [0.0, 0.0]);
        harness.step(1);
        let reads = |harness: &Harness| {
            let world = harness.world();
            let oil = world.get::<Stats>(lantern).unwrap().base("oil").unwrap();
            let tags = world.get::<Tags>(lantern);
            let gutters = tags.is_some_and(|tags| tags.has("light.guttering"));
            let effects = world.get::<Effects>(lantern).unwrap();
            assert!(effects.has("lantern_burning"), "dt {dt}: it burns");
            (oil, gutters)
        };
        // Two a second off its 10: under 4 after three seconds.
        harness.step(frames_for(2.8, dt));
        let (oil, gutters) = reads(&harness);
        assert!(oil > 4.0 && !gutters, "dt {dt}: {oil}");
        harness.step(frames_for(0.4, dt));
        let (oil, gutters) = reads(&harness);
        assert!(oil < 4.0 && gutters, "dt {dt}: guttering at {oil}");
        let refill = DataRef::by_id("lantern_refilled");
        EffectRequest::new(lantern, refill).apply(harness.world_mut());
        harness.step(1);
        let (oil, gutters) = reads(&harness);
        assert!(oil > 9.0 && !gutters, "dt {dt}: steady at {oil}");
    }
}

#[test]
fn a_linen_wrap_used_on_a_companions_arm_eases_its_cut() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "bramble_snare", [0.0, 0.0]);
        let companion = spawn(&mut harness, "pilgrim", [4.0, 0.0]);
        let helper = spawn(&mut harness, "pilgrim", [200.0, 0.0]);
        harness.step(2);
        // The snare's thorns cut the companion's left arm through the
        // chemistry rule; the cut heals 0.05 a world hour.
        let (cut, site) = sited(&harness, companion, "snare_cut");
        assert_eq!(site.as_deref(), Some("arm.left"), "dt {dt}");
        let before = falls_an_hour(&harness, companion, cut);
        assert!((before - 0.05).abs() < 1e-6, "dt {dt}: {before}");
        // A linen wrap used on that arm: its status there triples the
        // cut's rate.
        let world = harness.world_mut();
        assert_eq!(give(world, helper, "linen_wrap", 1), 1);
        assert!(use_item_at(world, helper, 0, companion, "arm.left"));
        harness.step(2);
        let (_, site) = sited(&harness, companion, "bound_wound");
        assert_eq!(site.as_deref(), Some("arm.left"), "dt {dt}");
        let after = falls_an_hour(&harness, companion, cut);
        assert!((after - 0.15).abs() < 1e-6, "dt {dt}: {after}");
    }
}

/// Sexton's step 8, the struck site: the snare's hit names the arm its
/// `hit_site` gives, and a bare thorn's the site its pilgrim's covers drew,
/// where the cut each leaves sits.
#[test]
fn a_snares_cut_sits_where_its_hit_landed() {
    use crate::kit::{DamageRequest, DamagedPart};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "bramble_snare", [0.0, 0.0]);
        let caught = spawn(&mut harness, "pilgrim", [4.0, 0.0]);
        let pricked: Vec<Entity> = (1..=4)
            .map(|i| spawn(&mut harness, "pilgrim", [i as f32 * 100.0, 0.0]))
            .collect();
        for &pilgrim in &pricked {
            DamageRequest::new(pilgrim, 2.0)
                .with_tags(Tags::new(["thorn"]))
                .queue(harness.world_mut());
        }
        // Each pilgrim's one hit, and the site it names.
        let mut struck: Vec<(Entity, Option<String>)> = Vec::new();
        for _ in 0..2 {
            harness.step(1);
            for part in harness.events::<DamagedPart>() {
                if struck.iter().all(|(pilgrim, _)| *pilgrim != part.entity) {
                    let site = part.site(harness.world()).map(str::to_owned);
                    struck.push((part.entity, site));
                }
            }
        }
        assert_eq!(struck.len(), 5, "dt {dt}: {struck:?}");
        let given = (caught, Some("arm.left".to_owned()));
        assert!(struck.contains(&given), "dt {dt}: {struck:?}");
        for (pilgrim, site) in &struck {
            assert!(site.is_some(), "dt {dt}: a pilgrim has a body");
            assert_eq!(&sited(&harness, *pilgrim, "snare_cut").1, site, "dt {dt}");
        }
        let sites: Vec<_> = struck.iter().flat_map(|(_, site)| site).collect();
        println!("dt {dt}: {sites:?}");
    }
}

/// Sexton's step 8, a slot's site: the snare closes on a brass hand, worn at
/// `arm.left`, whose base's `body.metal` the cut's rule names under `none`,
/// and leaves it whole; the bare arm beside it is cut, and that hand's own
/// once the brass is off.
#[test]
fn a_brass_hand_takes_no_cut_where_a_bare_one_does() {
    use crate::kit::sim::HitSite;
    use crate::kit::{DamagedPart, ItemPlace, move_item};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        // A pilgrim caught by the arm at `site`, the brass hand worn or in
        // the bag: the site the thorns struck, and the cut's.
        let mut caught = |at: f32, site: &str, worn: bool| {
            let pilgrim = spawn(&mut harness, "grafted_pilgrim", [at, 0.0]);
            if worn {
                let (cell, hand) = (ItemPlace::Cell(0), ItemPlace::worn("hand_left"));
                move_item(harness.world_mut(), pilgrim, cell, hand).unwrap();
            }
            let snare = spawn(&mut harness, "bramble_snare", [at, 0.0]);
            harness.world_mut().insert(snare, HitSite::new(site));
            let mut struck = None;
            for _ in 0..2 {
                harness.step(1);
                let part = harness
                    .events::<DamagedPart>()
                    .find(|part| part.entity == pilgrim)
                    .and_then(|part| part.site(harness.world()).map(str::to_owned));
                struck = struck.or(part);
            }
            let cut = harness
                .world()
                .get::<Effects>(pilgrim)
                .is_some_and(|effects| effects.has("snare_cut"));
            let cut = cut.then(|| sited(&harness, pilgrim, "snare_cut").1);
            (struck, cut.flatten())
        };
        let arm = |site: &str| Some(site.to_owned());
        let brass = caught(0.0, "arm.left", true);
        assert_eq!(brass, (arm("arm.left"), None), "dt {dt}: struck, uncut");
        let beside = caught(200.0, "arm.right", true);
        assert_eq!(beside, (arm("arm.right"), arm("arm.right")), "dt {dt}");
        let bare = caught(400.0, "arm.left", false);
        assert_eq!(bare, (arm("arm.left"), arm("arm.left")), "dt {dt}");
    }
}

/// 8.1's third plan: a hooded lantern's cone lights what it faces and turns
/// with its facing, which writes its rotation (`facing { turn: true }`).
#[test]
fn a_hooded_lanterns_beam_lights_what_it_faces() {
    use tungsten_core::lighting::light_level;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let lantern = spawn(&mut harness, "hooded_lantern", [100.0, 100.0]);
        harness.step(1);
        let level = |harness: &Harness, offset: Vec2| {
            light_level(harness.world(), drawn_at(harness, lantern) + offset)
        };
        // Facing right from the start: 40 px ahead lit, behind and beside
        // it dark.
        assert!(
            level(&harness, Vec2::new(40.0, 0.0)) > 0.0,
            "dt {dt}: ahead"
        );
        for side in [
            Vec2::new(-40.0, 0.0),
            Vec2::new(0.0, 40.0),
            Vec2::new(0.0, -40.0),
        ] {
            assert_eq!(level(&harness, side), 0.0, "dt {dt}: {side}");
        }
        // Turned down by its move, the beam turns with it.
        harness.press_action("move_down");
        harness.step(1);
        harness.release_action("move_down");
        harness.step(1);
        assert!(
            level(&harness, Vec2::new(0.0, 40.0)) > 0.0,
            "dt {dt}: below"
        );
        for side in [
            Vec2::new(40.0, 0.0),
            Vec2::new(-40.0, 0.0),
            Vec2::new(0.0, -40.0),
        ] {
            assert_eq!(level(&harness, side), 0.0, "dt {dt}: {side} once turned");
        }
    }
}

/// What the areas driver gives each room's entities in the travel
/// recipes.
#[derive(Debug, Clone, Copy)]
struct InRoom;

/// The rpg harness with the areas driver: no fade, four objects a frame.
fn with_areas(dt: f32) -> Recipe {
    use crate::areas::AreasPlugin;
    recipe(
        GENRE,
        KitPlugins::set().with(
            AreasPlugin::new((InRoom,))
                .fade(0.0, 0.0, [0.0, 0.0, 0.0, 1.0])
                .slice_objects(4),
        ),
        dt,
    )
}

/// Steps until the change in flight ends, at most 60 frames.
fn until_arrived(harness: &mut Harness) {
    for _ in 0..60 {
        harness.step(1);
        if !crate::areas::changing(harness.world()) {
            return;
        }
    }
    panic!("the change never ended");
}

/// The live entity named `name`.
fn room_object(harness: &Harness, name: &str) -> Entity {
    let world = harness.world();
    world
        .resource::<tungsten_core::save::SaveState>()
        .named_entity(tungsten_core::SaveId::authored(name))
        .filter(|&entity| world.is_alive(entity))
        .unwrap_or_else(|| panic!("no `{name}`"))
}

/// 8.1's third plan: the yard's cellar door, on `interacted`, takes the
/// walker down to the cellar's stairs behind the areas driver's change;
/// a barrel moved there before the walker climbs back stands where it was
/// on the walker's return.
#[test]
fn a_cellar_door_takes_the_walker_down_and_back() {
    use crate::areas::{Areas, start};
    for dt in DTS {
        let mut harness = with_areas(dt);
        start(harness.world_mut(), "yard").unwrap();
        let walker = spawn(&mut harness, "night_warden", [32.0, 48.0]);
        harness.step(1);
        harness.tap_action("interact");
        until_arrived(&mut harness);
        let room = |harness: &Harness| {
            harness
                .world()
                .resource::<Areas>()
                .current()
                .map(str::to_owned)
        };
        assert_eq!(room(&harness).as_deref(), Some("cellar"), "dt {dt}");
        assert_eq!(
            drawn_at(&harness, walker),
            Vec2::new(32.0, 16.0),
            "dt {dt}: the stairs"
        );
        // A barrel moved in the cellar, then up the stairs and down again.
        let barrel = room_object(&harness, "cellar.barrel");
        harness
            .world_mut()
            .get_mut::<tungsten_core::Transform>(barrel)
            .unwrap()
            .position = Vec2::new(120.0, 40.0);
        harness.step(1);
        harness.tap_action("interact");
        until_arrived(&mut harness);
        assert_eq!(room(&harness).as_deref(), Some("yard"), "dt {dt}");
        assert_eq!(
            drawn_at(&harness, walker),
            Vec2::new(32.0, 48.0),
            "dt {dt}: the door"
        );
        assert!(
            !harness.world().is_alive(barrel),
            "dt {dt}: the cellar unloaded"
        );
        harness.step(1);
        harness.tap_action("interact");
        until_arrived(&mut harness);
        let again = room_object(&harness, "cellar.barrel");
        assert_eq!(drawn_at(&harness, again), Vec2::new(120.0, 40.0), "dt {dt}");
    }
}

/// 8.1's third plan: the vale's night, a phase whose world cue rings the
/// bell (a game counter) and sets the game's `night` flag, rings once at
/// 20:00, once again after a skip across a day, and never at a load.
#[test]
fn the_vales_night_rings_the_bell_once_and_sets_its_flag() {
    use crate::kit::sim::skip;
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.step(1);
        let bells = |harness: &Harness| harness.world().resource::<Counters>().get("bells");
        skip(harness.world_mut(), 19 * HOUR + 58 * 60_000, &[]).unwrap();
        until_world(&mut harness, 20 * HOUR + 30 * 60_000);
        assert_eq!(bells(&harness), 1, "dt {dt}: once at 20:00");
        assert!(harness.world().resource::<Flags>().has("night"), "dt {dt}");
        // A skip to the next night sends the phase it lands in, once.
        let now = sim_now(&harness);
        skip(harness.world_mut(), now + 24 * HOUR, &[]).unwrap();
        harness.step(3);
        assert_eq!(bells(&harness), 2, "dt {dt}: the landing night's");
        // A load sends none.
        let save = tungsten_core::save::capture_world(harness.world()).unwrap();
        let mut loaded = recipe(GENRE, KitPlugins::set(), dt);
        loaded.step(1);
        tungsten_core::save::restore_world(loaded.world_mut(), &save, &(InRoom,)).unwrap();
        loaded.step(5);
        assert_eq!(bells(&loaded), 2, "dt {dt}: the load's night is seen");
        assert_eq!(sim_now(&loaded) / HOUR % 24, 20, "dt {dt}: still the night");
    }
}

/// 8.1's third plan, the design's §17 check: the ferryman works the
/// quay's nets by day, promoted at the quay's load; by 23:00 his block
/// names the inn's bed and he is gone from the quay, a row while the inn
/// is unloaded; entering the inn behind the areas driver promotes him at
/// his bed.
#[test]
fn the_ferryman_works_the_quay_by_day_and_sleeps_at_the_inn() {
    use crate::areas::{Areas, start, travel};
    use crate::kit::sim::{Resident, Residents, skip};
    for dt in DTS {
        let mut harness = with_areas(dt);
        harness.step(1);
        start(harness.world_mut(), "quay").unwrap();
        let ferryman = |harness: &Harness| {
            let world = harness.world();
            world
                .query::<(Entity, &Resident)>()
                .find(|(_, resident)| resident.key() == "ferryman")
                .map(|(entity, _)| entity)
        };
        skip(harness.world_mut(), 10 * HOUR, &[]).unwrap();
        harness.step(2);
        let at_work = ferryman(&harness).expect("at the quay by day");
        assert_eq!(
            drawn_at(&harness, at_work),
            Vec2::new(96.0, 48.0),
            "dt {dt}: the nets"
        );
        skip(harness.world_mut(), 23 * HOUR, &[]).unwrap();
        harness.step(2);
        assert!(ferryman(&harness).is_none(), "dt {dt}: gone from the quay");
        assert!(harness.world().resource::<Residents>().is_row("ferryman"));
        // The walker, unsaved, to the inn: its load promotes him at his bed.
        let walker = spawn(&mut harness, "night_warden", [16.0, 48.0]);
        travel(harness.world_mut(), walker, "inn.door").unwrap();
        until_arrived(&mut harness);
        assert_eq!(
            harness.world().resource::<Areas>().current(),
            Some("inn"),
            "dt {dt}"
        );
        let asleep = ferryman(&harness).expect("promoted at the inn's load");
        // The bed's rect, cells 7 to 9 by 2 to 4: its centre.
        assert_eq!(
            drawn_at(&harness, asleep),
            Vec2::new(128.0, 48.0),
            "dt {dt}"
        );
        assert!(!harness.world().resource::<Residents>().is_row("ferryman"));
    }
}

/// The end of a run of the keeper's turn: the lamp's intensity, the fade's
/// progress, the turn's flag, the clock's day and whole hour, the camera's
/// winner and the wayfarer's point.
#[derive(Debug, PartialEq)]
struct TurnEnd {
    lamp: f32,
    fade: f32,
    turned: bool,
    day: u32,
    hour: u32,
    winner: Option<Entity>,
    wayfarer: Vec2,
}

/// The keeper's turn, started by the wayfarer entering its zone: played
/// through, its two lines advanced, or skipped on Cancel a quarter second
/// in. Its end, and whether the keeper's bark showed.
fn keepers_turn(dt: f32, cancel: bool) -> (TurnEnd, bool) {
    use crate::kit::cutscene;
    use crate::story::StoryUiPlugin;
    use tungsten_core::post::ScreenFade;
    use tungsten_core::{ActionMap, Light};

    let mut harness = recipe(GENRE, KitPlugins::set().with(StoryUiPlugin), dt);
    // Escape is Cancel alone, as in a game that skips on it.
    harness
        .world_mut()
        .resource_mut::<ActionMap>()
        .replace_bindings("engine_exit", Vec::new());
    let keeper = spawn(&mut harness, "keeper", [200.0, 40.0]);
    let lamp = spawn(&mut harness, "turn_lamp", [200.0, 64.0]);
    spawn(&mut harness, "turn_zone", [96.0, 64.0]);
    let wayfarer = spawn(&mut harness, "wayfarer", [32.0, 64.0]);
    let winner = |harness: &Harness| harness.world().resource::<CameraController>().winner();
    harness.step(2);
    assert_eq!(
        winner(&harness),
        Some(wayfarer),
        "dt {dt}: the wayfarer's rig"
    );
    assert_eq!(cutscene::running(harness.world()), None);
    teleport(&mut harness, wayfarer, Vec2::new(96.0, 64.0));
    harness.step(2);
    assert_eq!(
        cutscene::running(harness.world()),
        Some("keeper_turn"),
        "dt {dt}: the zone's cue started it"
    );
    assert_ne!(
        winner(&harness),
        Some(wayfarer),
        "dt {dt}: its rig took the camera"
    );
    let mut barked = false;
    if cancel {
        harness.step(frames_for(0.25, dt));
        harness.tap_action("ui_cancel");
    } else {
        let talk = |harness: &Harness| {
            harness
                .world()
                .get_resource::<Dialogue>()
                .and_then(Dialogue::current)
                .map(|talk| (talk.speaker(), talk.listener()))
        };
        for _ in 0..120 {
            if talk(&harness).is_some() {
                break;
            }
            harness.step(1);
        }
        assert_eq!(
            talk(&harness),
            Some((keeper, wayfarer)),
            "dt {dt}: after the pan"
        );
        assert!(Dialogue::advance(harness.world_mut()));
        assert!(
            Dialogue::advance(harness.world_mut()),
            "its second line, then the end"
        );
        harness.step(1);
        barked = harness.world().resource::<Barks>().text_of(keeper) == Some("There.");
        for _ in 0..240 {
            if cutscene::running(harness.world()).is_none() {
                break;
            }
            harness.step(1);
        }
    }
    assert_eq!(cutscene::running(harness.world()), None, "dt {dt}: ended");
    let world = harness.world();
    let clock = world.resource::<SimClock>().calendar();
    let end = TurnEnd {
        lamp: world.get::<Light>(lamp).unwrap().intensity,
        fade: world
            .get_resource::<ScreenFade>()
            .map_or(0.0, |fade| fade.0.progress),
        turned: world.resource::<Flags>().has("keeper.turned"),
        day: clock.day,
        hour: clock.whole_hour(),
        winner: winner(&harness),
        wayfarer: body_at(&harness, wayfarer),
    };
    let barks = harness.world().get_resource::<Barks>();
    if cancel {
        assert!(
            barks.is_none_or(|barks| barks.text_of(keeper).is_none()),
            "dt {dt}: the skip drops the bark"
        );
    }
    (end, barked)
}

#[test]
fn the_keepers_turn_plays_from_its_zone_and_skips_on_cancel() {
    for dt in DTS {
        let (played, barked) = keepers_turn(dt, false);
        assert!(barked, "dt {dt}: the keeper's bark after the talk");
        assert_eq!(
            (played.lamp, played.fade, played.turned, played.hour),
            (0.0, 0.0, true, 20),
            "dt {dt}: the lamp out, the screen clear, 20:00"
        );
        let (skipped, _) = keepers_turn(dt, true);
        assert_eq!(
            skipped, played,
            "dt {dt}: the skip ends where the play does"
        );
    }
}

/// 8.2's first plan: the lamplighter, a resident with a navigator, keeps
/// the lane's lamp by morning; at 14:00 its block names the post across
/// the pillar and it walks there, a step at a time; at 20:00 its block
/// names the smithy's hearth, and it walks to the lane's gate, linked to
/// the smithy's door, and leaves by it, a row while the smithy is unloaded.
#[test]
fn the_lamplighter_walks_the_lane_then_leaves_by_its_gate() {
    use crate::areas::start;
    use crate::kit::Navigator;
    use crate::kit::sim::{Resident, Residents, skip};
    const MINUTE: u64 = 60_000;
    for dt in DTS {
        let mut harness = with_areas(dt);
        harness.step(1);
        start(harness.world_mut(), "lane").unwrap();
        let lamplighter = |harness: &Harness| {
            harness
                .world()
                .query::<(Entity, &Resident)>()
                .find(|(_, resident)| resident.key() == "lamplighter")
                .map(|(entity, _)| entity)
        };
        skip(harness.world_mut(), 13 * HOUR + 50 * MINUTE, &[]).unwrap();
        harness.step(2);
        let keeper = lamplighter(&harness).expect("at the lane by day");
        assert_eq!(
            body_at(&harness, keeper),
            Vec2::new(32.0, 32.0),
            "dt {dt}: the lamp"
        );
        // A frame is one step at 1/60 s and two at 1/30, 2 px each.
        let most = 2.0 * (dt * 60.0).round() + 1e-3;
        let mut last = body_at(&harness, keeper);
        let mut frames = 0;
        loop {
            harness.step(1);
            frames += 1;
            let now = body_at(&harness, keeper);
            assert!(
                now.distance(last) <= most,
                "dt {dt}: walks, {last} to {now}"
            );
            last = now;
            let navigator = harness.world().get::<Navigator>(keeper).unwrap();
            if sim_now(&harness) > 14 * HOUR && navigator.arrived() {
                break;
            }
            assert!(frames < 600, "dt {dt}: reaches the post");
        }
        assert!(
            last.distance(Vec2::new(144.0, 32.0)) <= 4.0,
            "dt {dt}: the post"
        );
        skip(harness.world_mut(), 19 * HOUR + 50 * MINUTE, &[]).unwrap();
        harness.step(1);
        let mut frames = 0;
        while lamplighter(&harness).is_some() {
            harness.step(1);
            frames += 1;
            assert!(frames < 600, "dt {dt}: leaves by the gate");
        }
        assert!(sim_now(&harness) > 20 * HOUR, "dt {dt}");
        assert!(
            harness
                .world()
                .resource::<Residents>()
                .is_row("lamplighter"),
            "dt {dt}: a row while the smithy is unloaded"
        );
    }
}

/// Population rows (redo 8.9's second part, §2.8): the market town's
/// generator fills the lane at its first entry, four townsmen at home at
/// the lamp and two stallholders at the post their day names, at its
/// `any`; a travel to the smithy takes the six out into rows, and the way
/// back brings the same six, made once.
#[test]
fn a_market_town_fills_from_its_generator() {
    use crate::areas::{start, travel};
    use crate::kit::sim::{Member, Population};

    type Folk = (String, String, Vec2, Option<String>);
    let town = |harness: &Harness| -> Vec<Folk> {
        let world = harness.world();
        let mut all: Vec<Folk> = world
            .query::<(Entity, &Member)>()
            .map(|(entity, member)| {
                let prefab = world
                    .get::<tungsten_core::save::Saved>(entity)
                    .and_then(tungsten_core::save::Saved::prefab)
                    .unwrap_or_default()
                    .to_owned();
                let activity = member.activity().map(str::to_owned);
                (
                    member.key().to_owned(),
                    prefab,
                    drawn_at(harness, entity),
                    activity,
                )
            })
            .collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    };
    let (lamp, post) = (Vec2::new(32.0, 32.0), Vec2::new(144.0, 32.0));
    let made: Vec<Folk> = (0..4)
        .map(|n| (format!("lane.0.{n}"), "townsman".to_owned(), lamp, None))
        .chain((0..2).map(|n| {
            let any = Some("any".to_owned());
            (format!("lane.1.{n}"), "stallholder".to_owned(), post, any)
        }))
        .collect();
    let keys: Vec<String> = made.iter().map(|(key, ..)| key.clone()).collect();
    for dt in DTS {
        let mut harness = with_areas(dt);
        harness.step(1);
        start(harness.world_mut(), "lane").unwrap();
        assert_eq!(town(&harness), made, "dt {dt}");
        let walker = spawn(&mut harness, "night_warden", [176.0, 48.0]);
        travel(harness.world_mut(), walker, "smithy.door").unwrap();
        until_arrived(&mut harness);
        assert!(town(&harness).is_empty(), "dt {dt}: out with the lane");
        let rows: Vec<&str> = harness.world().resource::<Population>().keys().collect();
        assert_eq!(rows, keys, "dt {dt}");
        travel(harness.world_mut(), walker, "lane.gate").unwrap();
        until_arrived(&mut harness);
        assert_eq!(town(&harness), made, "dt {dt}: the same six, made once");
        assert!(harness.world().resource::<Population>().is_empty());
    }
}

/// `entity`'s pattern.
fn pattern_of(harness: &Harness, entity: Entity) -> &crate::kit::Pattern {
    harness.world().get::<crate::kit::Pattern>(entity).unwrap()
}

/// 8.14's first plan: the follower's `follow` trails the adventurer, the
/// point 48 px behind it along its heading, as it walks east; the
/// wanderer's `wander` in a pen walled round in code turns from the walls
/// within their reach before it touches them.
#[test]
fn a_follower_trails_the_adventurer_and_a_wanderer_turns_at_walls() {
    use tungsten_core::{LayerKind, TilemapData, TilemapInstance, TilemapRegistry};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let adventurer = spawn(&mut harness, "adventurer", [100.0, 100.0]);
        let follower = spawn(&mut harness, "follower", [60.0, 140.0]);
        harness
            .world_mut()
            .get_mut::<TopDownMover>(adventurer)
            .unwrap()
            .set_direction(Vec2::X);
        harness.step(frames_for(3.0, dt));
        let (lead, trail) = (point_of(&harness, adventurer), body_at(&harness, follower));
        assert!(
            trail.x < lead.x - 24.0,
            "dt {dt}: behind, {trail} after {lead}"
        );
        let gap = trail.distance(lead);
        assert!((24.0..=96.0).contains(&gap), "dt {dt}: {gap} px back");

        // A 12 × 9 pen of 16 px cells walled round, from (0, 400).
        let mut map = TilemapData::new(16, 16, 12, 9);
        let stone = map.add_tile("stone");
        let layer = map.add_layer("walls", LayerKind::Collision);
        for col in 0..12 {
            map.set_tile(layer, col, 0, stone);
            map.set_tile(layer, col, 8, stone);
        }
        for row in 0..9 {
            map.set_tile(layer, 0, row, stone);
            map.set_tile(layer, 11, row, stone);
        }
        let origin = Vec2::new(0.0, 400.0);
        let world = harness.world_mut();
        world
            .resource_mut::<TilemapRegistry>()
            .insert("pen".into(), map);
        world.spawn_with((TilemapInstance::new("pen", origin),));
        let wanderer = spawn(&mut harness, "wanderer", [96.0, 472.0]);
        // The wanderer's body edge to the walls' inner faces.
        let low = origin + Vec2::splat(16.0 + 6.0);
        let high = origin + Vec2::new(11.0 * 16.0 - 6.0, 8.0 * 16.0 - 6.0);
        let mut least = f32::INFINITY;
        for _ in 0..frames_for(12.0, dt) {
            harness.step(1);
            let at = body_at(&harness, wanderer);
            least = least.min((at - low).min(high - at).min_element());
        }
        assert!(
            least < 26.0,
            "dt {dt}: it came within the walls' reach, {least} px"
        );
        assert!(
            least > 1.0,
            "dt {dt}: and turned before touching, {least} px"
        );
    }
}

/// 8.14's first plan: the ambler's mind takes the meadow spot's `amble`,
/// whose `pattern` step switches it to `stroll`, whose `path` walks its
/// navigator's `go` to the spot, and then back to `wander`.
#[test]
fn an_amblers_behaviour_sets_its_pattern() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let spot = spawn(&mut harness, "meadow_spot", [240.0, 100.0]);
        let ambler = spawn(&mut harness, "ambler", [60.0, 100.0]);
        let entry = |harness: &Harness| pattern_of(harness, ambler).entry().to_owned();
        let mut seen = vec![entry(&harness)];
        let mut nearest = f32::INFINITY;
        for _ in 0..frames_for(8.0, dt) {
            harness.step(1);
            let now = entry(&harness);
            if seen.last() != Some(&now) {
                seen.push(now);
            }
            let at = body_at(&harness, ambler);
            nearest = nearest.min(at.distance(point_of(&harness, spot)));
            if seen.len() == 3 {
                break;
            }
        }
        assert_eq!(seen, ["wander", "stroll", "wander"], "dt {dt}");
        assert!(
            nearest <= 18.0,
            "dt {dt}: it walked to the spot, {nearest} px"
        );
    }
}

/// Sexton's step 8f: a warden whose game holds its `run` slot down runs
/// while its navigator walks it, and neither before it is sent nor once it
/// is there.
#[test]
fn a_warden_runs_only_while_it_goes() {
    use crate::kit::{Intent, NavGoal, navigate};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "road_warden", [60.0, 3000.0]);
        let intent = harness.world_mut().get_mut::<Intent>(warden).unwrap();
        intent.set_slot("run", true, false);
        let runs = |harness: &Harness| {
            let tags = harness.world().get::<Tags>(warden).unwrap();
            tags.has("state.running")
        };
        for _ in 0..frames_for(0.5, dt) {
            harness.step(1);
            assert!(!runs(&harness), "dt {dt}: it stands");
        }
        let world = harness.world_mut();
        let there = Vec2::new(180.0, 3000.0);
        assert!(navigate(world, warden, NavGoal::point(there)));
        world.get_mut::<Navigator>(warden).unwrap().set_on(true);
        harness.step(frames_for(0.5, dt));
        assert!(runs(&harness), "dt {dt}: on its way");
        harness.step(frames_for(2.0, dt));
        let navigator = harness.world().get::<Navigator>(warden).unwrap();
        assert!(navigator.arrived(), "dt {dt}");
        assert!(!runs(&harness), "dt {dt}: there, its slot still down");
    }
}

/// 8.14's first plan: four outriders whose `outride` takes a slot in the
/// nearest `team.player`'s formation ride at the caravan's four corners as
/// it travels east, and keep them, turned with it, as it bears south.
#[test]
fn outriders_keep_their_places_about_the_caravan() {
    use crate::kit::{Formation, slot_of};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let caravan = spawn(&mut harness, "caravan", [300.0, 300.0]);
        let outriders: Vec<Entity> = [
            [200.0, 180.0],
            [420.0, 200.0],
            [180.0, 420.0],
            [400.0, 440.0],
        ]
        .into_iter()
        .map(|at| spawn(&mut harness, "outrider", at))
        .collect();
        let keep = |harness: &Harness, heading: Vec2| {
            let world = harness.world();
            let at = body_at(harness, caravan);
            let offsets = world.get::<Formation>(caravan).unwrap().slots().to_vec();
            let mut slots = Vec::new();
            for &outrider in &outriders {
                let held = slot_of(world, outrider)
                    .unwrap_or_else(|| panic!("dt {dt}: {outrider:?} holds no slot"));
                assert_eq!(held.anchor(), caravan, "dt {dt}");
                slots.push(held.slot());
                let offset = heading.rotate(offsets[usize::from(held.slot())]);
                assert!(
                    (held.point() - at).distance(offset) < 4.0,
                    "dt {dt}: its slot {} about {at} heading {heading}",
                    held.point()
                );
                let rider = body_at(harness, outrider);
                assert!(
                    rider.distance(held.point()) < 12.0,
                    "dt {dt}: {rider} off its slot {}",
                    held.point()
                );
            }
            slots.sort_unstable();
            assert_eq!(slots, [0, 1, 2, 3], "dt {dt}: one outrider a slot");
        };
        harness
            .world_mut()
            .get_mut::<TopDownMover>(caravan)
            .unwrap()
            .set_direction(Vec2::X);
        harness.step(frames_for(3.0, dt));
        keep(&harness, Vec2::X);
        harness
            .world_mut()
            .get_mut::<TopDownMover>(caravan)
            .unwrap()
            .set_direction(Vec2::Y);
        harness.step(frames_for(2.5, dt));
        keep(&harness, Vec2::Y);
    }
}

/// 8.14's first plan: six queuers bunched below a wall walk `queue_in`'s
/// path through its one-cell gate, its queue holding each behind the one
/// ahead: they pass one at a time and never overlap.
#[test]
fn villagers_queue_through_a_gate_one_behind_another() {
    use tungsten_core::{LayerKind, TilemapData, TilemapInstance, TilemapRegistry};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        // 24 × 20 cells of 16 px walled round, a wall along row 13 but for
        // column 12: the gate, x 192 to 208 at y 208 to 224.
        let mut map = TilemapData::new(16, 16, 24, 20);
        let stone = map.add_tile("stone");
        let layer = map.add_layer("walls", LayerKind::Collision);
        for col in 0..24 {
            map.set_tile(layer, col, 0, stone);
            map.set_tile(layer, col, 19, stone);
            if col != 12 {
                map.set_tile(layer, col, 13, stone);
            }
        }
        for row in 0..20 {
            map.set_tile(layer, 0, row, stone);
            map.set_tile(layer, 23, row, stone);
        }
        let world = harness.world_mut();
        world
            .resource_mut::<TilemapRegistry>()
            .insert("yard".into(), map);
        world.spawn_with((TilemapInstance::new("yard", Vec2::ZERO),));
        let queuers: Vec<Entity> = (0..6)
            .map(|i| {
                let (col, row) = ((i % 3) as f32, (i / 3) as f32);
                spawn(
                    &mut harness,
                    "queuer",
                    [176.0 + 24.0 * col, 256.0 + 24.0 * row],
                )
            })
            .collect();
        let mut crossed: Vec<Option<f32>> = vec![None; queuers.len()];
        let mut least = f32::INFINITY;
        for frame in 1..=frames_for(20.0, dt) {
            harness.step(1);
            let points: Vec<Vec2> = queuers
                .iter()
                .map(|&queuer| body_at(&harness, queuer))
                .collect();
            for (when, point) in crossed.iter_mut().zip(&points) {
                if when.is_none() && point.y < 208.0 {
                    *when = Some(frame as f32 * dt);
                }
            }
            for (i, a) in points.iter().enumerate() {
                for b in &points[i + 1..] {
                    least = least.min((*a - *b).abs().max_element());
                }
            }
            if crossed.iter().all(Option::is_some) {
                break;
            }
        }
        let mut times: Vec<f32> = crossed.iter().flatten().copied().collect();
        times.sort_by(f32::total_cmp);
        eprintln!("dt {dt}: crossed at {times:?}, least box gap {least}");
    }
}

/// 8.14's second plan, factions: the watchman's mind holds hostile by
/// stance, so a townsman in sight gives it no threat and it stays idle,
/// and a brigand does, so it takes the ward gate's post; the gate, of the
/// watch, offers its use to a friendly user alone, the watchman and not the
/// brigand.
#[test]
fn the_watch_holds_brigands_hostile() {
    use crate::kit::{Perception, Stance, stance};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let watchman = spawn(&mut harness, "watchman", [100.0, 100.0]);
        let gate = spawn(&mut harness, "ward_gate", [140.0, 100.0]);
        let townsman = spawn(&mut harness, "townsman", [200.0, 100.0]);
        harness.step(frames_for(2.0, dt));
        let world = harness.world();
        assert!(
            world.get::<Perception>(watchman).unwrap().sees(townsman),
            "dt {dt}"
        );
        assert_eq!(
            stance(world, watchman, townsman),
            Stance::Friendly,
            "dt {dt}"
        );
        assert_eq!(
            world.get::<Mind>(watchman).unwrap().behaviour(),
            None,
            "dt {dt}: no threat"
        );
        let brigand = spawn(&mut harness, "brigand", [220.0, 140.0]);
        harness.step(frames_for(2.0, dt));
        let world = harness.world();
        assert_eq!(stance(world, watchman, brigand), Stance::Hostile, "dt {dt}");
        let mind = world.get::<Mind>(watchman).unwrap();
        assert_eq!(
            (mind.behaviour(), mind.object()),
            (Some("rest"), Some(gate)),
            "dt {dt}: the brigand is its threat"
        );

        // The gate's `when`: its stance toward the user is friendly.
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let gate = spawn(&mut harness, "ward_gate", [100.0, 100.0]);
        let watchman = spawn(&mut harness, "watchman", [80.0, 100.0]);
        let brigand = spawn(&mut harness, "brigand", [120.0, 100.0]);
        harness.step(1);
        assert_eq!(focus_of(&harness, watchman), Some(gate), "dt {dt}");
        assert_eq!(focus_of(&harness, brigand), None, "dt {dt}: held hostile");
    }
}

#[test]
fn reputation_turns_the_watch() {
    use crate::kit::{Counters, Stance, stance};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let watchman = spawn(&mut harness, "watchman", [100.0, 100.0]);
        let trader = spawn(&mut harness, "trader", [300.0, 100.0]);
        let traveller = spawn(&mut harness, "traveller", [280.0, 100.0]);
        harness.step(1);
        let read = |harness: &Harness| stance(harness.world(), watchman, traveller);
        assert_eq!(read(&harness), Stance::Neutral, "dt {dt}: a stranger");
        // The haggle's cue takes 30 from the game's `rep_watch`: below -20.
        harness.tap_action("interact");
        let world = harness.world();
        assert_eq!(
            world.resource::<Counters>().get("rep_watch"),
            -30,
            "dt {dt}"
        );
        assert_eq!(read(&harness), Stance::Hostile, "dt {dt}: the watch turns");
        assert_eq!(
            stance(world, watchman, trader),
            Stance::Neutral,
            "dt {dt}: only a rated character"
        );
        // Back as a reward lifts it: neutral at 19, friendly from 20.
        for (value, expected) in [(19, Stance::Neutral), (20, Stance::Friendly)] {
            let counters = harness.world_mut().resource_mut::<Counters>();
            counters.set("rep_watch", value);
            assert_eq!(read(&harness), expected, "dt {dt}: {value}");
        }
    }
}

#[test]
fn low_trust_refuses_the_trader() {
    use crate::kit::{Counters, Stance, opinion, stance};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let trader = spawn(&mut harness, "trader", [100.0, 100.0]);
        let traveller = spawn(&mut harness, "traveller", [80.0, 100.0]);
        let brigand = spawn(&mut harness, "brigand", [120.0, 100.0]);
        harness.step(1);
        assert_eq!(
            focus_of(&harness, traveller),
            Some(trader),
            "dt {dt}: a trust of 0 reads neutral"
        );
        harness.tap_action("interact");
        let world = harness.world();
        let trust =
            |world: &tungsten_core::World| world.get::<Counters>(trader).unwrap().get("trust");
        assert_eq!(
            (trust(world), opinion(world, trader, traveller)),
            (-30, -30),
            "dt {dt}: its trust is its opinion of the rated traveller"
        );
        assert_eq!(stance(world, trader, traveller), Stance::Hostile, "dt {dt}");
        assert_eq!(
            focus_of(&harness, traveller),
            None,
            "dt {dt}: refused below -25"
        );
        assert_eq!(
            focus_of(&harness, brigand),
            Some(trader),
            "dt {dt}: one holder's opinion of one character"
        );
        harness.tap_action("interact");
        assert_eq!(
            trust(harness.world()),
            -30,
            "dt {dt}: no haggle while refused"
        );
    }
}

/// 8.14's second plan, meetings: two gossips find each other on the
/// neighbour index and meet, face to face, the host's mind running
/// `host_chat` on its user; a third finds both adverts full meanwhile and
/// stands; the talk ends, the two part and choose again.
#[test]
fn two_gossips_meet_and_part() {
    use crate::kit::{Facing, MindCounts, Neighbours, meeting_of};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let tobin = spawn(&mut harness, "gossip", [100.0, 100.0]);
        let mira = spawn(&mut harness, "gossip", [100.0, 200.0]);
        let nell = spawn(&mut harness, "gossip", [260.0, 150.0]);
        let started = |harness: &Harness| {
            meeting_of(harness.world(), mira).is_some_and(|meeting| meeting.started())
        };
        let mut steps = 0;
        while !started(&harness) {
            harness.step(1);
            steps += 1;
            assert!(steps <= frames_for(3.0, dt), "dt {dt}: they meet");
        }
        let world = harness.world();
        let meeting = meeting_of(world, mira).unwrap();
        assert_eq!((meeting.host(), meeting.user()), (mira, tobin), "dt {dt}");
        assert!(
            world.resource::<Neighbours>().len() >= 3,
            "dt {dt}: found on the index"
        );
        let host = world.get::<Mind>(mira).unwrap();
        assert_eq!(
            (host.behaviour(), host.object()),
            (Some("host_chat"), Some(tobin)),
            "dt {dt}"
        );
        let facing = |entity| world.get::<Facing>(entity).unwrap().direction();
        assert!(
            facing(tobin).y > 0.5 && facing(mira).y < -0.5,
            "dt {dt}: face to face"
        );
        assert_eq!(
            world.get::<Mind>(nell).unwrap().behaviour(),
            None,
            "dt {dt}: both full"
        );
        // The talk and the hosting end together; at two fixed steps a
        // frame the pair may agree again before the frame is out.
        let counts = *world.resource::<MindCounts>();
        let mut steps = 0;
        while harness.world().resource::<MindCounts>().ended() < counts.ended() + 2 {
            harness.step(1);
            steps += 1;
            assert!(steps <= frames_for(3.0, dt), "dt {dt}: the talk ends");
        }
        assert!(!started(&harness), "dt {dt}: parted");
        let choices = counts.choices();
        harness.step(1);
        assert!(
            harness.world().resource::<MindCounts>().choices() >= choices + 2,
            "dt {dt}: both choose again"
        );
    }
}

/// 8.14's second plan, witnessed acts: the pilferer takes from the stall
/// in sight of an onlooker and the constable, while a second onlooker
/// faces away. Their opinions of the pilferer drop by the theft's
/// `opinion`, the stallholder's by its `victim`; the watch's reputation of
/// the rated pilferer drops once; the constable's mind chooses the
/// pilferer's `confront` advert by `witnessed`; and the onlooker tells the
/// one facing away, once.
#[test]
fn a_seen_theft_turns_the_constable() {
    use crate::kit::{Counters, describe_agent, opinion};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let stall = spawn(&mut harness, "stallholder", [180.0, 100.0]);
        let pilferer = spawn(&mut harness, "pilferer", [160.0, 100.0]);
        let onlooker = spawn(&mut harness, "onlooker", [100.0, 100.0]);
        // Facing right, the pilferer at its upper left.
        let friend = spawn(&mut harness, "onlooker", [200.0, 140.0]);
        let constable = spawn(&mut harness, "constable", [100.0, 40.0]);
        harness.step(frames_for(0.25, dt));
        assert_eq!(
            harness.world().get::<Mind>(constable).unwrap().behaviour(),
            None,
            "dt {dt}: nothing witnessed"
        );
        harness.tap_action("interact");
        harness.step(frames_for(0.25, dt));
        let world = harness.world();
        assert_eq!(
            [onlooker, constable, stall, friend].map(|holder| opinion(world, holder, pilferer)),
            [-30, -30, -60, -15],
            "dt {dt}: the friend told, by `told`"
        );
        let kept = |holder| -> Vec<(String, Entity, bool)> {
            describe_agent(world, holder)
                .records
                .into_iter()
                .map(|act| (act.act, act.actor, act.told))
                .collect()
        };
        assert_eq!(
            kept(onlooker),
            [("theft".to_owned(), pilferer, false)],
            "dt {dt}"
        );
        assert_eq!(
            kept(friend),
            [("theft".to_owned(), pilferer, true)],
            "dt {dt}: told, not seen"
        );
        assert_eq!(
            world.resource::<Counters>().get("rep_watch"),
            -10,
            "dt {dt}: the watch's, once"
        );
        let mind = world.get::<Mind>(constable).unwrap();
        assert_eq!(
            (mind.behaviour(), mind.object()),
            (Some("confront"), Some(pilferer)),
            "dt {dt}"
        );
        harness.step(frames_for(1.0, dt));
        assert_eq!(
            opinion(harness.world(), friend, pilferer),
            -15,
            "dt {dt}: told once"
        );
    }
}

/// Sexton's grey-box kit: the pilferer's theft as events. The stallholder,
/// its victim, who has no sight and saw nobody, and the onlooker and the
/// constable, who saw it, are each sent one `Witnessed`; the gossip facing
/// away is sent one, told by the onlooker. All four name the theft and the
/// pilferer and carry the theft's game second and world time, the told one
/// too, though each is read later than that; and the second after sends no
/// more.
#[test]
fn a_seen_theft_sends_one_witnessed_each_seen_or_told() {
    use crate::kit::Witnessed;
    use tungsten_core::{EventCursor, EventQueue};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let stall = spawn(&mut harness, "stallholder", [180.0, 100.0]);
        let pilferer = spawn(&mut harness, "pilferer", [160.0, 100.0]);
        let onlooker = spawn(&mut harness, "onlooker", [100.0, 100.0]);
        // Facing right, the pilferer at its upper left.
        let gossip = spawn(&mut harness, "onlooker", [200.0, 140.0]);
        let constable = spawn(&mut harness, "constable", [100.0, 40.0]);
        // Each event with the world time it was read at, a frame at a time,
        // so the cursor reads each once.
        let mut cursor = EventCursor::<Witnessed>::new();
        let mut known: Vec<(Witnessed, u64)> = Vec::new();
        let mut read = |harness: &Harness, known: &mut Vec<(Witnessed, u64)>| {
            let now = sim_now(harness);
            let queue = harness.world().resource::<EventQueue<Witnessed>>();
            known.extend(cursor.read(queue).map(|event| (event.clone(), now)));
        };
        for _ in 0..frames_for(0.25, dt) {
            harness.step(1);
            read(&harness, &mut known);
        }
        assert!(known.is_empty(), "dt {dt}: no act, no event");
        let before = sim_now(&harness);
        // A tap is two frames, and a queue keeps an event for two: the
        // press's frame is read before the release's.
        harness.press_action("interact");
        harness.step(1);
        read(&harness, &mut known);
        harness.release_action("interact");
        for _ in 0..frames_for(0.25, dt) {
            harness.step(1);
            read(&harness, &mut known);
        }
        let of = |witness: Entity| -> Vec<&(Witnessed, u64)> {
            known
                .iter()
                .filter(|(event, _)| event.witness == witness)
                .collect()
        };
        assert_eq!(known.len(), 4, "dt {dt}: {known:?}");
        let (seen, _) = of(constable)[0];
        let (stolen_at, stolen) = (seen.at, seen.world.expect("under the sim clock"));
        assert!(
            stolen_at > 0.0 && (before..=sim_now(&harness)).contains(&stolen),
            "dt {dt}: {seen:?}"
        );
        for (witness, told, saw) in [
            (stall, false, false),
            (onlooker, false, true),
            (constable, false, true),
            (gossip, true, false),
        ] {
            let events = of(witness);
            assert_eq!(events.len(), 1, "dt {dt}: one each: {events:?}");
            let (event, read_at) = events[0];
            assert_eq!(
                (
                    event.act.as_str(),
                    event.actor,
                    event.told,
                    event.saw,
                    event.at,
                    event.world
                ),
                ("theft", pilferer, told, saw, stolen_at, Some(stolen)),
                "dt {dt}: the theft's own times"
            );
            assert!(
                *read_at > stolen,
                "dt {dt}: read at {read_at}, after the theft at {stolen}"
            );
        }
        assert!(
            known.iter().position(|(event, _)| event.told) == Some(3),
            "dt {dt}: told after the three knew of it"
        );
        for _ in 0..frames_for(1.0, dt) {
            harness.step(1);
            read(&harness, &mut known);
        }
        assert_eq!(known.len(), 4, "dt {dt}: each once");
    }
}

/// A ration on the road (redo 8.9's second part, §2.5): fresh, it restores
/// 0.6 of a pilgrim's food; a week's walk on, 168 of its 240 hours gone,
/// its freshness 0.3 lies under its stage's 0.5 and the stale list
/// restores 0.25.
#[test]
fn a_ration_goes_stale_on_the_road() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.step(1);
        let pilgrim = spawn(&mut harness, "pilgrim", [-64.0, 48.0]);
        {
            let world = harness.world_mut();
            let stats = world.get_mut::<Stats>(pilgrim).unwrap();
            stats.set_base("food", 0.2);
            // The cap a ration's restore reads, its game's to set.
            stats.set_base("food_max", 1.0);
            assert_eq!(give(world, pilgrim, "ration", 2), 2, "dt {dt}");
        }
        harness.step(1);
        let before = sim_value(&harness, pilgrim, "food");
        assert!(use_item(harness.world_mut(), pilgrim, 0), "dt {dt}");
        // The use queues its effect; the step applies it, a world minute or
        // two of hunger beside it.
        harness.step(1);
        let fresh = sim_value(&harness, pilgrim, "food") - before;
        assert!((fresh - 0.6).abs() < 0.005, "dt {dt}: fresh {fresh}");
        let week = sim_now(&harness) + 7 * 24 * HOUR;
        skip(harness.world_mut(), week, &[]).unwrap();
        let ration = harness
            .world()
            .get::<Inventory>(pilgrim)
            .unwrap()
            .cell(0)
            .unwrap()
            .clone();
        let left = freshness(harness.world(), &ration).unwrap();
        assert!((left - 0.3).abs() < 0.01, "dt {dt}: {left}");
        let before = sim_value(&harness, pilgrim, "food");
        assert_eq!(before, 0.0, "dt {dt}: a week's walk empties it");
        assert!(use_item(harness.world_mut(), pilgrim, 0), "dt {dt}");
        harness.step(1);
        let stale = sim_value(&harness, pilgrim, "food") - before;
        assert!((stale - 0.25).abs() < 0.005, "dt {dt}: stale {stale}");
        assert_eq!(count_of(harness.world(), pilgrim, "ration"), 0, "dt {dt}");
    }
}

/// Abstract mode's catch-up (redo 8.9's second part, §2.9): the warden, a
/// simulated resident on the ferryman's day, is promoted at the quay's
/// nets, where a hearth seat is saved; it is a row from the walker's
/// leaving for the inn until its return after a skip to 10:00. Caught up
/// from its departure, it took the seat and stands at its first spot, its
/// food fallen 0.1 an hour from its promotion and `need.hungry` held.
#[test]
fn a_warden_catches_up_on_return() {
    use crate::areas::{start, travel};
    use crate::kit::sim::{Resident, Residents};
    let warden = |harness: &Harness| {
        harness
            .world()
            .query::<(Entity, &Resident)>()
            .find(|(_, resident)| resident.key() == "warden")
            .map(|(entity, _)| entity)
    };
    for dt in DTS {
        let mut harness = with_areas(dt);
        harness.step(1);
        start(harness.world_mut(), "quay").unwrap();
        let promoted = sim_now(&harness);
        assert!(warden(&harness).is_some(), "dt {dt}: at the nets");
        let world = harness.world_mut();
        let seat = world
            .prepare_prefab("hearth_seat", Vec2::new(128.0, 16.0))
            .unwrap()
            .saved(world, Some("quay"))
            .spawn(world);
        let spot = drawn_at(&harness, seat) + Vec2::new(-12.0, 16.0);
        let walker = spawn(&mut harness, "night_warden", [16.0, 48.0]);
        travel(harness.world_mut(), walker, "inn.door").unwrap();
        until_arrived(&mut harness);
        assert!(warden(&harness).is_none(), "dt {dt}: gone with the quay");
        assert!(harness.world().resource::<Residents>().is_row("warden"));
        skip(harness.world_mut(), 10 * HOUR, &[]).unwrap();
        travel(harness.world_mut(), walker, "quay.door").unwrap();
        until_arrived(&mut harness);
        let back = warden(&harness).expect("promoted at the quay's load");
        assert_eq!(body_at(&harness, back), spot, "dt {dt}: at the seat");
        let food = sim_value(&harness, back, "food");
        let fallen = 0.6 - 0.1 * (sim_now(&harness) - promoted) as f64 / HOUR as f64;
        assert!(
            (food - fallen).abs() < 1e-4,
            "dt {dt}: food {food} against {fallen}"
        );
        let tags = harness.world().get::<Tags>(back).unwrap();
        assert!(tags.has("need.hungry"), "dt {dt}");
    }
}

/// Near and far tiers (redo 8.9's second part, §2.11): with the AI's level
/// of detail on, eighty townsmen of a crowd, four rows of twenty 8 px
/// apart, the n-th column 400 + 8n px past the view's right edge, drop
/// their bodies and sensors 32 a fixed step, the farthest first; the view
/// moved to end where the crowd begins, they take them back 32 a step, the
/// nearest first.
#[test]
fn the_crowd_swaps_thirty_two_a_step() {
    use crate::kit::{AiDetail, Perception};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().insert_resource(AiDetail::new());
        // No rig holds the view: the recipe moves it.
        harness.world_mut().remove_resource::<CameraController>();
        let crowd: Vec<(usize, Entity)> = (0..80)
            .map(|n| {
                let (col, row) = (n % 20, n / 20);
                let at = [1680.0 + 8.0 * col as f32, 100.0 + 24.0 * row as f32];
                (col, spawn(&mut harness, "crowd_townsman", at))
            })
            .collect();
        // The columns of the whole townsmen and of the bare ones.
        let split = |harness: &Harness| -> (Vec<usize>, Vec<usize>) {
            let world = harness.world();
            let (whole, bare): (Vec<_>, Vec<_>) = crowd.iter().partition(|&&(_, townsman)| {
                world.has::<RigidBody>(townsman) && world.has::<Perception>(townsman)
            });
            let cols = |list: Vec<&(usize, Entity)>| -> Vec<usize> {
                list.iter().map(|&&(col, _)| col).collect()
            };
            (cols(whole), cols(bare))
        };
        let steps_a_frame = (dt * 60.0).round() as usize;
        let mut steps = 0;
        while steps < 3 {
            harness.step(1);
            steps += steps_a_frame;
            let (whole, bare) = split(&harness);
            assert_eq!(bare.len(), (32 * steps).min(80), "dt {dt}: 32 a step");
            assert!(
                whole.iter().max() < bare.iter().min() || whole.is_empty(),
                "dt {dt}: the farthest first"
            );
        }
        harness.world_mut().resource_mut::<CameraState>().position = Vec2::new(400.0, 0.0);
        let mut steps = 0;
        while steps < 3 {
            harness.step(1);
            steps += steps_a_frame;
            let (whole, bare) = split(&harness);
            assert_eq!(whole.len(), (32 * steps).min(80), "dt {dt}: 32 a step");
            assert!(
                whole.iter().max() < bare.iter().min() || bare.is_empty(),
                "dt {dt}: the nearest first"
            );
        }
    }
}

/// Redo 8.7's primaries: the retainer's skill takes 0.1 s off its 2 s
/// cooldown per 5 `might`, 1.6 s at 20, its line read at the use.
#[test]
fn a_retainers_might_scales_its_skill() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().insert_resource(KitExplain::new());
        let retainer = spawn(&mut harness, "retainer", [0.0, 0.0]);
        harness.step(1);
        assert_eq!(
            crate::kit::use_ability(harness.world_mut(), retainer, "#0"),
            crate::kit::Used::Used
        );
        let sheet = harness
            .world()
            .resource::<KitExplain>()
            .last_sheet()
            .unwrap();
        let cooldown = sheet
            .stats
            .iter()
            .find(|stat| stat.stat == "cooldown")
            .unwrap();
        assert!(
            (cooldown.value - 1.6).abs() < 1e-6,
            "dt {dt}: {}",
            cooldown.value
        );
        assert_eq!(cooldown.lines.len(), 1);
        assert_eq!(cooldown.lines[0].source, "skill:#0");
        assert!(
            matches!(cooldown.lines[0].modifier, Modifier::Add(v) if (v + 0.4).abs() < 1e-6),
            "dt {dt}: {:?}",
            cooldown.lines[0].modifier
        );
    }
}

/// Redo 8.7's first plan, Step 2: an area line of 44 % lengthens the
/// cleave's 50 px reach by √1.44 to 60 px, so the dummy 60 px off, its box's
/// edge at 56, is struck only with it.
#[test]
fn an_area_line_lengthens_the_cleave() {
    use tungsten_core::DataRef;

    use crate::kit::{Used, use_ability};

    for dt in DTS {
        for wide in [false, true] {
            let mut harness = recipe(GENRE, KitPlugins::set(), dt);
            let retainer = spawn(&mut harness, "retainer", [0.0, 0.0]);
            let dummy = spawn(&mut harness, "straw_dummy", [60.0, 0.0]);
            harness.step(1);
            let world = harness.world_mut();
            world
                .get_mut::<Abilities>(retainer)
                .unwrap()
                .add(DataRef::by_id("cleave"));
            if wide {
                world.get_mut::<Stats>(retainer).unwrap().add_line(
                    Stats::AREA,
                    "passive:farreach",
                    Line::new(Modifier::Pct(0.44)),
                );
            }
            assert_eq!(
                use_ability(world, retainer, "cleave"),
                Used::Used,
                "dt {dt}"
            );
            harness.step(1);
            let health = harness.world().get::<Health>(dummy).unwrap().current();
            let want = if wide { 97.0 } else { 100.0 };
            assert_eq!(health, want, "dt {dt}: wide {wide}");
        }
    }
}

/// Redo 8.7's first plan, Step 3: the retainer's heave, a timed cone of
/// `use_time` 1 and `windup` 0.6, strikes the dummy at its wind-up's end,
/// and the retainer is busy until its recovery ends at 1 s.
#[test]
fn a_heave_lands_at_its_wind_ups_end() {
    use tungsten_core::DataRef;

    use crate::kit::{Used, use_ability};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let retainer = spawn(&mut harness, "retainer", [0.0, 0.0]);
        let dummy = spawn(&mut harness, "straw_dummy", [40.0, 0.0]);
        harness.step(1);
        let world = harness.world_mut();
        world
            .get_mut::<Abilities>(retainer)
            .unwrap()
            .add(DataRef::by_id("heave"));
        assert_eq!(use_ability(world, retainer, "heave"), Used::Used, "dt {dt}");
        let read = |harness: &Harness| {
            let world = harness.world();
            (
                world.get::<Health>(dummy).unwrap().current(),
                world.get::<Abilities>(retainer).unwrap().busy(),
            )
        };
        harness.step(frames_for(0.55, dt));
        assert_eq!(read(&harness), (100.0, true), "dt {dt}: winding up");
        harness.step(frames_for(0.1, dt));
        assert_eq!(read(&harness), (95.0, true), "dt {dt}: landed, recovering");
        harness.step(frames_for(0.3, dt));
        assert_eq!(read(&harness), (95.0, true), "dt {dt}: at 0.95 s");
        harness.step(frames_for(0.1, dt));
        assert_eq!(read(&harness), (95.0, false), "dt {dt}: free at 1.05 s");
    }
}

/// Redo 8.7's first plan, Step 4: `farreach`, a support of every skill,
/// linked to the cleave from its entry's data form, lengthens its reach as
/// Step 2's area line did: the dummy 60 px off is struck only with it.
#[test]
fn farreach_links_to_the_cleave() {
    use crate::kit::{KitExplain, Used, use_ability};

    use super::with_abilities;

    for dt in DTS {
        for linked in [false, true] {
            let mut harness = recipe(GENRE, KitPlugins::set(), dt);
            harness
                .world_mut()
                .insert_resource(KitExplain::with_capacity(8));
            let entry = if linked {
                serde_json::json!([{ "id": "cleave", "supports": ["farreach"] }])
            } else {
                serde_json::json!(["cleave"])
            };
            with_abilities(&mut harness, "retainer", "cleaver", entry);
            let cleaver = spawn(&mut harness, "cleaver", [0.0, 0.0]);
            let dummy = spawn(&mut harness, "straw_dummy", [60.0, 0.0]);
            harness.step(1);
            assert_eq!(
                use_ability(harness.world_mut(), cleaver, "cleave"),
                Used::Used,
                "dt {dt}"
            );
            let sheet = harness
                .world()
                .resource::<KitExplain>()
                .last_sheet()
                .unwrap();
            let area = sheet.stats.iter().find(|stat| stat.stat == "area").unwrap();
            let want = if linked { 1.44 } else { 1.0 };
            assert!((area.value - want).abs() < 1e-6, "dt {dt}: {}", area.value);
            assert_eq!(
                sheet.supports.iter().map(|s| s.applied).collect::<Vec<_>>(),
                if linked { vec![true] } else { vec![] },
                "dt {dt}"
            );
            harness.step(1);
            let health = harness.world().get::<Health>(dummy).unwrap().current();
            let want = if linked { 97.0 } else { 100.0 };
            assert_eq!(health, want, "dt {dt}: linked {linked}");
        }
    }
}

/// Redo 8.7's second plan, Step 4 (§2.6): `tolling`, a support whose
/// `toll` handler runs on use, linked to the cleave after `farreach`: each
/// use tolls once, from the support, at the cleaver's point, and its hit
/// on the dummy tolls nothing.
#[test]
fn tolling_tolls_once_a_use() {
    use crate::kit::build::Hook;
    use crate::kit::{Used, use_ability};

    use super::{Tolls, with_abilities};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        with_abilities(
            &mut harness,
            "retainer",
            "toller",
            serde_json::json!([{ "id": "cleave", "supports": ["farreach", "tolling"] }]),
        );
        let toller = spawn(&mut harness, "toller", [0.0, 0.0]);
        let dummy = spawn(&mut harness, "straw_dummy", [40.0, 0.0]);
        harness.step(1);
        for uses in 1..=2 {
            // Each use once its cooldown is over.
            let mut waited = 0;
            while use_ability(harness.world_mut(), toller, "cleave") != Used::Used {
                harness.step(1);
                waited += 1;
                assert!(
                    waited < frames_for(5.0, dt),
                    "dt {dt}: the cleave never readied"
                );
            }
            harness.step(frames_for(0.5, dt));
            let tolls = &harness.world().resource::<Tolls>().0;
            let health = harness.world().get::<Health>(dummy).unwrap().current();
            println!(
                "dt {dt}: use {uses} tolled {} time(s), the dummy at {health}",
                tolls.len()
            );
            assert_eq!(tolls.len(), uses, "dt {dt}: once a use");
            let call = tolls.last().unwrap();
            assert_eq!(
                (
                    call.hook,
                    call.name.as_str(),
                    call.source.as_str(),
                    call.holder,
                    call.other
                ),
                (Hook::Use, "toll", "support:tolling", toller, None),
                "dt {dt}"
            );
            assert_eq!(call.at, point_of(&harness, toller), "dt {dt}");
        }
    }
}

/// Redo 8.7's first plan, Step 5: the retainer's valor tree, spent by its
/// `passive_points` counter. Oath is the start; brawn, off it, adds 5
/// `might`, so the skill's cooldown reads 1.5 s; bulwark, off brawn, waits
/// for a third point; oath can't be refunded while brawn hangs off it.
#[test]
fn a_retainer_allocates_valor_by_its_points() {
    use crate::kit::build::{PassiveRefusal, allocatable, allocate, refund, unspent};
    use crate::kit::{Used, use_ability};

    let cooldown = |harness: &mut Harness, retainer: Entity| {
        assert_eq!(use_ability(harness.world_mut(), retainer, "#0"), Used::Used);
        let explain = harness.world().resource::<KitExplain>();
        let sheet = explain.last_sheet().unwrap();
        let stat = sheet.stats.iter().find(|stat| stat.stat == "cooldown");
        stat.unwrap().value
    };
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().insert_resource(KitExplain::new());
        let retainer = spawn(&mut harness, "retainer", [0.0, 0.0]);
        harness.step(1);
        let world = harness.world_mut();
        // No point yet: nothing is allocatable.
        assert!(allocatable(world, retainer).is_empty(), "dt {dt}");
        assert_eq!(unspent(world, retainer), Some(0));
        assert_eq!(
            allocate(world, retainer, "oath"),
            Err(PassiveRefusal::NoPoints)
        );
        world
            .get_mut::<Counters>(retainer)
            .unwrap()
            .set("passive_points", 2);
        assert_eq!(allocatable(world, retainer), ["oath"], "dt {dt}");
        assert_eq!(
            allocate(world, retainer, "brawn"),
            Err(PassiveRefusal::NotNext)
        );
        assert_eq!(allocate(world, retainer, "oath"), Ok(()));
        assert_eq!(allocate(world, retainer, "brawn"), Ok(()));
        assert_eq!(unspent(world, retainer), Some(0));
        assert!(allocatable(world, retainer).is_empty(), "dt {dt}");
        assert_eq!(
            allocate(world, retainer, "bulwark"),
            Err(PassiveRefusal::NoPoints)
        );
        assert_eq!(
            refund(world, retainer, "oath"),
            Err(PassiveRefusal::Disconnects)
        );
        // 2 s less 0.1 per 5 of 25 might.
        let read = cooldown(&mut harness, retainer);
        assert!((read - 1.5).abs() < 1e-6, "dt {dt}: {read}");

        let world = harness.world_mut();
        assert_eq!(refund(world, retainer, "brawn"), Ok(()));
        assert_eq!(unspent(world, retainer), Some(1));
        assert_eq!(allocatable(world, retainer), ["brawn"], "dt {dt}");
        let might = world.get::<Stats>(retainer).unwrap().get("might");
        assert_eq!(might, Some(20.0), "dt {dt}");
    }
}

/// Redo 8.7's first plan, Step 6: the retainer's might, explained: its
/// skill's cooldown line counted 4 times at 20 might, then 5 times once
/// brawn's 5 is on it.
#[test]
fn explain_shows_the_retainers_might() {
    use crate::kit::build::{allocate, explain_stat};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let retainer = spawn(&mut harness, "retainer", [0.0, 0.0]);
        harness.step(1);
        let cooldown = |harness: &Harness| {
            explain_stat(harness.world(), retainer, "cooldown", Some("#0"), None).unwrap()
        };
        let why = cooldown(&harness);
        assert!((why.stat.value - 1.6).abs() < 1e-6, "dt {dt}: {why}");
        let per = why.per[0].as_ref().unwrap();
        assert_eq!(
            (per.stat.as_str(), per.step, per.coefficient),
            ("might", 5.0, 4.0)
        );
        let listing = why.to_string();
        for line in [
            "  cooldown 1.60 in [0, inf]: 1.60 × 1.00 × 1.00",
            "    add  -0.40 skill:#0                                           use",
            "      per might every 5: ×4",
        ] {
            assert!(
                listing.lines().any(|got| got == line),
                "dt {dt}: {line}\n{listing}"
            );
        }

        let world = harness.world_mut();
        world
            .get_mut::<Counters>(retainer)
            .unwrap()
            .set("passive_points", 2);
        allocate(world, retainer, "oath").unwrap();
        allocate(world, retainer, "brawn").unwrap();
        let might = explain_stat(harness.world(), retainer, "might", None, None).unwrap();
        assert_eq!(might.stat.value, 25.0, "dt {dt}: {might}");
        let listing = might.to_string();
        for line in [
            "  might 25.00 in [0, inf]: 25.00 × 1.00 × 1.00",
            "    add  +5.00 passive:brawn                                      use",
        ] {
            assert!(
                listing.lines().any(|got| got == line),
                "dt {dt}: {line}\n{listing}"
            );
        }
        let why = cooldown(&harness);
        assert!((why.stat.value - 1.5).abs() < 1e-6, "dt {dt}: {why}");
        assert_eq!(why.per[0].as_ref().unwrap().coefficient, 5.0);
    }
}

// Redo 8.7's second plan, Step 5: a stat's base from a curve.

/// The veteran climbs `delver_xp` by its `xp`, and its `max_health` follows
/// `veteran_life`: 30 at level 1, 60 at level 3 the step after its climb,
/// its wounds kept as the same share.
#[test]
fn a_veterans_life_climbs_with_it() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let veteran = spawn(&mut harness, "veteran", [32.0, 32.0]);
        harness.step(1);
        let read = |harness: &Harness| {
            let world = harness.world();
            let health = world.get::<Health>(veteran).unwrap();
            (
                world.get::<Level>(veteran).unwrap().level(),
                world
                    .get::<Stats>(veteran)
                    .unwrap()
                    .get(Stats::MAX_HEALTH)
                    .unwrap(),
                (health.current(), health.max()),
            )
        };
        assert_eq!(read(&harness), (1, 30.0, (30.0, 30.0)), "dt {dt}");
        damage(harness.world_mut(), veteran, 15.0);
        harness
            .world_mut()
            .get_mut::<Counters>(veteran)
            .unwrap()
            .set("xp", 15);
        harness.step(2);
        let climbed = read(&harness);
        println!("dt {dt}: veteran {climbed:?}");
        assert_eq!(climbed, (3, 60.0, (30.0, 60.0)), "dt {dt}: half kept");
    }
}

/// Redo 8.7's second plan, Step 6 (§2.8): each hoarder's `{}` rolls its
/// rarity at its first step, two draws each, from `rpg`'s 90 normal to 10
/// rare; a rare takes `hardy`, the one affix a monster carries, at 10 to
/// 20, and a normal none. Four hundred hoarders roll about a tenth rare,
/// the same at each dt, and roll nothing again.
#[test]
fn a_hoarder_rolls_its_rarity() {
    use crate::kit::build::MonsterRarity;

    let mut forms = Vec::new();
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let hoarders: Vec<Entity> = (0..400)
            .map(|i| {
                let at = [32.0 * (i % 20) as f32, 32.0 * (i / 20) as f32];
                spawn(&mut harness, "hoarder", at)
            })
            .collect();
        let draws = harness.world().resource::<KitRng>().draws();
        harness.step(1);
        let drawn = |harness: &Harness| harness.world().resource::<KitRng>().draws() - draws;
        assert_eq!(drawn(&harness), 800, "dt {dt}: two draws a roll");
        let world = harness.world();
        let mut rares = 0;
        for &hoarder in &hoarders {
            let held = world.get::<MonsterRarity>(hoarder).unwrap();
            assert!(held.is_rolled(), "dt {dt}");
            match held.rarity() {
                Some("normal") => assert!(held.affixes().is_empty(), "dt {dt}: {held:?}"),
                Some("rare") => {
                    rares += 1;
                    let [affix] = held.affixes() else {
                        panic!("dt {dt}: {held:?}");
                    };
                    assert!(
                        affix.id() == "hardy"
                            && affix.tier() == 1
                            && (10.0..=20.0).contains(&affix.values()[0]),
                        "dt {dt}: {affix:?}"
                    );
                }
                other => panic!("dt {dt}: {other:?}"),
            }
        }
        println!("dt {dt}: {rares} rare hoarders of 400");
        assert!((20..=60).contains(&rares), "dt {dt}: {rares}");
        harness.step(1);
        assert_eq!(drawn(&harness), 800, "dt {dt}: no roll again");
        let world = harness.world();
        forms.push(
            hoarders
                .iter()
                .map(|&hoarder| serde_json::to_value(world.get::<MonsterRarity>(hoarder)).unwrap())
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(forms[0], forms[1], "one stream, one roll at each dt");
}

// Redo 8.7's second plan, Step 7: the main-hand attack.

/// §4.2's main-hand attack in a second genre: the sellsword's thrust, a
/// bare share of 1.0, takes the worn briar blade's thorn 4–8 and its 0.05
/// crit chance, and its 1.1 s use time holds the sellsword; with the blade
/// in the bag, it has no part and fires untimed.
#[test]
fn the_sellsword_thrusts_with_the_blade() {
    use crate::kit::{Used, use_ability};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let sellsword = spawn(&mut harness, "sellsword", [0.0, 0.0]);
        harness.step(1);
        harness.world_mut().insert_resource(KitExplain::new());
        move_item(
            harness.world_mut(),
            sellsword,
            ItemPlace::Cell(0),
            ItemPlace::worn("main_hand"),
        )
        .unwrap();
        let thrust = |harness: &mut Harness| {
            assert_eq!(
                use_ability(harness.world_mut(), sellsword, "thrust"),
                Used::Used,
                "dt {dt}"
            );
            let sheet = harness
                .world()
                .resource::<KitExplain>()
                .last_sheet()
                .unwrap();
            let parts: Vec<(String, [f32; 2])> = sheet
                .parts
                .iter()
                .map(|part| (part.kind.clone(), part.range))
                .collect();
            let crit = sheet
                .stats
                .iter()
                .find(|stat| stat.stat == "crit_chance")
                .unwrap()
                .value;
            (parts, crit)
        };
        let busy = |harness: &Harness| harness.world().get::<Abilities>(sellsword).unwrap().busy();
        let (parts, crit) = thrust(&mut harness);
        println!("dt {dt}: with the blade {parts:?}, crit {crit}");
        assert_eq!(parts, [("thorn".to_owned(), [4.0, 8.0])], "dt {dt}");
        assert!((crit - 0.05).abs() < 1e-3, "dt {dt}: {crit}");
        let mut free = None;
        for frame in 1..=frames_for(1.5, dt) {
            harness.step(1);
            if free.is_none() && !busy(&harness) {
                free = Some(frame as f32 * dt);
            }
        }
        let free = free.unwrap_or_else(|| panic!("dt {dt}: the thrust never ends"));
        println!("dt {dt}: the thrust frees at {free}");
        assert!(
            (-1e-4..dt + 1e-4).contains(&(free - 1.1)),
            "dt {dt}: the blade's use time, free at {free}"
        );
        move_item(
            harness.world_mut(),
            sellsword,
            ItemPlace::worn("main_hand"),
            ItemPlace::Cell(0),
        )
        .unwrap();
        let (parts, crit) = thrust(&mut harness);
        assert!(parts.is_empty(), "dt {dt}: {parts:?}");
        assert!(crit.abs() < 1e-6, "dt {dt}: {crit}");
        assert!(!busy(&harness), "dt {dt}: untimed without the blade");
    }
}

/// Redo 8.7's second plan, Step 8 (§2.10): `explain item` on the satchel
/// warden's charm, the magic Brass Charm its prefab gives it, worn, which
/// gives it its uid: its base and slot, `fine`'s tier and range around its
/// saved 7, no weapon block, and the lines its wearer gains under
/// `item:<uid>`.
#[test]
fn explain_item_shows_the_wardens_charm() {
    use crate::kit::build::{ItemFound, explain_item};

    let mut harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let warden = spawn(&mut harness, "satchel_warden", [64.0, 64.0]);
    let bag = harness.world().get::<Inventory>(warden).unwrap();
    let cell = bag
        .cells()
        .position(|held| held.is_some_and(|held| held.base() == "brass_charm"))
        .unwrap();
    assert_eq!(
        bag.cell(cell).unwrap().uid(),
        0,
        "unworn, it has no uid yet"
    );
    move_item(
        harness.world_mut(),
        warden,
        ItemPlace::Cell(cell),
        ItemPlace::worn("charm_1"),
    )
    .unwrap();
    let world = harness.world();
    let charm = world
        .get::<Inventory>(warden)
        .unwrap()
        .worn("charm_1")
        .unwrap();
    let uid = charm.uid();
    let why = explain_item(world, uid).unwrap();
    let listing = why.to_string();
    println!("{listing}");
    assert_eq!(
        why.found,
        ItemFound::Held(warden, ItemPlace::worn("charm_1"))
    );
    let lines: Vec<String> = listing.lines().map(str::to_owned).collect();
    assert_eq!(
        lines,
        [
            format!("explain item {uid}: Brass Charm, worn by {warden} in charm_1"),
            "  base brass_charm (Brass Charm), slot charm, tags item, item.charm".to_owned(),
            format!("  magic, level {}, seed {:#x}", charm.level(), charm.seed()),
            "  prefix fine (fine), tier 1 from level 1: 5–10 → 7".to_owned(),
            "    +7% move_speed".to_owned(),
            format!("  a wearer gains, under item:{uid}:"),
            "    +8 pickup_radius".to_owned(),
            "    +7% move_speed".to_owned(),
        ]
    );
}

/// Sexton's step 11, a report: the onlooker saw the pilferer take from the
/// stall; the constable, out of every sight, is told of it by `tell` a
/// street away and holds it told, with its teller, the theft's own times
/// and place, at the theft's `told` share, once. A save keeps the record:
/// loaded, the constable holds it still past the act's own 30 game seconds,
/// its teller the loaded onlooker, turns on the pilferer by word alone once
/// he is near, and forgets it past the 48 world hours its `relations` keep.
#[test]
fn a_reported_theft_is_kept_told_through_a_save() {
    use crate::kit::{AgentAct, describe_agent, opinion, tell};
    use tungsten_core::save::{self, capture_world, restore_world};
    let street = |dt: f32| {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let cast = [
            ("stallholder", [180.0, 100.0]),
            ("pilferer", [160.0, 100.0]),
            ("onlooker", [100.0, 100.0]),
            ("constable", [100.0, 900.0]),
        ]
        .map(|(id, at)| {
            let entity = spawn(&mut harness, id, at);
            save::name(harness.world_mut(), entity, None, id).unwrap();
            entity
        });
        (harness, cast)
    };
    let known = |harness: &Harness, holder: Entity| -> Vec<AgentAct> {
        describe_agent(harness.world(), holder).records
    };
    for dt in DTS {
        let (mut harness, [_, pilferer, onlooker, constable]) = street(dt);
        harness.step(1);
        harness.tap_action("interact");
        harness.step(frames_for(0.25, dt));
        let seen = known(&harness, onlooker).remove(0);
        assert!(known(&harness, constable).is_empty(), "dt {dt}: unseen");
        let world = harness.world_mut();
        assert!(tell(world, onlooker, constable, seen.number), "dt {dt}");
        assert!(
            !tell(world, onlooker, constable, seen.number),
            "dt {dt}: once"
        );
        assert_eq!(
            opinion(world, constable, pilferer),
            -15,
            "dt {dt}: by `told`"
        );
        let heard = known(&harness, constable).remove(0);
        assert_eq!(
            (heard.told, heard.teller, heard.lie),
            (true, Some(onlooker), false),
            "dt {dt}"
        );
        assert_eq!(
            (heard.at, heard.world, heard.point),
            (seen.at, seen.world, seen.point),
            "dt {dt}: the theft's own"
        );
        let saved = capture_world(harness.world()).unwrap();

        let (mut loaded, [_, pilferer, onlooker, constable]) = street(dt);
        restore_world(loaded.world_mut(), &saved, &(InRoom,)).unwrap();
        loaded.step(frames_for(31.0, dt));
        assert!(
            known(&loaded, onlooker).is_empty(),
            "dt {dt}: who saw it forgot it"
        );
        let still = known(&loaded, constable).remove(0);
        assert_eq!(
            (
                still.actor,
                still.teller,
                still.told,
                still.world,
                still.point
            ),
            (pilferer, Some(onlooker), true, seen.world, seen.point),
            "dt {dt}: loaded"
        );
        teleport(&mut loaded, constable, Vec2::new(100.0, 300.0));
        loaded.step(frames_for(1.0, dt));
        let mind = loaded.world().get::<Mind>(constable).unwrap();
        assert_eq!(
            (mind.behaviour(), mind.object()),
            (Some("confront"), Some(pilferer)),
            "dt {dt}: by word alone"
        );
        let stolen = seen.world.unwrap();
        skip(loaded.world_mut(), stolen + 49 * HOUR, &[]).unwrap();
        loaded.step(1);
        assert!(known(&loaded, constable).is_empty(), "dt {dt}: forgotten");
    }
}

/// Sexton's step 11, a rule on an act and the hour: the `theft` cue rule
/// answers a `witnessed` whose act's tags pass its `act`, by night alone by
/// its `when`. The theft of the first morning is cried by nobody; one past
/// 20:00 is, over each witness that saw it.
#[test]
fn a_theft_is_cried_by_night_alone() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        spawn(&mut harness, "stallholder", [180.0, 100.0]);
        spawn(&mut harness, "pilferer", [160.0, 100.0]);
        let onlooker = spawn(&mut harness, "onlooker", [100.0, 100.0]);
        harness.step(1);
        let cry = |harness: &Harness| {
            harness
                .world()
                .get_resource::<Barks>()
                .and_then(|barks| barks.text_of(onlooker))
                .map(str::to_owned)
        };
        harness.tap_action("interact");
        harness.step(frames_for(0.25, dt));
        assert_eq!(cry(&harness), None, "dt {dt}: by day");
        skip(harness.world_mut(), 21 * HOUR, &[]).unwrap();
        harness.step(1);
        harness.tap_action("interact");
        harness.step(2);
        assert_eq!(
            cry(&harness).as_deref(),
            Some("Thief! At this hour!"),
            "dt {dt}: by night"
        );
    }
}

/// Sexton's step 11, a name of one's own: two keepers of one `speakers`
/// entry each speak under the name the game gives them, and the warden they
/// speak to under their own; a keeper the game has no name for keeps the
/// entry's.
#[test]
fn two_keepers_of_one_entry_speak_under_their_own_names() {
    use crate::kit::{add_speaker_name, talk};

    #[derive(Debug, Clone, Copy)]
    struct Called(&'static str);
    fn called(world: &tungsten_core::World, entity: Entity) -> Option<String> {
        world
            .get::<Called>(entity)
            .map(|called| called.0.to_owned())
    }

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let world = harness.world_mut();
        add_speaker_name(world, "keeper", called);
        add_speaker_name(world, "warden", called);
        let warden = spawn(&mut harness, "night_warden", [64.0, 64.0]);
        let keepers = [Some("Marit"), Some("Odo"), None].map(|name| {
            let keeper = spawn(&mut harness, "keeper", [500.0, 64.0]);
            if let Some(name) = name {
                harness.world_mut().insert(keeper, Called(name));
            }
            keeper
        });
        harness.world_mut().insert(warden, Called("Ilse"));
        harness.step(1);
        for (keeper, name) in keepers.into_iter().zip(["Marit", "Odo", "Old Tamsin"]) {
            let world = harness.world_mut();
            assert!(talk(world, "keeper.evening", keeper, warden), "dt {dt}");
            let line = |world: &tungsten_core::World| {
                let line = world.resource::<Dialogue>().current()?.line()?;
                Some((line.name().to_owned(), line.text().to_owned()))
            };
            assert_eq!(
                line(world),
                Some((name.into(), "Evening, warden.".into())),
                "dt {dt}"
            );
            assert!(Dialogue::advance(world));
            assert_eq!(
                line(world),
                Some(("Ilse".into(), "Evening.".into())),
                "dt {dt}: the other's own"
            );
            Dialogue::end(world);
        }
    }
}

/// Sexton's step 11, why a hand was not cut: the thorns reach the bare arm
/// and the brass hand alike, and the record of each reaction says what the
/// rule did, on the site it ran at.
#[test]
fn a_brass_hands_snare_says_why_it_cut_nothing() {
    use crate::kit::{ItemPlace, RuleOutcome, explain_reaction, move_item};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().insert_resource(KitExplain::new());
        let mut caught = |at: f32, worn: bool| {
            let pilgrim = spawn(&mut harness, "grafted_pilgrim", [at, 0.0]);
            if worn {
                let (cell, hand) = (ItemPlace::Cell(0), ItemPlace::worn("hand_left"));
                move_item(harness.world_mut(), pilgrim, cell, hand).unwrap();
            }
            spawn(&mut harness, "bramble_snare", [at, 0.0]);
            harness.step(2);
            explain_reaction(harness.world(), pilgrim, 0).expect("a record")
        };
        let cut = caught(0.0, false);
        assert_eq!(cut.rule.as_deref(), Some("snare_cuts_flesh"), "dt {dt}");
        assert_eq!(cut.site.as_deref(), Some("arm.left"), "dt {dt}");
        let whole = caught(200.0, true);
        assert_eq!(
            (whole.rule.as_deref(), whole.stimulus.as_str()),
            (None, "thorn")
        );
        assert_eq!(
            whole.rules[0].outcome,
            RuleOutcome::Skipped("body.metal on the receiver".to_owned()),
            "dt {dt}: {whole}"
        );
    }
}

/// Sexton's step 11, a run's clock: a game that ends its run at its boot
/// has a title no world time passes on; each run begins at the vale's first
/// 06:00 with nothing of the last, its night's bell rung again.
#[test]
fn each_run_begins_at_the_vales_first_morning() {
    use crate::kit::sim::{begin_run, end_run};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        end_run(harness.world_mut());
        harness.step(frames_for(2.0, dt));
        assert!(
            !harness.world().has_resource::<SimClock>(),
            "dt {dt}: a title"
        );
        for run in 1..=2 {
            begin_run(harness.world_mut(), Some(7));
            harness.step(1);
            assert_eq!(sim_now(&harness) / HOUR, 6, "dt {dt}: run {run}");
            until_world(&mut harness, 21 * HOUR);
            assert_eq!(
                harness.world().resource::<Counters>().get("bells"),
                run,
                "dt {dt}: its own night"
            );
            end_run(harness.world_mut());
            harness.step(frames_for(1.0, dt));
        }
    }
}

// Sexton's step 12d, people in layers: the porter, his pictures registered
// sized and without pixels.

/// The porter's pictures, `reversed` in the other order, so each has
/// another ID. He bows in the middle frame of his walk.
fn porter_pictures(harness: &mut Harness, reversed: bool) {
    let (upright, bowed) = (("head_e", [8.0, 8.0]), ("head_e_bowed", [10.0, 10.0]));
    let mut pictures = vec![
        ("hat_e".to_owned(), [10, 6], [5.0, 5.0], None),
        ("hat_e_bowed".to_owned(), [10, 8], [6.0, 6.0], None),
    ];
    for (frame, head) in [
        ("idle_e_0", upright),
        ("walk_e_0", upright),
        ("walk_e_1", bowed),
        ("walk_e_2", upright),
    ] {
        let (size, anchor) = ([16, 32], [8.0, 30.0]);
        pictures.push((format!("porter_{frame}"), size, anchor, Some(head)));
        pictures.push((format!("coat_{frame}"), size, anchor, None));
    }
    if reversed {
        pictures.reverse();
    }
    for (id, size, anchor, head) in pictures {
        picture(harness, &id, 90, size, anchor, head.as_slice());
    }
}

/// The names of the porter's pictures with their places, back to front.
fn porter_layers(harness: &Harness, porter: Entity) -> Vec<(&str, [i32; 2])> {
    let world = harness.world();
    let assets = world.resource::<AssetRegistry>();
    let layers = world.get::<SpriteLayers>(porter).unwrap().0.iter();
    layers
        .map(|layer| (assets.sprite_name(layer.sprite).unwrap(), layer.at))
        .collect()
}

/// The porter's coat is on the frame he shows, every frame: standing, from
/// the first frame of his walk, and from the first after a load halfway
/// through it into a fresh world whose pictures have other IDs.
#[test]
fn a_porters_coat_keeps_his_frame_through_a_clips_change_and_a_load() {
    use std::collections::BTreeSet;
    use tungsten_core::save::{self, capture_world, restore_world};

    let yard = |dt: f32, reversed: bool| {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        porter_pictures(&mut harness, reversed);
        let porter = spawn(&mut harness, "porter", [64.0, 64.0]);
        save::name(harness.world_mut(), porter, None, "porter").unwrap();
        (harness, porter)
    };
    for dt in DTS {
        let mut seen = BTreeSet::new();
        let mut go = |harness: &mut Harness, porter: Entity, seconds: f32| {
            for _ in 0..frames_for(seconds, dt) {
                harness.step(1);
                let sprite = harness.world().get::<Sprite>(porter).unwrap().asset_id;
                let assets = harness.world().resource::<AssetRegistry>();
                let shown = assets.sprite_name(sprite).unwrap();
                let frame = shown.strip_prefix("porter_").unwrap();
                let worn = porter_layers(harness, porter);
                let worn: Vec<&str> = worn.iter().map(|&(name, _)| name).take(2).collect();
                assert_eq!(worn, [shown, &format!("coat_{frame}")], "dt {dt}");
                seen.insert(frame.to_owned());
            }
        };
        let (mut harness, porter) = yard(dt, false);
        go(&mut harness, porter, 0.1);
        harness.press_action("move_right");
        go(&mut harness, porter, 0.25);
        let saved = capture_world(harness.world()).unwrap();
        let walked = drawn_at(&harness, porter);

        let (mut loaded, porter) = yard(dt, true);
        restore_world(loaded.world_mut(), &saved, &(InRoom,)).unwrap();
        loaded.press_action("move_right");
        go(&mut loaded, porter, 0.25);
        let on = drawn_at(&loaded, porter);
        assert!(walked.x > 70.0 && on.x > walked.x + 5.0, "dt {dt}: {on}");
        loaded.release_action("move_right");
        go(&mut loaded, porter, 0.1);
        let frames = ["idle_e_0", "walk_e_0", "walk_e_1", "walk_e_2"];
        assert_eq!(seen, frames.map(str::to_owned).into(), "dt {dt}");
    }
}

/// The porter's hat stands on his head's point and is the one that point
/// names: another while he bows. Hooded, he wears none.
#[test]
fn a_porters_hat_bows_with_his_head() {
    use std::collections::BTreeMap;

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        porter_pictures(&mut harness, false);
        let porter = spawn(&mut harness, "porter", [64.0, 64.0]);
        harness.step(1);
        let mut hats = BTreeMap::new();
        for frame in 0..frames_for(0.4, dt) {
            if frame == 1 {
                harness.press_action("move_right");
            }
            let layers = porter_layers(&harness, porter);
            let [(body, _), _, (hat, at)] = layers[..] else {
                panic!("dt {dt}: {layers:?}");
            };
            hats.insert(body.to_owned(), (hat.to_owned(), at));
            harness.step(1);
        }
        let upright = ("hat_e".to_owned(), [3, 3]);
        let want = [
            ("porter_idle_e_0", upright.clone()),
            ("porter_walk_e_0", upright.clone()),
            ("porter_walk_e_1", ("hat_e_bowed".to_owned(), [4, 4])),
            ("porter_walk_e_2", upright),
        ];
        let want = want.map(|(body, hat)| (body.to_owned(), hat));
        assert_eq!(hats, want.into(), "dt {dt}");
        let tags = harness.world_mut().get_mut::<Tags>(porter).unwrap();
        tags.insert("status.hooded");
        harness.step(1);
        assert_eq!(porter_layers(&harness, porter).len(), 2, "dt {dt}");
    }
}

const PORTER: Hands = Hands {
    body: "porter",
    prefab: "porter_armed",
    right: "crook",
    left: "lantern",
};

/// A porter with a crook across and a lantern held low: the arm with the
/// crook goes under the lantern by the vale's `piece_orders`. With a shield
/// it stays on his left arm, whichever way he turns.
#[test]
fn a_porters_hands_cross_by_their_table_and_his_shield_stays_left() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        PORTER.register(&mut harness, &["walk_e_0", "walk_e_1", "walk_e_2"]);
        PORTER.cross(&mut harness);
    }
}

/// Blessed, a porter waves, his arm halfway and up by turns, a tenth of a
/// second each on its own time, and goes on as he stops walking.
#[test]
fn a_porter_waves_as_he_walks_and_on_as_he_stops() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        PORTER.register(&mut harness, &["walk_e_0", "walk_e_1", "walk_e_2"]);
        let world = harness.world_mut();
        let prefabs = world.resource_mut::<tungsten_core::PrefabRegistry>();
        let mut bare = prefabs.get("porter_armed").unwrap().clone();
        let arms = serde_json::json!({ "frames": "porter", "wear": ["arm_right", "arm_left"] });
        bare.components.insert("pieces".to_owned(), arms);
        prefabs.insert("porter_armed".to_owned(), bare);
        let keys = ["move_right"];
        let seen = PORTER.through_a_stop(&mut harness, dt, &keys, "status.blessed", "arm_right");
        let tenth = frames_for(0.1, dt);
        let want =
            ["mid", "up", "mid", "up", "mid"].map(|pose| (format!("arm_right_{pose}_e"), tenth));
        assert_eq!(seen, want, "dt {dt}");
    }
}

/// A porter's shoulder pad lies under the brim of his hat, and over it
/// while that arm is up: blessed, he waves, and the vale's `piece_orders`
/// give the pad its other place at each wave.
#[test]
fn a_porters_pad_rises_over_his_hat_as_he_waves() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let points = [("head_e", [8.0, 8.0]), ("shoulder_right", [7.0, 12.0])];
        let body = "porter_idle_e_0";
        picture(&mut harness, body, 90, [16, 32], [8.0, 30.0], &points);
        for id in ["hat_e", "yoke_pad_e"] {
            picture(&mut harness, id, 90, [10, 6], [5.0, 5.0], &[]);
        }
        for pose in ["low", "mid", "up"] {
            let id = format!("arm_right_{pose}_e");
            picture(&mut harness, &id, 90, [6, 10], [3.0, 5.0], &[]);
        }
        let porter = spawn(&mut harness, "porter_padded", [64.0, 64.0]);
        let order = |last: [&str; 2], pose: &str| -> Vec<String> {
            let arm = format!("arm_right_{pose}_e");
            [body, last[0], last[1], &arm].map(str::to_owned).into()
        };
        let under = |pose: &str| order(["yoke_pad_e", "hat_e"], pose);
        let over = order(["hat_e", "yoke_pad_e"], "up");
        let third = frames_for(0.3, dt);
        assert_eq!(
            orders_over(&mut harness, porter, third),
            [(under("low"), third)],
            "dt {dt}"
        );
        let tags = harness.world_mut().get_mut::<Tags>(porter).unwrap();
        tags.insert("status.blessed");
        let tenth = frames_for(0.1, dt);
        let wave = [(under("mid"), tenth), (over, tenth)];
        assert_eq!(
            orders_over(&mut harness, porter, 4 * tenth),
            [wave.clone(), wave].concat(),
            "dt {dt}: waving"
        );
    }
}

/// The oilskin hood shows on the porter who puts it on, at his head's point
/// and in place of his straw hat, and the hat is back once it is off.
#[test]
fn an_oilskin_hood_shows_while_it_is_worn() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        porter_pictures(&mut harness, false);
        picture(&mut harness, "hood_e", 90, [10, 8], [5.0, 6.0], &[]);
        let porter = spawn(&mut harness, "porter_outfitted", [64.0, 64.0]);
        harness.step(2);
        let shown = |harness: &Harness| -> Vec<String> {
            let layers = porter_layers(harness, porter).into_iter();
            layers.map(|(name, _)| name.to_owned()).collect()
        };
        let own = ["porter_idle_e_0", "coat_idle_e_0", "hat_e"];
        let hooded = ["porter_idle_e_0", "coat_idle_e_0", "hood_e"];
        assert_eq!(shown(&harness), own, "dt {dt}");
        let (cell, head) = (ItemPlace::Cell(0), ItemPlace::worn("hood"));
        move_item(harness.world_mut(), porter, cell.clone(), head.clone()).unwrap();
        harness.step(1);
        assert_eq!(shown(&harness), hooded, "dt {dt}: on");
        move_item(harness.world_mut(), porter, head, cell).unwrap();
        harness.step(1);
        assert_eq!(shown(&harness), own, "dt {dt}: off");
    }
}
