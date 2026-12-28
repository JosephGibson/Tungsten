//! The Law page (SX35): the parish's eight edicts with what is in force and
//! why, what the law holds against him, in words, and the favour it owes him,
//! the licences that buys and what they let him do; the rail's four pages; and
//! what the slab's card says the engine burns while he lies there.

use example_04_sexton::features::body::card::Card;
use example_04_sexton::features::graft::{Deed, Operation};
use example_04_sexton::features::law::page::{self, LAW};
use example_04_sexton::features::law::{self, HERESY, Held, Licences, Offence, Offences, report};
use example_04_sexton::features::notebook::dated;
use example_04_sexton::features::parish;
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::ui::UiKey;
use tungsten::core::{Entity, EventCursor, KeyCode, Vec2};
use tungsten::kit::sim::explain_rate;
use tungsten::kit::{
    Counters, ItemPlace, Witnessed, inventory, release_place, set_item_data, tell, use_advert,
};
use tungsten::testing::UiHarness;

use super::body::{self, HERE, bench, every, to_bench, told};
use super::edicts::enact;
use super::graft::{at_slab, wear};
use super::law::{confrontations, run};
use super::notebook::{gather, on, press_key, says};
use super::report::by_the_law;
use super::skill_page::{go, rows};
use super::{
    at, by_pad, district, harness, keep, player_entity, probe, saved_as, set_value, settle,
    sim_clock, skip_hours, start, start_with, stays, step_until, tap, top, townspeople, wardens,
};

/// The edicts that sell a licence.
const SELL: [&str; 4] = ["curfew", "dead", "gate", "machine"];

/// Opens the page by its key.
pub(super) fn opened(harness: &mut UiHarness) {
    tap(harness, page::ACTION);
    assert_eq!(top(harness), Some(LAW));
    harness.step(4);
}

fn closed(harness: &mut UiHarness) {
    tap(harness, page::ACTION);
    settle(harness);
    assert_eq!(top(harness), Some("gameplay"));
}

/// Sets his counter `name`.
pub(super) fn owed(harness: &mut UiHarness, name: &str, to: i64) {
    let sexton = player_entity(harness);
    let counters = harness.world_mut().get_mut::<Counters>(sexton);
    counters.expect("his counters").set(name, to);
}

fn favour(harness: &UiHarness) -> i64 {
    let counters = harness.world().get::<Counters>(player_entity(harness));
    counters.expect("his counters").get(report::FAVOUR)
}

/// The offences he keeps under `edict`.
fn kept(harness: &UiHarness, edict: &str) -> Vec<Offence> {
    let offences = harness.world().get::<Offences>(player_entity(harness));
    let kept = offences.into_iter().flat_map(|offences| &offences.kept);
    kept.filter(|kept| kept.edict == edict).cloned().collect()
}

/// When the licence he holds for `edict` now ends.
fn licence(harness: &UiHarness, edict: &str) -> Option<u64> {
    let now = sim_clock(harness).now();
    law::licensed(harness.world(), edict, player_entity(harness), now)
}

/// What `card` says the engine burns while he lies there, its two lines, and
/// how many lines stand before their heading and after them.
fn burns(card: &Card) -> ([usize; 2], Vec<String>) {
    let mut lines = every(card);
    let Some(at) = lines.iter().position(|line| line == HERE) else {
        return ([lines.len(), 0], Vec::new());
    };
    let after = lines.split_off(at + 3).len();
    ([at, after], lines.split_off(at + 1))
}

/// He leaves by the gate, as the trip has it: who witnessed that, and its
/// number.
fn leaves(harness: &mut UiHarness) -> (Vec<Entity>, u64) {
    let sexton = player_entity(harness);
    let (mut read, mut heard) = (EventCursor::<Witnessed>::new(), Vec::new());
    gather(harness, &mut read, &mut heard, 0);
    heard.clear();
    assert!(law::act(harness.world_mut(), law::LEFT, sexton, None));
    gather(harness, &mut read, &mut heard, 3);
    heard.retain(|seen| seen.act == law::LEFT && !seen.told);
    let number = heard.first().expect("somebody saw it").number;
    (heard.iter().map(|seen| seen.witness).collect(), number)
}

#[test]
fn the_page_lists_the_eight_with_what_is_in_force_and_why() {
    let mut harness = run(Some("pit"));
    skip_hours(&mut harness, 0.5);
    enact(&mut harness, "curfew");
    opened(&mut harness);
    // The newest in force first, and the rest by their names in the data.
    let ids = |harness: &UiHarness| -> Vec<String> {
        let rows = rows(harness, "entries").into_iter();
        rows.map(|row| row.trim_start_matches("entries/").to_owned())
            .collect()
    };
    let rest = ["damage", "dead", "gate", "machine", "marks", "theft"];
    assert_eq!(ids(&harness), [&["curfew", "pit"][..], &rest].concat());
    assert_eq!(on(&harness), "entries/curfew");
    let look = |harness: &UiHarness, id: &str| {
        let page = harness.front_modal().expect("the page");
        let key = format!("entries/{id}");
        let tree = harness.tree();
        let row = tree.find_key(page, UiKey::new(&key)).expect("a row");
        tree.look(row).expect("a look").to_owned()
    };
    // Each with what it forbids, and the day it came where it stands.
    let words = |harness: &UiHarness, id: &str| says(harness, &format!("entries/{id}"));
    let day = |id: &str| {
        if ["curfew", "pit"].contains(&id) {
            "day 1"
        } else {
            ""
        }
    };
    for id in ids(&harness) {
        let edict = law::edict(harness.world(), &id).expect("an edict").clone();
        let mut want = vec![edict.name.as_str(), &edict.words.forbids, day(&id)];
        want.retain(|words| !words.is_empty());
        assert_eq!(words(&harness, &id), want);
        let lit = match id.as_str() {
            "curfew" => "entry_open",
            "pit" => "entry",
            _ => "entry_read",
        };
        assert_eq!(look(&harness, &id), lit, "{id}");
    }

    // On the glass, why it is in force over its name, and under that what it
    // is and what it costs.
    let glass = |harness: &UiHarness| {
        ["causes", "title", "forbids", "rows"].map(|key| says(harness, key).join(" / "))
    };
    assert_eq!(
        glass(&harness),
        [
            "the district's discord",
            "The curfew",
            "Being abroad from 23:00 to 05:00",
            "in force / since day 1, 06:30 / the penance / mood / -10 % / faith / -10 % / \
             it counts / once toward the stocks / a licence / 12 hours / 1 favour",
        ]
    );
    // Down the list by the keys: each stands on the glass as it is come to,
    // and one not in force has nothing over it.
    go(&mut harness, KeyCode::ArrowDown);
    harness.step(4);
    assert_eq!(on(&harness), "entries/pit");
    let [causes, title, _, rows] = glass(&harness);
    assert_eq!(
        (causes.as_str(), title.as_str()),
        ("the district's discord", "The edict on the rite")
    );
    assert!(rows.contains("twice toward the stocks"), "{rows}");
    for id in rest {
        go(&mut harness, KeyCode::ArrowDown);
        harness.step(4);
        assert_eq!(on(&harness), format!("entries/{id}"));
        let [causes, _, _, rows] = glass(&harness);
        assert_eq!(causes, "", "{id}");
        assert!(rows.starts_with("not in force / the penance"), "{rows}");
    }
    closed(&mut harness);

    // One lifted goes down among the rest, and come again it is the first.
    let now = sim_clock(&harness).now();
    assert!(law::repeal(harness.world_mut(), "curfew", now));
    opened(&mut harness);
    assert_eq!(ids(&harness)[..2], ["pit", "curfew"]);
    assert_eq!(words(&harness, "curfew").len(), 2);
    go(&mut harness, KeyCode::ArrowDown);
    harness.step(4);
    let [causes, title, ..] = glass(&harness);
    assert_eq!((causes.as_str(), title.as_str()), ("", "The curfew"));
    closed(&mut harness);
    skip_hours(&mut harness, 0.25);
    enact(&mut harness, "curfew");
    opened(&mut harness);
    assert_eq!(ids(&harness)[..2], ["curfew", "pit"]);
}

#[test]
fn what_the_law_holds_against_him_is_words_and_his_favour_a_number() {
    let mut harness = run(None);
    let said = [
        "Nothing is held against you",
        "Something is held against you",
        "One thing more and it is the stocks",
        "Enough is held against you for the stocks",
    ];
    for (heresy, said) in (0..).zip(said) {
        owed(&mut harness, HERESY, heresy);
        owed(&mut harness, report::FAVOUR, 3 * heresy);
        opened(&mut harness);
        assert_eq!(says(&harness, "against"), [said], "{heresy}");
        assert!(!said.contains(|word: char| word.is_ascii_digit()));
        let favour = format!("{} favour", 3 * heresy);
        assert_eq!(says(&harness, "favour"), [favour]);
        closed(&mut harness);
    }
}

/// Passes `hours` with the edict on the gate in force throughout: the
/// district's discord held where it neither lifts it nor brings the next.
fn hold(harness: &mut UiHarness, hours: f64) {
    let since = law::since(harness.world(), "gate");
    let mut left = hours;
    while left > 0.0 {
        let district = district(harness);
        set_value(harness, district, "discord", 0.196);
        skip_hours(harness, left.min(2.0));
        left -= 2.0;
    }
    keep(harness);
    assert!(law::in_force(harness.world(), "gate"));
    assert_eq!(law::since(harness.world(), "gate"), since);
}

#[test]
fn a_licence_lets_him_by_until_it_ends() {
    let mut harness = run(Some("gate"));
    let warden = by_the_law(&mut harness);
    let (id, neighbour) = townspeople(harness.world())[0];
    stays(&mut harness, neighbour);
    let beside = at(&harness) + Vec2::new(0.0, 60.0);
    teleport(harness.world_mut(), neighbour, beside);
    owed(&mut harness, report::FAVOUR, 2);
    assert!(law::buy(harness.world_mut(), "gate"));
    let ends = licence(&harness, "gate").expect("it runs");
    let hour = sim_clock(&harness).calendar_in_use().day_ms() / 24;
    assert_eq!(ends, sim_clock(&harness).now() + 24 * hour);

    // Three hours on he leaves, before the Warden and a neighbour: it is an
    // act they see, and no offence.
    hold(&mut harness, 3.0);
    let (saw, number) = leaves(&mut harness);
    assert!(saw.contains(&warden) && saw.contains(&neighbour), "{saw:?}");
    assert_eq!(kept(&harness, "gate"), []);

    // Kept through a save. An hour before its end the law still lets him by;
    // half an hour past it he is told of what was done under it, and it is
    // none; what is done from then on is.
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    assert_eq!(licence(&harness, "gate"), Some(ends));
    let neighbour = saved_as(&harness, id, "team.town").expect("they came back");
    hold(&mut harness, 20.0);
    assert!(licence(&harness, "gate").is_some());
    hold(&mut harness, 1.5);
    assert_eq!(licence(&harness, "gate"), None, "it has ended");
    for warden in wardens(&harness) {
        tell(harness.world_mut(), neighbour, warden, number);
    }
    harness.step(3);
    assert_eq!(kept(&harness, "gate"), [], "done under it");
    hold(&mut harness, 0.5);
    harness.step(30);
    leaves(&mut harness);
    let judged = kept(&harness, "gate");
    assert_eq!(judged.len(), 1, "{judged:?}");
    assert!(judged[0].at > ends && !judged[0].told, "{judged:?}");

    // One for what he is: nobody makes an act of it while it runs.
    let mut harness = run(Some("machine"));
    by_the_law(&mut harness);
    owed(&mut harness, report::FAVOUR, 3);
    assert!(law::buy(harness.world_mut(), "machine"));
    for slot in ["arm_left", "arm_right", "leg_left", "leg_right"] {
        let base = if slot.starts_with("arm") {
            "iron_arm"
        } else {
            "iron_shin"
        };
        assert!(wear(&mut harness, base, &["hardy"], slot));
    }
    let sexton = player_entity(&harness);
    let (mut read, mut heard) = (EventCursor::<Witnessed>::new(), Vec::new());
    gather(&mut harness, &mut read, &mut heard, 90);
    let of = |seen: &Witnessed| seen.act == "machine" && seen.actor == sexton;
    assert!(!heard.iter().any(of), "{heard:?}");
    assert_eq!(kept(&harness, "machine"), []);
    let now = sim_clock(&harness).now();
    let licences = harness.world_mut().get_mut::<Licences>(sexton);
    licences.expect("his").0[0].until = now;
    step_until(&mut harness, 90, "it is seen", |harness| {
        !kept(harness, "machine").is_empty()
    });
}

#[test]
fn a_licence_stops_no_arrest_and_four_edicts_sell_none() {
    let mut harness = run(Some("gate"));
    opened(&mut harness);
    let every: Vec<String> = law::edicts(harness.world())
        .map(|(id, _)| id.to_owned())
        .collect();
    assert_eq!(every.len(), 8);
    for id in &every {
        press_key(&mut harness, &format!("entries/{id}"));
        let sells = SELL.contains(&id.as_str());
        assert_eq!(law::sells(harness.world(), id).is_some(), sells, "{id}");
        let lines = says(&harness, "rows").join(" / ");
        assert_eq!(
            lines.ends_with("a licence / none is sold"),
            !sells,
            "{lines}"
        );
        assert_eq!(says(&harness, "deeds").is_empty(), !sells, "{id}");
    }
    closed(&mut harness);

    // What he did before he bought it is judged when the law is told of it,
    // and confronted.
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let (_, neighbour) = townspeople(harness.world())[0];
    stays(&mut harness, neighbour);
    let beside = at(&harness) + Vec2::new(0.0, 60.0);
    teleport(harness.world_mut(), neighbour, beside);
    for (warden, x) in law.iter().zip([1000.0, 1400.0]) {
        teleport(harness.world_mut(), *warden, Vec2::new(x, 128.0));
    }
    harness.step(30);
    let (saw, number) = leaves(&mut harness);
    assert!(!saw.iter().any(|saw| law.contains(saw)), "{saw:?}");
    let warden = by_the_law(&mut harness);
    owed(&mut harness, report::FAVOUR, 2);
    assert!(law::buy(harness.world_mut(), "gate"));
    assert!(tell(harness.world_mut(), neighbour, warden, number));
    harness.step(3);
    assert_eq!(kept(&harness, "gate").len(), 1);
    let beside = at(&harness) - Vec2::new(100.0, 0.0);
    teleport(harness.world_mut(), law[1], beside);
    step_until(&mut harness, 1200, "he is confronted", |harness| {
        !confrontations(harness).is_empty()
    });
    assert_eq!(confrontations(&harness)[0].detail, "confronted.gate");
    // And with three against him he is taken.
    owed(&mut harness, HERESY, 3);
    step_until(&mut harness, 1200, "he is arrested", |harness| {
        harness.world().has::<Held>(sexton)
    });
    assert!(licence(&harness, "gate").is_some());
}

#[test]
fn a_licence_is_bought_with_the_law_near_and_refused_with_its_reason() {
    let mut harness = run(Some("gate"));
    let deed = |harness: &UiHarness| {
        let says = says(harness, "deeds");
        assert_eq!(says[0], "Buy");
        says[1].clone()
    };
    let held = |harness: &UiHarness| (favour(harness), licence(harness, "gate").is_some());

    // Too little favour, and then nobody to buy it of: its key does nothing.
    for (owes, why) in [(1, "too little favour"), (2, "only with a Warden by")] {
        owed(&mut harness, report::FAVOUR, owes);
        opened(&mut harness);
        assert_eq!(on(&harness), "entries/gate");
        assert_eq!(deed(&harness), why);
        tap(&mut harness, "page_deed");
        assert_eq!(top(&harness), Some(LAW));
        assert_eq!(held(&harness), (owes, false));
        // Accept has nowhere to go from the entry.
        tap(&mut harness, "ui_accept");
        assert_eq!(on(&harness), "entries/gate");
        closed(&mut harness);
    }

    // With one by: accept on the entry goes to the deed, and there buys it.
    by_the_law(&mut harness);
    opened(&mut harness);
    assert_eq!(deed(&harness), "2 favour");
    tap(&mut harness, "ui_accept");
    assert_eq!(on(&harness), "deeds/licence");
    // Back is out of the glass first.
    tap(&mut harness, "ui_cancel");
    assert_eq!(
        (on(&harness).as_str(), top(&harness)),
        ("entries/gate", Some(LAW))
    );
    tap(&mut harness, "ui_accept");
    tap(&mut harness, "ui_accept");
    assert_eq!(held(&harness), (0, true));
    assert_eq!(on(&harness), "entries/gate");
    assert_eq!(says(&harness, "favour"), ["0 favour"]);
    assert_eq!(deed(&harness), "held already");
    let ends = licence(&harness, "gate").expect("just bought");
    let read = probe(&harness, "law", Value::Null);
    assert_eq!(read["licences"], Value::from_iter([("gate", ends)]));
    let (_, hour, minute) = dated(harness.world(), ends);
    let until = format!("until {hour:02}:{minute:02} tomorrow");
    assert_eq!(
        says(&harness, "entries/gate")[1],
        format!("licensed {until}")
    );
    let lines = says(&harness, "rows");
    assert_eq!(lines[lines.len() - 2..], [until.as_str(), "yours"]);

    // One held already is not sold again, by its key or by a click; nor is
    // one that is not in force.
    closed(&mut harness);
    owed(&mut harness, report::FAVOUR, 5);
    opened(&mut harness);
    tap(&mut harness, "page_deed");
    assert_eq!(held(&harness), (5, true));
    press_key(&mut harness, "entries/curfew");
    assert_eq!(deed(&harness), "not in force");
    press_key(&mut harness, "deeds/licence");
    assert_eq!((favour(&harness), licence(&harness, "curfew")), (5, None));
    closed(&mut harness);

    // Those that are, by accept on one further down the list, where the keys
    // come back to; by a click; and by its key.
    for edict in ["dead", "curfew", "machine"] {
        enact(&mut harness, edict);
    }
    owed(&mut harness, report::FAVOUR, 8);
    opened(&mut harness);
    go(&mut harness, KeyCode::ArrowDown);
    assert_eq!(on(&harness), "entries/dead");
    tap(&mut harness, "ui_accept");
    tap(&mut harness, "ui_accept");
    let left = |harness: &UiHarness, edict: &str| {
        assert!(licence(harness, edict).is_some(), "{edict}");
        favour(harness)
    };
    assert_eq!(left(&harness, "dead"), 5);
    assert_eq!(on(&harness), "entries/dead");
    press_key(&mut harness, "entries/machine");
    press_key(&mut harness, "deeds/licence");
    assert_eq!(left(&harness, "machine"), 2);
    press_key(&mut harness, "entries/curfew");
    tap(&mut harness, "page_deed");
    assert_eq!(left(&harness, "curfew"), 1);
    closed(&mut harness);
    // Each runs on beside the others, through a save.
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    for edict in SELL {
        assert!(licence(&harness, edict).is_some(), "{edict}");
    }
}

#[test]
fn the_slabs_card_says_what_the_engine_burns_while_he_lies() {
    let mut harness = run(None);
    let sexton = player_entity(&harness);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set_value(&mut harness, sexton, "supply", 9.0);
    assert!(wear(&mut harness, "two_lenses", &["hardy"], "head"));
    let worn = ItemPlace::worn("head");
    set_item_data(harness.world_mut(), sexton, &worn, "left", Some(0.5.into()));
    bench(&mut harness, "iron_shin");
    harness.step(2);
    // What the card of a mend, four hours, and of a graft on the bench, two
    // days on flesh, say.
    let read = |harness: &mut UiHarness, tallow: f64| {
        set_value(harness, engine, "tallow", tallow);
        harness.step(2);
        body::open(harness);
        let mends = burns(&told(harness, "head").0);
        to_bench(harness, "leg_left");
        let fits = burns(body::page(harness).card());
        for _ in 0..2 {
            tap(harness, "ui_cancel");
        }
        assert_eq!(top(harness), Some("gameplay"));
        [mends, fits]
    };

    // Away from the slab he lies nowhere.
    let away = read(&mut harness, 7.2);
    assert!(away.iter().all(|(_, says)| says.is_empty()), "{away:?}");
    at_slab(&mut harness);
    // When the kit has it run out, as it burns now.
    let empty = |harness: &UiHarness| {
        let record = explain_rate(harness.world(), engine, "tallow").expect("its rate");
        let at = record.bands[0].at.expect("unfed, it runs out");
        let (_, hour, minute) = dated(harness.world(), at);
        format!("out {hour:02}:{minute:02} unless fed")
    };
    // It lasts, which is the last the card says; or it does not, and that is
    // the first, for the end of a long card is out of sight.
    let [mends, fits] = read(&mut harness, 7.2);
    let lasts = [
        "the engine burns | of its tallow | 2",
        "it holds | enough | 7.2",
    ];
    assert_eq!(
        (mends.0[1], &mends.1[..]),
        (0, &lasts.map(str::to_owned)[..])
    );
    let out = format!("it holds | {} | 7.2 !", empty(&harness));
    let burns_out = ["the engine burns | of its tallow | 24".to_owned(), out];
    assert_eq!((fits.0[0], &fits.1[..]), (0, &burns_out[..]));
    // As it burns, whoever feeds it now.
    let (_, stoker) = townspeople(harness.world())[0];
    stays(&mut harness, stoker);
    use_advert(harness.world_mut(), engine, "feed", stoker).expect("room at the engine");
    harness.step(4);
    let rate = explain_rate(harness.world(), engine, "tallow").expect("its rate");
    assert!(rate.inputs[0].value > 0.0, "they feed it");
    let [_, (_, fed)] = read(&mut harness, 7.2);
    assert_eq!(fed[0], burns_out[0]);
    assert!(fed[1].starts_with("it holds | out 20:"), "{fed:?}");
    release_place(harness.world_mut(), stoker);
    // Short for the mend too; and with none it is silent already.
    let [(_, mends), _] = read(&mut harness, 1.0);
    assert_eq!(mends[1], format!("it holds | {} | 1 !", empty(&harness)));
    let [(_, mends), _] = read(&mut harness, 0.0);
    assert_eq!(mends[1], "it holds | it is silent | 0 !");

    // What was broken off burns for the hours it has left.
    let graft = inventory(harness.world(), sexton).expect("his bench");
    let graft = graft.cell(0).expect("the graft on it").uid();
    let slot = "leg_left".to_owned();
    let open = Operation {
        deed: Deed::Wear { slot, graft },
        left: 10.0,
        on: false,
    };
    harness.world_mut().insert(sexton, open);
    set_value(&mut harness, engine, "tallow", 7.2);
    harness.step(2);
    body::open(&mut harness);
    let (_, left) = burns(&told(&mut harness, "leg_left").0);
    assert_eq!(left[0], "the engine burns | of its tallow | 5");
    assert_eq!(left[1], "it holds | enough | 7.2");
    // Too little for those too: after what the part is, open as it lies.
    tap(&mut harness, "ui_cancel");
    let [_, fits] = read(&mut harness, 4.0);
    assert_eq!(fits.1[0], left[0]);
    body::open(&mut harness);
    let open = told(&mut harness, "leg_left").0;
    assert_eq!(every(&open)[0], "It is");
    assert_eq!(burns(&open).0[0], 2);
}

#[test]
fn the_rail_turns_through_his_four_pages_by_keys_and_pad() {
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "body");
    settle(&mut harness);
    for page in ["skills", "notebook", LAW, "body"] {
        tap(&mut harness, "page_next");
        settle(&mut harness);
        assert_eq!(top(&harness), Some(page));
    }
    for page in [LAW, "notebook"] {
        tap(&mut harness, "page_prev");
        settle(&mut harness);
        assert_eq!(top(&harness), Some(page));
    }
    by_pad(&mut harness, |harness| {
        harness.tap_action("page_next");
    });
    settle(&mut harness);
    assert_eq!(top(&harness), Some(LAW));
    // Its own key and Back close it, and its sign on the HUD opens it.
    tap(&mut harness, "ui_cancel");
    settle(&mut harness);
    assert_eq!(top(&harness), Some("gameplay"));
    opened(&mut harness);
    closed(&mut harness);
}
