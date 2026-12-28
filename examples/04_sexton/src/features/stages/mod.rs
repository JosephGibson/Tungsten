//! Stages (SX32, SX38): what a band's crossing does. A sim band grants a
//! tag and lines and nothing else, so the game answers the crossings it
//! cares for, in [`answer`], each step after the sim's pass: a slept
//! night's crossings arrive at the step after it in time order, each with
//! its own world time, and are answered as a live one's.
//!
//! - A body's corruption, the Sexton's and each townsperson's: whispers
//!   and marks are a `stage` event, and marks tint a townsperson; the
//!   third stage is the turn. A townsperson turned is replaced by the
//!   [`TURNED`] prefab under their save ID, their name kept and their post
//!   gone, so the post stands vacant; the Sexton turned takes his whole
//!   health as a hit of the [`HARM`] type, and the run ends.
//! - The engine's tallow band: an `engine` event, and for each night its
//!   silence lasts into, a `lamps` event that cites it.
//! - The Sexton's fuels, the parish's `stages.fuels`: a `fuel` event.
//!
//! [`Stages`], saved with the run, keeps the bands answered, so a holder
//! a restore left past a band with no crossing is answered from the band
//! it holds, at the clock's now.
//!
//! And what a townsperson at each stage does (SX31):
//!
//! - At the whispers they [`mutter`], now and then: a mark over the head,
//!   for as long as he sees them from near enough to make it out, and that
//!   look tells the notebook. He may [`pray`] with one who is awake, for his
//!   own faith: [`absolve`], which nothing past the marks takes.
//! - The marks show, and the law has an edict for them.
//! - A turned one stands where they turned and taints whoever is near, by
//!   the effect on their prefab, until he strikes them down. The first dusk
//!   [`STAYS`] hours past the turn they are lost: they walk out by the gate
//!   ([`go_out`]), gone by the dawn at the latest ([`gone_by`]), so a skipped
//!   night ends as a ticked one. The site keeps those from there.

pub mod components;

use tungsten::Plugin;
use tungsten::core::assets::room::PlaceShape;
use tungsten::core::save::Saved;
use tungsten::core::{
    CommandBuffer, DataRef, Entity, EventCursor, EventQueue, Position, Schedule, Sprite, Time,
    Transform, World, system,
};
use tungsten::kit::sim::{BandCrossed, CrossedBand, SIM_PASS, STORYTELLER, SimClock, SimState};
use tungsten::kit::{
    Applied, DamagePart, DamageRequest, EffectRequest, Health, NavGoal, Navigator, Perception,
    Phase, Source, Tags, Used, centre_of, ensure_phases, keyed_draw, navigate, release_place,
    reservation_of,
};

pub use components::{Lost, Silent, Stages};

use crate::features::annals::{self, ActRef, Annals, Cause, Draft, Event, How, Kind, Subject};
use crate::features::people::{self, Townsperson};
use crate::features::skills::Refusal;
use crate::features::spiral::{self, CORRUPTION};
use crate::features::town::Town;
use crate::features::{law, notebook, parish, sexton, trip};

/// The name a save holds [`Stages`] under.
pub const SAVED: &str = "stages";

/// [`answer`], [`mutter`], [`pray`] and [`go_out`]'s names in the schedule.
pub const ANSWER: &str = "stages_answer";
pub const MUTTER: &str = "stages_mutter";
pub const PRAY: &str = "stages_pray";
pub const GO_OUT: &str = "stages_go_out";

/// The prefab a turned townsperson is replaced by.
pub const TURNED: &str = "turned";

/// The damage type the Sexton's own turn deals.
pub const HARM: &str = "corruption";

/// The engine's stat whose first band is its silence.
pub const TALLOW: &str = "tallow";

/// The tags a body at the first stage and at the second carries, and the
/// first's band.
pub const WHISPERS: &str = "stage.whispers";
pub const MARKS: &str = "stage.marks";
pub const WHISPERED: usize = 0;

/// The tag of one he can make out muttering, which draws the mark over
/// them; how near he has to be, in px of the ground; and how long they
/// mutter for of each how many world hours.
pub const MUTTERING: &str = "state.muttering";
pub const MADE_OUT: f32 = 120.0;
pub const MUTTERS: [f64; 2] = [0.25, 0.75];

/// A prayer with one who whispers: its advert, the effect it gives them,
/// the fuel of his it takes and how much, that fuel's word, and the act.
pub const ABSOLVE: &str = "absolve";
pub const ABSOLVED: &str = "absolved";
pub const FAITH: &str = "faith";
pub const PRAYER: f64 = 0.25;
pub const PRAYED: &str = "cause.absolve";
pub const COMFORTED: &str = "comforted";

/// How near its price his faith counts as enough.
const EDGE: f64 = 1e-6;

/// The band of a body's corruption that tag is granted by; the act a
/// townsperson who enters it makes, once, for what those who see it think of
/// them; and the act of whoever bears the marks where they are seen, the
/// law's to judge.
pub const MARKED: usize = 1;
pub const CROSSED: &str = "crossed";
pub const MARKS_ACT: &str = "marks";

/// The index of the stage that turns a body, and of the last, which a
/// turned one comes to by the hours they have [`STAYS`]ed and not by a band.
pub const TURN: usize = 2;
pub const LOST: usize = 3;

/// The world hours a turned one stays in town for, at the least.
pub const STAYS: f64 = 48.0;

/// The words for an engine whose tallow burned out and the stokers its
/// post lacks.
pub const BURNED_OUT: &str = "cause.burned_out";
pub const STOKERS_SHORT: &str = "cause.stokers_short";

/// The post that feeds the engine.
pub const STOKER: &str = "stoker";

/// Registers [`Stages`] as a saved resource and adds [`answer`] to the
/// tick phase after the sim's pass, whose crossings it reads in the step
/// that sends them, and before the storyteller's checks, whose firings the
/// spiral enacts: a band one of those enters by its delta is answered by its
/// crossing, at the next step, and not found held here with its cause unsaid.
/// [`mutter`] stands before the notebook's look in the same phase, [`go_out`]
/// after the turns it follows, and [`pray`] in the react phase, once the
/// step's presses have taken their places.
pub struct StagesPlugin;

impl Plugin for StagesPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_saved_resource::<Stages>(SAVED);
        world.register_event::<BandCrossed>();
        let mut crossings = EventCursor::<BandCrossed>::new();
        let answer = system(ANSWER, move |world: &mut World| {
            answer(world, &mut crossings);
        });
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick.join(answer).after(SIM_PASS).before(STORYTELLER),
        );
        let mutter = Phase::Tick.join(system(MUTTER, mutter)).after(ANSWER);
        schedule.add(Phase::Tick.stage(), mutter.before(notebook::REACH));
        let go_out = Phase::Tick.join(system(GO_OUT, go_out)).after(ANSWER);
        schedule.add(Phase::Tick.stage(), go_out.before(notebook::REACH));
        let pray = Phase::React.join(system(PRAY, pray));
        schedule.add(Phase::React.stage(), pray);
    }
}

/// Starts a run's stages, in `parish::begin_run`: nothing answered. A
/// continue's restore then puts the save's over it.
pub fn begin_run(world: &mut World) {
    world.insert_resource(Stages::default());
}

/// A band the game answers: its holder, the holder's save ID, the stat
/// and the band's index, and the sign the value goes to enter it.
#[derive(Debug, Clone, PartialEq)]
struct Watch {
    holder: Entity,
    id: u64,
    stat: String,
    band: usize,
    way: f64,
}

impl Watch {
    fn key(&self) -> (u64, String, usize) {
        (self.id, self.stat.clone(), self.band)
    }
}

/// Every band the game answers now: the three stages of the Sexton and of
/// each townsperson, his fuels and the engine's silence. A holder with no
/// save ID has none.
fn watched(world: &World) -> Vec<Watch> {
    let id = |holder: Entity| world.get::<Saved>(holder).map(|saved| saved.id().0);
    let mut watched = Vec::new();
    let mut watch = |holder: Entity, stat: &str, band: usize, way: f64| {
        if let Some(id) = id(holder) {
            watched.push(Watch {
                holder,
                id,
                stat: stat.to_owned(),
                band,
                way,
            });
        }
    };
    let sexton = sexton::entity(world);
    let people = people::people(world).into_iter().map(|(_, person)| person);
    for body in sexton.into_iter().chain(people) {
        for stage in 0..=TURN {
            watch(body, CORRUPTION, stage, 1.0);
        }
    }
    if let (Some(sexton), Some(parish)) = (sexton, parish::data(world)) {
        for (fuel, &band) in &parish.stages.fuels {
            watch(sexton, fuel, band, -1.0);
        }
    }
    if let Some(engine) = parish::engine(world) {
        watch(engine, TALLOW, 0, -1.0);
    }
    watched
}

/// `stages_answer`, each step after the sim's pass: each crossing of a
/// watched band, in the order the sim sent them, is answered once, a
/// body's shallower stages crossed at one time with a deeper one left to
/// the deepest; a band a restore left held with no crossing is answered
/// from now, and one left without is forgotten; then each night the
/// engine's silence has reached gets its `lamps` event, and each marked
/// townsperson their tint.
pub fn answer(world: &mut World, crossings: &mut EventCursor<BandCrossed>) {
    let Some(queue) = world.get_resource::<EventQueue<BandCrossed>>() else {
        return;
    };
    let crossed: Vec<BandCrossed> = crossings.read(queue).cloned().collect();
    let Some(now) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map(SimClock::now)
    else {
        return;
    };
    let Some(mut stages) = world.remove_resource::<Stages>() else {
        return;
    };
    let watched = watched(world);
    let of = |crossing: &BandCrossed| {
        let CrossedBand::Stat { stat, index } = &crossing.band else {
            return None;
        };
        watched.iter().find(|watch| {
            watch.holder == crossing.holder && watch.stat == *stat && watch.band == *index
        })
    };
    for crossing in &crossed {
        let Some(watch) = of(crossing) else {
            continue;
        };
        if !crossing.entered {
            stages.held.remove(&watch.key());
            leave(world, &mut stages, watch, crossing.at.min(now));
            continue;
        }
        if !stages.held.insert(watch.key()) || !world.is_alive(watch.holder) {
            continue;
        }
        let deeper = crossed.iter().any(|other| {
            other.entered
                && other.at == crossing.at
                && of(other).is_some_and(|other| {
                    other.holder == watch.holder
                        && other.stat == watch.stat
                        && other.band > watch.band
                })
        });
        if !deeper {
            let causes = annals::causes(world, crossing, watch.way);
            enter(
                world,
                &mut stages,
                watch,
                crossing.at,
                causes,
                crossing.delta.is_some(),
            );
        }
    }
    // A restore drops the crossings not yet sent: the band a holder holds
    // has the last word.
    let mut found: Vec<&Watch> = Vec::new();
    for watch in &watched {
        let state = world.get::<SimState>(watch.holder);
        let Some(holds) = state.map(|state| state.holds_band(&watch.stat, watch.band)) else {
            continue;
        };
        if holds && stages.held.insert(watch.key()) {
            found.push(watch);
        } else if !holds && stages.held.remove(&watch.key()) {
            leave(world, &mut stages, watch, now);
        }
    }
    for watch in &found {
        let deeper = found.iter().any(|other| {
            other.holder == watch.holder && other.stat == watch.stat && other.band > watch.band
        });
        if !deeper && world.is_alive(watch.holder) {
            let causes = annals::standing(world, watch.holder, &watch.stat, watch.way);
            enter(world, &mut stages, watch, now, causes, false);
        }
    }
    darken(world, &mut stages, now);
    world.insert_resource(stages);
    tint(world);
}

/// What leaving `watch`'s band at world time `at` ends: the engine's
/// silence, the nights it reached before then recorded first.
fn leave(world: &mut World, stages: &mut Stages, watch: &Watch, at: u64) {
    if watch.stat == TALLOW {
        darken(world, stages, at);
        stages.silent = None;
    }
}

/// Answers `watch`'s band entered at world time `at` for `causes`, `by a
/// delta` or by its own motion: the event of its kind, and what the stage
/// does. A townsperson's turn comes before its event: one that did not
/// happen records nothing and is tried again at the next step.
fn enter(
    world: &mut World,
    stages: &mut Stages,
    watch: &Watch,
    at: u64,
    mut causes: Vec<Cause>,
    by_delta: bool,
) {
    let holder = watch.holder;
    let subject = annals::subject(world, holder);
    let rolled = world.get::<Townsperson>(holder).cloned();
    let (kind, public) = if watch.stat == TALLOW {
        if !by_delta {
            causes.insert(0, Cause::word(annals::word(world, BURNED_OUT)));
        }
        let mut short = people::vacancies(world).into_iter();
        let short = short
            .find(|(post, _)| post == STOKER)
            .map(|(_, lacking)| lacking);
        if let Some(lacking) = short {
            let word = annals::word(world, STOKERS_SHORT);
            causes.push(Cause::amount(word, f64::from(lacking)));
        }
        (Kind::Engine, true)
    } else if watch.stat == CORRUPTION {
        // A townsperson's whispers are their own to tell.
        (Kind::Stage, rolled.is_none() || watch.band > 0)
    } else {
        (Kind::Fuel, true)
    };
    if causes.is_empty() {
        causes.push(Cause::word(annals::word(world, annals::MOTION)));
    }
    let turns = kind == Kind::Stage && watch.band == TURN;
    if let (true, Some(rolled)) = (turns, rolled.clone())
        && !turn(world, holder, rolled)
    {
        stages.held.remove(&watch.key());
        return;
    }
    // A townsperson at the marks is seen for what they have become: the act,
    // made now, which is later than a crossing slept through, kept on the
    // event.
    let marked = kind == Kind::Stage && watch.band == MARKED && rolled.is_some();
    let now = world.get_resource::<SimClock>().map_or(at, SimClock::now);
    let act = (marked && law::act(world, CROSSED, holder, None)).then(|| ActRef {
        id: CROSSED.to_owned(),
        at: now,
    });
    let draft = Draft {
        at,
        kind,
        subject,
        detail: format!("{}.{}", watch.stat, watch.band),
        causes,
        public,
        act,
    };
    let event = annals::record(world, draft);
    match kind {
        Kind::Engine => stages.silent = event.map(|event| Silent { since: at, event }),
        Kind::Stage if turns && rolled.is_none() => fall(world, holder),
        _ => {}
    }
}

/// The event of `subject`'s last coming to the marks by world time `by`;
/// `None` with none.
#[must_use]
pub fn marked(world: &World, subject: &Subject, by: u64) -> Option<u32> {
    let came = format!("{CORRUPTION}.{MARKED}");
    let annals = world.get_resource::<annals::Annals>()?;
    let stages = annals.of(Kind::Stage);
    let stages = stages.filter(|event| event.at <= by && event.detail == came);
    let marked = stages.filter(|event| event.subject == *subject);
    marked.last().map(|event| event.id)
}

/// The turn: `person` is replaced by the [`TURNED`] prefab where they
/// stand, under their save ID, `rolled` going with them less its post, and
/// nobody the [`Source`] of what they are now, so that the body they leave
/// is theirs. False, logged, when no such prefab can take their place.
fn turn(world: &mut World, person: Entity, rolled: Townsperson) -> bool {
    let Some(at) = world.get::<Transform>(person).map(|at| at.position) else {
        return false;
    };
    let prepared = match world.prepare_prefab(TURNED, at) {
        Ok(prepared) => prepared,
        Err(err) => {
            log::warn!("No `{TURNED}` takes {}'s place: {err}", rolled.name());
            return false;
        }
    };
    let rolled = Townsperson {
        post: None,
        ..rolled
    };
    let id = world.get::<Saved>(person).map(Saved::id);
    let mut commands = CommandBuffer::new();
    commands.replace_prefab(person, prepared.with((rolled,)));
    world.flush(commands);
    let turned = world
        .query::<(Entity, &Saved)>()
        .find(|(_, saved)| Some(saved.id()) == id)
        .map(|(turned, _)| turned);
    if let Some(turned) = turned {
        world.remove_component::<Source>(turned);
    }
    true
}

/// The Sexton's own turn: his whole health as one hit of the [`HARM`]
/// type, which no window holds off, so his last harm reads it and the
/// run ends at the game over.
fn fall(world: &mut World, sexton: Entity) {
    let Some(whole) = world.get::<Health>(sexton).map(Health::max) else {
        return;
    };
    let part = DamagePart::new(whole).with_tags(Tags::new([HARM]));
    let request = DamageRequest::from_parts(sexton, [part]);
    request.with_periodic(true).queue(world);
}

/// Each night the engine's silence has reached, up to `now`, gets its
/// `lamps` event once: at the silence's own time when that is by night,
/// else at the dusk it lasts to; its cause the engine's event.
fn darken(world: &mut World, stages: &mut Stages, now: u64) {
    let Some(silent) = stages.silent else {
        return;
    };
    let Some(nights) = Nights::of(world) else {
        return;
    };
    let mut at = silent.since;
    loop {
        let (night, from) = nights.night_of(at);
        if from > now {
            break;
        }
        if stages.dark.is_none_or(|dark| dark < night) {
            let cause = cited(world, silent.event);
            let draft = Draft {
                at: from,
                kind: Kind::Lamps,
                subject: Subject {
                    name: annals::word(world, annals::LAMPS),
                    id: None,
                },
                detail: "lamps.dark".to_owned(),
                causes: vec![cause],
                public: true,
                act: None,
            };
            annals::record(world, draft);
            stages.dark = Some(night);
        }
        at = night + nights.day_ms;
    }
}

/// The parish's nights: each from its `spiral` rule's dusk to its dawn, by
/// the calendar the clock runs on.
#[derive(Debug, Clone, Copy)]
struct Nights {
    day_ms: u64,
    dusk: u64,
    dawn: u64,
}

impl Nights {
    fn of(world: &World) -> Option<Self> {
        let rule = parish::data(world)?.spiral;
        let calendar = world.get_resource::<SimClock>()?.calendar_in_use();
        let day_ms = calendar.day_ms().max(1);
        let hour_ms = day_ms as f64 / f64::from(calendar.hours_per_day());
        let at = |hour: f64| (hour * hour_ms).round() as u64 % day_ms;
        Some(Self {
            day_ms,
            dusk: at(rule.dusk),
            dawn: at(rule.dawn),
        })
    }

    /// The night world time `t` is in, by the dusk that opened it, and when
    /// in it the lamps are dark from: `t` by night, the next dusk by day.
    fn night_of(self, t: u64) -> (u64, u64) {
        let (day, into) = (t - t % self.day_ms, t % self.day_ms);
        if into >= self.dusk {
            (day + self.dusk, t)
        } else if into < self.dawn {
            ((day + self.dusk).saturating_sub(self.day_ms), t)
        } else {
            (day + self.dusk, day + self.dusk)
        }
    }

    /// Whether `t` is by night.
    fn holds(self, t: u64) -> bool {
        self.night_of(t).1 == t
    }

    /// The first dusk at or after `t`.
    fn dusk_from(self, t: u64) -> u64 {
        let dusk = t - t % self.day_ms + self.dusk;
        if dusk < t { dusk + self.day_ms } else { dusk }
    }
}

/// The event numbered `event` as another's cause: its line, and its number.
fn cited(world: &World, event: u32) -> Cause {
    let annals = world.get_resource::<Annals>();
    let of = annals.and_then(|annals| annals.event(event));
    let line = |of: &Event| {
        let did = annals::word(world, &format!("event.{}", of.detail));
        format!("{} {did}", of.subject.name)
    };
    Cause {
        word: of.map_or_else(|| annals::word(world, annals::MOTION), line),
        amount: None,
        event: Some(event),
    }
}

/// Each townsperson's sprite takes the parish's tint for the marks while
/// they carry them, and gives it back when they do not: a restore brings
/// back the prefab's own colour, so the tag has the last word each step.
fn tint(world: &mut World) {
    let Some(marks) = parish::data(world).map(|parish| parish.stages.marks) else {
        return;
    };
    let plain = [255; 4];
    let amiss: Vec<(Entity, [u8; 4])> = world
        .query::<(Entity, &Townsperson, &Tags, &Sprite)>()
        .filter(|(_, _, tags, _)| tags.has(people::TEAM))
        .filter_map(|(person, _, tags, sprite)| {
            let marked = tags.has(MARKS);
            let wants = if marked { marks } else { plain };
            let stale = sprite.color != wants && (marked || sprite.color == marks);
            stale.then_some((person, wants))
        })
        .collect();
    for (person, color) in amiss {
        if let Some(sprite) = world.get_mut::<Sprite>(person) {
            sprite.color = color;
        }
    }
}

/// The clock's now, once it has started.
fn started(world: &World) -> Option<u64> {
    let clock = world.get_resource::<SimClock>();
    clock.filter(|clock| clock.started()).map(SimClock::now)
}

/// `stages_mutter`, each step before the notebook's look: a townsperson at
/// the whispers and not yet at the marks mutters for [`MUTTERS`]'s share of
/// the hours, each at their own time in them. They carry [`MUTTERING`] while
/// they do, if his last look saw them within [`MADE_OUT`] of him: the mark is
/// drawn where he can make it out and nowhere else.
pub fn mutter(world: &mut World) {
    let (Some(now), Some(clock)) = (started(world), world.get_resource::<SimClock>()) else {
        return;
    };
    let calendar = clock.calendar_in_use();
    let hour = calendar.day_ms() as f64 / f64::from(calendar.hours_per_day());
    let [lasts, every] = MUTTERS.map(|hours| ((hours * hour) as u64).max(1));
    let him = sexton::entity(world);
    let him = him.and_then(|him| Some((world.get::<Perception>(him)?, centre_of(world, him)?)));
    let people = people::people(world).into_iter();
    let changed: Vec<(Entity, bool)> = people
        .filter_map(|(id, person)| {
            let tags = world.get::<Tags>(person)?;
            let round = (now + keyed_draw(id, 0, 0) % every) % every;
            let mutters = tags.has(WHISPERS) && !tags.has(MARKS) && round < lasts;
            let made_out = him.is_some_and(|(perception, at)| {
                let near = centre_of(world, person);
                perception.sees(person) && near.is_some_and(|near| near.distance(at) <= MADE_OUT)
            });
            let on = mutters && made_out;
            (on != tags.has(MUTTERING)).then_some((person, on))
        })
        .collect();
    for (person, on) in changed {
        if let Some(tags) = world.get_mut::<Tags>(person) {
            _ = if on {
                tags.insert(MUTTERING)
            } else {
                tags.remove(MUTTERING)
            };
        }
    }
}

/// Lifts the early corruption off `who`, the Sexton or a neighbour: the
/// effect [`ABSOLVED`]. False where it takes nothing: at the marks or past
/// them.
pub fn absolve(world: &mut World, who: Entity) -> bool {
    let request = EffectRequest::new(who, DataRef::by_id(ABSOLVED));
    matches!(request.apply(world), Applied::Applied | Applied::Stacked)
}

/// `stages_pray`, each step in the react phase: his press on one who
/// whispers holds their [`ABSOLVE`], and is a prayer with them for
/// [`PRAYER`] of his faith, let go at once so that the next press is another.
/// With less he is refused, as a rite is, and nothing is taken.
pub fn pray(world: &mut World) {
    let Some(him) = sexton::entity(world) else {
        return;
    };
    let held = reservation_of(world, him).filter(|held| held.advert() == ABSOLVE);
    let Some(person) = held.map(|held| held.object()) else {
        return;
    };
    release_place(world, him);
    let now = started(world).unwrap_or(0);
    let faith = world.get::<SimState>(him);
    let faith = faith.and_then(|state| state.value(FAITH, now));
    if faith.unwrap_or(0.0) < PRAYER - EDGE {
        let at = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
        world.insert_resource(Refusal {
            what: ABSOLVE.to_owned(),
            fuel: FAITH.to_owned(),
            why: Used::NoCost,
            tag: None,
            at,
        });
    } else if absolve(world, person) {
        annals::delta(world, him, FAITH, -PRAYER, PRAYED);
        law::act(world, COMFORTED, him, Some(person));
    }
}

/// The turned whose time in town is over by world time `by`, in save order:
/// each with the number of their turn's event and the dusk they go at.
fn due(world: &World, by: u64) -> Vec<(Entity, u32, u64)> {
    let turned = world.query::<(Entity, &Tags, &Saved)>();
    let turned = turned.filter(|(_, tags, _)| tags.has(spiral::TURNED));
    let mut turned: Vec<(u64, Entity)> = turned.map(|(who, _, it)| (it.id().0, who)).collect();
    if turned.is_empty() {
        return Vec::new();
    }
    turned.sort_unstable_by_key(|&(id, _)| id);
    let (Some(nights), Some(annals)) = (Nights::of(world), world.get_resource::<Annals>()) else {
        return Vec::new();
    };
    let Some(clock) = world.get_resource::<SimClock>() else {
        return Vec::new();
    };
    let calendar = clock.calendar_in_use();
    let hour = calendar.day_ms() as f64 / f64::from(calendar.hours_per_day());
    let came = format!("{CORRUPTION}.{TURN}");
    let turns: Vec<&Event> = annals
        .of(Kind::Stage)
        .filter(|event| event.detail == came)
        .collect();
    let of = |(id, who): (u64, Entity)| {
        let dead = world.get::<Health>(who).is_some_and(Health::is_dead);
        let own = turns.iter().rfind(|turn| turn.subject.id == Some(id));
        let own = own.filter(|_| !dead)?;
        let goes = nights.dusk_from(own.at + (STAYS * hour) as u64);
        (goes <= by).then_some((who, own.id, goes))
    };
    turned.into_iter().filter_map(of).collect()
}

/// `stages_go_out`, each step by night: each turned one whose time is over
/// walks to the town's gate, and is [`gone`] once inside it. Where he sees
/// them go, he has it from his own eyes.
pub fn go_out(world: &mut World) {
    let by_night = |now: &u64| Nights::of(world).is_some_and(|nights| nights.holds(*now));
    let Some(now) = started(world).filter(by_night) else {
        return;
    };
    let due = due(world, now);
    if due.is_empty() {
        return;
    }
    let Some(gate) = world.get_resource::<Town>().map(|town| town.gate.clone()) else {
        return;
    };
    let middle = match &gate {
        PlaceShape::Rect { min, size } => Some(*min + *size * 0.5),
        _ => None,
    };
    for (who, turn, _) in due {
        let at = world.get::<Position>(who).map(|at| at.0);
        if at.is_some_and(|at| trip::inside(&gate, at)) {
            let him = sexton::entity(world);
            let him = him.and_then(|him| world.get::<Perception>(him));
            let seen = him.is_some_and(|perception| perception.sees(who));
            let event = gone(world, who, turn, now);
            if let Some(event) = event.filter(|_| seen) {
                annals::reach(world, event, now, How::Saw, None);
            }
        } else if world.get::<Navigator>(who).is_some_and(|it| !it.is_on())
            && let Some(middle) = middle
            && navigate(world, who, NavGoal::point(middle))
            && let Some(navigator) = world.get_mut::<Navigator>(who)
        {
            navigator.set_on(true);
        }
    }
}

/// Has each turned one whose time was over by `dawn` [`gone`] since the dusk
/// they were to go at: what a skipped night leaves, and a way out nobody
/// could walk. The spiral's reckoning asks for it before it counts them.
pub fn gone_by(world: &mut World, dawn: u64) {
    for (who, turn, goes) in due(world, dawn) {
        gone(world, who, turn, goes);
    }
}

/// `who` is out of the town, at world time `at`: a `stage` event that cites
/// their turn, `turn`, and a place among the [`Lost`]. The event's number.
fn gone(world: &mut World, who: Entity, turn: u32, at: u64) -> Option<u32> {
    let was = world.get::<Townsperson>(who).cloned();
    let subject = annals::subject(world, who);
    let (id, detail) = (subject.id, format!("{CORRUPTION}.{LOST}"));
    let causes = vec![cited(world, turn)];
    let draft = Draft {
        at,
        kind: Kind::Stage,
        subject,
        detail,
        causes,
        public: true,
        act: None,
    };
    let event = annals::record(world, draft);
    if let (Some(who), Some(id)) = (was, id)
        && let Some(stages) = world.get_resource_mut::<Stages>()
    {
        let met = None;
        stages.lost.push(Lost { id, who, met });
    }
    world.despawn(who);
    event
}
