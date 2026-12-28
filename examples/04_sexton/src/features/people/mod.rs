//! The town's people (SX15, SX17): each a `team.town` person of the
//! town's room, a `sim`, `stats` and `mind` holder on the town's schedule,
//! given a [`Townsperson`] by [`roll`] once the run's clock has started: a
//! name and one or two traits drawn by its save ID from the parish's
//! lists, so a run's people are the same people every time, and a post
//! dealt from a deck of the parish's counts, so the counts hold. A post
//! is a priority: Normal on its own job's adverts, Never on the others'. Their
//! faction in the kit's relations is the parish's for the two, as rolled.
//! [`vacancies`] reads the posts with fewer holders than their count, and
//! [`even`] moves one a dawn from the fullest to the emptiest.

pub mod components;

use std::collections::BTreeMap;

use tungsten::Plugin;
use tungsten::core::save::{Saved, Value};
use tungsten::core::{DataRef, Entity, Schedule, Stage, World, system};
use tungsten::kit::sim::{Priority, SimClock, set_priority};
use tungsten::kit::{EffectRequest, Relations, Tags, keyed_draw};

pub use components::Townsperson;

use crate::features::parish::{self, Faction, Parish};

/// The tag every townsperson's prefab carries.
pub const TEAM: &str = "team.town";

/// The name a save holds [`Townsperson`] under.
pub const SAVED: &str = "townsperson";

/// The script probe that reads the roster.
pub const PROBE: &str = "people";

/// [`roll`]'s name in the schedule.
pub const ROLL: &str = "people_roll";

/// The deck's key among the parish seed's draws; a person's are keyed by
/// their save ID, which an authored one's high bit keeps clear of it.
const DECK: u64 = 0x6465_636b;

/// Registers [`Townsperson`] as a saved component and adds [`roll`] to the
/// frame's update and the [`PROBE`] probe.
pub struct PeoplePlugin;

impl Plugin for PeoplePlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        world.register_saved::<Townsperson>(SAVED);
        schedule.add(Stage::Update, system(ROLL, roll));
        world.add_script_probe(
            PROBE,
            "The town's people: `{count, rolled, vacancies}`, the living, those with a name and a post, and each post short of its count with how many it lacks.",
            probe,
        );
    }
}

/// The living townspeople, in save order: each one's save ID and entity.
#[must_use]
pub fn people(world: &World) -> Vec<(u64, Entity)> {
    let mut people: Vec<(u64, Entity)> = world
        .query::<(Entity, &Tags, &Saved)>()
        .filter(|(_, tags, _)| tags.has(TEAM))
        .map(|(person, _, saved)| (saved.id().0, person))
        .collect();
    people.sort_unstable_by_key(|&(id, _)| id);
    people
}

/// The parish's faction `person` is of: the first that takes one of their
/// traits or their post, or everyone.
#[must_use]
pub fn faction<'a>(parish: &'a Parish, person: &Townsperson) -> Option<&'a Faction> {
    parish.factions.iter().find(|faction| {
        let all = faction.traits.is_empty() && faction.posts.is_empty();
        let held = person.traits.iter().any(|it| faction.traits.contains(it));
        let post = person.post.as_ref();
        all || held || post.is_some_and(|post| faction.posts.contains(post))
    })
}

/// The parish's factions with the living of each, none that has no one left.
#[must_use]
pub fn factions(world: &World) -> Vec<(&Faction, Vec<Entity>)> {
    let Some(parish) = parish::data(world) else {
        return Vec::new();
    };
    let people = people(world);
    let of = |person: Entity| {
        let who = world.get::<Townsperson>(person)?;
        faction(parish, who).map(|faction| &faction.name)
    };
    let each = parish.factions.iter().map(|faction| {
        let own = people.iter().map(|&(_, person)| person);
        let own = own.filter(|&person| of(person) == Some(&faction.name));
        (faction, own.collect())
    });
    each.filter(|(_, own): &(_, Vec<Entity>)| !own.is_empty())
        .collect()
}

/// How many living townspeople hold each post.
fn holders(world: &World) -> BTreeMap<String, u32> {
    let mut held = BTreeMap::new();
    for (_, person) in people(world) {
        let post = world
            .get::<Townsperson>(person)
            .and_then(|person| person.post.clone());
        if let Some(post) = post {
            *held.entry(post).or_insert(0) += 1;
        }
    }
    held
}

/// Each post with fewer living holders than the parish's count, and how
/// many it lacks, by the post's name.
#[must_use]
pub fn vacancies(world: &World) -> Vec<(String, u32)> {
    let Some(parish) = parish::data(world) else {
        return Vec::new();
    };
    let held = holders(world);
    parish
        .posts
        .iter()
        .filter_map(|(post, &count)| {
            let lacking = count.saturating_sub(held.get(post).copied().unwrap_or(0));
            (lacking > 0).then(|| (post.clone(), lacking))
        })
        .collect()
}

/// Fills the emptiest post from the fullest, at a dawn's reckoning: when a
/// post holds under half the share of its count that the fullest does, the
/// first of the fullest's living holders, in save order, takes it, unless
/// they are the last there. The one who moved. Their faction in the kit's
/// relations stays as rolled: a new one would forget all they think and saw.
pub fn even(world: &mut World) -> Option<Entity> {
    let parish = parish::data(world)?;
    let held = holders(world);
    let share = |post: &str| {
        let holds = held.get(post).copied().unwrap_or(0);
        f64::from(holds) / f64::from(parish.posts.get(post).copied().unwrap_or(1).max(1))
    };
    let posts = parish.posts.iter().filter(|&(_, &count)| count > 0);
    let posts: Vec<&str> = posts.map(|(post, _)| post.as_str()).collect();
    let by_share = |a: &&&str, b: &&&str| share(a).total_cmp(&share(b));
    let least = (*posts.iter().min_by(by_share)?).to_owned();
    let most = (*posts.iter().max_by(by_share)?).to_owned();
    let alone = held.get(&most).is_none_or(|&holds| holds < 2);
    if alone || share(&least) * 2.0 >= share(&most) {
        return None;
    }
    let holds = |&(_, person): &(u64, Entity)| {
        let who = world.get::<Townsperson>(person);
        who.is_some_and(|who| who.post.as_deref() == Some(&most))
    };
    let (_, moved) = people(world).into_iter().find(holds)?;
    if !set_priority(world, moved, &least, Priority::Normal) {
        return None;
    }
    set_priority(world, moved, &most, Priority::Never);
    world.get_mut::<Townsperson>(moved)?.post = Some(least);
    Some(moved)
}

/// The posts no living person holds yet, each as often as the parish
/// counts it less its holders, shuffled by the parish's seed.
fn deck(world: &World, parish: &Parish) -> Vec<String> {
    let held = holders(world);
    let mut deck: Vec<String> = parish
        .posts
        .iter()
        .flat_map(|(post, &count)| {
            let free = count.saturating_sub(held.get(post).copied().unwrap_or(0));
            std::iter::repeat_n(post.clone(), free as usize)
        })
        .collect();
    for i in (1..deck.len()).rev() {
        let j = keyed_draw(parish.seed, DECK, i as u64) % (i as u64 + 1);
        deck.swap(i, j as usize);
    }
    deck
}

/// The name and traits of the person saved as `id`: draws keyed by the
/// parish's seed and the ID alone, a name some `taken` one holds drawn
/// again, at most eight times.
fn drawn(parish: &Parish, id: u64, taken: &[String]) -> (String, String, Vec<String>) {
    let pick = |list: &[String], n: u64| {
        let at = keyed_draw(parish.seed, id, n) % list.len().max(1) as u64;
        list.get(at as usize).cloned().unwrap_or_default()
    };
    let names = &parish.names;
    let mut name = (pick(&names.given, 0), pick(&names.family, 1));
    for again in 1..=8 {
        if !taken.contains(&format!("{} {}", name.0, name.1)) {
            break;
        }
        name = (
            pick(&names.given, again * 16),
            pick(&names.family, again * 16 + 1),
        );
    }
    // `min` to `max` traits, each from the pool less those drawn and those
    // an exclusive group bars beside them.
    let traits = &parish.traits;
    let span = u64::from(traits.max.saturating_sub(traits.min)) + 1;
    let count = u64::from(traits.min) + keyed_draw(parish.seed, id, 2) % span;
    let mut pool = traits.pool.clone();
    let mut held = Vec::new();
    for n in 0..count {
        if pool.is_empty() {
            break;
        }
        let at = keyed_draw(parish.seed, id, 3 + n) % pool.len() as u64;
        let taken = pool.remove(at as usize);
        let groups = traits
            .exclusive
            .iter()
            .filter(|group| group.contains(&taken));
        let barred: Vec<&String> = groups.flatten().collect();
        pool.retain(|other| !barred.contains(&other));
        held.push(taken);
    }
    (name.0, name.1, held)
}

/// `people_roll`, each frame: gives each townsperson without a
/// [`Townsperson`] theirs, in save order. Nothing before the run's
/// clock's first step: a trait's effect settles its holder, which an
/// unstarted clock would age by the hours to the calendar's start. A
/// continue restores the component, the effects and the priorities, so
/// only a person a save left unrolled rolls then.
pub fn roll(world: &mut World) {
    if !world
        .get_resource::<SimClock>()
        .is_some_and(SimClock::started)
    {
        return;
    }
    let unrolled: Vec<(u64, Entity)> = people(world)
        .into_iter()
        .filter(|&(_, person)| !world.has::<Townsperson>(person))
        .collect();
    if unrolled.is_empty() {
        return;
    }
    let Some(parish) = parish::data(world).cloned() else {
        return;
    };
    let mut taken: Vec<String> = world
        .query::<&Townsperson>()
        .map(Townsperson::name)
        .collect();
    let deck = deck(world, &parish);
    for (dealt, (id, person)) in unrolled.into_iter().enumerate() {
        let (given, family, traits) = drawn(&parish, id, &taken);
        let mut post = deck.get(dealt).cloned();
        for held in &traits {
            EffectRequest::new(person, DataRef::by_id(held.as_str())).apply(world);
        }
        for job in parish.posts.keys() {
            let own = post.as_ref() == Some(job);
            let priority = if own {
                Priority::Normal
            } else {
                Priority::Never
            };
            // A job the kit takes no priority for is no one's post.
            if !set_priority(world, person, job, priority) {
                log::warn!("the post `{job}` takes no priority on {person:?}");
                if own {
                    post = None;
                }
            }
        }
        let rolled = Townsperson {
            given,
            family,
            traits,
            post,
        };
        taken.push(rolled.name());
        let faction = faction(&parish, &rolled).map(|faction| faction.name.clone());
        world.insert(person, rolled);
        if let Some(faction) = faction {
            join(world, person, faction);
        }
    }
}

/// Has `person` be of `faction` in the kit's relations, which then remember as
/// much as they did. What they remembered goes: nobody has an opinion yet.
fn join(world: &mut World, person: Entity, faction: String) {
    let Some(held) = world.get::<Relations>(person) else {
        return;
    };
    let joined = Relations::new(faction).with_most(held.most());
    let mut joined = joined.with_acts(held.acts());
    if let Some(hours) = held.keep() {
        joined = joined.with_keep(hours);
    }
    world.insert(person, joined);
}

/// The [`PROBE`] probe's value: `{count, rolled, vacancies}`.
///
/// # Errors
///
/// None; a World with no run reads zeros.
pub fn probe(world: &World, _: &Value) -> Result<Value, String> {
    let people = people(world);
    let rolled = people
        .iter()
        .filter(|&&(_, person)| world.has::<Townsperson>(person))
        .count();
    let vacancies: Value = vacancies(world)
        .into_iter()
        .map(|(post, lacking)| (post, Value::from(lacking)))
        .collect();
    Ok([
        ("count", Value::from(people.len())),
        ("rolled", Value::from(rolled)),
        ("vacancies", vacancies),
    ]
    .into_iter()
    .collect())
}
