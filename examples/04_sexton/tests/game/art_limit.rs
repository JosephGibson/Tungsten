//! What the art takes of the GPU's memory once it is packed, maps included,
//! against the owner's limit on all the game loads, and that nothing packs
//! whole that need not. The sum it prints is for the plan's count of what
//! is left.

use tungsten::core::ResolvedManifest;
use tungsten::testing::{ArtPage, art_pages};

const MIB: u64 = 1 << 20;
/// The owner's limit, of 2026-12-30.
const LIMIT: u64 = 2048 * MIB;
/// The largest side of a page on the reference GPUs.
const SIDE: u32 = 8192;
const MANIFEST: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/manifest.json");

#[test]
fn the_art_stays_under_its_limit() {
    let pages = art_pages(MANIFEST, SIDE, false).expect("the game's art packs");
    let sum: u64 = pages.iter().map(ArtPage::bytes).sum();
    println!("the art: {:.1} MiB", sum as f64 / MIB as f64);
    for page in &pages {
        let kind = match (page.palette, page.maps) {
            (true, _) => "a palette page",
            (false, true) => "with maps",
            (false, false) => "no maps",
        };
        println!(
            "  {} x {}, {:?}, {kind}",
            page.width, page.height, page.filter
        );
    }
    let mib = sum.div_ceil(MIB);
    assert!(sum <= LIMIT, "{mib} MiB of art, past the owner's limit");
}

/// A picture packed whole takes its clear margin too, and a lit one the
/// maps' texels beside its own. Only a slice's insets need the whole.
#[test]
fn a_picture_packs_whole_for_its_insets_alone() {
    let manifest = ResolvedManifest::load(MANIFEST).expect("the game's manifest loads");
    let mut whole: Vec<_> = (manifest.sprites.iter())
        .filter(|(_, sprite)| sprite.pack.is_none() && sprite.nine_slice.is_none())
        .map(|(id, _)| id)
        .collect();
    whole.sort();
    assert!(
        whole.is_empty(),
        "no `\"pack\": \"drawn\"` in their family's file: {whole:?}"
    );
}

/// A load draws a picture whose normal map is another size without it, on a
/// page a third as large. The sum says so instead, or it would pass for less
/// than the art takes.
#[test]
fn a_map_that_does_not_load_makes_no_smaller_sum() {
    let dir = crate::user_folder("art");
    std::fs::create_dir_all(&dir).unwrap();
    let sprites = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/sprites");
    for (from, to) in [("pellet.png", "lamp.png"), ("nail.png", "lamp_n.png")] {
        std::fs::copy(format!("{sprites}/{from}"), dir.join(to)).unwrap();
    }
    let lamp = r#"{ "path": "lamp.png", "normal_map": "lamp_n.png" }"#;
    let manifest = dir.join("manifest.json");
    std::fs::write(
        &manifest,
        format!(r#"{{ "sprites": {{ "lamp": {lamp} }} }}"#),
    )
    .unwrap();
    let error = art_pages(&manifest, SIDE, false).unwrap_err().to_string();
    assert!(error.contains("lamp_n.png"), "{error}");
    std::fs::remove_dir_all(&dir).unwrap();
}
