//! The asset commands' lock: held, waited for and released.

use std::sync::mpsc;
use std::time::Duration;

use serde_json::json;

use super::*;
use crate::generate::tests::{Fixture, MANIFEST, rgba_png};
use crate::generate::{BuildArgs, build, read_inventory};
use crate::level::write_file;

fn named(name: &str) -> BuildArgs {
    BuildArgs {
        families: vec![name.to_owned()],
        ..BuildArgs::default()
    }
}

#[test]
fn a_second_handle_cannot_lock_while_the_first_holds() {
    let f = Fixture::new(MANIFEST);
    let held = hold_then(&f.game, || panic!("nothing held the lock")).unwrap();
    let other = OpenOptions::new()
        .read(true)
        .write(true)
        .open(f.game.join(LOCK))
        .unwrap();
    assert!(matches!(other.try_lock(), Err(TryLockError::WouldBlock)));
    drop(held);
    other.try_lock().unwrap();
}

#[test]
fn a_lock_that_cannot_be_opened_holds_up_nothing() {
    let f = Fixture::new(MANIFEST);
    // A folder where the file would be: the open fails on every system.
    std::fs::create_dir_all(f.game.join(LOCK)).unwrap();
    let first = hold(&f.game).unwrap();
    let second = hold_then(&f.game, || panic!("nothing held the lock")).unwrap();
    drop((first, second));
}

#[test]
fn two_builds_on_two_threads_queue_and_keep_both_families() {
    let f = Fixture::new(MANIFEST);
    f.art("tile.png", rgba_png([2, 2], [90, 60, 30, 255]));
    for name in ["left", "right"] {
        let path = format!("sprites/{name}.png");
        f.family(
            name,
            json!({}),
            &json!([
                { "copy": [format!("assets/{path}"), "../art/tile.png"] },
                { "fragment": { "sprites": { name: { "path": path } } } }
            ]),
        );
    }
    // The first takes the lock at once; the second, on its thread, finds
    // it held and reports the wait before it waits.
    let first = hold_then(&f.game, || panic!("nothing held the lock")).unwrap();
    let (report, reported) = mpsc::channel();
    let game = f.game.clone();
    let second = std::thread::spawn(move || {
        let _held = hold_then(&game, move || report.send(()).unwrap()).unwrap();
        build(&game, &named("right"), &mut write_file)
            .unwrap()
            .lines
    });
    reported
        .recv_timeout(Duration::from_secs(10))
        .expect("the second build waits for the first");
    let game = f.game.clone();
    let first = std::thread::spawn(move || {
        let _held = first;
        build(&game, &named("left"), &mut write_file).unwrap().lines
    });
    let left = first.join().unwrap();
    let right = second.join().unwrap();
    assert_eq!(left[0], "left: wrote 1 of 1 files; changed 1 of 1 entries");
    assert_eq!(
        right[0],
        "right: wrote 1 of 1 files; changed 1 of 1 entries"
    );
    // The second build read the first's manifest: both families' entries
    // and files hold.
    let manifest: serde_json::Value =
        serde_json::from_str(&f.text("assets/manifest.json")).unwrap();
    assert_eq!(manifest["sprites"]["left"]["path"], "sprites/left.png");
    assert_eq!(manifest["sprites"]["right"]["path"], "sprites/right.png");
    let inventory = read_inventory(&f.game).unwrap();
    assert_eq!(
        inventory.keys().map(String::as_str).collect::<Vec<_>>(),
        ["left", "right"]
    );
}
