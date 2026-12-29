//! The law (SX33, SX34): what the parish forbids, who saw it done, and what
//! that costs them.
//!
//! The game's `edicts` kind holds the parish's laws ([`Edict`]), each a file.
//! One is [`in_force`] while the game flag of its name stands: the spiral's
//! storyteller [`enact`]s it as the district darkens and [`repeal`]s it as
//! the district clears, each in the annals with the discord it came of, and
//! a run begins under none.
//!
//! What an edict forbids is an act, and an act is judged only by who saw it
//! or was told. How one is, abroad by night or marked, becomes an act once
//! somebody sees it ([`watch`]), and what is taken of what is [`owned`], or
//! done to it, as it is. [`judge`] hears each act a witness of the
//! law's saw or was told of: for each edict in force that forbids it, the
//! actor's own counter goes up by one, their [`HERESY`] by what the edict
//! says, and their saved [`Offences`] keep the act, so nothing later reads a
//! witness's record, which is soon forgotten. No branch reads who the actor
//! is: the Sexton and a townsperson are judged alike.
//!
//! The Warden is data: a mind with no needs that walks a beat of the
//! lamps' `beat` adverts and takes an offender's `confront` over it while
//! their counter stands. His confrontation's cue makes the act
//! [`CONFRONTED`] on the offender, who witnesses it as its victim;
//! [`answer`] then takes the offence off the counter, applies the edict's
//! penance by the sim's delta and records the `confrontation`. What stands
//! of their heresy, a confrontation leaves. [`round`] starts his beat again
//! once every lamp is walked.
//!
//! He knows no more than he saw or was told, by a neighbour who came to say it
//! or by the Sexton ([`report`]), so to act on an offender he has to see them,
//! and else looks for them where the law last knew them to be ([`search`]). One
//! with too much against them is not confronted but arrested, and stands in the
//! [`stocks`]. What of all that the Sexton can tell is the law's [`eye`] on him.
//!
//! Who tells the law of others is owed favour, and four edicts sell a licence
//! for it, on the law's own [`page`]: while one runs its holder is let by for
//! what that edict forbids, whenever the law comes to hear of it. It answers
//! for nothing done before it, and stops no arrest.
//!
//! The [`prior`] hears what the Sexton did from himself, whom no confession
//! goes past ([`confession`]): what he confesses costs him its edict's penance
//! and is judged no more, whoever tells of it after. What he tells him of
//! another goes to the next Warden, and is worth the same favour.

pub mod components;
pub mod confession;
pub mod eye;
pub mod owned;
pub mod page;
pub mod prior;
pub mod report;
pub mod search;
pub mod stocks;
pub mod watch;

use serde::Deserialize;
use tungsten::Plugin;
use tungsten::core::save::Value;
use tungsten::core::{DataRegistry, Entity, EventCursor, EventQueue, MissingAsset, Schedule};
use tungsten::core::{Stage, World, system};
use tungsten::kit::sim::{SIM_PASS, SimClock};
use tungsten::kit::{
    Counters, Damaged, Flags, NEIGHBOURS, PERCEIVE, Phase, RELATIONS, SmartObject, Tags, Witnessed,
    ensure_phases, make_act, reservation_of,
};

pub use components::{
    Confession, Deed, Deeds, Edict, EdictWords, Held, Known, KnownAct, Licence, Licences, Licensed,
    Offence, Offences, Penance, Shrift, Sought, Stay,
};
pub use owned::{Owned, whose};

use crate::features::annals::{self, ActRef, Annals, Cause, Draft, Kind};
use crate::features::{graft, parish, people, sexton, spiral, stages, trip};

/// The game's data kind of its laws.
pub const KIND: &str = "edicts";

/// The tag a witness of the law's carries.
pub const LAW: &str = "team.law";

/// What the game flag of an edict in force begins with, and the event of
/// its coming; and what the event of its lifting begins with.
pub const EDICT: &str = "edict";
pub const REPEAL: &str = "repeal";

/// The parish's word for the subject of both.
pub const SUBJECT: &str = "subject.law";

/// The counter of what stands against one, which no confrontation answers.
pub const HERESY: &str = "heresy";

/// The act a confrontation is, its actor the law's and its victim the
/// offender; and the advert an offender carries for it.
pub const CONFRONTED: &str = "confronted";
pub const CONFRONT: &str = "confront";

/// The acts of leaving by the gate and of rendering a neighbour into a
/// graft; and the forbidden powers', which their cue rule makes.
pub const LEFT: &str = "left";
pub const DESECRATION: &str = "desecration";
pub const POWERS: &str = "heresy";

/// A lamp's advert the Warden's beat is made of, and the lamp's counter
/// its behaviour sets once he has stood there.
pub const BEAT: &str = "beat";
pub const WALKED: &str = "walked";

/// The parish's words for a penance as the cause of what it takes, and for
/// whoever told the law of an offence.
pub const PENANCE: &str = "cause.penance";
pub const BY: &str = "cause.by";

/// The names a save holds [`Offences`], [`Deeds`], [`Known`], [`Sought`],
/// [`Held`], [`Licences`] and [`Confession`] under.
pub const SAVED: &str = "offences";
pub const DEEDS: &str = "deeds";
pub const KNOWN: &str = "known";
pub const SOUGHT: &str = "sought";
pub const HELD: &str = "held";
pub const LICENCES: &str = "licences";
pub const CONFESSION: &str = "confession";

/// The parish's words for why he can buy no licence, but for nobody by to buy
/// it of ([`near`]), which is [`report::NO_LAW`].
pub const LICENSED: &str = "law.licensed";
pub const IDLE: &str = "law.idle";
pub const SHORT: &str = "law.short";

/// The script probe that reads the law.
pub const PROBE: &str = "law";

/// The systems' names in the schedule.
pub const PRIOR: &str = "law_prior";
pub const HEAR: &str = "law_hear";
pub const ROUND: &str = "law_round";
pub const WATCH: &str = "law_watch";
pub const OWNED: &str = "law_owned";
pub const REPORT: &str = "law_report";
pub const UNBIND: &str = "law_unbind";
pub const LOOK: &str = "law_look";
pub const RELEASE: &str = "law_release";
pub const STAND: &str = "law_stand";

/// The offences an actor keeps at most, and the hours after its act one
/// that is answered is kept: as long as anyone remembers an act to tell the
/// law of it, so none is judged twice.
const MOST: usize = 256;
const KEPT: f64 = 240.0;

/// The deeds of his kept at most, the oldest going first.
const MOST_DEEDS: usize = 16;

/// The `enact` and `repeal` script actions' argument.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScriptEdict {
    edict: String,
}

/// Registers the `edicts` kind with its load check, the `owned`, `stocks` and
/// `prior` scene components with theirs, and what the law keeps of one as saved
/// components, and adds to the tick phase [`prior::prior`] before the kit finds
/// who is near whom, [`watch::watch`] before its relations, which find the
/// witnesses of what it makes in the same step,
/// [`report::report`] after them, [`hear`] after both, which send the step's
/// witnessings, [`search::look`] after it and everyone's looks,
/// [`stocks::release`] and [`round`]; to the react phase [`owned::owned`] and
/// [`report::unbind`]; and to the frame's update [`stocks::stand`], ahead of
/// the sleep, the slab and the gate, since whom the law holds none of them
/// has. And the `enact` and `repeal` script actions with the [`PROBE`] probe.
pub struct LawPlugin;

impl Plugin for LawPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_data_kind_with_assets(KIND, check);
        world.register_saved::<Offences>(SAVED);
        world.register_saved::<Deeds>(DEEDS);
        world.register_saved::<Known>(KNOWN);
        world.register_saved::<Sought>(SOUGHT);
        world.register_saved::<Held>(HELD);
        world.register_saved::<Licences>(LICENCES);
        world.register_saved::<Confession>(CONFESSION);
        world.register_saved::<eye::Caught>(eye::CAUGHT);
        page::register(schedule, world);
        confession::register(schedule, world);
        world.register_component_with_assets(
            owned::OWNED,
            owned::check,
            |owned: Owned, _| (owned,),
        );
        world.register_component_with_assets(
            stocks::STOCKS,
            stocks::check,
            |stocks: stocks::Stocks, _| (stocks,),
        );
        world.register_component_with_assets(
            prior::PRIOR,
            prior::check,
            |prior: components::Prior, _| (prior,),
        );
        world.register_event::<Witnessed>();
        let prior = Phase::Tick.join(system(PRIOR, prior::prior));
        schedule.add(Phase::Tick.stage(), prior.before(NEIGHBOURS));
        let mut last = watch::Last::default();
        let watch = system(WATCH, move |world: &mut World| {
            watch::watch(world, &mut last);
        });
        let watch = Phase::Tick.join(watch).before(RELATIONS);
        schedule.add(Phase::Tick.stage(), watch);
        let mut bound = report::Bound::default();
        let report = system(REPORT, move |world: &mut World| {
            report::report(world, &mut bound);
        });
        let report = Phase::Tick.join(report).after(RELATIONS);
        schedule.add(Phase::Tick.stage(), report);
        let mut seen = EventCursor::<Witnessed>::new();
        let mut waits = eye::Waits::default();
        let hear = system(HEAR, move |world: &mut World| {
            hear(world, &mut seen, &mut waits);
        });
        let hear = Phase::Tick.join(hear).after(RELATIONS).after(REPORT);
        schedule.add(Phase::Tick.stage(), hear);
        let look = Phase::Tick.join(system(LOOK, search::look));
        schedule.add(Phase::Tick.stage(), look.after(HEAR).after(PERCEIVE));
        let release = Phase::Tick.join(system(RELEASE, stocks::release));
        schedule.add(Phase::Tick.stage(), release.after(SIM_PASS));
        let stand = system(STAND, stocks::stand)
            .before(sexton::SLEEP)
            .before("slab_operate")
            .before(trip::DEPART);
        schedule.add(Stage::Update, stand);
        schedule.add(Phase::Tick.stage(), Phase::Tick.join(system(ROUND, round)));
        let mut hits = EventCursor::<Damaged>::new();
        let owned = system(OWNED, move |world: &mut World| {
            owned::owned(world, &mut hits);
        });
        schedule.add(Phase::React.stage(), Phase::React.join(owned));
        let unbind = Phase::React.join(system(UNBIND, report::unbind));
        schedule.add(Phase::React.stage(), unbind);
        world.add_script_action_typed(
            "enact",
            "Puts an edict in force, as the director does: `{\"edict\": id}`.",
            |world, named: ScriptEdict| {
                let done = enact(world, &named.edict, now(world));
                done.then_some(())
                    .ok_or_else(|| format!("`{}` is no edict, or is in force", named.edict))
            },
        );
        world.add_script_action_typed(
            "repeal",
            "Lifts an edict, as the director does: `{\"edict\": id}`.",
            |world, named: ScriptEdict| {
                let done = repeal(world, &named.edict, now(world));
                done.then_some(())
                    .ok_or_else(|| format!("`{}` is not in force", named.edict))
            },
        );
        world.add_script_probe(
            PROBE,
            "The law: `{in_force, offences, heresy, favour, held, licences}`, each edict by its ID with the world time it came at, null for one not in force; how many offences of his nothing has answered; the heresy that stands against him; the favour the law owes him; the world time the stocks let him out at, null while they do not hold him; and each edict he has a licence for now, by its ID, with the world time that ends at.",
            probe,
        );
    }
}

/// The `edicts` kind's load check: the act an `acts` entry, a counter
/// named, a penance that takes something, a `state` with the hours in which
/// it is one offence, and a licence that costs and lasts, so `tungsten
/// check` names an edict that could judge or cost nothing.
fn check(edict: &Edict, world: &World) -> Result<(), MissingAsset> {
    let data = world.get_resource::<DataRegistry>();
    let act = edict.act.as_str();
    if data.is_none_or(|data| !data.ids("acts").any(|id| id == act)) {
        return Err(MissingAsset::new("act", "acts entry", act));
    }
    if edict.counter.is_empty() {
        return Err(MissingAsset::new("counter", "counter's name", ""));
    }
    let over = |hours: f64| hours.is_finite() && hours > 0.0;
    if edict.every.is_some_and(|every| !over(every))
        || (edict.state.is_some() && edict.every.is_none())
    {
        return Err(MissingAsset::new("every", "hours over 0 for", act));
    }
    if edict.heresy < 0 {
        return Err(MissingAsset::new("heresy", "amount of 0 or more for", act));
    }
    if edict
        .licence
        .is_some_and(|licence| licence.favour <= 0 || !over(licence.hours))
    {
        return Err(MissingAsset::new(
            "licence",
            "price and hours over 0 for",
            act,
        ));
    }
    let idle = |penance: &&Penance| !penance.delta.is_finite() || penance.delta == 0.0;
    if let Some(penance) = edict.penance.iter().find(idle) {
        let stat = penance.stat.as_str();
        return Err(MissingAsset::new("penance.delta", "amount on", stat));
    }
    Ok(())
}

/// The clock's now.
fn now(world: &World) -> u64 {
    world.get_resource::<SimClock>().map_or(0, SimClock::now)
}

/// `hours` world hours, in world milliseconds.
fn hours(world: &World, hours: f64) -> u64 {
    (hours * graft::hour_ms(world)).round() as u64
}

/// The parish's edicts, by ID.
pub fn edicts(world: &World) -> impl Iterator<Item = (&str, &Edict)> {
    let data = world.get_resource::<DataRegistry>().into_iter();
    data.flat_map(|data| data.entries::<Edict>())
}

/// The edict `id`.
#[must_use]
pub fn edict<'w>(world: &'w World, id: &str) -> Option<&'w Edict> {
    world.get_resource::<DataRegistry>()?.get::<Edict>(id)
}

/// The offence of the edict `id` in its own words, `the rite`; the ID
/// itself where the data has lost it.
#[must_use]
pub fn offence<'w>(world: &'w World, id: &'w str) -> &'w str {
    edict(world, id).map_or(id, |edict| &edict.words.offence)
}

/// The game flag the edict `id` stands by.
#[must_use]
pub fn flag(id: &str) -> String {
    format!("{EDICT}.{id}")
}

/// Whether the edict `id` is in force.
#[must_use]
pub fn in_force(world: &World, id: &str) -> bool {
    let flags = world.get_resource::<Flags>();
    flags.is_some_and(|flags| flags.has(&flag(id)))
}

/// The last coming of the edict `id` in the annals; `None` where they hold
/// none.
fn came<'w>(world: &'w World, id: &str) -> Option<&'w annals::Event> {
    let came = flag(id);
    let annals = world.get_resource::<Annals>()?;
    let comings = annals.of(Kind::Edict).filter(|event| event.detail == came);
    comings.last()
}

/// The world time the edict `id` last came at, by the annals; `None` where
/// they hold no coming of it.
#[must_use]
pub fn since(world: &World, id: &str) -> Option<u64> {
    came(world, id).map(|event| event.at)
}

/// Sets the flag of the edict `id` to `stands` at world time `at`, and
/// records it, its cause the district's discord now. False, nothing
/// changed, where it stood so.
fn set(world: &mut World, id: &str, stands: bool, at: u64) -> bool {
    let flags = world.get_resource_mut::<Flags>();
    if !flags.is_some_and(|flags| flags.set(&flag(id), stands)) {
        return false;
    }
    let level = spiral::discord(world).unwrap_or(0.0);
    let subject = annals::Subject {
        name: annals::word(world, SUBJECT),
        id: None,
    };
    let cause = Cause::amount(annals::word(world, spiral::BY_DISCORD), level);
    let draft = Draft {
        at,
        kind: Kind::Edict,
        subject,
        detail: format!("{}.{id}", if stands { EDICT } else { REPEAL }),
        causes: vec![cause],
        public: true,
        act: None,
    };
    annals::record(world, draft);
    true
}

/// Puts the edict `id` in force from world time `at`: an act from before it
/// is never judged by it. False for no such edict, and for one in force.
pub fn enact(world: &mut World, id: &str, at: u64) -> bool {
    edict(world, id).is_some() && set(world, id, true, at)
}

/// Lifts the edict `id` at world time `at`: each offence of it that
/// nothing has answered is, with no penance, whoever's it is. The heresy it
/// left stays. False for one not in force.
pub fn repeal(world: &mut World, id: &str, at: u64) -> bool {
    if !set(world, id, false, at) {
        return false;
    }
    let open = |kept: &Offence| kept.edict == id && kept.answered.is_none();
    let owing: Vec<(Entity, Offences)> = world
        .query::<(Entity, &Offences)>()
        .filter(|(_, offences)| offences.kept.iter().any(open))
        .map(|(offender, offences)| (offender, offences.clone()))
        .collect();
    for (offender, mut offences) in owing {
        for offence in offences.kept.iter_mut().filter(|kept| open(kept)) {
            offence.answered = Some(at);
        }
        keep(world, offender, offences);
    }
    true
}

/// Starts a run's law: no edict in force. A continue's restore then puts
/// the save's flags over it.
pub fn begin_run(world: &mut World) {
    let every: Vec<String> = edicts(world).map(|(id, _)| flag(id)).collect();
    if let Some(flags) = world.get_resource_mut::<Flags>() {
        for flag in every {
            flags.set(&flag, false);
        }
    }
}

/// Who the law judges: the Sexton and each townsperson.
pub fn bodies(world: &World) -> Vec<Entity> {
    let people = people::people(world).into_iter().map(|(_, person)| person);
    sexton::entity(world).into_iter().chain(people).collect()
}

/// Whether the law lets one be, at world time `at`, for what `edict` is on: one
/// with a licence for it, and one who has confessed it; and for what they are
/// and do not do, one it holds, and one it has just let out of the stocks, who
/// has to get home.
fn lets(world: &World, (id, edict): (&str, &Edict), who: Entity, at: u64) -> bool {
    let stocks = || edict.state.is_some() && stocks::lately(world, who, at);
    let confessed = || confession::confessed(world, edict, who, at);
    licensed(world, id, who, at).is_some() || confessed() || stocks()
}

/// Whether what was done at world times `a` and `b` is one thing to `edict`: in
/// the hours it counts one offence in, or for one with none in the same step.
fn one(world: &World, edict: &Edict, a: u64, b: u64) -> bool {
    let apart = a.abs_diff(b);
    let step = world.get_resource::<SimClock>();
    let step = step.map_or(0, SimClock::step_ms);
    edict
        .every
        .map_or_else(|| apart <= step, |every| apart < hours(world, every))
}

/// Whom the Sexton can go to with what he has for the law: the nearest of its
/// Wardens who sees him near, and else the [`prior`].
#[must_use]
pub fn near(world: &World) -> Option<Entity> {
    report::near(world).or_else(|| prior::near(world))
}

/// When the licence of `who`'s that runs at world time `at` for the edict `id`
/// ends; `None` with none.
#[must_use]
pub fn licensed(world: &World, id: &str, who: Entity, at: u64) -> Option<u64> {
    let licences = world.get::<Licences>(who).into_iter();
    let mut licences = licences.flat_map(|Licences(licences)| licences);
    let runs = |held: &&Licensed| held.edict == id && (held.from..held.until).contains(&at);
    licences.find(runs).map(|held| held.until)
}

/// The licence the edict `id` sells, and whether the Sexton can buy it now, or
/// the parish's word for why he cannot. `None` for one that sells none.
#[must_use]
pub fn sells(world: &World, id: &str) -> Option<(Licence, Result<(), &'static str>)> {
    let licence = edict(world, id)?.licence?;
    let him = sexton::entity(world);
    let counters = him.and_then(|him| world.get::<Counters>(him));
    let favour = counters.map_or(0, |counters| counters.get(report::FAVOUR));
    let held = him.and_then(|him| licensed(world, id, him, now(world)));
    let may = match () {
        () if held.is_some() => Err(LICENSED),
        () if !in_force(world, id) => Err(IDLE),
        () if favour < licence.favour => Err(SHORT),
        () => near(world).map(|_| ()).ok_or(report::NO_LAW),
    };
    Some((licence, may))
}

/// Buys the Sexton a licence for what the edict `id` forbids, from now and for
/// its hours: its price is off the favour the law owes him. False where
/// [`sells`] says he cannot. What was done before it, it says nothing of.
pub fn buy(world: &mut World, id: &str) -> bool {
    let sold = sells(world, id).and_then(|(licence, may)| may.ok().map(|()| licence));
    let (Some(him), Some(licence)) = (sexton::entity(world), sold) else {
        return false;
    };
    let from = now(world);
    let mut licences = world.get::<Licences>(him).cloned().unwrap_or_default();
    let forgotten = from.saturating_sub(hours(world, KEPT));
    licences.0.retain(|held| held.until >= forgotten);
    licences.0.push(Licensed {
        edict: id.to_owned(),
        from,
        until: from + hours(world, licence.hours),
    });
    world.insert(him, licences);
    if let Some(counters) = world.get_mut::<Counters>(him) {
        counters.add(report::FAVOUR, -licence.favour);
    }
    true
}

/// Makes the act `act` by `actor`, against `victim` where it has one: each
/// act the game's own Rust makes, whoever does it. Its witnesses are found at
/// the kit's next pass. One of the Sexton's is a deed of his, seen or not
/// ([`note`]). False for an act the data lacks, and for a state seen that the
/// law [`lets`] them be for.
pub fn act(world: &mut World, act: &str, actor: Entity, victim: Option<Entity>) -> bool {
    let now = now(world);
    let state = |edict: &Edict| edict.act == act && edict.state.is_some();
    if edicts(world).any(|edict| state(edict.1) && lets(world, edict, actor, now)) {
        return false;
    }
    let made = make_act(world, act, actor, victim);
    if made && Some(actor) == sexton::entity(world) {
        let of = victim.and_then(|victim| whose(world, victim));
        note(world, act, of);
    }
    made
}

/// Keeps `act` among his [`Deeds`], done now, `of` whom: one that some edict
/// names, in force or not. What each such edict counts once in its hours is
/// one deed in them, and none where he has confessed it since.
pub fn note(world: &mut World, act: &str, of: Option<String>) {
    let Some(him) = sexton::entity(world) else {
        return;
    };
    let mut deeds = world.get::<Deeds>(him).cloned().unwrap_or_default();
    let now = now(world);
    let last = deeds.0.iter().rev().find(|deed| deed.act == act);
    let since = last.map(|deed| now.abs_diff(deed.at));
    let anew = |edict: &Edict| {
        let every = edict.every.map(|every| hours(world, every));
        let later = every.zip(since).is_none_or(|(every, since)| since >= every);
        later && !confession::confessed(world, edict, him, now)
    };
    if !edicts(world).any(|(_, edict)| edict.act == act && anew(edict)) {
        return;
    }
    let act = act.to_owned();
    deeds.0.push(Deed { act, at: now, of });
    if deeds.0.len() > MOST_DEEDS {
        deeds.0.remove(0);
    }
    world.insert(him, deeds);
}

/// The world time an act was made at: the kit's, or the clock's now.
fn made_at(world: &World, seen: &Witnessed) -> u64 {
    seen.world.unwrap_or_else(|| now(world))
}

/// `law_hear`, each step after the kit's relations and what was told in it:
/// each witnessing sent since the last, a confrontation's to [`answer`], an
/// arrest's to [`stocks::arrest`] and any other to [`judge`]; and what a
/// townsperson or he has of it, [`report::learn`] keeps, and [`prior::learn`]
/// what the Prior has, and [`eye::note`] what he saw them see of him.
pub fn hear(world: &mut World, seen: &mut EventCursor<Witnessed>, waits: &mut eye::Waits) {
    let Some(queue) = world.get_resource::<EventQueue<Witnessed>>() else {
        return;
    };
    let heard: Vec<Witnessed> = seen.read(queue).cloned().collect();
    for witnessed in &heard {
        match witnessed.act.as_str() {
            CONFRONTED => answer(world, witnessed),
            stocks::ARRESTED => stocks::arrest(world, witnessed),
            _ => judge(world, witnessed),
        }
        report::learn(world, witnessed);
        prior::learn(world, witnessed);
    }
    eye::note(world, &heard, waits);
}

/// Writes `offences` to `actor`, those answered and [`KEPT`] hours old left
/// out, the oldest answered going first past [`MOST`], and sets each counter
/// they name to the offences kept on it that nothing has answered: the
/// counter an advert reads never outruns what a confrontation can answer.
fn keep(world: &mut World, actor: Entity, mut offences: Offences) {
    let named: Vec<String> = offences
        .kept
        .iter()
        .map(|kept| kept.counter.clone())
        .collect();
    let forgotten = now(world).saturating_sub(hours(world, KEPT));
    let stands = |kept: &Offence| kept.answered.is_none() || kept.at >= forgotten;
    offences.kept.retain(stands);
    while offences.kept.len() > MOST {
        let answered = |kept: &Offence| kept.answered.is_some();
        let oldest = offences.kept.iter().position(answered);
        offences.kept.remove(oldest.unwrap_or(0));
    }
    let mut counters = world.get::<Counters>(actor).cloned().unwrap_or_default();
    for counter in &named {
        let open = |kept: &&Offence| kept.counter == *counter && kept.answered.is_none();
        let standing = offences.kept.iter().filter(open).count();
        counters.set(counter, standing as i64);
    }
    world.insert(actor, counters);
    world.insert(actor, offences);
}

/// An edict in force: its ID, what it says and the world time it last came at,
/// read once for all the acts it is asked of.
struct Standing<'w> {
    id: &'w str,
    edict: &'w Edict,
    since: Option<u64>,
}

impl<'w> Standing<'w> {
    /// The edict `id` while it is in force.
    fn of(world: &'w World, (id, edict): (&'w str, &'w Edict)) -> Option<Self> {
        let since = || since(world, id);
        in_force(world, id).then(|| Self {
            id,
            edict,
            since: since(),
        })
    }

    /// Whether it has `act`, made by `actor` at world time `at`, to judge
    /// once `witness` knows of it: it forbids that act, is in force since
    /// before it was made, [`lets`] nobody be for it, and nothing narrows it
    /// here.
    fn forbids(
        &self,
        world: &World,
        (act, at): (&str, u64),
        actor: Entity,
        witness: Entity,
    ) -> bool {
        let narrowed =
            |when: &tungsten::kit::Condition| !when.holds(world, Some(actor), Some(witness));
        self.edict.act == act
            && self.since.is_none_or(|since| since <= at)
            && !lets(world, (self.id, self.edict), actor, at)
            && !self.edict.when.as_ref().is_some_and(narrowed)
    }

    /// Whether `act` at world time `at` is one of `offences` already: the act
    /// itself, or one so near it that in the edict's own hours the two are
    /// one.
    fn counts(&self, world: &World, offences: &Offences, (act, at): (&str, u64)) -> bool {
        let every = self.edict.every.map(|every| hours(world, every));
        let same = |kept: &Offence| match every {
            Some(every) => kept.at.abs_diff(at) < every,
            None => kept.act == act && kept.at == at,
        };
        let mut kept = offences.kept.iter();
        kept.any(|kept| kept.edict == self.id && same(kept))
    }
}

/// The edicts in force.
fn standing(world: &World) -> Vec<Standing<'_>> {
    let standing = edicts(world).filter_map(|edict| Standing::of(world, edict));
    standing.collect()
}

/// Whether the edict `id` has `act`, made by `actor` at world time `at`, to
/// judge once `witness` knows of it ([`Standing::forbids`]).
fn forbids(
    world: &World,
    edict: (&str, &Edict),
    act: (&str, u64),
    actor: Entity,
    witness: Entity,
) -> bool {
    let standing = Standing::of(world, edict);
    standing.is_some_and(|edict| edict.forbids(world, act, actor, witness))
}

/// The world time of the act last judged of `offences` against the edict
/// `id`, answered or not; `None` with none.
fn judged(offences: Option<&Offences>, id: &str) -> Option<u64> {
    let kept = offences.into_iter().flat_map(|offences| &offences.kept);
    let of = kept.filter(|kept| kept.edict == id);
    of.map(|kept| kept.at).max()
}

/// Judges an act the law witnessed, seen or told: for each edict in force
/// that forbids it, the act kept in the actor's [`Offences`], so one more on
/// their counter, and the edict's heresy on theirs. Once an act, by the
/// world time it was made at, and once in the edict's own hours, by the
/// acts' times, whoever brought it. One the Sexton told of is a [`FAVOUR`] to
/// him, once an act and whoever carried it the last of the way. Where it was
/// done is where the law looks for them, one more offence or not, until it
/// knows of a later place ([`search::word`]). Nothing for a witness who is not
/// the law's.
///
/// [`FAVOUR`]: report::FAVOUR
pub fn judge(world: &mut World, seen: &Witnessed) {
    let law = world.get::<Tags>(seen.witness);
    if !law.is_some_and(|tags| tags.has(LAW)) || !world.is_alive(seen.actor) {
        return;
    }
    let at = made_at(world, seen);
    let act = (seen.act.as_str(), at);
    let mut offences = world
        .get::<Offences>(seen.actor)
        .cloned()
        .unwrap_or_default();
    let mut broken = standing(world);
    broken.retain(|edict| edict.forbids(world, act, seen.actor, seen.witness));
    if broken.is_empty() {
        return;
    }
    broken.retain(|edict| !edict.counts(world, &offences, act));
    let teller = seen.teller.filter(|_| seen.told);
    let by = teller.map(|teller| match prior::entity(world) {
        Some(prior) if prior == teller => annals::word(world, prior::SUBJECT),
        _ => annals::subject(world, teller).name,
    });
    let judged: Vec<(Offence, i64)> = broken
        .iter()
        .map(|Standing { id, edict, .. }| {
            let offence = Offence {
                edict: (*id).to_owned(),
                counter: edict.counter.clone(),
                act: seen.act.clone(),
                at,
                told: seen.told,
                by: by.clone(),
                answered: None,
            };
            (offence, edict.heresy)
        })
        .collect();
    search::word(world, seen.actor, seen.point, at);
    if judged.is_empty() {
        return;
    }
    let heresy = judged.iter().map(|(_, heresy)| heresy).sum();
    let judged = judged.into_iter().map(|(offence, _)| offence);
    offences.kept.extend(judged);
    keep(world, seen.actor, offences);
    let counters = world.get_mut::<Counters>(seen.actor);
    counters.expect("kept").add(HERESY, heresy);
    report::favour(world, seen.number);
}

/// Whom an act of the law's own was done to: who saw it, where the actor holds
/// a place at their `advert`. `None` for anyone else who saw or was told of it.
fn done_to(world: &World, seen: &Witnessed, advert: &str) -> Option<Entity> {
    let held = reservation_of(world, seen.actor).filter(|_| !seen.told)?;
    (held.advert() == advert && held.object() == seen.witness).then_some(seen.witness)
}

/// What brought the law to `offence` of `subject`'s, as causes: the offence,
/// with the event it came of, and how the law knew, with whoever told it.
/// `None` for one whose edict the data has lost.
fn brought(world: &World, subject: &annals::Subject, offence: &Offence) -> Option<Vec<Cause>> {
    let words = &edict(world, &offence.edict)?.words;
    let how = match (offence.told, &offence.by) {
        (false, _) => words.seen.clone(),
        (true, None) => words.told.clone(),
        (true, Some(by)) => format!("{} {} {by}", words.told, annals::word(world, BY)),
    };
    let done = Cause {
        word: words.offence.clone(),
        amount: None,
        event: cited(world, subject, offence),
    };
    Some(vec![done, Cause::word(how)])
}

/// Answers a confrontation its victim witnessed ([`done_to`]). Their oldest
/// offence not yet answered is, at the act's world time: off its counter, the
/// edict's
/// penance on each stat they simulate, by the sim's delta, and the
/// `confrontation` in the annals, its causes the offence and how the law
/// came by it. Once a confrontation: a second witnessing of it, or one
/// with no offence left, changes nothing. An edict the data has lost
/// costs nothing and records nothing, its offence answered all the same.
pub fn answer(world: &mut World, seen: &Witnessed) {
    let Some(offender) = done_to(world, seen, CONFRONT) else {
        return;
    };
    let at = made_at(world, seen);
    let Some(mut offences) = world.get::<Offences>(offender).cloned() else {
        return;
    };
    if offences.confronted == Some(at) {
        return;
    }
    let open = |kept: &&mut Offence| kept.answered.is_none();
    let Some(offence) = offences.kept.iter_mut().find(open) else {
        return;
    };
    offence.answered = Some(at);
    let offence = offence.clone();
    offences.confronted = Some(at);
    keep(world, offender, offences);
    let Some(edict) = edict(world, &offence.edict).cloned() else {
        log::warn!("No edict `{}` for an offence it judged", offence.edict);
        return;
    };
    for penance in &edict.penance {
        annals::delta(world, offender, &penance.stat, penance.delta, PENANCE);
    }
    let subject = annals::subject(world, offender);
    let causes = brought(world, &subject, &offence).unwrap_or_default();
    let draft = Draft {
        at,
        kind: Kind::Confrontation,
        subject,
        detail: format!("{CONFRONTED}.{}", offence.edict),
        causes,
        public: true,
        act: Some(ActRef {
            id: CONFRONTED.to_owned(),
            at,
        }),
    };
    annals::record(world, draft);
}

/// The event an `offence` of `subject`'s came of: their own that keeps its
/// act; or for the marks, which are seen for as long as they show, their
/// coming to them before it; or the one he has of such an act of theirs that
/// day ([`report::entry`]).
fn cited(world: &World, subject: &annals::Subject, offence: &Offence) -> Option<u32> {
    let act = ActRef {
        id: offence.act.clone(),
        at: offence.at,
    };
    let annals = world.get_resource::<Annals>()?;
    let own =
        |event: &&annals::Event| event.subject == *subject && event.act.as_ref() == Some(&act);
    let kept = annals.events.iter().find(own).map(|event| event.id);
    let marks =
        || (offence.act == stages::MARKS_ACT).then(|| stages::marked(world, subject, offence.at));
    let theirs = || report::entry(world, subject, &offence.edict, offence.at);
    kept.or_else(|| marks().flatten()).or_else(theirs)
}

/// `law_round`, each step: once every lamp of the beat is walked, each is
/// unwalked again but the one a walker of the law's stands at, so the
/// round starts from the next.
pub fn round(world: &mut World) {
    let lamps: Vec<Entity> = world
        .query::<(Entity, &Tags, &SmartObject)>()
        .filter(|(_, tags, smart)| tags.has(parish::LAMP) && smart.advert(BEAT).is_some())
        .map(|(lamp, ..)| lamp)
        .collect();
    let walked = |lamp: &Entity| {
        let counters = world.get::<Counters>(*lamp);
        counters.is_some_and(|counters| counters.get(WALKED) > 0)
    };
    if lamps.is_empty() || !lamps.iter().all(walked) {
        return;
    }
    let stood: Vec<Entity> = world
        .query::<(Entity, &Tags)>()
        .filter(|(_, tags)| tags.has(LAW))
        .filter_map(|(walker, _)| reservation_of(world, walker))
        .map(|held| held.object())
        .collect();
    for lamp in lamps {
        if !stood.contains(&lamp)
            && let Some(counters) = world.get_mut::<Counters>(lamp)
        {
            counters.set(WALKED, 0);
        }
    }
}

/// The [`PROBE`] probe's value: `{in_force, offences, heresy, favour, held,
/// licences}`.
///
/// # Errors
///
/// None; a World with no run reads none.
pub fn probe(world: &World, _: &Value) -> Result<Value, String> {
    let stands = |id: &str| match in_force(world, id) {
        true => Value::from(since(world, id).unwrap_or(0)),
        false => Value::Null,
    };
    let in_force: Value = edicts(world).map(|(id, _)| (id, stands(id))).collect();
    let him = sexton::entity(world);
    let offences = him.and_then(|him| world.get::<Offences>(him));
    let kept = offences.into_iter().flat_map(|offences| &offences.kept);
    let open = kept.filter(|kept| kept.answered.is_none()).count();
    let counters = him.and_then(|him| world.get::<Counters>(him));
    let count = |name: &str| counters.map_or(0, |counters| counters.get(name));
    let held = him.and_then(|him| world.get::<Held>(him));
    let held = held.map(|held| held.until);
    let ends = |id: &str| him.and_then(|him| licensed(world, id, him, now(world)));
    let licences = edicts(world).filter_map(|(id, _)| Some((id, Value::from(ends(id)?))));
    Ok(Value::from_iter([
        ("in_force", in_force),
        ("offences", Value::from(open)),
        ("heresy", Value::from(count(HERESY))),
        ("favour", Value::from(count(report::FAVOUR))),
        ("held", Value::from(held)),
        ("licences", licences.collect()),
    ]))
}
