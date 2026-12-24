use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use glam::Vec2;

use crate::asset_loader;
use crate::asset_loader::{BootAssets, BootSprite, LoadPlan};
use crate::audio::AudioSystem;
use crate::capture::{Capture, parse_capture_config};
use crate::crash::{self, CrashContext};
use crate::debug_hud::{DebugHud, HudActiveState};
use crate::debug_views::{DEBUG_WINDOWS_FILE, LogConsole, UiInspector};
use crate::display::{
    DisplayDelta, PendingDisplay, frame_budget_for, read_monitor, runtime_display_mode,
    set_monitor, sync_display_state_and_telemetry, sync_window_resolution, take_pending_display,
};
use crate::extract::Extracts;
use crate::hot_reload::HotReloadWatcher;
use crate::input_bridge;
use crate::inspector::{InspectorState, UiRouteInstalled, default_inspect_registry};
use crate::logging;
use crate::physics_debug::{PhysicsDebugOverlay, physics_debug_emit_system};
use crate::plugins::DefaultPlugins;
use crate::plugins::UI_ROUTE;
use crate::post_aa::{PendingPostAa, PostAaState, sync_post_aa_state, take_pending_post_aa};
use crate::script::{ScriptLog, ScriptRunner};
use crate::settings::{ShippedConfig, WindowedTarget};
use crate::sprite_extract::ExtractScratch;
use crate::state::StateStack;
use crate::systems_overlay::{SystemStages, SystemTimingOverlay};
use crate::telemetry::{DisplayTelemetry, FrameTimings, RenderCounts};
use crate::user_dir::{self, Platform};
use log::LevelFilter;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tungsten_core::assets::{
    FontRegistry, LoadedManifest, ParticleConfigRegistry, ParticleMeshRegistry, ResolvedManifest,
    RoomGenerator, ShaderRegistry, SoundRegistry, TilemapRegistry,
};
use tungsten_core::physics::{PhysicsBuffers, PhysicsConfig, PhysicsWorkers, Position};
use tungsten_core::post::{PostPass, PostStack, PostTail};
use tungsten_core::save::SaveOptions;
use tungsten_core::ui::{
    CursorIcon, PaintList, UiDebug, UiReveals, UiRouter, UiThemeRegistry, UiTree, WindowPlacements,
};
use tungsten_core::workers::SystemWorkers;
use tungsten_core::{
    ActionMap, AssetRegistry, AudioCommand, AudioCommands, Binding, CameraController, CameraState,
    CommandBuffer, ComponentRegistry, Config, ConfigError, DebugCommand, DebugDraw, DebugShape,
    DisplayMode, DisplayState, Entity, InputState, InspectRegistry, Inspectable, Orientation,
    ParticleActive, ParticleBudget, Plugin, PluginSet, RawInput, RoutedInput, SaveSlots, Schedule,
    Settings, Stage, SystemDesc, Time, TimeConfig, Transform, Visibility, World, WorldLabels,
    WorldRngSeed, system,
};
use tungsten_render::renderer::RenderError;
use tungsten_render::sprite::TextureHandles;
use tungsten_render::{
    DebugLineInstance, GpuFrameTimings, MeshParticleBatch, QuadInstance, RenderOutcome, Renderer,
    SpriteBatch, TextSection, WorldLabelRun,
};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window, WindowId};

/// Fixed per-frame dt (seconds) used under `TUNGSTEN_SMOKE_FRAMES`. Pinned to
/// 60 Hz so smoke-mode captures and visual regressions are frame-deterministic
/// across runs regardless of build profile or host load.
const SMOKE_MODE_FIXED_DT_SECS: f32 = 1.0 / 60.0;
/// Names the report file `tungsten check` reads. Set, `App::run` checks the
/// game's files in place of opening a window (M70).
const CHECK_ENV: &str = "TUNGSTEN_CHECK";
/// A check's seeds for the room generators, `<first>+<count>` (redo 7.12).
const CHECK_SEEDS_ENV: &str = "TUNGSTEN_CHECK_SEEDS";
/// Names the script a run follows (redo 7.2); `TUNGSTEN_REPORT` names the
/// report it writes. Both are the command line's, not a promised interface.
const SCRIPT_ENV: &str = "TUNGSTEN_SCRIPT";
const REPORT_ENV: &str = "TUNGSTEN_REPORT";
/// Names the file `tungsten describe` reads. Set, `App::run` describes the
/// game's World in place of opening a window (redo 7.2).
const DESCRIBE_ENV: &str = "TUNGSTEN_DESCRIBE";
/// Names the report file `tungsten level generate` reads. Set, `App::run`
/// writes a generation's rooms there in place of opening a window (redo
/// 7.12).
const GENERATE_ENV: &str = "TUNGSTEN_GENERATE";
/// The generation that run asks for, `<generator>:<seed>:<prefix>`.
const GENERATE_RUN_ENV: &str = "TUNGSTEN_GENERATE_RUN";

/// Looks an environment variable up; a parameter, so tests need no
/// `set_var`.
type Env<'a> = &'a dyn Fn(&str) -> Option<std::ffi::OsString>;

/// Longest per-frame dt (seconds) a frame hands to the simulation (`D-088`).
/// A stall (debugger pause, window drag, a blocked acquire) would otherwise
/// reach `physics_step` whole: one 0.2 s step throws a settled awake pile
/// about, and a 2 s step drops bodies through the floor. One 0.1 s step
/// leaves such a pile at about 40 px/s.
const MAX_DT_SECS: f32 = 0.1;

pub use tungsten_core::schedule::SystemFn;

/// World-to-quad extract, as [`Extracts`]' quad channel holds it.
pub type ExtractQuadsFn = Box<dyn Fn(&World) -> Vec<QuadInstance>>;

/// World-to-sprite extract, as [`Extracts`]' sprite channel holds it.
pub type ExtractSpritesFn = Box<dyn Fn(&World) -> Vec<SpriteBatch>>;

/// World-to-text extract, as [`Extracts`]' text channel holds it.
pub type ExtractTextFn = Box<dyn Fn(&World) -> Vec<TextSection>>;

/// The window's size in physical pixels, a core type since M38 (`D-128`);
/// `tungsten::WindowSize` and this path still name it.
pub use tungsten_core::WindowSize;

/// Post-renderer startup hook.
pub type StartupFn = Box<dyn FnOnce(&mut World, &mut Renderer)>;

/// How a windowed run started (redo 7.9, T2), in milliseconds; the app
/// inserts it once loaded, and under `TUNGSTEN_PERF_LOG` logs it as one
/// `startup:` line once the first frame has presented too. The `startup`
/// script probe returns it.
///
/// The phases are durations: `window`, `renderer`, `boot` (the boot group),
/// `load` (the rest of the assets), within it `sprites` and `sounds` (their
/// decoding) and `pack` (packing and uploads), then `startup` (the hook) and
/// `audio` (its start). A phase not measured is `None`. The milestones count
/// from the start of the run's event loop: `first_frame`, when the first
/// frame presented, and `loaded`, when frame 1 may start.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
#[non_exhaustive]
pub struct StartupTimings {
    /// Creating the window.
    pub window: f64,
    /// Creating the renderer, the engine's font included.
    pub renderer: f64,
    /// Loading the boot group; 0 without one.
    pub boot: f64,
    /// Loading every other asset, the manifests' merge included.
    pub load: f64,
    /// Within `load`, decoding the sprites.
    pub sprites: Option<f64>,
    /// Within `load`, decoding the sounds.
    pub sounds: Option<f64>,
    /// Within `load`, packing the sprites and uploading their pages.
    pub pack: Option<f64>,
    /// The startup hook.
    pub startup: f64,
    /// Starting audio: every sound prepared at the device's rate.
    pub audio: f64,
    /// When the first frame presented; `None` before it.
    pub first_frame: Option<f64>,
    /// When frame 1 may start: the load, the hook and audio done.
    pub loaded: f64,
    /// Frames drawn while loading.
    pub boot_frames: u32,
    /// The longest stretch of loading between two of those frames.
    pub slice_max: f64,
}

/// The start's clock (redo 7.9): `run_window` starts it, `resumed` times
/// its phases, and the first presented frame stamps `first_frame`.
#[derive(Default)]
struct StartupClock {
    started: Option<Instant>,
    timings: StartupTimings,
    loaded: bool,
    logged: bool,
}

impl StartupClock {
    /// Milliseconds from the clock's start to now; 0 before it started.
    fn now_ms(&self) -> f64 {
        self.started
            .map_or(0.0, |started| started.elapsed().as_secs_f64() * 1000.0)
    }
}

/// Milliseconds since `since`.
fn ms_since(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

/// A boot frame's progress (redo 7.9), which a boot view draws: the load's
/// units done and in all, the boot group's assets, the window, and the
/// boot's time and hold.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub struct BootProgress<'a> {
    /// Units run so far.
    pub done: usize,
    /// Units in all; 0 for a game with no manifest.
    pub total: usize,
    /// The boot group's sprites, on pages of their own, and its font.
    pub assets: &'a BootAssets,
    /// The window's size in physical pixels.
    pub window: [u32; 2],
    /// The window's scale factor.
    pub scale: f32,
    /// Real seconds since the first boot frame (redo 7.11).
    pub secs: f32,
    /// The seconds the boot lasts at least, the boot group's `hold`; 0 in a
    /// script run, whose boot is not watched (`D-225`).
    pub hold: f32,
}

impl BootProgress<'_> {
    /// Units done over units, 0 to 1; 1 with none.
    #[must_use]
    pub fn fraction(&self) -> f32 {
        if self.total == 0 {
            1.0
        } else {
            self.done as f32 / self.total as f32
        }
    }
}

/// What one boot frame draws (redo 7.9), in window pixels from the top-left,
/// over the clear colour.
#[derive(Default)]
pub struct BootView {
    /// Sprite batches, the boot group's pages among their textures.
    pub sprites: Vec<SpriteBatch>,
    /// Text, in the boot group's font or the engine's.
    pub text: Vec<TextSection>,
}

/// A boot view [`App::set_boot_view`] sets.
pub type BootViewFn = Box<dyn Fn(&World, &BootProgress<'_>) -> BootView>;

/// How long a boot redraw runs units (redo 7.9); a unit that starts finishes.
const BOOT_SLICE: Duration = Duration::from_millis(12);
/// How often the boot view draws while units run.
const BOOT_VIEW_EVERY: Duration = Duration::from_millis(33);

/// Boot frames' pacing (redo 7.9): the first redraw draws the view before
/// any unit runs; each later one runs units until `BOOT_SLICE` has passed,
/// then draws the view when `BOOT_VIEW_EVERY` has passed since the last.
/// The boot ends once no unit is left and its hold has passed since the
/// first redraw (redo 7.11); until then the view keeps drawing.
#[derive(Debug, Default)]
pub(crate) struct BootPacer {
    /// When the view last drew; `None` before the first redraw.
    viewed: Option<Instant>,
    /// When the first redraw ran: the first boot frame.
    first: Option<Instant>,
    /// The least the boot lasts from its first frame.
    hold: Duration,
    /// From the first redraw to the last one's end.
    elapsed: Duration,
    slice_max: Duration,
}

/// What one boot redraw did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BootStep {
    /// Units it ran.
    pub(crate) ran: usize,
    /// Whether it draws the view.
    pub(crate) view: bool,
    /// Whether no unit is left and the hold has passed: the boot ends.
    pub(crate) done: bool,
    /// While the plan has ended and the hold runs, the time to the next
    /// view or the hold's end, which the redraw waits out rather than spin;
    /// zero otherwise.
    pub(crate) idle: Duration,
}

impl BootPacer {
    /// A pacer whose boot lasts at least `hold` from its first frame.
    pub(crate) fn holding(hold: Duration) -> Self {
        Self {
            hold,
            ..Self::default()
        }
    }

    /// One boot redraw by `clock`: `run` runs the next unit, `None` when
    /// none is left.
    pub(crate) fn redraw(
        &mut self,
        clock: &mut dyn FnMut() -> Instant,
        run: &mut dyn FnMut() -> Option<anyhow::Result<()>>,
    ) -> anyhow::Result<BootStep> {
        let start = clock();
        let Some(viewed) = self.viewed else {
            self.viewed = Some(start);
            self.first = Some(start);
            return Ok(BootStep {
                ran: 0,
                view: true,
                done: false,
                idle: Duration::ZERO,
            });
        };
        let mut ran = 0;
        let mut now = start;
        let loaded = loop {
            match run() {
                None => break true,
                Some(result) => result?,
            }
            ran += 1;
            now = clock();
            if now.duration_since(start) >= BOOT_SLICE {
                break false;
            }
        };
        self.slice_max = self.slice_max.max(now.duration_since(start));
        self.elapsed = self
            .first
            .map_or(Duration::ZERO, |first| now.duration_since(first));
        let done = loaded && self.elapsed >= self.hold;
        let view = !done && now.duration_since(viewed) >= BOOT_VIEW_EVERY;
        let viewed = if view { now } else { viewed };
        self.viewed = Some(viewed);
        let idle = match self.first {
            Some(first) if loaded && !done => (viewed + BOOT_VIEW_EVERY)
                .min(first + self.hold)
                .saturating_duration_since(now),
            _ => Duration::ZERO,
        };
        Ok(BootStep {
            ran,
            view,
            done,
            idle,
        })
    }

    /// The longest stretch of units one redraw ran.
    pub(crate) fn slice_max(&self) -> Duration {
        self.slice_max
    }

    /// Real seconds from the first boot frame to the last redraw's end.
    pub(crate) fn secs(&self) -> f32 {
        self.elapsed.as_secs_f32()
    }

    /// The hold, in seconds.
    pub(crate) fn hold(&self) -> f32 {
        self.hold.as_secs_f32()
    }
}

/// A windowed run's boot (redo 7.9): the merged manifest's plan, run in
/// slices between boot frames before frame 1.
#[derive(Default)]
struct Boot {
    /// `None` for a game with no manifest roots.
    plan: Option<LoadPlan>,
    assets: BootAssets,
    pacer: BootPacer,
    /// The manifests' merge, which the `load` phase counts.
    merge_ms: f64,
}

/// The default boot view (redo 7.9): with a boot group, its logo at the
/// window's centre at its size × the window's scale, the bar 16 units under
/// it stretched to the progress, and with a font, `NN %` under the bar.
fn default_boot_view(progress: &BootProgress<'_>) -> BootView {
    let [width, height] = progress.window.map(|side| side as f32);
    let scale = progress.scale;
    let centre = Vec2::new(width, height) * 0.5;
    let mut view = BootView::default();
    let mut draw = |sprite: &BootSprite, at: Vec2, size: Vec2| {
        let mut batch = SpriteBatch::new(sprite.texture, sprite.filter);
        batch.instances.push(tungsten_render::SpriteInstance::whole(
            at.into(),
            size.into(),
            0.0,
            [255; 4],
        ));
        view.sprites.push(batch);
    };
    let size_of =
        |sprite: &BootSprite| Vec2::new(sprite.size[0] as f32, sprite.size[1] as f32) * scale;
    let mut below = centre.y;
    if let Some(logo) = &progress.assets.logo {
        let size = size_of(logo);
        draw(logo, centre - size * 0.5, size);
        below = centre.y + size.y * 0.5;
    }
    if let Some(bar) = &progress.assets.bar {
        let size = size_of(bar);
        let at = Vec2::new(centre.x - size.x * 0.5, below + 16.0 * scale);
        draw(bar, at, Vec2::new(size.x * progress.fraction(), size.y));
        below = at.y + size.y;
    }
    if let Some(font) = &progress.assets.font {
        let font_size = 16.0 * scale;
        let mut layout = tungsten_core::text::TextLayout::default();
        layout.align = tungsten_core::text::TextAlign::Center;
        view.text.push(TextSection {
            content: format!("{:.0} %", progress.fraction() * 100.0),
            font_id: font.clone(),
            font_size,
            line_height: 0.0,
            color: [255; 4],
            position: [0.0, below + 8.0 * scale],
            bounds: Some([width, font_size * 2.0]),
            layout,
        });
    }
    view
}

/// The system cursor the app last applied to the window: the icon the UI
/// router asks for (`D-149`), and whether it is hidden under the UI's
/// pointer sprite (redo 7.17).
#[derive(Debug, Clone, Copy, Default)]
struct WindowCursor {
    icon: CursorIcon,
    hidden: bool,
}

/// The debug HUD's corner `tungsten.json`'s `ui.hud_corner` names (redo
/// 7.17).
fn hud_corner(corner: tungsten_core::config::UiCorner) -> crate::debug_hud::HudCorner {
    use crate::debug_hud::HudCorner;
    use tungsten_core::config::UiCorner;
    match corner {
        UiCorner::TopRight => HudCorner::TopRight,
        UiCorner::BottomLeft => HudCorner::BottomLeft,
        UiCorner::BottomRight => HudCorner::BottomRight,
        _ => HudCorner::TopLeft,
    }
}

/// Winit loop, ECS, and renderer owner.
#[allow(clippy::struct_excessive_bools)] // Independent switches: startup ran, Escape exits, two telemetry variables.
pub struct App {
    config: Config,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    world: World,
    /// Every system, by stage; `run_frame` drives it (`D-018`'s frame order).
    schedule: Schedule,
    /// Whether the `Startup` stage has run.
    startup_done: bool,
    startup: Option<StartupFn>,
    last_frame: Option<Instant>,
    exit_on_escape: bool,
    audio: Option<AudioSystem>,
    /// The `SoundRegistry` revision the mixer's sounds were prepared from;
    /// a reload that moves it restarts the audio (redo 7.9).
    audio_revision: u64,
    hot_reload: Option<HotReloadWatcher>,
    /// Directories given to `enable_hot_reload`; `run` starts the watcher.
    hot_reload_dirs: Option<Vec<PathBuf>>,
    /// The gamepad backend `run` starts (`D-220`); never in the harness.
    #[cfg(feature = "gamepad")]
    gamepads: Option<input_bridge::GamepadBackend>,
    manifest_path: Option<PathBuf>,
    // D-052: ordered manifest roots merged before user startup.
    manifest_roots: Vec<PathBuf>,
    input_map_path: PathBuf,
    smoke_frames_remaining: Option<u32>,
    system_name_counter: usize,
    /// `TUNGSTEN_GPU_TIMING`: GPU timestamps on every frame; the HUD turns
    /// them on while it shows (debug-pass).
    gpu_timing_enabled: bool,
    frame_budget: Option<Duration>,
    // Capped frames: when `about_to_wait` requests the next redraw.
    redraw_deadline: Option<Instant>,
    // Start of the previous redraw; the `interval` telemetry measures from it.
    prev_frame_start: Option<Instant>,
    /// The one-frame PNG capture `TUNGSTEN_CAPTURE_FRAME` asks for (`D-142`).
    capture: Option<Capture>,
    /// With no audio device, the audio stage appends a frame's commands here
    /// when set, instead of dropping them: the commands that frame would have
    /// played. Only a headless caller sets it.
    pub(crate) audio_capture: Option<Vec<AudioCommand>>,
    /// Frames that reached render, presented or skipped; the capture's frame
    /// numbers count them (`D-142`).
    frames_rendered: u64,
    /// The setup or render failure that ended the run; [`App::run`] returns it.
    fatal_error: Option<anyhow::Error>,
    // M31: the user's post stack plus the transition pass, rebuilt on each
    // frame a screen transition draws; kept to reuse its allocation.
    transition_post_stack: PostStack,
    /// The UI paint list (M46), retained across frames and repainted when
    /// the tree is paint-dirty or `painted_at` no longer matches.
    ui_paint: PaintList,
    /// What the retained list was painted with; `None` before the first.
    painted_at: Option<PaintedAt>,
    /// The `UiReveals` revision the retained list's reveals were written
    /// at (redo 8.1); `None` before the first or without the resource.
    revealed_at: Option<u64>,
    /// An exclusive fullscreen request's downgrade to borderless, logged
    /// once a run (M59), not at every apply.
    exclusive_warning: std::sync::Once,
    /// The system cursor last set on the window (`D-149`).
    cursor: WindowCursor,
    /// The frame's raw events when `PreUpdate`, and so the UI's routing,
    /// ended; the exit check reads later ones raw.
    routed_events: usize,
    /// The script this run follows (redo 7.2); `None` outside a script.
    pub(crate) script: Option<ScriptRunner>,
    /// Where a script run writes its report.
    script_report: Option<PathBuf>,
    /// How the run started (redo 7.9).
    startup_clock: StartupClock,
    /// The boot under way (redo 7.9): `resumed` starts it and frame 1
    /// waits for it to end.
    boot: Option<Boot>,
    /// The view boot frames draw, [`App::set_boot_view`]'s.
    boot_view: Option<BootViewFn>,
    /// `tungsten.json`'s `ui.theme` until its asset has loaded and the
    /// tree took it (redo 7.17).
    pending_theme: Option<String>,
    /// The frame's per-system timings, written over the entries the frame
    /// before last left and swapped with `FrameTimings::system_timings` at
    /// telemetry, so a warm frame's timings allocate nothing (debug-pass).
    system_timings: Vec<(String, f32)>,
    /// Whether `TUNGSTEN_PERF_LOG` was set when the app was built.
    perf_log: bool,
}

impl App {
    /// Builds the app with [`DefaultPlugins`]. First it installs the engine
    /// logger, unless the game set one, with a log file in the game's user
    /// folder (`D-119`), then logs [`Config::take_load_warnings`]. An error
    /// it returns is logged first, so it reaches the log file too.
    ///
    /// The player's [`Settings`] and bindings load from the user folder's
    /// `settings` folder (`D-159`): the settings between `tungsten.json` and
    /// the environment, the bindings over the shipped `input.json`. A file
    /// there that is corrupt falls back to the defaults, kept beside them as
    /// `.bad`, and never stops the game. [`SaveSlots`] keep the game's saves
    /// in its `saves` folder (`D-160`). Without a folder nothing persists.
    ///
    /// # Errors
    ///
    /// An invalid `game.id`, `time` section, `audio` volume (`D-184`) or
    /// `logging.level`, a shipped `input.json` that cannot be read or
    /// parsed, or an `assets.manifest` that is not a file.
    ///
    /// The config's `assets.manifest` becomes the app's one manifest root,
    /// watched with its folder when `assets.hot_reload` is on (unset, in
    /// debug builds); [`App::set_manifest_roots`] and
    /// [`App::enable_hot_reload`] replace them.
    pub fn new(config: Config) -> anyhow::Result<Self> {
        Self::with_plugins(config, DefaultPlugins::set())
    }

    /// Builds the app with `plugins` in place of [`DefaultPlugins`]: the
    /// default set without the plugin a game replaces, or an empty set for
    /// a program that wires every engine system itself, as the benchmarks
    /// do. The engine's resources are inserted whichever plugins run.
    ///
    /// # Errors
    ///
    /// As [`App::new`].
    pub fn with_plugins(config: Config, plugins: PluginSet) -> anyhow::Result<Self> {
        let env = |name: &str| std::env::var_os(name);
        Self::build(config, plugins, &env).inspect_err(|err| {
            // A script run that never starts still reports why.
            if let (Some(script), Some(report)) =
                (env_path(&env, SCRIPT_ENV), env_path(&env, REPORT_ENV))
            {
                crate::script::report_setup_failure(&script, &report, err);
            }
        })
    }

    /// [`App::with_plugins`] with the environment read through `env`.
    pub(crate) fn build(
        mut config: Config,
        plugins: PluginSet,
        env: Env<'_>,
    ) -> anyhow::Result<Self> {
        let smoke_frames = smoke_frames(env);
        // A describe or generate run is a check run until `App::run` (redo
        // 7.2, 7.12).
        let checking = [CHECK_ENV, DESCRIBE_ENV, GENERATE_ENV]
            .iter()
            .any(|name| env_path(env, name).is_some());
        // A script run reads its user folder from `TUNGSTEN_USER_DIR` alone.
        let script_path = env_path(env, SCRIPT_ENV).filter(|_| !checking);
        let invalid = config
            .game
            .validate()
            .err()
            .or_else(|| config.time.validate().err())
            .or_else(|| config.audio.validate().err())
            .or_else(|| config.physics.validate().err())
            .or_else(|| config.ui.validate().err())
            .or_else(|| invalid_logging_level(&config.logging.level));
        let user_dirs = match (&invalid, &script_path) {
            (Some(_), _) => None,
            (None, Some(_)) => user_dir::resolve_scripted(&config.game, env),
            (None, None) => user_dir::resolve(
                &config.game,
                smoke_frames.is_some() || checking,
                Platform::current(),
                env,
            ),
        };
        let level = config.logging.level.parse().unwrap_or(LevelFilter::Info);
        // A check run's output is its errors: the loaders' info lines stay out.
        let level = if checking {
            level.min(LevelFilter::Warn)
        } else {
            level
        };
        let (log_file, console_feed) =
            logging::install(level, user_dirs.as_ref().map(|dirs| dirs.logs.as_path()));
        if let Some(err) = invalid {
            log::error!("{err}");
            return Err(err.into());
        }
        let script = match &script_path {
            Some(path) => {
                Some(crate::script::load_script(path).inspect_err(|err| log::error!("{err:#}"))?)
            }
            None => None,
        };
        for warning in config.take_load_warnings() {
            log::warn!(target: "tungsten_core::config", "{warning}");
        }
        if user_dirs.is_none()
            && smoke_frames.is_none()
            && !checking
            && script.is_none()
            && let Some(id) = &config.game.id
        {
            log::warn!("Game '{id}' has no user folder, so no log or crash file is written");
        }
        if let Some(dirs) = &user_dirs {
            crash::install(CrashContext::new(&config.game, dirs.logs.clone(), log_file));
        }

        let mut settings = match &user_dirs {
            Some(dirs) => Settings::load(dirs.settings.join(Settings::FILE)),
            None => Settings::default(),
        };
        for warning in settings.take_load_warnings() {
            log::warn!(target: "tungsten_core::settings", "{warning}");
        }
        // M57: the debug views' window places, beside the settings.
        let mut placements = match &user_dirs {
            Some(dirs) => WindowPlacements::load(dirs.settings.join(DEBUG_WINDOWS_FILE)),
            None => WindowPlacements::default(),
        };
        for warning in placements.take_load_warnings() {
            log::warn!(target: "tungsten::debug_views", "{warning}");
        }
        // The baseline `apply_settings` starts from at runtime too, so a
        // runtime apply and a restart agree.
        let shipped = ShippedConfig(config.clone());
        if let Err(err) = config.apply_settings(&settings) {
            log::error!("{err}");
            return Err(err.into());
        }

        let mut resolved_display = resolve_startup_display(&config);
        // A script's resolution is the window's and the captures' size.
        if let Some([width, height]) = script.as_ref().and_then(|script| script.resolution) {
            resolved_display.resolution = tungsten_core::Resolution { width, height };
            resolved_display.display_mode = DisplayMode::Windowed;
        }
        let input_map_path = PathBuf::from("input.json");
        let user_bindings = user_dirs
            .as_ref()
            .map(|dirs| dirs.settings.join("input.json"));
        let action_map = load_action_map_at_startup(&input_map_path, user_bindings.as_deref())
            .inspect_err(|err| log::error!("{err:#}"))?;
        let mut scale_factor = tungsten_core::ScaleFactor::default();
        // The player's UI scale, else `tungsten.json`'s `ui` (redo 7.17),
        // with its reference height and floor, or its page.
        if let Some(ui_scale) = settings.ui_scale().or(config.ui.scale) {
            scale_factor.set_ui_scale(ui_scale);
        }
        if let Some(height) = config.ui.reference_height {
            scale_factor.set_reference_height(Some(height));
        }
        if let Some([width, height]) = config.ui.min_viewport {
            scale_factor.set_min_viewport(Some(Vec2::new(width, height)));
        }
        if let Some([width, height]) = config.ui.page {
            scale_factor.set_page(Some(Vec2::new(width, height)));
        }
        scale_factor.set_window_size(
            resolved_display.resolution.width,
            resolved_display.resolution.height,
        );
        // Each volume the player set, else one the game ships below 1
        // (`D-184`); 1 is the mixer's own.
        let below_one = |volume: f32| (volume < 1.0).then_some(volume);
        let mut audio_commands = AudioCommands::new();
        if let Some(volume) = settings
            .master_volume()
            .or_else(|| below_one(config.audio.master_volume))
        {
            audio_commands.set_master_volume(volume);
        }
        for &bus in tungsten_core::AudioBus::ALL {
            if let Some(volume) = settings
                .bus_volume(bus)
                .or_else(|| below_one(config.audio.bus_volume(bus)))
            {
                audio_commands.set_bus_volume(bus, volume);
            }
        }
        let mut ui_tree = UiTree::new();
        ui_tree.set_text_scale(scale_factor.words_scale(settings.text_scale().unwrap_or(1.0)));
        ui_tree.set_snap(config.ui.page.is_some());
        // The player's stick response from the start (P7-12).
        let mut input = InputState::new();
        input.set_stick_response(settings.stick_response());
        let mut world = World::new();
        world.insert_resource(time_from_config(&config.time));
        world.insert_resource(input);
        world.insert_resource(action_map);
        world.insert_resource(WindowSize {
            width: resolved_display.resolution.width,
            height: resolved_display.resolution.height,
        });
        // The window's factor replaces the OS scale at `resumed` (D-144);
        // the player's UI scale stays.
        world.insert_resource(scale_factor);
        world.insert_resource(settings);
        world.insert_resource(shipped);
        // D-169: the windowed size startup resolved, which an unrelated
        // apply does not send again.
        world.insert_resource(WindowedTarget(resolved_display.resolution));
        world.insert_resource(SaveSlots::new(
            user_dirs.as_ref().map(|dirs| dirs.saves.clone()),
        ));
        world.insert_resource(AssetRegistry::new());
        world.insert_resource(SoundRegistry::new());
        world.insert_resource(audio_commands);
        world.insert_resource(TilemapRegistry::new());
        world.insert_resource(tungsten_core::PrefabRegistry::new());
        world.insert_resource(tungsten_core::DataRegistry::new());
        world.insert_resource(ParticleConfigRegistry::new());
        world.insert_resource(ParticleMeshRegistry::new());
        world.insert_resource(ShaderRegistry::new());
        // `tungsten.json`'s particle budget and physics (redo 7.12), which a
        // game's plugin may set again after.
        world.insert_resource(ParticleBudget {
            global_cap: config.particles.budget,
        });
        world.insert_resource(ParticleActive::default());
        world.insert_resource(WorldRngSeed::default());
        // `render.pixel_snap`, which the camera carries from here on.
        world.insert_resource(CameraState {
            pixel_snap: config.render.pixel_snap,
            ..CameraState::new()
        });
        world.insert_resource(CameraController::default());
        world.insert_resource(PhysicsConfig {
            gravity: config.physics.gravity.into(),
            broadphase_cell_size: config.physics.broadphase_cell,
            ..PhysicsConfig::default()
        });
        world.insert_resource(FrameTimings::new());
        world.insert_resource(GpuFrameTimings::default());
        world.insert_resource(resolved_display);
        world.insert_resource(PendingDisplay::default());
        world.insert_resource(DisplayTelemetry::from_state(&resolved_display, None));
        world.insert_resource(CommandBuffer::new());
        let mut debug_hud = DebugHud::new();
        if let Some(corner) = config.ui.hud_corner {
            debug_hud.corner = hud_corner(corner);
        }
        world.insert_resource(debug_hud);
        world.insert_resource(StateStack::new());
        world.insert_resource(HudActiveState::default());
        world.insert_resource(RenderCounts::default());
        world.insert_resource(ExtractScratch::default());
        world.insert_resource(Extracts::default());
        world.insert_resource(DebugDraw::new());
        world.insert_resource(WorldLabels::default());
        // M46: the UI tree, its debug flags and the loaded theme assets; the
        // player's text scale on the tree from the start (M56).
        world.insert_resource(ui_tree);
        world.insert_resource(UiDebug::default());
        world.insert_resource(UiRouter::default());
        world.insert_resource(RoutedInput::default());
        world.insert_resource(UiThemeRegistry::new());
        if let Some(cursor) = &config.ui.cursor {
            let sprite = world
                .resource_mut::<AssetRegistry>()
                .intern_sprite(&cursor.sprite);
            let arrow = tungsten_core::ui::PointerSprite::new(
                sprite,
                cursor.size.into(),
                cursor.hotspot.into(),
            );
            world
                .resource_mut::<UiTree>()
                .set_pointer_sprite(Some(arrow));
        }
        world.insert_resource(PhysicsDebugOverlay::default());
        // Redo 8.12: the view overlay, off; a script or a game turns it on.
        world.insert_resource(crate::view_overlay::ViewOverlay::default());
        world.insert_resource(SystemTimingOverlay::default());
        world.insert_resource(InspectorState::new());
        // Redo 7.2: the script hooks with the engine's probes, and the
        // logger's tally a script's report counts.
        world.insert_resource(crate::script::engine_hooks());
        world.insert_resource(ScriptLog::new(
            console_feed.as_ref().map(|feed| Arc::clone(&feed.tally)),
        ));
        // M57: the log console on the logger's feed, and the UI inspector.
        world.insert_resource(LogConsole::with_feed(console_feed));
        world.insert_resource(UiInspector::default());
        // Redo 7.12: the level editor, where the files it writes are
        // watched.
        world.insert_resource(crate::level_editor::LevelEditor::new(
            config.assets.hot_reload_or(cfg!(debug_assertions)),
        ));
        world.insert_resource(placements);
        world.insert_resource(default_inspect_registry());
        // M48: the components scene entries name, with those the default
        // extracts draw; plugins register theirs as they build.
        world.insert_resource(ComponentRegistry::new());
        asset_loader::register_extract_components(&mut world);
        // Redo 7.9: the saved components every game draws with.
        world.register_saved_with(
            "transform",
            SaveOptions::<Transform>::form::<SavedTransform>().capture_as(body_transform),
        );
        world.register_saved_with(
            "visibility",
            SaveOptions::<Visibility>::form::<SavedVisibility>(),
        );
        // M26: empty post stack by default — byte-identical to M25 baseline.
        world.insert_resource(tungsten_core::post::PostStack::new());
        world.insert_resource(PostTail::default());
        // M27: track post-AA state from startup config; pending request seam.
        world.insert_resource(PostAaState {
            mode: config.render.post_aa,
        });
        world.insert_resource(PendingPostAa::default());

        let pending_theme = config.ui.theme.clone();
        let mut app = Self {
            config,
            window: None,
            renderer: None,
            world,
            schedule: Schedule::new(),
            startup_done: false,
            startup: None,
            last_frame: None,
            exit_on_escape: true,
            audio: None,
            audio_revision: 0,
            hot_reload: None,
            hot_reload_dirs: None,
            #[cfg(feature = "gamepad")]
            gamepads: None,
            manifest_path: None,
            manifest_roots: Vec::new(),
            input_map_path,
            smoke_frames_remaining: smoke_frames,
            system_name_counter: 0,
            gpu_timing_enabled: std::env::var("TUNGSTEN_GPU_TIMING").is_ok(),
            frame_budget: frame_budget_for(resolved_display.frame_rate_cap),
            redraw_deadline: None,
            prev_frame_start: None,
            // Under a script its own steps capture; the variables are ignored.
            capture: if script.is_some() {
                Some(Capture::empty())
            } else {
                parse_capture_config().map(Capture::new)
            },
            audio_capture: None,
            frames_rendered: 0,
            fatal_error: None,
            transition_post_stack: PostStack::new(),
            ui_paint: PaintList::default(),
            painted_at: None,
            revealed_at: None,
            exclusive_warning: std::sync::Once::new(),
            cursor: WindowCursor::default(),
            routed_events: 0,
            script: script.zip(script_path).map(|(script, path)| {
                ScriptRunner::new(script, &path.display().to_string(), false)
            }),
            script_report: env_path(env, REPORT_ENV),
            startup_clock: StartupClock::default(),
            boot: None,
            boot_view: None,
            pending_theme,
            system_timings: Vec::new(),
            perf_log: std::env::var("TUNGSTEN_PERF_LOG").is_ok(),
        };
        app.take_config_manifest()
            .inspect_err(|err| log::error!("{err}"))?;

        // Engine plugins register first, so their `PreUpdate` systems precede
        // a game's and a game's `PostUpdate` systems follow theirs.
        app.add_plugins(plugins);
        if crash::test_panic_requested(std::env::var_os(crash::TEST_PANIC_ENV).as_deref()) {
            app.schedule.add(
                Stage::PreUpdate,
                system("__test_panic", crash::test_panic_system),
            );
        }

        Ok(app)
    }

    /// Register inspectable component rows under `label`.
    pub fn register_inspectable<T: 'static + Inspectable>(&mut self, label: &'static str) {
        if let Some(registry) = self.world.get_resource_mut::<InspectRegistry>() {
            registry.register::<T>(label);
        }
    }

    /// [`World::register_component`] on the app's world: `components.<name>`
    /// in a scene entry spawns a `T`.
    ///
    /// # Panics
    ///
    /// When `name` is not `[a-z][a-z0-9_]*`, already names another type, or
    /// `T` already has another name ([`ComponentRegistry::register`]).
    #[track_caller]
    pub fn register_component<T: DeserializeOwned + 'static>(&mut self, name: &str) {
        self.world.register_component::<T>(name);
    }

    /// [`World::register_saved`] on the app's world: a save of the world
    /// holds each saved entity's `T` under `name`.
    ///
    /// # Panics
    ///
    /// When `name` is not `[a-z][a-z0-9_]*`, already names another type, or
    /// `T` already has another name
    /// ([`SaveRegistry::register`](tungsten_core::save::SaveRegistry::register)).
    #[track_caller]
    pub fn register_saved<T: Serialize + DeserializeOwned + 'static>(&mut self, name: &str) {
        self.world.register_saved::<T>(name);
    }

    /// [`World::register_saved_resource`] on the app's world: a save of the
    /// world holds resource `T` whole under `name`.
    ///
    /// # Panics
    ///
    /// As [`register_saved`](Self::register_saved).
    #[track_caller]
    pub fn register_saved_resource<T: Serialize + DeserializeOwned + 'static>(
        &mut self,
        name: &str,
    ) {
        self.world.register_saved_resource::<T>(name);
    }

    /// [`World::register_generator`] on the app's world: rooms generated
    /// from a seed by `generator`, run by `World::generate_rooms`, a script's
    /// `generate` step and `tungsten check`'s sweep over seeds.
    ///
    /// # Panics
    ///
    /// When `id` is not `[a-z][a-z0-9_]*` or is already a generator's.
    #[track_caller]
    pub fn register_generator(&mut self, id: &str, generator: impl RoomGenerator) {
        self.world.register_generator(id, generator);
    }

    /// Builds `plugin` into the schedule and the world now.
    pub fn add_plugin(&mut self, plugin: impl Plugin) {
        self.add_plugins(PluginSet::new().with(plugin));
    }

    /// Builds every plugin of `plugins`, in order.
    pub fn add_plugins(&mut self, plugins: PluginSet) {
        plugins.build(&mut self.schedule, &mut self.world);
    }

    /// The schedule, for a snapshot of its resolved order.
    #[must_use]
    pub fn schedule(&self) -> &Schedule {
        &self.schedule
    }

    /// Adds `desc` to `stage`: `app.add_system_to(Stage::PostUpdate,
    /// system("hierarchy", propagate).before(tungsten::plugins::CAMERA_UPDATE))`.
    pub fn add_system_to(&mut self, stage: Stage, desc: SystemDesc) {
        self.schedule.add(stage, desc);
    }

    /// Resolves the schedule, as `run` and the harness do before the first
    /// frame; an unknown name, a duplicate or a cycle is the error.
    ///
    /// # Errors
    ///
    /// [`tungsten_core::ScheduleError`], as an `anyhow` error.
    pub fn resolve_schedule(&mut self) -> anyhow::Result<()> {
        self.schedule
            .resolve()
            .map_err(|err| anyhow::anyhow!("Schedule: {err}"))?;
        // M57: the inspector's pick reads the routed input when routing runs.
        let routed = self
            .schedule
            .names(Stage::PreUpdate)
            .any(|name| name == UI_ROUTE);
        self.world.insert_resource(UiRouteInstalled(routed));
        // M58: the systems overlay groups its rows by stage.
        let stages = Stage::ALL
            .into_iter()
            .flat_map(|stage| {
                self.schedule
                    .names(stage)
                    .map(move |name| (name.to_string(), stage))
            })
            .collect();
        self.world.insert_resource(SystemStages(stages));
        Ok(())
    }

    /// Enable or disable engine exit action handling: the `engine_exit`
    /// action, which ends its frame after `Update` with no last frame. A
    /// game's own quit calls [`request_exit`] instead (`D-180`).
    pub fn set_exit_on_escape(&mut self, exit: bool) {
        self.exit_on_escape = exit;
    }

    /// Mutable world access for setup.
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// World access for the headless harness.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) fn world(&self) -> &World {
        &self.world
    }

    /// Mutable renderer access after window creation.
    pub fn renderer_mut(&mut self) -> Option<&mut Renderer> {
        self.renderer.as_mut()
    }

    /// Register an unnamed `Update` system, named `system_N`.
    pub fn add_system(&mut self, run: impl FnMut(&mut World) + 'static) {
        let name = format!("system_{}", self.system_name_counter);
        self.system_name_counter += 1;
        self.schedule.add(Stage::Update, system(name, run));
    }

    /// Register a named `Update` system; the name is its profiling row.
    pub fn add_system_named(
        &mut self,
        name: impl Into<String>,
        run: impl FnMut(&mut World) + 'static,
    ) {
        self.schedule.add(Stage::Update, system(name, run));
    }

    /// Register `EventQueue<T>`; flushes once per frame after command flush.
    pub fn register_event<T: 'static>(&mut self) {
        self.world.register_event::<T>();
    }

    /// Replaces the quad channel's base, by default nothing, with `f`; the
    /// quads plugins add still follow. [`Extracts::replace_quads`] on the
    /// app's world.
    ///
    /// # Panics
    ///
    /// When the [`Extracts`] resource has been removed.
    pub fn set_extract_quads(&mut self, f: impl Fn(&World) -> Vec<QuadInstance> + 'static) {
        self.world.resource_mut::<Extracts>().replace_quads(f);
    }

    /// Replaces the sprite channel's base, by default the tilemaps then the
    /// `Sprite` entities, with `f`; the batches plugins add still follow.
    /// [`Extracts::replace_sprites`] on the app's world.
    ///
    /// # Panics
    ///
    /// When the [`Extracts`] resource has been removed.
    pub fn set_extract_sprites(&mut self, f: impl Fn(&World) -> Vec<SpriteBatch> + 'static) {
        self.world.resource_mut::<Extracts>().replace_sprites(f);
    }

    /// Replaces the text channel's base, by default nothing, with `f`; the
    /// sections plugins add still follow. [`Extracts::replace_text`] on the
    /// app's world.
    ///
    /// # Panics
    ///
    /// When the [`Extracts`] resource has been removed.
    pub fn set_extract_text(&mut self, f: impl Fn(&World) -> Vec<TextSection> + 'static) {
        self.world.resource_mut::<Extracts>().replace_text(f);
    }

    /// Set post-renderer startup hook.
    pub fn on_startup(&mut self, f: impl FnOnce(&mut World, &mut Renderer) + 'static) {
        self.startup = Some(Box::new(f));
    }

    /// Replaces the view boot frames draw while the manifest loads (redo
    /// 7.9), by default the boot group's logo, bar and percentage over the
    /// clear colour: `f` returns each boot frame's sprite batches and text,
    /// in window pixels, from the World and the load's progress.
    pub fn set_boot_view(&mut self, f: impl Fn(&World, &BootProgress<'_>) -> BootView + 'static) {
        self.boot_view = Some(Box::new(f));
    }

    /// D-052 manifest composition roots; D-017 duplicate IDs are fatal.
    /// They replace the root `tungsten.json`'s `assets.manifest` names.
    pub fn set_manifest_roots(&mut self, roots: Vec<PathBuf>) {
        self.manifest_roots = roots;
    }

    /// Redo 7.9: the config's `assets.manifest` as the one root, and with
    /// its hot reload on, the manifest and its folder watched as
    /// [`App::enable_hot_reload`] watches them. A config naming none sets
    /// nothing.
    fn take_config_manifest(&mut self) -> anyhow::Result<()> {
        let assets = &self.config.assets;
        let Some(manifest) = assets.manifest.clone() else {
            return Ok(());
        };
        if !manifest.is_file() {
            anyhow::bail!(
                "assets.manifest '{}' is not a file; the game runs from its own folder",
                manifest.display()
            );
        }
        if assets.hot_reload_or(cfg!(debug_assertions)) {
            let folder = manifest
                .parent()
                .filter(|folder| !folder.as_os_str().is_empty())
                .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
            self.enable_hot_reload(&[folder], manifest.clone());
        }
        self.manifest_roots = vec![manifest];
        Ok(())
    }

    /// Watch asset roots; reload at frame boundary.
    ///
    /// The watcher starts in [`App::run`], so this and
    /// [`App::set_manifest_roots`] may come in either order: an edit to any
    /// root manifest reloads the merged graph (`D-089`). `manifest_path` is
    /// the manifest reloaded by an app that declares no roots. It replaces
    /// the watch `tungsten.json`'s `assets` section asked for.
    pub fn enable_hot_reload(&mut self, assets_dirs: &[PathBuf], manifest_path: PathBuf) {
        self.hot_reload_dirs = Some(assets_dirs.to_vec());
        self.manifest_path = Some(manifest_path);
    }

    /// Run until window close or explicit exit.
    ///
    /// # Errors
    ///
    /// The event loop's, logged first. Otherwise the fatal error that ended
    /// the run, logged where it arose: a setup failure (window, renderer,
    /// manifests) or a failed frame, whose render error names the frame
    /// (`D-142`). Otherwise the capture error, logged once, when the frame
    /// `TUNGSTEN_CAPTURE_FRAME` names wrote no file: its readback, encode or
    /// write failed, it was skipped, or the run ended before it.
    ///
    /// With `TUNGSTEN_CHECK` set to a file path, as `tungsten check` and
    /// `tungsten package` set it, the run opens no window, renderer or audio
    /// device and runs no startup hook or frame: it loads every file the
    /// manifest roots name, and every unlisted JSON file under a root's
    /// folder as a scene, into this app's World, past every error, writes
    /// one `<file>\t<message>` line per error to that file and returns an
    /// error when there is one. [`App::new`] resolves no user folder then.
    /// The variable is the command line's, not a promised interface.
    ///
    /// With `TUNGSTEN_DESCRIBE` set to a file path, as `tungsten describe`
    /// sets it, the run loads those files as a check does and writes the
    /// World's description there as JSON: its components, script hooks and
    /// asset IDs (redo 7.2). With `TUNGSTEN_SCRIPT` set, it runs that script
    /// in the window and writes `TUNGSTEN_REPORT`, returning an error unless
    /// the script passed. With `TUNGSTEN_GENERATE` set, as `tungsten level
    /// generate` sets it, it writes the rooms of the generation
    /// `TUNGSTEN_GENERATE_RUN` names to that file (redo 7.12). These
    /// variables are the command line's too.
    pub fn run(mut self) -> anyhow::Result<()> {
        let env = |name: &str| std::env::var_os(name);
        if let Some(out) = env_path(&env, DESCRIBE_ENV) {
            let game_dir = std::env::current_dir()
                .inspect_err(|err| log::error!("No current folder to describe: {err}"))?;
            return self.run_describe(&out, &game_dir);
        }
        if let Some(report) = env_path(&env, GENERATE_ENV) {
            let game_dir = std::env::current_dir()
                .inspect_err(|err| log::error!("No current folder to generate in: {err}"))?;
            return self.run_generate(&report, &game_dir, &env);
        }
        if let Some(report) = env_path(&env, CHECK_ENV) {
            let game_dir = std::env::current_dir()
                .inspect_err(|err| log::error!("No current folder to check: {err}"))?;
            return self.run_check(&report, &game_dir, &env);
        }
        let started = self.run_window();
        if self.script.is_some() {
            return self.finish_script(started.err());
        }
        started?;
        match self.take_run_error() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// Resolves the schedule and runs the event loop to its end. A script
    /// run starts no watcher and no gamepad backend (redo 7.2).
    fn run_window(&mut self) -> anyhow::Result<()> {
        self.startup_clock.started = Some(Instant::now());
        self.resolve_schedule()
            .inspect_err(|err| log::error!("{err}"))?;
        // A script run forks its physics step and its systems' maps too: the
        // perf rows are scripts.
        self.start_workers();
        // And it writes its saves behind, as a played run does.
        self.start_saves_writer();
        if self.script.is_none() {
            self.start_hot_reload();
            self.start_gamepads();
        }
        let event_loop = EventLoop::new()
            .inspect_err(|err| log::error!("Failed to create the event loop: {err}"))?;
        let ran = event_loop
            .run_app(self)
            .inspect_err(|err| log::error!("Event loop failed: {err}"));
        self.flush_saves();
        ran?;
        Ok(())
    }

    /// A script run's end (redo 7.2): the report, with the fatal error as
    /// its error, written to `TUNGSTEN_REPORT`; the run's error is the fatal
    /// one, else the report's verdict when it did not pass.
    fn finish_script(&mut self, setup_error: Option<anyhow::Error>) -> anyhow::Result<()> {
        let runner = self.script.take().expect("a script run keeps its runner");
        let fatal = setup_error.or_else(|| self.fatal_error.take());
        // A frame armed but never rendered settles here, logged.
        if let Some(capture) = &mut self.capture {
            let _ = capture.finish(self.frames_rendered);
        }
        let report = runner.finish(
            &mut self.world,
            tungsten_core::script::Ending::GameExit,
            fatal.as_ref().map(|err| format!("{err:#}")),
        );
        if let Some(path) = &self.script_report {
            crate::script::write_report(&report, path).inspect_err(|err| log::error!("{err:#}"))?;
        }
        if let Some(fatal) = fatal {
            return Err(fatal);
        }
        if report.passed {
            Ok(())
        } else {
            let verdict = crate::script::verdict(&report);
            log::error!("{verdict}");
            Err(anyhow::anyhow!(verdict))
        }
    }

    /// `tungsten check`'s content stage in the game's own build (M70): the
    /// reload roots' files checked in `game_dir` with this app's World, and
    /// the report written to `report`, one line per error. With a room
    /// generator registered, each is then swept over the seeds
    /// `TUNGSTEN_CHECK_SEEDS` names (`<first>+<count>`, `0+16` unset; redo
    /// 7.12), its findings filed under `generator <id>` and a `#\t<note>`
    /// line each; an unreadable value is one finding with no file. Loaders
    /// log warnings and errors only.
    pub(crate) fn run_check(
        mut self,
        report: &Path,
        game_dir: &Path,
        env: Env<'_>,
    ) -> anyhow::Result<()> {
        use std::fmt::Write as _;

        log::set_max_level(LevelFilter::Warn);
        let roots = manifest_reload_roots(&self.manifest_roots, self.manifest_path.as_deref());
        let errors = asset_loader::check::check_files(&mut self.world, &roots, game_dir);
        let mut lines = String::new();
        for error in &errors {
            let _ = writeln!(lines, "{}\t{}", error.file.display(), error.message);
        }
        let mut found = errors.len();
        let generators = self
            .world
            .get_resource::<tungsten_core::assets::RoomGenerators>()
            .is_some_and(|generators| !generators.is_empty());
        if generators {
            let seeds = match env(CHECK_SEEDS_ENV).filter(|value| !value.is_empty()) {
                None => Ok(asset_loader::room::CheckSeeds::DEFAULT),
                Some(value) => asset_loader::room::CheckSeeds::parse(&value.to_string_lossy()),
            };
            match seeds {
                Err(message) => {
                    let _ = writeln!(lines, "\t{message}");
                    found += 1;
                }
                Ok(seeds) => {
                    let (mut findings, mut notes) = (Vec::new(), Vec::new());
                    asset_loader::room::check_generators(
                        &mut self.world,
                        seeds,
                        |file, message| findings.push((file, message)),
                        |note| notes.push(note),
                    );
                    found += findings.len();
                    for (file, message) in findings {
                        let _ = writeln!(lines, "{file}\t{message}");
                    }
                    for note in notes {
                        let _ = writeln!(lines, "#\t{note}");
                    }
                }
            }
        }
        std::fs::write(report, lines).map_err(|err| {
            anyhow::anyhow!(
                "Failed to write the check report '{}': {err}",
                report.display()
            )
        })?;
        match found {
            0 => Ok(()),
            n => Err(anyhow::anyhow!(
                "the check found {n} error{}, written to '{}'",
                if n == 1 { "" } else { "s" },
                report.display()
            )),
        }
    }

    /// `tungsten level generate`'s engine side (redo 7.12): the reload
    /// roots' files checked in `game_dir` as [`run_check`](Self::run_check)
    /// checks them, then, with no error, the generation
    /// `TUNGSTEN_GENERATE_RUN` names run by `World::author_rooms`, nothing
    /// registered, and the report written to `report` as JSON
    /// (`asset_loader::room::generate_report`). Any error is in the report
    /// and fails the run. Loaders log warnings and errors only.
    pub(crate) fn run_generate(
        mut self,
        report: &Path,
        game_dir: &Path,
        env: Env<'_>,
    ) -> anyhow::Result<()> {
        log::set_max_level(LevelFilter::Warn);
        let roots = manifest_reload_roots(&self.manifest_roots, self.manifest_path.as_deref());
        let errors = asset_loader::check::check_files(&mut self.world, &roots, game_dir)
            .into_iter()
            .map(|error| (error.file.to_string_lossy().into_owned(), error.message))
            .collect();
        let request = match env(GENERATE_RUN_ENV) {
            None => Err(format!(
                "{GENERATE_RUN_ENV} is unset: `tungsten level generate` names the generation"
            )),
            Some(value) => asset_loader::room::GenerateRequest::parse(&value.to_string_lossy()),
        };
        let value = asset_loader::room::generate_report(&self.world, errors, request);
        let found = value["errors"].as_array().map_or(0, Vec::len);
        let mut text = serde_json::to_string_pretty(&value)?;
        text.push('\n');
        std::fs::write(report, text).map_err(|err| {
            anyhow::anyhow!(
                "Failed to write the generation report '{}': {err}",
                report.display()
            )
        })?;
        match found {
            0 => Ok(()),
            n => Err(anyhow::anyhow!(
                "the generation found {n} error{}, written to '{}'",
                if n == 1 { "" } else { "s" },
                report.display()
            )),
        }
    }

    /// `tungsten describe`'s engine side (redo 7.2): the schedule resolved,
    /// the reload roots' files loaded into this app's World past every
    /// error, as a check loads them, and the World's description written
    /// to `out` as JSON (`describe.rs`). Loaders log warnings and errors
    /// only; the load's errors are listed in the description, not returned.
    pub(crate) fn run_describe(mut self, out: &Path, game_dir: &Path) -> anyhow::Result<()> {
        log::set_max_level(LevelFilter::Warn);
        self.resolve_schedule()
            .inspect_err(|err| log::error!("{err}"))?;
        let roots = manifest_reload_roots(&self.manifest_roots, self.manifest_path.as_deref());
        let description = crate::describe::describe(&mut self.world, &roots, game_dir);
        let mut text = serde_json::to_string_pretty(&description)?;
        text.push('\n');
        std::fs::write(out, text).map_err(|err| {
            anyhow::anyhow!("Failed to write the description '{}': {err}", out.display())
        })
    }

    /// The error a finished run returns (`D-142`): the fatal error, else the
    /// capture's. A capture whose frame never came records its error here.
    fn take_run_error(&mut self) -> Option<anyhow::Error> {
        let capture_error = self
            .capture
            .as_mut()
            .and_then(|capture| capture.finish(self.frames_rendered));
        self.fatal_error.take().or(capture_error)
    }

    /// Whether window key and pointer input is dropped: in a smoke or script
    /// run, and while booting (redo 7.9).
    pub(crate) fn drops_window_input(&self) -> bool {
        self.smoke_frames_remaining.is_some() || self.script.is_some() || self.boot.is_some()
    }

    /// A setup or load failure ends the run: logged, kept as the fatal
    /// error, the loop asked to exit.
    fn fail_boot(&mut self, event_loop: &ActiveEventLoop, e: anyhow::Error) {
        log::error!("Manifest composition failed: {e:#}");
        self.fatal_error = Some(e.context("Manifest composition failed"));
        event_loop.exit();
    }

    /// The boot's hold (redo 7.11): the boot group's, none in a script run,
    /// whose boot is not watched (`D-225`).
    pub(crate) fn boot_hold(&self, group: &tungsten_core::assets::manifest::BootGroup) -> Duration {
        match group.hold {
            Some(hold) if self.script.is_none() => {
                Duration::try_from_secs_f32(hold).unwrap_or_default()
            }
            _ => Duration::ZERO,
        }
    }

    /// One boot redraw by `clock` (redo 7.9): the pacer's units and view;
    /// the redraw that ends the plan, once the hold has passed, finishes
    /// the boot, so the next is frame 1. No stage runs, and nothing counts
    /// it as a frame: scripts, smoke runs, captures and telemetry start at
    /// frame 1. A boot without a renderer, which only a test makes, runs no
    /// unit.
    ///
    /// # Errors
    ///
    /// A unit's load error or the view's render error.
    pub(crate) fn boot_redraw(&mut self, clock: &mut dyn FnMut() -> Instant) -> anyhow::Result<()> {
        let Some(Boot { plan, pacer, .. }) = self.boot.as_mut() else {
            return Ok(());
        };
        let world = &mut self.world;
        let renderer = &mut self.renderer;
        let step = pacer.redraw(clock, &mut || {
            let plan = plan.as_mut().filter(|plan| !plan.is_finished())?;
            let renderer = renderer.as_mut()?;
            Some(plan.run_next(world, renderer).map(drop))
        })?;
        if step.done {
            self.finish_boot();
        } else if step.view {
            self.draw_boot_view()?;
        }
        // A held boot has nothing to run until its next view or its end.
        if !step.idle.is_zero() {
            std::thread::sleep(step.idle);
        }
        Ok(())
    }

    /// Draws and presents one boot frame: the boot view over the clear
    /// colour. A presented one stamps `first_frame` when it is the first.
    fn draw_boot_view(&mut self) -> anyhow::Result<()> {
        let (Some(boot), Some(renderer)) = (&self.boot, &mut self.renderer) else {
            return Ok(());
        };
        let window = [
            renderer.surface_config.width,
            renderer.surface_config.height,
        ];
        let scale = self
            .world
            .get_resource::<tungsten_core::ScaleFactor>()
            .map_or(1.0, tungsten_core::ScaleFactor::get);
        let (done, total) = boot
            .plan
            .as_ref()
            .map_or((0, 0), |plan| (plan.done(), plan.units().len()));
        let progress = BootProgress {
            done,
            total,
            assets: &boot.assets,
            window,
            scale,
            secs: boot.pacer.secs(),
            hold: boot.pacer.hold(),
        };
        let view = match &self.boot_view {
            Some(view) => view(&self.world, &progress),
            None => default_boot_view(&progress),
        };
        let view_proj = CameraState::new().view_projection(window[0] as f32, window[1] as f32);
        let outcome = renderer.render_frame_full(
            &view_proj,
            &[],
            &view.sprites,
            &[],
            &[],
            &view.text,
            &PaintList::default(),
            &PostStack::new(),
        )?;
        if matches!(outcome, RenderOutcome::Presented { .. }) {
            self.startup_clock.timings.boot_frames += 1;
            self.mark_presented();
        }
        Ok(())
    }

    /// The boot's end (redo 7.9): the boot pages drop, since the full pack
    /// holds the group's sprites under the handles a load without them
    /// mints; the manifest is kept as the loaded one; the startup hook
    /// runs, audio starts, input that came while booting is dropped and the
    /// frame clock resets, so the next redraw is frame 1.
    pub(crate) fn finish_boot(&mut self) {
        let Some(boot) = self.boot.take() else {
            return;
        };
        if let Some(renderer) = &mut self.renderer {
            for page in boot.assets.pages() {
                renderer.drop_texture(page);
            }
        }
        let timings = &mut self.startup_clock.timings;
        timings.slice_max = boot.pacer.slice_max().as_secs_f64() * 1000.0;
        let load = boot
            .plan
            .as_ref()
            .map(LoadPlan::timings)
            .unwrap_or_default();
        timings.load = boot.merge_ms + load.units;
        timings.sprites = Some(load.sprites);
        timings.sounds = Some(load.sounds);
        timings.pack = Some(load.pack);
        if let Some(plan) = boot.plan {
            self.world
                .insert_resource(LoadedManifest::new(plan.into_manifest()));
        }

        let startup_start = Instant::now();
        if let Some(startup) = self.startup.take()
            && let Some(renderer) = &mut self.renderer
        {
            startup(&mut self.world, renderer);
        }
        self.startup_clock.timings.startup = ms_since(startup_start);

        // Audio init after startup: SoundRegistry populated; with the window.
        let audio_start = Instant::now();
        if self.window.is_some()
            && let Some(sound_registry) = self.world.get_resource::<SoundRegistry>()
        {
            self.audio_revision = sound_registry.revision();
            match AudioSystem::init(sound_registry) {
                Ok(sys) => {
                    self.audio = Some(sys);
                }
                Err(e) => {
                    log::warn!("Audio init failed (continuing without audio): {e}");
                }
            }
        }
        self.startup_clock.timings.audio = ms_since(audio_start);

        // The pads' events queued while booting drain, and whatever is held
        // releases, so no boot input reaches frame 1.
        self.stage_gamepads();
        if let Some(input) = self.world.get_resource_mut::<InputState>() {
            let focused = input.focused();
            input.set_focused(false);
            input.set_focused(focused);
            input.end_fixed_step();
            input.begin_frame();
        }
        self.mark_loaded();

        // Startup time, audio init's resampling included, excluded from
        // first-frame dt; prevents first-substep tunneling.
        self.last_frame = Some(Instant::now());
    }

    /// Redo 7.9: the load, the hook and audio are done; frame 1 may start.
    /// Stamps `loaded` and inserts [`StartupTimings`].
    fn mark_loaded(&mut self) {
        let clock = &mut self.startup_clock;
        clock.timings.loaded = clock.now_ms();
        clock.loaded = true;
        self.publish_startup();
    }

    /// Redo 7.9: a frame presented; the first stamps `first_frame`.
    fn mark_presented(&mut self) {
        let clock = &mut self.startup_clock;
        if clock.timings.first_frame.is_some() || clock.started.is_none() {
            return;
        }
        clock.timings.first_frame = Some(clock.now_ms());
        self.publish_startup();
    }

    /// Once loaded, writes the timings to the World; once the first frame
    /// has presented too, logs the `startup:` line under
    /// `TUNGSTEN_PERF_LOG`, once.
    fn publish_startup(&mut self) {
        let clock = &mut self.startup_clock;
        if !clock.loaded {
            return;
        }
        self.world.insert_resource(clock.timings);
        if clock.logged || clock.timings.first_frame.is_none() {
            return;
        }
        clock.logged = true;
        if self.perf_log {
            log::debug!("{}", format_startup_line(&clock.timings));
        }
    }

    /// Start the watcher `enable_hot_reload` asked for: its directories, plus
    /// the action map and every reload root as explicit files.
    fn start_hot_reload(&mut self) {
        let Some(dirs) = self.hot_reload_dirs.take() else {
            return;
        };
        let mut extra_files = vec![self.input_map_path.clone()];
        extra_files.extend(manifest_reload_roots(
            &self.manifest_roots,
            self.manifest_path.as_deref(),
        ));
        self.hot_reload = HotReloadWatcher::new(&dirs, &extra_files);
    }

    /// Gives the World its [`PhysicsWorkers`] from `physics.workers`
    /// (`D-298`), spinning `physics.worker_spin_ms` for a step's next fork
    /// (`D-300`), unless the game inserted its own. Only a window's run
    /// does: `App::new` inserts none, so the harness, the checks and every
    /// counter guard step on the calling thread. The step starts its
    /// threads at the first stage large enough to fork, not here.
    fn start_physics_workers(&mut self) {
        if self.world.has_resource::<PhysicsWorkers>() {
            return;
        }
        let spin = Duration::from_millis(u64::from(self.config.physics.worker_spin_ms));
        let workers = PhysicsWorkers::from_setting(self.config.physics.workers).with_spin(spin);
        log::debug!(
            "physics step: {} participants (physics.workers {}), spinning {} ms for a step's next fork",
            workers.participants(),
            self.config.physics.workers,
            self.config.physics.worker_spin_ms
        );
        self.world.insert_resource(workers);
    }

    /// Gives the World its physics workers, then its systems' map workers at
    /// the step's count (`D-298`, `D-311`): the order matters, since the map
    /// reads the step's.
    fn start_workers(&mut self) {
        self.start_physics_workers();
        self.start_system_workers();
    }

    /// Gives the World its [`SystemWorkers`] at its [`PhysicsWorkers`]'
    /// count (`D-311`), unless the game inserted its own: a window's run
    /// forks its systems' maps as it forks its step. `App::new` inserts
    /// none, so the harness, the checks and every test map serially.
    fn start_system_workers(&mut self) {
        if self.world.has_resource::<SystemWorkers>() {
            return;
        }
        let participants = self
            .world
            .get_resource::<PhysicsWorkers>()
            .map_or(1, |workers| workers.participants());
        log::debug!("systems' maps: {participants} participants");
        self.world.insert_resource(SystemWorkers::new(participants));
    }

    /// Turns the World's [`SaveSlots`] to writing behind (`D-303`): a save
    /// is staged on the frame, and its wait for the disk goes to the slots'
    /// writer thread, which starts at the first save. Only a window's run
    /// does: `App::new` leaves each save written before it returns, so the
    /// harness, the checks and every test find their files at once.
    fn start_saves_writer(&mut self) {
        if let Some(slots) = self.world.get_resource_mut::<SaveSlots>() {
            slots.write_behind();
        }
    }

    /// Waits for the saves still staged as the run ends, the exit's own
    /// autosave among them, so each is in its slot before the process goes.
    fn flush_saves(&mut self) {
        if let Some(slots) = self.world.get_resource::<SaveSlots>()
            && let Err(error) = slots.flush()
        {
            log::error!("a save was not written before the exit: {error}");
        }
    }

    /// Starts the gamepad backend (`D-220`), after the watcher: its thread
    /// is the third background thread. Without the `gamepad` feature there
    /// is none.
    #[cfg_attr(not(feature = "gamepad"), allow(clippy::unused_self))]
    fn start_gamepads(&mut self) {
        #[cfg(feature = "gamepad")]
        {
            let smoke = self.smoke_frames_remaining.is_some();
            if let Some(input) = self.world.get_resource_mut::<InputState>() {
                self.gamepads = input_bridge::GamepadBackend::start(input, smoke);
            }
        }
    }

    /// Drains the gamepad backend's events into `InputState`, at the frame's
    /// start, so they follow the window events that arrived before it.
    #[inline(always)]
    #[cfg_attr(not(feature = "gamepad"), allow(clippy::unused_self))]
    fn stage_gamepads(&mut self) {
        #[cfg(feature = "gamepad")]
        if let Some(backend) = self.gamepads.as_mut()
            && let Some(input) = self.world.get_resource_mut::<InputState>()
        {
            backend.drain(input, self.smoke_frames_remaining.is_some());
        }
    }

    /// Whether `engine_exit` was just pressed (`D-149`). When the schedule
    /// routes UI input, in the routed view, so an Escape the UI took does not
    /// exit, or as a key or button press that reached the raw input after
    /// `PreUpdate`, which the UI never saw; else in the raw input.
    fn engine_exit_requested(&self) -> bool {
        if !self.exit_on_escape {
            return false;
        }
        let Some(actions) = self.world.get_resource::<ActionMap>() else {
            return false;
        };
        let raw = self.world.get_resource::<InputState>();
        if !self
            .schedule
            .names(Stage::PreUpdate)
            .any(|name| name == UI_ROUTE)
        {
            return raw.is_some_and(|input| actions.just_pressed(input, "engine_exit"));
        }
        let routed = self
            .world
            .get_resource::<RoutedInput>()
            .is_some_and(|routed| actions.just_pressed(routed, "engine_exit"));
        let bindings = actions.bindings("engine_exit");
        let late = raw.is_some_and(|input| {
            input
                .raw_events()
                .get(self.routed_events..)
                .unwrap_or_default()
                .iter()
                .any(|event| presses(bindings, event.input))
        });
        routed || late
    }

    /// Poll hot reload; apply before extract/render.
    fn process_hot_reload(&mut self) {
        let ready = match self.hot_reload.as_mut() {
            Some(w) => w.drain_ready(),
            None => return,
        };
        // A stopped watcher sends nothing more; the drain above flushed its
        // last paths, which still apply.
        if self
            .hot_reload
            .as_ref()
            .is_some_and(HotReloadWatcher::disconnected)
        {
            self.hot_reload = None;
        }
        if ready.is_empty() {
            return;
        }

        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };

        let reload_roots =
            manifest_reload_roots(&self.manifest_roots, self.manifest_path.as_deref());
        let mut manifest_reloaded = false;
        // M61: the batch's JSON files reload after the loop, its prefab and
        // data files in one commit.
        let mut json_paths = Vec::new();

        for path in &ready {
            let canon = path.canonicalize().unwrap_or_else(|_| path.clone());

            if is_action_map(&canon, &self.input_map_path) {
                if let Err(e) = asset_loader::reload_action_map(&canon, &mut self.world) {
                    log::error!("Action map reload: {e}");
                }
                continue;
            }

            if is_reload_root(&canon, &reload_roots) {
                // One reload rebuilds the merged graph, however many roots
                // changed in this batch.
                if !manifest_reloaded {
                    manifest_reloaded = true;
                    if let Err(e) =
                        asset_loader::reload_manifest(&reload_roots, &mut self.world, renderer)
                    {
                        log::error!("Manifest reload error: {e}");
                    }
                }
                continue;
            }

            match reload_kind(&canon) {
                Some(ReloadKind::Image) => {
                    // Redo 7.9: every sprite on the file, a sheet's frames
                    // from one decode.
                    let registered = self
                        .world
                        .get_resource::<AssetRegistry>()
                        .expect("AssetRegistry resource missing")
                        .sprite_name_for_path(&canon)
                        .map(ToString::to_string);
                    if let Some(id) = registered {
                        if let Err(e) =
                            asset_loader::reload_sprite_file(&canon, &mut self.world, renderer)
                        {
                            log::error!("Sprite reload '{id}': {e}");
                        }
                    } else {
                        log::debug!("Hot reload: no sprite registered for '{}'", canon.display());
                    }
                }
                // Redo 8.3: an Aseprite file's frames, anchors, points,
                // boxes and clips come from the manifest's resolution, so
                // the manifest reloads, once a batch, even for a file whose
                // entry has not resolved yet; then its frames recut.
                Some(ReloadKind::Aseprite) => {
                    if !manifest_reloaded {
                        manifest_reloaded = true;
                        if let Err(e) =
                            asset_loader::reload_manifest(&reload_roots, &mut self.world, renderer)
                        {
                            log::error!("Manifest reload error: {e}");
                        }
                    }
                    let registered = self
                        .world
                        .get_resource::<AssetRegistry>()
                        .expect("AssetRegistry resource missing")
                        .sprite_name_for_path(&canon)
                        .is_some();
                    if registered
                        && let Err(e) =
                            asset_loader::reload_sprite_file(&canon, &mut self.world, renderer)
                    {
                        log::error!("Aseprite reload '{}': {e}", canon.display());
                    }
                }
                // Themes, animations, particle configs, prefabs and data
                // entries, by the paths their loaders recorded (M46, M61).
                Some(ReloadKind::Json) => json_paths.push(canon),
                Some(ReloadKind::Font) => {
                    let id = self
                        .world
                        .get_resource::<FontRegistry>()
                        .and_then(|fr| fr.id_for_path(&canon).map(ToString::to_string));
                    if let Some(id) = id {
                        if let Err(e) = asset_loader::reload_font(&id, &canon, renderer) {
                            log::error!("Font reload '{id}': {e}");
                        }
                    } else {
                        log::debug!("Hot reload: no font registered for '{}'", canon.display());
                    }
                }
                // Redo 7.9: a sound decodes again; the audio restarts below.
                Some(ReloadKind::Sound) => {
                    asset_loader::reload_sound(&canon, &mut self.world);
                }
                Some(ReloadKind::Tilemap) => {
                    let id = self
                        .world
                        .get_resource::<TilemapRegistry>()
                        .and_then(|tr| tr.id_for_path(&canon).map(ToString::to_string));
                    if let Some(id) = id {
                        if let Err(e) = asset_loader::reload_tilemap(&id, &canon, &mut self.world) {
                            log::error!("Tilemap reload '{id}': {e}");
                        }
                    } else {
                        log::debug!(
                            "Hot reload: no tilemap registered for '{}'",
                            canon.display()
                        );
                    }
                }
                Some(ReloadKind::Shader) => {
                    let id = self.world.get_resource::<ShaderRegistry>().and_then(|reg| {
                        reg.id_for_path(&canon)
                            .and_then(|sid| reg.name_for_id(sid).map(ToString::to_string))
                    });
                    if let Some(id) = id {
                        if let Err(e) =
                            asset_loader::reload_shader(&id, &canon, &mut self.world, renderer)
                        {
                            log::error!("Shader reload '{id}': {e}");
                        }
                    } else {
                        log::debug!("Hot reload: no shader registered for '{}'", canon.display());
                    }
                }
                None => {}
            }
        }
        if !json_paths.is_empty() {
            asset_loader::reload_json_files(&json_paths, &mut self.world, manifest_reloaded);
        }
        self.restart_audio_on_reloaded_sounds();
    }

    /// Redo 7.9: once a reload changed a sound or its defaults, the audio
    /// restarts on the registry, as after a lost device (`D-053`).
    fn restart_audio_on_reloaded_sounds(&mut self) {
        let Some(sounds) = self.world.get_resource::<SoundRegistry>() else {
            return;
        };
        if sounds.revision() == self.audio_revision {
            return;
        }
        self.audio_revision = sounds.revision();
        if let Some(audio) = self.audio.as_mut() {
            audio.restart(sounds);
        }
    }

    fn apply_pending_display_request(&mut self) {
        let Some(requested) = take_pending_display(&mut self.world) else {
            return;
        };

        let current = self
            .world
            .get_resource::<DisplayState>()
            .copied()
            .unwrap_or_default();
        let delta = DisplayDelta::between(&current, &requested);
        let mut effective = current;
        let runtime_mode = runtime_display_mode(requested.display_mode);
        if runtime_mode != requested.display_mode {
            self.exclusive_warning.call_once(|| {
                log::warn!(
                    "Display mode '{}' is not supported at runtime yet; downgrading to '{}'",
                    requested.display_mode.as_str(),
                    runtime_mode.as_str()
                );
            });
        }

        let Some(window) = self.window.as_ref() else {
            sync_display_state_and_telemetry(&mut self.world, current, None);
            return;
        };

        let mut actual_present_mode = self
            .renderer
            .as_ref()
            .and_then(|renderer| renderer.gpu_timings.present_mode.clone());

        if delta.display_mode_changed {
            apply_window_fullscreen(window, runtime_mode);
            effective.display_mode = runtime_mode;

            let size = window.inner_size();
            if size.width > 0 && size.height > 0 {
                effective.resolution.width = size.width;
                effective.resolution.height = size.height;
            }
        }

        if delta.resize && matches!(effective.display_mode, DisplayMode::Windowed) {
            let fallback_size = window.inner_size();
            let actual_size = window
                .request_inner_size(winit::dpi::PhysicalSize::new(
                    requested.resolution.width,
                    requested.resolution.height,
                ))
                .unwrap_or(fallback_size);
            if actual_size.width > 0 && actual_size.height > 0 {
                effective.resolution.width = actual_size.width;
                effective.resolution.height = actual_size.height;
            }
        }

        if delta.surface_pacing_changed
            && let Some(renderer) = self.renderer.as_mut()
        {
            match renderer.reconfigure_surface_pacing(
                requested.present_mode,
                requested.vsync,
                requested.max_frame_latency,
            ) {
                Ok(()) => {
                    effective.vsync = requested.vsync;
                    effective.present_mode = requested.present_mode;
                    effective.max_frame_latency = requested.max_frame_latency;
                    actual_present_mode.clone_from(&renderer.gpu_timings.present_mode);
                    if let Some(gpu) = self.world.get_resource_mut::<GpuFrameTimings>() {
                        *gpu = renderer.gpu_timings.clone();
                    }
                }
                Err(err) => {
                    log::error!("Failed to apply display pacing change: {err}");
                }
            }
        }

        if delta.frame_rate_cap_changed {
            effective.frame_rate_cap = requested.frame_rate_cap;
            self.frame_budget = frame_budget_for(requested.frame_rate_cap);
        }

        if delta.resize && !matches!(effective.display_mode, DisplayMode::Windowed) {
            let size = window.inner_size();
            if size.width > 0 && size.height > 0 {
                effective.resolution.width = size.width;
                effective.resolution.height = size.height;
            }
        }

        sync_display_state_and_telemetry(&mut self.world, effective, actual_present_mode);
    }

    /// Reads the window's monitor again into [`MonitorInfo`](tungsten_core::MonitorInfo)
    /// (`D-184`); without a window it does nothing.
    fn refresh_monitor(&mut self) {
        if let Some(window) = &self.window {
            let monitor = read_monitor(window);
            set_monitor(&mut self.world, monitor);
        }
    }

    /// M27: apply any post-AA mode change requested via `request_post_aa`.
    /// Called between hot-reload and extract so SMAA reallocation never
    /// happens mid-frame.
    fn apply_pending_post_aa_request(&mut self) {
        let Some(requested) = take_pending_post_aa(&mut self.world) else {
            return;
        };
        // The renderer keeps SMAA off when its pipelines fail validation.
        let applied = self.renderer.as_mut().map_or(requested, |renderer| {
            renderer.set_post_aa(requested);
            renderer.post_aa()
        });
        sync_post_aa_state(&mut self.world, applied);
    }
}

/// The post stack a frame draws with (M31, `D-093`, S-50): the user's
/// stack itself while `tail` is empty, no pass follows it and no Bloom pass
/// is to be dropped, so such a frame copies nothing; else `scratch` holding
/// the user's passes, then `tail`'s, then `last`, the screen fade's and the
/// screen transition's (8.1's third plan), with every `PostPass::Bloom`
/// left out while `bloom` is off.
fn compose_post_stack<'a>(
    user: &'a PostStack,
    tail: &[PostPass],
    bloom: bool,
    last: impl IntoIterator<Item = PostPass>,
    scratch: &'a mut PostStack,
) -> &'a PostStack {
    let is_bloom = |pass: &PostPass| matches!(pass, PostPass::Bloom(_));
    let drops_bloom = !bloom && user.0.iter().any(is_bloom);
    let mut last = last.into_iter().peekable();
    if tail.is_empty() && last.peek().is_none() && !drops_bloom {
        return user;
    }
    scratch.0.clear();
    let kept = user
        .0
        .iter()
        .chain(tail)
        .filter(|pass| bloom || !is_bloom(pass));
    scratch.0.extend(kept.copied());
    scratch.0.extend(last);
    scratch
}

/// The post stack `world`'s frame draws with: [`compose_post_stack`] over
/// its `PostStack` (`empty` without one), `PostTail`, `Settings::bloom`
/// (unset draws Bloom), the `ScreenFade`'s pass while its progress is above
/// 0 and the state stack's transition pass.
fn frame_post_stack<'a>(
    world: &'a World,
    empty: &'a PostStack,
    scratch: &'a mut PostStack,
) -> &'a PostStack {
    let user = world.get_resource::<PostStack>().unwrap_or(empty);
    let tail = world
        .get_resource::<PostTail>()
        .map_or(&[][..], |tail| tail.0.as_slice());
    let bloom = world.get_resource::<Settings>().and_then(Settings::bloom) != Some(false);
    let screen_fade = world
        .get_resource::<tungsten_core::post::ScreenFade>()
        .and_then(tungsten_core::post::ScreenFade::pass);
    let transition_pass = world
        .get_resource::<StateStack>()
        .and_then(StateStack::transition_pass);
    compose_post_stack(
        user,
        tail,
        bloom,
        screen_fade.into_iter().chain(transition_pass),
        scratch,
    )
}

/// Where a frame's real dt comes from: the dt [`Time`]'s real clock advances
/// by, and its game clock by that times the scale, zero while paused.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum FrameClock {
    /// Elapsed wall time since the previous frame, capped at [`MAX_DT_SECS`]
    /// (or pinned to 60 Hz under `TUNGSTEN_SMOKE_FRAMES`): the window loop.
    Wall,
    /// This dt, as given: a headless caller, or a script run's 60 Hz.
    Pinned(f32),
}

/// Why the run is ending (`D-180`); [`Exiting`] carries it through the last
/// frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExitReason {
    /// The game called [`request_exit`].
    Requested,
    /// The window's close button, or the OS, asked the window to close.
    CloseRequested,
}

/// A resource present for the run's last frame only (`D-180`): a system that
/// saves on quit reads it. Every stage runs in that frame, render included,
/// and the run ends after it. The `engine_exit` action and
/// `TUNGSTEN_SMOKE_FRAMES` end the run with no last frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Exiting {
    /// What ended the run.
    pub reason: ExitReason,
}

/// A [`request_exit`] the frame end has not yet seen.
pub(crate) struct PendingExit;

/// Ends the run after one more frame, which runs with [`Exiting`] (`D-180`):
/// called from a system, the next frame is the last; called between frames,
/// the frame after the next. A second call, or one during the last frame,
/// changes nothing. A game's Quit button calls it, then saves in the last
/// frame; the window's close button gives the same last frame.
pub fn request_exit(world: &mut World) {
    if !world.has_resource::<Exiting>() {
        world.insert_resource(PendingExit);
    }
}

/// How a frame ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FrameEnd {
    /// Every stage ran.
    Completed,
    /// `engine_exit` was just pressed; the stages after update did not run.
    ExitRequested,
    /// Every stage ran, but the render failed: the run's fatal error holds
    /// why, and the window loop exits (`D-142`).
    RenderFailed,
    /// Every stage ran with [`Exiting`]: the run's last frame (`D-180`). The
    /// window loop exits after presenting it.
    Last,
}

// Extract output kept in umbrella crate; renderer stays World-free.
pub(crate) struct FrameExtract {
    pub(crate) quads: Vec<QuadInstance>,
    pub(crate) sprites: Vec<SpriteBatch>,
    pub(crate) text: Vec<TextSection>,
    pub(crate) debug_quads: Vec<QuadInstance>,
    pub(crate) debug_lines: Vec<DebugLineInstance>,
    /// M29 per-frame lighting payload; uploaded to the GPU once per render
    /// stage. With no lights this carries `count = 0` + ambient default.
    pub(crate) lights: tungsten_render::FrameLights,
    /// M31 mesh particles, one batch per mesh. Engine-owned extract: there is
    /// no setter.
    pub(crate) mesh_particles: Vec<MeshParticleBatch>,
    /// M46 UI paint list: a copy of the app's retained one.
    pub(crate) ui: PaintList,
    /// M56: the text runs of the roots a prewarm asked for, painted on the
    /// frame they were first laid out; render rasterizes them before its
    /// prepare.
    pub(crate) ui_prewarm: Option<PaintList>,
    /// M54 world labels, projected, culled and capped.
    pub(crate) world_labels: Vec<WorldLabelRun>,
    extract_ms: f32,
}

/// What the retained UI paint list was painted with (M46).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PaintedAt {
    scale_bits: u32,
    debug: UiDebug,
    sprite_epoch: u64,
}

#[allow(clippy::struct_field_names)]
#[derive(Default)]
struct FrameRenderOut {
    render_ms: f32,
    render_acquire_ms: f32,
    render_encode_ms: f32,
    render_encode_pre_acquire_ms: f32,
    render_submit_present_ms: f32,
    gpu_frame_ms: Option<f32>,
}

// One-pass telemetry write; no long `&mut FrameTimings` borrow across stages.
#[derive(Clone, Copy)]
struct FrameStageTimings {
    update_ms: f32,
    flush_ms: f32,
    hot_reload_ms: f32,
    extract_ms: f32,
    render_ms: f32,
    render_acquire_ms: f32,
    render_encode_ms: f32,
    render_encode_pre_acquire_ms: f32,
    render_submit_present_ms: f32,
    audio_ms: f32,
    total_ms: f32,
    interval_ms: Option<f32>,
    fixed_steps: u32,
    /// The frame's entries in `App::system_timings`.
    systems: usize,
}

impl App {
    // Debug perf: flatten single-call frame stages to avoid stack/memcpy overhead.

    /// Advances [`Time`] by the frame's real dt: the pinned dt as given, or a
    /// wall frame's capped elapsed time, zero with no previous frame time.
    #[inline(always)]
    fn stage_time(&mut self, clock: FrameClock) {
        let real_dt = match clock {
            FrameClock::Pinned(dt) => dt,
            FrameClock::Wall => {
                let now = Instant::now();
                let dt = self.last_frame.map_or(0.0, |last| {
                    frame_dt_secs(
                        now.duration_since(last),
                        self.smoke_frames_remaining.is_some(),
                    )
                });
                self.last_frame = Some(now);
                dt
            }
        };
        if let Some(time) = self.world.get_resource_mut::<Time>() {
            time.advance_frame(real_dt);
        }
    }

    /// Runs `stage`'s systems, each timed into the frame's timings at
    /// `timed`, which counts the entries written.
    #[inline(always)]
    fn run_stage(&mut self, stage: Stage, timed: &mut usize) {
        // Input edges: events received before RedrawRequested in same loop turn.
        let timings = &mut self.system_timings;
        self.schedule
            .run_stage(stage, &mut self.world, |name, elapsed| {
                write_timing(timings, timed, name, elapsed.as_secs_f64() as f32 * 1000.0);
            });
    }

    /// `FixedUpdate` once per fixed step the frame's [`Time`] owes, zero or
    /// more times (`D-129`), and returns the steps run. Inside the steps
    /// `Time::delta()` reads the step, and input edges and
    /// event queues their step views; after the last, the game dt and the
    /// frame views again. Each system's runs are summed under its name, and
    /// a frame with no step lists each at 0 ms and, while the game clock
    /// advances, holds the event queues for the next step (`D-139`); while
    /// it stands still and real time runs, it drops the fixed view's input
    /// edges (`D-146`). A world without `Time` runs the stage once, as
    /// before the accumulator.
    #[inline(always)]
    fn stage_fixed_update(&mut self, timed: &mut usize) -> u32 {
        let Some(steps) = self
            .world
            .get_resource::<Time>()
            .map(Time::fixed_steps_this_frame)
        else {
            self.run_stage(Stage::FixedUpdate, timed);
            return 1;
        };
        if steps == 0 {
            for name in self.schedule.names(Stage::FixedUpdate) {
                write_timing(&mut self.system_timings, timed, name, 0.0);
            }
            // The frame's events wait for the next step's readers, unless
            // the clock stands still or no fixed system could read them.
            let (advancing, stopped) =
                self.world
                    .get_resource::<Time>()
                    .map_or((false, false), |time| {
                        let game_dt = time.game_delta();
                        (game_dt > 0.0, game_dt == 0.0 && time.real_delta() > 0.0)
                    });
            if advancing && self.schedule.names(Stage::FixedUpdate).next().is_some() {
                self.world.hold_events_for_fixed_step();
            }
            // Edges made while the clock stands still reach no step, as its
            // events do not; a frame with no time at all keeps them.
            if stopped {
                self.end_input_steps();
            }
            return 0;
        }
        let first = *timed;
        for k in 0..steps {
            if let Some(time) = self.world.get_resource_mut::<Time>() {
                time.enter_fixed_step();
            }
            self.set_step_views(true);
            if k == 0 {
                self.run_stage(Stage::FixedUpdate, timed);
            } else {
                // The k-th system adds to the entry the first step wrote.
                let mut entry = first;
                let timings = &mut self.system_timings;
                self.schedule
                    .run_stage(Stage::FixedUpdate, &mut self.world, |_, elapsed| {
                        timings[entry].1 += elapsed.as_secs_f64() as f32 * 1000.0;
                        entry += 1;
                    });
            }
            self.end_input_steps();
            self.world.end_fixed_step_events();
        }
        if let Some(time) = self.world.get_resource_mut::<Time>() {
            time.leave_fixed_steps();
        }
        self.set_step_views(false);
        steps
    }

    /// Turns the input and event step views on or off, the routed input's
    /// with the raw (`D-149`).
    #[inline(always)]
    fn set_step_views(&mut self, on: bool) {
        if let Some(input) = self.world.get_resource_mut::<InputState>() {
            input.set_fixed_view(on);
        }
        if let Some(routed) = self.world.get_resource_mut::<RoutedInput>() {
            routed.set_fixed_view(on);
        }
        self.world.set_fixed_event_view(on);
    }

    /// Ends the fixed view's step in the raw and the routed input (`D-146`,
    /// `D-149`).
    #[inline(always)]
    fn end_input_steps(&mut self) {
        if let Some(input) = self.world.get_resource_mut::<InputState>() {
            input.end_fixed_step();
        }
        if let Some(routed) = self.world.get_resource_mut::<RoutedInput>() {
            routed.end_fixed_step();
        }
    }

    /// The system cursor last set on the window.
    #[cfg(test)]
    pub(crate) fn applied_cursor(&self) -> CursorIcon {
        self.cursor.icon
    }

    /// Whether the window's system cursor is hidden: while the UI shows its
    /// pointer sprite (redo 7.17).
    #[cfg(test)]
    pub(crate) fn cursor_hidden(&self) -> bool {
        self.cursor.hidden
    }

    /// Puts the UI's shown pointer sprite at the pointer and hides the
    /// system cursor while it shows (redo 7.17), then sets the window's
    /// cursor to the one the UI router asks for, when it changed (`D-149`).
    #[inline(always)]
    fn stage_cursor(&mut self) {
        let pointer = self
            .world
            .get_resource::<InputState>()
            .and_then(InputState::cursor_position);
        let scale = self
            .world
            .get_resource::<tungsten_core::ScaleFactor>()
            .map_or(1.0, tungsten_core::ScaleFactor::get);
        if let Some(tree) = self.world.get_resource_mut::<UiTree>() {
            let shown = tree.pointer_sprite_shown();
            if let Some((x, y)) = pointer.filter(|_| shown) {
                tree.place_pointer_sprite(Vec2::new(x, y) / scale);
            }
            if shown != self.cursor.hidden {
                self.cursor.hidden = shown;
                if let Some(window) = &self.window {
                    window.set_cursor_visible(!shown);
                }
            }
        }
        let Some(cursor) = self.world.get_resource::<UiRouter>().map(UiRouter::cursor) else {
            return;
        };
        if cursor == self.cursor.icon {
            return;
        }
        self.cursor.icon = cursor;
        if let Some(window) = &self.window {
            window.set_cursor(input_bridge::cursor_icon(cursor));
        }
    }

    /// `Startup` once, then `PreUpdate`, the frame's fixed steps and
    /// `Update`; `None` when the frame's update asked the engine to exit,
    /// else the time so far, the per-system timings written, which
    /// `stage_post_update` extends, and the fixed steps run.
    #[inline(always)]
    fn stage_update(&mut self) -> (Instant, usize, u32, bool) {
        let update_start = Instant::now();
        if !self.schedule.is_resolved() {
            self.resolve_schedule()
                .expect("the schedule resolves before the first frame");
        }
        let mut timed = 0;
        if !self.startup_done {
            self.startup_done = true;
            self.run_stage(Stage::Startup, &mut timed);
            // The stage's time is excluded from the next frame's dt, as the
            // startup hook's is: a slow startup system must not inflate it.
            self.last_frame = Some(Instant::now());
        }
        if let Some(script) = self.script.as_mut() {
            script.before_pre_update(&mut self.world);
        }
        self.run_stage(Stage::PreUpdate, &mut timed);
        self.routed_events = self
            .world
            .get_resource::<InputState>()
            .map_or(0, |input| input.raw_events().len());
        let fixed_steps = self.stage_fixed_update(&mut timed);
        self.run_stage(Stage::Update, &mut timed);
        let exit = self.engine_exit_requested();
        (update_start, timed, fixed_steps, exit)
    }

    /// `PostUpdate`: physics sync, particles, tweens, game feel, camera and
    /// a game's own, before the command flush. Tween writes override
    /// particle writes; `TweenComplete` lands before the event flush rotates.
    #[inline(always)]
    fn stage_post_update(&mut self, timed: &mut usize) {
        self.run_stage(Stage::PostUpdate, timed);
    }

    #[inline(always)]
    fn stage_flush_commands(&mut self) -> f32 {
        // Frame order: systems -> command flush -> event flush -> hot reload -> extract -> render.
        // Frame-N command mutations: invisible to systems, visible to extract/render.
        let flush_start = Instant::now();
        // The buffer goes back in drained, so its storage serves the next frame.
        let mut flush_buf = self
            .world
            .remove_resource::<CommandBuffer>()
            .expect("CommandBuffer resource missing -- was it removed by a system?");
        self.world.flush_reusing(&mut flush_buf);
        self.world.insert_resource(flush_buf);
        flush_start.elapsed().as_secs_f64() as f32 * 1000.0
    }

    #[inline(always)]
    fn stage_flush_events(&mut self) {
        self.world.flush_events();
    }

    #[inline(always)]
    fn stage_hot_reload(&mut self) -> f32 {
        let hot_reload_start = Instant::now();
        self.process_hot_reload();
        self.apply_configured_theme();
        hot_reload_start.elapsed().as_secs_f64() as f32 * 1000.0
    }

    /// Applies `tungsten.json`'s `ui.theme` to the tree once its asset has
    /// loaded (redo 7.17), at the start of each frame's update and after its
    /// hot reload; a later reload re-applies it as it does any theme the
    /// tree follows (`D-148`), and a game may set another after.
    fn apply_configured_theme(&mut self) {
        let Some(id) = self.pending_theme.as_deref() else {
            return;
        };
        let Some(theme) = self
            .world
            .get_resource::<UiThemeRegistry>()
            .and_then(|registry| registry.get(id))
            .cloned()
        else {
            return;
        };
        if let Some(tree) = self.world.get_resource_mut::<UiTree>() {
            tree.set_theme_asset(id, theme);
        }
        self.pending_theme = None;
    }

    /// Lays the `UiTree` out at the window size in logical units (`D-127`)
    /// through the renderer's text nodes, before the extract paints it. With
    /// no renderer (the harness) it does nothing: `UiHarness` lays out after
    /// the frame with its own text double. Returns the stage's milliseconds
    /// and records the stats on `RenderCounts`.
    #[inline(always)]
    fn stage_ui_layout(&mut self) -> f32 {
        let Some(renderer) = self.renderer.as_mut() else {
            return 0.0;
        };
        let Some(size) = self.world.get_resource::<WindowSize>().copied() else {
            return 0.0;
        };
        let scale = self
            .world
            .get_resource::<tungsten_core::ScaleFactor>()
            .map_or(1.0, tungsten_core::ScaleFactor::get);
        let viewport = glam::Vec2::new(size.width as f32 / scale, size.height as f32 / scale);
        let start = Instant::now();
        let Some(tree) = self.world.get_resource_mut::<UiTree>() else {
            return 0.0;
        };
        let stats = tree.layout(viewport, &mut renderer.text_nodes());
        let layout_ms = start.elapsed().as_secs_f64() as f32 * 1000.0;
        if let Some(rc) = self.world.get_resource_mut::<RenderCounts>() {
            rc.ui_layout_us = (layout_ms * 1000.0) as u32;
            rc.ui_roots_laid_out = stats.roots_laid_out;
            rc.ui_nodes_laid_out = stats.nodes_laid_out;
        }
        layout_ms
    }

    /// Repaints the retained UI paint list when the tree is paint-dirty or
    /// the scale, the `UiDebug` flags or the sprite epoch moved since the
    /// last paint, so a static tree follows a debug toggle, an atlas repack
    /// and a scale change (M46).
    #[inline(always)]
    fn paint_ui(&mut self) {
        let scale = self
            .world
            .get_resource::<tungsten_core::ScaleFactor>()
            .map_or(1.0, tungsten_core::ScaleFactor::get);
        let debug = self
            .world
            .get_resource::<UiDebug>()
            .copied()
            .unwrap_or_default();
        let sprite_epoch = self
            .world
            .get_resource::<AssetRegistry>()
            .map_or(0, AssetRegistry::sprite_epoch);
        let at = PaintedAt {
            scale_bits: scale.to_bits(),
            debug,
            sprite_epoch,
        };
        let dirty = self
            .world
            .get_resource::<UiTree>()
            .is_some_and(UiTree::is_paint_dirty);
        let repaint = dirty || self.painted_at != Some(at);
        if repaint {
            // Borrow split: the tree paints with `&World`'s registry.
            let Some(mut tree) = self.world.remove_resource::<UiTree>() else {
                return;
            };
            let empty = AssetRegistry::new();
            let sprites = self.world.get_resource::<AssetRegistry>().unwrap_or(&empty);
            tree.paint(scale, &debug, sprites, &mut self.ui_paint);
            self.world.insert_resource(tree);
            self.painted_at = Some(at);
        }
        self.write_reveals(repaint);
    }

    /// Writes the `UiReveals` counts into the retained paint list (redo
    /// 8.1) after a repaint, which clears them, or when their revision
    /// moved; a frame with neither does nothing.
    #[inline(always)]
    fn write_reveals(&mut self, repainted: bool) {
        let revision = self
            .world
            .get_resource::<UiReveals>()
            .map(UiReveals::revision);
        if !repainted && revision == self.revealed_at {
            return;
        }
        self.revealed_at = revision;
        match (
            self.world.get_resource::<UiReveals>(),
            self.world.get_resource::<UiTree>(),
        ) {
            (Some(reveals), Some(tree)) => reveals.write(tree, &mut self.ui_paint),
            _ => self.ui_paint.reveals.clear(),
        }
    }

    /// Paints the text runs of the roots a prewarm asked for (M56); `None`
    /// when no request waits or none is laid out yet.
    fn paint_prewarm(&mut self) -> Option<PaintList> {
        let scale = self
            .world
            .get_resource::<tungsten_core::ScaleFactor>()
            .map_or(1.0, tungsten_core::ScaleFactor::get);
        let tree = self.world.get_resource_mut::<UiTree>()?;
        if !tree.prewarm_pending() {
            return None;
        }
        let mut list = PaintList::default();
        tree.paint_prewarm(scale, &mut list).then_some(list)
    }

    #[inline(always)]
    fn stage_extract(&mut self) -> FrameExtract {
        let extract_start = Instant::now();
        // The sprite extract culls at the size render projects with
        // (`D-114`); a pending resize leaves `WindowSize` ahead of the surface.
        if let (Some(renderer), Some(scratch)) =
            (&self.renderer, self.world.get_resource::<ExtractScratch>())
        {
            let cfg = &renderer.surface_config;
            scratch.set_viewport(cfg.width, cfg.height);
        }
        // Redo 8.12: the view overlay's marks, culled at that size, before
        // the labels and the debug drain take the frame's.
        crate::view_overlay::view_overlay_emit(&mut self.world);
        // The channels; without `Extracts`, which only a removal causes,
        // they draw nothing.
        let (quads, sprites, text) = match self.world.get_resource::<Extracts>() {
            Some(extracts) => (
                extracts.quads(&self.world),
                extracts.sprites(&self.world),
                extracts.text(&self.world),
            ),
            None => (Vec::new(), Vec::new(), Vec::new()),
        };

        // M46: the UI paint list, before the HUD so its row counts it.
        self.paint_ui();
        // M56: a pending prewarm's runs.
        let ui_prewarm = self.paint_prewarm();

        // M54: the world labels and the lights, projected onto the size
        // render draws at; a pending resize leaves `WindowSize` ahead of it.
        let viewport = match &self.renderer {
            Some(renderer) => {
                let cfg = &renderer.surface_config;
                (cfg.width as f32, cfg.height as f32)
            }
            None => self
                .world
                .get_resource::<WindowSize>()
                .map_or((0.0, 0.0), |w| (w.width as f32, w.height as f32)),
        };
        let (world_labels, label_counts) =
            crate::extract::extract_world_labels(&mut self.world, viewport);

        // Before HUD compose: counts row uses this frame's extract.
        let entity_count = self.world.entity_count();
        let sprite_instance_count: u32 = sprites.iter().map(|b| b.instances.len() as u32).sum();
        let sprite_batch_count = sprites.len() as u32;
        let ui_commands = self.ui_paint.commands.len() as u32;
        if let Some(rc) = self.world.get_resource_mut::<RenderCounts>() {
            rc.entities = entity_count;
            rc.sprite_instances = sprite_instance_count;
            rc.sprite_batches = sprite_batch_count;
            rc.ui_commands = ui_commands;
            rc.world_labels = label_counts.kept;
            rc.world_labels_culled = label_counts.culled;
            rc.world_labels_dropped = label_counts.dropped;
        }

        // Extract-start emit: debug draw visible same frame.
        physics_debug_emit_system(&mut self.world);

        // AABBs -> quads; angled lines/circles -> debug-line pipeline.
        let (debug_quads, debug_lines) = drain_debug_draw(&mut self.world);

        // M29: pull lights into a UBO every frame regardless of presence so
        // the lit pipeline (when active) reads coherent ambient + count = 0.
        let camera = self
            .world
            .get_resource::<CameraState>()
            .copied()
            .unwrap_or_default();
        // The most lights the frame packs: the renderer's, which is the
        // block's 16 while its lit file builds no pipeline that walks tiles.
        let light_cap = self
            .renderer
            .as_ref()
            .map_or(self.config.render.lights(), |renderer| {
                renderer.light_cap() as usize
            });
        let lights = crate::light_extract::extract_lights(
            &self.world,
            &camera,
            viewport.0,
            viewport.1,
            light_cap,
        );

        let mesh_particles = crate::particles::extract_mesh_particles(&self.world);

        let extract_ms = extract_start.elapsed().as_secs_f64() as f32 * 1000.0;
        FrameExtract {
            quads,
            sprites,
            text,
            debug_quads,
            debug_lines,
            lights,
            mesh_particles,
            ui: self.ui_paint.clone(),
            ui_prewarm,
            world_labels,
            extract_ms,
        }
    }

    /// Renders the frame and books its result (`D-142`); the [`FrameEnd`] is
    /// how the frame will end, `RenderFailed` on a failed render.
    #[inline(always)]
    fn stage_render(&mut self, extract: &FrameExtract) -> (FrameRenderOut, FrameEnd) {
        let render_start = Instant::now();
        let mut out = FrameRenderOut::default();
        let mut result = None;
        if let Some(renderer) = &mut self.renderer {
            let (vw, vh) = {
                let cfg = &renderer.surface_config;
                (cfg.width as f32, cfg.height as f32)
            };
            let view_proj = self
                .world
                .get_resource::<CameraState>()
                .copied()
                .unwrap_or_default()
                .view_projection(vw, vh);

            // The capture is armed for its frame alone; a skipped or failed
            // frame drops it, and the outcome carries its result.
            if let Some(cfg) = self
                .capture
                .as_ref()
                .and_then(|capture| capture.armed_for(self.frames_rendered + 1))
            {
                if cfg.direct {
                    renderer.capture_frame_direct(&cfg.path);
                } else {
                    renderer.capture_frame(&cfg.path);
                }
            }

            // M26: PostStack is a world resource; default is empty. M31: a
            // screen transition draws as the last post-stack slot, after
            // `PostTail` (S-50), on a copy of the user's stack, so a state's
            // `on_enter` may clear or rebuild `PostStack` without losing or
            // leaking the pass.
            let empty_stack = PostStack::default();
            let post_stack =
                frame_post_stack(&self.world, &empty_stack, &mut self.transition_post_stack);

            // M29: upload the per-frame light UBO before any draw records it.
            renderer.update_lights(&extract.lights);
            // M31: this frame's mesh particle instances; an empty list clears
            // the previous frame's draws.
            renderer.update_mesh_particles(&extract.mesh_particles);
            // M54: this frame's world labels; an empty list draws none.
            renderer.update_world_labels(&extract.world_labels);
            // M56: a prewarm's runs reach the atlas before this frame's
            // prepare.
            if let Some(list) = &extract.ui_prewarm {
                renderer.prewarm_ui_text(list);
            }

            // A timed frame's GPU sample names it when it is read back.
            renderer.set_frame_number(self.world.get_resource::<Time>().map_or(0, Time::frame));
            // The HUD's GPU render time needs the timestamps while it shows
            // (debug-pass); they never wait on the GPU (redo 7.3).
            let timed = self.gpu_timing_enabled
                || self
                    .world
                    .get_resource::<DebugHud>()
                    .is_some_and(|hud| hud.enabled);
            result = Some(if timed {
                renderer.render_frame_full_timed(
                    &view_proj,
                    &extract.quads,
                    &extract.sprites,
                    &extract.debug_quads,
                    &extract.debug_lines,
                    &extract.text,
                    &extract.ui,
                    post_stack,
                )
            } else {
                renderer.render_frame_full(
                    &view_proj,
                    &extract.quads,
                    &extract.sprites,
                    &extract.debug_quads,
                    &extract.debug_lines,
                    &extract.text,
                    &extract.ui,
                    post_stack,
                )
            });
            // M46: the text batch counts the HUD shows next frame.
            let text_stats = renderer.text_stats();
            let counters = renderer.frame_counters();
            if let Some(rc) = self.world.get_resource_mut::<RenderCounts>() {
                rc.draw_calls = counters.draw_calls;
                rc.upload_bytes = counters.upload_bytes;
                rc.text_renders = counters.text_renders;
                rc.text_batches = text_stats.batches;
                rc.text_batches_prepared = text_stats.prepared;
                rc.text_full_frames = text_stats.full_frames_total;
                rc.text_atlas_full = text_stats.atlas_full_total;
                rc.text_label_glyphs = text_stats.label_glyphs;
                rc.text_layouts = text_stats.layouts;
            }
            out.render_acquire_ms = renderer.cpu_timings.acquire_ms;
            out.render_encode_ms = renderer.cpu_timings.encode_ms;
            out.render_encode_pre_acquire_ms = renderer.cpu_timings.encode_pre_acquire_ms;
            out.render_submit_present_ms = renderer.cpu_timings.submit_present_ms;
            out.gpu_frame_ms = renderer.gpu_timings.frame_gpu_ms;
            if let Some(gpu) = self.world.get_resource_mut::<GpuFrameTimings>() {
                *gpu = renderer.gpu_timings.clone();
            }
        }
        let end = result.map_or(FrameEnd::Completed, |result| self.settle_render(result));
        out.render_ms = render_start.elapsed().as_secs_f64() as f32 * 1000.0;
        (out, end)
    }

    /// Books the render result of the frame after `frames_rendered`
    /// (`D-142`). A presented or skipped frame counts, and settles the
    /// capture when it is the capture's frame. A failed frame is the run's
    /// fatal error, naming the frame and logged once, and ends
    /// `RenderFailed`.
    fn settle_render(&mut self, result: Result<RenderOutcome, RenderError>) -> FrameEnd {
        let frame = self.frames_rendered + 1;
        match result {
            Ok(outcome) => {
                if matches!(outcome, RenderOutcome::Presented { .. }) {
                    self.mark_presented();
                }
                self.frames_rendered = frame;
                if let Some(capture) = &mut self.capture {
                    capture.frame_rendered(frame, outcome);
                }
                FrameEnd::Completed
            }
            Err(error) => {
                if self.fatal_error.is_none() {
                    let error = anyhow::Error::new(error)
                        .context(format!("render failed at frame {frame}"));
                    log::error!("{error:#}");
                    self.fatal_error = Some(error);
                }
                FrameEnd::RenderFailed
            }
        }
    }

    /// Hands the drawn frame's sprite batches back to the extract scratch:
    /// the next frame's batches reuse their instance vectors.
    #[inline(always)]
    fn stage_recycle(&mut self, extract: &mut FrameExtract) {
        if let Some(scratch) = self.world.get_resource::<ExtractScratch>() {
            scratch.recycle(std::mem::take(&mut extract.sprites));
        }
    }

    /// Checks the device's stream (a lost one is rebuilt), sends the frame's
    /// audio commands, each sound's plays capped at its voice limit (the
    /// last ones kept), to the device or to the capture list, then moves
    /// waiting commands into the ring, every frame.
    #[inline(always)]
    fn stage_audio(&mut self) -> f32 {
        let audio_start = Instant::now();
        if let (Some(audio), Some(sounds)) =
            (&mut self.audio, self.world.get_resource::<SoundRegistry>())
        {
            audio.maintain(sounds);
        }
        let mut commands = self
            .world
            .get_resource_mut::<AudioCommands>()
            .map(AudioCommands::drain)
            .unwrap_or_default();
        if !commands.is_empty() {
            let sounds = self.world.get_resource::<SoundRegistry>();
            crate::audio::cap_plays(&mut commands, |handle| {
                sounds.map_or(tungsten_core::MAX_VOICES, |sounds| {
                    sounds.get_max_voices(handle)
                })
            });
            for cmd in commands {
                if let Some(audio) = &mut self.audio {
                    audio.send(cmd);
                } else if let Some(capture) = &mut self.audio_capture {
                    capture.push(cmd);
                }
            }
        }
        if let Some(audio) = &mut self.audio {
            audio.flush();
        }
        audio_start.elapsed().as_secs_f64() as f32 * 1000.0
    }

    /// Writes the frame's telemetry; the frame's system timings change
    /// places with the last frame's, whose entries the next frame reuses.
    #[inline(always)]
    fn stage_telemetry(&mut self, t: FrameStageTimings) {
        self.system_timings.truncate(t.systems);
        if let Some(ft) = self.world.get_resource_mut::<FrameTimings>() {
            ft.update_ms = t.update_ms;
            ft.extract_ms = t.extract_ms;
            ft.render_ms = t.render_ms;
            ft.render_acquire_ms = t.render_acquire_ms;
            ft.render_encode_ms = t.render_encode_ms;
            ft.render_encode_pre_acquire_ms = t.render_encode_pre_acquire_ms;
            ft.render_submit_present_ms = t.render_submit_present_ms;
            ft.audio_ms = t.audio_ms;
            ft.hot_reload_ms = t.hot_reload_ms;
            ft.flush_ms = t.flush_ms;
            ft.total_ms = t.total_ms;
            ft.interval_ms = t.interval_ms;
            ft.fixed_steps = t.fixed_steps;
            std::mem::swap(&mut ft.system_timings, &mut self.system_timings);
        }
    }

    /// The post stack the world's frame draws with ([`frame_post_stack`]),
    /// copied for the harness's `FrameDraw`.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) fn drawn_post_stack(&mut self) -> Vec<PostPass> {
        let empty = PostStack::default();
        frame_post_stack(&self.world, &empty, &mut self.transition_post_stack)
            .0
            .clone()
    }

    /// One frame, from the interval measurement through the perf log, in the
    /// order `DESIGN.md`'s frame loop lists. The window loop runs it on each
    /// redraw with [`FrameClock::Wall`], then paces; a headless caller runs it
    /// with a pinned dt. `inspect` sees the frame's extract between render and
    /// recycle.
    #[inline(always)]
    pub(crate) fn run_frame(
        &mut self,
        frame_start: Instant,
        clock: FrameClock,
        inspect: impl FnOnce(&FrameExtract),
    ) -> FrameEnd {
        let interval_ms =
            frame_interval_ms(self.prev_frame_start.replace(frame_start), frame_start);
        // The run's last frame: the level editor closes before its first
        // stage, so a save taken in it holds no room the editor opened.
        if self.world.has_resource::<Exiting>() {
            crate::level_editor::close_for_exit(&mut self.world);
        }
        self.stage_gamepads();
        self.apply_pending_display_request();

        self.stage_time(clock);
        // Before the update, so a screen built on the first frame after the
        // load has its theme (redo 7.11).
        self.apply_configured_theme();
        let (update_start, mut systems, fixed_steps, exit) = self.stage_update();
        if exit {
            return FrameEnd::ExitRequested;
        }
        if let Some(script) = self.script.as_mut() {
            script.after_update(&mut self.world);
        }
        self.stage_cursor();
        self.stage_post_update(&mut systems);
        let update_ms = update_start.elapsed().as_secs_f64() as f32 * 1000.0;

        let flush_ms = self.stage_flush_commands();
        self.stage_flush_events();
        let hot_reload_ms = self.stage_hot_reload();
        self.apply_pending_post_aa_request();

        // M57: the debug views' windows, from the previous frame's timings,
        // before the layout lays them out; counted in `extract` as it is.
        let views_start = Instant::now();
        crate::debug_views::update_with(&mut self.world, Some(&self.ui_paint));
        let views_ms = views_start.elapsed().as_secs_f64() as f32 * 1000.0;
        // Redo 7.2: a script's camera, hidden UI and captures.
        if let Some(script) = self.script.as_mut()
            && script.before_layout(&mut self.world, self.capture.as_mut())
        {
            self.ui_paint = PaintList::default();
            self.painted_at = None;
            self.revealed_at = None;
        }
        // M46: the UI layout, counted in `extract` (Q11).
        let ui_layout_ms = self.stage_ui_layout();
        let mut extract_out = self.stage_extract();
        let extract_ms = extract_out.extract_ms + ui_layout_ms + views_ms;

        let (render_out, end) = self.stage_render(&extract_out);
        if let Some(script) = self.script.as_mut() {
            script.after_render(&mut self.world, self.capture.as_mut());
        }
        inspect(&extract_out);
        self.stage_recycle(&mut extract_out);

        let audio_ms = self.stage_audio();

        if let Some(input) = self.world.get_resource_mut::<InputState>() {
            input.begin_frame();
        }

        let total_ms = frame_start.elapsed().as_secs_f64() as f32 * 1000.0;
        self.stage_telemetry(FrameStageTimings {
            update_ms,
            flush_ms,
            hot_reload_ms,
            extract_ms,
            render_ms: render_out.render_ms,
            render_acquire_ms: render_out.render_acquire_ms,
            render_encode_ms: render_out.render_encode_ms,
            render_encode_pre_acquire_ms: render_out.render_encode_pre_acquire_ms,
            render_submit_present_ms: render_out.render_submit_present_ms,
            audio_ms,
            total_ms,
            interval_ms,
            fixed_steps,
            systems,
        });

        if self.perf_log {
            log_perf_line(
                total_ms,
                interval_ms,
                update_ms,
                flush_ms,
                extract_ms,
                &render_out,
                audio_ms,
                hot_reload_ms,
            );
            if log::log_enabled!(log::Level::Debug)
                && let Some(ft) = self.world.get_resource::<FrameTimings>()
                && !ft.system_timings.is_empty()
            {
                log::debug!("{}", format_perf_systems_line(&ft.system_timings));
            }
            if log::log_enabled!(log::Level::Debug)
                && let Some(counts) = self.world.get_resource::<RenderCounts>()
            {
                log::debug!(
                    "counters: draw_calls={} upload_bytes={} text_renders={} sprite_batches={}",
                    counts.draw_calls,
                    counts.upload_bytes,
                    counts.text_renders,
                    counts.sprite_batches
                );
            }
            if log::log_enabled!(log::Level::Debug)
                && let Some(gpu) = self.world.get_resource::<GpuFrameTimings>()
            {
                // One line per timed frame read back this frame, naming the
                // frame it measured, up to three frames back (redo 7.3); none
                // on a frame that read none.
                for sample in &gpu.samples {
                    use std::fmt::Write as _;
                    let tag = format!("gpu_passes: from={}", sample.frame);
                    let mut line = format_perf_named_timings(&tag, &sample.passes);
                    let _ = write!(line, " render_span={:.2}ms", sample.render_ms);
                    log::debug!("{line}");
                }
            }
            if log::log_enabled!(log::Level::Debug)
                && let Some(buffers) = self.world.get_resource::<PhysicsBuffers>()
            {
                log::debug!("{}", format_perf_physics_line(buffers));
            }
            // The kit's chemistry this frame (the chemistry shock pass):
            // `scripts/perf_stats.py` reads it as counters, outside the digest.
            #[cfg(feature = "kit")]
            if log::log_enabled!(log::Level::Debug)
                && let Some(stats) = self.world.get_resource::<tungsten_kit::ChemistryStats>()
            {
                let frame = self.world.get_resource::<Time>().map_or(0, Time::frame);
                log::debug!("{}", stats.line(frame));
            }
        }

        self.settle_exit(end)
    }

    /// `D-180`: a frame that ran with [`Exiting`] was the run's last, unless
    /// its render failed; a [`request_exit`] since the last check makes the
    /// next frame the last.
    #[inline(always)]
    fn settle_exit(&mut self, end: FrameEnd) -> FrameEnd {
        if self.world.has_resource::<Exiting>() {
            return match end {
                FrameEnd::Completed => FrameEnd::Last,
                other => other,
            };
        }
        if self.world.remove_resource::<PendingExit>().is_some() {
            self.world.insert_resource(Exiting {
                reason: ExitReason::Requested,
            });
        }
        end
    }

    /// `D-180`: the close button's last frame, run at once from the event on
    /// the wall clock, so a minimized window that gets no redraw still
    /// saves; the run then ends whatever the frame returned. With no
    /// renderer yet, the run ends at once.
    fn close_with_last_frame(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_some() {
            if !self.world.has_resource::<Exiting>() {
                self.world.insert_resource(Exiting {
                    reason: ExitReason::CloseRequested,
                });
            }
            self.run_frame(Instant::now(), FrameClock::Wall, |_| {});
        }
        event_loop.exit();
    }

    #[inline(always)]
    fn stage_pacing(&mut self, event_loop: &ActiveEventLoop, frame_start: Instant) {
        match redraw_schedule(self.frame_budget, frame_start) {
            RedrawSchedule::Immediate => {
                self.redraw_deadline = None;
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
                event_loop.set_control_flow(ControlFlow::Wait);
            }
            // A redraw requested here would wake the loop at once and the
            // deadline would never be waited for; `about_to_wait` requests it.
            RedrawSchedule::At(deadline) => {
                self.redraw_deadline = Some(deadline);
                event_loop.set_control_flow(ControlFlow::WaitUntil(deadline));
            }
        }
    }

    #[inline(always)]
    fn stage_smoke_exit(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(remaining) = self.smoke_frames_remaining.as_mut() {
            *remaining = remaining.saturating_sub(1);
            if *remaining == 0 {
                log::info!("TUNGSTEN_SMOKE_FRAMES reached; exiting cleanly");
                event_loop.exit();
            }
        }
    }
}

/// When the frame loop asks for its next redraw once a frame has ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RedrawSchedule {
    /// Request it at frame end.
    Immediate,
    /// Leave it to `about_to_wait`, which requests it once this instant has passed.
    At(Instant),
}

fn redraw_schedule(frame_budget: Option<Duration>, frame_start: Instant) -> RedrawSchedule {
    match frame_budget {
        Some(budget) => RedrawSchedule::At(frame_start + budget),
        None => RedrawSchedule::Immediate,
    }
}

/// Milliseconds from the previous frame's start to this frame's start;
/// `None` on the first frame.
fn frame_interval_ms(prev_frame_start: Option<Instant>, frame_start: Instant) -> Option<f32> {
    prev_frame_start.map(|prev| frame_start.duration_since(prev).as_secs_f64() as f32 * 1000.0)
}

/// The manifests whose edit reloads the manifest graph: the composition roots
/// (`D-052`) when the app declared any, else the manifest given to
/// `enable_hot_reload`.
fn manifest_reload_roots(roots: &[PathBuf], manifest_path: Option<&Path>) -> Vec<PathBuf> {
    if roots.is_empty() {
        manifest_path.map(Path::to_path_buf).into_iter().collect()
    } else {
        roots.to_vec()
    }
}

/// `Transform` in a save.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SavedTransform {
    position: [f32; 2],
    rotation: f32,
    scale: [f32; 2],
}

impl From<&Transform> for SavedTransform {
    fn from(transform: &Transform) -> Self {
        Self {
            position: transform.position.to_array(),
            rotation: transform.rotation,
            scale: transform.scale.to_array(),
        }
    }
}

impl From<SavedTransform> for Transform {
    fn from(saved: SavedTransform) -> Self {
        Self {
            position: saved.position.into(),
            rotation: saved.rotation,
            scale: saved.scale.into(),
        }
    }
}

/// A body's transform as a save holds it: at its `Position`, not the point
/// the frame drew between its last two steps, which a load cannot draw
/// again (`D-033`); its rotation and scale as they are. An entity without
/// a `Position` saves its transform as it is.
fn body_transform(world: &World, entity: Option<Entity>, live: &Transform) -> Option<Transform> {
    let &Position(at) = world.get::<Position>(entity?)?;
    (live.position != at).then_some(Transform {
        position: at,
        ..*live
    })
}

/// `Visibility` in a save: whether it is drawn.
#[derive(Serialize, Deserialize)]
struct SavedVisibility(bool);

impl From<&Visibility> for SavedVisibility {
    fn from(visibility: &Visibility) -> Self {
        Self(visibility.visible)
    }
}

impl From<SavedVisibility> for Visibility {
    fn from(saved: SavedVisibility) -> Self {
        Self { visible: saved.0 }
    }
}

fn is_reload_root(canon: &Path, reload_roots: &[PathBuf]) -> bool {
    reload_roots
        .iter()
        .any(|root| root.canonicalize().unwrap_or_else(|_| root.clone()) == canon)
}

/// What a changed asset file reloads as, by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReloadKind {
    Image,
    /// An Aseprite file (redo 8.3).
    Aseprite,
    Json,
    Font,
    Sound,
    Tilemap,
    Shader,
}

/// The kind a changed file at `path` reloads as, by its extension in any
/// case (`hero.PNG` as `hero.png`); `None` for any other.
fn reload_kind(path: &Path) -> Option<ReloadKind> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    Some(match ext.as_str() {
        "png" | "jpg" | "jpeg" => ReloadKind::Image,
        "aseprite" | "ase" => ReloadKind::Aseprite,
        "json" => ReloadKind::Json,
        "ttf" | "otf" => ReloadKind::Font,
        "wav" | "ogg" | "mp3" | "aac" | "m4a" => ReloadKind::Sound,
        "tmj" => ReloadKind::Tilemap,
        "wgsl" => ReloadKind::Shader,
        _ => return None,
    })
}

/// True when the canonical path `canon` names the action map's own file,
/// not just any file called `input.json` (`D-123`).
fn is_action_map(canon: &Path, input_map_path: &Path) -> bool {
    input_map_path
        .canonicalize()
        .unwrap_or_else(|_| input_map_path.to_path_buf())
        == canon
}

/// Whether `input` is a press, not an OS repeat, of a key or button in
/// `bindings`.
pub(crate) fn presses(bindings: &[Binding], input: RawInput) -> bool {
    match input {
        RawInput::Key {
            code,
            pressed: true,
            repeat: false,
            ..
        } => bindings.contains(&Binding::Key { code }),
        RawInput::MouseButton {
            button,
            pressed: true,
            ..
        } => bindings.contains(&Binding::Mouse { button }),
        _ => false,
    }
}

/// Simulated seconds for a frame that starts `elapsed` after the previous
/// one.
///
/// Smoke mode (`TUNGSTEN_SMOKE_FRAMES` set) pins dt to 60 Hz so physics,
/// particles, tweens and scene animation produce frame-accurate deterministic
/// output. Wall-clock dt varies with CPU load and makes visual-regression
/// captures drift between runs on the same binary. The capture path used by
/// `visual_regression.rs` (smoke frames + capture frame env vars) is the
/// canonical consumer. A normal frame gets the elapsed time, capped at
/// [`MAX_DT_SECS`].
fn frame_dt_secs(elapsed: Duration, smoke: bool) -> f32 {
    if smoke {
        SMOKE_MODE_FIXED_DT_SECS
    } else {
        elapsed.as_secs_f32().min(MAX_DT_SECS)
    }
}

/// The frame's debug draw as quads and lines. Under the isometric view
/// (redo 8.12) each ground point draws at its view point
/// ([`drain_through_the_view`]).
#[inline(always)]
fn drain_debug_draw(world: &mut World) -> (Vec<QuadInstance>, Vec<DebugLineInstance>) {
    let mut debug_quads: Vec<QuadInstance> = Vec::new();
    let mut debug_lines: Vec<DebugLineInstance> = Vec::new();
    let iso = Orientation::of(world).is_isometric();
    if let Some(dd) = world.get_resource_mut::<DebugDraw>() {
        if iso {
            for cmd in dd.drain() {
                drain_through_the_view(&mut debug_lines, &cmd);
            }
            return (debug_quads, debug_lines);
        }
        for cmd in dd.drain() {
            match cmd.shape {
                DebugShape::Aabb { min, max } => {
                    expand_aabb(&mut debug_quads, min, max, cmd.color, cmd.thickness);
                }
                DebugShape::Circle {
                    center,
                    radius,
                    segments,
                } => {
                    expand_circle(
                        &mut debug_lines,
                        center,
                        radius,
                        segments,
                        cmd.color,
                        cmd.thickness,
                        |point| point,
                    );
                }
                DebugShape::Line { a, b } => {
                    debug_lines.push(DebugLineInstance {
                        a: a.to_array(),
                        b: b.to_array(),
                        thickness: cmd.thickness,
                        _pad: 0.0,
                        color: cmd.color,
                    });
                }
            }
        }
    }
    (debug_quads, debug_lines)
}

/// One debug command under the isometric view, its ground points drawn at
/// their view points ([`Orientation::to_view`]): an AABB as the four lines
/// of its diamond, a circle as its polyline's converted points, a line
/// between its converted ends.
fn drain_through_the_view(out: &mut Vec<DebugLineInstance>, cmd: &DebugCommand) {
    const ISO: Orientation = Orientation::Isometric;
    let mut line = |a: glam::Vec2, b: glam::Vec2| {
        out.push(DebugLineInstance {
            a: ISO.to_view(a).to_array(),
            b: ISO.to_view(b).to_array(),
            thickness: cmd.thickness,
            _pad: 0.0,
            color: cmd.color,
        });
    };
    match cmd.shape {
        DebugShape::Aabb { min, max } => {
            let corners = [
                min,
                glam::Vec2::new(max.x, min.y),
                max,
                glam::Vec2::new(min.x, max.y),
            ];
            for (i, &corner) in corners.iter().enumerate() {
                line(corner, corners[(i + 1) % corners.len()]);
            }
        }
        DebugShape::Circle {
            center,
            radius,
            segments,
        } => expand_circle(
            out,
            center,
            radius,
            segments,
            cmd.color,
            cmd.thickness,
            |point| ISO.to_view(point),
        ),
        DebugShape::Line { a, b } => line(a, b),
    }
}

/// The `startup:` line (redo 7.9): every [`StartupTimings`] field in its
/// order, milliseconds with two decimals, `n/a` for one not measured.
fn format_startup_line(timings: &StartupTimings) -> String {
    let ms = |value: f64| format!("{value:.2}ms");
    let measured = |value: Option<f64>| value.map_or_else(|| "n/a".to_string(), ms);
    format!(
        "startup: window={} renderer={} boot={} load={} sprites={} sounds={} pack={} startup={} audio={} first_frame={} loaded={} boot_frames={} slice_max={}",
        ms(timings.window),
        ms(timings.renderer),
        ms(timings.boot),
        ms(timings.load),
        measured(timings.sprites),
        measured(timings.sounds),
        measured(timings.pack),
        ms(timings.startup),
        ms(timings.audio),
        measured(timings.first_frame),
        ms(timings.loaded),
        timings.boot_frames,
        ms(timings.slice_max),
    )
}

#[inline(always)]
#[allow(clippy::too_many_arguments)] // One value per field of the line.
fn log_perf_line(
    total_ms: f32,
    interval_ms: Option<f32>,
    update_ms: f32,
    flush_ms: f32,
    extract_ms: f32,
    render_out: &FrameRenderOut,
    audio_ms: f32,
    hot_reload_ms: f32,
) {
    let gpu_for_log = render_out
        .gpu_frame_ms
        .map_or_else(|| "n/a".to_string(), |ms| format!("{ms:.2}ms"));
    // The first frame has no previous frame start.
    let interval_for_log = interval_ms.map_or_else(|| "n/a".to_string(), |ms| format!("{ms:.2}ms"));
    log::debug!(
        "frame: total={:.2}ms interval={} update={:.2}ms flush={:.2}ms extract={:.2}ms render={:.2}ms render_acquire={:.2}ms render_encode={:.2}ms render_encode_pre_acquire={:.2}ms render_submit_present={:.2}ms gpu={} audio={:.2}ms hot_reload={:.2}ms",
        total_ms,
        interval_for_log,
        update_ms,
        flush_ms,
        extract_ms,
        render_out.render_ms,
        render_out.render_acquire_ms,
        render_out.render_encode_ms,
        render_out.render_encode_pre_acquire_ms,
        render_out.render_submit_present_ms,
        gpu_for_log,
        audio_ms,
        hot_reload_ms
    );
}

/// Writes the frame's `timed`-th system timing over the entry a frame
/// before left there, rewriting its name only where it differs, and pushes
/// one past the end (debug-pass): a warm frame allocates nothing.
fn write_timing(timings: &mut Vec<(String, f32)>, timed: &mut usize, name: &str, ms: f32) {
    match timings.get_mut(*timed) {
        Some(entry) => {
            if entry.0 != name {
                entry.0.clear();
                entry.0.push_str(name);
            }
            entry.1 = ms;
        }
        None => timings.push((name.to_owned(), ms)),
    }
    *timed += 1;
}

/// Per-system companion to the `frame:` perf line, in registration order.
/// Whitespace and `=` in names become `_` so `scripts/perf_stats.py` can
/// split `name=ms` tokens on whitespace.
fn format_perf_systems_line(system_timings: &[(String, f32)]) -> String {
    format_perf_named_timings("systems:", system_timings)
}

fn format_perf_named_timings(tag: &str, system_timings: &[(String, f32)]) -> String {
    use std::fmt::Write as _;

    let mut line = String::from(tag);
    for (name, ms) in system_timings {
        line.push(' ');
        line.extend(name.chars().map(|c| {
            if c.is_whitespace() || c == '=' {
                '_'
            } else {
                c
            }
        }));
        let _ = write!(line, "={ms:.2}ms");
    }
    line
}

/// Physics companion to the `frame:` perf line: last step's proxy, dynamic
/// and sleeping body counts plus the final substep's pairs and contacts.
/// `scripts/perf_stats.py` checks `sleeping` against the physics rows'
/// guard and hashes the line into the workload digest.
fn format_perf_physics_line(buffers: &PhysicsBuffers) -> String {
    format!(
        "physics: proxies={} dynamic={} sleeping={} pairs={} contacts={}",
        buffers.proxy_count(),
        buffers.dynamic_count(),
        buffers.sleeping_count(),
        buffers.pair_count(),
        buffers.contact_count()
    )
}

/// The path variable `name` names, when it is set and not empty: the check
/// or describe file, a script and its report.
fn env_path(env: Env<'_>, name: &str) -> Option<PathBuf> {
    env(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// `TUNGSTEN_SMOKE_FRAMES` as a frame count above zero: smoke mode.
fn smoke_frames(env: Env<'_>) -> Option<u32> {
    env("TUNGSTEN_SMOKE_FRAMES")
        .and_then(|value| value.to_str()?.parse::<u32>().ok())
        .filter(|n| *n > 0)
}

/// `Time` with the `time` section's step, bound and interpolation; the
/// section is validated first, so the setters do not panic.
fn time_from_config(config: &TimeConfig) -> Time {
    let mut time = Time::new();
    time.set_fixed_step(1.0 / config.fixed_step_hz as f32);
    time.set_max_steps_per_frame(config.max_steps_per_frame);
    time.set_interpolate(config.interpolate);
    time
}

/// A `logging.level` set in code that names no level; `Config::load`
/// rejects the same value read from the file (`D-119`).
fn invalid_logging_level(level: &str) -> Option<ConfigError> {
    level
        .parse::<LevelFilter>()
        .is_err()
        .then(|| ConfigError::InvalidValue {
            path: String::new(),
            field: "logging.level",
            value: level.to_string(),
            expected: "one of: off, error, warn, info, debug, trace",
        })
}

/// D-008: missing `input.json` uses defaults; parse/IO errors are fatal.
/// The player's bindings at `user_layer` go over it and never fail
/// (`D-159`); without one nothing persists.
pub(crate) fn load_action_map_at_startup(
    path: &Path,
    user_layer: Option<&Path>,
) -> anyhow::Result<ActionMap> {
    let shipped = match ActionMap::load(path) {
        Ok(loaded) => {
            log::info!("Loaded action map from '{}'", path.display());
            ActionMap::merged_with_defaults(loaded)
        }
        Err(err) if err.is_not_found() => {
            log::info!(
                "Action map '{}' not found; using engine defaults",
                path.display()
            );
            ActionMap::default_map()
        }
        Err(err) => return Err(err.into()),
    };
    let mut map = shipped.with_user_layer(user_layer);
    for warning in map.take_load_warnings() {
        log::warn!(target: "tungsten_core::input", "{warning}");
    }
    Ok(map)
}

pub(crate) fn resolve_startup_display(config: &Config) -> DisplayState {
    let mut resolved = config.display.resolve(&config.window, &config.render);
    if let Some((w, h)) = parse_capture_resolution() {
        resolved.resolution.width = w;
        resolved.resolution.height = h;
    }
    match resolved.validate() {
        Ok(()) => resolved,
        Err(err) => {
            log::warn!("Resolved display settings are invalid ({err}); using engine defaults");
            DisplayState::default()
        }
    }
}

/// Parse `TUNGSTEN_CAPTURE_RESOLUTION=WxH`.
fn parse_capture_resolution() -> Option<(u32, u32)> {
    let raw = std::env::var("TUNGSTEN_CAPTURE_RESOLUTION").ok()?;
    let (w, h) = raw.split_once('x')?;
    let w: u32 = w.trim().parse().ok()?;
    let h: u32 = h.trim().parse().ok()?;
    if w == 0 || h == 0 {
        return None;
    }
    Some((w, h))
}

/// Expand AABB outline into interior edge quads.
fn expand_aabb(
    out: &mut Vec<QuadInstance>,
    min: glam::Vec2,
    max: glam::Vec2,
    color: [f32; 4],
    thickness: f32,
) {
    let t = thickness.max(0.0);
    let w = (max.x - min.x).max(0.0);
    let h = (max.y - min.y).max(0.0);
    out.push(QuadInstance {
        position: [min.x, min.y],
        size: [w, t],
        color,
    });
    out.push(QuadInstance {
        position: [min.x, (max.y - t).max(min.y)],
        size: [w, t],
        color,
    });
    out.push(QuadInstance {
        position: [min.x, min.y],
        size: [t, h],
        color,
    });
    out.push(QuadInstance {
        position: [(max.x - t).max(min.x), min.y],
        size: [t, h],
        color,
    });
}

/// Expand circle into closed polyline; degenerate inputs emit nothing. Each
/// point is drawn at `place` of it: itself in the plain view, its view
/// point under the isometric one.
fn expand_circle(
    out: &mut Vec<DebugLineInstance>,
    center: glam::Vec2,
    radius: f32,
    segments: u16,
    color: [f32; 4],
    thickness: f32,
    place: impl Fn(glam::Vec2) -> glam::Vec2,
) {
    if radius <= 0.0 || segments == 0 {
        return;
    }
    let two_pi = std::f32::consts::TAU;
    let step = two_pi / f32::from(segments);
    let mut prev = place(center + glam::Vec2::new(radius, 0.0));
    for i in 1..=segments {
        let t = f32::from(i) * step;
        let (sin, cos) = t.sin_cos();
        let next = place(center + glam::Vec2::new(cos * radius, sin * radius));
        out.push(DebugLineInstance {
            a: prev.to_array(),
            b: next.to_array(),
            thickness,
            _pad: 0.0,
            color,
        });
        prev = next;
    }
}

fn apply_window_fullscreen(window: &Window, mode: DisplayMode) {
    match mode {
        DisplayMode::Windowed => window.set_fullscreen(None),
        DisplayMode::BorderlessFullscreen => {
            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
        }
        DisplayMode::ExclusiveFullscreen => {
            unreachable!("exclusive mode is downgraded before apply")
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let requested_display = self
            .world
            .get_resource::<DisplayState>()
            .copied()
            .unwrap_or_default();
        let attrs = Window::default_attributes()
            .with_title(&self.config.window.title)
            .with_inner_size(winit::dpi::PhysicalSize::new(
                requested_display.resolution.width,
                requested_display.resolution.height,
            ));

        let window_start = Instant::now();
        let window = match event_loop.create_window(attrs) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                log::error!("Failed to create window: {e}");
                self.fatal_error = Some(anyhow::anyhow!("Failed to create window: {e}"));
                event_loop.exit();
                return;
            }
        };

        let startup_mode = runtime_display_mode(requested_display.display_mode);
        if startup_mode != requested_display.display_mode {
            log::warn!(
                "Display mode '{}' is not supported at runtime yet; downgrading to '{}'",
                requested_display.display_mode.as_str(),
                startup_mode.as_str()
            );
        }
        apply_window_fullscreen(&window, startup_mode);
        let initial_inner_size = window.inner_size();
        input_bridge::apply_scale_factor(&mut self.world, window.scale_factor());
        set_monitor(&mut self.world, read_monitor(&window));
        self.startup_clock.timings.window = ms_since(window_start);
        let renderer_start = Instant::now();

        let mut render_config = self.config.render.clone();
        let startup_state = DisplayState {
            display_mode: startup_mode,
            ..requested_display
        };
        render_config.present_mode = startup_state.present_mode;
        render_config.max_frame_latency = startup_state.max_frame_latency;

        match Renderer::new(window.clone(), &render_config, startup_state.vsync) {
            Ok(mut renderer) => {
                // First, before any manifest font: a manifest face with its
                // ID replaces it, and every start registers faces in one
                // order (D-116, D-123).
                crate::engine_font::register(&mut renderer);
                if self.perf_log {
                    log::debug!(
                        "backend: {} adapter: {} present_mode: {} max_frame_latency: {} timestamp_query: {}",
                        renderer.gpu_timings.backend.as_deref().unwrap_or("unknown"),
                        renderer
                            .gpu_timings
                            .adapter_name
                            .as_deref()
                            .unwrap_or("unknown"),
                        renderer
                            .gpu_timings
                            .present_mode
                            .as_deref()
                            .unwrap_or("unknown"),
                        renderer.gpu_timings.max_frame_latency.unwrap_or(0),
                        renderer.timestamp_support
                    );
                }
                if let Some(gpu) = self.world.get_resource_mut::<GpuFrameTimings>() {
                    *gpu = renderer.gpu_timings.clone();
                }
                sync_display_state_and_telemetry(
                    &mut self.world,
                    startup_state,
                    renderer.gpu_timings.present_mode.clone(),
                );
                sync_window_resolution(
                    &mut self.world,
                    initial_inner_size.width,
                    initial_inner_size.height,
                    renderer.gpu_timings.present_mode.clone(),
                );
                self.renderer = Some(renderer);
            }
            Err(e) => {
                log::error!("Failed to initialize renderer: {e}");
                self.fatal_error = Some(anyhow::anyhow!("Failed to initialize renderer: {e}"));
                event_loop.exit();
                return;
            }
        }

        self.window = Some(window);
        self.startup_clock.timings.renderer = ms_since(renderer_start);

        // D-052: merge manifests before user startup; duplicate IDs halt boot.
        // Redo 7.9: the merged graph loads as a plan, in slices behind boot
        // frames, its boot group first on pages of its own.
        let merge_start = Instant::now();
        let plan = if self.manifest_roots.is_empty() {
            None
        } else {
            match ResolvedManifest::load_and_merge_many(&self.manifest_roots) {
                Ok(merged) => Some(LoadPlan::new(merged, &mut self.world)),
                Err(e) => {
                    self.fail_boot(event_loop, e.into());
                    return;
                }
            }
        };
        let merge_ms = ms_since(merge_start);
        let boot_start = Instant::now();
        let assets = match (&plan, &mut self.renderer) {
            (Some(plan), Some(renderer)) => {
                match asset_loader::load_boot_group(
                    plan.manifest(),
                    renderer,
                    &mut TextureHandles::new(),
                ) {
                    Ok(assets) => assets,
                    Err(e) => {
                        self.fail_boot(event_loop, e);
                        return;
                    }
                }
            }
            _ => BootAssets::default(),
        };
        self.startup_clock.timings.boot = ms_since(boot_start);
        let hold = plan
            .as_ref()
            .map_or(Duration::ZERO, |plan| self.boot_hold(&plan.manifest().boot));
        self.boot = Some(Boot {
            plan,
            assets,
            pacer: BootPacer::holding(hold),
            merge_ms,
        });
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        match event {
            // A redraw or a second close after the last frame runs nothing.
            WindowEvent::CloseRequested | WindowEvent::RedrawRequested if event_loop.exiting() => {}
            // Redo 7.9: a close while booting ends the run at once, with no
            // last frame, since nothing it would save has loaded.
            WindowEvent::CloseRequested if self.boot.is_some() => event_loop.exit(),
            WindowEvent::CloseRequested => self.close_with_last_frame(event_loop),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
                let actual_present_mode = self
                    .renderer
                    .as_ref()
                    .and_then(|renderer| renderer.gpu_timings.present_mode.clone());
                sync_window_resolution(
                    &mut self.world,
                    size.width,
                    size.height,
                    actual_present_mode,
                );
                // A Wayland surface learns its output late (`D-184`).
                if !self.world.has_resource::<tungsten_core::MonitorInfo>() {
                    self.refresh_monitor();
                }
            }
            WindowEvent::Moved(_) => self.refresh_monitor(),
            // Smoke runs drop the window's input, so a resting pointer cannot
            // hover a pixel fixture; focus, resize and scale still apply
            // (`D-149`).
            // Boot frames drop it too (redo 7.9).
            WindowEvent::KeyboardInput { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::CursorMoved { .. }
            | WindowEvent::CursorLeft { .. }
            | WindowEvent::MouseWheel { .. }
                if self.drops_window_input() => {}
            // A script run drops the window's input as smoke does, and its
            // focus loss, so a game that pauses unfocused plays on.
            WindowEvent::Focused(false) if self.script.is_some() => {}
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } => {
                // The text a press typed follows it only when the press
                // reached the input (redo 8.1).
                let pressed = input_bridge::apply_key(
                    &mut self.world,
                    event.physical_key,
                    event.state,
                    event.repeat,
                    is_synthetic,
                );
                if pressed && let Some(text) = event.text.as_deref() {
                    input_bridge::apply_text(&mut self.world, text);
                }
            }
            WindowEvent::Focused(focused) => input_bridge::apply_focus(&mut self.world, focused),
            WindowEvent::ModifiersChanged(modifiers) => {
                input_bridge::apply_modifiers(&mut self.world, modifiers.state());
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let btn = input_bridge::translate_mouse_button(button);
                if let Some(input) = self.world.get_resource_mut::<InputState>() {
                    match state {
                        ElementState::Pressed => input.mouse_down(btn),
                        ElementState::Released => input.mouse_up(btn),
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                if let Some(input) = self.world.get_resource_mut::<InputState>() {
                    input.update_cursor_position(position.x as f32, position.y as f32);
                }
            }
            WindowEvent::CursorLeft { .. } => input_bridge::apply_pointer_left(&mut self.world),
            WindowEvent::MouseWheel { delta, .. } => {
                if let Some(input) = self.world.get_resource_mut::<InputState>() {
                    match delta {
                        MouseScrollDelta::LineDelta(x, y) => input.add_scroll_line_delta(x, y),
                        MouseScrollDelta::PixelDelta(delta) => {
                            input.add_scroll_pixel_delta(delta.x as f32, delta.y as f32);
                        }
                    }
                }
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                input_bridge::apply_scale_factor(&mut self.world, scale_factor);
                self.refresh_monitor();
            }
            WindowEvent::RedrawRequested if self.boot.is_some() => {
                if let Err(e) = self.boot_redraw(&mut Instant::now) {
                    self.fail_boot(event_loop, e);
                    return;
                }
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => {
                let frame_start = Instant::now();
                // A script run's dt is pinned at 60 Hz, as smoke's is.
                let clock = if self.script.is_some() {
                    FrameClock::Pinned(SMOKE_MODE_FIXED_DT_SECS)
                } else {
                    FrameClock::Wall
                };
                match self.run_frame(frame_start, clock, |_| {}) {
                    // The script's last frame or `exit` ends the run.
                    FrameEnd::Completed
                        if self
                            .script
                            .as_ref()
                            .is_some_and(|script| script.ended().is_some()) =>
                    {
                        event_loop.exit();
                        return;
                    }
                    FrameEnd::Completed => {}
                    // A failed render ends the run at once; `App::run`
                    // returns its error. The last frame has presented.
                    FrameEnd::ExitRequested | FrameEnd::RenderFailed | FrameEnd::Last => {
                        event_loop.exit();
                        return;
                    }
                }

                self.stage_pacing(event_loop, frame_start);
                self.stage_smoke_exit(event_loop);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let Some(deadline) = self.redraw_deadline else {
            return;
        };
        // Woken early by another event: `WaitUntil` from `stage_pacing` still stands.
        if Instant::now() < deadline {
            return;
        }
        self.redraw_deadline = None;
        if let Some(window) = &self.window {
            window.request_redraw();
        }
        // The pending redraw wakes the loop; the next frame sets its own pacing.
        event_loop.set_control_flow(ControlFlow::Wait);
    }
}

#[cfg(test)]
#[path = "tests/app.rs"]
mod tests;
