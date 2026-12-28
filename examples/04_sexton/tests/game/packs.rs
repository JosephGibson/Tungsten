//! Foes in numbers (SX12): twelve hold to his tokens and each its place, a
//! level and a rank make one harder, a band's last breaks and a raider
//! reloads behind what stands there, and a raider and a neighbour use his
//! own skills at his own price, on his risen too.

use std::collections::{BTreeMap, HashMap};

use example_04_sexton::features::site::{BLOCK, GENERATOR, PREFIX};
use example_04_sexton::features::trip::{SITES_AT, YARD};
use tungsten::core::assets::room::RoomRegistry;
use tungsten::core::physics::{SpatialFilter, cast_ray, teleport};
use tungsten::core::{Entity, EventCursor, EventQueue, Position, StagedLoad, Vec2};
use tungsten::kit::sim::add_delta;
use tungsten::kit::{
    AbilityUsed, AttackTokens, DamagePart, DamageRequest, Damaged, Effects, Health, Stats, Tags,
    Used, kill, reservation_of, use_ability,
};
use tungsten::testing::UiHarness;

use super::skills::{Watch, famish, press, set};
use super::{
    at, bystander, foe, hale, harness, mend, player_entity, quiet_site, start, stat, step_until,
    tagged, to_site, value,
};

/// Him on the site by day with no foe but the test's.
fn out() -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    harness
}

fn point(harness: &UiHarness, of: Entity) -> Vec2 {
    harness.world().get::<Position>(of).expect("a body").0
}

/// Whether a wall stands between `from` and `to`.
fn walled(harness: &UiHarness, from: Vec2, to: Vec2) -> bool {
    let walls = SpatialFilter::new().with_bodies(false);
    let way = to - from;
    cast_ray(harness.world(), from, way, way.length(), &walls).is_some()
}

/// The middle of the site's first block.
fn block(harness: &UiHarness) -> Vec2 {
    let rooms = harness.world().resource::<RoomRegistry>();
    let room = rooms.room(YARD).expect("the site");
    let block = room
        .shapes
        .iter()
        .find(|shape| shape.id == format!("{BLOCK}_0"));
    let [x, y, w, h] = block.and_then(|block| block.rect).expect("a block");
    let half = Vec2::new(w as f32, h as f32) * 0.5;
    SITES_AT + (Vec2::new(x as f32, y as f32) + half) * 32.0
}

fn of(harness: &UiHarness, holder: Entity, stat: &str) -> f32 {
    let stats = harness.world().get::<Stats>(holder);
    stats.and_then(|stats| stats.get(stat)).expect("its stat")
}

#[test]
fn twelve_attackers_hold_to_their_tokens() {
    let mut harness = out();
    let sexton = player_entity(&harness);
    let kinds = [
        "starveling",
        "gleaner",
        "hush",
        "gloam",
        "starveling",
        "raider",
    ];
    let mut foes = Vec::new();
    for (n, kind) in kinds.into_iter().cycle().take(12).enumerate() {
        let off = Vec2::from_angle(n as f32 * std::f32::consts::TAU / 12.0) * 150.0;
        foes.push(foe(&mut harness, kind, off));
    }
    harness.step(30);
    let limits = BTreeMap::from([("melee", 2), ("ranged", 1), ("ring", 1)]);
    let mut most: BTreeMap<String, usize> = BTreeMap::new();
    let (mut idle, mut struck) = (0, HashMap::<Entity, u32>::new());
    let mut used = EventCursor::new();
    for frame in 0..1200 {
        mend(&mut harness);
        for foe in &foes {
            if frame % 60 == 0 {
                hale(&mut harness, *foe, 9.0);
            }
        }
        harness.step(1);
        let world = harness.world();
        let mut held: BTreeMap<String, usize> = BTreeMap::new();
        for (_, kind, _) in world
            .get::<AttackTokens>(sexton)
            .expect("his tokens")
            .held()
        {
            *held.entry(kind.to_owned()).or_default() += 1;
        }
        for (kind, count) in held {
            assert!(
                count <= limits[kind.as_str()],
                "frame {frame}: {count} {kind}"
            );
            let most = most.entry(kind).or_default();
            *most = (*most).max(count);
        }
        idle += foes
            .iter()
            .filter(|&&foe| reservation_of(world, foe).is_none())
            .count();
        // A gun or a blade raised is no blow yet.
        for used in used.read(world.resource::<EventQueue<AbilityUsed>>()) {
            if !["bead", "heft"].contains(&used.name.as_str()) {
                *struck.entry(used.entity).or_default() += 1;
            }
        }
    }
    println!(
        "most {most:?}, idle {idle} of {}, struck {:?}",
        1200 * 12,
        struck.values()
    );
    let want = limits
        .iter()
        .map(|(kind, most)| ((*kind).to_owned(), *most));
    assert_eq!(most, want.collect(), "each limit is reached");
    assert!(idle < 1200, "{idle}: a foe stands with nothing to do");
    let turns = foes.iter().filter(|foe| struck.contains_key(foe)).count();
    assert_eq!(turns, 12, "each strikes in its turn");
}

#[test]
fn a_level_and_a_rank_make_a_foe_harder() {
    let mut harness = out();
    let plain = foe(&mut harness, "starveling", Vec2::new(200.0, 0.0));
    harness.step(1);
    assert_eq!(of(&harness, plain, "max_health"), 3.0);
    assert_eq!(of(&harness, plain, "damage_dealt"), 1.0);
    let lay = |harness: &mut UiHarness, level: u64, rank: &str| {
        let text = format!(
            r#"{{ "extends": "starveling", "components": {{ "level": {{ "level": {level} }},
            "monster_rarity": {{ "rarity": "{rank}", "seed": "0x2a" }} }} }}"#
        );
        let path = std::env::temp_dir().join(format!("sexton-{level}-{rank}.json"));
        std::fs::write(&path, text).expect("written");
        let mut staged = StagedLoad::new();
        staged.add_prefab("ranked", &path).expect("it loads");
        staged.commit(harness.world_mut()).expect("it commits");
        let one = foe(harness, "ranked", Vec2::new(-200.0, 0.0));
        harness.step(2);
        let health = harness.world().get::<Health>(one).expect("its health");
        (health.current(), of(harness, one, "damage_dealt"), one)
    };
    let (life, hit, old) = lay(&mut harness, 4, "old");
    assert_eq!((life, (hit * 100.0).round()), (9.0, 133.0));
    assert!(tagged(&harness, old, "rarity.old"));
    let (life, hit, dire) = lay(&mut harness, 10, "dire");
    assert_eq!((life, hit), (30.0, 3.0));
    assert!(tagged(&harness, dire, "rarity.dire"));
}

#[test]
fn a_raider_spends_his_own_supply_and_then_his_flesh() {
    let mut harness = out();
    let raider = foe(&mut harness, "raider", Vec2::new(120.0, 0.0));
    harness
        .world_mut()
        .get_mut::<Stats>(raider)
        .expect("his")
        .set_base("supply", 2.0);
    let mut used = EventCursor::new();
    let mut turns: Vec<(String, f32, f32)> = Vec::new();
    // What it raised last, and when: he has half a second from the gun's
    // rising, and three tenths from the blade's.
    let mut raised = (String::new(), 0);
    for frame in 0..1500 {
        mend(&mut harness);
        hale(&mut harness, raider, 9.0);
        let before = ["supply", "stamina"].map(|fuel| of(&harness, raider, fuel));
        harness.step(1);
        let after = ["supply", "stamina"].map(|fuel| of(&harness, raider, fuel));
        let queue = harness.world().resource::<EventQueue<AbilityUsed>>();
        for used in used.read(queue).filter(|used| used.entity == raider) {
            let (from, least) = match used.name.as_str() {
                "gun" => ("bead", 30),
                "saw" => ("heft", 18),
                name => {
                    raised = (name.to_owned(), frame);
                    continue;
                }
            };
            assert_eq!(raised.0, from, "{turns:?}");
            assert!(
                frame - raised.1 >= least,
                "{from}: {} frames",
                frame - raised.1
            );
            let spent = [0, 1].map(|at| before[at] - after[at]);
            turns.push((used.name.clone(), spent[0], spent[1]));
        }
        if turns.iter().filter(|(name, ..)| name == "saw").count() == 2 {
            break;
        }
    }
    let names: Vec<&str> = turns.iter().map(|(name, ..)| name.as_str()).collect();
    assert_eq!(names, ["gun", "gun", "saw", "saw"], "{turns:?}");
    // What each burns is what his own does, of one no raider has worn.
    let mut watch = Watch::default();
    let mut harness = out();
    famish(&mut harness);
    set(&mut harness, "stamina", 10.0);
    let east = at(&harness) + Vec2::new(80.0, 0.0);
    let supply = value(&harness, player_entity(&harness), "supply");
    assert_eq!(press(&mut harness, &mut watch, "skill_gun", east), ["gun"]);
    let gun = supply - value(&harness, player_entity(&harness), "supply");
    assert_eq!(press(&mut harness, &mut watch, "skill_saw", east), ["saw"]);
    let saw = 10.0 - stat(&harness, "stamina");
    for (name, supply, stamina) in &turns {
        if name == "gun" {
            assert!(
                (f64::from(*supply) - gun).abs() < 1e-5 && gun == 1.0,
                "{turns:?}"
            );
        } else {
            // His flesh comes back by a fifth of a point a tick meanwhile.
            assert!((stamina - saw).abs() <= 0.21 && saw == 3.0, "{turns:?}");
        }
    }
}

/// Its blade is after his flesh as its gun is.
#[test]
fn a_raiders_blade_wounds_him_as_its_shot_does() {
    for kind in ["shot", "cut"] {
        let mut harness = out();
        let sexton = player_entity(&harness);
        for _ in 0..6 {
            let part = DamagePart::new(1.0).with_tags(Tags::new([kind]));
            DamageRequest::from_parts(sexton, [part]).apply(harness.world_mut());
            harness.step(2);
            mend(&mut harness);
        }
        let effects = harness.world().get::<Effects>(sexton).expect("his");
        let mut held = effects.instances();
        assert!(
            held.any(|held| held.effect().id() == Some("wound")),
            "{kind}"
        );
    }
}

/// A raider's skills are his own, and fall on the dead he raised as on him.
#[test]
fn a_raiders_shot_and_its_blade_fall_on_the_risen() {
    for (supply, kind) in [(6.0, "shot"), (0.0, "cut")] {
        let mut harness = out();
        let sexton = player_entity(&harness);
        let whole = stat(&harness, "max_health");
        let thrall = foe(&mut harness, "thrall", Vec2::new(160.0, 0.0));
        let raider = foe(&mut harness, "raider", Vec2::new(260.0, 0.0));
        hale(&mut harness, raider, 30.0);
        let stats = harness.world_mut().get_mut::<Stats>(raider);
        stats.expect("its stats").set_base("supply", supply);
        let mut hits = EventCursor::new();
        step_until(&mut harness, 600, kind, |harness| {
            let world = harness.world();
            let hits = hits.read(world.resource::<EventQueue<Damaged>>());
            let mut own = hits.filter(|hit| hit.entity == thrall && hit.amount > 0.0);
            own.any(|hit| hit.kinds.names(world).contains(&kind))
        });
        let his = harness.world().get::<Health>(sexton).expect("his");
        assert_eq!(his.current(), whole, "{kind}: it is the nearer one's");
    }
}

#[test]
fn a_neighbours_litany_costs_what_his_does() {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let person = bystander(&mut harness, "square");
    harness.step(1);
    let sexton = player_entity(&harness);
    let faith = |harness: &UiHarness, of: Entity| value(harness, of, "faith");
    for one in [person, sexton] {
        let by = 0.6 - faith(&harness, one);
        assert!(add_delta(harness.world_mut(), one, "faith", by));
    }
    let tags = harness
        .world_mut()
        .get_mut::<Tags>(person)
        .expect("their tags");
    let _ = tags.insert("trait.devout");
    harness.step(1);
    // Hurt, a devout neighbour prays; the hungry one does not.
    let hurt = |harness: &mut UiHarness, kind: &str| {
        let part = DamagePart::new(1.0).with_tags(Tags::new([kind]));
        DamageRequest::from_parts(person, [part]).apply(harness.world_mut());
        harness.step(3);
    };
    hurt(&mut harness, "hunger");
    assert!((faith(&harness, person) - 0.6).abs() < 1e-3);
    hurt(&mut harness, "claw");
    assert!((faith(&harness, person) - 0.35).abs() < 1e-3);
    assert_eq!(
        use_ability(harness.world_mut(), sexton, "litany"),
        Used::Used
    );
    harness.step(1);
    assert!((faith(&harness, sexton) - 0.35).abs() < 1e-3);
}

#[test]
fn a_band_that_has_lost_two_breaks() {
    let mut harness = out();
    let offs = [
        Vec2::new(150.0, 0.0),
        Vec2::new(150.0, 60.0),
        Vec2::new(150.0, -60.0),
    ];
    let band = offs.map(|off| foe(&mut harness, "raider", off));
    harness.step(60);
    assert!(!tagged(&harness, band[2], "state.routed"));
    kill(harness.world_mut(), band[0]);
    harness.step(5);
    assert!(!tagged(&harness, band[2], "state.routed"), "one is not two");
    kill(harness.world_mut(), band[1]);
    harness.step(5);
    assert!(tagged(&harness, band[2], "state.routed"));
    let from = point(&harness, band[2]).distance(at(&harness));
    let mut used = EventCursor::new();
    let _ = used
        .read(harness.world().resource::<EventQueue<AbilityUsed>>())
        .count();
    harness.step(150);
    let to = point(&harness, band[2]).distance(at(&harness));
    assert!(to > from + 80.0, "{from} to {to}: it runs");
    let queue = harness.world().resource::<EventQueue<AbilityUsed>>();
    assert_eq!(
        used.read(queue)
            .filter(|used| used.entity == band[2])
            .count(),
        0
    );
}

/// The last of a band breaks, of two as of three, as the site lays them.
#[test]
fn the_last_of_a_band_breaks_whatever_its_size() {
    for (threat, size) in [(0, 2), (2, 3)] {
        let mut harness = harness();
        start(&mut harness);
        // The first day's site on a seed of the test's own, raiders out: his
        // departure keeps it.
        let seed = 1 << 4 | 4 | threat;
        let laid = harness.world_mut().generate_rooms(GENERATOR, seed, PREFIX);
        laid.expect("it lays");
        to_site(&mut harness);
        harness.step(30);
        let mut band = Vec::new();
        for (one, tags) in harness.world().query::<(Entity, &Tags)>() {
            if tags.has("kind.raider") {
                band.push(one);
            }
        }
        assert_eq!(band.len(), size);
        let last = band.pop().expect("one");
        for (lost, one) in band.into_iter().enumerate() {
            assert!(!tagged(&harness, last, "state.routed"), "{lost} of {size}");
            kill(harness.world_mut(), one);
            harness.step(5);
        }
        assert!(tagged(&harness, last, "state.routed"), "the last of {size}");
    }
}

#[test]
fn a_raider_reloads_behind_what_stands_there() {
    let mut harness = harness();
    start(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    // By one of the site's own blocks, him 110 px off it and to one side, so
    // that no cover there lies on the edge of what the block hides from him.
    let block = block(&harness);
    let sexton = player_entity(&harness);
    teleport(harness.world_mut(), sexton, block - Vec2::new(120.0, 20.0));
    harness.step(1);
    let raider = foe(&mut harness, "raider", Vec2::new(120.0, 80.0));
    let (mut used, mut shots, mut hidden) = (EventCursor::new(), 0, 0);
    let mut reloads = 0;
    for _ in 0..1200 {
        mend(&mut harness);
        hale(&mut harness, raider, 9.0);
        harness.step(1);
        let world = harness.world();
        let queue = world.resource::<EventQueue<AbilityUsed>>();
        shots += used
            .read(queue)
            .filter(|used| used.entity == raider && used.name == "gun")
            .count();
        if of(&harness, raider, "reload") > 0.0 {
            reloads += 1;
            hidden += usize::from(walled(&harness, at(&harness), point(&harness, raider)));
        }
    }
    assert!(shots >= 3, "{shots}: it comes out again");
    assert!(
        reloads > 60 && hidden * 3 >= reloads,
        "{hidden} of {reloads}"
    );
}
