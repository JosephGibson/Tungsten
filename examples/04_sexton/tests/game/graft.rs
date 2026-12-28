//! The grafts: what one is drawn from and what it does, the relics among
//! them, his power, their wear and heat, the bodies they come from, the
//! slab's work and what is left where one came off, the light that is one of
//! them, and what the town and the HUD make of it.

use std::collections::BTreeSet;

use example_04_sexton::features::dead::{HOLD, Lays, lays};
use example_04_sexton::features::graft::slab::{self, Why};
use example_04_sexton::features::graft::{self, Deed, Donor, GONE, OPEN, Operation, SLOTS, State};
use example_04_sexton::features::hud::{marks, prompt::offer};
use example_04_sexton::features::law::eye::EYE;
use example_04_sexton::features::trip::SITES_AT;
use example_04_sexton::features::{harm, parish, people, site, skills, spiral};
use example_04_sexton::save::{self, SaveGame};
use tungsten::core::assets::data::StagedLoad;
use tungsten::core::components::Light;
use tungsten::core::lighting::light_level;
use tungsten::core::{AnimationState, DataRef, SaveSlots};
use tungsten::kit::build::ItemRoll;
use tungsten::kit::sim::Body;
use tungsten::kit::{
    Cues, DamagePart, DamageRequest, EffectRequest, Effects, GroundItem, Health, Hold, Inventory,
    Item, ItemPlace, KitRng, Navigator, Perception, Source, TagFilter, built, carried_by, carry,
    give_item, inventory, kill, opinion, take,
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

/// Each relic with its base and a slot it fits.
const RELICS: [(&str, &str, &str); 4] = [
    ("widows_eye", "lit_eye", "head"),
    ("martyrs_ribs", "plated_ribs", "torso"),
    ("hangmans_arm", "hook_arm", "arm_left"),
    ("pilgrims_leg", "stilt", "leg_right"),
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
pub(super) fn wear(harness: &mut UiHarness, base: &str, traits: &[&str], slot: &str) -> bool {
    let uid = bench(harness, base, traits);
    put_on(harness, uid, slot)
}

/// Puts the relic of `name` on him with no hours, at the slot it has in
/// [`RELICS`].
fn wear_relic(harness: &mut UiHarness, name: &str) {
    let (_, _, slot) = RELICS.into_iter().find(|it| it.0 == name).expect("one");
    wear_relic_at(harness, name, slot);
}

fn wear_relic_at(harness: &mut UiHarness, name: &str, slot: &str) {
    let (_, base, _) = RELICS.into_iter().find(|it| it.0 == name).expect("one");
    let roll = ItemRoll::new(1).with_base(base).with_rarity("relic");
    let item = graft::rolled(harness.world_mut(), 7, &roll).expect("a graft");
    assert_eq!(item.unique().map(|(name, _)| name), Some(name));
    let uid = lay(harness, item);
    assert!(put_on(harness, uid, slot), "{name} at {slot}");
}

/// Takes the graft at `slot` off him with no hours.
fn take_off(harness: &mut UiHarness, slot: &str) -> bool {
    let sexton = player_entity(harness);
    slab::take_off(harness.world_mut(), sexton, slot)
}

/// The base of what is left where a graft came off `slot`.
fn gone(harness: &UiHarness, slot: &str) -> Option<String> {
    let gone = graft::gone(harness.world(), player_entity(harness), slot);
    gone.map(|gone| gone.base().to_owned())
}

fn state(harness: &UiHarness, slot: &str) -> Option<State> {
    graft::state(harness.world(), player_entity(harness), slot)
}

/// How much of its use the graft at `slot` has left.
fn left(harness: &UiHarness, slot: &str) -> f64 {
    let item = worn(harness, slot).expect("a graft");
    graft::left(harness.world(), &item, sim_clock(harness).now())
}

/// Sets each of his named stats, and steps once.
fn set(harness: &mut UiHarness, stats: &[(&str, f64)]) {
    let sexton = player_entity(harness);
    for (stat, to) in stats {
        set_value(harness, sexton, stat, *to);
    }
    harness.step(1);
}

pub(super) fn at_slab(harness: &mut UiHarness) {
    let slab = slab::slab(harness.world()).expect("the slab");
    let to = harness.world().get::<Transform>(slab).unwrap().position + Vec2::new(0.0, 20.0);
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, to);
    harness.step(2);
    assert!(slab::at(harness.world()));
}

/// A foe of `prefab` far off that does nothing, with a save ID.
fn saved_foe(harness: &mut UiHarness, prefab: &str) -> Entity {
    let world = harness.world_mut();
    let foe = world.prepare_prefab(prefab, Vec2::ZERO).expect("a foe");
    let foe = foe.saved(world, Some(TOWN)).spawn(world);
    world.remove_component::<Mind>(foe);
    foe
}

/// One of the town, dead by the slab: the body's save ID, the body, and who
/// they were.
pub(super) fn dead_by_the_slab(harness: &mut UiHarness) -> (u64, Entity, Townsperson) {
    let (_, person) = townspeople(harness.world())[0];
    let who = harness.world().get::<Townsperson>(person).unwrap().clone();
    let slab = slab::slab(harness.world()).expect("the slab");
    let spot = harness.world().get::<Transform>(slab).unwrap().position;
    teleport(harness.world_mut(), person, spot + Vec2::new(16.0, 10.0));
    kill(harness.world_mut(), person);
    harness.step(40);
    at_slab(harness);
    let waiting = slab::waiting(harness.world());
    assert_eq!(waiting.len(), 1);
    (waiting[0].0, waiting[0].1, who)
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

/// A roll as a raider's drop makes it.
fn salvage() -> ItemRoll {
    ItemRoll::new(1)
        .with_tags(TagFilter::new().all(["graft"]))
        .with_rarity("relic")
        .with_carried(["past.mill", "past.war", "past.road"])
}

/// A raider's graft whose base has a relic is that relic, on the ground and
/// on his bench; the dead of the town give none, and a new one is a file.
#[test]
fn a_relic_is_found_on_raiders_alone_and_a_fifth_loads_from_a_file() {
    let mut harness = started();
    let roll = |harness: &mut UiHarness, roll: &ItemRoll| -> Vec<Item> {
        let rolls = 0..300;
        rolls
            .map(|seed| graft::rolled(harness.world_mut(), seed, roll).expect("a graft"))
            .collect()
    };
    let relic = |item: &Item| item.unique().map(|(name, _)| name.to_owned());
    let found = roll(&mut harness, &salvage());
    for item in &found {
        let own = RELICS.iter().find(|(_, base, _)| *base == item.base());
        let own = own.map(|(name, ..)| (*name).to_owned());
        assert_eq!(relic(item), own, "{item:?}");
        let (rarity, lines) = if own.is_some() {
            ("relic", 0)
        } else {
            ("salvaged", 2)
        };
        assert_eq!((item.rarity(), item.affixes().len()), (rarity, lines));
    }
    let count = found.iter().filter(|item| relic(item).is_some()).count();
    assert!((60..100).contains(&count), "four bases of fifteen: {count}");
    let dead = ItemRoll::new(1)
        .with_tags(TagFilter::new().all(["graft"]))
        .with_carried(["trait.hardy", "trait.sour"]);
    let dead = roll(&mut harness, &dead);
    assert!(dead.iter().all(|item| relic(item).is_none()));
    // Nor does any body of the town's, on a relic's base either.
    let mut town = started();
    for (_, person) in townspeople(town.world()) {
        kill(town.world_mut(), person);
    }
    town.step(40);
    let bodies = town.world().query::<(&Donor, &Inventory)>();
    let give: Vec<Item> = bodies.filter_map(|(_, bag)| bag.cell(0).cloned()).collect();
    let on = |item: &Item| RELICS.iter().any(|(_, base, _)| *base == item.base());
    assert!(give.iter().any(on), "{give:?}");
    assert!(give.iter().all(|item| relic(item).is_none()), "{give:?}");

    to_site(&mut harness);
    quiet_site(&mut harness);
    let sexton = player_entity(&harness);
    let drops = (0..20).any(|_| {
        let item = fell(&mut harness).1;
        assert_eq!(benched(&harness), std::slice::from_ref(&item));
        assert_eq!(take(harness.world_mut(), sexton, item.base(), 1), 1);
        relic(&item).is_some()
    });
    assert!(drops, "a raider's own drop");

    let was = stat(&harness, "max_stamina");
    load(&mut harness, "uniques", "ferrymans_shin", "relic.json");
    let shin = salvage().with_base("iron_shin");
    let item = graft::rolled(harness.world_mut(), 1, &shin).expect("a graft");
    assert_eq!(relic(&item).as_deref(), Some("ferrymans_shin"));
    let uid = lay(&mut harness, item);
    assert!(put_on(&mut harness, uid, "leg_left"));
    harness.step(2);
    assert!((stat(&harness, "max_stamina") - was - 6.0).abs() < 1e-5);
}

/// Hurts him by `by`, his armour and dodging aside.
fn hurt(harness: &mut UiHarness, by: f32) {
    let sexton = player_entity(harness);
    mend(harness);
    let health = |harness: &UiHarness| health(harness);
    let to = health(harness) - by;
    for _ in 0..40 {
        let left = health(harness) - to;
        if left <= 1e-3 {
            return;
        }
        DamageRequest::new(sexton, left).apply(harness.world_mut());
        harness.step(30);
    }
    panic!("he is at {}, not {to}", health(harness));
}

fn health(harness: &UiHarness) -> f32 {
    let health = harness.world().get::<Health>(player_entity(harness));
    health.expect("his health").current()
}

/// Has him kill a starveling with his `skill`.
fn kills(harness: &mut UiHarness, skill: &str) {
    cuts_down(harness, "starveling", skill);
}

/// Has him kill one of `prefab` with his `skill`, as many uses as it takes. It
/// drops nothing, since salvage would fill his supply.
fn cuts_down(harness: &mut UiHarness, prefab: &str, skill: &str) {
    let off = Vec2::new(24.0, 0.0);
    let foe = foe(harness, prefab, off);
    harness.world_mut().remove_component::<Mind>(foe);
    harness.world_mut().remove_component::<Cues>(foe);
    for _ in 0..10 {
        let on = at(harness) + off;
        let on = Value::from_iter([("at", vec![on.x, on.y])]);
        let on = probe(harness, "view", on);
        let axis = |i: usize| on["screen"][i].as_f64().expect("a point") as f32;
        harness.harness_mut().set_cursor(axis(0), axis(1));
        harness.step(1);
        harness.tap_action(skill);
        harness.step(45);
        let left = harness.world().get::<Health>(foe);
        if left.is_none_or(Health::is_dead) {
            return;
        }
    }
    panic!("the {prefab} stands");
}

/// What each relic does that no other graft can, and that it does not with
/// its power gone.
#[test]
fn each_relic_does_what_no_other_graft_can_while_it_has_power() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    set(&mut harness, &[("supply", 9.0)]);
    // The widow's eye is lit for a minute and more with no heat, brighter.
    let heat = |harness: &UiHarness| {
        let effects = harness.world().get::<Effects>(sexton).unwrap();
        effects.intensity("heat_head").unwrap_or(0.0)
    };
    wear(&mut harness, "lit_eye", &["hardy"], "head");
    harness.step(300);
    assert!(heat(&harness) > 0.03, "{}", heat(&harness));
    graft::cool(harness.world_mut());
    wear_relic(&mut harness, "widows_eye");
    harness.step(300);
    assert_eq!(
        (heat(&harness), state(&harness, "head")),
        (0.0, Some(State::Sound))
    );
    assert!((1.2..=1.4).contains(&stat(&harness, "glow")));

    // The hangman's arm heals him by each foe he kills, no more than whole.
    hurt(&mut harness, 2.0);
    let had = health(&harness);
    kills(&mut harness, "skill_saw");
    assert_eq!(health(&harness), had, "a kill alone heals nothing");
    wear_relic(&mut harness, "hangmans_arm");
    let by = [("skill_saw", 1.0), ("skill_gun", 2.0), ("skill_saw", 2.0)];
    for (skill, heals) in by {
        kills(&mut harness, skill);
        assert!((health(&harness) - had - heals).abs() < 1e-3, "{skill}");
    }
    hurt(&mut harness, 2.0);
    let had = health(&harness);
    cuts_down(&mut harness, "thrall", "skill_saw");
    assert_eq!(health(&harness), had, "one he raised is no foe");

    // The martyr's ribs mend all that runs by each: one too hot, and one that
    // fails, which is sound again; never one that has seized.
    wear(&mut harness, "iron_shin", &["hardy"], "leg_left");
    wear(&mut harness, "braced_leg", &["idle"], "leg_right");
    let wears = |harness: &mut UiHarness| {
        for (slot, left) in [("head", 0.5), ("leg_left", 0.24), ("leg_right", 0.0)] {
            let at = ItemPlace::worn(slot);
            let now = sim_clock(harness).now();
            graft::wind(harness.world_mut(), sexton, &at, left, Some(now));
        }
        harness.step(2);
        graft::systems::warm(harness.world_mut(), sexton, "head", 3.0);
        harness.step(2);
        let states = ["head", "leg_left", "leg_right"].map(|slot| state(harness, slot));
        let are = [State::Hot, State::Failing, State::Seized].map(Some);
        assert_eq!(states, are);
        kills(harness, "skill_saw");
    };
    wears(&mut harness);
    assert!(left(&harness, "leg_left") < 0.24);
    graft::cool(harness.world_mut());
    wear_relic(&mut harness, "martyrs_ribs");
    wears(&mut harness);
    for (slot, was, is) in [("head", 0.5, State::Hot), ("leg_left", 0.24, State::Sound)] {
        let left = left(&harness, slot) - was;
        assert!((0.015..=0.04).contains(&left), "{slot}: {left}");
        assert_eq!(state(&harness, slot), Some(is), "{slot}");
    }
    assert_eq!(left(&harness, "leg_right"), 0.0);
    // A skip stops for the leg where it fails now, hours later than it had.
    let leg = |harness: &UiHarness| {
        let item = worn(harness, "leg_left").expect("the leg");
        (
            item.condition(),
            item.data(graft::SINCE).and_then(Value::as_u64),
        )
    };
    assert_eq!(leg(&harness).0, 1.0);
    let item = worn(&harness, "leg_left").expect("the leg");
    let fails = graft::reaches(harness.world(), &item, 0.25).expect("ahead");
    assert!(fails > sim_clock(&harness).now() + 3_600_000);
    spiral::pass(harness.world_mut(), fails + 60_000, &[]).expect("it runs");
    assert_eq!(leg(&harness), (0.5, Some(fails)));

    // With no power they do none of it.
    set(&mut harness, &[("supply", 2.0)]);
    harness.step(2);
    hurt(&mut harness, 2.0);
    let had = health(&harness);
    kills(&mut harness, "skill_saw");
    assert_eq!((health(&harness), stat(&harness, "glow")), (had, 0.0));
    let wore = left(&harness, "leg_left");
    kills(&mut harness, "skill_saw");
    assert_eq!(left(&harness, "leg_left"), wore);
}

/// A step's heat is the step's own, however many of them a frame has.
#[test]
fn a_lit_eye_heats_alike_at_any_frame_rate() {
    let after = |rate: u16| {
        let mut harness = started();
        keep(&mut harness);
        set(&mut harness, &[("supply", 9.0)]);
        wear(&mut harness, "lit_eye", &["hardy"], "head");
        harness.harness_mut().set_dt(1.0 / f32::from(rate));
        harness.step((5 * rate).into());
        let effects = harness.world().get::<Effects>(player_entity(&harness));
        effects.unwrap().intensity("heat_head").unwrap_or(0.0)
    };
    let heats = [30, 60, 144].map(after);
    let alike = |heat: &f32| (heat - heats[1]).abs() < 0.003;
    assert!(heats[1] > 0.03 && heats.iter().all(alike), "{heats:?}");
}

/// Each part comes cold out of its lock, so that a lit eye is dark for five
/// seconds after every hundred, and not after the first hundred alone.
#[test]
fn a_locks_end_takes_its_parts_heat() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    set(&mut harness, &[("supply", 9.0)]);
    wear(&mut harness, "lit_eye", &["hardy"], "head");
    for (slot, _) in SLOTS {
        EffectRequest::new(sexton, DataRef::by_id(format!("heat_{slot}")))
            .with_amount(1.0)
            .apply(harness.world_mut());
    }
    harness.step(2);
    let hot = |harness: &UiHarness| {
        let locked = |(slot, _): &&(&str, &str)| tagged(harness, sexton, &format!("hot.{slot}"));
        SLOTS.iter().filter(locked).count()
    };
    let heats = |harness: &UiHarness| {
        let effects = harness.world().get::<Effects>(sexton).unwrap();
        SLOTS.map(|(slot, _)| effects.intensity(&format!("heat_{slot}")).unwrap_or(0.0))
    };
    assert_eq!((hot(&harness), stat(&harness, "glow")), (6, 0.0));
    // A second lit again, and a hundredth of the way to the next.
    harness.step(360);
    let [head, rest @ ..] = heats(&harness);
    assert!((0.007..0.013).contains(&head), "{head}");
    assert_eq!((hot(&harness), rest), (0, [0.0; 5]));
}

#[test]
fn the_pilgrims_leg_shortens_the_road_until_its_power_goes() {
    let road = |legs: &[&str], supply: f64| {
        let mut harness = started();
        keep(&mut harness);
        for slot in legs {
            wear_relic_at(&mut harness, "pilgrims_leg", slot);
        }
        set(&mut harness, &[("supply", supply)]);
        harness.step(2);
        let from = sim_clock(&harness).now();
        to_site(&mut harness);
        (sim_clock(&harness).now() - from) as f64 / 3.6e6
    };
    // The third has its price of the road and no more.
    let one = ["leg_right"];
    let (own, short) = (road(&[], 6.0), road(&one, 6.0));
    let (dark, both) = (road(&one, 2.005), road(&["leg_right", "leg_left"], 6.0));
    assert!(
        (2.0..2.5).contains(&own),
        "{own}, with his walk to the gate"
    );
    let saves = own - short;
    assert!((0.8..1.3).contains(&saves), "{short} of {own}");
    assert!((dark - own).abs() < 0.05, "{dark} in the dark, of {own}");
    // Two of them are over the whole of it, and a quarter is always left.
    assert!((1.5..1.6).contains(&(own - both)), "{both} by two of {own}");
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

#[test]
fn without_supply_the_grafts_go_dark_at_the_roads_price_and_light_at_the_site() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    wear(&mut harness, "iron_shin", &["hardy"], "leg_left");
    wear(&mut harness, "bellows_lung", &["idle"], "torso");
    set(&mut harness, &[("supply", 2.4)]);
    harness.step(2);
    let reads =
        |harness: &UiHarness| ["move_speed", "max_stamina", "draw"].map(|name| stat(harness, name));
    let lit = reads(&harness);
    assert!(lit[0] > 168.0 && lit[1] >= 14.0 && lit[2] > 0.0, "{lit:?}");
    let at = graft::darkens(harness.world(), sexton).expect("a time");
    skip_hours(&mut harness, 12.0);
    assert!(at < sim_clock(&harness).now() && graft::dark(harness.world(), sexton));
    assert_eq!(reads(&harness), [168.0, 10.0, 0.0], "his own numbers");
    let kept = value(&harness, sexton, "supply");
    assert!(
        (2.0..2.02).contains(&kept),
        "the road's price stays: {kept}"
    );
    set(&mut harness, &[("supply", 4.0)]);
    harness.step(2);
    assert_eq!(reads(&harness), lit);
    // The road paid, nothing is kept back, on the way there either.
    let gate = centre(&harness.world().resource::<Town>().gate);
    assert!(sexton::walk_to(harness.world_mut(), gate));
    step_until(&mut harness, 900, "the site", |harness| {
        assert!(!graft::dark(harness.world(), sexton), "lit all the way");
        room(harness).is_some() && !areas::changing(harness.world())
    });
    quiet_site(&mut harness);
    harness.step(3);
    assert!(value(&harness, sexton, "supply") < 2.0);
    assert_eq!(reads(&harness), lit);
}

/// Three grafts across the hour one of them fails and the hour they all go
/// dark, eight hours slept and the same ticked.
#[test]
fn hours_slept_leave_his_grafts_as_hours_ticked_do() {
    let run = |slept: bool| {
        let mut harness = started();
        keep(&mut harness);
        let sexton = player_entity(&harness);
        for (base, slot) in [
            ("iron_arm", "arm_right"),
            ("bellows_lung", "torso"),
            ("stilt", "leg_left"),
        ] {
            assert!(wear(&mut harness, base, &["hardy"], slot));
        }
        // The arm fails two hours in, and from there they draw less.
        let near = 0.25 + 2.0 / 192.0;
        let arm = ItemPlace::worn("arm_right");
        graft::wind(harness.world_mut(), sexton, &arm, near, None);
        set(&mut harness, &[("supply", 2.5)]);
        harness.step(2);
        let from = sim_clock(&harness).now();
        let said = graft::darkens(harness.world(), sexton).expect("a time");
        let had = left(&harness, "torso");
        let until = from + 8 * 3_600_000;
        if slept {
            spiral::pass(harness.world_mut(), until, &[]).expect("a skip");
        } else {
            tick_to(&mut harness, until);
        }
        harness.step(2);
        let states = SLOTS.map(|(slot, _)| state(&harness, slot));
        let shares = ["arm_right", "torso", "leg_left"].map(|slot| left(&harness, slot));
        // The lung ran sound until the dark, which came when it was said to.
        let ran = (had - shares[1]) * 192.0;
        let said = (said - from) as f64 / 3_600_000.0;
        assert!((ran - said).abs() < 0.01, "{ran} hours, {said} said");
        let stats = ["supply", "food", "rest", "mood", "faith", "corruption"];
        let stats = stats.map(|stat| value(&harness, sexton, stat));
        (
            states,
            stat(&harness, "move_speed"),
            [&shares[..], &stats[..]].concat(),
        )
    };
    let (ticked, slept) = std::thread::scope(|scope| {
        let ticked = scope.spawn(|| run(false));
        let slept = scope.spawn(|| run(true));
        (ticked.join().unwrap(), slept.join().unwrap())
    });
    assert_eq!(ticked.0[1], Some(State::Dark), "it crosses the dark");
    assert!(ticked.2[0] < 0.25, "and the arm its failing");
    assert_eq!((ticked.0, ticked.1), (slept.0, slept.1));
    for (a, b) in ticked.2[..3].iter().zip(&slept.2) {
        assert!((a - b).abs() < 1e-4, "{:?} and {:?}", ticked.2, slept.2);
    }
    for (a, b) in ticked.2.iter().zip(&slept.2) {
        assert!((a - b).abs() < 1e-3, "{:?} and {:?}", ticked.2, slept.2);
    }
}

#[test]
fn a_graft_wears_to_half_and_then_to_nothing() {
    let mut harness = started();
    keep(&mut harness);
    wear(&mut harness, "iron_shin", &[], "leg_left");
    harness.step(1);
    let whole = stat(&harness, "move_speed");
    let mut turns: Vec<(Option<State>, f32, f64)> = Vec::new();
    for _ in 0..34 {
        set(
            &mut harness,
            &[("food", 0.95), ("rest", 0.95), ("supply", 11.0)],
        );
        skip_hours(&mut harness, 6.0);
        let hours = (left(&harness, "leg_left") * 192.0).round();
        let now = (
            state(&harness, "leg_left"),
            stat(&harness, "move_speed"),
            hours,
        );
        if turns.last().is_none_or(|(state, ..)| *state != now.0) {
            turns.push(now);
        }
    }
    let states: Vec<_> = turns.iter().filter_map(|turn| turn.0).collect();
    assert_eq!(states, [State::Sound, State::Failing, State::Seized]);
    assert!(
        (turns[1].1 - (168.0 + (whole - 168.0) / 2.0)).abs() < 0.01,
        "half of it: {turns:?}"
    );
    assert!(
        (42.0..=48.0).contains(&turns[1].2),
        "a quarter left: {turns:?}"
    );
    assert_eq!((turns[2].1, turns[2].2), (168.0, 0.0));

    // One that seizes before what he has runs out never goes dark.
    let (sexton, shin) = (player_entity(&harness), ItemPlace::worn("leg_left"));
    graft::wind(harness.world_mut(), sexton, &shin, 2.0 / 192.0, None);
    set(&mut harness, &[("supply", 2.11)]);
    harness.step(2);
    assert_eq!(state(&harness, "leg_left"), Some(State::Failing));
    assert_eq!(graft::darkens(harness.world(), sexton), None);
    set(&mut harness, &[("supply", 2.04)]);
    harness.step(2);
    assert!(graft::darkens(harness.world(), sexton).is_some());
    // Nor does one that starts to fail while its heat locks it: it draws its
    // half again once it cools.
    let near = 0.25 + 10.0 * 4.8 / 3600.0 / 192.0;
    graft::wind(harness.world_mut(), sexton, &shin, near, None);
    graft::systems::warm(harness.world_mut(), sexton, "leg_left", 1.5);
    harness.step(20);
    assert_eq!(state(&harness, "leg_left"), Some(State::Hot));
    assert!(left(&harness, "leg_left") < 0.25);
    assert!(graft::darkens(harness.world(), sexton).is_some());

    // Where a skip stops for a change, the change is there: never a rounding
    // short of it, whatever whole milliseconds it ran before.
    let world = harness.world();
    let now = sim_clock(&harness).now();
    for ran in (1..1000).map(|step| f64::from(step) * 4800.0) {
        let item = Item::new("iron_shin")
            .with_data(graft::LEFT, 1.0 - ran / graft::hour_ms(world) / 192.0)
            .with_data(graft::SINCE, now as f64);
        for to in [0.25, 0.0] {
            let at = graft::reaches(world, &item, to).expect("it runs");
            assert!(graft::left(world, &item, at) <= to, "{to} after {ran} ms");
        }
    }
}

#[test]
fn heat_locks_a_part_and_refuses_its_skill() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    let fresh = |harness: &mut UiHarness| {
        let stats = harness.world_mut().get_mut::<Stats>(sexton).unwrap();
        stats.set_base("stamina", 10.0);
    };
    harness.harness_mut().set_cursor(700.0, 300.0);
    harness.step(1);
    let strike = |harness: &mut UiHarness, count: usize| {
        for _ in 0..count {
            fresh(harness);
            harness.tap_action("skill_saw");
            harness.step(24);
        }
    };
    strike(&mut harness, 8);
    assert!(
        !tagged(&harness, sexton, "hot.arm_right"),
        "flesh takes no heat"
    );
    wear(&mut harness, "iron_arm", &["hardy"], "arm_right");
    strike(&mut harness, 5);
    assert_eq!(state(&harness, "arm_right"), Some(State::Sound));
    strike(&mut harness, 1);
    assert_eq!(
        state(&harness, "arm_right"),
        Some(State::Hot),
        "at the sixth in a row"
    );
    harness.tap_action("skill_saw");
    harness.step(2);
    assert_eq!(
        skills::shown(harness.world()).as_deref(),
        Some("The saw: too hot")
    );
    harness.step(310);
    assert_eq!(
        state(&harness, "arm_right"),
        Some(State::Sound),
        "five seconds on"
    );
    strike(&mut harness, 5);
    assert_eq!(state(&harness, "arm_right"), Some(State::Sound));
    strike(&mut harness, 1);
    assert_eq!(
        state(&harness, "arm_right"),
        Some(State::Hot),
        "at the sixth again: a lock ends its part's heat"
    );

    // A sprint heats the leg that makes it, and out of breath he makes none.
    wear(&mut harness, "iron_shin", &["hardy"], "leg_left");
    let heat = |harness: &UiHarness| {
        let effects = harness.world().get::<Effects>(sexton).unwrap();
        effects.intensity("heat_leg_left").unwrap_or(0.0)
    };
    fresh(&mut harness);
    for key in ["move_down", "sprint"] {
        harness.harness_mut().press_action(key);
    }
    harness.step(40);
    let ran = heat(&harness);
    assert!(ran > 0.05, "{ran}");
    let stats = harness.world_mut().get_mut::<Stats>(sexton).unwrap();
    stats.set_base("stamina", 0.0);
    harness.step(40);
    assert!(tagged(&harness, sexton, "state.winded"));
    assert!(heat(&harness) < ran, "{ran} to {}", heat(&harness));
}

/// What one use of his `skill` takes of a foe before him.
fn blow(harness: &mut UiHarness, skill: &str) -> f32 {
    let off = Vec2::new(24.0, 0.0);
    let foe = foe(harness, "starveling", off);
    harness.world_mut().remove_component::<Mind>(foe);
    super::hale(harness, foe, 20.0);
    let on = at(harness) + off;
    let on = Value::from_iter([("at", vec![on.x, on.y])]);
    let on = probe(harness, "view", on);
    let axis = |i: usize| on["screen"][i].as_f64().expect("a point") as f32;
    harness.harness_mut().set_cursor(axis(0), axis(1));
    harness.step(1);
    harness.tap_action(skill);
    harness.step(45);
    let left = harness.world().get::<Health>(foe).expect("it stands");
    let took = 20.0 - left.current();
    harness.world_mut().despawn(foe);
    took
}

/// An iron arm's line is the saw's alone and a breech arm's the gun's: the
/// hit carries its skill's tag, and with the arm dark it is his own again.
#[test]
fn an_arm_strikes_harder_by_its_own_skill_alone_while_it_has_power() {
    let mut harness = started();
    keep(&mut harness);
    set(&mut harness, &[("supply", 11.0)]);
    let blows =
        |harness: &mut UiHarness| ["skill_saw", "skill_gun"].map(|skill| blow(harness, skill));
    assert_eq!(blows(&mut harness), [2.0, 2.0], "by his own arms");
    wear(&mut harness, "iron_arm", &["hardy"], "arm_right");
    assert_eq!(blows(&mut harness), [3.0, 2.0]);
    wear(&mut harness, "breech_arm", &["hardy"], "arm_left");
    assert_eq!(blows(&mut harness), [3.0, 3.0]);
    set(&mut harness, &[("supply", 2.0)]);
    harness.step(2);
    assert_eq!(blows(&mut harness), [2.0, 2.0], "with no power");
}

/// The game's seconds stand still in a skip, so it ends his heat as it starts.
#[test]
fn a_skip_cools_him() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    wear(&mut harness, "iron_arm", &["hardy"], "arm_right");
    let heat = |harness: &UiHarness| {
        let effects = harness.world().get::<Effects>(sexton).unwrap();
        let ids = effects.instances().filter_map(|it| it.effect().id());
        ids.filter(|id| id.starts_with("heat_") || id.starts_with("hot_"))
            .count()
    };
    let mut drew = Vec::new();
    for (amount, state_then) in [(0.8, State::Sound), (1.0, State::Hot)] {
        graft::systems::warm(harness.world_mut(), sexton, "arm_right", amount);
        harness.step(2);
        assert_eq!(
            (heat(&harness) > 0, state(&harness, "arm_right")),
            (true, Some(state_then))
        );
        let had = value(&harness, sexton, "supply");
        skip_hours(&mut harness, 2.0);
        assert_eq!(
            (heat(&harness), state(&harness, "arm_right")),
            (0, Some(State::Sound))
        );
        drew.push(had - value(&harness, sexton, "supply"));
    }
    // One locked as the hours begin runs through them as one that was not.
    assert!(
        drew[0] > 0.09 && (drew[0] - drew[1]).abs() < 1e-3,
        "{drew:?}"
    );
}

#[test]
fn each_body_carries_who_it_was_and_the_graft_it_would_give() {
    let mut harness = started();
    let all = townspeople(harness.world());
    let was = |person: Entity| harness.world().get::<Townsperson>(person).unwrap().clone();
    let who: Vec<Townsperson> = all.iter().map(|&(_, person)| was(person)).collect();
    let stream = |harness: &UiHarness| format!("{:?}", harness.world().get_resource::<KitRng>());
    let before = stream(&harness);
    for (_, person) in &all {
        kill(harness.world_mut(), *person);
    }
    harness.step(40);
    assert_eq!(stream(&harness), before, "the run's own stream stands");
    let world = harness.world();
    let mut bodies = 0;
    for (donor, bag, tags) in world.query::<(&Donor, &Inventory, &Tags)>() {
        bodies += 1;
        assert!(tags.has("remains.known"), "no rite raises {donor:?}");
        let was = who.iter().find(|who| Some(who.name()) == donor.name);
        let was = was.expect("one of them");
        assert_eq!((&was.post, &was.traits), (&donor.post, &donor.traits));
        let item = bag.cell(0).expect("the graft it would give");
        let said = |name: &str| item.data(name).and_then(Value::as_str);
        assert_eq!(
            (said("donor"), said("post")),
            (donor.name.as_deref(), was.post.as_deref())
        );
        let of: Vec<&str> = affixes(item)
            .iter()
            .filter_map(|id| Some(id.rsplit_once('_')?.0))
            .collect();
        let theirs = |of: &str| donor.traits.iter().any(|held| held == of);
        let make = |of: &str| BASES.iter().any(|(part, _)| *part == of);
        assert!(of.iter().any(|of| theirs(of)), "{of:?} of {donor:?}");
        assert!(
            of.iter().all(|of| theirs(of) || make(of)),
            "{of:?} of {donor:?}"
        );
    }
    assert_eq!(bodies, all.len());

    // A stranger is one trait and no name, the same whenever he is looked at
    // and another on another day, though the day's site gives him the same
    // save ID.
    let raider = saved_foe(&mut harness, "raider");
    let mut on = |day: u32| {
        site::prepare(harness.world_mut(), day).expect("the day's site");
        let body = body_at(&mut harness, Vec2::new(200.0, 200.0));
        harness.world_mut().insert(body, Source::new(raider));
        let before = stream(&harness);
        harness.step(1);
        assert_eq!(stream(&harness), before, "the run's own stream stands");
        let donor = harness.world().get::<Donor>(body).expect("who it was");
        assert_eq!((&donor.name, &donor.post), (&None, &None));
        assert!(!tagged(&harness, body, "remains.known"));
        let [held] = &donor.traits[..] else {
            panic!("one trait: {donor:?}");
        };
        let bag = harness.world().get::<Inventory>(body).expect("its bag");
        let item = bag.cell(0).expect("the graft it would give");
        assert_eq!(item.data("donor"), None);
        let is = format!("{held} {} {:?}", item.base(), item.affixes());
        harness.world_mut().despawn(body);
        is
    };
    let first = on(1);
    assert_eq!(on(1), first);
    let days: BTreeSet<String> = (1..=6).map(on).collect();
    assert_eq!(days.len(), 6, "{days:?}");
}

#[test]
fn a_body_laid_by_the_slab_waits_and_elsewhere_feeds_the_engine() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    let engine = parish::engine(harness.world()).expect("the engine");
    let says = |harness: &UiHarness| offer(harness.world(), sexton).map(|offer| offer.deed);
    at_slab(&mut harness);
    harness.step(3);
    assert_eq!(says(&harness).as_deref(), Some("Open the slab"));
    let (chapel, square) = (
        town_place(&harness, "chapel"),
        town_place(&harness, "square"),
    );
    let slab = at(&harness);
    for (to, lies, words) in [
        (slab, Lays::Slab, "Lay it by the slab"),
        (chapel, Lays::Engine, "Render it for the engine"),
        (square, Lays::Down, "Lay it down"),
    ] {
        set_value(&mut harness, engine, "tallow", 4.0);
        teleport(harness.world_mut(), sexton, to);
        let body = body_at(&mut harness, to + Vec2::new(12.0, 6.0));
        harness.step(2);
        assert!(carry(harness.world_mut(), sexton, body, Hold::new(HOLD)));
        harness.step(2);
        assert_eq!(lays(harness.world(), sexton), lies);
        assert_eq!(says(&harness).as_deref(), Some(words));
        harness.tap_action("interact");
        harness.step(3);
        assert_eq!(carried_by(harness.world(), sexton), None, "{words}");
        let there = harness.world().get::<Donor>(body).is_some();
        assert_eq!(there, lies != Lays::Engine, "{words}");
        let waits = slab::waiting(harness.world())
            .iter()
            .any(|&(_, it)| it == body);
        assert_eq!(waits, lies == Lays::Slab, "{words}");
        let fed = value(&harness, engine, "tallow") - 4.0;
        assert_eq!(fed > 2.9, lies == Lays::Engine, "{words}: {fed}");
    }
    // What waits at the slab can still go to the engine whole.
    teleport(harness.world_mut(), sexton, slab);
    harness.step(2);
    let (id, _) = slab::waiting(harness.world())[0];
    set_value(&mut harness, engine, "tallow", 4.0);
    assert!(slab::feed(harness.world_mut(), id));
    harness.step(1);
    assert!((value(&harness, engine, "tallow") - 7.0).abs() < 0.01);
    assert!(slab::waiting(harness.world()).is_empty());
}

/// The grafts that lie on the ground.
fn on_the_ground(harness: &UiHarness) -> Vec<(Entity, Item)> {
    let drops = harness.world().query::<(Entity, &GroundItem)>();
    drops
        .map(|(drop, item)| (drop, item.item().clone()))
        .collect()
}

/// Kills a raider at the site and has him walk over the one graft it drops.
fn fell(harness: &mut UiHarness) -> (Entity, Item) {
    let raider = foe(harness, "raider", Vec2::new(60.0, 0.0));
    harness.step(1);
    kill(harness.world_mut(), raider);
    harness.step(40);
    let drops = on_the_ground(harness);
    let [(drop, item)] = &drops[..] else {
        panic!("one graft a raider: {drops:?}");
    };
    let spot = harness.world().get::<Transform>(*drop).unwrap().position;
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, spot);
    harness.step(4);
    (*drop, item.clone())
}

#[test]
fn a_raiders_graft_brings_its_past() {
    let mut harness = started();
    to_site(&mut harness);
    quiet_site(&mut harness);
    let sexton = player_entity(&harness);
    // The first of them that no relic stands for.
    let mut item = fell(&mut harness).1;
    for _ in 0..20 {
        assert_eq!(item.data("donor"), None);
        if item.unique().is_none() {
            break;
        }
        assert_eq!(item.rarity(), "relic");
        let base = item.base().to_owned();
        assert_eq!(take(harness.world_mut(), sexton, &base, 1), 1);
        item = fell(&mut harness).1;
    }
    assert_eq!(item.rarity(), "salvaged");
    let past = |id: &str| {
        ["mill_", "war_", "road_"]
            .iter()
            .any(|past| id.starts_with(past))
    };
    let made = |id: &str| id.ends_with("_make");
    assert!(affixes(&item).iter().any(|id| past(id)), "{item:?}");
    assert!(
        affixes(&item).iter().all(|id| past(id) || made(id)),
        "{item:?}"
    );
    assert_eq!(benched(&harness).len(), 1);
    assert_eq!(on_the_ground(&harness), []);
    // With no cell free the next stays where it fell until one is.
    for _ in 0..11 {
        bench(&mut harness, "stilt", &["sour"]);
    }
    let (drop, _) = fell(&mut harness);
    assert_eq!(on_the_ground(&harness).first().map(|it| it.0), Some(drop));
    assert_eq!(take(harness.world_mut(), sexton, "stilt", 1), 1);
    harness.step(4);
    assert_eq!(on_the_ground(&harness), []);
}

#[test]
fn a_raiders_graft_is_in_his_reach_by_the_walls() {
    let mut harness = started();
    to_site(&mut harness);
    quiet_site(&mut harness);
    let sexton = player_entity(&harness);
    // The ground's corner between the south and the east wall. Against the
    // one he takes it from beside the body, and in the corner from where the
    // body lay, once he has lifted it.
    let corner = SITES_AT + Vec2::splat(23.0 * 32.0);
    for (fell, stands, lifts) in [
        (Vec2::new(-560.0, -7.1), Vec2::new(-545.0, -8.1), false),
        (Vec2::new(-7.1, -7.1), Vec2::new(-8.1, -8.1), true),
    ] {
        let off = corner + fell - at(&harness);
        let raider = foe(&mut harness, "raider", off);
        kill(harness.world_mut(), raider);
        harness.step(40);
        assert_eq!(on_the_ground(&harness).len(), 1);
        if lifts {
            let lain = |world: &World| {
                let mut all = world.query::<(Entity, &Donor, &Transform)>();
                all.find(|it| it.2.position.distance(corner + fell) < 4.0)
                    .map(|it| it.0)
            };
            let body = lain(harness.world()).expect("the raider's body");
            assert!(carry(harness.world_mut(), sexton, body, Hold::new(HOLD)));
        }
        teleport(harness.world_mut(), sexton, corner + stands);
        harness.step(4);
        assert_eq!(on_the_ground(&harness), [], "{fell}");
    }
}

#[test]
fn surgery_through_a_skip_equips_at_its_end() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    let graft = bench(&mut harness, "iron_shin", &["hardy"]);
    let deed = Deed::Wear {
        slot: "leg_left".into(),
        graft,
    };
    assert_eq!(slab::may(harness.world(), &deed), Err(Why::Away));
    at_slab(&mut harness);
    set(&mut harness, &[("food", 0.95), ("rest", 0.95)]);
    let from = sim_clock(&harness).now();
    slab::begin(harness.world_mut(), deed).expect("it begins");
    assert_eq!(worn(&harness, "leg_left"), None, "not before its end");
    harness.step(3);
    let hours = (sim_clock(&harness).now() - from) as f64 / 3.6e6;
    assert!((48.0..48.05).contains(&hours), "{hours}");
    assert_eq!(
        worn(&harness, "leg_left").map(|item| item.uid()),
        Some(graft)
    );
    assert!(harness.world().get::<Operation>(sexton).is_none() && using(&harness).is_none());
    // On the slab he hungers at a sixth of his rate and tires at none.
    let (food, rest) = (
        value(&harness, sexton, "food"),
        value(&harness, sexton, "rest"),
    );
    assert!(
        (0.45..0.49).contains(&food) && rest >= 0.95,
        "food {food}, rest {rest}"
    );
}

#[test]
fn a_wake_keeps_the_hours_left_and_the_part_open() {
    let mut harness = started();
    keep(&mut harness);
    wear(&mut harness, "iron_arm", &["hardy"], "arm_right");
    let graft = bench(&mut harness, "hook_arm", &["sour"]);
    let deed = Deed::Wear {
        slot: "arm_right".into(),
        graft,
    };
    at_slab(&mut harness);
    set(&mut harness, &[("food", 0.21)]);
    slab::begin(harness.world_mut(), deed.clone()).expect("it begins");
    harness.step(3);
    let open = |harness: &UiHarness| {
        let open = harness.world().get::<Operation>(player_entity(harness));
        open.map(|open| open.left)
    };
    let hours = open(&harness).expect("hunger wakes him");
    assert!((10.0..24.0).contains(&hours), "{hours}");
    let other = Deed::Mend {
        slot: "arm_right".into(),
    };
    assert_eq!(slab::may(harness.world(), &other), Err(Why::Open));
    // Nor does this one go on before he has eaten: he would starve on it.
    assert_eq!(slab::may(harness.world(), &deed), Err(Why::Starving));
    harness.tap_action("skill_saw");
    harness.step(2);
    assert_eq!(
        skills::shown(harness.world()).as_deref(),
        Some("The saw: cut open")
    );

    let saved = save::capture(harness.world()).expect("it saves");
    let mut harness = super::harness();
    start_with(&mut harness, RunStart::from(saved));
    harness.step(3);
    assert_eq!(open(&harness), Some(hours));
    assert!(tagged(&harness, player_entity(&harness), "open.arm_right"));
    set(&mut harness, &[("food", 0.95)]);
    at_slab(&mut harness);
    // It takes the hours that were left, and no more.
    let from = sim_clock(&harness).now();
    slab::begin(harness.world_mut(), deed).expect("it goes on");
    harness.step(3);
    let ran = (sim_clock(&harness).now() - from) as f64 / 3.6e6;
    assert!((hours..hours + 0.05).contains(&ran), "{ran} of {hours}");
    assert_eq!(
        (
            open(&harness),
            worn(&harness, "arm_right").map(|item| item.uid())
        ),
        (None, Some(graft))
    );
    assert!(!tagged(&harness, player_entity(&harness), "open.arm_right"));
    // What he took off wears no more.
    let lies = |harness: &UiHarness| {
        let old = benched(harness)
            .into_iter()
            .find(|item| item.base() == "iron_arm");
        graft::left(
            harness.world(),
            &old.expect("on the bench"),
            sim_clock(harness).now(),
        )
    };
    let had = lies(&harness);
    assert!((0.7..0.95).contains(&had), "{had}");
    set(&mut harness, &[("food", 0.95)]);
    skip_hours(&mut harness, 6.0);
    assert_eq!(lies(&harness), had);
}

/// Off with nothing in its place: twelve hours, a graft on the bench and a
/// part gone, with its debuff, its skill and no wounds, until another is on.
#[test]
fn a_part_taken_off_is_gone_until_another_is_put_on() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    let may = |harness: &UiHarness, deed: &Deed| slab::may(harness.world(), deed);
    let own = stat(&harness, "max_stamina");
    wear(&mut harness, "hook_arm", &["hardy"], "arm_right");
    let old = worn(&harness, "arm_right").expect("it").uid();
    let off = Deed::TakeOff {
        slot: "arm_right".into(),
    };
    assert_eq!(may(&harness, &off), Err(Why::Away));
    at_slab(&mut harness);
    let flesh = Deed::TakeOff {
        slot: "head".into(),
    };
    assert_eq!(
        may(&harness, &flesh),
        Err(Why::Nothing),
        "no flesh comes off"
    );
    for _ in 0..12 {
        bench(&mut harness, "stilt", &["sour"]);
    }
    assert_eq!(may(&harness, &off), Err(Why::Full));
    assert!(!take_off(&mut harness, "arm_right"));
    assert_eq!(take(harness.world_mut(), sexton, "stilt", 12), 12);
    let next = bench(&mut harness, "iron_arm", &["sour"]);
    // Nor does a script lay what is left of a part on it, to be scrapped.
    let stump = Value::from_iter([("base", "gone_arm")]);
    let lays = ScriptHooks::call_action(harness.world_mut(), "graft", &stump);
    assert!(lays.is_err() && benched(&harness).len() == 1, "{lays:?}");

    set(
        &mut harness,
        &[("food", 0.95), ("rest", 0.95), ("supply", 9.0)],
    );
    let from = sim_clock(&harness).now();
    slab::begin(harness.world_mut(), off.clone()).expect("it begins");
    harness.step(3);
    let hours = (sim_clock(&harness).now() - from) as f64 / 3.6e6;
    assert!((12.0..12.05).contains(&hours), "{hours}");
    assert_eq!(gone(&harness, "arm_right").as_deref(), Some("gone_arm"));
    assert_eq!(state(&harness, "arm_right"), None);
    let lies = benched(&harness).into_iter().find(|item| item.uid() == old);
    let lies = lies.expect("on the bench");
    assert!(lies.data(graft::SINCE).is_none(), "it wears no more");
    assert_eq!(stat(&harness, "max_stamina"), own - 3.0);
    assert_eq!(
        probe(&harness, "body", Value::Null)["parts"]["arm_right"]["state"],
        "gone"
    );

    // Nothing is there to strike with, to cut, to mend or to take off.
    harness.tap_action("skill_saw");
    harness.step(2);
    assert_eq!(
        skills::shown(harness.world()).as_deref(),
        Some("The saw: gone")
    );
    claws(&mut harness, 200);
    assert_eq!(wounds(&harness, "arm.right"), 0);
    let mend = Deed::Mend {
        slot: "arm_right".into(),
    };
    for deed in [&mend, &off] {
        assert_eq!(may(&harness, deed), Err(Why::Nothing));
    }

    // Another takes a swap's day, and what was gone is no more.
    let on = Deed::Wear {
        slot: "arm_right".into(),
        graft: next,
    };
    assert_eq!(slab::price(harness.world(), &on).hours, 24.0);
    assert!(put_on(&mut harness, next, "arm_right"));
    harness.step(2);
    assert_eq!(
        (gone(&harness, "arm_right"), benched(&harness).len()),
        (None, 1)
    );
    assert_eq!(state(&harness, "arm_right"), Some(State::Sound));
    let tags = harness.world().get::<Tags>(sexton).expect("his tags");
    assert!(GONE.iter().all(|(_, gone)| !tags.has(gone)));
}

#[test]
fn each_part_that_is_gone_costs_him_its_own() {
    let mut harness = started();
    keep(&mut harness);
    for (slot, base, name, costs) in [
        ("head", "two_lenses", "mood_target", -0.15),
        ("torso", "cooling_frame", "max_health", -2.0),
        ("arm_left", "quick_hand", "max_stamina", -3.0),
        ("leg_right", "iron_shin", "move_speed", -33.6),
    ] {
        let was = stat(&harness, name);
        wear(&mut harness, base, &[], slot);
        assert!(take_off(&mut harness, slot), "{slot}");
        harness.step(2);
        let now = stat(&harness, name) - was;
        assert!((now - costs).abs() < 1e-3, "{slot}: {now} {name}");
    }
}

#[test]
fn a_rendered_body_gives_the_graft_it_carried() {
    let mut harness = started();
    keep(&mut harness);
    let engine = parish::engine(harness.world()).expect("the engine");
    let (body, it, who) = dead_by_the_slab(&mut harness);
    let gives = harness
        .world()
        .get::<Inventory>(it)
        .unwrap()
        .cell(0)
        .unwrap()
        .clone();
    let (from, tallow) = (sim_clock(&harness).now(), value(&harness, engine, "tallow"));
    slab::begin(harness.world_mut(), Deed::Render { body }).expect("it begins");
    harness.step(3);
    let hours = (sim_clock(&harness).now() - from) as f64 / 3.6e6;
    assert!((4.0..4.05).contains(&hours), "{hours}");
    let got = benched(&harness).pop().expect("a graft");
    assert_eq!((got.base(), affixes(&got)), (gives.base(), affixes(&gives)));
    let said = |name: &str| got.data(name).and_then(Value::as_str);
    assert_eq!(
        (said("donor"), said("post")),
        (Some(who.name().as_str()), who.post.as_deref())
    );
    assert_eq!(got.data("day").and_then(Value::as_i64), Some(1));
    let fed = value(&harness, engine, "tallow") - tallow;
    assert!(
        fed > -1.1 && slab::waiting(harness.world()).is_empty(),
        "{fed}"
    );
    // Scrapped, it is a unit of supply.
    let sexton = player_entity(&harness);
    let had = value(&harness, sexton, "supply");
    assert!(slab::scrap(harness.world_mut(), got.uid()));
    harness.step(1);
    assert!((value(&harness, sexton, "supply") - had - 1.0).abs() < 1e-3);
    assert_eq!(benched(&harness), []);
}

#[test]
fn a_rendering_broken_off_holds_the_slab_while_its_body_lies_there() {
    let mut harness = started();
    keep(&mut harness);
    let spare = bench(&mut harness, "stilt", &["sour"]);
    wear(&mut harness, "iron_arm", &["hardy"], "arm_right");
    skip_hours(&mut harness, 6.0);
    let (body, it, _) = dead_by_the_slab(&mut harness);
    set(&mut harness, &[("supply", 9.0), ("food", 0.11)]);
    let render = Deed::Render { body };
    slab::begin(harness.world_mut(), render.clone()).expect("it begins");
    harness.step(3);
    let hours = slab::open(harness.world()).map(|open| open.left);
    assert!(
        hours.is_some_and(|left| left > 0.0 && left < 4.0),
        "{hours:?}"
    );
    let mend = Deed::Mend {
        slot: "arm_right".into(),
    };
    assert_eq!(slab::may(harness.world(), &mend), Err(Why::Open));
    set(&mut harness, &[("food", 0.95)]);
    // A full bench stops it, and one scrapped makes room.
    for _ in 0..11 {
        bench(&mut harness, "hook_arm", &["idle"]);
    }
    assert_eq!(slab::may(harness.world(), &render), Err(Why::Full));
    assert!(slab::scrap(harness.world_mut(), spare));
    assert_eq!(slab::may(harness.world(), &render), Ok(()));
    let at = harness.world().get::<Transform>(it).unwrap().position;
    teleport(harness.world_mut(), it, at + Vec2::new(120.0, 0.0));
    harness.step(1);
    assert_eq!(slab::may(harness.world(), &render), Err(Why::Nothing));
    assert_eq!(
        slab::may(harness.world(), &mend),
        Ok(()),
        "its body gone, it holds nothing"
    );
}

#[test]
fn a_mending_makes_it_whole_and_never_takes_the_roads_price() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    wear(&mut harness, "iron_shin", &["hardy"], "leg_left");
    set(&mut harness, &[("supply", 11.0)]);
    let mend = Deed::Mend {
        slot: "leg_left".into(),
    };
    assert_eq!(slab::may(harness.world(), &mend), Err(Why::Whole));
    skip_hours(&mut harness, 12.0);
    assert!(left(&harness, "leg_left") < 0.95);
    at_slab(&mut harness);
    assert_eq!(
        slab::may(
            harness.world(),
            &Deed::Mend {
                slot: "head".into()
            }
        ),
        Err(Why::Nothing)
    );
    set(&mut harness, &[("supply", 3.9), ("food", 0.95)]);
    assert_eq!(slab::may(harness.world(), &mend), Err(Why::Supply));
    set(&mut harness, &[("supply", 4.1), ("food", 0.11)]);
    slab::begin(harness.world_mut(), mend.clone()).expect("it begins");
    harness.step(3);
    let supply = value(&harness, sexton, "supply");
    assert!((2.0..2.1).contains(&supply), "{supply}");
    // Hunger broke it off: nothing of him lies open, and it is paid for.
    let open = slab::open(harness.world()).map(|open| open.left);
    assert!(
        open.is_some_and(|left| left > 0.0 && left < 4.0),
        "{open:?}"
    );
    assert!(left(&harness, "leg_left") < 0.95);
    let tags = harness.world().get::<Tags>(sexton).expect("his tags");
    assert!(OPEN.iter().all(|(_, open)| !tags.has(open)));
    set(&mut harness, &[("food", 0.95)]);
    // Mended another way since, it still goes on: nothing else could begin.
    let (wore, now) = (left(&harness, "leg_left"), sim_clock(&harness).now());
    let leg = ItemPlace::worn("leg_left");
    graft::wind(harness.world_mut(), sexton, &leg, 1.0, Some(now));
    assert_eq!(slab::may(harness.world(), &mend), Ok(()));
    graft::wind(harness.world_mut(), sexton, &leg, wore, Some(now));
    set(&mut harness, &[("supply", 9.0)]);
    slab::begin(harness.world_mut(), mend).expect("it goes on");
    harness.step(3);
    assert!(harness.world().get::<Operation>(sexton).is_none());
    assert!(left(&harness, "leg_left") > 0.999);
    assert!(value(&harness, sexton, "supply") > 8.5);
}

#[test]
fn a_save_round_trip_holds_the_body() {
    let mut harness = started();
    keep(&mut harness);
    wear(&mut harness, "iron_arm", &["hardy"], "arm_right");
    wear(&mut harness, "stilt", &["sour"], "leg_left");
    for _ in 0..25 {
        set(
            &mut harness,
            &[("food", 0.95), ("rest", 0.95), ("supply", 11.0)],
        );
        skip_hours(&mut harness, 6.0);
    }
    wear(&mut harness, "bellows_lung", &["devout"], "torso");
    wear_relic(&mut harness, "widows_eye");
    wear(&mut harness, "iron_shin", &["idle"], "leg_right");
    assert!(take_off(&mut harness, "leg_right"));
    let shin = player_entity(&harness);
    assert_eq!(take(harness.world_mut(), shin, "iron_shin", 1), 1);
    bench(&mut harness, "two_lenses", &["sleepless"]);
    let (body, ..) = dead_by_the_slab(&mut harness);
    set(&mut harness, &[("food", 0.11), ("supply", 6.0)]);
    slab::begin(harness.world_mut(), Deed::Render { body }).expect("it begins");
    harness.step(5);
    let saved = save::capture(harness.world()).expect("it saves");
    let mut again = super::harness();
    start_with(&mut again, RunStart::from(saved));
    let reads = |harness: &mut UiHarness| {
        harness.step(3);
        let mut body = probe(harness, "body", Value::Null);
        // Each share runs on with the hour, by a step more or less.
        let parts = body["parts"].as_object_mut().expect("six parts");
        let shares = parts
            .values_mut()
            .filter_map(|part| part.get_mut("left")?.take().as_f64());
        let shares: Vec<f64> = shares.collect();
        let stats = ["move_speed", "max_stamina", "glow", "draw"];
        (body, stats.map(|name| stat(harness, name)), shares)
    };
    let kept = reads(&mut harness);
    let parts = &kept.0["parts"];
    assert_eq!(parts["arm_right"]["state"], "failing");
    assert_eq!(parts["head"]["relic"], "widows_eye");
    assert_eq!(parts["leg_right"]["state"], "gone");
    assert_eq!(
        (&kept.0["bench"], &kept.0["waiting"]),
        (&Value::from(1), &Value::from(1))
    );
    assert!(kept.0["open"].as_f64().is_some_and(|left| left > 0.0));
    let back = reads(&mut again);
    assert_eq!((&back.0, back.1), (&kept.0, kept.1));
    let near = |(a, b): (&f64, &f64)| (a - b).abs() < 1e-4;
    assert!(
        kept.2.len() == 4 && kept.2.iter().zip(&back.2).all(near),
        "{kept:?} {back:?}"
    );
}

/// A save keeps what has changed, so one of before the grafts lacks two names
/// and nothing else.
#[test]
fn a_save_from_before_his_grafts_loads_as_flesh() {
    let mut harness = started();
    let saved = save::capture(harness.world()).expect("it saves");
    let dir = user_folder("old-body");
    let slots = SaveSlots::new(Some(dir.clone()));
    slots.save("old", &saved).expect("written");
    let file = dir.join("old.json");
    let text = std::fs::read_to_string(&file).expect("its file");
    let mut old: Value = text.parse().expect("its JSON");
    let names = &mut old["data"]["world"]["versions"]["components"];
    let names = names.as_object_mut().expect("its components");
    assert!(names.remove("donor").is_some() && names.remove("operation").is_some());
    std::fs::write(&file, old.to_string()).expect("written again");
    let old: SaveGame = slots.load("old").expect("an old save reads");
    let _ = std::fs::remove_dir_all(&dir);
    start_with(&mut harness, RunStart::from(old));
    harness.step(3);
    let bag = inventory(harness.world(), player_entity(&harness)).expect("his bag");
    assert_eq!((bag.len(), bag.slots().count()), (12, 6));
    assert!(SLOTS.iter().all(|(slot, _)| worn(&harness, slot).is_none()));
    wear(&mut harness, "iron_shin", &["hardy"], "leg_left");
    harness.step(2);
    assert!(stat(&harness, "move_speed") > 168.0);
}

/// At 23:00 at the site, 90 px off: what his lenses, the lit eye and the
/// lit eye with no supply show him, and to the other.
#[test]
fn the_lit_eye_shows_him_a_foe_and_him_to_it_until_its_power_goes() {
    let mut harness = started();
    to_site(&mut harness);
    quiet_site(&mut harness);
    skip_to(&mut harness, 1, 23.0);
    keep(&mut harness);
    let sexton = player_entity(&harness);
    set(&mut harness, &[("supply", 6.0)]);
    let looks = |harness: &mut UiHarness| {
        let foe = foe(harness, "starveling", Vec2::new(0.0, 90.0));
        harness.world_mut().remove_component::<Mind>(foe);
        harness.world_mut().remove_component::<Navigator>(foe);
        harness.step(30);
        let level = light_level(harness.world(), at(harness) + Vec2::new(0.0, 90.0));
        let sees = |a: Entity, b: Entity| harness.world().get::<Perception>(a).unwrap().sees(b);
        let read = (level >= 0.16, sees(sexton, foe), sees(foe, sexton));
        harness.world_mut().despawn(foe);
        read
    };
    assert_eq!(looks(&mut harness), (false, false, false), "his lenses");
    wear(&mut harness, "lit_eye", &["hardy"], "head");
    assert_eq!(looks(&mut harness), (true, true, true), "the eye");
    set(&mut harness, &[("supply", 0.005)]);
    harness.step(30);
    assert_eq!(
        looks(&mut harness),
        (false, false, false),
        "with its power gone"
    );
}

/// What an eye of his lights is lit in the day's own colour: its largest
/// parts stand to each other as the day's do. His own lenses keep theirs.
#[test]
fn a_lit_eye_tints_nothing() {
    let mut harness = started();
    keep(&mut harness);
    set(&mut harness, &[("supply", 9.0)]);
    let hue = |color: [f32; 3]| {
        let most = color.into_iter().fold(0.0, f32::max);
        color.map(|part| part / most)
    };
    let shines = |harness: &mut UiHarness| {
        harness.step(3);
        let light = harness.world().get::<Light>(player_entity(harness));
        let light = light.expect("his light");
        (hue(light.color.to_array()), light.intensity)
    };
    let day = parish::data(harness.world()).expect("the parish").light.day;
    let near = |a: [f32; 3], b: [f32; 3]| (0..3).all(|at| (a[at] - b[at]).abs() < 1e-3);
    let his = shines(&mut harness);
    assert!(!near(his.0, hue(day)), "his lenses are not the day");
    wear(&mut harness, "lit_eye", &["hardy"], "head");
    let lit = shines(&mut harness);
    wear_relic(&mut harness, "widows_eye");
    let relic = shines(&mut harness);
    for (color, _) in [lit, relic] {
        assert!(near(color, hue(day)), "{color:?} by {day:?}");
    }
    assert!(his.1 < lit.1 && lit.1 < relic.1);
    set(&mut harness, &[("supply", 2.0)]);
    assert_eq!(shines(&mut harness), his, "with its power gone");
}

/// Each of the town thinks of him as their faction does of a part more of
/// him machine, and takes it back with the part.
#[test]
fn each_faction_takes_his_machine_its_own_way() {
    let mut harness = started();
    let sexton = player_entity(&harness);
    let world = harness.world();
    let all = people::factions(world);
    let names: Vec<&str> = all.iter().map(|(faction, _)| &*faction.name).collect();
    assert_eq!(names, ["lychgate", "stokehold", "hearth"]);
    // The devout first, whatever their post, then the engine's hands.
    let parish = parish::data(world).expect("the parish");
    for (traits, post, name) in [
        (vec!["hardy", "devout"], "stoker", "lychgate"),
        (vec!["devout"], "cook", "lychgate"),
        (vec!["sour"], "stoker", "stokehold"),
        (vec!["idle"], "mender", "stokehold"),
        (vec!["hardy"], "cook", "hearth"),
    ] {
        let person = Townsperson {
            given: "Oswin".into(),
            family: "Blackwood".into(),
            traits: traits.into_iter().map(str::to_owned).collect(),
            post: Some(post.into()),
        };
        let of = people::faction(parish, &person).map(|of| &*of.name);
        assert_eq!(of, Some(name), "{person:?}");
    }
    let by: Vec<i64> = all.iter().map(|(faction, _)| faction.machine).collect();
    assert!(by[0] < by[2] && by[2] < 0 && by[1] > 0, "{by:?}");
    let own: Vec<(i64, Entity)> = all
        .iter()
        .flat_map(|(faction, own)| own.iter().map(|&person| (faction.machine, person)))
        .collect();
    assert_eq!(own.len(), townspeople(world).len(), "each is of one");
    let thinks = |harness: &UiHarness, parts: i64| {
        for &(by, person) in &own {
            let held = i64::from(opinion(harness.world(), person, sexton));
            assert_eq!(held, by * parts, "{parts} parts");
        }
    };
    thinks(&harness, 0);
    wear(&mut harness, "iron_arm", &["idle"], "arm_right");
    thinks(&harness, 1);
    // One in place of another is no more of him.
    wear(&mut harness, "hook_arm", &["hardy"], "arm_right");
    thinks(&harness, 1);
    wear(&mut harness, "two_lenses", &["hardy"], "head");
    thinks(&harness, 2);
    assert!(take_off(&mut harness, "head"));
    thinks(&harness, 1);
    wear(&mut harness, "two_lenses", &["hardy"], "head");
    thinks(&harness, 2);
}

/// Two parts lose him the greeting of the devout, by which they tell him the
/// news, and four keep him that of the engine's hands.
#[test]
fn a_faction_greets_him_by_what_it_makes_of_him() {
    let parts = [
        ("two_lenses", "head"),
        ("plated_ribs", "torso"),
        ("iron_arm", "arm_right"),
        ("hook_arm", "arm_left"),
    ];
    let greets = |name: &str, machine: usize| {
        let mut harness = started();
        let sexton = player_entity(&harness);
        for (base, slot) in parts.into_iter().take(machine) {
            wear(&mut harness, base, &["idle"], slot);
        }
        let own = people::factions(harness.world())
            .into_iter()
            .find(|(faction, _)| faction.name == name)
            .expect("one with someone left");
        let person = own.1[0];
        let until = time_at(&harness, 1, 20.5);
        tungsten::sim::skip(harness.world_mut(), until, &[]).expect("the skip runs");
        for need in ["food", "rest"] {
            assert!(add_delta(harness.world_mut(), person, need, 1.0));
        }
        let stood = town_place(&harness, "dormitory");
        teleport(harness.world_mut(), person, stood);
        teleport(harness.world_mut(), sexton, stood + Vec2::new(48.0, 0.0));
        (0..300).any(|_| {
            harness.step(1);
            let place = reservation_of(harness.world(), person);
            place.is_some_and(|place| place.advert() == "greet")
        })
    };
    let read = std::thread::scope(|scope| {
        let runs = [("lychgate", 1), ("lychgate", 2), ("stokehold", 4)];
        let runs = runs.map(|(name, parts)| scope.spawn(move || greets(name, parts)));
        runs.map(|run| run.join().unwrap())
    });
    assert_eq!(read, [true, false, true]);
}

#[test]
fn his_walk_follows_his_speed() {
    let mut harness = started();
    keep(&mut harness);
    let sexton = player_entity(&harness);
    let walks = |harness: &mut UiHarness, way: &str| {
        harness.harness_mut().press_action(way);
        harness.step(10);
        let read = harness
            .world()
            .get::<AnimationState>(sexton)
            .unwrap()
            .speed();
        harness.harness_mut().press_action("sprint");
        harness.step(10);
        let sprint = harness
            .world()
            .get::<AnimationState>(sexton)
            .unwrap()
            .speed();
        harness.harness_mut().release_action("sprint");
        harness.harness_mut().release_action(way);
        harness.step(10);
        [read, sprint]
    };
    let near = |read: [f32; 2], to: [f32; 2]| (0..2).all(|at| (read[at] - to[at]).abs() < 0.01);
    let whole = walks(&mut harness, "move_right");
    assert!(near(whole, [1.0, 1.0]), "{whole:?}");
    claws_until(&mut harness, "leg.left");
    harness.step(3);
    let share = stat(&harness, "move_speed") / 168.0;
    let limps = walks(&mut harness, "move_left");
    // A sprint adds its half to what the wound leaves.
    let runs = (share + 0.5) / 1.5;
    assert!(
        share < 0.9 && near(limps, [share, runs]),
        "{limps:?} at {share}"
    );
    wear(&mut harness, "stilt", &[], "leg_left");
    wear(&mut harness, "iron_shin", &[], "leg_right");
    harness.step(3);
    let strides = walks(&mut harness, "move_right");
    assert!(strides[0] > 1.1, "{strides:?}");
}

#[test]
fn his_bodys_marks_hang_over_his_needs() {
    let mut harness = started();
    keep(&mut harness);
    let hangs = |harness: &UiHarness| {
        let read = marks::read(harness.world(), player_entity(harness)).unwrap_or_default();
        // Under the law's eye, which hangs over them all.
        let read = read.into_iter().filter(|mark| mark.stat != EYE);
        let of = |mark: marks::Mark| format!("{} {:?}: {}", mark.sign, mark.grade, mark.words);
        read.map(of).collect::<Vec<_>>()
    };
    assert_eq!(hangs(&harness), [""; 0], "what is well has none");
    claws_until(&mut harness, "leg.left");
    claws_until(&mut harness, "arm.right");
    harness.step(3);
    let hurt = hangs(&harness);
    let sexton = player_entity(&harness);
    let wounds = harm::wounds(harness.world(), sexton);
    let last = wounds.iter().map(|&(_, at)| at).max().expect("a wound");
    let words = &parish::data(harness.world()).expect("the parish").hud;
    let closes = marks::when(harness.world(), words, "closes", last);
    let more = format!(" cut, {closes}, and {} more", wounds.len() - 1);
    assert!(hurt[0].starts_with("bleeding Once: "), "{hurt:?}");
    assert!(hurt[0].ends_with(&more), "{hurt:?}, not {more}");
    // The leg, after the arm in his order, is the nearer its end.
    wear(&mut harness, "iron_arm", &["hardy"], "arm_left");
    wear(&mut harness, "iron_shin", &["hardy"], "leg_right");
    let use_left = |harness: &mut UiHarness, slot: &str, left: f64| {
        let place = ItemPlace::worn(slot);
        graft::wind(harness.world_mut(), sexton, &place, left, None);
        harness.step(2);
    };
    use_left(&mut harness, "leg_right", 0.95);
    for _ in 0..29 {
        set(
            &mut harness,
            &[
                ("food", 0.95),
                ("rest", 0.95),
                ("supply", 11.0),
                ("corruption", 0.0),
            ],
        );
        skip_hours(&mut harness, 5.0);
    }
    let settled = |harness: &mut UiHarness| {
        step_until(harness, 30, "a settled sim", |harness| {
            marks::read(harness.world(), sexton).is_some()
        });
        hangs(harness)
    };
    let fails = settled(&mut harness);
    assert!(
        fails[0].starts_with("leg_right Failing: Right leg seizes at "),
        "{fails:?}"
    );
    assert!(fails[0].ends_with(", and 1 more"), "{fails:?}");
    // Too hot they fail as they did.
    for slot in ["arm_left", "leg_right"] {
        graft::systems::warm(harness.world_mut(), sexton, slot, 3.0);
    }
    harness.step(2);
    let hot = settled(&mut harness);
    assert_eq!(hot[0], fails[0]);
    assert_eq!(hot[1], "heat Failing: Left arm too hot, and 1 more");
    graft::systems::cool(harness.world_mut());
    // They go dark before it does.
    set(&mut harness, &[("supply", 2.2)]);
    let fails = settled(&mut harness);
    assert_eq!(fails[0], "leg_right Failing: Right leg failing, and 1 more");
    assert!(
        fails[1].starts_with("supply Mind: The grafts go dark at "),
        "{fails:?}"
    );
    set(&mut harness, &[("supply", 2.0)]);
    let dark = settled(&mut harness);
    assert_eq!(dark[0], fails[0]);
    assert_eq!(dark[1], "supply Failing: The grafts are dark");
    // One that has seized is the worst, and asks for no power.
    use_left(&mut harness, "arm_left", 0.0);
    let seized = settled(&mut harness);
    assert_eq!(
        seized[0],
        "arm_left Failing: Left arm has seized, and 1 more"
    );
    assert_eq!(seized[1], dark[1]);
    use_left(&mut harness, "leg_right", 0.0);
    let seized = settled(&mut harness);
    let power = |mark: &String| mark.starts_with("supply ");
    assert!(!seized.iter().any(power), "{seized:?}");
    // A part that is gone is one of them, and named with none worse.
    assert!(take_off(&mut harness, "arm_left"));
    let gone = settled(&mut harness);
    assert_eq!(
        gone[0],
        "leg_right Failing: Right leg has seized, and 1 more"
    );
    assert!(take_off(&mut harness, "leg_right"));
    let gone = settled(&mut harness);
    assert_eq!(gone[0], "arm_left Mind: Left arm gone, and 1 more");
    // The heat of a lit eye, more at each step, holds none of them up.
    set(&mut harness, &[("supply", 11.0)]);
    assert!(wear(&mut harness, "lit_eye", &["hardy"], "head"));
    harness.step(30);
    assert_eq!(state(&harness, "head"), Some(State::Sound));
    assert_eq!(settled(&mut harness)[0], gone[0]);
}
