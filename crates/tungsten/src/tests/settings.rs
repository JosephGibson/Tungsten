use super::*;
use crate::App;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use tungsten_core::config::PresentModeConfig;
use tungsten_core::{
    ActionMap, AudioBus, AudioCommand, AxisDirection, Binding, DisplayMode, GamepadAxis, GamepadId,
    Resolution, StickResponse, UserFolder,
};

fn tempdir() -> PathBuf {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("tungsten_settings_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// An app whose user folder is `dir`.
fn app_at(dir: &Path, mut config: Config) -> App {
    config.game.user_folder = UserFolder::At(dir.to_path_buf());
    App::new(config).unwrap()
}

fn pending(world: &World) -> Option<DisplayState> {
    world.resource::<PendingDisplay>().0
}

fn volumes(world: &mut World) -> Vec<f32> {
    world
        .resource_mut::<AudioCommands>()
        .drain()
        .into_iter()
        .filter_map(|command| match command {
            AudioCommand::SetMasterVolume(volume) => Some(volume),
            _ => None,
        })
        .collect()
}

/// What a frame with a window would do with the request.
fn apply_request(world: &mut World) {
    if let Some(requested) = world.resource_mut::<PendingDisplay>().0.take() {
        *world.resource_mut::<DisplayState>() = requested;
    }
}

const HD: Resolution = Resolution {
    width: 1920,
    height: 1080,
};

#[test]
fn apply_settings_requests_the_display_and_sets_scale_and_volume() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    volumes(world);
    let settings = world.resource_mut::<Settings>();
    settings.set_display_mode(Some(DisplayMode::BorderlessFullscreen));
    settings.set_resolution(Some(HD));
    settings.set_ui_scale(Some(1.5));
    settings.set_master_volume(Some(0.25));
    apply_settings(world);

    let request = pending(world).expect("a display request");
    assert_eq!(request.display_mode, DisplayMode::BorderlessFullscreen);
    assert_eq!(request.resolution, HD);
    assert_eq!(world.resource::<ScaleFactor>().ui_scale(), 1.5);
    assert_eq!(world.resource::<ScaleFactor>().get(), 1.5);
    assert_eq!(volumes(world), [0.25]);
}

#[test]
fn apply_settings_requests_nothing_when_the_display_matches() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    let settings = world.resource_mut::<Settings>();
    settings.set_display_mode(Some(DisplayMode::Windowed));
    settings.set_resolution(Some(Resolution::default()));
    settings.set_ui_scale(Some(2.0));
    apply_settings(world);
    assert_eq!(pending(world), None);
    assert_eq!(world.resource::<ScaleFactor>().get(), 2.0);
}

#[test]
fn unset_values_return_to_the_shipped_ones() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    let settings = world.resource_mut::<Settings>();
    settings.set_resolution(Some(HD));
    settings.set_master_volume(Some(0.0));
    apply_settings(world);
    assert_eq!(volumes(world), [0.0]);
    apply_request(world);
    assert_eq!(world.resource::<DisplayState>().resolution, HD);

    let settings = world.resource_mut::<Settings>();
    settings.set_resolution(None);
    settings.set_master_volume(None);
    apply_settings(world);
    assert_eq!(
        pending(world).expect("back to the shipped size").resolution,
        Resolution {
            width: 1280,
            height: 720
        }
    );
    assert_eq!(volumes(world), [1.0]);
    assert_eq!(world.resource::<ScaleFactor>().ui_scale(), 1.0);
}

#[test]
fn a_runtime_apply_matches_a_restart() {
    let dir = tempdir();
    let mut shipped = Config::default();
    shipped.render.present_mode = Some(PresentModeConfig::Fifo);
    shipped.window.vsync = false;

    let mut app = app_at(&dir, shipped.clone());
    let world = app.world_mut();
    assert_eq!(
        world.resource::<DisplayState>().present_mode,
        Some(PresentModeConfig::Fifo)
    );
    let settings = world.resource_mut::<Settings>();
    settings.set_vsync(Some(false));
    settings.save().unwrap();
    apply_settings(world);
    let request = pending(world).expect("the present mode changes");
    assert!(!request.vsync);
    assert_eq!(request.present_mode, None, "a set vsync clears it");

    let mut restarted = app_at(&dir, shipped);
    assert_eq!(*restarted.world_mut().resource::<DisplayState>(), request);
}

#[test]
fn the_last_apply_before_a_frame_wins() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    let current = *world.resource::<DisplayState>();

    world
        .resource_mut::<Settings>()
        .set_display_mode(Some(DisplayMode::BorderlessFullscreen));
    apply_settings(world);
    assert!(pending(world).is_some());
    world.resource_mut::<Settings>().set_display_mode(None);
    apply_settings(world);
    assert_eq!(
        pending(world),
        None,
        "the later apply clears the earlier one"
    );

    // F11 queues its request in `PreUpdate`, before a settings screen's
    // `Update` system applies.
    let mut fullscreen = current;
    fullscreen.display_mode = DisplayMode::BorderlessFullscreen;
    request_display_settings(world, fullscreen).unwrap();
    apply_settings(world);
    assert_eq!(pending(world), None, "the hotkey's change is replaced");
}

#[test]
fn apply_settings_sets_the_trees_text_scale_and_unset_returns_it_to_one() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    world.resource_mut::<Settings>().set_text_scale(Some(1.5));
    apply_settings(world);
    assert_eq!(world.resource::<tungsten_core::UiTree>().text_scale(), 1.5);
    world.resource_mut::<Settings>().set_text_scale(None);
    apply_settings(world);
    assert_eq!(world.resource::<tungsten_core::UiTree>().text_scale(), 1.0);
}

#[test]
fn under_a_page_the_ui_scale_multiplies_the_words_alone() {
    let mut config = Config::default();
    config.ui.page = Some([1280.0, 720.0]);
    let dir = tempdir();
    let mut app = app_at(&dir, config.clone());
    let world = app.world_mut();
    let read = |world: &World| {
        (
            world.resource::<ScaleFactor>().get(),
            world.resource::<UiTree>().text_scale(),
        )
    };
    assert_eq!(read(world), (1.0, 1.0));
    for (ui, text, words) in [
        (Some(2.0), Some(2.0), 2.0),
        (Some(0.5), Some(0.5), 0.5),
        (Some(1.5), None, 1.5),
        (Some(2.0), Some(0.5), 1.0),
        (None, Some(1.25), 1.25),
        (None, None, 1.0),
    ] {
        let settings = world.resource_mut::<Settings>();
        settings.set_ui_scale(ui);
        settings.set_text_scale(text);
        apply_settings(world);
        assert_eq!(read(world), (1.0, words), "UI {ui:?} × text {text:?}");
    }

    // A restart reads the same words from the file.
    let settings = world.resource_mut::<Settings>();
    settings.set_ui_scale(Some(1.5));
    settings.set_text_scale(Some(1.2));
    settings.save().unwrap();
    let app = app_at(&dir, config);
    let (unit, words) = read(app.world());
    assert_eq!(unit, 1.0);
    assert!((words - 1.8).abs() < 1e-6, "{words}");
}

#[test]
fn a_window_resized_by_hand_keeps_its_size_at_the_next_apply() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    // The `Resized` event of a drag's end.
    crate::display::sync_window_resolution(world, 1600, 900, None);
    world
        .resource_mut::<Settings>()
        .set_master_volume(Some(0.5));
    apply_settings(world);
    assert_eq!(
        pending(world).map(|request| request.resolution),
        None,
        "an unrelated apply leaves the hand size (D-169)"
    );
    assert_eq!(
        world.resource::<DisplayState>().resolution,
        Resolution {
            width: 1600,
            height: 900
        }
    );
}

#[test]
fn a_resolution_set_while_fullscreen_applies_when_windowed() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    let settings = world.resource_mut::<Settings>();
    settings.set_display_mode(Some(DisplayMode::BorderlessFullscreen));
    settings.set_resolution(Some(HD));
    apply_settings(world);
    apply_request(world);
    world
        .resource_mut::<Settings>()
        .set_display_mode(Some(DisplayMode::Windowed));
    apply_settings(world);
    let request = pending(world).expect("back to windowed");
    assert_eq!(request.display_mode, DisplayMode::Windowed);
    assert_eq!(request.resolution, HD, "the size set while fullscreen");
}

#[test]
fn two_applies_before_a_frame_keep_the_queued_resolution() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    world.resource_mut::<Settings>().set_resolution(Some(HD));
    apply_settings(world);
    world
        .resource_mut::<Settings>()
        .set_master_volume(Some(0.5));
    apply_settings(world);
    assert_eq!(
        pending(world)
            .expect("the first apply's request")
            .resolution,
        HD
    );
}

/// The bus volumes the queued commands set, draining them.
fn bus_volumes(world: &mut World) -> Vec<(AudioBus, f32)> {
    world
        .resource_mut::<AudioCommands>()
        .drain()
        .into_iter()
        .filter_map(|command| match command {
            AudioCommand::SetBusVolume { bus, volume, .. } => Some((bus, volume)),
            _ => None,
        })
        .collect()
}

#[test]
fn apply_settings_sends_every_bus_volume_a_set_one_or_1() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    world.resource_mut::<AudioCommands>().drain();
    world
        .resource_mut::<Settings>()
        .set_bus_volume(AudioBus::Music, Some(0.25));
    apply_settings(world);
    assert_eq!(
        bus_volumes(world),
        [(AudioBus::Music, 0.25), (AudioBus::Effects, 1.0)]
    );
    let settings = world.resource_mut::<Settings>();
    settings.set_bus_volume(AudioBus::Music, None);
    settings.set_bus_volume(AudioBus::Effects, Some(0.0));
    apply_settings(world);
    assert_eq!(
        bus_volumes(world),
        [(AudioBus::Music, 1.0), (AudioBus::Effects, 0.0)]
    );
}

#[test]
fn startup_queues_only_the_set_bus_volumes() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    assert!(
        bus_volumes(app.world_mut()).is_empty(),
        "nothing set, nothing queued"
    );
    let settings = app.world_mut().resource_mut::<Settings>();
    settings.set_bus_volume(AudioBus::Effects, Some(0.4));
    settings.save().unwrap();
    let mut restarted = app_at(&dir, Config::default());
    assert_eq!(
        bus_volumes(restarted.world_mut()),
        [(AudioBus::Effects, 0.4)]
    );
}

fn fps(n: u32) -> FrameRateCap {
    FrameRateCap::Fps(std::num::NonZeroU32::new(n).unwrap())
}

#[test]
fn player_frame_cap_reaches_the_display_request() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    assert_eq!(world.resource::<DisplayState>().frame_rate_cap, None);
    world
        .resource_mut::<Settings>()
        .set_frame_rate_cap(Some(fps(30)));
    apply_settings(world);
    assert_eq!(
        pending(world).expect("a display request").frame_rate_cap,
        Some(30)
    );
}

#[test]
fn player_frame_cap_unset_returns_to_the_shipped_one() {
    let dir = tempdir();
    let mut shipped = Config::default();
    shipped.display.frame_rate_cap = Some(60);
    let mut app = app_at(&dir, shipped.clone());
    let world = app.world_mut();
    assert_eq!(world.resource::<DisplayState>().frame_rate_cap, Some(60));

    world
        .resource_mut::<Settings>()
        .set_frame_rate_cap(Some(FrameRateCap::Uncapped));
    world.resource::<Settings>().save().unwrap();
    apply_settings(world);
    let request = pending(world).expect("uncapped over the shipped 60");
    assert_eq!(request.frame_rate_cap, None);
    apply_request(world);

    let mut restarted = app_at(&dir, shipped);
    assert_eq!(
        restarted
            .world_mut()
            .resource::<DisplayState>()
            .frame_rate_cap,
        None,
        "a restart agrees"
    );

    world.resource_mut::<Settings>().set_frame_rate_cap(None);
    apply_settings(world);
    assert_eq!(
        pending(world)
            .expect("back to the shipped cap")
            .frame_rate_cap,
        Some(60)
    );
}

#[test]
fn player_frame_cap_without_a_shipped_config_sets_only_a_set_cap() {
    let mut world = World::new();
    world.insert_resource(DisplayState {
        frame_rate_cap: Some(144),
        ..DisplayState::default()
    });
    world.insert_resource(PendingDisplay::default());
    world.insert_resource(Settings::default());
    apply_settings(&mut world);
    assert_eq!(pending(&world), None, "unset keeps the current cap");

    world
        .resource_mut::<Settings>()
        .set_frame_rate_cap(Some(fps(30)));
    apply_settings(&mut world);
    assert_eq!(pending(&world).unwrap().frame_rate_cap, Some(30));
}

/// A config shipping the master and music at 0.8 and effects at 0.6
/// (`D-184`).
fn shipped_audio() -> Config {
    let mut config = Config::default();
    config.audio.master_volume = 0.8;
    config.audio.bus_volumes.insert(AudioBus::Music, 0.8);
    config.audio.bus_volumes.insert(AudioBus::Effects, 0.6);
    config
}

/// The master and bus volumes the queued commands set, draining them.
fn levels(world: &mut World) -> (Vec<f32>, Vec<(AudioBus, f32)>) {
    let mut master = Vec::new();
    let mut buses = Vec::new();
    for command in world.resource_mut::<AudioCommands>().drain() {
        match command {
            AudioCommand::SetMasterVolume(volume) => master.push(volume),
            AudioCommand::SetBusVolume { bus, volume, .. } => buses.push((bus, volume)),
            _ => {}
        }
    }
    (master, buses)
}

#[test]
fn an_unset_volume_returns_to_the_shipped_one() {
    let dir = tempdir();
    let mut app = app_at(&dir, shipped_audio());
    let world = app.world_mut();
    levels(world);
    let settings = world.resource_mut::<Settings>();
    settings.set_master_volume(Some(0.25));
    settings.set_bus_volume(AudioBus::Music, Some(0.5));
    apply_settings(world);
    assert_eq!(
        levels(world),
        (
            vec![0.25],
            vec![(AudioBus::Music, 0.5), (AudioBus::Effects, 0.6)]
        ),
        "a set volume wins; an unset bus plays at its shipped volume"
    );
    let settings = world.resource_mut::<Settings>();
    settings.set_master_volume(None);
    settings.set_bus_volume(AudioBus::Music, None);
    apply_settings(world);
    assert_eq!(
        levels(world),
        (
            vec![0.8],
            vec![(AudioBus::Music, 0.8), (AudioBus::Effects, 0.6)]
        ),
        "unset, each returns to the shipped volume, not to 1"
    );
}

#[test]
fn shipped_volume_reads_the_config_and_defaults_to_one() {
    let bare = World::new();
    assert_eq!(shipped_volume(&bare, None), 1.0, "no shipped config");
    assert_eq!(shipped_volume(&bare, Some(AudioBus::Music)), 1.0);
    let dir = tempdir();
    let app = app_at(&dir, shipped_audio());
    assert_eq!(shipped_volume(app.world(), None), 0.8);
    assert_eq!(shipped_volume(app.world(), Some(AudioBus::Music)), 0.8);
    assert_eq!(shipped_volume(app.world(), Some(AudioBus::Effects)), 0.6);
    let plain = app_at(&tempdir(), Config::default());
    for bus in [None, Some(AudioBus::Music), Some(AudioBus::Effects)] {
        assert_eq!(shipped_volume(plain.world(), bus), 1.0, "{bus:?}");
    }
    // The settings never change what ships.
    let mut app = app;
    app.world_mut()
        .resource_mut::<Settings>()
        .set_master_volume(Some(0.1));
    apply_settings(app.world_mut());
    assert_eq!(shipped_volume(app.world(), None), 0.8);
}

/// `push` bound to the left stick's right alone, read with the stick held
/// half way right on pad 0.
fn half_push(world: &mut World) -> f32 {
    world.resource_mut::<ActionMap>().replace_bindings(
        "push",
        vec![Binding::GamepadAxis {
            axis: GamepadAxis::LeftStickX,
            direction: AxisDirection::Positive,
        }],
    );
    world.resource_mut::<InputState>().set_gamepad_axis(
        GamepadId::new(0),
        GamepadAxis::LeftStickX,
        0.5,
    );
    world
        .resource::<ActionMap>()
        .value(world.resource::<InputState>(), "push")
}

#[test]
fn apply_settings_sets_the_stick_response_an_action_reads() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    let default = (0.5 - 0.15) / 0.85;
    assert!((half_push(world) - default).abs() < 1e-6);
    let settings = world.resource_mut::<Settings>();
    settings.set_stick_dead_zone(Some(0.3));
    settings.set_stick_sensitivity(Some(2.0));
    apply_settings(world);
    assert_eq!(
        world.resource::<InputState>().stick_response(),
        StickResponse {
            dead_zone: 0.3,
            sensitivity: 2.0
        }
    );
    assert!((half_push(world) - 0.2 / 0.7 * 2.0).abs() < 1e-6);
    let settings = world.resource_mut::<Settings>();
    settings.set_stick_dead_zone(None);
    settings.set_stick_sensitivity(None);
    apply_settings(world);
    assert!(
        (half_push(world) - default).abs() < 1e-6,
        "unset returns to the default"
    );
}

#[test]
fn an_app_starts_with_the_stick_response_its_settings_file_sets() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let settings = app.world_mut().resource_mut::<Settings>();
    settings.set_stick_dead_zone(Some(0.25));
    settings.set_stick_sensitivity(Some(0.5));
    settings.save().unwrap();
    let mut restarted = app_at(&dir, Config::default());
    let world = restarted.world_mut();
    assert_eq!(
        world.resource::<InputState>().stick_response(),
        StickResponse {
            dead_zone: 0.25,
            sensitivity: 0.5
        }
    );
    assert!((half_push(world) - 0.25 / 0.75 * 0.5).abs() < 1e-6);
}

#[test]
fn the_configured_scale_is_what_an_unset_setting_applies() {
    let dir = tempdir();
    let mut config = Config::default();
    config.ui.scale = Some(0.75);
    let mut app = app_at(&dir, config);
    let ui_scale = |app: &App| app.world().resource::<ScaleFactor>().ui_scale();
    assert_eq!(ui_scale(&app), 0.75, "at startup");
    app.world_mut()
        .resource_mut::<ScaleFactor>()
        .set_ui_scale(2.0);
    apply_settings(app.world_mut());
    assert_eq!(
        ui_scale(&app),
        0.75,
        "an apply keeps it for an unset setting"
    );
    app.world_mut()
        .resource_mut::<Settings>()
        .set_ui_scale(Some(1.25));
    apply_settings(app.world_mut());
    assert_eq!(ui_scale(&app), 1.25, "the player's own wins");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_mute_holds_while_unfocused() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    volumes(world);
    let settings = world.resource_mut::<Settings>();
    settings.set_master_volume(Some(0.8));
    settings.set_mute_unfocused(Some(true));
    apply_settings(world);
    assert_eq!(volumes(world), [0.8], "focused: the set volume");
    world.resource_mut::<InputState>().set_focused(false);
    apply_settings(world);
    assert_eq!(volumes(world), [0.0], "unfocused: muted");
    assert_eq!(
        world.resource::<Settings>().master_volume(),
        Some(0.8),
        "the settings stay as set"
    );
    for off in [Some(false), None] {
        world.resource_mut::<Settings>().set_mute_unfocused(off);
        apply_settings(world);
        assert_eq!(volumes(world), [0.8], "{off:?}: no mute");
    }
}

#[test]
fn requested_display_merges_settings_over_the_live_display() {
    let dir = tempdir();
    let mut app = app_at(&dir, Config::default());
    let world = app.world_mut();
    let live = *world.resource::<DisplayState>();
    assert_eq!(requested_display(world), live, "nothing set: as it runs");

    world
        .resource_mut::<Settings>()
        .set_vsync(Some(!live.vsync));
    let requested = requested_display(world);
    assert_eq!(
        requested,
        DisplayState {
            vsync: !live.vsync,
            present_mode: None,
            ..live
        }
    );
    apply_settings(world);
    assert_eq!(pending(world), Some(requested), "what apply_settings sends");
    apply_request(world);

    // A window resized by hand shows its size (`D-169`); a set one wins.
    crate::display::sync_window_resolution(world, 1600, 900, None);
    let hand = Resolution {
        width: 1600,
        height: 900,
    };
    assert_eq!(requested_display(world).resolution, hand);
    world.resource_mut::<Settings>().set_resolution(Some(HD));
    assert_eq!(requested_display(world).resolution, HD);
    world
        .resource_mut::<Settings>()
        .set_display_mode(Some(DisplayMode::BorderlessFullscreen));
    assert_eq!(
        requested_display(world).display_mode,
        DisplayMode::BorderlessFullscreen
    );

    // Without the shipped config, an unset value is the live one.
    let mut bare = World::new();
    bare.insert_resource(live);
    assert_eq!(requested_display(&bare), live, "no Settings: as it runs");
    let mut settings = Settings::default();
    settings.set_resolution(Some(HD));
    bare.insert_resource(settings);
    assert_eq!(
        requested_display(&bare),
        DisplayState {
            resolution: HD,
            ..live
        }
    );
}
