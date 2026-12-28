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
//! He knows no more than he saw or was told, so to act on an offender he has
//! to see them, and else looks for them where the law last knew them to be
//! ([`search`]). One with too much against them is not confronted but
//! arrested, and stands in the [`stocks`].

pub mod components;
pub mod owned;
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
    Counters, Damaged, Flags, PERCEIVE, Phase, RELATIONS, SmartObject, Tags, Witnessed,
    ensure_phases, make_act, reservation_of,
};

pub use components::{
    Deed, Deeds, Edict, EdictWords, Held, Licence, Offence, Offences, Penance, Sought, Stay,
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

/// The parish's word for a penance as the cause of what it takes.
pub const PENANCE: &str = "cause.penance";

/// The names a save holds [`Offences`], [`Deeds`], [`Sought`] and [`Held`]
/// under.
pub const SAVED: &str = "offences";
pub const DEEDS: &str = "deeds";
pub const SOUGHT: &str = "sought";
pub const HELD: &str = "held";

/// The script probe that reads the law.
pub const PROBE: &str = "law";

/// The systems' names in the schedule.
pub const HEAR: &str = "law_hear";
pub const ROUND: &str = "law_round";
pub const WATCH: &str = "law_watch";
pub const OWNED: &str = "law_owned";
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

/// Registers the `edicts` kind with its load check, the `owned` and `stocks`
/// scene components with theirs, and what the law keeps of one as saved
/// components, and adds to the tick phase [`watch::watch`] before the
/// kit's relations, which find the witnesses of what it makes in the same
/// step, [`hear`] after them, which send the step's witnessings,
/// [`search::look`] after it and everyone's looks, [`stocks::release`] and
/// [`round`]; to the react phase [`owned::owned`]; and to the frame's update
/// [`stocks::stand`], ahead of the sleep, the slab and the gate, since whom
/// the law holds none of them has. And the `enact` and `repeal` script
/// actions with the [`PROBE`] probe.
pub struct LawPlugin;

impl Plugin for LawPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_data_kind_with_assets(KIND, check);
        world.register_saved::<Offences>(SAVED);
        world.register_saved::<Deeds>(DEEDS);
        world.register_saved::<Sought>(SOUGHT);
        world.register_saved::<Held>(HELD);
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
        world.register_event::<Witnessed>();
        let mut last = watch::Last::default();
        let watch = system(WATCH, move |world: &mut World| {
            watch::watch(world, &mut last);
        });
        let watch = Phase::Tick.join(watch).before(RELATIONS);
        schedule.add(Phase::Tick.stage(), watch);
        let mut seen = EventCursor::<Witnessed>::new();
        let hear = system(HEAR, move |world: &mut World| hear(world, &mut seen));
        schedule.add(Phase::Tick.stage(), Phase::Tick.join(hear).after(RELATIONS));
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
            "The law: `{in_force, offences, heresy, held}`, each edict by its ID with the world time it came at, null for one not in force; how many offences of his nothing has answered; the heresy that stands against him; and the world time the stocks let him out at, null while they do not hold him.",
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

/// The world time the edict `id` last came at, by the annals; `None` where
/// they hold no coming of it.
#[must_use]
pub fn since(world: &World, id: &str) -> Option<u64> {
    let came = flag(id);
    let annals = world.get_resource::<Annals>()?;
    let comings = annals.of(Kind::Edict).filter(|event| event.detail == came);
    comings.last().map(|event| event.at)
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
fn bodies(world: &World) -> Vec<Entity> {
    let people = people::people(world).into_iter().map(|(_, person)| person);
    sexton::entity(world).into_iter().chain(people).collect()
}

/// Whether the law lets one be, at world time `at`, for what they are and do
/// not do, which `edict` is on: one it holds, and one it has just let out of
/// the stocks, who has to get home.
fn lets(world: &World, edict: &Edict, who: Entity, at: u64) -> bool {
    edict.state.is_some() && stocks::lately(world, who, at)
}

/// Makes the act `act` by `actor`, against `victim` where it has one: each
/// act the game's own Rust makes, whoever does it. Its witnesses are found at
/// the kit's next pass. One of the Sexton's is a deed of his, seen or not
/// ([`note`]). False for an act the data lacks, and for one the law
/// [`lets`] them be for.
pub fn act(world: &mut World, act: &str, actor: Entity, victim: Option<Entity>) -> bool {
    let now = now(world);
    if edicts(world).any(|(_, edict)| edict.act == act && lets(world, edict, actor, now)) {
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
/// one deed in them.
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
        every.zip(since).is_none_or(|(every, since)| since >= every)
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

/// `law_hear`, each step after the kit's relations: each witnessing sent
/// since the last, a confrontation's to [`answer`], an arrest's to
/// [`stocks::arrest`] and any other to [`judge`].
pub fn hear(world: &mut World, seen: &mut EventCursor<Witnessed>) {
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
    }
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

/// Whether the edict `id` has `act`, made by `actor` at world time `at`, to
/// judge once `witness` knows of it: it forbids that act, is in force since
/// before it was made, [`lets`] nobody be for it, and nothing narrows it here.
fn forbids(
    world: &World,
    (id, edict): (&str, &Edict),
    (act, at): (&str, u64),
    actor: Entity,
    witness: Entity,
) -> bool {
    let narrowed = |when: &tungsten::kit::Condition| !when.holds(world, Some(actor), Some(witness));
    edict.act == act
        && in_force(world, id)
        && since(world, id).is_none_or(|since| since <= at)
        && !lets(world, edict, actor, at)
        && !edict.when.as_ref().is_some_and(narrowed)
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
/// acts' times, whoever brought it. Where it was done is where the law looks
/// for them, one more offence or not, until it knows of a later place
/// ([`search::word`]). Nothing for a witness who is not the law's.
pub fn judge(world: &mut World, seen: &Witnessed) {
    let law = world.get::<Tags>(seen.witness);
    if !law.is_some_and(|tags| tags.has(LAW)) || !world.is_alive(seen.actor) {
        return;
    }
    let at = made_at(world, seen);
    let act = (seen.act.as_str(), at);
    let broken: Vec<(String, Edict)> = edicts(world)
        .filter(|&edict| forbids(world, edict, act, seen.actor, seen.witness))
        .map(|(id, edict)| (id.to_owned(), edict.clone()))
        .collect();
    if !broken.is_empty() {
        search::word(world, seen.actor, seen.point, at);
    }
    for (id, edict) in broken {
        let every = edict.every.map(|every| hours(world, every));
        let mut offences = world
            .get::<Offences>(seen.actor)
            .cloned()
            .unwrap_or_default();
        let kept = |kept: &Offence| {
            let same = match every {
                Some(every) => kept.at.abs_diff(at) < every,
                None => kept.act == seen.act && kept.at == at,
            };
            kept.edict == id && same
        };
        if offences.kept.iter().any(kept) {
            continue;
        }
        offences.kept.push(Offence {
            edict: id,
            counter: edict.counter,
            act: seen.act.clone(),
            at,
            told: seen.told,
            answered: None,
        });
        keep(world, seen.actor, offences);
        let counters = world.get_mut::<Counters>(seen.actor);
        counters.expect("kept").add(HERESY, edict.heresy);
    }
}

/// Whom an act of the law's own was done to: who saw it, where the actor holds
/// a place at their `advert`. `None` for anyone else who saw or was told of it.
fn done_to(world: &World, seen: &Witnessed, advert: &str) -> Option<Entity> {
    let held = reservation_of(world, seen.actor).filter(|_| !seen.told)?;
    (held.advert() == advert && held.object() == seen.witness).then_some(seen.witness)
}

/// What brought the law to `offence` of `subject`'s, as causes: the offence,
/// with the event it came of, and how the law knew. `None` for one whose edict
/// the data has lost.
fn brought(world: &World, subject: &annals::Subject, offence: &Offence) -> Option<Vec<Cause>> {
    let words = &edict(world, &offence.edict)?.words;
    let how = if offence.told {
        &words.told
    } else {
        &words.seen
    };
    let done = Cause {
        word: words.offence.clone(),
        amount: None,
        event: cited(world, subject, offence),
    };
    Some(vec![done, Cause::word(how.clone())])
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
/// act, or for the marks, which are seen for as long as they show, their
/// coming to them before it.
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
    kept.or_else(|| marks().flatten())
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

/// The [`PROBE`] probe's value: `{in_force, offences, heresy, held}`.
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
    let heresy = counters.map_or(0, |counters| counters.get(HERESY));
    let held = him.and_then(|him| world.get::<Held>(him));
    let held = held.map(|held| held.until);
    Ok(Value::from_iter([
        ("in_force", in_force),
        ("offences", Value::from(open)),
        ("heresy", Value::from(heresy)),
        ("held", Value::from(held)),
    ]))
}
