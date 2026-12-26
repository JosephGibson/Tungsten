//! The hour's light (SX49): [`follow`] writes the ambient, each lamp and
//! the engine's fire from the parish's clock, and [`probe`] reads them for
//! scripts. The calendar gives no `ambient`, so the kit writes none and
//! this is the ambient's one writer.

use tungsten::core::save::Value;
use tungsten::core::{AmbientLight, Entity, Light, World};
use tungsten::kit::Tags;
use tungsten::kit::sim::{SimClock, SimState};

use super::{LAMP, data, engine, silent};
use crate::features::graft;
use crate::features::sexton;

/// The hour of the day by the run's clock, once its first step has set it
/// on the parish's calendar; `None` before.
#[must_use]
pub fn hour(world: &World) -> Option<f32> {
    let clock = world.get_resource::<SimClock>()?;
    clock.started().then(|| clock.calendar().hour as f32)
}

/// The town's lamps, alive.
fn lamps(world: &World) -> Vec<Entity> {
    world
        .query::<(Entity, &Tags, &Light)>()
        .filter(|(_, tags, _)| tags.has(LAMP))
        .map(|(lamp, ..)| lamp)
        .collect()
}

/// `parish_light`, each frame and at the start of each step of a live run:
/// the ambient eased between the parish's night and day colours by the
/// hour's daylight, each lamp lit as the daylight goes and the engine's
/// fire at any hour, unless the engine has stopped. Nothing before the
/// clock's first step, and nothing on the title, whose clock no run owns.
pub fn follow(world: &mut World) {
    if sexton::entity(world).is_none() {
        return;
    }
    let Some(hour) = hour(world) else {
        return;
    };
    let Some(light) = data(world).map(|parish| parish.light) else {
        return;
    };
    let daylight = light.daylight(hour);
    world.insert_resource(AmbientLight(light.ambient(daylight).into()));
    // The engine feeds the lamps: stopped, they are dark at any hour, and
    // its own fire is out.
    let (lit, fire) = if silent(world) {
        (0.0, 0.0)
    } else {
        (light.lamp_at(daylight), light.fire)
    };
    let lights = lamps(world).into_iter().map(|lamp| (lamp, lit));
    let lights: Vec<_> = lights.chain(engine(world).map(|it| (it, fire))).collect();
    for (holder, intensity) in lights {
        if let Some(light) = world.get_mut::<Light>(holder) {
            light.intensity = intensity;
        }
    }
    graft::shine(world);
}

/// The engine's `{tallow, silent}`, `null` in a town with none.
fn engine_value(world: &World) -> Value {
    let Some(engine) = engine(world) else {
        return Value::Null;
    };
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let tallow = world
        .get::<SimState>(engine)
        .and_then(|state| state.value("tallow", now));
    [
        ("tallow", tallow.map_or(Value::Null, Value::from)),
        ("silent", Value::from(silent(world))),
    ]
    .into_iter()
    .collect()
}

/// The [`super::PROBE`] probe's value: `{hour, ambient, lamps_lit,
/// engine}`.
///
/// # Errors
///
/// Before the clock's first step.
pub fn probe(world: &World, _: &Value) -> Result<Value, String> {
    let hour = hour(world).ok_or("the clock has not started")?;
    let ambient = world
        .get_resource::<AmbientLight>()
        .map_or([1.0; 3], |ambient| ambient.0.to_array());
    let lit = lamps(world)
        .into_iter()
        .filter(|&lamp| {
            world
                .get::<Light>(lamp)
                .is_some_and(|light| light.intensity > 0.0)
        })
        .count();
    Ok([
        ("hour", Value::from(hour)),
        ("ambient", Value::from(ambient.to_vec())),
        ("lamps_lit", Value::from(lit)),
        ("engine", engine_value(world)),
    ]
    .into_iter()
    .collect())
}
