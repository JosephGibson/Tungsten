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

pub mod components;

use tungsten::Plugin;
use tungsten::core::save::Saved;
use tungsten::core::{
    CommandBuffer, Entity, EventCursor, EventQueue, Schedule, Sprite, Transform, World, system,
};
use tungsten::kit::sim::{BandCrossed, CrossedBand, SIM_PASS, STORYTELLER, SimClock, SimState};
use tungsten::kit::{DamagePart, DamageRequest, Health, Phase, Tags, ensure_phases};

pub use components::{Silent, Stages};

use crate::features::annals::{self, ActRef, Cause, Draft, Kind, Subject};
use crate::features::people::{self, Townsperson};
use crate::features::spiral::CORRUPTION;
use crate::features::{law, parish, sexton};

/// The name a save holds [`Stages`] under.
pub const SAVED: &str = "stages";

/// [`answer`]'s name in the schedule.
pub const ANSWER: &str = "stages_answer";

/// The prefab a turned townsperson is replaced by.
pub const TURNED: &str = "turned";

/// The damage type the Sexton's own turn deals.
pub const HARM: &str = "corruption";

/// The engine's stat whose first band is its silence.
pub const TALLOW: &str = "tallow";

/// The tag a body at the second stage carries.
pub const MARKS: &str = "stage.marks";

/// The band of a body's corruption that tag is granted by; the act a
/// townsperson who enters it makes, once, for what those who see it think of
/// them; and the act of whoever bears the marks where they are seen, the
/// law's to judge.
pub const MARKED: usize = 1;
pub const CROSSED: &str = "crossed";
pub const MARKS_ACT: &str = "marks";

/// The index of the stage that turns a body.
pub const TURN: usize = 2;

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
/// stand, under their save ID, `rolled` going with them less its post.
/// False, logged, when no such prefab can take their place.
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
    let mut commands = CommandBuffer::new();
    commands.replace_prefab(person, prepared.with((rolled,)));
    world.flush(commands);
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
    let Some(rule) = parish::data(world).map(|parish| parish.spiral) else {
        return;
    };
    let Some(clock) = world.get_resource::<SimClock>() else {
        return;
    };
    let calendar = clock.calendar_in_use();
    let day_ms = calendar.day_ms().max(1);
    let hour_ms = day_ms as f64 / f64::from(calendar.hours_per_day());
    let dawn = (rule.dawn * hour_ms).round() as u64 % day_ms;
    let dusk = (rule.dusk * hour_ms).round() as u64 % day_ms;
    // The night `t` is in, by the dusk that opened it, and when in it the
    // lamps are dark from: `t` by night, the next dusk by day.
    let night_of = |t: u64| {
        let (day, into) = (t - t % day_ms, t % day_ms);
        if into >= dusk {
            (day + dusk, t)
        } else if into < dawn {
            ((day + dusk).saturating_sub(day_ms), t)
        } else {
            (day + dusk, day + dusk)
        }
    };
    let mut at = silent.since;
    loop {
        let (night, from) = night_of(at);
        if from > now {
            break;
        }
        if stages.dark.is_none_or(|dark| dark < night) {
            let engine = world.get_resource::<annals::Annals>();
            let engine = engine.and_then(|annals| annals.event(silent.event));
            let cited = engine.map_or_else(
                || annals::word(world, annals::ENGINE),
                |engine| {
                    let did = annals::word(world, &format!("event.{}", engine.detail));
                    format!("{} {did}", engine.subject.name)
                },
            );
            let cause = Cause {
                word: cited,
                amount: None,
                event: Some(silent.event),
            };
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
        at = night + day_ms;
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
