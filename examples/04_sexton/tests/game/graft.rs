//! The grafts: what one is drawn from and what it does, the relics among
//! them, his power, their wear and heat, the bodies they come from, the
//! slab's work and what is left where one came off, the light that is one of
//! them, and what the town and the HUD make of it.

use example_04_sexton::features::graft::slab::{self};
use example_04_sexton::features::graft::{self, SLOTS, State};
use example_04_sexton::features::{skills, spiral};
use tungsten::core::assets::data::StagedLoad;
use tungsten::kit::build::ItemRoll;
use tungsten::kit::sim::Body;
use tungsten::kit::{
    DamagePart, DamageRequest, Effects, Item, ItemPlace, KitRng, built, give_item, inventory, take,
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
    let foe = foe(harness, "gaunt", off);
    harness.world_mut().remove_component::<Mind>(foe);
    harness.world_mut().insert(foe, Health::new(20.0));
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
