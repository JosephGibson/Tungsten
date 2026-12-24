use super::*;
use std::num::NonZeroU32;

#[test]
fn defaults_are_sane() {
    let config = Config::default();
    assert_eq!(config.window.title, "Tungsten");
    assert_eq!(config.window.width, 1280);
    assert_eq!(config.window.height, 720);
    assert!(!config.window.vsync);
    assert!(config.display.resolution.is_none());
    assert!(config.display.display_mode.is_none());
    assert!(config.display.frame_rate_cap.is_none());
    assert!(config.render.max_frame_latency.is_none());
    assert!(config.render.present_mode.is_none());
    assert_eq!(config.render.msaa, 1);
    assert!(config.render.depth_enabled);
    assert_eq!(config.render.depth_sort, DepthSortMode::CpuStable);
    assert_eq!(config.render.post_aa, PostAaMode::Off);
    assert_eq!(config.render.bloom_max_mips, 6);
}

#[test]
fn render_config_defaults_from_empty_json() {
    let parsed: RenderConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(parsed.msaa, 1);
    assert!(parsed.depth_enabled);
    assert_eq!(parsed.depth_sort, DepthSortMode::CpuStable);
    assert_eq!(parsed.post_aa, PostAaMode::Off);
    assert_eq!(parsed.bloom_max_mips, 6);
}

#[test]
fn post_aa_mode_from_str_parses_all_modes() {
    assert_eq!(PostAaMode::from_str("off").unwrap(), PostAaMode::Off);
    assert_eq!(
        PostAaMode::from_str("smaa_low").unwrap(),
        PostAaMode::SmaaLow
    );
    assert_eq!(
        PostAaMode::from_str("smaa_medium").unwrap(),
        PostAaMode::SmaaMedium
    );
    assert_eq!(
        PostAaMode::from_str("smaa_high").unwrap(),
        PostAaMode::SmaaHigh
    );
    assert_eq!(
        PostAaMode::from_str("smaa_ultra").unwrap(),
        PostAaMode::SmaaUltra
    );
}

#[test]
fn post_aa_mode_is_smaa_helper() {
    assert!(!PostAaMode::Off.is_smaa());
    assert!(PostAaMode::SmaaLow.is_smaa());
    assert!(PostAaMode::SmaaMedium.is_smaa());
    assert!(PostAaMode::SmaaHigh.is_smaa());
    assert!(PostAaMode::SmaaUltra.is_smaa());
}

#[test]
fn render_config_parses_post_aa_smaa_high() {
    let json = r#"{ "post_aa": "smaa_high" }"#;
    let parsed: RenderConfig = serde_json::from_str(json).unwrap();
    assert_eq!(parsed.post_aa, PostAaMode::SmaaHigh);
}

#[test]
fn render_config_rejects_unknown_post_aa() {
    let json = r#"{ "post_aa": "junk" }"#;
    let err = serde_json::from_str::<RenderConfig>(json).unwrap_err();
    assert!(err.is_data());
}

#[test]
fn post_aa_override_accepts_all_modes() {
    for value in ["off", "smaa_low", "smaa_medium", "smaa_high", "smaa_ultra"] {
        let mut config = Config::default();
        config.apply_post_aa_override(value).unwrap();
        assert_eq!(config.render.post_aa, PostAaMode::from_str(value).unwrap());
    }
}

#[test]
fn post_aa_override_rejects_unknown() {
    let mut config = Config::default();
    let err = config.apply_post_aa_override("junk").unwrap_err();
    match err {
        ConfigError::InvalidEnvOverride {
            var,
            value,
            expected,
        } => {
            assert_eq!(var, RENDER_POST_AA_ENV);
            assert_eq!(value, "junk");
            assert_eq!(expected, POST_AA_EXPECTED);
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn render_config_parses_depth_sort_gpu_depth() {
    let json = r#"{ "depth_sort": "gpu_depth" }"#;
    let parsed: RenderConfig = serde_json::from_str(json).unwrap();
    assert_eq!(parsed.depth_sort, DepthSortMode::GpuDepth);
}

#[test]
fn render_config_parses_depth_sort_cpu_stable() {
    let json = r#"{ "depth_sort": "cpu_stable" }"#;
    let parsed: RenderConfig = serde_json::from_str(json).unwrap();
    assert_eq!(parsed.depth_sort, DepthSortMode::CpuStable);
}

#[test]
fn render_config_rejects_unknown_depth_sort() {
    let json = r#"{ "depth_sort": "painters" }"#;
    let err = serde_json::from_str::<RenderConfig>(json).unwrap_err();
    assert!(err.is_data());
}

#[test]
fn msaa_override_accepts_supported_values() {
    for value in ["1", "2", "4", "8"] {
        let mut config = Config::default();
        config.apply_msaa_override(value).unwrap();
        assert_eq!(config.render.msaa, value.parse::<u32>().unwrap());
    }
}

#[test]
fn msaa_override_rejects_unsupported_values() {
    let mut config = Config::default();
    let err = config.apply_msaa_override("3").unwrap_err();
    match err {
        ConfigError::InvalidEnvOverride {
            var,
            value,
            expected,
        } => {
            assert_eq!(var, RENDER_MSAA_ENV);
            assert_eq!(value, "3");
            assert_eq!(expected, MSAA_EXPECTED);
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn depth_enabled_override_accepts_boolish_strings() {
    let mut config = Config::default();
    config.apply_depth_enabled_override("false").unwrap();
    assert!(!config.render.depth_enabled);
    config.apply_depth_enabled_override("1").unwrap();
    assert!(config.render.depth_enabled);
    config.apply_depth_enabled_override("0").unwrap();
    assert!(!config.render.depth_enabled);
    config.apply_depth_enabled_override("true").unwrap();
    assert!(config.render.depth_enabled);
}

#[test]
fn depth_sort_override_parses_both_modes() {
    let mut config = Config::default();
    config.apply_depth_sort_override("gpu_depth").unwrap();
    assert_eq!(config.render.depth_sort, DepthSortMode::GpuDepth);
    config.apply_depth_sort_override("cpu_stable").unwrap();
    assert_eq!(config.render.depth_sort, DepthSortMode::CpuStable);
}

#[test]
fn depth_sort_override_rejects_unknown() {
    let mut config = Config::default();
    let err = config.apply_depth_sort_override("painters").unwrap_err();
    match err {
        ConfigError::InvalidEnvOverride {
            var,
            value,
            expected,
        } => {
            assert_eq!(var, RENDER_DEPTH_SORT_ENV);
            assert_eq!(value, "painters");
            assert_eq!(expected, DEPTH_SORT_EXPECTED);
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn parses_partial_json() {
    let json = r#"{ "window": { "title": "Test" } }"#;
    let config: Config = serde_json::from_str(json).unwrap();
    assert_eq!(config.window.title, "Test");
    assert_eq!(config.window.width, 1280);
    assert!(config.display.resolution.is_none());
    assert!(config.render.max_frame_latency.is_none());
    assert!(config.render.present_mode.is_none());
}

#[test]
fn parses_render_present_mode_and_latency() {
    let json = r#"{
        "render": {
            "max_frame_latency": 3,
            "present_mode": "auto_no_vsync"
        }
    }"#;

    let config: Config = serde_json::from_str(json).unwrap();

    assert_eq!(config.render.max_frame_latency, Some(3));
    assert_eq!(
        config.render.present_mode,
        Some(PresentModeConfig::AutoNoVsync)
    );
}

#[test]
fn present_mode_from_str_accepts_supported_values() {
    assert_eq!(
        PresentModeConfig::from_str("auto").unwrap(),
        PresentModeConfig::Auto
    );
    assert_eq!(
        PresentModeConfig::from_str("immediate").unwrap(),
        PresentModeConfig::Immediate
    );
    assert_eq!(
        PresentModeConfig::from_str("mailbox").unwrap(),
        PresentModeConfig::Mailbox
    );
    assert_eq!(
        PresentModeConfig::from_str("fifo").unwrap(),
        PresentModeConfig::Fifo
    );
    assert_eq!(
        PresentModeConfig::from_str("auto_vsync").unwrap(),
        PresentModeConfig::AutoVsync
    );
    assert_eq!(
        PresentModeConfig::from_str("auto_no_vsync").unwrap(),
        PresentModeConfig::AutoNoVsync
    );
}

#[test]
fn present_mode_override_updates_render_config() {
    let mut config = Config::default();
    config.apply_present_mode_override("mailbox").unwrap();
    assert_eq!(config.render.present_mode, Some(PresentModeConfig::Mailbox));
}

#[test]
fn invalid_present_mode_override_names_var_and_value() {
    let mut config = Config::default();
    let err = config
        .apply_present_mode_override("triple-buffer")
        .unwrap_err();

    match err {
        ConfigError::InvalidEnvOverride {
            var,
            value,
            expected,
        } => {
            assert_eq!(var, RENDER_PRESENT_MODE_ENV);
            assert_eq!(value, "triple-buffer");
            assert_eq!(expected, PRESENT_MODE_EXPECTED);
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn max_frame_latency_override_updates_render_config() {
    let mut config = Config::default();
    config.apply_max_frame_latency_override("3").unwrap();
    assert_eq!(config.render.max_frame_latency, Some(3));
}

#[test]
fn max_frame_latency_override_rejects_zero() {
    let mut config = Config::default();
    let err = config.apply_max_frame_latency_override("0").unwrap_err();

    match err {
        ConfigError::InvalidEnvOverride {
            var,
            value,
            expected,
        } => {
            assert_eq!(var, RENDER_MAX_FRAME_LATENCY_ENV);
            assert_eq!(value, "0");
            assert_eq!(expected, MAX_FRAME_LATENCY_EXPECTED);
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn display_mode_override_updates_display_config() {
    let mut config = Config::default();
    config
        .apply_display_mode_override("borderless_fullscreen")
        .unwrap();
    assert_eq!(
        config.display.display_mode,
        Some(DisplayMode::BorderlessFullscreen)
    );
}

#[test]
fn display_resolution_override_updates_display_config() {
    let mut config = Config::default();
    config
        .apply_display_resolution_override("1600x900")
        .unwrap();
    assert_eq!(
        config.display.resolution,
        Some(Resolution {
            width: 1600,
            height: 900
        })
    );
}

#[test]
fn display_frame_rate_cap_override_allows_uncapped_zero() {
    let mut config = Config::default();
    config.apply_display_frame_rate_cap_override("0").unwrap();
    assert_eq!(config.display.frame_rate_cap, None);
}

/// The checked-in `tungsten.json` sets both display pacing fields like this.
const DISPLAY_PACING_JSON: &str =
    r#"{ "display": { "present_mode": "auto", "max_frame_latency": 1 } }"#;

#[test]
fn display_pacing_overrides_win_over_display_values_from_the_file() {
    let mut config: Config = serde_json::from_str(DISPLAY_PACING_JSON).unwrap();
    config.apply_display_present_mode_override("fifo").unwrap();
    config
        .apply_display_max_frame_latency_override("2")
        .unwrap();

    let resolved = config.display.resolve(&config.window, &config.render);
    assert_eq!(resolved.present_mode, Some(PresentModeConfig::Fifo));
    assert_eq!(resolved.max_frame_latency, Some(2));
}

#[test]
fn render_pacing_overrides_lose_to_display_values_from_the_file() {
    let mut config: Config = serde_json::from_str(DISPLAY_PACING_JSON).unwrap();
    config.apply_present_mode_override("fifo").unwrap();
    config.apply_max_frame_latency_override("3").unwrap();

    let resolved = config.display.resolve(&config.window, &config.render);
    assert_eq!(resolved.present_mode, Some(PresentModeConfig::Auto));
    assert_eq!(resolved.max_frame_latency, Some(1));
}

#[test]
fn invalid_display_pacing_overrides_name_var_and_value() {
    let mut config = Config::default();

    match config
        .apply_display_present_mode_override("triple-buffer")
        .unwrap_err()
    {
        ConfigError::InvalidEnvOverride {
            var,
            value,
            expected,
        } => {
            assert_eq!(var, DISPLAY_PRESENT_MODE_ENV);
            assert_eq!(value, "triple-buffer");
            assert_eq!(expected, PRESENT_MODE_EXPECTED);
        }
        other => panic!("unexpected error: {other}"),
    }

    match config
        .apply_display_max_frame_latency_override("0")
        .unwrap_err()
    {
        ConfigError::InvalidEnvOverride {
            var,
            value,
            expected,
        } => {
            assert_eq!(var, DISPLAY_MAX_FRAME_LATENCY_ENV);
            assert_eq!(value, "0");
            assert_eq!(expected, MAX_FRAME_LATENCY_EXPECTED);
        }
        other => panic!("unexpected error: {other}"),
    }
    assert!(config.display.present_mode.is_none());
    assert!(config.display.max_frame_latency.is_none());
}

#[test]
fn missing_file_returns_defaults() {
    let config = Config::load("/nonexistent/path/tungsten.json").unwrap();
    assert_eq!(config.window.title, "Tungsten");
}

#[test]
fn system_fonts_default_off_and_parse_on() {
    assert!(!RenderConfig::default().system_fonts);
    let parsed: RenderConfig = serde_json::from_str("{}").unwrap();
    assert!(!parsed.system_fonts);
    let parsed: RenderConfig = serde_json::from_str(r#"{ "system_fonts": true }"#).unwrap();
    assert!(parsed.system_fonts);
}

#[test]
fn light_cap_defaults_to_sixteen_and_takes_one_to_256() {
    let parsed: RenderConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(parsed.light_cap, 16);
    assert_eq!(Config::default().render.light_cap, 16);
    assert_eq!(crate::lighting::LIGHT_CAP, 16);
    assert_eq!(crate::lighting::MAX_LIGHT_CAP, 256);
    let parsed: RenderConfig = serde_json::from_str(r#"{ "light_cap": 64 }"#).unwrap();
    assert_eq!(parsed.light_cap, 64);
    for (cap, supported) in [
        (0, false),
        (1, true),
        (16, true),
        (64, true),
        (256, true),
        (257, false),
    ] {
        assert_eq!(is_supported_light_cap(cap), supported, "{cap}");
    }

    let mut config = Config::default();
    config.apply_light_cap_override("64").unwrap();
    assert_eq!(config.render.light_cap, 64);
    config.apply_light_cap_override("1").unwrap();
    assert_eq!(config.render.light_cap, 1);
    for bad in ["", "0", "257", "-1", "sixteen", "16.0"] {
        let err = config.apply_light_cap_override(bad).unwrap_err();
        match err {
            ConfigError::InvalidEnvOverride {
                var,
                value,
                expected,
            } => {
                assert_eq!(var, RENDER_LIGHT_CAP_ENV);
                assert_eq!(value, bad);
                assert_eq!(expected, LIGHT_CAP_EXPECTED);
            }
            other => panic!("unexpected error: {other}"),
        }
    }
    assert_eq!(
        config.render.light_cap, 1,
        "a refused value changes nothing"
    );
}

#[test]
fn a_light_cap_outside_its_bounds_is_refused_in_a_file_and_defaulted_in_code() {
    // A file's value outside 1 to 256 fails the load, naming the file and
    // the field.
    for bad in ["0", "257", "4096"] {
        let json = format!(r#"{{"render": {{"light_cap": {bad}}}}}"#);
        let (path, loaded) = load_json(&format!("light-cap-{bad}"), &json);
        match loaded.unwrap_err() {
            ConfigError::InvalidValue {
                path: file,
                field,
                value,
                expected,
            } => {
                assert_eq!(file, path.display().to_string());
                assert_eq!(field, "render.light_cap");
                assert_eq!(value, bad);
                assert_eq!(expected, LIGHT_CAP_EXPECTED);
            }
            other => panic!("unexpected error: {other}"),
        }
    }
    for good in [1u32, 16, 17, 256] {
        let json = format!(r#"{{"render": {{"light_cap": {good}}}}}"#);
        let (_, loaded) = load_json(&format!("light-cap-{good}"), &json);
        let config = loaded.unwrap();
        assert_eq!(config.render.light_cap, good);
        assert_eq!(config.render.lights(), good as usize);
    }
    // A config built in code cannot be refused: `lights` gives the default
    // for a value no file could hold.
    let mut render = Config::default().render;
    for (cap, lights) in [
        (0, 16),
        (1, 1),
        (64, 64),
        (256, 256),
        (257, 16),
        (u32::MAX, 16),
    ] {
        render.light_cap = cap;
        assert_eq!(render.lights(), lights, "light_cap {cap}");
    }
}

#[test]
fn bloom_max_mips_default_is_six() {
    let parsed: RenderConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(parsed.bloom_max_mips, 6);
}

#[test]
fn bloom_max_mips_parses_in_range() {
    for n in 1u32..=8 {
        let json = format!(r#"{{ "bloom_max_mips": {n} }}"#);
        let parsed: RenderConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.bloom_max_mips, n);
    }
}

#[test]
fn bloom_max_mips_env_override() {
    let mut config = Config::default();
    config.apply_bloom_max_mips_override("3").unwrap();
    assert_eq!(config.render.bloom_max_mips, 3);
}

#[test]
fn bloom_max_mips_rejects_zero_and_nine() {
    let mut config = Config::default();
    for bad in ["0", "9", "junk"] {
        let err = config.apply_bloom_max_mips_override(bad).unwrap_err();
        match err {
            ConfigError::InvalidEnvOverride {
                var,
                value,
                expected,
            } => {
                assert_eq!(var, RENDER_BLOOM_MAX_MIPS_ENV);
                assert_eq!(value, bad);
                assert_eq!(expected, BLOOM_MAX_MIPS_EXPECTED);
            }
            other => panic!("unexpected error: {other}"),
        }
    }
}

#[test]
fn bloom_base_defaults_to_auto_and_parses_its_three_names() {
    let parsed: RenderConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(parsed.bloom_base, BloomBase::Auto);
    assert_eq!(Config::default().render.bloom_base, BloomBase::Auto);
    for (name, base) in [
        ("auto", BloomBase::Auto),
        ("half", BloomBase::Half),
        ("quarter", BloomBase::Quarter),
    ] {
        let json = format!(r#"{{ "bloom_base": "{name}" }}"#);
        let parsed: RenderConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.bloom_base, base);
        assert_eq!(base.as_str(), name);
        assert_eq!(name.parse(), Ok(base));
    }
    assert!(serde_json::from_str::<RenderConfig>(r#"{ "bloom_base": "eighth" }"#).is_err());
}

#[test]
fn light_tiles_are_on_by_default_and_take_their_override() {
    let parsed: RenderConfig = serde_json::from_str("{}").unwrap();
    assert!(parsed.light_tiles);
    assert!(Config::default().render.light_tiles);
    let off: RenderConfig = serde_json::from_str(r#"{ "light_tiles": false }"#).unwrap();
    assert!(!off.light_tiles);

    let mut config = Config::default();
    config.apply_light_tiles_override("false").unwrap();
    assert!(!config.render.light_tiles);
    config.apply_light_tiles_override("1").unwrap();
    assert!(config.render.light_tiles);
    config.apply_light_tiles_override("0").unwrap();
    assert!(!config.render.light_tiles);
    config.apply_light_tiles_override("true").unwrap();
    assert!(config.render.light_tiles);
    let err = config.apply_light_tiles_override("yes").unwrap_err();
    assert!(
        err.to_string().contains("TUNGSTEN_RENDER_LIGHT_TILES"),
        "{err}"
    );
    assert!(config.render.light_tiles, "a refused value changes nothing");
}

#[test]
fn post_fuse_is_on_by_default_and_takes_its_override() {
    let parsed: RenderConfig = serde_json::from_str("{}").unwrap();
    assert!(parsed.post_fuse);
    assert!(Config::default().render.post_fuse);
    let off: RenderConfig = serde_json::from_str(r#"{ "post_fuse": false }"#).unwrap();
    assert!(!off.post_fuse);

    let mut config = Config::default();
    config.apply_post_fuse_override("false").unwrap();
    assert!(!config.render.post_fuse);
    config.apply_post_fuse_override("1").unwrap();
    assert!(config.render.post_fuse);
    config.apply_post_fuse_override("0").unwrap();
    assert!(!config.render.post_fuse);
    config.apply_post_fuse_override("true").unwrap();
    assert!(config.render.post_fuse);
    let err = config.apply_post_fuse_override("yes").unwrap_err();
    assert!(
        err.to_string().contains("TUNGSTEN_RENDER_POST_FUSE"),
        "{err}"
    );
    assert!(config.render.post_fuse, "a refused value changes nothing");
}

#[test]
fn hdr_is_off_by_default_and_parses_its_three_names() {
    let parsed: RenderConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(parsed.hdr, HdrMode::Off);
    assert_eq!(Config::default().render.hdr, HdrMode::Off);
    for (name, mode) in [
        ("off", HdrMode::Off),
        ("rg11b10", HdrMode::Rg11b10),
        ("rgba16f", HdrMode::Rgba16f),
    ] {
        let json = format!(r#"{{ "hdr": "{name}" }}"#);
        let parsed: RenderConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.hdr, mode);
        assert_eq!(mode.as_str(), name);
        assert_eq!(name.parse(), Ok(mode));
        assert_eq!(mode.is_float(), mode != HdrMode::Off);
    }
    assert!(serde_json::from_str::<RenderConfig>(r#"{ "hdr": "rgba32f" }"#).is_err());
    assert!(serde_json::from_str::<RenderConfig>(r#"{ "hdr": true }"#).is_err());
}

#[test]
fn hdr_env_override() {
    let mut config = Config::default();
    config.apply_hdr_override("rg11b10").unwrap();
    assert_eq!(config.render.hdr, HdrMode::Rg11b10);
    config.apply_hdr_override("rgba16f").unwrap();
    assert_eq!(config.render.hdr, HdrMode::Rgba16f);
    for bad in ["", "on", "Rgba16f", "rgba16"] {
        let err = config.apply_hdr_override(bad).unwrap_err();
        match err {
            ConfigError::InvalidEnvOverride {
                var,
                value,
                expected,
            } => {
                assert_eq!(var, RENDER_HDR_ENV);
                assert_eq!(value, bad);
                assert_eq!(expected, HDR_EXPECTED);
            }
            other => panic!("unexpected error: {other}"),
        }
    }
    assert_eq!(
        config.render.hdr,
        HdrMode::Rgba16f,
        "a refused value changes nothing"
    );
    config.apply_hdr_override("off").unwrap();
    assert_eq!(config.render.hdr, HdrMode::Off);
}

#[test]
fn bloom_base_env_override() {
    let mut config = Config::default();
    config.apply_bloom_base_override("half").unwrap();
    assert_eq!(config.render.bloom_base, BloomBase::Half);
    config.apply_bloom_base_override("quarter").unwrap();
    assert_eq!(config.render.bloom_base, BloomBase::Quarter);
    for bad in ["", "Half", "third", "2"] {
        let err = config.apply_bloom_base_override(bad).unwrap_err();
        match err {
            ConfigError::InvalidEnvOverride {
                var,
                value,
                expected,
            } => {
                assert_eq!(var, RENDER_BLOOM_BASE_ENV);
                assert_eq!(value, bad);
                assert_eq!(expected, BLOOM_BASE_EXPECTED);
            }
            other => panic!("unexpected error: {other}"),
        }
    }
    assert_eq!(
        config.render.bloom_base,
        BloomBase::Quarter,
        "a refused value changes nothing"
    );
}

#[test]
fn bloom_base_halves_once_up_to_1440_rows_and_twice_above() {
    assert_eq!(BloomBase::AUTO_HALF_ROWS, 1440);
    for rows in [1, 360, 720, 1080, 1440] {
        assert_eq!(BloomBase::Auto.halvings(rows), 1, "{rows} rows");
    }
    for rows in [1441, 1600, 2160, 4320] {
        assert_eq!(BloomBase::Auto.halvings(rows), 2, "{rows} rows");
    }
    for rows in [1, 1080, 1440, 1441, 2160] {
        assert_eq!(BloomBase::Half.halvings(rows), 1);
        assert_eq!(BloomBase::Quarter.halvings(rows), 2);
    }
}

#[test]
fn is_supported_bloom_max_mips_matches_expected_range() {
    assert!(!is_supported_bloom_max_mips(0));
    assert!(is_supported_bloom_max_mips(1));
    assert!(is_supported_bloom_max_mips(8));
    assert!(!is_supported_bloom_max_mips(9));
}

#[test]
fn file_msaa_error_is_not_an_env_override() {
    // B7: an unsupported `render.msaa` read from the file names the file and
    // the field, not an env override nobody set.
    let path = std::env::temp_dir().join(format!("tungsten-b7-{}.json", std::process::id()));
    std::fs::write(&path, r#"{"render": {"msaa": 3}}"#).unwrap();
    let err = Config::load(&path).unwrap_err();
    let _ = std::fs::remove_file(&path);
    let message = err.to_string();
    match err {
        ConfigError::InvalidValue {
            path: file,
            field,
            value,
            expected,
        } => {
            assert_eq!(file, path.display().to_string());
            assert_eq!(field, "render.msaa");
            assert_eq!(value, "3");
            assert_eq!(expected, MSAA_EXPECTED);
        }
        other => panic!("unexpected error: {other}"),
    }
    assert!(message.contains(&path.display().to_string()), "{message}");
    assert!(!message.contains("env override"), "{message}");
}

/// Loads `json` from a temp file named after `tag`, then removes the file.
fn load_json(tag: &str, json: &str) -> (std::path::PathBuf, Result<Config, ConfigError>) {
    let path = std::env::temp_dir().join(format!("tungsten-{tag}-{}.json", std::process::id()));
    std::fs::write(&path, json).unwrap();
    let result = Config::load(&path);
    let _ = std::fs::remove_file(&path);
    (path, result)
}

fn game_with_id(id: &str) -> GameConfig {
    GameConfig {
        id: Some(id.to_string()),
        version: None,
        user_folder: UserFolder::default(),
    }
}

fn game_id_json(id: &str) -> String {
    serde_json::json!({ "game": { "id": id } }).to_string()
}

#[test]
fn game_section_defaults_to_no_id() {
    assert!(Config::default().game.id.is_none());
    let config: Config = serde_json::from_str("{}").unwrap();
    assert!(config.game.id.is_none());
    assert!(config.game.version.is_none());
    assert!(config.game.validate().is_ok());
    let config: Config =
        serde_json::from_str(r#"{ "game": { "id": "my-game", "version": "1.2 beta" } }"#).unwrap();
    assert_eq!(config.game.id.as_deref(), Some("my-game"));
    assert_eq!(config.game.version.as_deref(), Some("1.2 beta"));
}

#[test]
fn game_ids_that_pass_validate_and_load() {
    for (n, id) in ["my-game", "com.example.game"].into_iter().enumerate() {
        assert!(game_with_id(id).validate().is_ok(), "{id}");
        let (_, loaded) = load_json(&format!("game-id-ok-{n}"), &game_id_json(id));
        assert_eq!(loaded.unwrap().game.id.as_deref(), Some(id));
    }
}

#[test]
fn game_ids_that_fail_name_the_field_through_validate_and_load() {
    let too_long = "a".repeat(65);
    let bad = [
        "",
        too_long.as_str(),
        "../x",
        "/abs",
        ".x",
        "a/b",
        "con.txt",
        "mygame.",
    ];
    for (n, id) in bad.into_iter().enumerate() {
        match game_with_id(id).validate().unwrap_err() {
            ConfigError::InvalidValue {
                path, field, value, ..
            } => {
                assert_eq!(field, "game.id", "{id}");
                assert_eq!(value, id);
                assert!(path.is_empty(), "{path}");
            }
            other => panic!("unexpected error for '{id}': {other}"),
        }
        let (file, loaded) = load_json(&format!("game-id-bad-{n}"), &game_id_json(id));
        match loaded.unwrap_err() {
            ConfigError::InvalidValue { path, field, .. } => {
                assert_eq!(field, "game.id", "{id}");
                assert_eq!(path, file.display().to_string());
            }
            other => panic!("unexpected error for '{id}': {other}"),
        }
    }
}

#[test]
fn game_id_length_limit_is_64() {
    assert!(game_with_id(&"a".repeat(64)).validate().is_ok());
    assert!(game_with_id(&"a".repeat(65)).validate().is_err());
}

#[test]
fn windows_device_names_fail_in_any_case_and_with_any_extension() {
    for id in [
        "CON",
        "prn",
        "Aux",
        "nul.tar.gz",
        "com1",
        "COM9.log",
        "lpt1",
        "Lpt9",
    ] {
        assert!(game_with_id(id).validate().is_err(), "{id}");
    }
    for id in ["com0", "lpt10", "console", "nul-game", "auxiliary", "comx"] {
        assert!(game_with_id(id).validate().is_ok(), "{id}");
    }
}

#[test]
fn game_id_error_set_in_code_names_no_file() {
    let message = game_with_id("../x").validate().unwrap_err().to_string();
    assert!(
        message.starts_with("invalid game.id='../x': expected"),
        "{message}"
    );
}

#[test]
fn logging_level_must_name_a_level() {
    let (file, loaded) = load_json("level-bad", r#"{ "logging": { "level": "verbose" } }"#);
    match loaded.unwrap_err() {
        ConfigError::InvalidValue {
            path,
            field,
            value,
            expected,
        } => {
            assert_eq!(field, "logging.level");
            assert_eq!(value, "verbose");
            assert_eq!(expected, LOGGING_LEVEL_EXPECTED);
            assert_eq!(path, file.display().to_string());
        }
        other => panic!("unexpected error: {other}"),
    }
    let (_, loaded) = load_json("level-upper", r#"{ "logging": { "level": "WARN" } }"#);
    assert_eq!(loaded.unwrap().logging.level, "WARN");
}

#[test]
fn a_missing_file_warning_comes_back_from_take_load_warnings() {
    let mut config = Config::load("/nonexistent/path/tungsten.json").unwrap();
    let warnings = config.take_load_warnings();
    assert_eq!(
        warnings,
        ["Config file '/nonexistent/path/tungsten.json' not found, using defaults"]
    );
    assert!(config.take_load_warnings().is_empty());
}

#[test]
fn a_zero_render_frame_latency_warns_and_falls_back_at_load() {
    let json = r#"{ "render": { "max_frame_latency": 0 } }"#;
    let (_, loaded) = load_json("render-latency-zero", json);
    let mut config = loaded.unwrap();
    assert_eq!(config.render.max_frame_latency, None);
    assert_eq!(
        config.take_load_warnings(),
        ["Config render.max_frame_latency=0 is invalid; expected an integer >= 1; falling back"]
    );
}

#[test]
fn a_display_fallback_comes_back_from_take_load_warnings() {
    let json = r#"{ "display": { "display_mode": "theater_mode", "scale_mode": "integer" } }"#;
    let (_, loaded) = load_json("display-fallback", json);
    let mut config = loaded.unwrap();
    assert!(config.display.display_mode.is_none());
    // `scale_mode` left with 7.1: a stale key is ignored, with no warning.
    let warnings = config.take_load_warnings();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].starts_with("Config display.display_mode='theater_mode' is invalid"),
        "{warnings:?}"
    );
}

#[test]
fn a_legacy_conflict_comes_back_from_take_load_warnings_before_fallbacks() {
    let json = r#"{
        "window": { "vsync": false },
        "display": { "vsync": true, "frame_rate_cap": 0 }
    }"#;
    let (_, loaded) = load_json("legacy-conflict", json);
    let mut config = loaded.unwrap();
    assert_eq!(config.display.vsync, Some(true));
    assert_eq!(
        config.take_load_warnings(),
        [
            "Config display.vsync overrides legacy window.vsync",
            "Config display.frame_rate_cap=0 means uncapped; using None",
        ]
    );
}

#[test]
fn configs_not_from_load_keep_no_warnings() {
    assert!(Config::default().take_load_warnings().is_empty());
    let mut parsed: Config =
        serde_json::from_str(r#"{ "display": { "display_mode": "theater_mode" } }"#).unwrap();
    assert!(parsed.take_load_warnings().is_empty());
}

fn assert_time_defaults(time: &TimeConfig, case: &str) {
    assert_eq!(time.fixed_step_hz, 60, "{case}");
    assert_eq!(time.max_steps_per_frame, 2, "{case}");
    assert!(time.interpolate, "{case}");
}

#[test]
fn a_file_without_a_time_section_or_with_an_empty_one_takes_the_defaults() {
    assert_time_defaults(&Config::default().time, "Config::default");
    let (_, loaded) = load_json("time-none", "{}");
    assert_time_defaults(&loaded.unwrap().time, "no section");
    let (_, loaded) = load_json("time-empty", r#"{ "time": {} }"#);
    assert_time_defaults(&loaded.unwrap().time, "an empty section");
    assert!(TimeConfig::default().validate().is_ok());
}

#[test]
fn a_time_section_sets_the_step_the_bound_and_interpolation() {
    let (_, loaded) = load_json(
        "time-set",
        r#"{ "time": { "fixed_step_hz": 120, "max_steps_per_frame": 4, "interpolate": false } }"#,
    );
    let time = loaded.unwrap().time;
    assert_eq!(time.fixed_step_hz, 120);
    assert_eq!(time.max_steps_per_frame, 4);
    assert!(!time.interpolate);
    let (_, loaded) = load_json("time-30", r#"{ "time": { "fixed_step_hz": 30 } }"#);
    assert_eq!(loaded.unwrap().time.fixed_step_hz, 30);
}

#[test]
fn a_slow_step_or_a_zero_bound_fails_naming_the_field() {
    let cases = [
        (
            "time-20hz",
            r#"{ "time": { "fixed_step_hz": 20 } }"#,
            "time.fixed_step_hz",
            "20",
        ),
        (
            "time-bound-0",
            r#"{ "time": { "max_steps_per_frame": 0 } }"#,
            "time.max_steps_per_frame",
            "0",
        ),
    ];
    for (tag, json, expected_field, expected_value) in cases {
        let (file, loaded) = load_json(tag, json);
        match loaded.unwrap_err() {
            ConfigError::InvalidValue {
                path, field, value, ..
            } => {
                assert_eq!(field, expected_field, "{tag}");
                assert_eq!(value, expected_value, "{tag}");
                assert_eq!(path, file.display().to_string(), "{tag}");
            }
            other => panic!("unexpected error for {tag}: {other}"),
        }
    }
    let time = TimeConfig {
        fixed_step_hz: 20,
        ..TimeConfig::default()
    };
    let message = time.validate().unwrap_err().to_string();
    assert!(
        message.starts_with("invalid time.fixed_step_hz='20': expected"),
        "{message}"
    );
}

#[test]
fn a_utf8_byte_order_mark_is_skipped() {
    // Some editors save JSON with a byte-order mark; serde_json reads it as
    // an unexpected character and the game would not start (`D-008`).
    let (_, loaded) = load_json("bom", "\u{feff}{ \"logging\": { \"level\": \"warn\" } }");
    assert_eq!(loaded.unwrap().logging.level, "warn");
}

fn env_of<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    move |name| {
        vars.iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_string())
    }
}

#[test]
fn user_settings_sit_between_the_file_and_the_environment() {
    let (_, loaded) = load_json(
        "m53-layer",
        r#"{ "display": { "display_mode": "windowed", "resolution": { "width": 1280, "height": 720 } } }"#,
    );
    let mut config = loaded.unwrap();
    let mut settings = Settings::default();
    settings.set_display_mode(Some(DisplayMode::BorderlessFullscreen));
    settings.set_resolution(Some(Resolution {
        width: 1920,
        height: 1080,
    }));

    let mut no_env = config.clone();
    no_env.apply_settings_with(&settings, |_| None).unwrap();
    let state = no_env.display.resolve(&no_env.window, &no_env.render);
    assert_eq!(state.display_mode, DisplayMode::BorderlessFullscreen);

    config
        .apply_settings_with(&settings, env_of(&[(DISPLAY_MODE_ENV, "windowed")]))
        .unwrap();
    let state = config.display.resolve(&config.window, &config.render);
    assert_eq!(
        state.display_mode,
        DisplayMode::Windowed,
        "the environment is last"
    );
    assert_eq!(
        state.resolution,
        Resolution {
            width: 1920,
            height: 1080
        },
        "the settings beat the file"
    );
}

#[test]
fn a_user_vsync_clears_the_present_mode() {
    let (_, loaded) = load_json(
        "m53-vsync",
        r#"{ "display": { "vsync": true, "present_mode": "fifo" }, "render": { "present_mode": "immediate" } }"#,
    );
    let shipped = loaded.unwrap();

    let mut untouched = shipped.clone();
    untouched
        .apply_settings_with(&Settings::default(), |_| None)
        .unwrap();
    assert_eq!(
        untouched.display.present_mode,
        Some(PresentModeConfig::Fifo)
    );

    let mut settings = Settings::default();
    settings.set_vsync(Some(false));
    let mut config = shipped.clone();
    config.apply_settings_with(&settings, |_| None).unwrap();
    assert_eq!(config.display.vsync, Some(false));
    assert_eq!(config.display.present_mode, None);
    assert_eq!(config.render.present_mode, None);
    let state = config.display.resolve(&config.window, &config.render);
    assert!(!state.vsync);
    assert_eq!(state.present_mode, None, "auto follows the player's vsync");

    let mut config = shipped;
    config
        .apply_settings_with(&settings, env_of(&[(DISPLAY_PRESENT_MODE_ENV, "mailbox")]))
        .unwrap();
    assert_eq!(
        config.display.present_mode,
        Some(PresentModeConfig::Mailbox),
        "an override still applies after it"
    );
}

#[test]
fn apply_settings_reapplies_overrides_only_to_a_loaded_config() {
    let env = env_of(&[(DISPLAY_MODE_ENV, "exclusive_fullscreen")]);
    let mut settings = Settings::default();
    settings.set_display_mode(Some(DisplayMode::Windowed));

    let mut in_code = Config::default();
    in_code.apply_settings_with(&settings, &env).unwrap();
    assert_eq!(in_code.display.display_mode, Some(DisplayMode::Windowed));

    let mut loaded = Config::load("/nonexistent/path/tungsten.json").unwrap();
    loaded.apply_settings_with(&settings, &env).unwrap();
    assert_eq!(
        loaded.display.display_mode,
        Some(DisplayMode::ExclusiveFullscreen)
    );

    let error = loaded
        .apply_settings_with(&settings, env_of(&[(DISPLAY_MODE_ENV, "huge")]))
        .unwrap_err();
    assert!(
        matches!(
            error,
            ConfigError::InvalidEnvOverride {
                var: DISPLAY_MODE_ENV,
                ..
            }
        ),
        "{error}"
    );
}

#[test]
fn player_frame_cap_lays_over_the_shipped_cap() {
    let (_, loaded) = load_json("m69-cap", r#"{ "display": { "frame_rate_cap": 60 } }"#);
    let shipped = loaded.unwrap();
    let resolved = |config: &Config| {
        config
            .display
            .resolve(&config.window, &config.render)
            .frame_rate_cap
    };
    assert_eq!(resolved(&shipped), Some(60));

    let mut settings = Settings::default();
    settings.set_frame_rate_cap(Some(FrameRateCap::Fps(NonZeroU32::new(30).unwrap())));
    let mut config = shipped.clone();
    config.apply_settings_with(&settings, |_| None).unwrap();
    assert_eq!(config.display.frame_rate_cap, Some(30));
    assert_eq!(resolved(&config), Some(30));

    settings.set_frame_rate_cap(Some(FrameRateCap::Uncapped));
    let mut config = shipped.clone();
    config.apply_settings_with(&settings, |_| None).unwrap();
    assert_eq!(
        config.display.frame_rate_cap, None,
        "uncapped over a shipped 60"
    );
    assert_eq!(resolved(&config), None);

    let mut untouched = shipped.clone();
    untouched
        .apply_settings_with(&Settings::default(), |_| None)
        .unwrap();
    assert_eq!(
        resolved(&untouched),
        Some(60),
        "unset keeps the shipped cap"
    );
}

#[test]
fn player_frame_cap_yields_to_the_environment() {
    let (_, loaded) = load_json("m69-cap-env", r#"{ "display": { "frame_rate_cap": 60 } }"#);
    let mut settings = Settings::default();
    settings.set_frame_rate_cap(Some(FrameRateCap::Fps(NonZeroU32::new(30).unwrap())));
    let mut config = loaded.unwrap();
    config
        .apply_settings_with(&settings, env_of(&[(DISPLAY_FRAME_RATE_CAP_ENV, "144")]))
        .unwrap();
    assert_eq!(
        config.display.frame_rate_cap,
        Some(144),
        "the environment is last"
    );

    let (_, loaded) = load_json(
        "m69-cap-env-0",
        r#"{ "display": { "frame_rate_cap": 60 } }"#,
    );
    let mut config = loaded.unwrap();
    config
        .apply_settings_with(&settings, env_of(&[(DISPLAY_FRAME_RATE_CAP_ENV, "0")]))
        .unwrap();
    assert_eq!(
        config.display.frame_rate_cap, None,
        "0 in the environment uncaps"
    );
}

#[test]
fn audio_defaults_to_full_volume() {
    let audio = AudioConfig::default();
    assert_eq!(audio.master_volume, 1.0);
    assert!(audio.bus_volumes.is_empty());
    for &bus in crate::audio::AudioBus::ALL {
        assert_eq!(audio.bus_volume(bus), 1.0, "{bus:?}");
    }
    assert!(audio.validate().is_ok());
    assert_eq!(Config::default().audio, audio);
    let (_, loaded) = load_json("audio-none", "{}");
    assert_eq!(loaded.unwrap().audio, audio, "no section");
    let (_, loaded) = load_json("audio-empty", r#"{ "audio": {} }"#);
    assert_eq!(loaded.unwrap().audio, audio, "an empty section");
}

#[test]
fn audio_reads_master_and_bus_volumes() {
    use crate::audio::AudioBus;
    let (_, loaded) = load_json(
        "audio-set",
        r#"{ "audio": { "master_volume": 0.8, "bus_volumes": { "music": 0.5, "effects": 0 } } }"#,
    );
    let audio = loaded.unwrap().audio;
    assert_eq!(audio.master_volume, 0.8);
    assert_eq!(audio.bus_volume(AudioBus::Music), 0.5);
    assert_eq!(audio.bus_volume(AudioBus::Effects), 0.0);
    let (_, loaded) = load_json(
        "audio-one-bus",
        r#"{ "audio": { "bus_volumes": { "music": 1 } } }"#,
    );
    let audio = loaded.unwrap().audio;
    assert_eq!(audio.master_volume, 1.0, "a master left out is 1");
    assert_eq!(audio.bus_volume(AudioBus::Music), 1.0);
    assert_eq!(
        audio.bus_volume(AudioBus::Effects),
        1.0,
        "a bus left out is 1"
    );
}

#[test]
fn audio_refuses_out_of_range_non_finite_unknown_bus_and_unknown_key() {
    use crate::audio::AudioBus;
    let cases = [
        (
            "audio-master-high",
            r#"{ "audio": { "master_volume": 1.5 } }"#,
            "audio.master_volume",
            "1.5",
        ),
        (
            "audio-master-negative",
            r#"{ "audio": { "master_volume": -0.1 } }"#,
            "audio.master_volume",
            "-0.1",
        ),
        (
            "audio-bus-high",
            r#"{ "audio": { "bus_volumes": { "effects": 2 } } }"#,
            "audio.bus_volumes",
            "effects: 2",
        ),
    ];
    for (tag, json, expected_field, expected_value) in cases {
        let (file, loaded) = load_json(tag, json);
        match loaded.unwrap_err() {
            ConfigError::InvalidValue {
                path, field, value, ..
            } => {
                assert_eq!(field, expected_field, "{tag}");
                assert_eq!(value, expected_value, "{tag}");
                assert_eq!(path, file.display().to_string(), "{tag}");
            }
            other => panic!("unexpected error for {tag}: {other}"),
        }
    }
    // JSON has no NaN or infinity; a config built in code can.
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let audio = AudioConfig {
            master_volume: bad,
            ..AudioConfig::default()
        };
        assert!(audio.validate().is_err(), "master {bad}");
        let audio = AudioConfig {
            bus_volumes: HashMap::from([(AudioBus::Music, bad)]),
            ..AudioConfig::default()
        };
        let message = audio.validate().unwrap_err().to_string();
        assert!(
            message.starts_with("invalid audio.bus_volumes='music: "),
            "{message}"
        );
    }
    for (tag, json) in [
        (
            "audio-unknown-bus",
            r#"{ "audio": { "bus_volumes": { "voice": 0.5 } } }"#,
        ),
        ("audio-unknown-key", r#"{ "audio": { "volume": 0.5 } }"#),
        (
            "audio-not-a-number",
            r#"{ "audio": { "master_volume": "loud" } }"#,
        ),
    ] {
        let (_, loaded) = load_json(tag, json);
        assert!(
            matches!(loaded, Err(ConfigError::Parse { .. })),
            "{tag}: {loaded:?}"
        );
    }
}

#[test]
fn the_assets_section_names_no_manifest_by_default() {
    let assets = Config::default().assets;
    assert_eq!(assets.manifest, None);
    assert_eq!(assets.hot_reload, None);
    // Unset, the reload follows the build.
    assert!(assets.hot_reload_or(true));
    assert!(!assets.hot_reload_or(false));

    let (_, loaded) = load_json(
        "assets-named",
        r#"{ "assets": { "manifest": "assets/manifest.json", "hot_reload": false } }"#,
    );
    let assets = loaded.expect("a valid assets section").assets;
    assert_eq!(
        assets.manifest.as_deref(),
        Some(std::path::Path::new("assets/manifest.json"))
    );
    assert!(!assets.hot_reload_or(true), "a set reload wins");
}

#[test]
fn an_unknown_assets_key_fails() {
    for (tag, json) in [
        (
            "assets-unknown-key",
            r#"{ "assets": { "manifests": "assets/manifest.json" } }"#,
        ),
        (
            "assets-not-a-bool",
            r#"{ "assets": { "hot_reload": "yes" } }"#,
        ),
    ] {
        let (_, loaded) = load_json(tag, json);
        assert!(
            matches!(loaded, Err(ConfigError::Parse { .. })),
            "{tag}: {loaded:?}"
        );
    }
}

#[test]
fn the_ui_section_reads_each_field() {
    let config: Config = serde_json::from_str(
        r#"{ "ui": { "theme": "shell", "reference_height": 720, "min_viewport": [731, 411],
                     "scale": 0.75, "hud_corner": "top_right",
                     "cursor": { "sprite": "pointer", "size": [16, 16], "hotspot": [1, 2] } } }"#,
    )
    .expect("a ui section");
    let ui = &config.ui;
    assert_eq!(ui.theme.as_deref(), Some("shell"));
    assert_eq!(ui.reference_height, Some(720.0));
    assert_eq!(ui.min_viewport, Some([731.0, 411.0]));
    assert_eq!(ui.scale, Some(0.75));
    assert_eq!(ui.hud_corner, Some(UiCorner::TopRight));
    let cursor = ui.cursor.as_ref().expect("a cursor");
    assert_eq!(
        (cursor.sprite.as_str(), cursor.size, cursor.hotspot),
        ("pointer", [16.0, 16.0], [1.0, 2.0])
    );
    let corner: Config =
        serde_json::from_str(r#"{ "ui": { "cursor": { "sprite": "x", "size": [8, 8] } } }"#)
            .expect("a hotspot left out");
    assert_eq!(
        corner.ui.cursor.map(|cursor| cursor.hotspot),
        Some([0.0, 0.0])
    );
    for bad in [
        r#"{ "ui": { "themes": "x" } }"#,
        r#"{ "ui": { "hud_corner": "middle" } }"#,
        r#"{ "ui": { "cursor": { "sprite": "x" } } }"#,
    ] {
        assert!(serde_json::from_str::<Config>(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_page_stands_without_what_it_replaces() {
    let (_, loaded) = load_json("page", r#"{ "ui": { "page": [1280, 720] } }"#);
    assert_eq!(loaded.unwrap().ui.page, Some([1280.0, 720.0]));
    for (tag, field) in [
        ("page-reference", r#""reference_height": 720"#),
        ("page-floor", r#""min_viewport": [731, 411]"#),
        ("page-scale", r#""scale": 0.75"#),
    ] {
        let json = format!(r#"{{ "ui": {{ "page": [1280, 720], {field} }} }}"#);
        let (path, loaded) = load_json(tag, &json);
        let error = loaded.expect_err(tag).to_string();
        assert_eq!(
            error,
            format!(
                "invalid ui.page='[1280, 720]' in '{}': expected a page without \
                 ui.reference_height, ui.min_viewport and ui.scale, which it replaces",
                path.display()
            ),
        );
    }
    for (tag, page) in [("page-zero", "[0, 720]"), ("page-below", "[1280, -1]")] {
        let (_, loaded) = load_json(tag, &format!(r#"{{ "ui": {{ "page": {page} }} }}"#));
        let error = loaded.expect_err(tag).to_string();
        assert!(
            error.ends_with("expected a width and a height in UI units, both finite and above 0"),
            "{error}"
        );
    }
    assert!(UiConfig::default().validate().is_ok());
}

#[test]
fn an_absent_ui_section_keeps_the_defaults() {
    let config: Config = serde_json::from_str("{}").expect("an empty config");
    assert_eq!(config.ui, UiConfig::default());
    let ui = UiConfig::default();
    assert!(ui.theme.is_none() && ui.reference_height.is_none() && ui.min_viewport.is_none());
    assert!(ui.scale.is_none() && ui.hud_corner.is_none() && ui.cursor.is_none());
    assert!(ui.page.is_none());
    let empty: Config = serde_json::from_str(r#"{ "ui": {} }"#).expect("an empty section");
    assert_eq!(empty.ui, UiConfig::default());
}

#[test]
fn the_physics_section_sets_gravity_and_the_broadphase_cell() {
    let (_, loaded) = load_json(
        "physics-set",
        r#"{ "physics": { "gravity": [0, 900], "broadphase_cell": 48 } }"#,
    );
    let physics = loaded.unwrap().physics;
    assert_eq!(physics.gravity, [0.0, 900.0]);
    assert_eq!(physics.broadphase_cell, 48.0);
    let (_, loaded) = load_json(
        "physics-gravity",
        r#"{ "physics": { "gravity": [-10, 5.5] } }"#,
    );
    let physics = loaded.unwrap().physics;
    assert_eq!(
        (physics.gravity, physics.broadphase_cell),
        ([-10.0, 5.5], 32.0),
        "a field left out keeps its default"
    );
    let (_, loaded) = load_json("physics-unknown", r#"{ "physics": { "gravty": [0, 1] } }"#);
    assert!(matches!(loaded, Err(ConfigError::Parse { .. })));
}

#[test]
fn the_particles_section_sets_the_budget() {
    let (_, loaded) = load_json("particles-set", r#"{ "particles": { "budget": 4000 } }"#);
    assert_eq!(loaded.unwrap().particles.budget, 4000);
    let (_, loaded) = load_json("particles-none", r#"{ "particles": { "budget": 0 } }"#);
    assert_eq!(loaded.unwrap().particles.budget, 0, "no particles at all");
    let (_, loaded) = load_json("particles-negative", r#"{ "particles": { "budget": -1 } }"#);
    assert!(matches!(loaded, Err(ConfigError::Parse { .. })));
}

#[test]
fn absent_sections_keep_the_engine_defaults() {
    let engine = crate::physics::PhysicsConfig::default();
    for (tag, json) in [
        ("sections-none", "{}"),
        ("sections-empty", r#"{ "physics": {}, "particles": {} }"#),
    ] {
        let (_, loaded) = load_json(tag, json);
        let config = loaded.unwrap();
        assert_eq!(config.physics.gravity, engine.gravity.to_array(), "{tag}");
        assert_eq!(
            config.physics.broadphase_cell, engine.broadphase_cell_size,
            "{tag}"
        );
        assert_eq!(
            config.particles.budget,
            crate::assets::ParticleBudget::DEFAULT_GLOBAL_CAP,
            "{tag}"
        );
    }
    assert_eq!(Config::default().physics, PhysicsSection::default());
    assert_eq!(Config::default().particles.budget, 10_000);
    assert!(PhysicsSection::default().validate().is_ok());
}

#[test]
fn a_cell_not_above_zero_fails_the_load() {
    for (tag, json, value) in [
        ("cell-0", r#"{ "physics": { "broadphase_cell": 0 } }"#, "0"),
        (
            "cell-negative",
            r#"{ "physics": { "broadphase_cell": -8 } }"#,
            "-8",
        ),
    ] {
        let (file, loaded) = load_json(tag, json);
        match loaded.unwrap_err() {
            ConfigError::InvalidValue {
                path,
                field,
                value: got,
                ..
            } => {
                assert_eq!(field, "physics.broadphase_cell", "{tag}");
                assert_eq!(got, value, "{tag}");
                assert_eq!(path, file.display().to_string(), "{tag}");
            }
            other => panic!("unexpected error for {tag}: {other}"),
        }
    }
    // A section built in code is checked by `validate`, as `App::new` runs it.
    let physics = PhysicsSection {
        gravity: [f32::NAN, 0.0],
        ..PhysicsSection::default()
    };
    let message = physics.validate().unwrap_err().to_string();
    assert!(
        message.starts_with("invalid physics.gravity='[NaN, 0]'"),
        "{message}"
    );
}

#[test]
fn the_physics_section_sets_the_steps_workers() {
    assert_eq!(PhysicsSection::default().workers, 0, "0 is automatic");
    let (_, loaded) = load_json("physics-workers", r#"{ "physics": { "workers": 4 } }"#);
    assert_eq!(loaded.unwrap().physics.workers, 4);
    let (file, loaded) = load_json("physics-workers-65", r#"{ "physics": { "workers": 65 } }"#);
    match loaded.unwrap_err() {
        ConfigError::InvalidValue {
            path,
            field,
            value,
            expected,
        } => {
            assert_eq!(field, "physics.workers");
            assert_eq!(value, "65");
            assert_eq!(expected, PHYSICS_WORKERS_EXPECTED);
            assert_eq!(path, file.display().to_string());
        }
        other => panic!("unexpected error: {other}"),
    }
    let (_, loaded) = load_json("physics-workers-neg", r#"{ "physics": { "workers": -1 } }"#);
    assert!(matches!(loaded, Err(ConfigError::Parse { .. })));
}

#[test]
fn the_physics_section_sets_the_workers_spin() {
    assert_eq!(
        PhysicsSection::default().worker_spin_ms,
        0,
        "a worker parks unless the game asks"
    );
    for (millis, json) in [
        (3, r#"{ "physics": { "worker_spin_ms": 3 } }"#),
        (50, r#"{ "physics": { "worker_spin_ms": 50 } }"#),
    ] {
        let (_, loaded) = load_json("physics-spin", json);
        assert_eq!(loaded.unwrap().physics.worker_spin_ms, millis);
    }
    let (file, loaded) = load_json(
        "physics-spin-51",
        r#"{ "physics": { "worker_spin_ms": 51 } }"#,
    );
    match loaded.unwrap_err() {
        ConfigError::InvalidValue {
            path,
            field,
            value,
            expected,
        } => {
            assert_eq!(field, "physics.worker_spin_ms");
            assert_eq!(value, "51");
            assert_eq!(expected, PHYSICS_WORKER_SPIN_EXPECTED);
            assert_eq!(path, file.display().to_string());
        }
        other => panic!("unexpected error: {other}"),
    }
    let (_, loaded) = load_json(
        "physics-spin-neg",
        r#"{ "physics": { "worker_spin_ms": -1 } }"#,
    );
    assert!(matches!(loaded, Err(ConfigError::Parse { .. })));
}

#[test]
fn the_physics_workers_variable_overrides_the_file() {
    let mut config = Config::default();
    config.physics.workers = 6;
    config.apply_physics_workers_override("1").unwrap();
    assert_eq!(config.physics.workers, 1);
    config.apply_physics_workers_override("0").unwrap();
    assert_eq!(config.physics.workers, 0);
    for bad in ["65", "-1", "two", ""] {
        match config.apply_physics_workers_override(bad).unwrap_err() {
            ConfigError::InvalidEnvOverride {
                var,
                value,
                expected,
            } => {
                assert_eq!(var, PHYSICS_WORKERS_ENV);
                assert_eq!(value, bad);
                assert_eq!(expected, PHYSICS_WORKERS_EXPECTED);
            }
            other => panic!("unexpected error: {other}"),
        }
    }
    assert_eq!(config.physics.workers, 0, "a refused value changes nothing");
}
