//! The town, the game's own room (the roadmap's §2.1): `town`, isometric,
//! 48 × 48 cells of 32 px at the origin, kept loaded while the Sexton is
//! out, its 15 people standing as its objects, owned by it and saved with
//! it, and the floors table the game's World keeps, which no other room
//! gives ([`floors_check`]). Its gameplay state, [`GameplayState`], spawns
//! the town and the Sexton for a run, fresh or from a save, on a clock the
//! parish starts again for each ([`parish::begin_run`]), holds the game
//! clock while a screen covers it and opens game over when he dies.

pub mod components;

use tungsten::core::assets::room::{PlaceShape, RoomRegistry};
use tungsten::core::physics::teleport;
use tungsten::core::save::{SaveState, Saved, regenerate, restore_world};
use tungsten::core::{CameraController, Entity, Position, Vec2, With, World};
use tungsten::kit::sim::SimState;
use tungsten::kit::{CueListener, Health};
use tungsten::{GameState, SceneEntity, StateContext, StateId, StateStack};

pub use components::Town;

use crate::features::sexton::{self, Sexton};
use crate::features::trip::{self, Trip};
use crate::features::{harm, hud, parish, skills};
use crate::game::GAMEPLAY;
use crate::save::SaveGame;
use crate::shell::{self, RunStart};

/// How far off a cue's sound is whole and how far off it is silent, and at
/// what distance to a side it plays on that side alone, in px of the ground.
const NEAR: f32 = 120.0;
const FAR: f32 = 640.0;
const PAN: f32 = 420.0;

/// How far a blow shakes the view at most, in px.
const SHAKE: Vec2 = Vec2::new(12.0, 8.0);

/// The town's room, by its manifest ID, and its places: the Sexton's start,
/// the gate to the site and the point beside it he comes back to.
pub const TOWN: &str = "town";
pub const START: &str = "start";
pub const GATE: &str = "gate";
pub const GATE_RETURN: &str = "gate_return";

/// Holds every room the game registers to the roadmap's §2.1: each
/// isometric, and only the town giving `floors`, so the World keeps the
/// town's table in every room.
///
/// # Errors
///
/// Each room that breaks it, joined by "; ".
pub fn floors_check(world: &World) -> Result<(), String> {
    let rooms = world
        .get_resource::<RoomRegistry>()
        .ok_or("the World has no rooms")?;
    let mut problems = Vec::new();
    for id in rooms.ids() {
        let Some(room) = rooms.room(id) else {
            continue;
        };
        if !room.orientation.is_some_and(|view| view.is_isometric()) {
            problems.push(format!("room `{id}` is not isometric"));
        }
        match (id == TOWN, room.floors.is_some()) {
            (true, false) => problems.push(format!("room `{id}` gives no floors")),
            (false, true) => problems.push(format!("room `{id}` gives floors")),
            _ => {}
        }
    }
    if rooms.room(TOWN).is_none() {
        problems.push(format!("no room `{TOWN}`"));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems.join("; "))
    }
}

/// The point of place `shape`, a point's own.
fn point(shape: &PlaceShape) -> Option<Vec2> {
    match shape {
        PlaceShape::Point(at) => Some(*at),
        _ => None,
    }
}

/// Spawns the town at the origin, owned by gameplay, a live one despawned
/// first, and keeps its places in the [`Town`] resource. The startup load
/// checked the room, so a failure here is a bug.
pub fn spawn(world: &mut World) -> Town {
    let live = world
        .get_resource::<RoomRegistry>()
        .and_then(|rooms| rooms.live(TOWN))
        .is_some_and(|instance| world.is_alive(instance));
    if live && let Err(err) = world.despawn_room(TOWN) {
        log::warn!("The last town stays: {err}");
    }
    let scene = (SceneEntity { state_id: GAMEPLAY },);
    let spawned = world
        .spawn_room(TOWN, Vec2::ZERO, &scene)
        .unwrap_or_else(|err| panic!("the town spawns: {err}"));
    let place = |id: &str| {
        spawned
            .place(id)
            .map(|place| place.shape.clone())
            .unwrap_or_else(|| panic!("the town has a place `{id}`"))
    };
    let town = Town {
        start: point(&place(START)).expect("the town's start is a point"),
        gate: place(GATE),
        gate_return: point(&place(GATE_RETURN)).expect("the gate's return is a point"),
    };
    world.insert_resource(town.clone());
    town
}

/// Lays `save`'s run over the new one: the site the save names is
/// generated again from its record, the town and the Sexton, spawned
/// fresh, take the save's changes, then a save made in a room starts there,
/// taking back its kept record. A save whose site does not generate, or
/// that does not load, leaves the new run; a room that does not start
/// leaves him at the gate's return, in town, his walk stopped.
fn continue_run(world: &mut World, save: &SaveGame) {
    let scene = (SceneEntity { state_id: GAMEPLAY },);
    if let Err(err) = regenerate(world, &save.world) {
        log::warn!("The save's site did not generate: {err}");
        return;
    }
    if let Err(err) = restore_world(world, &save.world, &scene) {
        log::warn!("The save's run did not load: {err}");
        return;
    }
    let Some(room) = &save.room else {
        return;
    };
    if trip::start_in(world, room) {
        return;
    }
    let back = world.resource::<Town>().gate_return;
    if let Some(sexton) = sexton::entity(world) {
        teleport(world, sexton, back);
        sexton::stop(world);
    }
}

/// Gameplay: the run's rooms and the Sexton spawn with it and leave with
/// it, as its resources do; it holds the game clock while a screen covers
/// it, and opens game over when he dies.
pub struct GameplayState {
    start: Option<RunStart>,
}

impl GameplayState {
    #[must_use]
    pub fn new(start: RunStart) -> Self {
        Self { start: Some(start) }
    }
}

impl GameState for GameplayState {
    fn id(&self) -> StateId {
        GAMEPLAY
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let world = &mut *ctx.world;
        let start = self.start.take().unwrap_or_default();
        if let Err(problem) = floors_check(world) {
            log::warn!("The rooms break the floors rule: {problem}");
        }
        // Before anything spawns: the run's clock, not the title's.
        parish::begin_run(world);
        world.insert_resource(Trip::default());
        let town = spawn(world);
        let sexton = sexton::spawn(world, town.start, start.difficulty);
        if let Some(save) = &start.save {
            continue_run(world, save);
        }
        skills::learn(world);
        // Every run starts its view on him, a load's too.
        let at = world.get::<Position>(sexton).map_or(town.start, |at| at.0);
        let camera = world.resource_mut::<CameraController>();
        (camera.shake_max_offset, camera.shake_frequency_hz) = (SHAKE, 18.0);
        camera.cut_to(at);
        hud::build(world);
        // They leave the World after gameplay's exit.
        world.insert_resource(
            CueListener::new(NEAR, FAR)
                .following_body(sexton)
                .with_pan(PAN),
        );
        let stack = world.resource_mut::<StateStack>();
        stack.own_resource::<CueListener>();
        stack.own_resource::<Trip>();
        stack.own_resource::<Town>();
        stack.own_resource::<Sexton>();
        stack.own_resource::<SaveState>();
    }

    fn on_exit(&mut self, ctx: &mut StateContext) {
        // The next run spawns its own rooms, which a live one would refuse.
        trip::despawn_rooms(ctx.world);
        parish::end_run(ctx.world);
        sexton::end_run(ctx.world);
        harm::end_run(ctx.world);
        skills::end_run(ctx.world);
        // Its entities, despawned at the frame's flush after the next run
        // has entered, hold no save identity meanwhile: the global Sexton's
        // would meet the next run's.
        let saved: Vec<Entity> = ctx.world.query_filtered::<Entity, With<Saved>>().collect();
        for entity in saved {
            ctx.world.remove_component::<Saved>(entity);
        }
        // Nor a sim state: that frame's step is the next run's clock's
        // first, at a world time before theirs. The kit's own holders, the
        // outdoors, are not gameplay's and stay.
        let holders: Vec<Entity> = ctx
            .world
            .query_filtered::<(Entity, &SceneEntity), With<SimState>>()
            .filter(|(_, owner)| owner.state_id == GAMEPLAY)
            .map(|(entity, _)| entity)
            .collect();
        for entity in holders {
            ctx.world.remove_component::<SimState>(entity);
        }
    }

    /// The game clock holds while pause, game over or another screen covers
    /// gameplay, and runs again once it is back on top.
    fn holds_clock(&self) -> bool {
        true
    }

    fn update(&mut self, world: &mut World) {
        let dead = sexton::entity(world)
            .and_then(|sexton| world.get::<Health>(sexton))
            .is_some_and(Health::is_dead);
        if dead {
            shell::game_over(world);
        }
    }
}
