//! The purge (SX32, SX33): the law's Censers, who burn corruption back.
//!
//! The director only calls one ([`call`]), for the next seven in the morning:
//! so he has a night's warning, and no skip has to stop for it. Three come in
//! by the gate then ([`COMES`]), or at the first step after it that is no later
//! than [`LATEST`], and else the morning after.
//!
//! They walk it by their mind. A [`Brand`] nobody sees stands on each blighted
//! cell with the advert [`CENSE`]; a turned one carries the same, and so does
//! a marked one whom the law or a Censer has seen that day ([`DUE`]), the
//! Sexton where he is and nowhere else ([`meet`]). A Censer
//! goes to the nearest and lights a fire there. What the fire does is data, a
//! rule of the kit's chemistry for each thing it burns, and all of them tell
//! [`cense`], which takes a cell's share of the district's discord with it,
//! keeps the purge's account and hurts the Sexton no further than
//! [`SPARES`]. A marked body burns [`TIMES`] half seconds a day and no more.
//!
//! It is over when nothing is left to burn, or at [`GOES`] ([`close`]), and
//! they walk out. Where hours are to be skipped while it burns, nobody would
//! walk in them: [`spiral::ready`](crate::features::spiral::ready) has them
//! wait while what is left burns at once by the same rules ([`settle`]), but
//! for the Sexton, who got away.
//!
//! One site in three has two Censers of its own ([`meet`]), who hunt its
//! demons with the same fire, and him if he bears the marks. The town's purge
//! and its end are none of theirs: its own are those saved in the town.

pub mod components;

use std::collections::BTreeSet;

use serde::Deserialize;
use tungsten::areas::{AREAS_TRAVEL, AreaChanged};
use tungsten::core::assets::room::PlaceShape;
use tungsten::core::save::Saved;
use tungsten::core::{
    Entity, EventCursor, EventQueue, PrefabRegistry, Schedule, Stage, Vec2, World, system,
};
use tungsten::kit::sim::{SimClock, add_delta};
use tungsten::kit::{
    DamagePart, DamageRequest, Flags, Health, Mind, NavGoal, Navigator, Perception, Phase,
    Reaction, SmartObject, Source, Stats, Tags, centre_of, ensure_phases, keyed_draw, navigate,
    release_place, reservation_of, stimulate,
};
use tungsten::{Plugin, SceneEntity};

pub use components::{Burning, Call, Purge};

use crate::features::annals::{self, Cause, Draft, How, Kind, Subject};
use crate::features::graft::Operation;
use crate::features::law::{self, Held};
use crate::features::town::{TOWN, Town};
use crate::features::trip::{self, Leg, Trip, YARD};
use crate::features::{blight, parish, sexton, site, spiral, stages};
use crate::game::GAMEPLAY;

/// The storyteller's event [`call`] answers.
pub const PURGE: &str = "purge";

/// The name a save holds [`Purge`] under.
pub const SAVED: &str = "purge";

/// [`tick`], [`close`] and [`meet`]'s names in the schedule.
pub const TICK: &str = "purge_tick";
pub const CLOSE: &str = "purge_close";
pub const MEET: &str = "purge_meet";

/// The prefabs: a Censer of the town's, one of a site's, and what stands on a
/// blighted cell for them.
pub const CENSER: &str = "censer";
pub const CENSER_OUT: &str = "censer_out";
pub const BRAND: &str = "brand";

/// A Censer's tag.
pub const TEAM: &str = "team.censer";

/// What lights a fire where a Censer stands: the advert's name, and that of
/// the chemistry handler the fire's rules call; and the fire's stimulus and its
/// damage type.
pub const CENSE: &str = "cense";
pub const STIMULUS: &str = "stimulus.cense";
pub const FIRE: &str = "fire";

/// The tag of a marked body the fire is to take, and of one it has taken all
/// it may of today.
pub const DUE: &str = "purge.due";
pub const BURNED: &str = "purge.burned";

/// What the annals call a purge's call, which is the game flag that stands
/// from it to the purge's end too, an end that burned something and one that
/// found nothing.
pub const CALLED: &str = "purge.called";
pub const ENDED: &str = "purge.ended";
pub const IDLE: &str = "purge.idle";

/// The parish's words: who they are, the call as a cause, and what they
/// burned, each after its count.
pub const SUBJECT: &str = "subject.censers";
pub const BY_CALL: &str = "cause.call";
pub const PATCH: &str = "cause.patch";
pub const PATCHES: &str = "cause.patches";
pub const THE_TURNED: &str = "cause.turned";
pub const THE_MARKED: &str = "cause.marked";

/// The hours of the day: they come at, come no later than, and are gone by.
pub const COMES: f64 = 7.0;
pub const LATEST: f64 = 17.0;
pub const GOES: f64 = 20.0;

/// How many come, and how many stand at a site that has them: one site in
/// [`IN`].
pub const THREE: usize = 3;
pub const PAIR: u64 = 2;
pub const IN: u64 = 3;

/// How many half seconds of the fire a marked body takes a day.
pub const TIMES: u32 = 3;

/// What a half second of it takes of the Sexton's health, and what it leaves
/// him at the least.
pub const TAKES: f32 = 0.5;
pub const SPARES: f32 = 0.5;

/// The steps between two looks at what there is to burn: half a second.
const BEAT: u32 = 30;

/// The steps what is left when hours are to be skipped burns in at the most,
/// so nothing holds him at the gate for good.
const SETTLED: u32 = 12;

/// How far what a Censer goes for may be from where they are walking, in px,
/// before they turn after it.
const REAIM: f32 = 8.0;

/// How far one of the site's pair stands from whatever else does, in px.
const APART: f32 = 48.0;

/// What a site's draw for the pair is keyed by, among the parish seed's.
const KEY: u64 = 0x4345_4e53_4552;

/// When [`tick`] looks at what there is to burn: a run's own, unsaved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Beat {
    /// The world time of its last step.
    at: u64,
    /// The steps until it looks.
    steps: u32,
    /// Whether it has looked since hours last passed at once, or the run was
    /// taken up.
    fresh: bool,
}

/// On what stands on a blighted cell: the cell, its column and its row.
/// Unsaved, so a continue stands them anew.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Brand(u32, u32);

/// Registers [`Purge`] as a saved resource and adds [`tick`] to the tick
/// phase, after the blight's picture and the law's look, [`close`] to the react
/// phase, once the annals have the step's deaths, and [`meet`] to the frame's
/// pre-update, once the site has its lost.
pub struct PurgePlugin;

impl Plugin for PurgePlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_saved_resource::<Purge>(SAVED);
        let tick = Phase::Tick.join(system(TICK, tick));
        schedule.add(
            Phase::Tick.stage(),
            tick.after(blight::PAINT).after(law::LOOK),
        );
        let close = Phase::React.join(system(CLOSE, close));
        schedule.add(Phase::React.stage(), close.after(annals::DEATHS));
        let mut changes = EventCursor::<AreaChanged>::new();
        let meet = system(MEET, move |world: &mut World| meet(world, &mut changes));
        let meet = meet.after(AREAS_TRAVEL).after(site::MEET);
        schedule.add(Stage::PreUpdate, meet);
    }
}

/// Starts a run's purge, in `parish::begin_run`: none called. A continue's
/// restore then puts the save's over it.
pub fn begin_run(world: &mut World) {
    world.insert_resource(Purge::default());
    world.insert_resource(Beat::default());
    flag(world, false);
}

/// Raises the game flag that keeps the storyteller from calling another, or
/// lowers it.
fn flag(world: &mut World, on: bool) {
    if let Some(flags) = world.get_resource_mut::<Flags>() {
        flags.set(CALLED, on);
    }
}

/// The purge that burns.
#[must_use]
pub fn burning(world: &World) -> Option<&Burning> {
    world.get_resource::<Purge>()?.burning.as_ref()
}

/// The clock's now; `None` before its first step.
fn now(world: &World) -> Option<u64> {
    let clock = world.get_resource::<SimClock>();
    let clock = clock.filter(|clock| clock.started())?;
    Some(clock.now())
}

/// The world time of the first `hour` of a day after `at`.
fn next(world: &World, hour: f64, at: u64) -> Option<u64> {
    let calendar = world.get_resource::<SimClock>()?.calendar_in_use();
    let day = calendar.day_ms().max(1);
    let hour_ms = day as f64 / f64::from(calendar.hours_per_day());
    let then = at - at % day + (hour * hour_ms).round() as u64;
    Some(if then > at { then } else { then + day })
}

/// Records what a purge did at world time `at`, and tells the Sexton: the bell
/// that calls the Censers is the whole town's, and so is their smoke.
fn told(
    world: &mut World,
    subject: &str,
    detail: &str,
    causes: Vec<Cause>,
    at: u64,
) -> Option<u32> {
    let subject = Subject {
        name: annals::word(world, subject),
        id: None,
    };
    let draft = Draft {
        at,
        kind: Kind::Purge,
        subject,
        detail: detail.to_owned(),
        causes,
        public: true,
        act: None,
    };
    let event = annals::record(world, draft)?;
    annals::reach(world, event, at, How::Told, None);
    Some(event)
}

/// The storyteller's firing at world time `at`: the law calls the Censers for
/// the next [`COMES`], by the district's discord as it is. False while one is
/// called or burns.
pub fn call(world: &mut World, at: u64) -> bool {
    let purge = world.get_resource::<Purge>();
    let free = purge.is_some_and(|purge| purge.called.is_none() && purge.burning.is_none());
    let Some(due) = next(world, COMES, at).filter(|_| free) else {
        return false;
    };
    let level = spiral::discord(world).unwrap_or(0.0);
    let cause = Cause::amount(annals::word(world, spiral::BY_DISCORD), level);
    let Some(event) = told(world, law::SUBJECT, CALLED, vec![cause], at) else {
        return false;
    };
    world.resource_mut::<Purge>().called = Some(Call { event, due });
    flag(world, true);
    true
}

/// The event a death by the fire in town cites: the last call.
#[must_use]
pub fn cited(world: &World) -> Option<u32> {
    let annals = world.get_resource::<annals::Annals>()?;
    let called = annals.of(Kind::Purge).filter(|it| it.detail == CALLED);
    called.last().map(|event| event.id)
}

/// Every Censer who stands anywhere.
fn censers(world: &World) -> Vec<Entity> {
    let all = world.query::<(Entity, &Tags)>();
    let all = all.filter(|(_, tags)| tags.has(TEAM));
    all.map(|(censer, _)| censer).collect()
}

/// Those of `censers` saved in the area `area`: the town's, or a site's.
fn of(world: &World, mut censers: Vec<Entity>, area: &str) -> Vec<Entity> {
    censers.retain(|censer| {
        let saved = world.get::<Saved>(*censer);
        saved.is_some_and(|saved| saved.area() == Some(area))
    });
    censers
}

/// The fires `censers` have lit that still burn.
fn fires(world: &World, censers: &[Entity]) -> Vec<Entity> {
    let lit = world.query::<(Entity, &Source)>();
    let lit = lit.filter(|(_, source)| censers.contains(&source.entity()));
    lit.map(|(fire, _)| fire).collect()
}

/// Whether `body` stands to be burned: none dead.
fn alive(world: &World, body: Entity) -> bool {
    !world.get::<Health>(body).is_some_and(Health::is_dead)
}

/// Every living body tagged `tag`, in save order.
fn tagged(world: &World, tag: &str) -> Vec<(u64, Entity)> {
    let all = world.query::<(Entity, &Tags, &Saved)>();
    let all = all.filter(|(body, tags, _)| tags.has(tag) && alive(world, *body));
    let mut all: Vec<(u64, Entity)> = all.map(|(body, _, it)| (it.id().0, body)).collect();
    all.sort_unstable_by_key(|&(id, _)| id);
    all
}

/// The marked the fire is still to take in the town: [`DUE`], and with the
/// marks on them yet. The Sexton is none of them while he is out, nor once
/// hours to be skipped have overtaken it: he got away.
fn due(world: &World) -> Vec<Entity> {
    let settles = burning(world).is_some_and(|burning| burning.settles > 0);
    let away = settles || trip::room(world).is_some();
    let him = sexton::entity(world).filter(|_| away);
    let due = tagged(world, DUE).into_iter().map(|(_, body)| body);
    let marked = |body: &Entity| {
        let tags = world.get::<Tags>(*body);
        Some(*body) != him && tags.is_some_and(|tags| tags.has(stages::MARKS))
    };
    due.filter(marked).collect()
}

/// Gives `who` the tag `tag`, or takes it.
fn mark(world: &mut World, who: Entity, tag: &str, on: bool) {
    if let Some(tags) = world.get_mut::<Tags>(who)
        && tags.has(tag) != on
    {
        _ = if on {
            tags.insert(tag)
        } else {
            tags.remove(tag)
        };
    }
}

/// Spawns one from `prefab` at `at`, saved in the area `area`.
fn spawn(world: &mut World, prefab: &str, at: Vec2, area: &str) {
    let scene = SceneEntity { state_id: GAMEPLAY };
    match world.prepare_prefab(prefab, at) {
        Ok(censer) => {
            let censer = censer.with((scene,));
            censer.saved(world, Some(area)).spawn(world);
        }
        Err(err) => log::warn!("A Censer does not come: {err}"),
    }
}

/// Whether hours are to be skipped as soon as [`spiral::ready`] lets them: a
/// leg of the road, a deed on the slab, or the law's stocks. A night's sleep
/// begins no sooner than a purge has ended.
fn skips(world: &World) -> bool {
    let trip = world.get_resource::<Trip>();
    let road = trip.is_some_and(|trip| trip.held || trip.want == Some(Leg::Back));
    let him = sexton::entity(world);
    let slab = him.and_then(|him| world.get::<Operation>(him));
    let held = him.and_then(|him| world.get::<Held>(him));
    let now = now(world).unwrap_or(0);
    road || slab.is_some_and(|open| open.on) || held.is_some_and(|held| held.until > now)
}

/// `purge_tick`, each step after the law and everyone else have looked: a
/// purge called comes once it is [`due`](Call::due), in the hours a day has for
/// one; what is left of one burns at once where hours are to be skipped; and
/// each [`BEAT`], while one is called or burns or a Censer stands anywhere, who
/// and what there is to burn is looked at anew. Where no purge burns, the
/// town's own go.
///
/// A last look outlives the hours of a skip. So after one, and as a run is
/// taken up, a beat passes first, in which everyone has looked again: nobody is
/// seen before it and no purge comes.
pub fn tick(world: &mut World) {
    let (Some(at), Some(purge)) = (now(world), world.get_resource::<Purge>()) else {
        return;
    };
    let all = censers(world);
    if purge.called.is_none() && purge.burning.is_none() && all.is_empty() {
        return;
    }
    let due = purge.called.filter(|call| call.due <= at);
    let clock = world.get_resource::<SimClock>();
    let hour = clock.map_or(0.0, |clock| clock.calendar().hour);
    let step = clock.map_or(0, SimClock::step_ms);
    let mut beat = world.get_resource::<Beat>().copied().unwrap_or_default();
    if at.abs_diff(beat.at) > step {
        (beat.steps, beat.fresh) = (BEAT, false);
    }
    let looks = beat.steps == 0;
    beat = Beat {
        at,
        steps: if looks { BEAT } else { beat.steps } - 1,
        fresh: beat.fresh || looks,
    };
    world.insert_resource(beat);
    let comes = due.filter(|_| beat.fresh && (COMES..LATEST).contains(&hour) && !skips(world));
    if looks || comes.is_some() {
        look(world, at, &all);
    }
    if let Some(call) = comes {
        begin(world, call, at);
    }
    let settles = burning(world).map(|burning| burning.settles);
    match settles {
        Some(settles) if settles > 0 || skips(world) => settle(world),
        Some(_) => {
            if looks || comes.is_some() || !beat.fresh {
                brand(world);
            }
        }
        None => leave(world),
    }
    follow(world, &all);
}

/// Looks at what the fire is to take: each marked body that a look of the
/// law's or of a Censer's holds is seen for the day, and is [`DUE`] until
/// today's fire has had its [`TIMES`] of it; and while a site's pair stands,
/// each demon there is.
fn look(world: &mut World, at: u64, censers: &[Entity]) {
    let today = site::day_at(world, at).unwrap_or(0);
    let Some(mut purge) = world.remove_resource::<Purge>() else {
        return;
    };
    if purge.day != today {
        purge.day = today;
        purge.seen.clear();
        purge.hits.clear();
    }
    let mut found = Vec::new();
    for body in law::bodies(world) {
        let Some(id) = world.get::<Saved>(body).map(|saved| saved.id().0) else {
            continue;
        };
        let tags = world.get::<Tags>(body);
        let marked = tags.is_some_and(|tags| tags.has(stages::MARKS)) && alive(world, body);
        let mut eyes = world.query::<(&Tags, &Perception)>();
        let sees = |(tags, eye): (&Tags, &Perception)| {
            (tags.has(law::LAW) || tags.has(TEAM)) && eye.sees(body)
        };
        if marked && !purge.seen.contains(&id) && eyes.any(sees) {
            purge.seen.insert(id);
        }
        let burned = purge.hits.get(&id).is_some_and(|hits| *hits >= TIMES);
        let due = marked && !burned && purge.seen.contains(&id);
        found.push((body, due, burned));
    }
    world.insert_resource(purge);
    for (body, due, burned) in found {
        mark(world, body, DUE, due);
        mark(world, body, BURNED, burned);
    }
    if !of(world, censers.to_vec(), YARD).is_empty() {
        offer(world);
    }
}

/// Gives each demon of the site what a [`BRAND`] offers, for the pair there to
/// hunt it: a demon's own prefab offers nothing.
fn offer(world: &mut World) {
    let demons = world.query::<(Entity, &Tags, &Saved)>();
    let bare = |(demon, tags, saved): &(Entity, &Tags, &Saved)| {
        let there = saved.area() == Some(YARD);
        there && tags.has("kind.demon") && !world.has::<SmartObject>(*demon)
    };
    let bare: Vec<Entity> = demons.filter(bare).map(|(demon, ..)| demon).collect();
    let prefabs = world.get_resource::<PrefabRegistry>();
    let brand = prefabs.and_then(|it| it.get(BRAND)?.components.get("smart_object"));
    let Some(brand) = brand.and_then(|brand| SmartObject::deserialize(brand).ok()) else {
        return;
    };
    for demon in bare {
        world.insert(demon, brand.clone());
    }
}

/// The purge `call`ed comes, at world time `at`: three by the gate, but where
/// there is nothing for them ([`close`] says so in the same step).
fn begin(world: &mut World, call: Call, at: u64) {
    let until = next(world, GOES, at).unwrap_or(at);
    let burning = Burning {
        event: call.event,
        until,
        ..Burning::default()
    };
    let purge = world.resource_mut::<Purge>();
    (purge.called, purge.burning) = (None, Some(burning));
    let gate = world.get_resource::<Town>().map(|town| town.gate_return);
    let Some(gate) = gate.filter(|_| left(world)) else {
        return;
    };
    for n in 0..THREE {
        let row = n as f32 - (THREE - 1) as f32 / 2.0;
        spawn(world, CENSER, gate + Vec2::new(-20.0, row * 24.0), TOWN);
    }
}

/// Keeps a [`BRAND`] on each blighted cell, and on no other.
fn brand(world: &mut World) {
    let cells: BTreeSet<Brand> = blight::cells(world)
        .into_iter()
        .map(|(col, row)| Brand(col, row))
        .collect();
    let stand = world.query::<(Entity, &Brand)>();
    let stand: Vec<(Entity, Brand)> = stand.map(|(it, brand)| (it, *brand)).collect();
    let have: BTreeSet<Brand> = stand.iter().map(|&(_, brand)| brand).collect();
    for (it, _) in stand.iter().filter(|(_, brand)| !cells.contains(brand)) {
        world.despawn(*it);
    }
    for brand in cells.difference(&have).copied() {
        let Some(at) = blight::centre(world, (brand.0, brand.1)) else {
            continue;
        };
        let scene = SceneEntity { state_id: GAMEPLAY };
        match world.prepare_prefab(BRAND, at) {
            Ok(it) => {
                it.with((scene, brand)).spawn(world);
            }
            Err(err) => log::warn!("No brand stands on the blight: {err}"),
        }
    }
}

/// Keeps each of `censers` after what they go for, which may walk: a
/// behaviour's `go` holds to where it stood as they set out, and its fire is
/// lit where it stands by then, however far off they are.
fn follow(world: &mut World, censers: &[Entity]) {
    for &censer in censers {
        let held = reservation_of(world, censer).map(|held| held.spot());
        let walks = world.get::<Navigator>(censer).filter(|it| it.is_on());
        let goal = walks.and_then(Navigator::goal_point);
        if let (Some(spot), Some(goal)) = (held, goal)
            && goal.distance(spot) > REAIM
        {
            navigate(world, censer, NavGoal::point(spot));
        }
    }
}

/// Where no purge burns, the town's own walk out by the gate, with no mind for
/// anything on the way.
fn leave(world: &mut World) {
    let own = of(world, censers(world), TOWN);
    let gate = world.get_resource::<Town>().map(|town| town.gate.clone());
    let Some(gate) = gate.filter(|_| !own.is_empty()) else {
        return;
    };
    let PlaceShape::Rect { min, size } = &gate else {
        return;
    };
    let middle = *min + *size * 0.5;
    for censer in own {
        let at = centre_of(world, censer);
        if at.is_some_and(|at| trip::inside(&gate, at)) {
            world.despawn(censer);
            continue;
        }
        if world.remove_component::<Mind>(censer).is_some() {
            release_place(world, censer);
        }
        let walks = world.get::<Navigator>(censer).filter(|it| it.is_on());
        let goal = walks.and_then(Navigator::goal_point);
        if goal != Some(middle)
            && navigate(world, censer, NavGoal::point(middle))
            && let Some(navigator) = world.get_mut::<Navigator>(censer)
        {
            navigator.set_on(true);
        }
    }
}

/// Whoever of the town's own still walks out is gone, before hours pass with
/// nobody to walk in them ([`spiral::pass`]).
pub fn gone(world: &mut World) {
    if burning(world).is_none() {
        for censer in of(world, censers(world), TOWN) {
            world.despawn(censer);
        }
    }
}

/// Puts away what the town's purge has standing beside its Censers: their
/// fires and the brands.
fn clear(world: &mut World, own: &[Entity]) {
    let brands = world.query::<(Entity, &Brand)>().map(|(brand, _)| brand);
    let brands: Vec<Entity> = brands.collect();
    for it in fires(world, own).into_iter().chain(brands) {
        world.despawn(it);
    }
}

/// Burns at once what is left, a step at a time, for hours that are to be
/// skipped: its Censers are gone, each cell burns with its share of discord,
/// and each turned one and each marked neighbour there is to take has the
/// fire's half second a step, by the fire's own rules.
fn settle(world: &mut World) {
    if let Some(burning) = &mut world.resource_mut::<Purge>().burning {
        burning.settles += 1;
    }
    let own = of(world, censers(world), TOWN);
    clear(world, &own);
    for censer in own {
        world.despawn(censer);
    }
    for cell in blight::cells(world) {
        if blight::clear(world, cell) {
            burned_cell(world);
        }
    }
    let turned = tagged(world, spiral::TURNED).into_iter();
    let mut bodies: Vec<Entity> = turned.map(|(_, body)| body).collect();
    bodies.extend(due(world));
    for body in bodies {
        stimulate(world, body, STIMULUS, 1.0, None);
    }
}

/// Whether the purge has anything left: a Censer of its own at it or a fire of
/// theirs burning, a turned one alive, a marked one to take, or a blighted
/// cell.
fn left(world: &World) -> bool {
    let own = of(world, censers(world), TOWN);
    let at_it = |censer: &Entity| reservation_of(world, *censer).is_some();
    own.iter().any(at_it)
        || !fires(world, &own).is_empty()
        || !tagged(world, spiral::TURNED).is_empty()
        || !due(world).is_empty()
        || !blight::cells(world).is_empty()
}

/// `purge_close`, each step in the react phase once the annals have its
/// deaths: the purge is over with nothing left to burn, or at the hour its
/// Censers go, and its account is closed: how many of each thing burned, and
/// the call.
pub fn close(world: &mut World) {
    let (Some(at), Some(burning)) = (now(world), burning(world).cloned()) else {
        return;
    };
    let over = at >= burning.until || burning.settles > SETTLED;
    // A half second of the fire lands at the step after it.
    let lands = (1..=TIMES).contains(&burning.settles);
    if !over && (lands || left(world)) {
        return;
    }
    let counts = [
        (
            burning.cells as usize,
            if burning.cells == 1 { PATCH } else { PATCHES },
        ),
        (burning.turned.len(), THE_TURNED),
        (burning.marked.len(), THE_MARKED),
    ];
    let took = counts.into_iter().filter(|(count, _)| *count > 0);
    let mut causes: Vec<Cause> = took
        .map(|(count, word)| Cause::amount(annals::word(world, word), count as f64))
        .collect();
    let detail = if causes.is_empty() { IDLE } else { ENDED };
    causes.push(Cause {
        event: Some(burning.event),
        ..Cause::word(annals::word(world, BY_CALL))
    });
    told(world, SUBJECT, detail, causes, at);
    let own = of(world, censers(world), TOWN);
    clear(world, &own);
    world.resource_mut::<Purge>().burning = None;
    flag(world, false);
}

/// A cell of blight has burned: its share of the district's discord goes with
/// it, and the purge counts it.
fn burned_cell(world: &mut World) {
    let cells = parish::data(world).map_or(0.0, |parish| parish.blight.cells);
    if let Some(district) = spiral::district(world).filter(|_| cells > 0.0) {
        add_delta(world, district, spiral::DISCORD, -1.0 / cells);
    }
    let purge = world.get_resource_mut::<Purge>();
    if let Some(burning) = purge.and_then(|purge| purge.burning.as_mut()) {
        burning.cells += 1;
    }
}

/// The chemistry handler [`CENSE`], which each of the fire's rules in town
/// calls with what it burned for a half second: a cell of blight, a turned one,
/// or a marked one, whose half seconds today are counted. What each loses is
/// the rule's own, but for the Sexton's health, which the rule leaves to this.
pub fn cense(world: &mut World, reaction: &Reaction) {
    let Some(body) = reaction.receiver() else {
        burned_cell(world);
        return;
    };
    let him = Some(body) == sexton::entity(world);
    if him {
        hurt(world, body);
    }
    let in_town = !him || trip::room(world).is_none();
    let turned = world.get::<Tags>(body);
    let turned = turned.is_some_and(|tags| tags.has(spiral::TURNED));
    let id = world.get::<Saved>(body).map(|saved| saved.id().0);
    let (Some(id), Some(purge)) = (id, world.get_resource_mut::<Purge>()) else {
        return;
    };
    if let Some(burning) = purge.burning.as_mut().filter(|_| in_town) {
        if turned {
            burning.turned.insert(id);
        } else {
            burning.marked.insert(id);
        }
    }
    if turned {
        return;
    }
    let hits = purge.hits.entry(id).or_default();
    *hits += 1;
    if *hits >= TIMES {
        mark(world, body, BURNED, true);
        mark(world, body, DUE, false);
    }
}

/// A half second of the fire on the Sexton: [`TAKES`] of his health, and none
/// of what [`SPARES`] leaves him, by how much of a hit he takes.
fn hurt(world: &mut World, him: Entity) {
    let health = world.get::<Health>(him).map_or(0.0, Health::current);
    let taken = world.get::<Stats>(him);
    let taken = taken.and_then(|stats| stats.get(Stats::DAMAGE_TAKEN));
    let takes = TAKES.min((health - SPARES) / taken.unwrap_or(1.0).max(f32::EPSILON));
    if takes > 0.0 {
        let part = DamagePart::new(takes).with_tags(Tags::new([FIRE]));
        let hit = DamageRequest::from_parts(him, [part]).with_periodic(true);
        hit.queue(world);
    }
}

/// `purge_meet`, in the frame's pre-update, once he has gone from one place to
/// another: nobody has seen him there yet. And in [`YARD`], one day's site in
/// [`IN`], by a draw of the parish's seed, has [`PAIR`] Censers of its own,
/// stood where there is room for them and saved with it. Drawn once a day, and
/// no part of what the site's generator lays, so an old site reproduces.
pub fn meet(world: &mut World, changes: &mut EventCursor<AreaChanged>) {
    let Some(queue) = world.get_resource::<EventQueue<AreaChanged>>() else {
        return;
    };
    let mut entered = None;
    for change in changes.read(queue) {
        entered = Some(change.to.as_deref() == Some(YARD));
    }
    let Some(entered) = entered else {
        return;
    };
    if let Some(him) = sexton::entity(world) {
        let id = world.get::<Saved>(him).map(|saved| saved.id().0);
        if let (Some(id), Some(purge)) = (id, world.get_resource_mut::<Purge>()) {
            purge.seen.remove(&id);
        }
        mark(world, him, DUE, false);
    }
    let Some((seed, _, mut free)) = site::ground(world).filter(|_| entered) else {
        return;
    };
    let day = site::day_of(seed);
    let drawn = world.get_resource_mut::<Purge>();
    let drawn = drawn.map(|purge| std::mem::replace(&mut purge.outside, day));
    let parish = parish::data(world).map_or(0, |parish| parish.seed);
    if drawn.is_none_or(|last| last == day) || !comes_out(parish, day) {
        return;
    }
    let foes = world.query::<(Entity, &Tags)>();
    let foes = foes.filter(|(_, tags)| tags.has("team.foe"));
    let stand: Vec<Vec2> = foes.filter_map(|(foe, _)| centre_of(world, foe)).collect();
    free.retain(|cell| stand.iter().all(|it| it.distance(*cell) > APART));
    for n in 0..PAIR {
        if free.is_empty() {
            log::warn!("The site has no room for a Censer");
            return;
        }
        let at = free[keyed_draw(seed, KEY, n) as usize % free.len()];
        free.retain(|cell| cell.distance(at) > APART);
        spawn(world, CENSER_OUT, at, YARD);
    }
}

/// Whether the site of `day` has Censers of its own, under the parish seed
/// `parish`.
#[must_use]
pub fn comes_out(parish: u64, day: u32) -> bool {
    keyed_draw(parish, KEY, u64::from(day)).is_multiple_of(IN)
}
