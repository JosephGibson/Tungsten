//! The slab (SX8, SX26): the chapel's table, where a body laid within
//! [`REACH`] waits, and where he renders it, mends a graft, puts one on or
//! takes one off. A [`Deed`] has its [`Price`] and what stands against it
//! ([`may`]); [`begin`] pays it and leaves an [`Operation`] on him, and at the
//! next free frame [`operate`] skips its hours with him on the slab's advert,
//! ending in the deed. What wakes him leaves the rest of the hours to be done.

use tungsten::core::save::Saved;
use tungsten::core::{Entity, EventCursor, EventQueue, Position, Transform, Vec2, World};
use tungsten::kit::sim::{Body, SimClock, add_delta, explain_rate};
use tungsten::kit::{
    Counters, Effects, Interacted, Inventory, Item, ItemPlace, Modifier, Tags, add_opinion, built,
    carried_by, end_effect_serial, give_item, move_item, release_place, take, use_advert,
};

use super::{
    DAY, Deed, Operation, SLOTS, SUPPLY, gone, hour_ms, keep, left, left_at, machine, reserve,
    wind, worn,
};
use crate::features::harm::Starving;
use crate::features::notebook::dated;
use crate::features::people::Townsperson;
use crate::features::trip::room;
use crate::features::{annals, dead, law, parish, people, sexton, spiral};
use crate::game::GAMEPLAY;
use crate::shell;

/// The slab's tag, its advert and the counter that lets him lie down on it.
pub const SLAB: &str = "slab";
pub const OPERATE: &str = "operate";
pub const JOB: &str = "job";
/// How near the slab a body waits at it, in pixels, and how near he is at
/// it: so near that he is with any that waits in his reach.
pub const REACH: f32 = 48.0;
pub const BY: f32 = 96.0;

/// The words of the annals for what the slab takes and gives.
pub const MENDED: &str = "mending";
pub const SCRAPPED: &str = "scrap";
/// The share of its use from which a graft has nothing to mend.
const WHOLE: f64 = 0.99;

/// What a deed takes.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Price {
    pub hours: f64,
    pub supply: f64,
}

/// Why a deed is not to be done now, as the parish's words name it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// He is not at the slab.
    Away,
    /// Another operation is not done.
    Open,
    /// Too little supply.
    Supply,
    /// No room on the bench.
    Full,
    /// Nothing worn off it to mend.
    Whole,
    /// Nothing to do it with, or to it.
    Nothing,
    /// He starves. Hunger has woken him once and would not again, so the
    /// hours could kill him where he lies.
    Starving,
}

/// The town's slab, while he is in town.
#[must_use]
pub fn slab(world: &World) -> Option<Entity> {
    if room(world).is_some() {
        return None;
    }
    let mut tagged = world.query::<(Entity, &Tags)>();
    tagged
        .find(|(_, tags)| tags.has(SLAB))
        .map(|(slab, _)| slab)
}

/// Where `entity` stands: its body's point, or a bodiless thing's own, as
/// the slab's.
fn point(world: &World, entity: Entity) -> Option<Vec2> {
    let body = world.get::<Position>(entity).map(|at| at.0);
    body.or_else(|| world.get::<Transform>(entity).map(|at| at.position))
}

/// How far `entity` is from the slab.
fn off(world: &World, entity: Entity) -> Option<f32> {
    let slab = point(world, slab(world)?)?;
    Some(slab.distance(point(world, entity)?))
}

/// Whether `entity`, a body, lies within [`REACH`] of the slab.
#[must_use]
pub fn near(world: &World, entity: Entity) -> bool {
    off(world, entity).is_some_and(|off| off <= REACH)
}

/// Whether he stands at the slab.
#[must_use]
pub fn at(world: &World) -> bool {
    let off = sexton::entity(world).and_then(|sexton| off(world, sexton));
    off.is_some_and(|off| off <= BY)
}

/// Whether his press on `on` opens the slab: on itself, or on a body that
/// waits at it.
#[must_use]
pub fn opens(world: &World, on: Entity) -> bool {
    Some(on) == slab(world) || dead::is_remains(world, on) && near(world, on)
}

/// The bodies that wait at the slab, in the order of their save IDs.
#[must_use]
pub fn waiting(world: &World) -> Vec<(u64, Entity)> {
    let held = sexton::entity(world).and_then(|sexton| carried_by(world, sexton));
    let mut bodies: Vec<(u64, Entity)> = world
        .query::<(Entity, &Tags, &Saved)>()
        .filter(|(body, tags, _)| tags.has(dead::REMAINS) && Some(*body) != held)
        .map(|(body, _, saved)| (saved.id().0, body))
        .filter(|&(_, body)| near(world, body))
        .collect();
    bodies.sort_unstable_by_key(|&(id, _)| id);
    bodies
}

/// The bag's cell and the graft of `uid` on the bench.
fn bench(world: &World, sexton: Entity, uid: u32) -> Option<(usize, Item)> {
    let bag = world.get::<Inventory>(sexton)?;
    let of = |(cell, item): (usize, Option<&Item>)| Some((cell, item?.clone()));
    let mut cells = bag.cells().enumerate().filter_map(of);
    cells.find(|(_, item)| item.uid() == uid)
}

/// What `deed` takes: a swap's hours on a graft, more on flesh.
#[must_use]
pub fn price(world: &World, deed: &Deed) -> Price {
    let (Some(parish), Some(sexton)) = (parish::data(world), sexton::entity(world)) else {
        return Price::default();
    };
    let rule = &parish.grafts;
    match deed {
        Deed::Wear { slot, .. } => {
            let bag = world.get::<Inventory>(sexton);
            let worn = bag.is_some_and(|bag| bag.worn(slot).is_some());
            Price {
                hours: if worn { rule.swap } else { rule.flesh },
                supply: 0.0,
            }
        }
        Deed::TakeOff { .. } => Price {
            hours: rule.off,
            supply: 0.0,
        },
        Deed::Mend { .. } => Price {
            hours: rule.mend.hours,
            supply: rule.mend.supply,
        },
        Deed::Render { .. } => Price {
            hours: parish.render.hours,
            supply: 0.0,
        },
    }
}

/// What the engine burns of its tallow while he lies here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Burn {
    /// All that it burns, and what it holds.
    pub burns: f64,
    pub holds: f64,
    /// The world time by which what it holds is gone, where that is before he
    /// rises.
    pub out: Option<u64>,
}

/// What the town's engine burns in the `hours` that `deed` takes from now, or
/// has left, as it burns now and with none to feed it meanwhile. `None` with
/// no engine.
#[must_use]
pub fn burn(world: &World, deed: &Deed) -> Option<Burn> {
    let left = open(world).filter(|open| open.deed == *deed);
    let hours = left.map_or_else(|| price(world, deed).hours, |open| open.left);
    let record = explain_rate(world, parish::engine(world)?, dead::TALLOW)?;
    let rate = record.inputs.iter().find(|input| input.role == "rate")?;
    // Who feeds it now adds to its rate, until they leave.
    let fed = rate.lines.iter().filter_map(|line| match line.modifier {
        Modifier::Add(by) if by > 0.0 => Some(f64::from(by)),
        _ => None,
    });
    let hourly = fed.sum::<f64>() - rate.value;
    if hourly <= 0.0 {
        return None;
    }
    let (burns, holds) = (hourly * hours, record.value);
    let lasts = || (holds / hourly * hour_ms(world)) as u64;
    Some(Burn {
        burns,
        holds,
        out: (holds < burns).then(|| record.at + lasts()),
    })
}

/// The deed begun and not done, with its hours left. A rendering whose body
/// was taken from the slab is none.
#[must_use]
pub fn open(world: &World) -> Option<&Operation> {
    let open = world.get::<Operation>(sexton::entity(world)?)?;
    let gone = matches!(&open.deed, Deed::Render { body } if !waits(world, *body));
    (!gone).then_some(open)
}

/// Whether the body of save ID `body` waits at the slab.
fn waits(world: &World, body: u64) -> bool {
    waiting(world).iter().any(|&(id, _)| id == body)
}

/// Whether `deed` can begin now, or go on, or the first thing against it.
/// One that takes supply leaves the road's price, as the grafts do.
///
/// # Errors
///
/// The [`Why`] the page says in the price's place.
pub fn may(world: &World, deed: &Deed) -> Result<(), Why> {
    let sexton = sexton::entity(world).ok_or(Why::Away)?;
    let bag = world.get::<Inventory>(sexton).ok_or(Why::Nothing)?;
    let open = open(world);
    let begun = open.is_some_and(|open| open.deed == *deed);
    if let Deed::Mend { slot } | Deed::TakeOff { slot } = deed {
        let worn = worn(world, sexton, slot).ok_or(Why::Nothing)?;
        let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
        // One begun goes on, however whole the graft is by now.
        let mends = matches!(deed, Deed::Mend { .. }) && !begun;
        if mends && left(world, worn, now) > WHOLE {
            return Err(Why::Whole);
        }
    }
    if !at(world) {
        return Err(Why::Away);
    }
    if open.is_some() && !begun {
        return Err(Why::Open);
    }
    match deed {
        Deed::Wear { graft, .. } => {
            bench(world, sexton, *graft).ok_or(Why::Nothing)?;
        }
        Deed::Render { body } if !waits(world, *body) => return Err(Why::Nothing),
        // Each gives the bench a graft.
        Deed::Render { .. } | Deed::TakeOff { .. } => {
            if bag.cells().all(|cell| cell.is_some()) {
                return Err(Why::Full);
            }
        }
        Deed::Mend { .. } => {}
    }
    let supply = price(world, deed).supply;
    let spare = super::supply(world, sexton) - reserve(world);
    if open.is_none() && supply > 0.0 && spare < supply - 1e-6 {
        return Err(Why::Supply);
    }
    if world.has::<Starving>(sexton) {
        return Err(Why::Starving);
    }
    Ok(())
}

/// Pays for `deed` and leaves it on him to be done, or takes up the one that
/// was broken off. A neighbour's body rendered is an act of his as it begins,
/// when who is in the chapel can see it: [`law::DESECRATION`].
///
/// # Errors
///
/// [`may`]'s, with nothing paid.
pub fn begin(world: &mut World, deed: Deed) -> Result<(), Why> {
    may(world, &deed)?;
    let sexton = sexton::entity(world).ok_or(Why::Away)?;
    if open(world).is_some()
        && let Some(open) = world.get_mut::<Operation>(sexton)
    {
        open.on = true;
        return Ok(());
    }
    let price = price(world, &deed);
    if price.supply > 0.0 {
        annals::delta(world, sexton, SUPPLY, -price.supply, MENDED);
    }
    if let Deed::Render { body } = &deed {
        let mut waiting = waiting(world).into_iter();
        let body = waiting.find(|(id, _)| id == body).map(|(_, body)| body);
        let known = |body: &Entity| {
            let tags = world.get::<Tags>(*body);
            tags.is_some_and(|tags| tags.has(dead::KNOWN))
        };
        if let Some(body) = body.filter(known) {
            law::act(world, law::DESECRATION, sexton, Some(body));
        }
    }
    world.insert(
        sexton,
        Operation {
            deed,
            left: price.hours,
            on: true,
        },
    );
    Ok(())
}

/// Whether the bench's graft of `uid` is the one he is being opened for.
#[must_use]
pub fn held(world: &World, uid: u32) -> bool {
    let wears = |open: &Operation| matches!(&open.deed, Deed::Wear { graft, .. } if *graft == uid);
    open(world).is_some_and(wears)
}

/// Breaks the bench's graft of `uid` up into the parish's `scrap` of supply:
/// any but one that is [`held`].
pub fn scrap(world: &mut World, uid: u32) -> bool {
    let Some(sexton) = sexton::entity(world).filter(|_| at(world) && !held(world, uid)) else {
        return false;
    };
    let Some((cell, item)) = bench(world, sexton, uid) else {
        return false;
    };
    // `take` empties the first cell of a base, so this one goes first, and what
    // lay there back to its place after.
    if move_item(world, sexton, ItemPlace::Cell(cell), ItemPlace::Cell(0)).is_err()
        || take(world, sexton, item.base(), 1) != 1
    {
        return false;
    }
    _ = move_item(world, sexton, ItemPlace::Cell(cell), ItemPlace::Cell(0));
    let scrap = parish::data(world).map_or(0.0, |parish| parish.grafts.scrap);
    annals::delta(world, sexton, SUPPLY, scrap, SCRAPPED)
}

/// `slab_operate`, each frame's update, with gameplay on top, the screens
/// idle, no change running and who saw his last act found
/// ([`spiral::ready`]): an [`Operation`] he lies down to runs its
/// hours, a skip watching him on the slab's advert, and ends in its deed;
/// one a wake breaks off keeps the hours left.
pub fn operate(world: &mut World) {
    let Some(sexton) = sexton::entity(world) else {
        return;
    };
    let left = world
        .get::<Operation>(sexton)
        .filter(|open| open.on)
        .map(|open| open.left);
    let free = shell::top(world) == Some(GAMEPLAY)
        && shell::idle(world)
        && tungsten::screens::idle(world)
        && !tungsten::areas::changing(world)
        && spiral::ready(world);
    let (Some(left), Some(slab), true) = (left, slab(world), free) else {
        return;
    };
    let job = |world: &mut World, on: i64| {
        if let Some(counters) = world.get_mut::<Counters>(slab) {
            counters.set(JOB, on);
        }
    };
    job(world, 1);
    let lies = use_advert(world, slab, OPERATE, sexton);
    let from = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let hour = hour_ms(world);
    let until = from + (left * hour).round() as u64;
    let passed = lies.map(|_| spiral::pass(world, until, &[sexton]));
    release_place(world, sexton);
    job(world, 0);
    // A piece of the pass refused leaves him the hours of those before it.
    let now = world.get_resource::<SimClock>().map_or(from, SimClock::now);
    let left = left - (now - from) as f64 / hour;
    let done = left * hour < 1.0;
    let lay = matches!(passed, Ok(Ok(_)));
    if !lay {
        log::warn!("The slab took no one, or not to the end: {passed:?}");
    }
    let open = world.get_mut::<Operation>(sexton);
    let Some(deed) = open.map(|open| {
        (open.left, open.on) = (left, false);
        open.deed.clone()
    }) else {
        return;
    };
    if done || lay {
        tell(world, sexton, &deed, if done { 0.0 } else { left });
    }
    if done {
        world.remove_component::<Operation>(sexton);
        finish(world, sexton, deed);
    }
    crate::features::hud::refresh(world);
}

/// Says below the screen what came of `deed`: its graft, or the hours left
/// where something woke him.
fn tell(world: &mut World, sexton: Entity, deed: &Deed, left: f64) {
    let at = |slot: &str| worn(world, sexton, slot).cloned();
    let body = |of: u64| waiting(world).into_iter().find(|&(id, _)| id == of);
    let (word, item) = match deed {
        Deed::Wear { graft, .. } => (
            "slab.worn",
            bench(world, sexton, *graft).map(|(_, item)| item),
        ),
        Deed::TakeOff { slot } => ("slab.taken", at(slot)),
        Deed::Mend { slot } => ("slab.mended", at(slot)),
        Deed::Render { body: of } => {
            let bag = body(*of).and_then(|(_, body)| world.get::<Inventory>(body));
            ("slab.rendered", bag.and_then(|bag| bag.cell(0)).cloned())
        }
    };
    let Some(words) = parish::data(world).map(|parish| &parish.hud) else {
        return;
    };
    let says = if left > 0.0 {
        let hours = left.ceil();
        let word = if hours > 1.0 {
            "prompt.hours"
        } else {
            "prompt.hour"
        };
        format!("{} {hours} {}", words.word("slab.woken"), words.word(word))
    } else {
        let name = item.and_then(|item| Some(built(world, &item)?.name().to_owned()));
        format!("{}: {}", words.word(word), name.unwrap_or_default())
    };
    tungsten::screens::toast(world, says);
}

/// What the last hour of `deed` does.
fn finish(world: &mut World, sexton: Entity, deed: Deed) {
    match deed {
        Deed::Wear { slot, graft } => {
            if let Some((cell, _)) = bench(world, sexton, graft) {
                put_on(world, sexton, cell, &slot);
            }
        }
        Deed::TakeOff { slot } => {
            take_off(world, sexton, &slot);
        }
        Deed::Mend { slot } => {
            let now = world.get_resource::<SimClock>().map(SimClock::now);
            wind(world, sexton, &ItemPlace::worn(&slot), 1.0, now);
            keep(world);
        }
        Deed::Render { body } => {
            let mut waiting = waiting(world).into_iter();
            let Some((_, body)) = waiting.find(|&(id, _)| id == body) else {
                return;
            };
            let graft = world
                .get::<Inventory>(body)
                .and_then(|bag| bag.cell(0))
                .cloned();
            let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
            let (day, ..) = dated(world, now);
            if let Some(graft) = graft
                && give_item(world, sexton, graft.with_data(DAY, i64::from(day))).is_err()
            {
                return;
            }
            let dregs = parish::data(world).map_or(0.0, |parish| parish.render.dregs);
            if let Some(engine) = parish::engine(world) {
                add_delta(world, engine, dead::TALLOW, dregs);
            }
            world.despawn(body);
        }
    }
}

/// Takes the graft at `slot` off into a free cell of the bench, and leaves
/// what is [`gone`] there. False with none worn, or no cell for it.
pub fn take_off(world: &mut World, sexton: Entity, slot: &str) -> bool {
    let stump = left_at(slot);
    let base = stump.base().to_owned();
    worn(world, sexton, slot).is_some()
        && give_item(world, sexton, stump).is_ok()
        && cell_of(world, sexton, &base).is_some_and(|cell| put_on(world, sexton, cell, slot))
}

/// The bench's first cell that holds a `base`.
fn cell_of(world: &World, sexton: Entity, base: &str) -> Option<usize> {
    let mut cells = world.get::<Inventory>(sexton)?.cells();
    cells.position(|cell| cell.is_some_and(|item| item.base() == base))
}

/// Puts what is in `cell` on at `slot`: the graft that was there goes back to
/// the cell and wears no more, flesh drops its wounds, and what was gone is
/// no more. With a part more of him machine, or one less, each of the living
/// thinks the more or the less of him, as their faction does.
pub fn put_on(world: &mut World, sexton: Entity, cell: usize, slot: &str) -> bool {
    let was = machine(world, sexton);
    let stump = gone(world, sexton, slot).map(|gone| gone.base().to_owned());
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let old = world
        .get::<Inventory>(sexton)
        .and_then(|bag| bag.worn(slot));
    if let Some(left) = old.map(|old| left(world, old, now)) {
        wind(world, sexton, &ItemPlace::worn(slot), left, None);
    }
    if move_item(world, sexton, ItemPlace::Cell(cell), ItemPlace::worn(slot)).is_err() {
        return false;
    }
    let site = SLOTS
        .iter()
        .find(|(name, _)| *name == slot)
        .map(|&(_, site)| site);
    let running: Vec<u64> = world
        .get::<Effects>(sexton)
        .map_or_else(Vec::new, |effects| {
            effects.instances().map(|held| held.serial()).collect()
        });
    let wounds: Vec<u64> = world.get::<Body>(sexton).map_or_else(Vec::new, |body| {
        let here = body.sited().filter(|&(_, at)| Some(at) == site);
        here.map(|(serial, _)| serial)
            .filter(|serial| running.contains(serial))
            .collect()
    });
    for wound in wounds {
        end_effect_serial(world, sexton, wound);
    }
    if let Some(stump) = stump {
        take(world, sexton, &stump, 1);
    }
    let turned = machine(world, sexton) as i64 - was as i64;
    if let Some(parish) = parish::data(world).filter(|_| turned != 0).cloned() {
        for (_, person) in people::people(world) {
            let who = world.get::<Townsperson>(person);
            let faction = who.and_then(|who| people::faction(&parish, who));
            let by = faction.map_or(0, |faction| faction.machine);
            add_opinion(world, person, sexton, by * turned);
        }
    }
    keep(world);
    true
}

/// Gives the body of save ID `body` that waits at the slab to the engine,
/// as one laid down in the chapel is.
pub fn feed(world: &mut World, body: u64) -> bool {
    let waits = waiting(world).into_iter().find(|&(id, _)| id == body);
    waits.is_some_and(|(_, body)| at(world) && dead::feed(world, body))
}

/// He asked for the slab's page, which the update opens.
pub struct Asked;

/// `slab_press`, each step in the react phase: his press on the slab, or on
/// a body that waits at it, opens the page of its work.
pub fn press(world: &mut World, presses: &mut EventCursor<Interacted>) {
    let Some(queue) = world.get_resource::<EventQueue<Interacted>>() else {
        return;
    };
    let on: Vec<Interacted> = presses.read(queue).copied().collect();
    let Some(sexton) = sexton::entity(world) else {
        return;
    };
    if on
        .iter()
        .any(|press| press.interactor == sexton && opens(world, press.interactable))
    {
        world.insert_resource(Asked);
    }
}

/// What the slab has for him, as the prompt over it says: `1 body, 2 on the
/// bench`, empty with nothing.
#[must_use]
pub fn holds(world: &World) -> String {
    let bag = sexton::entity(world).and_then(|sexton| world.get::<Inventory>(sexton));
    let bench = bag.map_or(0, |bag| bag.cells().flatten().count());
    let Some(words) = parish::data(world).map(|parish| &parish.hud) else {
        return String::new();
    };
    let count = |count: usize, one: &str, many: &str| {
        let word = words.word(if count == 1 { one } else { many });
        (count > 0).then(|| format!("{count} {word}"))
    };
    let parts = [
        count(waiting(world).len(), "prompt.body", "prompt.bodies"),
        count(bench, "prompt.bench", "prompt.bench"),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}
