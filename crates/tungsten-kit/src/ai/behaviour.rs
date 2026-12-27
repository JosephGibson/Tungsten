//! Behaviours (redo 8.2's second plan, §2.5, PS-16): what a mind's choice
//! runs, as a sequence of steps (`go`, `use`, `wait`, `cue`, `release`,
//! `pattern`, `meet`, `attack`, `pick_up`, `drop`) that aborts and releases
//! its place when a step fails or the holder, its object or its place
//! leaves; or a game's state machine in its place. A `go` to a meeting's
//! place re-aims as its host moves, `meet` starts the meeting (redo 8.14's
//! second plan, §2.5), `attack` strikes its object under its attack tokens
//! (§2.6), and a haul's `pick_up` hands its choice over to its cargo, which
//! `go: "drop"` and `drop` take to its cell (redo 8.9's second part, §2.4).
//!
//! In a side view (redo 8.4) a holder with a [`Walker`] and no navigator
//! takes a `go` to a spot or a cell by its walker's goal: it walks there
//! by its hops, drops and leaps, done on its arrival and failed `blocked`
//! at an end toward it; it stands when the step ends. A place's route and
//! `attack` need a navigator.

use glam::Vec2;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;
use tungsten_core::{DataRegistry, Entity, MissingAsset, SystemDesc, World, system};

use super::cover::{covered, grid_of, side_on, threat_of};
use super::meetings::{self, MEET};
use super::mind::{Choice, Mind, MindCounts, StepRun, advert_of, entry_of, holds, refused};
use super::pattern::{PATTERNS, PatternEntry, set_pattern};
use super::smart::{
    COVER, Reservations, SmartObject, advert_stocked, anchor_of, begin_use, end_using, end_work,
    leaving, release_place, spot_of,
};
use super::tokens::{self, ATTACK_SHAPE, Attack};
use crate::TIME_EPSILON;
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape, round_trip,
};
use crate::foundation::saved::{OrderKeys, order_of};
use crate::foundation::trace::{TraceKind, trace};
use crate::intent::action_input::Intent;
use crate::lifecycle::hit_stop::Stopped;
use crate::motion::drive::centre_of;
use crate::motion::slide::step_dt;
use crate::motion::top_down::TopDownMover;
use crate::nav::navigator::{
    NavGoal, Navigator, Remembered, goal_unreachable, goal_unresolved, navigate,
};
use crate::nav::walker::Walker;
use crate::overlap::interact::{Interactable, use_object};
use crate::react::cues::{CueAction, check_list, run_list};
use crate::sim::clock::SimClock;
use crate::sim::hauling::{drop_cargo, drop_point, lay_cargo, pick_up};
use crate::story::travel::destination;

/// [`MindPlugin`](crate::MindPlugin)'s stepping system, in the intent
/// phase after `think` and before `interact`.
pub const BEHAVE: &str = "behave";

/// The data kind and its shapes.
const BEHAVIOURS: &str = "behaviours";
const BEHAVIOUR: &str = "behaviour";
const BEHAVIOUR_STEP: &str = "behaviour_step";

/// The most steps a behaviour runs.
const MOST_STEPS: usize = 32;
/// How long a `use` keeps trying, game seconds.
const USE_PATIENCE: f32 = 0.5;
/// Game seconds a world hour lasts without a sim clock.
pub(super) const HOUR_SECONDS: f32 = 3_600.0;
/// How far a meeting's place drifts from a `go`'s goal before it re-aims,
/// in pixels.
const REAIM: f32 = 8.0;

/// A `go` step's form (the describe test's probe value).
pub(crate) const GO_FORM: &str = "`\"spot\"`, the held place's spot, `\"drop\"`, a haul's reserved cell, `{ \"place\": \"<room>.<place>\" }` or `{ \"remembered\": { \"within\": s, \"sense\": .. } }`, where it last sensed its quarry";
/// A `wait` step's form (the describe test's probe value).
pub(crate) const WAIT_FORM: &str = "game seconds, `\"hours\"` (the advert's hours of world time) or `\"rethink\"` (until a recheck switches)";
/// The form of a step that takes nothing.
const NOTHING_FORM: &str = "`{}`";

/// Where a `go` step walks.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Go {
    /// Where its own perception last sensed its quarry, a navigator's
    /// `remembered` goal (Sexton's step 8f).
    Remembered(Remembered),
    /// The held place's spot.
    Spot,
    /// The cell a haul's `pick_up` reserved (redo 8.9's second part, §2.4).
    Drop,
    /// A room's place, `<room>.<place>`.
    Place(String),
}

impl Serialize for Go {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Go::Spot => serializer.serialize_str("spot"),
            Go::Drop => serializer.serialize_str("drop"),
            Go::Place(place) => serde_json::json!({ "place": place }).serialize(serializer),
            Go::Remembered(goal) => serde_json::json!({ "remembered": goal }).serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Go {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        match Value::deserialize(deserializer)? {
            Value::String(text) if text == "spot" => Ok(Go::Spot),
            Value::String(text) if text == "drop" => Ok(Go::Drop),
            Value::Object(fields) if fields.len() == 1 && fields.contains_key("remembered") => {
                serde_json::from_value(fields["remembered"].clone())
                    .map(Go::Remembered)
                    .map_err(|error| D::Error::custom(format!("remembered: {error}")))
            }
            Value::Object(fields) => match (fields.len(), fields.get("place")) {
                (1, Some(Value::String(place))) if destination(place).is_some() => {
                    Ok(Go::Place(place.clone()))
                }
                _ => Err(D::Error::custom(
                    "`{ \"place\": \"<room>.<place>\" }`, each `[a-z][a-z0-9_]*`",
                )),
            },
            other => Err(D::Error::custom(format!(
                r#"{other} is none of "spot", "drop" and {{ "place": .. }}"#
            ))),
        }
    }
}

/// How long a `wait` step waits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Wait {
    /// Game seconds.
    Seconds(f32),
    /// The advert's hours of world time.
    Hours,
    /// Until a recheck switches or an abort.
    Rethink,
}

impl Serialize for Wait {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Wait::Seconds(seconds) => serializer.serialize_f32(*seconds),
            Wait::Hours => serializer.serialize_str("hours"),
            Wait::Rethink => serializer.serialize_str("rethink"),
        }
    }
}

impl<'de> Deserialize<'de> for Wait {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        match Value::deserialize(deserializer)? {
            Value::String(text) if text == "hours" => Ok(Wait::Hours),
            Value::String(text) if text == "rethink" => Ok(Wait::Rethink),
            Value::Number(number) => {
                let seconds = number.as_f64().unwrap_or(f64::NAN) as f32;
                if seconds.is_finite() && seconds >= 0.0 {
                    Ok(Wait::Seconds(seconds))
                } else {
                    Err(D::Error::custom(format!(
                        "{seconds} is negative or not finite"
                    )))
                }
            }
            other => Err(D::Error::custom(format!(
                r#"{other} is neither game seconds, "hours" nor "rethink""#
            ))),
        }
    }
}

/// A step that takes nothing: `{}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Nothing {}

/// One step of a behaviour, as data writes it: an object of exactly one
/// field.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Step {
    Go(Go),
    Use(Nothing),
    Wait(Wait),
    Cue(Vec<CueAction>),
    Release(Nothing),
    Pattern(String),
    Meet(Nothing),
    Attack(Attack),
    PickUp(Nothing),
    Drop(Nothing),
}

impl Step {
    /// Its field's name.
    fn name(&self) -> &'static str {
        match self {
            Step::Go(_) => "go",
            Step::Use(_) => "use",
            Step::Wait(_) => "wait",
            Step::Cue(_) => "cue",
            Step::Release(_) => "release",
            Step::Pattern(_) => "pattern",
            Step::Meet(_) => "meet",
            Step::Attack(_) => "attack",
            Step::PickUp(_) => "pick_up",
            Step::Drop(_) => "drop",
        }
    }
}

/// A `behaviours` entry (redo 8.2's second plan): 1 to 32 steps, or a
/// game's state machine in their place (`machine`), which reads
/// [`Mind::behaviour`] and calls [`behaviour_done`] at its end.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "BehaviourFields", into = "BehaviourFields")]
pub(crate) struct Behaviour {
    pub(crate) steps: Vec<Step>,
    pub(crate) machine: bool,
}

/// A `behaviours` entry as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BehaviourFields {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    steps: Vec<Step>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    machine: bool,
}

impl TryFrom<BehaviourFields> for Behaviour {
    type Error = String;

    fn try_from(fields: BehaviourFields) -> Result<Self, Self::Error> {
        match (fields.steps.len(), fields.machine) {
            (0, true) | (1..=MOST_STEPS, false) => {}
            (0, false) => return Err("a behaviour has `steps` or `machine: true`".into()),
            (_, true) => return Err("a behaviour has one of `steps` and `machine`".into()),
            (count, false) => {
                return Err(format!("steps: {count}, 1 to {MOST_STEPS}"));
            }
        }
        Ok(Self {
            steps: fields.steps,
            machine: fields.machine,
        })
    }
}

impl From<Behaviour> for BehaviourFields {
    fn from(behaviour: Behaviour) -> Self {
        Self {
            steps: behaviour.steps,
            machine: behaviour.machine,
        }
    }
}

/// The `behaviours` kind's load check: each `cue` list as a story list
/// with an other entity, the object; each `pattern` step's entry; each
/// `attack` step's entries and ability.
fn check_behaviour(behaviour: &Behaviour, world: &World) -> Result<(), MissingAsset> {
    for (i, step) in behaviour.steps.iter().enumerate() {
        match step {
            Step::Cue(actions) => {
                check_list(world, &format!("steps.{i}.{}", step.name()), actions, true)?;
            }
            Step::Pattern(entry)
                if world
                    .get_resource::<DataRegistry>()
                    .is_none_or(|data| data.get::<PatternEntry>(entry).is_none()) =>
            {
                return Err(MissingAsset::new(
                    format!("steps.{i}.{}", step.name()),
                    "patterns entry",
                    entry.as_str(),
                ));
            }
            Step::Attack(attack) => {
                tokens::check_attack(world, &format!("steps.{i}.{}", step.name()), attack)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Registers the `behaviours` data kind and the running `attack` steps.
pub(crate) fn register_behaviours(world: &mut World) {
    world.register_data_kind_with_assets::<Behaviour>(BEHAVIOURS, check_behaviour);
    tokens::register_attacks(world);
}

/// How a behaviour ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ending {
    /// Its last step done, or [`behaviour_done`].
    Done,
    /// The holder, its object or its place left, its `when` failed, its
    /// entry went or a recheck switched.
    Aborted,
    /// A step failed: traced, and its advert not chosen again by the holder
    /// for its far recheck.
    Failed {
        step: &'static str,
        why: &'static str,
    },
}

/// Ends `entity`'s behaviour: a running `attack` step finished, the
/// status its use holds ended, its cargo laid where it stands, its place
/// released, the mind due at its next pass.
pub(crate) fn end(world: &mut World, entity: Entity, ending: Ending) {
    tokens::finish(world, entity);
    end_use(world, entity);
    lay_cargo(world, entity);
    release_place(world, entity);
    // A walker's `go` ends with its behaviour (redo 8.4).
    if walking_a_go(world, entity) {
        stop_walking(world, entity);
    }
    let far = world
        .get::<Mind>(entity)
        .and_then(|mind| entry_of(world, mind))
        .map_or(4.0, |entry| entry.recheck.far);
    if let Ending::Failed { step, why } = ending {
        trace(world, entity, || TraceKind::Skipped {
            event: "behaviour",
            action: step,
            why,
        });
    }
    if let Some(counts) = world.get_resource_mut::<MindCounts>() {
        match ending {
            Ending::Done => counts.ended += 1,
            Ending::Aborted | Ending::Failed { .. } => counts.aborted += 1,
        }
    }
    let Some(mind) = world.get_mut::<Mind>(entity) else {
        return;
    };
    let run = &mut mind.run;
    if let (Ending::Failed { .. }, Some(choice)) = (ending, run.choice) {
        run.failed.push((choice, far));
    }
    run.behaviour = None;
    run.step = 0;
    run.stepped = StepRun::default();
    run.choice = None;
    run.released = false;
    run.due = true;
}

/// Whether `entity`'s behaviour is mid-use (redo 8.9's second part,
/// §2.9): its use holds a `using` status, or a `use` step ran before its
/// current step and no `release` since.
pub(crate) fn in_use(world: &World, entity: Entity) -> bool {
    let Some(mind) = world.get::<Mind>(entity) else {
        return false;
    };
    if mind.run.released {
        return false;
    }
    if mind.run.using.is_some() {
        return true;
    }
    let Some(name) = mind.run.behaviour.as_deref() else {
        return false;
    };
    world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<Behaviour>(name))
        .is_some_and(|behaviour| {
            behaviour
                .steps
                .iter()
                .take(mind.run.step)
                .any(|step| matches!(step, Step::Use(_)))
        })
}

/// Ends `entity`'s behaviour as abstract mode takes it over (redo 8.9's
/// second part, §2.9), with no run after it: its tokens finished and its
/// run cleared, nothing counted, traced or made due. `keep` keeps a use
/// of a choice, its `using` status, work and place, as abstract mode's
/// activity: its choice, the status's serial and the world time its
/// advert's hours end at, once its wait for them began, returned. Otherwise
/// the use ends and its place is released. Its cargo is laid either way.
pub(crate) fn end_for_abstract(
    world: &mut World,
    entity: Entity,
    keep: bool,
) -> Option<(Choice, Option<u64>, Option<u64>)> {
    tokens::finish(world, entity);
    let choice = keep
        .then(|| world.get::<Mind>(entity).and_then(|mind| mind.run.choice))
        .flatten();
    let kept = choice.map(|choice| {
        let mind = world.get_mut::<Mind>(entity);
        let (using, hours) = mind.map_or((None, None), |mind| {
            (mind.run.using.take(), mind.run.stepped.until)
        });
        (choice, using, hours)
    });
    if kept.is_none() {
        end_use(world, entity);
    }
    lay_cargo(world, entity);
    if kept.is_none() {
        release_place(world, entity);
    }
    stand(world, entity);
    if let Some(mind) = world.get_mut::<Mind>(entity) {
        let run = &mut mind.run;
        run.behaviour = None;
        run.step = 0;
        run.stepped = StepRun::default();
        run.choice = None;
        run.released = false;
        run.due = false;
    }
    kept
}

/// Ends the status `entity`'s use holds and the work it does, if any
/// (redo 8.9's second part, §2.3, §2.6): at its behaviour's end, its
/// `release`, a second `use` and a switch to another behaviour.
pub(crate) fn end_use(world: &mut World, entity: Entity) {
    let serial = world
        .get_mut::<Mind>(entity)
        .and_then(|mind| mind.run.using.take());
    if let Some(serial) = serial {
        end_using(world, entity, serial);
    }
    end_work(world, entity);
}

/// Stands `entity` still: its walk ended and a zero movement written.
pub(crate) fn stand(world: &mut World, entity: Entity) {
    end_walk(world, entity);
    if let Some(intent) = world.get_mut::<Intent>(entity) {
        intent.set_movement(Vec2::ZERO);
    }
}

/// Ends `entity`'s walk: its navigator off, its walker's goal cleared and
/// the walker off, and neither for the end of a hold to turn on again.
pub(crate) fn end_walk(world: &mut World, entity: Entity) {
    if let Some(navigator) = world.get_mut::<Navigator>(entity) {
        navigator.set_on(false);
    }
    stop_walking(world, entity);
    if let Some(mind) = world.get_mut::<Mind>(entity)
        && mind.run.held.is_some()
    {
        mind.run.held = Some(false);
    }
}

/// Whether `entity`'s running step is a `go` its walker took up (redo
/// 8.4): a side-on holder's begun `go` to a spot or a cell, whose goal is
/// the mind's own.
fn walking_a_go(world: &World, entity: Entity) -> bool {
    world
        .get::<Mind>(entity)
        .is_some_and(|mind| mind.run.stepped.begun)
        && side_on(world, entity)
        && matches!(
            current(world, entity),
            Some((Some(Act::GoSpot | Act::GoDrop), false, _))
        )
}

/// Clears `entity`'s walker's goal and turns the walker off, so it writes
/// its stop (redo 8.4).
fn stop_walking(world: &mut World, entity: Entity) {
    if let Some(walker) = world.get_mut::<Walker>(entity) {
        walker.set_goal(None);
        walker.set_on(false);
    }
}

/// Ends `holder`'s running behaviour as done (redo 8.2's second plan): what
/// a game's state machine calls at a `machine` behaviour's end. Its place
/// is released and its mind chooses again at the next step. False when it
/// runs none.
pub fn behaviour_done(world: &mut World, holder: Entity) -> bool {
    if world
        .get::<Mind>(holder)
        .is_none_or(|mind| mind.run.behaviour.is_none())
    {
        return false;
    }
    end(world, holder, Ending::Done);
    true
}

/// [`BEHAVE`], for [`MindPlugin`](crate::MindPlugin) to order.
pub(crate) fn behave_system() -> SystemDesc {
    let mut behaver = Behaver::default();
    system(BEHAVE, move |world: &mut World| behaver.run(world))
}

/// The behave system's scratch list.
#[derive(Default)]
struct Behaver {
    minds: Vec<Entity>,
    /// The step's sort keys beside their entities, kept ([`Order::sort`]).
    keys: OrderKeys,
}

impl Behaver {
    fn run(&mut self, world: &mut World) {
        if !world.has_any::<Mind>() {
            return;
        }
        let dt = step_dt(world);
        if dt <= 0.0 {
            return;
        }
        let order = order_of(world);
        self.minds.clear();
        self.minds
            .extend(world.query::<(Entity, &Mind)>().map(|(entity, _)| entity));
        order.sort(&mut self.minds, &mut self.keys);
        Stopped::of(world).drop_from(&mut self.minds);
        for at in 0..self.minds.len() {
            behave(world, self.minds[at], dt);
        }
    }
}

/// What a step does this pass, its heap parts read again when it runs.
#[derive(Debug, Clone, Copy)]
enum Act {
    GoSpot,
    GoDrop,
    GoPlace,
    GoRemembered(Remembered),
    Use,
    Wait(Wait),
    Cue,
    Release,
    Pattern,
    Meet,
    Attack,
    PickUp,
    Drop,
}

impl Act {
    fn of(step: &Step) -> Self {
        match step {
            Step::Go(Go::Spot) => Act::GoSpot,
            Step::Go(Go::Drop) => Act::GoDrop,
            Step::Go(Go::Place(_)) => Act::GoPlace,
            Step::Go(Go::Remembered(goal)) => Act::GoRemembered(*goal),
            Step::Use(_) => Act::Use,
            Step::Wait(wait) => Act::Wait(*wait),
            Step::Cue(_) => Act::Cue,
            Step::Release(_) => Act::Release,
            Step::Pattern(_) => Act::Pattern,
            Step::Meet(_) => Act::Meet,
            Step::Attack(_) => Act::Attack,
            Step::PickUp(_) => Act::PickUp,
            Step::Drop(_) => Act::Drop,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Act::GoSpot | Act::GoDrop | Act::GoPlace | Act::GoRemembered(_) => "go",
            Act::Use => "use",
            Act::Wait(_) => "wait",
            Act::Cue => "cue",
            Act::Release => "release",
            Act::Pattern => "pattern",
            Act::Meet => "meet",
            Act::Attack => "attack",
            Act::PickUp => "pick_up",
            Act::Drop => "drop",
        }
    }
}

/// Where a step stands.
pub(crate) enum Progress {
    Done,
    Waiting,
    Failed(&'static str),
}

/// The current step of `entity`'s behaviour, `None` past its last; the
/// behaviour and its choice. An entry gone reads as no step.
fn current(world: &World, entity: Entity) -> Option<(Option<Act>, bool, Option<Choice>)> {
    let mind = world.get::<Mind>(entity)?;
    let name = mind.run.behaviour.as_deref()?;
    let behaviour = world
        .get_resource::<DataRegistry>()
        .and_then(|data| data.get::<Behaviour>(name));
    let Some(behaviour) = behaviour else {
        return Some((None, false, mind.run.choice));
    };
    Some((
        behaviour.steps.get(mind.run.step).map(Act::of),
        behaviour.machine,
        mind.run.choice,
    ))
}

/// One mind's step: its hold, its aborts and its behaviour's steps, as
/// many as finish at once.
fn behave(world: &mut World, entity: Entity, dt: f32) {
    tokens::settle(world, entity);
    if refused(world, entity).is_some() {
        return;
    }
    let Some(mind) = world.get::<Mind>(entity) else {
        return;
    };
    let Some(entry) = entry_of(world, mind) else {
        return;
    };
    let held = mind.run.held;
    let running = mind.run.behaviour.is_some();
    if holds(world, entity, entry) {
        if held.is_none() {
            start_hold(world, entity);
        }
        return;
    }
    if let Some(was_on) = held {
        if was_on && let Some(navigator) = world.get_mut::<Navigator>(entity) {
            navigator.set_on(true);
        } else if was_on
            && side_on(world, entity)
            && let Some(walker) = world.get_mut::<Walker>(entity)
        {
            // A side-on holder's walker comes back on (redo 8.4); a `go`
            // sets its goal again.
            walker.set_on(true);
        }
        if let Some(mind) = world.get_mut::<Mind>(entity) {
            mind.run.held = None;
        }
    }
    if leaving(world, entity) {
        if running {
            end(world, entity, Ending::Aborted);
            stand(world, entity);
        }
        return;
    }
    for _ in 0..=MOST_STEPS {
        let Some((act, machine, choice)) = current(world, entity) else {
            return;
        };
        if machine {
            return;
        }
        if let Some(choice) = choice
            && lost(world, entity, choice)
        {
            // A host's run ends with its meeting, as the meeting's end
            // ends it whichever comes first.
            let ending = if choice.advert == MEET && choice.square.is_none() {
                Ending::Done
            } else {
                Ending::Aborted
            };
            end(world, entity, ending);
            return;
        }
        if let Some(choice) = choice
            && !cover_holds(world, entity, choice)
        {
            trace(world, entity, || TraceKind::Skipped {
                event: "behaviour",
                action: "cover",
                why: "cover lost",
            });
            if let Some(counts) = world.get_resource_mut::<MindCounts>() {
                counts.lost += 1;
            }
            end(world, entity, Ending::Aborted);
            return;
        }
        let Some(act) = act else {
            end(world, entity, Ending::Done);
            return;
        };
        match run_step(world, entity, act, choice, dt) {
            Progress::Done => {
                if let Some(mind) = world.get_mut::<Mind>(entity) {
                    mind.run.step += 1;
                    mind.run.stepped = StepRun::default();
                }
            }
            Progress::Waiting => return,
            Progress::Failed(why) => {
                end(
                    world,
                    entity,
                    Ending::Failed {
                        step: act.name(),
                        why,
                    },
                );
                return;
            }
        }
    }
}

/// Whether `entity`'s choice is lost: its object left play or lost the
/// advert, the advert's `when` fails, or its place was dropped before its
/// `release` step; a cover point's placement gone, or its place dropped; a
/// host's meeting ended.
pub(crate) fn lost(world: &World, entity: Entity, choice: Choice) -> bool {
    if choice.advert == MEET && choice.square.is_none() {
        return !meetings::hosts(world, entity, choice.object);
    }
    let released = world
        .get::<Mind>(entity)
        .is_some_and(|mind| mind.run.released);
    if choice.square.is_some() {
        let held = world
            .get_resource::<Reservations>()
            .and_then(|reservations| reservations.of(entity))
            .is_some_and(|held| {
                held.object == choice.object
                    && held.advert == COVER
                    && held.cover.map(|(square, _)| square) == choice.square
            });
        return !world.is_alive(choice.object) || (!released && !held);
    }
    let advert = world
        .get::<SmartObject>(choice.object)
        .and_then(|smart| smart.adverts().get(usize::from(choice.advert)));
    let Some(advert) = advert else {
        return true;
    };
    if leaving(world, choice.object) || !advert.offered(world, choice.object, entity) {
        return true;
    }
    let held = world
        .get_resource::<Reservations>()
        .and_then(|reservations| reservations.of(entity))
        .is_some_and(|held| held.object == choice.object && held.advert == choice.advert);
    !released && !held
}

/// Where `entity`'s choice stands: its held place's spot, else its first
/// place's; a cover point's footprint centre.
fn spot(world: &World, entity: Entity, choice: Choice) -> Option<Vec2> {
    if let Some(square) = choice.square {
        let held = world
            .get_resource::<Reservations>()
            .and_then(|reservations| reservations.of(entity))
            .and_then(|held| held.cover)
            .filter(|(held, _)| *held == square)
            .map(|(_, spot)| spot);
        return held.or_else(|| {
            let centre = centre_of(world, entity)?;
            let (grid, _) = grid_of(world, entity, centre)?;
            let index = grid.index(u32::from(square.col), u32::from(square.row));
            Some(grid.footprint_centre(index, square.k))
        });
    }
    let advert = world
        .get::<SmartObject>(choice.object)?
        .adverts()
        .get(usize::from(choice.advert))?;
    let place = world
        .get_resource::<Reservations>()
        .and_then(|reservations| reservations.of(entity))
        .filter(|held| held.object == choice.object && held.advert == choice.advert)
        .map_or(0, |held| held.place);
    spot_of(world, choice.object, advert, place, entity)
}

/// Whether `entity`'s held cover point still covers it (redo 8.2's §2.7):
/// its footprint free on its grid as last built and, while it has a
/// threat, the walk toward it still meeting a blocked cell. Any other
/// choice holds.
fn cover_holds(world: &World, entity: Entity, choice: Choice) -> bool {
    let Some(square) = choice.square else {
        return true;
    };
    let (Some(mind), Some(centre)) = (world.get::<Mind>(entity), centre_of(world, entity)) else {
        return true;
    };
    let Some(entry) = entry_of(world, mind) else {
        return true;
    };
    let Some((grid, _)) =
        grid_of(world, entity, centre).filter(|(grid, _)| grid.placement == choice.object)
    else {
        return true;
    };
    let index = grid.index(u32::from(square.col), u32::from(square.row));
    grid.holds(index, square.k)
        && threat_of(world, entity, entry).is_none_or(|threat| covered(grid, square, threat.point))
}

/// Runs one step of `entity`'s behaviour.
fn run_step(
    world: &mut World,
    entity: Entity,
    act: Act,
    choice: Option<Choice>,
    dt: f32,
) -> Progress {
    let stepped = world
        .get::<Mind>(entity)
        .map(|mind| mind.run.stepped)
        .unwrap_or_default();
    match act {
        Act::GoSpot | Act::GoDrop | Act::GoPlace | Act::GoRemembered(_) => {
            if !world.has::<Navigator>(entity) {
                if matches!(act, Act::GoSpot | Act::GoDrop) && world.has::<Walker>(entity) {
                    return walk_to(world, entity, act, choice, stepped);
                }
                return Progress::Failed("no navigator");
            }
            if !stepped.begun {
                let goal = match act {
                    Act::GoPlace => match place_of(world, entity) {
                        Some(place) => NavGoal::place(place),
                        None => return Progress::Failed("no place"),
                    },
                    Act::GoDrop => match drop_point(world, entity) {
                        Some(at) => NavGoal::point(at),
                        None => return Progress::Failed("no cell"),
                    },
                    Act::GoRemembered(goal) if goal.recalls(world, entity) => {
                        NavGoal::remembered(goal.within, goal.sense)
                    }
                    Act::GoRemembered(_) => return Progress::Failed("no memory"),
                    _ => match choice.and_then(|choice| spot(world, entity, choice)) {
                        Some(at) => NavGoal::point(at),
                        None => return Progress::Failed("no spot"),
                    },
                };
                if let Some(navigator) = world.get_mut::<Navigator>(entity) {
                    navigator.set_on(true);
                }
                navigate(world, entity, goal);
                set_stepped(world, entity, |stepped| stepped.begun = true);
                return Progress::Waiting;
            }
            // A meeting's place moves with its host: the walk re-aims (A17).
            if let (Act::GoSpot, Some(choice)) = (act, choice)
                && meetings::is_meeting(world, choice)
                && let Some(live) = spot(world, entity, choice)
                && world
                    .get::<Navigator>(entity)
                    .and_then(Navigator::goal_point)
                    .is_some_and(|goal| goal.distance(live) > REAIM)
            {
                navigate(world, entity, NavGoal::point(live));
                return Progress::Waiting;
            }
            // Forgotten on the way: there is nowhere left to go.
            if let Act::GoRemembered(goal) = act
                && !goal.recalls(world, entity)
            {
                return Progress::Done;
            }
            let arrived = world
                .get::<Navigator>(entity)
                .is_some_and(Navigator::arrived);
            // What it recalls and cannot walk toward is on another floor.
            let lost = matches!(act, Act::GoRemembered(_)) && goal_unresolved(world, entity);
            if arrived {
                Progress::Done
            } else if lost || goal_unreachable(world, entity) {
                Progress::Failed("unreachable")
            } else {
                Progress::Waiting
            }
        }
        Act::Use => {
            let Some(choice) = choice else {
                return Progress::Done;
            };
            let object = choice.object;
            // A use its object's stock cannot meet fails before its press
            // (redo 8.9's second part, §2.3).
            let index = usize::from(choice.advert);
            let advert = choice.square.is_none() && choice.advert != COVER;
            if advert && !advert_stocked(world, object, index) {
                return Progress::Failed("out of stock");
            }
            if !world.has::<Interactable>(object) || use_object(world, entity, object) {
                if !advert {
                    return Progress::Done;
                }
                // A run holds one `using` status: a second use ends the first's.
                end_use(world, entity);
                return match begin_use(world, entity, object, index) {
                    Ok(serial) => {
                        if let Some(mind) = world.get_mut::<Mind>(entity) {
                            mind.run.using = serial;
                        }
                        Progress::Done
                    }
                    Err(why) => Progress::Failed(why),
                };
            }
            let elapsed = stepped.elapsed + dt;
            set_stepped(world, entity, |stepped| stepped.elapsed = elapsed);
            if elapsed >= USE_PATIENCE - TIME_EPSILON {
                Progress::Failed("out of reach or refused")
            } else {
                Progress::Waiting
            }
        }
        Act::Wait(Wait::Rethink) => Progress::Waiting,
        Act::Wait(Wait::Seconds(seconds)) => {
            let elapsed = stepped.elapsed + dt;
            set_stepped(world, entity, |stepped| stepped.elapsed = elapsed);
            if elapsed >= seconds - TIME_EPSILON {
                Progress::Done
            } else {
                Progress::Waiting
            }
        }
        Act::Wait(Wait::Hours) => {
            let hours = choice
                .and_then(|choice| {
                    let entry = entry_of(world, world.get::<Mind>(entity)?)?;
                    advert_of(world, entry, choice).map(super::smart::Advert::hours)
                })
                .unwrap_or(0.0);
            if let Some(clock) = world.get_resource::<SimClock>() {
                let now = clock.now();
                let until = stepped.until.unwrap_or_else(|| {
                    let calendar = clock.calendar_in_use();
                    let hour_ms = calendar.day_ms() / u64::from(calendar.hours_per_day().max(1));
                    now + (f64::from(hours) * hour_ms as f64).round() as u64
                });
                set_stepped(world, entity, |stepped| {
                    stepped.begun = true;
                    stepped.until = Some(until);
                });
                if now >= until {
                    Progress::Done
                } else {
                    Progress::Waiting
                }
            } else {
                let elapsed = stepped.elapsed + dt;
                set_stepped(world, entity, |stepped| stepped.elapsed = elapsed);
                if elapsed >= hours * HOUR_SECONDS - TIME_EPSILON {
                    Progress::Done
                } else {
                    Progress::Waiting
                }
            }
        }
        Act::Cue => {
            let actions = cue_of(world, entity);
            let object = choice.map(|choice| choice.object);
            let at = choice
                .and_then(|choice| spot(world, entity, choice))
                .or_else(|| object.and_then(|object| anchor_of(world, object)))
                .unwrap_or(Vec2::ZERO);
            if let Some(actions) = actions {
                run_list(world, &actions, Some(entity), object, at);
            }
            Progress::Done
        }
        Act::Release => {
            end_use(world, entity);
            release_place(world, entity);
            if let Some(mind) = world.get_mut::<Mind>(entity) {
                mind.run.released = true;
            }
            Progress::Done
        }
        Act::Pattern => match pattern_step_of(world, entity) {
            Some(entry) if set_pattern(world, entity, &entry) => Progress::Done,
            _ => Progress::Failed("no pattern"),
        },
        Act::Meet => match choice {
            Some(choice) if meetings::start(world, entity, choice.object) => Progress::Done,
            _ => Progress::Failed("no meeting"),
        },
        Act::Attack => tokens::attack(world, entity, choice, dt),
        // The item leaves with its pick-up, so its place goes and the run
        // carries on by its cargo, its choice handed over (§2.4).
        Act::PickUp => match choice {
            Some(choice) => match pick_up(world, entity, choice.object) {
                Ok(()) => {
                    release_place(world, entity);
                    if let Some(mind) = world.get_mut::<Mind>(entity) {
                        mind.run.choice = None;
                    }
                    Progress::Done
                }
                Err(why) => Progress::Failed(why),
            },
            None => Progress::Failed("no item"),
        },
        Act::Drop => match drop_cargo(world, entity) {
            Ok(()) => Progress::Done,
            Err(why) => Progress::Failed(why),
        },
    }
}

/// A `go` step on a holder with a walker and no navigator (redo 8.4): the
/// walker on, its goal the step's point, set again should a hold have
/// cleared it and re-aimed as a navigator's is; done on its arrival and
/// failed `blocked` at an end toward it, standing either way.
fn walk_to(
    world: &mut World,
    entity: Entity,
    act: Act,
    choice: Option<Choice>,
    stepped: StepRun,
) -> Progress {
    let goal = world.get::<Walker>(entity).and_then(Walker::goal);
    if !stepped.begun || goal.is_none() {
        let at = match act {
            Act::GoDrop => drop_point(world, entity).ok_or("no cell"),
            _ => choice
                .and_then(|choice| spot(world, entity, choice))
                .ok_or("no spot"),
        };
        let at = match at {
            Ok(at) => at,
            Err(why) => return Progress::Failed(why),
        };
        if let Some(walker) = world.get_mut::<Walker>(entity) {
            walker.set_on(true);
            walker.set_goal(Some(at));
        }
        set_stepped(world, entity, |stepped| stepped.begun = true);
        return Progress::Waiting;
    }
    // A meeting's place moves with its host: the walk re-aims (A17).
    if let (Act::GoSpot, Some(choice)) = (act, choice)
        && meetings::is_meeting(world, choice)
        && let Some(live) = spot(world, entity, choice)
        && goal.is_some_and(|goal| goal.distance(live) > REAIM)
    {
        if let Some(walker) = world.get_mut::<Walker>(entity) {
            walker.set_goal(Some(live));
        }
        return Progress::Waiting;
    }
    let (arrived, blocked) = world
        .get::<Walker>(entity)
        .map_or((false, false), |walker| {
            (walker.arrived(), walker.blocked())
        });
    if arrived {
        stop_walking(world, entity);
        Progress::Done
    } else if blocked {
        stop_walking(world, entity);
        Progress::Failed("blocked")
    } else {
        Progress::Waiting
    }
}

/// Changes `entity`'s step state.
fn set_stepped(world: &mut World, entity: Entity, change: impl FnOnce(&mut StepRun)) {
    if let Some(mind) = world.get_mut::<Mind>(entity) {
        change(&mut mind.run.stepped);
    }
}

/// The current step's `pattern` entry, read from its entry.
fn pattern_step_of(world: &World, entity: Entity) -> Option<String> {
    let mind = world.get::<Mind>(entity)?;
    let behaviour = world
        .get_resource::<DataRegistry>()?
        .get::<Behaviour>(mind.run.behaviour.as_deref()?)?;
    match behaviour.steps.get(mind.run.step)? {
        Step::Pattern(entry) => Some(entry.clone()),
        _ => None,
    }
}

/// The current step's `go` place, read from its entry.
fn place_of(world: &World, entity: Entity) -> Option<String> {
    let mind = world.get::<Mind>(entity)?;
    let behaviour = world
        .get_resource::<DataRegistry>()?
        .get::<Behaviour>(mind.run.behaviour.as_deref()?)?;
    match behaviour.steps.get(mind.run.step)? {
        Step::Go(Go::Place(place)) => Some(place.clone()),
        _ => None,
    }
}

/// The current step's `cue` list, read from its entry.
fn cue_of(world: &World, entity: Entity) -> Option<Vec<CueAction>> {
    let mind = world.get::<Mind>(entity)?;
    let behaviour = world
        .get_resource::<DataRegistry>()?
        .get::<Behaviour>(mind.run.behaviour.as_deref()?)?;
    match behaviour.steps.get(mind.run.step)? {
        Step::Cue(actions) => Some(actions.clone()),
        _ => None,
    }
}

/// A hold's start: the navigator off, a zero movement written and the
/// mover's kept velocity halted, so a decelerating mover stops at once; a
/// walker's goal cleared and the walker off, a side-on holder's kept on
/// or off for the hold's end as a navigator is (redo 8.4).
fn start_hold(world: &mut World, entity: Entity) {
    let was_on = world.get::<Navigator>(entity).is_some_and(Navigator::is_on)
        || (side_on(world, entity) && world.get::<Walker>(entity).is_some_and(Walker::is_on));
    if let Some(navigator) = world.get_mut::<Navigator>(entity) {
        navigator.set_on(false);
    }
    if let Some(intent) = world.get_mut::<Intent>(entity) {
        intent.set_movement(Vec2::ZERO);
    }
    if let Some(mover) = world.get_mut::<TopDownMover>(entity) {
        mover.halt();
    }
    stop_walking(world, entity);
    if let Some(mind) = world.get_mut::<Mind>(entity) {
        mind.run.held = Some(was_on);
    }
}

/// The descriptions of the `behaviours` kind and its shapes.
pub(crate) fn describe_behaviours(world: &mut World) {
    describe_kind(
        world,
        BEHAVIOURS,
        "A `behaviour`: the steps a mind's choice runs, or a game's state machine in their place.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            BEHAVIOUR,
            "What a choice runs: steps in order, aborting and releasing its place when a step fails or the holder, its object or its place leaves; or `machine`, a game's state machine reading the mind's behaviour and ending it.",
        )
        .one_of()
        .field(FieldDescription::new(
            "steps",
            FieldType::List(Box::new(FieldType::Shape(BEHAVIOUR_STEP))),
            "1 to 32 steps",
        ))
        .field(FieldDescription::new(
            "machine",
            FieldType::Bool,
            "`true`: a game's state machine runs it and calls `behaviour_done` at its end",
        ))
        .sample(r#"{ "steps": [{ "go": "spot" }, { "wait": 2.0 }] }"#)
        .roundtrip(round_trip::<Behaviour>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            BEHAVIOUR_STEP,
            "One step of a behaviour: exactly one of its fields.",
        )
        .one_of()
        .field(FieldDescription::new(
            "go",
            FieldType::Object(GO_FORM),
            "the navigator walked to the held place's spot, a haul's reserved cell or a room's place; done on arrival, failed when unreachable. With a walker and no navigator, a spot or a cell by the walker's goal, failed `blocked` at an end",
        ))
        .field(FieldDescription::new(
            "use",
            FieldType::Object(NOTHING_FORM),
            "the object used as an interactor's press uses it, within reach; failed after 0.5 s out of reach or refused",
        ))
        .field(FieldDescription::new(
            "wait",
            FieldType::Object(WAIT_FORM),
            "the next steps held for game seconds, the advert's hours of world time, or until a recheck switches",
        ))
        .field(FieldDescription::new(
            "cue",
            FieldType::List(Box::new(FieldType::Shape("cue_action"))),
            "cue actions run at once with the holder as subject and the object as other, at the spot, as a story list",
        ))
        .field(FieldDescription::new(
            "release",
            FieldType::Object(NOTHING_FORM),
            "the place released; the steps run on",
        ))
        .field(FieldDescription::new(
            "pattern",
            FieldType::Data(PATTERNS),
            "the holder's pattern switched to this `patterns` entry from its next steer; failed without a pattern",
        ))
        .field(FieldDescription::new(
            "meet",
            FieldType::Object(NOTHING_FORM),
            "the held meeting started: both sides face each other and a host with a mind runs its `meet.host`; failed without an agreed meeting",
        ))
        .field(FieldDescription::new(
            "attack",
            FieldType::Shape(ATTACK_SHAPE),
            "the object attacked under its attack tokens: pressing without a token, closing with one and striking within reach; done after its strike's recovery",
        ))
        .field(FieldDescription::new(
            "pick_up",
            FieldType::Object(NOTHING_FORM),
            "the object's ground item taken whole as the holder's `hauling` cargo, the free stockpile cell nearest it that accepts it reserved, the place released and the run carried on by the cargo; failed without an item or a free cell",
        ))
        .field(FieldDescription::new(
            "drop",
            FieldType::Object(NOTHING_FORM),
            "the cargo laid in its reserved cell, onto an equal stack there with room, and tagged `hauling.stored`; failed without cargo or with the cell taken, which lays the cargo where the holder stands",
        ))
        .sample(r#"{ "go": "spot" }"#)
        .roundtrip(round_trip::<Step>),
    );
    tokens::describe_attack(world);
}

#[cfg(test)]
#[path = "../tests/behaviours.rs"]
mod tests;
