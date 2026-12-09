//! The kit determinism hash: each genre's fixture run through a fixed
//! input script for 300 frames at 1/60 s, with hits and pushes at fixed
//! frames, the world hashed in entity order and the game's counters and
//! flags after it, the five hashes combined; equal across two in-process
//! runs and pinned. The App flushes commands once a frame, so the hash is a
//! one-step-per-frame claim, as the physics hash is. The sim's genre
//! (redo 8.9's second part) hashes apart: a colony's day at 6×, its own
//! pin.

use std::fmt::Write as _;

use glam::Vec2;
use tungsten_core::physics::Position;
use tungsten_core::{AnimationState, Entity, Inspectable, Sprite, Transform, World};

use super::{DTS, GENRES, recipe, spawn, tagged};
use crate::kit::sim::SimClock;
use crate::kit::{
    Abilities, Counters, DamagePart, DamageRequest, Effects, Flags, Health, KitPlugins, Level,
    Modifier, Resist, Shield, Stats, Tags, damage, knock_back,
};
use crate::testing::Harness;

/// The hash of the five recipes, pinned from the first run; moved by M63,
/// whose script spawns the stats, cues, cooldowns, counters, flags and
/// children prefabs and lands hits, then by M64, whose script spawns the
/// motion and facing prefabs and pushes, and whose rows add the rotation,
/// the depth and the clip, then by M65, whose script spawns the overlap
/// and damage prefabs, whose bolts, contacts, drops and pickups land, and
/// whose rows add the shield, then by M66, whose script spawns a golem
/// under a spellblade and a mainframe under a hacker's typed payloads and
/// adds resistance modifiers, and whose rows add each resistance, then by
/// M67, whose script spawns the ranger's ammo, presses `attack` and `fire`
/// and lands typed cold and corruption hits, whose prefabs carry effects,
/// abilities, levels and thresholds, and whose rows add each effect
/// instance, each bucket, each level and each ability, then by M74, whose
/// fixture's chilled rung skips a chilled golem, so the script's cold hit
/// fills the golem's bucket instead of chilling it again, then by 7.10c,
/// whose genres are five, the two moved folders' worlds hashing as before
/// under their new names, `rpg` and `shooter`, in their new order, and whose
/// `arpg` script presses `attack` for §9.1's volley on a brute, then by
/// 7.13a, whose fixtures' ladders are builds with `per` and bands, the
/// buckets' rows gone, the golem's cold a freeze build while chilled.
const KIT_RECIPES_HASH: u64 = 0x2a03_0b63_e428_7e20;

/// The hash of the sim genre's script (redo 8.9's second part): a colony's
/// day at 6×, written with the genre and held after.
const SIM_RECIPES_HASH: u64 = 0x8ab9_4fb4_4a7d_a000;

/// The genres [`KIT_RECIPES_HASH`] covers: the five, in their order.
const HASHED: &[&str] = GENRES.split_at(5).0;

const FRAMES: u32 = 300;

fn fnv1a(hash: &mut u64, bytes: &[u8]) {
    for &byte in bytes {
        *hash ^= u64::from(byte);
        *hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
}

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

/// An entity's index, point, health, then its tags, counters, flags, stat
/// values, rotation, depth, clip, shield, resistances, effects, level and
/// abilities as text.
type Row = (u32, [f32; 2], Option<(f32, f32)>, String);

/// `counters` as text: `name=value` by name.
fn counters_text(counters: &Counters) -> String {
    counters
        .iter()
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn flags_text(flags: &Flags) -> String {
    flags.iter().collect::<Vec<_>>().join(",")
}

/// Every entity's index, point, health, tags, counters, flags, stat values,
/// rotation, sprite depth, animation, shield and resistances (each factor
/// with its base and modifiers, as the inspector prints them), in entity
/// order, then the game's counters and flags.
fn hash_world(hash: &mut u64, world: &World) {
    let mut rows: Vec<Row> = world
        .query::<(
            Entity,
            Option<&Position>,
            Option<&Transform>,
            Option<&Health>,
            Option<&Tags>,
            Option<&Counters>,
            Option<&Flags>,
            Option<&Stats>,
        )>()
        .map(
            |(entity, position, transform, health, tags, counters, flags, stats)| {
                let point = position.map_or_else(
                    || transform.map_or([0.0, 0.0], |t| [t.position.x, t.position.y]),
                    |p| [p.0.x, p.0.y],
                );
                let health = health.map(|h| (h.current(), h.max()));
                let mut text =
                    tags.map_or_else(String::new, |t| t.iter().collect::<Vec<_>>().join(","));
                if let Some(counters) = counters {
                    let _ = write!(text, "|c:{}", counters_text(counters));
                }
                if let Some(flags) = flags {
                    let _ = write!(text, "|f:{}", flags_text(flags));
                }
                if let Some(stats) = stats {
                    for (name, value) in stats.iter() {
                        let _ = write!(text, "|s:{name}={:08x}", value.to_bits());
                    }
                }
                if let Some(transform) = transform {
                    let _ = write!(text, "|r:{:08x}", transform.rotation.to_bits());
                }
                if let Some(sprite) = world.get::<Sprite>(entity) {
                    let _ = write!(text, "|z:{}", sprite.z_order);
                }
                if let Some(state) = world.get::<AnimationState>(entity) {
                    let _ = write!(text, "|a:{}", state.animation_id);
                }
                if let Some(shield) = world.get::<Shield>(entity) {
                    let _ = write!(text, "|sh:{:08x}", shield.current().to_bits());
                }
                if let Some(resist) = world.get::<Resist>(entity) {
                    for (_, factors) in resist.inspect_rows() {
                        let _ = write!(text, "|re:{factors}");
                    }
                }
                if let Some(effects) = world.get::<Effects>(entity) {
                    for instance in effects.instances() {
                        let _ = write!(
                            text,
                            "|e:{}x{}:{:08x}:{}",
                            instance.effect().id().unwrap_or("inline"),
                            instance.stacks(),
                            instance.left().unwrap_or(-1.0).to_bits(),
                            instance.serial()
                        );
                    }
                }
                if let Some(level) = world.get::<Level>(entity) {
                    let _ = write!(text, "|l:{}/{}", level.level(), level.offers().len());
                }
                if let Some(abilities) = world.get::<Abilities>(entity) {
                    for name in abilities.names() {
                        let _ = write!(
                            text,
                            "|ab:{name}:{:08x}:{:?}",
                            abilities.cooldown_left(name).unwrap_or(0.0).to_bits(),
                            abilities.charges(name)
                        );
                    }
                }
                (entity.id(), point, health, text)
            },
        )
        .collect();
    rows.sort_by_key(|row| row.0);
    for (id, point, health, text) in rows {
        fnv1a(hash, &id.to_le_bytes());
        fnv1a(hash, &point[0].to_bits().to_le_bytes());
        fnv1a(hash, &point[1].to_bits().to_le_bytes());
        if let Some((current, max)) = health {
            fnv1a(hash, &current.to_bits().to_le_bytes());
            fnv1a(hash, &max.to_bits().to_le_bytes());
        }
        fnv1a(hash, text.as_bytes());
    }
    fnv1a(hash, counters_text(world.resource::<Counters>()).as_bytes());
    fnv1a(hash, flags_text(world.resource::<Flags>()).as_bytes());
}

/// The script's hits: at `frame`, `amount` on each entity tagged `tag`.
fn hits(genre: &str) -> &'static [(u32, &'static str, f32)] {
    match genre {
        "platformer" => &[(100, "runner", 1.0)],
        "top_down" => &[(50, "brute", 1.0), (51, "brute", 2.0), (150, "slime", 2.0)],
        "rpg" => &[(90, "slug", 1.0), (91, "rogue", 3.0)],
        "shooter" => &[(120, "wing", 1.0)],
        "arpg" => &[],
        other => panic!("no hits for {other}"),
    }
}

/// The script's pushes: at `frame`, a `knock_back` of `velocity` on each
/// entity tagged `tag`.
fn pushes(genre: &str) -> &'static [(u32, &'static str, [f32; 2])] {
    match genre {
        "platformer" => &[(150, "acrobat", [-300.0, -400.0])],
        "top_down" => &[
            (150, "rover", [-400.0, 0.0]),
            (150, "brawler", [600.0, -300.0]),
        ],
        "rpg" | "shooter" | "arpg" => &[],
        other => panic!("no pushes for {other}"),
    }
}

/// The genre's M64 prefabs, spawned after its others, clear of them.
fn motion_prefabs(genre: &str) -> &'static [(&'static str, [f32; 2])] {
    match genre {
        "platformer" => &[
            ("conveyor", [-300.0, 200.0]),
            ("bob_lift", [-150.0, 150.0]),
            ("acrobat", [-200.0, 270.0]),
            ("firebar", [500.0, 50.0]),
            ("firefly", [-100.0, 100.0]),
        ],
        "top_down" => &[
            ("seeker", [100.0, 300.0]),
            ("coward", [600.0, 300.0]),
            ("crate", [50.0, 250.0]),
            ("crate", [150.0, 350.0]),
            ("sentry", [150.0, 150.0]),
            ("wielder", [700.0, 300.0]),
            ("rover", [620.0, -300.0]),
            ("brawler", [800.0, -200.0]),
            ("pet", [0.0, 200.0]),
            ("gem", [700.0, 0.0]),
        ],
        "rpg" => &[
            ("crawler", [200.0, 40.0]),
            ("crawler", [200.0, 100.0]),
            ("warden", [300.0, 120.0]),
        ],
        "shooter" => &[
            ("fighter", [900.0, 300.0]),
            ("drifter", [1000.0, 0.0]),
            ("asteroid", [600.0, 150.0]),
            ("mine", [1100.0, 100.0]),
            ("gun", [700.0, 500.0]),
        ],
        "arpg" => &[],
        other => panic!("no motion prefabs for {other}"),
    }
}

/// The genre's M65 prefabs, spawned after its others, clear of them: the
/// ranger's embers through a ghoul and a knight, a ghoul at its side and an
/// orb in its reach; a fireball into a brick and a ricochet between two, a
/// spiker beside the climber and a coin on it; two interceptors' lasers on
/// a carrier and a bulwark; the adventurer's swings on a chest, spikes at
/// its side and gold on it.
fn combat_prefabs(genre: &str) -> &'static [(&'static str, [f32; 2])] {
    match genre {
        "platformer" => &[
            ("brick", [300.0, -500.0]),
            ("fireball", [100.0, -500.0]),
            ("brick", [100.0, -600.0]),
            ("brick", [300.0, -600.0]),
            ("ricochet", [200.0, -600.0]),
            ("climber", [-350.0, 270.0]),
            ("spiker", [-332.0, 270.0]),
            ("coin", [-350.0, 260.0]),
        ],
        "top_down" => &[
            ("ranger", [100.0, 1000.0]),
            ("ghoul", [250.0, 1000.0]),
            ("knight", [330.0, 1000.0]),
            ("ghoul", [85.0, 1000.0]),
            ("orb", [160.0, 1000.0]),
        ],
        "rpg" => &[
            ("adventurer", [500.0, 500.0]),
            ("chest", [514.0, 500.0]),
            ("spikes", [488.0, 500.0]),
            ("gold", [500.0, 510.0]),
        ],
        "shooter" => &[
            ("interceptor", [2000.0, 1000.0]),
            ("carrier", [2000.0, 700.0]),
            ("interceptor", [2300.0, 1000.0]),
            ("bulwark", [2300.0, 700.0]),
        ],
        "arpg" => &[],
        other => panic!("no combat prefabs for {other}"),
    }
}

/// The genre's M66 prefabs, spawned after its others, clear of them: a
/// spellblade's typed hit on a golem; a hacker below a mainframe, in its
/// payloads' range.
fn typed_prefabs(genre: &str) -> &'static [(&'static str, [f32; 2])] {
    match genre {
        "top_down" => &[("golem", [600.0, 1400.0]), ("spellblade", [600.0, 1400.0])],
        "shooter" => &[("mainframe", [2600.0, 700.0]), ("hacker", [2600.0, 1000.0])],
        "platformer" | "rpg" | "arpg" => &[],
        other => panic!("no typed prefabs for {other}"),
    }
}

/// The script's typed hits: at `frame`, `amount` of `kind` on each entity
/// tagged `tag`, building its status.
fn typed_hits(genre: &str) -> &'static [(u32, &'static str, &'static str, f32)] {
    match genre {
        "top_down" => &[(160, "golem", "elemental.cold", 5.0)],
        "shooter" => &[(170, "mainframe", "digital.corruption", 60.0)],
        "platformer" | "rpg" | "arpg" => &[],
        other => panic!("no typed hits for {other}"),
    }
}

/// The genre's M67 prefabs, spawned after its others, clear of them: the
/// ranger's ammo beside its orb.
fn effect_prefabs(genre: &str) -> &'static [(&'static str, [f32; 2])] {
    match genre {
        "top_down" => &[("ammo", [160.0, 1020.0])],
        "platformer" | "rpg" | "shooter" | "arpg" => &[],
        other => panic!("no effect prefabs for {other}"),
    }
}

/// The script's resistance modifiers: at `frame`, a modifier on `factor`
/// from `source` for each entity tagged `tag`.
fn curses(genre: &str) -> &'static [(u32, &'static str, &'static str, &'static str, Modifier)] {
    match genre {
        "top_down" => &[(100, "golem", "physical", "curse", Modifier::Mul(1.5))],
        "shooter" => &[(
            100,
            "mainframe",
            "digital",
            "overclock",
            Modifier::Add(0.25),
        )],
        "platformer" | "rpg" | "arpg" => &[],
        other => panic!("no curses for {other}"),
    }
}

/// The genre's fixed script: its prefabs spawned at fixed points, the move
/// actions and the jump pressed and released at fixed frames.
fn script(genre: &str, harness: &mut Harness) {
    match genre {
        "platformer" => {
            spawn(harness, "ground", [0.0, 300.0]);
            spawn(harness, "hero", [0.0, 270.0]);
            spawn(harness, "door", [200.0, 260.0]);
            spawn(harness, "lift", [400.0, 200.0]);
            spawn(harness, "spark", [10.0, 10.0]);
            spawn(harness, "runner", [100.0, 270.0]);
            spawn(harness, "key", [250.0, 270.0]);
            spawn(harness, "torch", [300.0, 200.0]);
        }
        "top_down" => {
            spawn(harness, "wall", [300.0, 0.0]);
            spawn(harness, "hero", [100.0, 0.0]);
            spawn(harness, "nest", [50.0, 50.0]);
            spawn(harness, "trap", [200.0, 0.0]);
            spawn(harness, "drone", [0.0, 100.0]);
            spawn(harness, "bolt", [600.0, 100.0]);
            spawn(harness, "brute", [400.0, 200.0]);
            spawn(harness, "bomb", [450.0, 50.0]);
            spawn(harness, "hopper", [500.0, 50.0]);
        }
        "rpg" => {
            spawn(harness, "rogue", [64.0, 64.0]);
            spawn(harness, "hole", [96.0, 96.0]);
            spawn(harness, "potion", [32.0, 32.0]);
            spawn(harness, "delver", [10.0, 10.0]);
            spawn(harness, "trapdoor", [20.0, 20.0]);
            spawn(harness, "slug", [30.0, 30.0]);
        }
        "shooter" => {
            spawn(harness, "floor", [0.0, 400.0]);
            spawn(harness, "ship", [640.0, 600.0]);
            spawn(harness, "wave", [300.0, 0.0]);
            spawn(harness, "walker", [0.0, 380.0]);
            spawn(harness, "bullet", [640.0, 300.0]);
            spawn(harness, "turret", [200.0, 100.0]);
            spawn(harness, "gunship", [100.0, 100.0]);
        }
        // §9.1's caster beside a chilled brute; `attack` at frame 30 casts.
        "arpg" => {
            spawn(harness, "caster", [0.0, 0.0]);
            spawn(harness, "brute", [40.0, 0.0]);
        }
        other => panic!("no script for {other}"),
    }
    for &(id, at) in motion_prefabs(genre)
        .iter()
        .chain(combat_prefabs(genre))
        .chain(typed_prefabs(genre))
        .chain(effect_prefabs(genre))
    {
        spawn(harness, id, at);
    }
    for frame in 0..FRAMES {
        match frame {
            10 => harness.press_action("move_right"),
            30 => harness.press_action("attack"),
            31 => harness.release_action("attack"),
            40 => harness.press_action("fire"),
            41 => harness.release_action("fire"),
            60 => harness.press_action("jump"),
            62 => harness.release_action("jump"),
            120 => {
                harness.release_action("move_right");
                harness.press_action("move_down");
            }
            200 => harness.release_action("move_down"),
            _ => {}
        }
        for &(at, tag, amount) in hits(genre) {
            if at == frame {
                for entity in tagged(harness, tag) {
                    damage(harness.world_mut(), entity, amount);
                }
            }
        }
        for &(at, tag, velocity) in pushes(genre) {
            if at == frame {
                for entity in tagged(harness, tag) {
                    knock_back(harness.world_mut(), entity, Vec2::from(velocity));
                }
            }
        }
        for &(at, tag, factor, source, modifier) in curses(genre) {
            if at == frame {
                for entity in tagged(harness, tag) {
                    let resist = harness.world_mut().get_mut::<Resist>(entity).unwrap();
                    resist.add_modifier(factor, source, modifier);
                }
            }
        }
        for &(at, tag, kind, amount) in typed_hits(genre) {
            if at == frame {
                for entity in tagged(harness, tag) {
                    DamageRequest::from_parts(
                        entity,
                        [DamagePart::new(amount).with_tags(Tags::new([kind]))],
                    )
                    .apply(harness.world_mut());
                }
            }
        }
        harness.step(1);
    }
}

/// Whether the script's cues ran: the runner took the key, and the
/// game's counters counted the kills; and M65's items landed: the coin, the
/// orb and the gold collected, the ranger's kill counted on it, the lasers'
/// kill scored; and M66's typed parts met their kind filters; and M67's
/// ailments applied (the golem chilled, the mainframe corrupted) and the
/// adventurer's gold reached its level. Since M74 the golem's chill skips a
/// chilled golem, so the script's cold hit, landing while the spellblade's
/// chill holds, builds the golem's freeze (7.13a: its builds, the ladder's
/// buckets before) instead of chilling it again: a cold build still
/// holding it shows the chill held.
fn reacted(genre: &str, harness: &Harness) -> bool {
    let game = harness.world().resource::<Counters>();
    let counted = |tag: &str, name: &str| -> i64 {
        tagged(harness, tag)
            .iter()
            .filter_map(|&entity| harness.world().get::<Counters>(entity))
            .map(|counters| counters.get(name))
            .sum()
    };
    let affected = |tag: &str, id: &str| -> bool {
        tagged(harness, tag).iter().any(|&entity| {
            harness
                .world()
                .get::<Effects>(entity)
                .is_some_and(|effects| effects.has(id))
        })
    };
    match genre {
        "platformer" => {
            tagged(harness, "runner").iter().all(|&runner| {
                harness
                    .world()
                    .get::<Flags>(runner)
                    .is_some_and(|flags| flags.has("has_key"))
            }) && counted("climber", "coins") == 1
        }
        "top_down" => {
            game.get("kills") >= 1
                && counted("ranger", "kills") >= 1
                && counted("ranger", "xp") >= 1
                && game.get("elemental_hits") >= 1
                && tagged(harness, "golem").iter().any(|&golem| {
                    harness
                        .world()
                        .get::<Effects>(golem)
                        .is_some_and(|effects| {
                            ["freeze_build", "chill_build"]
                                .iter()
                                .any(|id| effects.intensity(id).is_some_and(|built| built > 0.0))
                        })
                })
        }
        "rpg" => {
            game.get("slugs") == 1
                && counted("adventurer", "gold") == 1
                && tagged(harness, "adventurer").iter().all(|&adventurer| {
                    harness
                        .world()
                        .get::<Level>(adventurer)
                        .is_some_and(|level| level.level() == 2)
                })
        }
        // The two wings the script kills, and the carrier the lasers kill.
        "shooter" => {
            game.get("score") == 3
                && game.get("virus_hits") >= 1
                && affected("mainframe", "corrupted")
        }
        // The volley struck the brute and spent the caster's mana.
        "arpg" => {
            tagged(harness, "brute").iter().all(|&brute| {
                harness
                    .world()
                    .get::<Health>(brute)
                    .is_some_and(|health| health.current() < health.max())
            }) && tagged(harness, "caster").iter().all(|&caster| {
                harness
                    .world()
                    .get::<Stats>(caster)
                    .and_then(|stats| stats.base("mana"))
                    .is_some_and(|mana| mana < 100.0)
            })
        }
        other => panic!("no reaction for {other}"),
    }
}

/// What `reacted` reads, for a failure's message.
fn report(genre: &str, harness: &Harness) -> String {
    let world = harness.world();
    let mut text = format!("game {}", counters_text(world.resource::<Counters>()));
    for tag in [
        "ranger",
        "golem",
        "mainframe",
        "adventurer",
        "runner",
        "brute",
        "caster",
    ] {
        for entity in tagged(harness, tag) {
            let _ = write!(text, "; {tag} {entity}");
            if let Some(counters) = world.get::<Counters>(entity) {
                let _ = write!(text, " c:{}", counters_text(counters));
            }
            if let Some(health) = world.get::<Health>(entity) {
                let _ = write!(text, " hp:{}", health.current());
            }
            if let Some(effects) = world.get::<Effects>(entity) {
                let ids: Vec<&str> = effects
                    .instances()
                    .map(|i| i.effect().id().unwrap_or("inline"))
                    .collect();
                let _ = write!(text, " e:{ids:?}");
            }
            if let Some(level) = world.get::<Level>(entity) {
                let _ = write!(text, " l:{}", level.level());
            }
        }
    }
    let _ = write!(text, " ({genre})");
    text
}

fn run_once() -> u64 {
    let mut hash = FNV_OFFSET;
    for &genre in HASHED {
        let mut harness = recipe(genre, KitPlugins::set(), DTS[0]);
        script(genre, &mut harness);
        assert!(
            reacted(genre, &harness),
            "{genre}: the script's cues ran: {}",
            report(genre, &harness)
        );
        hash_world(&mut hash, harness.world());
        fnv1a(&mut hash, genre.as_bytes());
    }
    hash
}

/// The sim's script: a colony's day at 6× from 06:00, four game seconds,
/// three colonists of falling needs in a mess hall with a larder of six
/// meals, a work bench for two and three cots; each colonist chooses by
/// its needs on its own, eating or working, and a hungry band breaks
/// work.
fn sim_script(harness: &mut Harness) {
    spawn(harness, "mess_hall", [0.0, 0.0]);
    let larder = spawn(harness, "larder", [60.0, 40.0]);
    // No two spots share a line, so no two walkers meet head on.
    spawn(harness, "bench_work", [240.0, 220.0]);
    for x in [320.0, 360.0, 400.0] {
        spawn(harness, "cot", [x, 400.0]);
    }
    for (x, food) in [(120.0, 0.35), (150.0, 0.5), (180.0, 0.8)] {
        let colonist = spawn(harness, "colonist", [x, 140.0]);
        harness
            .world_mut()
            .get_mut::<Stats>(colonist)
            .unwrap()
            .set_base("food", food);
    }
    SimClock::set_speed(harness.world_mut(), 6.0);
    harness.step(1);
    let start = harness.world().resource::<SimClock>().now();
    while harness.world().resource::<SimClock>().now() < start + 24 * 3_600_000 {
        harness.step(1);
    }
    let meals = harness.world().get::<Stats>(larder).unwrap().base("meals");
    assert!(
        meals.is_some_and(|meals| meals < 6.0),
        "the colony ate: {meals:?}"
    );
}

fn run_sim_once() -> u64 {
    let mut hash = FNV_OFFSET;
    let mut harness = recipe("sim", KitPlugins::set(), DTS[0]);
    sim_script(&mut harness);
    hash_world(&mut hash, harness.world());
    fnv1a(&mut hash, b"sim");
    hash
}

#[test]
fn the_sim_recipes_hash_the_same_twice_and_match_their_pin() {
    let first = run_sim_once();
    let second = run_sim_once();
    println!("sim recipes hash: {first:#018x}");
    assert_eq!(first, second, "two in-process runs");
    assert_eq!(
        first, SIM_RECIPES_HASH,
        "the pinned hash: a change that moves it on purpose records the new value"
    );
}

#[test]
fn the_recipes_hash_the_same_twice_and_match_the_pin() {
    let first = run_once();
    let second = run_once();
    println!("kit recipes hash: {first:#018x}");
    assert_eq!(first, second, "two in-process runs");
    assert_eq!(
        first, KIT_RECIPES_HASH,
        "the pinned hash: a kit change that moves it on purpose records the new value"
    );
}
