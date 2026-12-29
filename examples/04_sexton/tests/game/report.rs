//! What the law is told (SX35): who comes to say what they saw of whom, who
//! makes something up, what the Sexton tells it himself from the notebook and
//! is owed for it, and what wins an opinion back.

use example_04_sexton::features::annals::{self, Annals, How, Kind};
use example_04_sexton::features::law::{
    self, Deed, Deeds, Known, Offence, Offences, confession, prior, report,
};
use example_04_sexton::features::notebook::{self, NOTEBOOK};
use example_04_sexton::features::parish;
use example_04_sexton::features::people::{Townsperson, factions};
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::physics::teleport;
use tungsten::core::save::Value;
use tungsten::core::{Entity, EventCursor, EventQueue, Transform, Vec2};
use tungsten::kit::{
    Counters, Mind, Relations, Stance, Witnessed, make_act, opinion, stance, tell,
};
use tungsten::testing::UiHarness;

use super::graft::wear;
use super::law::{act_seen, confrontations, doing, off, run, under};
use super::notebook::{newest, on, opened, press_key, says};
use super::{
    at, bystander_at, keep, player_entity, press_at, probe, saved_as, set_value, skip_hours,
    skip_to, start_with, stays, step_until, tap, top, townspeople, using, wardens,
};

/// Two far corners of the town, out of the Wardens' beat.
const CORNER: Vec2 = Vec2::new(112.0, 1424.0);
const OTHER: Vec2 = Vec2::new(1280.0, 128.0);

/// Open ground in the square.
const SQUARE: Vec2 = Vec2::new(720.0, 560.0);

/// The first of the living the parish's faction `name` has.
fn one_of(harness: &UiHarness, name: &str) -> Entity {
    let factions = factions(harness.world());
    let faction = factions.iter().find(|(faction, _)| faction.name == name);
    faction.expect("one with someone left").1[0]
}

/// Takes the mind off everyone in the town but `who`.
fn only(harness: &mut UiHarness, who: Entity) {
    for (_, person) in townspeople(harness.world()) {
        if person != who {
            harness.world_mut().remove_component::<Mind>(person);
        }
    }
}

/// `who`'s name.
fn name(harness: &UiHarness, who: Entity) -> String {
    annals::subject(harness.world(), who).name
}

/// The offences `who` keeps, answered or not.
fn kept(harness: &UiHarness, who: Entity) -> Vec<Offence> {
    let offences = harness.world().get::<Offences>(who);
    offences.map_or_else(Vec::new, |offences| offences.kept.clone())
}

/// What `who` knows of what others did.
fn knows(harness: &UiHarness, who: Entity) -> Known {
    let known = harness.world().get::<Known>(who);
    known.cloned().unwrap_or_default()
}

/// What the law owes him.
fn favour(harness: &UiHarness) -> i64 {
    let read = probe(harness, "law", Value::Null);
    read["favour"].as_i64().expect("a count")
}

/// How far the nearest Warden stands from `who`.
fn to_the_law(harness: &UiHarness, who: Entity) -> f32 {
    let body = harness.world().get::<tungsten::core::Position>(who);
    let body = body.expect("a body").0;
    let far = wardens(harness).into_iter();
    far.map(|warden| off(harness, warden, body))
        .fold(f32::MAX, f32::min)
}

/// Has a Warden stand 100 px from him in the square and look on, and the
/// others far off.
pub(super) fn by_the_law(harness: &mut UiHarness) -> Entity {
    let (sexton, law) = (player_entity(harness), wardens(harness));
    for &warden in &law {
        teleport(harness.world_mut(), warden, OTHER);
    }
    let warden = law[0];
    stays(harness, warden);
    teleport(harness.world_mut(), sexton, SQUARE);
    let beside = at(harness) + Vec2::new(100.0, 0.0);
    teleport(harness.world_mut(), warden, beside);
    harness.step(30);
    assert_eq!(law::near(harness.world()), Some(warden));
    warden
}

/// Has `thief` steal in a far corner, in his sight alone: the act's number.
fn steals(harness: &mut UiHarness, thief: Entity) -> u64 {
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, CORNER);
    teleport(harness.world_mut(), thief, CORNER + Vec2::new(60.0, 0.0));
    harness.step(30);
    act_seen(harness, "theft", thief, sexton)
}

/// A run whose edict on theft one of the town has just broken before him, who
/// stays there: who, and the act's number.
pub(super) fn seen_stealing() -> (UiHarness, Entity, u64) {
    let mut harness = under("theft");
    let thief = one_of(&harness, "hearth");
    stays(&mut harness, thief);
    let number = steals(&mut harness, thief);
    (harness, thief, number)
}

/// Steps until the law confronts `who`: the frames, and what it was over.
fn confronted(harness: &mut UiHarness, frames: u32, who: Entity) -> (u32, annals::Event) {
    let subject = annals::subject(harness.world(), who);
    let of = |harness: &UiHarness| {
        let mut over = confrontations(harness).into_iter();
        over.find(|event| event.subject == subject)
    };
    let took = step_until(harness, frames, "they are confronted", |harness| {
        of(harness).is_some()
    });
    (took, of(harness).expect("just found"))
}

/// A run with the curfew in force, at ten past eleven of its first night, one
/// of the town out in a far corner of it.
fn one_abroad() -> (UiHarness, Entity) {
    let mut harness = under("curfew");
    let abroad = one_of(&harness, "hearth");
    stays(&mut harness, abroad);
    teleport(harness.world_mut(), abroad, CORNER);
    skip_to(&mut harness, 1, 23.0 + 1.0 / 6.0);
    for need in ["food", "rest"] {
        set_value(&mut harness, abroad, need, 1.0);
    }
    (harness, abroad)
}

#[test]
fn a_reported_neighbour_is_confronted_within_a_day() {
    // He alone sees one of the town out by night.
    let (mut harness, abroad) = one_abroad();
    let sexton = player_entity(&harness);
    let who = name(&harness, abroad);
    teleport(harness.world_mut(), sexton, CORNER + Vec2::new(40.0, 0.0));
    step_until(&mut harness, 60, "he sees them", |harness| {
        !knows(harness, sexton).acts.is_empty()
    });
    let entries = |harness: &UiHarness| {
        let annals = harness.world().resource::<Annals>();
        let acts = annals.of(Kind::Act).cloned();
        acts.collect::<Vec<annals::Event>>()
    };
    let entry = entries(&harness)[0].clone();
    let subject = annals::subject(harness.world(), abroad);
    assert_eq!(
        (&entry.subject, &*entry.detail),
        (&subject, "act.curfew"),
        "whose it is"
    );
    assert!(!entry.public, "nobody else tells of it");
    assert_eq!(entry.reach.map(|reach| reach.how), Some(How::Saw));
    let cause = entry.causes[0].event.expect("the edict's coming");
    let annals = harness.world().resource::<Annals>();
    assert_eq!(annals.event(cause).unwrap().detail, "edict.curfew");
    let rows = notebook::rows(harness.world());
    let row = rows.last().expect("its entry");
    println!("{} / {}", row.line, row.because);
    assert!(
        row.line
            .contains(&format!("· {who} is guilty of night walking · seen"))
    );
    assert_eq!(row.because, "because: The curfew");
    // Seen again past the curfew's own hours: known of, and no second entry.
    skip_hours(&mut harness, 4.1);
    step_until(&mut harness, 60, "he sees them again", |harness| {
        knows(harness, sexton).acts.len() == 2
    });
    assert_eq!(entries(&harness).len(), 1, "once a day");

    // By day the law stands by, and he tells it.
    skip_to(&mut harness, 2, 7.0);
    for body in [sexton, abroad] {
        set_value(&mut harness, body, "food", 1.0);
        set_value(&mut harness, body, "rest", 1.0);
    }
    by_the_law(&mut harness);
    assert_eq!(kept(&harness, abroad), []);
    newest(&mut harness, entry.id);
    opened(&mut harness);
    assert_eq!(on(&harness), format!("entries/{}", entry.id));
    assert_eq!(says(&harness, "deeds"), ["Tell the law", "+1 favour"]);
    press_key(&mut harness, "deeds/tell");
    tap(&mut harness, notebook::ACTION);
    harness.step(2);
    let judged = kept(&harness, abroad);
    let last = knows(&harness, sexton).acts[1].clone();
    assert_eq!(judged.len(), 1, "{judged:?}");
    assert_eq!(
        (judged[0].at, judged[0].told, judged[0].by.as_deref()),
        (last.at, true, Some("the Sexton"))
    );
    let (took, over) = confronted(&mut harness, 6000, abroad);
    println!("told by him, confronted {took} frames on");
    assert_eq!(over.detail, "confronted.curfew");
    assert_eq!(over.causes[0].event, Some(entry.id), "what he has written");
    assert_eq!(over.causes[1].word, "told to the Warden by the Sexton");

    // And the same where one of the devout saw it, and he did not.
    let (mut harness, abroad) = one_abroad();
    let teller = one_of(&harness, "lychgate");
    teleport(harness.world_mut(), teller, CORNER + Vec2::new(40.0, 0.0));
    step_until(&mut harness, 60, "they see them", |harness| {
        !knows(harness, teller).acts.is_empty()
    });
    // A night is for sleep, and nobody goes to a Warden in it.
    for _ in 0..600 {
        harness.step(1);
        assert_ne!(doing(&harness, teller).as_deref(), Some(report::ADVERT));
    }
    skip_to(&mut harness, 2, 5.9);
    set_value(&mut harness, abroad, "food", 1.0);
    let told = step_until(&mut harness, 6000, "the law hears of it", |harness| {
        !kept(harness, abroad).is_empty()
    });
    let by = kept(&harness, abroad)[0].by.clone();
    let far = to_the_law(&harness, teller);
    println!("told {told} frames into the morning, {far:.0} px from the Warden");
    assert_eq!(by, Some(name(&harness, teller)));
    assert!(far < 40.0, "said to his face, {far} px off");
    assert_eq!(entries(&harness), [], "he knows nothing of it");
    // Said once: they have nothing more to tell him.
    let tells = |harness: &UiHarness| doing(harness, teller).as_deref() == Some(report::ADVERT);
    step_until(&mut harness, 200, "they leave him", |harness| {
        !tells(harness)
    });
    for _ in 0..200 {
        harness.step(1);
        assert!(!tells(&harness), "back to say it again");
    }
    let (took, over) = confronted(&mut harness, 6000, abroad);
    println!("told by a neighbour, confronted {took} frames on");
    let word = format!("told to the Warden by {}", by.unwrap());
    assert_eq!(over.causes[1].word, word);
}

/// How many of his `rites` the law has heard of, forty seconds after the last,
/// where one of `faction` alone sees them, far from any Warden.
fn heard_from(faction: &str, rites: usize) -> usize {
    let mut harness = under("pit");
    let one = one_of(&harness, faction);
    only(&mut harness, one);
    let sexton = player_entity(&harness);
    teleport(harness.world_mut(), sexton, OTHER);
    for _ in 0..rites {
        teleport(harness.world_mut(), one, OTHER + Vec2::new(0.0, 100.0));
        harness.step(30);
        act_seen(&mut harness, law::POWERS, sexton, one);
        harness.step(2400);
    }
    let kept = kept(&harness, sexton);
    let by = Some(name(&harness, one));
    assert!(kept.iter().all(|offence| offence.by == by), "{kept:?}");
    kept.len()
}

/// How many of the devout who saw a rite of his go to tell of it `hours` on,
/// their way cut short by a skip.
fn goes_after(hours: f64) -> usize {
    let mut harness = under("pit");
    let one = one_of(&harness, "lychgate");
    only(&mut harness, one);
    let sexton = player_entity(&harness);
    teleport(harness.world_mut(), sexton, OTHER);
    teleport(harness.world_mut(), one, OTHER + Vec2::new(0.0, 100.0));
    harness.step(30);
    act_seen(&mut harness, law::POWERS, sexton, one);
    skip_hours(&mut harness, hours);
    teleport(harness.world_mut(), sexton, CORNER);
    for need in ["food", "rest"] {
        set_value(&mut harness, one, need, 1.0);
    }
    let mut goes = 0;
    for _ in 0..900 {
        harness.step(1);
        goes = goes.max(usize::from(
            doing(&harness, one).as_deref() == Some(report::ADVERT),
        ));
    }
    goes
}

#[test]
fn who_tells_is_by_what_their_faction_thinks() {
    // While they remember it, which is a day.
    assert_eq!([4.0, 26.0].map(goes_after), [1, 0]);
    let runs = [
        ("lychgate", 1),
        ("hearth", 1),
        ("stokehold", 1),
        ("stokehold", 2),
    ];
    let heard = std::thread::scope(|scope| {
        let runs = runs.map(|(faction, rites)| scope.spawn(move || heard_from(faction, rites)));
        runs.map(|run| run.join().unwrap())
    });
    println!("of {runs:?} the law heard {heard:?}");
    assert_eq!(heard, [1, 1, 0, 2]);
}

#[test]
fn a_devout_neighbour_lies_at_his_fifth_part_and_the_law_believes() {
    let mut harness = under("pit");
    let devout = one_of(&harness, "lychgate");
    only(&mut harness, devout);
    let sexton = player_entity(&harness);
    let who = name(&harness, devout);
    for (base, slot) in [
        ("two_lenses", "head"),
        ("plated_ribs", "torso"),
        ("iron_arm", "arm_right"),
        ("hook_arm", "arm_left"),
    ] {
        wear(&mut harness, base, &["idle"], slot);
    }
    let sees = |harness: &mut UiHarness| {
        teleport(harness.world_mut(), sexton, OTHER);
        teleport(harness.world_mut(), devout, OTHER + Vec2::new(0.0, 100.0));
        harness.step(30);
        assert!(knows(harness, devout).saw.is_some());
    };
    sees(&mut harness);
    harness.step(1500);
    assert_eq!(kept(&harness, sexton), [], "not at his fourth part");
    assert_eq!(stance(harness.world(), devout, sexton), Stance::Neutral);

    wear(&mut harness, "iron_shin", &["idle"], "leg_right");
    assert_eq!(stance(harness.world(), devout, sexton), Stance::Hostile);
    sees(&mut harness);
    let took = step_until(&mut harness, 2400, "a lie told", |harness| {
        !kept(harness, sexton).is_empty()
    });
    let lie = kept(&harness, sexton)[0].clone();
    println!("a lie {took} frames on: {lie:?}");
    assert_eq!((&*lie.act, lie.by.as_deref()), (law::POWERS, Some(&*who)));
    let far = to_the_law(&harness, devout);
    println!("told {far:.0} px from the Warden");
    assert!(far < 40.0);
    let deeds = harness.world().get::<law::Deeds>(sexton);
    assert_eq!(deeds, None, "he did nothing");

    // The law believes it, and what he then writes down names them.
    let (_, over) = confronted(&mut harness, 6000, sexton);
    assert_eq!(over.detail, "confronted.pit");
    let word = format!("told to the Warden by {who}");
    assert_eq!(over.causes[1].word, word);
    let rows = notebook::rows(harness.world());
    assert!(rows.last().expect("his own").because.ends_with(&word));

    // Once a day, through a save and a load: three hours on, no other.
    let (id, lied) = (saved_id(&harness, devout), knows(&harness, devout).lied);
    assert_eq!(lied, Some(lie.at));
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    let (sexton, devout) = (
        player_entity(&harness),
        saved_as(&harness, id, "team.town").expect("they came back"),
    );
    assert_eq!(knows(&harness, devout).lied, lied);
    harness.step(2);
    teleport(harness.world_mut(), sexton, OTHER);
    harness.step(2400);
    assert_eq!(kept(&harness, sexton).len(), 1, "once a day");
    // The next day another, and with no edict on the rite, of a theft.
    law::repeal(harness.world_mut(), "pit", lie.at);
    keep(&mut harness);
    skip_to(&mut harness, 2, 12.0);
    let now = super::sim_clock(&harness).now();
    law::enact(harness.world_mut(), "theft", now);
    keep(&mut harness);
    step_until(&mut harness, 2400, "another", |harness| {
        kept(harness, sexton).len() == 2
    });
    let lie = kept(&harness, sexton)[1].clone();
    assert_eq!((&*lie.act, lie.by.as_deref()), ("theft", Some(&*who)));
}

/// `who`'s save ID.
fn saved_id(harness: &UiHarness, who: Entity) -> u64 {
    let subject = annals::subject(harness.world(), who);
    subject.id.expect("saved")
}

/// The witnessings each of `who` had since `read` last did, `(saw it
/// themselves, was told of it)`.
fn had(
    harness: &UiHarness,
    read: &mut EventCursor<Witnessed>,
    who: &[Entity],
) -> Vec<(usize, usize)> {
    let queue = harness.world().resource::<EventQueue<Witnessed>>();
    let sent: Vec<Witnessed> = read.read(queue).cloned().collect();
    let of = |who: &Entity, told: bool| {
        let theirs = sent.iter().filter(|seen| seen.witness == *who);
        theirs.filter(|seen| seen.told == told).count()
    };
    who.iter()
        .map(|who| (of(who, false), of(who, true)))
        .collect()
}

#[test]
fn the_law_hears_nothing_from_standing_near() {
    // A stranger to the town's factions sees a rite of his 90 px from a Warden
    // who does not, and another of the town stands by the two.
    let mut harness = under("pit");
    let (sexton, warden) = (player_entity(&harness), wardens(&harness)[0]);
    stays(&mut harness, warden);
    teleport(harness.world_mut(), sexton, CORNER);
    let near = CORNER + Vec2::new(290.0, 0.0);
    teleport(harness.world_mut(), warden, near);
    let teller = bystander_at(&mut harness, CORNER + Vec2::new(200.0, 0.0));
    let other = bystander_at(&mut harness, CORNER + Vec2::new(300.0, 0.0));
    harness.step(30);
    let mut read = EventCursor::<Witnessed>::new();
    had(&harness, &mut read, &[]);
    assert!(make_act(harness.world_mut(), law::POWERS, sexton, None));
    let mut sent = [(0, 0); 3];
    for _ in 0..600 {
        harness.step(1);
        let had = had(&harness, &mut read, &[teller, other, warden]);
        for (sum, had) in sent.iter_mut().zip(had) {
            *sum = (sum.0 + had.0, sum.1 + had.1);
        }
    }
    println!("seen and told: {sent:?}");
    assert_eq!(sent, [(1, 0), (0, 1), (0, 0)]);
    assert_eq!(kept(&harness, sexton), []);
}

#[test]
fn he_tells_with_the_law_near_and_is_favoured_once_it_judges() {
    let (mut harness, thief, first) = seen_stealing();
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let subject = annals::subject(harness.world(), thief);

    // Nobody of the law's by, and the reason stands in the price's place.
    opened(&mut harness);
    assert_eq!(
        says(&harness, "deeds"),
        ["Tell the law", "only with the law by"]
    );
    tap(&mut harness, "page_deed");
    tap(&mut harness, notebook::ACTION);
    harness.step(2);
    assert_eq!((kept(&harness, thief), favour(&harness)), (vec![], 0));

    // With one by: told by its key, once, and favoured once it is judged.
    by_the_law(&mut harness);
    opened(&mut harness);
    assert_eq!(says(&harness, "deeds"), ["Tell the law", "+1 favour"]);
    tap(&mut harness, "page_deed");
    assert_eq!(says(&harness, "deeds"), ["Tell the law", "told already"]);
    assert!(on(&harness).starts_with("entries/"));
    tap(&mut harness, "page_deed");
    assert_eq!(top(&harness), Some(NOTEBOOK));
    assert_eq!(favour(&harness), 0, "the world stands still under it");
    tap(&mut harness, notebook::ACTION);
    harness.step(2);
    assert_eq!((kept(&harness, thief).len(), favour(&harness)), (1, 1));
    assert_eq!(report::deed(harness.world(), &subject), None, "judged");

    // Told again, to the other Warden, once twenty more were answered since:
    // it is the same one, and as much as it was.
    let answered = |harness: &mut UiHarness| {
        let now = super::sim_clock(harness).now();
        let offences = harness.world_mut().get_mut::<Offences>(thief);
        for offence in &mut offences.expect("theirs").kept {
            offence.answered = Some(now);
        }
        let counters = harness.world_mut().get_mut::<Counters>(thief);
        counters.expect("theirs").set("offence", 0);
    };
    let beside = at(&harness) + Vec2::new(160.0, 0.0);
    teleport(harness.world_mut(), thief, beside);
    harness.step(30);
    for _ in 0..20 {
        act_seen(&mut harness, "theft", thief, law[0]);
        answered(&mut harness);
    }
    assert_eq!(kept(&harness, thief).len(), 21);
    assert!(tell(harness.world_mut(), sexton, law[1], first));
    harness.step(3);
    assert_eq!((kept(&harness, thief).len(), favour(&harness)), (21, 1));

    // One of a hundred hours ago is heard, through a save and a load.
    let old = steals(&mut harness, thief);
    let made = knows(&harness, sexton).acts.last().cloned();
    let made = made.expect("the last of them");
    assert_eq!(made.number, old);
    for _ in 0..10 {
        skip_hours(&mut harness, 10.0);
        keep(&mut harness);
        for need in ["food", "rest"] {
            set_value(&mut harness, thief, need, 1.0);
        }
        let district = super::district(&harness);
        set_value(&mut harness, district, "discord", 0.17);
    }
    let saved = save::capture(harness.world()).expect("the run saves");
    let id = subject.id.expect("saved");
    start_with(&mut harness, RunStart::from(saved));
    let sexton = player_entity(&harness);
    let thief = saved_as(&harness, id, "team.town").expect("they came back");
    assert_eq!(knows(&harness, sexton).acts.last(), Some(&made));
    let warden = by_the_law(&mut harness);
    let before = kept(&harness, thief).len();
    let deed = report::deed(harness.world(), &subject);
    assert_eq!(deed, Some((old, Ok(warden))));
    assert!(report::ask(harness.world_mut(), &subject));
    harness.step(2);
    let after = kept(&harness, thief);
    assert_eq!((after.len(), favour(&harness)), (before + 1, 2));
    assert_eq!(after.last().map(|offence| offence.at), Some(made.at));
}

#[test]
fn a_neighbour_told_on_to_the_prior_is_judged_by_the_next_warden() {
    let (mut harness, thief, _) = seen_stealing();
    let (sexton, law) = (player_entity(&harness), wardens(&harness));
    let at = knows(&harness, sexton).acts[0].at;
    let acts = harness.world().resource::<Annals>().of(Kind::Act);
    let entry = acts.last().expect("what he saw").id;
    // He stole at the same moment and has confessed it, which is his own to
    // have kept quiet.
    let own = Deed {
        act: "theft".to_owned(),
        at,
        of: None,
    };
    harness.world_mut().insert(sexton, Deeds(vec![own]));
    let sin = confession::sins(harness.world()).remove(0);
    assert!(confession::confess(harness.world_mut(), &sin));

    // By day with no Warden by, the Prior is told.
    for &warden in &law {
        stays(&mut harness, warden);
        teleport(harness.world_mut(), warden, OTHER);
    }
    let prior = prior::entity(harness.world()).expect("the run's Prior");
    let placed = harness.world().get::<Transform>(prior);
    let beside = placed.expect("placed").position;
    teleport(harness.world_mut(), sexton, beside + Vec2::new(0.0, 40.0));
    harness.step(30);
    assert_eq!(law::near(harness.world()), Some(prior));
    newest(&mut harness, entry);
    opened(&mut harness);
    assert_eq!(says(&harness, "deeds"), ["Tell the law", "+1 favour"]);
    tap(&mut harness, "page_deed");
    assert_eq!(says(&harness, "deeds"), ["Tell the law", "told already"]);
    tap(&mut harness, notebook::ACTION);
    harness.step(120);
    assert_eq!((kept(&harness, thief), favour(&harness)), (vec![], 0));

    // The next Warden to come near him hears of it, once.
    teleport(harness.world_mut(), law[0], beside + Vec2::new(0.0, 110.0));
    harness.step(120);
    let judged = kept(&harness, thief);
    assert_eq!(judged.len(), 1, "{judged:?}");
    let by = judged[0].by.as_deref();
    assert_eq!(
        (judged[0].at, judged[0].told, by),
        (at, true, Some("the Prior"))
    );
    assert_eq!((kept(&harness, sexton), favour(&harness)), (vec![], 1));

    // One the Prior saw himself is told all the same, and owed as much.
    teleport(harness.world_mut(), law[0], OTHER);
    teleport(harness.world_mut(), thief, beside + Vec2::new(60.0, 60.0));
    harness.step(30);
    let number = act_seen(&mut harness, "theft", thief, sexton);
    let saw = knows(&harness, prior).acts;
    assert!(saw.iter().any(|act| act.number == number), "{saw:?}");
    let subject = annals::subject(harness.world(), thief);
    let deed = |harness: &UiHarness| report::deed(harness.world(), &subject);
    assert_eq!(deed(&harness), Some((number, Ok(prior))));
    assert!(report::ask(harness.world_mut(), &subject));
    harness.step(2);
    assert_eq!(deed(&harness), Some((number, Err(report::TOLD))));
    assert_eq!((kept(&harness, thief).len(), favour(&harness)), (1, 1));
    teleport(harness.world_mut(), law[0], beside + Vec2::new(0.0, 110.0));
    harness.step(120);
    assert_eq!((kept(&harness, thief).len(), favour(&harness)), (2, 2));
}

#[test]
fn what_he_does_wins_an_opinion_back_once_a_day() {
    let mut harness = run(None);
    let sexton = player_entity(&harness);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    let all: Vec<Entity> = townspeople(harness.world())
        .into_iter()
        .map(|(_, person)| person)
        .collect();
    for &person in &all {
        stays(&mut harness, person);
        teleport(harness.world_mut(), person, OTHER);
    }
    let (first, second) = (all[0], all[1]);
    let thinks = |harness: &UiHarness, who: Entity| opinion(harness.world(), who, sexton);
    let place = harness.world().get::<tungsten::core::Transform>(engine);
    let place = place.expect("placed").position;
    teleport(harness.world_mut(), first, place + Vec2::new(90.0, 60.0));

    // A prayer at the engine, which wants for nothing, in the sight of one, and
    // another who comes to see the next.
    let prays = |harness: &mut UiHarness| {
        set_value(harness, engine, "tallow", 9.0);
        set_value(harness, engine, "condition", 1.0);
        press_at(harness, engine, "feed");
        assert_eq!(using(harness).as_deref(), Some("pray"));
        harness.step(60);
    };
    prays(&mut harness);
    assert_eq!((thinks(&harness, first), thinks(&harness, second)), (2, 0));
    harness.step(840);
    teleport(harness.world_mut(), second, place + Vec2::new(-90.0, 60.0));
    harness.step(30);
    prays(&mut harness);
    assert_eq!((thinks(&harness, first), thinks(&harness, second)), (2, 2));

    // Its tallow fed is another kind of thing, and the next day each counts
    // again.
    teleport(harness.world_mut(), sexton, SQUARE);
    harness.step(30);
    set_value(&mut harness, engine, "tallow", 1.0);
    press_at(&mut harness, engine, "feed");
    assert_eq!(using(&harness).as_deref(), Some("feed"));
    harness.step(60);
    assert_eq!((thinks(&harness, first), thinks(&harness, second)), (4, 4));
    let won = knows(&harness, first).kind;
    let won: Vec<&str> = won.keys().map(String::as_str).collect();
    assert_eq!(won, [report::PRAYED, report::SERVED]);
    skip_to(&mut harness, 2, 9.0);
    keep(&mut harness);
    prays(&mut harness);
    assert_eq!((thinks(&harness, first), thinks(&harness, second)), (6, 6));

    // And what each remembers of others is as the plan has it.
    let keeps = |who: Entity| {
        let held = harness.world().get::<Relations>(who).expect("relations");
        (held.acts(), held.keep())
    };
    assert_eq!(keeps(first), (8, Some(24.0)));
    assert_eq!(keeps(sexton), (64, Some(240.0)));
    assert_eq!(keeps(wardens(&harness)[0]), (64, Some(240.0)));
    let of = harness.world().get::<Townsperson>(first).expect("rolled");
    let faction = parish::data(harness.world())
        .and_then(|parish| example_04_sexton::features::people::faction(parish, of));
    let held = harness.world().get::<Relations>(first);
    assert_eq!(
        held.and_then(Relations::faction),
        faction.map(|faction| &*faction.name)
    );
}
