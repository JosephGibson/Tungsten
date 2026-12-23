//! Tabbed settings and the gameplay options: each tab's rows, the display
//! confirm and its revert, the focus mute, Reset and Back.

use std::num::NonZeroU32;

use tungsten::core::post::{BloomParams, ColorAdjustParams, PostPass, PostStack, VignetteParams};
use tungsten::core::ui::{UiKey, UiTree, WidgetId, WidgetKind, widgets};
use tungsten::core::{
    AudioBus, AudioCommand, CameraController, DisplayMode, DisplayState, FrameRateCap, InputState,
    KeyCode, MonitorInfo, Resolution, SaveSlots, ScaleFactor, Settings, Time, UserFolder,
    VideoMode,
};
use tungsten::kit::{Hit, damage};
use tungsten::screens::CONFIRM;
use tungsten::testing::UiHarness;
use tungsten::{WindowSize, shipped_volume};
use tungsten_template_basic::game;
use tungsten_template_basic::sample::CAMERA_SHAKE;
use tungsten_template_basic::save::SaveGame;
use tungsten_template_basic::shell::options::{BRIGHTNESS, GameOptions};
use tungsten_template_basic::shell::settings::{self, SETTINGS};
use tungsten_template_basic::shell::{AUTOSAVES, Difficulty};

use super::{
    click, harness, harness_with, health, player_entity, press, settle, start, tap, top,
    user_folder,
};

fn settings(harness: &UiHarness) -> &Settings {
    harness.world().resource::<Settings>()
}

fn options(harness: &UiHarness) -> GameOptions {
    *harness.world().resource::<GameOptions>()
}

fn set_focus(harness: &mut UiHarness, focused: bool) {
    harness
        .world_mut()
        .resource_mut::<InputState>()
        .set_focused(focused);
}

/// Focuses the control named `name` and taps `action` on it.
fn nudge(harness: &mut UiHarness, name: &str, action: &str) {
    let id = harness
        .find(name)
        .unwrap_or_else(|| panic!("no control '{name}'"));
    assert!(harness.focus(id));
    tap(harness, action);
}

/// The settings rows' keys by caption: a row's caption label takes its
/// control's name, so the tests read the control by its key.
const KEYS: [(&str, &str); 21] = [
    ("Window mode", "window_mode"),
    ("Window size", "window_size"),
    ("VSync", "vsync"),
    ("Frame rate limit", "frame_rate_limit"),
    ("Uncapped", "uncapped"),
    ("Bloom", "bloom"),
    ("Brightness", "brightness"),
    ("Apply", "apply"),
    ("Master", "master"),
    ("Music", "music"),
    ("Effects", "effects"),
    ("Mute when unfocused", "mute_unfocused"),
    ("UI scale", "ui_scale"),
    ("Text scale", "text_scale"),
    ("Keybindings…", "keybindings"),
    ("Reset all bindings", "reset_bindings"),
    ("Difficulty", "difficulty"),
    ("Screen shake", "screen_shake"),
    ("Damage numbers", "damage_numbers"),
    ("Pause when unfocused", "pause_unfocused"),
    ("Autosave", "autosave"),
];

/// The control of the setting row captioned `caption`, enabled or not.
fn control(harness: &UiHarness, caption: &str) -> Option<WidgetId> {
    let (_, key) = KEYS.iter().find(|(name, _)| *name == caption)?;
    harness.find_key(UiKey::new(key))
}

fn row_text(harness: &UiHarness, name: &str) -> String {
    harness
        .tree()
        .plain_text(control(harness, name).expect("a row"))
}

/// Plays the window's part, which the harness has none of: the live display
/// takes the windowed size `Settings` ask for, as a window does the frame
/// after an apply, so the Window size row, which shows the display as it
/// runs once its size was sent (`tungsten::requested_display`), shows it.
fn grant_size(harness: &mut UiHarness) {
    let size = settings(harness).resolution().expect("a size is set");
    let world = harness.world_mut();
    world.resource_mut::<DisplayState>().resolution = size;
    harness.step(1);
}

/// Opens Settings from the title, on its Display tab.
fn from_title(harness: &mut UiHarness) {
    press(harness, "Settings");
    assert_eq!(top(harness), Some(SETTINGS));
}

#[test]
fn a_display_revert_keeps_the_focus_mute() {
    let mut harness = harness();
    let world = harness.world_mut();
    world
        .resource_mut::<Settings>()
        .set_mute_unfocused(Some(true));
    from_title(&mut harness);
    press(&mut harness, "Window mode");
    press(&mut harness, "Apply");
    assert_eq!(top(&harness), Some(CONFIRM));
    set_focus(&mut harness, false);
    // From the focus loss through the countdown's end and its revert.
    for frame in 0..700 {
        harness.harness_mut().clear_audio_log();
        harness.step(1);
        let volumes = harness.harness().master_volumes();
        assert!(
            volumes.iter().all(|volume| *volume == 0.0),
            "frame {frame}: {volumes:?}"
        );
    }
    assert_eq!(top(&harness), Some(SETTINGS), "the countdown reverted");
    assert_eq!(settings(&harness).display_mode(), None);
    set_focus(&mut harness, true);
    harness.harness_mut().clear_audio_log();
    harness.step(1);
    assert_eq!(
        harness.harness().master_volumes(),
        [0.8],
        "focus back unmutes, to the shipped volume"
    );
}

#[test]
fn retry_keeps_a_difficulty_changed_mid_run() {
    let dir = user_folder("retry-difficulty");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    tap(&mut harness, "state_pause");
    harness.step(1);
    press(&mut harness, "Settings");
    press(&mut harness, "Gameplay");
    press(&mut harness, "Difficulty");
    assert_eq!(row_text(&harness, "Difficulty"), "Hard");
    press(&mut harness, "Back");
    press(&mut harness, "Resume");
    let player = player_entity(&harness);
    assert_eq!(damage(harness.world_mut(), player, 99.0), Hit::Killed);
    harness.step(1);
    settle(&mut harness);
    press(&mut harness, "Retry");
    // Retry's first frame began under game over's held clock; the next
    // runs the first fixed step.
    harness.step(1);
    assert_eq!(health(&harness, player_entity(&harness)), (3.0, 3.0));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn tabs_switch_with_the_tab_row_and_ui_next() {
    let mut harness = harness();
    from_title(&mut harness);
    assert!(harness.find("Window mode").is_some());
    press(&mut harness, "Audio");
    assert!(harness.find("Master").is_some());
    assert_eq!(harness.find("Window mode"), None, "one tab at a time");
    tap(&mut harness, "ui_next");
    assert!(harness.find("UI scale").is_some(), "Interface");
    tap(&mut harness, "ui_prev");
    assert!(harness.find("Master").is_some(), "back to Audio");
    tap(&mut harness, "ui_prev");
    tap(&mut harness, "ui_prev");
    assert!(
        harness.find("Difficulty").is_none() && harness.named("Difficulty").is_some(),
        "wraps to Gameplay"
    );
}

#[test]
fn pause_reaches_the_gameplay_options_through_settings() {
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "state_pause");
    assert_eq!(harness.named("Gameplay Options"), None, "not on pause");
    press(&mut harness, "Settings");
    assert_eq!(top(&harness), Some(SETTINGS));
    press(&mut harness, "Gameplay");
    assert!(harness.find("Difficulty").is_some(), "on in a run");
    assert_eq!(harness.find("Window mode"), None);
}

#[test]
fn window_sizes_cycle_until_apply_sends_them() {
    let mut harness = harness();
    from_title(&mut harness);
    assert_eq!(harness.find("Apply"), None, "nothing to apply");
    press(&mut harness, "Window size");
    press(&mut harness, "Reset tab");
    assert_eq!(
        row_text(&harness, "Window size"),
        "1280×720 (16:9)",
        "Reset drops it"
    );
    for _ in 0..3 {
        press(&mut harness, "Window size");
    }
    assert_eq!(top(&harness), Some(SETTINGS), "no question while picking");
    assert_eq!(settings(&harness).resolution(), None, "nothing sent");
    assert_eq!(row_text(&harness, "Window size"), "2560×1440 (16:9)");
    press(&mut harness, "Apply");
    assert_eq!(top(&harness), Some(CONFIRM));
    assert_eq!(
        settings(&harness).resolution().map(|size| size.width),
        Some(2560)
    );
    press(&mut harness, "Revert");
    assert_eq!(settings(&harness).resolution(), None, "reverted");
    assert_eq!(row_text(&harness, "Window size"), "1280×720 (16:9)");
    assert_eq!(harness.find("Apply"), None, "nothing left to apply");
}

#[test]
fn a_window_mode_change_reverts_after_ten_seconds() {
    let mut harness = harness();
    from_title(&mut harness);
    press(&mut harness, "Window mode");
    assert_eq!(settings(&harness).display_mode(), None, "picked, not sent");
    assert_eq!(row_text(&harness, "Window mode"), "Fullscreen");
    press(&mut harness, "Apply");
    assert_eq!(
        settings(&harness).display_mode(),
        Some(DisplayMode::BorderlessFullscreen)
    );
    assert_eq!(top(&harness), Some(CONFIRM));
    harness.step(9 * 60);
    assert_eq!(top(&harness), Some(CONFIRM), "still asking at 9 s");
    harness.step(70);
    settle(&mut harness);
    assert_eq!(top(&harness), Some(SETTINGS));
    assert_eq!(settings(&harness).display_mode(), None, "reverted");
    assert_eq!(row_text(&harness, "Window mode"), "Windowed");
}

#[test]
fn f11_and_f9_are_kept_in_settings_and_survive_a_restart() {
    let dir = user_folder("display-keys");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    let vsync = harness.world().resource::<DisplayState>().vsync;
    for key in [KeyCode::F11, KeyCode::F9] {
        harness.tap_key(key);
    }
    let fullscreen = Some(DisplayMode::BorderlessFullscreen);
    assert_eq!(settings(&harness).display_mode(), fullscreen, "F11 is kept");
    assert_eq!(settings(&harness).vsync(), Some(!vsync), "F9 is kept");
    // The Display rows read the set value when Settings opens.
    from_title(&mut harness);
    assert_eq!(row_text(&harness, "Window mode"), "Fullscreen");
    // Saved at the press: a restart starts fullscreen.
    let restarted = harness_with(UserFolder::At(dir.clone()));
    let display = *restarted.world().resource::<DisplayState>();
    assert_eq!(display.display_mode, DisplayMode::BorderlessFullscreen);
    assert_eq!(display.vsync, !vsync);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn keep_confirms_the_display_change() {
    let mut harness = harness();
    from_title(&mut harness);
    press(&mut harness, "Window mode");
    press(&mut harness, "Apply");
    press(&mut harness, "Keep");
    assert_eq!(top(&harness), Some(SETTINGS));
    assert_eq!(
        settings(&harness).display_mode(),
        Some(DisplayMode::BorderlessFullscreen)
    );
    assert_eq!(row_text(&harness, "Window mode"), "Fullscreen");
}

#[test]
fn window_size_is_disabled_in_fullscreen() {
    let mut harness = harness();
    from_title(&mut harness);
    press(&mut harness, "Window size");
    press(&mut harness, "Apply");
    press(&mut harness, "Keep");
    grant_size(&mut harness);
    assert_eq!(row_text(&harness, "Window size"), "1600×900 (16:9)");
    press(&mut harness, "Window mode");
    assert_eq!(harness.find("Window size"), None, "off once picked");
    press(&mut harness, "Apply");
    press(&mut harness, "Keep");
    assert_eq!(harness.find("Window size"), None, "off in fullscreen");
    assert_eq!(
        settings(&harness).resolution().map(|size| size.width),
        Some(1600)
    );
}

/// The text of the readout after the slider named `name`.
fn readout(harness: &UiHarness, name: &str) -> String {
    let tree = harness.tree();
    let slider = control(harness, name).expect("a slider");
    let row = tree.parent(slider).unwrap();
    let readout = *tree.children(row).last().unwrap();
    tree.plain_text(readout)
}

fn fps(n: u32) -> Option<FrameRateCap> {
    Some(FrameRateCap::Fps(NonZeroU32::new(n).unwrap()))
}

fn toggled(harness: &UiHarness, name: &str) -> Option<bool> {
    harness.tree().toggled(control(harness, name)?)
}

/// The toggles a player can reach on the screen on top, by name, found by
/// their kind in tree order.
fn shown_toggles(harness: &UiHarness) -> Vec<String> {
    let tree = harness.tree();
    let mut stack: Vec<_> = tree.roots().iter().rev().copied().collect();
    let mut names = Vec::new();
    while let Some(id) = stack.pop() {
        if tree.kind(id) == Some(WidgetKind::Toggle) && tree.can_focus(id) {
            names.extend(tree.accessible_name(id).map(str::to_owned));
        }
        stack.extend(tree.children(id).iter().rev().copied());
    }
    names
}

/// The value the toggle named `name` applies, as the world holds it.
fn applied(harness: &UiHarness, name: &str) -> bool {
    let (settings, options) = (settings(harness), options(harness));
    let live = *harness.world().resource::<DisplayState>();
    match name {
        "VSync" => settings.vsync().unwrap_or(live.vsync),
        "Uncapped" => settings
            .frame_rate_cap()
            .map_or(live.frame_rate_cap.is_none(), |cap| {
                cap == FrameRateCap::Uncapped
            }),
        "Mute when unfocused" => settings.mute_unfocused() == Some(true),
        "Damage numbers" => options.damage_numbers,
        "Pause when unfocused" => options.pause_unfocused,
        "Autosave" => options.autosave,
        "Bloom" => settings.bloom() != Some(false),
        other => panic!("a toggle this test does not know: '{other}'"),
    }
}

/// Acts on the toggle named `name` twice: its box and the value it applies
/// flip at the first and flip back at the second.
fn flips_twice(harness: &mut UiHarness, name: &str, how: &str) {
    let was = applied(harness, name);
    assert_eq!(
        toggled(harness, name),
        Some(was),
        "{name}: the box shows it"
    );
    for (time, want) in [(1, !was), (2, was)] {
        match how {
            "ui_accept" => press(harness, name),
            _ => click(harness, name),
        }
        let now = (toggled(harness, name), applied(harness, name));
        assert_eq!(now, (Some(want), want), "{name}, {how}, time {time}");
    }
}

#[test]
fn every_toggle_takes_its_first_click() {
    for from_pause in [false, true] {
        let mut harness = harness();
        if from_pause {
            start(&mut harness);
            tap(&mut harness, "state_pause");
        }
        let mut seen = 0;
        for (at, tab) in settings::TABS.into_iter().enumerate() {
            // Right after Settings opens, on its Display tab, or right after
            // a switch to the toggle's tab; then a switch away and back.
            press(&mut harness, "Settings");
            if at > 0 {
                press(&mut harness, tab);
            }
            let names = shown_toggles(&harness);
            for name in &names {
                let first = format!("a click right after {tab} shows");
                flips_twice(&mut harness, name, &first);
                press(
                    &mut harness,
                    settings::TABS[(at + 1) % settings::TABS.len()],
                );
                press(&mut harness, tab);
                flips_twice(&mut harness, name, "a click after a tab switch");
                flips_twice(&mut harness, name, "ui_accept");
            }
            seen += names.len();
            press(&mut harness, "Back");
        }
        assert_eq!(seen, 7, "the seven toggles, from_pause {from_pause}");
    }
}

#[test]
fn the_frame_rate_limit_is_a_slider_and_an_uncapped_toggle() {
    let dir = user_folder("frame-limit");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    from_title(&mut harness);
    // Unset: the template ships no cap, so Uncapped is on and the slider
    // rests at 60, off.
    assert_eq!(toggled(&harness, "Uncapped"), Some(true));
    assert_eq!(harness.find("Frame rate limit"), None, "off while Uncapped");
    assert_eq!(readout(&harness, "Frame rate limit"), "60 fps");
    press(&mut harness, "Uncapped");
    assert_eq!(settings(&harness).frame_rate_cap(), fps(60));
    nudge(&mut harness, "Frame rate limit", "ui_right");
    assert_eq!(settings(&harness).frame_rate_cap(), fps(65));
    assert_eq!(readout(&harness, "Frame rate limit"), "65 fps");
    press(&mut harness, "Uncapped");
    assert_eq!(
        settings(&harness).frame_rate_cap(),
        Some(FrameRateCap::Uncapped)
    );
    assert_eq!(harness.find("Frame rate limit"), None);
    press(&mut harness, "Uncapped");
    assert_eq!(settings(&harness).frame_rate_cap(), fps(65), "the slider's");
    nudge(&mut harness, "Frame rate limit", "ui_right");
    assert_eq!(settings(&harness).frame_rate_cap(), fps(70));
    press(&mut harness, "Back");
    // Headless, a display request has no window to reach, so a restart
    // shows where the cap lands.
    let restarted = harness_with(UserFolder::At(dir.clone()));
    assert_eq!(
        restarted.world().resource::<Settings>().frame_rate_cap(),
        fps(70)
    );
    assert_eq!(
        restarted.world().resource::<DisplayState>().frame_rate_cap,
        Some(70)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_frame_rate_limit_stops_at_sixty() {
    let mut harness = harness();
    from_title(&mut harness);
    press(&mut harness, "Uncapped");
    assert_eq!(settings(&harness).frame_rate_cap(), fps(60));
    for action in ["ui_right"; 2].into_iter().chain(["ui_left"; 10]) {
        nudge(&mut harness, "Frame rate limit", action);
    }
    assert_eq!(settings(&harness).frame_rate_cap(), fps(60), "the floor");
    assert_eq!(readout(&harness, "Frame rate limit"), "60 fps");
}

#[test]
fn a_stored_cap_under_sixty_applies_and_reads_sixty() {
    let dir = user_folder("cap-under-floor");
    std::fs::create_dir_all(dir.join("settings")).unwrap();
    let file = dir.join("settings").join("settings.json");
    std::fs::write(&file, r#"{ "display": { "frame_rate_cap": 30 } }"#).unwrap();
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    assert_eq!(settings(&harness).frame_rate_cap(), fps(30));
    assert_eq!(
        harness.world().resource::<DisplayState>().frame_rate_cap,
        Some(30),
        "applied as stored"
    );
    from_title(&mut harness);
    assert_eq!(toggled(&harness, "Uncapped"), Some(false));
    let slider = control(&harness, "Frame rate limit").unwrap();
    assert_eq!(harness.tree().slider_value(slider), Some(60.0));
    assert_eq!(readout(&harness, "Frame rate limit"), "60 fps");
    press(&mut harness, "Back");
    assert_eq!(
        settings(&harness).frame_rate_cap(),
        fps(30),
        "Back keeps it"
    );
    from_title(&mut harness);
    nudge(&mut harness, "Frame rate limit", "ui_right");
    assert_eq!(settings(&harness).frame_rate_cap(), fps(65));
    assert_eq!(readout(&harness, "Frame rate limit"), "65 fps");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn window_sizes_show_their_aspect_ratio() {
    let sizes = [
        ((1280, 720), "16:9"),
        ((1366, 768), "16:9"),
        ((1920, 1200), "16:10"),
        ((1280, 1024), "5:4"),
        ((1024, 768), "4:3"),
        ((2560, 1080), "21:9"),
        ((3440, 1440), "21:9"),
        ((5120, 1440), "32:9"),
        ((1280, 768), "5:3"),
    ];
    for ((width, height), ratio) in sizes {
        assert_eq!(settings::aspect(width, height), ratio, "{width}×{height}");
    }
}

#[test]
fn an_off_grid_cap_keeps_its_value_until_moved() {
    let dir = user_folder("off-grid-cap");
    std::fs::create_dir_all(dir.join("settings")).unwrap();
    let file = dir.join("settings").join("settings.json");
    std::fs::write(&file, r#"{ "display": { "frame_rate_cap": 144 } }"#).unwrap();
    for _ in 0..2 {
        // Shown exactly and kept, across a Back and a restart.
        let mut harness = harness_with(UserFolder::At(dir.clone()));
        from_title(&mut harness);
        assert_eq!(settings(&harness).frame_rate_cap(), fps(144));
        assert_eq!(readout(&harness, "Frame rate limit"), "144 fps");
        assert_eq!(toggled(&harness, "Uncapped"), Some(false));
        press(&mut harness, "Back");
        assert_eq!(settings(&harness).frame_rate_cap(), fps(144));
    }
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    from_title(&mut harness);
    nudge(&mut harness, "Frame rate limit", "ui_right");
    let Some(FrameRateCap::Fps(moved)) = settings(&harness).frame_rate_cap() else {
        panic!("a cap");
    };
    assert!(
        moved.get() % 5 == 0 && moved.get() > 144,
        "a grid value: {moved}"
    );
    assert_eq!(
        readout(&harness, "Frame rate limit"),
        format!("{moved} fps")
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_slider_shows_its_value_as_it_moves() {
    let mut harness = harness();
    from_title(&mut harness);
    assert_eq!(readout(&harness, "Brightness"), "100%");
    nudge(&mut harness, "Brightness", "ui_left");
    assert_eq!(readout(&harness, "Brightness"), "95%");
    press(&mut harness, "Audio");
    for name in ["Master", "Music", "Effects"] {
        assert_eq!(readout(&harness, name), "80%", "{name}");
    }
    nudge(&mut harness, "Effects", "ui_left");
    assert_eq!(readout(&harness, "Effects"), "75%");
    press(&mut harness, "Gameplay");
    assert_eq!(readout(&harness, "Screen shake"), "100%");
    nudge(&mut harness, "Screen shake", "ui_left");
    assert_eq!(readout(&harness, "Screen shake"), "95%");
    press(&mut harness, "Interface");
    assert_eq!(readout(&harness, "UI scale"), "75%", "the shell's default");
    assert_eq!(readout(&harness, "Text scale"), "100%");
    nudge(&mut harness, "Text scale", "ui_left");
    assert_eq!(readout(&harness, "Text scale"), "75%");
    // A held scale slider shows its value at once and applies it at the
    // release, so the UI does not rescale under the pointer.
    let slider = harness.find("UI scale").unwrap();
    let rect = harness.rect(slider).unwrap();
    let scale = harness.world().resource::<ScaleFactor>().get();
    let y = (rect.min.y + rect.max.y) * 0.5 * scale;
    harness.pointer_to(rect.min.x * scale + 1.0, y);
    harness.pointer_down();
    harness.step(1);
    harness.pointer_to(rect.max.x * scale + 40.0, y);
    harness.step(1);
    assert_eq!(readout(&harness, "UI scale"), "200%", "the most");
    assert_eq!(
        harness.world().resource::<ScaleFactor>().ui_scale(),
        super::shipped_ui_scale()
    );
    harness.pointer_up();
    harness.step(1);
    assert_eq!(harness.world().resource::<ScaleFactor>().ui_scale(), 2.0);
    assert_eq!(readout(&harness, "UI scale"), "200%");
}

#[test]
fn volumes_ship_at_eighty_percent_and_reset_to_it() {
    let dir = user_folder("shipped-volumes");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    for bus in [None, Some(AudioBus::Music), Some(AudioBus::Effects)] {
        assert_eq!(shipped_volume(harness.world(), bus), 0.8, "{bus:?}");
    }
    assert_eq!(settings(&harness).master_volume(), None, "nothing set");
    from_title(&mut harness);
    press(&mut harness, "Audio");
    nudge(&mut harness, "Master", "ui_left");
    nudge(&mut harness, "Music", "ui_right");
    assert_eq!(settings(&harness).master_volume(), Some(0.75));
    assert_eq!(settings(&harness).bus_volume(AudioBus::Music), Some(0.85));
    let reset = harness.find("Reset tab").unwrap();
    assert!(harness.focus(reset));
    harness.harness_mut().clear_audio_log();
    harness.harness_mut().press_action("ui_accept");
    harness.step(1);
    let sent = harness.harness().master_volumes();
    assert!(sent.contains(&0.8), "{sent:?}");
    harness.harness_mut().release_action("ui_accept");
    settle(&mut harness);
    assert_eq!(settings(&harness).master_volume(), None);
    assert_eq!(settings(&harness).bus_volume(AudioBus::Music), None);
    for name in ["Master", "Music", "Effects"] {
        assert_eq!(readout(&harness, name), "80%", "{name} after Reset tab");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn window_sizes_follow_the_monitor() {
    let mut harness = harness();
    let size = |width, height| Resolution { width, height };
    let fixed: Vec<Resolution> = settings::SIZES
        .iter()
        .map(|(width, height)| size(*width, *height))
        .collect();
    assert_eq!(settings::window_sizes(harness.world()), fixed, "no monitor");
    // X11 lists modes past the current one, and smaller ones.
    let modes = [
        (4096, 2160),
        (3840, 2160),
        (2560, 1440),
        (1920, 1080),
        (1680, 1050),
        (1280, 1024),
        (1280, 720),
        (1024, 768),
    ]
    .map(|(width, height)| VideoMode::new(size(width, height), 60_000));
    let x11 = MonitorInfo::new(size(3840, 2160), Some(60_000), modes).unwrap();
    harness.world_mut().insert_resource(x11);
    let listed = [
        (1280, 720),
        (1280, 1024),
        (1680, 1050),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
    ]
    .map(|(width, height)| size(width, height));
    assert_eq!(settings::window_sizes(harness.world()), listed);
    from_title(&mut harness);
    press(&mut harness, "Window size");
    press(&mut harness, "Apply");
    press(&mut harness, "Keep");
    grant_size(&mut harness);
    assert_eq!(
        row_text(&harness, "Window size"),
        "1280×1024 (5:4)",
        "the next mode"
    );
    // A Wayland output often lists its current mode alone.
    let one = MonitorInfo::new(
        size(1920, 1080),
        None,
        [VideoMode::new(size(1920, 1080), 60_000)],
    );
    harness.world_mut().insert_resource(one.unwrap());
    assert_eq!(
        settings::window_sizes(harness.world()),
        [size(1280, 720), size(1600, 900), size(1920, 1080)]
    );
}

#[test]
fn ui_scale_follows_the_window_height_with_a_floor() {
    let mut harness = harness();
    let scale = *harness.world().resource::<ScaleFactor>();
    let ui = super::config(UserFolder::Off).ui;
    assert_eq!(scale.reference_height(), ui.reference_height);
    assert_eq!(scale.min_viewport(), ui.min_viewport.map(Into::into));
    let viewport = |harness: &mut UiHarness, window: [u32; 2]| {
        harness.world_mut().insert_resource(WindowSize {
            width: window[0],
            height: window[1],
        });
        harness.step(1);
        let get = harness.world().resource::<ScaleFactor>().get();
        [window[0] as f32 / get, window[1] as f32 / get]
    };
    // At the shell's 75 %: 4K at 3 × 0.75, and 1280 × 720 at 0.75.
    let default = [1280.0, 720.0].map(|side| side / super::shipped_ui_scale());
    for window in [[3840, 2160], [1280, 720]] {
        let [width, height] = viewport(&mut harness, window);
        assert!(
            (width - default[0]).abs() < 0.01 && (height - default[1]).abs() < 0.01,
            "{window:?}: {width}×{height}"
        );
    }
    settings::set_scale(harness.world_mut(), false, 2.0);
    for window in [[1280, 720], [3840, 2160]] {
        let [width, height] = viewport(&mut harness, window);
        assert!(
            (width - 731.0).abs() < 0.01 && height >= 411.0,
            "{window:?}: {width}×{height}"
        );
    }
    settings::set_scale(harness.world_mut(), false, 1.0);
    harness
        .world_mut()
        .resource_mut::<ScaleFactor>()
        .set_os(1.75);
    let [width, height] = viewport(&mut harness, [1280, 720]);
    assert!(
        (width - 731.4).abs() < 0.1 && (height - 411.4).abs() < 0.1,
        "{width}×{height}"
    );
}

#[test]
fn volumes_write_settings_and_audio_commands() {
    let mut harness = harness();
    from_title(&mut harness);
    press(&mut harness, "Audio");
    // From the shipped 80 %, a step of 5.
    let master = harness.find("Master").unwrap();
    assert!(harness.focus(master));
    harness.harness_mut().clear_audio_log();
    harness.harness_mut().press_action("ui_left");
    harness.step(1);
    assert_eq!(harness.harness().master_volumes(), [0.75]);
    harness.harness_mut().release_action("ui_left");
    harness.step(1);
    assert_eq!(settings(&harness).master_volume(), Some(0.75));
    let music = harness.find("Music").unwrap();
    assert!(harness.focus(music));
    harness.harness_mut().press_action("ui_left");
    harness.step(1);
    let sent = harness.harness().audio().iter().any(|command| {
        matches!(command, AudioCommand::SetBusVolume { bus: AudioBus::Music, volume, .. } if *volume == 0.75)
    });
    assert!(sent, "{:?}", harness.harness().audio());
    assert_eq!(settings(&harness).bus_volume(AudioBus::Music), Some(0.75));
}

#[test]
fn sliders_have_a_smaller_outlined_thumb() {
    let mut harness = harness();
    from_title(&mut harness);
    press(&mut harness, "Interface");
    let slider = harness.find("UI scale").unwrap();
    harness.layout();
    let height = harness.rect(slider).unwrap().height();
    let line = widgets::size(harness.tree(), "slider_line");
    assert_eq!(height, line, "at text 100 %");
    let border = |harness: &UiHarness| {
        let style = harness.tree().resolved_style(slider).unwrap();
        (style.border, style.border_width)
    };
    // Painted on the thumb, which it parts from the fill and the track.
    assert_eq!(border(&harness), ([0x0b, 0x0c, 0x10, 255], 1.0));
    assert!(harness.focus(slider));
    harness.step(1);
    let focus = harness.tree().theme().tokens.colors.focus;
    assert_eq!(focus, [0xff, 0xd3, 0x6b, 255]);
    assert_eq!(border(&harness), (focus, 2.0));
}

#[test]
fn the_ui_scale_defaults_to_75_percent() {
    let dir = user_folder("ui-scale-default");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    let scale = |harness: &UiHarness| *harness.world().resource::<ScaleFactor>();
    assert_eq!(settings(&harness).ui_scale(), None, "unset");
    assert_eq!(super::shipped_ui_scale(), 0.75);
    assert_eq!(scale(&harness).ui_scale(), 0.75, "from the first frame");
    let mut set = super::harness();
    settings::set_scale(set.world_mut(), false, 0.75);
    set.step(1);
    assert_eq!(settings(&set).ui_scale(), Some(0.75));
    assert_eq!(scale(&harness).get(), scale(&set).get(), "a player's 75 %");
    from_title(&mut harness);
    press(&mut harness, "Interface");
    assert_eq!(readout(&harness, "UI scale"), "75%");
    nudge(&mut harness, "UI scale", "ui_right");
    assert_eq!(settings(&harness).ui_scale(), Some(1.0));
    assert_eq!(scale(&harness).ui_scale(), 1.0);
    press(&mut harness, "Reset tab");
    assert_eq!(settings(&harness).ui_scale(), None);
    assert_eq!(scale(&harness).ui_scale(), 0.75);
    assert_eq!(readout(&harness, "UI scale"), "75%");
    press(&mut harness, "Back");
    let restarted = harness_with(UserFolder::At(dir.clone()));
    assert_eq!(settings(&restarted).ui_scale(), None, "kept unset");
    assert_eq!(scale(&restarted).ui_scale(), 0.75);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn ui_and_text_scale_apply() {
    let mut harness = harness();
    from_title(&mut harness);
    press(&mut harness, "Interface");
    nudge(&mut harness, "UI scale", "ui_right");
    assert_eq!(harness.world().resource::<ScaleFactor>().ui_scale(), 1.0);
    nudge(&mut harness, "Text scale", "ui_right");
    assert_eq!(harness.world().resource::<UiTree>().text_scale(), 1.25);
    assert_eq!(settings(&harness).text_scale(), Some(1.25));
}

#[test]
fn screen_shake_scales_the_camera() {
    let mut harness = harness();
    let camera = *harness.world().resource::<CameraController>();
    assert_eq!(camera.shake_scale, 1.0, "the whole shake at 100 %");
    assert_eq!(
        camera.shake_max_offset.to_array(),
        CAMERA_SHAKE,
        "the sample's shake"
    );
    from_title(&mut harness);
    press(&mut harness, "Gameplay");
    nudge(&mut harness, "Screen shake", "ui_left");
    assert_eq!(options(&harness).screen_shake(), 0.95);
    let camera = *harness.world().resource::<CameraController>();
    assert_eq!(camera.shake_scale, 0.95, "the option's share");
    assert_eq!(
        camera.shake_max_offset.to_array(),
        CAMERA_SHAKE,
        "the game's own shake, left as it set it"
    );
}

#[test]
fn damage_numbers_off_floats_no_label() {
    let mut harness = harness();
    start(&mut harness);
    tap(&mut harness, "state_pause");
    press(&mut harness, "Settings");
    press(&mut harness, "Gameplay");
    press(&mut harness, "Damage numbers");
    assert!(!options(&harness).damage_numbers);
    press(&mut harness, "Back");
    press(&mut harness, "Resume");
    harness.step(1);
    let player = player_entity(&harness);
    assert_eq!(damage(harness.world_mut(), player, 1.0), Hit::Hurt);
    harness.step(1);
    let draw = harness.harness().draw().unwrap();
    assert!(draw.world_labels.is_empty(), "no label with the option off");
}

#[test]
fn difficulty_is_off_outside_a_run_and_saved_with_it() {
    let mut harness = harness();
    from_title(&mut harness);
    press(&mut harness, "Gameplay");
    assert_eq!(harness.find("Difficulty"), None);
    assert_eq!(row_text(&harness, "Difficulty"), "Chosen at New Game");

    let dir = user_folder("difficulty-saved");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    start(&mut harness);
    tap(&mut harness, "state_pause");
    press(&mut harness, "Settings");
    press(&mut harness, "Gameplay");
    press(&mut harness, "Difficulty");
    press(&mut harness, "Difficulty");
    assert_eq!(row_text(&harness, "Difficulty"), "Easy");
    press(&mut harness, "Back");
    // Quit to Title rewrites pause's autosave, the second.
    press(&mut harness, "Quit to Title");
    let save = SaveSlots::new(Some(dir.join("saves")))
        .load::<SaveGame>(AUTOSAVES[1])
        .unwrap();
    assert_eq!(save.meta.difficulty, Difficulty::Easy, "saved with the run");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mute_when_unfocused_mutes_and_restores() {
    let mut harness = harness();
    let world = harness.world_mut();
    world
        .resource_mut::<Settings>()
        .set_mute_unfocused(Some(true));
    start(&mut harness);
    set_focus(&mut harness, false);
    harness.harness_mut().clear_audio_log();
    harness.step(1);
    assert_eq!(harness.harness().master_volumes(), [0.0]);
    assert_eq!(settings(&harness).master_volume(), None, "never written");
    set_focus(&mut harness, true);
    harness.harness_mut().clear_audio_log();
    harness.step(1);
    assert_eq!(
        harness.harness().master_volumes(),
        [0.8],
        "the shipped volume"
    );
}

#[test]
fn pause_when_unfocused_off_keeps_playing() {
    let mut harness = harness();
    harness
        .world_mut()
        .resource_mut::<GameOptions>()
        .pause_unfocused = false;
    start(&mut harness);
    set_focus(&mut harness, false);
    harness.step(2);
    settle(&mut harness);
    assert_eq!(top(&harness), Some(game::GAMEPLAY));
    let time = harness.world().resource::<Time>();
    assert!(!time.is_held() && !time.is_paused(), "the clock runs");
}

#[test]
fn reset_tab_restores_only_that_tab() {
    let mut harness = harness();
    settings::set_volume(harness.world_mut(), None, 40.0);
    settings::set_scale(harness.world_mut(), false, 1.5);
    from_title(&mut harness);
    press(&mut harness, "Audio");
    press(&mut harness, "Reset tab");
    assert_eq!(settings(&harness).master_volume(), None);
    assert_eq!(
        settings(&harness).ui_scale(),
        Some(1.5),
        "Interface's stays"
    );
}

#[test]
fn back_saves_settings_and_options_across_a_restart() {
    let dir = user_folder("settings-back");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    from_title(&mut harness);
    press(&mut harness, "Audio");
    nudge(&mut harness, "Master", "ui_left");
    press(&mut harness, "Gameplay");
    press(&mut harness, "Damage numbers");
    press(&mut harness, "Back");
    assert_eq!(
        top(&harness),
        Some(tungsten_template_basic::shell::title::TITLE)
    );
    let restarted = harness_with(UserFolder::At(dir.clone()));
    assert_eq!(
        restarted.world().resource::<Settings>().master_volume(),
        Some(0.75)
    );
    assert!(!restarted.world().resource::<GameOptions>().damage_numbers);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_close_in_settings_keeps_the_changes_but_not_an_unkept_display() {
    let dir = user_folder("settings-close");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    from_title(&mut harness);
    press(&mut harness, "Audio");
    nudge(&mut harness, "Master", "ui_left");
    press(&mut harness, "Gameplay");
    press(&mut harness, "Damage numbers");
    press(&mut harness, "Display");
    press(&mut harness, "Window mode");
    press(&mut harness, "Apply");
    assert_eq!(top(&harness), Some(CONFIRM), "asked to keep it");
    harness.harness_mut().request_close();
    assert_eq!(harness.step(1), 1, "the last frame runs");
    let restarted = harness_with(UserFolder::At(dir.clone()));
    let settings = restarted.world().resource::<Settings>();
    assert_eq!(settings.master_volume(), Some(0.75), "saved at the close");
    assert_eq!(settings.display_mode(), None, "the unkept mode reverted");
    assert!(!restarted.world().resource::<GameOptions>().damage_numbers);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_close_while_keep_fades_out_keeps_the_display() {
    let dir = user_folder("keep-close");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    from_title(&mut harness);
    press(&mut harness, "Window mode");
    press(&mut harness, "Apply");
    let keep = harness.find("Keep").unwrap();
    assert!(harness.focus(keep));
    harness.harness_mut().press_action("ui_accept");
    harness.step(1);
    harness.harness_mut().release_action("ui_accept");
    assert_eq!(top(&harness), Some(CONFIRM), "still fading out");
    harness.harness_mut().request_close();
    assert_eq!(harness.step(1), 1, "the last frame runs");
    let restarted = harness_with(UserFolder::At(dir.clone()));
    let mode = restarted.world().resource::<Settings>().display_mode();
    assert_eq!(mode, Some(DisplayMode::BorderlessFullscreen), "kept");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shell_values_clamp_and_ignore_non_finite_input() {
    let mut harness = harness();
    let world = harness.world_mut();
    settings::set_volume(world, None, 150.0);
    assert_eq!(world.resource::<Settings>().master_volume(), Some(1.0));
    settings::set_volume(world, None, f32::NAN);
    assert_eq!(
        world.resource::<Settings>().master_volume(),
        Some(1.0),
        "ignored"
    );
    settings::set_volume(world, Some(AudioBus::Effects), -5.0);
    assert_eq!(
        world.resource::<Settings>().bus_volume(AudioBus::Effects),
        Some(0.0)
    );
    settings::set_scale(world, false, 10.0);
    assert_eq!(world.resource::<Settings>().ui_scale(), Some(2.0));
    settings::set_scale(world, true, f32::INFINITY);
    assert_eq!(world.resource::<Settings>().text_scale(), None, "ignored");
    settings::set_scale(world, true, 0.1);
    assert_eq!(world.resource::<Settings>().text_scale(), Some(0.5));
    let options = world.resource_mut::<GameOptions>();
    options.set_screen_shake(2.0);
    assert_eq!(options.screen_shake(), 1.0);
    options.set_screen_shake(-1.0);
    assert_eq!(options.screen_shake(), 0.0);
    options.set_screen_shake(f32::NAN);
    assert_eq!(options.screen_shake(), 0.0, "ignored");
    let [least, most] = BRIGHTNESS;
    options.set_brightness(9.0);
    assert_eq!(options.brightness(), most);
    options.set_brightness(0.0);
    assert_eq!(options.brightness(), least);
    options.set_brightness(f32::NAN);
    assert_eq!(options.brightness(), least, "ignored");
}

/// A game's stack: a bloom, then a vignette.
fn game_stack() -> Vec<PostPass> {
    let bloom = BloomParams {
        threshold: 0.8,
        ..BloomParams::default()
    };
    let vignette = VignetteParams {
        strength: 0.3,
        ..VignetteParams::default()
    };
    vec![PostPass::Bloom(bloom), PostPass::Vignette(vignette)]
}

fn post_stack(harness: &UiHarness) -> Vec<PostPass> {
    harness.world().resource::<PostStack>().0.clone()
}

/// The post stack the last frame drew with.
fn drawn_post(harness: &UiHarness) -> Vec<PostPass> {
    let draw = harness.harness().draw().expect("a frame drew");
    draw.post.clone()
}

/// Sets the engine's Bloom switch and runs a frame.
fn set_bloom(harness: &mut UiHarness, on: bool) {
    let settings = harness.world_mut().resource_mut::<Settings>();
    settings.set_bloom(Some(on));
    harness.step(1);
}

#[test]
fn the_bloom_option_writes_the_engine_switch() {
    let dir = user_folder("bloom-option");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    let game = game_stack();
    harness.world_mut().insert_resource(PostStack(game.clone()));
    harness.step(1);
    assert_eq!(drawn_post(&harness), game, "on: the game's stack");
    set_bloom(&mut harness, false);
    assert_eq!(drawn_post(&harness), game[1..], "off: the vignette alone");
    assert_eq!(post_stack(&harness), game, "the game's stack stays its own");
    set_bloom(&mut harness, true);
    assert_eq!(drawn_post(&harness), game, "on: exactly the original");
    set_bloom(&mut harness, false);
    from_title(&mut harness);
    assert_eq!(
        toggled(&harness, "Bloom"),
        Some(false),
        "on the Display tab"
    );
    press(&mut harness, "Reset tab");
    assert_eq!(
        settings(&harness).bloom(),
        None,
        "Display's Reset unsets it"
    );
    harness.step(1);
    assert_eq!(drawn_post(&harness), game);
    press(&mut harness, "Bloom");
    assert_eq!(settings(&harness).bloom(), Some(false));
    press(&mut harness, "Back");
    let restarted = harness_with(UserFolder::At(dir.clone()));
    assert_eq!(
        settings(&restarted).bloom(),
        Some(false),
        "kept across a restart"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn brightness_adds_a_pass_only_off_its_default() {
    let dir = user_folder("brightness");
    let mut harness = harness_with(UserFolder::At(dir.clone()));
    let game = game_stack();
    let stack = PostStack(game.clone());
    harness.world_mut().insert_resource(stack.clone());
    from_title(&mut harness);
    assert_eq!(readout(&harness, "Brightness"), "100%");
    assert_eq!(drawn_post(&harness), game, "the default adds no pass");
    nudge(&mut harness, "Brightness", "ui_right");
    harness.step(1);
    assert_eq!(readout(&harness, "Brightness"), "105%");
    let bright = drawn_post(&harness);
    let adjust = ColorAdjustParams {
        gamma: 1.05,
        ..ColorAdjustParams::default()
    };
    let after = [game.clone(), vec![PostPass::ColorAdjust(adjust)]].concat();
    assert_eq!(bright, after, "after the game's own");
    press(&mut harness, "Gameplay");
    press(&mut harness, "Reset tab");
    harness.step(1);
    assert_eq!(drawn_post(&harness), bright, "Gameplay's Reset keeps it");
    press(&mut harness, "Back");
    let mut restarted = harness_with(UserFolder::At(dir.clone()));
    restarted.world_mut().insert_resource(stack);
    restarted.step(1);
    assert_eq!(drawn_post(&restarted), bright, "kept across a restart");
    from_title(&mut restarted);
    press(&mut restarted, "Reset tab");
    restarted.step(1);
    assert_eq!(drawn_post(&restarted), game, "Display's Reset sets it back");
    // A file edited by hand past the range: its end.
    let file = dir.join("settings").join("settings.json");
    std::fs::write(&file, r#"{ "game": { "brightness": 9 } }"#).unwrap();
    let edited = harness_with(UserFolder::At(dir.clone()));
    assert_eq!(options(&edited).brightness(), BRIGHTNESS[1], "clamped");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn each_tabs_reset_keeps_the_other_tabs_options() {
    let mut harness = harness();
    let both_off = |harness: &mut UiHarness| {
        let world = harness.world_mut();
        world.resource_mut::<Settings>().set_bloom(Some(false));
        world.resource_mut::<GameOptions>().autosave = false;
    };
    let both = |harness: &UiHarness| {
        let bloom = settings(harness).bloom() != Some(false);
        (bloom, options(harness).autosave)
    };
    from_title(&mut harness);
    for (tab, after) in [
        ("Gameplay", (false, true)),
        ("Display", (true, false)),
        ("Audio", (false, false)),
    ] {
        both_off(&mut harness);
        press(&mut harness, tab);
        press(&mut harness, "Reset tab");
        assert_eq!(both(&harness), after, "{tab}'s Reset");
    }
}
