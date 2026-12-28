//! The body's page: what each part's slip and its card say in every state,
//! what each gives, what stands where one came off, the cords, how the keys
//! and a pad go round it, the ways in and out, the rail's turns, and its fit
//! from half the words' size to twice it.

use example_04_sexton::features::body::card::{Card, Deed, List, On, Row, items};
use example_04_sexton::features::body::cords::{PINS, Tone};
use example_04_sexton::features::body::page::Page;
use example_04_sexton::features::body::{self, BODY};
use example_04_sexton::features::graft::{self, Operation, SLOTS, State, slab};
use example_04_sexton::features::law::{self, page::LAW};
use example_04_sexton::features::notebook::{self, NOTEBOOK};
use example_04_sexton::features::skills::page::{self, SKILLS};
use example_04_sexton::features::{harm, rail, spiral};
use example_04_sexton::game::GAMEPLAY;
use tungsten::core::input::ActionMap;
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::ui::{Rect, UiKey, Visibility, WidgetId};
use tungsten::core::{GamepadButton, KeyCode, TextAlign, TextNodeStore, Transform, Vec2};
use tungsten::kit::build::ItemRoll;
use tungsten::kit::{
    DamagePart, DamageRequest, Item, ItemPlace, RolledAffix, Tags, give_item, inventory, kill,
    set_item_condition, set_item_data, take,
};
use tungsten::testing::UiHarness;

use super::menus::pad;
use super::{
    Townsperson, by_pad, controls, harness, hud_part, in_view, keep, mend, player_entity, reads,
    set_scales, set_value, settle, sim_clock, start, tap, top, townspeople,
};

/// The words' scales the page is held to.
const WORDS: [f32; 5] = [0.5, 1.0, 1.25, 1.5, 2.0];

/// Puts a graft of `base` on at `slot`, its donor's `traits` its own, with
/// `left` of its use.
fn wear(harness: &mut UiHarness, base: &str, slot: &str, traits: &[&str], left: f64) {
    let sexton = player_entity(harness);
    let roll = ItemRoll::new(1)
        .with_base(base)
        .with_rarity(if traits.len() > 2 { "rare" } else { "common" });
    let roll = roll.with_carried(traits.iter().map(|name| format!("trait.{name}")));
    let item = graft::rolled(harness.world_mut(), 7, &roll).expect("a graft");
    let held = traits
        .iter()
        .map(|name| (*name).to_owned())
        .collect::<Vec<_>>();
    let item = item
        .with_data("donor", "Tamsin Dunmore")
        .with_data("traits", Value::from(held));
    let item = item
        .with_data("post", "stoker")
        .with_data("day", 13_i64)
        .with_data("left", left);
    give_item(harness.world_mut(), sexton, item).expect("room");
    let bag = inventory(harness.world(), sexton).expect("his bag");
    let cell = bag
        .cells()
        .position(|cell| cell.is_some_and(|it| it.base() == base))
        .expect("it");
    assert!(
        slab::put_on(harness.world_mut(), sexton, cell, slot),
        "{base} at {slot}"
    );
    if left <= 0.0 {
        let place = ItemPlace::worn(slot);
        set_item_data(
            harness.world_mut(),
            sexton,
            &place,
            "left",
            Some(Value::from(0.0)),
        );
        set_item_data(harness.world_mut(), sexton, &place, "since", None);
        set_item_condition(harness.world_mut(), sexton, &place, 0.0);
    }
}

/// The base of what he wears at `slot`, a graft or what one left.
fn held(harness: &UiHarness, slot: &str) -> Option<String> {
    let bag = inventory(harness.world(), player_entity(harness)).expect("his bag");
    bag.worn(slot).map(|item| item.base().to_owned())
}

/// Puts the relic of `base` on at `slot`.
fn wear_relic(harness: &mut UiHarness, base: &str, slot: &str) {
    let sexton = player_entity(harness);
    let roll = ItemRoll::new(1).with_base(base).with_rarity("relic");
    let item = graft::rolled(harness.world_mut(), 7, &roll).expect("a graft");
    assert!(item.unique().is_some(), "{base}");
    let bag = inventory(harness.world(), sexton).expect("his bag");
    let cell = bag.cells().position(|cell| cell.is_none()).expect("room");
    give_item(harness.world_mut(), sexton, item).expect("room");
    assert!(slab::put_on(harness.world_mut(), sexton, cell, slot));
}

/// Takes a graft of `base` off `slot` with no hours, and the graft away.
fn leave(harness: &mut UiHarness, base: &str, slot: &str) {
    let sexton = player_entity(harness);
    wear(harness, base, slot, &["hardy"], 1.0);
    assert!(slab::take_off(harness.world_mut(), sexton, slot));
    assert_eq!(take(harness.world_mut(), sexton, base, 1), 1);
}

/// Lays a graft of `base` on his bench.
pub(super) fn bench(harness: &mut UiHarness, base: &str) {
    let sexton = player_entity(harness);
    let roll = ItemRoll::new(1)
        .with_base(base)
        .with_rarity("common")
        .with_carried(["trait.hardy"]);
    let item = graft::rolled(harness.world_mut(), 7, &roll).expect("a graft");
    give_item(harness.world_mut(), sexton, item).expect("room");
}

/// Opens a wound at `site`, by claws until one lands there.
fn wound(harness: &mut UiHarness, site: &str) {
    let sexton = player_entity(harness);
    for _ in 0..80 {
        let part = DamagePart::new(0.001).with_tags(Tags::new(["claw"]));
        DamageRequest::from_parts(sexton, [part]).apply(harness.world_mut());
        harness.step(1);
        mend(harness);
        let wounds = harm::wounds(harness.world(), sexton);
        if wounds.iter().any(|(at, _)| at == site) {
            return;
        }
    }
    panic!("no wound at {site}");
}

/// A run with every state of a part but the ones the whole body shares: a
/// sound head with the longest card, a failing arm, a seized leg, a hot
/// torso, and flesh.
fn every_state() -> UiHarness {
    let mut harness = begun();
    ails(&mut harness);
    harness
}

/// Gives him [`every_state`]'s body.
pub fn ails(harness: &mut UiHarness) {
    let sexton = player_entity(harness);
    set_value(harness, sexton, "supply", 9.0);
    wear(
        harness,
        "two_lenses",
        "head",
        &["sleepless", "devout", "sour"],
        0.88,
    );
    wear(harness, "cooling_frame", "torso", &["hardy"], 0.62);
    wear(harness, "iron_arm", "arm_right", &["glutton"], 0.18);
    wear(harness, "braced_leg", "leg_right", &["idle"], 0.0);
    wound(harness, "leg.left");
    graft::systems::warm(harness.world_mut(), sexton, "torso", 3.0);
    harness.step(2);
}

/// [`every_state`] with no more supply than the road's price.
fn unpowered() -> UiHarness {
    let mut harness = every_state();
    let sexton = player_entity(&harness);
    set_value(&mut harness, sexton, "supply", 2.0);
    harness.step(2);
    harness
}

/// Three relics, two parts gone and one that is flesh.
fn found() -> UiHarness {
    let mut harness = begun();
    let sexton = player_entity(&harness);
    set_value(&mut harness, sexton, "supply", 9.0);
    wear_relic(&mut harness, "lit_eye", "head");
    wear_relic(&mut harness, "plated_ribs", "torso");
    leave(&mut harness, "iron_arm", "arm_right");
    wear_relic(&mut harness, "hook_arm", "arm_left");
    leave(&mut harness, "iron_shin", "leg_left");
    harness.step(2);
    harness
}

fn begun() -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    harness.step(3);
    harness
}

fn at_slab(harness: &mut UiHarness) {
    let slab = slab::slab(harness.world()).expect("the slab");
    let to = harness.world().get::<Transform>(slab).unwrap().position + Vec2::new(0.0, 20.0);
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, to);
    harness.step(2);
}

pub(super) fn open(harness: &mut UiHarness) {
    tap(harness, body::ACTION);
    assert_eq!(top(harness), Some(BODY));
    harness.step(40);
}

pub(super) fn page(harness: &UiHarness) -> &Page {
    harness.world().resource::<Page>()
}

/// The slot whose card stands on the glass.
fn slot_on(harness: &UiHarness) -> &'static str {
    match page(harness).on() {
        Some(On::Part(slot)) => slot,
        on => panic!("no part of his: {on:?}"),
    }
}

fn shown(harness: &UiHarness, key: &str) -> Option<WidgetId> {
    let tree = harness.tree();
    let node = tree.find_key(harness.front_modal()?, UiKey::new(key))?;
    (tree.visibility(node) == Some(Visibility::Visible)).then_some(node)
}

fn key(harness: &UiHarness, key: &str) -> WidgetId {
    shown(harness, key).unwrap_or_else(|| panic!("no '{key}'"))
}

fn says(harness: &UiHarness, of: &str) -> Vec<String> {
    let mut read = reads(harness, key(harness, of));
    read.dedup();
    read
}

fn on(harness: &UiHarness) -> String {
    let tree = harness.tree();
    let key = tree.focused().and_then(|on| tree.key_name(on));
    key.expect("a keyed control").to_owned()
}

/// Stands on the slip of `slot`.
fn stand(harness: &mut UiHarness, slot: &str) {
    let slip = key(harness, &format!("slips/{slot}"));
    assert!(harness.focus(slip));
    tap(harness, "ui_up");
    tap(harness, "ui_down");
    let slip = key(harness, &format!("slips/{slot}"));
    assert!(harness.focus(slip));
    harness.step(2);
    if slot_on(harness) != slot {
        harness.click(slip);
        harness.step(2);
    }
    assert_eq!(slot_on(harness), slot);
    harness.step(30);
}

/// Every line of the card, as `what | why | how much`, a heading alone.
pub(super) fn every(card: &Card) -> Vec<String> {
    let line = |row: &Row| match row {
        Row::Band(what) => what.clone(),
        Row::Line {
            what,
            why,
            much,
            bad,
        } => {
            format!("{what} | {why} | {much}{}", if *bad { " !" } else { "" })
        }
    };
    card.rows.iter().map(line).collect()
}

/// The heading of what the engine burns while he lies on the slab, two lines.
pub(super) const HERE: &str = "While you lie here";

/// The card's lines but those of [`HERE`], which `law_page` holds.
fn lines(card: &Card) -> Vec<String> {
    let mut lines = every(card);
    if let Some(at) = lines.iter().position(|line| line == HERE) {
        lines.drain(at..at + 3);
    }
    lines
}

/// The card's deeds, as `name | price`, or what is against it.
fn deeds(card: &Card) -> Vec<String> {
    let deed = |deed: &Deed| {
        let (Ok(price) | Err(price)) = &deed.price;
        format!("{} | {price}", deed.name)
    };
    card.deeds.iter().map(deed).collect()
}

/// What the card of `slot` says, picked: the card, its lines and its deeds.
pub(super) fn told(harness: &mut UiHarness, slot: &str) -> (Card, Vec<String>, Vec<String>) {
    stand(harness, slot);
    let card = page(harness).card().clone();
    let (lines, deeds) = (lines(&card), deeds(&card));
    (card, lines, deeds)
}

/// Opens the bench for `slot` from its card: its first graft's lines and
/// deeds.
pub(super) fn to_bench(harness: &mut UiHarness, slot: &str) -> (Vec<String>, Vec<String>) {
    stand(harness, slot);
    tap(harness, body::SECOND);
    harness.step(30);
    assert!(matches!(page(harness).list(), List::Bench(at) if at == slot));
    let card = page(harness).card();
    (lines(card), deeds(card))
}

/// Presses the slab or a body at it, then the glass's first deed, and waits
/// for what comes of it.
fn at_once(harness: &mut UiHarness) {
    tap(harness, "ui_accept");
    tap(harness, "ui_accept");
    settle(harness);
    harness.step(5);
}

/// From the frame it lands in to its last hour a wound says when it closes,
/// and then it is closed.
#[test]
fn a_wound_says_when_it_closes_to_the_minute() {
    let mut harness = begun();
    keep(&mut harness);
    wound(&mut harness, "leg.left");
    let sexton = player_entity(&harness);
    let closes = |harness: &UiHarness| {
        let wounds = harm::wounds(harness.world(), sexton);
        let on = wounds.into_iter().find(|(site, _)| site == "leg.left");
        on.map(|(_, at)| at)
    };
    let at = closes(&harness).expect("a wound");
    let hours = (at - sim_clock(&harness).now()) as f64 / 3.6e6;
    assert!(
        (24.9..25.1).contains(&hours),
        "half of one at 0.02: {hours}"
    );
    for before in [30, 10, 1] {
        let to = at - before * 60_000;
        spiral::pass(harness.world_mut(), to, &[]).expect("it runs");
        let says = closes(&harness).expect("a wound still");
        assert!(
            says.abs_diff(at) < 1_000,
            "{before} min before: {says} of {at}"
        );
    }
    spiral::pass(harness.world_mut(), at + 1, &[]).expect("it runs");
    harness.step(3);
    assert_eq!(closes(&harness), None);
}

#[test]
fn every_state_of_a_part_says_what_it_is() {
    let mut harness = every_state();
    let sexton = player_entity(&harness);
    let states =
        |harness: &UiHarness| SLOTS.map(|(slot, _)| graft::state(harness.world(), sexton, slot));
    assert_eq!(
        states(&harness),
        [
            Some(State::Sound),
            Some(State::Hot),
            Some(State::Failing),
            None,
            Some(State::Seized),
            None
        ]
    );
    open(&mut harness);
    let slips = SLOTS.map(|(slot, _)| says(&harness, &format!("slips/{slot}")).join(" / "));
    // Each says the first of what it gives, but one that gives nothing now.
    assert_eq!(
        slips,
        [
            "Head / 88 % / Two lenses / +12 % telling",
            "Torso / too hot / Cooling frame",
            "Right arm / failing / Iron arm / +25 % tool",
            "Left arm / whole / Flesh",
            "Right leg / seized / Braced leg",
            "Left leg / cut / Flesh",
        ]
    );
    // No two beside each other are on one sheet.
    let sheets = SLOTS.map(|(slot, _)| {
        let look = harness.tree().look(key(&harness, &format!("slips/{slot}")));
        look.unwrap_or_default()
            .trim_end_matches("_open")
            .to_owned()
    });
    assert!(sheets.windows(2).all(|two| two[0] != two[1]), "{sheets:?}");

    // What gives nothing now has what it would.
    let heads = |lines: &[String]| {
        let heads = lines.iter().filter(|line| !line.contains(" | "));
        heads.cloned().collect::<Vec<_>>()
    };
    const GIVES: [&str; 2] = ["It gives", "It takes"];
    const WOULD: [&str; 2] = ["It would give", "It would take"];
    let sound = told(&mut harness, "head");
    assert_eq!(heads(&sound.1), GIVES);
    // They all go dark before it seizes, and after the failing arm does.
    assert_eq!(sound.0.gauges[0].why, "for 7 days");
    assert_eq!(
        (sound.0.title.as_str(), sound.0.whose.as_str()),
        ("Two lenses", "Tamsin Dunmore, stoker")
    );
    assert!(
        sound
            .0
            .rows
            .iter()
            .all(|row| !matches!(row, Row::Line { bad: true, .. }))
    );
    let failing = told(&mut harness, "arm_right");
    assert!(
        failing
            .1
            .contains(&"a tool's damage | worn to 18 % | +25 % !".to_owned())
    );
    assert!(failing.0.print.ends_with("_worn") && failing.0.gauges[0].bad);
    assert!(failing.0.gauges[0].why.starts_with("seizes "));
    assert_eq!(heads(&failing.1), GIVES);
    let hot = told(&mut harness, "torso");
    assert!(hot.1.iter().any(|line| line.contains("| too hot |")));
    assert!(hot.0.gauges[1].bad && !hot.0.gauges[0].bad);
    assert_eq!(heads(&hot.1), WOULD);
    let seized = told(&mut harness, "leg_right");
    assert!(seized.1.iter().any(|line| line.contains("| seized |")));
    assert_eq!(heads(&seized.1), WOULD);
    let whole = told(&mut harness, "arm_left");
    assert_eq!(
        (whole.0.title.as_str(), whole.1[1].as_str()),
        ("Flesh", "as you were born |  | whole")
    );
    let cut = told(&mut harness, "leg_left");
    assert!(
        cut.1[1].starts_with("cut, closes | by ")
            && cut.1[3].starts_with("speed on foot | while it is open | -")
    );
    // Nothing on any card reads as no change.
    for (slot, _) in SLOTS {
        let (_, lines, deeds) = told(&mut harness, slot);
        assert!(
            lines
                .iter()
                .all(|line| !line.ends_with("+0") && !line.contains("+0 %")),
            "{lines:?}"
        );
        // What he wears may come off with nothing on the bench.
        match slot {
            "arm_left" | "leg_left" => assert_eq!(deeds, ["Replace | nothing on the bench"]),
            _ => assert_eq!(deeds, ["Mend | only at the slab", "Take off | "]),
        }
    }
    assert_eq!(says(&harness, "machine"), ["4 of 6 parts machine"]);
    // The best and the worst that any faction thinks of it.
    assert_eq!(says(&harness, "opinion"), ["+12 Stokehold, -24 Lychgate"]);

    // Down to the road's price, none of them has power.
    let mut harness = unpowered();
    assert_eq!(states(&harness)[..3], [Some(State::Dark); 3]);
    open(&mut harness);
    let dark = told(&mut harness, "head");
    assert!(dark.1.iter().any(|line| line.contains("| no power |")));
    assert_eq!(heads(&dark.1), WOULD);
    assert!(says(&harness, "supply")[0].ends_with("the grafts are dark"));
}

/// A relic says first what no other graft does, a part that is gone what
/// that costs him, and neither has a donor.
#[test]
fn a_relic_says_its_own_and_a_part_that_is_gone_its_cost() {
    let mut harness = found();
    open(&mut harness);
    assert_eq!(slot_on(&harness), "arm_right", "it opens on what is gone");
    let slips = SLOTS.map(|(slot, _)| says(&harness, &format!("slips/{slot}")).join(" / "));
    assert_eq!(
        slips,
        [
            "Head / 100 % / Widow's eye / +123 % light",
            "Torso / 100 % / Martyr's ribs / +2 % mend a kill",
            "Right arm / gone / Empty sleeve / -3 stamina",
            "Left arm / 100 % / Hangman's arm / +1 health a kill",
            "Right leg / whole / Flesh",
            "Left leg / gone / Peg leg / -20 % speed",
        ]
    );
    let (card, relic, _) = told(&mut harness, "arm_left");
    assert_eq!(
        (card.title.as_str(), card.whose.as_str()),
        ("The hangman's arm", "a relic")
    );
    let own = "health a kill | a relic | +1".to_owned();
    assert!(relic.contains(&own), "{relic:?}");
    let (card, gone, asks) = told(&mut harness, "leg_left");
    assert_eq!(
        (card.title.as_str(), card.whose.as_str()),
        ("A peg leg", "in place of your left leg")
    );
    assert_eq!(
        gone,
        [
            "It is",
            "left leg gone | until replaced | no sprint !",
            "It takes",
            "speed on foot | nothing there | -20 % !"
        ]
    );
    assert_eq!(asks, ["Replace | nothing on the bench"]);
    assert_eq!(says(&harness, "machine"), ["3 of 6 parts machine"]);
}

/// The texts that show, as they stand once the panels they are in are
/// scrolled: where the words of each are, what they take and the room its box
/// has for them.
fn texts(harness: &UiHarness) -> Vec<(String, Rect, Vec2, Vec2)> {
    let tree = harness.tree();
    let mut found = Vec::new();
    let all = Rect {
        min: Vec2::ZERO,
        max: Vec2::splat(1.0e6),
    };
    let mut stack = vec![(harness.front_modal().expect("a page"), 0.0, all)];
    while let Some((id, up, view)) = stack.pop() {
        if tree.visibility(id) != Some(Visibility::Visible) {
            continue;
        }
        let Some(mut rect) = harness.rect(id) else {
            continue;
        };
        (rect.min.y, rect.max.y) = (rect.min.y - up, rect.max.y - up);
        let (mut below, mut inside) = (up, view);
        if let Some(offset) = tree.scroll(id) {
            below += offset;
            inside.min.y = inside.min.y.max(rect.min.y);
            inside.max.y = inside.max.y.min(rect.max.y);
        }
        stack.extend(
            tree.children(id)
                .iter()
                .map(|&child| (child, below, inside)),
        );
        let took = tree
            .text_node(id)
            .and_then(|node| harness.text().committed(node));
        let shows = rect.min.y < view.max.y && rect.max.y > view.min.y;
        if let Some(took) = took.filter(|took| shows && took.size.x > 0.0) {
            // Where its words stand in its box.
            let spare = rect.max.x - rect.min.x - took.size.x;
            match tree.resolved_style(id).expect("a style").text.layout.align {
                TextAlign::Center => rect.min.x += spare / 2.0,
                TextAlign::End => rect.min.x += spare,
                _ => {}
            }
            let room = rect.max - harness.rect(id).expect("a box").min + Vec2::new(0.0, up);
            rect.max.x = rect.min.x + took.size.x;
            // A scrolled panel cuts what it holds.
            rect.min.y = rect.min.y.max(view.min.y);
            rect.max.y = rect.max.y.min(view.max.y);
            found.push((tree.plain_text(id), rect, took.size, room));
        }
    }
    found
}

/// Nothing of the page is cut and no words stand on others.
fn assert_clear(harness: &mut UiHarness, what: &str) {
    harness.assert_fits(what);
    let texts = texts(harness);
    for (at, (words, rect, took, size)) in texts.iter().enumerate() {
        assert!(
            took.x <= size.x + 0.5,
            "{what}: '{words}' takes {} in {}",
            took.x,
            size.x
        );
        assert!(
            took.y <= size.y + 0.5,
            "{what}: '{words}' is {} high in {}",
            took.y,
            size.y
        );
        for (others, other, ..) in &texts[at + 1..] {
            let over = rect.max.min(other.max) - rect.min.max(other.min);
            assert!(
                over.x < 0.5 || over.y < 0.5,
                "{what}: '{words}' {rect:?} over '{others}' {other:?} by {over}"
            );
        }
    }
}

fn high(harness: &UiHarness, of: &str) -> f32 {
    harness.rect(key(harness, of)).expect("a box").height()
}

#[test]
fn every_card_fits_from_half_the_words_size_to_twice_it() {
    for words in WORDS {
        for (light, run) in [
            ("lit", every_state as fn() -> UiHarness),
            ("unpowered", unpowered),
            ("found", found),
        ] {
            let mut harness = run();
            set_scales(&mut harness, [1280, 720], [1.0, 1.0, words]);
            open(&mut harness);
            let slip = high(&harness, "slips/head");
            let column = harness
                .tree()
                .scroll_max(key(&harness, "parts"))
                .unwrap_or(0.0);
            if light == "lit" {
                println!("words {words}: a slip {slip}, the column scrolls {column}");
            }
            for (slot, _) in SLOTS {
                stand(&mut harness, slot);
                let what = format!("{slot} at {words}, {light}");
                assert_clear(&mut harness, &what);
                let lines = key(&harness, "lines");
                let hidden = harness.tree().scroll_max(lines).unwrap_or(0.0);
                let glass = harness.rect(key(&harness, "glass")).expect("the glass");
                let deeds = harness.rect(key(&harness, "deeds")).expect("its deeds");
                assert!(
                    deeds.max.y <= glass.max.y + 0.01,
                    "{what}: its deeds end at {deeds:?}"
                );
                assert!(high(&harness, "print") >= 104.0, "{what}: its print");
                assert!(high(&harness, "lines") >= 28.0, "{what}: its lines");
                println!(
                    "  {what}: print {:.1}, title {:.1}, whose {:.1}, lines {:.1} of {:.1}, deeds {:.1}; a card of {:.1}",
                    high(&harness, "print"),
                    high(&harness, "title"),
                    high(&harness, "whose"),
                    high(&harness, "lines"),
                    high(&harness, "lines") + hidden,
                    deeds.height(),
                    glass.height() + hidden,
                );
                // Its foot, where its lines scroll.
                if hidden > 0.0 {
                    harness.tree_mut().set_scroll(lines, hidden);
                    harness.step(1);
                    assert_clear(&mut harness, &format!("{what}, its foot"));
                }
            }
        }
    }
}

#[test]
fn a_cord_hangs_from_each_slip_and_the_picked_ones_lies_over_the_rest() {
    let mut harness = every_state();
    open(&mut harness);
    stand(&mut harness, "head");
    let ends = *page(&harness).cords.drawn();
    let tones = ends.map(|(_, tone)| tone);
    use Tone::{Bad, Open, Rest};
    assert_eq!(tones, [Open, Bad, Bad, Rest, Bad, Bad]);
    for (at, (from, _)) in ends.into_iter().enumerate() {
        let from = from.expect("in view");
        let slip = harness
            .rect(key(&harness, &format!("slips/{}", SLOTS[at].0)))
            .unwrap();
        assert!(
            (from - Vec2::new(350.0, 119.0 + 99.0 * at as f32)).length() < 1.5,
            "{at}: {from}"
        );
        // Nothing of a cord or a pin is the pointer's.
        assert_eq!(
            harness.hit(from.x, from.y),
            Some(key(&harness, &format!("slips/{}", SLOTS[at].0)))
        );
        assert!(slip.min.y < from.y && from.y < slip.max.y);
    }
    let cords = page(&harness).cords.clone();
    let mesh = cords.mesh().expect("the cords");
    for at in PINS {
        let hit = harness.hit(at.x, at.y);
        assert!(
            hit.is_none_or(|hit| hit != mesh && !cords.pins().contains(&hit)),
            "{at}: {hit:?}"
        );
    }
    let last = |harness: &UiHarness| {
        harness
            .tree()
            .mesh_vertices(mesh)
            .last()
            .expect("drawn")
            .color
    };
    let gold = [0xd9, 0xc0, 0x70, 0xff];
    assert_eq!(last(&harness), gold, "the picked one is the last drawn");
    stand(&mut harness, "leg_left");
    assert_eq!(last(&harness), gold, "the picked one is the last drawn");
    assert_eq!(
        page(&harness).cords.drawn().map(|(_, tone)| tone),
        [Rest, Bad, Bad, Rest, Bad, Open]
    );

    // At twice the words the column scrolls: a slip out of view has none.
    set_scales(&mut harness, [1280, 720], [1.0, 1.0, 2.0]);
    harness.step(5);
    for (slot, gone) in [("leg_left", 0), ("head", 5)] {
        stand(&mut harness, slot);
        let view = harness.rect(key(&harness, "parts")).expect("the column");
        let up = harness.tree().scroll(key(&harness, "parts")).unwrap_or(0.0);
        let hangs = page(&harness).cords.drawn().map(|(from, _)| from.is_some());
        let shows = SLOTS.map(|(slot, _)| {
            let slip = harness
                .rect(key(&harness, &format!("slips/{slot}")))
                .expect("a slip");
            let middle = (slip.min.y + slip.max.y) / 2.0 - up;
            view.min.y + 6.5 < middle && middle < view.max.y - 6.5
        });
        assert_eq!(hangs, shows);
        assert!(!hangs[gone], "{slot}: the far end is out of view");
    }
}

/// From the slip he stands on, into the glass and to both its ends, and back:
/// the controls the presses came by.
fn round(harness: &mut UiHarness) -> Vec<WidgetId> {
    let stood = |harness: &UiHarness| harness.tree().focused().expect("the focus stays");
    let slip = stood(harness);
    let mut seen = vec![slip];
    harness.tap_action("ui_right");
    if stood(harness) == slip {
        return seen;
    }
    for way in ["ui_up", "ui_down"] {
        loop {
            let at = stood(harness);
            assert!(in_view(harness, at), "{} is out of view", on(harness));
            if !seen.contains(&at) {
                seen.push(at);
            }
            harness.tap_action(way);
            if stood(harness) == at {
                break;
            }
        }
        if way == "ui_up" {
            // Its top shows its first heading.
            let lines = key(harness, "lines");
            assert_eq!(harness.tree().scroll(lines).unwrap_or(0.0), 0.0);
        }
    }
    harness.tap_action("ui_left");
    assert_eq!(
        on(harness),
        harness.tree().key_name(slip).unwrap(),
        "left goes back to its slip"
    );
    seen
}

#[test]
fn the_pad_reaches_every_slip_deed_and_line_that_scrolls() {
    for (words, near) in [(1.0, true), (1.0, false), (2.0, true), (2.0, false)] {
        let mut harness = every_state();
        for base in ["choir_ear", "iron_shin", "hook_arm"] {
            bench(&mut harness, base);
        }
        if near {
            at_slab(&mut harness);
        }
        set_scales(&mut harness, [1280, 720], [1.0, 1.0, words]);
        open(&mut harness);
        stand(&mut harness, "head");
        by_pad(&mut harness, |harness| {
            for (at, (slot, _)) in SLOTS.iter().enumerate() {
                assert_eq!(
                    (on(harness), slot_on(harness)),
                    (format!("slips/{slot}"), *slot)
                );
                let seen = round(harness);
                let slips = SLOTS.map(|(slot, _)| key(harness, &format!("slips/{slot}")));
                let missed: Vec<_> = controls(harness)
                    .into_iter()
                    .filter(|id| !seen.contains(id) && !slips.contains(id))
                    .filter_map(|id| harness.tree().key_name(id).map(str::to_owned))
                    .collect();
                assert!(missed.is_empty(), "{slot} at {words}: {missed:?}");
                // Every line of a card that scrolls is one he can stand on.
                let hidden = harness
                    .tree()
                    .scroll_max(key(harness, "lines"))
                    .unwrap_or(0.0);
                let card = page(harness).card();
                let rows = card
                    .rows
                    .iter()
                    .filter(|row| matches!(row, Row::Line { .. }));
                let lines = if hidden > 0.5 {
                    card.gauges.len() + rows.count()
                } else {
                    0
                };
                let deeds = card.deeds.iter().filter(|deed| deed.price.is_ok()).count();
                assert_eq!(
                    seen.len() - 1,
                    lines + deeds,
                    "{slot} at {words}, near {near}"
                );
                println!(
                    "{slot} at {words}, near {near}: {} in the glass",
                    seen.len() - 1
                );
                harness.tap_action("ui_down");
                if at == 5 {
                    assert_eq!(
                        on(harness),
                        format!("slips/{slot}"),
                        "the last holds the focus"
                    );
                }
            }
            for _ in 0..5 {
                harness.tap_action("ui_up");
            }
            assert_eq!(on(harness), "slips/head");
        });
    }
}

type Press = fn(&mut UiHarness);

fn click(harness: &mut UiHarness, of: &str) {
    let it = key(harness, of);
    harness.click(it);
    harness.step(2);
}

#[test]
fn the_page_opens_and_closes_each_way_he_has() {
    let mut harness = begun();
    let b: Press = |harness| {
        harness.tap_key(KeyCode::KeyB);
    };
    let ways: [(&str, Press, Press); 4] = [
        ("B", b, b),
        (
            "View",
            |harness| pad(harness, GamepadButton::Select),
            |harness| pad(harness, GamepadButton::Select),
        ),
        (
            "its sign, then Esc",
            |harness| {
                let sign = hud_part(harness, "sign_body").expect("its sign");
                harness.click(sign);
                harness.step(2);
            },
            |harness| {
                harness.tap_key(KeyCode::Escape);
            },
        ),
        ("B, then the pad's own", b, |harness| {
            pad(harness, GamepadButton::East)
        }),
    ];
    for (way, opens, closes) in ways {
        opens(&mut harness);
        settle(&mut harness);
        assert_eq!(top(&harness), Some(BODY), "{way}");
        assert_eq!(on(&harness), "slips/head", "{way}");
        harness.step(10);
        closes(&mut harness);
        settle(&mut harness);
        assert_eq!(top(&harness), Some(GAMEPLAY), "{way}");
        assert!(harness.world().get_resource::<Page>().is_none(), "{way}");
        harness.step(10);
    }
    // It opens on what is wrong first.
    let mut harness = every_state();
    open(&mut harness);
    assert_eq!(
        (on(&harness).as_str(), slot_on(&harness)),
        ("slips/torso", "torso")
    );
}

#[test]
fn the_page_opens_over_the_title_with_no_run() {
    let mut harness = harness();
    let title = top(&harness);
    tungsten::screens::open(harness.world_mut(), "body");
    harness.step(2);
    settle(&mut harness);
    harness.step(40);
    assert_eq!(top(&harness), Some(BODY));
    assert_clear(&mut harness, "no run");
    for (slot, _) in SLOTS {
        stand(&mut harness, slot);
        assert_eq!(page(&harness).card().title, "Flesh");
    }
    tap(&mut harness, "ui_cancel");
    assert_eq!(top(&harness), title);
}

#[test]
fn the_rail_turns_both_ways_by_its_names_its_keys_and_the_shoulders() {
    let mut harness = begun();
    open(&mut harness);
    let turns: [(&str, Press, &str); 13] = [
        (
            "Notebook's name",
            |harness| click(harness, "page_notebook"),
            NOTEBOOK,
        ),
        ("Body's name", |harness| click(harness, "page_body"), BODY),
        (
            "Skills' name",
            |harness| click(harness, "page_skills"),
            SKILLS,
        ),
        (
            "E",
            |harness| {
                harness.tap_key(KeyCode::KeyE);
            },
            NOTEBOOK,
        ),
        (
            "E again",
            |harness| {
                harness.tap_key(KeyCode::KeyE);
            },
            LAW,
        ),
        (
            "E past the end",
            |harness| {
                harness.tap_key(KeyCode::KeyE);
            },
            BODY,
        ),
        (
            "Q past the end",
            |harness| {
                harness.tap_key(KeyCode::KeyQ);
            },
            LAW,
        ),
        (
            "Q",
            |harness| {
                harness.tap_key(KeyCode::KeyQ);
            },
            NOTEBOOK,
        ),
        ("the Law's name", |harness| click(harness, "page_law"), LAW),
        (
            "Skills' name again",
            |harness| click(harness, "page_skills"),
            SKILLS,
        ),
        (
            "RB",
            |harness| pad(harness, GamepadButton::RightShoulder),
            NOTEBOOK,
        ),
        (
            "LB",
            |harness| pad(harness, GamepadButton::LeftShoulder),
            SKILLS,
        ),
        (
            "LB again",
            |harness| pad(harness, GamepadButton::LeftShoulder),
            BODY,
        ),
    ];
    const STRIP: [&str; 6] = [
        "rail",
        "page_body",
        "page_skills",
        "page_notebook",
        "page_map",
        "page_law",
    ];
    let stands =
        |harness: &UiHarness| STRIP.map(|of| harness.rect(key(harness, of)).expect("a name"));
    let stood = stands(&harness);
    for (way, turn, to) in turns {
        turn(&mut harness);
        settle(&mut harness);
        assert_eq!(top(&harness), Some(to), "{way}");
        // Each page's file has the strip of its own, in the one place.
        assert_eq!(stands(&harness), stood, "{way}: the rail moved");
        // The name of the page that stands is lit, and the keys stand at the
        // rail's ends.
        harness.step(10);
        let rail = harness.rect(key(&harness, "rail")).expect("the rail");
        let root = harness.front_modal().expect("the page");
        let mut texts = texts(&harness);
        texts.retain(|(_, rect, ..)| rect.min.y < rail.max.y);
        assert!(!reads(&harness, root).is_empty());
        for (name, side) in [
            ("Q", rail.min.x - 20.0),
            ("E", rail.max.x + 20.0),
            ("LB", rail.min.x - 20.0),
            ("RB", rail.max.x + 20.0),
        ] {
            let mut keys = texts.iter().filter(|(words, ..)| words == name);
            assert!(
                keys.all(|(_, rect, ..)| (rect.min.x - side).abs() < 40.0),
                "{way}: {name}"
            );
        }
        let ends = texts
            .iter()
            .filter(|(words, ..)| ["Q", "E", "LB", "RB"].contains(&words.as_str()));
        assert_eq!(ends.count(), 2, "{way}: a key at each end");
        // The one that is not built takes no press.
        let map = key(&harness, "page_map");
        assert!(!harness.tree().can_focus(map));
        harness.click(map);
        harness.step(2);
        settle(&mut harness);
        assert_eq!(top(&harness), Some(to), "the map");
    }
    tap(&mut harness, "ui_cancel");
    assert_eq!(
        top(&harness),
        Some(GAMEPLAY),
        "one Back closes the page the rail left"
    );

    // A page's own key closes it, one a player gave the turning as well too.
    let own = [
        body::ACTION,
        page::ACTION,
        notebook::ACTION,
        law::page::ACTION,
    ];
    for action in own {
        let map = harness.world_mut().resource_mut::<ActionMap>();
        let (own, turns) = (map.bindings(action)[0], map.bindings(rail::PREV)[0]);
        map.set_binding_at(action, turns.device(), 0, turns);
        harness.tap_action(action);
        settle(&mut harness);
        assert_ne!(top(&harness), Some(GAMEPLAY), "{action} opens its page");
        harness.tap_action(action);
        settle(&mut harness);
        assert_eq!(top(&harness), Some(GAMEPLAY), "{action} closes it");
        let map = harness.world_mut().resource_mut::<ActionMap>();
        map.set_binding_at(action, own.device(), 0, own);
    }
}

#[test]
fn a_deed_is_done_at_the_slab_and_says_why_not_elsewhere() {
    let mut harness = begun();
    let sexton = player_entity(&harness);
    set_value(&mut harness, sexton, "supply", 9.0);
    wear(&mut harness, "two_lenses", "head", &["hardy"], 0.5);
    let deeds = |harness: &mut UiHarness, slot: &str| told(harness, slot).2;
    let left = |harness: &UiHarness| {
        let bag = inventory(harness.world(), sexton).expect("his bag");
        bag.worn("head")
            .and_then(|item| item.data("left"))
            .and_then(Value::as_f64)
    };

    // Away from it, each says so and none is a control.
    open(&mut harness);
    let away = deeds(&mut harness, "head");
    assert_eq!(away, ["Mend | only at the slab", "Take off | "]);
    let mend = key(&harness, "deeds/mend");
    assert!(!harness.tree().can_focus(mend));
    click(&mut harness, "deeds/mend");
    assert_eq!(page(&harness).list(), List::Parts);
    assert_eq!(
        deeds(&mut harness, "torso"),
        ["Replace | nothing on the bench"]
    );
    tap(&mut harness, body::SECOND);
    assert_eq!(
        (top(&harness), page(&harness).list()),
        (Some(BODY), List::Parts)
    );
    tap(&mut harness, "ui_cancel");

    at_slab(&mut harness);
    open(&mut harness);
    assert_eq!(
        deeds(&mut harness, "head"),
        ["Mend | 2 supply, 4 h", "Take off | 12 h"]
    );
    // By a click, and by accept on the slip and then on the deed.
    click(&mut harness, "deeds/mend");
    settle(&mut harness);
    harness.step(5);
    assert_eq!((top(&harness), left(&harness)), (Some(GAMEPLAY), Some(1.0)));
    let worn = ItemPlace::worn("head");
    let half = Some(Value::from(0.5));
    set_item_data(harness.world_mut(), sexton, &worn, "left", half);
    bench(&mut harness, "choir_ear");
    open(&mut harness);
    assert_eq!(
        deeds(&mut harness, "head")[1],
        "Swap | 1 on the bench, 1 day"
    );
    assert_eq!(
        deeds(&mut harness, "torso"),
        ["Replace | nothing on the bench"]
    );
    deeds(&mut harness, "head");
    assert!(harness.focus(key(&harness, "slips/head")));
    harness.step(1);
    tap(&mut harness, "ui_accept");
    assert_eq!(on(&harness), "deeds/mend");
    // The first Back is out of the glass.
    tap(&mut harness, "ui_cancel");
    assert_eq!(
        (on(&harness).as_str(), top(&harness)),
        ("slips/head", Some(BODY))
    );
    tap(&mut harness, "ui_accept");
    tap(&mut harness, "ui_accept");
    settle(&mut harness);
    harness.step(5);
    assert_eq!((top(&harness), left(&harness)), (Some(GAMEPLAY), Some(1.0)));

    // Its key opens the bench, which Back leaves for the part it was for.
    open(&mut harness);
    deeds(&mut harness, "head");
    tap(&mut harness, body::SECOND);
    harness.step(30);
    assert_eq!(page(&harness).list(), List::Bench("head"));
    let card = page(&harness).card().clone();
    assert_eq!(card.title, "A choir ear");
    tap(&mut harness, "ui_cancel");
    assert_eq!(
        (page(&harness).list(), slot_on(&harness)),
        (List::Parts, "head")
    );
    tap(&mut harness, "ui_cancel");
    assert_eq!(top(&harness), Some(GAMEPLAY));

    // Short of supply, the mend says so in its place.
    let half = Some(Value::from(0.5));
    set_item_data(harness.world_mut(), sexton, &worn, "left", half);
    set_value(&mut harness, sexton, "supply", 3.0);
    harness.step(2);
    open(&mut harness);
    assert_eq!(deeds(&mut harness, "head")[0], "Mend | too little supply");
    tap(&mut harness, "ui_cancel");

    // Woken with a part half on: it lies open, and he is told beforehand and
    // after what he is without until it holds.
    bench(&mut harness, "plated_ribs");
    set_value(&mut harness, sexton, "food", 0.11);
    open(&mut harness);
    let (_, asks) = to_bench(&mut harness, "torso");
    assert_eq!(asks, ["Fit | 2 days, no rite", "Scrap | +1 supply"]);
    at_once(&mut harness);
    open(&mut harness);
    assert_eq!(slot_on(&harness), "torso");
    assert_eq!(says(&harness, "slips/torso")[..2], ["Torso", "cut open"]);
    // Starving, he goes on with nothing until he eats.
    assert_eq!(told(&mut harness, "torso").2[0], "Go on | eat first");
    tap(&mut harness, "ui_cancel");
    set_value(&mut harness, sexton, "food", 0.95);
    harness.step(2);
    open(&mut harness);
    let (_, lines, deeds) = told(&mut harness, "torso");
    assert_eq!(lines, ["It is", "cut open | until it holds | no rite !"]);
    assert!(deeds[0].starts_with("Go on | "), "{deeds:?}");
    assert_eq!(deeds[1..], ["Replace | 1 on the bench"]);
    let (_, asks) = to_bench(&mut harness, "torso");
    assert!(asks[0].starts_with("Fit | go on, "), "{asks:?}");
    assert_eq!(asks[1..], ["Scrap | another is not done"]);
}

/// A graft scrapped low on the bench leaves the rest in their order, and him
/// on the one beside where it lay.
#[test]
fn a_scrapped_graft_leaves_the_rest_in_their_order() {
    let mut harness = begun();
    for base in ["iron_arm", "breech_arm", "quick_hand", "hook_arm"] {
        bench(&mut harness, base);
    }
    at_slab(&mut harness);
    open(&mut harness);
    to_bench(&mut harness, "arm_left");
    let lie = |harness: &UiHarness| items(harness.world(), List::Bench("arm_left"));
    let was = lie(&harness);
    assert!(harness.focus(key(&harness, &format!("slips/{}", was[3].key()))));
    harness.step(30);
    assert_eq!(page(&harness).on(), Some(was[3]));
    tap(&mut harness, body::SECOND);
    harness.step(30);
    assert_eq!(lie(&harness), was[..3]);
    assert_eq!(page(&harness).on(), Some(was[2]));
}

/// He looks at the bench wherever he is, and breaks a graft on it up at the
/// slab: how a rendering held up by a full bench goes on, by keys alone.
#[test]
fn the_bench_opens_anywhere_and_makes_room_for_what_is_not_done() {
    let mut harness = begun();
    mend(&mut harness);
    let sexton = player_entity(&harness);
    set_value(&mut harness, sexton, "supply", 9.0);
    bench(&mut harness, "hook_arm");
    let lie = |harness: &UiHarness| {
        let bag = inventory(harness.world(), sexton).expect("his bench");
        bag.cells().flatten().count()
    };
    open(&mut harness);
    assert_eq!(
        told(&mut harness, "arm_left").2,
        ["Replace | 1 on the bench"]
    );
    let away = to_bench(&mut harness, "arm_left").1;
    assert_eq!(away, ["Fit | only at the slab", "Scrap | only at the slab"]);
    tap(&mut harness, body::SECOND);
    assert_eq!(lie(&harness), 1);
    tap(&mut harness, "ui_cancel");
    tap(&mut harness, "ui_cancel");

    // Hunger breaks a rendering off, and the bench fills.
    dead_at_slab(&mut harness, 1);
    set_value(&mut harness, sexton, "food", 0.11);
    harness.tap_action("interact");
    settle(&mut harness);
    at_once(&mut harness);
    assert!(slab::open(harness.world()).is_some());
    for _ in 0..11 {
        bench(&mut harness, "hook_arm");
    }
    set_value(&mut harness, sexton, "food", 0.95);
    harness.tap_action("interact");
    settle(&mut harness);
    assert_eq!(page(&harness).list(), List::Dead);
    let full = deeds(page(&harness).card());
    assert_eq!(full, ["Render | no room on the bench", "Burn | +3 tallow"]);
    tap(&mut harness, "ui_cancel");
    harness.step(30);
    let (_, asks) = to_bench(&mut harness, "arm_left");
    assert_eq!(asks, ["Fit | another is not done", "Scrap | +1 supply"]);
    tap(&mut harness, body::SECOND);
    assert_eq!(lie(&harness), 11);
    tap(&mut harness, "ui_cancel");
    tap(&mut harness, "ui_cancel");
    harness.tap_action("interact");
    settle(&mut harness);
    let goes_on = deeds(page(&harness).card());
    assert!(goes_on[0].starts_with("Render | go on, "), "{goes_on:?}");
    at_once(&mut harness);
    assert!(slab::open(harness.world()).is_none());
    assert_eq!(lie(&harness), 12);

    // One arm cut open: the graft it waits for is no scrap at the other's.
    set_value(&mut harness, sexton, "food", 0.11);
    open(&mut harness);
    to_bench(&mut harness, "arm_left");
    at_once(&mut harness);
    open(&mut harness);
    let (_, asks) = to_bench(&mut harness, "arm_right");
    assert_eq!(
        asks,
        ["Fit | another is not done", "Scrap | another is not done"]
    );
    tap(&mut harness, body::SECOND);
    assert_eq!(lie(&harness), 12);
    tap(&mut harness, "ui_down");
    assert_eq!(deeds(page(&harness).card())[1], "Scrap | +1 supply");
    tap(&mut harness, body::SECOND);
    assert_eq!(lie(&harness), 11);
}

/// Nothing in a graft's place stands last on its bench and says what that
/// costs him and what each faction makes of it; at the slab it is done, and
/// the part is gone until another is on.
#[test]
fn a_part_comes_off_by_the_last_slip_of_its_bench() {
    let mut harness = begun();
    mend(&mut harness);
    let sexton = player_entity(&harness);
    set_value(&mut harness, sexton, "supply", 9.0);
    wear(&mut harness, "iron_arm", "arm_right", &["hardy"], 0.5);
    // Alone there while the bench has none, and away from the slab a look.
    open(&mut harness);
    let (_, asks) = to_bench(&mut harness, "arm_right");
    assert_eq!(asks, ["Take off | only at the slab"]);
    tap(&mut harness, body::SECOND);
    assert_eq!(held(&harness, "arm_right").as_deref(), Some("iron_arm"));
    tap(&mut harness, "ui_cancel");
    tap(&mut harness, "ui_cancel");

    // At the slab neither the key that opened it takes his own off, however
    // often it is pressed, nor the second click of two.
    at_slab(&mut harness);
    open(&mut harness);
    to_bench(&mut harness, "arm_right");
    tap(&mut harness, body::SECOND);
    harness.step(30);
    assert!(matches!(page(&harness).list(), List::Bench("arm_right")));
    tap(&mut harness, "ui_cancel");
    let twice = |harness: &mut UiHarness| {
        stand(harness, "arm_right");
        click(harness, "deeds/swap");
        harness.pointer_down();
        harness.pointer_up();
        harness.step(30);
        assert!(matches!(page(harness).list(), List::Bench("arm_right")));
        while page(harness).list() != List::Parts {
            tap(harness, "ui_cancel");
        }
    };
    twice(&mut harness);
    assert!(slab::open(harness.world()).is_none());
    assert_eq!(held(&harness, "arm_right").as_deref(), Some("iron_arm"));
    // Nor does it scrap the first that lies there.
    bench(&mut harness, "hook_arm");
    twice(&mut harness);
    let lie = |harness: &UiHarness| {
        let bag = inventory(harness.world(), sexton).expect("his bench");
        bag.cells().flatten().count()
    };
    assert_eq!(lie(&harness), 1);
    tap(&mut harness, "ui_cancel");

    bench(&mut harness, "grave_hand");
    open(&mut harness);
    to_bench(&mut harness, "arm_right");
    // Scrapped in a row, no press of the same key takes his own off.
    tap(&mut harness, "ui_down");
    tap(&mut harness, body::SECOND);
    harness.step(10);
    assert!(matches!(page(&harness).on(), Some(On::Graft(..))));
    bench(&mut harness, "grave_hand");
    tap(&mut harness, "ui_cancel");
    to_bench(&mut harness, "arm_right");
    tap(&mut harness, "ui_down");
    tap(&mut harness, "ui_down");
    harness.step(30);
    assert_eq!(on(&harness), "slips/nothing");
    assert_eq!(
        says(&harness, "slips/nothing"),
        ["Nothing", "Empty sleeve", "-3 stamina"]
    );
    let card = page(&harness).card().clone();
    assert_eq!(
        (card.title.as_str(), card.whose.as_str()),
        ("An empty sleeve", "in place of your right arm")
    );
    assert_eq!(deeds(&card), ["Take off | 12 h"]);
    let says_so = lines(&card);
    println!("{says_so:#?}");
    let town = says_so.iter().position(|line| line == "The town");
    assert_eq!(
        says_so[town.expect("the town") + 1..],
        [
            "Lychgate | the devout | +6",
            "Stokehold | engine hands | -3",
            "Hearth | all others | +2",
        ]
    );
    assert_eq!(
        says_so[..4],
        [
            "It is",
            "right arm gone | until replaced | no tool !",
            "It takes",
            "stamina | nothing there | -3",
        ]
    );
    let from = sim_clock(&harness).now();
    at_once(&mut harness);
    let hours = (sim_clock(&harness).now() - from) as f64 / 3.6e6;
    assert!((12.0..12.2).contains(&hours), "{hours}");
    let toasts = harness.world().resource::<tungsten::screens::Toasts>();
    let said = toasts.texts(harness.tree()).pop();
    assert_eq!(said.as_deref(), Some("Taken off: An iron arm"));

    open(&mut harness);
    assert_eq!(slot_on(&harness), "arm_right");
    assert_eq!(
        says(&harness, "slips/arm_right"),
        ["Right arm", "gone", "Empty sleeve", "-3 stamina"]
    );
    let (_, _, asks) = told(&mut harness, "arm_right");
    assert_eq!(asks, ["Replace | 3 on the bench, 1 day"]);
    let (fits, _) = to_bench(&mut harness, "arm_right");
    // One in its place is a part more of him machine again.
    assert!(fits.contains(&"Stokehold | engine hands | +3".to_owned()));
    // The hook arm, first, has a stamina of its own to take; the next has none.
    assert!(
        fits.contains(&"stamina | now -3 | -2".to_owned()),
        "{fits:?}"
    );
    tap(&mut harness, "ui_down");
    let fits = lines(page(&harness).card());
    let ends = fits.iter().position(|line| line == "It ends");
    assert_eq!(
        fits[ends.expect("what ends") + 1],
        "stamina | nothing there | -3"
    );
    assert_eq!(says(&harness, "machine"), ["3 for your right arm"]);
    let list = harness.tree().children(key(&harness, "slips")).len();
    assert_eq!(list, 3, "nothing is there to take off");
    at_once(&mut harness);
    assert_ne!(held(&harness, "arm_right").as_deref(), Some("gone_arm"));
    assert_eq!(lie(&harness), 2, "what was left went");
}

/// What the bench's graft gives stands against what the worn one gives, each
/// as its use has left it.
#[test]
fn the_bench_weighs_each_graft_as_its_use_stands() {
    let mut harness = begun();
    mend(&mut harness);
    let sexton = player_entity(&harness);
    set_value(&mut harness, sexton, "supply", 9.0);
    wear(&mut harness, "iron_shin", "leg_left", &["hardy"], 0.2);
    bench(&mut harness, "iron_shin");
    let read = |harness: &mut UiHarness, worn: f64, lies: f64| {
        for (place, left) in [
            (ItemPlace::worn("leg_left"), worn),
            (ItemPlace::Cell(0), lies),
        ] {
            let left = Some(Value::from(left));
            set_item_data(harness.world_mut(), sexton, &place, "left", left);
            set_item_data(harness.world_mut(), sexton, &place, "since", None);
        }
        harness.step(3);
        open(harness);
        let (lines, _) = to_bench(harness, "leg_left");
        tap(harness, "ui_cancel");
        tap(harness, "ui_cancel");
        lines
    };
    let has = |lines: &[String], line: &str| lines.iter().any(|it| it == line);
    // Against a failing one, whole; then failing, against a whole one.
    let whole = read(&mut harness, 0.2, 1.0);
    assert!(has(&whole, "speed on foot | now +4 % | +8 %"), "{whole:?}");
    let fails = read(&mut harness, 1.0, 0.2);
    assert!(
        has(&fails, "speed on foot | now +8 % | +4 % !"),
        "{fails:?}"
    );
    // One that is worn out gives nothing: worn, it is no loss; on the bench,
    // all he has is.
    let gain = read(&mut harness, 0.0, 1.0);
    assert!(has(&gain, "speed on foot | its make | +8 %") && !has(&gain, "You lose"));
    let loss = read(&mut harness, 1.0, 0.0);
    assert!(has(&loss, "speed on foot | seized | +8 % !"), "{loss:?}");
    assert_eq!(loss[0], "It would give");
    let lost = loss.iter().position(|line| line == "You lose");
    let lost = &loss[lost.expect("a loss") + 1..];
    assert!(has(lost, "speed on foot | its make | +8 %"), "{loss:?}");

    // With no power the worn one gives nothing now, nor would the other: what
    // each has is what it would give, half of it for one that fails.
    set_value(&mut harness, sexton, "supply", 2.0);
    let dark = read(&mut harness, 0.2, 1.0);
    assert_eq!(dark[0], "It would give");
    assert!(has(&dark, "speed on foot | was +4 % | +8 %"), "{dark:?}");
    open(&mut harness);
    let own = told(&mut harness, "leg_left").1;
    assert!(has(&own, "speed on foot | no power | +4 % !"), "{own:?}");
    tap(&mut harness, "ui_cancel");
    set_value(&mut harness, sexton, "supply", 9.0);

    // Two lines on one stat weigh as one, on either side.
    let made = Item::new("iron_shin").with_affix(RolledAffix::new("leg_make", 1, [3.0]));
    give_item(harness.world_mut(), sexton, made).expect("room");
    let swap = |harness: &mut UiHarness, cell: usize| {
        assert!(slab::put_on(harness.world_mut(), sexton, cell, "leg_left"));
    };
    swap(&mut harness, 1);
    let plain = read(&mut harness, 1.0, 1.0);
    assert!(has(&plain, "speed on foot | now +11 % | +8 %"), "{plain:?}");
    swap(&mut harness, 0);
    let made = read(&mut harness, 1.0, 1.0);
    let speed = made.iter().filter(|line| line.starts_with("speed on foot"));
    let speed: Vec<_> = speed.collect();
    assert_eq!(speed, ["speed on foot | now +8 % | +11 %"]);
    // And all of it is lost where the other has none.
    swap(&mut harness, 0);
    bench(&mut harness, "piston_leg");
    open(&mut harness);
    to_bench(&mut harness, "leg_left");
    tap(&mut harness, "ui_down");
    tap(&mut harness, "ui_down");
    let piston = lines(page(&harness).card());
    assert_eq!(piston[piston.len() - 2], "You lose", "{piston:?}");
    assert_eq!(piston.last().unwrap(), "speed on foot | in all | +11 %");
    tap(&mut harness, "ui_cancel");
    tap(&mut harness, "ui_cancel");

    // What a part gone costs him stands against a graft's line on the same
    // stat, and ends with any other.
    assert_eq!(take(harness.world_mut(), sexton, "iron_shin", 2), 2);
    assert!(slab::take_off(harness.world_mut(), sexton, "leg_left"));
    assert_eq!(take(harness.world_mut(), sexton, "iron_shin", 1), 1);
    bench(&mut harness, "iron_shin");
    open(&mut harness);
    let (shin, _) = to_bench(&mut harness, "leg_left");
    assert!(has(&shin, "speed on foot | now -20 % | +8 %"), "{shin:?}");
    assert!(!has(&shin, "It ends"), "{shin:?}");
    tap(&mut harness, "ui_down");
    let piston = lines(page(&harness).card());
    let ends = piston.iter().position(|line| line == "It ends");
    let ends = &piston[ends.expect("what ends") + 1..];
    assert_eq!(ends[0], "speed on foot | nothing there | -20 %");
    assert!(!has(&piston, "You lose"), "{piston:?}");
}

/// Kills `count` of the town by the slab, the longest names first, and
/// stands him at it.
fn dead_at_slab(harness: &mut UiHarness, count: usize) {
    let slab = slab::slab(harness.world()).expect("the slab");
    let spot = harness.world().get::<Transform>(slab).unwrap().position;
    let mut people = townspeople(harness.world());
    let long = |person| {
        harness
            .world()
            .get::<Townsperson>(person)
            .unwrap()
            .name()
            .len()
    };
    people.sort_by_key(|&(_, person)| std::cmp::Reverse(long(person)));
    for (place, (_, person)) in people.into_iter().take(count).enumerate() {
        let beside = Vec2::new(16.0 - 12.0 * place as f32, 14.0);
        teleport(harness.world_mut(), person, spot + beside);
        kill(harness.world_mut(), person);
    }
    harness.step(40);
    at_slab(harness);
}

#[test]
fn the_bench_and_the_dead_fit_from_half_the_words_size_to_twice_it() {
    for words in WORDS {
        let mut harness = begun();
        mend(&mut harness);
        let sexton = player_entity(&harness);
        set_value(&mut harness, sexton, "supply", 9.0);
        wear(
            &mut harness,
            "iron_arm",
            "arm_left",
            &["glutton", "sour", "idle"],
            0.88,
        );
        for base in [
            "quick_hand",
            "breech_arm",
            "grave_hand",
            "hook_arm",
            "iron_arm",
        ]
        .repeat(2)
        {
            bench(&mut harness, base);
        }
        set_scales(&mut harness, [1280, 720], [1.0, 1.0, words]);
        dead_at_slab(&mut harness, 3);
        // The longest words of a deed: he is cut open for the first of them.
        let bag = inventory(harness.world(), sexton).expect("his bench");
        let graft = bag.cell(0).expect("the first").uid();
        let deed = graft::Deed::Wear {
            slot: "arm_left".into(),
            graft,
        };
        let cut = Operation {
            deed,
            left: 23.5,
            on: false,
        };
        harness.world_mut().insert(sexton, cut);
        harness.tap_action("interact");
        settle(&mut harness);
        harness.step(40);
        assert_eq!(page(&harness).list(), List::Dead, "{words}");
        for place in 0..3 {
            assert_clear(&mut harness, &format!("the dead {place} at {words}"));
            tap(&mut harness, "ui_down");
            harness.step(40);
        }
        // Back is to his parts.
        tap(&mut harness, "ui_cancel");
        harness.step(30);
        stand(&mut harness, "arm_left");
        assert_clear(&mut harness, &format!("the arm cut open at {words}"));
        tap(&mut harness, body::SECOND);
        harness.step(40);
        assert_eq!(page(&harness).list(), List::Bench("arm_left"), "{words}");
        // The last is nothing in its place.
        for place in 0..11 {
            assert_clear(&mut harness, &format!("the bench {place} at {words}"));
            tap(&mut harness, "ui_down");
            harness.step(40);
        }
    }
}

/// From two of the dead by the slab to a graft at its slot, by keys alone.
#[test]
fn a_neighbour_becomes_a_part_of_him_by_the_pages_keys() {
    let mut harness = begun();
    keep(&mut harness);
    dead_at_slab(&mut harness, 2);
    let sexton = player_entity(&harness);
    let said = |harness: &UiHarness| {
        let toasts = harness.world().resource::<tungsten::screens::Toasts>();
        toasts.texts(harness.tree()).pop().unwrap_or_default()
    };
    let hours = |harness: &UiHarness, from: u64| (sim_clock(harness).now() - from) as f64 / 3.6e6;

    // The second of the two is rendered.
    harness.tap_action("interact");
    settle(&mut harness);
    assert_eq!(
        (top(&harness), page(&harness).list()),
        (Some(BODY), List::Dead)
    );
    tap(&mut harness, "ui_down");
    let card = page(&harness).card().clone();
    assert_eq!(card.deeds.len(), 2);
    tap(&mut harness, "ui_accept");
    assert_eq!(on(&harness), "deeds/render");
    let from = sim_clock(&harness).now();
    tap(&mut harness, "ui_accept");
    settle(&mut harness);
    harness.step(5);
    assert!(
        (4.0..4.2).contains(&hours(&harness, from)),
        "{}",
        hours(&harness, from)
    );
    assert_eq!(said(&harness), format!("On the bench: {}", card.title));

    // The first goes to the engine, and no body left he is at his parts.
    harness.tap_action("interact");
    settle(&mut harness);
    tap(&mut harness, body::SECOND);
    assert_eq!(
        (top(&harness), page(&harness).list()),
        (Some(BODY), List::Parts)
    );
    assert!(slab::waiting(harness.world()).is_empty());

    // The graft goes on where it fits, after two days.
    let fits = SLOTS.into_iter().map(|(slot, _)| slot);
    let fits: Vec<&str> = fits
        .filter(|slot| told(&mut harness, slot).2 == ["Replace | 1 on the bench, 2 days"])
        .collect();
    let slot = *fits.first().expect("a slot");
    stand(&mut harness, slot);
    tap(&mut harness, body::SECOND);
    harness.step(30);
    assert_eq!(
        page(&harness).list(),
        List::Bench(SLOTS.iter().find(|it| it.0 == slot).unwrap().0)
    );
    assert_eq!(
        (&page(&harness).card().title, &page(&harness).card().whose),
        (&card.title, &card.whose)
    );
    tap(&mut harness, "ui_accept");
    let from = sim_clock(&harness).now();
    tap(&mut harness, "ui_accept");
    settle(&mut harness);
    harness.step(5);
    assert!(
        (48.0..48.2).contains(&hours(&harness, from)),
        "{}",
        hours(&harness, from)
    );
    assert_eq!(
        (top(&harness), said(&harness)),
        (Some(GAMEPLAY), format!("It holds: {}", card.title))
    );
    let bag = inventory(harness.world(), sexton).expect("his slots");
    let donor = bag
        .worn(slot)
        .and_then(|item| item.data("donor"))
        .and_then(Value::as_str);
    assert!(
        donor.is_some_and(|donor| card.whose.starts_with(donor)),
        "{donor:?} of {}",
        card.whose
    );
}
