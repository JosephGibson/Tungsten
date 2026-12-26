//! The grafts: what one is drawn from and what it does, the relics among
//! them, his power, their wear and heat, the bodies they come from, the
//! slab's work and what is left where one came off, the light that is one of
//! them, and what the town and the HUD make of it.

use example_04_sexton::features::graft::slab::{self};
use example_04_sexton::features::graft::{self, SLOTS};
use tungsten::core::assets::data::StagedLoad;
use tungsten::kit::build::ItemRoll;
use tungsten::kit::sim::Body;
use tungsten::kit::{
    DamagePart, DamageRequest, Effects, Item, KitRng, built, give_item, inventory, take,
};

use super::*;

/// The bases by the part each is made for.
const BASES: [(&str, &[&str]); 4] = [
    ("head", &["two_lenses", "lit_eye", "choir_ear"]),
    ("torso", &["bellows_lung", "plated_ribs", "cooling_frame"]),
    (
        "arm",
        &[
            "iron_arm",
            "breech_arm",
            "quick_hand",
            "grave_hand",
            "hook_arm",
        ],
    ),
    ("leg", &["iron_shin", "piston_leg", "braced_leg", "stilt"]),
];

/// A common graft of `base` drawn for `traits` on `seed`.
fn graft(harness: &mut UiHarness, base: &str, traits: &[&str], seed: u64) -> Item {
    let roll = ItemRoll::new(1).with_base(base).with_rarity("common");
    let roll = roll.with_carried(traits.iter().map(|name| format!("trait.{name}")));
    graft::rolled(harness.world_mut(), seed, &roll).expect("a graft")
}

fn affixes(item: &Item) -> Vec<&str> {
    item.affixes().iter().map(|affix| affix.id()).collect()
}

fn benched(harness: &UiHarness) -> Vec<Item> {
    let bag = inventory(harness.world(), player_entity(harness)).expect("his bench");
    bag.cells().flatten().cloned().collect()
}

fn worn(harness: &UiHarness, slot: &str) -> Option<Item> {
    let bag = inventory(harness.world(), player_entity(harness)).expect("his slots");
    bag.worn(slot).cloned()
}

/// Lays `item` on his bench; its uid there.
fn lay(harness: &mut UiHarness, item: Item) -> u32 {
    let sexton = player_entity(harness);
    let had: Vec<u32> = benched(harness).iter().map(Item::uid).collect();
    give_item(harness.world_mut(), sexton, item).expect("room");
    let mut now = benched(harness).into_iter().map(|item| item.uid());
    now.find(|uid| !had.contains(uid)).expect("it")
}

/// Puts the bench's graft of `uid` on him with no hours: whether it fits.
fn put_on(harness: &mut UiHarness, uid: u32, slot: &str) -> bool {
    let sexton = player_entity(harness);
    let bag = inventory(harness.world(), sexton).expect("his bench");
    let cell = bag
        .cells()
        .position(|cell| cell.is_some_and(|item| item.uid() == uid));
    slab::put_on(harness.world_mut(), sexton, cell.expect("its cell"), slot)
}

/// Lays a graft on his bench; its uid.
fn bench(harness: &mut UiHarness, base: &str, traits: &[&str]) -> u32 {
    let item = graft(harness, base, traits, 7);
    lay(harness, item)
}

/// Puts a graft on him with no hours: whether it fits.
fn wear(harness: &mut UiHarness, base: &str, traits: &[&str], slot: &str) -> bool {
    let uid = bench(harness, base, traits);
    put_on(harness, uid, slot)
}

/// Sets each of his named stats, and steps once.
fn set(harness: &mut UiHarness, stats: &[(&str, f64)]) {
    let sexton = player_entity(harness);
    for (stat, to) in stats {
        set_value(harness, sexton, stat, *to);
    }
    harness.step(1);
}

fn started() -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    harness.step(3);
    harness
}

/// How many wounds are open at the body's site `at`.
fn wounds(harness: &UiHarness, at: &str) -> usize {
    let sexton = player_entity(harness);
    let effects = harness.world().get::<Effects>(sexton).unwrap();
    let running: Vec<u64> = effects.instances().map(|it| it.serial()).collect();
    let body = harness.world().get::<Body>(sexton).unwrap();
    let here = body
        .sited()
        .filter(|&(serial, site)| site == at && running.contains(&serial));
    here.count()
}

/// Hurts him `count` times by `kind`, a claw or a shot, for next to nothing,
/// his health kept.
fn hits(harness: &mut UiHarness, kind: &str, count: usize) {
    let sexton = player_entity(harness);
    for _ in 0..count {
        let part = DamagePart::new(0.001).with_tags(Tags::new([kind]));
        DamageRequest::from_parts(sexton, [part]).apply(harness.world_mut());
        harness.step(1);
        mend(harness);
    }
}

fn claws(harness: &mut UiHarness, count: usize) {
    hits(harness, "claw", count);
}

fn claws_until(harness: &mut UiHarness, site: &str) {
    for _ in 0..400 {
        if wounds(harness, site) > 0 {
            return;
        }
        claws(harness, 1);
    }
    panic!("no claw reaches {site}");
}

#[test]
fn a_graft_draws_its_donors_traits_on_a_fixed_seed() {
    let mut harness = started();
    let stream = |harness: &UiHarness| format!("{:?}", harness.world().get_resource::<KitRng>());
    let before = stream(&harness);
    let first = graft(&mut harness, "iron_shin", &["hardy"], 7);
    assert_eq!(affixes(&first), ["hardy_gift", "hardy_price"]);
    let again = graft(&mut harness, "iron_shin", &["hardy"], 7);
    assert_eq!(
        (again.seed(), again.affixes()),
        (first.seed(), first.affixes())
    );
    let mut own = 0;
    for seed in 0..60 {
        let drawn = graft(&mut harness, "iron_shin", &["hardy"], seed);
        let drawn = affixes(&drawn);
        let gift = drawn
            .iter()
            .find(|id| ["hardy_gift", "leg_make"].contains(id));
        assert!(
            drawn.len() == 2 && drawn.contains(&"hardy_price"),
            "{drawn:?}"
        );
        own += usize::from(gift == Some(&"hardy_gift"));
        assert!(gift.is_some(), "{drawn:?}");
    }
    assert!(
        (40..60).contains(&own),
        "the trait's gift before its make's: {own} of 60"
    );
    assert_eq!(stream(&harness), before, "the run's own stream stands");
}

#[test]
fn every_base_fits_its_part_and_has_its_price() {
    assert_eq!(
        BASES.iter().map(|(_, bases)| bases.len()).sum::<usize>(),
        15
    );
    let mut harness = started();
    keep(&mut harness);
    set(&mut harness, &[("supply", 12.0)]);
    for (part, bases) in BASES {
        for base in bases {
            for (slot, _) in SLOTS {
                let fits = slot.split('_').next() == Some(part);
                assert_eq!(
                    wear(&mut harness, base, &["hardy"], slot),
                    fits,
                    "{base} at {slot}"
                );
                let sexton = player_entity(&harness);
                for item in benched(&harness) {
                    take(harness.world_mut(), sexton, item.base(), 1);
                }
                if !fits {
                    continue;
                }
                let made = built(harness.world(), &worn(&harness, slot).unwrap()).expect("built");
                let own = built(harness.world(), &Item::new(*base)).expect("built");
                let last = own.lines().last().and_then(|line| line.as_stat());
                assert_eq!(last.map(|(stat, _)| stat), Some("draw"), "{base}");
                assert!(own.lines().len() == 3 && made.lines().len() == 5, "{base}");
            }
        }
    }
    harness.step(1);
    assert!(
        (0.1..0.35).contains(&stat(&harness, "draw")),
        "{}",
        stat(&harness, "draw")
    );
}

/// Loads `file` of the fixtures as the `kind`'s `id`, in no Rust and in no
/// manifest.
fn load(harness: &mut UiHarness, kind: &str, id: &str, file: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut staged = StagedLoad::new();
    staged
        .add_data(harness.world(), kind, id, path.join(file))
        .expect("it loads");
    staged.commit(harness.world_mut()).expect("it commits");
}

/// A base is a file.
#[test]
fn a_sixteenth_base_loads_from_a_file_and_is_worn() {
    let mut harness = started();
    load(&mut harness, "item_bases", "tin_ear", "graft.json");
    let was = stat(&harness, "mood_target");
    assert!(wear(&mut harness, "tin_ear", &["hardy"], "head"));
    harness.step(2);
    assert!((stat(&harness, "mood_target") - was - 0.05).abs() < 1e-5);
}

#[test]
fn machine_takes_no_wound_and_drops_the_fleshs() {
    let mut harness = started();
    keep(&mut harness);
    claws_until(&mut harness, "leg.left");
    assert!(stat(&harness, "move_speed") < 168.0);
    assert!(wear(&mut harness, "iron_shin", &[], "leg_left"));
    harness.step(2);
    assert_eq!(
        wounds(&harness, "leg.left"),
        0,
        "the flesh went, its wound with it"
    );
    let flesh_alone = |harness: &mut UiHarness, kind: &str| {
        hits(harness, kind, 200);
        for (_, site) in SLOTS {
            let hurt = wounds(harness, site) > 0;
            assert_eq!(hurt, site != "leg.left", "{site} by a {kind}");
        }
    };
    flesh_alone(&mut harness, "claw");
    let mut harness = started();
    keep(&mut harness);
    assert!(wear(&mut harness, "iron_shin", &[], "leg_left"));
    flesh_alone(&mut harness, "shot");
}
