//! The Sexton's systems: [`steer`], [`click`] and the probe's
//! read, [`probe`].

use tungsten::core::save::Value;
use tungsten::core::{
    ActionMap, AnimationState, Entity, InputState, Position, RoutedInput, Vec2, World, floor_of,
};
use tungsten::kit::sim::{SimClock, SimState};
use tungsten::kit::{
    Health, Intent, Navigator, Stats, Tags, carried_by, cursor_to_world, reservation_of,
};

use super::{MOVE_TO, entity, stop, walk_to};
use crate::features::skills::{Refusal, chosen};
use crate::features::{parish, trip};
use crate::game::GAMEPLAY;
use crate::shell;

/// `sexton_steer`, in the intent phase between `action_input` and the
/// navigator: an on navigator goes off once WASD moves him, the movement
/// `action_input` has just written, or once he arrives.
pub fn steer(world: &mut World) {
    let Some(sexton) = entity(world) else {
        return;
    };
    let moved = world
        .get::<Intent>(sexton)
        .is_some_and(|intent| intent.movement().length_squared() > 0.0);
    let done = world
        .get::<Navigator>(sexton)
        .is_some_and(|navigator| navigator.is_on() && (moved || navigator.arrived()));
    if done {
        stop(world);
    }
}

/// `sexton_click`, each frame: a press of [`MOVE_TO`] the UI left to the
/// game, with gameplay on top and no change running, sends him to the
/// ground point under the cursor.
pub fn click(world: &mut World) {
    let free = shell::top(world) == Some(GAMEPLAY)
        && shell::idle(world)
        && !tungsten::areas::changing(world);
    let Some(map) = world.get_resource::<ActionMap>().filter(|_| free) else {
        return;
    };
    let pressed = match world.get_resource::<RoutedInput>() {
        Some(input) => map.just_pressed(input, MOVE_TO),
        None => world
            .get_resource::<InputState>()
            .is_some_and(|input| map.just_pressed(input, MOVE_TO)),
    };
    if let Some(at) = pressed.then(|| cursor_to_world(world)).flatten() {
        walk_to(world, at);
    }
}

/// `sexton_stride`, each frame: his walk and his sprint play as fast as he
/// goes over the pace they are drawn for, his prefab's speed and that with
/// the sprint's half again, so a slowed or a quickened leg does not slide.
pub fn stride(world: &mut World) {
    let Some(sexton) = entity(world) else {
        return;
    };
    let goes = world
        .get::<Intent>(sexton)
        .is_some_and(|slot| slot.movement() != Vec2::ZERO);
    let sprints = world
        .get::<Tags>(sexton)
        .is_some_and(|tags| tags.has(SPRINTING));
    let pace = world.get::<Stats>(sexton).and_then(|stats| {
        let drawn = stats.base(Stats::MOVE_SPEED)? * if sprints { SPRINT } else { 1.0 };
        Some(stats.get(Stats::MOVE_SPEED)? / drawn)
    });
    if let Some(shown) = world.get_mut::<AnimationState>(sexton) {
        shown.set_speed(pace.filter(|_| goes).unwrap_or(1.0));
    }
}

/// The tag of his sprint, and what it makes of his speed, as its effect has
/// it.
const SPRINTING: &str = "state.sprinting";
const SPRINT: f32 = 1.5;

/// His fuels, as the probe names them.
const FUELS: [&str; 4] = ["supply", "stamina", "faith", "corruption"];

/// His `fuel` now: a stat the sim owns by its state, a plain one by his
/// stats, 0 for one he does not carry.
fn level(world: &World, sexton: Entity, fuel: &str) -> f64 {
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let owned = world
        .get::<SimState>(sexton)
        .and_then(|state| state.value(fuel, now));
    let plain = || world.get::<Stats>(sexton)?.get(fuel).map(f64::from);
    owned.or_else(plain).unwrap_or(0.0)
}

/// The [`super::PROBE`] probe's value: `{position, room, floor, using,
/// health, fuels, skills, carrying, refused}`.
///
/// # Errors
///
/// With no live run.
pub fn probe(world: &World, _: &Value) -> Result<Value, String> {
    let sexton = entity(world).ok_or("no run is live")?;
    let at = world
        .get::<Position>(sexton)
        .ok_or("the Sexton has no body")?
        .0;
    let room = trip::room(world);
    let using = reservation_of(world, sexton).map(|place| place.advert().to_owned());
    let health = world.get::<Health>(sexton).map_or(0.0, Health::current);
    let fuels: Value = FUELS
        .into_iter()
        .map(|fuel| (fuel, Value::from(level(world, sexton, fuel))))
        .collect();
    let refused = world.get_resource::<Refusal>().map(|refusal| {
        let why = refusal.word();
        let why = why.strip_prefix("refused.").unwrap_or(why);
        Value::from_iter([("what", refusal.what.as_str()), ("why", why)])
    });
    let slots = parish::data(world).map(|parish| parish.skills.iter());
    let slots = slots.into_iter().flatten();
    let skills = slots.map(|slot| (slot.slot.as_str(), Value::from(chosen(world, slot))));
    Ok([
        ("position", Value::from(vec![at.x, at.y])),
        ("room", room.map_or(Value::Null, Value::from)),
        ("floor", Value::from(floor_of(world, sexton))),
        ("using", using.map_or(Value::Null, Value::from)),
        ("health", Value::from(health)),
        ("fuels", fuels),
        ("skills", skills.collect()),
        ("carrying", Value::from(carried_by(world, sexton).is_some())),
        ("refused", refused.unwrap_or(Value::Null)),
    ]
    .into_iter()
    .collect())
}
