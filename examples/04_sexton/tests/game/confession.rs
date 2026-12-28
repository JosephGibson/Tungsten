//! The Prior and confession (SX36): the hours he stands beside the engine and
//! what he carries to the law, of what he saw and what he was told; what a sin
//! confessed costs and what one held back does; the whispers absolved, and the
//! marks not; and his page by keys and pad.

use example_04_sexton::features::law::confession::{self, CONFESS, CONFESSION, Page};
use example_04_sexton::features::law::{
    self, Deed, Deeds, HERESY, Offence, Offences, POWERS, edicts, prior,
};
use example_04_sexton::features::parish;
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::physics::teleport;
use tungsten::core::save::Saved;
use tungsten::core::ui::UiKey;
use tungsten::core::{Entity, EventCursor, Position, Transform, Vec2};
use tungsten::kit::{Counters, Perception, Witnessed, tell};
use tungsten::testing::UiHarness;

use super::edicts::enact;
use super::law::{act_seen, offence, under};
use super::law_page::owed;
use super::notebook::{gather, on, press_key, says, still};
use super::skill_page::rows;
use super::{
    by_pad, harness, in_view, keep, player_entity, press_at, saved_as, set_scales, set_value,
    settle, sim_clock, skip_hours, skip_to, start_with, stays, step_until, tagged, tap, time_at,
    top, value, wardens,
};

/// Two far corners of the town, each out of sight of the other and of the
/// Prior.
const CORNER: Vec2 = Vec2::new(112.0, 1424.0);
const OTHER: Vec2 = Vec2::new(1280.0, 128.0);

/// Open ground out of sight of all three.
const OPEN: Vec2 = Vec2::new(880.0, 640.0);

/// Has the town stand in one far corner and the Wardens in the other, each
/// without a mind or legs.
fn apart(harness: &mut UiHarness) {
    let town = still(harness).into_iter().map(|who| (who, CORNER));
    let law = wardens(harness).into_iter().map(|law| (law, OTHER));
    for (who, place) in town.chain(law).collect::<Vec<_>>() {
        stays(harness, who);
        teleport(harness.world_mut(), who, place);
    }
    harness.step(2);
}

/// A run by day with `edict` in force, the town [`apart`].
fn alone(edict: &str) -> UiHarness {
    let mut harness = under(edict);
    apart(&mut harness);
    harness
}

fn the_prior(harness: &UiHarness) -> Entity {
    prior::entity(harness.world()).expect("the run's Prior")
}

/// Where `who` stands: a body, or a thing with none.
fn stood(harness: &UiHarness, who: Entity) -> Vec2 {
    let body = harness.world().get::<Position>(who).map(|body| body.0);
    let placed = harness.world().get::<Transform>(who);
    body.or(placed.map(|placed| placed.position))
        .expect("placed")
}

/// Where the Prior stands in his hours.
fn beside(harness: &UiHarness) -> Vec2 {
    let engine = parish::engine(harness.world()).expect("the engine");
    stood(harness, engine) + Vec2::new(88.0, 0.0)
}

fn heresy(harness: &UiHarness) -> i64 {
    let counters = harness.world().get::<Counters>(player_entity(harness));
    counters.expect("his counters").get(HERESY)
}

fn kept(harness: &UiHarness) -> Vec<Offence> {
    let offences = harness.world().get::<Offences>(player_entity(harness));
    offences.map_or_else(Vec::new, |offences| offences.kept.clone())
}

/// He does `act` at `place`: the newest of his deeds then, the act's number,
/// and who saw it.
fn does(
    harness: &mut UiHarness,
    act: &str,
    place: Vec2,
) -> (Option<Deed>, Option<u64>, Vec<Entity>) {
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, place);
    harness.step(30);
    let (mut read, mut heard) = (EventCursor::<Witnessed>::new(), Vec::new());
    gather(harness, &mut read, &mut heard, 0);
    heard.clear();
    assert!(law::act(harness.world_mut(), act, sexton, None));
    gather(harness, &mut read, &mut heard, 3);
    heard.retain(|seen| seen.saw && seen.act == act && seen.witness != sexton);
    let deeds = harness.world().get::<Deeds>(sexton).expect("his deeds");
    let deed = deeds.0.last().cloned();
    let number = heard.first().map(|seen| seen.number);
    (
        deed,
        number,
        heard.iter().map(|seen| seen.witness).collect(),
    )
}

/// He does `act`, and nobody sees it.
fn unseen(harness: &mut UiHarness, act: &str) -> Deed {
    let (deed, _, seers) = does(harness, act, OPEN);
    assert_eq!(seers, []);
    deed.expect("a deed")
}

/// He does `act` before `seer` alone, who comes for it and goes back where they
/// stood: as [`does`]. The Prior he goes to.
fn before(harness: &mut UiHarness, act: &str, seer: Entity) -> (Deed, u64) {
    let from = stood(harness, seer);
    let comes = seer != the_prior(harness);
    let place = if comes {
        OPEN
    } else {
        from + Vec2::new(0.0, 40.0)
    };
    if comes {
        teleport(harness.world_mut(), seer, OPEN + Vec2::new(40.0, 0.0));
    }
    let (deed, number, seers) = does(harness, act, place);
    assert_eq!(seers, [seer]);
    if comes {
        teleport(harness.world_mut(), seer, from);
    }
    (deed.expect("a deed"), number.expect("seen"))
}

/// The run saved and loaded again, the town [`apart`] as it was.
fn again(harness: &mut UiHarness) {
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(harness, RunStart::from(saved));
    apart(harness);
}

/// Sixteen sins of his, as many as he remembers, two of each act that an edict
/// names, some done to what is somebody's.
pub(super) fn sixteen(harness: &mut UiHarness) {
    skip_to(harness, 1, 12.0);
    let acts = edicts(harness.world()).map(|(_, edict)| edict.act.clone());
    let acts: Vec<String> = acts.collect();
    let twice = acts.iter().chain(&acts).zip(0u8..);
    let deeds = twice.map(|(act, n)| Deed {
        act: act.clone(),
        at: time_at(harness, 1, 6.5 + f64::from(n) / 3.0),
        // As long a name as the parish's own lists give.
        of: ["theft", "damage", "desecration"]
            .contains(&act.as_str())
            .then(|| "Aldous Dunmore".to_owned()),
    });
    let deeds = Deeds(deeds.collect());
    assert_eq!(deeds.0.len(), 16);
    let sexton = player_entity(harness);
    harness.world_mut().insert(sexton, deeds);
}

/// Has the law have judged the newest of his sins.
pub(super) fn known(harness: &mut UiHarness) {
    let sexton = player_entity(harness);
    let sin = confession::sins(harness.world()).remove(0);
    let offence = Offence {
        edict: sin.edict,
        counter: "offence".to_owned(),
        act: sin.deed.act,
        at: sin.deed.at,
        told: false,
        by: None,
        answered: None,
    };
    let kept = vec![offence];
    let offences = Offences {
        kept,
        ..Offences::default()
    };
    harness.world_mut().insert(sexton, offences);
}

/// Presses at the Prior, whose page opens.
pub(super) fn opened(harness: &mut UiHarness) {
    let prior = the_prior(harness);
    press_at(harness, prior, CONFESS);
    settle(harness);
    assert_eq!(top(harness), Some(CONFESSION));
    harness.step(4);
}

fn closed(harness: &mut UiHarness) {
    tap(harness, "ui_cancel");
    assert_eq!(top(harness), Some("gameplay"));
}

/// The parish's `word`.
fn word(harness: &UiHarness, word: &str) -> String {
    let parish = parish::data(harness.world()).expect("the parish");
    parish.hud.words[word].clone()
}

/// The key of the sin on the glass.
fn on_glass(harness: &UiHarness) -> &str {
    &harness.world().resource::<Page>().at
}

/// What the page says of the sin its keys stand on, in its entry and on the
/// glass, every digit a `0`: the words, and the looks of its entry.
fn told(harness: &UiHarness) -> Vec<String> {
    let row = on(harness);
    let tree = harness.tree();
    let look = tree
        .focused()
        .and_then(|row| tree.look(row))
        .unwrap_or_default();
    let words = [row.as_str(), "says", "title", "lines", "deeds", "stands"];
    let words = words.into_iter().flat_map(|part| says(harness, part));
    let words = words.chain([look.to_owned()]);
    let even = |words: String| words.replace(|digit: char| digit.is_ascii_digit(), "0");
    words.map(even).collect()
}

#[test]
fn the_prior_stands_from_five_to_twenty_and_the_law_hears_him() {
    let mut harness = alone("pit");
    let place = beside(&harness);
    let stands = |harness: &UiHarness, place: Vec2| {
        let priors = harness.world().query::<(Entity, &law::components::Prior)>();
        assert_eq!(priors.count(), 1, "one Prior a run");
        stood(harness, the_prior(harness)).distance(place) < 1.0
    };
    let hour = |harness: &UiHarness| sim_clock(harness).calendar().hour;
    let minute = 1.0 / 60.0;
    assert!(stands(&harness, place), "at six");

    // What he alone sees in the evening he keeps through the night, when he is
    // nowhere, and through a save of it.
    skip_to(&mut harness, 1, 19.8);
    keep(&mut harness);
    assert!(stands(&harness, place), "after a skip into his hours");
    let prior = the_prior(&harness);
    let (deed, _) = before(&mut harness, POWERS, prior);
    let sexton = player_entity(&harness);
    let sees = |harness: &UiHarness, who: Entity, whom: Entity| {
        let sight = harness.world().get::<Perception>(who);
        sight.expect("sight").sees(whom)
    };
    assert!(sees(&harness, sexton, prior), "he sees him");
    assert_eq!(law::near(harness.world()), Some(prior));
    step_until(&mut harness, 200, "a minute past eight", |harness| {
        hour(harness) >= 20.0 + minute
    });
    assert!(stands(&harness, prior::AWAY), "at 20:01");
    harness.step(20);
    assert!(!sees(&harness, sexton, prior) && !sees(&harness, prior, sexton));
    assert_eq!(law::near(harness.world()), None);
    again(&mut harness);
    skip_to(&mut harness, 2, 5.0 - minute);
    keep(&mut harness);
    assert!(stands(&harness, prior::AWAY), "at 04:59, after a skip");
    step_until(&mut harness, 60, "a minute past five", |harness| {
        hour(harness) >= 5.0 + minute
    });
    assert!(stands(&harness, place), "at 05:01");

    // He tells the law of it once a Warden comes within his reach, once.
    let (sexton, law) = (player_entity(&harness), wardens(&harness)[0]);
    let comes = |harness: &mut UiHarness, far: f32| {
        teleport(harness.world_mut(), law, place + Vec2::new(0.0, far));
        harness.step(60);
    };
    comes(&mut harness, 130.0);
    assert_eq!((kept(&harness), heresy(&harness)), (vec![], 0));
    comes(&mut harness, 110.0);
    let heard = kept(&harness);
    assert_eq!((heard.len(), heresy(&harness)), (1, 2));
    let by = heard[0].by.as_deref();
    assert_eq!(
        (heard[0].at, heard[0].told, by),
        (deed.at, true, Some("the Prior"))
    );

    // And of a neighbour's, which another told him of.
    teleport(harness.world_mut(), law, OTHER);
    let town = still(&mut harness);
    let (doer, teller) = (town[0], town[1]);
    teleport(harness.world_mut(), doer, OPEN);
    teleport(harness.world_mut(), teller, OPEN + Vec2::new(40.0, 0.0));
    harness.step(30);
    let number = act_seen(&mut harness, POWERS, doer, teller);
    let prior = the_prior(&harness);
    assert!(tell(harness.world_mut(), teller, prior, number));
    harness.step(60);
    assert_eq!(offence(&harness, doer), 0);
    comes(&mut harness, 110.0);
    assert_eq!((offence(&harness, doer), offence(&harness, sexton)), (1, 1));
}

#[test]
fn a_sin_confessed_costs_its_penance_and_is_answered() {
    let mut harness = alone("pit");
    let (sexton, law) = (player_entity(&harness), wardens(&harness)[0]);
    let neighbour = still(&mut harness)[0];
    let pays = |harness: &mut UiHarness, deed: &Deed| {
        for stat in ["mood", "faith"] {
            set_value(harness, sexton, stat, 0.9);
        }
        let sins = confession::sins(harness.world());
        let sin = sins.iter().find(|sin| sin.deed == *deed).expect("a sin");
        assert!(confession::confess(harness.world_mut(), sin));
        assert!(!confession::confess(harness.world_mut(), sin), "once");
        ["mood", "faith"].map(|stat| ((value(harness, sexton, stat) - 0.9) * 100.0).round())
    };

    // One the law had judged is answered, and its heresy off him, which never
    // goes under none.
    let (first, _) = before(&mut harness, POWERS, law);
    let (second, _) = before(&mut harness, POWERS, law);
    assert_eq!((offence(&harness, sexton), heresy(&harness)), (2, 4));
    assert_eq!(pays(&mut harness, &first), [-30.0, -25.0]);
    assert_eq!((offence(&harness, sexton), heresy(&harness)), (1, 2));
    owed(&mut harness, HERESY, 1);
    pays(&mut harness, &second);
    assert_eq!((offence(&harness, sexton), heresy(&harness)), (0, 0));

    // Two wreckings that the law judged as one, an hour's worth, have the one
    // heresy between them; and one more in the hour of what he confessed is no
    // new sin.
    enact(&mut harness, "damage");
    let first = unseen(&mut harness, "damage");
    skip_hours(&mut harness, 0.5);
    assert_eq!(before(&mut harness, "damage", law).0, first);
    skip_hours(&mut harness, 0.6);
    let second = unseen(&mut harness, "damage");
    assert_ne!(first, second);
    owed(&mut harness, HERESY, 3);
    assert_eq!(pays(&mut harness, &first), [-10.0, -10.0]);
    assert_eq!((offence(&harness, sexton), heresy(&harness)), (0, 2));
    pays(&mut harness, &second);
    assert_eq!((offence(&harness, sexton), heresy(&harness)), (0, 2));
    let (none, _, _) = does(&mut harness, "damage", OPEN);
    assert_eq!((none, confession::sins(harness.world())), (None, vec![]));

    // One it had not costs the same, and nothing of what stands comes off.
    let (confessed, number) = before(&mut harness, POWERS, neighbour);
    let (held, other) = before(&mut harness, POWERS, neighbour);
    owed(&mut harness, HERESY, 2);
    assert_eq!(pays(&mut harness, &confessed), [-30.0, -25.0]);
    assert_eq!((offence(&harness, sexton), heresy(&harness)), (0, 2));

    // The Prior carries nothing of what he was told, though he saw it himself.
    let prior = the_prior(&harness);
    let (seen, _) = before(&mut harness, POWERS, prior);
    pays(&mut harness, &seen);
    let (mut read, mut heard) = (EventCursor::<Witnessed>::new(), Vec::new());
    gather(&mut harness, &mut read, &mut heard, 0);
    heard.clear();
    let near = beside(&harness) + Vec2::new(0.0, 100.0);
    teleport(harness.world_mut(), sexton, OPEN);
    teleport(harness.world_mut(), law, near);
    gather(&mut harness, &mut read, &mut heard, 60);
    assert!(!heard.iter().any(|heard| heard.act == POWERS), "{heard:?}");

    // Seventeen deeds and a load later a neighbour tells of the one: nobody
    // judges it. Of the other, not confessed, it is judged.
    teleport(harness.world_mut(), law, OTHER);
    for _ in 0..17 {
        unseen(&mut harness, POWERS);
    }
    assert_eq!(confession::sins(harness.world()).len(), 16);
    assert!(
        confession::sins(harness.world())
            .iter()
            .all(|sin| sin.deed != held)
    );
    let id = harness
        .world()
        .get::<Saved>(neighbour)
        .expect("saved")
        .id()
        .0;
    again(&mut harness);
    let (sexton, law) = (player_entity(&harness), wardens(&harness)[0]);
    let neighbour = saved_as(&harness, id, "team.town").expect("the neighbour");
    assert!(tell(harness.world_mut(), neighbour, law, number));
    harness.step(5);
    assert_eq!((offence(&harness, sexton), heresy(&harness)), (0, 2));
    assert!(tell(harness.world_mut(), neighbour, law, other));
    harness.step(5);
    assert_eq!((offence(&harness, sexton), heresy(&harness)), (1, 4));
    assert_eq!(kept(&harness).last().expect("judged").at, held.at);
}

#[test]
fn a_sin_held_back_costs_only_if_the_law_knows() {
    let mut harness = alone("pit");
    let (law, prior) = (wardens(&harness)[0], the_prior(&harness));
    let secret = unseen(&mut harness, POWERS);
    let (judged, _) = before(&mut harness, POWERS, law);
    let (seen, _) = before(&mut harness, POWERS, prior);
    assert_eq!((kept(&harness).len(), heresy(&harness)), (1, 2));

    // The page has the same words for each of the three, but for their hours.
    opened(&mut harness);
    let entry = |deed: &Deed| format!("entries/{}.{}", deed.act, deed.at);
    let entries = [&seen, &judged, &secret].map(entry);
    assert_eq!(rows(&harness, "entries"), entries);
    let mut words = Vec::new();
    for entry in &entries {
        assert_eq!(on(&harness), *entry);
        words.push(told(&harness));
        tap(&mut harness, "ui_down");
    }
    assert!(words[0].len() > 12, "{:?}", words[0]);
    assert!(words.iter().all(|said| *said == words[0]), "{words:?}");

    // Held back, the one nobody knows of costs nothing, and the Prior asks for
    // more; the law's, and the one he saw himself, a count each, as he says.
    let holds = |harness: &mut UiHarness, entry: &str| {
        press_key(harness, entry);
        tap(harness, "page_deed");
        harness.step(4);
        (
            heresy(harness),
            says(harness, "says"),
            says(harness, "stands"),
        )
    };
    let owes = "You have things to answer for".to_owned();
    let caught = "You held something back, and it is known".to_owned();
    let (more, knows) = (word(&harness, "prior.more"), word(&harness, "prior.caught"));
    let [seen, judged, secret] = entries;
    assert_eq!(holds(&mut harness, &secret), (2, vec![more], vec![owes]));
    assert_eq!(says(&harness, "left"), ["2 unsaid"]);
    for (entry, stands) in [(&judged, 3), (&seen, 4)] {
        let says = (stands, vec![knows.clone()], vec![caught.clone()]);
        assert_eq!(holds(&mut harness, entry), says);
    }
    // Once each: held back, its deed is shut to him, through a save too.
    assert_eq!(holds(&mut harness, &judged).0, 4);
    closed(&mut harness);
    again(&mut harness);
    let held = |harness: &UiHarness| {
        let sins = confession::sins(harness.world()).into_iter();
        sins.map(|sin| sin.held).collect::<Vec<_>>()
    };
    assert_eq!(held(&harness), [true; 3]);
    assert_eq!(confession::stands(harness.world()), "caught");
    // The next day he has them all to answer for again.
    skip_to(&mut harness, 2, 9.0);
    assert_eq!(held(&harness), [false; 3]);
    assert_eq!(confession::stands(harness.world()), "owes");
}

#[test]
fn the_whispers_are_absolved_once_a_day_and_the_marks_never() {
    let mut harness = alone("pit");
    // Goes to the Prior with `bears` of corruption on him and comes away: what
    // is left of it, and how he stands.
    let goes = |harness: &mut UiHarness, bears: f64| {
        let sexton = player_entity(harness);
        set_value(harness, sexton, "corruption", bears);
        opened(harness);
        closed(harness);
        let left = (value(harness, sexton, "corruption") * 100.0).round();
        (left, confession::stands(harness.world()))
    };
    let day = |harness: &mut UiHarness, day: u32| {
        // He eats and sleeps, and stands in no dark that would turn him.
        for hour in [15.0, 21.0, 27.0, 33.0] {
            let sexton = player_entity(harness);
            keep(harness);
            set_value(harness, sexton, "corruption", 0.0);
            skip_to(harness, day - 1, hour);
        }
    };

    // Not while a sin is unsaid; then as the last of them is said.
    unseen(&mut harness, POWERS);
    assert_eq!(goes(&mut harness, 0.4), (40.0, "owes"));
    let sexton = player_entity(&harness);
    assert!(tagged(&harness, sexton, "stage.whispers"));
    opened(&mut harness);
    tap(&mut harness, "ui_accept");
    assert_eq!(on(&harness), "deeds/confess");
    tap(&mut harness, "ui_accept");
    harness.step(4);
    assert_eq!(says(&harness, "says"), [word(&harness, "prior.absolved")]);
    closed(&mut harness);
    assert_eq!(
        (value(&harness, sexton, "corruption") * 100.0).round(),
        20.0
    );
    assert!(!tagged(&harness, sexton, "stage.whispers"));

    // Once a day, through a save, and the next day again.
    assert_eq!(goes(&mut harness, 0.4), (40.0, "absolved"));
    again(&mut harness);
    assert_eq!(goes(&mut harness, 0.4), (40.0, "absolved"));
    day(&mut harness, 2);
    assert_eq!(goes(&mut harness, 0.4), (20.0, "absolved"));

    // Not on the day he was caught, though he confesses it then.
    day(&mut harness, 3);
    let prior = the_prior(&harness);
    before(&mut harness, POWERS, prior);
    let sin = confession::sins(harness.world()).remove(0);
    assert_eq!(confession::hold_back(harness.world_mut(), &sin), Some(true));
    assert_eq!(goes(&mut harness, 0.4), (40.0, "caught"));
    let sin = confession::sins(harness.world()).remove(0);
    assert!(confession::confess(harness.world_mut(), &sin));
    assert_eq!(goes(&mut harness, 0.4), (40.0, "caught"));

    // The marks he lifts on no day, nor counts that day as spent, nor one on
    // which he bears less than he could see.
    day(&mut harness, 4);
    assert_eq!(goes(&mut harness, 0.6), (60.0, "marks"));
    assert_eq!(goes(&mut harness, 0.4), (20.0, "absolved"));
    day(&mut harness, 5);
    assert_eq!(goes(&mut harness, 0.004), (0.0, "none"));
    assert_eq!(goes(&mut harness, 0.4), (20.0, "absolved"));
}

/// Down the list and back up, into each sin's glass and out: the keys come by
/// every entry, every line where they scroll, and both deeds.
fn walk(harness: &mut UiHarness) {
    let sins = rows(harness, "entries");
    let seen = |harness: &UiHarness| {
        let at = harness.tree().focused().expect("the focus stays");
        assert!(in_view(harness, at), "{} is out of view", on(harness));
        on(harness)
    };
    for (at, sin) in sins.iter().enumerate() {
        assert_eq!(seen(harness), *sin);
        assert_eq!(format!("entries/{}", on_glass(harness)), *sin);
        harness.tap_action("ui_right");
        let mut over = vec![seen(harness)];
        loop {
            harness.tap_action("ui_down");
            let to = seen(harness);
            if over.last() == Some(&to) {
                break;
            }
            over.push(to);
        }
        let lines = harness.find_key(UiKey::new("lines"));
        let hidden = harness.tree().scroll_max(lines.expect("its lines"));
        let mut all = match hidden.is_some_and(|hidden| hidden > 0.5) {
            true => rows(harness, "rows"),
            false => Vec::new(),
        };
        all.extend(["confess", "hold_back"].map(|deed| format!("deeds/{deed}")));
        assert_eq!(over, all, "{sin}");
        harness.tap_action("ui_left");
        assert_eq!(seen(harness), *sin);
        harness.tap_action("ui_down");
        let next = sins.get(at + 1).unwrap_or(sin);
        assert_eq!(seen(harness), *next);
    }
    for sin in sins.iter().rev().skip(1) {
        harness.tap_action("ui_up");
        assert_eq!(seen(harness), *sin);
    }
}

#[test]
fn keys_and_pad_reach_each_sin_and_both_its_deeds() {
    for words in [1.0, 2.0] {
        let mut harness = harness();
        super::start(&mut harness);
        apart(&mut harness);
        sixteen(&mut harness);
        set_scales(&mut harness, [1280, 720], [1.0, 1.0, words]);
        opened(&mut harness);
        walk(&mut harness);
        by_pad(&mut harness, walk);

        // Accept goes into the glass and confesses, and the next takes its
        // place; and holds back on the other deed.
        let count = |harness: &UiHarness| {
            let sins = confession::sins(harness.world());
            let held = sins.iter().filter(|sin| sin.held).count();
            (sins.len(), held)
        };
        let answers = |harness: &mut UiHarness, down: bool| {
            let sins = rows(harness, "entries");
            let at = sins.iter().position(|sin| *sin == on(harness));
            harness.tap_action("ui_accept");
            while on(harness).starts_with("rows/") {
                harness.tap_action("ui_right");
            }
            assert_eq!(on(harness), "deeds/confess");
            if down {
                harness.tap_action("ui_down");
                assert_eq!(on(harness), "deeds/hold_back");
            }
            harness.tap_action("ui_accept");
            harness.step(2);
            assert_eq!(on(harness), sins[at.expect("on one") + 1]);
        };
        answers(&mut harness, false);
        assert_eq!(count(&harness), (15, 0));
        by_pad(&mut harness, |harness| {
            answers(harness, false);
            answers(harness, true);
        });
        assert_eq!(count(&harness), (14, 1));
        // One held back has the one deed left, and Back goes to the list.
        harness.tap_action("ui_up");
        harness.tap_action("ui_accept");
        while on(&harness).starts_with("rows/") {
            harness.tap_action("ui_right");
        }
        harness.tap_action("ui_down");
        assert_eq!(on(&harness), "deeds/confess");
        harness.tap_action("ui_cancel");
        assert!(on(&harness).starts_with("entries/"));
        // The pointer picks one and presses its deed.
        let third = rows(&harness, "entries")[3].clone();
        press_key(&mut harness, &third);
        assert_eq!(format!("entries/{}", on_glass(&harness)), third);
        press_key(&mut harness, "deeds/hold_back");
        assert_eq!(count(&harness), (14, 2));
        closed(&mut harness);
    }
}
