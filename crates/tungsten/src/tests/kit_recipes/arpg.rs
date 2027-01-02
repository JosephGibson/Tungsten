//! The arpg fixture, the ARPG design's genre (`D-218`): §9.1's caster in
//! data, Cinder Volley with its three supports' and a ring's skill-local
//! lines, on a holder whose stats carry the passives', the wand's and the
//! status's lines, beside a chilled fen brute. The fixture's damage types
//! are `elemental.fire` and `elemental.cold`, names the other fixtures
//! declare, so coverage's set holds. 7.10g's adept casts cinder in the aim
//! pose nearest its aim's elevation, and cinder names its icon. 8.1's
//! second plan: §9.2's ashwood wand and iron band with the wand's five
//! affixes, `honed` local; the exile, who wears §4.6's wand, its lines on
//! the exile, and keeps it through a save (§16's check); a rare wand lying
//! labelled, picked up whole; the vendor, who buys the wand back.
//! 8.2's third plan: Cinder Volley's volley, one ember, and three with a
//! `projectile_count` line placed on it; a `repeats` line casting it
//! twice, the second run's hit read as `delivery.repeated`; §16's check,
//! its three embers chaining through a pack of twelve, nine strikes and
//! twelve with the band's `chain` line, each chained strike read as
//! `delivery.chained`; and a fork storm held to its family's 64 rounds.
//! 8.14's second plan: six brawlers on a champion's two melee tokens, two
//! striking at a time while the rest menace in a ring; a warden turning on
//! its top threat, of two champions the one that dealt it more, then a
//! goader that taunts. 8.9's living world: a warlord storyteller paces
//! packs by the player's kill counter. 8.12's isometric view, from the
//! vault's data: its `orientation` sets the view and its floor draws on
//! diamonds; delvers sort by the ground's x + y, walk up the screen on
//! `move_up`, face eight ways on the screen and stand where the cursor
//! reads them; a bolt draws its `draw_height` above its ground point.
//! 8.13's floors, from the ossuary's data: a sexton on its gallery, floor
//! 1, over one in its pit, floor 0, each seeing its own floor's fenwalker
//! alone, a nova on floor 1 striking the gallery's alone, and the gallery's
//! walking over the pit's bones where the pit's finds no way; sent to the
//! crypt below, the gallery's climbs down the ladder and arrives. 8.3's
//! fencer, whose hitbox is its icon's `blade` box mirrored by its facing,
//! and whose `tip` point is its icon's; the duelist's points from a map;
//! and a strider facing eight ways from five clips, the west side
//! mirrored. Sexton's step 8, items for a body: a brass arm, a graft with
//! no tag of its own, rolled by its donor's; a piston blow whose heat
//! locks the next, its mana whole, until it has cooled; a brand whose hit
//! on a dockhand names the arm it struck; and its fire heating a grafted
//! one's brass arm where it sears the flesh of the rest. Its step 8f: a
//! brass arm that keeps its donor's name, seed and traits; the rare wand
//! at half its condition, half as strong; and the piston blow, told which
//! mana or tag refused it. Its step 11, the law's kit: a warlord's packs,
//! each met and tallied inside one skip. Its step 12d, people in layers:
//! hirelings in a smock and a cap, each drawn as one body, and one with
//! hands, a saw across a lamp in them or a shield on his left arm; and a
//! linkman, the lamp at his hand before him, and behind him once he turns
//! his back; and one outfitted, whose brass arm shows in the place of his
//! own and whose wand is at his belt or in his hand. Its step 13, a
//! picture's place while another shows: a hireling's spaulder, under the
//! brim of his cap and over it with his arm up.

use std::collections::BTreeMap;

use glam::Vec2;
use tungsten_core::{
    AssetRegistry, CameraController, CameraRig, Entity, FixedRig, Orientation, SpriteLayers,
};
use tungsten_render::SpriteInstance;

use super::{DTS, Recipe, body_at, drawn_at, frames_for, point_of, recipe, register_sprite, spawn};
use crate::kit::build::{ItemRoll, affix_pool, roll_item};
use crate::kit::{
    Affix, Damaged, DamagedPart, Inventory, Item, ItemBase, ItemPlace, KitPlugins, KitRng,
    Modifier, Read, Resist, Stats, TagSet, Tags, built, give_item, move_item,
};
use crate::testing::Harness;

const GENRE: &str = "arpg";

/// §9.1's pinned seeds, as the kit's sheet test pins them: the first draw
/// within 10⁻⁴ of 0.5 at both, the second missing a 0.09 crit chance at the
/// first and making it at the second.
const PLAIN: u64 = 7228;
const CRIT: u64 = 2638;

/// The volley's hit on the brute, its parts' amounts, and the caster, after
/// `attack` is pressed under `seed` with the brute in the caster's hitbox.
fn volley(dt: f32, seed: u64) -> (Recipe, Entity, Damaged, Vec<f32>) {
    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    let caster = spawn(&mut harness, "caster", [0.0, 0.0]);
    let brute = spawn(&mut harness, "brute", [40.0, 0.0]);
    harness.step(1);
    harness.world_mut().insert_resource(KitRng::seeded(seed));
    harness.press_action("attack");
    let mut hits = Vec::new();
    let mut parts = Vec::new();
    for _ in 0..4 {
        harness.step(1);
        hits.extend(
            harness
                .events::<Damaged>()
                .filter(|hit| hit.entity == brute)
                .copied(),
        );
        parts.extend(
            harness
                .events::<DamagedPart>()
                .filter(|part| part.entity == brute)
                .map(|part| part.amount),
        );
    }
    assert_eq!(hits.len(), 1, "dt {dt}, seed {seed}: one hit");
    (harness, caster, hits[0], parts)
}

#[test]
fn nine_ones_volley_hits_32_07_and_crits_60_94_from_data() {
    for dt in DTS {
        for (seed, crit, want) in [(PLAIN, false, 32.07), (CRIT, true, 60.94)] {
            let (_, _, hit, mut parts) = volley(dt, seed);
            assert!(
                (hit.amount - want).abs() < 0.005 && hit.crit == crit,
                "dt {dt}, seed {seed}: {} (crit {})",
                hit.amount,
                hit.crit
            );
            // Half the fire to cold: 10 of fire at fire's 0.6 and the
            // ring's 0.10, 10 of cold at cold's 0.75, a crit's 1.9 on both.
            let scale = if crit { 1.9 } else { 1.0 };
            parts.sort_by(f32::total_cmp);
            assert!(
                parts.len() == 2
                    && (parts[0] - 14.8456 * scale).abs() < 0.01
                    && (parts[1] - 17.226 * scale).abs() < 0.01,
                "dt {dt}, seed {seed}: {parts:?}"
            );
        }
    }
}

#[test]
fn nine_ones_volley_spends_its_sheets_cost() {
    for dt in DTS {
        let (harness, caster, ..) = volley(dt, PLAIN);
        let mana = harness
            .world()
            .get::<Stats>(caster)
            .unwrap()
            .base("mana")
            .unwrap();
        assert!(
            (mana - (100.0 - 20.592)).abs() < 0.005,
            "dt {dt}: 12 × 1.3 × 1.2 × 1.1 off 100: {mana}"
        );
    }
}

/// 7.10g: the adept, aimed by its game at the nearest enemy, casts cinder
/// in the aim pose nearest the brute's elevation, flipped on the left, for
/// the pose's 200 ms; cinder names its icon for a bar.
#[test]
fn the_caster_casts_cinder_in_its_aim_pose() {
    use glam::Vec2;
    use tungsten_core::components::SpriteFlip;
    use tungsten_core::{AnimationState, DataRegistry, Transform};

    use super::frames_for;
    use crate::kit::{Abilities, Aim, TagFilter, Target};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let adept = spawn(&mut harness, "adept", [0.0, 0.0]);
        let brute = spawn(&mut harness, "brute", [24.0, -32.0]);
        let enemy = Target::nearest(TagFilter::new().all(["team.enemy"]));
        harness.world_mut().insert(adept, Aim::at(enemy));
        harness.step(1);
        let shown = |harness: &Harness| {
            let world = harness.world();
            let flipped = world.get::<SpriteFlip>(adept).is_some_and(|flip| flip.0);
            let state = world.get::<AnimationState>(adept).unwrap();
            (state.animation_id.clone(), flipped)
        };
        {
            let world = harness.world();
            let abilities = world.get::<Abilities>(adept).unwrap();
            let data = world.resource::<DataRegistry>();
            assert_eq!(abilities.icon(data, "cinder"), Some("cinder_icon"));
        }
        assert_eq!(shown(&harness), ("adept_idle".into(), false), "dt {dt}");
        let cast = |harness: &mut Harness| {
            harness.press_action("attack");
            harness.step(1);
            harness.release_action("attack");
        };
        // 53 degrees up and ahead: the up-forward pose of five.
        cast(&mut harness);
        assert_eq!(
            shown(&harness),
            ("adept_cast_up_fwd".into(), false),
            "dt {dt}"
        );
        for _ in 1..frames_for(0.2, dt) {
            harness.step(1);
            assert_eq!(shown(&harness).0, "adept_cast_up_fwd", "dt {dt}");
        }
        harness.step(1);
        assert_eq!(
            shown(&harness).0,
            "adept_idle",
            "dt {dt}: its pose's 200 ms"
        );
        // Level and behind: the forward pose, flipped.
        harness
            .world_mut()
            .get_mut::<Transform>(brute)
            .unwrap()
            .position = Vec2::new(-40.0, 0.0);
        harness.step(1);
        cast(&mut harness);
        assert_eq!(shown(&harness), ("adept_cast_fwd".into(), true), "dt {dt}");
    }
}

#[test]
fn the_wand_and_its_affixes_load() {
    let harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let world = harness.world();
    let data = world.resource::<tungsten_core::DataRegistry>();
    let wand = data.get::<ItemBase>("ashwood_wand").unwrap();
    assert_eq!(
        (wand.name(), wand.slot()),
        ("Ashwood Wand", Some("main_hand"))
    );
    let block = wand.weapon().unwrap();
    assert_eq!(
        block.damage().collect::<Vec<_>>(),
        [("elemental.fire", [3.0, 7.0])]
    );
    assert_eq!(
        data.get::<ItemBase>("iron_band").unwrap().slot(),
        Some("ring")
    );
    let mut affixes: Vec<&str> = data.ids("affixes").collect();
    affixes.sort_unstable();
    assert_eq!(
        affixes,
        [
            "frenzied",
            "frost_laced",
            "honed",
            "keen",
            "quickened",
            "searing",
            "spellwoven",
            "warded_fire"
        ]
    );
    assert_eq!(
        data.get::<Affix>("searing").unwrap().tiers()[1].values(),
        [[17.0, 24.0]]
    );
    // §4.6's wand, its affixes on the fixture's damage types.
    let rare = rare_wand();
    let made = built(world, &rare).unwrap();
    assert_eq!(made.name(), "Ember Coil");
    let texts: Vec<&str> = made
        .lines()
        .iter()
        .map(crate::kit::BuiltLine::text)
        .collect();
    assert_eq!(
        texts,
        [
            "+8% damage with skill.spell",
            "+22% damage with elemental.fire",
            "+11% use_speed with skill.spell",
            "+26% damage with skill.spell",
            "+19% fire resistance",
        ]
    );
    let (tag, line, _) = made.lines()[4].as_resist().unwrap();
    assert_eq!(tag, "elemental.fire");
    assert!(matches!(line.unwrap().modifier(), Modifier::Add(v) if (v + 0.19).abs() < 1e-6));
    // `honed` folds into the block: a cold part beside the fire.
    let honed = Item::new("ashwood_wand")
        .with_level(30)
        .with_affix(crate::kit::RolledAffix::new("honed", 2, [4.0, 7.0]));
    let made = built(world, &honed).unwrap();
    assert_eq!(
        made.block().unwrap().damage().collect::<Vec<_>>(),
        [
            ("elemental.fire", [3.0, 7.0]),
            ("elemental.cold", [4.0, 7.0])
        ]
    );
}

/// Redo 8.7's second plan, Step 1: the four rarities load beside the wand
/// and the band, which drop from level 1 at a weight of 100, and the five
/// affixes' names name a magic wand around its base.
#[test]
fn the_rarities_load_beside_the_wand() {
    use crate::kit::build::Rarity;

    let harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let world = harness.world();
    let data = world.resource::<tungsten_core::DataRegistry>();
    let mut rarities: Vec<&str> = data.ids("rarities").collect();
    rarities.sort_unstable();
    assert_eq!(rarities, ["magic", "normal", "rare", "unique"]);
    let rarity = |id: &str| data.get::<Rarity>(id).unwrap();
    assert_eq!(
        rarities
            .iter()
            .map(|id| rarity(id).weight())
            .collect::<Vec<_>>(),
        [250.0, 700.0, 45.0, 5.0]
    );
    assert!(rarity("normal").is_plain());
    assert_eq!(rarity("magic").counts(), [(1, 60.0), (2, 40.0)]);
    let rare = rarity("rare");
    assert_eq!(rare.counts(), [(3, 40.0), (4, 30.0), (5, 20.0), (6, 10.0)]);
    assert_eq!(
        (rare.prefixes(), rare.suffixes(), rare.names().len()),
        (3, 3, 2)
    );
    assert_eq!(
        (rarity("unique").is_unique(), rarity("unique").fallback()),
        (true, Some("rare"))
    );
    for id in ["ashwood_wand", "iron_band"] {
        let base = data.get::<ItemBase>(id).unwrap();
        assert_eq!((base.drop_level(), base.weight()), (1, 100.0), "{id}");
    }
    let names: Vec<(&str, Option<&str>)> =
        ["searing", "spellwoven", "honed", "quickened", "warded_fire"]
            .into_iter()
            .map(|id| (id, data.get::<Affix>(id).unwrap().name()))
            .collect();
    assert_eq!(
        names,
        [
            ("searing", Some("Searing")),
            ("spellwoven", Some("Spellwoven")),
            ("honed", Some("Honed")),
            ("quickened", Some("of Quickening")),
            ("warded_fire", Some("of Warding"))
        ]
    );
    let magic = Item::new("ashwood_wand")
        .with_level(42)
        .with_rarity("magic")
        .with_affix(crate::kit::RolledAffix::new("searing", 2, [22.0]))
        .with_affix(crate::kit::RolledAffix::new("warded_fire", 3, [19.0]));
    let made = built(world, &magic).unwrap();
    assert_eq!(made.name(), "Searing Ashwood Wand of Warding");
    assert_eq!(made.rarity(), "magic");
    // The rare keeps its own words.
    assert_eq!(built(world, &rare_wand()).unwrap().name(), "Ember Coil");
}

#[test]
fn a_rare_wand_at_42_meets_nine_twos_shares() {
    let mut harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let world = harness.world_mut();
    let roll = ItemRoll::new(42)
        .with_base("ashwood_wand")
        .with_rarity("rare");
    let mut firsts: BTreeMap<String, u32> = BTreeMap::new();
    for seed in 0..10_000_u64 {
        world.insert_resource(KitRng::seeded(seed));
        let item = roll_item(world, &roll).unwrap();
        let data = world.resource::<tungsten_core::DataRegistry>();
        for rolled in item.affixes() {
            let tier = &data.get::<Affix>(rolled.id()).unwrap().tiers()[rolled.tier() as usize - 1];
            assert!(tier.level() <= 42, "{seed}: {rolled:?}");
        }
        *firsts.entry(item.affixes()[0].id().to_owned()).or_default() += 1;
    }
    // §2.4's pool at 42: 4,400 in all, `honed` out on the wand.
    let pool = [
        ("keen", 600.0),
        ("quickened", 800.0),
        ("searing", 1000.0),
        ("spellwoven", 1000.0),
        ("warded_fire", 1000.0),
    ];
    assert_eq!(firsts.len(), pool.len(), "{firsts:?}");
    for (id, weight) in pool {
        let share = f64::from(firsts[id]) / 10_000.0;
        let want = weight / 4400.0;
        println!("{id}: first draws {share:.4}, pool share {want:.4}");
        assert!(
            (share - want).abs() <= want * 0.1,
            "{id}: {share:.4} against {want:.4}"
        );
    }
}

/// Sexton's step 8 (SX4): a brass arm has no tag of its own, so nothing
/// weighs on it; a roll that carries its donor's `monster` draws the two
/// affixes that weigh it and no other, at the pool's shares, `frenzied`'s
/// 600 to `frost_laced`'s 400.
#[test]
fn a_brass_arm_rolls_what_its_donor_carried() {
    let mut harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let world = harness.world_mut();
    let bare = ItemRoll::new(42)
        .with_base("brass_arm")
        .with_rarity("magic");
    let carried = bare.clone().with_carried(["monster"]);
    assert_eq!(affix_pool(world, &bare), Some(Vec::new()));
    let pool: Vec<(String, u32, f64)> = affix_pool(world, &carried)
        .unwrap()
        .into_iter()
        .map(|entry| (entry.affix, entry.tier, entry.chance))
        .collect();
    assert_eq!(
        pool,
        [
            ("frenzied".to_owned(), 1, 0.6),
            ("frost_laced".to_owned(), 1, 0.4)
        ]
    );
    let mut firsts: BTreeMap<String, u32> = BTreeMap::new();
    for seed in 0..4_000_u64 {
        world.insert_resource(KitRng::seeded(seed));
        assert!(roll_item(world, &bare).unwrap().affixes().is_empty());
        world.insert_resource(KitRng::seeded(seed));
        let arm = roll_item(world, &carried).unwrap();
        *firsts.entry(arm.affixes()[0].id().to_owned()).or_default() += 1;
        for affix in arm.affixes() {
            assert!(
                pool.iter()
                    .any(|(id, tier, _)| (id.as_str(), *tier) == (affix.id(), affix.tier())),
                "seed {seed}: {affix:?}"
            );
        }
    }
    assert_eq!(firsts.len(), pool.len(), "{firsts:?}");
    for (id, _, chance) in pool {
        let share = f64::from(firsts[&id]) / 4_000.0;
        println!("{id}: first draws {share:.4}, pool chance {chance:.4}");
        assert!((share - chance).abs() <= chance * 0.1, "{id}: {share:.4}");
    }
}

/// Redo 8.7's second plan, Step 3 (§2.5): the unique rarity on the iron
/// band at level 51 draws the Cinderwake Band, its value each of 15 to 20
/// over 200 rolls; it builds the band's implicit line, then its own three:
/// a chain on projectiles, cold's extra as fire at its value, and its cold
/// resistance line, −10 %. Below its level 30 the rarity falls back to a
/// rare.
#[test]
fn cinderwake_band_rolls_in_its_range_and_builds_three_lines() {
    let mut harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let world = harness.world_mut();
    let roll = ItemRoll::new(51)
        .with_base("iron_band")
        .with_rarity("unique");
    let mut values: BTreeMap<u32, u32> = BTreeMap::new();
    for _ in 0..200 {
        let band = roll_item(world, &roll).unwrap();
        let (id, rolled) = band.unique().unwrap();
        assert_eq!(
            (id, band.rarity(), band.level()),
            ("cinderwake_band", "unique", 51)
        );
        assert!(
            rolled.len() == 1 && (15.0..=20.0).contains(&rolled[0]) && rolled[0].fract() == 0.0,
            "{rolled:?}"
        );
        *values.entry(rolled[0] as u32).or_default() += 1;
    }
    println!("the band's values over 200 rolls: {values:?}");
    assert_eq!(
        values.keys().copied().collect::<Vec<_>>(),
        [15, 16, 17, 18, 19, 20]
    );
    let band = Item::new("iron_band")
        .with_level(51)
        .with_rarity("unique")
        .with_unique("cinderwake_band", [18.0]);
    let made = built(world, &band).unwrap();
    assert_eq!(made.name(), "Cinderwake Band");
    let texts: Vec<&str> = made
        .lines()
        .iter()
        .map(crate::kit::BuiltLine::text)
        .collect();
    println!("the band's lines: {texts:?}");
    assert_eq!(texts.len(), 4, "the implicit line, then the band's three");
    let (stat, line) = made.lines()[1].as_stat().unwrap();
    assert_eq!(stat, "chain");
    assert!(matches!(line.modifier(), Modifier::Add(v) if (v - 1.0).abs() < 1e-6));
    let extra = serde_json::to_value(made.lines()[2].as_skill_line().unwrap()).unwrap();
    assert_eq!(
        (&extra["extra"]["from"], &extra["extra"]["to"]),
        (
            &serde_json::json!("elemental.cold"),
            &serde_json::json!("elemental.fire")
        ),
        "{extra}"
    );
    assert!(
        (extra["extra"]["pct"].as_f64().unwrap() - 0.18).abs() < 1e-6,
        "{extra}"
    );
    let (tag, line, _) = made.lines()[3].as_resist().unwrap();
    assert_eq!(tag, "elemental.cold");
    assert!(matches!(line.unwrap().modifier(), Modifier::Add(v) if (v - 0.1).abs() < 1e-6));
    // Below its level 30 the band has no unique: its rare rolls on.
    let low = ItemRoll::new(29)
        .with_base("iron_band")
        .with_rarity("unique");
    let low = roll_item(world, &low).unwrap();
    assert_eq!((low.unique(), low.rarity()), (None, "rare"));
}

/// Redo 8.7's second plan, Step 4 (§2.6): the magus wears the Cinderwake
/// Band, whose `burning_wake` runs on chain, and casts Cinder Volley at the
/// brute and the row behind it. The middle ember strikes the brute, then
/// chains three times, ricochet's two and the band's one: each chained
/// strike leaves a marker at its own target's place, and the first impact
/// none.
#[test]
fn the_band_wakes_on_chained_hits_only() {
    use tungsten_core::Transform;

    use super::Wake;
    use crate::kit::{Struck, Used, use_ability};

    for dt in DTS {
        let (mut harness, magus, brute, others) = magus(dt);
        let band = Item::new("iron_band")
            .with_level(51)
            .with_rarity("unique")
            .with_unique("cinderwake_band", vec![18.0]);
        let world = harness.world_mut();
        world.insert(magus, Inventory::new(4).with_slot("ring", "ring"));
        give_item(world, magus, band).unwrap();
        move_item(world, magus, ItemPlace::Cell(0), ItemPlace::worn("ring")).unwrap();
        // Its status applies its lines at the next tick: chain 3.
        harness.step(1);
        assert_eq!(
            use_ability(harness.world_mut(), magus, "cinder_volley"),
            Used::Used
        );
        let mut struck = Vec::new();
        for _ in 0..frames_for(1.5, dt) {
            harness.step(1);
            struck.extend(
                harness
                    .events::<Struck>()
                    .filter(|hit| hit.target == brute || others.contains(&hit.target))
                    .map(|hit| (hit.entity, hit.target)),
            );
        }
        let world = harness.world();
        let name = |target: Entity| {
            if target == brute {
                "brute".to_owned()
            } else {
                let i = others.iter().position(|&other| other == target).unwrap();
                format!("row {}", i + 1)
            }
        };
        let place = |target: Entity| point_of(&harness, target);
        // A strike is chained when its ember struck before.
        let strikes: Vec<(Entity, bool)> = struck
            .iter()
            .enumerate()
            .map(|(i, &(ember, target))| {
                (
                    target,
                    struck[..i].iter().any(|&(earlier, _)| earlier == ember),
                )
            })
            .collect();
        let mut wakes: Vec<(Entity, Entity, Vec2)> = world
            .query::<(&Wake, &Transform)>()
            .map(|(wake, transform)| (wake.holder, wake.target.unwrap(), transform.position))
            .collect();
        wakes.sort_by_key(|&(_, target, _)| target.id());
        println!(
            "dt {dt}: strikes {:?}; wakes {:?}",
            strikes
                .iter()
                .map(|&(target, chained)| (name(target), if chained { "chained" } else { "first" }))
                .collect::<Vec<_>>(),
            wakes
                .iter()
                .map(|&(_, target, at)| (name(target), at.x, at.y))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            strikes,
            [
                (brute, false),
                (others[0], true),
                (others[1], true),
                (others[2], true)
            ],
            "dt {dt}: the brute, then three chains"
        );
        let mut want: Vec<(Entity, Entity, Vec2)> = others
            .iter()
            .map(|&other| (magus, other, place(other)))
            .collect();
        want.sort_by_key(|&(_, target, _)| target.id());
        assert_eq!(
            wakes, want,
            "dt {dt}: one wake a chained strike, at its target"
        );
    }
}

/// §4.6's wand as JSON, its affixes on the fixture's damage types.
fn rare_wand() -> Item {
    serde_json::from_value(serde_json::json!({
        "uid": 9137, "base": "ashwood_wand", "level": 42, "rarity": "rare", "seed": "0x9e3779b97f4a7c15",
        "affixes": [
            { "id": "searing", "tier": 2, "values": [22] },
            { "id": "quickened", "tier": 2, "values": [11] },
            { "id": "spellwoven", "tier": 2, "values": [26] },
            { "id": "warded_fire", "tier": 3, "values": [19] }
        ],
        "name": ["Ember", "Coil"]
    }))
    .unwrap()
}

/// The exile's reads with the wand worn: damage in a spell's context and
/// in a fire part's, use speed in a spell's, and its fire factor.
fn wand_reads(harness: &Harness, exile: Entity) -> [f32; 4] {
    let stats = harness.world().get::<Stats>(exile).unwrap();
    let spell = [TagSet::Name("skill.spell")];
    let fire = [TagSet::Name("elemental.fire")];
    let factor = harness
        .world()
        .get::<Resist>(exile)
        .unwrap()
        .factor(&Tags::new(["elemental.fire"]));
    [
        stats.read(Stats::DAMAGE, &Read::new(&spell)).unwrap(),
        stats.read(Stats::DAMAGE, &Read::new(&fire)).unwrap(),
        stats.read("use_speed", &Read::new(&spell)).unwrap(),
        factor,
    ]
}

/// §16's check: an item from §4.6's JSON equips, shows its lines and saves
/// round trip.
#[test]
fn the_wand_from_its_json_equips_shows_its_lines_and_saves_round_trip() {
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Restored;

    let level = |dt: f32| {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let exile = spawn(&mut harness, "exile", [0.0, 0.0]);
        save::name(harness.world_mut(), exile, None, "exile").unwrap();
        (harness, exile)
    };
    let close =
        |got: [f32; 4], want: [f32; 4]| got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4);
    // 10 × (1 + 0.08 + 0.26) with spells, 10 × 1.22 with fire, 1 × 1.11,
    // and fire's factor 1 − 0.19.
    let worn = [13.4, 12.2, 1.11, 0.81];
    for dt in DTS {
        let (mut kept, exile) = level(dt);
        assert!(
            close(wand_reads(&kept, exile), [10.0, 10.0, 1.0, 1.0]),
            "dt {dt}: bare"
        );
        give_item(kept.world_mut(), exile, rare_wand()).unwrap();
        move_item(
            kept.world_mut(),
            exile,
            ItemPlace::Cell(0),
            ItemPlace::worn("main_hand"),
        )
        .unwrap();
        kept.step(2);
        assert!(
            close(wand_reads(&kept, exile), worn),
            "dt {dt}: {:?}",
            wand_reads(&kept, exile)
        );
        let shown = |harness: &Harness, exile: Entity| -> (String, Vec<String>) {
            let item = harness
                .world()
                .get::<Inventory>(exile)
                .unwrap()
                .worn("main_hand")
                .unwrap()
                .clone();
            let made = built(harness.world(), &item).unwrap();
            (
                made.name().to_owned(),
                made.lines()
                    .iter()
                    .map(|line| line.text().to_owned())
                    .collect(),
            )
        };
        let (name, lines) = shown(&kept, exile);
        assert_eq!(name, "Ember Coil");
        assert_eq!(lines.len(), 5, "dt {dt}: {lines:?}");
        let saved = capture_world(kept.world()).unwrap();
        let (mut loaded, _) = level(dt);
        restore_world(loaded.world_mut(), &saved, &(Restored,)).unwrap();
        let back: Vec<Entity> = loaded
            .world()
            .query::<(Entity, &Inventory)>()
            .map(|(entity, _)| entity)
            .collect();
        assert_eq!(back.len(), 1, "dt {dt}: the exile came back");
        let restored = back[0];
        assert_eq!(
            loaded
                .world()
                .get::<Inventory>(restored)
                .unwrap()
                .worn("main_hand"),
            kept.world()
                .get::<Inventory>(exile)
                .unwrap()
                .worn("main_hand"),
            "dt {dt}: the wand as it was saved"
        );
        assert!(
            close(wand_reads(&loaded, restored), worn),
            "dt {dt}: its lines on the exile again"
        );
        assert_eq!(
            shown(&loaded, restored),
            (name, lines),
            "dt {dt}: shown the same"
        );
    }
}

/// Sexton's step 8 (SX7): the exile's rare wand worn down to half gives half
/// of each line, reads and texts alike, its block the base's own, since
/// none of its lines is local; the same after a load, and nothing at 0. A
/// honed wand's local line folds into the block at half.
#[test]
fn the_worn_wand_weakens_with_its_condition_and_saves() {
    use crate::kit::set_item_condition;
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Restored;

    let level = |dt: f32| {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let exile = spawn(&mut harness, "exile", [0.0, 0.0]);
        save::name(harness.world_mut(), exile, None, "exile").unwrap();
        (harness, exile)
    };
    let close =
        |got: [f32; 4], want: [f32; 4]| got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4);
    let hand = ItemPlace::worn("main_hand");
    // 10 × (1 + 0.04 + 0.13) with spells, 10 × 1.11 with fire, 1 × 1.055,
    // and fire's factor 1 − 0.095.
    let half = [11.7, 11.1, 1.055, 0.905];
    for dt in DTS {
        let (mut kept, exile) = level(dt);
        give_item(kept.world_mut(), exile, rare_wand()).unwrap();
        move_item(kept.world_mut(), exile, ItemPlace::Cell(0), hand.clone()).unwrap();
        kept.step(1);
        assert!(set_item_condition(kept.world_mut(), exile, &hand, 0.5));
        assert!(
            close(wand_reads(&kept, exile), half),
            "dt {dt}: {:?}",
            wand_reads(&kept, exile)
        );
        kept.step(1);
        // The worn wand's texts and block.
        let shown = |harness: &Harness, exile: Entity| {
            let bag = harness.world().get::<Inventory>(exile).unwrap();
            let made = built(harness.world(), bag.worn("main_hand").unwrap()).unwrap();
            let texts: Vec<String> = (made.lines().iter())
                .map(|line| line.text().to_owned())
                .collect();
            (texts, made.block().unwrap().clone())
        };
        let (texts, block) = shown(&kept, exile);
        assert_eq!(
            texts,
            [
                "+4% damage with skill.spell",
                "+11% damage with elemental.fire",
                "+5.5% use_speed with skill.spell",
                "+13% damage with skill.spell",
                "+9.5% fire resistance"
            ],
            "dt {dt}"
        );
        assert_eq!(
            block.damage().collect::<Vec<_>>(),
            [("elemental.fire", [3.0, 7.0])],
            "dt {dt}: the base's"
        );
        let saved = capture_world(kept.world()).unwrap();
        let (mut loaded, exile) = level(dt);
        restore_world(loaded.world_mut(), &saved, &(Restored,)).unwrap();
        assert!(close(wand_reads(&loaded, exile), half), "dt {dt}: loaded");
        assert_eq!(shown(&loaded, exile), (texts, block), "dt {dt}: loaded");
        // Worn out, it gives nothing.
        assert!(set_item_condition(loaded.world_mut(), exile, &hand, 0.0));
        loaded.step(1);
        assert!(
            close(wand_reads(&loaded, exile), [10.0, 10.0, 1.0, 1.0]),
            "dt {dt}: bare"
        );
        // `honed`'s 4–7 cold at half, beside the base's fire.
        let honed = Item::new("ashwood_wand")
            .with_level(30)
            .with_affix(crate::kit::RolledAffix::new("honed", 2, [4.0, 7.0]))
            .with_condition(0.5);
        let made = built(loaded.world(), &honed).unwrap();
        assert_eq!(
            made.block().unwrap().damage().collect::<Vec<_>>(),
            [
                ("elemental.fire", [3.0, 7.0]),
                ("elemental.cold", [2.0, 3.5])
            ]
        );
    }
}

/// Sexton's step 8 (SX5): a brass arm keeps its donor, a name, a seed and
/// its traits: worn by the exile and through a save, then taken off, laid
/// on the ground and through another.
#[test]
fn a_brass_arm_keeps_its_donor_on_the_ground_and_through_a_save() {
    use crate::kit::{GroundItem, drop_item};
    use serde_json::{Value, json};
    use tungsten_core::save::{self, capture_world, restore_world};

    #[derive(Debug, Clone, Copy)]
    struct Restored;

    // The exile's own bag has no slot for an arm.
    let level = |dt: f32| {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let exile = spawn(&mut harness, "exile", [0.0, 0.0]);
        let bag = Inventory::new(4).with_slot("arm_left", "graft_arm");
        harness.world_mut().insert(exile, bag);
        save::name(harness.world_mut(), exile, None, "exile").unwrap();
        (harness, exile)
    };
    let donor = [
        ("donor".to_owned(), json!("Tobin Reed")),
        ("seed".to_owned(), json!(0x9e37_79b9_7f4a_7c15_u64)),
        ("traits".to_owned(), json!(["monster", "elemental.fire"])),
    ];
    let arm = donor.iter().fold(
        Item::new("brass_arm").with_level(12),
        |arm, (name, value)| arm.with_data(name, value.clone()),
    );
    let kept = |item: Option<&Item>| -> Vec<(String, Value)> {
        item.expect("the arm")
            .data_entries()
            .map(|(name, value)| (name.to_owned(), value.clone()))
            .collect()
    };
    let slot = || ItemPlace::worn("arm_left");
    for dt in DTS {
        let (mut first, exile) = level(dt);
        give_item(first.world_mut(), exile, arm.clone()).unwrap();
        move_item(first.world_mut(), exile, ItemPlace::Cell(0), slot()).unwrap();
        first.step(2);
        let saved = capture_world(first.world()).unwrap();

        let (mut second, exile) = level(dt);
        restore_world(second.world_mut(), &saved, &(Restored,)).unwrap();
        second.step(2);
        let bag = |harness: &Harness, exile: Entity| {
            harness.world().get::<Inventory>(exile).unwrap().clone()
        };
        assert_eq!(
            kept(bag(&second, exile).worn("arm_left")),
            donor,
            "dt {dt}: worn, after a load"
        );
        move_item(second.world_mut(), exile, slot(), ItemPlace::Cell(0)).unwrap();
        let lying = drop_item(second.world_mut(), exile, 0, 1).expect("the arm's `ground`");
        second.step(2);
        let on_the_ground = second.world().get::<GroundItem>(lying);
        assert_eq!(
            kept(on_the_ground.map(GroundItem::item)),
            donor,
            "dt {dt}: laid on the ground"
        );
        let saved = capture_world(second.world()).unwrap();

        let (mut third, exile) = level(dt);
        restore_world(third.world_mut(), &saved, &(Restored,)).unwrap();
        third.step(2);
        assert!(bag(&third, exile).is_empty(), "dt {dt}: out of the bag");
        let lying: Vec<Item> = third
            .world()
            .query::<(Entity, &GroundItem)>()
            .map(|(_, ground)| ground.item().clone())
            .collect();
        assert_eq!(lying.len(), 1, "dt {dt}: {lying:?}");
        assert_eq!(
            kept(lying.first()),
            donor,
            "dt {dt}: on the ground after a load"
        );
    }
}

#[test]
fn a_rare_wand_on_the_ground_is_labelled_and_picked_up() {
    use crate::kit::{GroundItem, HitShape, Hurtbox};
    use tungsten_core::physics::{Position, PrevPosition};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let world = harness.world_mut();
        world.insert_resource(crate::WindowSize {
            width: 800,
            height: 600,
        });
        world.insert_resource(tungsten_core::ScaleFactor::default());
        let exile = spawn(&mut harness, "exile", [0.0, 0.0]);
        let wand = spawn(&mut harness, "wand_drop", [120.0, 40.0]);
        harness.step(1);
        let labels: Vec<String> = harness
            .draw()
            .expect("a frame ran")
            .world_labels
            .iter()
            .map(|run| run.content.clone())
            .collect();
        assert_eq!(labels, ["Ember Coil"], "dt {dt}: labelled by its own name");
        assert!(
            harness.world().get::<GroundItem>(wand).is_some(),
            "dt {dt}: no collector near"
        );
        // The exile collects with a hurtbox, walked onto the wand.
        harness
            .world_mut()
            .insert(exile, Hurtbox::new(HitShape::circle(8.0)));
        let at = harness.world().get::<Position>(wand).unwrap().0;
        harness.world_mut().insert(exile, Position(at));
        harness.world_mut().insert(exile, PrevPosition(at));
        harness.step(2);
        let bag = harness.world().get::<Inventory>(exile).unwrap();
        let picked = bag.cell(0).expect("in the bag");
        assert_eq!(
            (picked.base(), picked.rarity(), picked.affixes().len()),
            ("ashwood_wand", "rare", 1),
            "dt {dt}: the rolled wand whole"
        );
        assert!(
            !harness.world().is_alive(wand),
            "dt {dt}: gone from the ground"
        );
    }
}

#[test]
fn the_vendor_buys_the_wand_back() {
    use crate::kit::{Counters, ShopRefusal, open_shop, sell};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let exile = spawn(&mut harness, "exile", [0.0, 0.0]);
        let vendor = spawn(&mut harness, "vendor", [32.0, 0.0]);
        harness.step(1);
        let world = harness.world_mut();
        give_item(world, exile, rare_wand()).unwrap();
        assert!(open_shop(world, "vendor", vendor, exile), "dt {dt}");
        assert_eq!(
            sell(world, 0, 1),
            Ok(10),
            "dt {dt}: floor(40 × 0.25) to the exile"
        );
        assert_eq!(
            world.get::<Counters>(exile).unwrap().get("coins"),
            10,
            "dt {dt}"
        );
        assert!(
            world.get::<Inventory>(exile).unwrap().cell(0).is_none(),
            "dt {dt}: sold"
        );
        assert_eq!(
            sell(world, 0, 1),
            Err(ShopRefusal::NotBought),
            "dt {dt}: nothing there"
        );
    }
}

// Redo 8.2's third plan, Step 1: Cinder Volley's count from its sheet.

/// The caster beside a still brute to its right, owning `cinder_volley` at
/// level 10 with `lines` placed on it.
fn volley_caster(dt: f32, lines: Vec<crate::kit::SkillLine>) -> (Recipe, Entity) {
    use tungsten_core::DataRef;

    use crate::kit::Abilities;

    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    let caster = spawn(&mut harness, "caster", [0.0, 0.0]);
    spawn(&mut harness, "brute", [300.0, 0.0]);
    harness.step(1);
    let abilities = harness.world_mut().get_mut::<Abilities>(caster).unwrap();
    abilities.add(DataRef::by_id("cinder_volley"));
    abilities.set_level("cinder_volley", 10);
    abilities.add_skill_lines("cinder_volley", "support:threefold", lines);
    (harness, caster)
}

/// Steps through a cast of `cinder_volley`'s wind-up: §4.2's `use_time`
/// 0.8 and `windup` 0.5 at use speed 1, 0.4 s before its embers leave
/// (redo 8.7).
fn through_the_wind_up(harness: &mut Harness, dt: f32) {
    harness.step(frames_for(0.4, dt));
}

#[test]
fn threefold_cinder_volley_flies_three_embers_from_the_sheet() {
    use crate::kit::{Delivery, Line, LinearMotion, SkillLine, Used, use_ability};

    use super::tagged;

    let threefold = || {
        vec![SkillLine::stat(
            Stats::PROJECTILE_COUNT,
            Line::new(Modifier::Add(2.0)),
        )]
    };
    for dt in DTS {
        let (mut harness, caster) = volley_caster(dt, threefold());
        assert_eq!(
            use_ability(harness.world_mut(), caster, "cinder_volley"),
            Used::Used
        );
        through_the_wind_up(&mut harness, dt);
        harness.step(1);
        let world = harness.world();
        let embers = tagged(&harness, "ember");
        let mut headings: Vec<f32> = embers
            .iter()
            .map(|&ember| {
                let velocity = world.get::<LinearMotion>(ember).unwrap().velocity();
                assert!((velocity.length() - 600.0).abs() < 1e-2, "dt {dt}");
                velocity.y.atan2(velocity.x).to_degrees()
            })
            .collect();
        headings.sort_by(f32::total_cmp);
        // One and threefold's two, across the volley's 20° at the brute.
        assert!(
            headings.len() == 3
                && headings
                    .iter()
                    .zip([-10.0, 0.0, 10.0])
                    .all(|(got, want)| (got - want).abs() < 1e-3),
            "dt {dt}: {headings:?}"
        );
        assert!(
            embers.iter().all(
                |&ember| world.get::<Delivery>(ember).and_then(Delivery::holder) == Some(caster)
            ),
            "dt {dt}: each carries the cast's snapshot"
        );
        // Without the line, the volley's one.
        let (mut harness, caster) = volley_caster(dt, Vec::new());
        use_ability(harness.world_mut(), caster, "cinder_volley");
        through_the_wind_up(&mut harness, dt);
        harness.step(1);
        assert_eq!(tagged(&harness, "ember").len(), 1, "dt {dt}");
    }
}

// Redo 8.2's third plan, Step 2: a `repeats` line casts Cinder Volley
// twice, and the second run's hit reads `delivery.repeated`.

#[test]
fn a_repeats_line_casts_the_volley_twice_the_second_repeated() {
    use crate::kit::{Delivery, Line, SkillLine, TagFilter, Used, use_ability};

    use super::{frames_for, point_of, tagged};

    // Repeats' +1; and a line only a repeated hit's state reaches, its
    // damage 50 times.
    let lines = || {
        vec![
            SkillLine::stat(Stats::REPEATS, Line::new(Modifier::Add(1.0))),
            SkillLine::stat(
                Stats::DAMAGE,
                Line::new(Modifier::Mul(50.0)).with(TagFilter::new().all(["delivery.repeated"])),
            ),
        ]
    };
    for dt in DTS {
        let (mut harness, caster) = volley_caster(dt, lines());
        assert_eq!(
            use_ability(harness.world_mut(), caster, "cinder_volley"),
            Used::Used
        );
        through_the_wind_up(&mut harness, dt);
        harness.step(1);
        assert_eq!(tagged(&harness, "ember").len(), 1, "dt {dt}: the use's run");
        // The repeat 0.1 s on, its snapshot marked.
        harness.step(frames_for(0.1, dt));
        let mut embers: Vec<(f32, bool)> = tagged(&harness, "ember")
            .iter()
            .map(|&ember| {
                let delivery = harness.world().get::<Delivery>(ember).unwrap();
                (
                    point_of(&harness, ember).x,
                    delivery.state().has("delivery.repeated"),
                )
            })
            .collect();
        embers.sort_by(|a, b| b.0.total_cmp(&a.0));
        let marked: Vec<bool> = embers.iter().map(|&(_, marked)| marked).collect();
        assert_eq!(marked, [false, true], "dt {dt}: the farther first");
        // Both strike the brute; the line reaches the repeated hit alone.
        let mut hits = Vec::new();
        for _ in 0..frames_for(1.0, dt) {
            harness.step(1);
            hits.extend(
                harness
                    .events::<Damaged>()
                    .filter(|hit| hit.source == Some(caster))
                    .map(|hit| hit.amount),
            );
        }
        assert!(
            hits.len() == 2 && hits[1] > 10.0 * hits[0],
            "dt {dt}: {hits:?}"
        );
    }
}

// Redo 8.2's third plan, Step 3: §16's check for 8.2, Cinder Volley's
// embers chaining through a pack, and a fork storm held to its family's
// bound.

/// The caster owning `cinder_volley` at level 10 with §9.1's three
/// supports as skill-local lines (threefold's, ricochet's and
/// rimecraft's), and the band's `chain` line on its stats when `band`;
/// before it a pack of twelve still brutes, four columns of three 50 px
/// apart, the nearest 240 px to its right. An explain ring keeps the
/// hits.
fn pack_caster(dt: f32, band: bool) -> (Recipe, Entity, Vec<Entity>) {
    use tungsten_core::DataRef;

    use crate::kit::{Abilities, KitExplain, Line, SkillLine, TagFilter};

    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    harness
        .world_mut()
        .insert_resource(KitExplain::with_capacity(64));
    let caster = spawn(&mut harness, "caster", [0.0, 0.0]);
    let mut pack = Vec::new();
    for x in [240.0, 290.0, 340.0, 390.0] {
        for y in [-50.0, 0.0, 50.0] {
            pack.push(spawn(&mut harness, "brute", [x, y]));
        }
    }
    harness.step(1);
    let world = harness.world_mut();
    if band {
        world.get_mut::<Stats>(caster).unwrap().add_line(
            Stats::CHAIN,
            "item:band",
            Line::new(Modifier::Add(1.0)).with(TagFilter::new().all(["skill.projectile"])),
        );
    }
    let stat = |stat: &str, modifier| SkillLine::stat(stat, Line::new(modifier));
    let abilities = world.get_mut::<Abilities>(caster).unwrap();
    abilities.add(DataRef::by_id("cinder_volley"));
    abilities.set_level("cinder_volley", 10);
    abilities.add_skill_lines(
        "cinder_volley",
        "support:threefold",
        vec![
            stat(Stats::PROJECTILE_COUNT, Modifier::Add(2.0)),
            stat(Stats::DAMAGE, Modifier::Mul(0.8)),
            stat(Stats::COST, Modifier::Mul(1.3)),
        ],
    );
    abilities.add_skill_lines(
        "cinder_volley",
        "support:ricochet",
        vec![
            stat(Stats::CHAIN, Modifier::Add(2.0)),
            SkillLine::stat(
                Stats::DAMAGE,
                Line::new(Modifier::Mul(0.85)).with(TagFilter::new().all(["delivery.chained"])),
            ),
            stat(Stats::COST, Modifier::Mul(1.2)),
        ],
    );
    abilities.add_skill_lines(
        "cinder_volley",
        "support:rimecraft",
        vec![
            SkillLine::convert("elemental.fire", "elemental.cold", 0.5),
            stat(Stats::COST, Modifier::Mul(1.1)),
        ],
    );
    (harness, caster, pack)
}

#[test]
fn the_cinder_volley_lands_nine_hits_on_a_pack_and_twelve_with_the_band() {
    use crate::kit::{ExplainRecord, KitExplain, LineOutcome, ReadAt, Struck, Used, use_ability};

    use super::frames_for;

    for dt in DTS {
        for (band, want) in [(false, 9), (true, 12)] {
            let (mut harness, caster, pack) = pack_caster(dt, band);
            assert_eq!(
                use_ability(harness.world_mut(), caster, "cinder_volley"),
                Used::Used
            );
            through_the_wind_up(&mut harness, dt);
            let mut struck = Vec::new();
            for _ in 0..frames_for(1.0, dt) {
                harness.step(1);
                struck.extend(
                    harness
                        .events::<Struck>()
                        .filter(|hit| pack.contains(&hit.target))
                        .map(|hit| (hit.entity, hit.target)),
                );
            }
            // Three embers, each striking once and again for each chain,
            // ricochet's two and the band's one: no brute twice.
            let mut targets: Vec<Entity> = struck.iter().map(|&(_, target)| target).collect();
            targets.sort_by_key(|target| target.id());
            targets.dedup();
            let mut embers: Vec<Entity> = struck.iter().map(|&(ember, _)| ember).collect();
            embers.sort_by_key(|ember| ember.id());
            embers.dedup();
            println!(
                "dt {dt}, band {band}: {} strikes on {} distinct brutes by {} embers",
                struck.len(),
                targets.len(),
                embers.len()
            );
            assert!(
                struck.len() == want && targets.len() == want && embers.len() == 3,
                "dt {dt}, band {band}: {struck:?}"
            );
            // Each strike's request: an ember's first unchained, ricochet's
            // `delivery.chained` line skipped; each later one chained, the
            // line taken at the hit.
            let records = harness.world().resource::<KitExplain>().records();
            let chained = |target: Entity| {
                let hit = records
                    .iter()
                    .find_map(|record| match record {
                        ExplainRecord::Hit(hit) if hit.target == target => Some(hit),
                        _ => None,
                    })
                    .expect("its hit's record");
                let lines: Vec<_> = hit
                    .parts
                    .iter()
                    .flat_map(|part| &part.lines)
                    .filter(|line| line.source == "support:ricochet" && line.stat == "damage")
                    .collect();
                assert!(!lines.is_empty() && lines.iter().all(|line| line.read == ReadAt::Hit));
                let taken = lines
                    .iter()
                    .all(|line| line.outcome == LineOutcome::Applied);
                let skipped = lines
                    .iter()
                    .all(|line| matches!(&line.outcome, LineOutcome::Skipped(_)));
                assert!(taken || skipped, "dt {dt}: {lines:?}");
                taken
            };
            for (i, &(ember, target)) in struck.iter().enumerate() {
                let again = struck[..i].iter().any(|&(earlier, _)| earlier == ember);
                assert_eq!(chained(target), again, "dt {dt}, band {band}: strike {i}");
            }
        }
    }
}

#[test]
fn a_fork_storm_stays_under_its_family_bound() {
    use tungsten_core::DataRef;

    use crate::kit::{
        Abilities, Ability, AbilityTarget, KitTrace, Payload, TagFilter, TraceKind, Used, Volley,
        use_ability,
    };

    use super::{frames_for, tagged};

    // 32 embers across 60°, each forking three times: 256 rounds unbound.
    let storm = || {
        Ability::new()
            .with_target(AbilityTarget::Nearest {
                filter: TagFilter::new().all(["team.enemy"]),
                range: Some(640.0),
            })
            .with_payload(Payload::Volley(Box::new(
                Volley::new("ember")
                    .with_speed(600.0)
                    .with_offset(8.0)
                    .with_count(32)
                    .with_arc(60.0)
                    .with_fork(3),
            )))
    };
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().insert_resource(KitTrace::new(1 << 14));
        let caster = spawn(&mut harness, "caster", [0.0, 0.0]);
        // A dense pack: seven columns of seven brutes, 36 px apart.
        for column in 0..7 {
            for row in 0..7 {
                let (x, y) = (150.0 + 36.0 * column as f32, -108.0 + 36.0 * row as f32);
                spawn(&mut harness, "brute", [x, y]);
            }
        }
        harness.step(1);
        harness
            .world_mut()
            .get_mut::<Abilities>(caster)
            .unwrap()
            .add(DataRef::inline(storm()));
        assert_eq!(use_ability(harness.world_mut(), caster, "#1"), Used::Used);
        // Long enough for the last child's 480 px at 600 px/s.
        let mut most = 0;
        for _ in 0..frames_for(1.6, dt) {
            harness.step(1);
            let alive = tagged(&harness, "ember").len();
            assert!(alive <= 64, "dt {dt}: {alive} alive");
            most = most.max(alive);
        }
        let skipped = harness
            .world()
            .resource::<KitTrace>()
            .iter()
            .filter(|entry| {
                matches!(
                    entry.kind,
                    TraceKind::Skipped {
                        event: "projectile",
                        action: "fork",
                        why: "its family is at its bound of 64 rounds"
                    }
                )
            })
            .count();
        println!("dt {dt}: at most {most} embers alive, {skipped} forks skipped");
        assert!(most > 32 && skipped > 0, "dt {dt}: {most}, {skipped}");
        assert!(tagged(&harness, "ember").is_empty(), "dt {dt}: spent");
    }
}

/// The angle from `from` to `to` about the origin, degrees, -180 to 180.
fn turn(from: Vec2, to: Vec2) -> f32 {
    let turned = to.y.atan2(to.x) - from.y.atan2(from.x);
    (turned + std::f32::consts::PI)
        .rem_euclid(std::f32::consts::TAU)
        .to_degrees()
        - 180.0
}

/// 8.14's first plan: the skirmisher's `skirmish` closes on the exile to
/// between `near` 96 and `far` 160 px, strafes about it there, and steps
/// out of a slam's mark, a `skill.melee` area laid on it.
#[test]
fn a_skirmisher_keeps_its_range_strafes_and_steps_out_of_a_slam_mark() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let exile = spawn(&mut harness, "exile", [400.0, 300.0]);
        let skirmisher = spawn(&mut harness, "skirmisher", [150.0, 300.0]);
        let centre = point_of(&harness, exile);
        let offset = |harness: &Harness| body_at(harness, skirmisher) - centre;
        harness.step(frames_for(3.0, dt));
        let before = offset(&harness);
        let range = 80.0..=176.0;
        assert!(
            range.contains(&before.length()),
            "dt {dt}: in range at {before}"
        );
        // Its side is drawn again every `switch`, so the turn is summed
        // frame by frame: a switch would cancel a net one.
        let (mut last, mut turned) = (before, 0.0);
        for _ in 0..frames_for(2.0, dt) {
            harness.step(1);
            let now = offset(&harness);
            turned += turn(last, now).abs();
            last = now;
        }
        assert!(range.contains(&last.length()), "dt {dt}: kept at {last}");
        assert!(turned > 30.0, "dt {dt}: strafes about it, {turned} degrees");
        let laid = body_at(&harness, skirmisher);
        spawn(&mut harness, "slam_mark", [laid.x, laid.y]);
        let out = (0..frames_for(1.5, dt)).any(|_| {
            harness.step(1);
            let gap = (body_at(&harness, skirmisher) - laid).abs();
            gap.x > 32.0 || gap.y > 32.0
        });
        assert!(
            out,
            "dt {dt}: out of the mark, at {}",
            body_at(&harness, skirmisher)
        );
    }
}

/// 8.14's first plan: twelve raveners rush the marked exile, whose ring
/// holds eight. The first eight in the World's order each take a slot and
/// close to its point 40 px out; the last four, finding none free, keep
/// their range about `wait`'s 120 px.
#[test]
fn twelve_raveners_take_eight_slots_and_four_wait_outside() {
    use crate::kit::{Slots, slot_of};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let exile = spawn(&mut harness, "marked_exile", [400.0, 400.0]);
        let raveners: Vec<Entity> = (0..12)
            .map(|i| {
                let angle = i as f32 * std::f32::consts::TAU / 12.0;
                let at = Vec2::new(400.0, 400.0) + Vec2::from_angle(angle) * 260.0;
                spawn(&mut harness, "ravener", at.to_array())
            })
            .collect();
        harness.step(frames_for(5.0, dt));
        let centre = body_at(&harness, exile);
        assert_eq!(
            harness.world().resource::<Slots>().about(exile),
            8,
            "dt {dt}"
        );
        for (i, &ravener) in raveners.iter().enumerate() {
            let at = body_at(&harness, ravener);
            if let Some(held) = slot_of(harness.world(), ravener) {
                assert!(i < 8, "dt {dt}: ravener {i} holds a slot");
                assert!(
                    at.distance(held.point()) < 4.0,
                    "dt {dt}: ravener {i} at {at}, its slot {}",
                    held.point()
                );
                let out = at.distance(centre);
                assert!(
                    (out - 40.0).abs() < 4.0,
                    "dt {dt}: ravener {i} {out} px out"
                );
            } else {
                assert!(i >= 8, "dt {dt}: ravener {i} holds none");
                let away = at.distance(centre);
                assert!(
                    (96.0..=144.0).contains(&away),
                    "dt {dt}: ravener {i} waits {away} px off"
                );
            }
        }
    }
}

/// 8.14's second plan (§2.6): six brawlers on a champion of two melee
/// tokens. The two far ones, first in the World's order, take the tokens
/// and the two nearer by more than its 48 px steal take them over; then two
/// strike at a time while the rest menace in a ring, each striking within
/// 20 s.
#[test]
fn two_brawlers_strike_and_the_rest_menace() {
    use crate::kit::{AbilityUsed, AttackTokens, Mind, Pattern};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let champion = spawn(&mut harness, "champion", [320.0, 240.0]);
        let spots = [
            [320.0, 40.0],
            [520.0, 240.0],
            [320.0, 330.0],
            [230.0, 240.0],
            [400.0, 300.0],
            [250.0, 170.0],
        ];
        let pack: Vec<Entity> = spots
            .iter()
            .map(|&at| spawn(&mut harness, "brawler", at))
            .collect();
        let holders = |harness: &Harness| -> Vec<Entity> {
            let tokens = harness.world().get::<AttackTokens>(champion).unwrap();
            tokens.held().map(|(attacker, _, _)| attacker).collect()
        };
        let entry = |harness: &Harness, brawler: Entity| -> String {
            let pattern = harness.world().get::<Pattern>(brawler).unwrap();
            pattern.entry().to_owned()
        };
        harness.step(1);
        let chosen = pack.iter().all(|&brawler| {
            harness.world().get::<Mind>(brawler).unwrap().behaviour() == Some("brawl")
        });
        assert!(chosen, "dt {dt}: each chooses the fight at once");
        assert_eq!(holders(&harness), vec![pack[2], pack[3]], "dt {dt}: stolen");
        for &far in &pack[..2] {
            assert_eq!(entry(&harness, far), "menace", "dt {dt}: robbed, it waits");
        }
        let mut struck = vec![false; pack.len()];
        let mut ring = false;
        let centre = body_at(&harness, champion);
        for _ in 0..frames_for(20.0, dt) {
            harness.step(1);
            assert!(holders(&harness).len() <= 2, "dt {dt}: two tokens");
            let closing = pack
                .iter()
                .filter(|&&brawler| entry(&harness, brawler) == "lunge")
                .count();
            assert!(closing <= 2, "dt {dt}: {closing} close at once");
            for used in harness.events::<AbilityUsed>() {
                if let Some(at) = pack.iter().position(|&brawler| brawler == used.entity) {
                    struck[at] = true;
                }
            }
            let menacing = pack
                .iter()
                .filter(|&&brawler| {
                    let away = body_at(&harness, brawler).distance(centre);
                    entry(&harness, brawler) == "menace" && (32.0..=80.0).contains(&away)
                })
                .count();
            ring |= menacing >= 4;
            if ring && struck.iter().all(|&struck| struck) {
                break;
            }
        }
        assert!(ring, "dt {dt}: the rest menace in a ring");
        assert_eq!(
            struck,
            vec![true; pack.len()],
            "dt {dt}: each strikes in 20 s"
        );
    }
}

/// 8.14's second plan, threat: the warden's mind reads `threat_level`, so
/// it turns on whichever of two champions dealt it more, and on a goader
/// once its strike's `ability_used` cue taunts.
#[test]
fn the_warden_turns_on_its_top_threat() {
    use crate::kit::{DamageRequest, Mind, ThreatTable, Used, use_ability};
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let warden = spawn(&mut harness, "warden", [320.0, 240.0]);
        let first = spawn(&mut harness, "champion", [200.0, 240.0]);
        let second = spawn(&mut harness, "champion", [440.0, 240.0]);
        let goader = spawn(&mut harness, "goader", [320.0, 300.0]);
        let object = |harness: &Harness| harness.world().get::<Mind>(warden).unwrap().object();
        let strike = |harness: &mut Harness, from: Entity, amount: f32| {
            assert!(
                DamageRequest::new(warden, amount)
                    .with_source(from)
                    .queue(harness.world_mut())
            );
        };
        strike(&mut harness, first, 10.0);
        strike(&mut harness, second, 25.0);
        harness.step(frames_for(1.5, dt));
        assert_eq!(
            object(&harness),
            Some(second),
            "dt {dt}: the second dealt more"
        );
        strike(&mut harness, first, 40.0);
        harness.step(frames_for(1.5, dt));
        assert_eq!(object(&harness), Some(first), "dt {dt}: the first now");
        assert_eq!(
            use_ability(harness.world_mut(), goader, "strike"),
            Used::Used
        );
        harness.step(1);
        let table = harness.world().get::<ThreatTable>(warden).unwrap();
        assert_eq!(
            table.top().map(|(top, _)| top),
            Some(goader),
            "dt {dt}: taunted on top"
        );
        harness.step(frames_for(1.5, dt));
        assert_eq!(
            object(&harness),
            Some(goader),
            "dt {dt}: it turns on the goader"
        );
    }
}

/// §2.7's recipe: the `warlord` storyteller paces packs by the player's kill
/// counter. Twelve world hours at no kills and at 40, a check each quarter
/// hour: a pack costs 4 points, a quarter of a point a check at no kills
/// and a point at 40, and `lull`, free, comes every three hours between.
/// Each pack's cue spawns a brute.
#[test]
fn a_warlord_paces_packs_by_kills() {
    use super::tagged;
    use crate::kit::Counters;
    use crate::kit::sim::{SimClock, SkipReason, Storyteller, start_storyteller};

    const QUARTER: u64 = 900_000;
    let run = |dt: f32, kills: i64| {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.step(1);
        harness
            .world_mut()
            .resource_mut::<Counters>()
            .set("kills", kills);
        assert!(start_storyteller(harness.world_mut(), "warlord", 9));
        let start = harness.world().resource::<Storyteller>().start();
        let until = start + 48 * QUARTER;
        while harness.world().resource::<SimClock>().now() < until {
            let done = crate::sim::skip(harness.world_mut(), until, &[]).unwrap();
            if done.reason == SkipReason::Story {
                harness.step(1);
            }
        }
        let world = harness.world();
        // Each event's firings, in quarter hours since the start.
        let fired = |id: &str| -> Vec<u64> {
            world
                .resource::<Storyteller>()
                .log()
                .filter(|firing| firing.event() == id)
                .map(|firing| (firing.at() - start) / QUARTER)
                .collect()
        };
        let counters = world.resource::<Counters>();
        let packs = counters.get("packs");
        assert_eq!(
            i64::try_from(tagged(&harness, "brute").len()).unwrap(),
            packs,
            "dt {dt}, kills {kills}: a brute a pack"
        );
        (fired("pack"), fired("lull"), [packs, counters.get("lulls")])
    };
    for dt in DTS {
        let calm = run(dt, 0);
        assert_eq!(
            calm,
            (vec![16, 32, 48], vec![1, 13, 25, 37], [3, 4]),
            "dt {dt}"
        );
        let bloody = run(dt, 40);
        assert_eq!(
            bloody,
            (
                (1..=12).map(|n| 4 * n).collect(),
                vec![1, 13, 25, 37],
                [12, 4]
            ),
            "dt {dt}"
        );
    }
}

/// Redo 8.7's primaries: the stalwart's 2 `max_health` per `vigour` is +40
/// at 20 vigour, its `Health`'s max from its first step; more vigour moves
/// both at once.
#[test]
fn a_stalwarts_vigour_gives_two_health_a_point() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let stalwart = spawn(&mut harness, "stalwart", [0.0, 0.0]);
        harness.step(1);
        let health_max = |harness: &Harness| {
            let world = harness.world();
            (
                world
                    .get::<Stats>(stalwart)
                    .unwrap()
                    .get(Stats::MAX_HEALTH)
                    .unwrap(),
                world.get::<crate::kit::Health>(stalwart).unwrap().max(),
            )
        };
        assert_eq!(health_max(&harness), (140.0, 140.0), "dt {dt}");
        harness
            .world_mut()
            .get_mut::<Stats>(stalwart)
            .unwrap()
            .add_modifier("vigour", "ring", Modifier::Add(5.0));
        harness.step(1);
        assert_eq!(health_max(&harness), (150.0, 150.0), "dt {dt}: 25 vigour");
    }
}

// Redo 8.7's first plan, Step 2: projectile speed and area from the sheet.

/// Fletcher's 15 % on the caster's projectile speed flies Cinder Volley's
/// embers at §9.1's 690 px/s, 600 × 1.15.
#[test]
fn a_fletcher_line_flies_the_embers_at_690() {
    use crate::kit::{Line, LinearMotion, Used, use_ability};

    use super::tagged;

    for dt in DTS {
        let (mut harness, caster) = volley_caster(dt, Vec::new());
        harness
            .world_mut()
            .get_mut::<Stats>(caster)
            .unwrap()
            .add_line(
                Stats::PROJECTILE_SPEED,
                "passive:fletcher",
                Line::new(Modifier::Pct(0.15)),
            );
        assert_eq!(
            use_ability(harness.world_mut(), caster, "cinder_volley"),
            Used::Used
        );
        through_the_wind_up(&mut harness, dt);
        harness.step(1);
        let [ember] = tagged(&harness, "ember")[..] else {
            panic!("dt {dt}: one ember");
        };
        let speed = harness
            .world()
            .get::<LinearMotion>(ember)
            .unwrap()
            .velocity()
            .length();
        assert!((speed - 690.0).abs() < 1e-2, "dt {dt}: {speed}");
    }
}

/// An area line of 44 % widens the frost nova's 40 px ring by √1.44 to
/// 48 px, so the brute 60 px off, its hurtbox's edge at 44, is struck only
/// with it in the ring's first 0.1 s.
#[test]
fn an_area_line_widens_the_frost_nova() {
    use tungsten_core::DataRef;

    use super::tagged;
    use crate::kit::{Abilities, Hitbox, Line, Used, use_ability};

    for dt in DTS {
        for (wide, radius) in [(false, 40.0), (true, 48.0)] {
            let mut harness = recipe(GENRE, KitPlugins::set(), dt);
            let caster = spawn(&mut harness, "caster", [0.0, 0.0]);
            let brute = spawn(&mut harness, "brute", [60.0, 0.0]);
            harness.step(1);
            let world = harness.world_mut();
            world
                .get_mut::<Abilities>(caster)
                .unwrap()
                .add(DataRef::by_id("frost_nova"));
            if wide {
                world.get_mut::<Stats>(caster).unwrap().add_line(
                    Stats::AREA,
                    "passive:reach",
                    Line::new(Modifier::Pct(0.44)),
                );
            }
            assert_eq!(
                use_ability(world, caster, "frost_nova"),
                Used::Used,
                "dt {dt}"
            );
            let mut hits = 0;
            for frame in 0..frames_for(0.1, dt) {
                harness.step(1);
                if frame == 0 {
                    let [nova] = tagged(&harness, "nova")[..] else {
                        panic!("dt {dt}: one nova");
                    };
                    let hitbox = harness.world().get::<Hitbox>(nova).unwrap();
                    let got = hitbox.shape().shape().half_extents().x;
                    assert!((got - radius).abs() < 1e-3, "dt {dt}: radius {got}");
                }
                hits += harness
                    .events::<Damaged>()
                    .filter(|hit| hit.entity == brute)
                    .count();
            }
            assert_eq!(hits > 0, wide, "dt {dt}: wide {wide}, {hits} hits");
        }
    }
}

// Redo 8.7's first plan, Step 4: §9.1's supports as data, linked by the
// entry.

/// The magus: the caster, owning `cinder_volley` at level 10 linked to
/// §9.1's three supports from its entry's data form, an explain ring
/// kept; before it the pack of twelve still brutes `pack_caster` stands.
fn linked_magus(dt: f32) -> (Recipe, Entity, Vec<Entity>) {
    use crate::kit::KitExplain;

    use super::with_abilities;

    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    harness
        .world_mut()
        .insert_resource(KitExplain::with_capacity(64));
    with_abilities(
        &mut harness,
        "caster",
        "linked_caster",
        serde_json::json!([{
            "id": "cinder_volley",
            "level": 10,
            "supports": ["threefold", "ricochet", "rimecraft"]
        }]),
    );
    let magus = spawn(&mut harness, "linked_caster", [0.0, 0.0]);
    let mut pack = Vec::new();
    for x in [240.0, 290.0, 340.0, 390.0] {
        for y in [-50.0, 0.0, 50.0] {
            pack.push(spawn(&mut harness, "brute", [x, y]));
        }
    }
    harness.step(1);
    (harness, magus, pack)
}

#[test]
fn threefold_ricochet_and_rimecraft_link_to_cinder_volley_from_data() {
    use crate::kit::{Abilities, KitExplain, Struck, SupportRecord, Used, use_ability};

    use super::{frames_for, tagged};

    for dt in DTS {
        let (mut harness, magus, pack) = linked_magus(dt);
        assert_eq!(
            harness
                .world()
                .get::<Abilities>(magus)
                .unwrap()
                .links("cinder_volley")
                .collect::<Vec<_>>(),
            ["threefold", "ricochet", "rimecraft"]
        );
        assert_eq!(
            use_ability(harness.world_mut(), magus, "cinder_volley"),
            Used::Used
        );
        let sheet = harness
            .world()
            .resource::<KitExplain>()
            .last_sheet()
            .unwrap();
        assert!(
            sheet
                .supports
                .iter()
                .all(|support: &SupportRecord| support.applied)
                && sheet.supports.len() == 3,
            "dt {dt}: {:?}",
            sheet.supports
        );
        // 12 × 1.3 × 1.2 × 1.1, as the stand-ins read it.
        let cost = sheet.stats.iter().find(|stat| stat.stat == "cost").unwrap();
        assert!(
            (cost.value - 20.592).abs() < 0.005,
            "dt {dt}: {}",
            cost.value
        );
        let mana = harness
            .world()
            .get::<Stats>(magus)
            .unwrap()
            .base("mana")
            .unwrap();
        assert!((mana - (100.0 - 20.592)).abs() < 0.005, "dt {dt}: {mana}");
        // Rimecraft's half of the fire as cold.
        let kinds: Vec<&str> = sheet.parts.iter().map(|part| part.kind.as_str()).collect();
        assert_eq!(kinds, ["elemental.fire", "elemental.cold"], "dt {dt}");
        through_the_wind_up(&mut harness, dt);
        harness.step(1);
        assert_eq!(tagged(&harness, "ember").len(), 3, "dt {dt}: three embers");
        let mut struck = Vec::new();
        for _ in 0..frames_for(1.0, dt) {
            harness.step(1);
            struck.extend(
                harness
                    .events::<Struck>()
                    .filter(|hit| pack.contains(&hit.target))
                    .map(|hit| hit.target),
            );
        }
        // Each ember strikes once and again for each of ricochet's two
        // chains: nine brutes, none twice.
        let mut targets = struck.clone();
        targets.sort_by_key(|target| target.id());
        targets.dedup();
        assert_eq!((struck.len(), targets.len()), (9, 9), "dt {dt}");
    }
}

#[test]
fn threefold_is_inert_on_strike() {
    use crate::kit::{Ability, InertReason, KitExplain, Skill, SupportRecord, Used, use_ability};
    use tungsten_core::DataRegistry;

    use super::with_abilities;

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let world = harness.world_mut();
        world.insert_resource(KitExplain::with_capacity(8));
        // The fixture's strike is no skill, and a use of no skill reads no
        // sheet: the recipe makes it one, its melee tags as they are.
        let data = world.resource_mut::<DataRegistry>();
        let strike = data.get::<Ability>("strike").unwrap().clone();
        data.insert("strike", strike.with_skill(Skill::new()));
        with_abilities(
            &mut harness,
            "caster",
            "striker",
            serde_json::json!([{ "id": "strike", "supports": ["threefold"] }]),
        );
        let striker = spawn(&mut harness, "striker", [0.0, 0.0]);
        harness.step(1);
        assert_eq!(
            use_ability(harness.world_mut(), striker, "strike"),
            Used::Used,
            "dt {dt}"
        );
        let explain = harness.world().resource::<KitExplain>();
        let sheet = explain.last_sheet().unwrap();
        let [support] = sheet.supports.as_slice() else {
            panic!("dt {dt}: {:?}", sheet.supports);
        };
        let SupportRecord {
            id,
            applied,
            reason,
            ..
        } = support;
        assert_eq!(
            (id.as_str(), *applied, reason),
            (
                "threefold",
                false,
                &Some(InertReason::Filter(vec!["skill.projectile".to_owned()]))
            ),
            "dt {dt}"
        );
        assert!(
            sheet
                .to_string()
                .contains("support threefold inert: filter, skill.projectile"),
            "dt {dt}: {sheet}"
        );
    }
}

// Redo 8.7's first plan, Step 5: §9.1's build from data, its passives on
// the arcana tree.

/// The magus at the origin with its ring's 10 fire penetration as a holder
/// line, a stand-in until the second plan rolls the ring; the chilled brute
/// 200 px east; and behind it a row of three for the chains, 60 px apart,
/// off the side embers' paths and within an ember's 480 px, the last one
/// only a third chain would reach.
fn magus(dt: f32) -> (Recipe, Entity, Entity, Vec<Entity>) {
    use crate::kit::{Abilities, KitExplain, SkillLine};

    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    harness
        .world_mut()
        .insert_resource(KitExplain::with_capacity(64));
    let magus = spawn(&mut harness, "magus", [0.0, 0.0]);
    let brute = spawn(&mut harness, "brute", [200.0, 0.0]);
    let others = [[260.0, 0.0], [320.0, 0.0], [380.0, 0.0]]
        .map(|at| spawn(&mut harness, "brute", at))
        .to_vec();
    harness.step(1);
    harness
        .world_mut()
        .get_mut::<Abilities>(magus)
        .unwrap()
        .add_lines("item:ring", [SkillLine::pen("elemental.fire", 0.1)]);
    (harness, magus, brute, others)
}

/// §9.1 from data: the magus's prefab links the three supports and
/// allocates the eight nodes, and its Cinder Volley reads nine ones' sheet
/// and hits the chilled brute for 32.07, or 60.94 on a crit.
#[test]
fn the_magus_reads_nine_ones_sheet_and_hits_32_07_from_data() {
    use crate::kit::build::{Passives, unspent};
    use crate::kit::{Abilities, KitExplain, LinearMotion, Struck, Used, use_ability};

    use super::tagged;

    // 0.8 s at 1.11 use speed, half of it the wind-up.
    let (windup, use_time) = (0.4 / 1.11, 0.8 / 1.11);
    for dt in DTS {
        for (seed, crit, want) in [(PLAIN, false, 32.07), (CRIT, true, 60.94)] {
            let (mut harness, magus, brute, others) = magus(dt);
            let world = harness.world();
            assert_eq!(
                world.get::<Passives>(magus).unwrap().allocated().len(),
                9,
                "dt {dt}: root and the eight"
            );
            assert_eq!(unspent(world, magus), None, "dt {dt}: no points counter");
            let spell = [crate::kit::TagSet::Name("skill.spell")];
            let speed = world
                .get::<Stats>(magus)
                .unwrap()
                .read("use_speed", &Read::new(&spell))
                .unwrap();
            assert!((speed - 1.11).abs() < 1e-3, "dt {dt}: use speed {speed}");
            harness.world_mut().insert_resource(KitRng::seeded(seed));
            assert_eq!(
                use_ability(harness.world_mut(), magus, "cinder_volley"),
                Used::Used
            );
            // Crit 0.06 × 1.5 and 1.5 + 0.4; cost 12 × 1.3 × 1.2 × 1.1.
            let sheet = harness
                .world()
                .resource::<KitExplain>()
                .last_sheet()
                .unwrap()
                .clone();
            assert!(sheet.supports.iter().all(|support| support.applied));
            for (stat, value) in [
                ("crit_chance", 0.09),
                ("crit_multiplier", 1.9),
                ("cost", 20.592),
            ] {
                let got = sheet.stats.iter().find(|s| s.stat == stat).unwrap().value;
                assert!((got - value).abs() < 1e-3, "dt {dt}: {stat} {got}");
            }
            let (mut left, mut free) = (None, None);
            let (mut hits, mut parts, mut struck) = (Vec::new(), Vec::new(), Vec::new());
            for frame in 1..=frames_for(1.5, dt) {
                harness.step(1);
                let at = frame as f32 * dt;
                let embers = tagged(&harness, "ember");
                if left.is_none() && !embers.is_empty() {
                    left = Some(at);
                    // Three embers at 600 × 1.15.
                    assert_eq!(embers.len(), 3, "dt {dt}: three embers");
                    for ember in embers {
                        let motion = harness.world().get::<LinearMotion>(ember).unwrap();
                        let speed = motion.velocity().length();
                        assert!((speed - 690.0).abs() < 1e-2, "dt {dt}: {speed}");
                    }
                }
                let busy = harness.world().get::<Abilities>(magus).unwrap().busy();
                if free.is_none() && !busy {
                    free = Some(at);
                }
                hits.extend(
                    harness
                        .events::<Damaged>()
                        .filter(|hit| hit.entity == brute)
                        .copied(),
                );
                parts.extend(
                    harness
                        .events::<DamagedPart>()
                        .filter(|part| part.entity == brute)
                        .map(|part| part.amount),
                );
                struck.extend(
                    harness
                        .events::<Struck>()
                        .filter(|hit| hit.target == brute || others.contains(&hit.target))
                        .map(|hit| hit.target),
                );
            }
            // The embers leave and the magus frees within a step of the
            // sheet's 0.360 and 0.721.
            for (name, got, sheet) in [("wind-up", left, windup), ("use time", free, use_time)] {
                let got = got.unwrap_or_else(|| panic!("dt {dt}: no {name}"));
                assert!(
                    (-1e-4..dt + 1e-4).contains(&(got - sheet)),
                    "dt {dt}: {name} {got} for {sheet}"
                );
            }
            // Ricochet's two chains: the middle ember strikes the brute and
            // two more, and no third.
            let mut targets = struck.clone();
            targets.sort_by_key(|target| target.id());
            targets.dedup();
            assert_eq!((struck.len(), targets.len()), (3, 3), "dt {dt}");
            assert!(struck[0] == brute, "dt {dt}: the brute first");
            let [hit] = hits[..] else {
                panic!("dt {dt}, seed {seed}: {hits:?}");
            };
            assert!(
                (hit.amount - want).abs() < 0.005 && hit.crit == crit,
                "dt {dt}, seed {seed}: {} (crit {})",
                hit.amount,
                hit.crit
            );
            let scale = if crit { 1.9 } else { 1.0 };
            parts.sort_by(f32::total_cmp);
            assert!(
                parts.len() == 2
                    && (parts[0] - 14.8456 * scale).abs() < 0.01
                    && (parts[1] - 17.226 * scale).abs() < 0.01,
                "dt {dt}, seed {seed}: {parts:?}"
            );
        }
    }
}

// Redo 8.7's first plan, Step 6: `explain stat` on the magus and the
// striker.

/// §9.1's 690 px/s, explained: Cinder Volley's 600 base and
/// `passive:fletcher`'s 15 %, read in the skill's context.
#[test]
fn explain_shows_fletcher_behind_the_magus_690() {
    use crate::kit::build::explain_stat;
    use crate::kit::{LineOutcome, ReadAt};

    for dt in DTS {
        let (harness, magus, ..) = magus(dt);
        let why = explain_stat(
            harness.world(),
            magus,
            "projectile_speed",
            Some("cinder_volley"),
            None,
        )
        .unwrap();
        assert!((why.stat.value - 690.0).abs() < 1e-3, "dt {dt}: {why}");
        assert_eq!(why.stat.base, 600.0);
        let [fletcher] = why.stat.lines.as_slice() else {
            panic!("dt {dt}: {why}");
        };
        assert_eq!(
            (fletcher.source.as_str(), fletcher.read, &fletcher.outcome),
            ("passive:fletcher", ReadAt::Use, &LineOutcome::Applied)
        );
        let listing = why.to_string();
        for line in [
            format!(
                "explain projectile_speed of {magus} with cinder_volley in skill.fire, skill.projectile, skill.spell"
            ),
            "  support threefold applied".to_owned(),
            "  projectile_speed 690.00 in [0, inf]: 600.00 × 1.15 × 1.00".to_owned(),
            "    pct  +0.15 passive:fletcher     with skill.projectile         use".to_owned(),
        ] {
            assert!(
                listing.lines().any(|got| got == line),
                "dt {dt}: {line}\n{listing}"
            );
        }
    }
}

/// Threefold linked to a melee strike, explained: inert, its filter's
/// missing `skill.projectile` named.
#[test]
fn explain_shows_threefold_inert_on_strike() {
    use tungsten_core::DataRegistry;

    use super::with_abilities;
    use crate::kit::build::explain_stat;
    use crate::kit::{Ability, InertReason, Skill};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        // The fixture's strike is no skill: the recipe makes it one, as
        // `threefold_is_inert_on_strike` does.
        let data = harness.world_mut().resource_mut::<DataRegistry>();
        let strike = data.get::<Ability>("strike").unwrap().clone();
        data.insert("strike", strike.with_skill(Skill::new()));
        with_abilities(
            &mut harness,
            "caster",
            "striker",
            serde_json::json!([{ "id": "strike", "supports": ["threefold"] }]),
        );
        let striker = spawn(&mut harness, "striker", [0.0, 0.0]);
        harness.step(1);
        let why = explain_stat(harness.world(), striker, "damage", Some("strike"), None).unwrap();
        let [support] = why.supports.as_slice() else {
            panic!("dt {dt}: {why}");
        };
        assert_eq!(
            (support.id.as_str(), support.applied, &support.reason),
            (
                "threefold",
                false,
                &Some(InertReason::Filter(vec!["skill.projectile".to_owned()]))
            ),
            "dt {dt}"
        );
        let listing = why.to_string();
        assert!(
            listing
                .lines()
                .any(|line| line == "  support threefold inert: filter, skill.projectile"),
            "dt {dt}: {listing}"
        );
        assert!(
            !listing.contains("support:threefold"),
            "dt {dt}: no line of it: {listing}"
        );
    }
}

// Redo 8.7's second plan, Step 5: a monster's level.

/// The fen brute at its fixed level 38 reads `monster_life`'s 410 as its
/// `max_health` base, its `Health` full at the stat from its first step,
/// and never climbs; a copy at level 12 reads 150.
#[test]
fn a_fen_brutes_life_follows_its_level() {
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        {
            let prefabs = harness
                .world_mut()
                .resource_mut::<tungsten_core::PrefabRegistry>();
            let mut whelp = prefabs.get("fen_brute").cloned().unwrap();
            whelp
                .components
                .insert("level".to_owned(), serde_json::json!({ "level": 12 }));
            prefabs.insert("fen_whelp".to_owned(), whelp);
        }
        let brute = spawn(&mut harness, "fen_brute", [0.0, 0.0]);
        let whelp = spawn(&mut harness, "fen_whelp", [64.0, 0.0]);
        harness.step(frames_for(1.0, dt));
        let read = |entity: Entity| {
            let world = harness.world();
            let stats = world.get::<Stats>(entity).unwrap();
            let health = world.get::<crate::kit::Health>(entity).unwrap();
            let value = stats.get(Stats::MAX_HEALTH).unwrap();
            assert_eq!(
                (health.current(), health.max()),
                (value, value),
                "dt {dt}: full at the stat"
            );
            (
                world.get::<crate::kit::Level>(entity).unwrap().level(),
                stats.base(Stats::MAX_HEALTH).unwrap(),
                stats.get(Stats::CRIT_MULTIPLIER).unwrap(),
            )
        };
        let (brute_read, whelp_read) = (read(brute), read(whelp));
        println!("dt {dt}: brute {brute_read:?}; whelp {whelp_read:?}");
        assert_eq!(brute_read, (38, 410.0, 1.5), "dt {dt}");
        assert_eq!(whelp_read, (12, 150.0, 1.5), "dt {dt}");
        assert!(
            harness.world().get::<Tags>(brute).unwrap().has("monster"),
            "dt {dt}"
        );
    }
}

// Redo 8.7's second plan, Step 6: §9.3 from data.

/// §9.3's hard difficulty: an enemy's `max_health` and `damage` × 1.5.
fn hard() -> crate::kit::WorldSource {
    use crate::kit::{Line, TagFilter, WorldSource};

    WorldSource::new(TagFilter::new().all(["team.enemy"]))
        .with_line(Stats::MAX_HEALTH, Line::new(Modifier::Mul(1.5)))
        .with_line(Stats::DAMAGE, Line::new(Modifier::Mul(1.5)))
}

/// The rare fen brute under hard difficulty and the fenwalker in its
/// maul's reach, after their first step.
fn fen_brute(dt: f32) -> (Recipe, Entity, Entity) {
    use crate::kit::WorldSources;

    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    WorldSources::set(harness.world_mut(), "difficulty", hard());
    let brute = spawn(&mut harness, "fen_brute", [0.0, 0.0]);
    let walker = spawn(&mut harness, "fenwalker", [40.0, 0.0]);
    harness.step(1);
    (harness, brute, walker)
}

/// §9.3 from data: the fen brute's whole rare form, `frenzied` at 30 and
/// `frost_laced` at 25, reads `monster_life`'s 410 at its level 38 × 2.5 ×
/// 1.5 = 1,537.5, its health full at it; its maul, at level 38 and 1.3 use
/// speed, takes 1.2 / 1.3 = 0.923 s, its physical part beside the cold
/// that `frost_laced` adds.
#[test]
fn the_fen_brute_reads_nine_threes_life_and_maul() {
    use crate::kit::build::MonsterRarity;
    use crate::kit::{Abilities, Health, KitExplain, Used, use_ability};

    let use_time = 1.2 / 1.3;
    for dt in DTS {
        let (mut harness, brute, _) = fen_brute(dt);
        let world = harness.world();
        let rarity = world.get::<MonsterRarity>(brute).unwrap();
        let affixes: Vec<(&str, u32, f32)> = rarity
            .affixes()
            .iter()
            .map(|affix| (affix.id(), affix.tier(), affix.values()[0]))
            .collect();
        assert_eq!(rarity.rarity(), Some("rare"), "dt {dt}");
        assert_eq!(
            affixes,
            [("frenzied", 1, 30.0), ("frost_laced", 1, 25.0)],
            "dt {dt}"
        );
        assert!(world.get::<Tags>(brute).unwrap().has("rarity.rare"));
        let life = world
            .get::<Stats>(brute)
            .unwrap()
            .get(Stats::MAX_HEALTH)
            .unwrap();
        let health = world.get::<Health>(brute).unwrap();
        let read = (life, health.current(), health.max());
        println!("dt {dt}: fen brute life {read:?}");
        assert_eq!(read, (1537.5, 1537.5, 1537.5), "dt {dt}");
        harness.world_mut().insert_resource(KitExplain::new());
        assert_eq!(use_ability(harness.world_mut(), brute, "maul"), Used::Used);
        let sheet = harness
            .world()
            .resource::<KitExplain>()
            .last_sheet()
            .unwrap()
            .clone();
        assert_eq!((sheet.ability.as_str(), sheet.level), ("maul", 38.0));
        for (stat, value) in [
            ("use_speed", 1.3),
            ("crit_chance", 0.05),
            ("crit_multiplier", 1.5),
        ] {
            let got = sheet.stats.iter().find(|s| s.stat == stat).unwrap().value;
            assert!((got - value).abs() < 1e-5, "dt {dt}: {stat} {got}");
        }
        let parts: Vec<(&str, Vec<&str>, [f32; 2])> = sheet
            .parts
            .iter()
            .map(|part| {
                let history = part.history.iter().map(String::as_str).collect();
                (part.kind.as_str(), history, part.range)
            })
            .collect();
        println!("dt {dt}: maul parts {parts:?}");
        assert_eq!(
            parts,
            [
                ("physical", vec![], [30.0, 40.0]),
                ("elemental.cold", vec!["physical"], [7.5, 10.0])
            ],
            "dt {dt}: monster_hit's 35 at 38 keeps the range; a quarter of it cold"
        );
        let mut free = None;
        for frame in 1..=frames_for(1.5, dt) {
            harness.step(1);
            let busy = harness.world().get::<Abilities>(brute).unwrap().busy();
            if free.is_none() && !busy {
                free = Some(frame as f32 * dt);
            }
        }
        let free = free.unwrap_or_else(|| panic!("dt {dt}: the maul never ends"));
        println!("dt {dt}: the maul frees at {free} for {use_time}");
        assert!(
            (-1e-4..dt + 1e-4).contains(&(free - use_time)),
            "dt {dt}: use time {free} for {use_time}"
        );
    }
}

/// §9.3 from data: the fen brute's maul hits the fenwalker for 50.20 at a
/// range draw of 0.5, 75.30 on a crit: 35 of physical × 1.5 × 0.9 = 47.25
/// and `frost_laced`'s 8.75 of cold × 1.5 at the fenwalker's cold floor of
/// 0.25 × 0.9 = 2.953125, a crit's 1.5 on both.
#[test]
fn the_fen_brute_mauls_for_50_20_from_data() {
    use crate::kit::{Used, use_ability};

    for dt in DTS {
        for (seed, crit, want) in [(PLAIN, false, 50.203_125), (CRIT, true, 75.304_69)] {
            let (mut harness, brute, walker) = fen_brute(dt);
            harness.world_mut().insert_resource(KitRng::seeded(seed));
            assert_eq!(use_ability(harness.world_mut(), brute, "maul"), Used::Used);
            let (mut hits, mut parts) = (Vec::new(), Vec::new());
            for _ in 0..frames_for(0.5, dt) {
                harness.step(1);
                hits.extend(
                    harness
                        .events::<Damaged>()
                        .filter(|hit| hit.entity == walker)
                        .copied(),
                );
                parts.extend(
                    harness
                        .events::<DamagedPart>()
                        .filter(|part| part.entity == walker)
                        .map(|part| part.amount),
                );
            }
            let [hit] = hits[..] else {
                panic!("dt {dt}, seed {seed}: {hits:?}");
            };
            println!(
                "dt {dt}, seed {seed}: {} (crit {}), parts {parts:?}",
                hit.amount, hit.crit
            );
            assert!(
                (hit.amount - want).abs() < 0.005 && hit.crit == crit,
                "dt {dt}, seed {seed}: {} (crit {})",
                hit.amount,
                hit.crit
            );
            let scale = if crit { 1.5 } else { 1.0 };
            parts.sort_by(f32::total_cmp);
            assert!(
                parts.len() == 2
                    && (parts[0] - 2.953_125 * scale).abs() < 0.005
                    && (parts[1] - 47.25 * scale).abs() < 0.005,
                "dt {dt}, seed {seed}: {parts:?}"
            );
        }
    }
}

// Redo 8.7's second plan, Step 7: the main-hand attack.

/// A strike as the lasher's last sheet records it: its parts' types and
/// ranges, each part's origins' sources, its crit chance, whether the
/// lasher's `item.wand` damage line applied, and the seconds until its user
/// is free again.
type Strike = (Vec<(String, [f32; 2])>, Vec<Option<String>>, f32, bool, f32);

/// Uses the lasher's lash and reads it, stepping until 1.5 s have passed.
fn strike(harness: &mut Harness, lasher: Entity, dt: f32) -> Strike {
    use crate::kit::{Abilities, KitExplain, LineOutcome, Used, use_ability};

    assert_eq!(
        use_ability(harness.world_mut(), lasher, "lash"),
        Used::Used,
        "dt {dt}"
    );
    let sheet = harness
        .world()
        .resource::<KitExplain>()
        .last_sheet()
        .unwrap();
    assert_eq!(sheet.ability, "lash", "dt {dt}");
    let parts = sheet
        .parts
        .iter()
        .map(|part| (part.kind.clone(), part.range))
        .collect();
    let origins = sheet
        .parts
        .iter()
        .flat_map(|part| part.origins.iter().map(|origin| origin.added.clone()))
        .collect();
    let crit = sheet
        .stats
        .iter()
        .find(|stat| stat.stat == "crit_chance")
        .unwrap()
        .value;
    let applied = sheet.parts[0]
        .lines
        .iter()
        .find(|line| line.modifier == Modifier::Pct(0.1))
        .unwrap_or_else(|| panic!("dt {dt}: the item.wand line is on the part's record"))
        .outcome
        == LineOutcome::Applied;
    let mut free = None;
    for frame in 1..=frames_for(1.5, dt) {
        harness.step(1);
        let busy = harness.world().get::<Abilities>(lasher).unwrap().busy();
        if free.is_none() && !busy {
            free = Some(frame as f32 * dt);
        }
    }
    let free = free.unwrap_or_else(|| panic!("dt {dt}: the lash never ends"));
    (parts, origins, crit, applied, free)
}

/// §4.2's main-hand attack from data: the lasher's lash, a share of 1.2,
/// takes the worn ashwood wand's fire 3–7 × 1.2 beside its own 1–2, one
/// part of 4.6–10.4 whose record names the wand's source, the wand's 0.8 s
/// use time and 0.07 crit chance, and its `item.wand` damage line applies;
/// with the wand back in the bag, its own fire 1–2, 1 s and 0.05, and the
/// line skipped.
#[test]
fn the_lasher_strikes_with_the_wand() {
    use crate::kit::KitExplain;

    let near = |range: [f32; 2], want: [f32; 2]| {
        (range[0] - want[0]).abs() < 1e-3 && (range[1] - want[1]).abs() < 1e-3
    };
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let lasher = spawn(&mut harness, "lasher", [0.0, 0.0]);
        harness.step(1);
        harness.world_mut().insert_resource(KitExplain::new());
        move_item(
            harness.world_mut(),
            lasher,
            ItemPlace::Cell(0),
            ItemPlace::worn("main_hand"),
        )
        .unwrap();
        let uid = harness
            .world()
            .get::<Inventory>(lasher)
            .unwrap()
            .worn("main_hand")
            .unwrap()
            .uid();
        let (parts, origins, crit, applied, free) = strike(&mut harness, lasher, dt);
        println!(
            "dt {dt}: with the wand {parts:?}, {origins:?}, crit {crit}, line {applied}, free at {free}"
        );
        assert_eq!(parts.len(), 1, "dt {dt}: one fire part");
        assert_eq!(parts[0].0, "elemental.fire", "dt {dt}");
        assert!(near(parts[0].1, [4.6, 10.4]), "dt {dt}: {parts:?}");
        assert_eq!(
            origins,
            [None, Some(format!("item:{uid}"))],
            "dt {dt}: lash's own, then the wand's"
        );
        assert!((crit - 0.07).abs() < 1e-3, "dt {dt}: {crit}");
        assert!(applied, "dt {dt}: the item.wand line applies");
        assert!(
            (-1e-4..dt + 1e-4).contains(&(free - 0.8)),
            "dt {dt}: the wand's use time, free at {free}"
        );
        move_item(
            harness.world_mut(),
            lasher,
            ItemPlace::worn("main_hand"),
            ItemPlace::Cell(0),
        )
        .unwrap();
        let (parts, origins, crit, applied, free) = strike(&mut harness, lasher, dt);
        println!("dt {dt}: without {parts:?}, crit {crit}, line {applied}, free at {free}");
        assert_eq!(parts.len(), 1, "dt {dt}");
        assert!(near(parts[0].1, [1.0, 2.0]), "dt {dt}: {parts:?}");
        assert_eq!(origins, [None], "dt {dt}");
        assert!((crit - 0.05).abs() < 1e-3, "dt {dt}: {crit}");
        assert!(!applied, "dt {dt}: the item.wand line is skipped");
        assert!(
            (-1e-4..dt + 1e-4).contains(&(free - 1.0)),
            "dt {dt}: lash's own use time, free at {free}"
        );
    }
}

/// Redo 8.7's second plan, Step 8 (§2.10): `explain item` on a rolled rare
/// wand in the magus's bag, the stream's first to carry `keen`, the local
/// line: each affix with its kind, group, tier, the tier's level and range
/// around its value, the block before and after `keen` and the lines a
/// wearer gains, under `item:<uid>`, `keen`'s not among them. On the worn
/// Cinderwake Band: its unique's range around its value, its three lines
/// and `handler burning_wake on chain`.
#[test]
fn explain_item_shows_a_rolled_wand_and_the_band() {
    use crate::kit::build::{ItemFound, explain_item};

    let mut harness = recipe(GENRE, KitPlugins::set(), DTS[0]);
    let magus = spawn(&mut harness, "magus", [0.0, 0.0]);
    let world = harness.world_mut();
    world.insert(magus, Inventory::new(4).with_slot("ring", "ring"));
    let band = ItemRoll::new(51)
        .with_base("iron_band")
        .with_rarity("unique");
    let band = roll_item(world, &band).unwrap();
    give_item(world, magus, band).unwrap();
    move_item(world, magus, ItemPlace::Cell(0), ItemPlace::worn("ring")).unwrap();
    let roll = ItemRoll::new(42)
        .with_base("ashwood_wand")
        .with_rarity("rare");
    let wand = (0..64)
        .map(|_| roll_item(world, &roll).unwrap())
        .find(|wand| wand.affixes().iter().any(|rolled| rolled.id() == "keen"))
        .unwrap();
    give_item(world, magus, wand).unwrap();
    let bag = world.get::<Inventory>(magus).unwrap();
    let (wand, band) = (bag.cell(0).unwrap().uid(), bag.worn("ring").unwrap().uid());
    let world = harness.world();

    let why = explain_item(world, wand).unwrap();
    let listing = why.to_string();
    println!("{listing}");
    assert_eq!(why.found, ItemFound::Held(magus, ItemPlace::Cell(0)));
    assert_eq!((why.rarity.as_str(), why.level), ("rare", 42));
    let lines: Vec<&str> = listing.lines().collect();
    assert_eq!(
        lines[1],
        "  base ashwood_wand (Ashwood Wand), slot main_hand, tags item, item.weapon, item.wand, \
         item.one_hand"
    );
    for affix in &why.affixes {
        let level = affix.level.unwrap();
        assert!(level <= 42, "{affix:?}");
        assert_eq!(affix.ranges.len(), affix.values.len(), "{affix:?}");
        for ([min, max], value) in affix.ranges.iter().zip(&affix.values) {
            assert!((*min..=*max).contains(value), "{affix:?}");
        }
        let head = format!(
            " {} ({}), tier {} from level {level}: ",
            affix.id,
            affix.group.as_deref().unwrap(),
            affix.tier
        );
        assert!(listing.contains(&head), "{head}");
    }
    let keen = why.affixes.iter().find(|affix| affix.id == "keen").unwrap();
    assert!(keen.lines[0].ends_with(" (local)"), "{:?}", keen.lines);
    let (before, after) = why.block.as_ref().unwrap();
    assert!(lines.contains(&"  block 3–7 elemental.fire, use time 0.8 s, crit chance 7%"));
    let crit = 0.07 * (1.0 + keen.values[0] / 100.0);
    assert!((before.crit_chance() - 0.07).abs() < 1e-6);
    assert!(
        (after.crit_chance() - crit).abs() < 1e-6,
        "{}",
        after.crit_chance()
    );
    let gains: Vec<String> = built(
        world,
        world.get::<Inventory>(magus).unwrap().cell(0).unwrap(),
    )
    .unwrap()
    .lines()
    .iter()
    .map(|line| line.text().to_owned())
    .collect();
    assert_eq!(why.lines, gains);
    assert_eq!(
        gains[0], "+8% damage with skill.spell",
        "the implicit first"
    );
    assert!(lines.contains(&format!("  a wearer gains, under item:{wand}:").as_str()));
    assert!(
        gains.iter().all(|line| !line.contains("crit_chance")),
        "keen's line stays on the block"
    );

    let why = explain_item(world, band).unwrap();
    let listing = why.to_string();
    println!("{listing}");
    assert_eq!(why.found, ItemFound::Held(magus, ItemPlace::worn("ring")));
    let unique = why.unique.as_ref().unwrap();
    let value = unique.values[0];
    assert!((15.0..=20.0).contains(&value), "{value}");
    let lines: Vec<&str> = listing.lines().collect();
    assert!(
        lines.contains(
            &format!("  unique cinderwake_band (Cinderwake Band) from level 30: 15–20 → {value}")
                .as_str()
        )
    );
    assert!(lines.contains(&"    handler burning_wake on chain"));
    assert_eq!(unique.lines.len(), 3, "the band's three");
    assert_eq!(
        why.lines.len(),
        4,
        "the ring's implicit, then the band's three"
    );
    assert!(why.block.is_none(), "a ring has no block");
}

// Redo 8.12: the isometric view from the vault's data. The vault is a
// 10 x 10 room of 32 px cells that says `isometric`, its ground layer
// floored with `vault_floor`. The fixtures draw nothing, so a recipe that
// reads the frame's draw registers the sprites it reads, sized and without
// pixels.

/// What the vault's spawn gives its map's instance.
#[derive(Debug, Clone, Copy)]
struct InVault;

/// A harness at `dt` with the vault spawned at the ground's origin, its
/// `orientation` making the World's view isometric.
fn vault(dt: f32) -> Recipe {
    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    harness
        .world_mut()
        .spawn_room("vault", Vec2::ZERO, &(InVault,))
        .unwrap();
    harness
}

/// Shows the view from `corner`, its top-left in view pixels, at `zoom`,
/// from the next frame on.
fn show_from(harness: &mut Harness, corner: Vec2, zoom: f32) {
    harness.world_mut().resource_mut::<CameraController>().rig =
        CameraRig::fixed(FixedRig::Corner(corner)).with_zoom(zoom);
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

/// The vault's `orientation` sets the view from data: the game holds no
/// orientation until the vault spawns, then it is isometric, and the
/// vault's floor draws a 64 x 32 tile on each cell's diamond, its bottom
/// centre on the cell's far corner as drawn, view (32 (col − row),
/// 16 (col + row + 2)), diagonal by diagonal from the back.
#[test]
fn isometric_the_vaults_orientation_sets_the_view_from_data() {
    let diamonds: Vec<[f32; 2]> = (0..19_u8)
        .flat_map(|diagonal| {
            (0..10_u8)
                .filter(move |&col| col <= diagonal && diagonal - col < 10)
                .map(move |col| {
                    let (col, row) = (f32::from(col), f32::from(diagonal - col));
                    [32.0 * (col - row), 16.0 * (col + row + 2.0)]
                })
        })
        .collect();
    assert_eq!(diamonds.len(), 100);
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        assert!(
            !harness.world().has_resource::<Orientation>(),
            "dt {dt}: an orthogonal game holds none"
        );
        harness
            .world_mut()
            .spawn_room("vault", Vec2::ZERO, &(InVault,))
            .unwrap();
        assert_eq!(
            Orientation::of(harness.world()),
            Orientation::Isometric,
            "dt {dt}"
        );
        register_sprite(&mut harness, "vault_floor", 64, 32);
        // The diamonds span view x -320 to 320 and y 0 to 320.
        show_from(&mut harness, Vec2::new(-400.0, -40.0), 1.0);
        harness.step(1);
        let feet: Vec<[f32; 2]> = drawn_quads(&harness)
            .iter()
            .map(|quad| {
                assert_eq!(quad.size, [64.0, 32.0], "dt {dt}");
                [quad.position[0] + 32.0, quad.position[1] + 32.0]
            })
            .collect();
        assert_eq!(feet, diamonds, "dt {dt}");
    }
}

/// `DepthSort` sorts by how low a delver draws, the ground's x + y under
/// the view, and not by its y: the delver at (240, 0), above the other on
/// the ground's y, draws at view height 120, below the other's 90 at
/// (100, 80), so it sorts and draws second.
#[test]
fn isometric_depth_sort_orders_two_delvers_by_ground_x_plus_y_not_y() {
    use tungsten_core::Sprite;

    for dt in DTS {
        let mut harness = vault(dt);
        register_sprite(&mut harness, "delver", 16, 32);
        show_from(&mut harness, Vec2::new(-400.0, -40.0), 1.0);
        let high = spawn(&mut harness, "delver", [240.0, 0.0]);
        let low = spawn(&mut harness, "delver", [100.0, 80.0]);
        harness.step(1);
        let z = |entity: Entity| harness.world().get::<Sprite>(entity).unwrap().z_order;
        assert_eq!((z(high), z(low)), (120, 90), "dt {dt}");
        let drawn: Vec<[f32; 2]> = drawn_quads(&harness)
            .iter()
            .map(|quad| quad.position)
            .collect();
        assert_eq!(
            drawn,
            [[20.0, 90.0], [240.0, 120.0]],
            "dt {dt}: (100, 80)'s first, at its view point"
        );
    }
}

/// `move_up` walks up the screen, along the ground's (−1, −1)/√2 under the
/// view: the intent's movement, then half a second at the delver's 96 px/s,
/// 48 px along it, its drawn point straight up.
#[test]
fn isometric_move_up_walks_along_the_ground_diagonal() {
    use crate::kit::Intent;

    let along = Vec2::new(-1.0, -1.0) / 2.0_f32.sqrt();
    for dt in DTS {
        let mut harness = vault(dt);
        let delver = spawn(&mut harness, "delver", [200.0, 200.0]);
        harness.step(1);
        harness.press_action("move_up");
        harness.step(1);
        let movement = harness.world().get::<Intent>(delver).unwrap().movement();
        assert!((movement - along).length() < 1e-6, "dt {dt}: {movement}");
        let from = body_at(&harness, delver);
        harness.step(frames_for(0.5, dt));
        let walked = body_at(&harness, delver) - from;
        assert!((walked - along * 48.0).length() < 1e-3, "dt {dt}: {walked}");
        let shown = Orientation::Isometric.to_view(walked);
        assert!(
            shown.x.abs() < 1e-3 && shown.y < -33.0,
            "dt {dt}: up the screen, {shown}"
        );
    }
}

/// The delver's facing snaps eight ways on the screen and turns to the
/// angle it draws at: `move_right` faces the screen's right, the ground's
/// (1, −1)/√2, turned 0; a point due east on the ground, which draws down
/// and right at about 27°, snaps to the screen's south-east, the ground's
/// (3, 1)/√10, turned π/4. The plain view would face (1, 0) both times,
/// turned 0.
#[test]
fn isometric_facing_snaps_eight_ways_on_the_screen_and_turns_to_the_view_angle() {
    use crate::kit::{Facing, face_toward};
    use std::f32::consts::FRAC_PI_4;
    use tungsten_core::Transform;

    let faced = |harness: &Harness, delver: Entity| {
        let world = harness.world();
        (
            world.get::<Facing>(delver).unwrap().direction(),
            world.get::<Transform>(delver).unwrap().rotation,
        )
    };
    for dt in DTS {
        let mut harness = vault(dt);
        let delver = spawn(&mut harness, "delver", [200.0, 200.0]);
        harness.step(1);
        harness.press_action("move_right");
        harness.step(1);
        let (direction, turned) = faced(&harness, delver);
        assert!(
            (direction - Vec2::new(1.0, -1.0).normalize()).length() < 1e-5,
            "dt {dt}: {direction}"
        );
        assert!(turned.abs() < 1e-5, "dt {dt}: {turned}");
        harness.release_action("move_right");
        harness.step(1);
        let east = body_at(&harness, delver) + Vec2::new(100.0, 0.0);
        assert!(face_toward(harness.world_mut(), delver, east), "dt {dt}");
        harness.step(1);
        let (direction, turned) = faced(&harness, delver);
        assert!(
            (direction - Vec2::new(3.0, 1.0).normalize()).length() < 1e-5,
            "dt {dt}: {direction}"
        );
        assert!((turned - FRAC_PI_4).abs() < 1e-5, "dt {dt}: {turned}");
    }
}

/// The cursor reads the ground through the view: with the view's top-left
/// at view (−100, 20) at zoom 2, a delver at ground (160, 96) draws at view
/// (64, 128), on the screen at (328, 216), and the cursor there reads the
/// delver's ground point, where the plain view would read (64, 128).
#[test]
fn isometric_the_cursor_reads_the_ground_through_the_view() {
    use crate::kit::cursor_to_world;

    for dt in DTS {
        let mut harness = vault(dt);
        show_from(&mut harness, Vec2::new(-100.0, 20.0), 2.0);
        let delver = spawn(&mut harness, "delver", [160.0, 96.0]);
        harness.step(1);
        harness.set_cursor(328.0, 216.0);
        harness.step(1);
        let read = cursor_to_world(harness.world()).expect("a cursor and a camera");
        assert!(
            (read - Vec2::new(160.0, 96.0)).length() < 1e-4,
            "dt {dt}: {read}"
        );
        assert_eq!(body_at(&harness, delver), Vec2::new(160.0, 96.0), "dt {dt}");
    }
}

/// A bolt draws its `draw_height` above its ground point: at ground
/// (128, 64), view (64, 96), its quad's top-left draws at (64, 72), 24 up
/// the screen, while its `Transform` stays on the ground.
#[test]
fn isometric_a_bolt_draws_its_draw_height_above_its_ground_point() {
    for dt in DTS {
        let mut harness = vault(dt);
        register_sprite(&mut harness, "bolt", 8, 8);
        show_from(&mut harness, Vec2::new(-400.0, -40.0), 1.0);
        let bolt = spawn(&mut harness, "bolt", [128.0, 64.0]);
        harness.step(1);
        let drawn: Vec<[f32; 2]> = drawn_quads(&harness)
            .iter()
            .map(|quad| quad.position)
            .collect();
        assert_eq!(drawn, [[64.0, 72.0]], "dt {dt}");
        assert_eq!(drawn_at(&harness, bolt), Vec2::new(128.0, 64.0), "dt {dt}");
    }
}

// 8.13's floors, from the ossuary's data.

/// What the ossuary's spawn gives its entities.
#[derive(Debug, Clone, Copy)]
struct InOssuary;

/// A harness at `dt` with the ossuary spawned at the ground's origin and
/// stepped once: its table of floors 0 and 1, its sexton on the gallery,
/// floor 1, over its sexton in the pit, floor 0, at one ground point.
fn ossuary(dt: f32) -> (Recipe, Entity, Entity) {
    let mut harness = recipe(GENRE, KitPlugins::set(), dt);
    let room = harness
        .world_mut()
        .spawn_room("ossuary", Vec2::ZERO, &(InOssuary,))
        .unwrap();
    let up = room.object("sexton_up").unwrap();
    let down = room.object("sexton_down").unwrap();
    harness.step(1);
    (harness, up, down)
}

/// Sends `sexton`'s navigator, off in the prefab, after `goal`.
fn send(harness: &mut Harness, sexton: Entity, goal: crate::kit::NavGoal) {
    let world = harness.world_mut();
    (world.get_mut::<crate::kit::Navigator>(sexton).unwrap()).set_on(true);
    assert!(crate::kit::navigate(world, sexton, goal));
}

fn arrived(harness: &Harness, entity: Entity) -> bool {
    use crate::kit::Navigator;
    (harness.world().get::<Navigator>(entity)).is_some_and(Navigator::arrived)
}

/// The ossuary's sextons stand at one ground point, one on the gallery,
/// floor 1, over the other in the pit, floor 0: each sees the fenwalker
/// on its own floor alone; a nova over both on floor 1 strikes the
/// gallery's alone; and each sent east across the pit's column of bones,
/// x 128 to 160, on its own floor, the gallery's walks over it and the
/// pit's finds no way and stands.
#[test]
fn ossuary_a_sexton_on_the_gallery_sees_is_struck_and_walks_on_floor_1_alone() {
    use crate::kit::{NavGoal, Perception, Struck};
    use tungsten_core::{floor_of, set_floor};

    let east = Vec2::new(240.0, 48.0);
    for dt in DTS {
        let (mut harness, up, down) = ossuary(dt);
        let floors = |harness: &Harness| {
            let world = harness.world();
            (floor_of(world, up), floor_of(world, down))
        };
        assert_eq!(floors(&harness), (1, 0), "dt {dt}: from the room's data");
        assert_eq!(body_at(&harness, up), body_at(&harness, down), "dt {dt}");
        let below = spawn(&mut harness, "fenwalker", [48.0, 112.0]);
        let above = spawn(&mut harness, "fenwalker", [48.0, 112.0]);
        set_floor(harness.world_mut(), above, 1);
        harness.step(frames_for(0.5, dt));
        let sees = |eye: Entity, target: Entity| {
            (harness.world().get::<Perception>(eye)).is_some_and(|sight| sight.sees(target))
        };
        assert!(
            sees(up, above) && !sees(up, below),
            "dt {dt}: the gallery's"
        );
        assert!(
            sees(down, below) && !sees(down, above),
            "dt {dt}: the pit's"
        );

        let nova = spawn(&mut harness, "nova", [48.0, 48.0]);
        set_floor(harness.world_mut(), nova, 1);
        let mut struck = Vec::new();
        for _ in 0..frames_for(0.2, dt) {
            harness.step(1);
            struck.extend(harness.events::<Struck>().map(|hit| hit.target));
        }
        struck.dedup();
        assert_eq!(struck, [up], "dt {dt}: floor 1's alone");
        harness.world_mut().despawn(nova);

        for sexton in [up, down] {
            send(&mut harness, sexton, NavGoal::point(east));
        }
        harness.step(frames_for(4.0, dt));
        assert!(
            arrived(&harness, up) && body_at(&harness, up).distance(east) <= 4.0,
            "dt {dt}: the gallery's over the bones, at {}",
            body_at(&harness, up)
        );
        assert!(
            !arrived(&harness, down) && body_at(&harness, down).x < 128.0,
            "dt {dt}: the pit's short of them, at {}",
            body_at(&harness, down)
        );
        assert_eq!(floors(&harness), (1, 0), "dt {dt}");
    }
}

/// The gallery's sexton sent to the crypt, on floor 0, walks to the
/// ladder's landing, climbs down its 1.5 s, held still, and walks on from
/// its foot to the crypt, arriving there on floor 0.
#[test]
fn ossuary_a_sexton_sent_down_to_the_crypt_climbs_the_ladder_and_arrives() {
    use crate::kit::NavGoal;
    use tungsten_core::{Climb, floor_of};

    let crypt = Vec2::new(240.0, 208.0);
    for dt in DTS {
        let (mut harness, up, _) = ossuary(dt);
        send(&mut harness, up, NavGoal::place("ossuary.crypt"));
        let (mut frames, mut held) = (0, 0_u32);
        while !arrived(&harness, up) {
            assert!(
                frames < frames_for(10.0, dt),
                "dt {dt}: arrives within 10 s"
            );
            harness.step(1);
            frames += 1;
            held += u32::from(harness.world().has::<Climb>(up));
        }
        assert_eq!(floor_of(harness.world(), up), 0, "dt {dt}");
        assert!(
            body_at(&harness, up).distance(crypt) <= 4.0,
            "dt {dt}: at {}",
            body_at(&harness, up)
        );
        let climbed = held as f32 * dt;
        assert!(
            (climbed - 1.5).abs() <= dt + 1e-4,
            "dt {dt}: held {held} frames on the ladder"
        );
    }
}

/// 8.3's fencer: its hitbox is its icon's `blade` box, 10 × 4 from
/// (22, 6), half its size at its centre less the icon's anchor (16, 16),
/// (11, −8), which `facing: mirror` turns to (−11, −8) while it faces
/// left. Two pells, 2 px targets at those two centres, which the box read
/// from the top-left, (27, 8), would miss: the one ahead is struck and the
/// one behind is not; once the fencer faces left, the one behind is.
#[test]
fn a_fencers_blade_box_strikes_the_side_it_faces() {
    use crate::kit::{Health, face_toward};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let fencer = spawn(&mut harness, "fencer", [100.0, 100.0]);
        let ahead = spawn(&mut harness, "pell", [111.0, 92.0]);
        let behind = spawn(&mut harness, "pell", [89.0, 92.0]);
        let struck = |harness: &Harness, pell: Entity| {
            harness.world().get::<Health>(pell).unwrap().current() < 10.0
        };
        harness.step(2);
        assert!(struck(&harness, ahead), "dt {dt}: ahead");
        assert!(!struck(&harness, behind), "dt {dt}: behind");
        assert!(
            face_toward(harness.world_mut(), fencer, Vec2::new(0.0, 100.0)),
            "dt {dt}"
        );
        harness.step(2);
        assert!(struck(&harness, behind), "dt {dt}: faced");
    }
}

/// 8.3's body points: the duelist's `blade` (8, −6) from its map, and the
/// fencer's `tip` from `"sprite"`, its icon's point (31, 8) less the anchor
/// (16, 16), (15, −8); each read from the entity's point as written
/// facing right and mirrored once it faces left.
#[test]
fn body_points_from_a_map_or_the_icon_mirror_as_each_faces_left() {
    use crate::kit::{Facing, face_toward, point};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let prepared = harness
            .world_mut()
            .prepare_prefab("duelist", [40.0, 40.0])
            .unwrap()
            .with((Facing::new(),));
        let duelist = prepared.spawn(harness.world_mut());
        let fencer = spawn(&mut harness, "fencer", [100.0, 100.0]);
        harness.step(1);
        let read = |harness: &Harness| {
            let world = harness.world();
            [
                point(world, duelist, "blade").unwrap(),
                point(world, fencer, "tip").unwrap(),
            ]
        };
        assert_eq!(
            read(&harness),
            [Vec2::new(48.0, 34.0), Vec2::new(115.0, 92.0)],
            "dt {dt}"
        );
        for (entity, x) in [(duelist, 40.0), (fencer, 100.0)] {
            let behind = Vec2::new(x - 50.0, x);
            assert!(face_toward(harness.world_mut(), entity, behind), "dt {dt}");
        }
        harness.step(1);
        assert_eq!(
            read(&harness),
            [Vec2::new(32.0, 34.0), Vec2::new(85.0, 92.0)],
            "dt {dt}"
        );
    }
}

/// 8.3's strider: its idle clip is `{ "eight": "strider" }` and the
/// manifest has `strider_e`, `_se`, `_s`, `_n` and `_ne` alone. Facing
/// east as it spawns, then by its intent, snapped eight ways, round from
/// the south, it shows those five as they are and, for the south-west,
/// west and north-west, `_se`, `_e` and `_ne` flipped.
#[test]
fn a_strider_shows_eight_facings_from_five_clips_the_west_side_mirrored() {
    use tungsten_core::AnimationState;
    use tungsten_core::components::SpriteFlip;

    const MOVES: [&str; 4] = ["move_left", "move_right", "move_up", "move_down"];
    let turns: [&[&str]; 8] = [
        &["move_down"],
        &["move_left", "move_down"],
        &["move_left"],
        &["move_left", "move_up"],
        &["move_up"],
        &["move_right", "move_up"],
        &["move_right"],
        &["move_right", "move_down"],
    ];
    let want = [
        ("strider_e", false),
        ("strider_s", false),
        ("strider_se", true),
        ("strider_e", true),
        ("strider_ne", true),
        ("strider_n", false),
        ("strider_ne", false),
        ("strider_e", false),
        ("strider_se", false),
    ]
    .map(|(id, flipped)| (id.to_owned(), flipped));
    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let strider = spawn(&mut harness, "strider", [100.0, 100.0]);
        harness.step(1);
        let showing = |harness: &Harness| {
            let world = harness.world();
            (
                world
                    .get::<AnimationState>(strider)
                    .unwrap()
                    .animation_id
                    .clone(),
                world.get::<SpriteFlip>(strider).is_some_and(|flip| flip.0),
            )
        };
        let mut shown = vec![showing(&harness)];
        for pressed in turns {
            for action in MOVES {
                harness.release_action(action);
            }
            for &action in pressed {
                harness.press_action(action);
            }
            harness.step(2);
            shown.push(showing(&harness));
        }
        assert_eq!(shown, want, "dt {dt}");
    }
}

/// Sexton's step 8, an ability's `blocked_by`: a piston blow heats its
/// user for two seconds, and the heat locks the next one, which spends
/// nothing; cooled, it strikes again.
#[test]
fn an_overheated_arm_locks_its_blow_and_spares_the_mana() {
    use tungsten_core::DataRef;

    use crate::kit::{Abilities, Used, use_ability};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        let exile = spawn(&mut harness, "exile", [0.0, 0.0]);
        harness
            .world_mut()
            .get_mut::<Abilities>(exile)
            .unwrap()
            .add(DataRef::by_id("piston_blow"));
        harness.step(1);
        let blow = |harness: &mut Recipe| use_ability(harness.world_mut(), exile, "piston_blow");
        let mana = |harness: &Recipe| {
            let stats = harness.world().get::<Stats>(exile).unwrap();
            stats.base("mana").unwrap()
        };
        let hot = |harness: &Recipe| {
            let tags = harness.world().get::<Tags>(exile).unwrap();
            tags.has("status.overheated")
        };
        assert_eq!(blow(&mut harness), Used::Used, "dt {dt}: cold");
        harness.step(1);
        assert!(hot(&harness), "dt {dt}: its blow heats it");
        assert_eq!(mana(&harness), 90.0, "dt {dt}: 10 of 100");
        // Locked while hot, at once and half a second before it cools: the
        // reason is the heat, and the mana stays.
        assert_eq!(blow(&mut harness), Used::Blocked, "dt {dt}");
        harness.step(frames_for(1.5, dt));
        assert_eq!(blow(&mut harness), Used::Blocked, "dt {dt}: hot still");
        assert_eq!(mana(&harness), 90.0, "dt {dt}: spared");
        harness.step(frames_for(0.6, dt));
        assert!(!hot(&harness), "dt {dt}: cooled");
        assert_eq!(blow(&mut harness), Used::Used, "dt {dt}: unlocked");
        assert_eq!(mana(&harness), 80.0, "dt {dt}");
    }
}

/// Sexton's step 8f: a blow that does nothing says why, the stat its cost
/// wants or the first by name of the tags that lock it.
#[test]
fn a_refused_blow_names_the_mana_it_wants_or_the_tag_that_locks_it() {
    use tungsten_core::{DataRef, EventCursor, EventQueue};

    use crate::kit::{Abilities, AbilityRefused, Used, use_ability};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().register_event::<AbilityRefused>();
        let exile = spawn(&mut harness, "exile", [0.0, 0.0]);
        let abilities = harness.world_mut().get_mut::<Abilities>(exile);
        abilities.unwrap().add(DataRef::by_id("piston_blow"));
        harness.step(1);
        let mut cursor = EventCursor::<AbilityRefused>::new();
        let mut blow = |harness: &mut Recipe| {
            let used = use_ability(harness.world_mut(), exile, "piston_blow");
            let queue = harness.world().resource::<EventQueue<AbilityRefused>>();
            let told = cursor.read(queue).map(|told| {
                assert_eq!((told.entity, told.reason), (exile, used));
                (told.stat.clone(), told.tag.clone())
            });
            (used, told.collect::<Vec<_>>())
        };
        let named = |name: &str| Some(name.to_owned());
        assert_eq!(blow(&mut harness), (Used::Used, vec![]), "dt {dt}: cold");
        harness.step(1);
        let locked = (Used::Blocked, vec![(None, named("status.overheated"))]);
        assert_eq!(blow(&mut harness), locked, "dt {dt}: its own heat");
        // The cold locks it too, and comes first by name.
        let chill = |harness: &mut Recipe, cold: bool| {
            let tags = harness.world_mut().get_mut::<Tags>(exile).unwrap();
            if cold {
                tags.insert("status.chilled");
            } else {
                tags.remove("status.chilled");
            }
        };
        chill(&mut harness, true);
        let locked = (Used::Blocked, vec![(None, named("status.chilled"))]);
        assert_eq!(blow(&mut harness), locked, "dt {dt}: hot and chilled");
        chill(&mut harness, false);
        harness.step(frames_for(2.1, dt));
        let stats = harness.world_mut().get_mut::<Stats>(exile).unwrap();
        stats.set_base("mana", 4.0);
        let short = (Used::NoCost, vec![(named("mana"), None)]);
        assert_eq!(blow(&mut harness), short, "dt {dt}: cooled, and spent");
    }
}

/// Sexton's step 8, the struck site: a brand held to the left arm names
/// it, on its hit's part and in the hit's record; one with no `hit_site`
/// names the site the plan's covers draw.
#[test]
fn a_brand_names_the_arm_it_struck() {
    use crate::kit::KitExplain;
    use crate::kit::build::explain_hit;
    use crate::kit::sim::HitSite;

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.world_mut().insert_resource(KitExplain::new());
        let dockhand = spawn(&mut harness, "dockhand", [0.0, 0.0]);
        // The site each hit's part names, and its record's.
        let struck = |harness: &mut Recipe| {
            let mut part = None;
            for _ in 0..3 {
                harness.step(1);
                let named = harness
                    .events::<DamagedPart>()
                    .find(|part| part.entity == dockhand)
                    .map(|part| part.site(harness.world()).map(str::to_owned));
                part = part.or(named);
            }
            let record = explain_hit(harness.world(), dockhand, 0).expect("its record");
            (part.expect("one hit"), record)
        };
        let brand = spawn(&mut harness, "ember_brand", [4.0, 0.0]);
        let (part, record) = struck(&mut harness);
        assert_eq!(part.as_deref(), Some("arm.left"), "dt {dt}");
        assert_eq!(record.site, part, "dt {dt}: {record}");
        assert!(
            record.to_string().contains(" at arm.left from "),
            "dt {dt}: {record}"
        );
        harness.world_mut().despawn(brand);
        // Swung at nothing in particular, it lands where the covers draw.
        let loose = spawn(&mut harness, "ember_brand", [4.0, 0.0]);
        harness.world_mut().remove_component::<HitSite>(loose);
        let (part, record) = struck(&mut harness);
        assert_eq!(record.site, part, "dt {dt}: {record}");
        let site = part.expect("a site of the trunk");
        println!("dt {dt}: the loose brand struck {site}");
        assert!(
            ["arm.left", "arm.right", "torso"].contains(&site.as_str()),
            "dt {dt}: {site}"
        );
    }
}

/// Sexton's step 8, a slot's site: one body part brass and part flesh. A
/// brand's fire heats the arm grafted at `arm.left`, whose base grants
/// `body.metal` there alone, and sears the torso and the stump the arm
/// leaves; each status sits at the site its hit names. The guide's pair of
/// rules, put in as the run starts.
#[test]
fn fire_heats_the_brass_arm_and_sears_the_flesh_one() {
    use tungsten_core::DataRegistry;

    use crate::kit::sim::{Body, HitSite};
    use crate::kit::{Effects, Interaction};

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        for (id, on, status) in [
            (
                "fire_heats_metal",
                r#"{ "all": ["body.metal"] }"#,
                "overheated",
            ),
            (
                "fire_sears_flesh",
                r#"{ "all": ["body.flesh"], "none": ["body.metal"] }"#,
                "seared",
            ),
        ] {
            let rule: Interaction = serde_json::from_str(&format!(
                r#"{{ "stimulus": "elemental.fire", "on": {on},
                     "outputs": [{{ "apply": {{ "status": "{status}" }} }}] }}"#
            ))
            .unwrap();
            let data = harness.world_mut().resource_mut::<DataRegistry>();
            data.insert(id, rule);
        }
        let hand = spawn(&mut harness, "grafted_dockhand", [0.0, 0.0]);
        let (cell, slot) = (ItemPlace::Cell(0), ItemPlace::worn("arm_left"));
        move_item(harness.world_mut(), hand, cell.clone(), slot.clone()).unwrap();
        // A brand held to `site` for one hit: the site the hit names, and
        // each status the fire leaves with its own.
        let branded = |harness: &mut Recipe, site: &str| {
            let brand = spawn(harness, "ember_brand", [4.0, 0.0]);
            harness.world_mut().insert(brand, HitSite::new(site));
            let mut named = None;
            for _ in 0..3 {
                harness.step(1);
                let part = harness
                    .events::<DamagedPart>()
                    .find(|part| part.entity == hand)
                    .and_then(|part| part.site(harness.world()).map(str::to_owned));
                named = named.or(part);
            }
            harness.world_mut().despawn(brand);
            let world = harness.world();
            let body = world.get::<Body>(hand).unwrap();
            let left: Vec<(String, Option<String>)> = world
                .get::<Effects>(hand)
                .unwrap()
                .instances()
                .filter_map(|status| {
                    let site = body.site_of(status.serial()).map(str::to_owned);
                    Some((status.effect().id()?.to_owned(), site))
                })
                .collect();
            // They pass before the next brand.
            harness.step(frames_for(4.2, dt));
            (named.expect("one hit"), left)
        };
        let at = |id: &str, site: &str| {
            let left = vec![(id.to_owned(), Some(site.to_owned()))];
            (site.to_owned(), left)
        };
        let brass = branded(&mut harness, "arm.left");
        assert_eq!(brass, at("overheated", "arm.left"), "dt {dt}: the brass");
        let torso = branded(&mut harness, "torso");
        assert_eq!(torso, at("seared", "torso"), "dt {dt}: its flesh");
        // The graft taken off, the same arm is flesh.
        move_item(harness.world_mut(), hand, slot, cell).unwrap();
        let stump = branded(&mut harness, "arm.left");
        assert_eq!(stump, at("seared", "arm.left"), "dt {dt}: the stump");
    }
}

/// Sexton's step 11, a game's rule for a firing: the warlord's tally. Each
/// pack that comes is met, and its ten kills quicken the next by the
/// `wealth` curve, inside one skip: the packs of twelve world hours crowd
/// as they do when every firing ends a skip and the tally waits for it.
#[test]
fn a_warlords_packs_are_met_inside_one_skip() {
    use crate::kit::Counters;
    use crate::kit::sim::{
        Firing, SimClock, SkipReason, Storyteller, on_firing, start_storyteller,
    };

    fn met(world: &mut tungsten_core::World, firing: &Firing) -> bool {
        if firing.event() == "pack" {
            world.resource_mut::<Counters>().add("kills", 10);
        }
        true
    }

    for dt in DTS {
        let mut harness = recipe(GENRE, KitPlugins::set(), dt);
        harness.step(1);
        on_firing(harness.world_mut(), "tally", met);
        assert!(start_storyteller(harness.world_mut(), "warlord", 9));
        let start = harness.world().resource::<Storyteller>().start();
        let until = start + 48 * 900_000;
        let done = crate::sim::skip(harness.world_mut(), until, &[]).unwrap();
        assert_eq!(
            (done.reached, done.reason),
            (until, SkipReason::Until),
            "dt {dt}"
        );
        assert_eq!(harness.world().resource::<SimClock>().now(), until);
        let packs: Vec<u64> = harness
            .world()
            .resource::<Storyteller>()
            .log()
            .filter(|firing| firing.event() == "pack")
            .map(|firing| (firing.at() - start) / 900_000)
            .collect();
        let gaps: Vec<u64> = packs.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(
            gaps.windows(2).all(|pair| pair[1] <= pair[0]) && gaps.first() > gaps.last(),
            "dt {dt}: each sooner than the last: {packs:?}"
        );
    }
}

// Sexton's step 12d, people in layers. The fixtures draw nothing, so a
// recipe registers each picture sized and without pixels, bodies and heads
// on one texture and clothes on another: a batch two people shared shows.

/// Registers sprite `id` on texture `page`, `size` px and without pixels,
/// with its `anchor` and `points`.
pub(super) fn picture(
    harness: &mut Harness,
    id: &str,
    page: u32,
    size: [u32; 2],
    anchor: [f32; 2],
    points: &[(&str, [f32; 2])],
) {
    use tungsten_core::assets::{FilterMode, TextureHandle, UvRect};
    let assets = harness.world_mut().resource_mut::<AssetRegistry>();
    assets.register_sprite(
        id.to_owned(),
        FilterMode::Nearest,
        size[0],
        size[1],
        format!("{id}.png").into(),
        TextureHandle(page),
        UvRect::FULL,
        None,
        None,
        None,
    );
    assets.set_sprite_frame(id, None, Some(anchor));
    let points = points.iter().map(|&(name, at)| (name.to_owned(), at));
    assets.set_sprite_points(id, points.collect());
}

/// The hireling's body and head on page 91, his smock and cap on page 92.
fn hireling_pictures(harness: &mut Harness) {
    for frame in ["idle_se_0", "walk_se_0", "walk_se_1"] {
        let (size, anchor) = ([16, 32], [8.0, 30.0]);
        let head = [("head_se", [8.0, 8.0])];
        picture(
            harness,
            &format!("hireling_{frame}"),
            91,
            size,
            anchor,
            &head,
        );
        picture(harness, &format!("smock_{frame}"), 92, size, anchor, &[]);
    }
    picture(harness, "head_se", 91, [8, 8], [4.0, 7.0], &[]);
    picture(harness, "cap_se", 92, [10, 4], [5.0, 6.0], &[]);
}

/// Two hirelings 2 px apart as drawn, the nearer spawned first: every
/// picture of the farther draws before the nearer's first, standing and
/// walking, though their bodies share a texture and their clothes another.
#[test]
fn two_hirelings_two_px_apart_never_interleave() {
    // Each picture's texture and its place from its body's corner.
    let dressed = [
        (91, [0.0, 0.0]),
        (92, [0.0, 0.0]),
        (91, [4.0, 1.0]),
        (92, [3.0, 2.0]),
    ];
    for dt in DTS {
        let mut harness = vault(dt);
        hireling_pictures(&mut harness);
        show_from(&mut harness, Vec2::new(-400.0, -40.0), 1.0);
        spawn(&mut harness, "hireling", [162.0, 162.0]);
        spawn(&mut harness, "hireling", [160.0, 160.0]);
        for frame in 0..frames_for(0.5, dt) {
            if frame == 3 {
                harness.press_action("move_down");
            }
            harness.step(1);
            let quads: Vec<(u32, Vec2)> = harness
                .draw()
                .expect("a completed frame")
                .sprites
                .iter()
                .flat_map(|batch| {
                    let texture = batch.texture.0;
                    let quads = batch.instances.iter();
                    quads.map(move |quad| (texture, Vec2::from(quad.position)))
                })
                .collect();
            assert_eq!(quads.len(), 8, "dt {dt}, frame {frame}");
            for person in quads.chunks(4) {
                let corner = person[0].1;
                let pictures: Vec<(u32, [f32; 2])> = person
                    .iter()
                    .map(|&(page, at)| (page, (at - corner).round().to_array()))
                    .collect();
                assert_eq!(pictures, dressed, "dt {dt}, frame {frame}");
            }
            let apart = quads[4].1 - quads[0].1;
            assert_eq!(apart, Vec2::new(0.0, 2.0), "dt {dt}, frame {frame}");
        }
    }
}

/// A blow flashes the whole hireling: while his `hit_flash` runs, each of
/// his pictures draws through its material with its colour, and once it is
/// over none does.
#[test]
fn a_blow_flashes_every_piece_of_a_hireling() {
    use crate::kit::{HIT_FLASH_MATERIAL, damage};
    use tungsten_core::MaterialRegistry;

    for dt in DTS {
        let mut harness = vault(dt);
        hireling_pictures(&mut harness);
        show_from(&mut harness, Vec2::new(-400.0, -40.0), 1.0);
        let hireling = spawn(&mut harness, "hireling", [160.0, 160.0]);
        // Each picture's material and the colour its block gives it.
        let drawn = |harness: &Harness| -> Vec<_> {
            let batches = harness.draw().expect("a completed frame").sprites.iter();
            batches
                .flat_map(|batch| {
                    let color = batch.uniform_overrides.map(|block| block.vec4[0]);
                    std::iter::repeat_n((batch.material_id, color), batch.instances.len())
                })
                .collect()
        };
        harness.step(1);
        assert_eq!(drawn(&harness), [(None, None); 4], "dt {dt}");
        damage(harness.world_mut(), hireling, 1.0);
        harness.step(1);
        let flash = harness
            .world()
            .resource::<MaterialRegistry>()
            .get(HIT_FLASH_MATERIAL);
        let struck = (flash, Some([1.0, 0.9, 0.8, 1.0]));
        assert!(flash.is_some());
        assert_eq!(drawn(&harness), [struck; 4], "dt {dt}: struck");
        harness.step(frames_for(0.2, dt));
        assert_eq!(drawn(&harness), [(None, None); 4], "dt {dt}: over");
    }
}

// Sexton's step 12d, hands.

/// A body with hands: how its sprites' names start, the prefab that has its
/// arms, and what its data puts in its right hand and its left.
pub(super) struct Hands {
    pub body: &'static str,
    pub prefab: &'static str,
    pub right: &'static str,
    pub left: &'static str,
}

/// The names and places of the pictures `who` shows, back to front, and
/// whether they are turned over.
fn stack_of(harness: &Harness, who: Entity) -> (Vec<(&str, [i32; 2])>, bool) {
    use tungsten_core::components::SpriteFlip;
    let world = harness.world();
    let assets = world.resource::<AssetRegistry>();
    let layers = world.get::<SpriteLayers>(who).unwrap().0.iter();
    let shown = layers.map(|layer| (assets.sprite_name(layer.sprite).unwrap(), layer.at));
    let flipped = world.get::<SpriteFlip>(who).is_some_and(|flip| flip.0);
    (shown.collect(), flipped)
}

impl Hands {
    /// Registers its pictures: standing by facing, with its left shoulder
    /// where each has it, and, turned over for the west, where the right one
    /// would be; `walk`'s frames; both arms and what they hold, a shield
    /// behind it or in front by its picture's own place.
    pub(super) fn register(&self, harness: &mut Harness, walk: &[&str]) {
        let stood = [
            ("idle", "e", 8.0, -10),
            ("idle", "se", 12.0, -10),
            ("idle", "s", 12.0, 60),
            ("idle", "n", 4.0, -10),
            ("idle", "ne", 4.0, -10),
            ("idle_west", "e", 8.0, 60),
            ("idle_west", "se", 4.0, 60),
            ("idle_west", "ne", 12.0, 60),
        ];
        let body = |harness: &mut Harness, frame: &str, left: f32| {
            let shoulders = [
                ("shoulder_left", [left, 14.0]),
                ("shoulder_right", [16.0 - left, 14.0]),
            ];
            let id = format!("{}_{frame}", self.body);
            picture(harness, &id, 90, [16, 32], [8.0, 30.0], &shoulders);
        };
        for (clip, facing, left, place) in stood {
            body(harness, &format!("{clip}_{facing}_0"), left);
            let guard = clip.replace("idle", "guard");
            for thing in ["arm_left", "shield"] {
                let id = format!("{thing}_{guard}_{facing}");
                picture(harness, &id, 90, [6, 10], [3.0, 5.0], &[]);
                let assets = harness.world_mut().resource_mut::<AssetRegistry>();
                assets.set_sprite_place(&id, Some(place));
            }
        }
        for facing in ["e", "se", "s", "n", "ne"] {
            for pose in ["low", "mid", "up", "across"] {
                for thing in ["arm_left", "arm_right", self.left, self.right] {
                    let id = format!("{thing}_{pose}_{facing}");
                    picture(harness, &id, 90, [6, 10], [3.0, 5.0], &[]);
                }
            }
        }
        for frame in walk {
            body(harness, frame, 12.0);
        }
    }

    /// Its hands cross by its genre's table: with both full the right one
    /// goes under the left while that is low, and over it raised or empty.
    /// Then a shield stays on its left arm through all eight facings, where a
    /// picture merely turned over would change hands.
    pub(super) fn cross(&self, harness: &mut Harness) {
        const MOVES: [&str; 4] = ["move_left", "move_right", "move_up", "move_down"];
        let turn = |harness: &mut Harness, keys: &[&str]| {
            for &key in keys {
                harness.press_action(key);
            }
            harness.step(2);
            for key in MOVES {
                harness.release_action(key);
            }
            harness.step(3);
        };
        let who = spawn(harness, self.prefab, [160.0, 160.0]);
        turn(harness, &["move_right", "move_down"]);
        let order = |harness: &Harness| -> Vec<String> {
            let shown = stack_of(harness, who).0.into_iter();
            shown.map(|(name, _)| name.to_owned()).collect()
        };
        let named = |things: [&str; 5]| {
            let things = things.into_iter().filter(|thing| !thing.is_empty());
            things.map(str::to_owned).collect::<Vec<_>>()
        };
        let (body, across) = (
            format!("{}_idle_se_0", self.body),
            format!("{}_across_se", self.right),
        );
        let low = format!("{}_low_se", self.left);
        let mine = [
            &*body,
            "arm_right_across_se",
            &across,
            "arm_left_low_se",
            &low,
        ];
        assert_eq!(order(harness), named(mine), "the right hand is under");

        let dress = |harness: &mut Harness, worn: &[&str]| {
            let start = crate::kit::Pieces::new(self.body);
            let worn = worn.iter().fold(start, |body, &id| body.with_piece(id));
            harness.world_mut().insert(who, worn);
            harness.step(1);
        };
        dress(harness, &["arm_right", "arm_left", self.right]);
        let mine = [
            &*body,
            "arm_left_low_se",
            "arm_right_across_se",
            &across,
            "",
        ];
        assert_eq!(order(harness), named(mine), "nothing to be under");

        dress(harness, &["arm_right", "arm_left", "shield"]);
        // How far right of his middle his shield is, and whether before him.
        let turns: [(&[&str], i32, bool); 8] = [
            (&["move_right"], 0, false),
            (&["move_right", "move_down"], 4, false),
            (&["move_down"], 4, true),
            (&["move_left", "move_down"], 4, true),
            (&["move_left"], 0, true),
            (&["move_left", "move_up"], -4, true),
            (&["move_up"], -4, false),
            (&["move_right", "move_up"], -4, false),
        ];
        for (keys, right, before) in turns {
            turn(harness, keys);
            let (shown, flipped) = stack_of(harness, who);
            let find = |start: &str| {
                let mut names = shown.iter();
                names.position(|(name, _)| name.starts_with(start)).unwrap()
            };
            let (shield, body) = (find("shield_"), find(self.body));
            let x = shown[shield].1[0] + 3 - 8;
            let x = if flipped { -x } else { x };
            assert_eq!((x, shield > body), (right, before), "{keys:?}: {shown:?}");
        }
    }

    /// Walks it by `keys` and gives it `tag` in the middle of its walk's
    /// frame, then stops it 0.15 s later: `thing`'s pictures over half a
    /// second, each with how many frames it showed.
    pub(super) fn through_a_stop(
        &self,
        harness: &mut Harness,
        dt: f32,
        keys: &[&str],
        tag: &str,
        thing: &str,
    ) -> Vec<(String, u32)> {
        let who = spawn(harness, self.prefab, [160.0, 160.0]);
        for key in keys {
            harness.press_action(key);
        }
        harness.step(frames_for(0.2, dt));
        let tags = harness.world_mut().get_mut::<Tags>(who).unwrap();
        tags.insert(tag);
        let mut seen: Vec<(String, u32)> = Vec::new();
        let stop = frames_for(0.15, dt);
        for frame in 0..frames_for(0.5, dt) {
            if frame == stop {
                for key in keys {
                    harness.release_action(key);
                }
            }
            harness.step(1);
            let (shown, _) = stack_of(harness, who);
            let walks = shown[0].0.contains("_walk_");
            assert_eq!(walks, frame < stop, "dt {dt}, frame {frame}: {shown:?}");
            let mut names = shown.iter().map(|&(name, _)| name);
            let name = names.find(|name| name.starts_with(thing)).unwrap();
            match seen.last_mut() {
                Some((last, frames)) if last == name => *frames += 1,
                _ => seen.push((name.to_owned(), 1)),
            }
        }
        seen
    }
}

const HIRELING: Hands = Hands {
    body: "hireling",
    prefab: "hireling_armed",
    right: "saw",
    left: "lamp",
};

/// A hireling with a saw across and a lamp held low: the arm with the saw
/// goes under the lamp by the vault's `piece_orders`. With a shield it stays
/// on his left arm, whichever way he turns.
#[test]
fn a_hirelings_hands_cross_by_their_table_and_his_shield_stays_left() {
    for dt in DTS {
        let mut harness = vault(dt);
        HIRELING.register(&mut harness, &["walk_se_0", "walk_se_1"]);
        HIRELING.cross(&mut harness);
    }
}

/// Chilled, a hireling raises his lamp to warm by: low and halfway a tenth
/// of a second each and then up, by the arm's own time, though he stops
/// walking in the middle of it.
#[test]
fn a_hireling_raises_his_lamp_as_he_walks_and_on_as_he_stops() {
    for dt in DTS {
        let mut harness = vault(dt);
        HIRELING.register(&mut harness, &["walk_se_0", "walk_se_1"]);
        let keys = ["move_right", "move_down"];
        let seen = HIRELING.through_a_stop(&mut harness, dt, &keys, "status.chilled", "lamp");
        let tenth = frames_for(0.1, dt);
        let want = [
            ("lamp_low_se", tenth),
            ("lamp_mid_se", tenth),
            ("lamp_up_se", 3 * tenth),
        ];
        assert_eq!(seen, want.map(|(id, n)| (id.to_owned(), n)), "dt {dt}");
    }
}

/// The names of the pictures `who` shows, back to front, on each of
/// `frames` frames, and how many frames in a row it kept each order.
pub(super) fn orders_over(
    harness: &mut Harness,
    who: Entity,
    frames: u32,
) -> Vec<(Vec<String>, u32)> {
    let mut seen: Vec<(Vec<String>, u32)> = Vec::new();
    for _ in 0..frames {
        harness.step(1);
        let shown = stack_of(harness, who).0.into_iter();
        let names: Vec<String> = shown.map(|(name, _)| name.to_owned()).collect();
        match seen.last_mut() {
            Some((last, frames)) if *last == names => *frames += 1,
            _ => seen.push((names, 1)),
        }
    }
    seen
}

/// A hireling's spaulder lies under the brim of his cap, and over it and the
/// arm while that arm is raised: chilled, he lifts his lamp, and the vault's
/// `piece_orders` give the spaulder its other place.
#[test]
fn a_hirelings_spaulder_rises_over_his_cap_with_his_arm() {
    for dt in DTS {
        let mut harness = vault(dt);
        let points = [("head_se", [8.0, 6.0]), ("shoulder_left", [12.0, 10.0])];
        let body = "hireling_idle_se_0";
        picture(&mut harness, body, 90, [16, 32], [8.0, 30.0], &points);
        for id in ["cap_se", "spaulder_se"] {
            picture(&mut harness, id, 90, [8, 6], [4.0, 5.0], &[]);
        }
        for pose in ["low", "mid", "up"] {
            for thing in ["arm_left", "lamp"] {
                let id = format!("{thing}_{pose}_se");
                picture(&mut harness, &id, 90, [6, 10], [3.0, 5.0], &[]);
            }
        }
        let hireling = spawn(&mut harness, "hireling_spauldered", [160.0, 160.0]);
        let order = |pose: &str, over: bool| -> Vec<String> {
            let (arm, lamp) = (format!("arm_left_{pose}_se"), format!("lamp_{pose}_se"));
            let shown = if over {
                [body, "cap_se", &arm, "spaulder_se", &lamp]
            } else {
                [body, "spaulder_se", "cap_se", &arm, &lamp]
            };
            shown.map(str::to_owned).into()
        };
        let under = |pose: &str| order(pose, false);
        let over = |pose: &str| order(pose, true);
        let third = frames_for(0.3, dt);
        assert_eq!(
            orders_over(&mut harness, hireling, third),
            [(under("low"), third)],
            "dt {dt}"
        );
        let tags = harness.world_mut().get_mut::<Tags>(hireling).unwrap();
        tags.insert("status.chilled");
        let tenth = frames_for(0.1, dt);
        assert_eq!(
            orders_over(&mut harness, hireling, 5 * tenth),
            [
                (under("low"), tenth),
                (over("mid"), tenth),
                (over("up"), 3 * tenth)
            ],
            "dt {dt}: raised"
        );
    }
}

/// A linkman's lamp hangs at his hand: drawn over him from the front, and
/// under him once he turns his back and his picture names the hand
/// `hand_behind`, though it hangs 14 px over his feet. Two of them 4 px
/// apart as drawn keep their own.
#[test]
fn a_hung_lamp_draws_over_its_bearer_and_behind_him_from_the_back() {
    use tungsten_core::Sprite;

    let (man, lamp) = (91, 92);
    for dt in DTS {
        let mut harness = vault(dt);
        for (id, hand) in [
            ("linkman_front", ("hand", [12.0, 16.0])),
            ("linkman_back", ("hand_behind", [4.0, 16.0])),
        ] {
            picture(&mut harness, id, man, [16, 32], [8.0, 30.0], &[hand]);
        }
        picture(&mut harness, "hung_lamp", lamp, [6, 8], [3.0, 0.0], &[]);
        show_from(&mut harness, Vec2::new(-400.0, -40.0), 1.0);
        let near = spawn(&mut harness, "linkman", [164.0, 164.0]);
        let far = spawn(&mut harness, "linkman", [160.0, 160.0]);
        for (back, order) in [
            ([false, false], [man, lamp, man, lamp]),
            ([true, false], [lamp, man, man, lamp]),
            ([false, true], [man, lamp, lamp, man]),
            ([true, true], [lamp, man, lamp, man]),
        ] {
            for (linkman, back) in [far, near].into_iter().zip(back) {
                let world = harness.world_mut();
                let shown = ["linkman_front", "linkman_back"][usize::from(back)];
                let shown = world.resource::<AssetRegistry>().sprite_id(shown).unwrap();
                world.get_mut::<Sprite>(linkman).unwrap().asset_id = shown;
            }
            harness.step(2);
            let batches = &harness.draw().expect("a completed frame").sprites;
            let drawn: Vec<(u32, f32)> = batches
                .iter()
                .flat_map(|batch| {
                    let quads = batch.instances.iter();
                    quads.map(|quad| (batch.texture.0, quad.position[1]))
                })
                .collect();
            let pages: Vec<u32> = drawn.iter().map(|&(page, _)| page).collect();
            assert_eq!(pages, order, "dt {dt}, backs {back:?}");
            // The far one's two pictures, then the near one's, 4 px lower.
            for (page, at) in [(man, 4.0), (lamp, 4.0)] {
                let rows: Vec<f32> = drawn
                    .iter()
                    .filter(|&&(of, _)| of == page)
                    .map(|&(_, y)| y)
                    .collect();
                assert_eq!(rows[1] - rows[0], at, "dt {dt}, backs {back:?}");
            }
        }
    }
}

// Sexton's step 12d, what a worn item shows.

/// The outfitted hireling as he comes into the vault, facing south-east as
/// drawn, with his pictures: his arms' and body's, a brass arm's, and a
/// wand's in his hand and at his belt. He carries both items in his two
/// cells.
fn outfitted(dt: f32) -> (Recipe, Entity) {
    let mut harness = vault(dt);
    HIRELING.register(&mut harness, &["walk_se_0", "walk_se_1"]);
    for (id, size, anchor) in [
        ("brass_arm_low_se", [6, 10], [3.0, 5.0]),
        ("wand_up_se", [6, 10], [3.0, 5.0]),
        ("belted_wand_idle_se_0", [16, 32], [8.0, 30.0]),
    ] {
        picture(&mut harness, id, 90, size, anchor, &[]);
    }
    let hireling = spawn(&mut harness, "hireling_outfitted", [160.0, 160.0]);
    harness.step(2);
    (harness, hireling)
}

/// The names of what `who` shows, back to front.
fn shown_names(harness: &Harness, who: Entity) -> Vec<&str> {
    let (shown, _) = stack_of(harness, who);
    shown.into_iter().map(|(name, _)| name).collect()
}

/// The brass arm he puts on shows in place of the arm it took, at the same
/// shoulder and in the arm's own pose, and his own is back once it is off.
#[test]
fn a_brass_arm_shows_in_place_of_the_arm_it_took() {
    for dt in DTS {
        let (mut harness, hireling) = outfitted(dt);
        let flesh = ["hireling_idle_se_0", "arm_left_low_se", "arm_right_low_se"];
        let brass = ["hireling_idle_se_0", "brass_arm_low_se", "arm_right_low_se"];
        assert_eq!(shown_names(&harness, hireling), flesh, "dt {dt}");
        let shoulder = stack_of(&harness, hireling).0[1].1;
        let (cell, arm) = (ItemPlace::Cell(0), ItemPlace::worn("arm_left"));
        move_item(harness.world_mut(), hireling, cell.clone(), arm.clone()).unwrap();
        harness.step(1);
        assert_eq!(shown_names(&harness, hireling), brass, "dt {dt}: on");
        assert_eq!(stack_of(&harness, hireling).0[1].1, shoulder);
        move_item(harness.world_mut(), hireling, arm, cell).unwrap();
        harness.step(1);
        assert_eq!(shown_names(&harness, hireling), flesh, "dt {dt}: off");
    }
}

/// The wand he wears is at his belt until he fights, then in his hand, which
/// it raises, and at his belt again; carried, it shows nowhere.
#[test]
fn a_wand_is_in_the_hand_or_put_away() {
    let carried = ["hireling_idle_se_0", "arm_left_low_se", "arm_right_low_se"];
    let belted = [
        "hireling_idle_se_0",
        "belted_wand_idle_se_0",
        "arm_left_low_se",
        "arm_right_low_se",
    ];
    let held = [
        "hireling_idle_se_0",
        "arm_left_low_se",
        "arm_right_up_se",
        "wand_up_se",
    ];
    for dt in DTS {
        let (mut harness, hireling) = outfitted(dt);
        assert_eq!(shown_names(&harness, hireling), carried, "dt {dt}");
        let (cell, hand) = (ItemPlace::Cell(1), ItemPlace::worn("main_hand"));
        move_item(harness.world_mut(), hireling, cell, hand).unwrap();
        for fights in [false, true, false] {
            let tags = harness.world_mut().get_mut::<Tags>(hireling).unwrap();
            if fights {
                tags.insert("skill.attack");
            } else {
                tags.remove("skill.attack");
            }
            harness.step(1);
            let want = if fights { &held } else { &belted };
            assert_eq!(shown_names(&harness, hireling), want, "dt {dt}: {fights}");
        }
    }
}
