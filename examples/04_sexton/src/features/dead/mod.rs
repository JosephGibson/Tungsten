//! The dead (SX13, SX26): a body he lifts, carries and lays down. A
//! `remains` is an `interactable`: his press on one lifts it into his
//! hold ([`press`]), and a press while he carries lays the body where he
//! holds it and does no more ([`lay_down`]). One laid inside the town's
//! [`CHAPEL`] is rendered: it goes, and the engine's tallow rises by the
//! parish's `render`.
//!
//! The site's comes home in his hold, the town's from then on, by the areas
//! driver's leave.

use tungsten::Plugin;
use tungsten::areas;
use tungsten::core::{Entity, EventCursor, EventQueue, Position, Schedule, Vec2, World, system};
use tungsten::kit::sim::add_delta;
use tungsten::kit::{
    ACTION_INPUT, Hold, INTERACT, Intent, Interacted, Phase, Tags, carried_by, carry,
    ensure_phases, release,
};

use crate::features::graft::slab;
use crate::features::town::TOWN;
use crate::features::trip::{Trip, inside, live_place, room};
use crate::features::{parish, sexton};

/// A body's prefab and its tag, the town's place a body is rendered in,
/// the engine's stat it feeds and the intent slot his press is.
pub const REMAINS: &str = "remains";
/// The tag of a body the town knew, which no rite raises.
pub const KNOWN: &str = "remains.known";
pub const CHAPEL: &str = "chapel";
pub const TALLOW: &str = "tallow";
pub const SLOT: &str = "interact";

/// Where he holds a body: beside him and a little up the ground, written
/// for a carrier facing right.
pub const HOLD: Vec2 = Vec2::new(12.0, -6.0);

/// [`lay_down`] and [`press`]'s names in the schedule.
pub const LAY: &str = "dead_lay";
pub const PRESS: &str = "dead_press";

/// Adds [`lay_down`] to the intent phase, between his input and the kit's
/// `interact`, and [`press`] to the react phase, after `interact` has sent
/// the step's presses.
pub struct DeadPlugin;

impl Plugin for DeadPlugin {
    fn build(&self, schedule: &mut Schedule, _: &mut World) {
        ensure_phases(schedule);
        let mut spent = false;
        let lay = Phase::Intent.join(system(LAY, move |world: &mut World| {
            lay_down(world, &mut spent);
        }));
        let lay = lay.after(ACTION_INPUT).before(INTERACT);
        schedule.add(Phase::Intent.stage(), lay);
        let (mut presses, mut down) = (EventCursor::<Interacted>::new(), false);
        let press = system(PRESS, move |world: &mut World| {
            press(world, &mut presses, &mut down);
        });
        schedule.add(Phase::React.stage(), Phase::React.join(press));
    }
}

/// Whether `entity` is a body.
#[must_use]
pub fn is_remains(world: &World, entity: Entity) -> bool {
    let tags = world.get::<Tags>(entity);
    tags.is_some_and(|tags| tags.has(REMAINS))
}

/// Whether no body changes hands: the driver has taken a leg of the trip,
/// at whose start [`set_down`] has placed the town's.
fn away(world: &World) -> bool {
    let trip = world.get_resource::<Trip>();
    trip.is_some_and(|trip| trip.leaving) || areas::changing(world)
}

/// `dead_lay`, each step in the intent phase: while he carries, a press
/// lays the body down, whatever stands nearer in his reach. The press is
/// `spent` by it, taken off his slot for as long as the frame's steps read
/// it, so the kit's `interact` uses no cot he stands on with it.
pub fn lay_down(world: &mut World, spent: &mut bool) {
    let sexton = sexton::entity(world);
    let slot = sexton.and_then(|sexton| world.get::<Intent>(sexton));
    let pressed = slot.is_some_and(|slot| slot.pressed(SLOT));
    let Some(sexton) = sexton.filter(|_| pressed) else {
        *spent = false;
        return;
    };
    if !*spent && !away(world) && carried_by(world, sexton).is_some() {
        lay(world, sexton);
        *spent = true;
    }
    if let Some(slot) = world.get_mut::<Intent>(sexton).filter(|_| *spent) {
        let held = slot.held(SLOT);
        slot.set_slot(SLOT, held, false);
    }
}

/// `dead_press`, each step in the react phase: his press on a `remains`
/// lifts it, but for one that waits at the slab, where it opens the slab.
/// `down` holds his slot as the last step read it, so a press two steps of
/// one frame both read is one press.
pub fn press(world: &mut World, presses: &mut EventCursor<Interacted>, down: &mut bool) {
    let Some(queue) = world.get_resource::<EventQueue<Interacted>>() else {
        return;
    };
    let pressed: Vec<Interacted> = presses.read(queue).copied().collect();
    let Some(sexton) = sexton::entity(world) else {
        *down = false;
        return;
    };
    let slot = world.get::<Intent>(sexton);
    let (now, held) = slot.map_or((false, false), |slot| (slot.pressed(SLOT), slot.held(SLOT)));
    let fresh = now && !*down;
    *down = now || held;
    if !fresh || away(world) {
        return;
    }
    let lifts = |on: Entity| is_remains(world, on) && !slab::opens(world, on);
    let on = |press: &&Interacted| press.interactor == sexton && lifts(press.interactable);
    if let Some(body) = pressed.iter().find(on).map(|press| press.interactable) {
        carry(world, sexton, body, Hold::new(HOLD));
    }
}

/// What laying down the body he holds does with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lays {
    /// It lies there.
    Down,
    /// It waits at the slab.
    Slab,
    /// The engine takes it.
    Engine,
}

/// What laying down what `sexton` holds would do, from where he holds it.
#[must_use]
pub fn lays(world: &World, sexton: Entity) -> Lays {
    let body = carried_by(world, sexton).filter(|&body| is_remains(world, body));
    let Some(body) = body.filter(|_| room(world).is_none()) else {
        return Lays::Down;
    };
    if slab::near(world, body) {
        return Lays::Slab;
    }
    let at = world.get::<Position>(body).map(|at| at.0);
    let chapel = live_place(world, TOWN, CHAPEL);
    let over = chapel
        .zip(at)
        .is_some_and(|(chapel, at)| inside(&chapel, at));
    if over && parish::engine(world).is_some() {
        Lays::Engine
    } else {
        Lays::Down
    }
}

/// Lays down the body `sexton` holds, where he holds it. At the slab it
/// waits. In town, inside the [`CHAPEL`], it is rendered: the engine's
/// [`TALLOW`] rises by the parish's `render` and the body goes; with no
/// engine to take it, the body lies there.
fn lay(world: &mut World, sexton: Entity) {
    let to = lays(world, sexton);
    let Some(body) = release(world, sexton, Vec2::ZERO) else {
        return;
    };
    if to == Lays::Engine {
        feed(world, body);
    }
}

/// Renders `body` for the engine, whose [`TALLOW`] rises by the parish's
/// `render`: the body goes. False with no engine to take it.
pub fn feed(world: &mut World, body: Entity) -> bool {
    let tallow = parish::data(world).map(|parish| parish.render.tallow);
    let fed = tallow.zip(parish::engine(world));
    let fed = fed.is_some_and(|(tallow, engine)| add_delta(world, engine, TALLOW, tallow));
    if fed {
        world.despawn(body);
    }
    fed
}

/// Sets down what `sexton` carries, at the gate on his way out: the town's
/// dead stay the town's.
pub fn set_down(world: &mut World, sexton: Entity) {
    release(world, sexton, Vec2::ZERO);
}
