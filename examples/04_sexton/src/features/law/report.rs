//! What the law is told (SX35). It hears nothing from standing near: somebody
//! comes to a Warden and says it.
//!
//! A townsperson remembers an act for a day and the Sexton for ten, by the
//! kit's own records, which are closed to a game: [`learn`] keeps each act's
//! number beside them, in the saved [`Known`], as long as the kit does.
//!
//! One who knows of an act that an edict in force forbids and nothing has
//! judged, by somebody they think as little of as their faction's `report`,
//! is bound to tell. So is one who holds the Sexton hostile and has nothing
//! true to say: once a day they make something up. The [`Bound`] carry the tag
//! [`BOUND`], which opens a Warden's advert [`ADVERT`] to them, and their mind
//! takes it over their work and under a need. Once its cue has them say it,
//! [`report`] tells the Warden they stand by. He cannot know a lie from a true
//! word, and nor can the law: the two are judged alike.
//!
//! The Sexton tells from the notebook, to a Warden or the Prior by him
//! ([`super::near`]): his [`deed`] names the newest act of somebody's that the
//! law has yet to judge, and one it judges after is a [`favour`] to him.

use tungsten::core::save::Saved;
use tungsten::core::{Entity, Time, Vec2, World};
use tungsten::kit::sim::SimClock;
use tungsten::kit::{
    Counters, NavGoal, Navigator, Perception, Relations, SmartObject, Tags, Witnessed, add_opinion,
    centre_of, hostile, navigate, opinion, reservation_of, tell, tell_lie,
};

use super::{Held, Known, KnownAct, LAW, Offences, Standing};
use super::{bodies, came, hours, made_at, now, standing};
use crate::features::annals::{self, ActRef, Annals, Cause, Draft, Kind, Subject};
use crate::features::parish::components::LawRule;
use crate::features::parish::{self, Parish};
use crate::features::people::{self, Townsperson};
use crate::features::{sexton, stages};

/// The tag of one with something to tell, and a Warden's advert it opens.
pub const BOUND: &str = "law.report";
pub const ADVERT: &str = "report";

/// The counter that behaviour's cue sets once its user has said it, and the
/// two it stands at: said, and heard.
pub const TELLING: &str = "telling";
const SAID: i64 = 1;
const HEARD: i64 = 2;

/// The counter of what the law owes the Sexton for what he told it.
pub const FAVOUR: &str = "favour";

/// What he does at the engine that wins an opinion back: he prayed there, or
/// fed or mended it; and the tags of its adverts for the two. Neither is an
/// act of the kit's: each witness of one chooses anew what to do, and keeps it
/// in the place of an offence they saw.
pub const PRAYED: &str = "prayed";
pub const SERVED: &str = "served";
const RITE: &str = "activity.rite";
const WORK: &str = "advert.work";

/// The parish's words for why he cannot tell.
pub const NO_LAW: &str = "deed.no_law";
pub const TOLD: &str = "deed.told";

/// What an entry on an act of another's begins with, before its edict.
pub const ACT: &str = "act";

/// The game seconds between two looks for who is bound, and how far a Warden
/// has walked on, in pixels, before whoever comes to him turns after him.
const LOOK: f32 = 0.5;
const REAIM: f32 = 8.0;

/// Who has something to tell, as [`report`] last found them, the game seconds
/// since, and the world time of the step before.
#[derive(Debug, Default)]
pub struct Bound {
    who: Vec<Entity>,
    since: f32,
    at: u64,
}

/// On the Sexton, what he has just said he will tell: each act's number, and
/// the Warden or the Prior who stands by. The world stands still under the page
/// he says it on, so the next step tells it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Asked(Vec<(u64, Entity)>);

/// Which of [`PRAYED`] and [`SERVED`] `who` is at, by the place they hold at the
/// engine.
fn serving(world: &World, who: Entity) -> Option<&'static str> {
    let held = reservation_of(world, who)?;
    let smart = world.get::<SmartObject>(held.object())?;
    let tags = smart.advert(held.advert())?.tags();
    let tagged = |tag: &str| tags.iter().any(|it| it == tag);
    let kind = match () {
        () if tagged(RITE) => PRAYED,
        () if tagged(WORK) => SERVED,
        () => return None,
    };
    (parish::engine(world) == Some(held.object())).then_some(kind)
}

/// The time `who` remembers an act for, as the kit keeps them; `None` for ever.
fn remembers(world: &World, who: Entity) -> Option<u64> {
    let keep = world.get::<Relations>(who)?.keep()?;
    Some(hours(world, f64::from(keep)))
}

/// What `who` knows of what others did.
fn known(world: &World, who: Entity) -> Known {
    world.get::<Known>(who).cloned().unwrap_or_default()
}

/// What a witnessing leaves with its witness, a townsperson or the Sexton: its
/// act by number, as the kit keeps it, those past its hours forgotten and the
/// oldest going first past its count. A kind one a townsperson saw wins some of
/// their opinion ([`win`]), and one he learns of that an edict names has its
/// event in the annals ([`record`]). Nothing for him of one he neither saw nor
/// was told of: he does not know who it was.
pub fn learn(world: &mut World, seen: &Witnessed) {
    let who = seen.witness;
    let his = sexton::entity(world) == Some(who);
    let tags = world.get::<Tags>(who);
    let town = tags.is_some_and(|tags| tags.has(people::TEAM));
    let by = world.get::<Saved>(seen.actor).map(|saved| saved.id().0);
    let relations = world.get::<Relations>(who);
    let most = relations.map(|relations| usize::from(relations.acts()));
    let (Some(by), Some(most)) = (by, most) else {
        return;
    };
    if !(town || his && (seen.told || seen.saw)) {
        return;
    }
    let (at, now) = (made_at(world, seen), now(world));
    let mut known = known(world, who);
    if let Some(keep) = remembers(world, who) {
        known.acts.retain(|act| now.saturating_sub(act.at) < keep);
    }
    known.acts.push(KnownAct {
        number: seen.number,
        act: seen.act.clone(),
        by,
        at,
        told: false,
    });
    known.acts.sort_unstable_by_key(|act| act.number);
    if known.acts.len() > most {
        // One he saw himself stays, however old its number.
        let oldest = usize::from(!seen.told && known.acts[0].number == seen.number);
        known.acts.remove(oldest);
    }
    world.insert(who, known);
    if town && seen.saw {
        win(world, who, seen.actor, &seen.act, at);
    }
    if his {
        record(world, seen, at);
    }
}

/// Has `who`, who saw `of` do the thing `kind` at world time `at`, think the
/// better of them by what the parish says it wins, once in the parish's hours.
fn win(world: &mut World, who: Entity, of: Entity, kind: &str, at: u64) {
    let rule = parish::data(world).map(|parish| &parish.law);
    let won = rule.and_then(|rule| Some((*rule.wins.get(kind)?, rule.again)));
    let Some((by, again)) = won else {
        return;
    };
    let again = hours(world, again);
    let mut known = known(world, who);
    let last = known.kind.get(kind);
    if last.is_some_and(|last| at.saturating_sub(*last) < again) {
        return;
    }
    known.kind.insert(kind.to_owned(), at);
    world.insert(who, known);
    add_opinion(world, who, of, by);
}

/// Records what the Sexton has just learned that another did at world time
/// `at`, for him alone until he tells of it: an act an edict in force forbids,
/// its cause that edict's coming. One a person and an act in the parish's
/// hours, and none for the marks, whose stage has its own.
fn record(world: &mut World, seen: &Witnessed, at: u64) {
    if seen.act == stages::MARKS_ACT {
        return;
    }
    let standing = standing(world);
    let act = (seen.act.as_str(), at);
    let mut forbids = standing.iter();
    let forbids = forbids.find(|edict| edict.forbids(world, act, seen.actor, seen.witness));
    let Some(edict) = forbids else {
        return;
    };
    let subject = annals::subject(world, seen.actor);
    if entry(world, &subject, edict.id, at).is_some() {
        return;
    }
    let cause = Cause {
        word: edict.edict.name.clone(),
        amount: None,
        event: came(world, edict.id).map(|event| event.id),
    };
    let draft = Draft {
        at,
        kind: Kind::Act,
        subject,
        detail: format!("{ACT}.{}", edict.id),
        causes: vec![cause],
        public: false,
        act: Some(ActRef {
            id: seen.act.clone(),
            at,
        }),
    };
    annals::record(world, draft);
}

/// The event he has of an act of `subject`'s that the edict `id` names, which
/// stands for each such act of theirs within the parish's hours of world time
/// `at`.
pub(super) fn entry(world: &World, subject: &Subject, id: &str, at: u64) -> Option<u32> {
    let detail = format!("{ACT}.{id}");
    let again = hours(world, parish::data(world)?.law.again);
    let acts = world.get_resource::<Annals>()?.of(Kind::Act);
    let mut own = acts.filter(|event| event.subject == *subject && event.detail == detail);
    own.find(|event| at.abs_diff(event.at) < again)
        .map(|event| event.id)
}

/// What a look for who is bound reads once: the parish's rule, the edicts in
/// force, and whom the law judges by their save IDs.
struct Look<'w> {
    parish: &'w Parish,
    standing: Vec<Standing<'w>>,
    bodies: Vec<(u64, Entity)>,
    now: u64,
}

impl<'w> Look<'w> {
    /// The town as it stands; `None` with no parish.
    fn of(world: &'w World) -> Option<Self> {
        let id = |who: &Entity| world.get::<Saved>(*who).map(|saved| saved.id().0);
        let bodies = bodies(world).into_iter();
        Some(Self {
            parish: parish::data(world)?,
            standing: standing(world),
            bodies: bodies.filter_map(|who| Some((id(&who)?, who))).collect(),
            now: now(world),
        })
    }

    fn rule(&self) -> &'w LawRule {
        &self.parish.law
    }

    /// Who did the act `known`, while `who` remembers it and the law has yet to
    /// judge it: some edict in force forbids it and has not counted it.
    fn open(&self, world: &World, who: Entity, known: &KnownAct) -> Option<Entity> {
        if remembers(world, who).is_some_and(|keep| self.now.saturating_sub(known.at) >= keep) {
            return None;
        }
        let mut bodies = self.bodies.iter();
        let &(_, actor) = bodies.find(|(id, _)| *id == known.by)?;
        let act = (known.act.as_str(), known.at);
        let offences = world.get::<Offences>(actor);
        let counts =
            |edict: &Standing| offences.is_some_and(|offences| edict.counts(world, offences, act));
        let mut standing = self.standing.iter();
        let open = standing.any(|edict| edict.forbids(world, act, actor, who) && !counts(edict));
        open.then_some(actor)
    }

    /// The numbers of the acts the townsperson `who` is bound to tell of: the
    /// open ones they have not told yet, by those they think as little of as
    /// their faction's `report`.
    fn owes(&self, world: &World, who: Entity) -> Vec<u64> {
        let person = world.get::<Townsperson>(who);
        let faction = person.and_then(|person| people::faction(self.parish, person));
        let (Some(faction), Some(known)) = (faction, world.get::<Known>(who)) else {
            return Vec::new();
        };
        let owed = known.acts.iter().filter(|act| {
            let by = Some(act).filter(|act| !act.told);
            let by = by.and_then(|act| self.open(world, who, act));
            by.is_some_and(|by| i64::from(opinion(world, who, by)) <= faction.report)
        });
        owed.map(|act| act.number).collect()
    }

    /// The act the townsperson `who` would make up now, and where: the first
    /// of the parish's that an edict in force forbids, where they last saw the
    /// Sexton. `None` for one who does not hold him hostile, has not seen him,
    /// or has made one up in the parish's hours.
    fn lie(&self, world: &World, who: Entity) -> Option<(&'w str, Entity, Vec2)> {
        let him = sexton::entity(world)?;
        let known = world.get::<Known>(who)?;
        let at = Vec2::from(known.saw?);
        let again = hours(world, self.rule().again);
        let lately = |lied: u64| self.now.saturating_sub(lied) < again;
        if known.lied.is_some_and(lately) || !hostile(world, who, him) {
            return None;
        }
        let forbidden = |act: &&String| {
            let mut standing = self.standing.iter();
            standing.any(|edict| edict.edict.act == **act)
        };
        let act = self.rule().lies.iter().find(forbidden)?;
        Some((act, him, at))
    }
}

/// `law_report`, each step after the kit's relations and before the law
/// hears, so what is told in it is heard in it: what the Sexton asked to tell,
/// and what each townsperson has just said to the Warden they stand by. Twice
/// a game second it looks for where each last saw him and for who is bound,
/// and in every step those carry the tag [`BOUND`], until [`unbind`] takes it
/// off at the step's end: a skip, in which nobody walks to a Warden, finds
/// none of them bound. Past more time than a step adds one passed, and what
/// was found before it with it.
pub fn report(world: &mut World, bound: &mut Bound) {
    asked(world);
    let done = said(world);
    bound.who.retain(|who| !done.contains(who));
    let now = now(world);
    let step = world
        .get_resource::<SimClock>()
        .map_or(0, SimClock::step_ms);
    if now.abs_diff(bound.at) > step {
        (bound.since, bound.who) = (0.0, Vec::new());
    }
    bound.at = now;
    bound.since += world.get_resource::<Time>().map_or(0.0, Time::fixed_step);
    if bound.since >= LOOK {
        bound.since = 0.0;
        let people = people::people(world).into_iter();
        let people: Vec<Entity> = people.map(|(_, person)| person).collect();
        watch(world, &people);
        bound.who = find(world, people);
    }
    for &who in &bound.who {
        if let Some(tags) = world.get_mut::<Tags>(who) {
            tags.insert(BOUND);
        }
        follow(world, who);
    }
}

/// Has `who`, on their way to tell a Warden, walk to where he is by now: the
/// kit's `go` keeps to where the place it goes to stood as the walk began.
fn follow(world: &mut World, who: Entity) {
    let held = reservation_of(world, who).filter(|held| held.advert() == ADVERT);
    let counters = world.get::<Counters>(who);
    let said = counters.is_some_and(|counters| counters.get(TELLING) > 0);
    let Some(spot) = held.map(|held| held.spot()).filter(|_| !said) else {
        return;
    };
    let goal = world.get::<Navigator>(who).and_then(Navigator::goal_point);
    if goal.is_some_and(|goal| goal.distance(spot) > REAIM) {
        navigate(world, who, NavGoal::point(spot));
    }
}

/// `law_unbind`, each step in the react phase, once every mind has chosen.
pub fn unbind(world: &mut World) {
    for (tags, _) in world.query_mut::<(&mut Tags, &Townsperson)>() {
        if tags.has(BOUND) {
            tags.remove(BOUND);
        }
    }
}

/// Tells what the Sexton asked to. An act the Prior has yet to carry, for he saw
/// it too, is no news to him and told all the same.
fn asked(world: &mut World) {
    let Some(him) = sexton::entity(world) else {
        return;
    };
    let Some(Asked(asked)) = world.remove_component::<Asked>(him) else {
        return;
    };
    let mut own = known(world, him);
    for (number, law) in asked {
        let it = |act: &KnownAct| act.number == number;
        let carries = |act: &KnownAct| it(act) && !act.told;
        let told = tell(world, him, law, number) || known(world, law).acts.iter().any(carries);
        let mut acts = own.acts.iter_mut();
        if let Some(act) = acts.find(|act| told && it(act)) {
            act.told = true;
        }
    }
    world.insert(him, own);
}

/// Has each townsperson whose behaviour just had them say it tell the Warden
/// whose place they hold. Those who hold none any more have done with it: who
/// they are.
fn said(world: &mut World) -> Vec<Entity> {
    let counters = world.query::<(Entity, &Counters)>();
    let said = counters.map(|(who, counters)| (who, counters.get(TELLING)));
    let said: Vec<(Entity, i64)> = said.filter(|(_, said)| *said > 0).collect();
    let mut done = Vec::new();
    for (who, said) in said {
        let law = telling(world, who);
        match law {
            Some(law) if said == SAID => say(world, who, law),
            Some(_) => {}
            None => done.push(who),
        }
        if let Some(counters) = world.get_mut::<Counters>(who) {
            counters.set(TELLING, if law.is_some() { HEARD } else { 0 });
        }
    }
    done
}

/// The Warden whose place `who` holds to tell him.
fn telling(world: &World, who: Entity) -> Option<Entity> {
    let held = reservation_of(world, who)?;
    (held.advert() == ADVERT).then(|| held.object())
}

/// `who` tells `law` of every act they are bound to, or with none makes one
/// up. What they have said they say no second time, heard or not.
fn say(world: &mut World, who: Entity, law: Entity) {
    let Some(look) = Look::of(world) else {
        return;
    };
    let owed = look.owes(world, who);
    let lie = look.lie(world, who).filter(|_| owed.is_empty());
    let lie = lie.map(|(act, him, at)| (act.to_owned(), him, at));
    let mut known = known(world, who);
    for act in &mut known.acts {
        act.told |= owed.contains(&act.number);
    }
    for number in owed {
        tell(world, who, law, number);
    }
    if let Some((act, him, at)) = lie {
        tell_lie(world, who, law, &act, him, Some(at));
        known.lied = Some(now(world));
    }
    world.insert(who, known);
}

/// Has each of `people` who sees the Sexton keep where, and think the better of
/// him for what he is at ([`serving`]).
fn watch(world: &mut World, people: &[Entity]) {
    let Some(him) = sexton::entity(world) else {
        return;
    };
    let Some(at) = centre_of(world, him) else {
        return;
    };
    let (kind, now) = (serving(world, him), now(world));
    for &who in people {
        let sight = world.get::<Perception>(who);
        if !sight.is_some_and(|sight| sight.sees(him)) {
            continue;
        }
        let mut known = known(world, who);
        known.saw = Some(at.to_array());
        world.insert(who, known);
        if let Some(kind) = kind {
            win(world, who, him, kind, now);
        }
    }
}

/// Who has something to tell now, those who stand telling it among them, and
/// none the stocks hold.
fn find(world: &World, people: Vec<Entity>) -> Vec<Entity> {
    let Some(look) = Look::of(world) else {
        return Vec::new();
    };
    let bound = |who: &Entity| {
        let counters = world.get::<Counters>(*who);
        let tells = counters.is_some_and(|counters| counters.get(TELLING) > 0);
        let owes = || !look.owes(world, *who).is_empty() || look.lie(world, *who).is_some();
        !world.has::<Held>(*who) && (tells || owes())
    };
    people.into_iter().filter(bound).collect()
}

/// The nearest Warden near the Sexton who sees him: the Wardens' half of
/// [`super::near`].
#[must_use]
pub fn near(world: &World) -> Option<Entity> {
    let him = sexton::entity(world)?;
    let (at, reach) = (centre_of(world, him)?, parish::data(world)?.law.near);
    let law = world.query::<(Entity, &Tags, &Perception)>();
    let law = law.filter(|(_, tags, sight)| tags.has(LAW) && sight.sees(him));
    let far = law.filter_map(|(law, ..)| Some((law, centre_of(world, law)?.distance(at))));
    let near = far.filter(|(_, far)| *far <= reach);
    let nearest = near.min_by(|a, b| a.1.total_cmp(&b.1));
    nearest.map(|(law, _)| law)
}

/// The newest act of `subject`'s the Sexton knows of that the law has yet to
/// judge, one he has not told of before any he has: its number, and whom he
/// can tell of it, or the parish's word for why he cannot. `None` with no such
/// act.
#[must_use]
pub fn deed(world: &World, subject: &Subject) -> Option<(u64, Result<Entity, &'static str>)> {
    let him = sexton::entity(world)?;
    let look = Look::of(world)?;
    let asked = world.get::<Asked>(him);
    let told = |act: &KnownAct| {
        let mut asked = asked.into_iter().flat_map(|Asked(asked)| asked);
        act.told || asked.any(|(number, _)| *number == act.number)
    };
    let theirs =
        |act: &&KnownAct| Some(act.by) == subject.id && look.open(world, him, act).is_some();
    let acts = world.get::<Known>(him)?.acts.iter().filter(theirs);
    let act = acts.max_by_key(|act| (!told(act), act.number))?;
    let law = match told(act) {
        true => Err(TOLD),
        false => super::near(world).ok_or(NO_LAW),
    };
    Some((act.number, law))
}

/// Has the Sexton tell of [`deed`]'s act of `subject`'s at the next step.
/// False where it says he cannot.
pub fn ask(world: &mut World, subject: &Subject) -> bool {
    let (Some(him), Some((number, Ok(law)))) = (sexton::entity(world), deed(world, subject)) else {
        return false;
    };
    let mut asked = world.get::<Asked>(him).cloned().unwrap_or_default();
    asked.0.push((number, law));
    world.insert(him, asked);
    true
}

/// One more of the law's [`FAVOUR`] to the Sexton, where he told of the act
/// numbered `number`.
pub(super) fn favour(world: &mut World, number: u64) {
    let him = sexton::entity(world).filter(|him| {
        let known = world.get::<Known>(*him);
        let mut acts = known.into_iter().flat_map(|known| &known.acts);
        acts.any(|act| act.number == number && act.told)
    });
    if let Some(counters) = him.and_then(|him| world.get_mut::<Counters>(him)) {
        counters.add(FAVOUR, 1);
    }
}
