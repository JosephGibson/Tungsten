//! The Sexton, the one the player steers (SX15): a global prefab spawned
//! at the town's `start` on a new run and brought back by the restore on a
//! continue, a `sim`, `stats` and `body` holder under `action_input` with
//! no mind. WASD walks him through his prefab's `action_input`; a click
//! walks him to the ground point under the cursor ([`MOVE_TO`]), as
//! example 03's crypt does, by his navigator, which goes off at a WASD
//! movement, at his arrival and at a room change, since an on navigator's
//! steering outruns his `Intent`. The [`PROBE`] probe reads him for
//! scripts.

pub mod components;
pub mod systems;

use tungsten::core::save;
use tungsten::core::{Entity, Schedule, Stage, Vec2, World, system};
use tungsten::kit::{
    ACTION_INPUT, NAVIGATE, NavGoal, Navigator, Phase, Stats, ensure_phases, navigate,
};
use tungsten::{Plugin, SceneEntity};

pub use components::Sexton;

use crate::game::GAMEPLAY;
use crate::shell::Difficulty;

/// His prefab, by its manifest ID, and the name a save holds him by, in no
/// area: a traveller is global.
pub const PREFAB: &str = "sexton";
pub const NAME: &str = "sexton";

/// Click-to-move's action, the left mouse button in `input.json`.
pub const MOVE_TO: &str = "move_to";

/// The script probe that reads him.
pub const PROBE: &str = "sexton";

/// [`systems::steer`] and [`systems::click`]'s names in the schedule.
pub const STEER: &str = "sexton_steer";
pub const CLICK: &str = "sexton_click";

/// His full health at `difficulty`: his `max_health` stat's base, which the
/// New Game picker's note gives.
#[must_use]
pub const fn max_health(difficulty: Difficulty) -> f32 {
    match difficulty {
        Difficulty::Easy => 8.0,
        Difficulty::Normal => 5.0,
        Difficulty::Hard => 3.0,
    }
}

/// Adds [`systems::steer`] to the intent phase, between `action_input`
/// and the navigator, [`systems::click`] to the frame's update and the
/// [`PROBE`] probe.
pub struct SextonPlugin;

impl Plugin for SextonPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        let steer = Phase::Intent
            .join(system(STEER, systems::steer))
            .after(ACTION_INPUT)
            .before(NAVIGATE);
        schedule.add(Phase::Intent.stage(), steer);
        schedule.add(Stage::Update, system(CLICK, systems::click));
        world.add_script_probe(
            PROBE,
            "The Sexton: `{position: [x, y], room, floor}`, his body's ground point, the room the trip has him in (null in town) and his floor.",
            systems::probe,
        );
    }
}

/// Spawns him at `at` for a run at `difficulty`, owned by gameplay and
/// named [`NAME`] globally, and keeps him in the [`Sexton`] resource. The
/// startup load checked his prefab, so a failure here is a bug.
pub fn spawn(world: &mut World, at: Vec2, difficulty: Difficulty) -> Entity {
    let sexton = world
        .prepare_prefab(PREFAB, at)
        .expect("the manifest's prefabs load with it")
        .with((SceneEntity { state_id: GAMEPLAY },))
        .spawn(world);
    // Before any step, so the first one already runs at this max.
    if let Some(stats) = world.get_mut::<Stats>(sexton) {
        stats.set_base(Stats::MAX_HEALTH, max_health(difficulty));
    }
    if let Err(err) = save::name(world, sexton, None, NAME) {
        log::warn!("{err}");
    }
    world.insert_resource(Sexton { entity: sexton });
    sexton
}

/// The run's Sexton, while a run is live.
#[must_use]
pub fn entity(world: &World) -> Option<Entity> {
    world.get_resource::<Sexton>().map(|sexton| sexton.entity)
}

/// Sends him after the ground point `to`: his navigator's goal, and on.
/// False with no Sexton.
pub fn walk_to(world: &mut World, to: Vec2) -> bool {
    let Some(sexton) = entity(world) else {
        return false;
    };
    if !navigate(world, sexton, NavGoal::point(to)) {
        return false;
    }
    if let Some(navigator) = world.get_mut::<Navigator>(sexton) {
        navigator.set_on(true);
    }
    true
}

/// Turns his navigator off; it writes a stop once.
pub fn stop(world: &mut World) {
    let navigator = entity(world).and_then(|sexton| world.get_mut::<Navigator>(sexton));
    if let Some(navigator) = navigator {
        navigator.set_on(false);
    }
}
