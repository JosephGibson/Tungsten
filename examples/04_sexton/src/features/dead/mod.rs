//! The dead (SX13, SX26): a body he lifts, carries and lays down. A
//! `remains` is an `interactable`: his press on one lifts it into his
//! hold ([`press`]), and a press while he carries lays the body where he
//! holds it and does no more ([`lay_down`]). One laid inside the town's
//! [`CHAPEL`] is rendered: it goes, and the engine's tallow rises by the
//! parish's `render`.
//!
//! The areas driver's leave unloads the site and with it every entity the
//! site's area owns, a carried one too, and nothing gives an entity to
//! another area: a gap worked around here, in the roadmap's forced-change
//! log. At the way back [`bring_home`] lets the site's body go and
//! despawns it, which the site's kept record holds as gone, and puts a
//! `remains` the town owns in his hold in its place.

use tungsten::areas;
use tungsten::core::save::Saved;
use tungsten::core::{Entity, EventCursor, EventQueue, Position, Schedule, Vec2, World, system};
use tungsten::kit::sim::add_delta;
use tungsten::kit::{
    ACTION_INPUT, Hold, INTERACT, Intent, Interacted, Phase, Tags, carried_by, carry,
    ensure_phases, release,
};
use tungsten::{Plugin, SceneEntity};

use crate::features::town::TOWN;
use crate::features::trip::{Trip, inside, live_place};
use crate::features::{parish, sexton};
use crate::game::GAMEPLAY;

/// A body's prefab and its tag, the town's place a body is rendered in,
/// the engine's stat it feeds and the intent slot his press is.
pub const REMAINS: &str = "remains";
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
/// whose bodies [`set_down`] and [`bring_home`] have placed.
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
/// lifts it. `down` holds his slot as the last step read it, so a press two
/// steps of one frame both read is one press.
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
    let on =
        |press: &&Interacted| press.interactor == sexton && is_remains(world, press.interactable);
    if let Some(body) = pressed.iter().find(on).map(|press| press.interactable) {
        carry(world, sexton, body, Hold::new(HOLD));
    }
}

/// Lays down the body `sexton` holds, where he holds it. In town, inside
/// the [`CHAPEL`], it is rendered: the engine's [`TALLOW`] rises by the
/// parish's `render` and the body goes; with no engine to take it, the
/// body lies there.
fn lay(world: &mut World, sexton: Entity) {
    let Some(body) = release(world, sexton, Vec2::ZERO) else {
        return;
    };
    let in_town = world
        .get_resource::<Trip>()
        .is_some_and(|trip| trip.room.is_none());
    let at = world.get::<Position>(body).map(|at| at.0);
    let chapel = live_place(world, TOWN, CHAPEL).filter(|_| in_town && is_remains(world, body));
    let (Some(at), Some(chapel)) = (at, chapel) else {
        return;
    };
    let tallow = parish::data(world).map(|parish| parish.render.tallow);
    let (Some(tallow), Some(engine)) = (tallow, parish::engine(world)) else {
        return;
    };
    if inside(&chapel, at) && add_delta(world, engine, TALLOW, tallow) {
        world.despawn(body);
    }
}

/// Sets down what `sexton` carries, at the gate on his way out: the town's
/// dead stay the town's.
pub fn set_down(world: &mut World, sexton: Entity) {
    release(world, sexton, Vec2::ZERO);
}

/// Spawns a `remains` the town owns at `at`: saved in the town's area, so
/// it lies there through a save, and gameplay's, so it leaves with the
/// run. `None`, logged, when the prefab does not load.
pub fn spawn(world: &mut World, at: Vec2) -> Option<Entity> {
    let prepared = match world.prepare_prefab(REMAINS, at) {
        Ok(prepared) => prepared,
        Err(err) => {
            log::warn!("No `{REMAINS}` spawns: {err}");
            return None;
        }
    };
    let scene = (SceneEntity { state_id: GAMEPLAY },);
    let prepared = prepared.saved(world, Some(TOWN)).with(scene);
    Some(prepared.spawn(world))
}

/// At the way back, before the leave unloads the site: a body `sexton`
/// carries that the town does not own is let go and despawned, and a
/// `remains` of the town's takes its place in his hold.
pub fn bring_home(world: &mut World, sexton: Entity) {
    let held = carried_by(world, sexton).filter(|&body| is_remains(world, body));
    let Some(body) = held else {
        return;
    };
    let owner = world.get::<Saved>(body).and_then(Saved::area);
    if owner == Some(TOWN) {
        return;
    }
    let at = world.get::<Position>(body).map_or(Vec2::ZERO, |at| at.0);
    release(world, sexton, Vec2::ZERO);
    world.despawn(body);
    if let Some(copy) = spawn(world, at) {
        carry(world, sexton, copy, Hold::new(HOLD));
    }
}
