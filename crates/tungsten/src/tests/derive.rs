//! Derived maps against example 01's (redo 8.3): a named sample of 01's lit
//! sprites, derived from their albedo by 01's numbers, equals 01's locked
//! `_n.png` and `_e.png` pixel for pixel. 01's files are only read.

use std::path::{Path, PathBuf};

use tungsten_core::assets::{EmissiveRecipe, NormalRecipe};

/// 01's `RELIEF_PREFIXES` (`tools/terrain.py`): a sprite whose name starts
/// with one, or ends `_big` with any `_<n>` after it (`tools/art.py`'s
/// `BIG`), derives a relief map; every other lit sprite a bevel.
const RELIEF_PREFIXES: [&str; 28] = [
    "rock_",
    "moss_rock_",
    "ground",
    "cliff_",
    "slab_",
    "bridge",
    "lift_deck",
    "timber_support",
    "corner_",
    "fill_",
    "stone_",
    "platform",
    "ledge",
    "under_",
    "pit_",
    "channel_",
    "basalt_",
    "wet_rock_",
    "mine_rock_",
    "iron_clad_",
    "border_",
    "arcade_",
    "pier_",
    "parapet_",
    "wet_back_",
    "cut_back_",
    "cave_back_",
    "cave_tunnel_",
];

/// 01's `GLOW` colours (`tools/art.py`), from its palette: `yYCcЪЧЯЭЫѰ`.
const GLOW: [[u8; 4]; 10] = [
    [244, 196, 109, 255],
    [255, 240, 180, 255],
    [192, 218, 167, 255],
    [118, 167, 127, 255],
    [255, 134, 58, 255],
    [128, 206, 255, 255],
    [214, 246, 255, 255],
    [178, 112, 255, 255],
    [244, 232, 255, 255],
    [112, 60, 188, 255],
];

/// The sample's bevel sprites, by 01's name without its `ex10_`.
const BEVEL: [&str; 15] = [
    "amphora",
    "barrel_0",
    "boulder_0",
    "crate_0",
    "ember_pool_0_0",
    "fire_0",
    "gargoyle_0",
    "glowcaps_0",
    "hanging_lantern",
    "lantern",
    "lava_crust_deep_0_0",
    "player",
    "stalactite_0",
    "tome_arcane_idle_0",
    "water_0",
];

/// The sample's relief sprites.
const RELIEF: [&str; 16] = [
    "arcade_capital",
    "arch_big",
    "basalt_0",
    "cave_back_ember_0",
    "cliff_left",
    "ground",
    "iron_clad_0_0",
    "ledge",
    "mine_rock_0_0",
    "oak_big",
    "pit_floor_0",
    "platform",
    "rock_0",
    "under_0",
    "vine_0_big",
    "wet_rock_0_0",
];

/// Whether 01 derives `name`'s normal map as a relief.
fn relief_by_01(name: &str) -> bool {
    if RELIEF_PREFIXES
        .iter()
        .any(|prefix| name.starts_with(prefix))
    {
        return true;
    }
    // `_big(_\d+)*$`: strip trailing `_<digits>`, then look for `_big`.
    let mut rest = name;
    while let Some((head, tail)) = rest.rsplit_once('_')
        && !tail.is_empty()
        && tail.bytes().all(|b| b.is_ascii_digit())
    {
        rest = head;
    }
    rest.ends_with("_big")
}

/// 01's sprites folder.
fn sprites() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/01_platformer/assets/sprites")
}

/// The image at `path` decoded to RGBA, and its size.
fn decode(path: &Path) -> (Vec<u8>, u32, u32) {
    let image = image::open(path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .to_rgba8();
    let (width, height) = image.dimensions();
    (image.into_raw(), width, height)
}

/// How many pixels of two equal-length RGBA buffers differ.
fn differing(a: &[u8], b: &[u8]) -> usize {
    assert_eq!(a.len(), b.len());
    a.as_chunks::<4>()
        .0
        .iter()
        .zip(b.as_chunks::<4>().0)
        .filter(|(x, y)| x != y)
        .count()
}

#[test]
fn derived_maps_equal_01s_locked_maps_pixel_for_pixel() {
    for name in BEVEL {
        assert!(!relief_by_01(name), "{name} is a relief by 01's rule");
    }
    for name in RELIEF {
        assert!(relief_by_01(name), "{name} is a bevel by 01's rule");
    }
    // The rule itself, on names it splits.
    assert!(relief_by_01("pool_basin_big_0") && relief_by_01("rope_ladder_big"));
    assert!(!relief_by_01("bigger") && !relief_by_01("lantern_big_x"));

    let glow = EmissiveRecipe::new(GLOW.to_vec());
    let dir = sprites();
    let (mut equal, mut glowing, mut wrapping, mut cut_out) = ([0, 0], 0, 0, 0);
    let mut mismatches = Vec::new();
    for (name, relief) in BEVEL
        .iter()
        .map(|name| (name, false))
        .chain(RELIEF.iter().map(|name| (name, true)))
    {
        let (albedo, width, height) = decode(&dir.join(format!("{name}.png")));
        let (normal, ..) = decode(&dir.join(format!("{name}_n.png")));
        let (emissive, ..) = decode(&dir.join(format!("{name}_e.png")));
        let recipe = if relief {
            NormalRecipe::RELIEF
        } else {
            NormalRecipe::BEVEL
        };
        let derived_normal = recipe.derive(&albedo, width, height);
        let derived_emissive = glow.derive(&albedo);
        let wrong = [
            differing(&derived_normal, &normal),
            differing(&derived_emissive, &emissive),
        ];
        if wrong == [0, 0] {
            equal[usize::from(relief)] += 1;
        } else {
            mismatches.push(format!(
                "{name} ({width}x{height}): normal {} and emissive {} pixels differ",
                wrong[0], wrong[1]
            ));
        }
        glowing += usize::from(
            emissive
                .as_chunks::<4>()
                .0
                .iter()
                .any(|px| px[..3] != [0, 0, 0]),
        );
        if relief {
            // Both of relief's edge rules: a cut drawn to every pixel wraps.
            if albedo.as_chunks::<4>().0.iter().all(|px| px[3] != 0) {
                wrapping += 1;
            } else {
                cut_out += 1;
            }
        }
    }
    println!(
        "01 parity: {} bevel and {} relief sprites equal, normal and emissive; \
         {glowing} glow, {wrapping} reliefs wrap, {cut_out} read 0 past their edge",
        equal[0], equal[1]
    );
    assert!(mismatches.is_empty(), "{mismatches:#?}");
    assert!(equal[0] >= 10 && equal[1] >= 10, "{equal:?}");
    assert!(
        glowing >= 3 && wrapping >= 1 && cut_out >= 1,
        "the sample covers glow and both relief edges: {glowing} {wrapping} {cut_out}"
    );
}
