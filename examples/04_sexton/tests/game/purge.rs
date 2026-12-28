//! The purge (SX32, SX33): called by the storyteller for the next morning,
//! come and walked by three Censers, what their fire takes and what it leaves,
//! burned out at once where hours are to be skipped, and the pair at a site.

use example_04_sexton::features::annals::{Annals, Event, How, Kind};
use example_04_sexton::features::graft::Operation;
use example_04_sexton::features::notebook::{self, causes::causes};
use example_04_sexton::features::people::Townsperson;
use example_04_sexton::features::purge::{self, Burning, Purge};
use example_04_sexton::features::site::{self, GENERATOR};
use example_04_sexton::features::spiral;
use example_04_sexton::features::stages::{Lost, Stages};
use example_04_sexton::features::town::{TOWN, Town};
use example_04_sexton::features::trip::YARD;
use example_04_sexton::features::{annals, blight, parish, stages};
use example_04_sexton::game::GAMEPLAY;
use example_04_sexton::save;
use example_04_sexton::shell::RunStart;
use tungsten::core::physics::teleport;
use tungsten::core::save::Saved;
use tungsten::core::{Entity, Vec2, World};
use tungsten::kit::{
    DamageRequest, Flags, Health, Mind, Perception, Source, Stats, Tags, centre_of, reservation_of,
};
use tungsten::testing::UiHarness;

use super::body::{open, told};
use super::director::{banked, fired_as, hold, stand, tick_until};
use super::graft::{at_slab, wear};
use super::site::{laid, room_of, seed};
use super::{
    discord, harness, home, keep, mend, pass_to, player_entity, quiet_site, room, saved_as,
    set_value, settle, sim_clock, skip_to, start, start_with, stat, stays, step_until, tagged, tap,
    time_at, to_site, top, townspeople, value, wardens,
};

/// The square's south edge, the town's middle, the corner of it that no blight
/// or Censer comes near, one far from the gate they come in by, and one for the
/// law.
const SQUARE: Vec2 = Vec2::new(680.0, 720.0);
const MIDDLE: Vec2 = Vec2::new(768.0, 768.0);
const CORNER: Vec2 = Vec2::new(64.0, 64.0);
const FAR: Vec2 = Vec2::new(128.0, 1424.0);
const LAW: Vec2 = Vec2::new(1424.0, 64.0);

/// The Censers standing in the area `area`.
fn censers(harness: &UiHarness, area: &str) -> Vec<Entity> {
    let all = harness.world().query::<(Entity, &Tags, &Saved)>();
    let there = all.filter(|(_, tags, saved)| tags.has(purge::TEAM) && saved.area() == Some(area));
    let mut there: Vec<Entity> = there.map(|(censer, ..)| censer).collect();
    there.sort_unstable_by_key(|&censer| id(harness, censer));
    there
}

/// How many of their brands stand.
fn brands(harness: &UiHarness) -> usize {
    let all = harness.world().query::<&Tags>();
    all.filter(|tags| tags.has("brand")).count()
}

fn state(harness: &UiHarness) -> &Purge {
    harness.world().resource::<Purge>()
}

fn burning(harness: &UiHarness) -> Option<&Burning> {
    state(harness).burning.as_ref()
}

/// The annals' events of a purge.
fn events(harness: &UiHarness) -> Vec<Event> {
    let annals = harness.world().resource::<Annals>();
    annals.of(Kind::Purge).cloned().collect()
}

fn health(world: &World, body: Entity) -> f32 {
    world.get::<Health>(body).map_or(0.0, Health::current)
}

/// Leaves `body` `left` of its health, by a hit that starts no window.
fn hurt(harness: &mut UiHarness, body: Entity, left: f32) {
    let stats = harness.world().get::<Stats>(body);
    let taken = stats.and_then(|stats| stats.get("damage_taken"));
    let takes = (health(harness.world(), body) - left) / taken.unwrap_or(1.0);
    let hit = DamageRequest::new(body, takes).with_periodic(true);
    hit.queue(harness.world_mut());
    harness.step(2);
    assert!((health(harness.world(), body) - left).abs() < 0.001);
}

/// The law's own out of the way, so nobody is judged and none of them sees a
/// mark: both in a corner of their own, with nothing to do.
fn lawless(harness: &mut UiHarness) {
    for warden in wardens(harness) {
        stays(harness, warden);
        teleport(harness.world_mut(), warden, LAW);
    }
}

/// A run on `day` at 06:00 with the district at `level`, his needs met and the
/// law's own away.
fn darkened(day: u32, level: f64) -> UiHarness {
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    lawless(&mut harness);
    for day in 2..=day {
        skip_to(&mut harness, day, 6.0);
        keep(&mut harness);
    }
    hold(&mut harness, level);
    harness
}

/// Calls a purge now; the world time it is due.
fn called(harness: &mut UiHarness) -> u64 {
    let now = sim_clock(harness).now();
    assert!(purge::call(harness.world_mut(), now), "one is called");
    state(harness).called.expect("the call").due
}

/// Calls one for seven on `day` and stands just past it.
fn comes(harness: &mut UiHarness, day: u32) {
    assert_eq!(called(harness), time_at(harness, day, 7.0));
    skip_to(harness, day, 6.95);
    step_until(harness, 90, "the Censers", |harness| {
        burning(harness).is_some()
    });
}

/// Steps to the end of the purge that burns; the frames it took.
fn out(harness: &mut UiHarness) -> u32 {
    step_until(harness, 9000, "its end", |harness| {
        burning(harness).is_none()
    })
}

/// Turns the townsperson `who` where they are put, at `at`: their turned body.
fn turn(harness: &mut UiHarness, who: Entity, at: Vec2) -> Entity {
    let id = harness.world().get::<Saved>(who).expect("saved").id().0;
    teleport(harness.world_mut(), who, at);
    set_value(harness, who, "corruption", 0.8);
    harness.step(2);
    saved_as(harness, id, spiral::TURNED).expect("turned")
}

/// Gives the townsperson `who` the marks, stood at `at` with nothing to do.
fn mark(harness: &mut UiHarness, who: Entity, at: Vec2) {
    stays(harness, who);
    teleport(harness.world_mut(), who, at);
    set_value(harness, who, "corruption", 0.65);
}

#[test]
fn a_purge_is_called_by_day_and_comes_at_seven() {
    // By the director, once its points are banked and the district is dark
    // enough, at the first check by day: called for the next seven, and he has
    // heard of it.
    let mut harness = banked(3, 12.0);
    stand(&mut harness, None);
    let flags = harness.world_mut().resource_mut::<Flags>();
    flags.set(purge::CALLED, false);
    hold(&mut harness, 0.3);
    tick_until(&mut harness, 3, "the call", |harness| {
        state(harness).called.is_some()
    });
    let fired = fired_as(&harness, purge::PURGE);
    let due = time_at(&harness, 4, purge::COMES);
    assert_eq!(state(&harness).called.expect("called").due, due);
    let all = events(&harness);
    let [call] = &all[..] else {
        panic!("one call: {all:?}");
    };
    assert_eq!(fired, [call.at]);
    assert_eq!(
        (call.detail.as_str(), call.subject.name.as_str()),
        (purge::CALLED, "the law")
    );
    let reach = call.reach.expect("he has heard");
    assert_eq!((reach.at, reach.how), (call.at, How::Told));
    let line = &notebook::rows(harness.world()).pop().expect("a row").line;
    assert!(
        line.contains("The law called the Censers for the morning"),
        "{line}"
    );
    // One is called at a time, and the flag keeps the director from another.
    let now = sim_clock(&harness).now();
    assert!(!purge::call(harness.world_mut(), now));
    let flags = |harness: &UiHarness| harness.world().resource::<Flags>().has(purge::CALLED);
    assert!(flags(&harness));

    // At the site that evening and that night: nobody comes till seven, and
    // then three do, by the town's gate, with him not there.
    keep(&mut harness);
    to_site(&mut harness);
    quiet_site(&mut harness);
    skip_to(&mut harness, 4, 6.9);
    keep(&mut harness);
    hold(&mut harness, 0.3);
    while sim_clock(&harness).now() < due {
        assert!(burning(&harness).is_none() && censers(&harness, TOWN).is_empty());
        harness.step(1);
    }
    harness.step(1);
    assert!(burning(&harness).is_some() && state(&harness).called.is_none());
    let own = censers(&harness, TOWN);
    assert_eq!((own.len(), room(&harness).as_deref()), (3, Some(YARD)));
    let gate = harness.world().resource::<Town>().gate_return;
    for censer in own {
        let at = centre_of(harness.world(), censer).expect("placed");
        assert!(at.distance(gate) < 48.0, "{at}");
    }

    // Past seven in a skip that ends by day, they come as it ends; past the
    // last hour there is for it, the morning after.
    for (hour, day, comes) in [(14.0, 3, 14.0), (18.0, 4, 7.0)] {
        let mut harness = darkened(2, 0.34);
        skip_to(&mut harness, 2, 12.0);
        assert_eq!(called(&mut harness), time_at(&harness, 3, 7.0));
        let called = state(&harness).called.expect("the call").event;
        let until = time_at(&harness, 3, hour);
        pass_to(&mut harness, until);
        keep(&mut harness);
        hold(&mut harness, 0.34);
        if day == 4 {
            harness.step(120);
            assert!(burning(&harness).is_none() && state(&harness).called.is_some());
            skip_to(&mut harness, 4, 6.95);
            hold(&mut harness, 0.34);
        }
        step_until(&mut harness, 90, "the Censers", |harness| {
            burning(harness).is_some()
        });
        let came = sim_clock(&harness).now();
        let wanted = time_at(&harness, day, comes);
        // Everyone has looked about them first, once the hours have passed.
        let step = sim_clock(&harness).step_ms();
        assert!(came >= wanted && came <= wanted + 33 * step, "{hour}");
        assert_eq!(censers(&harness, TOWN).len(), 3);

        // At eight in the evening they go, whatever is left.
        if day == 4 {
            assert!(brands(&harness) > 0);
            // Two such days would turn him.
            let sexton = player_entity(&harness);
            set_value(&mut harness, sexton, "corruption", 0.0);
            keep(&mut harness);
            skip_to(&mut harness, 4, 19.95);
            step_until(&mut harness, 60, "their hour", |harness| {
                burning(harness).is_none()
            });
            let went = sim_clock(&harness).now();
            let wanted = time_at(&harness, 4, purge::GOES);
            assert!(went >= wanted && went <= wanted + 2 * step);
            assert!(!blight::cells(harness.world()).is_empty());
            assert_eq!(brands(&harness), 0);
            let end = events(&harness).pop().expect("their end");
            assert_eq!(end.causes.last().map(|it| it.event), Some(Some(called)));
        }
    }
}

#[test]
fn a_purge_burns_corruption_back_and_the_notebook_says_why() {
    let mut harness = darkened(2, 0.34);
    let people = townspeople(harness.world());
    // One turned by his side, and one across the town.
    let sexton = player_entity(&harness);
    teleport(harness.world_mut(), sexton, SQUARE + Vec2::new(-70.0, 0.0));
    turn(&mut harness, people[0].1, SQUARE);
    turn(&mut harness, people[1].1, FAR);
    comes(&mut harness, 2);
    let (cells, began) = (blight::cells(harness.world()).len(), discord(&harness));
    assert!((20..=26).contains(&cells), "{cells} cells at {began}");
    let frames = out(&mut harness);
    println!("{cells} cells and two turned in {frames} frames");

    // Each cell took its share of the discord with it, so the hour paints none
    // back, and the turned are dead.
    let ended = discord(&harness);
    let share = cells as f64 / 120.0;
    assert!((began - ended - share).abs() < 0.01, "{began} to {ended}");
    assert!(ended < 0.2);
    assert_eq!(spiral::turned(harness.world()), 0);
    let hour = time_at(&harness, 1, 8.0) - time_at(&harness, 1, 7.0);
    let next = (sim_clock(&harness).now() / hour + 1) * hour;
    step_until(&mut harness, 800, "the hour", |harness| {
        sim_clock(harness).now() >= next
    });
    harness.step(1);
    assert_eq!(blight::cells(harness.world()).len(), 0);
    // They walk out by the gate, and nothing of theirs stays.
    step_until(&mut harness, 1500, "their way out", |harness| {
        censers(harness, TOWN).is_empty()
    });
    assert_eq!(brands(&harness), 0);

    // The account, and its words.
    let all = events(&harness);
    let [call, end] = &all[..] else {
        panic!("a call and an end: {all:?}");
    };
    assert_eq!(end.detail, purge::ENDED);
    let why: Vec<_> = end
        .causes
        .iter()
        .map(|cause| (cause.word.as_str(), cause.amount, cause.event))
        .collect();
    let wanted = [
        ("patches of blight", Some(cells as f64), None),
        ("of the turned", Some(2.0), None),
        ("the law's call", None, Some(call.id)),
    ];
    assert_eq!(why, wanted);
    let rows = notebook::rows(harness.world());
    let row = rows.iter().find(|row| row.line.contains("The Censers"));
    let row = row.expect("the end reached him");
    assert!(row.line.contains("The Censers burned what they found"));
    let because = format!("because: {cells} patches of blight · 2 of the turned · the law's call");
    assert_eq!(row.because, because);

    // Each death is by their fire, and he saw one lie: the window runs from it
    // through the purge to the district.
    let annals = harness.world().resource::<Annals>();
    let deaths: Vec<Event> = annals.of(Kind::Death).cloned().collect();
    assert_eq!(deaths.len(), 2);
    for death in &deaths {
        let [cause] = &death.causes[..] else {
            panic!("one cause: {death:?}");
        };
        assert_eq!(
            (cause.word.as_str(), cause.event),
            ("the Censers' fire", Some(call.id))
        );
    }
    let seen = deaths.iter().find(|death| death.reach.is_some());
    let seen = seen.expect("the one by his side");
    let chain = causes(harness.world(), seen.id);
    let chain: Vec<_> = chain
        .iter()
        .map(|cause| (cause.words.as_str(), cause.entry, cause.of))
        .collect();
    let wanted = [
        ("Censers called", Some((call.id, 2)), None),
        ("the district's discord", None, Some(0)),
    ];
    assert_eq!(chain, wanted);
}

#[test]
fn the_fire_takes_the_marked_it_sees_once_a_day_and_him_too() {
    // A neighbour by a blighted cell in the middle of the town and one in a
    // corner none of them looks into, both marked, and he on the cell's other
    // side.
    let mut harness = darkened(2, 0.34);
    let sexton = player_entity(&harness);
    let people = townspeople(harness.world());
    let (near, hidden) = (people[2].1, people[3].1);
    // A Warden's last look held the hidden one as the hours before it passed,
    // which is no look since.
    mark(&mut harness, hidden, CORNER);
    let law = wardens(&harness)[0];
    teleport(harness.world_mut(), law, CORNER + Vec2::new(60.0, 0.0));
    step_until(&mut harness, 60, "their look", |harness| {
        let eye = harness.world().get::<Perception>(law);
        eye.is_some_and(|eye| eye.sees(hidden))
    });
    teleport(harness.world_mut(), law, LAW);
    called(&mut harness);
    skip_to(&mut harness, 2, 8.0);
    step_until(&mut harness, 90, "the Censers", |harness| {
        burning(harness).is_some()
    });
    let world = harness.world();
    let cells = blight::cells(world).into_iter();
    let far = |at: &Vec2| at.distance(MIDDLE);
    let cells = cells.filter_map(|cell| blight::centre(world, cell));
    let cell = cells.min_by(|a, b| far(a).total_cmp(&far(b)));
    let cell = cell.expect("a blighted cell");
    mark(&mut harness, near, cell + Vec2::new(70.0, 0.0));
    teleport(harness.world_mut(), sexton, cell - Vec2::new(70.0, 0.0));
    // So much that the third half second is what takes the marks off.
    set_value(&mut harness, near, "corruption", 0.585);
    set_value(&mut harness, sexton, "corruption", 0.585);
    let whole = health(harness.world(), near);
    let his = health(harness.world(), sexton);
    let lost = burns(&mut harness, &[near, sexton]);
    for ((who, was), lost) in [(near, whole), (sexton, his)].into_iter().zip(lost) {
        assert_eq!(was_taken(&harness, who, was), 1.5);
        assert!((lost - 0.15).abs() < 0.005, "{lost}");
        assert!(!tagged(&harness, who, stages::MARKS), "back to whispers");
    }

    // The marks again before it is over: not again today.
    set_value(&mut harness, near, "corruption", 0.585);
    set_value(&mut harness, sexton, "corruption", 0.585);
    out(&mut harness);
    assert_eq!(was_taken(&harness, near, whole), 1.5);
    assert_eq!(was_taken(&harness, sexton, his), 1.5);
    assert_eq!(health(harness.world(), hidden), whole, "nobody saw them");
    assert!(!state(&harness).hits.contains_key(&id(&harness, hidden)));
    let ended = events(&harness).pop().expect("the end");
    let marked = ended.causes.iter().find(|it| it.word == "of the marked");
    assert_eq!(marked.and_then(|marked| marked.amount), Some(2.0));

    // Another day, another purge: it kills the neighbour, and leaves him the
    // half of a health he has, his corruption burned alone.
    called(&mut harness);
    for (day, hour) in [(2, 20.0), (3, 6.9)] {
        keep(&mut harness);
        set_value(&mut harness, near, "food", 1.0);
        // The night takes neither past the marks.
        for who in [near, sexton] {
            set_value(&mut harness, who, "corruption", 0.1);
        }
        skip_to(&mut harness, day, hour);
        assert!(censers(&harness, TOWN).is_empty(), "gone by then");
    }
    harness.step(30);
    hold(&mut harness, 0.34);
    set_value(&mut harness, near, "corruption", 0.585);
    set_value(&mut harness, sexton, "corruption", 0.585);
    hurt(&mut harness, near, 1.5);
    hurt(&mut harness, sexton, 0.5);
    let name = annals::subject(harness.world(), near).name;
    let lost = burns(&mut harness, &[near, sexton]);
    assert_eq!(health(harness.world(), near), 0.0);
    assert_eq!(health(harness.world(), sexton), 0.5);
    assert!((lost[1] - 0.15).abs() < 0.005, "{lost:?}");
    let annals = harness.world().resource::<Annals>();
    let death = annals.of(Kind::Death).last().expect("a death");
    assert_eq!(death.subject.name, name);
    assert_eq!(death.causes[0].event, purge::cited(harness.world()));

    // And at the site, down to the same half on two stilts, which every hit is
    // the harder for.
    let mut harness = outside(3);
    let sexton = player_entity(&harness);
    for leg in ["leg_left", "leg_right"] {
        assert!(wear(&mut harness, "stilt", &[], leg));
    }
    harness.step(2);
    assert!(stat(&harness, "damage_taken") > 1.15);
    set_value(&mut harness, sexton, "corruption", 0.585);
    hurt(&mut harness, sexton, 1.0);
    beside(&mut harness);
    let lost = burns(&mut harness, &[sexton]);
    assert!((health(harness.world(), sexton) - 0.5).abs() < 0.001);
    assert!((lost[0] - 0.15).abs() < 0.005, "{lost:?}");
}

/// Steps until the fire has had all it may today of each of `bodies`: what
/// each has lost of their corruption since their first half second in it.
fn burns(harness: &mut UiHarness, bodies: &[Entity]) -> Vec<f64> {
    let ids: Vec<u64> = bodies.iter().map(|&who| id(harness, who)).collect();
    let had = |harness: &UiHarness, who: Entity| value(harness, who, "corruption");
    let mut was: Vec<f64> = bodies.iter().map(|&who| had(harness, who)).collect();
    let mut lost = vec![None; bodies.len()];
    for _ in 0..4000 {
        harness.step(1);
        for (n, &who) in bodies.iter().enumerate() {
            match state(harness).hits.get(&ids[n]) {
                None => was[n] = had(harness, who),
                Some(&hits) if hits == purge::TIMES && lost[n].is_none() => {
                    lost[n] = Some(was[n] - had(harness, who));
                }
                Some(_) => {}
            }
        }
        if lost.iter().all(Option::is_some) {
            // The last half second lands at the step after it.
            harness.step(1);
            return lost.into_iter().flatten().collect();
        }
    }
    panic!("not all burned: {:?}", state(harness));
}

/// What `who`, of `whole` health, has lost.
fn was_taken(harness: &UiHarness, who: Entity, whole: f32) -> f32 {
    whole - health(harness.world(), who)
}

/// What a skip finds of a purge: the run, the call's number, how many cells it
/// began with, and the save IDs of the turned one and the marked neighbour, whom
/// the fire will kill both.
struct Half {
    harness: UiHarness,
    call: u32,
    cells: usize,
    turned: u64,
    marked: u64,
    /// The district's discord as it began, and when.
    began: (f64, u64),
}

/// A purge five seconds old: most of its cells left, one turned across the town
/// from its Censers, and a marked neighbour there whom the law has seen.
fn half() -> Half {
    let mut harness = darkened(2, 0.34);
    let people = townspeople(harness.world());
    let (turned, marked) = (people[0], people[2].1);
    turn(&mut harness, turned.1, FAR);
    mark(&mut harness, marked, FAR + Vec2::new(60.0, 0.0));
    hurt(&mut harness, marked, 1.5);
    let law = wardens(&harness)[0];
    teleport(harness.world_mut(), law, FAR + Vec2::new(60.0, -40.0));
    comes(&mut harness, 2);
    let cells = blight::cells(harness.world()).len();
    let began = (discord(&harness), sim_clock(&harness).now());
    harness.step(300);
    assert!(tagged(&harness, marked, purge::DUE));
    Half {
        call: burning(&harness).expect("it burns").event,
        marked: id(&harness, marked),
        harness,
        cells,
        turned: turned.0,
        began,
    }
}

impl Half {
    /// He bears the marks and the law sees him, unburned yet; when.
    fn seen(&mut self) -> u64 {
        let harness = &mut self.harness;
        let sexton = player_entity(harness);
        set_value(harness, sexton, "corruption", 0.6);
        let at = centre_of(harness.world(), sexton).expect("placed");
        let law = wardens(harness)[1];
        teleport(harness.world_mut(), law, at + Vec2::new(0.0, 60.0));
        step_until(harness, 60, "he is seen", |harness| {
            tagged(harness, sexton, purge::DUE)
        });
        let left = blight::cells(harness.world()).len();
        assert!(left > 5, "{left} cells left");
        assert!(!state(harness).hits.contains_key(&id(harness, sexton)));
        sim_clock(harness).now()
    }

    /// Everything the purge had left is burned, by when he went about it at
    /// `at`, and the account is closed; he is as he was.
    fn settled(&self, at: u64, his: f32) {
        let harness = &self.harness;
        let world = harness.world();
        assert!(burning(harness).is_none());
        assert_eq!(blight::cells(world).len(), 0);
        assert_eq!(spiral::turned(world), 0);
        assert!(censers(harness, TOWN).is_empty(), "gone");
        assert_eq!(brands(harness), 0);
        let by = self.began.0 - self.cells as f64 / 120.0;
        let hours = (sim_clock(harness).now() - self.began.1) as f64 / 3_600_000.0;
        let drift = discord(harness) - by;
        assert!(drift.abs() < 0.004 * hours + 0.005, "{drift} in {hours} h");
        let all = events(harness);
        let end = all.last().expect("its end");
        assert_eq!(end.detail, purge::ENDED);
        let amount = |word: &str| {
            let cause = end.causes.iter().find(|cause| cause.word == word);
            cause.and_then(|cause| cause.amount)
        };
        assert_eq!(amount("patches of blight"), Some(self.cells as f64));
        assert_eq!(amount("of the turned"), Some(1.0));
        assert_eq!(amount("of the marked"), Some(1.0));
        let step = sim_clock(harness).step_ms();
        assert!(end.at >= at && end.at < at + 200 * step, "as he went");
        // The deaths too, by the fire, and read after a load alike.
        let annals = world.resource::<Annals>();
        for who in [self.turned, self.marked] {
            let mut dead = annals.of(Kind::Death);
            let dead = dead.find(|death| death.subject.id == Some(who));
            let dead = dead.expect("the fire's");
            assert_eq!(dead.causes[0].event, Some(self.call));
            assert!(dead.at >= at && dead.at <= end.at, "at the hour he left");
        }
        let sexton = player_entity(harness);
        assert_eq!(health(world, sexton), his, "he got away");
        assert!(!state(harness).hits.contains_key(&id(harness, sexton)));
    }
}

fn id(harness: &UiHarness, who: Entity) -> u64 {
    harness.world().get::<Saved>(who).expect("saved").id().0
}

#[test]
fn a_skip_finishes_a_purge_that_burns() {
    // By the gate, once it has taken him.
    let mut half = half();
    let sexton = player_entity(&half.harness);
    let gate = half.harness.world().resource::<Town>().gate_return;
    teleport(
        half.harness.world_mut(),
        sexton,
        gate + Vec2::new(-20.0, 0.0),
    );
    let at = half.seen();
    let his = health(half.harness.world(), sexton);
    to_site(&mut half.harness);
    let road = time_at(&half.harness, 1, 8.0) - time_at(&half.harness, 1, 7.0);
    assert!(sim_clock(&half.harness).now() >= at + 2 * road);
    half.settled(at, his);
    let saved = save::capture(half.harness.world()).expect("the run saves");
    let was = half.harness.world().resource::<Annals>().clone();
    start_with(&mut half.harness, RunStart::from(saved));
    half.harness.step(2);
    assert_eq!(*half.harness.world().resource::<Annals>(), was);
    assert_eq!(state(&half.harness).burning, None);

    // By a deed begun from the slab's page.
    let mut half = self::half();
    let harness = &mut half.harness;
    let sexton = player_entity(harness);
    assert!(wear(harness, "two_lenses", &[], "head"));
    at_slab(harness);
    let at = half.seen();
    let harness = &mut half.harness;
    let his = health(harness.world(), sexton);
    open(harness);
    told(harness, "head");
    // The slip, its bench, the last of its slips and the deed, which asks for a
    // while of its own.
    for _ in 0..12 {
        if harness.world().has::<Operation>(sexton) {
            break;
        }
        tap(harness, "ui_accept");
        harness.step(3);
    }
    settle(harness);
    step_until(harness, 60, "the deed is done", |harness| {
        top(harness) == Some(GAMEPLAY) && !harness.world().has::<Operation>(sexton)
    });
    assert!(sim_clock(harness).now() >= at + 4 * road);
    half.settled(at, his);
}

#[test]
fn a_purge_saved_goes_on_and_one_with_nothing_to_burn_ends() {
    // Saved while it is called, and again while it burns: it comes, and goes on
    // with its account, its Censers where they were and a brand on each cell.
    let mut harness = darkened(2, 0.34);
    let people = townspeople(harness.world());
    mark(&mut harness, people[2].1, SQUARE);
    let near = id(&harness, people[2].1);
    let due = called(&mut harness);
    let again = |harness: &mut UiHarness| {
        let saved = save::capture(harness.world()).expect("the run saves");
        start_with(harness, RunStart::from(saved));
        lawless(harness);
    };
    again(&mut harness);
    assert_eq!(state(&harness).called.expect("called yet").due, due);
    let flags = harness.world().resource::<Flags>();
    assert!(flags.has(purge::CALLED));
    skip_to(&mut harness, 2, 6.95);
    step_until(&mut harness, 90, "the Censers", |harness| {
        burning(harness).is_some()
    });
    let cells = blight::cells(harness.world()).len();
    let hit = |harness: &UiHarness| state(harness).hits.get(&near).copied();
    step_until(&mut harness, 4000, "a neighbour in the fire", |harness| {
        hit(harness) == Some(1)
    });
    let was = state(&harness).clone();
    let stood: Vec<Option<Vec2>> = censers(&harness, TOWN)
        .into_iter()
        .map(|censer| centre_of(harness.world(), censer))
        .collect();
    let left = blight::cells(harness.world());
    again(&mut harness);
    let now = state(&harness).clone();
    assert_eq!(
        now.burning.as_ref().map(|it| it.event),
        was.burning.map(|it| it.event)
    );
    let own = censers(&harness, TOWN);
    assert_eq!(own.len(), 3);
    for (censer, stood) in own.into_iter().zip(stood) {
        let at = centre_of(harness.world(), censer);
        let far = at.zip(stood).map(|(at, stood)| at.distance(stood));
        assert!(
            far.is_some_and(|far| far < 40.0),
            "{at:?} and not {stood:?}"
        );
    }
    assert!(blight::cells(harness.world()).is_subset(&left));
    assert!(brands(&harness) >= blight::cells(harness.world()).len());
    out(&mut harness);
    let end = events(&harness).pop().expect("its end");
    assert_eq!(end.causes[0].amount, Some(cells as f64));
    let who = saved_as(&harness, near, "team.town").expect("alive");
    assert_eq!(was_taken(&harness, who, 3.0), 1.5, "no more than a day's");

    // Called for a district that has cleared by the morning: it is over as it
    // comes, says so, and leaves the way open for another.
    let mut harness = darkened(2, 0.34);
    called(&mut harness);
    skip_to(&mut harness, 2, 6.95);
    hold(&mut harness, 0.1);
    step_until(&mut harness, 90, "its end", |harness| {
        state(harness).called.is_none()
    });
    harness.step(1);
    assert!(burning(&harness).is_none() && censers(&harness, TOWN).is_empty());
    let all = events(&harness);
    let [call, end] = &all[..] else {
        panic!("a call and an end: {all:?}");
    };
    assert_eq!(end.detail, purge::IDLE);
    assert_eq!(end.causes.len(), 1);
    assert_eq!(end.causes[0].event, Some(call.id));
    let flags = harness.world().resource::<Flags>();
    assert!(!flags.has(purge::CALLED));
    called(&mut harness);

    // A new run begins with none.
    start(&mut harness);
    harness.step(2);
    assert_eq!(*state(&harness), Purge::default());
    let flags = harness.world().resource::<Flags>();
    assert!(!flags.has(purge::CALLED));
}

/// A run at the site of `day`, he at its entry, with nobody but what the day
/// has there.
fn outside(day: u32) -> UiHarness {
    let mut harness = darkened(day, 0.1);
    to_site(&mut harness);
    harness.step(2);
    harness
}

/// Stands him where one of the site's pair can see him, in the light of day.
fn beside(harness: &mut UiHarness) {
    let censer = censers(harness, YARD)[0];
    let at = centre_of(harness.world(), censer).expect("placed");
    let sexton = player_entity(harness);
    teleport(harness.world_mut(), sexton, at + Vec2::new(-80.0, 0.0));
}

/// The demons alive at the site.
fn demons(harness: &UiHarness) -> usize {
    let all = harness.world().query::<(Entity, &Tags, &Saved)>();
    let there = all.filter(|(_, tags, it)| tags.has("kind.demon") && it.area() == Some(YARD));
    let alive = there.filter(|&(demon, ..)| health(harness.world(), demon) > 0.0);
    alive.count()
}

#[test]
fn censers_outside_burn_its_demons_and_come_for_the_marked() {
    // By the day's draw: none on day 2, two on day 3, apart from what stands
    // there and no part of what the site lays.
    let harness = outside(2);
    let seed_of = |harness: &UiHarness| parish::data(harness.world()).expect("the parish").seed;
    let parish = seed_of(&harness);
    assert!(!purge::comes_out(parish, 2) && purge::comes_out(parish, 3));
    assert!(censers(&harness, YARD).is_empty());
    let mut harness = outside(3);
    let pair = censers(&harness, YARD);
    assert_eq!(pair.len(), 2);
    let seed = seed(&harness);
    let world = harness.world_mut();
    let made = world.generate_rooms(GENERATOR, seed, "again");
    made.expect("the site generates again");
    let again = room_of(&harness, "again_yard");
    assert_eq!(laid(room_of(&harness, YARD)), laid(again), "reproduces");

    // The pair burns the demons there, he out of their sight at the entry.
    let sexton = player_entity(&harness);
    let entry = centre_of(harness.world(), sexton).expect("placed");
    assert!(demons(&harness) > 0);
    let frames = step_until(&mut harness, 3000, "the demons' end", |harness| {
        demons(harness) == 0
    });
    println!("the site's demons burned in {frames} frames");
    assert!(centre_of(harness.world(), sexton).is_some_and(|at| at.distance(entry) < 2.0));
    assert!(state(&harness).hits.is_empty(), "he bears no marks");

    // With the marks he is theirs once they see him, and they come after him:
    // he steps aside as one sets out, and whoever lights the first fire stands
    // by him where he went.
    mend(&mut harness);
    let whole = health(harness.world(), sexton);
    set_value(&mut harness, sexton, "corruption", 0.585);
    beside(&mut harness);
    step_until(&mut harness, 300, "one of them after him", |harness| {
        let mut pair = pair.iter();
        pair.any(|&censer| reservation_of(harness.world(), censer).is_some())
    });
    let stood = centre_of(harness.world(), sexton).expect("placed");
    let (.., free) = site::ground(harness.world()).expect("live");
    let mut free = free.into_iter();
    let aside = free.find(|at| (90.0..140.0).contains(&at.distance(stood)));
    teleport(harness.world_mut(), sexton, aside.expect("room for it"));
    let lit = |harness: &UiHarness| {
        let mut lit = harness.world().query::<&Source>();
        let by = lit.find(|source| pair.contains(&source.entity()));
        by.and_then(|source| centre_of(harness.world(), source.entity()))
    };
    step_until(&mut harness, 600, "a fire", |harness| {
        lit(harness).is_some()
    });
    let by = lit(&harness).expect("lit");
    let him = centre_of(harness.world(), sexton).expect("placed");
    assert!(by.distance(him) < 32.0, "{by} for him at {him}");
    let lost = burns(&mut harness, &[sexton]);
    assert_eq!(was_taken(&harness, sexton, whole), 1.5);
    assert!((lost[0] - 0.15).abs() < 0.005, "{lost:?}");

    // Home and out again the same day: the same two, kept with the site.
    let ids = |harness: &UiHarness| {
        let pair = censers(harness, YARD).into_iter();
        pair.map(|censer| id(harness, censer)).collect::<Vec<_>>()
    };
    let kept = ids(&harness);
    home(&mut harness);
    assert!(censers(&harness, YARD).is_empty());
    keep(&mut harness);
    to_site(&mut harness);
    harness.step(2);
    assert_eq!(ids(&harness), kept);

    // The town's purge comes and ends with him there: its own three go, and
    // the pair stays. What that fire takes meanwhile is none of the purge's:
    // one of the lost, among the demons, and him.
    let mut harness = darkened(2, 0.34);
    skip_to(&mut harness, 2, 12.0);
    assert_eq!(called(&mut harness), time_at(&harness, 3, 7.0));
    let who = Townsperson {
        given: "Ada".to_owned(),
        family: "Lost".to_owned(),
        traits: Vec::new(),
        post: None,
    };
    let stages = harness.world_mut().resource_mut::<Stages>();
    stages.lost.push(Lost {
        id: 9001,
        who,
        met: None,
    });
    skip_to(&mut harness, 3, 4.9);
    keep(&mut harness);
    hold(&mut harness, 0.34);
    // The law saw his marks before he left, which the pair did not.
    let sexton = player_entity(&harness);
    set_value(&mut harness, sexton, "corruption", 0.55);
    let law = wardens(&harness)[0];
    let at = centre_of(harness.world(), sexton).expect("placed");
    teleport(harness.world_mut(), law, at + Vec2::new(60.0, 0.0));
    step_until(&mut harness, 90, "his marks seen", |harness| {
        tagged(harness, sexton, purge::DUE)
    });
    teleport(harness.world_mut(), law, LAW);
    to_site(&mut harness);
    step_until(&mut harness, 200, "the town's purge", |harness| {
        burning(harness).is_some()
    });
    let pair = censers(&harness, YARD);
    assert_eq!((pair.len(), censers(&harness, TOWN).len()), (2, 3));
    step_until(&mut harness, 3000, "the demons' end", |harness| {
        demons(harness) == 0
    });
    harness.step(300);
    assert!(tagged(&harness, sexton, stages::MARKS));
    assert!(!tagged(&harness, sexton, purge::DUE));
    assert!(!state(&harness).hits.contains_key(&id(&harness, sexton)));
    let annals = harness.world().resource::<Annals>();
    let death = annals.of(Kind::Death).last().expect("a death");
    assert_eq!(death.subject.name, "Ada Lost");
    let cause = &death.causes[0];
    assert_eq!(
        (cause.word.as_str(), cause.event),
        ("the Censers' fire", None)
    );
    mend(&mut harness);
    set_value(&mut harness, sexton, "corruption", 0.585);
    beside(&mut harness);
    burns(&mut harness, &[sexton]);
    assert!(burning(&harness).is_some(), "the town's burns yet");
    out(&mut harness);
    let end = events(&harness).pop().expect("its end");
    let words = end.causes.iter().map(|cause| cause.word.as_str());
    let words: Vec<&str> = words.collect();
    assert_eq!(words, ["patches of blight", "the law's call"]);
    step_until(&mut harness, 1500, "their way out", |harness| {
        censers(harness, TOWN).is_empty()
    });
    assert_eq!(censers(&harness, YARD), pair);
    for censer in pair {
        let world = harness.world();
        assert!(world.has::<Mind>(censer), "at it yet");
    }
}
