//! Every recipe's pinned digest (8.10): [`recipe`](super::recipe) returns a
//! [`Recipe`], which reads its World's `state_digest` when it drops and
//! checks it against its line of `tests/fixtures/kit/digests.txt`, so a
//! change that moves any registered value at a recipe's end names the
//! recipes it moved. A recipe a test outside this folder builds (`kit.rs`,
//! `saves.rs`) has no key and checks nothing.
//!
//! `TUNGSTEN_KIT_DIGESTS`: unset checks; `write` rewrites each recipe's
//! line; `off` skips. `TUNGSTEN_KIT_RECIPE_WORKERS=<n>` runs every recipe
//! on a forced pool of `n`, against the same pins (`docs/validation.md`).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::ops::{Deref, DerefMut};
use std::path::PathBuf;

use tungsten_core::save::state_digest;
use tungsten_core::workers::SystemWorkers;

use crate::testing::Harness;

/// Unset to check, `write` to rewrite the pins, `off` to skip them.
const DIGESTS: &str = "TUNGSTEN_KIT_DIGESTS";

/// A count of participants: each recipe's World gets a pool forced to fork.
const WORKERS: &str = "TUNGSTEN_KIT_RECIPE_WORKERS";

/// The command a moved or missing pin's message gives.
const REWRITE: &str =
    "TUNGSTEN_KIT_DIGESTS=write cargo test -p tungsten --locked --lib kit_recipes";

/// The pin file: a line a key, `<key> <16 hex>`, sorted.
fn pins_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/kit/digests.txt")
}

thread_local! {
    /// The recipe test this thread last built a recipe for, and how many.
    static CALLS: RefCell<(String, u32)> = const { RefCell::new((String::new(), 0)) };
}

/// A recipe's harness, which checks its World's digest when it drops. It
/// derefs to the [`Harness`], so a recipe drives it as one.
pub(crate) struct Recipe {
    harness: Harness,
    /// `None` on a thread no recipe test named: nothing is checked there.
    key: Option<String>,
}

impl Recipe {
    /// `harness` under the key of the calling thread's test and of this
    /// call's place among that thread's.
    pub(super) fn new(mut harness: Harness) -> Self {
        if let Some(workers) = forced_workers() {
            harness.world_mut().insert_resource(workers);
        }
        Self {
            harness,
            key: next_key(),
        }
    }
}

impl Deref for Recipe {
    type Target = Harness;

    fn deref(&self) -> &Harness {
        &self.harness
    }
}

impl DerefMut for Recipe {
    fn deref_mut(&mut self) -> &mut Harness {
        &mut self.harness
    }
}

impl Drop for Recipe {
    fn drop(&mut self) {
        let Some(key) = self.key.take() else {
            return;
        };
        // A failed recipe reports its own assert, not a digest of the
        // state it stopped in.
        if std::thread::panicking() {
            return;
        }
        let mode = std::env::var(DIGESTS).unwrap_or_default();
        if mode == "off" {
            return;
        }
        let now = state_digest(self.harness.world())
            .unwrap_or_else(|err| panic!("recipe digest unread: {key}: {err}"));
        match mode.as_str() {
            "" => check(&key, now),
            "write" => write(&key, now),
            other => panic!("{DIGESTS}={other}: unset, `write` or `off`"),
        }
    }
}

/// The pool `TUNGSTEN_KIT_RECIPE_WORKERS` asks for: its participants, each
/// map forked in chunks of one, as the pool-against-serial tests force it.
/// A count the pool would clamp is refused: one participant forks nothing,
/// and the run would read as the pool's.
fn forced_workers() -> Option<SystemWorkers> {
    let text = std::env::var(WORKERS).ok()?;
    let participants = text
        .parse()
        .ok()
        .filter(|count| (2..=SystemWorkers::MAX).contains(count))
        .unwrap_or_else(|| {
            panic!(
                "{WORKERS}={text}: a count of participants, 2 to {}",
                SystemWorkers::MAX
            )
        });
    Some(SystemWorkers::forced(participants, 1))
}

/// The recipe test naming this thread: its path after `kit_recipes::`,
/// under `cargo test` and under nextest. `None` on any other thread.
fn test_of_thread() -> Option<String> {
    let thread = std::thread::current();
    let (_, test) = thread.name()?.split_once("kit_recipes::")?;
    Some(test.to_owned())
}

/// The key of the next recipe on this thread: its test and the call's
/// ordinal in that test, `rpg::a_test#0`.
fn next_key() -> Option<String> {
    let test = test_of_thread()?;
    let ordinal = CALLS.with_borrow_mut(|(last, count)| {
        if *last != test {
            last.clone_from(&test);
            *count = 0;
        }
        *count += 1;
        *count - 1
    });
    Some(format!("{test}#{ordinal}"))
}

/// A key's test and ordinal.
fn split(key: &str) -> Option<(&str, u32)> {
    let (test, ordinal) = key.rsplit_once('#')?;
    Some((test, ordinal.parse().ok()?))
}

/// The pins in `text`, by key.
fn parse(text: &str) -> BTreeMap<String, u64> {
    text.lines()
        .map(|line| {
            let pin = line
                .split_once(' ')
                .filter(|(_, hex)| hex.len() == 16)
                .and_then(|(key, hex)| Some((key, u64::from_str_radix(hex, 16).ok()?)));
            let Some((key, digest)) = pin else {
                panic!(
                    "digests.txt: `{line}` is not `<key> <16 hex>`; a rewrite cut short leaves \
                     one, and `git show HEAD:crates/tungsten/tests/fixtures/kit/digests.txt` \
                     has the file whole"
                );
            };
            (key.to_owned(), digest)
        })
        .collect()
}

/// The pin file's text for `pins`: a line a key, sorted.
fn written(pins: &BTreeMap<String, u64>) -> String {
    let mut text = String::new();
    for (key, digest) in pins {
        let _ = writeln!(text, "{key} {digest:016x}");
    }
    text
}

fn check(key: &str, now: u64) {
    let text = std::fs::read_to_string(pins_path())
        .unwrap_or_else(|err| panic!("digests.txt: {err}; write it with `{REWRITE}`"));
    match parse(&text).get(key) {
        Some(&pinned) if pinned == now => {}
        Some(&pinned) => panic!(
            "recipe digest moved: {key} {pinned:016x} -> {now:016x}\n\
             a registered value differs at the recipe's end. This test's later recipes went \
             unread. If the change means it, rewrite the pins with `{REWRITE}`: the moved keys \
             are `git diff` of digests.txt, to list with the reason each moved"
        ),
        None => panic!("recipe digest missing: {key}\nwrite it with `{REWRITE}`"),
    }
}

/// Rewrites `key`'s line and drops its test's lines past the recipes the
/// test has built so far, which a test that builds fewer than it did would
/// leave pinned; a later recipe of the test writes its own again. The file
/// is locked from its read to its write: tests write from one process's
/// threads (`cargo test`) and from many processes (nextest), and each must
/// leave whole lines.
fn write(key: &str, now: u64) {
    let path = pins_path();
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
    file.lock().expect("the pin file locks");
    let mut text = String::new();
    file.read_to_string(&mut text).expect("the pin file reads");
    let mut pins = parse(&text);
    pins.insert(key.to_owned(), now);
    if let Some((test, _)) = split(key) {
        let built = CALLS.with_borrow(|(last, count)| (last == test).then_some(*count));
        if let Some(built) = built {
            pins.retain(|pin, _| {
                split(pin).is_none_or(|(of, ordinal)| of != test || ordinal < built)
            });
        }
    }
    let next = written(&pins);
    if next != text {
        rewrite(&mut file, &next).expect("the pin file writes");
    }
    // The lock ends with the file.
}

/// `text` over the file's bytes, then its length: a run stopped between
/// the two leaves the new lines whole with old ones after them, not an
/// empty file.
fn rewrite(file: &mut File, text: &str) -> std::io::Result<()> {
    file.seek(SeekFrom::Start(0))?;
    file.write_all(text.as_bytes())?;
    file.set_len(text.len() as u64)?;
    file.flush()
}

#[test]
fn the_pins_name_recipes_that_exist() {
    // A rewrite is under way on the other threads: the next run reads it.
    if std::env::var(DIGESTS).is_ok_and(|mode| mode == "write") {
        return;
    }
    // Each recipe file's text by its module's name, read from the folder so
    // a new file needs no list here.
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/tests/kit_recipes");
    let sources: BTreeMap<String, String> = std::fs::read_dir(&folder)
        .unwrap_or_else(|err| panic!("{}: {err}", folder.display()))
        .map(|entry| entry.expect("a folder entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .map(|path| {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|err| panic!("{}: {err}", path.display()));
            let module = path.file_stem().expect("a file's stem").to_string_lossy();
            (module.into_owned(), text)
        })
        .collect();
    let text = std::fs::read_to_string(pins_path()).expect("digests.txt");
    let pins = parse(&text);
    assert!(!pins.is_empty(), "no pin at all");
    assert_eq!(text, written(&pins), "digests.txt is a line a key, sorted");

    // `<file>::[<module>::]<test>#<ordinal>`: the file holds each module of
    // the path and the test's function.
    let named = |key: &str| {
        let Some((path, _)) = split(key) else {
            return false;
        };
        let mut segments: Vec<&str> = path.split("::").collect();
        let (Some(test), false) = (segments.pop(), segments.is_empty()) else {
            return false;
        };
        sources.get(segments[0]).is_some_and(|source| {
            source.contains(&format!("fn {test}("))
                && segments[1..]
                    .iter()
                    .all(|module| source.contains(&format!("mod {module} ")))
        })
    };
    let stale: Vec<&str> = pins
        .keys()
        .map(String::as_str)
        .filter(|key| !named(key))
        .collect();
    assert!(
        stale.is_empty(),
        "pins whose test is gone, to delete from digests.txt: {stale:?}"
    );
}
