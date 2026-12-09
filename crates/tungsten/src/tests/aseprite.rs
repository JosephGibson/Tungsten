//! Aseprite entries through the umbrella (redo 8.3, `D-336`): a headless
//! load, the manifest reload's half that needs no renderer, the harness's
//! sprite helpers, and 03's walker file against the sheets and clips it was
//! written from.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use tungsten_core::assets::{AnimationRegistry, ResolvedManifest, aseprite};
use tungsten_core::{AssetRegistry, Config, World};

use crate::App;
use crate::asset_loader::{
    HeadlessTarget, LoadPlan, LoadUnit, reload_cuts, reload_manifest_animations,
    stage_manifest_sprites,
};
use crate::testing::Harness;

use crate::aseprite_writer::{Ase, Cel, Frame, Layer, Slice, SliceKey, Tag};

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A temp folder of its own, removed on drop.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("tungsten_aseprite_{}_{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir.canonicalize().unwrap())
    }

    /// `ase` written as `hero.aseprite`, under a manifest of the one entry
    /// `hero`; the manifest's path.
    fn hero(&self, ase: &Ase) -> PathBuf {
        fs::write(self.0.join("hero.aseprite"), ase.to_bytes()).unwrap();
        let root = self.0.join("manifest.json");
        fs::write(
            &root,
            r#"{ "aseprite": { "hero": { "path": "hero.aseprite" } } }"#,
        )
        .unwrap();
        root
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A 4 × 3 RGBA file of one layer and a frame a duration, frame n one red
/// pixel at (n, n % 3); its feet at the bottom centre and its hand a
/// slice on frame 0.
fn hero(durations: &[u16]) -> Ase {
    let mut ase = Ase::new(4, 3, 32);
    ase.layers.push(Layer::image("art"));
    for (n, &duration) in durations.iter().enumerate() {
        let red = Cel::image(0, n as i16, (n % 3) as i16, 1, 1, vec![255, 0, 0, 255]);
        ase.frames.push(Frame::new(duration, vec![red]));
    }
    ase.slices = vec![
        Slice::new("anchor", vec![SliceKey::new(0, [0, 0, 4, 3]).pivot([2, 3])]),
        Slice::new("Hand", vec![SliceKey::new(0, [3, 1, 1, 1])]),
    ];
    ase
}

/// A World as the app builds it, before any load.
fn fresh_world() -> World {
    let mut app = App::new(Config::default()).unwrap();
    std::mem::take(app.world_mut())
}

/// The manifest at `root` loaded headless, unit by unit, into a World.
fn load(root: &Path) -> World {
    let mut world = fresh_world();
    let manifest = ResolvedManifest::load(root).unwrap();
    let mut plan = LoadPlan::new(manifest, &mut world);
    let mut target = HeadlessTarget::default();
    while plan.run_next_into(&mut world, &mut target).unwrap() {}
    world
}

/// Clip `id`'s frames as their sprites' names, and its durations.
fn clip(world: &World, id: &str) -> (Vec<String>, Vec<u32>, bool) {
    let sprites = world.resource::<AssetRegistry>();
    let data = world
        .resource::<AnimationRegistry>()
        .get(id)
        .unwrap_or_else(|| panic!("clip {id}"));
    let names = data
        .frames
        .iter()
        .map(|frame| sprites.sprite_name(frame.sprite).unwrap().to_owned())
        .collect();
    let durations = data.frames.iter().map(|frame| frame.duration_ms).collect();
    (names, durations, data.looping)
}

#[test]
fn a_headless_load_registers_an_aseprite_files_frames_anchors_and_clips() {
    let folder = Folder::new();
    let mut ase = hero(&[100, 150, 80]);
    ase.tags = vec![
        Tag::new("Walk", 0, 1),
        Tag {
            repeat: 1,
            ..Tag::new("land", 2, 2)
        },
    ];
    let root = folder.hero(&ase);
    let world = load(&root);

    let sprites = world.resource::<AssetRegistry>();
    for n in 0..3_u32 {
        let frame = sprites.get_sprite(&format!("hero_{n}")).expect("a frame");
        assert_eq!((frame.width, frame.height), (4, 3), "frame {n}: the canvas");
        assert_eq!(frame.rect, Some([n * 4, 0, 4, 3]));
        // Each frame's own pixels, cut from the composed strip.
        assert_eq!(frame.drawn, [n, n % 3, 1, 1], "frame {n}");
        assert_eq!(frame.anchor, Some([2.0, 3.0]), "frame {n}: the held anchor");
        assert_eq!(frame.points.get("hand"), Some(&[3.5, 1.5]), "frame {n}");
        assert_eq!(frame.boxes.get("hand"), Some(&[3.0, 1.0, 1.0, 1.0]));
    }
    assert_eq!(
        clip(&world, "hero_walk"),
        (vec!["hero_0".into(), "hero_1".into()], vec![100, 150], true)
    );
    assert_eq!(
        clip(&world, "hero_land"),
        (vec!["hero_2".into()], vec![80], false)
    );
    // A clip loads as an animation unit, sorted with the files'.
    let manifest = ResolvedManifest::load(&root).unwrap();
    let units = LoadPlan::new(manifest, &mut fresh_world()).units().to_vec();
    assert!(units.contains(&LoadUnit::Animation("hero_land".into())));
    assert!(units.contains(&LoadUnit::Animation("hero_walk".into())));
}

#[test]
fn a_rewritten_aseprite_file_registers_its_new_frame_and_tag_after_the_hot_reload() {
    let folder = Folder::new();
    let mut ase = hero(&[100, 150]);
    ase.tags = vec![Tag::new("walk", 0, 1)];
    let root = folder.hero(&ase);
    let mut world = load(&root);
    assert!(
        world
            .resource::<AssetRegistry>()
            .get_sprite("hero_2")
            .is_none()
    );

    // The artist adds a third frame, walks through it and tags it.
    let mut ase = hero(&[100, 150, 200]);
    ase.tags = vec![Tag::new("walk", 0, 2), Tag::new("Jump", 2, 2)];
    folder.hero(&ase);
    let manifest = ResolvedManifest::load_and_merge_many(&[&root]).unwrap();
    assert_eq!(
        stage_manifest_sprites(&manifest, &mut world),
        [true, false],
        "the new frame repacks its filter class"
    );
    reload_manifest_animations(&manifest, &mut world);

    let frame = world
        .resource::<AssetRegistry>()
        .get_sprite("hero_2")
        .expect("the third frame");
    assert_eq!(frame.rect, Some([8, 0, 4, 3]));
    assert_eq!(frame.anchor, Some([2.0, 3.0]));
    assert_eq!(frame.points.get("hand"), Some(&[3.5, 1.5]));
    let walk: Vec<String> = ["hero_0", "hero_1", "hero_2"].map(String::from).into();
    assert_eq!(clip(&world, "hero_walk"), (walk, vec![100, 150, 200], true));
    assert_eq!(
        clip(&world, "hero_jump"),
        (vec!["hero_2".into()], vec![200], true)
    );
}

#[test]
fn the_harness_registers_and_notes_aseprite_frames_at_the_canvas_size() {
    let folder = Folder::new();
    let root = folder.hero(&hero(&[100, 100]));
    let mut harness = Harness::new(App::new(Config::default()).unwrap());
    harness.load_manifest(&root).unwrap();
    harness.note_sprite_sizes(&root).unwrap();
    {
        let sprites = harness.world().resource::<AssetRegistry>();
        for name in ["hero_0", "hero_1"] {
            let id = sprites.sprite_id(name).expect(name);
            assert_eq!(sprites.sprite_size(id), Some((4, 3)), "{name}");
            assert_eq!(sprites.sprite_anchor(id), Some([2.0, 3.0]), "{name}");
        }
        assert_eq!(sprites.sprite_names().count(), 0, "noted, not registered");
    }
    // The untagged clip over both frames, from the manifest's load.
    let world = harness.world();
    assert_eq!(
        clip(world, "hero"),
        (vec!["hero_0".into(), "hero_1".into()], vec![100, 100], true)
    );

    harness.register_sprites(&root).unwrap();
    let sprites = harness.world().resource::<AssetRegistry>();
    for n in 0..2_u32 {
        let frame = sprites.get_sprite(&format!("hero_{n}")).expect("a frame");
        assert_eq!((frame.width, frame.height), (4, 3));
        assert_eq!(frame.rect, Some([n * 4, 0, 4, 3]));
        assert_eq!(frame.boxes.get("hand"), Some(&[3.0, 1.0, 1.0, 1.0]));
    }
}

#[test]
fn a_hot_reload_recut_takes_an_aseprite_file_only_at_its_frames() {
    let folder = Folder::new();
    folder.hero(&hero(&[100, 100]));
    let file = folder.0.join("hero.aseprite");
    let cuts = |rects: &[Option<[u32; 4]>]| {
        reload_cuts(&file, None, None, rects, |_, why| {
            panic!("no sibling: {why}")
        })
        .unwrap()
        .into_iter()
        .map(|cut| cut.map(|cut| (cut.width, cut.height, cut.rgba)))
        .collect::<Vec<_>>()
    };
    let old = [Some([0, 0, 4, 3]), Some([4, 0, 4, 3])];
    let frames = cuts(&old);
    assert!(frames.iter().all(Option::is_some));
    // Frame 1's red pixel at (1, 1), cut from the strip.
    let (width, _, rgba) = frames[1].as_ref().unwrap();
    assert_eq!(rgba[((width + 1) * 4) as usize..][..4], [255, 0, 0, 255]);
    // A rect across two frames, or past the last, cuts nothing.
    assert_eq!(
        cuts(&[Some([2, 0, 4, 3]), Some([8, 0, 4, 3])]),
        [None, None]
    );

    // The canvas grows and the manifest's reload has not run, or failed:
    // the old rects cut nothing, so no frame mixes two.
    let mut wide = hero(&[100, 100]);
    wide.width = 5;
    folder.hero(&wide);
    assert_eq!(cuts(&old), [None, None]);
    let new = cuts(&[Some([0, 0, 5, 3]), Some([5, 0, 5, 3])]);
    assert!(
        new.iter()
            .all(|cut| cut.as_ref().is_some_and(|cut| cut.0 == 5))
    );
}

/// A prefab drawn by an Aseprite frame names its `hurt` slice as its
/// hurtbox: the harness's load notes the frame's slices before the
/// prefabs, with no sprite registered, and the spawn reads the box.
#[test]
fn a_prefab_on_an_aseprite_frame_takes_its_hurt_slice_as_its_hurtbox() {
    use glam::Vec2;

    use crate::kit::{HitShape, Hurtbox, KitPlugins};

    let folder = Folder::new();
    let mut ase = hero(&[100, 100]);
    ase.slices
        .push(Slice::new("hurt", vec![SliceKey::new(0, [1, 0, 2, 3])]));
    fs::write(folder.0.join("hero.aseprite"), ase.to_bytes()).unwrap();
    fs::write(
        folder.0.join("knight.json"),
        r#"{ "sprite": { "asset_id": "hero_0" }, "components": { "hurtbox": { "box": "hurt" } } }"#,
    )
    .unwrap();
    let root = folder.0.join("manifest.json");
    fs::write(
        &root,
        r#"{
            "aseprite": { "hero": { "path": "hero.aseprite" } },
            "prefabs": { "knight": { "path": "knight.json" } }
        }"#,
    )
    .unwrap();
    let mut app = App::new(Config::default()).unwrap();
    app.add_plugins(KitPlugins::set());
    let mut harness = Harness::new(app);
    harness.load_manifest(&root).unwrap();
    assert_eq!(
        harness
            .world()
            .resource::<AssetRegistry>()
            .sprite_names()
            .count(),
        0,
        "no sprite registered"
    );
    let knight = harness
        .world_mut()
        .spawn_prefab("knight", [10.0, 20.0])
        .unwrap();
    let hurtbox = harness.world().get::<Hurtbox>(knight).unwrap();
    // Half the slice, its centre (2, 1.5) less the feet's pivot (2, 3).
    assert_eq!(
        (hurtbox.shape(), hurtbox.offset()),
        (HitShape::aabb(Vec2::new(1.0, 1.5)), Vec2::new(0.0, -1.5))
    );
}

/// A frame whose entry derives its normal map registers lit in the
/// harness, as a load keys lit on the derived map.
#[test]
fn the_harness_registers_a_derived_normal_maps_frames_lit() {
    let folder = Folder::new();
    fs::write(folder.0.join("hero.aseprite"), hero(&[100]).to_bytes()).unwrap();
    let root = folder.0.join("manifest.json");
    fs::write(
        &root,
        r#"{ "aseprite": { "hero": { "path": "hero.aseprite", "normal_map": { "derive": "bevel" } } } }"#,
    )
    .unwrap();
    let mut harness = Harness::new(App::new(Config::default()).unwrap());
    harness.load_manifest(&root).unwrap();
    harness.register_sprites(&root).unwrap();
    let sprites = harness.world().resource::<AssetRegistry>();
    let frame = sprites.get_sprite("hero_0").expect("a frame");
    assert_eq!(frame.lit_atlas, Some(frame.atlas));
}

/// 03's walker as its generator writes it (`sprites/hand/walker.aseprite`),
/// against the sheets and clips it was written from: each tag's frames
/// compose to its sheet's cells, the hidden guide left out and the linked
/// shade drawn; each tag's clip has its clip file's durations and looping;
/// and every frame takes the anchor's pivot, the `hurt` box and the `head`
/// point.
#[test]
fn the_fixtures_aseprite_walker_matches_its_sheets_and_clips() {
    let sprites =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/03_fixtures/assets/sprites");
    let bytes = fs::read(sprites.join("hand/walker.aseprite")).unwrap();
    let file = aseprite::parse(&bytes).unwrap();
    assert_eq!(
        (file.width(), file.height(), file.frame_count()),
        (48, 64, 64)
    );
    let mut tags = Vec::new();
    for tag in file.tags() {
        let start = usize::from(tag.from);
        let count = usize::from(tag.to - tag.from) + 1;
        let first = tags.last().map_or(0, |&(_, start, count)| start + count);
        assert_eq!(start, first, "{}: the tags run in order", tag.name);
        let path = sprites.join(format!("iso/walker_{}.png", tag.name));
        let sheet = image::open(&path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
            .to_rgba8();
        assert_eq!(sheet.dimensions(), (48 * u32::try_from(count).unwrap(), 64));
        for k in 0..count {
            let x = 48 * u32::try_from(k).unwrap();
            let cell = image::imageops::crop_imm(&sheet, x, 0, 48, 64)
                .to_image()
                .into_raw();
            let composed = file.compose(start + k).unwrap();
            let differ = composed
                .chunks(4)
                .zip(cell.chunks(4))
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(differ, 0, "{} frame {k}: pixels that differ", tag.name);
        }
        tags.push((tag.name.clone(), start, count));
    }
    assert_eq!(tags.len(), 16);
    assert_eq!(
        tags.last().map(|&(_, start, count)| start + count),
        Some(64)
    );

    let folder = Folder::new();
    fs::write(folder.0.join("walker.aseprite"), &bytes).unwrap();
    let root = folder.0.join("manifest.json");
    fs::write(
        &root,
        r#"{ "aseprite": { "hand_walker": { "path": "walker.aseprite", "filter": "nearest" } } }"#,
    )
    .unwrap();
    let world = load(&root);
    for (name, start, count) in &tags {
        let path = sprites.join(format!("iso/walker_{name}.json"));
        let text = fs::read_to_string(&path).unwrap();
        let json: serde_json::Value = serde_json::from_str(&text).unwrap();
        let durations: Vec<u32> = json["frames"]
            .as_array()
            .unwrap()
            .iter()
            .map(|frame| u32::try_from(frame["duration_ms"].as_u64().unwrap()).unwrap())
            .collect();
        let names: Vec<String> = (*start..start + count)
            .map(|n| format!("hand_walker_{n}"))
            .collect();
        assert_eq!(
            clip(&world, &format!("hand_walker_{name}")),
            (names, durations, json["looping"].as_bool().unwrap()),
            "{name}"
        );
    }
    let registry = world.resource::<AssetRegistry>();
    for n in 0..64 {
        let frame = registry
            .get_sprite(&format!("hand_walker_{n}"))
            .expect("a frame");
        assert_eq!((frame.width, frame.height), (48, 64), "frame {n}");
        assert_eq!(frame.anchor, Some([24.0, 60.0]), "frame {n}");
        assert_eq!(
            frame.boxes.get("hurt"),
            Some(&[14.0, 12.0, 20.0, 48.0]),
            "frame {n}"
        );
        assert_eq!(frame.points.get("head"), Some(&[24.0, 14.0]), "frame {n}");
    }
}
