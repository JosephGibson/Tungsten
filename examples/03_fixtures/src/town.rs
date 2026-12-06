//! The `town` scene (redo 8.9's §2.13): the sim at scale in one world, there
//! for its feel and its counts. The world redo 8.9's §2.12 gives the `sim`
//! bench rows at their `default`, drawn: [`TownSize::DEFAULT`] puts 5,000
//! characters on an open area of about 7,920 × 4,950 px, each a `sim`
//! holder with needs (food, rest, and wet, which its space's rain moves), a
//! mind choosing among the adverts within its search (about 30) by
//! availability, schedule, benefit and distance, a top-down mover and a
//! `Tier` whose near prefab holds only a kinematic body; 2,500 smart
//! objects, larders, cots, workshops and seats in turn; 600 indoor spaces
//! over a fifth of the area; and 100,000 population rows waiting in 50
//! unloaded areas. The clock starts at 10:00 on day 1 at 1×. The view,
//! [`VIEW_HEIGHT`] px tall, starts at the area's centre; with `AiDetail`'s
//! defaults the characters within 160 px of it hold their bodies, at most 32
//! swapping each way a step. Near characters draw bright, far ones dim.
//!
//! The arrows (or WASD) pan the view, [`PAN`] px a second; [`JUMP`] (J)
//! moves it to the next of four points inset from the area's corners, then
//! back to its centre, so the tiers trade bodies at their cap; [`NIGHT`] (N)
//! skips the day on to 22:00, then the night's 8 hours, timed; [`VISIT`] (V)
//! loads the room [`VILLAGE`] far off the view, its rows (500 at the
//! default) generated at its first load and caught up from their unload at
//! the next, the load timed, and unloads it again. The town's day names the
//! places of a room never spawned, so a skip with the village loaded keeps
//! the town where it stands.
//!
//! Every fixtures scene composes the one shared manifest, so this scene's
//! prefabs and rooms go in the World's registries as `colony`'s do, and its
//! data (the tags, the needs, the statuses, the behaviours, the minds, the
//! weather and the calendar, the days and the village's population) through
//! a staged load of files in the OS's temp folder, so every kind's load
//! check runs as a manifest's would. `tests/integration/town.rs` walks it at
//! smaller sizes.
//!
//! `town_iso` (redo 8.13's §2.15) runs the same town through the isometric
//! view, with no floors: [`setup_iso_with`] inserts `Orientation::Isometric`
//! before [`setup_with`], whose ground is then a room of `iso` floor tiles
//! under the area, a space's floor on the cells its rect reaches, in place
//! of the stretched squares. The view's points, the arrows' pan and the
//! label's corner go through the view, so positions, the probe and the
//! counts stay on the ground as `town`'s do.
//!
//! Script hooks: the sim's probes and actions (`sim_time`, `sim_speed`,
//! `sim_value`), and the scene's probe [`TOWN`], which a demo drives; its
//! times are functional only (`D-226`).

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use glam::Vec2;
use serde_json::{Value, json};
use tungsten::core::assets::room::{Room, RoomRegistry, Tileset};
use tungsten::core::physics::RigidBody;
use tungsten::core::save::enter_area;
use tungsten::core::text::TextOutline;
use tungsten::core::{
    ActionMap, Binding, CameraController, CameraRig, CameraState, CommandBuffer, Config,
    InputState, KeyCode, Orientation, Pcg32, PrefabData, PrefabRegistry, Sprite, Stage, StagedLoad,
    Time, Transform, World, WorldLabel, WorldLabels, splitmix64, system,
};
use tungsten::kit::sim::{
    Member, Population, SimClock, SimPlugins, SimState, Space, SpaceShape, TIERS, Tier, skip,
};
use tungsten::kit::{AiDetail, KitPlugins, Mind, Phase, Stats, Tags};
use tungsten::{App, WindowSize};

const ROOT_MANIFEST: &str = "assets/manifest.json";
const LOCAL_MANIFEST: &str = "examples/03_fixtures/assets/manifest.json";

/// The scene's probe and its actions: J's jump, N's night and V's visit.
pub const TOWN: &str = "town";
pub const JUMP: &str = "town_jump";
pub const NIGHT: &str = "town_night";
pub const VISIT: &str = "town_visit";
const MOVE_UP: &str = "move_up";
const MOVE_DOWN: &str = "move_down";

/// The scene's systems: the keys once a frame, the swaps' tally a step
/// after the tiers', and the labels.
const TURN: &str = "town_turn";
const SWAPS: &str = "town_swaps";
const PRESENT: &str = "town_present";

/// The town's save area, its unloaded areas and the village's room and
/// area, spawned far off the town, its spaces and the view.
const AREA: &str = "town";
const AREAS: usize = 50;
pub const VILLAGE: &str = "town_village";
/// The room whose places the town's day names, never spawned: a skip's
/// choices search round where each character stands, as they would with
/// the places' room unloaded, and never round the village's, loaded or not.
const TOWN_PLACES: &str = "town_places";
const ROOMS_AT: Vec2 = Vec2::new(-40_000.0, -40_000.0);

/// The view's height in px, its pan in px a second, and the share of the
/// area each jump centres it on in turn.
pub const VIEW_HEIGHT: f32 = 720.0;
pub const PAN: f32 = 1_280.0;
const SPOTS: [Vec2; 5] = [
    Vec2::new(0.15, 0.15),
    Vec2::new(0.85, 0.15),
    Vec2::new(0.85, 0.85),
    Vec2::new(0.15, 0.85),
    Vec2::new(0.5, 0.5),
];

/// The rows' view, which sizes the area: the near band round it holds
/// [`NEAR_TARGET`] characters, [`LEAST_BANDS`] bands' worth of area at the
/// least; and the adverts a mind's search holds.
const BENCH_VIEW: Vec2 = Vec2::new(1_920.0, 1_080.0);
const NEAR_TARGET: f32 = 400.0;
const LEAST_BANDS: f32 = 3.0;
const CANDIDATES: f32 = 30.0;
/// A space's side as a share of its grid cell's: a fifth of its area.
const SPACE_SIDE: f32 = 0.447;

/// World milliseconds an hour; the clock's start; the night's start and
/// its hours.
pub const HOUR: u64 = 3_600_000;
const START_HOUR: f64 = 10.0;
pub const NIGHT_FROM: u64 = 22;
pub const NIGHT_HOURS: u64 = 8;
/// The weather's period in world hours: §12's six hours.
const WEATHER_PERIOD_H: f64 = 6.0;

/// Prefabs.
const CHARACTER: &str = "town_character";
const CHARACTER_NEAR: &str = "town_character_near";
const LARDER: &str = "town_larder";
const COT: &str = "town_cot";
const WORKSHOP: &str = "town_workshop";
const SEAT: &str = "town_seat";
const VILLAGER: &str = "town_villager";
const GRANARY: &str = "town_granary";
const COTS: &str = "town_cots";
const MILL: &str = "town_mill";
const GROUND: &str = "town_ground";
const FLOOR: &str = "town_floor";
/// The object kinds in turn, their colours and their adverts.
const KINDS: [(&str, [u8; 4], usize); 4] = [
    (LARDER, [200, 150, 80, 255], 2),
    (COT, [120, 140, 210, 255], 1),
    (WORKSHOP, [160, 110, 90, 255], 2),
    (SEAT, [110, 180, 120, 255], 1),
];
/// Data entries.
const NEEDS: &str = "town_needs";
const CALENDAR: &str = "town_calendar";
const WEATHER: &str = "town_weather";
const RAIN: &str = "rain";
const MIND: &str = "town_mind";
const VILLAGE_MIND: &str = "town_village_mind";
const TOWN_DAY: &str = "town_day";
const VILLAGE_DAY: &str = "town_village_day";
const USE: &str = "town_use";
const STAY: &str = "town_stay";
const EATING: &str = "town_eating";
const SLEEPING: &str = "town_sleeping";
const WORKING: &str = "town_working";
const SITTING: &str = "town_sitting";
/// The granary's stock and the meals it holds a row (§10.5's 300 for 40).
const MEALS: &str = "meals";
const MEALS_PER_ROW: f32 = 7.5;
/// Places an advert holds at most.
const PLACES: usize = 64;
/// Food lost a world hour (§10.5's 1.6 a day).
const FALL: f64 = 1.6 / 24.0;

/// Tags the scene declares.
const CHARACTER_TAG: &str = "town.character";
const VILLAGER_TAG: &str = "town.villager";
const INDOOR: &str = "space.indoor";
const FOOD: &str = "advert.food";
const REST: &str = "advert.rest";
const HUNGRY: &str = "need.food.hungry";
const TIRED: &str = "need.rest.tired";
const SOAKED: &str = "status.soaked";
const TAGS: [&str; 16] = [
    CHARACTER_TAG,
    VILLAGER_TAG,
    INDOOR,
    FOOD,
    REST,
    HUNGRY,
    TIRED,
    SOAKED,
    "activity.sleep",
    "activity.work",
    "activity.leisure",
    "activity.eat",
    "status.eating",
    "status.sleeping",
    "status.working",
    "status.sitting",
];

/// The seed's salt for the town's draws.
const TOWN_SALT: u64 = 0x7369_6d5f_746f_776e;

/// Tints: a character far and near (over the green disc), the ground and a
/// space's floor.
const FAR_TINT: [u8; 4] = [60, 70, 60, 255];
const NEAR_TINT: [u8; 4] = [255, 255, 255, 255];
const GROUND_TINT: [u8; 4] = [16, 18, 22, 255];
const FLOOR_TINT: [u8; 4] = [40, 44, 62, 255];
/// The labels.
const FONT: &str = "engine_mono";
const LABEL_SIZE: f32 = 11.0;
const LABEL_COLOR: [u8; 4] = [255, 232, 160, 255];
const LABEL_OUTLINE: [u8; 4] = [12, 12, 16, 255];
/// Half the side of the seams' white square, in px.
const WHITE_HALF: f32 = 16.0;

/// `town_iso`'s ground: its room's and tileset's ID, its cells' side in px,
/// which the `iso` family's 64 × 32 floors fill, the tiles of the open
/// ground and of a space's floor, and their layers' tints: the stone dimmed
/// toward `town`'s dark ground, a floor lighter and bluer, as its are.
const ISO_GROUND: &str = "town_iso_ground";
const ISO_CELL: u32 = 32;
const ISO_GROUND_TILE: &str = "iso_floor_0";
const ISO_SPACE_TILE: &str = "iso_floor_1";
const ISO_GROUND_TINT: [u8; 4] = [72, 78, 92, 255];
const ISO_SPACE_TINT: [u8; 4] = [128, 136, 176, 255];

/// What the town holds: §2.12's knobs, fixed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownSize {
    /// Characters on the area, smart objects and indoor spaces.
    pub characters: usize,
    pub objects: usize,
    pub spaces: usize,
    /// Population rows waiting in the town's 50 unloaded areas.
    pub rows: usize,
    /// The village's rows.
    pub village: usize,
    pub seed: u64,
}

impl TownSize {
    /// §2.12's `default`: the sim's reference scale.
    pub const DEFAULT: Self = Self {
        characters: 5_000,
        objects: 2_500,
        spaces: 600,
        rows: 100_000,
        village: 500,
        seed: 1,
    };

    /// §2.12's `min`, for tests.
    pub const MIN: Self = Self {
        characters: 120,
        objects: 60,
        spaces: 12,
        rows: 2_000,
        village: 16,
        seed: 1,
    };

    /// The area's size in px: the rows' near band scaled so
    /// [`NEAR_TARGET`] characters stand in it, [`LEAST_BANDS`] bands at the
    /// least.
    #[must_use]
    pub fn area(self) -> Vec2 {
        let bands = (self.characters as f32 / NEAR_TARGET).max(LEAST_BANDS);
        (BENCH_VIEW + Vec2::splat(2.0 * AiDetail::new().near())) * bands.sqrt()
    }

    fn adverts(self) -> usize {
        (0..self.objects).map(|i| KINDS[i % KINDS.len()].2).sum()
    }

    /// A mind's search in px: the radius that holds [`CANDIDATES`] adverts
    /// at the area's density.
    fn search(self) -> f32 {
        let size = self.area();
        let density = self.adverts().max(1) as f32 / (size.x * size.y);
        (CANDIDATES / (std::f32::consts::PI * density))
            .sqrt()
            .clamp(64.0, 4_000.0)
    }

    /// The village granary's meals at its first load.
    #[must_use]
    pub fn meals(self) -> f32 {
        MEALS_PER_ROW * self.village as f32
    }

    /// The village's adverts of each kind: [`PLACES`] places each.
    fn sets(self) -> usize {
        self.village.div_ceil(PLACES).max(1)
    }
}

/// The scene's state, a World resource [`setup_with`] inserts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TownScene {
    pub size: TownSize,
    /// The view's centre and the jumps taken.
    pub view: Vec2,
    pub jumps: u32,
    pub swaps: Swaps,
    pub night: Option<Night>,
    pub village: Village,
}

/// The tiers' swaps, tallied a step after theirs: each way in all and the
/// most in a step, and the most near characters a step left.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Swaps {
    pub gained: u64,
    pub lost: u64,
    pub most_gained: u64,
    pub most_lost: u64,
    pub most_near: u64,
}

/// The last night's skip: the nights skipped, its start and the time it
/// reached in world ms, the characters and rows after it, and its wall
/// time in ms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Night {
    pub skips: u32,
    pub from: u64,
    pub reached: u64,
    pub characters: u64,
    pub rows: u64,
    pub ms: f64,
}

/// The village: whether it stands loaded and its loads; the members the
/// last load promoted, the meals it drew, the world ms the village stood
/// unloaded before it (none at the first) and its wall time in ms; the
/// granary's meals at the last unload and when it was.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Village {
    pub loaded: bool,
    pub loads: u32,
    pub promoted: u64,
    pub drawn: f32,
    pub away: Option<u64>,
    pub ms: f64,
    meals: f32,
    left: Option<u64>,
}

/// A town character, with whether it held its body at the last tally.
#[derive(Debug, Default, Clone, Copy)]
pub struct Townsfolk {
    bodied: bool,
}

/// An object the village's room spawned.
#[derive(Debug, Default, Clone, Copy)]
struct RoomPart;

/// The instance of `town_iso`'s ground room.
#[derive(Debug, Default, Clone, Copy)]
struct IsoGround;

/// Runs the `town` scene: the root config and both manifests, the kit and
/// the sim ([`configure`]), the town at [`TownSize::DEFAULT`] at startup
/// ([`setup`]).
///
/// # Errors
///
/// When the config does not load or the App fails, as [`App::run`] says.
pub fn run() -> anyhow::Result<()> {
    run_scene("Fixtures — town (redo 8.9's §2.13)", setup)
}

/// Runs the `town_iso` scene (redo 8.13's §2.15): [`run`]'s town through
/// the isometric view ([`setup_iso`]).
///
/// # Errors
///
/// As [`run`].
pub fn run_iso() -> anyhow::Result<()> {
    run_scene("Fixtures — town_iso (redo 8.13's §2.15)", setup_iso)
}

/// The App titled `title` on both manifests, [`configure`]d, with `setup`
/// at startup.
fn run_scene(title: &str, setup: fn(&mut World)) -> anyhow::Result<()> {
    let mut config = Config::load("tungsten.json")?;
    config.window.title = title.to_string();
    let mut app = App::new(config)?;
    app.set_manifest_roots(vec![
        PathBuf::from(ROOT_MANIFEST),
        PathBuf::from(LOCAL_MANIFEST),
    ]);
    configure(&mut app);
    app.on_startup(move |world, _renderer| setup(world));
    app.run()
}

/// The scene's plugins, systems and probe: the kit's set and the sim's,
/// `AiDetail`'s defaults, [`TURN`] once a frame, [`SWAPS`] a step after the
/// tiers', [`PRESENT`] in the present phase, and [`TOWN`]. A test builds
/// the same, then loads the manifest and calls [`setup_with`].
pub fn configure(app: &mut App) {
    app.add_plugins(KitPlugins::set());
    app.add_plugins(SimPlugins::set());
    app.world_mut().insert_resource(AiDetail::new());
    app.add_system_to(Stage::Update, system(TURN, turn));
    app.add_system_to(
        Phase::Tick.stage(),
        Phase::Tick.join(system(SWAPS, swaps)).after(TIERS),
    );
    app.add_system_to(
        Phase::Present.stage(),
        Phase::Present.join(system(PRESENT, present)),
    );
    app.world_mut().add_script_probe(
        TOWN,
        "The town: `{characters, town, rows, near, view, jumps, swaps: {gained, lost, most_gained, most_lost, most_near}, night: {skips, from, reached, hours, characters, rows, ms}, village: {loaded, loads, promoted, drawn, away_hours, ms}}`: the characters live (the town's and the village's), the town's, the population rows, the near characters on bodies, the view's centre, the jumps, the swaps the tiers made each way, in all and the most in a step, and the most near a step left; the last night's skip (null before one): the nights skipped, its start and end in world ms, its hours, the characters and rows after it and its wall time; the village: loaded, its loads, the members its last load promoted, the meals that load drew, the hours it stood unloaded before (null at the first) and the load's wall time. Times are functional only.",
        |world, _args| Ok(probe(world)),
    );
}

/// The scene at [`TownSize::DEFAULT`], once the manifests have loaded.
///
/// # Panics
///
/// As [`setup_with`].
pub fn setup(world: &mut World) {
    setup_with(world, TownSize::DEFAULT);
}

/// The `town_iso` scene at [`TownSize::DEFAULT`], once the manifests have
/// loaded.
///
/// # Panics
///
/// As [`setup_iso_with`].
pub fn setup_iso(world: &mut World) {
    setup_iso_with(world, TownSize::DEFAULT);
}

/// The `town_iso` scene at `size` (redo 8.13's §2.15):
/// `Orientation::Isometric` inserted, then [`setup_with`]'s town.
///
/// # Panics
///
/// As [`setup_with`], and when its ground's room does not compile or spawn.
pub fn setup_iso_with(world: &mut World, size: TownSize) {
    world.insert_resource(Orientation::Isometric);
    setup_with(world, size);
}

/// The scene at `size`, once the manifests have loaded: the keys, the
/// prefabs and the rooms, the data through its staged load; the ground,
/// the spaces with their floors, the objects and the characters, at the
/// seeded points; the rows; and the view at the area's centre. Under the
/// isometric view the ground and the floors are [`spawn_iso_ground`]'s
/// room, and the view's point goes through `to_view`.
///
/// # Panics
///
/// When the scene's own data fails its load checks, or a room does not
/// compile.
pub fn setup_with(world: &mut World, size: TownSize) {
    add_bindings(world);
    insert_prefabs(world, size);
    insert_rooms(world);
    load_data(world, size).unwrap_or_else(|e| panic!("the town's data: {e}"));
    let orientation = Orientation::of(world);
    let area = size.area();
    if !orientation.is_isometric() {
        let ground = spawn(world, GROUND, Vec2::ZERO);
        scale_to(world, ground, area);
    }
    let mut rng = Pcg32::seeded(splitmix64(size.seed ^ TOWN_SALT));
    let spaces = spawn_spaces(world, size, &mut rng);
    if orientation.is_isometric() {
        spawn_iso_ground(world, area, &spaces);
    }
    spawn_objects(world, size, &mut rng);
    spawn_characters(world, size, &mut rng);
    world.insert_resource(table(size));
    let view = area * 0.5;
    if let Some(controller) = world.get_resource_mut::<CameraController>() {
        let mut rig = CameraRig::scripted(orientation.to_view(view));
        rig.view_height = Some(VIEW_HEIGHT);
        controller.rig = rig;
    }
    // The view placed now, so the tiers' first step reads it, not the
    // origin's.
    tungsten::camera_update_system(world);
    world.insert_resource(TownScene {
        size,
        view,
        jumps: 0,
        swaps: Swaps::default(),
        night: None,
        village: Village {
            loaded: false,
            loads: 0,
            promoted: 0,
            drawn: 0.0,
            away: None,
            ms: 0.0,
            meals: size.meals(),
            left: None,
        },
    });
}

fn spawn(world: &mut World, id: &str, at: Vec2) -> tungsten::core::Entity {
    world
        .spawn_prefab(id, at)
        .unwrap_or_else(|e| panic!("the town's `{id}`: {e}"))
}

/// The seams' white square of `entity` stretched to `size` px.
fn scale_to(world: &mut World, entity: tungsten::core::Entity, size: Vec2) {
    if let Some(drawn) = world.get_mut::<Transform>(entity) {
        drawn.scale = size / (2.0 * WHITE_HALF);
    }
}

/// The pan on the moves the root `input.json` lacks (`move_up`,
/// `move_down`, and `move_left` and `move_right` on a map without it), and
/// [`JUMP`] on J, [`NIGHT`] on N and [`VISIT`] on V, added to the action
/// map once each.
fn add_bindings(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    let key = |code| Binding::Key { code };
    for (action, wanted) in [
        (
            "move_left",
            vec![key(KeyCode::ArrowLeft), key(KeyCode::KeyA)],
        ),
        (
            "move_right",
            vec![key(KeyCode::ArrowRight), key(KeyCode::KeyD)],
        ),
        (MOVE_UP, vec![key(KeyCode::ArrowUp), key(KeyCode::KeyW)]),
        (MOVE_DOWN, vec![key(KeyCode::ArrowDown), key(KeyCode::KeyS)]),
        (JUMP, vec![key(KeyCode::KeyJ)]),
        (NIGHT, vec![key(KeyCode::KeyN)]),
        (VISIT, vec![key(KeyCode::KeyV)]),
    ] {
        let mut bindings = map.bindings(action).to_vec();
        for binding in wanted {
            if !bindings.contains(&binding) {
                bindings.push(binding);
            }
        }
        map.replace_bindings(action, bindings);
    }
}

/// [`TURN`]: the held moves pan the view, [`JUMP`] jumps it, [`NIGHT`]
/// skips the night and [`VISIT`] loads or unloads the village. The view's
/// point is a ground point; under the isometric view the pan is the
/// screen's, through `to_ground`, and the rig's point goes through
/// `to_view`.
fn turn(world: &mut World) {
    let Some((pan, jump, night, visit)) = world
        .get_resource::<InputState>()
        .zip(world.get_resource::<ActionMap>())
        .map(|(input, map)| {
            let held = |action| f32::from(u8::from(map.is_pressed(input, action)));
            (
                Vec2::new(
                    held("move_right") - held("move_left"),
                    held(MOVE_DOWN) - held(MOVE_UP),
                ),
                map.just_pressed(input, JUMP),
                map.just_pressed(input, NIGHT),
                map.just_pressed(input, VISIT),
            )
        })
    else {
        return;
    };
    let dt = world.get_resource::<Time>().map_or(0.0, Time::delta);
    let orientation = Orientation::of(world);
    let Some(scene) = world.get_resource_mut::<TownScene>() else {
        return;
    };
    let area = scene.size.area();
    let mut view = scene.view + orientation.to_ground(pan.normalize_or_zero() * PAN * dt);
    if jump {
        view = SPOTS[scene.jumps as usize % SPOTS.len()] * area;
        scene.jumps += 1;
    }
    let view = view.clamp(Vec2::ZERO, area);
    if view != scene.view {
        scene.view = view;
        if let Some(controller) = world.get_resource_mut::<CameraController>() {
            controller.rig.set_point(orientation.to_view(view));
        }
    }
    if night {
        skip_night(world);
    }
    if visit {
        if world.resource::<TownScene>().village.loaded {
            leave_village(world);
        } else {
            visit_village(world);
        }
    }
}

/// World time now, once the clock has started.
fn now_of(world: &World) -> Option<u64> {
    world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map(SimClock::now)
}

/// The day skipped on to 22:00, untimed, then the night's 8 hours, timed:
/// its start, the time it reached, the characters and rows after it and
/// its wall time kept.
fn skip_night(world: &mut World) {
    let Some(clock) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
    else {
        log::warn!("town: no night's skip before the clock starts");
        return;
    };
    let now = clock.now();
    let day = clock.calendar_in_use().day_ms();
    let mut from = now - now % day + NIGHT_FROM * HOUR;
    if from < now {
        from += day;
    }
    if from > now {
        // A skip ends early at a watched wake or a storyteller's firing:
        // the night then starts where the day's stopped, never timed.
        match skip(world, from, &[]) {
            Ok(day) if day.reached == from => {}
            Ok(day) => {
                log::warn!(
                    "town: the day's skip stopped at {} ({:?})",
                    day.reached,
                    day.reason
                );
                return;
            }
            Err(err) => {
                log::warn!("town: the day's skip: {err}");
                return;
            }
        }
    }
    let started = Instant::now();
    let skipped = skip(world, from + NIGHT_HOURS * HOUR, &[]);
    let ms = started.elapsed().as_secs_f64() * 1_000.0;
    let reached = match skipped {
        Ok(skipped) => skipped.reached,
        Err(err) => {
            log::warn!("town: the night's skip: {err}");
            return;
        }
    };
    let (characters, rows) = (characters(world), rows(world));
    let scene = world.resource_mut::<TownScene>();
    let skips = scene.night.map_or(0, |night| night.skips) + 1;
    scene.night = Some(Night {
        skips,
        from,
        reached,
        characters,
        rows,
        ms,
    });
}

/// The World's command buffer flushed: an unload waits for an empty one.
fn flush_commands(world: &mut World) {
    if let Some(mut commands) = world.remove_resource::<CommandBuffer>() {
        world.flush_reusing(&mut commands);
        world.insert_resource(commands);
    }
}

/// The village's granary's meals, while it stands.
fn granary_meals(world: &World) -> Option<f32> {
    world
        .query::<(&RoomPart, &Stats)>()
        .find_map(|(_, stats)| stats.base(MEALS))
}

/// The village spawned and entered, its rows promoted and caught up from
/// its unload, timed: the members, the meals drawn and the hours away kept.
fn visit_village(world: &mut World) {
    let now = now_of(world);
    let part = (RoomPart,);
    let started = Instant::now();
    if let Err(err) = world.spawn_room(VILLAGE, ROOMS_AT, &part) {
        log::warn!("town: the village's room: {err}");
        return;
    }
    let entered = enter_area(world, VILLAGE, &part);
    let ms = started.elapsed().as_secs_f64() * 1_000.0;
    // A failed entry leaves the room standing, for V to unload, but its
    // rows unpromoted and its kept record unapplied: no catch-up to count.
    let entered = entered
        .map_err(|err| log::warn!("town: the village's area: {err}"))
        .is_ok();
    let promoted = world.query::<&Member>().count() as u64;
    let left = granary_meals(world).filter(|_| entered);
    let village = &mut world.resource_mut::<TownScene>().village;
    village.loaded = true;
    village.loads += 1;
    village.promoted = promoted;
    village.drawn = left.map_or(0.0, |left| village.meals - left);
    village.away = village
        .left
        .zip(now)
        .filter(|_| entered)
        .map(|(left, now)| now - left);
    village.ms = ms;
}

/// The village unloaded, its members back to rows, its granary's meals and
/// the time kept for the next visit.
fn leave_village(world: &mut World) {
    flush_commands(world);
    let meals = granary_meals(world);
    let now = now_of(world);
    if let Err(err) = world.unload_room(VILLAGE) {
        log::warn!("town: the village's unload: {err}");
        return;
    }
    let village = &mut world.resource_mut::<TownScene>().village;
    village.loaded = false;
    village.meals = meals.unwrap_or(village.meals);
    village.left = now;
}

/// [`SWAPS`], a step after the tiers': each town character that gained or
/// lost its body since the last tally, its tint turned, and the most each
/// way in a step; and the most near a step left.
fn swaps(world: &mut World) {
    let (mut gained, mut lost) = (0, 0);
    for (folk, body, sprite) in
        world.query_mut::<(&mut Townsfolk, Option<&RigidBody>, &mut Sprite)>()
    {
        let held = body.is_some();
        if held != folk.bodied {
            folk.bodied = held;
            sprite.color = if held { NEAR_TINT } else { FAR_TINT };
            if held {
                gained += 1;
            } else {
                lost += 1;
            }
        }
    }
    let near = near(world);
    let Some(scene) = world.get_resource_mut::<TownScene>() else {
        return;
    };
    let swaps = &mut scene.swaps;
    swaps.gained += gained;
    swaps.lost += lost;
    swaps.most_gained = swaps.most_gained.max(gained);
    swaps.most_lost = swaps.most_lost.max(lost);
    swaps.most_near = swaps.most_near.max(near);
}

/// The characters live: the holders of a sim state and a mind, the town's
/// and the village's.
#[must_use]
pub fn characters(world: &World) -> u64 {
    world.query::<(&SimState, &Mind)>().count() as u64
}

/// The town's characters.
#[must_use]
pub fn townsfolk(world: &World) -> u64 {
    world.query::<&Townsfolk>().count() as u64
}

/// The population table's rows.
#[must_use]
pub fn rows(world: &World) -> u64 {
    world
        .get_resource::<Population>()
        .map_or(0, |table| table.len() as u64)
}

/// The characters near: a tier's holders on bodies.
#[must_use]
pub fn near(world: &World) -> u64 {
    world.query::<(&Tier, &RigidBody)>().count() as u64
}

/// The [`TOWN`] probe.
fn probe(world: &World) -> Value {
    let Some(scene) = world.get_resource::<TownScene>().copied() else {
        return Value::Null;
    };
    let swaps = scene.swaps;
    let village = scene.village;
    json!({
        "characters": characters(world),
        "town": townsfolk(world),
        "rows": rows(world),
        "near": near(world),
        "view": [scene.view.x.round(), scene.view.y.round()],
        "jumps": scene.jumps,
        "swaps": {
            "gained": swaps.gained,
            "lost": swaps.lost,
            "most_gained": swaps.most_gained,
            "most_lost": swaps.most_lost,
            "most_near": swaps.most_near,
        },
        "night": scene.night.map(|night| json!({
            "skips": night.skips,
            "from": night.from,
            "reached": night.reached,
            "hours": (night.reached - night.from) as f64 / HOUR as f64,
            "characters": night.characters,
            "rows": night.rows,
            "ms": (night.ms * 10.0).round() / 10.0,
        })),
        "village": {
            "loaded": village.loaded,
            "loads": village.loads,
            "promoted": village.promoted,
            "drawn": village.drawn.round(),
            "away_hours": village.away.map(|away| away as f64 / HOUR as f64),
            "ms": (village.ms * 10.0).round() / 10.0,
        },
    })
}

/// [`PRESENT`]: the label's lines at the view's top-left, each a line below
/// the last; under the isometric view its anchor is the ground point drawn
/// there, through `to_ground`.
fn present(world: &mut World) {
    let Some(scene) = world.get_resource::<TownScene>().copied() else {
        return;
    };
    if !world.has_resource::<WorldLabels>() {
        return;
    }
    let orientation = Orientation::of(world);
    let Some(corner) = world
        .get_resource::<CameraState>()
        .zip(world.get_resource::<WindowSize>())
        .map(|(camera, size)| {
            let (min, _) = camera
                .unshaken()
                .visible_world_aabb(size.width as f32, size.height as f32);
            orientation.to_ground(min)
        })
    else {
        return;
    };
    let lines = label_lines(world, &scene);
    let pile = world.resource_mut::<WorldLabels>();
    for (row, text) in lines.into_iter().enumerate() {
        pile.push(
            WorldLabel::new(text, corner, FONT.to_owned(), LABEL_SIZE)
                .with_offset(Vec2::new(8.0, 6.0 + row as f32 * LABEL_SIZE * 1.4))
                .with_pivot(Vec2::ZERO)
                .with_color(LABEL_COLOR)
                .with_outline(TextOutline::new(LABEL_OUTLINE, 1.0)),
        );
    }
}

/// The label: the clock and the counts, the swaps, the last night's skip
/// and village load once there are, and the keys.
fn label_lines(world: &World, scene: &TownScene) -> Vec<String> {
    let time = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map_or_else(String::new, |clock| {
            let at = clock.calendar();
            let minutes = (at.hour * 60.0) as u32;
            format!("day {} {:02}:{:02}", at.day, minutes / 60, minutes % 60)
        });
    let swaps = scene.swaps;
    let mut lines = vec![
        format!(
            "{time}   {} characters   {} rows   {} near",
            characters(world),
            rows(world),
            near(world)
        ),
        format!(
            "+{} -{} swaps, at most +{} -{} a step",
            swaps.gained, swaps.lost, swaps.most_gained, swaps.most_lost
        ),
    ];
    let mut done = String::new();
    if let Some(night) = scene.night {
        let _ = write!(done, "{NIGHT_HOURS} h night: {:.0} ms", night.ms);
    }
    let village = scene.village;
    if village.loads > 0 {
        if !done.is_empty() {
            done.push_str("   ");
        }
        let _ = write!(
            done,
            "village {}: {} members, {:.0} meals eaten, {:.0} ms",
            if village.loaded { "loaded" } else { "left" },
            village.promoted,
            village.drawn,
            village.ms
        );
    }
    if !done.is_empty() {
        lines.push(done);
    }
    lines.push("arrows pan   J jump   N night   V village".to_owned());
    lines
}

/// `count` adverts made by `advert` from their IDs, `<stem>_<n>`.
fn adverts(count: usize, stem: &str, advert: impl Fn(String) -> Value) -> Value {
    Value::Array((0..count).map(|n| advert(format!("{stem}_{n}"))).collect())
}

/// The weight lines: food tripled while hungry, rest while tired, and an
/// indoor advert doubled while soaked.
fn weight() -> Value {
    json!({ "base": 1, "lines": [
        { "modifier": { "mul": 3 }, "with": { "all": [FOOD] }, "while": { "all": [HUNGRY] } },
        { "modifier": { "mul": 3 }, "with": { "all": [REST] }, "while": { "all": [TIRED] } },
        { "modifier": { "mul": 2 }, "with": { "all": [INDOOR] }, "while": { "all": [SOAKED] } }
    ] })
}

/// The prefabs, after manifest composition, which replaces the registry:
/// the character and its near parts, the town's four objects, the ground
/// and a floor, and the village's villager, granary, cots and mill, an
/// advert of 64 places a set of rows.
fn insert_prefabs(world: &mut World, size: TownSize) {
    let white =
        |z: i32, color: [u8; 4]| json!({ "asset_id": "seams_white", "z_order": z, "color": color });
    let object = |kind: usize, adverts: Value| {
        let (id, color, _) = KINDS[kind];
        json!({ "tag": id, "sprite": white(2, color), "scale": [0.375, 0.375],
                "components": { "smart_object": { "adverts": adverts } } })
    };
    let sets = size.sets();
    let mut larder = object(
        0,
        json!([
            { "id": "eat", "tags": [FOOD], "satisfies": { "food": 0.45 }, "behaviour": USE,
              "capacity": 4, "hours": 0.5, "using": EATING, "stock": { "stat": MEALS }, "spot": [0, 10] },
            { "id": "snack", "tags": [FOOD, "activity.leisure"], "satisfies": { "food": 0.15 },
              "behaviour": USE, "capacity": 2, "hours": 0.2, "using": EATING,
              "stock": { "stat": MEALS, "per": 0.25 }, "spot": [0, -10] }
        ]),
    );
    larder["components"]["stats"] = json!({ MEALS: 100_000 });
    let entries = [
        (
            CHARACTER,
            json!({ "tag": CHARACTER,
                "sprite": { "asset_id": "green_circle", "z_order": 3, "color": FAR_TINT },
                "scale": [0.125, 0.125],
                "components": {
                    "top_down_mover": { "speed": 64 },
                    "navigator": { "goals": [{ "point": [0, 0] }], "on": false, "mode": "flow" },
                    "tier": { "near": CHARACTER_NEAR },
                    "stats": { "food": 0.7, "food_rate": -FALL, "malnutrition": 0, "malnutrition_rate": 0,
                               "rest": 0.8, "rest_rate": -0.04, "wet": 0, "wet_rate": 0, "weight": weight() },
                    "tags": [CHARACTER_TAG],
                    "mind": { "mind": MIND, "schedule": TOWN_DAY },
                    "sim": {}
                } }),
        ),
        (
            CHARACTER_NEAR,
            json!({ "components": { "rigid_body": {
                "kind": "kinematic", "shape": { "kind": "circle", "radius": 5 },
                "layers": [1], "mask": []
            } } }),
        ),
        (LARDER, larder),
        (
            COT,
            object(
                1,
                json!([{ "id": "sleep", "tags": ["activity.sleep", REST], "satisfies": { "rest": 0.9 },
                         "behaviour": USE, "capacity": 2, "hours": 8, "using": SLEEPING, "spot": [0, 6] }]),
            ),
        ),
        (
            WORKSHOP,
            object(
                2,
                json!([
                    { "id": "work", "tags": ["activity.work"], "behaviour": USE, "capacity": 4,
                      "hours": 2, "using": WORKING, "spot": [0, 8] },
                    { "id": "tidy", "tags": ["activity.work"], "behaviour": USE, "capacity": 1,
                      "hours": 0.5, "using": WORKING, "spot": [8, 0] }
                ]),
            ),
        ),
        (
            SEAT,
            object(
                3,
                json!([{ "id": "sit", "tags": ["activity.leisure", REST], "satisfies": { "rest": 0.2 },
                         "behaviour": USE, "capacity": 2, "hours": 0.5, "using": SITTING, "spot": [0, 4] }]),
            ),
        ),
        (GROUND, json!({ "sprite": white(0, GROUND_TINT) })),
        (FLOOR, json!({ "sprite": white(1, FLOOR_TINT) })),
        (
            VILLAGER,
            json!({ "tag": VILLAGER, "components": {
                "stats": { "food": 0.7, "food_rate": -FALL, "malnutrition": 0, "malnutrition_rate": 0,
                           "rest": 0.8, "rest_rate": -0.04, "weight": weight() },
                "tags": [VILLAGER_TAG],
                "mind": { "mind": VILLAGE_MIND, "schedule": VILLAGE_DAY },
                "sim": {}
            } }),
        ),
        (
            GRANARY,
            json!({ "tag": GRANARY, "components": {
                "stats": { MEALS: size.meals() },
                "smart_object": { "adverts": adverts(sets, "eat", |id| json!({
                    "id": id, "tags": ["activity.eat", FOOD], "satisfies": { "food": 0.45 },
                    "behaviour": STAY, "capacity": PLACES, "hours": 0.5, "using": EATING,
                    "stock": { "stat": MEALS }, "spot": [0, 16]
                })) }
            } }),
        ),
        (
            COTS,
            json!({ "tag": COTS, "components": { "smart_object": { "adverts": adverts(sets, "sleep", |id| json!({
                "id": id, "tags": ["activity.sleep", REST], "behaviour": STAY, "capacity": PLACES,
                "hours": 8, "using": SLEEPING, "spot": [0, 12]
            })) } } }),
        ),
        (
            MILL,
            json!({ "tag": MILL, "components": { "smart_object": { "adverts": adverts(sets, "work", |id| json!({
                "id": id, "tags": ["activity.work"], "behaviour": STAY, "capacity": PLACES,
                "hours": 8, "spot": [0, 8]
            })) } } }),
        ),
    ];
    if !world.has_resource::<PrefabRegistry>() {
        world.insert_resource(PrefabRegistry::new());
    }
    let prefabs = world.resource_mut::<PrefabRegistry>();
    for (id, value) in entries {
        let prefab: PrefabData = serde_json::from_value(value)
            .unwrap_or_else(|e| panic!("the town's prefab `{id}`: {e}"));
        prefabs.insert(id.to_owned(), prefab);
    }
}

/// The rooms, beside the manifests' own: the village (its granary, cots
/// and mill, and the places its day names) and [`TOWN_PLACES`], the same
/// places alone for the town's day.
fn insert_rooms(world: &mut World) {
    let places = json!([
        { "id": "granary", "point": [4, 6] },
        { "id": "cots", "point": [20, 6] },
        { "id": "mill", "point": [36, 6] },
        { "id": "square", "point": [52, 8] }
    ]);
    let village = json!({ "version": 1, "cell": [16, 16], "size": [64, 16],
        "objects": [
            { "id": "the_granary", "prefab": GRANARY, "at": [4, 4] },
            { "id": "the_cots", "prefab": COTS, "at": [20, 4] },
            { "id": "the_mill", "prefab": MILL, "at": [36, 4] }
        ],
        "places": places });
    let town = json!({ "version": 1, "cell": [16, 16], "size": [64, 16], "objects": [],
        "places": places });
    if !world.has_resource::<RoomRegistry>() {
        world.insert_resource(RoomRegistry::new());
    }
    for (id, value) in [(VILLAGE, village), (TOWN_PLACES, town)] {
        let room = Room::from_json(&value.to_string())
            .unwrap_or_else(|e| panic!("the town's room `{id}`: {e}"));
        world
            .insert_room(id, room)
            .unwrap_or_else(|e| panic!("the town's room `{id}` compiles: {e}"));
    }
}

/// The weather: §12's six states of 6-hour periods.
fn weather() -> Value {
    let rain = |amount: f64| json!([{ "stat": RAIN, "modifier": { "add": amount } }]);
    json!({ "period": WEATHER_PERIOD_H, "start": "clear", "states": {
        "clear": { "next": { "clear": 3, "cloudy": 2, "fog": 1 } },
        "cloudy": { "next": { "clear": 2, "cloudy": 1, "drizzle": 2 } },
        "drizzle": { "lines": rain(0.3), "next": { "cloudy": 2, RAIN: 2, "clear": 1 } },
        RAIN: { "lines": rain(0.7), "wind": [2, 6], "next": { "drizzle": 2, "storm": 1, "cloudy": 1 } },
        "storm": { "lines": rain(1.0), "wind": [8, 16], "next": { RAIN: 2, "cloudy": 1 } },
        "fog": { "next": { "clear": 2, "cloudy": 1 } }
    } })
}

/// The data, in load-check order: the tags, the needs, the statuses, the
/// behaviours, the minds, the weather and the calendar, the two days and
/// the village's population.
fn data(size: TownSize) -> Vec<(&'static str, &'static str, Value)> {
    let status = |tag: &str, modifiers: Value| json!({ "intensity": { "max": 1, "rate": 0 }, "grant": [tag], "modifiers": modifiers });
    let season = |name: &str, mean: f64, daylight: [f64; 2]| json!({ "name": name, "days": 15, "mean": mean, "daylight": daylight, "weather": WEATHER });
    let search = size.search();
    // The calendar's seed is a JSON integer up to `i64::MAX`.
    let seed = size.seed & (i64::MAX as u64);
    vec![
        ("tags", TOWN, json!(TAGS)),
        (
            "stats",
            NEEDS,
            json!({
                "food": { "min": 0, "max": 1, "rate": "food_rate",
                          "urgency": [[0, 1], [0.3, 0.9], [0.6, 0.2], [1, 0]], "bands": [
                    { "below": 0.3, "gap": 0.05, "grant": [HUNGRY], "interrupt": "choose" },
                    { "below": 0.000_001, "gap": 0.01,
                      "lines": [{ "stat": "malnutrition_rate", "modifier": { "add": 0.02 } }] }
                ] },
                "food_rate": { "min": -5, "max": 5 },
                "malnutrition": { "min": 0, "max": 1, "rate": "malnutrition_rate" },
                "malnutrition_rate": { "min": -1, "max": 1 },
                "rest": { "min": 0, "max": 1, "rate": "rest_rate",
                          "urgency": [[0, 1], [0.3, 0.8], [0.7, 0.1], [1, 0]], "bands": [
                    { "below": 0.2, "gap": 0.05, "grant": [TIRED], "interrupt": "choose" }
                ] },
                "rest_rate": { "min": -5, "max": 5 },
                "wet": { "min": 0, "max": 1, "rate": "wet_rate", "bands": [
                    { "above": 0.6, "gap": 0.2, "grant": [SOAKED] }
                ] },
                "wet_rate": { "min": -100, "max": 100,
                              "from": { "space": RAIN, "curve": [[0, -40], [1, 90]] } },
                MEALS: { "min": 0, "max": 1_000_000 },
                "weight": { "min": 0, "max": 100 }
            }),
        ),
        (
            "effects",
            EATING,
            status(
                "status.eating",
                json!([{ "stat": "food_rate", "modifier": { "add": 0.9 } }]),
            ),
        ),
        (
            "effects",
            SLEEPING,
            status(
                "status.sleeping",
                json!([
                    { "stat": "rest_rate", "modifier": { "add": 0.15 } },
                    { "stat": "food_rate", "modifier": { "pct": -0.5 } }
                ]),
            ),
        ),
        (
            "effects",
            WORKING,
            status(
                "status.working",
                json!([{ "stat": "rest_rate", "modifier": { "add": -0.03 } }]),
            ),
        ),
        (
            "effects",
            SITTING,
            status(
                "status.sitting",
                json!([{ "stat": "rest_rate", "modifier": { "add": 0.1 } }]),
            ),
        ),
        (
            "behaviours",
            USE,
            json!({ "steps": [{ "go": "spot" }, { "use": {} }, { "wait": "hours" }] }),
        ),
        (
            "behaviours",
            STAY,
            json!({ "steps": [{ "use": {} }, { "wait": "hours" }] }),
        ),
        (
            "minds",
            MIND,
            json!({ "considerations": [
                { "input": "available" },
                { "input": "schedule" },
                { "input": "benefit", "curve": [[0, 0.2], [1, 1]] },
                { "input": "distance", "curve": [[0, 1], [search, 0.25]] }
            ], "search": search }),
        ),
        (
            "minds",
            VILLAGE_MIND,
            json!({ "considerations": [{ "input": "available" }, { "input": "schedule" }],
                    "search": 4_000 }),
        ),
        ("weather", WEATHER, weather()),
        (
            "calendar",
            CALENDAR,
            json!({ "ratio": 60, "seed": seed,
                "start": { "season": 0, "day": 1, "hour": START_HOUR },
                "seasons": [
                    season("thaw", 6.0, [7.0, 19.0]),
                    season("bloom", 15.0, [5.0, 21.0]),
                    season("harvest", 11.0, [6.0, 20.0]),
                    season("frost", -3.0, [8.0, 17.0])
                ] }),
        ),
        (
            "schedules",
            TOWN_DAY,
            json!({ "blocks": [
                { "from": 22, "to": 6, "at": "town_places.cots", "activity": "sleep", "factor": 0.2 },
                { "from": 6, "to": 8, "at": "town_places.granary", "activity": "any" },
                { "from": 8, "to": 12, "at": "town_places.mill", "activity": "work", "factor": 0.4 },
                { "from": 12, "to": 13.5, "at": "town_places.granary", "activity": "any" },
                { "from": 13.5, "to": 18, "at": "town_places.mill", "activity": "work", "factor": 0.4 },
                { "from": 18, "to": 22, "at": "town_places.square", "activity": "leisure", "factor": 0.5 }
            ] }),
        ),
        (
            "schedules",
            VILLAGE_DAY,
            json!({ "blocks": [
                { "from": 22, "to": 6, "at": "town_village.cots", "activity": "sleep", "factor": 0.5 },
                { "from": 6, "to": 7, "at": "town_village.mill", "activity": "work", "factor": 0.5 },
                { "from": 7, "to": 7.5, "at": "town_village.granary", "activity": "eat", "factor": 0 },
                { "from": 7.5, "to": 12, "at": "town_village.mill", "activity": "work", "factor": 0.5 },
                { "from": 12, "to": 12.5, "at": "town_village.granary", "activity": "eat", "factor": 0 },
                { "from": 12.5, "to": 19, "at": "town_village.mill", "activity": "work", "factor": 0.5 },
                { "from": 19, "to": 19.5, "at": "town_village.granary", "activity": "eat", "factor": 0 },
                { "from": 19.5, "to": 22, "at": "town_village.mill", "activity": "work", "factor": 0.5 }
            ] }),
        ),
        (
            "populations",
            VILLAGE,
            json!({ "area": VILLAGE, "groups": [{ "prefab": VILLAGER, "count": size.village,
                    "home": "town_village.cots", "schedule": VILLAGE_DAY }] }),
        ),
    ]
}

/// The data, written and staged.
///
/// # Errors
///
/// A file that does not write, or an entry that fails to stage or check.
pub fn load_data(world: &mut World, size: TownSize) -> anyhow::Result<()> {
    let folder = std::env::temp_dir().join(format!(
        "tungsten-town-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&folder)?;
    let staged = stage(world, &folder, size);
    let _ = std::fs::remove_dir_all(&folder);
    staged?.commit(world).map_err(|e| anyhow::anyhow!("{e}"))
}

fn stage(world: &World, folder: &Path, size: TownSize) -> anyhow::Result<StagedLoad> {
    let mut staged = StagedLoad::new();
    for (kind, id, value) in data(size) {
        let path = folder.join(format!("{kind}.{id}.json"));
        std::fs::write(&path, serde_json::to_string_pretty(&value)?)?;
        staged.add_data(world, kind, id, &path)?;
    }
    Ok(staged)
}

/// The spaces: a grid of the area's shape, a rect a cell at a seeded place
/// inside it, [`SPACE_SIDE`] of its sides, each drawn by a floor under the
/// orthogonal view; under the isometric view their rects, `[x, y, w, h]`,
/// for its ground to draw, and none otherwise.
fn spawn_spaces(world: &mut World, size: TownSize, rng: &mut Pcg32) -> Vec<[f32; 4]> {
    if size.spaces == 0 {
        return Vec::new();
    }
    let drawn = !Orientation::of(world).is_isometric();
    let mut rects = Vec::new();
    let area = size.area();
    let cols = ((size.spaces as f32 * area.x / area.y).sqrt().round() as usize).max(1);
    let rows = size.spaces.div_ceil(cols);
    let cell = Vec2::new(area.x / cols as f32, area.y / rows as f32);
    let side = cell * SPACE_SIDE;
    for i in 0..size.spaces {
        let corner = Vec2::new((i % cols) as f32 * cell.x, (i / cols) as f32 * cell.y)
            + Vec2::new(
                rng.next_range(0.0, cell.x - side.x),
                rng.next_range(0.0, cell.y - side.y),
            );
        let rect = [corner.x, corner.y, side.x, side.y];
        world.spawn_with((Space::new(SpaceShape::Rect(rect)), Tags::new([INDOOR])));
        if drawn {
            let floor = spawn(world, FLOOR, corner);
            scale_to(world, floor, side);
        } else {
            rects.push(rect);
        }
    }
    rects
}

/// `town_iso`'s ground (redo 8.13's §2.15): a room of [`ISO_CELL`] px cells
/// drawn isometric under `area`, [`ISO_GROUND_TILE`] on each cell of its
/// `ground` layer and [`ISO_SPACE_TILE`] on the cells each of `spaces`
/// reaches in its `floors` layer, compiled, registered and spawned at the
/// origin.
fn spawn_iso_ground(world: &mut World, area: Vec2, spaces: &[[f32; 4]]) {
    let side = ISO_CELL as f32;
    let cells = |at: f32| (at / side).ceil().max(1.0) as u32;
    let (cols, rows) = (cells(area.x), cells(area.y));
    let mut shapes = vec![json!({
        "id": "ground", "rect": [0, 0, cols, rows], "tile": ISO_GROUND_TILE, "layers": ["ground"],
    })];
    for (i, &[x, y, w, h]) in spaces.iter().enumerate() {
        let (left, top) = ((x / side) as u32, (y / side) as u32);
        let (right, bottom) = (cells(x + w).min(cols), cells(y + h).min(rows));
        shapes.push(json!({
            "id": format!("space_{i}"),
            "rect": [left, top, right.max(left + 1) - left, bottom.max(top + 1) - top],
            "tile": ISO_SPACE_TILE, "layers": ["floors"],
        }));
    }
    let room = json!({
        "version": 1, "cell": [ISO_CELL, ISO_CELL], "size": [cols, rows],
        "orientation": "isometric", "tileset": ISO_GROUND,
        "layers": [
            { "name": "ground", "tint": ISO_GROUND_TINT },
            { "name": "floors", "tint": ISO_SPACE_TINT },
        ],
        "shapes": shapes,
    });
    let room =
        Room::from_json(&room.to_string()).unwrap_or_else(|e| panic!("`town_iso`'s ground: {e}"));
    let tiles = [ISO_GROUND_TILE, ISO_SPACE_TILE].map(|sprite| json!({ "sprite": sprite }));
    let tileset = Tileset::from_json(&json!({ "version": 1, "tiles": tiles }).to_string())
        .unwrap_or_else(|e| panic!("`town_iso`'s tileset: {e}"));
    world
        .resource_mut::<RoomRegistry>()
        .insert_tileset(ISO_GROUND, tileset);
    world
        .insert_room(ISO_GROUND, room)
        .unwrap_or_else(|e| panic!("`town_iso`'s ground compiles: {e}"));
    world
        .spawn_room(ISO_GROUND, Vec2::ZERO, &(IsoGround,))
        .unwrap_or_else(|e| panic!("`town_iso`'s ground spawns: {e}"));
}

/// The objects at seeded points, the kinds in turn, saved in the town.
fn spawn_objects(world: &mut World, size: TownSize, rng: &mut Pcg32) {
    let area = size.area();
    for i in 0..size.objects {
        let (prefab, _, _) = KINDS[i % KINDS.len()];
        let at = Vec2::new(rng.next_range(0.0, area.x), rng.next_range(0.0, area.y));
        world
            .prepare_prefab(prefab, at)
            .unwrap_or_else(|e| panic!("the town's `{prefab}`: {e}"))
            .saved(world, Some(AREA))
            .spawn(world);
    }
}

/// The characters at seeded points, saved in the town, bodiless until the
/// tiers bring the near ones their bodies, their food and rest seeded.
fn spawn_characters(world: &mut World, size: TownSize, rng: &mut Pcg32) {
    let area = size.area();
    for _ in 0..size.characters {
        let at = Vec2::new(rng.next_range(0.0, area.x), rng.next_range(0.0, area.y));
        let entity = world
            .prepare_prefab(CHARACTER, at)
            .unwrap_or_else(|e| panic!("the town's `{CHARACTER}`: {e}"))
            .saved(world, Some(AREA))
            .with((Townsfolk::default(),))
            .spawn(world);
        let (food, rest) = (rng.next_range(0.35, 1.0), rng.next_range(0.3, 1.0));
        if let Some(stats) = world.get_mut::<Stats>(entity) {
            stats.set_base("food", food);
            stats.set_base("rest", rest);
        }
    }
}

/// `rows` row values written to `text` as the column `name`.
fn column(text: &mut String, name: &str, rows: usize, mut value: impl FnMut(&mut String, usize)) {
    let _ = write!(text, ",\"{name}\":[");
    for i in 0..rows {
        if i > 0 {
            text.push(',');
        }
        value(text, i);
    }
    text.push(']');
}

/// The table at `size`, built in its save's column form: `rows` rows of the
/// character prefab in [`AREAS`] areas, `area_<k>.0.<n>`, each with its
/// area's home and the town's day, every area generated so no load makes
/// its rows again.
fn table(size: TownSize) -> Population {
    let rows = size.rows;
    let area_of: Vec<usize> = (0..AREAS)
        .flat_map(|k| std::iter::repeat_n(k, rows / AREAS + usize::from(k < rows % AREAS)))
        .collect();
    let mut text = String::with_capacity(rows * 64 + 4_096);
    let _ = write!(text, "{{\"strings\":[\"{CHARACTER}\",\"{TOWN_DAY}\"");
    for k in 0..AREAS {
        let _ = write!(text, ",\"area_{k}\",\"area_{k}.home\"");
    }
    text.push(']');
    let mut n = 0;
    column(&mut text, "keys", rows, |text, i| {
        if i > 0 && area_of[i] != area_of[i - 1] {
            n = 0;
        }
        let _ = write!(text, "\"area_{}.0.{n}\"", area_of[i]);
        n += 1;
    });
    column(&mut text, "area", rows, |text, i| {
        let _ = write!(text, "{}", 2 + 2 * area_of[i]);
    });
    column(&mut text, "prefab", rows, |text, _| text.push('0'));
    column(&mut text, "home", rows, |text, i| {
        let _ = write!(text, "{}", 3 + 2 * area_of[i]);
    });
    column(&mut text, "schedule", rows, |text, _| text.push('1'));
    for name in ["activity", "until", "tags", "departed", "kept"] {
        column(&mut text, name, rows, |text, _| text.push_str("null"));
    }
    text.push_str(",\"generated\":[");
    for k in 0..AREAS {
        let _ = write!(text, "{}\"area_{k}\"", if k > 0 { "," } else { "" });
    }
    text.push_str("],\"left\":{}}");
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("the town's rows: {e}"))
}
