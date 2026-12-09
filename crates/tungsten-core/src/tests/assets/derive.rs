//! Derived maps checked by hand (redo 8.3): each expected texel is example
//! 01's `auxiliary` worked through, `round(128 + 127 · n / |(nx, ny, 1)|)`
//! a channel, half to even.

use super::{EmissiveRecipe, MapRecipes, NormalRecipe, bevel, emissive, encode, relief};

/// A clear pixel's normal.
const CLEAR: [u8; 4] = [128, 128, 255, 0];

/// `width × height` pixels where `drawn(x, y)` is opaque grey, else clear.
fn mask(width: u32, height: u32, drawn: impl Fn(u32, u32) -> bool) -> Vec<u8> {
    let mut rgba = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let alpha = if drawn(x, y) { 255 } else { 0 };
            rgba.extend_from_slice(&[90, 90, 90, alpha]);
        }
    }
    rgba
}

/// Pixel `(x, y)` of a `width`-wide map.
fn texel(map: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * width + x) * 4) as usize;
    map[at..at + 4].try_into().unwrap()
}

/// An opaque grey pixel of value `v`: luminance `0.3v + 0.59v + 0.11v`.
fn grey(v: u8) -> [u8; 4] {
    [v, v, v, 255]
}

#[test]
fn a_lone_opaque_pixel_bevels_by_the_dome_alone() {
    // (1, 1) in 3 x 3: its four neighbours are clear, so their difference
    // is 0 each way, and the dome gives (1/3 - 0.5) * 0.25 = -1/24 on
    // both axes; |n| = sqrt(2/576 + 1) = 1.0017346; 128 - 127/24/1.0017346
    // = 122.72 rounds to 123, and 128 + 127/1.0017346 = 254.78 to 255.
    let rgba = mask(3, 3, |x, y| (x, y) == (1, 1));
    let map = bevel(&rgba, 3, 3, 0.6, 0.25);
    assert_eq!(texel(&map, 3, 1, 1), [123, 123, 255, 255]);
    for (x, y) in [
        (0, 0),
        (1, 0),
        (2, 0),
        (0, 1),
        (2, 1),
        (0, 2),
        (1, 2),
        (2, 2),
    ] {
        assert_eq!(texel(&map, 3, x, y), CLEAR, "({x}, {y})");
    }
    assert_eq!(NormalRecipe::BEVEL.derive(&rgba, 3, 3), map);
}

#[test]
fn an_opaque_squares_edges_tilt_away_from_the_clear() {
    // A 2 x 2 square at (1, 1) in 4 x 4. (1, 1): left and up clear, right
    // and down opaque: (0 - 1) * 0.6 + (1/4 - 0.5) * 0.25 = -0.6625 on
    // both axes, |n| = 1.3703330: 66.60 and 66.60 round to 67, the blue
    // 220.68 to 221. (2, 1): x (1 - 0) * 0.6 + (2/4 - 0.5) * 0.25 = 0.6,
    // y -0.6625, |n| = 1.3412331: 184.81, 65.27 and 222.69. (2, 2): 0.6
    // both ways, |n| = 1.3114877: 186.10 and 224.84.
    let rgba = mask(4, 4, |x, y| (1..=2).contains(&x) && (1..=2).contains(&y));
    let map = bevel(&rgba, 4, 4, 0.6, 0.25);
    assert_eq!(texel(&map, 4, 1, 1), [67, 67, 221, 255]);
    assert_eq!(texel(&map, 4, 2, 1), [185, 65, 223, 255]);
    assert_eq!(texel(&map, 4, 1, 2), [65, 185, 223, 255]);
    assert_eq!(texel(&map, 4, 2, 2), [186, 186, 225, 255]);
    assert_eq!(texel(&map, 4, 0, 1), CLEAR);
    assert_eq!(texel(&map, 4, 3, 3), CLEAR);
}

#[test]
fn a_bevel_reads_its_edge_pixel_for_a_neighbour_past_the_cut() {
    // 2 x 1, both opaque. At (0, 0) the left, up and down neighbours lie
    // past the cut and read the pixel itself, so only the dome tilts it:
    // x (0/2 - 0.5) * 0.25 = -0.125, y (0/1 - 0.5) * 0.25 = -0.125. Past the
    // cut read as clear, x would be (0 - 1) * 0.6 - 0.125, (54, 115, 230).
    let rgba = mask(2, 1, |_, _| true);
    let map = bevel(&rgba, 2, 1, 0.6, 0.25);
    assert_eq!(texel(&map, 2, 0, 0), [112, 112, 253, 255]);
    assert_eq!(texel(&map, 2, 1, 0), [128, 112, 254, 255]);
}

#[test]
fn a_relief_wraps_inside_a_cut_drawn_to_every_pixel() {
    // Greys 0, 100 and 200 in a row: heights 0, 0.5 and 1. At x = 0 the
    // left neighbour wraps to x = 2: (1 - 0.5) * 1.1 = 0.55, giving 189;
    // read as 0 it would be -0.55 and 67. Up and down wrap to the pixel
    // itself, so y is 0.
    let rgba = [grey(0), grey(100), grey(200)].concat();
    let map = relief(&rgba, 3, 1, 1.1);
    assert_eq!(texel(&map, 3, 0, 0), [189, 128, 239, 255]);
    assert_eq!(texel(&map, 3, 1, 0), [34, 128, 213, 255]);
    assert_eq!(texel(&map, 3, 2, 0), [189, 128, 239, 255]);
    assert_eq!(NormalRecipe::RELIEF.derive(&rgba, 3, 1), map);
}

#[test]
fn a_relief_reads_0_past_a_partly_clear_cut_and_on_its_clear_pixels() {
    // Greys 200 and 100, then a clear white: heights 1 and 0. At x = 0 the
    // left reads 0 past the cut and the right 0: x 0, so (128, 128, 255);
    // clamped to the pixel itself it would be 1.1, 222. At x = 1 the clear
    // white reads 0, not its luminance: (1 - 0) * 1.1, 222.
    let rgba = [grey(200), grey(100), [255, 255, 255, 0]].concat();
    let map = relief(&rgba, 3, 1, 1.1);
    assert_eq!(texel(&map, 3, 0, 0), [128, 128, 255, 255]);
    assert_eq!(texel(&map, 3, 1, 0), [222, 128, 213, 255]);
    assert_eq!(texel(&map, 3, 2, 0), CLEAR);
    // Nothing drawn: every pixel clear.
    let clear = [[9, 9, 9, 0]; 4].concat();
    assert_eq!(relief(&clear, 2, 2, 1.1), CLEAR.repeat(4));
}

#[test]
fn a_channel_exactly_on_a_half_rounds_to_even() {
    // Scale 1/sqrt(3) as an f64: at x = 0 of greys 100 and 200 and a clear
    // pixel, x is (0 - 1) * s and 128 + 127 * x / |n| is exactly 64.5,
    // which rounds to 64; rounding half away from zero gives 65.
    let scale = 0.577_350_269_189_625_8_f64;
    let nx = (0.0 - 1.0) * scale;
    let exact = 128.0 + 127.0 * nx / (nx * nx + 0.0 * 0.0 + 1.0).sqrt();
    assert_eq!(exact, 64.5);
    assert_eq!(exact.round(), 65.0);
    let rgba = [grey(100), grey(200), [0, 0, 0, 0]].concat();
    assert_eq!(texel(&relief(&rgba, 3, 1, scale), 3, 0, 0)[0], 64);
    // The encoding alone: 64.5 to 64, and a flat normal at (128, 128, 255).
    assert_eq!(encode(nx, 0.0, 7), [64, 128, 238, 7]);
    assert_eq!(encode(0.0, 0.0, 255), [128, 128, 255, 255]);
}

#[test]
fn an_emissive_mask_glows_at_exact_colours_only() {
    let glow = [255, 134, 58, 255];
    let half = [10, 20, 30, 128];
    let recipe = EmissiveRecipe::new(vec![glow, half, [1, 2, 3, 0]]);
    let rgba = [
        glow,                // exact: glows
        [255, 134, 59, 255], // one channel off
        [255, 134, 58, 254], // its alpha off
        half,                // an exact colour with its own alpha: glows
        [1, 2, 3, 0],        // listed, but clear: a clear pixel never glows
    ]
    .concat();
    let mask = recipe.derive(&rgba);
    assert_eq!(
        mask,
        [
            [255, 134, 58, 255],
            [0, 0, 0, 255],
            [0, 0, 0, 255],
            [10, 20, 30, 255],
            [0, 0, 0, 255],
        ]
        .concat()
    );
    assert_eq!(emissive(&rgba, &[]), [0, 0, 0, 255].repeat(5));
}

#[test]
fn map_recipes_are_empty_without_either_recipe() {
    assert!(MapRecipes::default().is_empty());
    let normal = MapRecipes {
        normal: Some(NormalRecipe::RELIEF),
        emissive: None,
    };
    assert!(!normal.is_empty());
    let emissive = MapRecipes {
        normal: None,
        emissive: Some(EmissiveRecipe::new(vec![[1, 2, 3, 255]])),
    };
    assert!(!emissive.is_empty());
}

#[test]
#[should_panic(expected = "2 x 2 RGBA pixels take 16 bytes, not 12")]
fn a_map_of_the_wrong_size_panics() {
    let _ = bevel(&[0; 12], 2, 2, 0.6, 0.25);
}
