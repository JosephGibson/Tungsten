//! What the art takes of the GPU's memory once it is packed, maps included,
//! against the owner's limit on all the game loads. The two sums it prints
//! are for the plan's count of what is left: the art as the manifest packs
//! it, and as it would with every sprite that may packed by its drawn box.

use tungsten::testing::{ArtPage, art_pages};

const MIB: u64 = 1 << 20;
/// The owner's limit, of 2026-12-30.
const LIMIT: u64 = 2048 * MIB;
/// What a load bears for now. It holds every picture, page and staging copy
/// at once, about three times the art, on GPUs that share the system's
/// memory.
const UNTIL_A_LOAD_HOLDS_LESS: u64 = 1024 * MIB;
/// The largest side of a page on the reference GPUs.
const SIDE: u32 = 8192;

#[test]
fn the_art_stays_under_its_limit() {
    let manifest = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/manifest.json");
    let weigh = |drawn: bool| {
        let pages = art_pages(manifest, SIDE, drawn).expect("the game's art packs");
        let sum: u64 = pages.iter().map(ArtPage::bytes).sum();
        let how = match drawn {
            false => "as its manifest packs it",
            true => "every sprite that may packed by its drawn box",
        };
        println!("the art, {how}: {:.1} MiB", sum as f64 / MIB as f64);
        for page in &pages {
            let maps = if page.maps { "with maps" } else { "no maps" };
            println!(
                "  {} x {}, {:?}, {maps}",
                page.width, page.height, page.filter
            );
        }
        sum
    };
    let (own, drawn) = (weigh(false), weigh(true));
    assert!(drawn <= own, "a drawn box is no larger than its picture");
    let mib = own.div_ceil(MIB);
    assert!(own <= LIMIT, "{mib} MiB of art, past the owner's limit");
    assert!(
        own <= UNTIL_A_LOAD_HOLDS_LESS,
        "{mib} MiB of art: first a load has to hold less at its peak, each \
         page uploaded and let go before the next"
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
