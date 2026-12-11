//! `asset lock` and `unlock` on bare games that `asset build`'s test
//! builder builds ([`crate::generate::tests`]), 01's locks read and
//! written back, and the civil date.

use std::path::Path;

use serde_json::json;

use super::*;
use crate::generate::tests::{Fixture, MANIFEST, all, check, rgb_png, rgba_png};

const DATE: &str = "2026-12-07";

/// A built game: `art` makes two sprites, `notes` a text file.
fn game() -> (Fixture, [Vec<u8>; 2]) {
    let f = Fixture::new(MANIFEST);
    let a = rgba_png([2, 2], [1, 1, 1, 255]);
    let b = rgba_png([2, 2], [2, 2, 2, 255]);
    f.art("a.png", &a);
    f.art("b.png", &b);
    f.family("art", json!({}), &json!([copy("a"), copy("b")]));
    f.family(
        "notes",
        json!({}),
        &json!([{ "text": ["assets/notes.txt", "notes"] }]),
    );
    f.build(&all()).unwrap();
    (f, [a, b])
}

/// A builder action copying `art/<name>.png` to the game's sprites.
fn copy(name: &str) -> serde_json::Value {
    json!({ "copy": [format!("assets/sprites/{name}.png"), format!("../art/{name}.png")] })
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// `D-223`'s text of `art`'s and `notes`' locks.
fn locks_of(a: &[u8], b: &[u8], notes: &[u8]) -> String {
    format!(
        "{{\n  \"art\": {{\n    \"date\": \"{DATE}\",\n    \"files\": {{\n      \"assets/sprites/a.png\": \"{}\",\n      \"assets/sprites/b.png\": \"{}\"\n    }}\n  }},\n  \"notes\": {{\n    \"date\": \"{DATE}\",\n    \"files\": {{\n      \"assets/notes.txt\": \"{}\"\n    }}\n  }}\n}}\n",
        sha256::hex_digest(a),
        sha256::hex_digest(b),
        sha256::hex_digest(notes)
    )
}

#[test]
fn the_locks_of_01_round_trip() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/01_platformer");
    let text = std::fs::read_to_string(dir.join(LOCKS)).unwrap();
    let locks = read_locks(&dir).unwrap();
    assert_eq!(locks.len(), 21);
    assert_eq!(
        locks.values().map(|lock| lock.files.len()).sum::<usize>(),
        5005
    );
    assert_eq!(locks_text(&locks), text);
}

#[test]
fn asset_lock_records_each_files_hash_in_the_game() {
    let (f, [a, b]) = game();
    // The game's own bytes of a's pixels, which a fresh build keeps.
    let a_rgb = rgb_png([2, 2], [1, 1, 1]);
    f.put("assets/sprites/a.png", &a_rgb);
    let lines = lock(&f.game, &names(&["notes", "art"]), DATE, &mut write_file).unwrap();
    assert_eq!(
        lines,
        [
            "notes: locked 1 files (2026-12-07)",
            "art: locked 2 files (2026-12-07)"
        ]
    );
    assert_eq!(f.text(LOCKS), locks_of(&a_rgb, &b, b"notes"));
    // Every build holds them.
    assert!(f.build(&check()).unwrap().passed);
    f.build(&all()).unwrap();
    assert_eq!(f.read("assets/sprites/a.png"), a_rgb);
    f.put("assets/sprites/a.png", &a);
    let err = format!("{:#}", f.build(&all()).unwrap_err());
    assert!(
        err.starts_with("art is locked (2026-12-07): would change assets/sprites/a.png"),
        "{err}"
    );
}

#[test]
fn asset_lock_refuses_before_any_write() {
    let (f, _) = game();
    f.family("fixed", json!({ "lock": false }), &json!([]));
    f.family("empty", json!({}), &json!([]));
    f.put(
        "tools/families/brief.json",
        json!({ "assets": { "sprites": { "stub": { "path": "sprites/stub.png" } } } }).to_string(),
    );
    f.build(&all()).unwrap();
    let refused = |which: &[&str]| {
        let before = f.tree();
        let err = format!(
            "{:#}",
            lock(&f.game, &names(which), DATE, &mut write_file).unwrap_err()
        );
        assert_eq!(f.tree(), before, "{err}");
        err
    };
    assert_eq!(
        refused(&["art", "ghost"]),
        "no family `ghost`: the game's are art, brief, empty, fixed, notes"
    );
    assert_eq!(
        refused(&["empty"]),
        "empty makes no files: there is nothing to lock"
    );
    assert_eq!(
        refused(&["fixed"]),
        "fixed: its family file sets `lock: false`, so it is never locked"
    );
    assert_eq!(
        refused(&["art", "brief"]),
        "brief has placeholders (assets/sprites/stub.png): it locks once its builder makes every file"
    );
    // A changed, a missing and an obsolete file.
    f.put("assets/notes.txt", "edited");
    assert_eq!(
        refused(&["notes"]),
        "notes: the game's files are not a fresh build's ('assets/notes.txt' changed): `tungsten asset build notes` first"
    );
    f.remove("assets/sprites/b.png");
    assert_eq!(
        refused(&["art"]),
        "art: the game's files are not a fresh build's ('assets/sprites/b.png' missing): `tungsten asset build art` first"
    );
    f.build(&all()).unwrap();
    f.actions("art", &json!([copy("a")]));
    assert_eq!(
        refused(&["art"]),
        "art: the game's files are not a fresh build's ('assets/sprites/b.png' obsolete): `tungsten asset build art` first"
    );
    // Locked already.
    lock(&f.game, &names(&["notes"]), DATE, &mut write_file).unwrap();
    assert_eq!(
        refused(&["notes"]),
        "notes is locked already (2026-12-07): its lock changes only after `tungsten asset unlock notes`, which is the owner's (D-223)"
    );
}

#[test]
fn asset_unlock_keeps_a_copy_and_drops_that_lock_alone() {
    let (f, [a, b]) = game();
    lock(&f.game, &names(&["art", "notes"]), DATE, &mut write_file).unwrap();
    // A hand's layout of notes' lock, which the unlock keeps.
    let locks = locks_of(&a, &b, b"notes");
    let notes_at = locks.find("  \"notes\"").unwrap();
    let one_line = format!(
        "  \"notes\": {{ \"date\": \"{DATE}\", \"files\": {{ \"assets/notes.txt\": \"{}\" }} }}\n}}\n",
        sha256::hex_digest(b"notes")
    );
    f.put(LOCKS, format!("{}{one_line}", &locks[..notes_at]));
    let lines = unlock(&f.game, &names(&["art"]), &mut write_file).unwrap();
    assert_eq!(
        lines,
        ["art: unlocked; 2 of its 2 locked files copied to 'target/tungsten/locked/art/'"]
    );
    assert_eq!(f.text(LOCKS), format!("{{\n{one_line}"));
    assert_eq!(f.read("target/tungsten/locked/art/assets/sprites/a.png"), a);
    assert_eq!(f.read("target/tungsten/locked/art/assets/sprites/b.png"), b);
    // A locked file the game holds other bytes of is left out, and the
    // last unlock's copies go.
    f.put("target/tungsten/locked/notes/stale.txt", "stale");
    f.put("assets/notes.txt", "edited");
    let lines = unlock(&f.game, &names(&["notes"]), &mut write_file).unwrap();
    assert_eq!(
        lines,
        [
            "notes: unlocked; 0 of its 1 locked files copied to 'target/tungsten/locked/notes/'; the game holds other bytes or none of assets/notes.txt"
        ]
    );
    assert_eq!(f.text(LOCKS), "{}\n");
    assert!(!f.has("target/tungsten/locked/notes"));
    // Refusals, nothing written.
    let refused = |which: &[&str], locks: &str| {
        f.put(LOCKS, locks);
        let before = f.tree();
        let err = format!(
            "{:#}",
            unlock(&f.game, &names(which), &mut write_file).unwrap_err()
        );
        assert_eq!(f.tree(), before, "{err}");
        err
    };
    assert_eq!(refused(&["art"], "{}\n"), "art is not locked: no family is");
    let climbing = json!({ "art": { "date": DATE, "files": { "../art/a.png": "00" } } });
    assert_eq!(
        refused(&["notes"], &climbing.to_string()),
        "notes is not locked: the locked families are art"
    );
    assert_eq!(
        refused(&["art"], &climbing.to_string()),
        "'tools/locks.json': art's '../art/a.png' is not a path in the game's folder"
    );
}

#[test]
fn a_locked_path_stays_in_the_game() {
    for rel in ["assets/a.png", "./assets/a.png", "a..b/c"] {
        assert!(game_relative(rel), "{rel}");
    }
    for rel in [
        "",
        "/a.png",
        "\\a.png",
        "../a.png",
        "assets/../../a.png",
        "a\\..\\b",
    ] {
        assert!(!game_relative(rel), "{rel}");
    }
    // A drive, which only Windows reads as one.
    assert_eq!(game_relative("C:a.png"), !cfg!(windows));
}

#[test]
fn the_locks_civil_date() {
    for (days, date) in [
        (0, "1970-01-01"),
        (11_016, "2000-02-29"),
        (20_794, "2026-12-07"),
        (-1, "1969-12-31"),
        (11_017, "2000-03-01"),
        (47_541, "2100-03-01"),
    ] {
        assert_eq!(civil_date(days), date, "{days}");
    }
    let today = today().unwrap();
    assert!(
        today.len() == 10 && today[..4].parse::<u32>().unwrap() >= 2026,
        "{today}"
    );
}
