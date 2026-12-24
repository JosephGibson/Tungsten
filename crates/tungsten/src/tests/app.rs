use super::{
    App, Boot, BootPacer, FrameClock, FrameEnd, RedrawSchedule, StartupTimings, compose_post_stack,
    drain_debug_draw, format_perf_physics_line, format_perf_systems_line, format_startup_line,
    frame_dt_secs, frame_interval_ms, is_action_map, is_reload_root, load_action_map_at_startup,
    manifest_reload_roots, redraw_schedule, resolve_startup_display, runtime_display_mode,
};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tungsten_core::post::{BloomParams, FadeParams, PostPass, PostStack, VignetteParams};
use tungsten_core::{
    AudioCommand, AudioCommands, CollisionEvent, CommandBuffer, Config, DisplayMode, DisplayState,
    Entity, EventQueue, InputState, KeyCode, ShakeEvent, SquashEvent, Stage, Time, World, system,
};
use tungsten_render::renderer::RenderError;
use tungsten_render::{QuadInstance, RenderOutcome, ScreenshotError};

#[derive(Debug, Clone, Copy)]
struct ExampleEvent;

#[test]
fn a_windows_run_writes_its_saves_behind_and_new_writes_each_before_it_returns() {
    use tungsten_core::SaveSlots;

    let dir =
        std::env::temp_dir().join(format!("tungsten_app_saves_behind_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = App::new(Config::default()).expect("App::new failed");
    // A game without a user folder has no slots to write, behind or not.
    app.start_saves_writer();
    assert!(!app.world().resource::<SaveSlots>().writes_behind());

    app.world_mut()
        .insert_resource(SaveSlots::new(Some(dir.join("saves"))));
    assert!(
        !app.world().resource::<SaveSlots>().writes_behind(),
        "the harness and the checks read a save's file as soon as it returns"
    );
    app.start_saves_writer();
    assert!(app.world().resource::<SaveSlots>().writes_behind());

    // A save made on the frame is read back at once, and in its slot's file
    // once the run's end has flushed.
    let slots = app.world().resource::<SaveSlots>().clone();
    slots
        .save_stamped(
            "slot-1",
            &7u32,
            &tungsten_core::SaveStamp::new(1, "0.1.0", 1),
        )
        .unwrap();
    assert!(
        slots
            .list()
            .unwrap()
            .slots
            .iter()
            .any(|slot| slot.name == "slot-1")
    );
    app.flush_saves();
    assert!(dir.join("saves").join("slot-1.json").exists());
    drop(slots);
    drop(app);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_windows_run_gives_the_world_system_workers_at_the_steps_count() {
    use tungsten_core::physics::PhysicsWorkers;
    use tungsten_core::workers::SystemWorkers;

    let count = |app: &App| {
        app.world()
            .get_resource::<SystemWorkers>()
            .map(SystemWorkers::participants)
    };
    let config: Config = serde_json::from_str(r#"{ "physics": { "workers": 3 } }"#).unwrap();
    let mut app = App::new(config).expect("App::new failed");
    assert_eq!(
        count(&app),
        None,
        "App::new maps serially, as the harness and the guards do"
    );
    app.start_workers();
    assert_eq!(count(&app), Some(3));

    // A game's own physics count sets the map's; its own map count stands.
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.world_mut().insert_resource(PhysicsWorkers::new(5));
    app.start_workers();
    assert_eq!(count(&app), Some(5));
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.world_mut().insert_resource(SystemWorkers::new(2));
    app.start_workers();
    assert_eq!(count(&app), Some(2));
    assert!(
        !app.world()
            .get_resource::<SystemWorkers>()
            .unwrap()
            .started(),
        "no thread starts before a map forks"
    );
}

#[test]
fn a_windows_run_gives_the_world_its_physics_workers_and_new_gives_none() {
    use tungsten_core::physics::PhysicsWorkers;

    let config: Config = serde_json::from_str(r#"{ "physics": { "workers": 3 } }"#).unwrap();
    let mut app = App::new(config).expect("App::new failed");
    assert!(
        !app.world().has_resource::<PhysicsWorkers>(),
        "App::new steps on the calling thread, as the harness and the guards do"
    );
    app.start_physics_workers();
    // The workers park between forks unless `physics.worker_spin_ms` asks
    // them to spin (`D-300`, `D-304`).
    assert_eq!(
        app.world().get_resource::<PhysicsWorkers>(),
        Some(&PhysicsWorkers::new(3))
    );

    // 0, the default, is automatic; 1 is the serial step.
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.start_physics_workers();
    assert_eq!(
        app.world().get_resource::<PhysicsWorkers>(),
        Some(&PhysicsWorkers::auto())
    );
    let config: Config = serde_json::from_str(r#"{ "physics": { "workers": 1 } }"#).unwrap();
    let mut app = App::new(config).expect("App::new failed");
    app.start_physics_workers();
    assert_eq!(
        app.world().get_resource::<PhysicsWorkers>(),
        Some(&PhysicsWorkers::SERIAL)
    );

    // The key's own time is kept, 0 parking a worker at once.
    for (millis, json) in [
        (0, r#"{ "physics": { "workers": 4, "worker_spin_ms": 0 } }"#),
        (3, r#"{ "physics": { "workers": 4, "worker_spin_ms": 3 } }"#),
    ] {
        let config: Config = serde_json::from_str(json).unwrap();
        let mut app = App::new(config).expect("App::new failed");
        app.start_physics_workers();
        let workers = *app.world().get_resource::<PhysicsWorkers>().unwrap();
        assert_eq!(workers.participants(), 4);
        assert_eq!(workers.spin(), Duration::from_millis(millis));
    }

    // A game's own resource stands.
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.world_mut().insert_resource(PhysicsWorkers::new(2));
    app.start_physics_workers();
    assert_eq!(
        app.world().get_resource::<PhysicsWorkers>(),
        Some(&PhysicsWorkers::new(2))
    );

    // Past 64 is refused where the config is checked.
    let mut bad = Config::default();
    bad.physics.workers = 65;
    let error = App::new(bad).err().expect("refused").to_string();
    assert!(error.contains("physics.workers"), "{error}");
    let mut bad = Config::default();
    bad.physics.worker_spin_ms = 51;
    let error = App::new(bad).err().expect("refused").to_string();
    assert!(error.contains("physics.worker_spin_ms"), "{error}");
}

#[test]
fn the_app_takes_physics_and_particles_from_its_config() {
    let config: Config = serde_json::from_str(
        r#"{ "physics": { "gravity": [0, 900], "broadphase_cell": 64 },
             "particles": { "budget": 2500 } }"#,
    )
    .unwrap();
    let app = App::new(config).expect("App::new failed");
    let physics = app
        .world()
        .resource::<tungsten_core::physics::PhysicsConfig>();
    assert_eq!(physics.gravity, glam::Vec2::new(0.0, 900.0));
    assert_eq!(physics.broadphase_cell_size, 64.0);
    let engine = tungsten_core::physics::PhysicsConfig::default();
    assert_eq!(
        physics.substeps, engine.substeps,
        "the rest stays the engine's"
    );
    assert_eq!(
        app.world()
            .resource::<tungsten_core::ParticleBudget>()
            .global_cap,
        2500
    );

    // Without the sections, the engine's defaults.
    let app = App::new(Config::default()).expect("App::new failed");
    let physics = app
        .world()
        .resource::<tungsten_core::physics::PhysicsConfig>();
    assert_eq!(
        (physics.gravity, physics.broadphase_cell_size),
        (engine.gravity, engine.broadphase_cell_size)
    );
    assert_eq!(
        app.world()
            .resource::<tungsten_core::ParticleBudget>()
            .global_cap,
        10_000
    );

    // A cell built in code that is not above 0 is refused.
    let mut bad = Config::default();
    bad.physics.broadphase_cell = 0.0;
    let error = App::new(bad).err().expect("refused").to_string();
    assert!(error.contains("physics.broadphase_cell"), "{error}");
}

#[test]
fn register_event_is_idempotent_per_type() {
    let mut app = App::new(Config::default()).expect("App::new failed");
    let initial_flushers = app.world.registered_event_count();

    app.register_event::<ExampleEvent>();
    let after_first = app.world.registered_event_count();
    app.register_event::<ExampleEvent>();

    assert_eq!(after_first, initial_flushers + 1);
    assert_eq!(app.world.registered_event_count(), after_first);
    assert!(
        app.world
            .get_resource::<EventQueue<ExampleEvent>>()
            .is_some()
    );
}

#[test]
fn collision_event_is_pre_registered() {
    let mut app = App::new(Config::default()).expect("App::new failed");
    let initial_flushers = app.world.registered_event_count();

    app.register_event::<CollisionEvent>();

    assert_eq!(app.world.registered_event_count(), initial_flushers);
}

#[test]
fn m30_game_feel_events_are_pre_registered() {
    let app = App::new(Config::default()).expect("App::new failed");
    assert!(app.world.get_resource::<EventQueue<ShakeEvent>>().is_some());
    assert!(
        app.world
            .get_resource::<EventQueue<SquashEvent>>()
            .is_some()
    );
}

#[test]
fn the_app_registers_transform_and_visibility_and_a_games_own() {
    use serde::{Deserialize, Serialize};
    use tungsten_core::save::SaveRegistry;
    use tungsten_core::{Position, Transform, Visibility};

    #[derive(Serialize, Deserialize)]
    struct Gold(u32);

    #[derive(Serialize, Deserialize)]
    struct Weather {
        raining: bool,
    }

    let mut app = App::new(Config::default()).expect("App::new failed");
    app.register_saved::<Gold>("gold");
    app.register_saved::<Gold>("gold");
    app.register_saved_resource::<Weather>("weather");
    let registry = app.world.resource::<SaveRegistry>();
    assert_eq!(registry.component_name::<Transform>(), Some("transform"));
    assert_eq!(registry.component_name::<Visibility>(), Some("visibility"));
    assert_eq!(
        registry.component_name::<Position>(),
        Some("position"),
        "the default plugins' physics"
    );
    assert_eq!(registry.component_name::<Gold>(), Some("gold"));
    assert_eq!(registry.resource_name::<Weather>(), Some("weather"));
    assert_eq!(registry.component_version("gold"), Some(1));

    let bare = App::with_plugins(Config::default(), tungsten_core::PluginSet::new())
        .expect("App::with_plugins failed");
    let registry = bare.world.resource::<SaveRegistry>();
    assert_eq!(
        registry.component_names().collect::<Vec<_>>(),
        ["transform", "visibility"],
        "the app's own whichever plugins run"
    );
}

#[test]
fn startup_display_downgrades_invalid_resolution_to_engine_defaults() {
    let mut config = Config::default();
    config.window.width = 0;

    let resolved = resolve_startup_display(&config);
    assert_eq!(resolved, DisplayState::default());
}

#[test]
fn runtime_display_mode_downgrades_exclusive_fullscreen() {
    assert_eq!(
        runtime_display_mode(DisplayMode::ExclusiveFullscreen),
        DisplayMode::BorderlessFullscreen
    );
    assert_eq!(
        runtime_display_mode(DisplayMode::Windowed),
        DisplayMode::Windowed
    );
}

#[test]
fn redraw_schedule_waits_out_a_cap_or_redraws_at_once() {
    let frame_start = Instant::now();
    let budget = Duration::from_millis(50);
    for (case, cap, expected) in [
        (
            "capped at 50 ms",
            Some(budget),
            RedrawSchedule::At(frame_start + budget),
        ),
        ("uncapped", None, RedrawSchedule::Immediate),
    ] {
        assert_eq!(redraw_schedule(cap, frame_start), expected, "{case}");
    }
}

#[test]
fn frame_interval_spans_two_frame_starts() {
    let first = Instant::now();
    let second = first + Duration::from_micros(16_670);
    assert_eq!(frame_interval_ms(None, first), None);
    let interval = frame_interval_ms(Some(first), second).unwrap();
    assert!((interval - 16.67).abs() < 1e-3, "interval {interval}");
}

#[test]
fn frame_dt_caps_a_long_stall() {
    // 0.1 s is the step `physics_tunneling.rs` pins as safe for an awake pile.
    assert_eq!(frame_dt_secs(Duration::from_secs(2), false), 0.1);
}

#[test]
fn frame_dt_passes_a_normal_frame_through() {
    let dt = frame_dt_secs(Duration::from_millis(16), false);
    assert!((dt - 0.016).abs() < 1e-6, "dt {dt}");
}

#[test]
fn smoke_frame_dt_is_pinned_whatever_elapsed() {
    for elapsed in [
        Duration::ZERO,
        Duration::from_millis(16),
        Duration::from_secs(2),
    ] {
        assert_eq!(frame_dt_secs(elapsed, true), 1.0 / 60.0);
    }
}

#[test]
fn reload_roots_are_the_manifest_roots_when_the_app_declares_any() {
    let roots = vec![
        PathBuf::from("assets/manifest.json"),
        PathBuf::from("examples/01_platformer/assets/manifest.json"),
    ];
    // The path given to `enable_hot_reload` does not narrow the set.
    assert_eq!(manifest_reload_roots(&roots, Some(&roots[1])), roots);
    assert_eq!(manifest_reload_roots(&roots, None), roots);
}

#[test]
fn reload_roots_fall_back_to_the_hot_reload_manifest() {
    let manifest = Path::new("assets/manifest.json");
    assert_eq!(
        manifest_reload_roots(&[], Some(manifest)),
        vec![manifest.to_path_buf()]
    );
    assert!(manifest_reload_roots(&[], None).is_empty());
}

#[test]
fn an_edit_to_any_root_manifest_routes_to_the_manifest_reload() {
    let dir = std::env::temp_dir().join(format!("tungsten_reload_roots_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for sub in ["shared", "local"] {
        std::fs::create_dir_all(dir.join(sub)).unwrap();
        std::fs::write(dir.join(sub).join("manifest.json"), "{}").unwrap();
    }
    std::fs::write(dir.join("local").join("walk.json"), "{}").unwrap();

    // Roots as an app writes them: not canonical.
    let roots = vec![
        dir.join("shared").join("manifest.json"),
        dir.join("local")
            .join("..")
            .join("local")
            .join("manifest.json"),
    ];
    let canonical = |path: PathBuf| path.canonicalize().unwrap();

    for sub in ["shared", "local"] {
        assert!(
            is_reload_root(&canonical(dir.join(sub).join("manifest.json")), &roots),
            "an edit to the {sub} root must reload the manifest"
        );
    }
    assert!(!is_reload_root(
        &canonical(dir.join("local").join("walk.json")),
        &roots
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn hot_reload_kinds_ignore_extension_case() {
    for ext in ["png", "jpg", "json", "ttf", "wav", "tmj", "wgsl"] {
        let lower = super::reload_kind(&Path::new("a").join(format!("hero.{ext}")));
        let upper = format!("hero.{}", ext.to_ascii_uppercase());
        assert!(lower.is_some(), "a `.{ext}` file reloads");
        assert_eq!(
            super::reload_kind(&Path::new("a").join(&upper)),
            lower,
            "`{upper}` reloads as a `.{ext}` file does"
        );
    }
    assert_eq!(super::reload_kind(Path::new("a/notes.txt")), None);
}

#[test]
fn only_the_pinned_input_json_reloads_as_the_action_map() {
    let dir = std::env::temp_dir().join(format!("tungsten_action_map_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("assets").join("levels")).unwrap();
    for file in [dir.join("input.json"), dir.join("assets/levels/input.json")] {
        std::fs::write(file, "{}").unwrap();
    }
    let canonical = |path: PathBuf| path.canonicalize().unwrap();
    // The pinned path as an app holds it: not canonical.
    let pinned = dir.join("assets").join("..").join("input.json");

    assert!(is_action_map(&canonical(dir.join("input.json")), &pinned));
    assert!(!is_action_map(
        &canonical(dir.join("assets/levels/input.json")),
        &pinned
    ));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn audio_commands_are_discarded_without_an_output_device() {
    let mut app = App::new(Config::default()).unwrap();
    app.world
        .get_resource_mut::<tungsten_core::AudioCommands>()
        .unwrap()
        .stop_all();
    app.stage_audio();
    assert!(
        app.world
            .get_resource_mut::<tungsten_core::AudioCommands>()
            .unwrap()
            .drain()
            .is_empty()
    );
}

#[test]
fn perf_systems_line_keeps_order_and_sanitizes_names() {
    let timings = vec![
        ("physics_step".to_string(), 1.234),
        ("my system=2".to_string(), 0.5),
    ];
    assert_eq!(
        format_perf_systems_line(&timings),
        "systems: physics_step=1.23ms my_system_2=0.50ms"
    );
}

#[test]
fn perf_physics_line_lists_counts_in_parser_order() {
    assert_eq!(
        format_perf_physics_line(&tungsten_core::physics::PhysicsBuffers::default()),
        "physics: proxies=0 dynamic=0 sleeping=0 pairs=0 contacts=0"
    );
}

fn half_fade() -> PostPass {
    PostPass::Fade(FadeParams {
        progress: 0.5,
        color: [0.0, 0.0, 0.0, 1.0],
    })
}

#[test]
fn transition_pass_is_appended_after_user_stack() {
    let mut user = PostStack::new();
    user.push(PostPass::Pixelate(4.0));
    user.push(PostPass::Pixelate(2.0));
    // Last frame's passes must not survive in the scratch.
    let mut scratch = PostStack::new();
    scratch.push(PostPass::Pixelate(99.0));

    let composed = compose_post_stack(&user, &[], true, Some(half_fade()), &mut scratch);
    assert_eq!(
        composed.0,
        [
            PostPass::Pixelate(4.0),
            PostPass::Pixelate(2.0),
            half_fade()
        ]
    );
    assert_eq!(user.len(), 2, "the user's stack is not edited");

    // An empty user stack draws the transition pass alone.
    let empty = PostStack::new();
    let composed = compose_post_stack(&empty, &[], true, Some(half_fade()), &mut scratch);
    assert_eq!(composed.0, [half_fade()]);
}

#[test]
fn no_transition_leaves_user_stack_untouched() {
    let mut user = PostStack::new();
    user.push(PostPass::Pixelate(4.0));
    let mut scratch = PostStack::new();

    let composed = compose_post_stack(&user, &[], true, None, &mut scratch);
    assert!(
        std::ptr::eq(composed, &raw const user),
        "the user's stack is drawn as is"
    );
    assert_eq!(composed.0, [PostPass::Pixelate(4.0)]);
    assert!(scratch.is_empty());
}

fn bloom() -> PostPass {
    PostPass::Bloom(BloomParams::default())
}

fn vignette() -> PostPass {
    PostPass::Vignette(VignetteParams::default())
}

#[test]
fn bloom_off_drops_bloom_from_the_drawn_stack() {
    let mut user = PostStack::new();
    user.push(bloom());
    user.push(PostPass::Pixelate(4.0));
    let tail = [bloom(), vignette()];
    let mut scratch = PostStack::new();
    let composed = compose_post_stack(&user, &tail, false, Some(half_fade()), &mut scratch);
    assert_eq!(
        composed.0,
        [PostPass::Pixelate(4.0), vignette(), half_fade()],
        "no Bloom from the stack or the tail"
    );
    let composed = compose_post_stack(&user, &[], false, None, &mut scratch);
    assert_eq!(composed.0, [PostPass::Pixelate(4.0)]);
    assert_eq!(user.len(), 2, "the user's stack keeps its Bloom");
    let composed = compose_post_stack(&user, &[], true, None, &mut scratch);
    assert_eq!(composed.0, [bloom(), PostPass::Pixelate(4.0)], "Bloom on");
}

#[test]
fn the_tail_draws_after_the_game_stack_and_before_the_transition() {
    let mut user = PostStack::new();
    user.push(PostPass::Pixelate(4.0));
    let mut scratch = PostStack::new();
    scratch.push(PostPass::Pixelate(99.0));
    let composed = compose_post_stack(&user, &[vignette()], true, Some(half_fade()), &mut scratch);
    assert_eq!(
        composed.0,
        [PostPass::Pixelate(4.0), vignette(), half_fade()]
    );
    let composed = compose_post_stack(&user, &[vignette()], true, None, &mut scratch);
    assert_eq!(composed.0, [PostPass::Pixelate(4.0), vignette()]);
}

#[test]
fn an_empty_tail_with_bloom_on_draws_the_game_stack_itself() {
    let mut user = PostStack::new();
    user.push(bloom());
    let mut scratch = PostStack::new();
    let composed = compose_post_stack(&user, &[], true, None, &mut scratch);
    assert!(std::ptr::eq(composed, &raw const user), "Bloom on");
    let mut plain = PostStack::new();
    plain.push(vignette());
    let composed = compose_post_stack(&plain, &[], false, None, &mut scratch);
    assert!(
        std::ptr::eq(composed, &raw const plain),
        "Bloom off over a stack without Bloom copies nothing either"
    );
    assert!(scratch.is_empty());
}

/// One frame on an app with no window, renderer or audio device, at 60 Hz.
fn headless_frame(app: &mut App) -> FrameEnd {
    app.run_frame(Instant::now(), FrameClock::Pinned(1.0 / 60.0), |_| {})
}

#[test]
fn startup_time_is_excluded_from_the_next_frame_dt() {
    // The `Startup` stage runs inside the first frame; its time must not
    // reach the second frame's dt, as the startup hook's does not (2.3).
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.add_system_to(
        Stage::Startup,
        system("slow_boot", |_: &mut World| {
            std::thread::sleep(Duration::from_millis(20));
        }),
    );
    app.resolve_schedule().expect("resolves");
    let first = app.run_frame(Instant::now(), FrameClock::Wall, |_| {});
    assert_eq!(first, FrameEnd::Completed);
    let second = app.run_frame(Instant::now(), FrameClock::Wall, |_| {});
    assert_eq!(second, FrameEnd::Completed);
    let dt = app.world.get_resource::<Time>().expect("Time").real_delta();
    assert!(
        dt < 0.020,
        "the second frame's dt {dt} includes the startup stage"
    );
}

#[test]
fn clock_a_wall_frame_after_a_stall_reads_the_capped_real_dt() {
    // `D-088`: a stall reaches the clock capped. The previous frame time is
    // set a second back instead of sleeping.
    let mut app = App::new(Config::default()).unwrap();
    app.smoke_frames_remaining = None;
    app.last_frame = Some(
        Instant::now()
            .checked_sub(Duration::from_secs(1))
            .expect("the monotonic clock is past one second"),
    );
    let end = app.run_frame(Instant::now(), FrameClock::Wall, |_| {});
    assert_eq!(end, FrameEnd::Completed);
    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.real_delta(), 0.1);
    assert_eq!(time.game_delta(), 0.1);
    assert_eq!(time.frame(), 1);
}

#[test]
fn clock_a_pinned_frame_reads_its_dt_running_or_paused() {
    // `D-110`: a pinned dt is taken as given, above the window loop's cap; a paused game clock
    // still reads the frame's real time.
    for (case, paused, game) in [("running", false, 0.25), ("paused", true, 0.0)] {
        let mut app = App::new(Config::default()).unwrap();
        if paused {
            app.world.get_resource_mut::<Time>().unwrap().pause();
        }
        let end = app.run_frame(Instant::now(), FrameClock::Pinned(0.25), |_| {});
        assert_eq!(end, FrameEnd::Completed, "{case}");
        let time = app.world.get_resource::<Time>().unwrap();
        assert_eq!(time.real_delta(), 0.25, "{case}: real_delta");
        assert_eq!(time.game_delta(), game, "{case}: game_delta");
        assert_eq!(time.delta(), game, "{case}: delta");
    }
}

#[test]
fn a_command_a_system_queues_is_applied_by_the_end_of_its_frame() {
    struct Marker;
    let mut app = App::new(Config::default()).unwrap();
    let mut queued = false;
    app.add_system(move |world| {
        if !queued {
            queued = true;
            let cmds = world.get_resource_mut::<CommandBuffer>().unwrap();
            let pending = cmds.spawn();
            cmds.insert_pending(pending, Marker);
        }
    });
    let before = app.world.entity_count();
    headless_frame(&mut app);
    assert_eq!(app.world.entity_count(), before + 1);
    assert_eq!(app.world.query::<(Entity, &Marker)>().count(), 1);
}

#[test]
fn a_registered_event_rotates_out_after_the_next_frame() {
    let mut app = App::new(Config::default()).unwrap();
    app.register_event::<ExampleEvent>();
    let mut sent = false;
    app.add_system(move |world| {
        if !sent {
            sent = true;
            world
                .get_resource_mut::<EventQueue<ExampleEvent>>()
                .unwrap()
                .send(ExampleEvent);
        }
    });
    headless_frame(&mut app);
    let queue = app
        .world
        .get_resource::<EventQueue<ExampleEvent>>()
        .unwrap();
    assert_eq!(queue.len(), 1);
    assert_eq!(queue.iter_current().count(), 0);
    headless_frame(&mut app);
    assert!(
        app.world
            .get_resource::<EventQueue<ExampleEvent>>()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn inspect_sees_the_frames_user_quad_extract() {
    let mut app = App::new(Config::default()).unwrap();
    app.set_extract_quads(|_| {
        vec![QuadInstance {
            position: [1.0, 2.0],
            size: [3.0, 4.0],
            color: [1.0, 0.5, 0.25, 1.0],
        }]
    });
    let mut seen = Vec::new();
    app.run_frame(Instant::now(), FrameClock::Pinned(1.0 / 60.0), |extract| {
        seen.clone_from(&extract.quads);
    });
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].position, [1.0, 2.0]);
    assert_eq!(seen[0].size, [3.0, 4.0]);
}

#[test]
fn audio_a_frame_queues_lands_in_the_capture_list_only_when_one_is_set() {
    let mut app = App::new(Config::default()).unwrap();
    app.add_system(|world| {
        world
            .get_resource_mut::<AudioCommands>()
            .unwrap()
            .stop_all();
    });

    headless_frame(&mut app);
    assert!(app.audio_capture.is_none());
    assert!(
        app.world
            .get_resource_mut::<AudioCommands>()
            .unwrap()
            .drain()
            .is_empty()
    );

    app.audio_capture = Some(Vec::new());
    headless_frame(&mut app);
    assert!(matches!(
        app.audio_capture.as_deref(),
        Some([AudioCommand::StopAll])
    ));
}

#[test]
fn audio_plays_past_a_sounds_voice_limit_in_one_frame_keep_the_last_ones() {
    use tungsten_core::assets::{SoundData, SoundRegistry};

    let mut app = App::new(Config::default()).unwrap();
    let mut sounds = SoundRegistry::new();
    let silence = || SoundData {
        samples: vec![0.0; 4],
        sample_rate: 44_100,
        channels: 1,
    };
    let hit = sounds.register("hit".into(), silence(), 1.0, false);
    let other = sounds.register("other".into(), silence(), 1.0, false);
    sounds.set_max_voices(hit, 4);
    app.world.insert_resource(sounds);
    app.add_system(move |world| {
        let audio = world.get_resource_mut::<AudioCommands>().unwrap();
        for _ in 0..16 {
            audio.play(hit);
        }
        audio.play(other);
    });
    app.audio_capture = Some(Vec::new());
    headless_frame(&mut app);
    let played: Vec<(tungsten_core::assets::AudioHandle, tungsten_core::Voice)> = app
        .audio_capture
        .as_deref()
        .unwrap()
        .iter()
        .filter_map(|command| match *command {
            AudioCommand::Play { handle, voice, .. } => Some((handle, voice)),
            _ => None,
        })
        .collect();
    // Voices count from 1: the last four of the sixteen, then the other.
    let mut audio = AudioCommands::new();
    let voices: Vec<tungsten_core::Voice> = (0..17).map(|_| audio.play(hit)).collect();
    assert_eq!(
        played,
        [
            (hit, voices[12]),
            (hit, voices[13]),
            (hit, voices[14]),
            (hit, voices[15]),
            (other, voices[16])
        ]
    );
}

/// A capture of `target_frame`, as `TUNGSTEN_CAPTURE_FRAME` arms it.
fn capture_frame(target_frame: u64) -> crate::capture::Capture {
    crate::capture::Capture::new(crate::capture::CaptureConfig {
        target_frame,
        path: PathBuf::from("shots/frame.png"),
        direct: false,
    })
}

#[test]
fn a_failed_render_ends_the_frame_and_is_the_runs_fatal_error() {
    let mut app = App::new(Config::default()).unwrap();
    let presented = RenderOutcome::Presented { capture: None };
    assert_eq!(app.settle_render(Ok(presented)), FrameEnd::Completed);
    assert_eq!(
        app.settle_render(Ok(RenderOutcome::Skipped)),
        FrameEnd::Completed
    );
    let failed = Err(RenderError::Surface("lost again".to_string()));
    assert_eq!(app.settle_render(failed), FrameEnd::RenderFailed);
    let error = app
        .take_run_error()
        .expect("the failed frame is the run's error");
    let message = format!("{error:#}");
    // Frames 1 (presented) and 2 (skipped) counted; frame 3 failed.
    assert!(message.contains("render failed at frame 3"), "{message}");
    assert!(message.contains("lost again"), "{message}");
}

#[test]
fn the_run_returns_the_capture_error_and_goes_on_after_it() {
    let mut app = App::new(Config::default()).unwrap();
    app.capture = Some(capture_frame(2));
    let presented = RenderOutcome::Presented { capture: None };
    assert_eq!(app.settle_render(Ok(presented)), FrameEnd::Completed);
    let failed_write = RenderOutcome::Presented {
        capture: Some(Err(ScreenshotError::MapFailed)),
    };
    // A capture error does not end the frame or the run.
    assert_eq!(app.settle_render(Ok(failed_write)), FrameEnd::Completed);
    assert_eq!(
        app.settle_render(Ok(RenderOutcome::Skipped)),
        FrameEnd::Completed
    );
    let error = app
        .take_run_error()
        .expect("the failed capture is the run's error");
    let message = format!("{error:#}");
    assert!(message.contains("capture frame 2"), "{message}");
    assert!(message.contains("buffer map failed"), "{message}");
}

#[test]
fn a_render_failure_wins_over_the_capture_error() {
    let mut app = App::new(Config::default()).unwrap();
    app.capture = Some(capture_frame(5));
    let failed = Err(RenderError::Surface("recreation failed".to_string()));
    assert_eq!(app.settle_render(failed), FrameEnd::RenderFailed);
    let error = app
        .take_run_error()
        .expect("the failed frame is the run's error");
    assert!(
        format!("{error:#}").contains("render failed at frame 1"),
        "{error:#}"
    );
}

#[test]
fn a_run_with_no_failure_and_no_capture_returns_no_error() {
    let mut app = App::new(Config::default()).unwrap();
    let presented = RenderOutcome::Presented { capture: None };
    assert_eq!(app.settle_render(Ok(presented)), FrameEnd::Completed);
    assert!(app.take_run_error().is_none());
}

#[test]
fn a_pressed_engine_exit_binding_ends_the_frame_after_update() {
    let mut app = App::new(Config::default()).unwrap();
    app.world
        .get_resource_mut::<InputState>()
        .unwrap()
        .key_down(KeyCode::Escape);
    assert_eq!(headless_frame(&mut app), FrameEnd::ExitRequested);
}

#[test]
fn an_invalid_game_id_set_in_code_is_an_error_naming_the_field() {
    let mut config = Config::default();
    config.game.id = Some("../x".to_string());
    let err = App::new(config)
        .err()
        .expect("App::new accepted game.id '../x'");
    assert!(err.to_string().contains("game.id"), "{err}");
}

#[test]
fn an_invalid_logging_level_set_in_code_is_an_error_naming_the_field() {
    let mut config = Config::default();
    config.logging.level = "verbose".to_string();
    let err = App::new(config)
        .err()
        .expect("App::new accepted logging.level 'verbose'");
    assert!(err.to_string().contains("logging.level"), "{err}");
}

/// A fresh folder for one test's user files.
fn user_tempdir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tungsten_app_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("settings")).unwrap();
    dir
}

fn config_at(dir: &Path) -> Config {
    let mut config = Config::default();
    config.game.user_folder = tungsten_core::UserFolder::At(dir.to_path_buf());
    config
}

#[test]
fn saved_settings_put_the_text_scale_on_the_tree_before_the_first_frame() {
    let dir = user_tempdir("text_scale");
    std::fs::write(
        dir.join("settings/settings.json"),
        r#"{ "text_scale": 1.5 }"#,
    )
    .unwrap();
    let app = App::new(config_at(&dir)).unwrap();
    assert_eq!(
        app.world.resource::<tungsten_core::UiTree>().text_scale(),
        1.5
    );
}

#[test]
fn settings_and_bindings_load_from_the_user_folder() {
    let dir = user_tempdir("user_files");
    std::fs::write(
        dir.join("settings/settings.json"),
        r#"{ "display": { "display_mode": "borderless_fullscreen", "resolution": { "width": 1600, "height": 900 }, "vsync": true }, "ui_scale": 1.25, "master_volume": 0.5 }"#,
    )
    .unwrap();
    std::fs::write(
        dir.join("settings/input.json"),
        r#"{ "actions": { "jump": [{ "kind": "key", "code": "KeyZ" }] } }"#,
    )
    .unwrap();

    let mut app = App::new(config_at(&dir)).unwrap();
    let state = *app.world.resource::<DisplayState>();
    assert_eq!(state.display_mode, DisplayMode::BorderlessFullscreen);
    assert_eq!(
        (state.resolution.width, state.resolution.height),
        (1600, 900)
    );
    assert!(state.vsync);
    assert_eq!(
        app.world.resource::<tungsten_core::ScaleFactor>().get(),
        1.25
    );
    let actions = app.world.resource::<tungsten_core::ActionMap>();
    assert_eq!(
        actions.bindings("jump"),
        &[tungsten_core::Binding::Key {
            code: KeyCode::KeyZ
        }]
    );
    assert_eq!(
        actions.user_layer_path(),
        Some(dir.join("settings/input.json").as_path())
    );

    app.audio_capture = Some(Vec::new());
    headless_frame(&mut app);
    assert!(
        matches!(
            app.audio_capture.as_deref(),
            Some([AudioCommand::SetMasterVolume(volume)]) if *volume == 0.5
        ),
        "{:?}",
        app.audio_capture
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_corrupt_user_file_never_stops_the_app() {
    let dir = user_tempdir("corrupt");
    std::fs::write(dir.join("settings/settings.json"), "{ \"ui_scale\": ").unwrap();
    std::fs::write(dir.join("settings/input.json"), "[1, 2").unwrap();

    let app = App::new(config_at(&dir)).expect("a file the game wrote never stops it");
    assert_eq!(
        *app.world.resource::<DisplayState>(),
        DisplayState::default()
    );
    assert_eq!(
        app.world.resource::<tungsten_core::ScaleFactor>().get(),
        1.0
    );
    assert_eq!(
        app.world
            .resource::<tungsten_core::ActionMap>()
            .bindings("jump"),
        tungsten_core::ActionMap::default_map().bindings("jump")
    );
    assert!(dir.join("settings/settings.json.bad").exists());
    assert!(dir.join("settings/input.json.bad").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_invalid_shipped_input_json_still_fails() {
    let dir = user_tempdir("invalid_shipped");
    let shipped = dir.join("input.json");
    std::fs::write(&shipped, "{ not json").unwrap();
    let user = dir.join("settings/input.json");
    std::fs::write(&user, r#"{ "actions": {} }"#).unwrap();

    let error = load_action_map_at_startup(&shipped, Some(&user)).unwrap_err();
    assert!(
        matches!(
            error.downcast_ref::<tungsten_core::ActionMapError>(),
            Some(tungsten_core::ActionMapError::Parse { .. })
        ),
        "{error:#}"
    );
    assert!(user.exists(), "the user file is not touched");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn without_a_folder_nothing_persists() {
    let mut config = Config::default();
    config.game.id = Some("tungsten-no-folder".into());
    config.game.user_folder = tungsten_core::UserFolder::Off;
    let mut app = App::new(config).unwrap();

    let settings = app.world.resource_mut::<tungsten_core::Settings>();
    assert_eq!(settings.path(), None);
    settings.set_master_volume(Some(0.0));
    assert!(matches!(
        settings.save(),
        Err(tungsten_core::settings::SettingsError::NoFolder)
    ));
    let actions = app.world.resource_mut::<tungsten_core::ActionMap>();
    assert_eq!(actions.user_layer_path(), None);
    let error = actions
        .replace_bindings_and_persist(
            "jump",
            vec![tungsten_core::Binding::Key {
                code: KeyCode::KeyX,
            }],
        )
        .unwrap_err();
    assert!(
        matches!(error, tungsten_core::ActionMapError::MissingSourcePath),
        "{error}"
    );
    assert!(
        !Path::new("input.json").exists(),
        "nothing is written to the working directory"
    );
}

/// A game folder holding one manifest root that names `sprites/hero.png`,
/// which exists unless `missing`.
fn check_folder(tag: &str, missing: bool) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("tungsten_app_check_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("assets/sprites")).unwrap();
    let dir = dir.canonicalize().unwrap();
    if !missing {
        image::RgbaImage::new(4, 4)
            .save(dir.join("assets/sprites/hero.png"))
            .unwrap();
    }
    let root = dir.join("assets/manifest.json");
    std::fs::write(
        &root,
        r#"{"sprites": {"hero": {"path": "sprites/hero.png"}}}"#,
    )
    .unwrap();
    (dir, root)
}

#[test]
fn run_check_writes_one_line_naming_the_manifest_and_fails_on_a_missing_sprite_file() {
    let (dir, root) = check_folder("missing", true);
    let mut app = App::new(Config::default()).unwrap();
    app.set_manifest_roots(vec![root]);
    let report = dir.join("report.txt");
    let err = app.run_check(&report, &dir, &|_| None).unwrap_err();
    assert!(err.to_string().contains("found 1 error,"), "{err}");
    let text = std::fs::read_to_string(&report).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1, "{text}");
    assert!(
        lines[0].starts_with("assets/manifest.json\tsprite 'hero' references missing file: "),
        "{text}"
    );
    assert!(lines[0].ends_with("assets/sprites/hero.png"), "{text}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_check_writes_an_empty_report_and_passes_on_clean_files() {
    let (dir, root) = check_folder("clean", false);
    let mut app = App::new(Config::default()).unwrap();
    // The reload root stands in when no composition roots are set.
    app.enable_hot_reload(&[dir.join("assets")], root);
    let report = dir.join("report.txt");
    app.run_check(&report, &dir, &|_| None).unwrap();
    assert_eq!(std::fs::read_to_string(&report).unwrap(), "");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Two copies of the rooms fixture's `hall`.
struct Halls;

impl tungsten_core::assets::RoomGenerator for Halls {
    fn version(&self) -> u32 {
        1
    }

    fn generate(&self, generation: &mut tungsten_core::assets::Generate<'_>) -> Result<(), String> {
        let hall = generation.template("hall")?;
        generation.add("a", hall.clone(), [0.0, 0.0])?;
        generation.add("b", hall, [320.0, 0.0])
    }
}

/// The rooms fixture through `run_check`, `Halls` registered when
/// `generator`, `TUNGSTEN_CHECK_SEEDS` as `seeds` gives it: the result and
/// the report's text.
fn check_rooms_fixture(generator: bool, seeds: Option<&str>) -> (anyhow::Result<()>, String) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static RUN: AtomicU32 = AtomicU32::new(0);
    let dir = crate::asset_loader::room::tests::fixture();
    let mut app = App::new(Config::default()).unwrap();
    if generator {
        app.register_generator("halls", Halls);
    }
    app.set_manifest_roots(vec![dir.join("manifest.json")]);
    let report = std::env::temp_dir().join(format!(
        "tungsten_app_seeds_{}_{}.txt",
        std::process::id(),
        RUN.fetch_add(1, Ordering::SeqCst)
    ));
    let env = |name: &str| {
        (name == "TUNGSTEN_CHECK_SEEDS")
            .then(|| seeds.map(std::ffi::OsString::from))
            .flatten()
    };
    let result = app.run_check(&report, &dir, &env);
    let text = std::fs::read_to_string(&report).unwrap();
    let _ = std::fs::remove_file(&report);
    (result, text)
}

#[test]
fn run_check_reads_the_seeds_variable() {
    let (result, text) = check_rooms_fixture(true, Some("5+3"));
    result.unwrap();
    assert_eq!(
        text,
        "#\tgenerator `halls` (version 1): seeds 5+3, 6 rooms\n"
    );
    let (result, text) = check_rooms_fixture(true, None);
    result.unwrap();
    assert_eq!(
        text, "#\tgenerator `halls` (version 1): seeds 0+16, 32 rooms\n",
        "unset: 0+16"
    );
    let (result, text) = check_rooms_fixture(true, Some("5-3"));
    let err = result.unwrap_err();
    assert!(err.to_string().contains("found 1 error,"), "{err}");
    assert_eq!(
        text, "\tTUNGSTEN_CHECK_SEEDS `5-3`: expected <first>+<count>, two whole numbers\n",
        "one finding with no file"
    );
}

#[test]
fn run_check_without_a_generator_writes_what_it_wrote_before() {
    // The clean rooms fixture: an empty report, whatever the variable says.
    for seeds in [None, Some("5+3"), Some("garbage")] {
        let (result, text) = check_rooms_fixture(false, seeds);
        assert!(result.is_ok(), "{seeds:?}");
        assert_eq!(text, "", "{seeds:?}");
    }
    // A failing check's one line, as before.
    let (dir, root) = check_folder("seeds", true);
    let mut app = App::new(Config::default()).unwrap();
    app.set_manifest_roots(vec![root]);
    let report = dir.join("report.txt");
    let env = |name: &str| (name == "TUNGSTEN_CHECK_SEEDS").then(|| "0+500".into());
    let err = app.run_check(&report, &dir, &env).unwrap_err();
    assert!(err.to_string().contains("found 1 error,"), "{err}");
    let text = std::fs::read_to_string(&report).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(
        text.starts_with("assets/manifest.json\tsprite 'hero' references missing file: "),
        "{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn startup_queues_shipped_volumes_below_one() {
    use tungsten_core::AudioBus;
    let drain = |app: &mut App| {
        let mut queued = Vec::new();
        for command in app.world.resource_mut::<AudioCommands>().drain() {
            match command {
                AudioCommand::SetMasterVolume(volume) => queued.push((None, volume)),
                AudioCommand::SetBusVolume { bus, volume, .. } => queued.push((Some(bus), volume)),
                _ => {}
            }
        }
        queued
    };
    let dir = user_tempdir("shipped_volumes");
    let mut config = config_at(&dir);
    config.audio.master_volume = 0.8;
    config.audio.bus_volumes.insert(AudioBus::Music, 0.5);
    config.audio.bus_volumes.insert(AudioBus::Effects, 1.0);
    let mut app = App::new(config.clone()).unwrap();
    assert_eq!(
        drain(&mut app),
        [(None, 0.8), (Some(AudioBus::Music), 0.5)],
        "a shipped volume of 1 is the mixer's own and queues nothing"
    );
    std::fs::write(
        dir.join("settings/settings.json"),
        r#"{ "master_volume": 1.0, "bus_volumes": { "effects": 0.25 } }"#,
    )
    .unwrap();
    let mut restarted = App::new(config).unwrap();
    assert_eq!(
        drain(&mut restarted),
        [
            (None, 1.0),
            (Some(AudioBus::Music), 0.5),
            (Some(AudioBus::Effects), 0.25)
        ],
        "a set volume queues whatever its level, over the shipped one"
    );
    assert!(
        drain(&mut App::new(Config::default()).unwrap()).is_empty(),
        "nothing shipped or set, nothing queued"
    );
    let mut bad = Config::default();
    bad.audio.master_volume = f32::NAN;
    let err = App::new(bad)
        .err()
        .expect("App::new accepted a NaN master volume");
    assert!(err.to_string().contains("audio.master_volume"), "{err}");
}

#[test]
fn the_startup_line_names_every_timing() {
    let timings = StartupTimings {
        window: 1.0,
        renderer: 2.5,
        boot: 0.0,
        load: 30.25,
        sprites: None,
        sounds: None,
        pack: None,
        startup: 4.0,
        audio: 5.0,
        first_frame: Some(61.5),
        loaded: 50.0,
        boot_frames: 0,
        slice_max: 0.0,
    };
    let line = format_startup_line(&timings);
    assert_eq!(
        line,
        "startup: window=1.00ms renderer=2.50ms boot=0.00ms load=30.25ms sprites=n/a \
         sounds=n/a pack=n/a startup=4.00ms audio=5.00ms first_frame=61.50ms loaded=50.00ms \
         boot_frames=0 slice_max=0.00ms"
    );
    // Every field the `startup` probe returns, by name.
    let fields = serde_json::to_value(timings).unwrap();
    for name in fields.as_object().unwrap().keys() {
        assert!(
            line.contains(&format!(" {name}=")),
            "{name} missing: {line}"
        );
    }
}

/// A config whose `assets` section names `manifest`, its reload as given.
fn config_naming(manifest: &Path, hot_reload: Option<bool>) -> Config {
    let mut config = Config::default();
    config.assets.manifest = Some(manifest.to_path_buf());
    config.assets.hot_reload = hot_reload;
    config
}

#[test]
fn a_config_without_a_manifest_sets_no_root() {
    let app = App::new(Config::default()).unwrap();
    assert!(app.manifest_roots.is_empty());
    assert_eq!(app.hot_reload_dirs, None);
    assert_eq!(app.manifest_path, None);
}

#[test]
fn a_named_manifest_becomes_the_root_with_debug_reload() {
    let dir = user_tempdir("named_manifest");
    let folder = dir.join("assets");
    let manifest = folder.join("manifest.json");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(&manifest, "{}").unwrap();

    // Unset, the reload follows the build: on in a debug build.
    let app = App::new(config_naming(&manifest, None)).unwrap();
    assert_eq!(app.manifest_roots, std::slice::from_ref(&manifest));
    let debug = cfg!(debug_assertions);
    assert_eq!(app.hot_reload_dirs, debug.then(|| vec![folder.clone()]));
    assert_eq!(app.manifest_path, debug.then(|| manifest.clone()));

    let app = App::new(config_naming(&manifest, Some(true))).unwrap();
    assert_eq!(app.hot_reload_dirs, Some(vec![folder]));
    assert_eq!(app.manifest_path, Some(manifest.clone()));

    let app = App::new(config_naming(&manifest, Some(false))).unwrap();
    assert_eq!(app.manifest_roots, [manifest]);
    assert_eq!(app.hot_reload_dirs, None);
    assert_eq!(app.manifest_path, None);
}

#[test]
fn a_named_manifest_that_is_missing_fails_the_app() {
    let dir = user_tempdir("missing_manifest");
    let err = App::new(config_naming(&dir.join("manifest.json"), None))
        .err()
        .expect("App::new accepted a missing manifest");
    assert!(err.to_string().contains("assets.manifest"), "{err}");
}

#[test]
fn set_manifest_roots_and_enable_hot_reload_replace_the_configs() {
    let dir = user_tempdir("replaced_manifest");
    let manifest = dir.join("manifest.json");
    std::fs::write(&manifest, "{}").unwrap();
    let mut app = App::new(config_naming(&manifest, Some(true))).unwrap();
    assert_eq!(app.hot_reload_dirs, Some(vec![dir.clone()]));

    let game = PathBuf::from("game/assets/manifest.json");
    app.set_manifest_roots(vec![game.clone()]);
    assert_eq!(app.manifest_roots, std::slice::from_ref(&game));
    app.enable_hot_reload(&[PathBuf::from("game/assets")], game.clone());
    assert_eq!(
        app.hot_reload_dirs,
        Some(vec![PathBuf::from("game/assets")])
    );
    assert_eq!(app.manifest_path, Some(game));
}

#[test]
fn boot_frames_run_slices_until_the_plan_ends() {
    use std::cell::Cell;
    // A clock the test sets: each unit takes 5 ms.
    let start = Instant::now();
    let now = Cell::new(start);
    let mut clock = || now.get();
    let mut left = 20;
    let mut run = || {
        if left == 0 {
            return None;
        }
        left -= 1;
        now.set(now.get() + Duration::from_millis(5));
        Some(Ok(()))
    };
    let mut pacer = BootPacer::default();
    let mut steps = Vec::new();
    loop {
        let step = pacer.redraw(&mut clock, &mut run).unwrap();
        let at = now.get().duration_since(start).as_millis();
        steps.push((step.ran, step.view, step.done, at));
        if step.done {
            break;
        }
    }
    assert_eq!(
        steps,
        [
            // The view before any unit runs.
            (0, true, false, 0),
            // 12 ms slices, a unit that starts finishing.
            (3, false, false, 15),
            (3, false, false, 30),
            // A view once 33 ms have passed since the last.
            (3, true, false, 45),
            (3, false, false, 60),
            (3, false, false, 75),
            (3, true, false, 90),
            // The last two units, and the plan ends.
            (2, false, true, 100),
        ]
    );
    assert_eq!(pacer.slice_max(), Duration::from_millis(15));
}

/// A boot's redraws by a test's clock: `units` of 5 ms each, and `between`
/// passing between two redraws; each step's units, view, end and idle
/// milliseconds, and its milliseconds from the first.
fn boot_steps(
    pacer: &mut BootPacer,
    units: u32,
    between: Duration,
) -> Vec<(usize, bool, bool, u128, u128)> {
    use std::cell::Cell;
    let start = Instant::now();
    let now = Cell::new(start);
    let mut clock = || now.get();
    let mut left = units;
    let mut run = || {
        if left == 0 {
            return None;
        }
        left -= 1;
        now.set(now.get() + Duration::from_millis(5));
        Some(Ok(()))
    };
    let mut steps = Vec::new();
    loop {
        let step = pacer.redraw(&mut clock, &mut run).unwrap();
        let at = now.get().duration_since(start).as_millis();
        steps.push((step.ran, step.view, step.done, step.idle.as_millis(), at));
        if step.done {
            return steps;
        }
        assert!(steps.len() < 100, "the boot never ended: {steps:?}");
        now.set(now.get() + between);
    }
}

#[test]
fn the_boot_holds_until_its_hold_has_passed() {
    // Four units of 5 ms, 10 ms between redraws, and a 100 ms hold.
    let mut pacer = BootPacer::holding(Duration::from_millis(100));
    let steps = boot_steps(&mut pacer, 4, Duration::from_millis(10));
    assert_eq!(
        steps,
        [
            (0, true, false, 0, 0),
            (3, false, false, 0, 25),
            // The plan ends at 40 ms; the boot holds, the view still drawing
            // once 33 ms have passed since the last, and each redraw idle
            // until the next view or the hold's end.
            (1, true, false, 33, 40),
            (0, false, false, 23, 50),
            (0, false, false, 13, 60),
            (0, false, false, 3, 70),
            (0, true, false, 20, 80),
            (0, false, false, 10, 90),
            // The hold has passed: the boot ends.
            (0, false, true, 0, 100),
        ]
    );
    assert!((pacer.secs() - 0.1).abs() < 1e-6, "{}", pacer.secs());
    assert!((pacer.hold() - 0.1).abs() < 1e-6);
}

#[test]
fn a_load_past_the_hold_ends_the_boot_at_once() {
    // Twenty units of 5 ms against a 30 ms hold: the redraw that ends the
    // plan ends the boot, as with no hold.
    let mut held = BootPacer::holding(Duration::from_millis(30));
    let steps = boot_steps(&mut held, 20, Duration::ZERO);
    let unheld = boot_steps(&mut BootPacer::default(), 20, Duration::ZERO);
    assert_eq!(steps, unheld);
    assert_eq!(steps.last(), Some(&(2, false, true, 0, 100)));
    assert!(steps.iter().all(|step| step.3 == 0), "a load has no idle");
}

#[test]
fn a_script_run_holds_nothing() {
    let group = tungsten_core::assets::manifest::BootGroup {
        hold: Some(1.5),
        ..Default::default()
    };
    let mut app = App::new(Config::default()).unwrap();
    assert_eq!(app.boot_hold(&group), Duration::from_millis(1500));
    let script =
        tungsten_core::script::Script::parse(r#"{"version": 1, "frames": 1, "steps": []}"#)
            .unwrap();
    app.script = Some(crate::script::ScriptRunner::new(script, "boot.json", true));
    assert_eq!(
        app.boot_hold(&group),
        Duration::ZERO,
        "a script run's boot is not watched"
    );
    // Its pacer ends the boot on the redraw that ends the plan.
    let mut pacer = BootPacer::holding(app.boot_hold(&group));
    let steps = boot_steps(&mut pacer, 4, Duration::from_millis(10));
    assert_eq!(steps.last(), Some(&(1, false, true, 0, 40)));
}

#[test]
fn a_boot_frame_counts_for_no_script_smoke_or_capture() {
    let env = |name: &str| (name == "TUNGSTEN_SMOKE_FRAMES").then(|| "3".into());
    let mut app = App::build(
        Config::default(),
        crate::plugins::DefaultPlugins::set(),
        &env,
    )
    .unwrap();
    app.capture = Some(capture_frame(1));
    let script = tungsten_core::script::Script::parse(
        r#"{"version": 1, "frames": 1, "steps": [
            {"frame": 1, "assert": {"probe": "frame", "op": "==", "value": 1}}
        ]}"#,
    )
    .unwrap();
    app.script = Some(crate::script::ScriptRunner::new(script, "boot.json", true));
    app.resolve_schedule().unwrap();

    // A boot with no manifest: its first redraw draws the view, the next
    // ends it.
    app.boot = Some(Boot::default());
    app.boot_redraw(&mut Instant::now).unwrap();
    assert!(app.boot.is_some());
    app.boot_redraw(&mut Instant::now).unwrap();
    assert!(
        app.boot.is_none(),
        "an empty plan ends on its second redraw"
    );

    // No stage ran, and nothing counted a frame.
    assert!(!app.startup_done);
    assert_eq!(app.frames_rendered, 0);
    assert_eq!(app.smoke_frames_remaining, Some(3));
    assert_eq!(app.world.resource::<Time>().frame(), 0);
    assert!(app.capture.as_ref().unwrap().armed_for(1).is_some());
    assert!(
        app.world.has_resource::<StartupTimings>(),
        "written once loaded"
    );

    // The next frame is frame 1, the script's first.
    assert_eq!(headless_frame(&mut app), FrameEnd::Completed);
    assert!(app.startup_done);
    assert_eq!(app.world.resource::<Time>().frame(), 1);
    let report = app.script.take().unwrap().finish(
        &mut app.world,
        tungsten_core::script::Ending::GameExit,
        None,
    );
    assert!(report.passed, "{report:#?}");
}

#[test]
fn input_during_boot_is_dropped() {
    let mut app = App::new(Config::default()).unwrap();
    assert!(!app.drops_window_input());
    app.boot = Some(Boot::default());
    assert!(
        app.drops_window_input(),
        "key and pointer events wait out the boot"
    );
    // Whatever is held when the boot ends releases with no edges, so frame
    // 1 sees no boot input.
    let focused = app.world.resource::<InputState>().focused();
    app.world
        .resource_mut::<InputState>()
        .key_down(KeyCode::KeyA);
    app.finish_boot();
    assert!(!app.drops_window_input());
    let input = app.world.resource::<InputState>();
    assert!(!input.is_pressed(KeyCode::KeyA));
    assert!(!input.just_pressed(KeyCode::KeyA) && !input.just_released(KeyCode::KeyA));
    assert_eq!(input.focused(), focused);
}

#[test]
fn a_shown_pointer_sprite_hides_the_system_cursor() {
    use tungsten_core::ui::{PointerSprite, UiTree};
    let mut app = App::new(Config::default()).unwrap();
    let sprite = app
        .world
        .resource_mut::<tungsten_core::AssetRegistry>()
        .intern_sprite("cursor");
    let arrow = PointerSprite::new(sprite, glam::Vec2::splat(16.0), glam::Vec2::new(1.0, 2.0));
    app.world
        .resource_mut::<UiTree>()
        .set_pointer_sprite(Some(arrow));
    app.stage_cursor();
    assert!(!app.cursor_hidden(), "set but not shown");

    app.world.resource_mut::<UiTree>().show_pointer_sprite(true);
    app.world
        .resource_mut::<tungsten_core::InputState>()
        .update_cursor_position(120.0, 80.0);
    app.stage_cursor();
    assert!(app.cursor_hidden(), "shown, the system cursor hides");
    let tree = app.world.resource::<UiTree>();
    let root = tree
        .roots()
        .iter()
        .copied()
        .find(|root| tree.key(*root) == Some(tungsten_core::ui::POINTER_KEY))
        .expect("the pointer's root");
    assert_eq!(
        tree.translation(root),
        Some(glam::Vec2::new(120.0, 80.0)),
        "at the pointer"
    );

    app.world
        .resource_mut::<UiTree>()
        .show_pointer_sprite(false);
    app.stage_cursor();
    assert!(!app.cursor_hidden(), "hidden again, the cursor shows");
}

#[test]
fn the_configured_theme_applies_once_loaded() {
    use tungsten_core::ui::{Theme, UiThemeRegistry, UiTree};
    let mut config = Config::default();
    config.ui.theme = Some("shell".to_owned());
    let mut app = App::new(config).unwrap();
    app.stage_hot_reload();
    assert_eq!(
        app.world.resource::<UiTree>().theme_id(),
        None,
        "not loaded yet"
    );
    let mut theme = Theme::default();
    theme.tokens.colors.accent = [1, 2, 3, 255];
    app.world
        .resource_mut::<UiThemeRegistry>()
        .insert("shell", theme.clone());
    app.stage_hot_reload();
    let tree = app.world.resource::<UiTree>();
    assert_eq!(tree.theme_id(), Some("shell"), "applied once loaded");
    assert_eq!(tree.theme().tokens.colors.accent, [1, 2, 3, 255]);

    // Once: a theme the game sets after it stays.
    app.world
        .resource_mut::<UiTree>()
        .set_theme(Theme::default());
    app.stage_hot_reload();
    assert_eq!(app.world.resource::<UiTree>().theme_id(), None);
}

#[test]
fn the_configured_theme_is_on_for_the_first_frames_screens() {
    use tungsten_core::ui::{Theme, UiThemeRegistry, UiTree};
    /// The tree's theme when the startup system ran.
    struct Seen(Option<String>);
    let mut config = Config::default();
    config.ui.theme = Some("shell".to_owned());
    let mut app = App::new(config).unwrap();
    app.world
        .resource_mut::<UiThemeRegistry>()
        .insert("shell", Theme::default());
    app.add_system_to(
        Stage::Startup,
        system("seen", |world: &mut World| {
            let id = world.resource::<UiTree>().theme_id().map(str::to_owned);
            world.insert_resource(Seen(id));
        }),
    );
    app.resolve_schedule().unwrap();
    headless_frame(&mut app);
    let seen = app.world.resource::<Seen>();
    assert_eq!(seen.0.as_deref(), Some("shell"), "on before the update");
}

#[test]
fn the_configured_floor_and_reference_height_reach_the_scale_factor() {
    let mut config = Config::default();
    config.ui.reference_height = Some(720.0);
    config.ui.min_viewport = Some([731.0, 411.0]);
    config.ui.hud_corner = Some(tungsten_core::config::UiCorner::TopRight);
    let app = App::new(config).unwrap();
    let scale = app.world.resource::<tungsten_core::ScaleFactor>();
    assert_eq!(scale.reference_height(), Some(720.0));
    assert_eq!(scale.min_viewport(), Some(glam::Vec2::new(731.0, 411.0)));
    let hud = app.world.resource::<crate::debug_hud::DebugHud>();
    assert_eq!(hud.corner, crate::debug_hud::HudCorner::TopRight);

    let plain = App::new(Config::default()).unwrap();
    let scale = plain.world.resource::<tungsten_core::ScaleFactor>();
    assert_eq!(
        (scale.reference_height(), scale.min_viewport()),
        (None, None),
        "none unless set"
    );
}

#[test]
fn the_configured_page_reaches_the_scale_factor_and_the_tree() {
    use tungsten_core::ui::UiTree;
    let mut config = Config::default();
    config.ui.page = Some([1280.0, 720.0]);
    config.window.width = 2560;
    config.window.height = 1440;
    let app = App::new(config.clone()).unwrap();
    let scale = app.world.resource::<tungsten_core::ScaleFactor>();
    assert_eq!(scale.page(), Some(glam::Vec2::new(1280.0, 720.0)));
    assert_eq!(scale.get(), 2.0);
    assert!(app.world.resource::<UiTree>().snap());

    config.ui.scale = Some(0.75);
    let error = App::new(config).err().expect("a page beside a scale");
    assert!(format!("{error:#}").contains("ui.page"), "{error:#}");

    let plain = App::new(Config::default()).unwrap();
    let scale = plain.world.resource::<tungsten_core::ScaleFactor>();
    assert_eq!(scale.page(), None, "none unless set");
    assert!(!plain.world.resource::<UiTree>().snap());
}

// Debug draw through the isometric view (redo 8.12): the drain draws each
// ground point at its view point.

const DEBUG_RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];

/// A World under the isometric view holding `draw`.
fn isometric_debug(draw: tungsten_core::DebugDraw) -> World {
    let mut world = World::new();
    world.insert_resource(tungsten_core::Orientation::Isometric);
    world.insert_resource(draw);
    world
}

fn assert_close(actual: [f32; 2], expected: glam::Vec2, what: &str) {
    assert!(
        (glam::Vec2::from(actual) - expected).length() <= 1e-3,
        "{what}: {actual:?} for {expected}"
    );
}

#[test]
fn the_drain_draws_an_aabb_as_its_diamond_through_the_view() {
    use glam::Vec2;
    let mut draw = tungsten_core::DebugDraw::new();
    draw.draw_aabb(Vec2::ZERO, Vec2::new(32.0, 16.0), DEBUG_RED, 2.0);
    let mut world = isometric_debug(draw);
    let (quads, lines) = drain_debug_draw(&mut world);
    assert!(quads.is_empty(), "no quads under the view");
    // Ground corners (0, 0), (32, 0), (32, 16) and (0, 16) draw at (0, 0),
    // (32, 16), (16, 24) and (-16, 8): the diamond's four edges.
    let ends: Vec<([f32; 2], [f32; 2])> = lines.iter().map(|line| (line.a, line.b)).collect();
    assert_eq!(
        ends,
        [
            ([0.0, 0.0], [32.0, 16.0]),
            ([32.0, 16.0], [16.0, 24.0]),
            ([16.0, 24.0], [-16.0, 8.0]),
            ([-16.0, 8.0], [0.0, 0.0]),
        ]
    );
    assert!(
        lines
            .iter()
            .all(|line| line.thickness == 2.0 && line.color == DEBUG_RED)
    );
    assert!(world.resource::<tungsten_core::DebugDraw>().is_empty());
    // The plain view keeps today's four edge quads.
    let mut plain = World::new();
    let mut draw = tungsten_core::DebugDraw::new();
    draw.draw_aabb(Vec2::ZERO, Vec2::new(32.0, 16.0), DEBUG_RED, 2.0);
    plain.insert_resource(draw);
    let (quads, lines) = drain_debug_draw(&mut plain);
    assert_eq!((quads.len(), lines.len()), (4, 0));
    assert_eq!(quads[0].position, [0.0, 0.0]);
    assert_eq!(quads[0].size, [32.0, 2.0]);
}

#[test]
fn the_drain_converts_a_circle_and_a_line_through_the_view() {
    use glam::Vec2;
    let iso = tungsten_core::Orientation::Isometric;
    let mut draw = tungsten_core::DebugDraw::new();
    let centre = Vec2::new(40.0, 20.0);
    draw.draw_circle_with_segments(centre, 10.0, 4, DEBUG_RED, 1.0);
    draw.draw_line(Vec2::ZERO, Vec2::new(10.0, 10.0), DEBUG_RED, 1.0);
    let mut world = isometric_debug(draw);
    let (quads, lines) = drain_debug_draw(&mut world);
    assert!(quads.is_empty());
    assert_eq!(lines.len(), 5, "four segments and the line");
    // The circle's points, east, south, west and north of its centre on the
    // ground, each at its view point.
    let points =
        [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y, Vec2::X].map(|way| centre + way * 10.0);
    for (i, line) in lines[..4].iter().enumerate() {
        assert_close(line.a, iso.to_view(points[i]), "a segment's start");
        assert_close(line.b, iso.to_view(points[i + 1]), "a segment's end");
    }
    // Ground (0, 0) to (10, 10) draws straight down the screen.
    assert_eq!((lines[4].a, lines[4].b), ([0.0, 0.0], [0.0, 10.0]));
}

#[test]
fn the_cameras_shapes_land_on_their_view_rects_after_the_drain_through_the_view() {
    use glam::Vec2;
    use tungsten_core::{CameraController, CameraRig, CameraState, FollowRig, Transform};
    let mut world = isometric_debug(tungsten_core::DebugDraw::new());
    world.insert_resource(CameraState::new());
    let runner = world.spawn_with((Transform::from_position(Vec2::new(900.0, 300.0)),));
    let mut controller = CameraController::default();
    controller.rig =
        CameraRig::follow(FollowRig::of(runner).with_dead_zone(Vec2::new(200.0, 100.0)));
    controller.draw_shapes = true;
    world.insert_resource(controller);
    tungsten_core::camera::update(&mut world, Vec2::new(800.0, 600.0), 1.0 / 60.0)
        .expect("a camera");
    let frame = world.resource::<CameraController>().frame();
    let (zone, anchor) = (frame.dead_zone.unwrap(), frame.anchor.unwrap());
    let (quads, lines) = drain_debug_draw(&mut world);
    assert!(quads.is_empty());
    assert_eq!(
        lines.len(),
        6,
        "the zone's four edges and the anchor's cross"
    );
    // The zone's edges on its view rect, the cross on the drawn point of the
    // runner, ground (900, 300) at view (600, 600).
    assert_eq!(anchor, Vec2::new(600.0, 600.0));
    let corners = [
        zone.min,
        Vec2::new(zone.max.x, zone.min.y),
        zone.max,
        Vec2::new(zone.min.x, zone.max.y),
    ];
    for (i, line) in lines[..4].iter().enumerate() {
        assert_close(line.a, corners[i], "an edge's start");
        assert_close(line.b, corners[(i + 1) % 4], "an edge's end");
    }
    let across = (Vec2::from(lines[4].a) + Vec2::from(lines[4].b)) * 0.5;
    let down = (Vec2::from(lines[5].a) + Vec2::from(lines[5].b)) * 0.5;
    assert!((across - anchor).length() < 1e-3 && (down - anchor).length() < 1e-3);
    assert!(
        (lines[4].a[1] - lines[4].b[1]).abs() < 1e-3,
        "level on the screen"
    );
    assert!(
        (lines[5].a[0] - lines[5].b[0]).abs() < 1e-3,
        "plumb on the screen"
    );
}
