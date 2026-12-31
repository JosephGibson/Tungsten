use super::*;
use glam::Vec2;
use std::path::PathBuf;
use tungsten_core::assets::{TextureHandle, UvRect};
use tungsten_core::{
    AssetRegistry, Entity, Pcg32, Sprite, SpriteAssetId, Transform, Visibility, World,
};

fn register_sprite(world: &mut World, id: &str, filter: FilterMode) {
    let registry = world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing");
    registry.register_sprite(
        id.to_string(),
        filter,
        16,
        16,
        PathBuf::from(format!("test/{id}.png")),
        TextureHandle(0),
        UvRect::FULL,
        None,
        None,
        None,
    );
}

fn world_with_registry() -> World {
    let mut world = World::new();
    world.insert_resource(AssetRegistry::new());
    world
}

/// The world registry's ID for `name`, interned if new.
fn intern(world: &mut World, name: &str) -> SpriteAssetId {
    world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing")
        .intern_sprite(name)
}

#[test]
fn a_sprite_without_visibility_or_its_asset_emits_nothing() {
    for (case, name, visibility) in [
        ("no Visibility", "quad", None),
        (
            "Visibility { visible: false }",
            "quad",
            Some(Visibility { visible: false }),
        ),
        (
            "an interned ID no sprite is registered under",
            "ghost",
            Some(Visibility::default()),
        ),
    ] {
        let mut world = world_with_registry();
        if name == "quad" {
            register_sprite(&mut world, name, FilterMode::Nearest);
        }

        let e = world.spawn();
        world.insert(e, Transform::default());
        let sprite = Sprite::new(intern(&mut world, name));
        world.insert(e, sprite);
        if let Some(visibility) = visibility {
            world.insert(e, visibility);
        }

        let batches = extract_sprites_default(&world);
        let total: usize = batches.iter().map(|b| b.instances.len()).sum();
        assert_eq!(total, 0, "{case}");
    }
}

#[test]
fn transform_scale_applies_to_instance_size() {
    let mut world = world_with_registry();
    register_sprite(&mut world, "quad", FilterMode::Nearest);

    let e = world.spawn();
    world.insert(
        e,
        Transform {
            position: Vec2::new(5.0, 7.0),
            rotation: 0.5,
            scale: Vec2::new(2.0, 3.0),
        },
    );
    let sprite = Sprite::new(intern(&mut world, "quad"));
    world.insert(e, sprite);
    world.insert(e, Visibility::default());

    let batches = extract_sprites_default(&world);
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].instances.len(), 1);
    let inst = &batches[0].instances[0];
    assert_eq!(inst.position, [5.0, 7.0]);
    assert_eq!(inst.size, [32.0, 48.0]);
    assert_eq!(inst.rotation, 0.5);
    assert_eq!(inst.color, [255; 4]);
    assert_eq!(inst.uv_min, [0.0, 0.0]);
    assert_eq!(inst.uv_size, [1.0, 1.0]);
}

#[test]
fn z_order_groups_do_not_merge_across_a_lower_z_entry() {
    let mut world = world_with_registry();
    register_sprite(&mut world, "quad", FilterMode::Nearest);
    let quad = intern(&mut world, "quad");

    // Batch map resets between z-order runs.
    for z in [-1, 0, 1] {
        let e = world.spawn();
        world.insert(e, Transform::default());
        world.insert(
            e,
            Sprite {
                asset_id: quad,
                color: [255; 4],
                z_order: z,
                material_id: None,
            },
        );
        world.insert(e, Visibility::default());
    }

    let batches = extract_sprites_default(&world);
    assert_eq!(batches.len(), 3);
    assert!(batches.iter().all(|b| b.instances.len() == 1));
}

#[test]
fn missing_asset_registry_returns_empty() {
    let world = World::new();
    let batches = extract_sprites_default(&world);
    assert!(batches.is_empty());
}

#[test]
fn same_z_order_breaks_ties_by_entity_id() {
    // D-NNN (M25): `GpuDepth` needs a deterministic tie-break for same-z
    // entries so depth-test output reproduces `CpuStable` painter order.
    // Extract must sort primarily by `z_order` and then by `Entity::id()`.
    let mut world = world_with_registry();
    register_sprite(&mut world, "a", FilterMode::Nearest);
    register_sprite(&mut world, "b", FilterMode::Nearest);
    let (a, b) = (intern(&mut world, "a"), intern(&mut world, "b"));

    let e0 = world.spawn();
    world.insert(e0, Transform::default());
    world.insert(
        e0,
        Sprite {
            asset_id: a,
            color: [1, 0, 0, 255],
            z_order: 0,
            material_id: None,
        },
    );
    world.insert(e0, Visibility::default());

    let e1 = world.spawn();
    world.insert(e1, Transform::default());
    world.insert(
        e1,
        Sprite {
            asset_id: b,
            color: [0, 2, 0, 255],
            z_order: 0,
            material_id: None,
        },
    );
    world.insert(e1, Visibility::default());

    let batches = extract_sprites_default(&world);
    // Same atlas + filter -> batched together in painter order. The first
    // instance drawn must carry `e0`'s color because `e0.id() < e1.id()`.
    assert_eq!(batches.len(), 1);
    let instances = &batches[0].instances;
    assert_eq!(instances.len(), 2);
    assert_eq!(instances[0].color, [1, 0, 0, 255]);
    assert_eq!(instances[1].color, [0, 2, 0, 255]);
}

#[test]
fn z_norm_decreases_along_painter_order_for_less_equal_depth_test() {
    // Under `depth_compare = LessEqual` with a 1.0 clear, later-painted
    // fragments must have SMALLER z to pass the test and overwrite earlier
    // overlaps. Extract must emit `z_norm` so painter order (sorted by
    // `(z_order, entity_id)`) produces strictly-decreasing z_norm values,
    // and the last drawn instance reaches 0.0.
    let mut world = world_with_registry();
    register_sprite(&mut world, "quad", FilterMode::Nearest);
    let quad = intern(&mut world, "quad");

    // Spawn three sprites at z = 2, 0, 1 -- order after sort: 0, 1, 2.
    for z in [2, 0, 1] {
        let e = world.spawn();
        world.insert(e, Transform::default());
        world.insert(
            e,
            Sprite {
                asset_id: quad,
                color: [255; 4],
                z_order: z,
                material_id: None,
            },
        );
        world.insert(e, Visibility::default());
    }

    let batches = extract_sprites_default(&world);
    let zs: Vec<f32> = batches
        .iter()
        .flat_map(|b| b.instances.iter().map(|i| i.z_norm))
        .collect();
    assert_eq!(zs.len(), 3);
    // Later-drawn fragments must have strictly smaller z so `LessEqual`
    // accepts them over existing pixels from earlier draws.
    for w in zs.windows(2) {
        assert!(w[0] > w[1], "z_norm not strictly decreasing: {w:?}");
    }
    // Last painted wins → z_norm == 0.0.
    assert!((zs[2] - 0.0).abs() < 1e-6);
    // First painted is furthest back but stays strictly < 1.0 so it never
    // gets clipped by wgpu's [0, 1] NDC-z range.
    assert!(zs[0] < 1.0);
    assert!(zs[0] > 0.0);
}

fn register_lit_sprite(world: &mut World, id: &str) {
    let registry = world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing");
    registry.register_sprite(
        id.to_string(),
        FilterMode::Nearest,
        16,
        16,
        PathBuf::from(format!("test/{id}.png")),
        TextureHandle(7),
        UvRect::FULL,
        Some(PathBuf::from(format!("test/{id}_n.png"))),
        Some(PathBuf::from(format!("test/{id}_e.png"))),
        Some(TextureHandle(7)),
    );
}

#[test]
fn a_batch_is_lit_only_on_a_lit_atlas() {
    for (case, lit) in [("a lit atlas", true), ("no normal or emissive map", false)] {
        let mut world = world_with_registry();
        let name = if lit { "lit_quad" } else { "quad" };
        if lit {
            register_lit_sprite(&mut world, name);
        } else {
            register_sprite(&mut world, name, FilterMode::Nearest);
        }

        let e = world.spawn();
        world.insert(e, Transform::default());
        let sprite = Sprite::new(intern(&mut world, name));
        world.insert(e, sprite);
        world.insert(e, Visibility::default());

        let batches = extract_sprites_default(&world);
        assert_eq!(batches.len(), 1, "{case}");
        assert_eq!(batches[0].lit, lit, "{case}: the batch's lit flag");
        if lit {
            assert!(
                batches[0].material_id.is_none(),
                "{case}: a lit batch carries no material id"
            );
        }
    }
}

fn spawn_visible(world: &mut World, id: &str, position: Vec2, z_order: i32) -> Entity {
    let e = world.spawn();
    world.insert(e, Transform::from_position(position));
    let mut sprite = Sprite::new(intern(world, id));
    sprite.z_order = z_order;
    world.insert(e, sprite);
    world.insert(e, Visibility::default());
    e
}

fn instance_positions(batches: &[tungsten_render::SpriteBatch]) -> Vec<[f32; 2]> {
    batches
        .iter()
        .flat_map(|b| b.instances.iter().map(|i| i.position))
        .collect()
}

#[test]
fn a_parallax_layer_remaps_by_its_factor_and_the_camera() {
    for (case, camera_at, layer, at, want) in [
        (
            "factor 0.25 under a camera at (400, 200)",
            Some(Vec2::new(400.0, 200.0)),
            ParallaxLayer::uniform(0.25),
            Vec2::new(10.0, 20.0),
            [10.0 + 400.0 * 0.75, 20.0 + 200.0 * 0.75],
        ),
        (
            "a world-locked factor of one",
            Some(Vec2::new(900.0, -300.0)),
            ParallaxLayer::new(Vec2::ONE),
            Vec2::new(64.0, 32.0),
            [64.0, 32.0],
        ),
        (
            "no CameraState: identity",
            None,
            ParallaxLayer::uniform(0.0),
            Vec2::new(7.0, 9.0),
            [7.0, 9.0],
        ),
    ] {
        let mut world = world_with_registry();
        register_sprite(&mut world, "quad", FilterMode::Nearest);
        if let Some(position) = camera_at {
            let mut camera = CameraState::new();
            camera.position = position;
            world.insert_resource(camera);
        }

        let e = spawn_visible(&mut world, "quad", at, 0);
        world.insert(e, layer);

        let batches = extract_sprites_default(&world);
        assert_eq!(instance_positions(&batches), vec![want], "{case}");
    }
}

#[test]
fn sprite_without_parallax_is_unchanged_under_camera_motion() {
    // Every instance field, at full `f32` debug precision: a sprite with no
    // `ParallaxLayer` must extract exactly as it did pre-M30 regardless of
    // where the camera sits.
    let build = |camera_position: Vec2| {
        let mut world = world_with_registry();
        register_sprite(&mut world, "quad", FilterMode::Nearest);
        let mut camera = CameraState::new();
        camera.position = camera_position;
        world.insert_resource(camera);
        spawn_visible(&mut world, "quad", Vec2::new(12.0, 34.0), 0);
        let batches = extract_sprites_default(&world);
        batches
            .iter()
            .map(|b| format!("{:?}{:?}{:?}", b.texture, b.filter, b.instances))
            .collect::<Vec<String>>()
    };

    assert_eq!(build(Vec2::ZERO), build(Vec2::new(750.0, -120.0)));
}

#[test]
fn parallax_does_not_change_batch_grouping_or_z_norm() {
    let mut world = world_with_registry();
    register_sprite(&mut world, "quad", FilterMode::Nearest);
    let mut camera = CameraState::new();
    camera.position = Vec2::new(500.0, 500.0);
    world.insert_resource(camera);

    let far = spawn_visible(&mut world, "quad", Vec2::new(0.0, 0.0), -100);
    world.insert(far, ParallaxLayer::uniform(0.1));
    let near = spawn_visible(&mut world, "quad", Vec2::new(0.0, 0.0), -100);
    world.insert(near, ParallaxLayer::uniform(0.9));
    spawn_visible(&mut world, "quad", Vec2::new(0.0, 0.0), 10);

    let batches = extract_sprites_default(&world);
    // Same atlas, filter, material and z-run: the two parallax layers still
    // collapse into one batch, and the z_order 10 sprite opens the next.
    assert_eq!(batches.len(), 2);
    assert_eq!(batches[0].instances.len(), 2);
    assert_eq!(batches[1].instances.len(), 1);

    let z_norms: Vec<f32> = batches
        .iter()
        .flat_map(|b| b.instances.iter().map(|i| i.z_norm))
        .collect();
    assert_eq!(z_norms, vec![2.0 / 3.0, 1.0 / 3.0, 0.0]);
}

// Golden output (2026-10): the default extract was rewritten around reusable
// scratch buffers and a compact sort. `reference_extract` is the extract as it
// stood before, kept so the rewrite is checked against it byte for byte.

/// Byte-at-a-time override hash of the pre-rewrite extract.
fn reference_override_key(block: &UniformOverrideBlock) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for byte in block.to_bytes() {
        byte.hash(&mut hasher);
    }
    hasher.finish()
}

fn reference_extract(world: &World) -> Vec<SpriteBatch> {
    type Key = (u32, FilterMode, Option<MaterialAssetId>, Option<u64>, bool);
    let Some(assets) = world.get_resource::<AssetRegistry>() else {
        return Vec::new();
    };
    let camera_position = world
        .get_resource::<CameraState>()
        .map_or(Vec2::ZERO, |camera| camera.position);

    let mut entries: Vec<_> = world
        .query::<(
            Entity,
            &Transform,
            &Sprite,
            &Visibility,
            Option<&UniformOverrideBlock>,
            Option<&ParallaxLayer>,
        )>()
        .filter_map(|(e, t, s, v, override_block, parallax)| {
            if !v.visible {
                return None;
            }
            let asset = assets.sprite(s.asset_id)?;
            Some((e, t, s, asset, override_block, parallax))
        })
        .collect();
    entries.sort_by(|a, b| {
        a.2.z_order
            .cmp(&b.2.z_order)
            .then_with(|| a.0.id().cmp(&b.0.id()))
    });

    let total = entries.len();
    let mut out: Vec<SpriteBatch> = Vec::new();
    let mut current_z: Option<i32> = None;
    let mut per_key: HashMap<Key, usize> = HashMap::new();
    for (idx_in_order, &(_entity, t, s, asset, override_block, parallax)) in
        entries.iter().enumerate()
    {
        if current_z != Some(s.z_order) {
            per_key.clear();
            current_z = Some(s.z_order);
        }
        let override_hash = override_block.map(reference_override_key);
        let lit = asset.lit_atlas.is_some();
        let effective_material = if lit { None } else { s.material_id };
        let key: Key = (
            asset.atlas.0,
            asset.filter,
            effective_material,
            override_hash,
            lit,
        );
        let batch_idx = if let Some(&i) = per_key.get(&key) {
            i
        } else {
            let i = out.len();
            per_key.insert(key, i);
            let mut batch = SpriteBatch::new(asset.atlas, asset.filter);
            batch.material_id = effective_material;
            batch.uniform_overrides = override_block.copied();
            batch.lit = lit;
            out.push(batch);
            i
        };
        let z_norm = if total > 0 {
            (total as f32 - 1.0 - idx_in_order as f32) / total as f32
        } else {
            0.0
        };
        let position = match parallax {
            Some(layer) => {
                parallax_world_position(t.position, layer.scroll_factor, camera_position)
            }
            None => t.position,
        };
        out[batch_idx].instances.push(SpriteInstance {
            position: [position.x, position.y],
            size: [
                asset.width as f32 * t.scale.x,
                asset.height as f32 * t.scale.y,
            ],
            rotation: t.rotation,
            color: s.color,
            uv_min: asset.uv.min,
            uv_size: [
                asset.uv.max[0] - asset.uv.min[0],
                asset.uv.max[1] - asset.uv.min[1],
            ],
            z_norm,
            _pad: 0.0,
        });
    }
    out
}

fn register_on_page(
    world: &mut World,
    id: &str,
    filter: FilterMode,
    page: u32,
    size: (u32, u32),
    uv: UvRect,
    lit: bool,
) {
    let registry = world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry resource missing");
    registry.register_sprite(
        id.to_string(),
        filter,
        size.0,
        size.1,
        PathBuf::from(format!("test/{id}.png")),
        TextureHandle(page),
        uv,
        lit.then(|| PathBuf::from(format!("test/{id}_n.png"))),
        lit.then(|| PathBuf::from(format!("test/{id}_e.png"))),
        lit.then_some(TextureHandle(page)),
    );
}

const GOLDEN_IDS: [&str; 7] = [
    "page0_a",
    "page0_b",
    "page0_linear",
    "page1",
    "lit",
    "lit_b",
    "unregistered",
];

/// A seeded world for the golden tests: three z layers; unlit sprites on two
/// atlas pages and both filters, lit sprites, materials, three override
/// payloads and parallax layers in every mix; hidden sprites, sprites without
/// `Visibility` and one unregistered ID; and a despawn every fifth spawn, so
/// later entities reuse low IDs and archetype order is not ID order.
fn golden_world(seed: u64, spawns: u32) -> World {
    let mut world = world_with_registry();
    let quarter = |x: f32, y: f32| UvRect {
        min: [x, y],
        max: [x + 0.25, y + 0.5],
    };
    register_on_page(
        &mut world,
        "page0_a",
        FilterMode::Nearest,
        0,
        (16, 16),
        quarter(0.0, 0.0),
        false,
    );
    register_on_page(
        &mut world,
        "page0_b",
        FilterMode::Nearest,
        0,
        (32, 8),
        quarter(0.25, 0.5),
        false,
    );
    register_on_page(
        &mut world,
        "page0_linear",
        FilterMode::Linear,
        0,
        (16, 16),
        quarter(0.5, 0.0),
        false,
    );
    register_on_page(
        &mut world,
        "page1",
        FilterMode::Nearest,
        1,
        (24, 24),
        UvRect::FULL,
        false,
    );
    register_on_page(
        &mut world,
        "lit",
        FilterMode::Nearest,
        7,
        (16, 16),
        quarter(0.0, 0.0),
        true,
    );
    register_on_page(
        &mut world,
        "lit_b",
        FilterMode::Nearest,
        7,
        (16, 32),
        quarter(0.75, 0.5),
        true,
    );
    let mut camera = CameraState::new();
    camera.position = Vec2::new(321.5, -77.25);
    world.insert_resource(camera);

    let golden_ids = GOLDEN_IDS.map(|name| intern(&mut world, name));

    let mut rng = Pcg32::seeded(seed);
    let mut live: Vec<Entity> = Vec::new();
    for index in 0..spawns {
        let e = world.spawn();
        world.insert(
            e,
            Transform {
                position: Vec2::new(rng.next_range(-500.0, 500.0), rng.next_range(-500.0, 500.0)),
                rotation: rng.next_range(-3.0, 3.0),
                scale: Vec2::new(rng.next_range(0.5, 2.5), rng.next_range(0.5, 2.5)),
            },
        );
        let roll = rng.next_u32();
        let id = if roll.is_multiple_of(40) {
            golden_ids[6]
        } else {
            golden_ids[(roll % 6) as usize]
        };
        world.insert(
            e,
            Sprite {
                asset_id: id,
                color: rng.next_u32().to_le_bytes(),
                z_order: [-1, 0, 7][(rng.next_u32() % 3) as usize],
                material_id: match rng.next_u32() % 10 {
                    0 | 1 => Some(MaterialAssetId(0)),
                    2 => Some(MaterialAssetId(1)),
                    _ => None,
                },
            },
        );
        match rng.next_u32() % 30 {
            0 => {}
            1 | 2 => world.insert(e, Visibility { visible: false }),
            _ => world.insert(e, Visibility::default()),
        }
        let payload = rng.next_u32() % 15;
        if payload < 3 {
            let mut block = UniformOverrideBlock::default();
            block.f32s[0] = payload as f32;
            block.vec4[1] = [0.5, payload as f32, 0.0, 1.0];
            world.insert(e, block);
        }
        match rng.next_u32() % 8 {
            0 => world.insert(e, ParallaxLayer::uniform(0.25)),
            1 => world.insert(e, ParallaxLayer::new(Vec2::new(0.5, 1.0))),
            _ => {}
        }
        live.push(e);
        if index % 5 == 4 {
            let victim = live.swap_remove(rng.next_u32() as usize % live.len());
            world.despawn(victim);
        }
    }
    world
}

/// Every field of every batch and instance, in order, as bytes.
fn batch_bytes(batches: &[SpriteBatch]) -> Vec<u8> {
    let mut out = Vec::new();
    for batch in batches {
        out.extend(batch.texture.0.to_le_bytes());
        out.push(match batch.filter {
            FilterMode::Nearest => 0,
            FilterMode::Linear => 1,
        });
        out.extend(batch.material_id.map_or(u32::MAX, |id| id.0).to_le_bytes());
        out.push(u8::from(batch.lit));
        match &batch.uniform_overrides {
            Some(block) => {
                out.push(1);
                out.extend(block.to_bytes());
            }
            None => out.push(0),
        }
        out.extend((batch.instances.len() as u32).to_le_bytes());
        for instance in &batch.instances {
            for value in instance
                .position
                .iter()
                .chain(&instance.size)
                .chain(std::iter::once(&instance.rotation))
                .chain(&instance.uv_min)
                .chain(&instance.uv_size)
                .chain([&instance.z_norm, &instance._pad])
            {
                out.extend(value.to_bits().to_le_bytes());
            }
            out.extend(instance.color);
        }
    }
    out
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[track_caller]
fn assert_same_batches(actual: &[SpriteBatch], expected: &[SpriteBatch], context: &str) {
    assert_eq!(actual.len(), expected.len(), "{context}: batch count");
    for (index, (a, e)) in actual.iter().zip(expected).enumerate() {
        assert_eq!(
            a.instances.len(),
            e.instances.len(),
            "{context}: batch {index} instance count"
        );
        assert!(
            batch_bytes(std::slice::from_ref(a)) == batch_bytes(std::slice::from_ref(e)),
            "{context}: batch {index} differs"
        );
    }
}

#[test]
fn golden_world_covers_every_sprite_kind() {
    let world = golden_world(1, 600);
    let batches = reference_extract(&world);
    let instances: usize = batches.iter().map(|b| b.instances.len()).sum();
    assert!(instances > 300, "{instances} instances");
    assert!(batches.iter().any(|b| b.lit));
    assert!(batches.iter().any(|b| b.material_id.is_some()));
    assert!(batches.iter().any(|b| b.uniform_overrides.is_some()));
    assert!(batches.iter().any(|b| b.filter == FilterMode::Linear));
    assert!(batches.iter().any(|b| b.texture == TextureHandle(1)));
    // Three z layers, each opening its own run of batches.
    assert!(batches.len() >= 3 * 5, "{} batches", batches.len());
}

#[test]
fn default_extract_output_is_pinned() {
    // Counts and digest of the pre-rewrite extract on this world; redo 7.9's
    // lit batches keep their sprites' blocks, which moved the digest from
    // 0x7cec_8f23_3d8b_fd57 and left every batch and instance as it was.
    let world = golden_world(1, 600);
    let batches = extract_sprites_default(&world);
    let instances: usize = batches.iter().map(|b| b.instances.len()).sum();
    assert_eq!(batches.len(), 69);
    assert_eq!(instances, 420);
    assert_eq!(fnv1a(&batch_bytes(&batches)), 0xce55_3b86_48da_bffc);
    assert_eq!(
        fnv1a(&batch_bytes(&reference_extract(&world))),
        0xce55_3b86_48da_bffc
    );
}

#[test]
fn default_extract_matches_reference_on_seeded_worlds() {
    for seed in 1..=12 {
        let world = golden_world(seed, 150 * seed as u32);
        assert_same_batches(
            &extract_sprites_default(&world),
            &reference_extract(&world),
            &format!("seed {seed}"),
        );
    }
}

#[test]
fn sprites_already_in_painter_order_match_reference() {
    // Spawn order is ID order and z never decreases: the sort is skipped.
    let mut world = world_with_registry();
    register_sprite(&mut world, "quad", FilterMode::Nearest);
    register_lit_sprite(&mut world, "lit_quad");
    for index in 0..300 {
        let id = if index % 7 == 0 { "lit_quad" } else { "quad" };
        spawn_visible(&mut world, id, Vec2::new(index as f32, 2.0), index / 100);
    }
    assert_same_batches(
        &extract_sprites_default(&world),
        &reference_extract(&world),
        "sorted world",
    );
}

#[test]
fn painter_order_sorts_like_z_order_then_entity_id() {
    let mut pairs = Vec::new();
    for z in [i32::MIN, -7, -1, 0, 1, 7, i32::MAX] {
        for id in [0, 1, 99, u32::MAX] {
            pairs.push((z, id));
        }
    }
    for a in &pairs {
        for b in &pairs {
            assert_eq!(
                painter_order(a.0, a.1).cmp(&painter_order(b.0, b.1)),
                a.cmp(b),
                "{a:?} against {b:?}"
            );
        }
    }
}

/// Data pointers of the batches' instance vectors, sorted.
fn instance_storage(batches: &[SpriteBatch]) -> Vec<*const SpriteInstance> {
    let mut pointers: Vec<_> = batches.iter().map(|b| b.instances.as_ptr()).collect();
    pointers.sort();
    pointers
}

#[test]
fn scratch_reuses_storage_and_leaves_output_unchanged() {
    let mut world = golden_world(3, 400);
    let expected = reference_extract(&world);
    world.insert_resource(ExtractScratch::default());

    let first = extract_sprites_default(&world);
    assert_same_batches(&first, &expected, "first frame");
    let storage = instance_storage(&first);
    world
        .get_resource::<ExtractScratch>()
        .unwrap()
        .recycle(first);

    // Steady frames: the same output out of the same allocations.
    for frame in 0..3 {
        let batches = extract_sprites_default(&world);
        assert_same_batches(&batches, &expected, &format!("frame {frame}"));
        assert_eq!(instance_storage(&batches), storage, "frame {frame}");
        world
            .get_resource::<ExtractScratch>()
            .unwrap()
            .recycle(batches);
    }

    // A changed world: nothing of the last frame leaks into the next.
    let victims: Vec<Entity> = world
        .query::<(Entity, &Sprite)>()
        .map(|(e, _)| e)
        .filter(|e| e.id() % 3 == 0)
        .collect();
    for victim in victims {
        world.despawn(victim);
    }
    for index in 0..40 {
        spawn_visible(&mut world, "page1", Vec2::new(index as f32, 0.0), -1);
    }
    let changed = extract_sprites_default(&world);
    assert_same_batches(&changed, &reference_extract(&world), "changed world");
}

#[test]
fn nested_extract_falls_back_to_buffers_of_its_own() {
    let mut world = golden_world(2, 200);
    let expected = reference_extract(&world);
    world.insert_resource(ExtractScratch::default());
    let scratch = world.get_resource::<ExtractScratch>().unwrap();
    let held = scratch.0.borrow_mut();
    assert_same_batches(&extract_sprites_default(&world), &expected, "nested");
    drop(held);
    assert_same_batches(&extract_sprites_default(&world), &expected, "after");
}

#[test]
fn instance_pool_hands_out_fitting_vectors_and_drops_the_rest() {
    let mut pool = InstancePool::default();
    for len in [0, 1, 4, 5, 36, 64, 65, 400_000] {
        let instances = pool.take(len);
        assert!(instances.is_empty());
        assert!(instances.capacity() >= len.max(4), "len {len}");
        assert!(instances.capacity() < 2 * len.max(4), "len {len}");
    }

    let batch = |capacity: usize| {
        let mut batch = SpriteBatch::new(TextureHandle(0), FilterMode::Nearest);
        batch.instances = Vec::with_capacity(capacity);
        batch
            .instances
            .push(SpriteInstance::whole([0.0; 2], [1.0; 2], 0.0, [255; 4]));
        batch
    };
    let mut batches = vec![batch(64), batch(100), batch(4_096), batch(0)];
    let big = batches[2].instances.as_ptr();
    pool.refill(&mut batches);
    assert!(batches.is_empty());

    // 100 slots hold 64 instances, not 100: no pooled vector is ever too small.
    let taken = pool.take(100);
    assert!(taken.is_empty() && taken.capacity() >= 128);
    let mut pooled = [pool.take(40).capacity(), pool.take(40).capacity()];
    pooled.sort_unstable();
    assert_eq!(pooled, [64, 100]);
    // The 4,096-slot vector serves its own class and the one below only.
    assert!(pool.take(8).capacity() < 4_096);
    let reused = pool.take(2_000);
    assert_eq!(reused.as_ptr(), big);

    // Vectors a frame leaves in the pool are freed at the next refill.
    let mut batches = vec![batch(64), batch(64)];
    pool.refill(&mut batches);
    let _ = pool.take(64);
    pool.refill(&mut Vec::new());
    assert!(pool.bins.iter().all(Vec::is_empty));
}

#[test]
fn large_shuffled_worlds_match_reference() {
    // Above `RADIX_SORT_MIN` sprites the keys go through the radix sort.
    for seed in [21, 22] {
        let world = golden_world(seed, 6_000);
        let batches = extract_sprites_default(&world);
        let instances: usize = batches.iter().map(|b| b.instances.len()).sum();
        assert!(instances > 2 * RADIX_SORT_MIN, "{instances} instances");
        assert_same_batches(
            &batches,
            &reference_extract(&world),
            &format!("seed {seed}"),
        );
    }
}

#[test]
fn sort_keys_orders_like_a_comparison_sort() {
    let key = |order: u64, record: u32| SortKey {
        order,
        record,
        class: record % 7,
    };
    let mut rng = Pcg32::seeded(5);
    // Orders that vary in the low bytes only, in the z half only, in bytes
    // that are not adjacent, and in every byte; below and above the radix
    // threshold.
    for mask in [
        0x0000_0000_0000_ffff_u64,
        0x00ff_ffff_0000_0000,
        0x8000_00ff_00ff_0f00,
        u64::MAX,
    ] {
        for len in [0usize, 1, 2, RADIX_SORT_MIN - 1, RADIX_SORT_MIN, 5_000] {
            let mut keys: Vec<SortKey> = (0..len)
                .map(|record| {
                    let random = (u64::from(rng.next_u32()) << 32) | u64::from(rng.next_u32());
                    key(random & mask, record as u32)
                })
                .collect();
            // Distinct orders, as painter orders are.
            keys.sort_unstable_by_key(|key| key.order);
            keys.dedup_by_key(|key| key.order);
            let mut expected = keys.clone();
            // Shuffle.
            for index in (1..keys.len()).rev() {
                keys.swap(index, rng.next_u32() as usize % (index + 1));
            }
            let (set_bits, common_bits) = keys.iter().fold((0, u64::MAX), |(set, common), key| {
                (set | key.order, common & key.order)
            });
            sort_keys(&mut keys, &mut Vec::new(), set_bits ^ common_bits);
            expected.sort_unstable_by_key(|key| key.order);
            let pairs = |keys: &[SortKey]| -> Vec<(u64, u32, u32)> {
                keys.iter().map(|k| (k.order, k.record, k.class)).collect()
            };
            assert_eq!(pairs(&keys), pairs(&expected), "mask {mask:#x} len {len}");
        }
    }
}

#[test]
fn the_radix_sort_reads_a_z_range_about_zero_in_one_byte() {
    // A z of -20 to 15 flips the order's sign bit between its two halves,
    // so all four bytes of the z half differ; less the lowest z among the
    // keys they differ in one, and the entity half in the two its IDs span.
    let mut rng = Pcg32::seeded(9);
    let mut keys: Vec<SortKey> = (0..6_000u32)
        .map(|id| SortKey {
            order: painter_order((rng.next_u32() % 36) as i32 - 20, id),
            record: id,
            class: id % 5,
        })
        .collect();
    for index in (1..keys.len()).rev() {
        keys.swap(index, rng.next_u32() as usize % (index + 1));
    }
    let (set_bits, common_bits) = keys.iter().fold((0, u64::MAX), |(set, common), key| {
        (set | key.order, common & key.order)
    });
    let varying = set_bits ^ common_bits;
    let passes = |bits: u64| {
        (0..8)
            .filter(|byte| (bits >> (8 * byte)) as u8 != 0)
            .count()
    };
    assert_eq!(
        passes(varying),
        6,
        "as the orders are: four z bytes, two of the IDs"
    );
    let (bias, planned) = radix_plan(&keys, varying);
    assert_eq!(
        passes(planned),
        3,
        "less the lowest z: one z byte, two of the IDs"
    );
    assert_eq!(bias, painter_order(-20, 0), "the lowest z's half");
    assert!(keys.iter().all(|key| key.order >= bias));

    let mut expected = keys.clone();
    expected.sort_unstable_by_key(|key| key.order);
    sort_keys(&mut keys, &mut Vec::new(), varying);
    let pairs = |keys: &[SortKey]| -> Vec<(u64, u32, u32)> {
        keys.iter().map(|k| (k.order, k.record, k.class)).collect()
    };
    assert_eq!(pairs(&keys), pairs(&expected));

    // One z: no z byte at all. The whole i32 range: all four.
    let flat: Vec<SortKey> = (0..2_000u32)
        .map(|id| SortKey {
            order: painter_order(7, id),
            record: id,
            class: 0,
        })
        .collect();
    assert_eq!(radix_plan(&flat, 0x7ff).1 >> 32, 0);
    let wide = [i32::MIN, 0, i32::MAX].map(|z| SortKey {
        order: painter_order(z, 1),
        record: 0,
        class: 0,
    });
    assert_eq!(radix_plan(&wide, u64::MAX).1 >> 32, u64::from(u32::MAX));
}

/// One texture, one z, spawned in ID order: the whole frame is one batch.
fn single_batch_world(count: u32) -> World {
    let mut world = world_with_registry();
    register_sprite(&mut world, "quad", FilterMode::Nearest);
    for index in 0..count {
        spawn_visible(&mut world, "quad", Vec2::new(index as f32, 1.0), 0);
    }
    world
}

#[test]
fn single_batch_frames_match_reference_as_the_count_changes() {
    let mut world = single_batch_world(500);
    world.insert_resource(ExtractScratch::default());
    let recycle = |world: &World, batches: Vec<SpriteBatch>| {
        world
            .get_resource::<ExtractScratch>()
            .unwrap()
            .recycle(batches);
    };

    // The first frame fills `z_norm` in place; equal counts then reuse what
    // pass 1 wrote, out of the same allocation.
    let first = extract_sprites_default(&world);
    assert_eq!(first.len(), 1);
    assert_same_batches(&first, &reference_extract(&world), "first frame");
    let storage = first[0].instances.as_ptr();
    recycle(&world, first);
    for frame in 0..3 {
        let batches = extract_sprites_default(&world);
        assert_same_batches(
            &batches,
            &reference_extract(&world),
            &format!("frame {frame}"),
        );
        assert_eq!(batches[0].instances.as_ptr(), storage, "frame {frame}");
        recycle(&world, batches);
    }

    // More sprites, fewer sprites, then none: `z_norm` follows the count.
    for index in 0..40 {
        spawn_visible(&mut world, "quad", Vec2::new(index as f32, 9.0), 0);
    }
    let grown = extract_sprites_default(&world);
    assert_same_batches(&grown, &reference_extract(&world), "grown");
    recycle(&world, grown);

    let victims: Vec<Entity> = world
        .query::<(Entity, &Sprite)>()
        .map(|(e, _)| e)
        .filter(|e| e.id() >= 100)
        .collect();
    for victim in victims {
        world.despawn(victim);
    }
    let shrunk = extract_sprites_default(&world);
    assert_same_batches(&shrunk, &reference_extract(&world), "shrunk");
    recycle(&world, shrunk);

    let rest: Vec<Entity> = world.query::<(Entity, &Sprite)>().map(|(e, _)| e).collect();
    for entity in rest {
        world.despawn(entity);
    }
    let empty = extract_sprites_default(&world);
    assert!(empty.is_empty());
    recycle(&world, empty);
    assert!(extract_sprites_default(&world).is_empty());
}

#[test]
fn single_batch_and_split_frames_alternate_cleanly() {
    let mut world = single_batch_world(300);
    register_sprite(&mut world, "other", FilterMode::Linear);
    world.insert_resource(ExtractScratch::default());
    let mut extra = None;
    for frame in 0..6 {
        // Odd frames carry a second class and a second z-run.
        if frame % 2 == 1 {
            extra = Some(spawn_visible(&mut world, "other", Vec2::ZERO, 3));
        } else if let Some(entity) = extra.take() {
            world.despawn(entity);
        }
        let batches = extract_sprites_default(&world);
        assert_eq!(batches.len(), 1 + frame % 2, "frame {frame}");
        assert_same_batches(
            &batches,
            &reference_extract(&world),
            &format!("frame {frame}"),
        );
        world
            .get_resource::<ExtractScratch>()
            .unwrap()
            .recycle(batches);
    }
}

#[test]
fn single_class_out_of_painter_order_still_sorts() {
    // One class and one z, but a despawn and respawn put a low ID last.
    let mut world = single_batch_world(50);
    let first = world
        .query::<(Entity, &Sprite)>()
        .map(|(e, _)| e)
        .next()
        .unwrap();
    world.despawn(first);
    spawn_visible(&mut world, "quad", Vec2::new(-5.0, -5.0), 0);
    let batches = extract_sprites_default(&world);
    assert_eq!(batches.len(), 1);
    assert_same_batches(&batches, &reference_extract(&world), "respawned");
    // One class in order, on two z layers: one batch per z-run.
    let world = {
        let mut world = single_batch_world(20);
        for index in 0..20 {
            spawn_visible(&mut world, "quad", Vec2::new(index as f32, 3.0), 1);
        }
        world
    };
    let batches = extract_sprites_default(&world);
    assert_eq!(batches.len(), 2);
    assert_same_batches(&batches, &reference_extract(&world), "two z-runs");
}

// `D-114`: culling against the view render projects with.

/// A 100 × 100 view at the origin (camera and `WindowSize`) and a 16 × 16
/// quad on page 0.
fn view_world() -> World {
    let mut world = world_with_registry();
    register_sprite(&mut world, "quad", FilterMode::Nearest);
    world.insert_resource(CameraState::new());
    world.insert_resource(WindowSize {
        width: 100,
        height: 100,
    });
    world
}

fn extract_at(world: &World, view: Option<(Vec2, Vec2)>) -> Vec<SpriteBatch> {
    let assets = world.get_resource::<AssetRegistry>().unwrap();
    extract_into(world, assets, view, &mut ExtractBuffers::default(), &mut [])
}

/// The uncull extract's batches less the instances culling drops, and less
/// the batches that leaves empty.
fn uncull_less_culled(world: &World, view: (Vec2, Vec2)) -> Vec<SpriteBatch> {
    let mut batches = extract_at(world, None);
    for batch in &mut batches {
        if batch.material_id.is_none() {
            batch.instances.retain(|i| {
                !outside_view(Vec2::from(i.position), Vec2::from(i.size), i.rotation, view)
            });
        }
    }
    batches.retain(|batch| !batch.instances.is_empty());
    batches
}

fn instance_count(batches: &[SpriteBatch]) -> usize {
    batches.iter().map(|b| b.instances.len()).sum()
}

#[test]
fn culling_keeps_the_uncull_extracts_instances_and_batch_order() {
    // Seeded worlds put culled sprites before, between and after kept ones in
    // every z-run, with lit, material, override and parallax sprites; the
    // larger worlds pass `RADIX_SORT_MIN` keys.
    for seed in 1..=12 {
        let mut world = golden_world(seed, 200 * seed as u32);
        world.insert_resource(WindowSize {
            width: 400,
            height: 300,
        });
        if seed == 12 {
            assert!(world.query::<(Entity, &Sprite)>().count() > RADIX_SORT_MIN);
        }
        let view = view_bounds(&world).unwrap();
        let culled = extract_sprites_default(&world);
        let kept = instance_count(&culled);
        assert!(
            kept > 0 && kept < instance_count(&extract_at(&world, None)),
            "seed {seed}: {kept} kept"
        );
        assert_same_batches(
            &culled,
            &uncull_less_culled(&world, view),
            &format!("seed {seed}"),
        );
    }
}

#[test]
fn culling_with_kept_buffers_matches_as_the_camera_moves() {
    let mut world = golden_world(4, 800);
    world.insert_resource(WindowSize {
        width: 400,
        height: 300,
    });
    world.insert_resource(ExtractScratch::default());
    for frame in 0..4 {
        let view = view_bounds(&world).unwrap();
        let batches = extract_sprites_default(&world);
        assert_same_batches(
            &batches,
            &uncull_less_culled(&world, view),
            &format!("frame {frame}"),
        );
        world
            .get_resource::<ExtractScratch>()
            .unwrap()
            .recycle(batches);
        world.get_resource_mut::<CameraState>().unwrap().position.x -= 150.0;
    }
}

#[test]
fn a_culled_class_opener_keeps_its_batch_ahead() {
    // Same z, in entity order: class A off-screen, class B visible, class A
    // visible. A's batch opened at the culled sprite stays first.
    let mut world = view_world();
    register_on_page(
        &mut world,
        "b",
        FilterMode::Nearest,
        1,
        (16, 16),
        UvRect::FULL,
        false,
    );
    spawn_visible(&mut world, "quad", Vec2::new(-500.0, 10.0), 0);
    spawn_visible(&mut world, "b", Vec2::new(10.0, 10.0), 0);
    spawn_visible(&mut world, "quad", Vec2::new(40.0, 10.0), 0);
    let batches = extract_sprites_default(&world);
    let textures: Vec<u32> = batches.iter().map(|b| b.texture.0).collect();
    assert_eq!(textures, [0, 1], "batch A before batch B");
    assert_eq!(instance_positions(&batches), [[40.0, 10.0], [10.0, 10.0]]);
    let view = view_bounds(&world).unwrap();
    assert_same_batches(&batches, &uncull_less_culled(&world, view), "A, B, A");
}

#[test]
fn a_sprite_wholly_past_an_edge_is_dropped_and_one_reaching_in_is_kept() {
    // The view is (0, 0)–(100, 100); the quad is 16 × 16.
    let cases = [
        (Vec2::new(-16.5, 50.0), false),
        (Vec2::new(-15.0, 50.0), true),
        (Vec2::new(-16.0, 50.0), true),
        (Vec2::new(100.5, 50.0), false),
        (Vec2::new(99.0, 50.0), true),
        (Vec2::new(50.0, -16.5), false),
        (Vec2::new(50.0, -15.0), true),
        (Vec2::new(50.0, 100.5), false),
        (Vec2::new(50.0, 99.0), true),
    ];
    for (position, kept) in cases {
        let mut world = view_world();
        spawn_visible(&mut world, "quad", position, 0);
        assert_eq!(
            instance_count(&extract_sprites_default(&world)),
            usize::from(kept),
            "{position}"
        );
    }
    // A negative scale spans the quad leftward from its position.
    for (x, kept) in [(-1.0, false), (15.0, true)] {
        let mut world = view_world();
        let e = spawn_visible(&mut world, "quad", Vec2::new(x, 50.0), 0);
        world.get_mut::<Transform>(e).unwrap().scale = Vec2::new(-1.0, 1.0);
        assert_eq!(
            instance_count(&extract_sprites_default(&world)),
            usize::from(kept),
            "flipped at {x}"
        );
    }
}

#[test]
fn a_rotated_sprite_whose_corner_reaches_the_view_is_kept() {
    // Turned 45° about its centre (-10, 50), the quad's corner reaches
    // x = 1.3; its unturned box ends at x = -2.
    let mut world = view_world();
    let e = spawn_visible(&mut world, "quad", Vec2::new(-18.0, 42.0), 0);
    world.get_mut::<Transform>(e).unwrap().rotation = std::f32::consts::FRAC_PI_4;
    assert_eq!(instance_count(&extract_sprites_default(&world)), 1);
    // Further out no angle reaches in.
    world.get_mut::<Transform>(e).unwrap().position = Vec2::new(-40.0, 42.0);
    assert_eq!(instance_count(&extract_sprites_default(&world)), 0);
}

#[test]
fn a_parallax_sprite_is_judged_at_its_remapped_position() {
    let mut world = view_world();
    world.get_resource_mut::<CameraState>().unwrap().position = Vec2::new(5_000.0, 0.0);
    let locked = spawn_visible(&mut world, "quad", Vec2::new(10.0, 10.0), 0);
    world.insert(locked, ParallaxLayer::uniform(0.0));
    spawn_visible(&mut world, "quad", Vec2::new(10.0, 10.0), 0);
    let batches = extract_sprites_default(&world);
    assert_eq!(instance_positions(&batches), [[5_010.0, 10.0]]);
}

#[test]
fn camera_zoom_and_rotation_shape_the_culling_view() {
    // Zoom 2 shows (0, 0)–(50, 50).
    let mut world = view_world();
    spawn_visible(&mut world, "quad", Vec2::new(60.0, 10.0), 0);
    assert_eq!(instance_count(&extract_sprites_default(&world)), 1);
    world.get_resource_mut::<CameraState>().unwrap().zoom = 2.0;
    assert_eq!(instance_count(&extract_sprites_default(&world)), 0);

    // A turned camera sees past its unturned box; culling uses the camera's
    // conservative box.
    let mut world = view_world();
    let camera = {
        let camera = world.get_resource_mut::<CameraState>().unwrap();
        camera.rotation = 0.5;
        *camera
    };
    let (min, max) = camera.visible_world_aabb(100.0, 100.0);
    let probe = if min.x < -32.0 {
        Vec2::new(min.x + 1.0, f32::midpoint(min.y, max.y))
    } else {
        Vec2::new(f32::midpoint(min.x, max.x), min.y + 1.0)
    };
    assert!(probe.x + 16.0 < 0.0 || probe.y + 16.0 < 0.0);
    spawn_visible(&mut world, "quad", probe, 0);
    spawn_visible(&mut world, "quad", max + Vec2::ONE, 0);
    assert_eq!(
        instance_positions(&extract_sprites_default(&world)),
        [[probe.x, probe.y]]
    );
}

#[test]
fn an_off_screen_material_sprite_is_kept() {
    let mut world = view_world();
    register_lit_sprite(&mut world, "lit_quad");
    let material = spawn_visible(&mut world, "quad", Vec2::new(-500.0, 10.0), 0);
    world.get_mut::<Sprite>(material).unwrap().material_id = Some(MaterialAssetId(0));
    // Lit wins over a material (`D-061`): this one draws stock and is culled.
    let lit = spawn_visible(&mut world, "lit_quad", Vec2::new(-500.0, 10.0), 0);
    world.get_mut::<Sprite>(lit).unwrap().material_id = Some(MaterialAssetId(0));
    let batches = extract_sprites_default(&world);
    assert_eq!(batches.len(), 1);
    assert_eq!(batches[0].material_id, Some(MaterialAssetId(0)));
    assert_eq!(instance_positions(&batches), [[-500.0, 10.0]]);
}

#[test]
fn single_batch_frames_cull_and_keep_z_norm_as_the_count_changes() {
    // One class on one z in painter order: the single-batch path.
    let mut world = view_world();
    world.insert_resource(ExtractScratch::default());
    let mut last = None;
    for index in 0..60 {
        last = Some(spawn_visible(
            &mut world,
            "quad",
            Vec2::new(index as f32 * 4.0 - 100.0, 10.0),
            0,
        ));
    }
    let view = view_bounds(&world).unwrap();
    for frame in 0..4 {
        let batches = extract_sprites_default(&world);
        assert_eq!(batches.len(), 1, "frame {frame}");
        assert_same_batches(
            &batches,
            &uncull_less_culled(&world, view),
            &format!("frame {frame}"),
        );
        world
            .get_resource::<ExtractScratch>()
            .unwrap()
            .recycle(batches);
        if frame == 1 {
            world.despawn(last.take().unwrap());
        }
    }
    // Every sprite off-screen: no batch at all.
    world.get_resource_mut::<CameraState>().unwrap().position = Vec2::new(10_000.0, 0.0);
    assert!(extract_sprites_default(&world).is_empty());
}

#[test]
fn the_passed_viewport_wins_over_a_pending_window_size() {
    // A windowed resize writes `WindowSize` at once; the surface, and the
    // projection, follow on `Resized`.
    let mut world = view_world();
    world.insert_resource(WindowSize {
        width: 1_280,
        height: 720,
    });
    spawn_visible(&mut world, "quad", Vec2::new(1_500.0, 10.0), 0);
    assert_eq!(instance_count(&extract_sprites_default(&world)), 0);
    world.insert_resource(ExtractScratch::default());
    world
        .get_resource::<ExtractScratch>()
        .unwrap()
        .set_viewport(1_920, 1_080);
    assert_eq!(instance_count(&extract_sprites_default(&world)), 1);
}

#[test]
fn without_a_viewport_or_a_camera_nothing_is_culled() {
    let mut world = view_world();
    spawn_visible(&mut world, "quad", Vec2::new(-500.0, 10.0), 0);
    world.remove_resource::<WindowSize>();
    assert_eq!(
        instance_count(&extract_sprites_default(&world)),
        1,
        "no viewport"
    );
    world.insert_resource(WindowSize {
        width: 100,
        height: 100,
    });
    world.remove_resource::<CameraState>();
    assert_eq!(
        instance_count(&extract_sprites_default(&world)),
        1,
        "no camera"
    );
}

/// Spawns a visible sprite of `id` at the origin, with `material`.
fn spawn_with_material(
    world: &mut World,
    id: SpriteAssetId,
    material: Option<MaterialAssetId>,
) -> Entity {
    let e = world.spawn();
    world.insert(e, Transform::default());
    world.insert(
        e,
        Sprite {
            material_id: material,
            ..Sprite::new(id)
        },
    );
    world.insert(e, Visibility::default());
    e
}

/// Runs three extracts through `world`'s scratch, each checked against the
/// reference extract, and reports after each which warnings had named `id`:
/// `(no asset, lit with a material)`.
fn warned_over_three_extracts(world: &mut World, id: SpriteAssetId) -> Vec<(bool, bool)> {
    world.insert_resource(ExtractScratch::default());
    let expected = reference_extract(world);
    (0..3)
        .map(|frame| {
            let batches = extract_sprites_default(world);
            assert_same_batches(&batches, &expected, &format!("frame {frame}"));
            let scratch = world.get_resource::<ExtractScratch>().unwrap();
            let warned = {
                let warnings = &scratch.0.borrow().warnings;
                (
                    warnings.no_asset.contains(id),
                    warnings.lit_material.contains(id),
                )
            };
            scratch.recycle(batches);
            warned
        })
        .collect()
}

#[test]
fn an_unknown_id_is_flagged_on_its_first_extract_and_draws_what_the_reference_draws() {
    let mut world = golden_world(4, 300);
    let ghost = intern(&mut world, "ghost");
    spawn_with_material(&mut world, ghost, None);
    spawn_with_material(&mut world, ghost, None);
    let page0 = intern(&mut world, "page0_a");

    let ghost_warned = warned_over_three_extracts(&mut world, ghost);
    assert_eq!(ghost_warned, vec![(true, false); 3]);
    let scratch = world.get_resource::<ExtractScratch>().unwrap();
    let warnings = &scratch.0.borrow().warnings;
    assert!(
        !warnings.no_asset.contains(page0),
        "a loaded ID never warns"
    );
}

#[test]
fn a_lit_sprite_with_a_material_is_flagged_on_its_first_extract_and_draws_what_the_reference_draws()
{
    let mut world = golden_world(6, 300);
    register_lit_sprite(&mut world, "lit_glow");
    let lit_glow = intern(&mut world, "lit_glow");
    spawn_with_material(&mut world, lit_glow, Some(MaterialAssetId(1)));
    let page1 = intern(&mut world, "page1");
    spawn_with_material(&mut world, page1, Some(MaterialAssetId(1)));

    let lit_warned = warned_over_three_extracts(&mut world, lit_glow);
    assert_eq!(lit_warned, vec![(false, true); 3]);
    let scratch = world.get_resource::<ExtractScratch>().unwrap();
    let warnings = &scratch.0.borrow().warnings;
    assert!(
        !warnings.lit_material.contains(page1),
        "an unlit sprite's material is its own"
    );
}

#[test]
fn warned_ids_mark_each_id_once() {
    let mut warned = WarnedIds::default();
    let (low, high) = (SpriteAssetId::new(3), SpriteAssetId::new(130));
    assert!(
        warned.first(high),
        "first sight of a high ID grows the bits"
    );
    assert!(warned.first(low));
    assert!(!warned.first(high));
    assert!(!warned.first(low));
    assert!(warned.contains(low) && warned.contains(high));
    assert!(!warned.contains(SpriteAssetId::new(4)));
}

/// One 16 × 16 sprite `id` anchored at `anchor`, drawn by an entity at
/// `transform`: its one instance.
fn anchored_instance(anchor: Option<[f32; 2]>, transform: Transform) -> SpriteInstance {
    let mut world = world_with_registry();
    register_sprite(&mut world, "troll", FilterMode::Nearest);
    world
        .resource_mut::<AssetRegistry>()
        .set_sprite_frame("troll", None, anchor);
    let e = world.spawn();
    world.insert(e, transform);
    let sprite = Sprite::new(intern(&mut world, "troll"));
    world.insert(e, sprite);
    world.insert(e, Visibility { visible: true });
    let batches = extract_sprites_default(&world);
    assert_eq!(batches.len(), 1);
    batches[0].instances[0]
}

/// Where the instance draws the point `local` (in its quad's pixels, the
/// quad turned about its centre as the sprite shader turns it).
fn drawn_at(instance: &SpriteInstance, local: Vec2) -> Vec2 {
    let size = Vec2::from(instance.size);
    let centre = Vec2::from(instance.position) + size * 0.5;
    centre + Vec2::from_angle(instance.rotation).rotate(local - size * 0.5)
}

#[test]
fn an_anchor_draws_its_point_at_the_entity() {
    let at = Vec2::new(100.0, 50.0);
    let instance = anchored_instance(
        Some([8.0, 15.0]),
        Transform {
            position: at,
            scale: Vec2::splat(2.0),
            ..Transform::default()
        },
    );
    // The anchor scales with the sprite: (8, 15) × 2 above-left of the entity.
    assert_eq!(instance.position, [84.0, 20.0]);
    assert_eq!(instance.size, [32.0, 32.0]);
    assert_eq!(drawn_at(&instance, Vec2::new(16.0, 30.0)), at);
}

#[test]
fn an_anchored_sprite_turns_about_its_anchor() {
    let at = Vec2::new(100.0, 50.0);
    let anchor = Vec2::new(8.0, 15.0);
    for rotation in [0.5, std::f32::consts::FRAC_PI_2, 2.0, -1.0] {
        let instance = anchored_instance(
            Some(anchor.into()),
            Transform {
                position: at,
                rotation,
                ..Transform::default()
            },
        );
        assert_eq!(instance.rotation, rotation);
        // The anchor stays on the entity, and the top-left corner turns
        // about it.
        assert!(
            drawn_at(&instance, anchor).distance(at) < 1e-4,
            "{rotation}"
        );
        let corner = at + Vec2::from_angle(rotation).rotate(-anchor);
        assert!(
            drawn_at(&instance, Vec2::ZERO).distance(corner) < 1e-4,
            "{rotation}"
        );
    }
}

#[test]
fn a_sprite_without_an_anchor_draws_as_before() {
    let transform = Transform {
        position: Vec2::new(100.0, 50.0),
        rotation: 0.75,
        scale: Vec2::new(-2.0, 1.5),
    };
    let instance = anchored_instance(None, transform);
    assert_eq!(instance.position, [100.0, 50.0]);
    assert_eq!(instance.size, [-32.0, 24.0]);
    assert_eq!(instance.rotation, 0.75);
}

/// One 16 × 16 sprite anchored at `anchor`, drawn by an entity at
/// `transform` with `flip` (no `SpriteFlip` for `None`): its one instance.
fn flipped_instance(
    anchor: Option<[f32; 2]>,
    transform: Transform,
    flip: Option<bool>,
) -> SpriteInstance {
    let mut world = world_with_registry();
    register_sprite(&mut world, "troll", FilterMode::Nearest);
    world
        .resource_mut::<AssetRegistry>()
        .set_sprite_frame("troll", None, anchor);
    let e = spawn_visible(&mut world, "troll", transform.position, 0);
    world.insert(e, transform);
    if let Some(flip) = flip {
        world.insert(e, tungsten_core::components::SpriteFlip(flip));
    }
    let batches = extract_sprites_default(&world);
    assert_eq!(batches.len(), 1);
    batches[0].instances[0]
}

#[test]
fn a_flipped_sprite_mirrors_about_its_anchor() {
    let at = Vec2::new(100.0, 50.0);
    let transform = Transform {
        position: at,
        scale: Vec2::splat(2.0),
        ..Transform::default()
    };
    let unflipped = flipped_instance(Some([4.0, 15.0]), transform, Some(false));
    assert_eq!(unflipped.position, [92.0, 20.0]);
    assert_eq!(
        (unflipped.uv_min, unflipped.uv_size),
        ([0.0, 0.0], [1.0, 1.0])
    );
    // The mirrored image puts the anchor's texel at x = (16 − 4) × 2 of the
    // quad, and that point lands on the entity.
    let flipped = flipped_instance(Some([4.0, 15.0]), transform, Some(true));
    assert_eq!(flipped.position, [76.0, 20.0]);
    assert_eq!(flipped.size, [32.0, 32.0]);
    assert_eq!((flipped.uv_min, flipped.uv_size), ([1.0, 0.0], [-1.0, 1.0]));
    assert_eq!(drawn_at(&flipped, Vec2::new(24.0, 30.0)), at);
    // Turned, it turns about the mirrored anchor, which stays on the entity.
    for rotation in [0.5, std::f32::consts::FRAC_PI_2, -2.0] {
        let turned = flipped_instance(
            Some([4.0, 15.0]),
            Transform {
                rotation,
                ..transform
            },
            Some(true),
        );
        assert!(
            drawn_at(&turned, Vec2::new(24.0, 30.0)).distance(at) < 1e-4,
            "{rotation}"
        );
    }
}

#[test]
fn a_flipped_sprite_without_an_anchor_keeps_its_box() {
    let transform = Transform {
        position: Vec2::new(100.0, 50.0),
        rotation: 0.75,
        scale: Vec2::new(2.0, 1.5),
    };
    let plain = flipped_instance(None, transform, None);
    let flipped = flipped_instance(None, transform, Some(true));
    assert_eq!(
        (flipped.position, flipped.size, flipped.rotation),
        (plain.position, plain.size, plain.rotation)
    );
    assert_eq!((flipped.uv_min, flipped.uv_size), ([1.0, 0.0], [-1.0, 1.0]));
    // An unflipped `SpriteFlip` draws as no flip at all.
    let unflipped = flipped_instance(None, transform, Some(false));
    assert_eq!(
        format!("{unflipped:?}"),
        format!("{plain:?}"),
        "SpriteFlip(false)"
    );
}

#[test]
fn an_unlit_sprite_draws_on_the_stock_pipeline() {
    let mut world = world_with_registry();
    register_lit_sprite(&mut world, "lit_quad");
    let lit = spawn_visible(&mut world, "lit_quad", Vec2::ZERO, 0);
    let unlit = spawn_visible(&mut world, "lit_quad", Vec2::new(40.0, 0.0), 1);
    world.insert(unlit, tungsten_core::components::Unlit);
    let batches = extract_sprites_default(&world);
    assert_eq!(batches.len(), 2);
    assert!(batches[0].lit, "{lit:?} keeps its maps");
    assert!(!batches[1].lit, "the unlit one draws on the stock pipeline");
    // The albedo page is the one the stock pool holds under the same handle.
    assert_eq!(batches[1].texture, TextureHandle(7));
    assert_eq!(batches[1].instances[0].position, [40.0, 0.0]);
}

#[test]
fn a_lit_sprite_keeps_its_flash_block() {
    let mut world = world_with_registry();
    register_lit_sprite(&mut world, "lit_quad");
    let block = UniformOverrideBlock::from_slots(
        [[1.0, 1.0, 1.0, 1.0], [0.0; 4], [0.0; 4], [0.0; 4]],
        [0.5, 0.0, 0.0, 0.0],
        [0; 4],
    );
    let flashing = spawn_visible(&mut world, "lit_quad", Vec2::ZERO, 0);
    world.insert(flashing, block);
    // The kit's flash also sets its material, which a lit sprite never runs.
    world.get_mut::<Sprite>(flashing).unwrap().material_id = Some(MaterialAssetId(3));
    spawn_visible(&mut world, "lit_quad", Vec2::new(40.0, 0.0), 1);
    let batches = extract_sprites_default(&world);
    assert_eq!(batches.len(), 2);
    assert!(batches[0].lit && batches[1].lit);
    assert_eq!(batches[0].material_id, None);
    assert_eq!(
        batches[0].uniform_overrides.map(|b| b.to_bytes()),
        Some(block.to_bytes())
    );
    assert!(batches[1].uniform_overrides.is_none(), "no block, no flash");
}

/// Registers `id`, `width` × `height` on page `page` with `uv`, lit when
/// `lit`: its asset.
fn helper_asset(
    world: &mut World,
    id: &str,
    page: u32,
    (width, height): (u32, u32),
    uv: UvRect,
    lit: bool,
) -> tungsten_core::SpriteAsset {
    let registry = world.resource_mut::<AssetRegistry>();
    registry.register_sprite(
        id.to_string(),
        FilterMode::Nearest,
        width,
        height,
        PathBuf::from(format!("test/{id}.png")),
        TextureHandle(page),
        uv,
        lit.then(|| PathBuf::from(format!("test/{id}_n.png"))),
        None,
        lit.then_some(TextureHandle(page)),
    );
    registry.get_sprite(id).unwrap().clone()
}

#[test]
fn sprite_instance_takes_the_assets_uvs() {
    let mut world = world_with_registry();
    let uv = UvRect {
        min: [0.25, 0.5],
        max: [0.5, 1.0],
    };
    let asset = helper_asset(&mut world, "gem", 2, (16, 16), uv, false);
    let instance = sprite_instance(
        &asset,
        Vec2::new(10.0, 20.0),
        Vec2::new(32.0, 8.0),
        0.5,
        [1, 2, 3, 4],
        0.25,
    );
    assert_eq!(instance.uv_min, [0.25, 0.5]);
    assert_eq!(instance.uv_size, [0.25, 0.5]);
    assert_eq!(
        (instance.position, instance.size, instance.rotation),
        ([10.0, 20.0], [32.0, 8.0], 0.5)
    );
    assert_eq!((instance.color, instance.z_norm), ([1, 2, 3, 4], 0.25));
}

#[test]
fn batches_join_like_drawn_instances() {
    let mut world = world_with_registry();
    let a = helper_asset(&mut world, "a", 0, (16, 16), UvRect::FULL, false);
    let b = helper_asset(&mut world, "b", 1, (16, 16), UvRect::FULL, false);
    let lit = helper_asset(&mut world, "lit", 0, (16, 16), UvRect::FULL, true);
    let mut batches = Batches::new();
    for asset in [&a, &a, &a, &b, &a, &lit, &lit] {
        batches.push(
            asset,
            sprite_instance(asset, Vec2::ZERO, Vec2::ONE, 0.0, [255; 4], 0.0),
        );
    }
    let drawn: Vec<(u32, bool, usize)> = batches
        .into_batches()
        .iter()
        .map(|batch| (batch.texture.0, batch.lit, batch.instances.len()))
        .collect();
    // Push order kept: a page change opens a batch, as a change of lighting
    // on the same page does.
    assert_eq!(
        drawn,
        [(0, false, 3), (1, false, 1), (0, false, 1), (0, true, 2)]
    );
}

#[test]
fn view_box_is_the_default_extracts_cull_box() {
    let mut world = world_with_registry();
    assert_eq!(view_box(&world), None, "no camera, no size: nothing culls");
    register_sprite(&mut world, "quad", FilterMode::Nearest);
    let mut camera = CameraState::new();
    camera.position = Vec2::new(100.0, 50.0);
    world.insert_resource(camera);
    world.insert_resource(WindowSize {
        width: 320,
        height: 240,
    });
    let (min, max) = view_box(&world).unwrap();
    assert_eq!((min, max), camera.visible_world_aabb(320.0, 240.0));
    // A 16 px sprite just past the box's right edge is culled; one touching
    // it is kept.
    spawn_visible(&mut world, "quad", Vec2::new(max.x + 0.5, min.y), 0);
    spawn_visible(&mut world, "quad", Vec2::new(max.x - 16.0, min.y), 0);
    let positions = instance_positions(&extract_sprites_default(&world));
    assert_eq!(positions, [[max.x - 16.0, min.y]]);
}

#[test]
fn a_segment_is_a_turned_flat_quad() {
    let segment = SpriteInstance::segment([0.0, 0.0], [30.0, 40.0], 4.0, [9, 8, 7, 6], 0.5);
    // A width longer than the 50 px span, centred on the midpoint.
    assert_eq!(segment.size, [54.0, 4.0]);
    assert_eq!(segment.position, [15.0 - 27.0, 20.0 - 2.0]);
    assert!((segment.rotation - 40f32.atan2(30.0)).abs() < 1e-6);
    assert_eq!((segment.uv_min, segment.uv_size), ([0.0, 0.0], [1.0, 1.0]));
    assert_eq!((segment.color, segment.z_norm), ([9, 8, 7, 6], 0.5));
    let flat = SpriteInstance::flat([1.0, 2.0], [3.0, 4.0], 0.0, [5; 4], 0.75);
    assert_eq!(
        (flat.position, flat.size, flat.uv_size, flat.z_norm),
        ([1.0, 2.0], [3.0, 4.0], [1.0, 1.0], 0.75)
    );
}

#[test]
fn a_beam_tiles_its_sprite_and_cuts_the_last() {
    let mut world = world_with_registry();
    // 16 × 8 at a width of 8: tiles 16 long.
    let asset = helper_asset(&mut world, "ray", 3, (16, 8), UvRect::FULL, false);
    let laid = |offset: f32| {
        let mut batches = Batches::new();
        beam(
            &mut batches,
            &asset,
            Vec2::new(0.0, 10.0),
            Vec2::new(40.0, 10.0),
            8.0,
            offset,
            [255; 4],
            0.0,
        );
        let batches = batches.into_batches();
        assert_eq!(batches.len(), 1, "one page, one batch");
        batches[0]
            .instances
            .iter()
            .map(|tile| {
                (
                    tile.position[0],
                    tile.size[0],
                    tile.uv_min[0],
                    tile.uv_size[0],
                )
            })
            .collect::<Vec<_>>()
    };
    // Two whole tiles, the last cut to half its length and its UV.
    assert_eq!(
        laid(0.0),
        [
            (0.0, 16.0, 0.0, 1.0),
            (16.0, 16.0, 0.0, 1.0),
            (32.0, 8.0, 0.0, 0.5)
        ]
    );
    // Moved 4 px toward the end: the first cut from its start, the last
    // from its end.
    assert_eq!(
        laid(4.0),
        [
            (0.0, 4.0, 0.75, 0.25),
            (4.0, 16.0, 0.0, 1.0),
            (20.0, 16.0, 0.0, 1.0),
            (36.0, 4.0, 0.0, 0.25),
        ]
    );
    let mut nothing = Batches::new();
    beam(
        &mut nothing,
        &asset,
        Vec2::ZERO,
        Vec2::ZERO,
        8.0,
        0.0,
        [255; 4],
        0.0,
    );
    assert!(nothing.into_batches().is_empty(), "a point lays nothing");
}

#[test]
fn sprite_point_lands_where_the_extract_draws_it() {
    let tip = [12.0, 3.0];
    for (anchor, rotation, flip) in [
        (Some([8.0, 15.0]), 0.0, false),
        (None, 0.0, false),
        (Some([4.0, 15.0]), 0.0, true),
        (Some([8.0, 15.0]), 0.7, false),
        (None, 0.7, true),
    ] {
        let mut world = world_with_registry();
        register_sprite(&mut world, "keg", FilterMode::Nearest);
        let registry = world.resource_mut::<AssetRegistry>();
        registry.set_sprite_frame("keg", None, anchor);
        registry.set_sprite_points("keg", [("tip".to_string(), tip)].into());
        let transform = Transform {
            position: Vec2::new(100.0, 50.0),
            rotation,
            scale: Vec2::splat(2.0),
        };
        let e = spawn_visible(&mut world, "keg", transform.position, 0);
        world.insert(e, transform);
        world.insert(e, tungsten_core::components::SpriteFlip(flip));
        let batches = extract_sprites_default(&world);
        let instance = batches[0].instances[0];
        // The tip in the quad's pixels: the image is mirrored when flipped.
        let local = Vec2::new(if flip { 16.0 - tip[0] } else { tip[0] }, tip[1]) * 2.0;
        let drawn = drawn_at(&instance, local);
        let point = tungsten_core::sprite_point(&world, e, "tip").unwrap();
        assert!(
            point.distance(drawn) < 1e-4,
            "{anchor:?} {rotation} {flip}: {point} against the quad's {drawn}"
        );
    }
}

// 7.14's C6: an archetype with no override block and no flip takes pass 1's
// plain loop, which keeps what a sprite ID and material resolve to while the
// next row names the same pair. `ExtractBuffers::general_only` runs the
// general loop over every archetype, the path as it stood, as the reference.

/// Sprite IDs of the mixed worlds: unlit on two pages and both filters, two
/// lit, one that `extras` anchors, and one no registry holds.
const MIXED_IDS: [&str; 8] = [
    "mixed_page0",
    "mixed_page0_wide",
    "mixed_linear",
    "mixed_page1",
    "mixed_lit",
    "mixed_lit_tall",
    "mixed_anchored",
    "mixed_missing",
];

/// Uniform below `n`.
fn pick(rng: &mut Pcg32, n: u32) -> u32 {
    rng.next_u32() % n
}

/// A seeded world laid down in runs of rows, each run one archetype and one
/// pattern of IDs and materials, so the pattern sits row after row in that
/// archetype: one ID repeating, two alternating, a miss between kept rows, a
/// material changing under one ID, a lit sprite carrying a material after a
/// kept one, and anything at all. Runs take parallax layers and override
/// blocks, and with `extras` what the pre-rewrite reference never drew: an
/// anchored ID, `Unlit` and `SpriteFlip`. Rows are hidden, turned and
/// unturned; a camera and a 400 × 300 window cull a share of them.
fn mixed_world(seed: u64, runs: u32, extras: bool) -> World {
    use tungsten_core::components::{SpriteFlip, Unlit};
    let mut world = world_with_registry();
    let quarter = |x: f32, y: f32| UvRect {
        min: [x, y],
        max: [x + 0.25, y + 0.5],
    };
    for (id, filter, page, size, uv) in [
        (
            MIXED_IDS[0],
            FilterMode::Nearest,
            0,
            (16, 16),
            quarter(0.0, 0.0),
        ),
        (
            MIXED_IDS[1],
            FilterMode::Nearest,
            0,
            (32, 8),
            quarter(0.25, 0.5),
        ),
        (
            MIXED_IDS[2],
            FilterMode::Linear,
            0,
            (16, 16),
            quarter(0.5, 0.0),
        ),
        (MIXED_IDS[3], FilterMode::Nearest, 1, (24, 24), UvRect::FULL),
        (
            MIXED_IDS[6],
            FilterMode::Nearest,
            1,
            (16, 16),
            quarter(0.5, 0.5),
        ),
    ] {
        register_on_page(&mut world, id, filter, page, size, uv, false);
    }
    for (id, size, uv) in [
        (MIXED_IDS[4], (16, 16), quarter(0.0, 0.0)),
        (MIXED_IDS[5], (16, 32), quarter(0.75, 0.5)),
    ] {
        register_on_page(&mut world, id, FilterMode::Nearest, 7, size, uv, true);
    }
    if extras {
        world.resource_mut::<AssetRegistry>().set_sprite_frame(
            MIXED_IDS[6],
            None,
            Some([4.0, 15.0]),
        );
    }
    let mut camera = CameraState::new();
    camera.position = Vec2::new(60.0, -40.0);
    world.insert_resource(camera);
    world.insert_resource(WindowSize {
        width: 400,
        height: 300,
    });
    let ids = MIXED_IDS.map(|name| intern(&mut world, name));
    let (lit, missing) = (ids[4], ids[7]);

    let mut rng = Pcg32::seeded(seed);
    let mut live: Vec<Entity> = Vec::new();
    for run in 0..runs {
        let parallax = pick(&mut rng, 4) == 0;
        let block = pick(&mut rng, 5) == 0;
        let flip = extras && pick(&mut rng, 5) == 0;
        let unlit = extras && pick(&mut rng, 4) == 0;
        let pattern = pick(&mut rng, 6);
        let (a, b) = (
            ids[pick(&mut rng, 7) as usize],
            ids[pick(&mut rng, 7) as usize],
        );
        let material = Some(MaterialAssetId(pick(&mut rng, 2)));
        let run_z = [-1, 0, 7][pick(&mut rng, 3) as usize];
        for row in 0..2 + pick(&mut rng, 9) {
            let (asset_id, material_id) = match pattern {
                0 => (a, None),
                1 => (if row % 2 == 0 { a } else { b }, None),
                2 => (if row % 3 == 1 { missing } else { a }, None),
                3 => (a, if row % 2 == 0 { None } else { material }),
                4 => (lit, if row == 0 { None } else { material }),
                _ => (
                    ids[pick(&mut rng, 8) as usize],
                    [None, None, material][pick(&mut rng, 3) as usize],
                ),
            };
            let e = world.spawn();
            world.insert(
                e,
                Transform {
                    position: Vec2::new(
                        rng.next_range(-500.0, 500.0),
                        rng.next_range(-500.0, 500.0),
                    ),
                    rotation: if pick(&mut rng, 2) == 0 {
                        0.0
                    } else {
                        rng.next_range(-3.0, 3.0)
                    },
                    scale: Vec2::new(rng.next_range(0.5, 2.5), rng.next_range(0.5, 2.5)),
                },
            );
            world.insert(
                e,
                Sprite {
                    asset_id,
                    color: rng.next_u32().to_le_bytes(),
                    z_order: if pattern == 5 {
                        [-1, 0, 7][pick(&mut rng, 3) as usize]
                    } else {
                        run_z
                    },
                    material_id,
                },
            );
            world.insert(
                e,
                Visibility {
                    visible: pick(&mut rng, 8) != 0,
                },
            );
            if parallax {
                world.insert(e, ParallaxLayer::new(Vec2::new(0.5, 1.0)));
            }
            if block {
                let mut payload = UniformOverrideBlock::default();
                payload.f32s[0] = (run % 3) as f32;
                world.insert(e, payload);
            }
            if flip {
                world.insert(e, SpriteFlip(pick(&mut rng, 2) == 0));
            }
            if unlit {
                world.insert(e, Unlit);
            }
            live.push(e);
        }
        if run % 4 == 3 {
            let victim = live.swap_remove(rng.next_u32() as usize % live.len());
            world.despawn(victim);
        }
    }
    world
}

/// The sprite IDs `warned` has named, by index.
fn flagged(warned: &WarnedIds) -> Vec<u32> {
    (0..warned.0.len() as u32 * 64)
        .filter(|&index| warned.contains(SpriteAssetId::new(index)))
        .collect()
}

#[test]
fn plain_archetypes_extract_as_the_general_loop_does() {
    use tungsten_core::components::SpriteFlip;
    // Each world through the plain loop and through the general loop alone,
    // unculled and culled, two frames on each set of buffers: every batch
    // byte and every warned ID equal, and equal to the pre-rewrite reference
    // where it draws the same sprites (no extras, no cull).
    let (mut missed, mut lit_with_material, mut culled_some) = (false, false, false);
    for extras in [false, true] {
        for seed in 1..=10u64 {
            let world = mixed_world(seed, 60 + 20 * seed as u32, extras);
            let general = world
                .query::<(
                    Entity,
                    &Sprite,
                    Option<&UniformOverrideBlock>,
                    Option<&SpriteFlip>,
                )>()
                .filter(|(.., block, flip)| block.is_some() || flip.is_some())
                .count();
            let sprites = world.query::<(Entity, &Sprite)>().count();
            assert!(
                general > 20 && sprites - general > 100,
                "seed {seed}: {general} of {sprites} sprites in general archetypes"
            );
            let assets = world.resource::<AssetRegistry>();
            for view in [None, view_bounds(&world)] {
                let context = format!("seed {seed}, extras {extras}, culled {}", view.is_some());
                let mut plain = ExtractBuffers::default();
                let mut reference = ExtractBuffers {
                    general_only: true,
                    ..ExtractBuffers::default()
                };
                for frame in 0..2 {
                    let batches = extract_into(&world, assets, view, &mut plain, &mut []);
                    let expected = extract_into(&world, assets, view, &mut reference, &mut []);
                    assert_same_batches(&batches, &expected, &format!("{context}, frame {frame}"));
                    if !extras && view.is_none() {
                        assert_same_batches(&batches, &reference_extract(&world), &context);
                    }
                    if view.is_some() {
                        let all = extract_into(
                            &world,
                            assets,
                            None,
                            &mut ExtractBuffers::default(),
                            &mut [],
                        );
                        culled_some |= instance_count(&batches) < instance_count(&all);
                    }
                }
                let warned = |buffers: &ExtractBuffers| {
                    (
                        flagged(&buffers.warnings.no_asset),
                        flagged(&buffers.warnings.lit_material),
                    )
                };
                assert_eq!(warned(&plain), warned(&reference), "{context}: warned IDs");
                missed |= !warned(&plain).0.is_empty();
                lit_with_material |= !warned(&plain).1.is_empty();
            }
        }
    }
    assert!(missed && lit_with_material && culled_some);

    // The extract as it stood before the plain loop (at `63c4fa78`), on three
    // worlds with every extra: batches, instances and digest, unculled and
    // culled.
    let pinned: [[(usize, usize, u64); 2]; 3] = [
        [
            (56, 401, 0xdac7_e262_1e67_752a),
            (41, 123, 0xae2e_7680_886d_1546),
        ],
        [
            (47, 323, 0x0f18_8528_e422_9913),
            (33, 91, 0x8f8e_4bae_065c_5410),
        ],
        [
            (50, 413, 0xee2b_589c_83f6_fc6d),
            (39, 106, 0xbceb_357a_9d7a_1130),
        ],
    ];
    for (seed, pins) in (1..).zip(pinned) {
        let world = mixed_world(seed, 80, true);
        let assets = world.resource::<AssetRegistry>();
        for (view, pin) in [None, view_bounds(&world)].into_iter().zip(pins) {
            let mut buffers = ExtractBuffers::default();
            let batches = extract_into(&world, assets, view, &mut buffers, &mut []);
            assert_eq!(
                (
                    batches.len(),
                    instance_count(&batches),
                    fnv1a(&batch_bytes(&batches))
                ),
                pin,
                "seed {seed}, culled {}",
                view.is_some()
            );
            assert_eq!(flagged(&buffers.warnings.no_asset), [7], "seed {seed}");
        }
    }
}

// 7.14's C6, the keyless frame (`D-294`): the frame after a one-batch frame
// writes no key a kept sprite. `ExtractBuffers::keyed_only` starts every
// frame keyed, the path as it stood, as the reference beside the pre-rewrite
// extract.

/// `(restarts, keyless frames)` of `world`'s kept buffers so far.
fn keyless_counts(world: &World) -> (u32, u32) {
    let scratch = world.get_resource::<ExtractScratch>().unwrap();
    let buffers = scratch.0.borrow();
    (buffers.restarts, buffers.keyless_frames)
}

/// Buffers that start every frame keyed.
fn keyed_buffers() -> ExtractBuffers {
    ExtractBuffers {
        keyed_only: true,
        ..ExtractBuffers::default()
    }
}

/// The pre-rewrite reference's batches less the instances `view` culls, and
/// less the batches that leaves empty.
fn reference_less_culled(world: &World, view: Option<(Vec2, Vec2)>) -> Vec<SpriteBatch> {
    let mut batches = reference_extract(world);
    if let Some(view) = view {
        for batch in &mut batches {
            if batch.material_id.is_none() {
                batch.instances.retain(|i| {
                    !outside_view(Vec2::from(i.position), Vec2::from(i.size), i.rotation, view)
                });
            }
        }
        batches.retain(|batch| !batch.instances.is_empty());
    }
    batches
}

/// One frame of `world` through its kept scratch, then recycled: its batches
/// equal to the same frame's through `keyed` and to the reference extract's
/// less what the view culls, with at most one restart. Returns whether it
/// `(restarted, ended keyless)`.
#[track_caller]
fn keyless_frame(world: &World, keyed: &mut ExtractBuffers, context: &str) -> (bool, bool) {
    let before = keyless_counts(world);
    let batches = extract_sprites_default(world);
    let after = keyless_counts(world);
    let assets = world.resource::<AssetRegistry>();
    let view = view_bounds(world);
    let expected = extract_into(world, assets, view, keyed, &mut []);
    assert_same_batches(&batches, &expected, &format!("{context}, the keyed frame"));
    assert_same_batches(
        &batches,
        &reference_less_culled(world, view),
        &format!("{context}, the reference"),
    );
    world
        .get_resource::<ExtractScratch>()
        .unwrap()
        .recycle(batches);
    assert!(after.0 - before.0 <= 1, "{context}: restarted twice");
    (after.0 > before.0, after.1 > before.1)
}

#[test]
fn keyless_frames_match_the_reference_as_a_frame_changes() {
    // One class on one z in ID order, so most frames run keyless, while the
    // count grows and shrinks, the camera culls another share, and now and
    // then a row breaks the one batch for a few frames: a second class, or
    // another `z_order` below or above the rest, at the first row, a middle
    // one or the last.
    let (mut keyless, mut restarts, mut culled_keyless) = (0u32, 0u32, 0u32);
    for seed in 1..=6u64 {
        let mut rng = Pcg32::seeded(seed);
        let mut world = view_world();
        register_sprite(&mut world, "other", FilterMode::Linear);
        world.insert_resource(ExtractScratch::default());
        let other = intern(&mut world, "other");
        let spawn = |world: &mut World, rng: &mut Pcg32| {
            let at = Vec2::new(rng.next_range(-150.0, 150.0), rng.next_range(-150.0, 150.0));
            spawn_visible(world, "quad", at, 0)
        };
        let mut rows: Vec<Entity> = (0..40 + pick(&mut rng, 200))
            .map(|_| spawn(&mut world, &mut rng))
            .collect();
        let mut keyed = keyed_buffers();
        // The row that breaks the one batch, the frames it stays and the
        // sprite it goes back to.
        let mut intruder: Option<(Entity, u32, Sprite)> = None;
        for frame in 0..400 {
            if let Some((entity, left, sprite)) = intruder.take() {
                if left == 0 {
                    *world.get_mut::<Sprite>(entity).unwrap() = sprite;
                } else {
                    intruder = Some((entity, left - 1, sprite));
                }
            }
            let place = |rng: &mut Pcg32, rows: &[Entity]| {
                rows[[0, rows.len() / 2, rows.len() - 1][pick(rng, 3) as usize]]
            };
            // A frame in four is steady and an intruder comes one frame in
            // twelve; the hold after its restart is sixty, so about a frame
            // in six ends keyless.
            match pick(&mut rng, 48) {
                12..=23 => {
                    // Hidden or shown again: the count moves, the order holds.
                    for _ in 0..=pick(&mut rng, 8) {
                        let entity = rows[pick(&mut rng, rows.len() as u32) as usize];
                        let visibility = world.get_mut::<Visibility>(entity).unwrap();
                        visibility.visible = !visibility.visible;
                    }
                }
                24..=31 => {
                    // Fresh IDs behind the rest: still in painter order.
                    for _ in 0..=pick(&mut rng, 10) {
                        rows.push(spawn(&mut world, &mut rng));
                    }
                }
                32..=43 => {
                    world.get_resource_mut::<CameraState>().unwrap().position =
                        Vec2::new(rng.next_range(-120.0, 120.0), rng.next_range(-120.0, 120.0));
                }
                44 | 45 if intruder.is_none() => {
                    let entity = place(&mut rng, &rows);
                    let sprite = *world.get::<Sprite>(entity).unwrap();
                    world.get_mut::<Sprite>(entity).unwrap().asset_id = other;
                    intruder = Some((entity, pick(&mut rng, 3), sprite));
                }
                46 | 47 if intruder.is_none() => {
                    let entity = place(&mut rng, &rows);
                    let sprite = *world.get::<Sprite>(entity).unwrap();
                    world.get_mut::<Sprite>(entity).unwrap().z_order =
                        [-1, 1][pick(&mut rng, 2) as usize];
                    intruder = Some((entity, pick(&mut rng, 3), sprite));
                }
                _ => {}
            }
            let context = format!("seed {seed}, frame {frame}");
            let (restarted, ended_keyless) = keyless_frame(&world, &mut keyed, &context);
            restarts += u32::from(restarted);
            keyless += u32::from(ended_keyless);
            if ended_keyless {
                let view = view_bounds(&world).unwrap();
                let drawn = instance_count(&reference_less_culled(&world, Some(view)));
                culled_keyless += u32::from(drawn < instance_count(&reference_extract(&world)));
            }
        }
        // A low ID respawned behind the rest: one class on one z, out of
        // painter order from here on.
        let first = rows.swap_remove(0);
        world.despawn(first);
        rows.push(spawn(&mut world, &mut rng));
        for frame in 400..404 {
            keyless_frame(&world, &mut keyed, &format!("seed {seed}, frame {frame}"));
        }
    }
    assert!(
        keyless > 300 && restarts >= 20 && culled_keyless > 300,
        "{keyless} keyless frames, {culled_keyless} of them culling, {restarts} restarts"
    );
}

#[test]
fn a_keyless_frame_takes_the_last_frames_vector() {
    let mut world = single_batch_world(500);
    world.insert_resource(ExtractScratch::default());
    let recycle = |world: &World, batches: Vec<SpriteBatch>| {
        world
            .get_resource::<ExtractScratch>()
            .unwrap()
            .recycle(batches);
    };
    // The first frame is keyed: no frame before it ended as one batch.
    let first = extract_sprites_default(&world);
    let storage = first[0].instances.as_ptr();
    recycle(&world, first);
    assert_eq!(keyless_counts(&world), (0, 0));
    // Each later frame is keyless, its instances in the same vector, a frame
    // with fewer sprites included.
    for frame in 1..=5 {
        if frame == 3 {
            let hidden: Vec<Entity> = world
                .query::<(Entity, &Sprite)>()
                .map(|(e, _)| e)
                .filter(|e| e.id() % 5 == 0)
                .collect();
            for entity in hidden {
                world.get_mut::<Visibility>(entity).unwrap().visible = false;
            }
        }
        let batches = extract_sprites_default(&world);
        assert_same_batches(
            &batches,
            &reference_extract(&world),
            &format!("frame {frame}"),
        );
        assert_eq!(batches[0].instances.as_ptr(), storage, "frame {frame}");
        recycle(&world, batches);
        assert_eq!(keyless_counts(&world), (0, frame), "frame {frame}");
    }
}

#[test]
fn a_restart_keeps_the_buffers_keyed_for_sixty_frames() {
    let mut world = single_batch_world(64);
    register_sprite(&mut world, "other", FilterMode::Linear);
    world.insert_resource(ExtractScratch::default());
    let (quad, other) = (intern(&mut world, "quad"), intern(&mut world, "other"));
    let tenth = world
        .query::<(Entity, &Sprite)>()
        .map(|(e, _)| e)
        .find(|e| e.id() == 10)
        .unwrap();
    let mut keyed = keyed_buffers();
    assert_eq!(keyless_frame(&world, &mut keyed, "frame 0"), (false, false));
    assert_eq!(keyless_frame(&world, &mut keyed, "frame 1"), (false, true));

    // A second class for one frame: pass 1 runs again with keys, once.
    world.get_mut::<Sprite>(tenth).unwrap().asset_id = other;
    assert_eq!(
        keyless_frame(&world, &mut keyed, "the restart"),
        (true, false)
    );
    world.get_mut::<Sprite>(tenth).unwrap().asset_id = quad;
    // Sixty frames start keyed though each ends as one batch; the next is
    // keyless again.
    for held in 1..=60 {
        assert_eq!(
            keyless_frame(&world, &mut keyed, &format!("held frame {held}")),
            (false, false),
            "held frame {held}"
        );
    }
    assert_eq!(
        keyless_frame(&world, &mut keyed, "the frame after the hold"),
        (false, true)
    );

    // A game that flips between one class and two each frame restarts once
    // in 62 frames: the hold's sixty, then a one-class frame that starts
    // keyed because the two-class frame before it was no one batch.
    let before = keyless_counts(&world).0;
    for frame in 0..186 {
        let id = if frame % 2 == 0 { other } else { quad };
        world.get_mut::<Sprite>(tenth).unwrap().asset_id = id;
        keyless_frame(&world, &mut keyed, &format!("flipping frame {frame}"));
    }
    assert_eq!(keyless_counts(&world).0 - before, 3);
}

#[test]
fn raised_layers_start_keyed() {
    let world = {
        let mut world = single_batch_world(40);
        world.insert_resource(ExtractScratch::default());
        world
    };
    let mut keyed = keyed_buffers();
    assert_eq!(keyless_frame(&world, &mut keyed, "frame 0"), (false, false));
    assert_eq!(keyless_frame(&world, &mut keyed, "frame 1"), (false, true));
    // A tile layer among the sprites: the frame is no one batch, so it and
    // the frame after it start keyed, and no pass runs twice.
    let layer = || {
        let mut batch = SpriteBatch::new(TextureHandle(3), FilterMode::Nearest);
        batch
            .instances
            .push(SpriteInstance::whole([0.0; 2], [1.0; 2], 0.0, [255; 4]));
        vec![(5, vec![batch])]
    };
    let assets = world.resource::<AssetRegistry>();
    for frame in 0..3 {
        let before = keyless_counts(&world);
        let batches = extract_sprites_among(&world, &mut layer());
        let expected = extract_into(
            &world,
            assets,
            view_bounds(&world),
            &mut keyed,
            &mut layer(),
        );
        assert_eq!(
            batches.len(),
            2,
            "frame {frame}: the sprites, then the layer"
        );
        assert_same_batches(&batches, &expected, &format!("raised frame {frame}"));
        assert_eq!(keyless_counts(&world), before, "raised frame {frame}");
        world
            .get_resource::<ExtractScratch>()
            .unwrap()
            .recycle(batches);
    }
    assert_eq!(
        keyless_frame(&world, &mut keyed, "after the layer"),
        (false, false)
    );
    assert_eq!(
        keyless_frame(&world, &mut keyed, "one frame on"),
        (false, true)
    );
}

#[test]
fn another_z_order_in_painter_order_ends_a_keyless_frame() {
    // One class in ID order whose first row sits a z below the rest, or whose
    // last sits a z above: still in painter order, but two z-runs and so two
    // batches, which a keyless frame cannot be.
    for (id, z_order) in [(0, -1), (63, 1)] {
        let mut world = single_batch_world(64);
        world.insert_resource(ExtractScratch::default());
        let row = world
            .query::<(Entity, &Sprite)>()
            .map(|(e, _)| e)
            .find(|e| e.id() == id)
            .unwrap();
        let mut keyed = keyed_buffers();
        assert_eq!(keyless_frame(&world, &mut keyed, "frame 0"), (false, false));
        assert_eq!(keyless_frame(&world, &mut keyed, "frame 1"), (false, true));
        world.get_mut::<Sprite>(row).unwrap().z_order = z_order;
        assert_eq!(
            reference_extract(&world).len(),
            2,
            "row {id} at z {z_order}"
        );
        assert_eq!(
            keyless_frame(&world, &mut keyed, "another z"),
            (true, false),
            "row {id} at z {z_order}"
        );
    }
}

// Redo 8.12: sprites through the isometric view, and merged batches.

/// `world` under the isometric view.
fn isometric(mut world: World) -> World {
    world.insert_resource(Orientation::Isometric);
    world
}

/// Each instance of `batches` in draw order with how it draws: its bits and
/// its batch's texture, filter, material, lighting, override block and clip.
fn instance_draws(batches: &[SpriteBatch]) -> Vec<String> {
    let mut out = Vec::new();
    for batch in batches {
        let key = format!(
            "{} {:?} {:?} {} {:?} {:?}",
            batch.texture.0,
            batch.filter,
            batch.material_id,
            batch.lit,
            batch.uniform_overrides.map(|block| block.to_bytes()),
            batch.clip.map(|clip| clip.map(f32::to_bits)),
        );
        for i in &batch.instances {
            let bits: Vec<u32> = i
                .position
                .iter()
                .chain(&i.size)
                .chain([&i.rotation])
                .chain(&i.uv_min)
                .chain(&i.uv_size)
                .chain([&i.z_norm])
                .map(|value| value.to_bits())
                .collect();
            out.push(format!("{key} {bits:?} {:?}", i.color));
        }
    }
    out
}

#[test]
fn isometric_a_sprite_draws_at_its_view_point_and_its_anchor_lands_there() {
    let mut world = isometric(world_with_registry());
    register_sprite(&mut world, "quad", FilterMode::Nearest);
    register_on_page(
        &mut world,
        "post",
        FilterMode::Nearest,
        0,
        (16, 32),
        UvRect::FULL,
        false,
    );
    world
        .resource_mut::<AssetRegistry>()
        .set_sprite_frame("post", None, Some([8.0, 32.0]));
    spawn_visible(&mut world, "quad", Vec2::new(32.0, 0.0), 0);
    spawn_visible(&mut world, "post", Vec2::new(0.0, 32.0), 1);
    // Ground (32, 0) draws at (32, 16); the post's bottom centre lands on
    // ground (0, 32)'s view point, (-32, 16).
    assert_eq!(
        instance_positions(&extract_at(&world, None)),
        [[32.0, 16.0], [-40.0, -16.0]]
    );
}

#[test]
fn isometric_draw_height_lifts_a_sprite_up_the_screen_in_either_view() {
    for iso in [false, true] {
        let mut world = world_with_registry();
        if iso {
            world.insert_resource(Orientation::Isometric);
        }
        register_sprite(&mut world, "quad", FilterMode::Nearest);
        spawn_visible(&mut world, "quad", Vec2::new(32.0, 0.0), 0);
        let lifted = spawn_visible(&mut world, "quad", Vec2::new(32.0, 0.0), 1);
        world.insert(lifted, DrawHeight(24.0));
        let at = if iso { [32.0, 16.0] } else { [32.0, 0.0] };
        let want = [at, [at[0], at[1] - 24.0]];
        assert_eq!(
            instance_positions(&extract_at(&world, None)),
            want,
            "iso {iso}"
        );
        // The general loop, which a lifted archetype takes, places the
        // unlifted sprite as the plain loop does.
        let mut general = ExtractBuffers {
            general_only: true,
            ..ExtractBuffers::default()
        };
        let assets = world.get_resource::<AssetRegistry>().unwrap();
        let batches = extract_into(&world, assets, None, &mut general, &mut []);
        assert_eq!(instance_positions(&batches), want, "iso {iso}, general");
    }
}

#[test]
fn isometric_the_view_culls_a_sprite_by_its_drawn_quad() {
    let view = (Vec2::splat(-50.0), Vec2::splat(50.0));
    for iso in [false, true] {
        let mut world = view_world();
        if iso {
            world.insert_resource(Orientation::Isometric);
        }
        // Ground (60, 20) draws at (40, 40) under the view, its quad in
        // the box, though the plain view puts it past the right edge.
        // Ground (60, 60) draws at (0, 60), below the box.
        spawn_visible(&mut world, "quad", Vec2::new(60.0, 20.0), 0);
        spawn_visible(&mut world, "quad", Vec2::new(60.0, 60.0), 0);
        let kept = instance_positions(&extract_at(&world, Some(view)));
        if iso {
            assert_eq!(kept, [[40.0, 40.0]]);
        } else {
            assert!(kept.is_empty(), "{kept:?}");
        }
    }
}

#[test]
fn isometric_a_hundred_sprites_at_a_hundred_z_values_draw_in_one_batch() {
    for (iso, batches) in [(true, 1), (false, 100)] {
        let mut world = world_with_registry();
        if iso {
            world.insert_resource(Orientation::Isometric);
        }
        register_sprite(&mut world, "quad", FilterMode::Nearest);
        // Spawned from the top z down, so the sort runs.
        for z in 0..100 {
            spawn_visible(&mut world, "quad", Vec2::new(z as f32, 0.0), 99 - z);
        }
        let drawn = extract_at(&world, None);
        assert_eq!(drawn.len(), batches, "iso {iso}");
        assert_eq!(instance_count(&drawn), 100, "iso {iso}");
    }
}

/// Tile groups at `z` -1, 3 and 7 on pages 0 and 1, every tile at
/// `(x, x)`, solid but one batch.
fn isometric_raised() -> Vec<RaisedLayer> {
    let group = |pages: &[(u32, bool)]| -> Vec<SpriteBatch> {
        pages
            .iter()
            .map(|&(page, solid)| {
                let mut batch = SpriteBatch::new(TextureHandle(page), FilterMode::Nearest);
                batch.solid = solid;
                batch.instances = (0..3)
                    .map(|x| SpriteInstance {
                        position: [x as f32 * 40.0 + page as f32, x as f32],
                        size: [32.0, 32.0],
                        rotation: 0.0,
                        color: [255; 4],
                        uv_min: [0.0, 0.0],
                        uv_size: [1.0, 1.0],
                        z_norm: 0.0,
                        _pad: 0.0,
                    })
                    .collect();
                batch
            })
            .collect()
    };
    vec![
        (-1, group(&[(0, true)])),
        (3, group(&[(0, true), (1, true)])),
        (3, group(&[(1, false)])),
        (7, group(&[(0, true)])),
    ]
}

#[test]
fn isometric_merged_batches_keep_each_instance_and_how_it_draws() {
    for seed in 0..6 {
        let mut world = isometric(golden_world(seed, 400));
        // Runs of one class over many z values, lifted and flipped rows.
        let mut rng = Pcg32::seeded(seed + 100);
        for n in 0..120 {
            let id = ["page0_a", "page1", "page0_b"][n % 3];
            let at = Vec2::new(rng.next_range(-300.0, 300.0), rng.next_range(-300.0, 300.0));
            let e = spawn_visible(&mut world, id, at, (rng.next_u32() % 12) as i32 - 2);
            match n % 7 {
                0 => world.insert(e, DrawHeight(rng.next_range(0.0, 40.0))),
                1 => world.insert(e, SpriteFlip(true)),
                _ => {}
            }
        }
        let assets = world.get_resource::<AssetRegistry>().unwrap();
        // A view that culls some of every run: whole runs too.
        let view = Some((Vec2::new(-250.0, -200.0), Vec2::new(150.0, 100.0)));
        let mut unmerged = ExtractBuffers {
            unmerged: true,
            ..ExtractBuffers::default()
        };
        let expected = extract_into(&world, assets, view, &mut unmerged, &mut isometric_raised());
        let mut buffers = ExtractBuffers::default();
        let merged = extract_into(&world, assets, view, &mut buffers, &mut isometric_raised());
        assert_eq!(
            instance_draws(&merged),
            instance_draws(&expected),
            "seed {seed}"
        );
        assert!(
            merged.len() < expected.len(),
            "seed {seed}: {} batches merged to {}",
            expected.len(),
            merged.len()
        );
        // A merged batch is solid while every batch whose instances it took
        // was, whatever the view culled.
        let mut solids = expected
            .iter()
            .flat_map(|batch| batch.instances.iter().map(|_| batch.solid));
        for (index, batch) in merged.iter().enumerate() {
            let took: Vec<bool> = solids.by_ref().take(batch.instances.len()).collect();
            assert_eq!(
                batch.solid,
                took.iter().all(|&solid| solid),
                "seed {seed}: batch {index}"
            );
        }
        // Kept buffers, a second frame: the same.
        let again = extract_into(&world, assets, view, &mut buffers, &mut isometric_raised());
        assert_eq!(
            instance_draws(&again),
            instance_draws(&expected),
            "seed {seed}"
        );
    }
}

#[test]
fn isometric_an_orthogonal_world_extracts_alike_with_or_without_the_resource() {
    for seed in 0..4 {
        let absent = golden_world(seed, 300);
        let mut inserted = golden_world(seed, 300);
        inserted.insert_resource(Orientation::Orthogonal);
        let assets = absent.get_resource::<AssetRegistry>().unwrap();
        let view = view_bounds(&absent);
        let without = extract_into(
            &absent,
            assets,
            view,
            &mut ExtractBuffers::default(),
            &mut [],
        );
        let assets = inserted.get_resource::<AssetRegistry>().unwrap();
        let with = extract_into(
            &inserted,
            assets,
            view,
            &mut ExtractBuffers::default(),
            &mut [],
        );
        assert_same_batches(&with, &without, &format!("seed {seed}"));
    }
}

// Sexton's look: `render.pixel_snap`, each quad's top-left on whole screen
// pixels after its anchor, scale, lifts and flip.

/// A 1280 × 720 window under the square scene's camera in Sexton's look
/// plan, a fractional top-left at zoom 3, with `pixel_snap` as given, and a
/// 192 × 240 frame anchored at (96, 198) drawn at a third scale, from
/// fractional points: one plain, one flipped and lifted, so both of pass
/// 1's loops place a quad.
fn snapped_world(pixel_snap: bool) -> (World, CameraState) {
    let mut world = world_with_registry();
    let registry = world.resource_mut::<AssetRegistry>();
    registry.register_sprite(
        "frame".to_string(),
        FilterMode::Nearest,
        192,
        240,
        PathBuf::from("test/frame.png"),
        TextureHandle(0),
        UvRect::FULL,
        None,
        None,
        None,
    );
    registry.set_sprite_frame("frame", None, Some([96.0, 198.0]));
    let camera = CameraState {
        position: Vec2::new(-639.25, 1944.375),
        zoom: 3.0,
        pixel_snap,
        ..CameraState::new()
    };
    world.insert_resource(camera);
    world.insert_resource(WindowSize {
        width: 1280,
        height: 720,
    });
    let id = intern(&mut world, "frame");
    let third = Vec2::splat(1.0 / 3.0);
    let plain = world.spawn();
    let mut transform = Transform::from_position(Vec2::new(-500.13, 2050.37));
    transform.scale = third;
    world.insert(plain, transform);
    world.insert(plain, Sprite::new(id));
    world.insert(plain, Visibility::default());
    let flipped = world.spawn();
    let mut transform = Transform::from_position(Vec2::new(-420.71, 2101.06));
    transform.scale = third;
    world.insert(flipped, transform);
    world.insert(flipped, Sprite::new(id));
    world.insert(flipped, Visibility::default());
    world.insert(flipped, tungsten_core::components::SpriteFlip(true));
    world.insert(flipped, tungsten_core::components::DrawHeight(2.45));
    (world, camera)
}

/// Every drawn quad's top-left, in spawn order.
fn quad_corners(world: &World) -> Vec<Vec2> {
    let mut corners: Vec<Vec2> = extract_sprites_default(world)
        .iter()
        .flat_map(|batch| batch.instances.iter().map(|i| Vec2::from(i.position)))
        .collect();
    corners.sort_by(|a, b| a.x.total_cmp(&b.x));
    corners
}

#[test]
fn pixel_snap_puts_a_sprite_at_a_fractional_point_on_whole_screen_pixels() {
    let (world, camera) = snapped_world(true);
    let corners = quad_corners(&world);
    assert_eq!(corners.len(), 2);
    let (loose, _) = snapped_world(false);
    for (corner, unsnapped) in corners.iter().zip(quad_corners(&loose)) {
        let screen = camera.world_to_screen(*corner);
        assert!(
            (screen - screen.round()).abs().max_element() < 2e-3,
            "{corner} draws at {screen}"
        );
        // Moved by at most half a screen pixel from where it falls.
        assert!((*corner - unsnapped).abs().max_element() <= 0.5 / 3.0 + 1e-4);
    }
}

#[test]
fn pixel_snap_off_places_a_sprite_as_today() {
    let (world, _) = snapped_world(false);
    let corners = quad_corners(&world);
    // The plain frame: its point less its anchor at a third, as it falls.
    let plain = Vec2::new(-500.13, 2050.37) - Vec2::new(96.0, 198.0) / 3.0;
    assert!(corners.contains(&plain), "{corners:?}");
    let flipped = Vec2::new(-420.71, 2101.06 - 2.45) - Vec2::new(192.0 - 96.0, 198.0) / 3.0;
    assert!(corners.contains(&flipped), "{corners:?}");
}

#[test]
fn pixel_snap_holds_under_a_scripts_camera() {
    let mut world = World::new();
    world.insert_resource(CameraState {
        pixel_snap: true,
        ..CameraState::new()
    });
    world.insert_resource(WindowSize {
        width: 1280,
        height: 720,
    });
    let script = tungsten_core::script::Script::parse(
        r#"{ "version": 1, "frames": 2, "steps": [
            { "frame": 1, "camera": { "center": [10.1, 20.2], "zoom": 3.0 } } ] }"#,
    )
    .unwrap();
    let mut runner = crate::script::ScriptRunner::new(script, "snap.json", true);
    runner.before_pre_update(&mut world);
    runner.before_layout(&mut world, None);
    let drawn = *world.resource::<CameraState>();
    assert_eq!(drawn.zoom, 3.0);
    assert!(drawn.pixel_snap);
    // Without the game's flag a script's camera draws as it falls.
    world.resource_mut::<CameraState>().pixel_snap = false;
    let script = tungsten_core::script::Script::parse(
        r#"{ "version": 1, "frames": 2, "steps": [
            { "frame": 1, "camera": { "center": [10.1, 20.2], "zoom": 3.0 } } ] }"#,
    )
    .unwrap();
    let mut runner = crate::script::ScriptRunner::new(script, "loose.json", true);
    runner.before_pre_update(&mut world);
    runner.before_layout(&mut world, None);
    assert!(!world.resource::<CameraState>().pixel_snap);
}

/// A world whose sprite `frame`, 16 x 12 texels on a 64 px page and
/// anchored at (5, 11), has a cell of all of it from (20, 30), or of the box
/// `kept` alone from (6, 7); and where on the page its first texel is, or
/// would be.
fn framed_world(kept: Option<[u32; 4]>) -> (World, Vec2) {
    let mut world = world_with_registry();
    let first = kept.map_or(Vec2::new(20.0, 30.0), |[x, y, ..]| {
        Vec2::new(6.0 - x as f32, 7.0 - y as f32)
    });
    let uv = UvRect {
        min: ((first + 0.5) / 64.0).to_array(),
        max: ((first + Vec2::new(15.5, 11.5)) / 64.0).to_array(),
    };
    helper_asset(&mut world, "frame", 0, (16, 12), uv, false);
    let registry = world.resource_mut::<AssetRegistry>();
    registry.set_sprite_frame("frame", None, Some([5.0, 11.0]));
    registry.set_sprite_kept("frame", kept);
    (world, first)
}

/// The texels of `frame` that `quads` read at the view point `at`, `first`
/// being [`framed_world`]'s; `None` with a quad's edge there, or a texel's
/// within `near` texels.
fn texels_read(
    quads: &[SpriteInstance],
    first: Vec2,
    at: Vec2,
    near: f32,
) -> Option<Vec<[i32; 2]>> {
    let mut read = Vec::new();
    for quad in quads {
        let size = Vec2::from(quad.size);
        let centre = Vec2::from(quad.position) + size * 0.5;
        let t = Vec2::from_angle(-quad.rotation).rotate(at - centre) / size + 0.5;
        // How far inside the quad, from its nearest edge.
        let inside = t.min_element().min(1.0 - t.max_element());
        if inside < -1e-4 {
            continue;
        }
        if inside < 1e-4 {
            return None;
        }
        let uv = Vec2::from(quad.uv_min) + Vec2::from(quad.uv_size) * t;
        let texel = uv * 64.0 - first;
        if (texel - texel.round()).abs().min_element() < near {
            return None;
        }
        read.push(texel.floor().as_ivec2().to_array());
    }
    Some(read)
}

/// Holds what `draw` gives of a `frame` cut to `kept` to what it gives of the
/// whole one, at points from `min` to `max`: the same texel where the whole
/// reads one of `kept`'s, nothing elsewhere. How many points read one.
fn draws_its_part(
    kept: [u32; 4],
    (min, max): (Vec2, Vec2),
    context: &str,
    mut draw: impl FnMut(World) -> Vec<SpriteInstance>,
) -> usize {
    let [(whole, whole_first), (cut, cut_first)] = [None, Some(kept)].map(|kept| {
        let (world, first) = framed_world(kept);
        (draw(world), first)
    });
    let [x, y, width, height] = kept.map(|v| v as i32);
    let mut drawn = 0;
    for row in 0..90 {
        for column in 0..90 {
            let t = (Vec2::new(column as f32, row as f32) + 0.137) / 90.0;
            let at = min + (max - min) * t;
            let Some(mut read) = texels_read(&whole, whole_first, at, 1e-2) else {
                continue;
            };
            read.retain(|&[tx, ty]| (x..x + width).contains(&tx) && (y..y + height).contains(&ty));
            assert_eq!(
                texels_read(&cut, cut_first, at, 1e-3),
                Some(read.clone()),
                "{context}: at {at}"
            );
            drawn += usize::from(!read.is_empty());
        }
    }
    drawn
}

#[test]
fn a_cut_sprite_draws_its_part_flipped_turned_and_snapped() {
    let position = Vec2::new(30.3, 41.7);
    let area = (position - 60.0, position + 60.0);
    let turned = |rotation: f32, scale: Vec2| {
        let mut transform = Transform::from_position(position);
        (transform.rotation, transform.scale) = (rotation, scale);
        transform
    };
    let transforms = [
        turned(0.0, Vec2::splat(4.0)),
        turned(0.7, Vec2::splat(4.0)),
        turned(0.0, Vec2::new(-3.0, 5.0)),
        turned(-2.1, Vec2::new(5.0, 2.5)),
    ];
    let snapped = CameraState {
        position: Vec2::new(-3.25, 4.375),
        zoom: 1.5,
        pixel_snap: true,
        ..CameraState::new()
    };
    // One inside its picture and one to its corner.
    for kept in [[3, 2, 6, 5], [9, 0, 7, 12]] {
        for (n, transform) in transforms.into_iter().enumerate() {
            for camera in [CameraState::new(), snapped] {
                // Without a flip the plain rows draw it, with one the
                // general loop does.
                for flip in [None, Some(false), Some(true)] {
                    let context = format!("{kept:?}, {n}, {}, {flip:?}", camera.zoom);
                    let drawn = draws_its_part(kept, area, &context, |mut world| {
                        world.insert_resource(camera);
                        let e = spawn_visible(&mut world, "frame", position, 0);
                        world.insert(e, transform);
                        if let Some(flip) = flip {
                            world.insert(e, tungsten_core::components::SpriteFlip(flip));
                        }
                        let batches = extract_sprites_default(&world);
                        assert_eq!(instance_count(&batches), 1);
                        batches[0].instances.clone()
                    });
                    assert!(drawn > 100, "{context}: {drawn}");
                }
            }
            // A game's own extract, by the helper.
            let drawn = draws_its_part(kept, area, "sprite_instance", |world| {
                let assets = world.resource::<AssetRegistry>();
                let asset = assets.get_sprite("frame").unwrap();
                let size = Vec2::new(16.0, 12.0) * transform.scale;
                let from = position - size * 0.5;
                vec![sprite_instance(
                    asset,
                    from,
                    size,
                    transform.rotation,
                    [255; 4],
                    0.5,
                )]
            });
            assert!(drawn > 100, "{drawn}");
        }
    }
}

#[test]
fn a_cut_tile_a_backdrop_and_a_beam_draw_their_part() {
    use tungsten_core::assets::tilemap::TileProps;
    use tungsten_core::assets::{
        LayerKind, TilemapData, TilemapInstance, TilemapLayer, TilemapRegistry,
    };
    use tungsten_core::components::{Backdrop, BackdropRepeat};
    // The first keeps the picture's last row, the second does not.
    let [footed, footless] = [[3, 4, 6, 8], [3, 2, 6, 5]];
    let all = |batches: Vec<SpriteBatch>| -> Vec<SpriteInstance> {
        batches.into_iter().flat_map(|b| b.instances).collect()
    };

    // A tile over its cell, and one at its own size, in either view.
    let area = (Vec2::splat(-50.0), Vec2::splat(70.0));
    for whole in [false, true] {
        for orientation in [Orientation::Orthogonal, Orientation::Isometric] {
            let context = format!("a tile, {whole}, {orientation:?}");
            let drawn = draws_its_part(footless, area, &context, |mut world| {
                world.insert_resource(orientation);
                world.insert_resource(WindowSize {
                    width: 400,
                    height: 400,
                });
                world.insert_resource(CameraState::new());
                let mut map = TilemapData::new(24, 24, 2, 2);
                map.tileset = vec!["frame".to_string()];
                map.layers = vec![TilemapLayer {
                    name: "art".to_string(),
                    kind: LayerKind::Render,
                    tiles: vec![0, -1, -1, 0],
                }];
                let mut props = TileProps::default();
                props.whole = whole;
                map.set_tile_props(0, props);
                let mut maps = TilemapRegistry::new();
                maps.insert("map".to_string(), map);
                world.insert_resource(maps);
                world.spawn_with((TilemapInstance::new("map", Vec2::ZERO),));
                all(crate::tilemap_extract::extract_tilemaps(&world))
            });
            assert!(drawn > 30, "{context}: {drawn}");
        }
    }

    // A backdrop's copies side by side, and its last row run down to the
    // view's end: the part of that row that is kept, or none of it.
    let backdrop = |world: &mut World, backdrop: &dyn Fn(Backdrop) -> Backdrop| {
        world.insert_resource(WindowSize {
            width: 100,
            height: 100,
        });
        world.insert_resource(CameraState::new());
        let mut transform = Transform::from_position(Vec2::new(-7.0, -30.0));
        transform.scale = Vec2::splat(3.0);
        let id = intern(world, "frame");
        world.spawn_with((transform, backdrop(Backdrop::new(id))));
        all(extract_backdrops(world))
    };
    let area = (Vec2::splat(-49.0), Vec2::splat(49.0));
    let below = (Vec2::new(-49.0, 7.0), Vec2::splat(49.0));
    for (kept, foot) in [(footed, true), (footless, false)] {
        let run = |mut world: World| {
            backdrop(&mut world, &|b| Backdrop {
                repeat: BackdropRepeat::X,
                foot: true,
                ..b
            })
        };
        assert!(draws_its_part(kept, area, "a backdrop", run) > 100);
        let drawn = draws_its_part(kept, below, "its foot", run);
        assert_eq!(drawn > 100, foot, "{kept:?}: {drawn}");
        let fill = |mut world: World| backdrop(&mut world, &|b| Backdrop { fill: true, ..b });
        assert!(draws_its_part(kept, area, "a fill", fill) > 100);
    }

    // A beam: its ends inside the kept box, across it and outside it, by how
    // far its pattern has moved.
    let mut empty = 0;
    for step in 0..24 {
        let (offset, length) = (step as f32 * 1.4, 20.0 + step as f32 * 2.3);
        for angle in [0.0f32, 0.9, -2.4] {
            let to = Vec2::from_angle(angle) * length;
            let context = format!("a beam, {offset}, {length}, {angle}");
            let lay = |to: Vec2, offset: f32| {
                move |world: World| {
                    let assets = world.resource::<AssetRegistry>();
                    let asset = assets.get_sprite("frame").unwrap();
                    let mut batches = Batches::new();
                    beam(
                        &mut batches,
                        asset,
                        Vec2::ZERO,
                        to,
                        24.0,
                        offset,
                        [255; 4],
                        0.0,
                    );
                    all(batches.into_batches())
                }
            };
            let area = (Vec2::splat(-80.0), Vec2::splat(80.0));
            assert!(draws_its_part(footless, area, &context, lay(to, offset)) > 20);
            // One so short that its one tile may keep nothing of it.
            let short = Vec2::from_angle(angle) * 4.0;
            let area = (Vec2::splat(-16.0), Vec2::splat(16.0));
            let drawn = draws_its_part(footless, area, &context, lay(short, offset));
            empty += usize::from(drawn == 0);
        }
    }
    assert!((10..60).contains(&empty), "{empty} short beams lay nothing");
}
