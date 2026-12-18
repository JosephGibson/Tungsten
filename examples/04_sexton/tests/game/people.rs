//! The town's people: the roster's roll, the same people every run and
//! through a save, the posts' counts and their vacancies, and a day,
//! ticked whole, in which every person's needs are met and the engine
//! never stops, while the Sexton, who eats and sleeps nothing, goes hungry.

use std::collections::BTreeMap;

use example_04_sexton::features::parish;
use example_04_sexton::features::people::{self, Townsperson};
use example_04_sexton::save;
use example_04_sexton::shell::{RunStart, start_run};
use tungsten::core::Entity;
use tungsten::kit::sim::{Priority, SimClock, SimState};
use tungsten::kit::{Effects, Modifier, Stats, Tags, reservation_of};
use tungsten::testing::UiHarness;

use super::{harness, player_entity, settle, sim_clock, start, start_with, step_until, time_at};

/// `holder`'s simulated `stat` now.
fn value(harness: &UiHarness, holder: Entity, stat: &str) -> f64 {
    let now = sim_clock(harness).now();
    harness
        .world()
        .get::<SimState>(holder)
        .and_then(|state| state.value(stat, now))
        .unwrap_or_else(|| panic!("{holder:?} simulates `{stat}`"))
}

/// Whether `holder` carries `tag`.
fn tagged(harness: &UiHarness, holder: Entity, tag: &str) -> bool {
    harness
        .world()
        .get::<Tags>(holder)
        .is_some_and(|tags| tags.has(tag))
}

/// The roster by save ID.
fn roster(harness: &UiHarness) -> BTreeMap<u64, Townsperson> {
    let world = harness.world();
    people::people(world)
        .into_iter()
        .filter_map(|(id, person)| Some((id, world.get::<Townsperson>(person)?.clone())))
        .collect()
}

/// The factor `person`'s priority for `job` multiplies their weight by.
fn priority(harness: &UiHarness, person: Entity, job: &str) -> Option<f32> {
    let stats = harness.world().get::<Stats>(person)?;
    let source = format!("priority.{job}");
    stats
        .lines()
        .find(|&(stat, from, _)| stat == "weight" && from == source)
        .and_then(|(.., line)| match line.modifier() {
            Modifier::Mul(factor) => Some(factor),
            _ => None,
        })
}

#[test]
fn fifteen_people_have_a_name_traits_and_a_post() {
    let mut harness = harness();
    // The run's first frame, its clock started: the roll is made and no one
    // has aged by the hours from world time 0 to the first dawn (A22).
    start_run(harness.world_mut(), RunStart::default(), None);
    step_until(&mut harness, 200, "the roll", |harness| {
        !roster(harness).is_empty()
    });
    let mut holders: Vec<Entity> = people::people(harness.world())
        .into_iter()
        .map(|(_, person)| person)
        .collect();
    holders.push(player_entity(&harness));
    assert_eq!(holders.len(), 16);
    for holder in holders {
        let (food, rest) = (
            value(&harness, holder, "food"),
            value(&harness, holder, "rest"),
        );
        assert!((food - 0.8).abs() < 0.001, "{holder:?}'s food: {food}");
        assert!((rest - 0.9).abs() < 0.001, "{holder:?}'s rest: {rest}");
    }
    settle(&mut harness);
    let parish = parish::data(harness.world()).expect("the parish").clone();
    let first = roster(&harness);
    assert_eq!(first.len(), 15, "every person rolled");
    let mut posts: BTreeMap<String, u32> = BTreeMap::new();
    let mut names = Vec::new();
    for (id, person) in people::people(harness.world()) {
        let rolled = &first[&id];
        assert!(parish.names.given.contains(&rolled.given), "{rolled:?}");
        assert!(parish.names.family.contains(&rolled.family), "{rolled:?}");
        names.push(rolled.name());
        assert!((1..=2).contains(&rolled.traits.len()), "{rolled:?}");
        let effects = harness.world().get::<Effects>(person).expect("effects");
        for held in &rolled.traits {
            assert!(parish.traits.pool.contains(held), "{held} is of the pool");
            assert_eq!(effects.stacks(held), 1, "{held} as an effect, once");
        }
        assert_eq!(effects.instances().count(), rolled.traits.len());
        for group in &parish.traits.exclusive {
            let of_group = rolled.traits.iter().filter(|held| group.contains(held));
            assert!(of_group.count() <= 1, "{rolled:?} holds two of {group:?}");
        }
        let post = rolled.post.clone().expect("a post each");
        for job in parish.posts.keys() {
            let expected = if *job == post {
                Priority::Normal
            } else {
                Priority::Never
            };
            assert_eq!(
                priority(&harness, person, job),
                Some(expected.factor()),
                "{}'s priority for {job}",
                rolled.name()
            );
        }
        *posts.entry(post).or_insert(0) += 1;
    }
    assert_eq!(posts, parish.posts, "the posts' counts hold");
    assert_eq!(posts.values().copied().collect::<Vec<_>>(), [6, 4, 5]);
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 15, "no two share a name");
    assert_eq!(people::vacancies(harness.world()), []);

    // A Retry rolls the same people by save ID.
    start_with(&mut harness, RunStart::default());
    assert_eq!(roster(&harness), first);

    // A save and a continue keep them, each trait's effect once.
    let saved = save::capture(harness.world()).expect("the run saves");
    start_with(&mut harness, RunStart::from(saved));
    assert_eq!(roster(&harness), first);
    for (id, person) in people::people(harness.world()) {
        let effects = harness.world().get::<Effects>(person).expect("effects");
        assert_eq!(effects.instances().count(), first[&id].traits.len());
        let post = first[&id].post.as_deref().expect("a post");
        assert_eq!(
            priority(&harness, person, post),
            Some(Priority::Normal.factor())
        );
    }

    // A stoker gone leaves the post one short.
    let stoker = people::people(harness.world())
        .into_iter()
        .find(|(id, _)| first[id].post.as_deref() == Some("stoker"))
        .map(|(_, person)| person)
        .expect("a stoker");
    harness.world_mut().despawn(stoker);
    assert_eq!(
        people::vacancies(harness.world()),
        [("stoker".to_owned(), 1)]
    );
}

#[test]
fn a_day_passes_with_every_persons_needs_met() {
    let mut harness = harness();
    start(&mut harness);
    let town: Vec<Entity> = people::people(harness.world())
        .into_iter()
        .map(|(_, person)| person)
        .collect();
    assert_eq!(town.len(), 15);
    let sexton = player_entity(&harness);
    let engine = parish::engine(harness.world()).expect("the town's engine");
    let until = time_at(&harness, 2, 6.0);
    let mut slept = vec![false; town.len()];
    let mut ate = vec![false; town.len()];
    SimClock::set_speed(harness.world_mut(), 10.0);
    let mut frames = 0;
    while sim_clock(&harness).now() < until {
        harness.step(1);
        frames += 1;
        assert!(frames < 4_000, "the day never ended");
        assert!(
            !tagged(&harness, engine, parish::SILENT),
            "the engine stops at {:?}",
            sim_clock(&harness).calendar()
        );
        for (i, &person) in town.iter().enumerate() {
            for need in ["need.starving", "need.spent"] {
                assert!(
                    !tagged(&harness, person, need),
                    "person {} holds {need} at {:?}",
                    i + 1,
                    sim_clock(&harness).calendar()
                );
            }
            if let Some(place) = reservation_of(harness.world(), person) {
                slept[i] |= place.advert() == "sleep";
                ate[i] |= place.advert() == "eat";
            }
        }
    }
    SimClock::set_speed(harness.world_mut(), 1.0);
    for (i, &person) in town.iter().enumerate() {
        assert!(slept[i], "person {} held a cot's sleep", i + 1);
        assert!(ate[i], "person {} held a board's eat", i + 1);
        let (food, rest) = (
            value(&harness, person, "food"),
            value(&harness, person, "rest"),
        );
        assert!(food > 0.3, "person {}'s food at dawn: {food}", i + 1);
        assert!(rest > 0.25, "person {}'s rest at dawn: {rest}", i + 1);
    }
    // The control: he ate and slept nothing.
    assert!(value(&harness, sexton, "food") < 0.3);
    assert!(tagged(&harness, sexton, "need.hungry"));
}
