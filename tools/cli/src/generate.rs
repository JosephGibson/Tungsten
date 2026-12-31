//! `tungsten asset build` (redo 8.16, S-11): a game's families built by
//! their builders, as example 01's generator built its own (`D-223`), for
//! any game.
//!
//! The families built are those named; with none named, those whose stamp
//! changed or an owned file is missing (`--all` and `--check` take every
//! family); and every family that uses one of them, through every use. A
//! stamp is the SHA-256 of the family file, the builder's arguments, how this
//! CLI draws placeholders when the family has any, each input's game-relative
//! path and bytes, and the stamps of the families it uses; the last build's
//! are kept in `target/tungsten/stamps.json`.
//!
//! Builders run as child processes from the game's folder, which the
//! command polls with `try_wait` so it adds no thread, in waves of `uses`
//! and up to `--jobs` at once, each logging to
//! `target/tungsten/logs/<family>.log`. A builder writes its files under
//! `{out}` at their game-relative paths, its manifest entries as a fragment
//! at the manifest's path, and reads the game's files from `{stage}`: a
//! copy of the manifest's folder with the finished families' outputs laid
//! over it and the manifest as it will be written. Core's
//! [`ResolvedManifest::load`] loads the stage's manifest whole, every file
//! it names there, before anything is written.
//!
//! Every refusal comes first, naming the family: a builder that fails, its
//! log's end printed; an output under `target/` or `tools/families/`, or on
//! the inventory or the locks; an entry's path out of the manifest's folder
//! (`D-224`); two families making one file or one entry; a fragment core's
//! parse refuses, or an `expect` key naming an entry the family does not
//! make; an entry or a file over one no family owns that differs from it
//! (an entry beyond its `expect`), so a hand-made one is never overwritten;
//! the stage's manifest refused by core's load; a lock broken (`D-223`).
//!
//! A PNG compares by its size and pixels and an Aseprite file by its parsed
//! content, anything else by its bytes, and an unchanged file keeps its
//! bytes. The manifest is edited a value at a time, every other byte kept,
//! and the inventory (`tools/outputs.json`) records what each family owns;
//! the changed files, the removals, the manifest and the inventory are one
//! write set ([`write_set`]), then the stamps, then `tungsten check`.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write as _;
use std::fs::File;
use std::num::NonZero;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use anyhow::{Context, anyhow, bail};
use serde_json::{Map, Value, json};
use tungsten_core::assets::{ResolvedManifest, aseprite};

use crate::asset::{as_sheet, frame_id};
use crate::family::{self, Family};
use crate::level::{self, Layout, Write, Writer, game_relative, write_file, write_set};
use crate::sha256::{self, Sha256};
use crate::{check, placeholder, png};

/// `asset build`'s families and options.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four flags of the command line, none a state machine"
)]
pub(crate) struct BuildArgs {
    /// The families named; none for those whose stamp changed.
    pub(crate) families: Vec<String>,
    /// Every family.
    pub(crate) all: bool,
    /// Every family built fresh and nothing written; 1 on any drift. With
    /// families named, which only `asset lock` gives it, those alone.
    pub(crate) check: bool,
    /// The most builders at once; the machine's parallelism when `None`.
    pub(crate) jobs: Option<usize>,
    /// Report what would change, writing nothing.
    pub(crate) dry_run: bool,
    /// Leave out `tungsten check` after the writes.
    pub(crate) no_check: bool,
}

/// What each family owns, under the game's folder.
pub(crate) const INVENTORY: &str = "tools/outputs.json";
/// `D-223`'s locks.
pub(crate) const LOCKS: &str = "tools/locks.json";
/// The command line's own folder under the game's, machine-local.
pub(crate) const WORK: &str = "target/tungsten";
/// Each family's last stamp.
const STAMPS: &str = "target/tungsten/stamps.json";
/// The lines of a failed builder's log a refusal prints.
const LOG_TAIL: usize = 20;
/// The files a lock break or a drift lists before "and N more".
const SHOWN: usize = 8;

/// What a family owns, by the inventory.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Owned {
    /// Its manifest entries: `<section>.<id>`, `data.<kind>.<id>`, or a
    /// section owned whole.
    pub(crate) entries: BTreeSet<String>,
    /// Its files, game-relative.
    pub(crate) files: BTreeSet<String>,
    /// Its placeholders, game-relative.
    pub(crate) placeholders: BTreeSet<String>,
}

/// The inventory, by family.
pub(crate) type Inventory = BTreeMap<String, Owned>;

/// A family's lock (`D-223`): the day it was taken and each file's SHA-256.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Lock {
    pub(crate) date: String,
    pub(crate) files: BTreeMap<String, String>,
}

/// The locks, by family.
pub(crate) type Locks = BTreeMap<String, Lock>;

/// `value` with a two-space indent and a final newline, objects in key
/// order, as Python's `json.dumps(indent=2, sort_keys=True)` writes them.
pub(crate) fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).expect("JSON serializes") + "\n"
}

/// A JSON array of strings as a set; `what` names it in the error.
fn string_set(value: Option<&Value>, what: &str) -> anyhow::Result<BTreeSet<String>> {
    match value {
        None => Ok(BTreeSet::new()),
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| anyhow!("{what}: must be an array of strings"))
            })
            .collect(),
        Some(_) => bail!("{what}: must be an array of strings"),
    }
}

/// The game's inventory; empty when there is none.
///
/// # Errors
///
/// An inventory that does not read or is not one: a flat list from an
/// older generator goes before the first build, which adopts its files.
pub(crate) fn read_inventory(dir: &Path) -> anyhow::Result<Inventory> {
    let Some(text) = read_optional_text(&dir.join(INVENTORY))? else {
        return Ok(Inventory::new());
    };
    let json: Value =
        serde_json::from_str(&text).with_context(|| format!("'{INVENTORY}' is not JSON"))?;
    let Value::Object(families) = json else {
        bail!(
            "'{INVENTORY}' is no inventory of families, each {{ \"entries\", \"files\", \"placeholders\" }}: one an older generator wrote goes before the first build, which adopts the files that are equal"
        );
    };
    families
        .iter()
        .map(|(name, owned)| {
            let what = |field: &str| format!("'{INVENTORY}': {name}.{field}");
            Ok((
                name.clone(),
                Owned {
                    entries: string_set(owned.get("entries"), &what("entries"))?,
                    files: string_set(owned.get("files"), &what("files"))?,
                    placeholders: string_set(owned.get("placeholders"), &what("placeholders"))?,
                },
            ))
        })
        .collect()
}

/// The inventory's text: families and lists sorted, a two-space indent and
/// a final newline.
pub(crate) fn inventory_text(inventory: &Inventory) -> String {
    let families: Map<String, Value> = inventory
        .iter()
        .map(|(name, owned)| {
            (
                name.clone(),
                json!({ "entries": owned.entries, "files": owned.files, "placeholders": owned.placeholders }),
            )
        })
        .collect();
    pretty(&Value::Object(families))
}

/// The game's locks (`D-223`); none when it has no file.
///
/// # Errors
///
/// A locks file that does not read or is not in `D-223`'s format.
pub(crate) fn read_locks(dir: &Path) -> anyhow::Result<Locks> {
    let Some(text) = read_optional_text(&dir.join(LOCKS))? else {
        return Ok(Locks::new());
    };
    let json: Value =
        serde_json::from_str(&text).with_context(|| format!("'{LOCKS}' is not JSON"))?;
    let bad = || {
        anyhow!(
            "'{LOCKS}': expected {{ \"<family>\": {{ \"date\": \"YYYY-MM-DD\", \"files\": {{ \"<path>\": \"<sha256>\" }} }} }}"
        )
    };
    let Value::Object(families) = json else {
        return Err(bad());
    };
    families
        .iter()
        .map(|(name, lock)| {
            let date = lock.get("date").and_then(Value::as_str).ok_or_else(bad)?;
            let files = lock
                .get("files")
                .and_then(Value::as_object)
                .ok_or_else(bad)?
                .iter()
                .map(|(path, hash)| Ok((path.clone(), hash.as_str().ok_or_else(bad)?.to_owned())))
                .collect::<anyhow::Result<_>>()?;
            Ok((
                name.clone(),
                Lock {
                    date: date.to_owned(),
                    files,
                },
            ))
        })
        .collect()
}

/// The locks' text, byte for byte as 01's generator wrote it (`D-223`):
/// families and paths sorted, a two-space indent and a final newline.
pub(crate) fn locks_text(locks: &Locks) -> String {
    let families: Map<String, Value> = locks
        .iter()
        .map(|(name, lock)| {
            (
                name.clone(),
                json!({ "date": lock.date, "files": lock.files }),
            )
        })
        .collect();
    pretty(&Value::Object(families))
}

/// A file's text; `None` when it is not there.
fn read_optional_text(path: &Path) -> anyhow::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(anyhow!("cannot read '{}': {e}", path.display())),
    }
}

/// A file's bytes; `None` when it is not there.
fn read_optional(path: &Path) -> anyhow::Result<Option<Vec<u8>>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(anyhow!("cannot read '{}': {e}", path.display())),
    }
}

/// The last build's stamps; none when there are none or they do not read.
fn read_stamps(dir: &Path) -> BTreeMap<String, String> {
    std::fs::read_to_string(dir.join(STAMPS))
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|json| {
            json.as_object().map(|stamps| {
                stamps
                    .iter()
                    .filter_map(|(name, stamp)| Some((name.clone(), stamp.as_str()?.to_owned())))
                    .collect()
            })
        })
        .unwrap_or_default()
}

/// The game: its folder and its manifest.
pub(crate) struct Game {
    pub(crate) dir: PathBuf,
    pub(crate) manifest: PathBuf,
    /// The manifest's path from the game's folder, `/`-separated.
    pub(crate) manifest_rel: String,
    /// The manifest's folder from the game's, empty at its root.
    pub(crate) folder: String,
}

impl Game {
    pub(crate) fn open(dir: &Path) -> anyhow::Result<Self> {
        let manifest = level::manifest_file(dir)?;
        let manifest_rel = game_relative(dir, &manifest);
        if Path::new(&manifest_rel).is_absolute() || manifest_rel.starts_with("..") {
            bail!("the manifest '{manifest_rel}' is outside the game's folder");
        }
        let folder = manifest_rel
            .rsplit_once('/')
            .map_or_else(String::new, |(folder, _)| folder.to_owned());
        Ok(Self {
            dir: dir.to_path_buf(),
            manifest,
            manifest_rel,
            folder,
        })
    }

    /// An entry's `path`, which is relative to the manifest's folder, from
    /// the game's folder; `None` when it is absolute or climbs out of the
    /// manifest's folder (`D-224`'s lexical rule).
    pub(crate) fn entry_file(&self, path: &str) -> Option<String> {
        if path.starts_with(['/', '\\']) || Path::new(path).is_absolute() {
            return None;
        }
        let mut parts: Vec<&str> = Vec::new();
        for part in path.split(['/', '\\']) {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                part => parts.push(part),
            }
        }
        if !self.folder.is_empty() {
            parts.insert(0, &self.folder);
        }
        Some(parts.join("/"))
    }
}

/// An ownership key's path in the manifest: `[section, id]`,
/// `[data, kind, id]`, or a section owned whole.
pub(crate) fn key_path(key: &str) -> Vec<&str> {
    if family::WHOLE.contains(&key) {
        return vec![key];
    }
    if let Some((kind, id)) = key
        .strip_prefix("data.")
        .and_then(|rest| rest.split_once('.'))
    {
        return vec!["data", kind, id];
    }
    match key.split_once('.') {
        Some((section, id)) => vec![section, id],
        None => vec![key],
    }
}

/// A fragment's entries by ownership key.
pub(crate) fn entries_of(fragment: &Map<String, Value>) -> BTreeMap<String, Value> {
    let mut entries = BTreeMap::new();
    for (section, value) in fragment {
        if family::WHOLE.contains(&section.as_str()) {
            entries.insert(section.clone(), value.clone());
            continue;
        }
        for (id, entry) in value.as_object().into_iter().flatten() {
            if section == "data" {
                for (data_id, body) in entry.as_object().into_iter().flatten() {
                    entries.insert(format!("data.{id}.{data_id}"), body.clone());
                }
            } else {
                entries.insert(format!("{section}.{id}"), entry.clone());
            }
        }
    }
    entries
}

/// The value at `path` in `json`.
pub(crate) fn value_at<'a>(json: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(json, |value, name| value.get(*name))
}

/// Whether two JSON values are equal, numbers by value.
pub(crate) fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a == b || a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, a)| b.get(key).is_some_and(|b| same(a, b)))
        }
        (a, b) => a == b,
    }
}

/// An entry without its `expect` block.
fn without_expect(entry: &Value) -> Value {
    match entry {
        Value::Object(fields) => Value::Object(
            fields
                .iter()
                .filter(|(key, _)| *key != "expect")
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// Whether two files hold the same content: a PNG by its size and pixels,
/// an Aseprite file by its parsed content, anything else by its bytes.
pub(crate) fn same_content(path: &str, a: &[u8], b: &[u8]) -> bool {
    if a == b {
        return true;
    }
    let ext = path
        .rsplit_once('.')
        .map(|(_, ext)| ext.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" => png::same_pixels(a, b),
        "aseprite" | "ase" => same_aseprite(a, b),
        _ => false,
    }
}

/// Whether two Aseprite files parse to the same frames' composed pixels,
/// durations, tags and slices.
fn same_aseprite(a: &[u8], b: &[u8]) -> bool {
    let (Ok(a), Ok(b)) = (aseprite::parse(a), aseprite::parse(b)) else {
        return false;
    };
    a.width() == b.width()
        && a.height() == b.height()
        && a.durations() == b.durations()
        && a.tags() == b.tags()
        && a.slices() == b.slices()
        && (0..a.frame_count()).all(|frame| match (a.compose(frame), b.compose(frame)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        })
}

/// Whether `name` matches `pattern`, whose `*` stands for any run of
/// characters.
fn wildcard(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((head, tail)) => {
            name.starts_with(head)
                && (0..=name.len() - head.len().min(name.len())).any(|skip| {
                    let rest = &name[head.len()..];
                    rest.is_char_boundary(skip) && wildcard(tail, &rest[skip..])
                })
        }
    }
}

/// The files `pattern` names from the game's folder, game-relative and
/// sorted: a path, or a glob whose `*` matches within a folder's name and
/// `**` any depth of folders; `..` climbs out.
pub(crate) fn expand(dir: &Path, pattern: &str) -> Vec<String> {
    fn join(rel: &str, name: &str) -> String {
        if rel.is_empty() {
            name.to_owned()
        } else {
            format!("{rel}/{name}")
        }
    }
    fn names(dir: &Path, rel: &str) -> Vec<(String, bool)> {
        let mut names: Vec<(String, bool)> = std::fs::read_dir(dir.join(rel))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| {
                // A link to a folder is no folder here: `**` follows none.
                let is_dir = entry.file_type().is_ok_and(|kind| kind.is_dir());
                (entry.file_name().to_string_lossy().into_owned(), is_dir)
            })
            .collect();
        names.sort();
        names
    }
    fn walk(dir: &Path, rel: &str, parts: &[&str], found: &mut BTreeSet<String>) {
        let Some((first, rest)) = parts.split_first() else {
            if !rel.is_empty() && dir.join(rel).is_file() {
                found.insert(rel.to_owned());
            }
            return;
        };
        if *first == "**" {
            walk(dir, rel, rest, found);
            for (name, is_dir) in names(dir, rel) {
                // `**` from the game's folder leaves out the build's and
                // Git's.
                let skipped = rel.is_empty() && (name == "target" || name == ".git");
                if is_dir && !skipped {
                    walk(dir, &join(rel, &name), parts, found);
                }
            }
        } else if first.contains('*') {
            for (name, _) in names(dir, rel) {
                if wildcard(first, &name) {
                    walk(dir, &join(rel, &name), rest, found);
                }
            }
        } else {
            walk(dir, &join(rel, first), rest, found);
        }
    }
    let parts = parts(pattern);
    let mut found = BTreeSet::new();
    walk(dir, "", &parts, &mut found);
    found.into_iter().collect()
}

/// A path's or a glob's parts, `/` or `\\` apart, without empty ones and
/// `.`.
fn parts(pattern: &str) -> Vec<&str> {
    pattern
        .split(['/', '\\'])
        .filter(|part| !part.is_empty() && *part != ".")
        .collect()
}

/// The families in an order where each comes after those it uses.
fn topological(families: &[Family], index: &BTreeMap<String, usize>) -> Vec<usize> {
    fn visit(
        at: usize,
        families: &[Family],
        index: &BTreeMap<String, usize>,
        done: &mut [bool],
        order: &mut Vec<usize>,
    ) {
        if done[at] {
            return;
        }
        done[at] = true;
        for used in &families[at].uses {
            visit(index[used], families, index, done, order);
        }
        order.push(at);
    }
    let mut done = vec![false; families.len()];
    let mut order = Vec::with_capacity(families.len());
    for at in 0..families.len() {
        visit(at, families, index, &mut done, &mut order);
    }
    order
}

/// Every file a family made by the inventory, and the inventory and the
/// locks: never an input.
fn excluded(inventory: &Inventory) -> BTreeSet<String> {
    let mut files: BTreeSet<String> = inventory
        .values()
        .flat_map(|owned| owned.files.iter().chain(&owned.placeholders).cloned())
        .collect();
    files.insert(INVENTORY.to_owned());
    files.insert(LOCKS.to_owned());
    files
}

/// Each family's stamp, by its place in `families`. A path among the
/// inputs that names no file stamps as absent, so the file's coming
/// changes the stamp. A family that has placeholders by `inventory`, a
/// builder or not, stamps how they are drawn.
fn stamps(
    dir: &Path,
    families: &[Family],
    index: &BTreeMap<String, usize>,
    inventory: &Inventory,
) -> anyhow::Result<Vec<String>> {
    let excluded = excluded(inventory);
    let mut stamps = vec![String::new(); families.len()];
    for at in topological(families, index) {
        let family = &families[at];
        let mut files = BTreeSet::from([family.file.clone()]);
        let mut absent = BTreeSet::new();
        for pattern in &family.inputs {
            let found = expand(dir, pattern);
            if found.is_empty() && !pattern.contains('*') {
                absent.insert(parts(pattern).join("/"));
            }
            files.extend(found);
        }
        let mut hash = Sha256::new();
        hash.framed(b"tungsten asset stamp 1");
        hash.framed(b"builder");
        for arg in family.builder.iter().flatten() {
            hash.framed(arg.as_bytes());
        }
        let owned = inventory.get(&family.name);
        if owned.is_some_and(|owned| !owned.placeholders.is_empty()) {
            hash.framed(b"placeholders");
            hash.framed(placeholder::DRAWING);
        }
        hash.framed(b"inputs");
        for path in files.iter().filter(|path| !excluded.contains(*path)) {
            let bytes = std::fs::read(dir.join(path))
                .with_context(|| format!("{}: cannot read the input '{path}'", family.file))?;
            hash.framed(b"file");
            hash.framed(path.as_bytes());
            hash.framed(&bytes);
        }
        for path in absent.iter().filter(|path| !excluded.contains(*path)) {
            hash.framed(b"absent");
            hash.framed(path.as_bytes());
        }
        hash.framed(b"uses");
        let used: BTreeSet<&String> = family.uses.iter().collect();
        for name in used {
            hash.framed(name.as_bytes());
            hash.framed(stamps[index[name]].as_bytes());
        }
        stamps[at] = sha256::hex(&hash.finish());
    }
    Ok(stamps)
}

/// The selected families in waves: each family in the wave after the last
/// of those it uses that are built too, each wave in name order.
fn waves(
    families: &[Family],
    index: &BTreeMap<String, usize>,
    selected: &BTreeSet<usize>,
) -> Vec<Vec<usize>> {
    let mut depth: BTreeMap<usize, usize> = BTreeMap::new();
    for at in topological(families, index) {
        if !selected.contains(&at) {
            continue;
        }
        let level = families[at]
            .uses
            .iter()
            .filter_map(|used| depth.get(&index[used]).map(|level| level + 1))
            .max()
            .unwrap_or(0);
        depth.insert(at, level);
    }
    let mut waves: Vec<Vec<usize>> = Vec::new();
    for (at, level) in depth {
        if waves.len() <= level {
            waves.resize(level + 1, Vec::new());
        }
        waves[level].push(at);
    }
    waves
}

/// The build's own folder, `target/tungsten/build-<pid>/`, removed when
/// the command ends.
struct Work {
    root: PathBuf,
    logs: PathBuf,
}

impl Work {
    fn new(dir: &Path) -> anyhow::Result<Self> {
        let root = dir.join(WORK).join(format!("build-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let logs = dir.join(WORK).join("logs");
        for folder in [root.join("out"), root.join("stage"), logs.clone()] {
            std::fs::create_dir_all(&folder)
                .with_context(|| format!("cannot make '{}'", folder.display()))?;
        }
        Ok(Self { root, logs })
    }

    fn out(&self, family: &str) -> PathBuf {
        self.root.join("out").join(family)
    }

    fn stage(&self) -> PathBuf {
        self.root.join("stage")
    }

    fn log(&self, family: &str) -> PathBuf {
        self.logs.join(format!("{family}.log"))
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Copies the folder `from` to `to`, files as copies, never links; `skip`
/// names entries of `from` itself left out. A link to a file is copied as
/// the file; a link to a folder is left out, since following it could
/// leave the game or loop.
fn copy_tree(from: &Path, to: &Path, skip: &[&str]) -> anyhow::Result<()> {
    std::fs::create_dir_all(to).with_context(|| format!("cannot make '{}'", to.display()))?;
    for entry in
        std::fs::read_dir(from).with_context(|| format!("cannot read '{}'", from.display()))?
    {
        let entry = entry?;
        let name = entry.file_name();
        if skip.iter().any(|skipped| name == *skipped) {
            continue;
        }
        let (source, dest) = (entry.path(), to.join(&name));
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&source, &dest, &[])?;
        } else if kind.is_file() || (kind.is_symlink() && source.is_file()) {
            std::fs::copy(&source, &dest)
                .with_context(|| format!("cannot copy '{}'", source.display()))?;
        }
    }
    Ok(())
}

/// The files under `root`, `/`-separated from it and sorted.
///
/// # Errors
///
/// A link, which could lead out of the game.
fn files_under(root: &Path) -> anyhow::Result<Vec<String>> {
    fn walk(dir: &Path, rel: &str, found: &mut Vec<String>) -> anyhow::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let rel = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                bail!("its output '{rel}' is a link; a builder writes files");
            } else if kind.is_dir() {
                walk(&entry.path(), &rel, found)?;
            } else {
                found.push(rel);
            }
        }
        Ok(())
    }
    let mut found = Vec::new();
    walk(root, "", &mut found)?;
    found.sort();
    Ok(found)
}

/// Why a family may not make `rel`, a game-relative file; `None` when it
/// may.
fn refused_output(rel: &str) -> Option<&'static str> {
    if rel == "target" || rel.starts_with("target/") {
        Some("is under target/, the build's own folder")
    } else if rel.starts_with(&format!("{}/", family::FOLDER)) {
        Some("is under tools/families/, the family files' folder")
    } else if rel == INVENTORY || rel == LOCKS {
        Some("is the inventory or the locks, which the command writes")
    } else {
        None
    }
}

/// What one family's build made.
#[derive(Debug, Default)]
pub(crate) struct Made {
    /// Its files by game-relative path, its placeholders among them.
    pub(crate) files: BTreeMap<String, Vec<u8>>,
    /// Its entries by ownership key, each with its `expect` block.
    pub(crate) entries: BTreeMap<String, Value>,
    /// Its placeholders' paths (redo 8.16): the files of its family file's
    /// entries that no builder made.
    pub(crate) placeholders: BTreeSet<String>,
}

/// Runs one wave's builders, up to `jobs` at once.
///
/// # Errors
///
/// A builder that cannot start or exits other than 0, each named with its
/// log's end, once the wave's others have ended.
fn run_wave(
    game: &Game,
    families: &[Family],
    wave: &[usize],
    work: &Work,
    jobs: usize,
) -> anyhow::Result<()> {
    let mut queue: VecDeque<usize> = wave
        .iter()
        .copied()
        .filter(|&at| families[at].builder.is_some())
        .collect();
    let mut running: Vec<(usize, Child)> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    while !queue.is_empty() || !running.is_empty() {
        while running.len() < jobs && failed.is_empty() {
            let Some(at) = queue.pop_front() else { break };
            match spawn(game, &families[at], work) {
                Ok(child) => running.push((at, child)),
                Err(e) => failed.push(format!("{e:#}")),
            }
        }
        if !failed.is_empty() {
            queue.clear();
        }
        let mut at = 0;
        while at < running.len() {
            match running[at].1.try_wait() {
                Ok(None) => at += 1,
                Ok(Some(status)) => {
                    let (family, _) = running.swap_remove(at);
                    if !status.success() {
                        let how = match status.code() {
                            Some(code) => format!("exited with {code}"),
                            None => format!("ended: {status}"),
                        };
                        let name = &families[family].name;
                        failed.push(failure(name, &game.dir, &work.log(name), &how));
                    }
                }
                Err(e) => {
                    let (family, mut child) = running.swap_remove(at);
                    let _ = child.kill();
                    let _ = child.wait();
                    failed.push(format!(
                        "{}: cannot wait on its builder, stopped: {e}",
                        families[family].name
                    ));
                }
            }
        }
        if !running.is_empty() {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        bail!("{}\nnothing written", failed.join("\n"))
    }
}

/// A failed builder's refusal: its family, how it ended and the last
/// lines of its log, named from the game's folder `dir`.
fn failure(family: &str, dir: &Path, log_path: &Path, how: &str) -> String {
    let log = game_relative(dir, log_path);
    let bytes = std::fs::read(log_path).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().collect();
    let tail = &lines[lines.len().saturating_sub(LOG_TAIL)..];
    if tail.is_empty() {
        return format!("{family}: its builder {how}; its log {log} is empty");
    }
    let mut message = format!("{family}: its builder {how}; the last lines of {log}:");
    for line in tail {
        message.push_str("\n  ");
        message.push_str(line);
    }
    message
}

/// Starts `family`'s builder: `{out}` and `{stage}` replaced in each
/// argument, run from the game's folder with the same in its environment,
/// its output to its log.
fn spawn(game: &Game, family: &Family, work: &Work) -> anyhow::Result<Child> {
    let command = family.builder.as_deref().unwrap_or_default();
    let out = work.out(&family.name);
    let stage = work.stage();
    std::fs::create_dir_all(&out)
        .with_context(|| format!("{}: cannot make '{}'", family.name, out.display()))?;
    let (out_text, stage_text) = (out.to_string_lossy(), stage.to_string_lossy());
    let fill = |arg: &str| {
        arg.replace("{out}", &out_text)
            .replace("{stage}", &stage_text)
    };
    let mut program = PathBuf::from(fill(&command[0]));
    // A relative program with a folder runs from the game's folder, which
    // the system leaves to each platform.
    if program.is_relative() && program.components().count() > 1 {
        program = game.dir.join(program);
    }
    let log_path = work.log(&family.name);
    let log = File::create(&log_path)
        .with_context(|| format!("{}: cannot write '{}'", family.name, log_path.display()))?;
    Command::new(&program)
        .args(command[1..].iter().map(|arg| fill(arg)))
        .current_dir(&game.dir)
        .env("TUNGSTEN_ASSET_FAMILY", &family.name)
        .env("TUNGSTEN_ASSET_OUT", &out)
        .env("TUNGSTEN_ASSET_STAGE", &stage)
        .env("TUNGSTEN_GAME", &game.dir)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .spawn()
        .with_context(|| format!("{}: cannot run its builder `{}`", family.name, command[0]))
}

/// What `family`'s builder made: its files, its fragment's entries and its
/// family file's, each with its `expect` block.
fn collect(game: &Game, family: &Family, work: &Work) -> anyhow::Result<Made> {
    let name = &family.name;
    let out = work.out(name);
    let mut made = Made::default();
    let mut fragment = Map::new();
    if out.is_dir() {
        for rel in files_under(&out).map_err(|e| anyhow!("{name}: {e:#}"))? {
            let bytes = std::fs::read(out.join(&rel))
                .with_context(|| format!("{name}: cannot read its output '{rel}'"))?;
            if rel == game.manifest_rel {
                let json: Value = serde_json::from_slice(&bytes)
                    .with_context(|| format!("{name}: its fragment '{rel}' is not JSON"))?;
                let Value::Object(map) = json else {
                    bail!("{name}: its fragment '{rel}' is no JSON object");
                };
                family::check_assets(&map)
                    .map_err(|e| anyhow!("{name}: its fragment '{rel}': {e}"))?;
                fragment = map;
                continue;
            }
            if let Some(why) = refused_output(&rel) {
                bail!("{name}: its output '{rel}' {why}; nothing written");
            }
            made.files.insert(rel, bytes);
        }
    }
    made.entries = entries_of(&family.assets);
    for (key, entry) in entries_of(&fragment) {
        if made.entries.contains_key(&key) {
            bail!(
                "{name}: `{key}` is in {}'s assets and in its fragment; one gives it",
                family.file
            );
        }
        made.entries.insert(key, entry);
    }
    for (key, block) in &family.expect {
        let Some(fields) = made.entries.get_mut(key).and_then(Value::as_object_mut) else {
            bail!("{name}: expect.{key} names an entry it does not make; nothing written");
        };
        if fields.contains_key("expect") {
            bail!(
                "{name}: `{key}` has an expect block in its fragment and in {}",
                family.file
            );
        }
        fields.insert("expect".to_owned(), block.clone());
    }
    for (key, entry) in &made.entries {
        let Some(path) = entry.get("path").and_then(Value::as_str) else {
            continue;
        };
        match game.entry_file(path) {
            None => bail!(
                "{name}: `{key}`'s path `{path}` is absolute or climbs out of the manifest's folder (D-224); nothing written"
            ),
            Some(rel) => {
                if let Some(why) = refused_output(&rel) {
                    bail!("{name}: `{key}`'s file '{rel}' {why}; nothing written");
                }
            }
        }
    }
    Ok(made)
}

/// Adds `family`'s placeholders to `made` ([`placeholder`]): a file for
/// each entry of its family file's `assets` whose file its builder did not
/// make, no other family makes and the game holds no hand-made one of (a
/// file no family made, which stands). Sprites, sheets, sounds and
/// animations take one, in that order, so a clip whose `expect` names no
/// `sprites` plays the family's first sheet's frames, else its first
/// sprite.
///
/// # Errors
///
/// An entry of another section with no file, or a placeholder that cannot
/// be made, named.
fn add_placeholders(
    family: &Family,
    game: &Game,
    made: &mut Made,
    claims: &Claims,
    stage: &Path,
) -> anyhow::Result<()> {
    let name = &family.name;
    let declared = entries_of(&family.assets);
    let rank = |key: &str| {
        let section = key_path(key)[0];
        (placeholder::SECTIONS.iter())
            .position(|taken| *taken == section)
            .unwrap_or(placeholder::SECTIONS.len())
    };
    let mut keys: Vec<&String> = declared.keys().collect();
    keys.sort_by_key(|key| rank(key));
    for key in keys {
        let entry = &made.entries[key];
        let Some(rel) =
            (entry.get("path").and_then(Value::as_str)).and_then(|path| game.entry_file(path))
        else {
            continue;
        };
        let theirs = claims.files.get(&rel).is_some_and(|owner| owner != name);
        let unowned = !claims.files.contains_key(&rel) && !claims.formerly_files.contains_key(&rel);
        let hand_made = unowned && stage.join(&rel).is_file();
        if made.files.contains_key(&rel) || theirs || hand_made {
            continue;
        }
        let section = key_path(key)[0];
        let bytes = match section {
            "sprites" => placeholder::sprite(key, entry),
            "sheets" => placeholder::sheet(key, entry),
            "sounds" => placeholder::sound(entry),
            "animations" => placeholder::clip(entry, &clip_sprites(made, game, stage)),
            _ => bail!(
                "{name}: `{key}` names '{rel}', which no builder made; `{section}` entries take no placeholder, nothing written"
            ),
        }
        .map_err(|e| anyhow!("{name}: `{key}`'s placeholder: {e}; nothing written"))?;
        made.files.insert(rel.clone(), bytes);
        made.placeholders.insert(rel);
    }
    Ok(())
}

/// The sprites a placeholder clip plays when its `expect` names none: the
/// first sheet's frames among `made`'s entries, as core names them, else its
/// first sprite.
fn clip_sprites(made: &Made, game: &Game, stage: &Path) -> Vec<String> {
    let first = |section: &str| {
        (made.entries.iter())
            .find(|(key, _)| key.starts_with(section) && key[section.len()..].starts_with('.'))
    };
    if let Some((key, entry)) = first("sheets") {
        let id = &key["sheets.".len()..];
        let sheet = as_sheet(entry);
        let count = sheet_frames(made, game, entry, stage) as usize;
        return (0..count)
            .map(|n| frame_id(id, sheet.as_ref(), n))
            .collect();
    }
    first("sprites")
        .map(|(key, _)| vec![key["sprites.".len()..].to_owned()])
        .unwrap_or_default()
}

/// How many frames a sheet entry registers: its `count` or one a name, else
/// its `expect.count`, else the whole cells of its image, made or in the
/// stage; at least 1.
fn sheet_frames(made: &Made, game: &Game, entry: &Value, stage: &Path) -> u32 {
    let count = |field: &Value| field.as_u64().and_then(|n| u32::try_from(n).ok());
    if let Some(n) = as_sheet(entry).and_then(|sheet| sheet.frame_count()) {
        return n.max(1);
    }
    if let Some(n) = entry.pointer("/expect/count").and_then(count) {
        return n.max(1);
    }
    let frame = entry
        .get("frame")
        .and_then(|frame| Some([count(frame.get(0)?)?, count(frame.get(1)?)?]));
    let rel = (entry.get("path").and_then(Value::as_str)).and_then(|path| game.entry_file(path));
    let bytes = rel.and_then(|rel| {
        made.files
            .get(&rel)
            .cloned()
            .or_else(|| std::fs::read(stage.join(&rel)).ok())
    });
    match (frame, bytes.as_deref().and_then(png_size)) {
        (Some([w, h]), Some([width, height])) if w > 0 && h > 0 => {
            ((width / w) * (height / h)).max(1)
        }
        _ => 1,
    }
}

/// A PNG's `[width, height]`, read from its header.
fn png_size(bytes: &[u8]) -> Option<[u32; 2]> {
    let header = bytes.get(..24)?;
    (header[..8] == *b"\x89PNG\r\n\x1a\n" && header[12..16] == *b"IHDR").then(|| {
        let word = |at: usize| {
            u32::from_be_bytes([header[at], header[at + 1], header[at + 2], header[at + 3]])
        };
        [word(16), word(20)]
    })
}

/// The manifest as the build will write it, and its JSON.
struct Manifest {
    text: String,
    json: Value,
}

impl Manifest {
    fn new(text: String, name: &str) -> anyhow::Result<Self> {
        let json = serde_json::from_str(&text).with_context(|| format!("'{name}' is not JSON"))?;
        Ok(Self { text, json })
    }
}

/// `text` with the value at `path` made `new` from `old`, a member at a
/// time where both are objects, so only the bytes that differ move.
fn edit(text: &str, path: &[&str], old: Option<&Value>, new: Option<&Value>) -> Option<String> {
    match (old, new) {
        (None, None) => Some(text.to_owned()),
        (None, Some(new)) => {
            let (key, parent) = path.split_last()?;
            level::insert_member(text, parent, key, new)
        }
        (Some(_), None) => level::remove_member(text, path),
        (Some(old), Some(new)) if same(old, new) => Some(text.to_owned()),
        (Some(Value::Object(old)), Some(Value::Object(new))) => {
            let mut text = text.to_owned();
            let mut inner = path.to_vec();
            for key in old.keys().filter(|key| !new.contains_key(*key)) {
                inner.push(key);
                text = level::remove_member(&text, &inner)?;
                inner.pop();
            }
            for (key, value) in new {
                inner.push(key);
                text = edit(&text, &inner, old.get(key), Some(value))?;
                inner.pop();
            }
            Some(text)
        }
        (Some(_), Some(new)) => level::replace_value(text, path, new),
    }
}

/// Who owns each entry and file as the build goes, and who did before.
struct Claims {
    /// The families not built, by the inventory, and each built family's
    /// once it finishes.
    entries: BTreeMap<String, String>,
    files: BTreeMap<String, String>,
    /// What the families built owned before, by the inventory.
    formerly_entries: BTreeMap<String, String>,
    formerly_files: BTreeMap<String, String>,
    /// The files claimed this build as placeholders, which a builder's
    /// file takes over.
    placeholders: BTreeSet<String>,
}

impl Claims {
    fn new(inventory: &Inventory, rebuilt: &BTreeSet<String>) -> Self {
        let mut claims = Self {
            entries: BTreeMap::new(),
            files: BTreeMap::new(),
            formerly_entries: BTreeMap::new(),
            formerly_files: BTreeMap::new(),
            placeholders: BTreeSet::new(),
        };
        for (name, owned) in inventory {
            let (entries, files) = if rebuilt.contains(name) {
                (&mut claims.formerly_entries, &mut claims.formerly_files)
            } else {
                (&mut claims.entries, &mut claims.files)
            };
            entries.extend(owned.entries.iter().map(|key| (key.clone(), name.clone())));
            files.extend(
                owned
                    .files
                    .iter()
                    .chain(&owned.placeholders)
                    .map(|rel| (rel.clone(), name.clone())),
            );
        }
        claims
    }

    /// Claims `made` for `family`, editing the manifest: a new entry
    /// inserted, a changed one edited, and those it owned and makes no
    /// more, which nothing has claimed, removed. Returns the placeholders
    /// of families claimed before that its builder's files take over, each
    /// with its family.
    ///
    /// # Errors
    ///
    /// An entry or a file another family makes; an entry over one no
    /// family owns that differs from it beyond `expect`; a manifest that
    /// cannot be edited in place.
    fn claim(
        &mut self,
        name: &str,
        made: &Made,
        manifest: &mut Manifest,
        manifest_rel: &str,
    ) -> anyhow::Result<Vec<(String, String)>> {
        let cannot = |key: &str| {
            anyhow!(
                "{name}: cannot edit `{key}` in '{manifest_rel}' and keep its formatting; nothing written"
            )
        };
        let mut text = manifest.text.clone();
        for (key, value) in &made.entries {
            if let Some(owner) = self.entries.get(key).filter(|owner| *owner != name) {
                bail!(
                    "{name}: `{key}` is {owner}'s entry too; one family makes an entry, nothing written"
                );
            }
            let path = key_path(key);
            let old = value_at(&manifest.json, &path);
            if let Some(old) = old {
                let owned = self.formerly_entries.contains_key(key);
                if !owned && !same(&without_expect(old), &without_expect(value)) {
                    bail!(
                        "{name}: `{key}` differs from '{manifest_rel}'s, which no family owns: {} there, {} made; a family adopts an entry only when the two are equal but for expect, nothing written",
                        level::lay_out(old, &Layout::OneLine),
                        level::lay_out(value, &Layout::OneLine)
                    );
                }
            }
            text = edit(&text, &path, old, Some(value)).ok_or_else(|| cannot(key))?;
            self.entries.insert(key.clone(), name.to_owned());
        }
        let mut taken = Vec::new();
        for rel in made.files.keys() {
            let placeholder = made.placeholders.contains(rel);
            if let Some(owner) = self.files.get(rel).filter(|owner| *owner != name) {
                if placeholder || !self.placeholders.contains(rel) {
                    bail!(
                        "{name}: '{rel}' is {owner}'s file too; one family makes a file, nothing written"
                    );
                }
                taken.push((owner.clone(), rel.clone()));
            }
            self.files.insert(rel.clone(), name.to_owned());
            if placeholder {
                self.placeholders.insert(rel.clone());
            } else {
                self.placeholders.remove(rel);
            }
        }
        text = self.release(name, &manifest.json, text, &cannot)?;
        *manifest = Manifest::new(text, manifest_rel)?;
        Ok(taken)
    }

    /// `text` without the entries `name` owned and no family claims.
    fn release(
        &self,
        name: &str,
        json: &Value,
        mut text: String,
        cannot: &dyn Fn(&str) -> anyhow::Error,
    ) -> anyhow::Result<String> {
        let gone = self
            .formerly_entries
            .iter()
            .filter(|(key, owner)| *owner == name && !self.entries.contains_key(*key));
        for (key, _) in gone {
            let path = key_path(key);
            if let Some(old) = value_at(json, &path) {
                text = edit(&text, &path, Some(old), None).ok_or_else(|| cannot(key))?;
            }
        }
        Ok(text)
    }

    /// The files the families built owned before and no family claims.
    fn gone_files(&self) -> BTreeMap<String, String> {
        self.formerly_files
            .iter()
            .filter(|(rel, _)| !self.files.contains_key(*rel))
            .map(|(rel, owner)| (rel.clone(), owner.clone()))
            .collect()
    }
}

/// Lays the finished families' files over the stage, takes out those no
/// family makes any more, and writes the manifest as it will be written.
fn lay(
    game: &Game,
    work: &Work,
    made: &[&Made],
    gone: &BTreeMap<String, String>,
    manifest: &Manifest,
) -> anyhow::Result<()> {
    let stage = work.stage();
    for output in made {
        for (rel, bytes) in &output.files {
            let path = stage.join(rel);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, bytes)
                .with_context(|| format!("cannot write '{}'", path.display()))?;
        }
    }
    for rel in gone.keys() {
        let _ = std::fs::remove_file(stage.join(rel));
    }
    let path = stage.join(&game.manifest_rel);
    std::fs::write(&path, &manifest.text)
        .with_context(|| format!("cannot write '{}'", path.display()))
}

/// What became of a made file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fate {
    /// Not in the game: written.
    New,
    /// In the game with other content: written.
    Changed,
    /// In the game with the same content: kept, its bytes and time.
    Kept,
}

/// The build's result: its report, `false` when `--check` found drift,
/// and each family built.
#[derive(Debug)]
pub(crate) struct Outcome {
    pub(crate) lines: Vec<String>,
    pub(crate) passed: bool,
    /// Each family built, by name: what `asset lock` holds the game to.
    pub(crate) built: BTreeMap<String, Built>,
}

/// One family as the build made it.
#[derive(Debug, Default)]
pub(crate) struct Built {
    /// Each file it makes, by game-relative path, and what became of it.
    pub(crate) files: BTreeMap<String, Fate>,
    /// The files it made before and makes no more that the game holds.
    pub(crate) obsolete: BTreeSet<String>,
    /// Its placeholders, among its files.
    pub(crate) placeholders: BTreeSet<String>,
}

/// Runs `args` on the game in `dir`: the report printed, then the game's
/// check unless `--no-check`, `--dry-run` or `--check`; `false` when the
/// build found drift or the check found errors.
pub(crate) fn run(dir: &Path, args: &BuildArgs) -> anyhow::Result<bool> {
    let outcome = build(dir, args, &mut write_file)?;
    for line in &outcome.lines {
        println!("{line}");
    }
    if !outcome.passed {
        return Ok(false);
    }
    if args.no_check || args.dry_run || args.check {
        return Ok(true);
    }
    check::run(dir, None)
}

/// "a, b and 3 more" for `items`.
pub(crate) fn some(items: &[String]) -> String {
    let shown = items.len().min(SHOWN);
    let mut text = items[..shown].join(", ");
    if items.len() > shown {
        let _ = write!(text, " and {} more", items.len() - shown);
    }
    text
}

/// Builds the families `args` takes in the game in `dir`, writing through
/// `write` unless `--check` or `--dry-run`. Returns the report.
///
/// # Errors
///
/// Any refusal (see the module's), with nothing written; a write that
/// fails, with what it wrote put back.
pub(crate) fn build(
    dir: &Path,
    args: &BuildArgs,
    write: &mut Writer<'_>,
) -> anyhow::Result<Outcome> {
    let game = Game::open(dir)?;
    let families = family::load(dir)?;
    if families.is_empty() {
        bail!(
            "no family files in {}: each is <name>.json there (`tungsten schema family`)",
            family::FOLDER
        );
    }
    let index: BTreeMap<String, usize> = (families.iter().enumerate())
        .map(|(at, family)| (family.name.clone(), at))
        .collect();
    let all_names: Vec<&str> = families.iter().map(|f| f.name.as_str()).collect();
    for name in &args.families {
        if !index.contains_key(name) {
            bail!(
                "no family `{name}`: the game's are {}",
                all_names.join(", ")
            );
        }
    }
    let inventory = read_inventory(dir)?;
    let locks = read_locks(dir)?;
    let stamps_now = stamps(dir, &families, &index, &inventory)?;
    let old_stamps = read_stamps(dir);

    // The families built: those asked for, and every family that uses one.
    let named = !args.families.is_empty();
    let mut selected: BTreeSet<usize> = if args.all || (args.check && !named) {
        (0..families.len()).collect()
    } else if named {
        args.families.iter().map(|name| index[name]).collect()
    } else {
        (0..families.len())
            .filter(|&at| {
                let name = &families[at].name;
                let missing = inventory.get(name).is_some_and(|owned| {
                    owned
                        .files
                        .iter()
                        .chain(&owned.placeholders)
                        .any(|rel| !dir.join(rel).is_file())
                });
                old_stamps.get(name) != Some(&stamps_now[at]) || missing
            })
            .collect()
    };
    // `asset lock`'s fresh build makes the families it names alone.
    let users_of = |selected: &BTreeSet<usize>| -> Vec<usize> {
        (0..families.len())
            .filter(|at| !selected.contains(at))
            .filter(|&at| {
                families[at]
                    .uses
                    .iter()
                    .any(|used| selected.contains(&index[used]))
            })
            .collect()
    };
    if !args.check {
        loop {
            let users = users_of(&selected);
            if users.is_empty() {
                break;
            }
            selected.extend(users);
        }
    }
    // Families the inventory names with no family file make nothing now.
    let orphans: Vec<String> = if named {
        Vec::new()
    } else {
        inventory
            .keys()
            .filter(|name| !index.contains_key(*name))
            .cloned()
            .collect()
    };
    if selected.is_empty() && orphans.is_empty() {
        return Ok(Outcome {
            lines: vec![
                "nothing to build: each family's stamp holds and its files are there".to_owned(),
            ],
            passed: true,
            built: BTreeMap::new(),
        });
    }
    let waves = waves(&families, &index, &selected);
    let rebuilt: BTreeSet<String> = (selected.iter().map(|&at| families[at].name.clone()))
        .chain(orphans.iter().cloned())
        .collect();

    // The stage: the manifest's folder, copied.
    let work = Work::new(dir)?;
    let skip: &[&str] = if game.folder.is_empty() {
        &["target", ".git"]
    } else {
        &[]
    };
    copy_tree(
        &dir.join(&game.folder),
        &work.stage().join(&game.folder),
        skip,
    )?;
    let original = std::fs::read_to_string(&game.manifest)
        .with_context(|| format!("cannot read '{}'", game.manifest_rel))?;
    let mut manifest = Manifest::new(original.clone(), &game.manifest_rel)?;
    let original_json = manifest.json.clone();
    let mut claims = Claims::new(&inventory, &rebuilt);
    let jobs = args
        .jobs
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(1, NonZero::get))
        .max(1);
    let mut made: BTreeMap<usize, Made> = BTreeMap::new();
    for wave in &waves {
        run_wave(&game, &families, wave, &work, jobs)?;
        for &at in wave {
            let mut output = collect(&game, &families[at], &work)?;
            add_placeholders(&families[at], &game, &mut output, &claims, &work.stage())?;
            let taken = claims.claim(
                &families[at].name,
                &output,
                &mut manifest,
                &game.manifest_rel,
            )?;
            // A builder's file in the place of an earlier family's
            // placeholder: the placeholder goes.
            for (owner, rel) in taken {
                let earlier = made
                    .get_mut(&index[&owner])
                    .expect("a claimed family is made");
                earlier.files.remove(&rel);
                earlier.placeholders.remove(&rel);
            }
            made.insert(at, output);
        }
        let finished: Vec<&Made> = wave.iter().map(|at| &made[at]).collect();
        lay(&game, &work, &finished, &claims.gone_files(), &manifest)?;
    }
    for orphan in &orphans {
        let cannot = |key: &str| {
            anyhow!(
                "{orphan}: cannot remove `{key}` from '{}' and keep its formatting; nothing written",
                game.manifest_rel
            )
        };
        let text = claims.release(orphan, &manifest.json, manifest.text.clone(), &cannot)?;
        manifest = Manifest::new(text, &game.manifest_rel)?;
    }
    let gone = claims.gone_files();
    lay(&game, &work, &[], &gone, &manifest)?;
    ResolvedManifest::load(work.stage().join(&game.manifest_rel)).map_err(|e| {
        anyhow!(
            "'{}' as the build would write it does not load: {e}; nothing written",
            game.manifest_rel
        )
    })?;

    // Each made file against the game's, and the locks.
    let mut fates: BTreeMap<usize, BTreeMap<String, Fate>> = BTreeMap::new();
    let mut lines: Vec<String> = Vec::new();
    let mut breaks: Vec<String> = Vec::new();
    // Locked files the game holds other bytes of, which the build puts
    // back: drift for `--check`.
    let mut misses: Vec<String> = Vec::new();
    for (&at, output) in &made {
        let name = &families[at].name;
        let mut fate = BTreeMap::new();
        let mut leave: BTreeMap<&str, String> = BTreeMap::new();
        for (rel, bytes) in &output.files {
            let tree = read_optional(&dir.join(rel))?;
            let kept = match &tree {
                None => {
                    fate.insert(rel.clone(), Fate::New);
                    false
                }
                Some(tree) if same_content(rel, tree, bytes) => {
                    fate.insert(rel.clone(), Fate::Kept);
                    true
                }
                Some(_) => {
                    if !claims.formerly_files.contains_key(rel) {
                        bail!(
                            "{name}: '{rel}' differs from the game's, which no family owns: a family adopts a file only when the two hold the same content, nothing written"
                        );
                    }
                    fate.insert(rel.clone(), Fate::Changed);
                    false
                }
            };
            let left = sha256::hex_digest(if kept {
                tree.as_deref().unwrap_or(bytes)
            } else {
                bytes
            });
            let locked = locks.get(name).and_then(|lock| lock.files.get(rel));
            if let (Some(locked), Some(tree)) = (locked, &tree)
                && *locked == left
                && sha256::hex_digest(tree) != left
            {
                misses.push(format!(
                    "lock: '{rel}' ({name}) in the game is not its locked file, which the build puts back"
                ));
            }
            leave.insert(rel, left);
        }
        if let Some(lock) = locks.get(name)
            && let Some(broken) = lock_break(name, lock, &leave)
        {
            breaks.push(broken);
        }
        fates.insert(at, fate);
    }
    for orphan in &orphans {
        if let Some(lock) = locks.get(orphan)
            && let Some(broken) = lock_break(orphan, lock, &BTreeMap::new())
        {
            breaks.push(broken);
        }
    }

    // The new inventory.
    let mut new_inventory = inventory.clone();
    for orphan in &orphans {
        new_inventory.remove(orphan);
    }
    for (&at, output) in &made {
        let name = &families[at].name;
        new_inventory.insert(
            name.clone(),
            Owned {
                entries: output.entries.keys().cloned().collect(),
                files: (output.files.keys())
                    .filter(|rel| !output.placeholders.contains(*rel))
                    .cloned()
                    .collect(),
                placeholders: output.placeholders.clone(),
            },
        );
    }
    let old_inventory_text = read_optional_text(&dir.join(INVENTORY))?;
    let new_inventory_text = inventory_text(&new_inventory);
    let inventory_changes = old_inventory_text.as_deref() != Some(new_inventory_text.as_str());
    let removals: Vec<String> = gone
        .keys()
        .filter(|rel| dir.join(rel).is_file())
        .cloned()
        .collect();

    // The entries that change, by key.
    let mut entry_changes: Vec<(String, &'static str)> = Vec::new();
    let keys: BTreeSet<&String> = made
        .values()
        .flat_map(|output| output.entries.keys())
        .chain(claims.formerly_entries.keys())
        .collect();
    for key in keys {
        let path = key_path(key);
        match (
            value_at(&original_json, &path),
            value_at(&manifest.json, &path),
        ) {
            (None, Some(_)) => entry_changes.push((key.clone(), "added")),
            (Some(_), None) => entry_changes.push((key.clone(), "removed")),
            (Some(a), Some(b)) if !same(a, b) => entry_changes.push((key.clone(), "changed")),
            _ => {}
        }
    }

    let built: BTreeMap<String, Built> = (made.iter())
        .map(|(&at, output)| {
            let name = &families[at].name;
            let obsolete = (gone.iter())
                .filter(|(rel, owner)| *owner == name && dir.join(rel).is_file())
                .map(|(rel, _)| rel.clone())
                .collect();
            let built = Built {
                files: fates[&at].clone(),
                obsolete,
                placeholders: output.placeholders.clone(),
            };
            (name.clone(), built)
        })
        .collect();

    if args.check {
        let mut drift: Vec<String> = Vec::new();
        for (&at, fate) in &fates {
            for (rel, fate) in fate {
                match fate {
                    Fate::New => drift.push(format!("missing: '{rel}' ({})", families[at].name)),
                    Fate::Changed => {
                        drift.push(format!("changed: '{rel}' ({})", families[at].name));
                    }
                    Fate::Kept => {}
                }
            }
        }
        for (rel, owner) in &gone {
            if dir.join(rel).is_file() {
                drift.push(format!("obsolete: '{rel}' ({owner})"));
            }
        }
        for (key, how) in &entry_changes {
            drift.push(format!("entry {how}: `{key}` in '{}'", game.manifest_rel));
        }
        if inventory_changes {
            drift.push(format!("'{INVENTORY}' would change"));
        }
        drift.extend(breaks.iter().map(|broken| format!("lock: {broken}")));
        for (&at, output) in &made {
            let name = &families[at].name;
            if locks.contains_key(name) && !output.placeholders.is_empty() {
                let shown: Vec<String> = output.placeholders.iter().cloned().collect();
                drift.push(format!(
                    "lock: {name} is locked and has placeholders: {}",
                    some(&shown)
                ));
            }
        }
        drift.extend(misses);
        let checked = format!(
            "{} families, {} files and {} entries",
            made.len(),
            made.values()
                .map(|output| output.files.len())
                .sum::<usize>(),
            made.values()
                .map(|output| output.entries.len())
                .sum::<usize>()
        );
        let passed = drift.is_empty();
        lines = drift;
        lines.push(if passed {
            format!("no drift: {checked} hold")
        } else {
            format!("drift: {} findings over {checked}", lines.len())
        });
        return Ok(Outcome {
            lines,
            passed,
            built,
        });
    }
    if !breaks.is_empty() {
        bail!(
            "{}\na locked family's files change only after `tungsten asset unlock`, which is the owner's (D-223); nothing written",
            breaks.join("\n")
        );
    }

    // The report.
    let (wrote, would) = if args.dry_run {
        ("would write", true)
    } else {
        ("wrote", false)
    };
    for (&at, output) in &made {
        let name = &families[at].name;
        let fate = &fates[&at];
        let written = fate.values().filter(|fate| **fate != Fate::Kept).count();
        let adopted = (fate.iter())
            .filter(|(rel, fate)| **fate == Fate::Kept && !claims.formerly_files.contains_key(*rel))
            .count();
        let removed = (removals.iter())
            .filter(|rel| gone.get(*rel) == Some(name))
            .count();
        let changed = (entry_changes.iter())
            .filter(|(key, how)| *how != "removed" && output.entries.contains_key(key))
            .count();
        let adopted_entries = (output.entries.keys())
            .filter(|key| {
                !claims.formerly_entries.contains_key(*key)
                    && value_at(&original_json, &key_path(key)).is_some()
            })
            .count();
        let mut line = format!("{name}: {wrote} {written} of {} files", output.files.len());
        if !output.placeholders.is_empty() {
            let _ = write!(line, ", {} placeholders", output.placeholders.len());
        }
        if adopted > 0 {
            let _ = write!(line, ", adopted {adopted}");
        }
        if removed > 0 {
            let _ = write!(line, ", removed {removed}");
        }
        let _ = write!(
            line,
            "; changed {changed} of {} entries",
            output.entries.len()
        );
        if adopted_entries > 0 {
            let _ = write!(line, ", adopted {adopted_entries}");
        }
        lines.push(line);
    }
    for orphan in &orphans {
        lines.push(format!("{orphan}: no family file; its outputs removed"));
    }
    let mut set: Vec<Write> = Vec::new();
    for (&at, output) in &made {
        for (rel, bytes) in &output.files {
            if fates[&at][rel] != Fate::Kept {
                set.push(Write {
                    what: "an output",
                    path: dir.join(rel),
                    bytes: Some(bytes.clone()),
                });
            }
        }
    }
    for rel in &removals {
        set.push(Write {
            what: "an obsolete output",
            path: dir.join(rel),
            bytes: None,
        });
    }
    let manifest_changes = manifest.text != original;
    if manifest_changes {
        set.push(Write {
            what: "the manifest",
            path: game.manifest.clone(),
            bytes: Some(manifest.text.clone().into_bytes()),
        });
    }
    if inventory_changes {
        set.push(Write {
            what: "the inventory",
            path: dir.join(INVENTORY),
            bytes: Some(new_inventory_text.into_bytes()),
        });
    }
    let files_written = set.iter().filter(|w| w.what == "an output").count();
    let state = |changes: bool| match (changes, would) {
        (false, _) => "unchanged",
        (true, false) => "written",
        (true, true) => "would be written",
    };
    lines.push(format!(
        "{} families in {} waves: {wrote} {files_written} files, removed {}, changed {} entries; '{}' {}, '{INVENTORY}' {}",
        made.len() + orphans.len(),
        waves.len(),
        removals.len(),
        entry_changes.len(),
        game.manifest_rel,
        state(manifest_changes),
        state(inventory_changes)
    ));
    if args.dry_run {
        lines.push("dry run: nothing written".to_owned());
        return Ok(Outcome {
            lines,
            passed: true,
            built,
        });
    }
    write_set(dir, &set, write)?;
    // The stamps last, each built family's as its inputs now stand; the
    // game is written, so a failure here is a line of the report.
    let saved = stamps(dir, &families, &index, &new_inventory).and_then(|after| {
        let mut saved = old_stamps;
        for orphan in &orphans {
            saved.remove(orphan);
        }
        for &at in &selected {
            saved.insert(families[at].name.clone(), after[at].clone());
        }
        let json: Map<String, Value> = saved
            .into_iter()
            .map(|(name, stamp)| (name, Value::from(stamp)))
            .collect();
        write(
            &dir.join(STAMPS),
            Some(pretty(&Value::Object(json)).as_bytes()),
        )
    });
    if let Err(e) = saved {
        lines.push(format!(
            "the stamps were not written ({e:#}): the next build builds these families again"
        ));
    }
    Ok(Outcome {
        lines,
        passed: true,
        built,
    })
}

/// A locked family's break: the files it would leave in the game whose
/// hash is not the lock's, and those it would gain or lose; `None` when
/// the lock holds.
fn lock_break(name: &str, lock: &Lock, leave: &BTreeMap<&str, String>) -> Option<String> {
    let changed: Vec<String> = (leave.iter())
        .filter(|(rel, hash)| lock.files.get(**rel).is_some_and(|locked| locked != *hash))
        .map(|(rel, _)| (*rel).to_owned())
        .collect();
    let gained: Vec<String> = (leave.keys())
        .filter(|rel| !lock.files.contains_key(**rel))
        .map(|rel| (*rel).to_owned())
        .collect();
    let lost: Vec<String> = (lock.files.keys())
        .filter(|rel| !leave.contains_key(rel.as_str()))
        .cloned()
        .collect();
    let mut parts = Vec::new();
    for (what, files) in [
        ("would change", changed),
        ("would gain", gained),
        ("would lose", lost),
    ] {
        if !files.is_empty() {
            parts.push(format!("{what} {}", some(&files)));
        }
    }
    (!parts.is_empty()).then(|| format!("{name} is locked ({}): {}", lock.date, parts.join("; ")))
}

#[cfg(test)]
#[path = "tests/generate.rs"]
pub(crate) mod tests;
