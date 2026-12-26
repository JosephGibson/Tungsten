//! The Sexton, the one the player steers (SX15): a global prefab spawned
//! at the town's `start` on a new run and brought back by the restore on a
//! continue, a `sim`, `stats` and `body` holder under `action_input` with
//! no mind. WASD walks him through his prefab's `action_input`; a click
//! walks him to the ground point under the cursor ([`MOVE_TO`]), as
//! example 03's crypt does, by his navigator, which goes off at a WASD
//! movement, at his arrival and at a room change, since an on navigator's
//! steering outruns his `Intent`. His `sprint` ability, whose slot is Left
//! Shift and the pad's left-stick press in `input.json`, runs him on his
//! stamina while it is held and he goes, by either. A press of [`INTERACT`]
//! uses what stands in his reach, by his prefab's `interactor`: an object's
//! first advert with room and stock, held while he stays by it; a cot's by
//! night is his sleep, a skip to the morning ([`sleep`]). He aims by the
//! device last used ([`systems::aim`]): at the ground under the cursor, or
//! along the pad's right stick; and a use of a skill plays his strike by
//! that aim and turns him to it ([`systems::strike`]). The [`PROBE`] probe
//! reads him for scripts.

pub mod components;
pub mod sleep;
pub mod systems;

use tungsten::core::save;
use tungsten::core::{Entity, Schedule, Stage, Vec2, World, system};
use tungsten::kit::{
    ACTION_INPUT, AIM, NAVIGATE, NavGoal, Navigator, Phase, Stats, ensure_phases, navigate,
};
use tungsten::{Plugin, SceneEntity};

pub use components::Sexton;
pub use sleep::LastSleep;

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

/// [`systems::steer`], [`systems::aim`] and [`systems::click`]'s names in
/// the schedule.
pub const STEER: &str = "sexton_steer";
pub const POINT: &str = "sexton_aim";
pub const CLICK: &str = "sexton_click";

/// How far off he points by the pad, whose stick gives a way and no place.
pub const REACH: f32 = 96.0;

/// [`sleep::sleep`]'s name in the schedule.
pub const SLEEP: &str = "sexton_sleep";

/// The press's action, E and the pad's south button in `input.json`.
pub const INTERACT: &str = "interact";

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

/// Adds [`systems::steer`] to the intent phase, between `action_input` and
/// the navigator, and [`systems::aim`], between it and the kit's `aim`,
/// [`systems::click`] and
/// [`sleep::sleep`] to the frame's update, after the fixed steps the kit's
/// press runs in, and the [`PROBE`] probe.
pub struct SextonPlugin;

impl Plugin for SextonPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        let steer = Phase::Intent
            .join(system(STEER, systems::steer))
            .after(ACTION_INPUT)
            .before(NAVIGATE);
        schedule.add(Phase::Intent.stage(), steer);
        let mut by_cursor = None;
        let point = system(POINT, move |world: &mut World| {
            systems::aim(world, &mut by_cursor);
        });
        let point = Phase::Intent.join(point).after(ACTION_INPUT);
        schedule.add(Phase::Intent.stage(), point.before(AIM));
        schedule.add(Stage::Update, system(CLICK, systems::click));
        schedule.add(Stage::Update, system(SLEEP, sleep::sleep));
        schedule.add(Stage::Update, system("sexton_stride", systems::stride));
        world.add_script_probe(
            PROBE,
            "The Sexton: `{position: [x, y], room, floor, using, health, fuels: {supply, stamina, faith, corruption}, skills: {gun, saw, rite, pit}, carrying, refused}`, his body's ground point, the room the trip has him in (null in town), his floor, the advert whose place he holds (null with none), his health, his four fuels now, the skill in each slot, whether he carries a body, and the last press that did nothing as `{what, why}` (a skill's ability or `road`; `no_cost`, `not_ready`, `no_target`, `lost` or `other`; null with none).",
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

/// Ends a run's Sexton, in gameplay's exit: the last night's record
/// goes with the run.
pub fn end_run(world: &mut World) {
    world.remove_resource::<LastSleep>();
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
