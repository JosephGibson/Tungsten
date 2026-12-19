//! The annals (SX38): each bad event is recorded once, with who it is
//! about and why, and an event with no cause is refused.

use example_04_sexton::features::annals::{self, Annals, Cause, Draft, Event, Kind, Subject};
use example_04_sexton::features::parish;
use example_04_sexton::features::people::{Townsperson, people};
use tungsten::core::save::Value;
use tungsten::core::{Entity, Transform};
use tungsten::kit::sim::{Priority, set_priority};
use tungsten::kit::{Health, Mind, Navigator, Tags, TopDownMover};
use tungsten::testing::UiHarness;

use super::{
    harness, keep, player_entity, probe, set_value, sim_clock, skip_to, start, tick_to, time_at,
    to_site,
};

/// The run's events of `kind`, oldest first.
fn events(harness: &UiHarness, kind: Kind) -> Vec<Event> {
    let annals = harness.world().resource::<Annals>();
    annals.of(kind).cloned().collect()
}

/// A cause's word and amount.
fn worded(cause: &Cause) -> (&str, Option<f64>) {
    (cause.word.as_str(), cause.amount)
}

#[test]
fn each_bad_event_is_recorded_once_with_its_causes() {
    // The engine left to burn out by night, two stokers' posts taken and
    // the rest kept from the work, so it stays silent.
    let mut harness = harness();
    start(&mut harness);
    harness.step(2);
    let stokers: Vec<Entity> = people(harness.world())
        .into_iter()
        .map(|(_, person)| person)
        .filter(|&person| {
            let rolled = harness.world().get::<Townsperson>(person);
            rolled.is_some_and(|rolled| rolled.post.as_deref() == Some("stoker"))
        })
        .collect();
    assert_eq!(stokers.len(), 5);
    for (i, &stoker) in stokers.iter().enumerate() {
        let world = harness.world_mut();
        if i < 2 {
            world.get_mut::<Townsperson>(stoker).expect("rolled").post = None;
        }
        assert!(set_priority(world, stoker, "stoker", Priority::Never));
    }
    // Its tallow is enough to sing until an hour before midnight.
    let engine = parish::engine(harness.world()).expect("the town's engine");
    set_value(&mut harness, engine, "tallow", 8.5);
    harness.step(2);
    assert!(events(&harness, Kind::Engine).is_empty());
    skip_to(&mut harness, 1, 23.5);
    keep(&mut harness);
    harness.step(2);
    assert!(parish::silent(harness.world()));
    let silent = events(&harness, Kind::Engine);
    assert_eq!(silent.len(), 1, "{silent:?}");
    assert_eq!(silent[0].subject.name, "the engine");
    assert_eq!(
        (silent[0].detail.as_str(), silent[0].public),
        ("tallow.0", true)
    );
    let (from, to) = (time_at(&harness, 1, 22.5), time_at(&harness, 1, 23.5));
    assert!(from < silent[0].at && silent[0].at < to, "{}", silent[0].at);
    let causes: Vec<_> = silent[0].causes.iter().map(worded).collect();
    assert_eq!(
        causes,
        [
            ("its tallow burned out", None),
            ("stokers short", Some(2.0))
        ]
    );
    // The lamps go dark with it, by night, and cite it.
    let dark = events(&harness, Kind::Lamps);
    assert_eq!(dark.len(), 1, "{dark:?}");
    assert_eq!(dark[0].subject.name, "the lamps");
    assert_eq!(dark[0].at, silent[0].at);
    assert_eq!(dark[0].causes.len(), 1);
    assert_eq!(dark[0].causes[0].event, Some(silent[0].id));
    assert_eq!(dark[0].causes[0].word, "the engine fell silent");
    // A second night of the same silence: the lamps once more, from its
    // dusk, and no second `engine`.
    harness.step(20);
    assert_eq!(events(&harness, Kind::Lamps).len(), 1, "once a night");
    skip_to(&mut harness, 2, 22.0);
    keep(&mut harness);
    harness.step(2);
    assert!(parish::silent(harness.world()));
    assert_eq!(events(&harness, Kind::Engine).len(), 1);
    let dark = events(&harness, Kind::Lamps);
    assert_eq!(dark.len(), 2, "{dark:?}");
    assert_eq!(dark[1].at, time_at(&harness, 2, 19.0));
    assert_eq!(dark[1].causes[0].event, Some(silent[0].id));

    // His supply spent to nothing on the road.
    let mut harness = self::harness();
    start(&mut harness);
    harness.step(2);
    let sexton = player_entity(&harness);
    set_value(&mut harness, sexton, "supply", 2.0);
    harness.step(2);
    assert!(events(&harness, Kind::Fuel).is_empty());
    to_site(&mut harness);
    harness.step(3);
    let out = events(&harness, Kind::Fuel);
    assert_eq!(out.len(), 1, "{out:?}");
    assert_eq!(out[0].subject.name, "the Sexton");
    assert_eq!(out[0].detail, "supply.0");
    assert_eq!(worded(&out[0].causes[0]), ("the road", Some(-2.0)));

    // A townsperson starved to death: their food taken, their mind and
    // their legs with it, so they seek no meal and stand, and the hours.
    let mut harness = self::harness();
    start(&mut harness);
    harness.step(2);
    let (id, person) = people(harness.world())[0];
    let name = harness.world().get::<Townsperson>(person).expect("rolled");
    let name = name.name();
    harness.world_mut().remove_component::<Mind>(person);
    harness.world_mut().remove_component::<Navigator>(person);
    harness.world_mut().remove_component::<TopDownMover>(person);
    harness.step(2);
    let stood = harness.world().get::<Transform>(person).expect("placed");
    let stood = stood.position;
    set_value(&mut harness, person, "food", 0.0);
    let hour = time_at(&harness, 1, 8.0) - time_at(&harness, 1, 7.0);
    for _ in 0..10 {
        if !events(&harness, Kind::Death).is_empty() {
            break;
        }
        keep(&mut harness);
        let on = sim_clock(&harness).now() + 3 * hour;
        tick_to(&mut harness, on);
    }
    let dead = events(&harness, Kind::Death);
    assert_eq!(dead.len(), 1, "{dead:?}");
    let subject = Subject { name, id: Some(id) };
    assert_eq!(dead[0].subject, subject);
    let causes: Vec<_> = dead[0].causes.iter().map(worded).collect();
    assert_eq!(causes, [("hunger", None)]);
    harness.step(40);
    {
        let world = harness.world();
        let gone = world.get::<Health>(person).is_none_or(Health::is_dead);
        assert!(gone, "they are dead");
        let lies = world
            .query::<(&Tags, &Transform)>()
            .any(|(tags, at)| tags.has("remains") && at.position.distance(stood) < 1.0);
        assert!(lies, "a `remains` where they stood");
    }
    assert_eq!(events(&harness, Kind::Death).len(), 1, "once");
    let counted = probe(&harness, "annals", Value::Null);
    assert_eq!(counted["by_kind"]["death"], Value::from(1_u64));
    assert_eq!(counted["reached"], Value::from(0_u64));

    // Every event has its causes, and one with none is refused.
    let annals = harness.world().resource::<Annals>().clone();
    assert!(annals.events.iter().all(|event| !event.causes.is_empty()));
    let none = Draft {
        at: sim_clock(&harness).now(),
        kind: Kind::Death,
        subject,
        detail: "death".to_owned(),
        causes: Vec::new(),
        public: true,
        act: None,
    };
    assert_eq!(annals::record(harness.world_mut(), none), None);
    assert_eq!(*harness.world().resource::<Annals>(), annals);
}
