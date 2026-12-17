//! The level: `level.tmj`'s tile layers and its object layers, which place
//! the props, the slab colliders, the hazards, the moving platforms, the
//! areas and the ambient emitters from generated prefabs, under the world's
//! gravity, with the camera's bounds and its zoom by the window's height.
//! Its presentation: the sky, the moon and the parallax strips with each
//! area's far strip and night sky, the title's starry night while no run
//! is live (`title`), the glows with their lights, the cursor, each area's
//! light and today's post stack.

pub mod components;
pub mod draw;
pub mod elevator;
pub mod geyser;
pub mod lava;
pub mod rooms;
pub mod systems;
pub mod title;

use std::collections::HashSet;

use glam::{Vec2, Vec3};
use tungsten::core::post::{BloomParams, PostPass, PostStack, VignetteParams};
use tungsten::core::save::SaveOptions;
use tungsten::core::{
    AmbientLight, Bundle, CameraController, Collider, DataRegistry, Entity, EventCursor, Light,
    Position, RigidBodyBundle, Schedule, SpawnContext, Stage, TilemapInstance, TilemapRegistry,
    Transform, World, system,
};
use tungsten::kit::{
    Interacted, Phase, StateMachine, TRANSFORM_PROPAGATE, Tags, WorldBounds, ensure_phases,
};
use tungsten::plugins::{CAMERA_UPDATE, PARTICLE_COUNT_REFRESH, PHYSICS_SYNC};
use tungsten::{Extracts, Plugin, SceneEntity};

use crate::features::player;
use crate::game::GAMEPLAY;
use crate::shared::{SaveId, Saved};

/// The level's tilemap, by its manifest ID.
pub const MAP: &str = "ex10_level";
/// The `opaque_tiles` entry that names the sprites every pixel of which is
/// opaque.
pub const OPAQUE: &str = "level";
/// A tile's side, in world pixels.
pub const TILE: f32 = 64.0;
/// The physics layer of lava's surface, as a mask bit (`tools/level.py`'s
/// `LAVA_LAYER`, 4): a static box at each basin's skin that the player's
/// controller stands on and that meets no body, so balls, blocks and the
/// enemies, whose filters leave it out, fall in.
pub const LAVA_LAYER: u32 = 1 << 4;
/// The rows of tiles a view shows at a zoom of 1.
pub const CAMERA_ROWS: f32 = 18.0;
/// The map's marker where a fresh run's player stands, its feet's point.
pub const SPAWN_MARKER: &str = "spawn";
/// The map's place whose row a fall ends the run below: `tools/level.json`'s
/// `kill_row`, which the player's rule reads at its spawn.
pub const KILL_MARKER: &str = "kill";
/// How far past the loaded map's edges, and each room's ([`rooms::boxes`]),
/// the box the bodies live in reaches: two tiles a side, eight above and
/// below. That box is the run's
/// `WorldBounds` ([`spawn`]): past it, one has escaped the level. A toy, a
/// prop, the dummy or an enemy whose point, its sprite's top-left corner,
/// leaves it goes at the frame's flush (its prefab's `despawn_outside`),
/// and the player past its sides or the kill row dies.
pub const LEVEL_PAD: Vec2 = Vec2::new(2.0 * TILE, 8.0 * TILE);

/// The start's boundary (01 (k)) for the level's box `bounds`: a box left
/// of the map, from x -64 to 0 and from the box's top to its foot, its min
/// and max corners. A static body in the slabs' stone layer meeting every
/// layer, drawing nothing and saved by no save, so nothing flung over the
/// start's wall leaves the map on the left; the map cannot place it, since
/// the tests' sky refuses an object there.
#[must_use]
pub fn boundary(bounds: &WorldBounds) -> [Vec2; 2] {
    [
        Vec2::new(-TILE, bounds.min().y),
        Vec2::new(0.0, bounds.max().y),
    ]
}
/// The camera's shake at full trauma, in world pixels, its carrier and its
/// decay: a hit's trauma of 0.5 moves the view a few pixels for half a
/// second. The shell's Screen shake option scales the offset.
pub const SHAKE_OFFSET: Vec2 = Vec2::new(0.22 * TILE, 0.12 * TILE);
pub const SHAKE_HZ: f32 = 18.0;
pub const SHAKE_DECAY: f32 = 2.2;
/// Midnight: the ambient light the lit sprites take, and the moon's fill.
pub const AMBIENT: Vec3 = Vec3::new(0.62, 0.62, 0.57);
pub const MOONLIGHT: Vec3 = Vec3::new(0.85, 0.85, 0.72);
pub const MOONLIGHT_INTENSITY: f32 = 0.1;
/// Indoors, a cave: the ambient the lit sprites take there, the moon out;
/// e01hollow's darker cave, 0.30's hue at 0.22.
pub const AMBIENT_INDOOR: Vec3 = Vec3::new(0.22, 0.205, 0.235);
/// The real seconds an area's light takes to ease from outdoors to indoors
/// or back.
pub const LIGHT_EASE: f32 = 1.0;
/// How far, in world pixels, a far strip and the night sky crossfade each
/// side of the border between two areas.
pub const AREA_FADE: f32 = 5.0 * TILE;
/// [`systems::glows`]'s name: the player's lantern writes its glow before.
pub const GLOWS: &str = "level_glows";

/// The level as a plugin: the components its prefabs name, the camera's
/// shake, the geysers' chill and their cycles, the kit's timed machine, on
/// the step, `level_zoom` before the camera's update, the glows in the present
/// phase, the geysers' look before the frame's transform propagation and its particles, the bursts' cleanup and the title's sky in `Update`, the title's
/// view before the camera's update, and the backdrop under the engine's
/// default drawing.
pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        // Before the manifest loads, which checks each prefab's components.
        world.register_saved_with(
            "geyser",
            SaveOptions::<geyser::Geyser>::form::<geyser::GeyserForm>(),
        );
        world.register_saved::<lava::Lava>("lava");
        world.register_component::<components::Hazard>("hazard");
        world.register_component::<components::Area>("area");
        // With its parts' place, so the glows' first frame moves no owner
        // but for the kit's `Children`.
        world.register_component_with("glow", |glow: components::Glow, _: &SpawnContext<'_>| {
            (glow, components::GlowParts::default())
        });
        world.register_component::<elevator::Lift>("elevator");
        world.register_component::<geyser::Geyser>("geyser");
        // The geysers' cycle, the kit's machine, which registers no name
        // of its own: a prefab's component and a saved one.
        world.register_component::<StateMachine<geyser::GeyserPhase>>("geyser_phase");
        world.register_saved::<StateMachine<geyser::GeyserPhase>>("geyser_phase");
        world.register_data_kind::<components::OpaqueTiles>("opaque_tiles");
        if let Some(camera) = world.get_resource_mut::<CameraController>() {
            camera.shake_amplitude = Vec2::ZERO;
            camera.shake_frequency_hz = SHAKE_HZ;
            camera.shake_decay = SHAKE_DECAY;
            camera.shake_max_offset = SHAKE_OFFSET;
        }
        world.insert_resource(components::Zoom::default());
        world.resource_mut::<Extracts>().replace_sprites(draw::base);
        ensure_phases(schedule);
        schedule.add(
            Stage::FixedUpdate,
            Phase::Tick.join(system("geyser_tick", geyser::tick)),
        );
        geyser::machine().build(schedule, world);
        schedule.add(
            Stage::FixedUpdate,
            Phase::Intent.join(system("elevator_tick", elevator::tick)),
        );
        let take = system("lava_take", lava::take)
            .after("props_heat")
            .before("cascade_run");
        schedule.add(Stage::FixedUpdate, Phase::Overlap.join(take));
        let mut bites = EventCursor::new();
        let throw = system("lava_throw", move |world: &mut World| {
            lava::throw(world, &mut bites);
        });
        schedule.add(Stage::FixedUpdate, Phase::React.join(throw));
        let mut presses = EventCursor::<Interacted>::new();
        let exits = system("level_exits", move |world: &mut World| {
            rooms::exits(world, &mut presses);
        });
        schedule.add(Stage::FixedUpdate, Phase::React.join(exits));
        schedule.add(
            Stage::PostUpdate,
            Phase::Present.join(system("elevator_look", elevator::look)),
        );
        schedule.add(
            Stage::PostUpdate,
            Phase::Present.join(system("crust_look", lava::look)),
        );
        let zoom = system("level_zoom", systems::zoom).before(CAMERA_UPDATE);
        schedule.add(Stage::PostUpdate, zoom);
        schedule.add(Stage::Update, system("title_sky", title::sky));
        schedule.add(
            Stage::PostUpdate,
            Phase::Present.join(system(GLOWS, systems::glows)),
        );
        schedule.add(
            Stage::PostUpdate,
            Phase::Present.join(system("level_light", systems::light)),
        );
        // Before the frame's propagation, which places each plume by the
        // offset the look sets, and its emission, whose embers the look
        // starts and stops.
        let geysers = system("geyser_look", geyser::look)
            .after(PHYSICS_SYNC)
            .before(TRANSFORM_PROPAGATE)
            .before(PARTICLE_COUNT_REFRESH);
        schedule.add(Stage::PostUpdate, geysers);
    }
}

/// The cursor's sprite, drawn after every other sprite contribution: the
/// plugin `game::register` adds last.
pub struct CursorPlugin;

impl Plugin for CursorPlugin {
    fn build(&self, _schedule: &mut Schedule, world: &mut World) {
        world.resource_mut::<Extracts>().add_sprites(draw::cursor);
    }
}

/// Spawns the level for a run, owned by gameplay: the map and its objects,
/// each one a save names ([`saved`]) taking the save ID its name derives
/// ([`SaveId::authored`]), the level's box and the start's boundary
/// ([`boundary`]), the basins' chill and crust ([`lava::start`]), the geysers' cycles
/// ([`geyser::start`]), the elevators' decks listed ([`elevator::start`]),
/// each prefab a map point names, the cellar's door ([`spawn_placed`]),
/// the moon's light, the area's light, the midnight ambient and the post stack. The player's
/// prefab carries the run's camera, a rig bounded by the map or the room it
/// stands in ([`systems::zoom`]). Returns the
/// objects in layer and file order.
///
/// # Panics
///
/// When the map's objects fail to spawn, or a saved one has no name or a
/// name whose save ID another's, or the player's, takes.
pub fn spawn(world: &mut World) -> Vec<Entity> {
    let map = TilemapInstance::new(MAP, Vec2::ZERO);
    world.spawn_with((map, SceneEntity { state_id: GAMEPLAY }));
    // Each object takes its state in its spawn's own move: an insert after
    // it would leave an archetype behind for every query to list.
    let prepared = world
        .prepare_map_objects_named(MAP, Vec2::ZERO)
        .expect("the level's objects load with the manifest");
    let mut names = Vec::with_capacity(prepared.len());
    let mut objects = Vec::with_capacity(prepared.len());
    for (prefab, name) in prepared {
        objects.push(
            prefab
                .with((SceneEntity { state_id: GAMEPLAY },))
                .spawn(world),
        );
        names.push(name);
    }
    // Ahead of the kept IDs: a basin then never stands with a kept ID and
    // no `Lava`, so its chain is an archetype shorter, one fewer in every
    // body query's list.
    lava::start(world);
    let mut taken = HashSet::from([SaveId::authored(player::SAVE_NAME)]);
    let mut named = Vec::new();
    for (&entity, name) in objects.iter().zip(&names) {
        if saved(world, entity) {
            assert!(!name.is_empty(), "a saved map object has no name");
            let id = SaveId::authored(name);
            assert!(taken.insert(id), "the map's `{name}` takes a taken save ID");
            world.insert(entity, Saved::kept(id));
            named.push((entity, name.clone()));
        }
    }
    world.insert_resource(SavedNames(named));
    // The box the bodies live in, the loaded map and the rooms grown by
    // `LEVEL_PAD`:
    // what the kit's `despawn_outside` rules on the toys', props', dummy's
    // and enemies' prefabs leave, and the player's and the lightning's read.
    let size = world
        .get_resource::<TilemapRegistry>()
        .and_then(|maps| maps.get(MAP))
        .expect("the level's map loads with the manifest")
        .pixel_size();
    let bounds = WorldBounds::new(
        -LEVEL_PAD,
        rooms::boxes(world).fold(size, |far, (_, room)| far.max(room)) + LEVEL_PAD,
    );
    world.insert_resource(bounds);
    let [min, max] = boundary(&bounds);
    world.spawn_with(
        RigidBodyBundle::r#static(
            Position((min + max) * 0.5),
            Collider::aabb((max - min) * 0.5),
        )
        .with_layers(crate::features::enemies::SLAB_LAYER)
        .with((SceneEntity { state_id: GAMEPLAY },)),
    );
    geyser::start(world);
    elevator::start(world);
    spawn_placed(world);
    let mut moon = Light::directional(MOONLIGHT, -std::f32::consts::FRAC_PI_4);
    moon.intensity = MOONLIGHT_INTENSITY;
    world.spawn_with((
        moon,
        Transform::default(),
        SceneEntity { state_id: GAMEPLAY },
    ));
    world.insert_resource(components::AreaLight::default());
    // What the map's opaque tiles hide of the backdrop.
    let cover = world
        .get_resource::<TilemapRegistry>()
        .and_then(|maps| maps.get(MAP))
        .zip(
            world
                .get_resource::<DataRegistry>()
                .and_then(|data| data.get::<components::OpaqueTiles>(OPAQUE)),
        )
        .map(|(map, opaque)| components::Cover::of(map, Vec2::ZERO, opaque));
    if let Some(cover) = cover {
        world.insert_resource(cover);
    }
    world.insert_resource(AmbientLight(AMBIENT));
    world.insert_resource(post_stack());
    objects
}

/// The map's saved objects with their names, in spawn order: a World
/// resource from [`spawn`] to [`despawn`], which [`name_saved`] reads.
#[derive(Debug, Clone, Default)]
pub struct SavedNames(pub Vec<(Entity, String)>);

/// Names each of the map's saved objects for the engine's saves by its
/// name in area [`MAP`], once the run's setup is done, so its baseline is
/// its set-up state: its kept identity, the same save ID, which the run's
/// start reads, gives way to the name's.
pub fn name_saved(world: &mut World) {
    let named = world
        .get_resource::<SavedNames>()
        .map(|names| names.0.clone())
        .unwrap_or_default();
    for (entity, name) in named {
        if !world.is_alive(entity) {
            continue;
        }
        world.remove_component::<Saved>(entity);
        if let Err(err) = tungsten::core::save::name(world, entity, Some(MAP), &name) {
            log::warn!("{err}");
        }
    }
}

/// The tag of a prefab whose map objects a save names: a hazard's, a
/// deck's, the dummy's, an enemy's, an orb's and the geyser's carry it
/// (`tools/level.py`'s `SAVED` and the content prefabs' `tags`).
pub const SAVED_TAG: &str = "level.saved";

/// Whether a save names the map object `entity`, which then takes a save
/// ID: one whose prefab carries [`SAVED_TAG`], a lava basin, a deck, the
/// elevator's among them, a dummy, an enemy, a placed orb or a geyser, the
/// layers `tools/level.py` holds to unique names. Props, slabs, iron,
/// areas, emitters and markers take none, so an art change moves no save
/// (schema 10).
fn saved(world: &World, entity: Entity) -> bool {
    world
        .get::<Tags>(entity)
        .is_some_and(|tags| tags.has(SAVED_TAG))
}

/// Undoes what [`spawn`] set beyond its entities, which leave with
/// gameplay, and despawns a room left loaded ([`rooms::despawn`]): the
/// area's light, the ambient light and the post stack.
pub fn despawn(world: &mut World) {
    rooms::despawn(world);
    world.remove_resource::<SavedNames>();
    world.remove_resource::<elevator::Decks>();
    world.remove_resource::<WorldBounds>();
    world.remove_resource::<components::Cover>();
    world.remove_resource::<components::AreaLight>();
    world.insert_resource(AmbientLight::default());
    world.insert_resource(PostStack::default());
}

/// Midnight's post stack, today's: highlights bloom enough that the Bloom
/// option reads (B6) and the corners darken a little, with no blur over the
/// pixel art.
#[must_use]
pub fn post_stack() -> PostStack {
    PostStack(vec![
        PostPass::Bloom(BloomParams {
            threshold: 0.72,
            knee: 0.16,
            intensity: 0.6,
            radius: 0.65,
        }),
        PostPass::Vignette(VignetteParams {
            inner: 0.38,
            outer: 0.78,
            strength: 0.18,
            color: [0.015, 0.013, 0.02, 1.0],
        }),
    ])
}

/// The point of the map's marker `name`, an object with no class.
#[must_use]
pub fn marker(world: &World, name: &str) -> Option<Vec2> {
    markers(world, name).into_iter().next()
}

/// The points of every map marker named `name`, objects with no class, in
/// file order.
#[must_use]
pub fn markers(world: &World, name: &str) -> Vec<Vec2> {
    let Some(map) = world
        .get_resource::<TilemapRegistry>()
        .and_then(|maps| maps.get(MAP))
    else {
        return Vec::new();
    };
    map.object_layers
        .iter()
        .flat_map(|layer| &layer.objects)
        .filter(|object| object.class.is_empty() && object.name == name)
        .map(|object| object.position)
        .collect()
}

/// The prefix of a map marker's name that spawns the prefab the rest of
/// it names ([`spawn_placed`]).
pub const PLACED: &str = "prefab.";

/// Spawns at each map marker named `prefab.<id>` prefab `id`, owned by
/// gameplay: the cellar's door at its feet's point ([`rooms::DOOR`]).
pub fn spawn_placed(world: &mut World) {
    let Some(map) = world
        .get_resource::<TilemapRegistry>()
        .and_then(|maps| maps.get(MAP))
    else {
        return;
    };
    let placed: Vec<(String, Vec2)> = map
        .object_layers
        .iter()
        .flat_map(|layer| &layer.objects)
        .filter(|object| object.class.is_empty())
        .filter_map(|object| {
            let id = object.name.strip_prefix(PLACED)?;
            Some((id.to_owned(), object.position))
        })
        .collect();
    for (id, at) in placed {
        let prefab = world.prepare_prefab(&id, at.to_array());
        let scene = (SceneEntity { state_id: GAMEPLAY },);
        if let Err(err) = prefab.map(|prefab| prefab.with(scene).spawn(world)) {
            log::warn!("the map's `{PLACED}{id}`: {err}");
        }
    }
}

/// The boxes of every map marker named `name` that has a size, objects
/// with no class: each one's top-left corner and its far one, in file
/// order. The pit's interior and its shelves are such rectangles.
#[must_use]
pub fn marker_boxes(world: &World, name: &str) -> Vec<(Vec2, Vec2)> {
    let Some(map) = world
        .get_resource::<TilemapRegistry>()
        .and_then(|maps| maps.get(MAP))
    else {
        return Vec::new();
    };
    map.object_layers
        .iter()
        .flat_map(|layer| &layer.objects)
        .filter(|object| object.class.is_empty() && object.name == name)
        .map(|object| (object.position, object.position + object.size))
        .collect()
}

/// The map's markers where a fresh run sets a loose iron block down: each
/// a block's centre, on the mine's cut, a lightning rod.
pub const IRON_MARKER: &str = "iron";
/// The map's markers where a fresh run sets a pine crate and a powder keg
/// down: each a box's centre.
pub const CRATE_MARKER: &str = "crate";
pub const KEG_MARKER: &str = "keg";
/// The map's markers where a fresh run sets the hollow's rubble stones
/// down (e01hollow), by size, smallest first: each a stone's centre.
pub const STONE_MARKERS: [&str; 3] = ["stone_small", "stone_medium", "stone_large"];
