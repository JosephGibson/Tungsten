//! The Sexton's systems: [`steer`], [`click`] and the probe's
//! read, [`probe`].

use tungsten::core::save::Value;
use tungsten::core::ui::{InputDevice, UiRouter};
use tungsten::core::{
    ActionMap, AnimationState, Entity, InputState, Orientation, Position, RoutedInput, Vec2, World,
    floor_of,
};
use tungsten::kit::sim::{SimClock, SimState};
use tungsten::kit::{
    Aim, CharacterAnimator, Clips, Facing, Health, Intent, Navigator, Stats, Tags, Target,
    carried_by, cursor_to_world, reservation_of,
};

use super::{MOVE_TO, REACH, entity, stop, walk_to};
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

/// `sexton_aim`, each step between `action_input` and the kit's `aim`: he
/// aims by the device last used. A mouse points at the ground under its
/// cursor, and until there is one he keeps the way he had. A pad's right
/// stick gives a way, along which he points [`REACH`] px off: the stick's
/// while it is pushed, the way he goes while it rests, the last while he
/// stands, and before any the way he faces. `by_cursor` keeps whom the
/// cursor has: a run just loaded has another, whose save may hold a pad's
/// aim.
pub fn aim(world: &mut World, by_cursor: &mut Option<Entity>) {
    let Some(sexton) = entity(world) else {
        return;
    };
    let router = world.get_resource::<UiRouter>();
    if router.is_none_or(|router| router.last_device() != InputDevice::Gamepad) {
        if *by_cursor != Some(sexton) && cursor_to_world(world).is_some() {
            world.insert(sexton, Aim::cursor());
            *by_cursor = Some(sexton);
        }
        return;
    }
    *by_cursor = None;
    let intent = world.get::<Intent>(sexton);
    let stick = intent.and_then(Intent::aim).and_then(Vec2::try_normalize);
    let goes = || intent?.movement().try_normalize();
    let last = || world.get::<Aim>(sexton).and_then(Aim::direction);
    let faces = || world.get::<Facing>(sexton).map(Facing::direction);
    let way = stick.or_else(goes).or_else(last).or_else(faces);
    let at = world.get::<Position>(sexton).map(|at| at.0);
    if let (Some(at), Some(way)) = (at, way) {
        world.insert(sexton, Aim::at(Target::point(at + way * REACH)));
    }
}

/// The eight ways his clips are drawn, from the right and round by the
/// bottom, as the view shows them.
const WAYS: [&str; 8] = ["e", "se", "s", "sw", "w", "nw", "n", "ne"];

/// Plays his strike by where he aims, whichever way he walks, and turns him
/// there, so that he stands as he struck.
pub fn strike(world: &mut World) {
    let aim = entity(world).and_then(|sexton| Some((sexton, world.get::<Aim>(sexton)?)));
    let Some((sexton, way)) = aim.and_then(|(sexton, aim)| Some((sexton, aim.direction()?))) else {
        return;
    };
    let orientation = Orientation::of(world);
    let turn = orientation.to_view(way).to_angle() / std::f32::consts::FRAC_PI_4;
    let drawn = WAYS[turn.round().rem_euclid(8.0) as usize % WAYS.len()];
    if let Some(shown) = world.get_mut::<CharacterAnimator>(sexton) {
        shown.play(Clips::one(format!("{STRIKE}_{drawn}")));
    }
    if let Some(facing) = world.get_mut::<Facing>(sexton) {
        facing.face_in(way, orientation);
    }
}

/// The clip of every skill's use, by way, until Step 13c draws each its own.
const STRIKE: &str = "sexton_strike";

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
