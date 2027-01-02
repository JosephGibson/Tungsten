use super::*;
use crate::assets::AnchorExpect;
use crate::assets::material::MaterialUniformDefaults;
use std::io::Write;

fn write_manifest(dir: &Path, content: &str) -> PathBuf {
    let path = dir.join("manifest.json");
    let mut f = std::fs::File::create(&path).unwrap();
    f.write_all(content.as_bytes()).unwrap();
    path
}

fn write_file(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::File::create(&path).unwrap();
    path
}

#[test]
fn load_empty_manifest() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"sprites": {}, "animations": {}}"#);
    let m = ResolvedManifest::load(&path).unwrap();
    assert!(m.sprites.is_empty());
    assert!(m.animations.is_empty());
    assert!(m.fonts.is_empty());
}

#[test]
fn load_manifest_with_sprites() {
    let tmp = tempdir();
    write_file(&tmp, "hero.png");
    let path = write_manifest(
        &tmp,
        r#"{"sprites": {"hero": {"path": "hero.png", "filter": "nearest"}}}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert!(m.sprites.contains_key("hero"));
    assert_eq!(m.sprites["hero"].filter, FilterMode::Nearest);
}

#[test]
fn load_manifest_missing_sprite_file() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"sprites": {"hero": {"path": "missing.png"}}}"#);
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(matches!(err, ManifestError::MissingFile { .. }));
}

#[test]
fn load_manifest_missing_animation_file() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"animations": {"walk": {"path": "walk.json"}}}"#);
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(matches!(err, ManifestError::MissingAnimationFile { .. }));
}

#[test]
fn load_manifest_invalid_json() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, "NOT JSON!");
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(matches!(err, ManifestError::Parse { .. }));
}

#[test]
fn load_manifest_nonexistent_file() {
    let err = ResolvedManifest::load("/nonexistent/manifest.json").unwrap_err();
    assert!(matches!(err, ManifestError::Io { .. }));
}

#[test]
fn merge_success() {
    let mut a = ResolvedManifest::default();
    a.sprites.insert(
        "hero".into(),
        ResolvedSprite {
            path: "hero.png".into(),
            filter: FilterMode::Nearest,
            normal_path: None,
            emissive_path: None,
            recipes: MapRecipes::default(),
            nine_slice: None,
            pack: None,
            place: None,
            rect: None,
            anchor: None,
            points: BTreeMap::default(),
            boxes: BTreeMap::default(),
        },
    );

    let mut b = ResolvedManifest::default();
    b.sprites.insert(
        "enemy".into(),
        ResolvedSprite {
            path: "enemy.png".into(),
            filter: FilterMode::Linear,
            normal_path: None,
            emissive_path: None,
            recipes: MapRecipes::default(),
            nine_slice: None,
            pack: None,
            place: None,
            rect: None,
            anchor: None,
            points: BTreeMap::default(),
            boxes: BTreeMap::default(),
        },
    );

    a.merge(b).unwrap();
    assert!(a.sprites.contains_key("hero"));
    assert!(a.sprites.contains_key("enemy"));
}

#[test]
fn merge_duplicate_sprite_is_error() {
    let mut a = ResolvedManifest::default();
    a.sprites.insert(
        "hero".into(),
        ResolvedSprite {
            path: "hero.png".into(),
            filter: FilterMode::Nearest,
            normal_path: None,
            emissive_path: None,
            recipes: MapRecipes::default(),
            nine_slice: None,
            pack: None,
            place: None,
            rect: None,
            anchor: None,
            points: BTreeMap::default(),
            boxes: BTreeMap::default(),
        },
    );

    let mut b = ResolvedManifest::default();
    b.sprites.insert(
        "hero".into(),
        ResolvedSprite {
            path: "hero2.png".into(),
            filter: FilterMode::Nearest,
            normal_path: None,
            emissive_path: None,
            recipes: MapRecipes::default(),
            nine_slice: None,
            pack: None,
            place: None,
            rect: None,
            anchor: None,
            points: BTreeMap::default(),
            boxes: BTreeMap::default(),
        },
    );

    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "hero"));
}

#[test]
fn merge_duplicate_animation_is_error() {
    let mut a = ResolvedManifest::default();
    a.animations.insert(
        "walk".into(),
        ResolvedAnimation {
            path: "walk.json".into(),
        },
    );

    let mut b = ResolvedManifest::default();
    b.animations.insert(
        "walk".into(),
        ResolvedAnimation {
            path: "walk2.json".into(),
        },
    );

    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "walk"));
}

#[test]
fn load_manifest_with_fonts() {
    let tmp = tempdir();
    write_file(&tmp, "sans.ttf");
    let path = write_manifest(&tmp, r#"{"fonts": {"sans": {"path": "sans.ttf"}}}"#);
    let m = ResolvedManifest::load(&path).unwrap();
    assert!(m.fonts.contains_key("sans"));
}

#[test]
fn load_manifest_missing_font_file() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"fonts": {"sans": {"path": "missing.ttf"}}}"#);
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(matches!(err, ManifestError::MissingFontFile { .. }));
}

#[test]
fn merge_duplicate_font_is_error() {
    let mut a = ResolvedManifest::default();
    a.fonts.insert(
        "sans".into(),
        ResolvedFont {
            path: "sans.ttf".into(),
        },
    );

    let mut b = ResolvedManifest::default();
    b.fonts.insert(
        "sans".into(),
        ResolvedFont {
            path: "sans2.ttf".into(),
        },
    );

    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "sans"));
}

#[test]
fn load_manifest_with_sounds() {
    let tmp = tempdir();
    write_file(&tmp, "blip.ogg");
    let path = write_manifest(
        &tmp,
        r#"{"sounds": {"sfx_blip": {"path": "blip.ogg", "looping": false, "volume": 0.8}}}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert!(m.sounds.contains_key("sfx_blip"));
    let s = &m.sounds["sfx_blip"];
    assert!(!s.looping);
    assert!((s.volume - 0.8).abs() < 1e-6);
}

#[test]
fn sound_defaults_looping_false_volume_one() {
    let tmp = tempdir();
    write_file(&tmp, "blip.ogg");
    let path = write_manifest(&tmp, r#"{"sounds": {"sfx_blip": {"path": "blip.ogg"}}}"#);
    let m = ResolvedManifest::load(&path).unwrap();
    let s = &m.sounds["sfx_blip"];
    assert!(!s.looping);
    assert!((s.volume - 1.0).abs() < 1e-6);
}

#[test]
fn a_sound_volume_must_be_finite_and_not_negative() {
    // The mixer multiplies by it: 1e39 narrows to an infinite f32, and a
    // negative gain inverts the waveform.
    let tmp = tempdir();
    write_file(&tmp, "blip.ogg");
    for volume in ["1e39", "-2", "-0.5"] {
        let path = write_manifest(
            &tmp,
            &format!(r#"{{"sounds": {{"sfx_blip": {{"path": "blip.ogg", "volume": {volume}}}}}}}"#),
        );
        let err = ResolvedManifest::load(&path).unwrap_err();
        assert!(
            matches!(err, ManifestError::Parse { .. }),
            "{volume}: {err}"
        );
        assert!(err.to_string().contains("volume"), "{volume}: {err}");
    }
    let path = write_manifest(
        &tmp,
        r#"{"sounds": {"sfx_blip": {"path": "blip.ogg", "volume": 0}}}"#,
    );
    assert_eq!(
        ResolvedManifest::load(&path).unwrap().sounds["sfx_blip"].volume,
        0.0
    );
}

/// The sound `sfx_blip` loaded from a manifest naming `fields` beside its
/// path, or the load's error.
fn load_sound(tmp: &Path, fields: &str) -> Result<ResolvedSound, ManifestError> {
    write_file(tmp, "blip.ogg");
    let path = write_manifest(
        tmp,
        &format!(r#"{{"sounds": {{"sfx_blip": {{"path": "blip.ogg"{fields}}}}}}}"#),
    );
    ResolvedManifest::load(&path).map(|manifest| manifest.sounds["sfx_blip"].clone())
}

#[test]
fn a_sound_bus_is_music_or_effects_and_defaults_to_effects() {
    let tmp = tempdir();
    assert_eq!(load_sound(&tmp, "").unwrap().bus, AudioBus::Effects);
    assert_eq!(
        load_sound(&tmp, r#", "bus": "music""#).unwrap().bus,
        AudioBus::Music
    );
    assert_eq!(
        load_sound(&tmp, r#", "bus": "effects""#).unwrap().bus,
        AudioBus::Effects
    );
    for bus in [r#""voice""#, r#""Music""#, "3"] {
        let err = load_sound(&tmp, &format!(r#", "bus": {bus}"#)).unwrap_err();
        assert!(matches!(err, ManifestError::Parse { .. }), "{bus}: {err}");
        let message = err.to_string();
        assert!(message.contains("sound `sfx_blip`"), "{bus}: {message}");
    }
}

#[test]
fn a_sound_max_voices_is_1_to_64_and_defaults_to_64() {
    let tmp = tempdir();
    assert_eq!(load_sound(&tmp, "").unwrap().max_voices, 64);
    for limit in [1, 4, 64] {
        let sound = load_sound(&tmp, &format!(r#", "max_voices": {limit}"#)).unwrap();
        assert_eq!(sound.max_voices, limit);
    }
    for limit in ["0", "65", "-1", "2.5", r#""four""#] {
        let err = load_sound(&tmp, &format!(r#", "max_voices": {limit}"#)).unwrap_err();
        assert!(matches!(err, ManifestError::Parse { .. }), "{limit}: {err}");
        let message = err.to_string();
        assert!(message.contains("sound `sfx_blip`"), "{limit}: {message}");
    }
    let message = load_sound(&tmp, r#", "max_voices": 65"#)
        .unwrap_err()
        .to_string();
    assert!(
        message.contains("max_voices 65 is outside 1..=64"),
        "{message}"
    );
}

#[test]
fn a_repeated_id_inside_one_section_is_an_error() {
    // `D-017`: duplicate IDs are fatal. serde's map kept the last entry,
    // so a repeat inside one manifest passed while one across two failed.
    let tmp = tempdir();
    write_file(&tmp, "a.png");
    write_file(&tmp, "b.png");
    write_file(&tmp, "blip.ogg");
    for json in [
        r#"{"sprites": {"hero": {"path": "a.png"}, "hero": {"path": "b.png"}}}"#,
        r#"{"sounds": {"blip": {"path": "blip.ogg"}, "blip": {"path": "blip.ogg"}}}"#,
    ] {
        let path = write_manifest(&tmp, json);
        let err = ResolvedManifest::load(&path).unwrap_err();
        assert!(matches!(err, ManifestError::Parse { .. }), "{json}: {err}");
        assert!(err.to_string().contains("duplicate ID"), "{json}: {err}");
    }
    let path = write_manifest(
        &tmp,
        r#"{"sprites": {"hero": {"path": "a.png"}, "villain": {"path": "b.png"}}}"#,
    );
    assert_eq!(ResolvedManifest::load(&path).unwrap().sprites.len(), 2);
}

#[test]
fn load_manifest_missing_sound_file() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"sounds": {"sfx_blip": {"path": "missing.ogg"}}}"#);
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(matches!(err, ManifestError::MissingSoundFile { .. }));
}

#[test]
fn merge_duplicate_sound_is_error() {
    let mut a = ResolvedManifest::default();
    a.sounds.insert(
        "sfx_blip".into(),
        ResolvedSound {
            path: "blip.ogg".into(),
            looping: false,
            volume: 1.0,
            bus: AudioBus::Effects,
            max_voices: 64,
        },
    );

    let mut b = ResolvedManifest::default();
    b.sounds.insert(
        "sfx_blip".into(),
        ResolvedSound {
            path: "blip2.ogg".into(),
            looping: false,
            volume: 1.0,
            bus: AudioBus::Effects,
            max_voices: 64,
        },
    );

    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "sfx_blip"));
}

#[test]
fn load_manifest_with_tilemaps() {
    let tmp = tempdir();
    write_file(&tmp, "maps/demo.tmj");
    let path = write_manifest(&tmp, r#"{"tilemaps": {"demo": {"path": "maps/demo.tmj"}}}"#);
    let m = ResolvedManifest::load(&path).unwrap();
    assert!(m.tilemaps.contains_key("demo"));
}

#[test]
fn load_manifest_missing_tilemap_file() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"tilemaps": {"demo": {"path": "nope.tmj"}}}"#);
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(matches!(err, ManifestError::MissingTilemapFile { .. }));
}

#[test]
fn merge_duplicate_tilemap_is_error() {
    let mut a = ResolvedManifest::default();
    a.tilemaps.insert(
        "demo".into(),
        ResolvedTilemap {
            path: "demo.tmj".into(),
        },
    );
    let mut b = ResolvedManifest::default();
    b.tilemaps.insert(
        "demo".into(),
        ResolvedTilemap {
            path: "demo2.tmj".into(),
        },
    );
    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "demo"));
}

#[test]
fn load_manifest_with_particles() {
    let tmp = tempdir();
    write_file(&tmp, "particles/spark.json");
    let path = write_manifest(
        &tmp,
        r#"{"particles": {"spark": {"path": "particles/spark.json"}}}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert!(m.particles.contains_key("spark"));
}

#[test]
fn load_manifest_missing_particle_file() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"particles": {"spark": {"path": "nope.json"}}}"#);
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(matches!(err, ManifestError::MissingParticleFile { .. }));
}

#[test]
fn merge_duplicate_particle_is_error() {
    let mut a = ResolvedManifest::default();
    a.particles.insert(
        "spark".into(),
        ResolvedParticle {
            path: "spark.json".into(),
        },
    );
    let mut b = ResolvedManifest::default();
    b.particles.insert(
        "spark".into(),
        ResolvedParticle {
            path: "spark2.json".into(),
        },
    );
    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "spark"));
}

#[test]
fn load_manifest_with_shaders() {
    let tmp = tempdir();
    write_file(&tmp, "shaders/sprite.wgsl");
    let path = write_manifest(
        &tmp,
        r#"{"shaders": {"sprite": {"path": "shaders/sprite.wgsl"}}}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert!(m.shaders.contains_key("sprite"));
    assert!(m.shaders["sprite"].path.ends_with("sprite.wgsl"));
}

#[test]
fn load_manifest_missing_shader_file() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"shaders": {"sprite": {"path": "missing.wgsl"}}}"#);
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(matches!(err, ManifestError::MissingShaderFile { .. }));
}

#[test]
fn merge_duplicate_shader_is_error() {
    let mut a = ResolvedManifest::default();
    a.shaders.insert(
        "sprite".into(),
        ResolvedShader {
            path: "sprite.wgsl".into(),
        },
    );
    let mut b = ResolvedManifest::default();
    b.shaders.insert(
        "sprite".into(),
        ResolvedShader {
            path: "sprite2.wgsl".into(),
        },
    );
    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "sprite"));
}

#[test]
fn load_manifest_with_materials_resolves_shader_cross_ref() {
    let tmp = tempdir();
    write_file(&tmp, "shaders/flash.wgsl");
    let path = write_manifest(
        &tmp,
        r#"{
            "shaders": {"flash": {"path": "shaders/flash.wgsl"}},
            "materials": {"damage_flash": {"shader": "flash", "uniform_defaults": {"f32s": [0.5, 0.0, 0.0, 0.0]}}}
        }"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    let material = m.materials.get("damage_flash").expect("material present");
    assert_eq!(material.shader, "flash");
    assert!((material.uniform_defaults.f32s[0] - 0.5).abs() < 1e-6);
}

#[test]
fn load_manifest_material_shader_missing_is_error() {
    let tmp = tempdir();
    let path = write_manifest(
        &tmp,
        r#"{"materials": {"damage_flash": {"shader": "nope"}}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(err, ManifestError::MaterialShaderMissing { id, shader } if id == "damage_flash" && shader == "nope")
    );
}

#[test]
fn load_manifest_with_post_effects_resolves_shader_cross_ref() {
    let tmp = tempdir();
    write_file(&tmp, "shaders/heat.wgsl");
    let path = write_manifest(
        &tmp,
        r#"{
            "shaders": {"heat": {"path": "shaders/heat.wgsl"}},
            "post_effects": {
                "heat": {"shader": "heat", "uniform_defaults": {"f32s": [0.5, 0.0, 0.0, 0.0]}},
                "plain": {"shader": "heat"}
            }
        }"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    let effect = m.post_effects.get("heat").expect("effect present");
    assert_eq!(effect.shader, "heat");
    assert!((effect.uniform_defaults.f32s[0] - 0.5).abs() < 1e-6);
    assert!(effect.source_manifest.ends_with("manifest.json"));
    assert_eq!(m.post_effects["plain"].uniform_defaults.f32s, [0.0; 4]);
    assert!(m.materials.is_empty());
}

#[test]
fn load_manifest_post_effect_shader_missing_is_error() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"post_effects": {"heat": {"shader": "nope"}}}"#);
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert_eq!(
        err.to_string(),
        "post effect 'heat' references unknown shader 'nope'"
    );
    assert!(
        matches!(err, ManifestError::PostEffectShaderMissing { id, shader } if id == "heat" && shader == "nope")
    );
    // `tungsten check` reads past it and names the entry.
    let (graph, issues) = ResolvedManifest::load_for_check(&[&path], &tmp);
    assert_eq!(issues.len(), 1, "{:?}", messages(&issues));
    assert!(
        matches!(&issues[0].error, ManifestError::PostEffectShaderMissing { id, .. } if id == "heat")
    );
    assert_eq!(issues[0].manifest, path);
    drop(graph);
}

#[test]
fn merge_post_effects_checks_shaders_and_duplicates() {
    let effect = |manifest: &str, shader: &str| ResolvedPostEffect {
        source_manifest: manifest.into(),
        shader: shader.into(),
        uniform_defaults: MaterialUniformDefaults::default(),
    };
    // A sibling root's shader resolves.
    let mut a = ResolvedManifest::default();
    a.shaders.insert(
        "heat".into(),
        ResolvedShader {
            path: "heat.wgsl".into(),
        },
    );
    let mut b = ResolvedManifest::default();
    b.post_effects
        .insert("heat".into(), effect("b.json", "heat"));
    a.merge(b).unwrap();
    assert!(a.post_effects.contains_key("heat"));
    // A shader no root declares does not.
    let mut c = ResolvedManifest::default();
    c.post_effects
        .insert("smoke".into(), effect("c.json", "absent"));
    let err = a.clone().merge(c).unwrap_err();
    assert!(
        matches!(err, ManifestError::PostEffectShaderMissing { id, shader } if id == "smoke" && shader == "absent")
    );
    // Two roots may not declare one effect.
    let mut d = ResolvedManifest::default();
    d.post_effects
        .insert("heat".into(), effect("d.json", "heat"));
    let err = a.merge(d).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "heat"));
}

#[test]
fn merge_material_resolves_shader_from_sibling_manifest() {
    let mut a = ResolvedManifest::default();
    a.shaders.insert(
        "flash".into(),
        ResolvedShader {
            path: "flash.wgsl".into(),
        },
    );
    let mut b = ResolvedManifest::default();
    b.materials.insert(
        "damage_flash".into(),
        ResolvedMaterial {
            source_manifest: "b.json".into(),
            shader: "flash".into(),
            uniform_defaults: MaterialUniformDefaults::default(),
        },
    );
    a.merge(b).unwrap();
    assert!(a.materials.contains_key("damage_flash"));
}

#[test]
fn merge_material_missing_shader_is_error() {
    let mut a = ResolvedManifest::default();
    let mut b = ResolvedManifest::default();
    b.materials.insert(
        "damage_flash".into(),
        ResolvedMaterial {
            source_manifest: "b.json".into(),
            shader: "absent_shader".into(),
            uniform_defaults: MaterialUniformDefaults::default(),
        },
    );
    let err = a.merge(b).unwrap_err();
    assert!(
        matches!(err, ManifestError::MaterialShaderMissing { id, shader } if id == "damage_flash" && shader == "absent_shader")
    );
}

#[test]
fn merge_duplicate_material_is_error() {
    let mut a = ResolvedManifest::default();
    a.shaders.insert(
        "flash".into(),
        ResolvedShader {
            path: "flash.wgsl".into(),
        },
    );
    a.materials.insert(
        "damage_flash".into(),
        ResolvedMaterial {
            source_manifest: "a.json".into(),
            shader: "flash".into(),
            uniform_defaults: MaterialUniformDefaults::default(),
        },
    );
    let mut b = ResolvedManifest::default();
    b.materials.insert(
        "damage_flash".into(),
        ResolvedMaterial {
            source_manifest: "b.json".into(),
            shader: "flash".into(),
            uniform_defaults: MaterialUniformDefaults::default(),
        },
    );
    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "damage_flash"));
}

#[test]
fn particle_meshes_section_parses_inline_mesh() {
    let tmp = tempdir();
    let path = write_manifest(
        &tmp,
        r#"{"particle_meshes": {"tri": {"vertices": [[0.0, -7.0], [6.0, 7.0], [-6.0, 7.0]], "indices": [0, 1, 2]}}}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    let resolved = m.particle_meshes.get("tri").expect("mesh present");
    assert_eq!(
        resolved.mesh.vertices,
        vec![[0.0, -7.0], [6.0, 7.0], [-6.0, 7.0]]
    );
    assert_eq!(resolved.mesh.indices, vec![0, 1, 2]);
    assert_eq!(resolved.source_manifest, path.canonicalize().unwrap());
}

#[test]
fn invalid_particle_mesh_is_rejected() {
    let tmp = tempdir();
    let path = write_manifest(
        &tmp,
        r#"{"particle_meshes": {"tri": {"vertices": [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], "indices": [0, 1, 5]}}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::InvalidParticleMesh { id, reason } if id == "tri" && reason.contains("out of range")),
        "got: {err}"
    );
}

#[test]
fn duplicate_particle_mesh_id_across_manifests_is_fatal() {
    let content = r#"{"particle_meshes": {"tri": {"vertices": [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], "indices": [0, 1, 2]}}}"#;
    let (dir_a, dir_b) = (tempdir(), tempdir());
    let a = write_manifest(&dir_a, content);
    let b = write_manifest(&dir_b, content);
    let err = ResolvedManifest::load_and_merge_many(&[a, b]).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "tri"));
}

/// A manifest in a fresh directory declaring `faces` as fonts, with `rest`
/// appended to its top-level object, with the guard that keeps the
/// directory.
fn font_manifest(faces: &[&str], rest: &str) -> (TempDir, PathBuf) {
    let tmp = tempdir();
    let fonts: Vec<String> = faces
        .iter()
        .map(|face| {
            write_file(&tmp, &format!("{face}.ttf"));
            format!(r#""{face}": {{"path": "{face}.ttf"}}"#)
        })
        .collect();
    let separator = if rest.is_empty() { "" } else { ", " };
    let path = write_manifest(
        &tmp,
        &format!(r#"{{"fonts": {{{}}}{separator}{rest}}}"#, fonts.join(", ")),
    );
    (tmp, path)
}

#[test]
fn font_families_and_chain_load() {
    let (_dir, path) = font_manifest(
        &["sans", "sans_bold", "mono"],
        r#""font_families": {"sans": {"faces": ["sans", "sans_bold"]}, "mono": {"faces": ["mono"]}},
           "font_fallback": ["sans", "mono"]"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert_eq!(
        m.font_families["sans"],
        ResolvedFontFamily::new(vec!["sans".into(), "sans_bold".into()])
    );
    assert_eq!(m.font_fallback, ["sans", "mono"]);
}

#[test]
fn font_family_with_missing_face_is_error() {
    let (_dir, path) = font_manifest(
        &["sans"],
        r#""font_families": {"sans": {"faces": ["sans", "sans_bold"]}, "a_first": {"faces": ["zz"]}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::FontFamilyFaceMissing { family, face } if family == "a_first" && face == "zz"),
        "got: {err}"
    );
}

#[test]
fn unknown_fallback_family_is_error() {
    let (_dir, path) = font_manifest(
        &["sans"],
        r#""font_families": {"sans": {"faces": ["sans"]}}, "font_fallback": ["sans", "serif", "mono"]"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::UnknownFallbackFamily { family } if family == "mono"),
        "got: {err}"
    );
}

#[test]
fn duplicate_font_family_across_roots_is_fatal() {
    let (_a, a) = font_manifest(&["a"], r#""font_families": {"sans": {"faces": ["a"]}}"#);
    let (_b, b) = font_manifest(&["b"], r#""font_families": {"sans": {"faces": ["b"]}}"#);
    let err = ResolvedManifest::load_and_merge_many(&[a, b]).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "sans"));
}

#[test]
fn font_family_faces_may_come_from_another_root() {
    // The family's root loads first; its faces arrive with the second root.
    let families_dir = tempdir();
    let families = write_manifest(
        &families_dir,
        r#"{"font_families": {"sans": {"faces": ["sans", "sans_bold"]}}, "font_fallback": ["sans"]}"#,
    );
    let (_faces, faces) = font_manifest(&["sans", "sans_bold"], "");
    let merged = ResolvedManifest::load_and_merge_many(&[families.clone(), faces]).unwrap();
    assert_eq!(merged.font_families["sans"].faces, ["sans", "sans_bold"]);
    // Alone, the family's root names faces nobody declares.
    let err = ResolvedManifest::load_and_merge_many(&[families]).unwrap_err();
    assert!(matches!(err, ManifestError::FontFamilyFaceMissing { .. }));
}

#[test]
fn fallback_chains_concatenate_in_root_order() {
    let (_a, a) = font_manifest(
        &["a"],
        r#""font_families": {"a": {"faces": ["a"]}}, "font_fallback": ["a"]"#,
    );
    let (_b, b) = font_manifest(
        &["b"],
        r#""font_families": {"b": {"faces": ["b"]}}, "font_fallback": ["b", "a"]"#,
    );
    let merged = ResolvedManifest::load_and_merge_many(&[a.clone(), b.clone()]).unwrap();
    assert_eq!(merged.font_fallback, ["a", "b"]);
    let merged = ResolvedManifest::load_and_merge_many(&[b, a]).unwrap();
    assert_eq!(merged.font_fallback, ["b", "a"]);
}

#[test]
fn merge_checks_font_family_faces() {
    let mut graph = ResolvedManifest::default();
    let mut other = ResolvedManifest::default();
    other
        .font_families
        .insert("sans".into(), ResolvedFontFamily::new(vec!["sans".into()]));
    let err = graph.merge(other).unwrap_err();
    assert!(
        matches!(err, ManifestError::FontFamilyFaceMissing { family, face } if family == "sans" && face == "sans")
    );
}

#[test]
fn default_filter_is_nearest() {
    let tmp = tempdir();
    write_file(&tmp, "hero.png");
    let path = write_manifest(&tmp, r#"{"sprites": {"hero": {"path": "hero.png"}}}"#);
    let m = ResolvedManifest::load(&path).unwrap();
    assert_eq!(m.sprites["hero"].filter, FilterMode::Nearest);
}

use std::sync::atomic::{AtomicU32, Ordering};
static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A fresh folder under the system temp folder, removed when dropped.
struct TempDir(PathBuf);

impl std::ops::Deref for TempDir {
    type Target = PathBuf;

    fn deref(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn tempdir() -> TempDir {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("tungsten_test_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    TempDir(dir)
}

#[test]
fn load_manifest_with_ui_themes_and_nine_slice() {
    let tmp = tempdir();
    write_file(&tmp, "frame.png");
    write_file(&tmp, "icon.png");
    write_file(&tmp, "ui/themes/dark.json");
    let path = write_manifest(
        &tmp,
        r#"{"sprites": {"frame": {"path": "frame.png", "nine_slice": [4, 6, 4, 6]},
                        "icon": {"path": "icon.png"}},
            "ui_themes": {"dark": {"path": "ui/themes/dark.json"}}}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert_eq!(m.sprites["frame"].nine_slice, Some([4, 6, 4, 6]));
    assert_eq!(m.sprites["icon"].nine_slice, None);
    assert_eq!(m.ui_themes.len(), 1);
    assert!(m.ui_themes["dark"].path.ends_with("dark.json"));
    assert!(m.ui_themes["dark"].path.is_absolute());
}

#[test]
fn load_manifest_missing_ui_theme_file() {
    let tmp = tempdir();
    let path = write_manifest(
        &tmp,
        r#"{"ui_themes": {"dark": {"path": "ui/themes/dark.json"}}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::MissingUiThemeFile { id, path } if id == "dark" && path.ends_with("dark.json")),
        "{err:?}"
    );
    assert!(
        err.to_string()
            .starts_with("ui theme 'dark' references missing file")
    );
}

#[test]
fn a_ui_screens_entry_resolves_and_a_duplicate_fails() {
    let tmp = tempdir();
    write_file(&tmp, "ui/screens/pause.json");
    let path = write_manifest(
        &tmp,
        r#"{"ui_screens": {"pause": {"path": "ui/screens/pause.json"}}}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert_eq!(m.ui_screens.len(), 1);
    assert!(
        m.ui_screens["pause"]
            .path
            .ends_with("ui/screens/pause.json")
    );
    assert!(m.ui_screens["pause"].path.is_absolute());

    // Twice in one manifest is a parse error; across manifests, a merge's.
    let twice = write_manifest(
        &tmp,
        r#"{"ui_screens": {"pause": {"path": "ui/screens/pause.json"},
                           "pause": {"path": "ui/screens/pause.json"}}}"#,
    );
    assert!(ResolvedManifest::load(&twice).is_err());
    let screen = ResolvedUiScreen {
        path: "pause.json".into(),
    };
    let mut a = ResolvedManifest::default();
    a.ui_screens.insert("pause".into(), screen.clone());
    let mut b = ResolvedManifest::default();
    b.ui_screens.insert("pause".into(), screen.clone());
    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "pause"));
    let mut c = ResolvedManifest::default();
    c.ui_screens.insert("settings".into(), screen);
    a.merge(c).unwrap();
    assert_eq!(a.ui_screens.len(), 2);
}

#[test]
fn a_missing_ui_screen_file_names_its_id() {
    let tmp = tempdir();
    let path = write_manifest(
        &tmp,
        r#"{"ui_screens": {"pause": {"path": "ui/screens/pause.json"}}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::MissingUiScreenFile { id, path } if id == "pause" && path.ends_with("pause.json")),
        "{err:?}"
    );
    assert!(
        err.to_string()
            .starts_with("ui screen 'pause' references missing file")
    );
}

#[test]
fn merge_duplicate_ui_theme_is_error() {
    let theme = ResolvedUiTheme {
        path: "dark.json".into(),
    };
    let mut a = ResolvedManifest::default();
    a.ui_themes.insert("dark".into(), theme.clone());
    let mut b = ResolvedManifest::default();
    b.ui_themes.insert("dark".into(), theme.clone());
    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "dark"));

    let mut c = ResolvedManifest::default();
    c.ui_themes.insert("light".into(), theme);
    a.merge(c).unwrap();
    assert_eq!(a.ui_themes.len(), 2);
}

#[test]
fn load_manifest_with_prefabs() {
    let tmp = tempdir();
    write_file(&tmp, "prefabs/slime.json");
    let path = write_manifest(
        &tmp,
        r#"{"prefabs": {"slime": {"path": "prefabs/slime.json"}}}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert_eq!(m.prefabs.len(), 1);
    assert!(m.prefabs["slime"].path.ends_with("prefabs/slime.json"));
    assert!(m.prefabs["slime"].path.is_absolute(), "canonicalized");
}

#[test]
fn load_manifest_missing_prefab_file() {
    let tmp = tempdir();
    let path = write_manifest(
        &tmp,
        r#"{"prefabs": {"slime": {"path": "prefabs/slime.json"}}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::MissingPrefabFile { id, path } if id == "slime" && path.ends_with("slime.json")),
        "{err:?}"
    );
    assert!(
        err.to_string()
            .starts_with("prefab 'slime' references missing file: ")
    );
}

#[test]
fn a_repeated_prefab_id_fails_in_one_section_and_across_manifests() {
    let tmp = tempdir();
    write_file(&tmp, "a.json");
    let path = write_manifest(
        &tmp,
        r#"{"prefabs": {"slime": {"path": "a.json"}, "slime": {"path": "a.json"}}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(matches!(err, ManifestError::Parse { .. }), "{err}");
    assert!(err.to_string().contains("duplicate ID `slime`"), "{err}");

    let prefab = ResolvedPrefab::new(PathBuf::from("a.json"));
    let mut a = ResolvedManifest::default();
    a.prefabs.insert("slime".into(), prefab.clone());
    let mut b = ResolvedManifest::default();
    b.prefabs.insert("slime".into(), prefab.clone());
    let err = a.merge(b).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "slime"));
    // `bat` has a file of its own: one file backs one prefab (M61).
    let mut c = ResolvedManifest::default();
    c.prefabs
        .insert("bat".into(), ResolvedPrefab::new(PathBuf::from("b.json")));
    a.merge(c).unwrap();
    assert_eq!(a.prefabs.len(), 2);
}

#[test]
fn load_manifest_with_data_entries() {
    let tmp = tempdir();
    write_file(&tmp, "data/effects/burning.json");
    write_file(&tmp, "data/items/potion.json");
    let path = write_manifest(
        &tmp,
        r#"{"data": {
            "effects": {"burning": {"path": "data/effects/burning.json"}},
            "items": {"potion": {"path": "data/items/potion.json"}},
            "tags": {}
        }}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert_eq!(
        m.data.keys().collect::<Vec<_>>(),
        ["effects", "items", "tags"]
    );
    let burning = &m.data["effects"]["burning"].path;
    assert!(burning.ends_with("data/effects/burning.json"));
    assert!(burning.is_absolute(), "canonicalized");
    assert!(m.data["items"]["potion"].path.ends_with("potion.json"));
    assert!(m.data["tags"].is_empty());
}

#[test]
fn no_data_key_gives_an_empty_section() {
    let tmp = tempdir();
    let path = write_manifest(&tmp, r#"{"sprites": {}}"#);
    let m = ResolvedManifest::load(&path).unwrap();
    assert!(m.data.is_empty());
}

#[test]
fn a_repeated_data_kind_or_id_in_one_manifest_is_a_parse_error() {
    let tmp = tempdir();
    write_file(&tmp, "a.json");
    for (content, needle) in [
        (
            r#"{"data": {"effects": {"a": {"path": "a.json"}}, "effects": {}}}"#,
            "duplicate data kind `effects` in one manifest",
        ),
        (
            r#"{"data": {"effects": {"a": {"path": "a.json"}, "a": {"path": "a.json"}}}}"#,
            "duplicate ID `a` in one section",
        ),
    ] {
        let path = write_manifest(&tmp, content);
        let err = ResolvedManifest::load(&path).unwrap_err();
        assert!(matches!(err, ManifestError::Parse { .. }), "{err}");
        assert!(err.to_string().contains(needle), "{err}");
    }
}

#[test]
fn load_manifest_missing_data_file() {
    let tmp = tempdir();
    let path = write_manifest(
        &tmp,
        r#"{"data": {"effects": {"burning": {"path": "data/burning.json"}}}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::MissingDataFile { kind, id, path }
            if kind == "effects" && id == "burning" && path.ends_with("burning.json")),
        "{err:?}"
    );
    assert!(
        err.to_string()
            .starts_with("data `effects` entry 'burning' references missing file: ")
    );
}

#[test]
fn a_data_id_is_unique_within_its_kind_across_roots() {
    let entry = |path: &str| ResolvedDataEntry::new(PathBuf::from(path));
    let mut a = ResolvedManifest::default();
    a.data
        .entry("effects".into())
        .or_default()
        .insert("burning".into(), entry("a.json"));
    let mut b = ResolvedManifest::default();
    b.data
        .entry("effects".into())
        .or_default()
        .insert("burning".into(), entry("b.json"));
    let err = a.clone().merge(b).unwrap_err();
    assert!(
        matches!(&err, ManifestError::DuplicateId { id } if id == "data.effects.burning"),
        "{err}"
    );

    // Two kinds, or a prefab and a kind, may share an ID.
    let mut c = ResolvedManifest::default();
    c.data
        .entry("items".into())
        .or_default()
        .insert("burning".into(), entry("c.json"));
    c.prefabs.insert(
        "burning".into(),
        ResolvedPrefab::new(PathBuf::from("d.json")),
    );
    a.merge(c).unwrap();
    assert_eq!(a.data["effects"].len() + a.data["items"].len(), 2);
}

#[test]
fn one_file_backs_one_prefab_or_data_entry() {
    let tmp = tempdir();
    write_file(&tmp, "shared.json");
    write_file(&tmp, "other.json");
    let path = write_manifest(
        &tmp,
        r#"{"prefabs": {"slime": {"path": "shared.json"}, "bat": {"path": "other.json"}},
            "data": {"effects": {"ooze": {"path": "shared.json"}, "acid": {"path": "shared.json"}}}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::SharedFile { path, first, second }
            if path.ends_with("shared.json") && first == "data.effects.acid" && second == "data.effects.ooze"),
        "the smallest pair: {err:?}"
    );
    assert!(err.to_string().ends_with(
        "backs both data.effects.acid and data.effects.ooze; a file backs one prefab or data entry"
    ));

    // Across two roots in one folder, a prefab in one and a data entry in
    // the other.
    let one = tempdir();
    write_file(&one, "shared.json");
    write_manifest(&one, r#"{"prefabs": {"slime": {"path": "shared.json"}}}"#);
    let two = one.join("other.json");
    std::fs::write(
        &two,
        r#"{"data": {"effects": {"ooze": {"path": "shared.json"}}}}"#,
    )
    .unwrap();
    let roots = [one.join("manifest.json"), two];
    let err = ResolvedManifest::load_and_merge_many(&roots).unwrap_err();
    assert!(
        matches!(&err, ManifestError::SharedFile { first, second, .. }
            if first == "data.effects.ooze" && second == "prefabs.slime"),
        "{err:?}"
    );
    let mut a = ResolvedManifest::load(&roots[0]).unwrap();
    let b = ResolvedManifest::load(&roots[1]).unwrap();
    assert!(matches!(a.merge(b), Err(ManifestError::SharedFile { .. })));
}

/// The issues' errors, as their messages.
fn messages(issues: &[ManifestIssue]) -> Vec<String> {
    issues.iter().map(|issue| issue.error.to_string()).collect()
}

#[test]
fn load_for_check_reports_every_missing_file_and_bad_mesh_and_keeps_the_rest() {
    let tmp = tempdir();
    write_file(&tmp, "hero.png");
    write_file(&tmp, "slime.json");
    write_file(&tmp, "burning.json");
    let root = write_manifest(
        &tmp,
        r#"{
            "sprites": { "hero": { "path": "hero.png" }, "gem": { "path": "gem.png" } },
            "prefabs": { "slime": { "path": "slime.json" }, "bat": { "path": "bat.json" } },
            "data": { "effects": { "burning": { "path": "burning.json" }, "frozen": { "path": "frozen.json" } } },
            "particle_meshes": {
                "tri": { "vertices": [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], "indices": [0, 1, 2] },
                "bad": { "vertices": [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]], "indices": [0, 1, 5] }
            }
        }"#,
    );
    let (graph, issues) = ResolvedManifest::load_for_check(&[&root], &tmp);
    assert_eq!(issues.len(), 4, "{:?}", messages(&issues));
    assert!(issues.iter().all(|issue| issue.manifest == root));
    assert!(
        issues
            .iter()
            .any(|i| matches!(&i.error, ManifestError::MissingFile { id, .. } if id == "gem"))
    );
    assert!(
        issues.iter().any(
            |i| matches!(&i.error, ManifestError::MissingPrefabFile { id, .. } if id == "bat")
        )
    );
    assert!(
        issues.iter().any(
            |i| matches!(&i.error, ManifestError::MissingDataFile { id, .. } if id == "frozen")
        )
    );
    assert!(
        issues.iter().any(
            |i| matches!(&i.error, ManifestError::InvalidParticleMesh { id, .. } if id == "bad")
        )
    );
    // Sorted by message within the root.
    let mut sorted = messages(&issues);
    sorted.sort();
    assert_eq!(messages(&issues), sorted);
    assert!(graph.sprites.contains_key("hero") && !graph.sprites.contains_key("gem"));
    assert!(graph.prefabs.contains_key("slime") && !graph.prefabs.contains_key("bat"));
    assert!(graph.data["effects"].contains_key("burning"));
    assert!(!graph.data["effects"].contains_key("frozen"));
    assert!(graph.particle_meshes.contains_key("tri"));
    assert!(!graph.particle_meshes.contains_key("bad"));
    // The first-error load still stops at one of them.
    assert!(ResolvedManifest::load(&root).is_err());
}

#[test]
fn load_for_check_keeps_the_first_declaration_of_a_repeated_id() {
    let tmp = tempdir();
    let one = tmp.join("one");
    let two = tmp.join("two");
    write_file(&one, "hero.png");
    write_file(&two, "hero.png");
    let first = write_manifest(&one, r#"{"sprites": {"hero": {"path": "hero.png"}}}"#);
    let second = write_manifest(
        &two,
        r#"{"sprites": {"hero": {"path": "hero.png"}}, "data": {}}"#,
    );
    let (graph, issues) = ResolvedManifest::load_for_check(&[&first, &second], &tmp);
    assert_eq!(issues.len(), 1, "{:?}", messages(&issues));
    assert_eq!(issues[0].manifest, second);
    assert!(matches!(&issues[0].error, ManifestError::DuplicateId { id } if id == "hero"));
    assert!(
        graph.sprites["hero"]
            .path
            .starts_with(one.canonicalize().unwrap())
    );
}

#[test]
fn load_for_check_names_the_root_that_declares_each_missing_reference() {
    let tmp = tempdir();
    let one = tmp.join("one");
    let two = tmp.join("two");
    std::fs::create_dir_all(&one).unwrap();
    std::fs::create_dir_all(&two).unwrap();
    let first = write_manifest(&one, r#"{"font_families": {"body": {"faces": ["inter"]}}}"#);
    let second = write_manifest(
        &two,
        r#"{"materials": {"glow": {"shader": "glow"}}, "font_fallback": ["symbols"]}"#,
    );
    let (_, issues) = ResolvedManifest::load_for_check(&[&first, &second], &tmp);
    assert_eq!(issues.len(), 3, "{:?}", messages(&issues));
    assert!(
        matches!(&issues[0].error, ManifestError::MaterialShaderMissing { id, .. } if id == "glow")
    );
    assert_eq!(issues[0].manifest, second);
    assert!(
        matches!(&issues[1].error, ManifestError::FontFamilyFaceMissing { family, .. } if family == "body")
    );
    assert_eq!(issues[1].manifest, first);
    assert!(
        matches!(&issues[2].error, ManifestError::UnknownFallbackFamily { family } if family == "symbols")
    );
    assert_eq!(issues[2].manifest, second);
}

#[test]
fn load_for_check_reports_each_shared_file_once_naming_the_second_entry() {
    let tmp = tempdir();
    write_file(&tmp, "shared.json");
    write_file(&tmp, "other.json");
    let root = write_manifest(
        &tmp,
        r#"{"prefabs": {"slime": {"path": "shared.json"}, "bat": {"path": "other.json"}},
            "data": {"effects": {"ooze": {"path": "shared.json"}, "acid": {"path": "other.json"}}}}"#,
    );
    let (_, issues) = ResolvedManifest::load_for_check(&[&root], &tmp);
    assert_eq!(issues.len(), 2, "{:?}", messages(&issues));
    assert!(
        matches!(&issues[0].error, ManifestError::SharedFile { first, second, .. }
        if first == "data.effects.acid" && second == "prefabs.bat")
    );
    assert!(
        matches!(&issues[1].error, ManifestError::SharedFile { first, second, .. }
        if first == "data.effects.ooze" && second == "prefabs.slime")
    );
}

#[test]
fn load_for_check_takes_a_root_that_does_not_read_or_parse_as_one_issue() {
    let tmp = tempdir();
    write_file(&tmp, "hero.png");
    let good = tmp.join("good");
    write_file(&good, "hero.png");
    let good = write_manifest(&good, r#"{"sprites": {"hero": {"path": "hero.png"}}}"#);
    let bad = tmp.join("bad.json");
    std::fs::write(&bad, r#"{"sprites": {"gem": "#).unwrap();
    let missing = tmp.join("missing.json");
    let (graph, issues) = ResolvedManifest::load_for_check(&[&bad, &good, &missing], &tmp);
    assert_eq!(issues.len(), 2, "{:?}", messages(&issues));
    assert_eq!(issues[0].manifest, bad);
    assert!(matches!(issues[0].error, ManifestError::Parse { .. }));
    assert_eq!(issues[1].manifest, missing);
    assert!(matches!(issues[1].error, ManifestError::Io { .. }));
    assert_eq!(graph.sprites.len(), 1);
}

#[test]
fn load_for_check_bounds_every_root_and_entry_by_the_folder() {
    let tmp = tempdir();
    let game = tmp.join("game");
    let outside = write_file(&tmp, "outside.png");
    write_file(&game, "hero.png");
    let root = write_manifest(
        &game,
        &format!(
            r#"{{"sprites": {{
                "hero": {{"path": "hero.png"}},
                "up": {{"path": "../outside.png"}},
                "absolute": {{"path": {}}}
            }}}}"#,
            serde_json::to_string(&outside.display().to_string()).unwrap()
        ),
    );
    let stray = write_manifest(&tmp, r#"{"sprites": {}}"#);
    let (graph, issues) = ResolvedManifest::load_for_check(&[&stray, &root], &game);
    assert_eq!(issues.len(), 3, "{:?}", messages(&issues));
    assert_eq!(issues[0].manifest, stray);
    assert!(
        matches!(&issues[0].error, ManifestError::OutsideFolder { id, .. } if id == "manifest")
    );
    let ids: Vec<&str> = issues[1..]
        .iter()
        .map(|issue| match &issue.error {
            ManifestError::PathEscapes { id, .. } => id.as_str(),
            other => panic!("{other}"),
        })
        .collect();
    assert_eq!(ids, ["sprites.absolute", "sprites.up"]);
    assert!(
        issues[2]
            .error
            .to_string()
            .ends_with("names '../outside.png', which is absolute or leaves its manifest's folder")
    );
    assert_eq!(graph.sprites.keys().collect::<Vec<_>>(), ["hero"]);
    // Unbounded, a runtime load refuses them too.
    assert!(matches!(
        ResolvedManifest::load(&root),
        Err(ManifestError::PathEscapes { .. })
    ));
}

#[test]
fn a_path_may_climb_only_within_its_manifests_folder() {
    for (rel, inside) in [
        ("hero.png", true),
        ("./sprites/hero.png", true),
        ("sprites/../hero.png", true),
        ("../hero.png", false),
        ("sprites/../../hero.png", false),
        ("/tmp/hero.png", false),
    ] {
        assert_eq!(stays_inside(Path::new(rel)), inside, "{rel}");
    }
}

#[test]
fn a_folder_read_once_resolves_as_each_file_alone() {
    let tmp = tempdir();
    let game = tmp.join("game");
    write_file(&tmp, "outside.png");
    write_file(&game, "hero.png");
    write_file(&game, "sprites/walk.png");
    std::fs::create_dir_all(game.join("sprites/folder.png")).unwrap();
    // A link to a file beside it, one that leaves the game's folder, one to
    // nothing, and two folders that are links, one of them out of it.
    #[cfg(unix)]
    for (to, link) in [
        ("walk.png", "sprites/link.png"),
        ("../../outside.png", "sprites/out.png"),
        ("gone.png", "sprites/broken.png"),
        ("sprites", "linked"),
        ("..", "outer"),
    ] {
        std::os::unix::fs::symlink(to, game.join(link)).unwrap();
    }

    // What `rel` resolves to, and the issues a checking sink keeps. With
    // `alone` the sink holds its folder as unreadable, so the path goes the
    // way every path went before a folder was read for them all.
    let resolved = |rel: &str, checks: bool, alone: bool| {
        let mut issues = Vec::new();
        let mut sink = Sink::first();
        if checks {
            sink.every = Some(Every {
                issues: &mut issues,
                folder: game.canonicalize().unwrap(),
                root: PathBuf::new(),
                declared: HashMap::new(),
            });
        }
        if alone {
            let folder = rel.rsplit_once('/').map_or("", |(folder, _)| folder);
            sink.folders.insert(game.join(folder), None);
        }
        let missing = |path| ManifestError::MissingFile {
            id: "hero".into(),
            path,
        };
        let path = resolve_file(&game, rel, &mut sink, || "sprites.hero".into(), missing);
        let path = path.map_err(|error| error.to_string());
        drop(sink);
        (path, messages(&issues))
    };

    let plain = [
        "hero.png",
        "./hero.png",
        "sprites/walk.png",
        "sprites//walk.png",
        "sprites/../hero.png",
    ];
    let others = [
        "sprites/WALK.png",
        "sprites/link.png",
        "sprites/out.png",
        "sprites/broken.png",
        "sprites/gone.png",
        "gone/walk.png",
        "sprites/folder.png",
        "sprites/walk.png/",
        "sprites/.",
        "sprites/..",
        "",
    ];
    let either = [
        "linked/walk.png",
        "outer/outside.png",
        "../outside.png",
        "sprites/../../outside.png",
    ];
    for rel in plain.into_iter().chain(others).chain(either) {
        for checks in [false, true] {
            let (found, alone) = (resolved(rel, checks, false), resolved(rel, checks, true));
            assert_eq!(found, alone, "'{rel}', checks: {checks}");
        }
    }
    // The folder answers for a plain file under its own name and for no
    // other path, and is read once however many it answers for.
    let mut sink = Sink::first();
    for rel in plain {
        let path = sink.plain_file(&game, rel).expect(rel);
        assert_eq!(path, game.join(rel).canonicalize().unwrap(), "{rel}");
    }
    for rel in others {
        assert_eq!(sink.plain_file(&game, rel), None, "'{rel}'");
    }
    std::fs::rename(game.join("hero.png"), game.join("villain.png")).unwrap();
    assert!(sink.plain_file(&game, "hero.png").is_some());
    assert_eq!(sink.plain_file(&game, "villain.png"), None);
}

/// A file at `name` holding only a PNG's signature and header, `width` ×
/// `height`: all a sheet's frames read.
fn write_png_header(dir: &Path, name: &str, width: u32, height: u32) -> PathBuf {
    let path = dir.join(name);
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    bytes.extend_from_slice(&width.to_be_bytes());
    bytes.extend_from_slice(&height.to_be_bytes());
    bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn a_sheet_lists_a_frame_per_cell_named_by_its_index() {
    let tmp = tempdir();
    // Three cells across, two down; a strip past the last row is no cell.
    write_png_header(&tmp, "walk.png", 48, 40);
    write_png_header(&tmp, "walk_n.png", 48, 40);
    let path = write_manifest(
        &tmp,
        r#"{"sheets": {
            "walk": {"path": "walk.png", "frame": [16, 16], "filter": "linear", "normal_map": "walk_n.png", "anchor": [8, 15]},
            "jump": {"path": "walk.png", "frame": [16, 16], "count": 4}
        }}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    let walk: Vec<_> = (0..6).map(|n| &m.sprites[&format!("walk_{n}")]).collect();
    assert!(!m.sprites.contains_key("walk_6"));
    let rects: Vec<_> = walk.iter().map(|frame| frame.rect.unwrap()).collect();
    assert_eq!(
        rects,
        [
            [0, 0, 16, 16],
            [16, 0, 16, 16],
            [32, 0, 16, 16],
            [0, 16, 16, 16],
            [16, 16, 16, 16],
            [32, 16, 16, 16],
        ]
    );
    for frame in &walk {
        assert_eq!(frame.filter, FilterMode::Linear);
        assert_eq!(frame.anchor, Some([8.0, 15.0]));
        assert!(frame.normal_path.as_ref().unwrap().ends_with("walk_n.png"));
        assert!(frame.path.ends_with("walk.png"));
    }
    // `count` takes the first cells only.
    assert!(m.sprites.contains_key("jump_3") && !m.sprites.contains_key("jump_4"));
    assert_eq!(m.sprites["jump_3"].rect, Some([0, 16, 16, 16]));
    assert_eq!(m.sprites["jump_0"].anchor, None);
}

#[test]
fn a_sheet_count_past_its_cells_fails() {
    let tmp = tempdir();
    write_png_header(&tmp, "walk.png", 32, 16);
    let path = write_manifest(
        &tmp,
        r#"{"sheets": {"walk": {"path": "walk.png", "frame": [16, 16], "count": 3}}}"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::InvalidSheet { id, reason } if id == "walk" && reason.contains("`count` 3 is past its 2 cells")),
        "{err}"
    );
}

#[test]
fn a_sheet_of_too_many_cells_fails() {
    let tmp = tempdir();
    // 65536 x 65536 cells of 1x1: one more than a u32 counts.
    write_png_header(&tmp, "huge.png", 65536, 65536);
    for sheet in [
        r#"{"path": "huge.png", "frame": [1, 1]}"#,
        r#"{"path": "huge.png", "frame": [1, 1], "count": 4}"#,
    ] {
        let path = write_manifest(&tmp, &format!(r#"{{"sheets": {{"huge": {sheet}}}}}"#));
        let err = ResolvedManifest::load(&path).expect_err(sheet);
        assert!(
            matches!(&err, ManifestError::InvalidSheet { id, reason } if id == "huge" && reason.contains("into more than 4294967295 cells")),
            "{sheet}: {err}"
        );
    }
}

#[test]
fn a_frame_larger_than_its_image_fails() {
    let tmp = tempdir();
    write_png_header(&tmp, "walk.png", 16, 16);
    write_file(&tmp, "not_a_png.png");
    for (sheet, why) in [
        (
            r#"{"path": "walk.png", "frame": [20, 16]}"#,
            "larger than its image (16x16)",
        ),
        (
            r#"{"path": "walk.png", "frame": [0, 16]}"#,
            "at least 1 x 1",
        ),
        (
            r#"{"path": "not_a_png.png", "frame": [16, 16]}"#,
            "cannot read",
        ),
    ] {
        let path = write_manifest(&tmp, &format!(r#"{{"sheets": {{"walk": {sheet}}}}}"#));
        let err = ResolvedManifest::load(&path).unwrap_err();
        assert!(
            matches!(&err, ManifestError::InvalidSheet { reason, .. } if reason.contains(why)),
            "{sheet}: {err}"
        );
    }
}

#[test]
fn a_sheet_frame_another_entry_names_fails_the_merge() {
    let tmp = tempdir();
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    write_png_header(&a, "walk.png", 64, 16);
    write_file(&b, "walk_2.png");
    let root_a = write_manifest(
        &a,
        r#"{"sheets": {"walk": {"path": "walk.png", "frame": [16, 16]}}}"#,
    );
    let root_b = write_manifest(&b, r#"{"sprites": {"walk_2": {"path": "walk_2.png"}}}"#);
    let err = ResolvedManifest::load_and_merge_many(&[&root_a, &root_b]).unwrap_err();
    assert!(
        matches!(&err, ManifestError::DuplicateId { id } if id == "walk_2"),
        "{err}"
    );
    // In one manifest too.
    write_file(&a, "walk_1.png");
    let one = write_manifest(
        &a,
        r#"{"sprites": {"walk_1": {"path": "walk_1.png"}}, "sheets": {"walk": {"path": "walk.png", "frame": [16, 16]}}}"#,
    );
    let err = ResolvedManifest::load(&one).unwrap_err();
    assert!(
        matches!(&err, ManifestError::DuplicateId { id } if id == "walk_1"),
        "{err}"
    );
}

#[test]
fn a_boot_group_names_existing_ids() {
    let tmp = tempdir();
    write_file(&tmp, "logo.png");
    write_file(&tmp, "sans.ttf");
    let path = write_manifest(
        &tmp,
        r#"{"sprites": {"logo": {"path": "logo.png"}}, "fonts": {"sans": {"path": "sans.ttf"}},
            "boot": {"logo": "logo", "font": "sans"}}"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    assert_eq!(m.boot.logo.as_deref(), Some("logo"));
    assert_eq!(
        (m.boot.bar.as_deref(), m.boot.font.as_deref()),
        (None, Some("sans"))
    );
    for (boot, field, id) in [
        (r#"{"logo": "gone"}"#, "logo", "gone"),
        (r#"{"bar": "logo2"}"#, "bar", "logo2"),
        (r#"{"font": "serif"}"#, "font", "serif"),
    ] {
        let path = write_manifest(
            &tmp,
            &format!(r#"{{"sprites": {{"logo": {{"path": "logo.png"}}}}, "boot": {boot}}}"#),
        );
        let err = ResolvedManifest::load(&path).unwrap_err();
        assert!(
            matches!(&err, ManifestError::UnknownBootAsset { field: f, id: i, .. } if *f == field && i == id),
            "{boot}: {err}"
        );
    }
    let path = write_manifest(&tmp, r#"{"boot": {"splash": "logo"}}"#);
    assert!(matches!(
        ResolvedManifest::load(&path).unwrap_err(),
        ManifestError::Parse { .. }
    ));
    // Unset, the group is empty.
    let path = write_manifest(&tmp, "{}");
    assert!(ResolvedManifest::load(&path).unwrap().boot.is_empty());
}

#[test]
fn a_boot_hold_parses() {
    let tmp = tempdir();
    for (boot, hold) in [
        (r#"{"hold": 1.5}"#, Some(1.5)),
        (r#"{"hold": 0}"#, Some(0.0)),
        ("{}", None),
    ] {
        let path = write_manifest(&tmp, &format!(r#"{{"boot": {boot}}}"#));
        let m = ResolvedManifest::load(&path).unwrap();
        assert_eq!(m.boot.hold, hold, "{boot}");
        // A hold alone sets the group, so a second root's would clash.
        assert_eq!(m.boot.is_empty(), hold.is_none(), "{boot}");
    }
}

#[test]
fn a_negative_or_infinite_boot_hold_fails() {
    let tmp = tempdir();
    // 1e39 is past f32's range, so it reads as infinite.
    for hold in ["-0.5", "1e39"] {
        let path = write_manifest(&tmp, &format!(r#"{{"boot": {{"hold": {hold}}}}}"#));
        let err = ResolvedManifest::load(&path).unwrap_err();
        assert!(
            matches!(err, ManifestError::InvalidBootHold { .. }),
            "{hold}: {err}"
        );
    }
    let path = write_manifest(&tmp, r#"{"boot": {"hold": "long"}}"#);
    assert!(matches!(
        ResolvedManifest::load(&path).unwrap_err(),
        ManifestError::Parse { .. }
    ));
}

#[test]
fn two_roots_setting_a_boot_group_fail_the_merge() {
    let tmp = tempdir();
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    write_file(&a, "logo.png");
    write_file(&b, "bar.png");
    let root_a = write_manifest(
        &a,
        r#"{"sprites": {"logo": {"path": "logo.png"}}, "boot": {"logo": "logo"}}"#,
    );
    // A later root may name the first's sprite (`D-089`).
    let plain_b = write_manifest(&b, r#"{"sprites": {"bar": {"path": "bar.png"}}}"#);
    let merged = ResolvedManifest::load_and_merge_many(&[&root_a, &plain_b]).unwrap();
    assert_eq!(merged.boot.logo.as_deref(), Some("logo"));
    let root_b = write_manifest(
        &b,
        r#"{"sprites": {"bar": {"path": "bar.png"}}, "boot": {"bar": "bar"}}"#,
    );
    let err = ResolvedManifest::load_and_merge_many(&[&root_a, &root_b]).unwrap_err();
    assert!(matches!(err, ManifestError::BootGroupTwice), "{err}");
}

#[test]
fn sprite_points_parse_and_resolve() {
    let tmp = tempdir();
    write_png_header(&tmp, "keg.png", 48, 16);
    write_png_header(&tmp, "lamp.png", 16, 16);
    let path = write_manifest(
        &tmp,
        r#"{
            "sprites": {"lamp": {"path": "lamp.png", "points": {"wick": [8, 2]}}},
            "sheets": {"keg": {"path": "keg.png", "frame": [16, 16], "points": {"base": [8, 16], "fuse": [[4, 0], [5, 1]]}}}
        }"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    let points = |id: &str| -> Vec<(String, [f32; 2])> {
        m.sprites[id]
            .points
            .iter()
            .map(|(name, at)| (name.clone(), *at))
            .collect()
    };
    assert_eq!(points("lamp"), [("wick".to_string(), [8.0, 2.0])]);
    // One point on every frame; a list one a frame, a frame past it
    // without.
    assert_eq!(
        points("keg_0"),
        [("base".into(), [8.0, 16.0]), ("fuse".into(), [4.0, 0.0])]
    );
    assert_eq!(
        points("keg_1"),
        [("base".into(), [8.0, 16.0]), ("fuse".into(), [5.0, 1.0])]
    );
    assert_eq!(points("keg_2"), [("base".to_string(), [8.0, 16.0])]);
    for bad in [
        r#"{"sprites": {"lamp": {"path": "lamp.png", "points": {"Wick": [8, 2]}}}}"#,
        r#"{"sheets": {"keg": {"path": "keg.png", "frame": [16, 16], "points": {"9fuse": [1, 1]}}}}"#,
        r#"{"sheets": {"keg": {"path": "keg.png", "frame": [16, 16], "pointz": {"fuse": [1, 1]}}}}"#,
    ] {
        let path = write_manifest(&tmp, bad);
        assert!(
            matches!(
                ResolvedManifest::load(&path),
                Err(ManifestError::Parse { .. })
            ),
            "{bad}"
        );
    }
}

#[test]
fn sprite_boxes_parse_and_resolve() {
    let tmp = tempdir();
    write_png_header(&tmp, "keg.png", 48, 16);
    write_png_header(&tmp, "lamp.png", 16, 16);
    let path = write_manifest(
        &tmp,
        r#"{
            "sprites": {"lamp": {"path": "lamp.png", "boxes": {"body": [4, 2, 8, 12.5]}}},
            "sheets": {"keg": {"path": "keg.png", "frame": [16, 16],
                "boxes": {"body": [2, 4, 12, 12], "hurt": [[0, 0, 4, 4], [1, -1, 5, 5]]}}}
        }"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    let boxes = |id: &str| -> Vec<(String, [f32; 4])> {
        m.sprites[id]
            .boxes
            .iter()
            .map(|(name, at)| (name.clone(), *at))
            .collect()
    };
    assert_eq!(boxes("lamp"), [("body".to_string(), [4.0, 2.0, 8.0, 12.5])]);
    // One box on every frame; a list one a frame, a frame past it without.
    assert_eq!(
        boxes("keg_0"),
        [
            ("body".into(), [2.0, 4.0, 12.0, 12.0]),
            ("hurt".into(), [0.0, 0.0, 4.0, 4.0])
        ]
    );
    assert_eq!(
        boxes("keg_1"),
        [
            ("body".into(), [2.0, 4.0, 12.0, 12.0]),
            ("hurt".into(), [1.0, -1.0, 5.0, 5.0])
        ]
    );
    assert_eq!(
        boxes("keg_2"),
        [("body".to_string(), [2.0, 4.0, 12.0, 12.0])]
    );
    // A manifest without boxes resolves none.
    let bare = write_manifest(&tmp, r#"{"sprites": {"lamp": {"path": "lamp.png"}}}"#);
    assert!(
        ResolvedManifest::load(&bare).unwrap().sprites["lamp"]
            .boxes
            .is_empty()
    );

    // Each refusal names the field's path; 1e39 is past f32, so infinite.
    for (bad, path) in [
        (
            r#"{"sprites": {"lamp": {"path": "lamp.png", "boxes": {"Body": [0, 0, 4, 4]}}}}"#,
            "boxes: `Body`",
        ),
        (
            r#"{"sheets": {"keg": {"path": "keg.png", "frame": [16, 16], "boxes": {"9hurt": [0, 0, 4, 4]}}}}"#,
            "boxes: `9hurt`",
        ),
        (
            r#"{"sprites": {"lamp": {"path": "lamp.png", "boxes": {"body": [0, 0, 0, 4]}}}}"#,
            "boxes.body:",
        ),
        (
            r#"{"sprites": {"lamp": {"path": "lamp.png", "boxes": {"body": [0, 0, 4, -1]}}}}"#,
            "boxes.body:",
        ),
        (
            r#"{"sprites": {"lamp": {"path": "lamp.png", "boxes": {"body": [1e39, 0, 4, 4]}}}}"#,
            "boxes.body:",
        ),
        (
            r#"{"sheets": {"keg": {"path": "keg.png", "frame": [16, 16], "boxes": {"hurt": [[0, 0, 4, 4], [0, 0, 4, 1e39]]}}}}"#,
            "boxes.hurt[1]:",
        ),
        (
            r#"{"sheets": {"keg": {"path": "keg.png", "frame": [16, 16], "boxes": {"hurt": [0, 0, 0, 4]}}}}"#,
            "boxes.hurt:",
        ),
        // A box of the wrong shape, and an empty list, name theirs too.
        (
            r#"{"sprites": {"lamp": {"path": "lamp.png", "boxes": {"body": [0, 0, 4]}}}}"#,
            "boxes.body:",
        ),
        (
            r#"{"sheets": {"keg": {"path": "keg.png", "frame": [16, 16], "boxes": {"hurt": [[0, 0, 4, 4], [1, 2]]}}}}"#,
            "boxes.hurt[1]:",
        ),
        (
            r#"{"sheets": {"keg": {"path": "keg.png", "frame": [16, 16], "boxes": {"hurt": []}}}}"#,
            "boxes.hurt:",
        ),
    ] {
        let manifest = write_manifest(&tmp, bad);
        let err = ResolvedManifest::load(&manifest).unwrap_err();
        assert!(matches!(err, ManifestError::Parse { .. }), "{bad}: {err}");
        assert!(err.to_string().contains(path), "{bad}: {err}");
    }
}

#[test]
fn rooms_and_tilesets_resolve_their_paths_and_merge() {
    let tmp = tempdir();
    let cave = write_file(&tmp, "rooms/cave.json");
    write_file(&tmp, "tilesets/cave.json");
    let path = write_manifest(
        &tmp,
        r#"{ "rooms": { "cave": { "path": "rooms/cave.json" } },
             "tilesets": { "cave": { "path": "tilesets/cave.json" } } }"#,
    );
    let mut manifest = ResolvedManifest::load(&path).unwrap();
    assert_eq!(
        manifest.rooms["cave"].path.canonicalize().unwrap(),
        cave.canonicalize().unwrap()
    );
    assert!(manifest.tilesets.contains_key("cave"));
    // A room and a tileset may share an ID; two rooms may not.
    let other = tempdir();
    write_file(&other, "rooms/hall.json");
    let second = write_manifest(
        &other,
        r#"{ "rooms": { "hall": { "path": "rooms/hall.json" } } }"#,
    );
    manifest
        .merge(ResolvedManifest::load(&second).unwrap())
        .unwrap();
    let mut ids: Vec<&String> = manifest.rooms.keys().collect();
    ids.sort();
    assert_eq!(ids, ["cave", "hall"]);
    let err = manifest
        .merge(ResolvedManifest::load(&second).unwrap())
        .unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { id } if id == "hall"));
    let missing = write_manifest(
        &other,
        r#"{ "tilesets": { "moss": { "path": "nope.json" } } }"#,
    );
    assert!(matches!(
        ResolvedManifest::load(&missing),
        Err(ManifestError::MissingTilesetFile { .. })
    ));
}

#[test]
fn an_id_in_both_rooms_and_tilemaps_fails_the_load() {
    let tmp = tempdir();
    write_file(&tmp, "rooms/cave.json");
    write_file(&tmp, "maps/cave.tmj");
    let path = write_manifest(
        &tmp,
        r#"{ "rooms": { "cave": { "path": "rooms/cave.json" } },
             "tilemaps": { "cave": { "path": "maps/cave.tmj" } } }"#,
    );
    let err = ResolvedManifest::load(&path).unwrap_err();
    assert!(
        matches!(&err, ManifestError::RoomIsTilemap { id } if id == "cave"),
        "{err}"
    );
    assert_eq!(
        err.to_string(),
        "'cave' is both a room and a tilemap; a room's ID is its map's"
    );
    // Across roots too.
    let rooms = tempdir();
    write_file(&rooms, "rooms/cave.json");
    let room_root = write_manifest(
        &rooms,
        r#"{ "rooms": { "cave": { "path": "rooms/cave.json" } } }"#,
    );
    let maps = tempdir();
    write_file(&maps, "maps/cave.tmj");
    let map_root = write_manifest(
        &maps,
        r#"{ "tilemaps": { "cave": { "path": "maps/cave.tmj" } } }"#,
    );
    assert!(matches!(
        ResolvedManifest::load_and_merge_many(&[room_root, map_root]),
        Err(ManifestError::RoomIsTilemap { .. })
    ));
}

// The reader's tests load the writer too.
#[allow(clippy::duplicate_mod)]
#[path = "aseprite_writer.rs"]
mod aseprite_writer;

use aseprite_writer::{Ase, Cel, Frame, Layer, Slice, SliceKey, Tag};

/// A `width × height` RGBA file of one layer and a frame a duration, each
/// frame one red pixel at its top-left.
fn ase_file(width: u16, height: u16, durations: &[u16]) -> Ase {
    let mut ase = Ase::new(width, height, 32);
    ase.layers.push(Layer::image("art"));
    for &duration in durations {
        let red = Cel::image(0, 0, 0, 1, 1, vec![255, 0, 0, 255]);
        ase.frames.push(Frame::new(duration, vec![red]));
    }
    ase
}

/// `ase` written to `dir/hero.aseprite` under the entry `hero`, beside the
/// manifest's `rest` (more sections, a comma first), loaded.
fn load_hero(dir: &Path, ase: &Ase, rest: &str) -> Result<ResolvedManifest, ManifestError> {
    std::fs::write(dir.join("hero.aseprite"), ase.to_bytes()).unwrap();
    let path = write_manifest(
        dir,
        &format!(r#"{{ "aseprite": {{ "hero": {{ "path": "hero.aseprite" }} }}{rest} }}"#),
    );
    ResolvedManifest::load(&path)
}

/// A clip's frames as its sprite IDs' frame numbers, and its durations.
fn clip_frames(clip: &ResolvedClip) -> (Vec<u32>, Vec<u32>) {
    clip.frames
        .iter()
        .map(|(sprite, duration)| {
            let n = sprite.rsplit('_').next().unwrap().parse::<u32>().unwrap();
            (n, *duration)
        })
        .unzip()
}

/// The reason an `InvalidAseprite` error gives.
fn invalid_reason(result: Result<ResolvedManifest, ManifestError>) -> String {
    match result {
        Err(ManifestError::InvalidAseprite { id, reason }) => {
            assert_eq!(id, "hero");
            reason
        }
        other => panic!("expected InvalidAseprite, got {other:?}"),
    }
}

#[test]
fn an_aseprite_entry_registers_each_frame_at_the_canvas_size() {
    let tmp = tempdir();
    std::fs::write(tmp.join("coin.ASE"), ase_file(3, 3, &[80]).to_bytes()).unwrap();
    write_file(&tmp, "gem.png");
    std::fs::write(
        tmp.join("hero.aseprite"),
        ase_file(4, 2, &[100, 150, 200]).to_bytes(),
    )
    .unwrap();
    let path = write_manifest(
        &tmp,
        r#"{ "sprites": { "gem": { "path": "gem.png" } },
             "aseprite": { "hero": { "path": "hero.aseprite" },
                           "coin": { "path": "coin.ASE", "filter": "linear" } } }"#,
    );
    let m = ResolvedManifest::load(&path).unwrap();
    let mut ids: Vec<&str> = m.sprites.keys().map(String::as_str).collect();
    ids.sort_unstable();
    assert_eq!(ids, ["coin_0", "gem", "hero_0", "hero_1", "hero_2"]);
    let file = tmp.join("hero.aseprite").canonicalize().unwrap();
    for n in 0..3_u32 {
        let frame = &m.sprites[&format!("hero_{n}")];
        assert_eq!(frame.rect, Some([n * 4, 0, 4, 2]), "frame {n}");
        assert_eq!(frame.path, file);
        assert_eq!(frame.filter, FilterMode::Nearest);
        assert!(frame.anchor.is_none() && frame.points.is_empty() && frame.boxes.is_empty());
        assert!(frame.normal_path.is_none() && frame.nine_slice.is_none());
    }
    // `.ase` in any case reads; one frame and no tag is a frame and no
    // clip (Q6).
    assert_eq!(m.sprites["coin_0"].rect, Some([0, 0, 3, 3]));
    assert_eq!(m.sprites["coin_0"].filter, FilterMode::Linear);
    assert!(!m.clips.contains_key("coin"));

    // Unknown keys fail the parse; a file of another kind, or one that
    // does not read, fails naming the file.
    let unknown = write_manifest(
        &tmp,
        r#"{ "aseprite": { "hero": { "path": "hero.aseprite", "frame": [4, 2] } } }"#,
    );
    assert!(matches!(
        ResolvedManifest::load(&unknown),
        Err(ManifestError::Parse { .. })
    ));
    let png = write_manifest(&tmp, r#"{ "aseprite": { "hero": { "path": "gem.png" } } }"#);
    let reason = invalid_reason(ResolvedManifest::load(&png));
    assert!(
        reason.contains("gem.png' is not an `.aseprite` or `.ase` file"),
        "{reason}"
    );
    std::fs::write(tmp.join("bad.aseprite"), b"not a file").unwrap();
    let bad = write_manifest(
        &tmp,
        r#"{ "aseprite": { "hero": { "path": "bad.aseprite" } } }"#,
    );
    let reason = invalid_reason(ResolvedManifest::load(&bad));
    assert!(reason.contains("bad.aseprite': "), "{reason}");
    let missing = write_manifest(
        &tmp,
        r#"{ "aseprite": { "hero": { "path": "gone.aseprite" } } }"#,
    );
    assert!(matches!(
        ResolvedManifest::load(&missing),
        Err(ManifestError::MissingFile { .. })
    ));
}

#[test]
fn an_anchor_slice_gives_each_frame_its_anchor() {
    let tmp = tempdir();
    let mut ase = ase_file(8, 8, &[100, 100, 100]);
    ase.slices.push(Slice::new(
        "Anchor",
        vec![
            SliceKey::new(0, [2, 3, 4, 4]).pivot([1, 4]),
            SliceKey::new(2, [0, 1, 5, 3]).pivot([2, 2]),
        ],
    ));
    let m = load_hero(&tmp, &ase, "").unwrap();
    // A key's pivot, from its origin, holds until the next key.
    assert_eq!(m.sprites["hero_0"].anchor, Some([3.0, 7.0]));
    assert_eq!(m.sprites["hero_1"].anchor, Some([3.0, 7.0]));
    assert_eq!(m.sprites["hero_2"].anchor, Some([2.0, 3.0]));
    // The anchor is no point or box.
    assert!(m.sprites["hero_0"].points.is_empty() && m.sprites["hero_0"].boxes.is_empty());

    // Without pivots, the bounds' centre.
    let mut ase = ase_file(8, 8, &[100, 100]);
    ase.slices.push(Slice::new(
        "anchor",
        vec![
            SliceKey::new(0, [2, 3, 4, 4]),
            SliceKey::new(1, [0, 1, 5, 3]),
        ],
    ));
    let m = load_hero(&tmp, &ase, "").unwrap();
    assert_eq!(m.sprites["hero_0"].anchor, Some([4.0, 5.0]));
    assert_eq!(m.sprites["hero_1"].anchor, Some([2.5, 2.5]));

    // Its first key is at frame 0.
    let mut ase = ase_file(8, 8, &[100, 100]);
    ase.slices
        .push(Slice::new("anchor", vec![SliceKey::new(1, [0, 0, 2, 2])]));
    let reason = invalid_reason(load_hero(&tmp, &ase, ""));
    assert_eq!(
        reason,
        "slice `anchor`'s first key is at frame 1; an anchor's is at frame 0"
    );
}

#[test]
fn slices_give_each_frame_its_points_and_boxes() {
    let tmp = tempdir();
    let mut ase = ase_file(16, 16, &[100, 100, 100]);
    ase.slices.push(Slice::new(
        "Hurt Box",
        vec![
            SliceKey::new(0, [1, 2, 6, 8]),
            // A key of zero size hides the slice from its frame.
            SliceKey::new(1, [0, 0, 0, 0]),
            SliceKey::new(2, [-2, 4, 3, 5]),
        ],
    ));
    ase.slices.push(Slice::new(
        "muzzle",
        vec![SliceKey::new(1, [10, 6, 2, 2]).pivot([2, 1])],
    ));
    let m = load_hero(&tmp, &ase, "").unwrap();
    let (f0, f1, f2) = (
        &m.sprites["hero_0"],
        &m.sprites["hero_1"],
        &m.sprites["hero_2"],
    );
    assert_eq!(
        f0.boxes,
        BTreeMap::from([("hurt_box".into(), [1.0, 2.0, 6.0, 8.0])])
    );
    assert_eq!(f0.points, BTreeMap::from([("hurt_box".into(), [4.0, 6.0])]));
    // Frame 1: the box hidden, the muzzle's first key at its pivot.
    assert!(f1.boxes.keys().eq(["muzzle"]));
    assert_eq!(f1.points, BTreeMap::from([("muzzle".into(), [12.0, 7.0])]));
    assert_eq!(f1.boxes["muzzle"], [10.0, 6.0, 2.0, 2.0]);
    // Frame 2: both, the muzzle held from frame 1.
    assert_eq!(f2.boxes["hurt_box"], [-2.0, 4.0, 3.0, 5.0]);
    assert_eq!(f2.points["hurt_box"], [-0.5, 6.5]);
    assert_eq!(f2.points["muzzle"], [12.0, 7.0]);
    assert!(f0.anchor.is_none());
}

#[test]
fn each_tag_gives_a_clip_by_its_direction_and_repeat() {
    let tmp = tempdir();
    let mut ase = ase_file(2, 2, &[10, 20, 30, 40, 50]);
    let tag = |name: &str, from, to, direction, repeat| Tag {
        direction,
        repeat,
        ..Tag::new(name, from, to)
    };
    ase.tags = vec![
        tag("forward", 1, 3, 0, 0),
        tag("forward twice", 1, 2, 0, 2),
        tag("reverse", 0, 2, 1, 0),
        tag("reverse once", 2, 4, 1, 1),
        tag("ping", 0, 3, 2, 0),
        tag("ping once", 0, 3, 2, 1),
        tag("ping three", 1, 3, 2, 3),
        tag("pong", 1, 4, 3, 0),
        tag("pong twice", 1, 3, 3, 2),
        tag("ping two", 2, 3, 2, 0),
        tag("still", 4, 4, 2, 0),
    ];
    let m = load_hero(&tmp, &ase, "").unwrap();
    let cases: [(&str, &[u32], bool); 11] = [
        ("forward", &[1, 2, 3], true),
        ("forward_twice", &[1, 2, 1, 2], false),
        ("reverse", &[2, 1, 0], true),
        ("reverse_once", &[4, 3, 2], false),
        // A ping-pong's cycle turns without playing an end frame twice.
        ("ping", &[0, 1, 2, 3, 2, 1], true),
        // A repeat counts passes, a ping-pong's each one way.
        ("ping_once", &[0, 1, 2, 3], false),
        ("ping_three", &[1, 2, 3, 2, 1, 2, 3], false),
        ("pong", &[4, 3, 2, 1, 2, 3], true),
        ("pong_twice", &[3, 2, 1, 2, 3], false),
        ("ping_two", &[2, 3], true),
        ("still", &[4], true),
    ];
    let durations = [10, 20, 30, 40, 50];
    for (name, frames, looping) in cases {
        let clip = &m.clips[&format!("hero_{name}")];
        let (played, ms) = clip_frames(clip);
        assert_eq!(played, frames, "{name}");
        let expected: Vec<u32> = frames.iter().map(|&n| durations[n as usize]).collect();
        assert_eq!(ms, expected, "{name}: each frame's own duration");
        assert_eq!(clip.looping, looping, "{name}");
        assert_eq!(clip.path, tmp.join("hero.aseprite").canonicalize().unwrap());
    }
    assert_eq!(m.clips.len(), 11, "no untagged clip beside the tags");

    // The count the caps read is the frames built, for every direction
    // and repeat over every span.
    for direction in [
        AsepriteDirection::Forward,
        AsepriteDirection::Reverse,
        AsepriteDirection::PingPong,
        AsepriteDirection::PingPongReverse,
    ] {
        for (from, to) in [(0, 0), (0, 1), (2, 4), (1, 6)] {
            for repeat in [0, 1, 2, 3, 7] {
                let tag = AsepriteTag {
                    name: String::new(),
                    from,
                    to,
                    direction,
                    repeat,
                };
                let frames = tag_frames(&tag);
                assert_eq!(frames.len() as u64, tag_frame_count(&tag), "{tag:?}");
                assert!(frames.iter().all(|n| (from..=to).contains(n)), "{tag:?}");
            }
        }
    }
}

#[test]
fn a_file_with_no_tag_and_several_frames_is_one_looping_clip() {
    let tmp = tempdir();
    let m = load_hero(&tmp, &ase_file(2, 2, &[30, 60, 90]), "").unwrap();
    assert!(m.clips.keys().eq(["hero"]));
    let clip = &m.clips["hero"];
    assert_eq!(clip_frames(clip), (vec![0, 1, 2], vec![30, 60, 90]));
    assert!(clip.looping);
}

#[test]
fn tag_and_slice_names_normalise_and_must_make_an_id() {
    let tmp = tempdir();
    let mut ase = ase_file(4, 4, &[100, 100]);
    ase.tags = vec![
        Tag::new("Walk Left!", 0, 1),
        Tag::new("__Idle--2__", 0, 0),
        Tag::new("ÉTÉ run", 1, 1),
    ];
    ase.slices.push(Slice::new(
        "Muzzle Tip",
        vec![SliceKey::new(0, [1, 1, 2, 2])],
    ));
    let m = load_hero(&tmp, &ase, "").unwrap();
    let mut clips: Vec<&str> = m.clips.keys().map(String::as_str).collect();
    clips.sort_unstable();
    assert_eq!(clips, ["hero_idle_2", "hero_t_run", "hero_walk_left"]);
    assert!(m.sprites["hero_0"].points.contains_key("muzzle_tip"));
    assert_eq!(normalise_name("A1 b"), Some("a1_b".into()));

    // A name that makes nothing, or starts with a digit, fails naming it.
    for name in ["???", "2nd", "_ 9 _", ""] {
        let mut ase = ase_file(4, 4, &[100]);
        ase.tags = vec![Tag::new(name, 0, 0)];
        let reason = invalid_reason(load_hero(&tmp, &ase, ""));
        assert_eq!(
            reason,
            format!("tag `{name}` makes no name: it needs a letter or digit, and a letter first")
        );
    }
    let mut ase = ase_file(4, 4, &[100]);
    ase.slices
        .push(Slice::new("4arm", vec![SliceKey::new(0, [0, 0, 1, 1])]));
    let reason = invalid_reason(load_hero(&tmp, &ase, ""));
    assert!(reason.starts_with("slice `4arm` makes no name"), "{reason}");

    // Two that normalise alike fail, naming both.
    let mut ase = ase_file(4, 4, &[100]);
    ase.tags = vec![Tag::new("Walk", 0, 0), Tag::new("walk!", 0, 0)];
    let reason = invalid_reason(load_hero(&tmp, &ase, ""));
    assert_eq!(reason, "tags `Walk` and `walk!` both make the name `walk`");
    let mut ase = ase_file(4, 4, &[100]);
    let key = || vec![SliceKey::new(0, [0, 0, 1, 1])];
    ase.slices = vec![Slice::new("Hit Box", key()), Slice::new("hit-box", key())];
    let reason = invalid_reason(load_hero(&tmp, &ase, ""));
    assert_eq!(
        reason,
        "slices `Hit Box` and `hit-box` both make the name `hit_box`"
    );
}

#[test]
fn an_aseprite_id_another_entry_takes_fails_the_load() {
    let tmp = tempdir();
    write_file(&tmp, "walk.png");
    write_file(&tmp, "walk.json");
    let mut ase = ase_file(4, 4, &[100, 100]);
    ase.tags = vec![Tag::new("walk", 0, 1)];
    // A sprite's ID: a clip's, then a frame's.
    let clip = load_hero(
        &tmp,
        &ase,
        r#", "sprites": { "hero_walk": { "path": "walk.png" } }"#,
    );
    assert!(
        matches!(&clip, Err(ManifestError::DuplicateId { id }) if id == "hero_walk"),
        "{clip:?}"
    );
    let frame = load_hero(
        &tmp,
        &ase,
        r#", "sprites": { "hero_1": { "path": "walk.png" } }"#,
    );
    assert!(
        matches!(&frame, Err(ManifestError::DuplicateId { id }) if id == "hero_1"),
        "{frame:?}"
    );
    // An animation file's ID.
    let animation = load_hero(
        &tmp,
        &ase,
        r#", "animations": { "hero_walk": { "path": "walk.json" } }"#,
    );
    assert!(
        matches!(&animation, Err(ManifestError::DuplicateId { id }) if id == "hero_walk"),
        "{animation:?}"
    );
    // Across roots, whichever root gives which.
    let hero = tempdir();
    load_hero(&hero, &ase, "").unwrap();
    let hero_root = hero.join("manifest.json");
    let sprite_root = write_manifest(
        &tmp,
        r#"{ "sprites": { "hero_walk": { "path": "walk.png" } } }"#,
    );
    for roots in [
        [hero_root.clone(), sprite_root.clone()],
        [sprite_root.clone(), hero_root.clone()],
    ] {
        let merged = ResolvedManifest::load_and_merge_many(&roots);
        assert!(
            matches!(&merged, Err(ManifestError::DuplicateId { id }) if id == "hero_walk"),
            "{merged:?}"
        );
    }
}

#[test]
fn clips_past_the_caps_fail_naming_the_tag() {
    let tmp = tempdir();
    // One tag of one frame played 4,097 times.
    let mut ase = ase_file(1, 1, &[100]);
    ase.tags = vec![Tag {
        repeat: 4097,
        ..Tag::new("Spin", 0, 0)
    }];
    let reason = invalid_reason(load_hero(&tmp, &ase, ""));
    assert_eq!(reason, "tag `Spin` plays 4097 frames, past 4096 a clip");
    // Sixteen tags of 4,096 frames reach the file's cap; the seventeenth
    // passes it.
    let mut ase = ase_file(1, 1, &[100]);
    let full = |n: usize| Tag {
        repeat: 4096,
        ..Tag::new(&format!("spin {n}"), 0, 0)
    };
    ase.tags = (0..16).map(full).collect();
    let m = load_hero(&tmp, &ase, "").unwrap();
    assert_eq!(m.clips.len(), 16);
    assert!(
        m.clips
            .values()
            .all(|clip| clip.frames.len() == 4096 && !clip.looping)
    );
    ase.tags.push(full(16));
    let reason = invalid_reason(load_hero(&tmp, &ase, ""));
    assert_eq!(
        reason,
        "the clips reach 69632 frames at tag `spin 16`, past 65536 a file"
    );
    // A ping-pong counts its turns: 4 frames each way 1,366 passes.
    let mut ase = ase_file(1, 1, &[100, 100, 100, 100]);
    ase.tags = vec![Tag {
        direction: 2,
        repeat: 1366,
        ..Tag::new("bounce", 0, 3)
    }];
    let reason = invalid_reason(load_hero(&tmp, &ase, ""));
    assert_eq!(reason, "tag `bounce` plays 4099 frames, past 4096 a clip");
}

#[test]
fn map_recipes_resolve_on_sprites_sheets_and_aseprite_frames() {
    let tmp = tempdir();
    for name in [
        "lamp.png",
        "rock.png",
        "plain.png",
        "plain_n.png",
        "rock_e.png",
    ] {
        write_png_header(&tmp, name, 16, 16);
    }
    write_png_header(&tmp, "keg.png", 32, 16);
    let glow = r##"{"colors": ["#f4c46d", "#FF863A80"]}"##;
    std::fs::write(
        tmp.join("hero.aseprite"),
        ase_file(2, 2, &[80, 90]).to_bytes(),
    )
    .unwrap();
    let path = write_manifest(
        &tmp,
        &format!(
            r#"{{
            "sprites": {{
                "lamp": {{"path": "lamp.png", "normal_map": {{"derive": "bevel"}}, "emissive_mask": {glow}}},
                "rock": {{"path": "rock.png", "normal_map": {{"derive": "relief", "scale": 2}}, "emissive_mask": "rock_e.png"}},
                "crate": {{"path": "lamp.png", "normal_map": {{"derive": "bevel", "edge": 0, "dome": 1.5}}}},
                "plain": {{"path": "plain.png", "normal_map": "plain_n.png", "emissive_mask": null}}
            }},
            "sheets": {{"keg": {{"path": "keg.png", "frame": [16, 16], "normal_map": {{"derive": "relief"}}}}}},
            "aseprite": {{"hero": {{"path": "hero.aseprite", "normal_map": {{"derive": "bevel", "dome": 0}}, "emissive_mask": {glow}}}}}
        }}"#
        ),
    );
    let m = ResolvedManifest::load(&path).unwrap();
    let glow = Some(EmissiveRecipe::new(vec![
        [0xf4, 0xc4, 0x6d, 255],
        [0xff, 0x86, 0x3a, 0x80],
    ]));
    let lamp = &m.sprites["lamp"];
    // A recipe names no file: 01's numbers by default.
    assert_eq!((&lamp.normal_path, &lamp.emissive_path), (&None, &None));
    assert_eq!(lamp.recipes.normal, Some(NormalRecipe::BEVEL));
    assert_eq!(lamp.recipes.emissive, glow);
    // A recipe beside a file: each map from its own source.
    let rock = &m.sprites["rock"];
    assert_eq!(
        rock.recipes.normal,
        Some(NormalRecipe::Relief { scale: 2.0 })
    );
    assert_eq!(rock.recipes.emissive, None);
    assert!(rock.emissive_path.as_ref().unwrap().ends_with("rock_e.png"));
    assert_eq!(
        m.sprites["crate"].recipes.normal,
        Some(NormalRecipe::Bevel {
            edge: 0.0,
            dome: 1.5
        })
    );
    // A file, or `null`, as before: no recipe.
    let plain = &m.sprites["plain"];
    assert!(plain.recipes.is_empty());
    assert!(plain.normal_path.as_ref().unwrap().ends_with("plain_n.png"));
    assert_eq!(plain.emissive_path, None);
    // Each sheet cell and each Aseprite frame carries its entry's recipes.
    for frame in ["keg_0", "keg_1"] {
        assert_eq!(m.sprites[frame].recipes.normal, Some(NormalRecipe::RELIEF));
        assert_eq!(m.sprites[frame].normal_path, None);
    }
    for frame in ["hero_0", "hero_1"] {
        let recipes = &m.sprites[frame].recipes;
        assert_eq!(
            recipes.normal,
            Some(NormalRecipe::Bevel {
                edge: 0.6,
                dome: 0.0
            })
        );
        assert_eq!(recipes.emissive, glow);
    }
}

#[test]
fn map_recipe_refusals_name_their_field() {
    let tmp = tempdir();
    write_png_header(&tmp, "lamp.png", 16, 16);
    write_png_header(&tmp, "keg.png", 32, 16);
    std::fs::write(tmp.join("hero.aseprite"), ase_file(2, 2, &[80]).to_bytes()).unwrap();
    let sprite = |field: &str, value: &str| {
        format!(r#"{{"sprites": {{"lamp": {{"path": "lamp.png", "{field}": {value}}}}}}}"#)
    };
    let many = vec![r##""#ffffff""##; 65].join(", ");
    for (bad, message) in [
        (
            sprite("normal_map", r#"{"derive": "emboss"}"#),
            "normal_map: `derive` must be `bevel` or `relief` (got `emboss`)",
        ),
        (
            sprite("normal_map", r#"{"derive": 2}"#),
            "normal_map: `derive` must be `bevel` or `relief` (got 2)",
        ),
        (
            sprite("normal_map", r#"{"edge": 0.6}"#),
            r#"normal_map: a recipe names how it derives, `"derive": "bevel"` or `"derive": "relief"`"#,
        ),
        (
            sprite("normal_map", r#"{"derive": "bevel", "scale": 2}"#),
            "normal_map: unknown field `scale`; a `bevel` recipe takes `edge` and `dome`",
        ),
        (
            sprite("normal_map", r#"{"derive": "relief", "edge": 2}"#),
            "normal_map: unknown field `edge`; a `relief` recipe takes `scale`",
        ),
        (
            sprite("normal_map", r#"{"derive": "bevel", "edge": -0.5}"#),
            "normal_map: `edge` must be a finite number at least 0 (got -0.5)",
        ),
        (
            sprite("normal_map", r#"{"derive": "bevel", "dome": "round"}"#),
            r#"normal_map: `dome` must be a finite number at least 0 (got "round")"#,
        ),
        (
            sprite("normal_map", r#"{"derive": "relief", "scale": 0}"#),
            "normal_map: `scale` must be a finite number above 0 (got 0)",
        ),
        (
            sprite("normal_map", "3"),
            "normal_map: expected a file's path or a recipe object (got 3)",
        ),
        (
            sprite("emissive_mask", r##"{"glow": ["#ffffff"]}"##),
            "emissive_mask: a recipe lists the `colors` that glow",
        ),
        (
            sprite("emissive_mask", r##"{"colors": "#ffffff"}"##),
            r##"emissive_mask: `colors` must be a list of colours (got "#ffffff")"##,
        ),
        (
            sprite("emissive_mask", r##"{"colors": ["#ffffff"], "glow": 1}"##),
            "emissive_mask: unknown field `glow`; a recipe takes `colors`",
        ),
        (
            sprite("emissive_mask", r#"{"colors": []}"#),
            "emissive_mask: `colors` lists 1 to 64 colours (got 0)",
        ),
        (
            sprite("emissive_mask", &format!(r#"{{"colors": [{many}]}}"#)),
            "emissive_mask: `colors` lists 1 to 64 colours (got 65)",
        ),
        (
            sprite("emissive_mask", r##"{"colors": ["#ffffff", "#12345"]}"##),
            "emissive_mask: colors[1]: colour '#12345' is not #rrggbb or #rrggbbaa",
        ),
        (
            sprite("emissive_mask", r#"{"colors": [255]}"#),
            "emissive_mask: colors[0] must be `#rrggbb` or `#rrggbbaa` (got 255)",
        ),
        // A sheet reads its maps as a sprite does.
        (
            r#"{"sheets": {"keg": {"path": "keg.png", "frame": [16, 16], "normal_map": {"derive": "flat"}}}}"#.to_string(),
            "normal_map: `derive` must be `bevel` or `relief` (got `flat`)",
        ),
        // An Aseprite entry takes recipes alone.
        (
            r#"{"aseprite": {"hero": {"path": "hero.aseprite", "normal_map": "hero_n.png"}}}"#.to_string(),
            "normal_map: an `aseprite` entry derives its maps by a recipe; 'hero_n.png' names a file",
        ),
        (
            r#"{"aseprite": {"hero": {"path": "hero.aseprite", "emissive_mask": "hero_e.png"}}}"#.to_string(),
            "emissive_mask: an `aseprite` entry derives its maps by a recipe; 'hero_e.png' names a file",
        ),
        (
            r#"{"aseprite": {"hero": {"path": "hero.aseprite", "normal_map": {"derive": "relief", "scale": -1}}}}"#.to_string(),
            "normal_map: `scale` must be a finite number above 0 (got -1)",
        ),
    ] {
        let manifest = write_manifest(&tmp, &bad);
        let err = ResolvedManifest::load(&manifest).unwrap_err();
        assert!(matches!(err, ManifestError::Parse { .. }), "{bad}: {err}");
        assert!(err.to_string().contains(message), "{bad}: {err}");
    }

    // A check keeps the refusal as its manifest's issue.
    let manifest = write_manifest(&tmp, &sprite("normal_map", r#"{"derive": "emboss"}"#));
    let (graph, issues) = ResolvedManifest::load_for_check(&[&manifest], &tmp);
    assert!(graph.sprites.is_empty());
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].manifest, manifest);
    assert!(
        issues[0]
            .error
            .to_string()
            .contains("normal_map: `derive` must be `bevel` or `relief` (got `emboss`)")
    );
}

#[test]
fn each_sections_contract_resolves_with_its_manifest_file_and_frames() {
    let tmp = tempdir();
    write_png_header(&tmp, "hero.png", 16, 16);
    write_png_header(&tmp, "gem.png", 8, 8);
    write_png_header(&tmp, "walk.png", 32, 16);
    std::fs::write(
        tmp.join("knight.aseprite"),
        ase_file(2, 2, &[80, 90]).to_bytes(),
    )
    .unwrap();
    for file in ["walk.json", "jump.wav", "dust.json"] {
        write_file(&tmp, file);
    }
    let manifest = write_manifest(
        &tmp,
        r#"{
            "sprites": {
                "hero": {"path": "hero.png", "expect": {"size": [16, 16], "feet": 15, "anchor": true}},
                "gem": {"path": "gem.png"},
                "spare": {"path": "gem.png", "expect": null}
            },
            "sheets": {"walk": {"path": "walk.png", "frame": [16, 16],
                "expect": {"count": 2, "points": ["hand"]}}},
            "aseprite": {"knight": {"path": "knight.aseprite",
                "expect": {"size": [2, 2], "clips": {"spin": {"frames": 2}}}}},
            "animations": {"stride": {"path": "walk.json", "expect": {"frames": 4, "looping": true}}},
            "sounds": {"jump": {"path": "jump.wav", "expect": {"length": [0.1, 0.5]}}},
            "particles": {"dust": {"path": "dust.json", "expect": {"max_alive": 32}}}
        }"#,
    );
    let loaded = ResolvedManifest::load(&manifest).unwrap();
    let keys: Vec<(&str, &str)> = loaded
        .contracts
        .iter()
        .map(|contract| (contract.section.name(), contract.id.as_str()))
        .collect();
    // Sorted by section, then ID; an entry with no block, or `null`, has
    // no contract.
    assert_eq!(
        keys,
        [
            ("sprites", "hero"),
            ("sheets", "walk"),
            ("aseprite", "knight"),
            ("animations", "stride"),
            ("sounds", "jump"),
            ("particles", "dust"),
        ]
    );
    let file = |name: &str| tmp.join(name).canonicalize().unwrap();
    let [hero, walk, knight, stride, jump, dust] = &loaded.contracts[..] else {
        panic!("{:#?}", loaded.contracts);
    };
    assert!(loaded.contracts.iter().all(|c| c.manifest == manifest));
    assert_eq!(
        (&hero.file, &hero.frames[..]),
        (&file("hero.png"), &["hero".to_owned()][..])
    );
    assert_eq!(
        (hero.expect.size, hero.expect.feet, hero.expect.anchor),
        (Some([16, 16]), Some(15), Some(AnchorExpect::Held(true)))
    );
    assert_eq!(walk.file, file("walk.png"));
    assert_eq!(walk.frames, ["walk_0", "walk_1"]);
    assert_eq!(
        (walk.expect.count, &walk.expect.points[..]),
        (Some(2), &["hand".to_owned()][..])
    );
    assert_eq!(knight.file, file("knight.aseprite"));
    assert_eq!(knight.frames, ["knight_0", "knight_1"]);
    assert_eq!(knight.expect.clips["spin"].frames, Some(2));
    assert_eq!((&stride.file, stride.frames.len()), (&file("walk.json"), 0));
    assert_eq!(
        (stride.expect.clip.frames, stride.expect.clip.looping),
        (Some(4), Some(true))
    );
    assert_eq!(
        (&jump.file, jump.expect.length),
        (&file("jump.wav"), Some([0.1, 0.5]))
    );
    assert_eq!(
        (&dust.file, dust.expect.max_alive),
        (&file("dust.json"), Some(32))
    );
    // The registry the entries give is the same with or without them.
    assert_eq!(loaded.sprites.len(), 3 + 2 + 2);
}

#[test]
fn a_contract_goes_where_its_entry_goes_through_a_merge() {
    let tmp = tempdir();
    let (first, second) = (tmp.join("first"), tmp.join("second"));
    for dir in [&first, &second] {
        std::fs::create_dir_all(dir).unwrap();
        write_png_header(dir, "hero.png", 16, 16);
    }
    let first = write_manifest(&first, r#"{"sprites": {"hero": {"path": "hero.png"}}}"#);
    let second = write_manifest(
        &second,
        r#"{"sprites": {
            "hero": {"path": "hero.png", "expect": {"size": [16, 16]}},
            "gem": {"path": "hero.png", "expect": {"size": [8, 8]}}
        }}"#,
    );
    let (graph, issues) = ResolvedManifest::load_for_check(&[&first, &second], &tmp);
    assert_eq!(issues.len(), 1, "{issues:#?}");
    assert!(
        matches!(&issues[0].error, ManifestError::DuplicateId { id } if id == "hero"),
        "{issues:#?}"
    );
    // The second root's `hero` is left out, and its contract with it.
    let contracts: Vec<(&str, &Path)> = graph
        .contracts
        .iter()
        .map(|contract| (contract.id.as_str(), contract.manifest.as_path()))
        .collect();
    assert_eq!(contracts, [("gem", second.as_path())]);
    assert_eq!(
        graph.sprites["hero"].path,
        tmp.join("first/hero.png").canonicalize().unwrap()
    );
}

#[test]
fn an_entry_that_takes_a_contract_refuses_an_unknown_key() {
    let tmp = tempdir();
    write_png_header(&tmp, "hero.png", 16, 16);
    for file in ["walk.json", "jump.wav", "dust.json"] {
        write_file(&tmp, file);
    }
    // A misspelt `expect` fails rather than vanishing; sheets and Aseprite
    // entries refused unknown keys already.
    for bad in [
        r#"{"sprites": {"hero": {"path": "hero.png", "expct": {"size": [16, 16]}}}}"#,
        r#"{"animations": {"stride": {"path": "walk.json", "expct": {"frames": 2}}}}"#,
        r#"{"sounds": {"jump": {"path": "jump.wav", "expct": {"length": [0, 1]}}}}"#,
        r#"{"particles": {"dust": {"path": "dust.json", "expct": {"max_alive": 4}}}}"#,
    ] {
        let manifest = write_manifest(&tmp, bad);
        let err = ResolvedManifest::load(&manifest).unwrap_err();
        assert!(matches!(err, ManifestError::Parse { .. }), "{bad}: {err}");
        assert!(
            err.to_string().contains("unknown field `expct`"),
            "{bad}: {err}"
        );
    }
}

#[test]
fn an_expect_refusal_fails_the_load_naming_its_path() {
    let tmp = tempdir();
    write_png_header(&tmp, "hero.png", 16, 16);
    write_png_header(&tmp, "walk.png", 32, 16);
    std::fs::write(
        tmp.join("knight.aseprite"),
        ase_file(2, 2, &[80]).to_bytes(),
    )
    .unwrap();
    for file in ["walk.json", "jump.wav", "dust.json"] {
        write_file(&tmp, file);
    }
    for (bad, message) in [
        (
            r#"{"sprites": {"hero": {"path": "hero.png", "expect": {"count": 1}}}}"#,
            "expect.count: a `sprites` entry's `expect` takes `size`, `feet`, `anchor`, `points` and `boxes`, not `count`",
        ),
        (
            r#"{"sheets": {"walk": {"path": "walk.png", "frame": [16, 16], "expect": {"clips": {}}}}}"#,
            "expect.clips: a `sheets` entry's `expect` takes",
        ),
        (
            r#"{"aseprite": {"knight": {"path": "knight.aseprite", "expect": {"clips": {"spin": {"loops": true}}}}}}"#,
            "expect.clips.spin.loops: a clip takes `frames`, `sprites`, `durations`, `duration` and `looping`, not `loops`",
        ),
        (
            r#"{"animations": {"stride": {"path": "walk.json", "expect": {"size": [1, 1]}}}}"#,
            "expect.size: an `animations` entry's `expect` takes `frames`, `sprites`, `durations`, `duration` and `looping`, not `size`",
        ),
        (
            r#"{"sounds": {"jump": {"path": "jump.wav", "expect": {"length": [2, 1]}}}}"#,
            "sound `jump`: expect.length: must be `[min, max]` seconds, finite, with 0 <= min <= max (got [2,1])",
        ),
        (
            r#"{"particles": {"dust": {"path": "dust.json", "expect": {"max_alive": 0}}}}"#,
            "expect.max_alive: must be a whole number above 0 (got 0)",
        ),
    ] {
        let manifest = write_manifest(&tmp, bad);
        let err = ResolvedManifest::load(&manifest).unwrap_err();
        assert!(matches!(err, ManifestError::Parse { .. }), "{bad}: {err}");
        assert!(err.to_string().contains(message), "{bad}: {err}");
    }

    // A check keeps the refusal as its manifest's issue.
    let manifest = write_manifest(
        &tmp,
        r#"{"sprites": {"hero": {"path": "hero.png", "expect": {"feet": "low"}}}}"#,
    );
    let (graph, issues) = ResolvedManifest::load_for_check(&[&manifest], &tmp);
    assert!(graph.sprites.is_empty() && graph.contracts.is_empty());
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].manifest, manifest);
    assert!(
        issues[0]
            .error
            .to_string()
            .contains(r#"expect.feet: must be a row, a whole number (got "low")"#),
        "{}",
        issues[0].error
    );
}

#[test]
fn pack_is_drawn_or_refused() {
    let tmp = tempdir();
    write_png_header(&tmp, "walk.png", 32, 16);
    let load = |json: &str| ResolvedManifest::load(write_manifest(&tmp, json));
    let m = load(
        r#"{"sheets": {"walk": {"path": "walk.png", "frame": [16, 16], "pack": "drawn"},
                       "run": {"path": "walk.png", "frame": [16, 16]}},
            "sprites": {"lamp": {"path": "walk.png", "pack": "drawn"},
                        "hill": {"path": "walk.png", "nine_slice": [1, 2, 3, 4]}}}"#,
    )
    .unwrap();
    let packs: Vec<(&str, Option<SpritePack>)> = {
        let mut packs: Vec<_> = m.sprites.iter().map(|(id, s)| (&**id, s.pack)).collect();
        packs.sort_by_key(|&(id, _)| id);
        packs
    };
    let drawn = Some(SpritePack::Drawn);
    assert_eq!(
        packs,
        [
            ("hill", None),
            ("lamp", drawn),
            ("run_0", None),
            ("run_1", None),
            ("walk_0", drawn),
            ("walk_1", drawn)
        ]
    );

    // Slices are cut from the whole picture, which a cut one is not.
    let both = r#"{"sprites": {"frame": {"path": "walk.png", "pack": "drawn", "nine_slice": [1, 2, 3, 4]}}}"#;
    assert_eq!(
        load(both).unwrap_err().to_string(),
        "sprite 'frame' is invalid: `pack` and `nine_slice` do not go together"
    );
    for section in ["sprites", "sheets"] {
        let frame = if section == "sheets" {
            r#""frame": [16, 16], "#
        } else {
            ""
        };
        let json =
            format!(r#"{{"{section}": {{"x": {{"path": "walk.png", {frame}"pack": "tight"}}}}}}"#);
        let err = load(&json).unwrap_err().to_string();
        assert!(err.contains("unknown variant `tight`"), "{err}");
    }
}

#[test]
fn a_sheets_frames_take_their_names() {
    let tmp = tempdir();
    write_png_header(&tmp, "gate.png", 64, 16);
    let load = |json: &str| ResolvedManifest::load(write_manifest(&tmp, json));
    let gate = |rest: &str| {
        let sheet = format!(r#"{{"path": "gate.png", "frame": [16, 16]{rest}}}"#);
        load(&format!(r#"{{"sheets": {{"gate": {sheet}}}}}"#))
    };
    // Each frame's ID and cell, by cell.
    let frames = |rest: &str| -> Vec<(String, u32)> {
        let sprites = gate(rest).unwrap().sprites.into_iter();
        let mut frames: Vec<_> = sprites
            .map(|(id, sprite)| (id, sprite.rect.unwrap()[0] / 16))
            .collect();
        frames.sort_by_key(|&(_, cell)| cell);
        frames
    };
    let of = |names: &[&str]| -> Vec<(String, u32)> {
        let names = names.iter().zip(0..);
        names.map(|(name, n)| (format!("gate_{name}"), n)).collect()
    };
    // As many as its names, in their order, of an image of four cells.
    let three = r#", "names": ["shut", "open", "ajar"]"#;
    assert_eq!(frames(three), of(&["shut", "open", "ajar"]));
    let counted = format!(r#", "count": 3{three}"#);
    assert_eq!(frames(&counted), of(&["shut", "open", "ajar"]));
    assert_eq!(frames(""), of(&["0", "1", "2", "3"]));
    for (rest, why) in [
        (
            r#", "count": 2, "names": ["shut", "open", "ajar"]"#,
            "`names` has 3 for a `count` of 2",
        ),
        (r#", "names": []"#, "`names` must name a frame at least"),
        (
            r#", "names": ["shut", "open", "shut"]"#,
            "`names` says `shut` twice",
        ),
        (
            r#", "names": ["shut", "2nd"]"#,
            "`names`: `2nd` is not a frame's name (`[a-z][a-z0-9_]*`)",
        ),
        (
            r#", "names": ["a", "b", "c", "d", "e"]"#,
            "`count` 5 is past its 4 cells (4 x 1 of 16x16)",
        ),
    ] {
        let refused = gate(rest).unwrap_err().to_string();
        assert_eq!(refused, format!("sheet 'gate' is invalid: {why}"));
    }
    // A name's ID is no other entry's.
    let twice = load(
        r#"{
            "sprites": {"gate_ajar": {"path": "gate.png"}},
            "sheets": {"gate": {"path": "gate.png", "frame": [16, 16], "names": ["shut", "ajar"]}}
        }"#,
    );
    assert!(
        matches!(&twice, Err(ManifestError::DuplicateId { id }) if id == "gate_ajar"),
        "{twice:?}"
    );
}

#[test]
fn a_place_and_a_missing_point_are_a_frames_own() {
    let tmp = tempdir();
    write_png_header(&tmp, "arm.png", 48, 16);
    write_png_header(&tmp, "hat.png", 16, 16);
    let path = write_manifest(
        &tmp,
        r#"{
            "sprites": {
                "hat": {"path": "hat.png", "place": 40},
                "bare": {"path": "hat.png"}
            },
            "sheets": {
                "arm": {"path": "arm.png", "frame": [16, 16], "place": [12, null],
                    "points": {"hand": [[7, 3], null, [8, 4]], "hip": [null, [2, 1]]}},
                "belt": {"path": "arm.png", "frame": [16, 16], "place": -3}
            }
        }"#,
    );
    let sprites = ResolvedManifest::load(&path).unwrap().sprites;
    let place = |id: &str| sprites[id].place;
    assert_eq!(["hat", "bare"].map(place), [Some(40), None]);
    let arm = ["arm_0", "arm_1", "arm_2"];
    assert_eq!(arm.map(place), [Some(12), None, None]);
    assert_eq!(["belt_0", "belt_2"].map(place), [Some(-3); 2]);
    let point = |name: &str| arm.map(|id| sprites[id].points.get(name).copied());
    assert_eq!(point("hand"), [Some([7.0, 3.0]), None, Some([8.0, 4.0])]);
    assert_eq!(point("hip"), [None, Some([2.0, 1.0]), None]);
    // What a load carries over stays with its sprite through a new cell.
    let mut assets = crate::assets::AssetRegistry::new();
    let full = crate::assets::UvRect::FULL;
    let page = crate::assets::TextureHandle(0);
    assets.register_sprite(
        "hat".into(),
        FilterMode::Nearest,
        16,
        16,
        path,
        page,
        full,
        None,
        None,
        None,
    );
    assert_eq!(assets.get_sprite("hat").unwrap().place, None);
    let epoch = assets.sprite_epoch();
    assets.set_sprite_place("hat", place("hat"));
    assert_eq!(assets.sprite_epoch(), epoch + 1, "a change, once");
    assets.set_sprite_place("hat", place("hat"));
    assets.set_sprite_place("missing", Some(1));
    assert_eq!(assets.sprite_epoch(), epoch + 1);
    assets.update_sprite_entry("hat", page, full, 8, 8);
    assert_eq!(assets.get_sprite("hat").unwrap().place, Some(40));
}

#[test]
fn a_sheets_anchor_is_one_or_one_a_frame() {
    let tmp = tempdir();
    write_png_header(&tmp, "arm.png", 64, 16);
    let arm = |rest: &str| {
        let sheet = format!(r#"{{"path": "arm.png", "frame": [16, 16]{rest}}}"#);
        let json = format!(r#"{{"sheets": {{"arm": {sheet}}}}}"#);
        ResolvedManifest::load(write_manifest(&tmp, &json))
    };
    let anchors = |rest: &str| {
        let sprites = arm(rest).unwrap().sprites;
        [0, 1, 2, 3].map(|n| sprites[&format!("arm_{n}")].anchor)
    };
    // One for every frame, or each frame its own: none at a `null`, nor past
    // the list's end.
    assert_eq!(
        anchors(r#", "anchor": [8, 15.5]"#),
        [Some([8.0, 15.5]); 4],
        "one for all"
    );
    assert_eq!(
        anchors(r#", "anchor": [[1.25, 2], null, [-3, 4.5]]"#),
        [Some([1.25, 2.0]), None, Some([-3.0, 4.5]), None]
    );
    for none in ["", r#", "anchor": null"#, r#", "anchor": []"#] {
        assert_eq!(anchors(none), [None; 4], "{none}");
    }
    // A name moves no anchor: it is the cell's.
    let named = arm(r#", "names": ["up", "down"], "anchor": [[1, 2], [3, 4]]"#).unwrap();
    let of = |name: &str| named.sprites[name].anchor;
    assert_eq!(
        ["arm_up", "arm_down"].map(of),
        [Some([1.0, 2.0]), Some([3.0, 4.0])]
    );
    for wrong in [
        "4",
        "[8]",
        "[8, 15, 2]",
        r#"{"x": 8, "y": 15}"#,
        "[[8, 15], [3]]",
        "[[8, 15], 3]",
        "[8, null]",
    ] {
        let refused = arm(&format!(r#", "anchor": {wrong}"#))
            .unwrap_err()
            .to_string();
        assert!(
            refused.contains("anchor: expected `[x, y]`, or a list of them, one a frame"),
            "{wrong}: {refused}"
        );
    }
}
