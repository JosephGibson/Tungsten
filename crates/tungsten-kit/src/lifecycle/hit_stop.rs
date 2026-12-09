//! Hit-stop per entity (redo 8.2's third plan, P8-12): a hit stops an
//! entity's own time for a few steps while the World runs on. [`hit_stop`]
//! asks for a stop and [`stopped`] reads one; each system that runs an
//! entity's own time on the game clock skips a stopped entity, so its
//! movers, its windows and its timers (health, shield, effects, lifetime,
//! cooldowns, abilities, hitboxes, contacts, projectiles, its state
//! machine, mind and behaviour) keep their length in its own time; its
//! intent holds, its presses waiting for its first free step; its clips
//! advance by the share of the frame it ran free; and a stopped kinematic
//! body holds over the physics step with its velocity kept. A dynamic body,
//! a spawner, perception and an aim at a target run on. Stops live in
//! [`HitStops`], a resource, unsaved: a restore ends every stop.

use std::sync::Arc;

use glam::Vec2;
use tungsten_core::physics::{PHYSICS_STEP, Velocity};
use tungsten_core::{Entity, Plugin, Schedule, Time, World, save, system};

use crate::damage::defense::SHIELD_TICK;
use crate::damage::effects::EFFECT_TICK;
use crate::damage::health::HEALTH_TICK;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::intent::action_input::Intent;
use crate::lifecycle::cooldown::COOLDOWN_TICK;
use crate::lifecycle::lifetime::LIFETIME_TICK;
use crate::motion::drive::{Body, body_of};
use crate::motion::speed_limit::SPEED_LIMIT;
use crate::present::animation::ANIMATION_TICK;
use crate::present::character::CHARACTER_ANIMATOR;

/// The tick-phase system that starts, counts down and ends the stops,
/// before the phase's ticks that skip a stopped entity.
pub const HIT_STOP_TICK: &str = "hit_stop_tick";
/// The move-phase system that holds each stopped kinematic body still over
/// the physics step, after the speed limit.
pub const HIT_STOP_HOLD: &str = "hit_stop_hold";
/// The overlap-phase system that gives each held body its velocity back,
/// first after the physics step.
pub const HIT_STOP_RELEASE: &str = "hit_stop_release";
/// The present-phase system that clears the frame's counts, after the clips
/// and the character animator.
pub const HIT_STOP_PRESENT: &str = "hit_stop_present";

/// The name [`HitStops`]' restore hook runs under.
const RESTORE_HOOK: &str = "hit_stops";
/// Below a step's share a stop's seconds lose, so a stop of exactly `n`
/// steps' seconds is `n` steps at any rounding.
const STEP_EPSILON: f32 = 1e-4;

/// One entity's stop.
#[derive(Debug, Clone, Copy)]
struct Stop {
    entity: Entity,
    /// Its steps still to stop, from the next tick on.
    left: u32,
    /// Stopped this step.
    now: bool,
    /// Stopped the step before.
    was: bool,
    /// The frame's steps it was stopped in.
    frame_stopped: u32,
    /// Its first 64 action slots pressed while stopped, by their order in
    /// its `ActionInput`: they land on its first free step.
    latched: u64,
}

/// The entities whose own time stands still: each one's stop in steps, the
/// frame's counts the looks read and the held bodies' velocities. A
/// resource [`HitStopPlugin`] adds, unsaved; a restore ends every stop.
///
/// # Examples
///
/// ```
/// use tungsten_core::{Plugin, Schedule, Stage, Time, World};
/// use tungsten_kit::{HitStopPlugin, HitStops, hit_stop, stopped};
///
/// let mut world = World::new();
/// world.insert_resource(Time::new());
/// let mut schedule = Schedule::new();
/// HitStopPlugin.build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
/// let struck = world.spawn();
/// // Two steps of 1/60 s: from the next step on.
/// hit_stop(&mut world, struck, 2.0 / 60.0);
/// assert!(!stopped(&world, struck));
/// let mut step = |world: &mut World| {
///     world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
///     schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
///     schedule.run_stage(Stage::PostUpdate, world, |_, _| {});
///     stopped(world, struck)
/// };
/// assert_eq!([step(&mut world), step(&mut world), step(&mut world)], [true, true, false]);
/// assert!(world.resource::<HitStops>().steps_left(struck) == 0);
/// ```
#[derive(Debug, Default)]
pub struct HitStops {
    /// In the order they were first stopped.
    stops: Vec<Stop>,
    /// The entities stopped this step, which the skipping systems share;
    /// `None` while none is.
    now: Option<Arc<[Entity]>>,
    /// The frame's steps so far.
    frame_steps: u32,
    /// The held kinematic bodies and their velocities over the physics
    /// step.
    held: Vec<(Entity, Vec2)>,
    /// The `Time` frame the counts are of.
    frame: u64,
}

impl HitStops {
    /// Whether no entity is stopped or waiting for a stop.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.stops.is_empty()
    }

    /// Whether `entity`'s own time stands still this step.
    #[must_use]
    pub fn is_stopped(&self, entity: Entity) -> bool {
        self.find(entity).is_some_and(|stop| stop.now)
    }

    /// The steps `entity` stays stopped after this one, a stop asked for
    /// and not yet started counted whole; 0 without one.
    #[must_use]
    pub fn steps_left(&self, entity: Entity) -> u32 {
        self.find(entity).map_or(0, |stop| stop.left)
    }

    fn find(&self, entity: Entity) -> Option<&Stop> {
        self.stops.iter().find(|stop| stop.entity == entity)
    }

    fn find_mut(&mut self, entity: Entity) -> Option<&mut Stop> {
        self.stops.iter_mut().find(|stop| stop.entity == entity)
    }

    /// The share of the frame's time `entity` ran free: its free steps
    /// over the frame's, or, in a frame that ran no step, none while it is
    /// stopped and all of it otherwise.
    pub(crate) fn free_share(&self, entity: Entity) -> f32 {
        let Some(stop) = self.find(entity) else {
            return 1.0;
        };
        if self.frame_steps == 0 {
            return if stop.now { 0.0 } else { 1.0 };
        }
        let free = self.frame_steps.saturating_sub(stop.frame_stopped);
        free as f32 / self.frame_steps as f32
    }

    /// Whether a stop holds or just let go of a press: an entity stopped
    /// this step or the step before.
    pub(crate) fn latching(&self) -> bool {
        self.stops.iter().any(|stop| stop.now || stop.was)
    }

    /// `pressed`, slot `slot` of `entity`'s action input as the step read
    /// it, through its stop: kept for later and not pressed while it is
    /// stopped, and on its first free step pressed when it was pressed
    /// during the stop. A slot past the 64th keeps no press.
    pub(crate) fn latch(&mut self, entity: Entity, slot: usize, pressed: bool) -> bool {
        let Some(stop) = self.find_mut(entity) else {
            return pressed;
        };
        let bit = u32::try_from(slot)
            .ok()
            .and_then(|slot| 1_u64.checked_shl(slot))
            .unwrap_or(0);
        if stop.now {
            if pressed {
                stop.latched |= bit;
            }
            false
        } else if stop.was {
            pressed || stop.latched & bit != 0
        } else {
            pressed
        }
    }

    /// Ends the latches the step's first free steps let go.
    pub(crate) fn latched(&mut self) {
        for stop in &mut self.stops {
            if !stop.now {
                stop.latched = 0;
            }
        }
    }
}

/// The entities stopped this step, read once a step by each system that
/// skips them.
#[derive(Debug, Clone, Default)]
pub(crate) struct Stopped(Option<Arc<[Entity]>>);

impl Stopped {
    /// This step's, from the World's [`HitStops`].
    pub(crate) fn of(world: &World) -> Self {
        Self(
            world
                .get_resource::<HitStops>()
                .and_then(|stops| stops.now.clone()),
        )
    }

    /// Whether any entity is stopped.
    pub(crate) fn any(&self) -> bool {
        self.0.is_some()
    }

    /// Whether `entity` is stopped.
    pub(crate) fn has(&self, entity: Entity) -> bool {
        self.0
            .as_deref()
            .is_some_and(|stopped| stopped.contains(&entity))
    }

    /// Takes the stopped entities out of `entities`, a system's list for
    /// the step, its order kept.
    pub(crate) fn drop_from(&self, entities: &mut Vec<Entity>) {
        if let Some(stopped) = self.0.as_deref() {
            entities.retain(|entity| !stopped.contains(entity));
        }
    }
}

/// Stops `entity`'s own time from the next step for `seconds` of game
/// time, rounded up to whole steps of the World's fixed step: its movers,
/// windows, timers, abilities, mind and clips wait and its intent holds,
/// while the World runs on, a dynamic body included. A longer stop extends
/// one it has; a shorter one leaves it. A World without [`HitStopPlugin`]
/// or a `Time` stops nothing.
///
/// # Panics
///
/// When `seconds` is not finite and at least 0.
#[track_caller]
pub fn hit_stop(world: &mut World, entity: Entity, seconds: f32) {
    assert!(
        seconds.is_finite() && seconds >= 0.0,
        "hit_stop: seconds must be finite and >= 0 (got {seconds})"
    );
    let step = world.get_resource::<Time>().map_or(0.0, Time::fixed_step);
    if seconds <= 0.0 || step <= 0.0 || !world.is_alive(entity) {
        return;
    }
    let steps = (seconds / step - STEP_EPSILON).ceil().max(1.0);
    let steps = if steps >= u32::MAX as f32 {
        u32::MAX
    } else {
        steps as u32
    };
    let Some(stops) = world.get_resource_mut::<HitStops>() else {
        return;
    };
    match stops.find_mut(entity) {
        Some(stop) => stop.left = stop.left.max(steps),
        None => stops.stops.push(Stop {
            entity,
            left: steps,
            now: false,
            was: false,
            frame_stopped: 0,
            latched: 0,
        }),
    }
}

/// Whether `entity`'s own time stands still this step: from the step after
/// its [`hit_stop`] through the stop's last.
#[must_use]
pub fn stopped(world: &World, entity: Entity) -> bool {
    world
        .get_resource::<HitStops>()
        .is_some_and(|stops| stops.is_stopped(entity))
}

/// Adds [`HitStops`] with its restore hook, and its four systems:
/// [`HIT_STOP_TICK`] in the tick phase before each tick that skips a
/// stopped entity, [`HIT_STOP_HOLD`] after the speed limit before the
/// physics step, [`HIT_STOP_RELEASE`] first after it and
/// [`HIT_STOP_PRESENT`] after the clips and the character animator. Each
/// does nothing while no entity is stopped.
#[derive(Debug, Default, Clone, Copy)]
pub struct HitStopPlugin;

impl Plugin for HitStopPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        if !world.has_resource::<HitStops>() {
            world.insert_resource(HitStops::default());
        }
        save::on_restore(world, RESTORE_HOOK, end_stops);
        // Before each tick that skips a stopped entity, whatever order the
        // plugins were built in.
        let mut tick = system(HIT_STOP_TICK, hit_stop_tick);
        for skipping in [
            LIFETIME_TICK,
            HEALTH_TICK,
            SHIELD_TICK,
            COOLDOWN_TICK,
            EFFECT_TICK,
        ] {
            tick = tick.before_if_present(skipping);
        }
        schedule.add(Phase::Tick.stage(), Phase::Tick.join(tick));
        schedule.add(
            Phase::Move.stage(),
            Phase::Move.join(system(HIT_STOP_HOLD, hit_stop_hold).after_if_present(SPEED_LIMIT)),
        );
        schedule.add(
            Phase::Overlap.stage(),
            Phase::Overlap
                .join(system(HIT_STOP_RELEASE, hit_stop_release).after_if_present(PHYSICS_STEP)),
        );
        schedule.add(
            Phase::Present.stage(),
            Phase::Present.join(
                system(HIT_STOP_PRESENT, hit_stop_present)
                    .after_if_present(ANIMATION_TICK)
                    .after_if_present(CHARACTER_ANIMATOR),
            ),
        );
    }
}

/// The restore hook: every stop ends, as it would were the stops saved
/// and none was.
fn end_stops(world: &mut World) {
    if let Some(stops) = world.get_resource_mut::<HitStops>() {
        stops.stops.clear();
        stops.now = None;
        stops.held.clear();
    }
}

/// Counts the frame's step, then each stop: stopped this step while steps
/// are left, one fewer each, and its entity's intent's presses let go; a
/// gone entity's stop ends, and so does one over by a step that ran none
/// of its frame stopped, so a World run without its present phase keeps
/// no ended stop.
fn hit_stop_tick(world: &mut World) {
    let frame = world.get_resource::<Time>().map_or(0, Time::frame);
    let Some(stops) = world.get_resource_mut::<HitStops>() else {
        return;
    };
    if stops.frame != frame {
        stops.frame = frame;
        stops.frame_steps = 0;
        for stop in &mut stops.stops {
            stop.frame_stopped = 0;
        }
    }
    stops.frame_steps = stops.frame_steps.saturating_add(1);
    if stops.stops.is_empty() {
        return;
    }
    let mut stops = world.remove_resource::<HitStops>().unwrap();
    stops.stops.retain_mut(|stop| {
        stop.was = stop.now;
        stop.now = stop.left > 0;
        world.is_alive(stop.entity) && (stop.now || stop.was || stop.frame_stopped > 0)
    });
    let mut now = Vec::new();
    for stop in &mut stops.stops {
        if stop.now {
            stop.left -= 1;
            stop.frame_stopped += 1;
            now.push(stop.entity);
            if let Some(intent) = world.get_mut::<Intent>(stop.entity) {
                intent.drop_presses();
            }
        }
    }
    stops.now = (!now.is_empty()).then(|| Arc::from(now));
    world.insert_resource(stops);
}

/// Holds each stopped kinematic body still over the physics step, its
/// velocity kept for the release.
fn hit_stop_hold(world: &mut World) {
    let stopped = Stopped::of(world);
    let Some(entities) = stopped.0.as_deref() else {
        return;
    };
    let mut held = std::mem::take(&mut world.resource_mut::<HitStops>().held);
    for &entity in entities {
        if body_of(world, entity) == Body::Kinematic
            && let Some(velocity) = world.get_mut::<Velocity>(entity)
        {
            held.push((entity, velocity.0));
            velocity.0 = Vec2::ZERO;
        }
    }
    world.resource_mut::<HitStops>().held = held;
}

/// Gives each held body its velocity back.
fn hit_stop_release(world: &mut World) {
    let Some(stops) = world.get_resource_mut::<HitStops>() else {
        return;
    };
    if stops.held.is_empty() {
        return;
    }
    let mut held = std::mem::take(&mut stops.held);
    for &(entity, kept) in &held {
        if let Some(velocity) = world.get_mut::<Velocity>(entity) {
            velocity.0 = kept;
        }
    }
    held.clear();
    world.resource_mut::<HitStops>().held = held;
}

/// Clears the frame's counts once the looks have read them, and ends each
/// stop that is over.
fn hit_stop_present(world: &mut World) {
    let Some(stops) = world.get_resource_mut::<HitStops>() else {
        return;
    };
    stops.frame_steps = 0;
    if stops.stops.is_empty() {
        return;
    }
    stops.stops.retain_mut(|stop| {
        stop.frame_stopped = 0;
        stop.now || stop.left > 0
    });
    if stops.stops.is_empty() {
        stops.now = None;
    }
}

#[cfg(test)]
#[path = "../tests/hit_stop.rs"]
mod tests;
