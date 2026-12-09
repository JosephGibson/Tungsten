//! The per-entity state machine: a state with enter, exit and update hooks,
//! visited once a fixed step.

use std::fmt;

use serde::{Deserialize, Serialize};
use tungsten_core::{Entity, Plugin, Schedule, Time, World, system};

use crate::foundation::inspect::register_rows_with;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::lifecycle::hit_stop::Stopped;

/// A hook a state runs: the world and the entity whose machine it is.
type Hook = fn(&mut World, Entity);

/// An entity's state, of the game's type `S`: a boss's phases, an enemy's
/// patrol and chase. [`StateMachinePlugin<S>`]'s system visits it once a
/// fixed step and runs the hooks the game registered for its states.
/// [`go`](Self::go) asks for the next state, which the next visit enters;
/// [`elapsed`](Self::elapsed) reads the game time spent in the current
/// one. A game [holds](Self::set_held) the machine of an entity that must
/// not think, a stunned or a far-off one: no visit runs until it lets go.
///
/// It is data: a save holds its state, the one before, its elapsed, a
/// pending `go`, whether its first visit ran and whether it is held, as
/// `{ "state", "previous", "elapsed", "next", "entered", "held" }` with the
/// states in `S`'s own form. So a loaded machine's first visit is the one
/// the uninterrupted run would have made: it runs no enter hook again, and
/// a pending `go` is entered then, the old state's exit hook first.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Entity, Plugin, Schedule, Stage, Time, World};
/// use tungsten_kit::{StateMachine, StateMachinePlugin};
///
/// #[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// enum Boss {
///     Idle,
///     Charge,
/// }
///
/// /// How many charges the boss has started.
/// struct Charges(u32);
///
/// fn idle(world: &mut World, boss: Entity) {
///     let machine = world.get_mut::<StateMachine<Boss>>(boss).unwrap();
///     if machine.elapsed() >= 0.5 {
///         machine.go(Boss::Charge);
///     }
/// }
///
/// fn charge(world: &mut World, _boss: Entity) {
///     world.resource_mut::<Charges>().0 += 1;
/// }
///
/// let mut world = World::new();
/// world.insert_resource(Time::new());
/// world.insert_resource(Charges(0));
/// let mut schedule = Schedule::new();
/// StateMachinePlugin::<Boss>::new("boss_states")
///     .on_update(Boss::Idle, idle)
///     .on_enter(Boss::Charge, charge)
///     .build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
///
/// let boss = world.spawn_with((StateMachine::new(Boss::Idle),));
/// for _ in 0..40 {
///     world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
///     schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
/// }
/// let machine = world.get::<StateMachine<Boss>>(boss).unwrap();
/// assert_eq!(machine.state(), Boss::Charge);
/// assert_eq!(machine.previous(), Some(Boss::Idle));
/// assert_eq!(world.resource::<Charges>().0, 1);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    bound(
        serialize = "S: Serialize + Copy",
        deserialize = "S: Deserialize<'de> + Copy"
    ),
    try_from = "MachineSave<S>",
    into = "MachineSave<S>"
)]
pub struct StateMachine<S> {
    state: S,
    previous: Option<S>,
    elapsed: f32,
    next: Option<S>,
    /// Its first visit has run.
    entered: bool,
    /// The game holds it: no visit runs.
    held: bool,
}

/// A machine as a save writes it, before its values are checked.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MachineSave<S> {
    state: S,
    previous: Option<S>,
    elapsed: f32,
    next: Option<S>,
    entered: bool,
    held: bool,
}

impl<S> TryFrom<MachineSave<S>> for StateMachine<S> {
    type Error = String;

    fn try_from(save: MachineSave<S>) -> Result<Self, Self::Error> {
        if !(save.elapsed.is_finite() && save.elapsed >= 0.0) {
            return Err(format!(
                "elapsed: must be finite and >= 0 (got {})",
                save.elapsed
            ));
        }
        Ok(Self {
            state: save.state,
            previous: save.previous,
            elapsed: save.elapsed,
            next: save.next,
            entered: save.entered,
            held: save.held,
        })
    }
}

impl<S> From<StateMachine<S>> for MachineSave<S> {
    fn from(machine: StateMachine<S>) -> Self {
        Self {
            state: machine.state,
            previous: machine.previous,
            elapsed: machine.elapsed,
            next: machine.next,
            entered: machine.entered,
            held: machine.held,
        }
    }
}

impl<S: Copy + Eq + 'static> StateMachine<S> {
    /// A machine that enters `initial` at its first visit, unless
    /// [`go`](Self::go) asks for another state first.
    #[must_use]
    pub fn new(initial: S) -> Self {
        Self {
            state: initial,
            previous: None,
            elapsed: 0.0,
            next: None,
            entered: false,
            held: false,
        }
    }

    /// The current state.
    #[must_use]
    pub fn state(&self) -> S {
        self.state
    }

    /// The state before the last transition; `None` before the first.
    #[must_use]
    pub fn previous(&self) -> Option<S> {
        self.previous
    }

    /// The game time spent in the current state, in seconds, up to the end
    /// of its last visit.
    #[must_use]
    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    /// Asks for `next`, which the next visit enters: the current state's
    /// exit hook runs, then `next`'s enter hook. A `go` made during a
    /// visit waits for the next step; the last call before a visit wins,
    /// and a `go` to the current state enters it again.
    pub fn go(&mut self, next: S) {
        self.next = Some(next);
    }

    /// The machine, its first state already `seconds` in (redo 7.10g): a
    /// second turret's cycle half a second behind the first. The first
    /// visit still runs the state's enter hook, and its
    /// [`elapsed`](Self::elapsed) counts on from `seconds`, so a timed
    /// transition ([`StateMachinePlugin::after`]) comes that much sooner.
    ///
    /// # Panics
    ///
    /// When `seconds` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn starting_at(mut self, seconds: f32) -> Self {
        assert!(
            seconds.is_finite() && seconds >= 0.0,
            "StateMachine::starting_at: seconds must be finite and >= 0 (got {seconds})"
        );
        self.elapsed = seconds;
        self
    }

    /// The state a [`go`](Self::go) asked for, which the next visit
    /// enters; `None` when none waits.
    #[must_use]
    pub fn pending(&self) -> Option<S> {
        self.next
    }

    /// Holds it, or lets it go: a held machine is not visited, so a
    /// pending [`go`](Self::go) waits, no hook runs and its
    /// [`elapsed`](Self::elapsed) stands until it is let go. A game holds
    /// a stunned, frozen or far-off entity's machine.
    pub fn set_held(&mut self, held: bool) {
        self.held = held;
    }

    /// Whether it is held.
    #[must_use]
    pub fn is_held(&self) -> bool {
        self.held
    }
}

/// Registers the system that visits every [`StateMachine<S>`], under the
/// name the game passes, in the intent phase: after the timers and before
/// the movers and `physics_step`. So an update hook that writes a body's
/// `Velocity` moves it in the same step, and a paused game, which runs no
/// step, holds every machine; a step of 0 visits nothing.
///
/// Each step it visits the machines in entity order, skipping the held
/// ones. A first visit enters the state `go` asked for, else the initial
/// one, and runs its enter hook. A later visit with a pending `go` runs the
/// old state's exit hook, then the new state's enter hook, and resets
/// `elapsed`. Every visit then runs the current state's update hook and
/// adds the step to `elapsed`. A hook that despawns its entity or removes
/// its machine ends that visit. A timed transition
/// ([`after`](Self::after)) then asks for its next state once the state's
/// `elapsed` reaches its seconds, unless a `go` waits, so the next visit
/// enters it: a charge and fire cycle in data's place.
///
/// Hooks are plain `fn` pointers. See [`StateMachine`] for an example.
pub struct StateMachinePlugin<S> {
    name: &'static str,
    hooks: Hooks<S>,
}

/// A plugin's hooks, by state.
struct Hooks<S> {
    enter: Vec<(S, Hook)>,
    exit: Vec<(S, Hook)>,
    update: Vec<(S, Hook)>,
    /// Timed transitions: a state, its seconds and the next state.
    after: Vec<(S, f32, S)>,
}

impl<S: Copy> Clone for Hooks<S> {
    fn clone(&self) -> Self {
        Self {
            enter: self.enter.clone(),
            exit: self.exit.clone(),
            update: self.update.clone(),
            after: self.after.clone(),
        }
    }
}

/// Seconds a timed state treats as already passed, so a state of whole
/// steps ends on its last step whatever the sum's rounding.
const AFTER_EPSILON: f32 = 1e-4;

impl<S: Copy + Eq + 'static> StateMachinePlugin<S> {
    /// A plugin with no hooks, its system named `name`.
    #[must_use]
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            hooks: Hooks {
                enter: Vec::new(),
                exit: Vec::new(),
                update: Vec::new(),
                after: Vec::new(),
            },
        }
    }

    /// The plugin, running `hook` when a machine enters `state`.
    ///
    /// # Panics
    ///
    /// When `state` already has an enter hook.
    #[must_use]
    #[track_caller]
    pub fn on_enter(mut self, state: S, hook: fn(&mut World, Entity)) -> Self {
        add_hook(&mut self.hooks.enter, state, hook, "on_enter");
        self
    }

    /// The plugin, running `hook` when a machine leaves `state`.
    ///
    /// # Panics
    ///
    /// When `state` already has an exit hook.
    #[must_use]
    #[track_caller]
    pub fn on_exit(mut self, state: S, hook: fn(&mut World, Entity)) -> Self {
        add_hook(&mut self.hooks.exit, state, hook, "on_exit");
        self
    }

    /// The plugin, running `hook` at each visit of a machine in `state`.
    ///
    /// # Panics
    ///
    /// When `state` already has an update hook.
    #[must_use]
    #[track_caller]
    pub fn on_update(mut self, state: S, hook: fn(&mut World, Entity)) -> Self {
        add_hook(&mut self.hooks.update, state, hook, "on_update");
        self
    }

    /// The plugin, asking for `next` once a machine has spent `seconds` of
    /// game time in `state` (redo 7.10g): after a visit's update hook adds
    /// its step to `elapsed`, a machine in `state` with no `go` waiting
    /// whose `elapsed` reaches `seconds` (less 10⁻⁴) asks for `next`, which
    /// the next visit enters, so at steps of 1/60 s a 0.5 s state runs 30
    /// visits. A `go` the game makes first wins.
    ///
    /// # Panics
    ///
    /// When `seconds` is not finite and above 0, or `state` has one
    /// already.
    #[must_use]
    #[track_caller]
    pub fn after(mut self, state: S, seconds: f32, next: S) -> Self {
        assert!(
            seconds.is_finite() && seconds > 0.0,
            "StateMachinePlugin::after: seconds must be finite and > 0 (got {seconds})"
        );
        assert!(
            self.hooks.after.iter().all(|(other, ..)| *other != state),
            "StateMachinePlugin::after: the state already has a timed transition"
        );
        self.hooks.after.push((state, seconds, next));
        self
    }
}

#[track_caller]
fn add_hook<S: Eq>(hooks: &mut Vec<(S, Hook)>, state: S, hook: Hook, method: &str) {
    assert!(
        hooks.iter().all(|(other, _)| *other != state),
        "StateMachinePlugin::{method}: the state already has a hook of this kind"
    );
    hooks.push((state, hook));
}

impl<S: Copy> Clone for StateMachinePlugin<S> {
    fn clone(&self) -> Self {
        Self {
            name: self.name,
            hooks: self.hooks.clone(),
        }
    }
}

impl<S> fmt::Debug for StateMachinePlugin<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StateMachinePlugin")
            .field("name", &self.name)
            .field("enter_hooks", &self.hooks.enter.len())
            .field("exit_hooks", &self.hooks.exit.len())
            .field("update_hooks", &self.hooks.update.len())
            .finish()
    }
}

impl<S: Copy + Eq + 'static> Plugin for StateMachinePlugin<S> {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows_with(world, self.name, |world: &World, entity: Entity| {
            world
                .get::<StateMachine<S>>(entity)
                .map(|machine| vec![("elapsed", format!("{:.2} s", machine.elapsed()))])
                .unwrap_or_default()
        });
        let hooks = self.hooks.clone();
        let mut entities = Vec::new();
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent.join(system(self.name, move |world: &mut World| {
                visit_all(world, &hooks, &mut entities);
            })),
        );
    }
}

/// One step's visits, a stopped entity's machine waiting; `entities` is
/// the system's scratch list.
fn visit_all<S: Copy + Eq + 'static>(
    world: &mut World,
    hooks: &Hooks<S>,
    entities: &mut Vec<Entity>,
) {
    let dt = world.get_resource::<Time>().map_or(0.0, Time::delta);
    if dt <= 0.0 {
        return;
    }
    entities.clear();
    entities.extend(
        world
            .query::<(Entity, &StateMachine<S>)>()
            .map(|(entity, _)| entity),
    );
    let order = order_of(world);
    entities.sort_unstable_by_key(|&entity| order.key(entity));
    Stopped::of(world).drop_from(entities);
    for &entity in entities.iter() {
        visit(world, hooks, entity, dt);
    }
}

/// One machine's visit.
fn visit<S: Copy + Eq + 'static>(world: &mut World, hooks: &Hooks<S>, entity: Entity, dt: f32) {
    let Some(machine) = world.get_mut::<StateMachine<S>>(entity) else {
        return;
    };
    if machine.held {
        return;
    }
    let next = machine.next.take();
    if !machine.entered {
        machine.entered = true;
        if let Some(next) = next {
            machine.state = next;
        }
        let state = machine.state;
        if !run_hook(world, &hooks.enter, state, entity) {
            return;
        }
    } else if let Some(next) = next {
        let old = machine.state;
        if !run_hook(world, &hooks.exit, old, entity) {
            return;
        }
        let Some(machine) = world.get_mut::<StateMachine<S>>(entity) else {
            return;
        };
        machine.previous = Some(old);
        machine.state = next;
        machine.elapsed = 0.0;
        if !run_hook(world, &hooks.enter, next, entity) {
            return;
        }
    }
    let Some(state) = world
        .get::<StateMachine<S>>(entity)
        .map(StateMachine::state)
    else {
        return;
    };
    if !run_hook(world, &hooks.update, state, entity) {
        return;
    }
    if let Some(machine) = world.get_mut::<StateMachine<S>>(entity) {
        machine.elapsed += dt;
        if machine.next.is_none()
            && let Some(&(_, seconds, next)) = hooks
                .after
                .iter()
                .find(|(timed, ..)| *timed == machine.state)
            && machine.elapsed >= seconds - AFTER_EPSILON
        {
            machine.next = Some(next);
        }
    }
}

/// Runs `state`'s hook, if it has one; whether the entity still has its
/// machine after it.
fn run_hook<S: Copy + Eq + 'static>(
    world: &mut World,
    hooks: &[(S, Hook)],
    state: S,
    entity: Entity,
) -> bool {
    if let Some(&(_, hook)) = hooks.iter().find(|(other, _)| *other == state) {
        hook(world, entity);
    }
    world.has::<StateMachine<S>>(entity)
}

#[cfg(test)]
#[path = "../tests/state_machine.rs"]
mod tests;
