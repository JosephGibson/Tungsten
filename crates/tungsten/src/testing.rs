//! Headless test harness (`D-110`): steps an [`App`] through the frame body
//! the window loop runs, with no window, renderer, audio device or watcher.
//!
//! Compiled under the umbrella's `testing` feature, off by default. A game
//! turns it on for its tests only:
//!
//! ```toml
//! [dev-dependencies]
//! tungsten = { workspace = true, features = ["testing"] }
//! ```
//!
//! Each frame [`Harness::step`] runs has every stage of a window frame, in
//! the same order: the schedule's stages (`Startup` once, `PreUpdate`,
//! `FixedUpdate`, `Update`, `PostUpdate`), the command flush, event
//! rotation, extract and audio. Render draws nothing: [`Harness::draw`]
//! holds what the frame would have drawn and [`Harness::audio`] what it would
//! have played. Input goes in between steps, as winit events do between
//! redraws; [`Harness::tap_action`] presses for one frame. Every audio
//! command of the frames stepped also lands in a log, which
//! [`Harness::plays`], [`Harness::stops`], [`Harness::voice_volumes`] and
//! [`Harness::master_volumes`] read until [`Harness::clear_audio_log`]. The
//! startup hook does not run and no manifest loads at
//! startup, since both need the renderer; [`Harness::load_manifest`] loads
//! a manifest's headless sections, and the rest seeds through
//! [`Harness::world_mut`].
//!
//! The harness's dt is the real clock's: each frame advances
//! [`Time`](tungsten_core::Time) by it, and systems read it through `Time`,
//! times the scale and zero while paused. Pause or scale the game clock
//! through [`Harness::world_mut`], as a game does through its `World`.
//!
//! A counter guard ([`CounterGuard`]) pins a window's allocations, ECS
//! counts and sprite batches, so a test fails when a change adds work.
//! [`art_pages`] packs a manifest's art without a GPU, for a test that
//! holds it to a limit.

#![deny(missing_docs)]

use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

use tungsten_core::assets::SoundRegistry;
use tungsten_core::assets::{FilterMode, ResolvedManifest, RoomRegistry, TextureHandle};
use tungsten_core::post::PostPass;
use tungsten_core::script::{Ending, Report, Script};
use tungsten_core::ui::PaintList;
use tungsten_core::{
    AssetRegistry, AudioCommand, Binding, EventQueue, InputState, MaterialRegistry, Voice, World,
};
use tungsten_render::sprite::PageKind;
use tungsten_render::{
    DebugLineInstance, GpuLight, LightUbo, MeshParticleBatch, QuadInstance, SpriteBatch,
    TextSection, WorldLabelRun,
};

use crate::app::{App, ExitReason, Exiting, FrameClock, FrameEnd, FrameExtract, WindowSize};
use crate::asset_loader;
use crate::input_bridge;
use crate::script::ScriptRunner;

mod guard;
mod ui;

pub use guard::{Allocations, CounterGuard, CountingAlloc, allocations};
pub use ui::UiHarness;

/// The dt each frame gets until [`Harness::set_dt`] changes it: 60 Hz, as
/// smoke mode pins it.
const DEFAULT_DT_SECS: f32 = 1.0 / 60.0;

/// Runs an [`App`]'s frames one call at a time, with a pinned dt and no
/// window.
pub struct Harness {
    app: App,
    dt: f32,
    draw: Option<FrameDraw>,
    audio: Vec<AudioCommand>,
    /// Every audio command of the frames stepped while not counting, since
    /// the last [`clear_audio_log`](Self::clear_audio_log).
    audio_log: Vec<AudioCommand>,
    frames: u64,
    exit_requested: bool,
    /// Whether [`step`](Self::step) only counts the sprite channel
    /// ([`CounterGuard`]) instead of copying the frame's draw.
    count_only: bool,
    /// The last counted frame's sprite batches and instances.
    sprite_counts: (u64, u64),
    next_texture_handle: u32,
}

impl Harness {
    /// Wraps `app` with its schedule resolved, as [`App::run`] does.
    /// Nothing else from startup happens: no window, renderer, audio device,
    /// watcher, startup hook or manifest roots. The `Startup` stage runs on
    /// the first step.
    ///
    /// # Panics
    ///
    /// When the schedule does not resolve: an unknown name, a duplicate or
    /// a cycle, as `App::run` would fail.
    #[must_use]
    pub fn new(mut app: App) -> Self {
        app.resolve_schedule()
            .unwrap_or_else(|err| panic!("Harness::new: {err}"));
        Self {
            app,
            dt: DEFAULT_DT_SECS,
            draw: None,
            audio: Vec::new(),
            audio_log: Vec::new(),
            frames: 0,
            exit_requested: false,
            count_only: false,
            sprite_counts: (0, 0),
            next_texture_handle: 0,
        }
    }

    /// A texture handle to register sprites on headless, as a renderer's
    /// [`allocate_texture_handle`](tungsten_render::Renderer::allocate_texture_handle)
    /// gives one: the harness's own counter from 0, with no texture behind
    /// it, since no renderer runs (`D-048`). Sprites registered on one
    /// handle share a batch, as on one atlas page.
    pub fn allocate_texture_handle(&mut self) -> TextureHandle {
        let handle = TextureHandle(self.next_texture_handle);
        self.next_texture_handle += 1;
        handle
    }

    /// Loads the manifest at `path` without the renderer: first every
    /// sprite name it names, sheet frames included, interned in sorted
    /// order as a window's load interns them, then the reserved
    /// `engine_white` after them, so a load-time sprite check (an ability's
    /// `icon`, a prefab's sprite and `variants`) passes headless, with the
    /// anchor, points and boxes of each sprite that has boxes or points
    /// noted ([`AssetRegistry::note_sprite_shape`]), so a prefab's `box` and
    /// `"sprite"` points read them (redo 8.3); then its
    /// animations, UI themes, sounds, tilemaps and particle configs, in the
    /// order a window's startup loads them; each `materials` entry's
    /// metadata (its ID, source manifest, shader ID and uniform defaults) in
    /// the `MaterialRegistry`, with no upload, then the stock glow's and,
    /// unless the manifest declares it, the engine's `damage_flash`, so a kit
    /// `HitFlash` finds it headless; then the physics layer and material
    /// names and, when it has rooms or tilesets, a fresh `RoomRegistry` with
    /// each tileset and then each room, sorted, as a window's load registers
    /// them, so a test spawns a manifest room; then the prefabs and data
    /// entries in two phases, every ID checked
    /// ([`load_prefabs`](asset_loader::load_prefabs)).
    /// What needs the renderer is skipped: the sprites themselves, none
    /// registered (no size, no texture; [`note_sprite_sizes`](Self::note_sprite_sizes)
    /// notes their sizes, [`register_sprites`](Self::register_sprites)
    /// registers them to draw), fonts, shaders and particle meshes. A manifest
    /// that fails to load is the error the loader gives.
    ///
    /// Call it after the plugins are built, as the window's startup does,
    /// so the prefabs check against every registered component and data
    /// kind.
    pub fn load_manifest(&mut self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let manifest = ResolvedManifest::load(path)?;
        let world = self.app.world_mut();
        if let Some(assets) = world.get_resource_mut::<AssetRegistry>() {
            assets.intern_sprites(manifest.sprites.keys().map(String::as_str));
            // The reserved white texel after the manifest's names, as a
            // window's load interns it, so a prefab may name it.
            assets.intern_sprite(asset_loader::ENGINE_WHITE);
            // Each sprite's anchor, points and boxes before the prefabs
            // check a `box` and read `"sprite"` points, as a window's load
            // has them registered by then (redo 8.3); a sprite with neither
            // goes unnoted, so nothing else reads differently.
            for (id, sprite) in &manifest.sprites {
                if !sprite.boxes.is_empty() || !sprite.points.is_empty() {
                    assets.note_sprite_shape(
                        id,
                        sprite.anchor,
                        sprite.points.clone(),
                        sprite.boxes.clone(),
                    );
                }
            }
        }
        asset_loader::load_animations(&manifest, world)?;
        asset_loader::load_ui_themes(&manifest, world)?;
        asset_loader::load_ui_screens(&manifest, world)?;
        let mut materials = world
            .remove_resource::<MaterialRegistry>()
            .unwrap_or_default();
        let mut ids: Vec<&String> = manifest.materials.keys().collect();
        ids.sort();
        for id in ids {
            let material = &manifest.materials[id];
            materials.allocate(
                id,
                material.source_manifest.clone(),
                material.shader.clone(),
                material.uniform_defaults,
            );
        }
        // The reserved stock glow after the manifest's, then the hit flash,
        // as a load gives them.
        asset_loader::allocate_engine_glow(&mut materials);
        asset_loader::allocate_hit_flash(&manifest, &mut materials);
        world.insert_resource(materials);
        asset_loader::allocate_post_effects(&manifest, world);
        asset_loader::load_sounds(&manifest, world)?;
        asset_loader::load_tilemaps(&manifest, world)?;
        asset_loader::load_particles(&manifest, world)?;
        asset_loader::load_physics_names(&manifest, world);
        if asset_loader::room::has_rooms(&manifest) {
            world.insert_resource(RoomRegistry::new());
            for id in asset_loader::sorted_keys(&manifest.tilesets) {
                asset_loader::room::load_tileset_unit(&manifest, id, world)?;
            }
            for id in asset_loader::sorted_keys(&manifest.rooms) {
                asset_loader::room::load_room_unit(&manifest, id, world)?;
            }
        }
        asset_loader::load_prefabs(&manifest, world)
    }

    /// Registers the metadata of each sprite, sheet frame and Aseprite frame
    /// the manifest at `path` names, with no pixels (redo 7.9, 8.3): its
    /// size from its image's header, an Aseprite frame's its canvas's, lit when it names or derives a normal map, its anchor, named
    /// points, frame and nine-slice, on one spare texture handle per filter with full UVs,
    /// as `tungsten check` registers them, then the reserved 1 × 1
    /// `engine_white` once, as a load does. [`load_manifest`](Self::load_manifest)
    /// registers no sprite, so a test that draws a manifest's sprites
    /// headless calls this once, after it.
    ///
    /// # Errors
    ///
    /// The manifest's load error, or an image whose header does not read.
    ///
    /// # Panics
    ///
    /// When a sprite it names is registered already (`D-017`).
    pub fn register_sprites(&mut self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let manifest = ResolvedManifest::load(path)?;
        let handles = [
            self.allocate_texture_handle(),
            self.allocate_texture_handle(),
        ];
        let (ids, sizes) = sorted_with_sizes(&manifest)?;
        let registry = self.app.world_mut().resource_mut::<AssetRegistry>();
        registry.intern_sprites(ids.iter().map(|id| id.as_str()));
        for id in ids {
            let sprite = &manifest.sprites[id];
            let atlas = handles[usize::from(sprite.filter == FilterMode::Linear)];
            asset_loader::check::register_metadata(
                registry,
                id,
                sprite,
                sizes[sprite.path.as_path()],
                atlas,
                // Lit by a normal map's file or its recipe, as a load keys
                // lit on the decoded or derived map (redo 8.3).
                sprite.normal_path.is_some() || sprite.recipes.normal.is_some(),
            );
        }
        if registry.get_sprite(asset_loader::ENGINE_WHITE).is_none() {
            registry.register_sprite(
                asset_loader::ENGINE_WHITE.to_string(),
                FilterMode::Nearest,
                1,
                1,
                std::path::PathBuf::new(),
                handles[0],
                tungsten_core::assets::UvRect::FULL,
                None,
                None,
                None,
            );
        }
        Ok(())
    }

    /// Notes the size and anchor of each sprite, sheet frame and Aseprite
    /// frame the manifest at `path` names, in sorted order as
    /// [`register_sprites`](Self::register_sprites) takes them: its size
    /// from its image's header, each file read once, a frame's its rect's,
    /// and its anchor from the manifest
    /// ([`AssetRegistry::note_sprite_size`]). Nothing is registered, so
    /// nothing draws: no texture handle is taken and no `engine_white`
    /// registered. A test whose code reads a sprite's size headless (a
    /// prefab's centre, a HUD laid out by its art) calls this once, after
    /// [`load_manifest`](Self::load_manifest).
    ///
    /// # Errors
    ///
    /// The manifest's load error, or an image whose header does not read.
    pub fn note_sprite_sizes(&mut self, path: impl AsRef<Path>) -> anyhow::Result<()> {
        let manifest = ResolvedManifest::load(path)?;
        let (ids, sizes) = sorted_with_sizes(&manifest)?;
        let registry = self.app.world_mut().resource_mut::<AssetRegistry>();
        registry.intern_sprites(ids.iter().map(|id| id.as_str()));
        for id in ids {
            let sprite = &manifest.sprites[id];
            let (width, height) =
                asset_loader::check::frame_size(sprite, sizes[sprite.path.as_path()]);
            registry.note_sprite_size(id, width, height, sprite.anchor);
        }
        Ok(())
    }

    /// Sets the real dt, in seconds, that each later frame advances
    /// [`Time`](tungsten_core::Time) by; systems read it through `Time`,
    /// times the scale and zero while paused. It is taken as given: the
    /// window loop's cap does not apply (`D-110`). Zero is allowed.
    ///
    /// # Panics
    ///
    /// When `dt` is NaN, infinite or negative.
    pub fn set_dt(&mut self, dt: f32) {
        assert!(
            dt.is_finite() && dt >= 0.0,
            "Harness::set_dt: dt must be finite and not negative, got {dt}"
        );
        self.dt = dt;
    }

    /// Runs up to `frames` frames and returns how many completed. A frame
    /// whose update leaves `engine_exit` just pressed stops there, before
    /// its later stages, as the window loop exits. The last frame after
    /// [`request_exit`](crate::request_exit) or [`request_close`](Self::request_close)
    /// runs whole and counts, its draw and audio kept (`D-180`). After
    /// either end, no frame runs.
    pub fn step(&mut self, frames: u32) -> u32 {
        for completed in 0..frames {
            if self.exit_requested {
                return completed;
            }
            let count_only = self.count_only;
            // Counting reuses the last frame's audio buffer, so the step
            // itself allocates nothing.
            let capture = if count_only {
                let mut buffer = std::mem::take(&mut self.audio);
                buffer.clear();
                buffer
            } else {
                Vec::new()
            };
            self.app.audio_capture = Some(capture);
            let mut draw = None;
            let mut sprite_counts = (0, 0);
            let end = self
                .app
                .run_frame(Instant::now(), FrameClock::Pinned(self.dt), |extract| {
                    if count_only {
                        sprite_counts = guard::sprite_counts(extract);
                    } else {
                        draw = Some(FrameDraw::copy_of(extract));
                    }
                });
            let audio = self.app.audio_capture.take().unwrap_or_default();
            if end == FrameEnd::ExitRequested {
                self.exit_requested = true;
                return completed;
            }
            if let Some(draw) = draw.as_mut() {
                draw.post = self.app.drawn_post_stack();
            }
            if !count_only {
                self.audio_log.extend(audio.iter().cloned());
            }
            self.draw = draw;
            self.audio = audio;
            self.sprite_counts = sprite_counts;
            self.frames += 1;
            if end == FrameEnd::Last {
                self.exit_requested = true;
                return completed + 1;
            }
        }
        frames
    }

    /// Asks the window to close, as its close button does (`D-180`): the
    /// next [`step`](Self::step) runs the run's last frame, with
    /// [`Exiting`] whose reason is [`ExitReason::CloseRequested`], or keeps
    /// the `Exiting` a [`request_exit`](crate::request_exit) already set.
    pub fn request_close(&mut self) {
        let world = self.app.world_mut();
        if !world.has_resource::<Exiting>() {
            world.insert_resource(Exiting {
                reason: ExitReason::CloseRequested,
            });
        }
    }

    /// Types `text`, as the window's typed characters would between
    /// redraws (redo 8.1): each character a [`RawInput::Text`](tungsten_core::RawInput::Text)
    /// record, control characters left out. A focused text field takes it;
    /// with none, the game reads it from the input's `typed`.
    pub fn type_text(&mut self, text: &str) {
        input_bridge::apply_text(self.world_mut(), text);
    }

    /// Presses `action`'s first binding, as the key, button, wheel or
    /// gamepad event would between redraws: the next frame reads it as just
    /// pressed, and later frames as held until [`Harness::release_action`].
    /// A scroll binding lasts one frame, as a wheel notch does. A gamepad
    /// binding presses on [`GamepadId::new(0)`](GamepadId::new); a stick
    /// binding tilts its axis fully its way.
    ///
    /// # Panics
    ///
    /// When the action map has no binding for `action`.
    pub fn press_action(&mut self, action: &str) {
        let binding = self.first_binding(action);
        input_bridge::press_binding(self.input_mut(), binding)
            .unwrap_or_else(|err| panic!("Harness: {err}"));
    }

    /// Releases `action`'s first binding: the next frame reads it as just
    /// released. A scroll binding has nothing to release; a stick binding
    /// centres its axis.
    ///
    /// # Panics
    ///
    /// When the action map has no binding for `action`.
    pub fn release_action(&mut self, action: &str) {
        let binding = self.first_binding(action);
        input_bridge::release_binding(self.input_mut(), binding);
    }

    /// Taps `action` (S-119): [`press_action`](Self::press_action), a frame,
    /// [`release_action`](Self::release_action), a frame; the first frame
    /// reads it just pressed, the second just released. Returns the frames
    /// run, as [`step`](Self::step) does.
    ///
    /// # Panics
    ///
    /// When the action map has no binding for `action`.
    pub fn tap_action(&mut self, action: &str) -> u32 {
        self.press_action(action);
        let pressed = self.step(1);
        self.release_action(action);
        pressed + self.step(1)
    }

    /// Runs `script` on the harness's frames with the window loop's runner
    /// (redo 7.2), from the next frame, and returns its report. Each step
    /// applies where a window run applies it: inputs, actions, spawns,
    /// scenes, the stage, sheets, overlays and `ui` before `PreUpdate`, a
    /// sheet's holds after `Update`, the camera override from the UI layout
    /// through render, captures, probes and asserts after render. With no
    /// renderer a capture is recorded as not written, so a script with one
    /// does not pass here. The run ends after the script's last frame, on
    /// `exit` or on the game's own exit; [`step`](Self::step) after it runs
    /// the game on, unscripted. A `resolution` sets [`WindowSize`] first.
    pub fn run_script(&mut self, script: &Script) -> Report {
        self.begin_script(script);
        loop {
            if let Some(ending) = self.step_script() {
                break self.end_script(ending);
            }
        }
    }

    /// Starts `script` from the next frame: its `resolution` as the
    /// [`WindowSize`], its runner on the app.
    fn begin_script(&mut self, script: &Script) {
        if let Some([width, height]) = script.resolution {
            self.world_mut()
                .insert_resource(WindowSize { width, height });
        }
        self.app.script = Some(ScriptRunner::new(script.clone(), "harness", true));
    }

    /// Runs the script's next frame; how the run ended, once it has.
    fn step_script(&mut self) -> Option<Ending> {
        let ran = self.step(1);
        if let Some(ended) = self.app.script.as_ref().and_then(ScriptRunner::ended) {
            return Some(ended);
        }
        (ran == 0 || self.exit_requested).then_some(Ending::GameExit)
    }

    /// Takes the ended script's runner off the app for its report.
    fn end_script(&mut self, ending: Ending) -> Report {
        let runner = self
            .app
            .script
            .take()
            .expect("the runner stays for the run");
        runner.finish(self.app.world_mut(), ending, None)
    }

    /// Moves the cursor to (`x`, `y`) in window pixels, as a cursor event
    /// would between redraws.
    pub fn set_cursor(&mut self, x: f32, y: f32) {
        self.input_mut().update_cursor_position(x, y);
    }

    /// The app's world.
    #[must_use]
    pub fn world(&self) -> &World {
        self.app.world()
    }

    /// The app's world, to seed or change between frames.
    pub fn world_mut(&mut self) -> &mut World {
        self.app.world_mut()
    }

    /// The `T` events readable after the last frame: those sent during it,
    /// which its event flush rotated into the previous window, then any
    /// sent since.
    ///
    /// # Panics
    ///
    /// When `T` is not a registered event type ([`App::register_event`]).
    pub fn events<T: 'static>(&self) -> impl Iterator<Item = &T> {
        self.app
            .world()
            .get_resource::<EventQueue<T>>()
            .unwrap_or_else(|| {
                panic!(
                    "Harness::events: {} is not a registered event type",
                    std::any::type_name::<T>()
                )
            })
            .iter()
    }

    /// What the last completed frame would have drawn; `None` before the
    /// first.
    #[must_use]
    pub fn draw(&self) -> Option<&FrameDraw> {
        self.draw.as_ref()
    }

    /// The audio commands the last completed frame would have played, in
    /// the order its systems queued them.
    #[must_use]
    pub fn audio(&self) -> &[AudioCommand] {
        &self.audio
    }

    /// Every audio command the frames stepped since the last
    /// [`clear_audio_log`](Self::clear_audio_log) queued, in order (S-44); a
    /// counting step ([`CounterGuard`]) logs none.
    #[must_use]
    pub fn audio_log(&self) -> &[AudioCommand] {
        &self.audio_log
    }

    /// Empties the [`audio_log`](Self::audio_log).
    pub fn clear_audio_log(&mut self) {
        self.audio_log.clear();
    }

    /// The logged plays of the manifest's sound `sound_id`, resolved
    /// through the world's `SoundRegistry`: each play's voice, loop flag and
    /// fade-in, in order.
    ///
    /// # Panics
    ///
    /// When the registry has no sound `sound_id`.
    #[must_use]
    pub fn plays(&self, sound_id: &str) -> Vec<(Voice, bool, f32)> {
        let handle = self
            .world()
            .get_resource::<SoundRegistry>()
            .and_then(|sounds| sounds.get_by_id(sound_id))
            .unwrap_or_else(|| panic!("Harness::plays: no sound '{sound_id}'"));
        self.audio_log
            .iter()
            .filter_map(|command| match command {
                AudioCommand::Play {
                    handle: played,
                    voice,
                    looping,
                    fade,
                    ..
                } if *played == handle => Some((*voice, *looping, *fade)),
                _ => None,
            })
            .collect()
    }

    /// The logged voice stops: each stop's voice and fade-out, in order.
    #[must_use]
    pub fn stops(&self) -> Vec<(Voice, f32)> {
        self.audio_log
            .iter()
            .filter_map(|command| match command {
                AudioCommand::StopVoice { voice, fade, .. } => Some((*voice, *fade)),
                _ => None,
            })
            .collect()
    }

    /// The logged volume changes of `voice`: each one's level and fade, in
    /// order.
    #[must_use]
    pub fn voice_volumes(&self, voice: Voice) -> Vec<(f32, f32)> {
        self.audio_log
            .iter()
            .filter_map(|command| match command {
                AudioCommand::SetVoiceVolume {
                    voice: changed,
                    volume,
                    fade,
                    ..
                } if *changed == voice => Some((*volume, *fade)),
                _ => None,
            })
            .collect()
    }

    /// The logged master volumes, in order.
    #[must_use]
    pub fn master_volumes(&self) -> Vec<f32> {
        self.audio_log
            .iter()
            .filter_map(|command| match command {
                AudioCommand::SetMasterVolume(volume) => Some(*volume),
                _ => None,
            })
            .collect()
    }

    /// Whether the run has ended: a frame stopped at an `engine_exit` press,
    /// or the last frame after [`request_exit`](crate::request_exit) or
    /// [`request_close`](Self::request_close) ran. No frame runs after it.
    #[must_use]
    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    /// The number of frames completed.
    #[must_use]
    pub fn frame(&self) -> u64 {
        self.frames
    }

    fn first_binding(&self, action: &str) -> Binding {
        input_bridge::first_binding(self.world(), action)
            .unwrap_or_else(|| panic!("Harness: action '{action}' has no binding"))
    }

    fn input_mut(&mut self) -> &mut InputState {
        self.world_mut()
            .get_resource_mut::<InputState>()
            .expect("InputState resource missing")
    }
}

/// One page of a manifest's art, as [`art_pages`] packs it.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArtPage {
    /// Its width in texels.
    pub width: u32,
    /// Its height in texels.
    pub height: u32,
    /// Which filter's sprites it holds.
    pub filter: FilterMode,
    /// Whether it carries a normal map and an emissive mask, each its size.
    pub maps: bool,
    /// Whether it is a palette page: lit as one with maps, its texels numbers
    /// into the palettes, where a lit picture packed by its drawn box goes
    /// under a nearest filter.
    pub palette: bool,
}

impl ArtPage {
    /// The palettes' bytes: two of 128 × 64 texels and one of 1024 × 512.
    const PALETTES: u64 = 4 * (2 * 128 * 64 + 1024 * 512);

    /// What it takes of the GPU's memory: 4 bytes a texel, and 8 more with
    /// its maps. A palette page has its palettes counted with it, 2.1 MiB
    /// that a game with several holds once.
    #[must_use]
    pub fn bytes(&self) -> u64 {
        let texel = if self.maps { 12 } else { 4 };
        let palettes = if self.palette { Self::PALETTES } else { 0 };
        u64::from(self.width) * u64::from(self.height) * texel + palettes
    }
}

/// The pages a load would pack the art of the manifest at `path` on, on a
/// GPU whose textures are at most `max_side` a side: every sprite, sheet
/// frame and Aseprite frame, its maps derived, with no GPU and no page
/// drawn. A game sums their [`bytes`](ArtPage::bytes) to hold its art to a
/// limit. With `drawn`, every sprite that may packs by its drawn box,
/// whatever its entry says (`"pack": "drawn"`): what choosing it would
/// save.
///
/// # Errors
///
/// The manifest's load error, a file that does not decode, a lit sprite's
/// normal map or emissive mask that does not or is not its picture's size, or
/// a sprite larger than a page.
pub fn art_pages(
    path: impl AsRef<Path>,
    max_side: u32,
    drawn: bool,
) -> anyhow::Result<Vec<ArtPage>> {
    let manifest = ResolvedManifest::load(path)?;
    let pages = asset_loader::art_pages(&manifest, max_side, drawn)?;
    Ok(pages
        .into_iter()
        .map(|(page, filter, kind)| ArtPage {
            width: page.width,
            height: page.height,
            filter,
            maps: kind == PageKind::Lit,
            palette: kind == PageKind::Palette,
        })
        .collect())
}

/// The manifest's sprite names, sorted, and each one's file size from its
/// image's header, each file read once: an Aseprite file's strip of every
/// frame (redo 8.3).
type SortedSizes<'a> = (Vec<&'a String>, HashMap<&'a Path, (u32, u32)>);

fn sorted_with_sizes(manifest: &ResolvedManifest) -> anyhow::Result<SortedSizes<'_>> {
    let mut ids: Vec<&String> = manifest.sprites.keys().collect();
    ids.sort();
    let mut sizes: HashMap<&Path, (u32, u32)> = HashMap::new();
    for id in &ids {
        let file = manifest.sprites[*id].path.as_path();
        if !sizes.contains_key(file) {
            let size = asset_loader::image_size(file)
                .map_err(|e| anyhow::anyhow!("Failed to read '{}': {e}", file.display()))?;
            sizes.insert(file, size);
        }
    }
    Ok((ids, sizes))
}

/// What a frame would have drawn: the plain data its extract handed the
/// renderer.
#[non_exhaustive]
pub struct FrameDraw {
    /// The quad channel of [`Extracts`](crate::Extracts): the app's
    /// replacement, if it set one, then the contributions.
    pub quads: Vec<QuadInstance>,
    /// The sprite channel's batches: the default (the tilemaps, then the
    /// `Sprite` entities) or the app's replacement, then the contributions.
    pub sprites: Vec<SpriteBatch>,
    /// The text channel's sections, then the HUD, systems overlay and
    /// inspector sections when shown.
    pub text: Vec<TextSection>,
    /// Debug-draw boxes, as outline quads.
    pub debug_quads: Vec<QuadInstance>,
    /// Debug-draw lines and circles.
    pub debug_lines: Vec<DebugLineInstance>,
    /// The frame's lights and ambient color: the block of the first 16.
    pub light_ubo: LightUbo,
    /// The lights packed past the block's 16, in packed order
    /// (`render.light_cap`, `D-310`); none at the default cap.
    pub more_lights: Vec<GpuLight>,
    /// Mesh particles, one batch per mesh.
    pub mesh_particles: Vec<MeshParticleBatch>,
    /// The UI paint list the frame drew (M46): the app's retained list,
    /// repainted when the tree, the scale, `UiDebug` or the sprite epoch
    /// changed.
    pub ui: PaintList,
    /// The world labels the frame drew (M54): those pushed to
    /// [`WorldLabels`](tungsten_core::WorldLabels) since the last frame,
    /// projected through the camera, culled and capped.
    pub world_labels: Vec<WorldLabelRun>,
    /// The prewarm list the frame handed the renderer before its prepare
    /// (M56): the text runs of the roots `UiTree::prewarm` asked for, on the
    /// frame they were first laid out; `None` on every other frame.
    pub ui_prewarm: Option<PaintList>,
    /// The post stack the frame drew (S-50): the game's `PostStack`, then
    /// `PostTail`, then a screen transition's pass, every `PostPass::Bloom`
    /// left out while `Settings::bloom` is off.
    pub post: Vec<PostPass>,
}

impl FrameDraw {
    fn copy_of(extract: &FrameExtract) -> Self {
        Self {
            quads: extract.quads.clone(),
            sprites: extract
                .sprites
                .iter()
                .map(|batch| SpriteBatch {
                    texture: batch.texture,
                    filter: batch.filter,
                    instances: batch.instances.clone(),
                    material_id: batch.material_id,
                    uniform_overrides: batch.uniform_overrides,
                    lit: batch.lit,
                    solid: batch.solid,
                    clip: batch.clip,
                })
                .collect(),
            text: extract.text.clone(),
            debug_quads: extract.debug_quads.clone(),
            debug_lines: extract.debug_lines.clone(),
            light_ubo: extract.lights.ubo,
            more_lights: extract.lights.more.clone(),
            mesh_particles: extract.mesh_particles.clone(),
            ui: extract.ui.clone(),
            world_labels: extract.world_labels.clone(),
            ui_prewarm: extract.ui_prewarm.clone(),
            post: Vec::new(),
        }
    }
}

#[cfg(test)]
#[path = "tests/testing.rs"]
mod tests;

#[cfg(test)]
#[path = "tests/fixed_step.rs"]
mod fixed_step;
