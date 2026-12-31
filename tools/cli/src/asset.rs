//! `tungsten asset add` (redo 8.3): drawn art into a game in one command.
//!
//! Each file is a PNG, a `sprites` entry, or with `--frame` a `sheets`
//! entry, or an Aseprite file (`.aseprite` or `.ase`), an `aseprite` entry;
//! any other kind is refused (sounds and fonts stay a hand edit). Its ID is
//! `--id`, for one file, or its file's stem by core's [`normalise_name`],
//! and its copy goes to `<manifest folder>/<into>/<id>.<ext>`, `--into`
//! defaulting to `sprites`, so a file is named by its ID.
//!
//! Everything is checked before anything is written. An ID `sprites`,
//! `sheets` or `aseprite` lists is taken. Each entry is staged with its
//! copy in a folder of its own under the system's temporary folder and
//! loaded there by core's [`ResolvedManifest::load`], so a refusal of the
//! file (a sheet's cut, an Aseprite file's names, anchor or caps) is
//! core's, in its words, and the report lists what that load registers.
//! No ID it registers may be another entry's: the game's, as
//! [`ResolvedManifest::load_for_check`] resolves them past any broken
//! entry, or another file's of the same command. `--into` is a folder
//! inside the manifest's, and a copy's place holds no other file and no
//! link out of it. The copies and the manifest, its entries inserted by
//! [`insert_entry`] with every other byte kept, are then one write set
//! ([`write_set`]). `--replace` copies over a listed entry's own file and
//! changes no manifest byte; the entry is staged with its map files, and
//! its own IDs are not taken by the file that replaces it. The report
//! names each entry and the IDs it registers; then `tungsten check` runs,
//! both stages, unless `--no-check` or `--dry-run`.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, anyhow, bail};
use serde_json::{Map, Value, json};
use tungsten_core::assets::manifest::{
    ManifestIssue, ResolvedClip, ResolvedSprite, SheetEntry, normalise_name, png_size,
};
use tungsten_core::assets::{FilterMode, ManifestError, ResolvedManifest};

use crate::check;
use crate::level::{self, Write, Writer, game_relative, insert_entry, write_file, write_set};

/// `asset add`'s files and options.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct AddArgs {
    /// The files, relative to the game's folder or absolute.
    pub(crate) files: Vec<PathBuf>,
    /// The entry's ID, for one file; each file's stem, normalised, when
    /// absent.
    pub(crate) id: Option<String>,
    /// The folder under the manifest's the copies go to; `sprites` when
    /// absent.
    pub(crate) into: Option<PathBuf>,
    /// A PNG's frame, `[width, height]`: the PNG is a sheet.
    pub(crate) frame: Option<[u32; 2]>,
    /// The sheet's frames, from its first; every whole cell when absent.
    pub(crate) count: Option<u32>,
    /// The entries' filter; `nearest` when absent.
    pub(crate) filter: Option<FilterMode>,
    /// A PNG's anchor, `[x, y]` in a frame's pixels.
    pub(crate) anchor: Option<[f32; 2]>,
    /// Copy over each listed entry's own file, changing no manifest byte.
    pub(crate) replace: bool,
    /// Report what would be written, writing nothing.
    pub(crate) dry_run: bool,
    /// Leave out the check after the writes.
    pub(crate) no_check: bool,
}

/// The sections an image's entry goes in.
const SECTIONS: [&str; 3] = ["sprites", "sheets", "aseprite"];

/// The folder under the manifest's the copies go to without `--into`.
const DEFAULT_INTO: &str = "sprites";

/// Runs `args` on the game in `dir`: the files added, then the game's
/// check unless `--no-check` or `--dry-run`; `false` when the check found
/// errors.
pub(crate) fn run(dir: &Path, args: &AddArgs) -> anyhow::Result<bool> {
    println!("{}", add(dir, args, &mut write_file)?);
    if args.no_check || args.dry_run {
        return Ok(true);
    }
    check::run(dir, None)
}

/// A file's kind, by its extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Png,
    Aseprite,
}

impl Kind {
    /// The kind a section's entry reads.
    fn of(section: &str) -> Self {
        if section == "aseprite" {
            Kind::Aseprite
        } else {
            Kind::Png
        }
    }

    /// The kind, with an article.
    fn named(self) -> &'static str {
        match self {
            Kind::Png => "a PNG",
            Kind::Aseprite => "an Aseprite file",
        }
    }
}

/// One file's part of the command, decided before anything is written.
struct Planned {
    /// The file as messages name it.
    shown: String,
    kind: Kind,
    /// Its extension, lowercased, which its copy takes.
    ext: String,
    bytes: Vec<u8>,
    id: String,
    section: &'static str,
    /// The copy's path under the manifest's folder, `/`-separated.
    rel: String,
    /// Where its copy goes.
    dest: PathBuf,
    /// The entry's JSON as the manifest takes it; `None` under
    /// `--replace`, which keeps the entry as it is.
    body: Option<String>,
    /// The entry as it is staged: the new one, or the listed one with its
    /// paths made plain.
    staged: Value,
    /// Under `--replace`, the entry's map files that exist: each one's
    /// `/`-separated path under the manifest's folder and its bytes,
    /// staged beside the copy.
    maps: Vec<(String, Vec<u8>)>,
    /// A PNG's size, from its header.
    size: Option<[u32; 2]>,
    /// The copy's place holds these bytes already, so it is not written.
    same: bool,
}

/// Adds `args.files` to the game in `dir`: each copied into the manifest's
/// folder and listed in its section, or with `--replace` copied over its
/// entry's file, as one write set through `write`. Returns the report:
/// each file's copy, entry and the IDs it registers.
///
/// # Errors
///
/// Any refusal (an option that goes with no other, a kind other than PNG
/// and Aseprite, a file that does not load as its entry, an ID that is no
/// ID, listed already or made twice, an ID another entry registers,
/// `--into` or an entry's path outside the manifest's folder, another file
/// or a link out of that folder at a copy's place, a manifest the entries
/// cannot be inserted into), with nothing written; a write that fails, with
/// what it wrote put back.
pub(crate) fn add(dir: &Path, args: &AddArgs, write: &mut Writer<'_>) -> anyhow::Result<String> {
    add_in(dir, args, write, &std::env::temp_dir())
}

/// [`add`], staging the entries in a new folder under `temp`, which every
/// path out of it removes.
pub(crate) fn add_in(
    dir: &Path,
    args: &AddArgs,
    write: &mut Writer<'_>,
    temp: &Path,
) -> anyhow::Result<String> {
    refuse_options(args)?;
    let manifest_file = level::manifest_file(dir)?;
    let base = manifest_file.parent().unwrap_or(dir).to_path_buf();
    let manifest_name = game_relative(dir, &manifest_file);
    let text = std::fs::read_to_string(&manifest_file)
        .with_context(|| format!("cannot read '{manifest_name}'"))?;
    let json: Value =
        serde_json::from_str(&text).with_context(|| format!("'{manifest_name}' is not JSON"))?;
    if !json.is_object() {
        bail!("'{manifest_name}' is no JSON object");
    }
    let into = if args.replace {
        None
    } else {
        Some(copies_folder(dir, &base, args.into.as_deref())?)
    };

    let mut planned: Vec<Planned> = Vec::new();
    for source in &args.files {
        let file = plan(dir, &base, &json, into.as_deref(), args, source)?;
        if let Some(first) = planned.iter().find(|other| other.id == file.id) {
            bail!(
                "'{}' and '{}' both make the ID `{}`: add one apart, naming it with `--id`",
                first.shown,
                file.shown,
                file.id
            );
        }
        if let Some(first) = planned.iter().find(|other| other.rel == file.rel) {
            bail!(
                "'{}' and '{}' both copy over '{}'; nothing written",
                first.shown,
                file.shown,
                game_relative(dir, &file.dest)
            );
        }
        planned.push(file);
    }

    // What each entry registers, as core loads it, and none of it taken.
    let folder = match game_relative(dir, &base) {
        folder if folder.is_empty() => folder,
        folder => format!("{folder}/"),
    };
    let registered = stage(&planned, temp, &folder)?;
    let (game, issues) =
        ResolvedManifest::load_for_check(std::slice::from_ref(&manifest_file), dir);
    refuse_taken(
        dir,
        &json,
        &game,
        &issues,
        &planned,
        &registered,
        args.replace,
    )?;

    // The manifest with the new entries, read back against the old one.
    let adds = planned.iter().any(|file| file.body.is_some());
    let mut manifest = text.clone();
    if adds {
        let by_hand = || {
            let lines: Vec<String> = (planned.iter())
                .filter_map(|file| {
                    let body = file.body.as_deref()?;
                    Some(format!(
                        "  in `{}`: {}: {body}",
                        file.section,
                        Value::from(file.id.as_str())
                    ))
                })
                .collect();
            format!(
                "cannot add the entries to '{manifest_name}' and keep its formatting; nothing written. The entries, for a hand edit:\n{}",
                lines.join("\n")
            )
        };
        let mut expected = json.clone();
        for file in &planned {
            let Some(body) = &file.body else { continue };
            manifest =
                insert_entry(&manifest, file.section, &file.id, body).with_context(by_hand)?;
            if !expected[file.section].is_object() {
                expected[file.section] = json!({});
            }
            expected[file.section][file.id.as_str()] = file.staged.clone();
        }
        if serde_json::from_str::<Value>(&manifest).ok().as_ref() != Some(&expected) {
            bail!(by_hand());
        }
    }

    let (wrote, listed) = if args.dry_run {
        ("would write", "would list")
    } else {
        ("wrote", "listed")
    };
    let mut lines = Vec::new();
    for (file, registered) in planned.iter().zip(&registered) {
        let dest = game_relative(dir, &file.dest);
        let (source, entry) = (&file.shown, format!("{}.{}", file.section, file.id));
        match (&file.body, file.same) {
            (Some(body), false) => {
                lines.push(format!("{wrote} {dest}, a copy of {source}"));
                lines.push(format!("{listed} {entry} in {manifest_name}: {body}"));
            }
            (Some(body), true) => {
                lines.push(format!("{dest} holds {source}'s bytes already"));
                lines.push(format!("{listed} {entry} in {manifest_name}: {body}"));
            }
            (None, false) => {
                lines.push(format!(
                    "{wrote} {dest}, {entry}'s file, a copy of {source}"
                ));
                lines.push(format!("{entry} unchanged in {manifest_name}"));
            }
            (None, true) => {
                lines.push(format!(
                    "{dest}, {entry}'s file, holds {source}'s bytes already"
                ));
                lines.push(format!("{entry} unchanged in {manifest_name}"));
            }
        }
        let registers = registered.lines(file);
        lines.extend(registers.iter().map(|line| format!("  {line}")));
    }
    if args.dry_run {
        lines.push("dry run: nothing written".to_owned());
        return Ok(lines.join("\n"));
    }
    let mut set: Vec<Write> = (planned.into_iter())
        .filter(|file| !file.same)
        .map(|file| Write {
            what: "the copy",
            path: file.dest,
            bytes: Some(file.bytes),
        })
        .collect();
    if adds {
        set.push(Write {
            what: "the manifest",
            path: manifest_file,
            bytes: Some(manifest.into_bytes()),
        });
    }
    write_set(dir, &set, write)?;
    if args.no_check {
        lines
            .push("not checked: tungsten check loads the files in the game's own build".to_owned());
    }
    Ok(lines.join("\n"))
}

/// Refuses options that go with no other: `--id` for several files or an
/// `--id` that is no ID, `--count` without `--frame`, and `--replace`
/// with an option that sets an entry's field.
fn refuse_options(args: &AddArgs) -> anyhow::Result<()> {
    if let Some(id) = &args.id {
        if args.files.len() > 1 {
            bail!(
                "`--id` names one file's entry, and {} files are given: add the others apart, or by their own names",
                args.files.len()
            );
        }
        if normalise_name(id).as_deref() != Some(id.as_str()) {
            let like = normalise_name(id).map_or_else(String::new, |id| format!(", as `{id}`"));
            bail!(
                "`--id {id}` is no ID: lowercase letters, digits and single `_`s, a letter first{like}"
            );
        }
    }
    if args.count.is_some() && args.frame.is_none() {
        bail!("`--count` counts a sheet's frames: give `--frame <w>x<h>` too");
    }
    if args.replace {
        let fields: Vec<&str> = [
            ("`--into`", args.into.is_some()),
            ("`--frame`", args.frame.is_some()),
            ("`--count`", args.count.is_some()),
            ("`--filter`", args.filter.is_some()),
            ("`--anchor`", args.anchor.is_some()),
        ]
        .into_iter()
        .filter_map(|(option, given)| given.then_some(option))
        .collect();
        if !fields.is_empty() {
            bail!(
                "`--replace` copies over a listed entry's file and changes no manifest byte, so {} cannot go with it: edit the entry by hand",
                and_list(&fields)
            );
        }
    }
    Ok(())
}

/// The folder under the manifest's folder `base` the copies go to,
/// relative to it: `into`, else `sprites`, refused when it has a `..`,
/// unless it stays inside ([`inside`]), and unless it is a folder where
/// it exists.
fn copies_folder(dir: &Path, base: &Path, into: Option<&Path>) -> anyhow::Result<PathBuf> {
    let folder = into.unwrap_or(Path::new(DEFAULT_INTO));
    let subject = match into {
        Some(into) => format!("`--into {}`", into.display()),
        None => format!("the copies' folder, `{DEFAULT_INTO}`,"),
    };
    if folder.components().any(|part| part == Component::ParentDir) {
        bail!("{subject} has a `..`: name a folder under the manifest's without one");
    }
    let plain = inside(base, folder).map_err(|why| anyhow!("{subject} {why}"))?;
    let full = base.join(&plain);
    if full.exists() && !full.is_dir() {
        bail!(
            "{subject} names '{}', which is a file, not a folder",
            game_relative(dir, &full)
        );
    }
    Ok(plain)
}

/// Decides `source`'s part of the command against the manifest `json` in
/// the folder `base`: its kind, bytes, ID, section, copy and entry. `into`
/// is the copies' folder under `base`, `None` under `--replace`.
fn plan(
    dir: &Path,
    base: &Path,
    json: &Value,
    into: Option<&Path>,
    args: &AddArgs,
    source: &Path,
) -> anyhow::Result<Planned> {
    let shown = source.display().to_string();
    let ext = source
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    let kind = match ext.as_str() {
        "png" => Kind::Png,
        "aseprite" | "ase" => Kind::Aseprite,
        _ => bail!(
            "'{shown}' is no PNG or Aseprite file: `asset add` takes .png, .aseprite and .ase files"
        ),
    };
    if kind == Kind::Aseprite {
        let given: Vec<&str> = [
            ("`--frame`", args.frame.is_some()),
            ("`--count`", args.count.is_some()),
            ("`--anchor`", args.anchor.is_some()),
        ]
        .into_iter()
        .filter_map(|(option, given)| given.then_some(option))
        .collect();
        if !given.is_empty() {
            bail!(
                "'{shown}' is an Aseprite file, whose frames, tags and anchor come from the file: {} {} for a PNG",
                and_list(&given),
                if given.len() == 1 { "is" } else { "are" }
            );
        }
    }
    let path = dir.join(source);
    let bytes = std::fs::read(&path).with_context(|| format!("cannot read '{shown}'"))?;
    let id = if let Some(id) = &args.id {
        id.clone()
    } else {
        let stem = source
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        normalise_name(&stem).ok_or_else(|| {
            anyhow!(
                "'{shown}' makes no ID: its name `{stem}` needs a letter or digit, and a letter first; give one with `--id <id>`"
            )
        })?
    };
    let size = match kind {
        Kind::Png => {
            let (width, height) = png_size(&path)
                .map_err(|e| anyhow!("{}", e.replace(&path.display().to_string(), &shown)))?;
            Some([width, height])
        }
        Kind::Aseprite => None,
    };
    let file = Planned {
        shown,
        kind,
        ext,
        bytes,
        id,
        section: "",
        rel: String::new(),
        dest: PathBuf::new(),
        body: None,
        staged: Value::Null,
        maps: Vec::new(),
        size,
        same: false,
    };
    match into {
        Some(into) => plan_entry(dir, base, json, into, args, file),
        None => plan_replace(dir, base, json, file),
    }
}

/// `file`'s new entry: its section, its body and its copy in `into`,
/// refused when `sprites`, `sheets` or `aseprite` lists its ID, or when
/// another file or a link out of the manifest's folder is at the copy's
/// place.
fn plan_entry(
    dir: &Path,
    base: &Path,
    json: &Value,
    into: &Path,
    args: &AddArgs,
    mut file: Planned,
) -> anyhow::Result<Planned> {
    let (id, shown) = (file.id.clone(), file.shown.clone());
    let section = match (file.kind, args.frame) {
        (Kind::Png, None) => "sprites",
        (Kind::Png, Some(_)) => "sheets",
        (Kind::Aseprite, _) => "aseprite",
    };
    // Taken in any image section, whichever one the file's entry goes in
    // (§2.12).
    let lists = |listed: &&str| {
        json.get(*listed)
            .and_then(|entries| entries.get(&id))
            .is_some()
    };
    if let Some(listed) = SECTIONS.iter().copied().find(lists) {
        let replace = if Kind::of(listed) == file.kind {
            format!("`--replace` copies '{shown}' over its file, or ")
        } else {
            String::new()
        };
        bail!(
            "`{id}` is taken: the manifest lists {listed}.{id}; {replace}`--id` names the new entry another"
        );
    }
    let name = format!("{id}.{}", file.ext);
    let rel = slashed(&into.join(&name));
    // The fields in the order a hand-written entry gives them.
    let mut fields = vec![format!("\"path\": {}", Value::from(rel.as_str()))];
    if let (Kind::Png, Some([w, h])) = (file.kind, args.frame) {
        fields.push(format!("\"frame\": [{w}, {h}]"));
        if let Some(count) = args.count {
            fields.push(format!("\"count\": {count}"));
        }
    }
    let filter = match args.filter.unwrap_or(FilterMode::Nearest) {
        FilterMode::Nearest => "nearest",
        FilterMode::Linear => "linear",
    };
    fields.push(format!("\"filter\": \"{filter}\""));
    if let Some([x, y]) = args.anchor {
        fields.push(format!("\"anchor\": [{x}, {y}]"));
    }
    let body = format!("{{ {} }}", fields.join(", "));
    let dest = base.join(into).join(&name);
    refuse_link_out(dir, base, &dest)?;
    let same = match std::fs::read(&dest) {
        Ok(old) if old == file.bytes => true,
        Ok(_) => bail!(
            "'{}' is there already and holds other bytes; nothing written. `--id` names the entry another, or `--into` puts its copy in another folder",
            game_relative(dir, &dest)
        ),
        Err(e) if e.kind() == ErrorKind::NotFound => false,
        Err(_) if dest.is_dir() => bail!(
            "'{}' is there already and is no file; nothing written",
            game_relative(dir, &dest)
        ),
        Err(e) => bail!(
            "cannot read '{}', which is there already: {e}; nothing written",
            game_relative(dir, &dest)
        ),
    };
    file.staged = serde_json::from_str(&body).context("an entry's JSON")?;
    file.section = section;
    file.rel = rel;
    file.body = Some(body);
    file.dest = dest;
    file.same = same;
    Ok(file)
}

/// `file` over its listed entry's own file, an entry of its kind, whose
/// path is made plain and must stay inside the manifest's folder `base`.
/// The entry is staged as listed, its paths plain, with the bytes of the
/// map files it names, so core's load resolves its maps as the game's
/// does.
fn plan_replace(
    dir: &Path,
    base: &Path,
    json: &Value,
    mut file: Planned,
) -> anyhow::Result<Planned> {
    let (id, shown, kind) = (file.id.clone(), file.shown.clone(), file.kind);
    let lists = |section: &&str| {
        json.get(*section)
            .and_then(|entries| entries.get(&id))
            .is_some()
    };
    let own: Vec<&str> = (SECTIONS.iter().copied())
        .filter(|section| Kind::of(section) == kind)
        .filter(lists)
        .collect();
    let section = match own.as_slice() {
        [section] => *section,
        [] => match SECTIONS.iter().copied().find(lists) {
            Some(section) => bail!(
                "{section}.{id} reads {}, and '{shown}' is {}: `--replace` keeps the entry, so the file is of its kind",
                Kind::of(section).named(),
                kind.named()
            ),
            None => bail!(
                "`{id}` is not listed in sprites, sheets or aseprite: `--replace` copies over a listed entry's file, and without it '{shown}' is added"
            ),
        },
        both => bail!(
            "`{id}` is listed in {}: `--replace` cannot tell whose file '{shown}' is, so copy it over by hand",
            and_list(both)
        ),
    };
    let entry = &json[section][id.as_str()];
    let Some(rel) = entry.get("path").and_then(Value::as_str) else {
        bail!("{section}.{id} names no `path` to copy over");
    };
    let plain = inside(base, Path::new(rel))
        .map_err(|why| anyhow!("{section}.{id}'s path '{rel}' {why}"))?;
    let rel = slashed(&plain);
    let mut staged = entry.clone();
    let mut maps = Vec::new();
    if let Some(fields) = staged.as_object_mut() {
        for field in ["normal_map", "emissive_mask"] {
            let Some(map) = fields.get(field).and_then(Value::as_str) else {
                continue;
            };
            // A path core refuses, or a file that is not there, is left
            // for core's load to refuse in its words.
            let Ok(map_plain) = made_plain(Path::new(map)) else {
                continue;
            };
            match std::fs::read(base.join(&map_plain)) {
                Ok(bytes) => maps.push((slashed(&map_plain), bytes)),
                Err(e) if e.kind() == ErrorKind::NotFound => {}
                Err(e) => bail!("cannot read {section}.{id}'s {field} '{map}': {e}"),
            }
            fields.insert(field.to_owned(), Value::from(slashed(&map_plain)));
        }
        fields.insert("path".to_owned(), Value::from(rel.as_str()));
    }
    let dest = base.join(&plain);
    refuse_link_out(dir, base, &dest)?;
    file.same = std::fs::read(&dest).is_ok_and(|old| old == file.bytes);
    file.staged = staged;
    file.maps = maps;
    file.section = section;
    file.rel = rel;
    file.dest = dest;
    Ok(file)
}

/// `path`'s parts joined by `/`, as a manifest writes a path.
fn slashed(path: &Path) -> String {
    let parts: Vec<String> = path
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    parts.join("/")
}

/// `rel`, a path under the manifest's folder, made plain (no `.`, each
/// `..` taking off the part before it), or why it is refused, by core's
/// rule for a manifest's paths (`D-224`): relative, no `..` that climbs
/// above the folder, UTF-8 as a manifest's string is.
fn made_plain(rel: &Path) -> Result<PathBuf, String> {
    let mut plain = PathBuf::new();
    for part in rel.components() {
        match part {
            Component::Normal(name) => {
                if name.to_str().is_none() {
                    return Err("is not UTF-8, as a manifest's path is".to_owned());
                }
                plain.push(name);
            }
            Component::CurDir => {}
            Component::ParentDir => {
                if !plain.pop() {
                    return Err("climbs out of the manifest's folder by `..`".to_owned());
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err("is absolute; give a folder relative to the manifest's".to_owned());
            }
        }
    }
    Ok(plain)
}

/// `rel`, a path under the manifest's folder `base`, [`made_plain`], or
/// why it is refused, what of it exists also lying under `base`'s
/// canonical path, so a link cannot lead out (A27).
fn inside(base: &Path, rel: &Path) -> Result<PathBuf, String> {
    let plain = made_plain(rel)?;
    let root = base
        .canonicalize()
        .map_err(|e| format!("leaves no manifest folder to check against ({e})"))?;
    // The deepest part that exists, read through any link.
    let mut probe = base.join(&plain);
    loop {
        if let Ok(real) = probe.canonicalize() {
            if !real.starts_with(&root) {
                return Err("leads out of the manifest's folder through a link".to_owned());
            }
            return Ok(plain);
        }
        if !probe.pop() {
            return Ok(plain);
        }
    }
}

/// Refuses a copy's place `dest` that holds a link out of the manifest's
/// folder `base`, or to nothing: a read there takes the bytes of what it
/// leads to, and a write lands there.
fn refuse_link_out(dir: &Path, base: &Path, dest: &Path) -> anyhow::Result<()> {
    if std::fs::symlink_metadata(dest).is_err() {
        return Ok(());
    }
    let shown = game_relative(dir, dest);
    let root = base
        .canonicalize()
        .with_context(|| format!("cannot resolve the manifest's folder to hold '{shown}' to it"))?;
    match dest.canonicalize() {
        Ok(real) if real.starts_with(&root) => Ok(()),
        Ok(_) => bail!(
            "'{shown}' is there already, a link out of the manifest's folder; nothing written"
        ),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            bail!("'{shown}' is there already, a link to nothing; nothing written")
        }
        Err(e) => bail!("cannot resolve '{shown}', which is there already: {e}; nothing written"),
    }
}

/// A folder the entries are staged in, removed with all it holds when
/// dropped, so every path out of [`stage`] removes it.
struct Staging(PathBuf);

impl Staging {
    /// A new folder under `temp`, named apart from any other there.
    fn new(temp: &Path) -> anyhow::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.subsec_nanos());
        for n in 0..64_u32 {
            let path = temp.join(format!(
                "tungsten-asset-add-{}-{nanos}-{n}",
                std::process::id()
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
                Err(e) => bail!(
                    "cannot make a folder under '{}' to load the entries in: {e}",
                    temp.display()
                ),
            }
        }
        bail!(
            "cannot make a folder under '{}' to load the entries in: each name tried is taken",
            temp.display()
        )
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What each of `planned` registers, by core's load of its entry alone,
/// staged with every copy and map in a new folder under `temp`, which
/// stands for the manifest's folder, `folder` as the game names it (`/`
/// last, or empty); or core's refusal of the first that does not load.
fn stage(planned: &[Planned], temp: &Path, folder: &str) -> anyhow::Result<Vec<Registered>> {
    let staging = Staging::new(temp)?;
    let root = &staging.0;
    let put = |rel: &str, bytes: &[u8], shown: &str| {
        let path = root.join(rel);
        path.parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, bytes))
            .with_context(|| format!("cannot stage '{shown}' in '{}'", root.display()))
    };
    // The maps first, so a copy over one of them is what the loads read.
    for file in planned {
        for (rel, bytes) in &file.maps {
            put(rel, bytes, &format!("{folder}{rel}"))?;
        }
    }
    for file in planned {
        put(&file.rel, &file.bytes, &file.shown)?;
    }
    let mut registered = Vec::with_capacity(planned.len());
    for (n, file) in planned.iter().enumerate() {
        let manifest = root.join(format!("entry_{n}.json"));
        let mut entries = Map::new();
        entries.insert(file.id.clone(), file.staged.clone());
        let mut sections = Map::new();
        sections.insert(file.section.to_owned(), Value::Object(entries));
        std::fs::write(&manifest, Value::Object(sections).to_string())
            .with_context(|| format!("cannot stage '{}' in '{}'", file.shown, root.display()))?;
        let loaded =
            ResolvedManifest::load(manifest).map_err(|e| refusal(&e, root, file, folder))?;
        registered.push(Registered::of(loaded, file));
    }
    Ok(registered)
}

/// Core's refusal of `file`'s entry, staged under `root`, in its words: the
/// staged copy named by the file it copies, any other staged file by its
/// place in the game, under `folder`.
fn refusal(error: &ManifestError, root: &Path, file: &Planned, folder: &str) -> anyhow::Error {
    let mut message = error.to_string();
    let shown = file.shown.as_str();
    // The canonical forms first: on some systems they hold the others.
    let staged = root.join(&file.rel);
    for path in [staged.canonicalize().ok(), Some(staged)]
        .into_iter()
        .flatten()
    {
        message = message.replace(&path.display().to_string(), shown);
    }
    for path in [root.canonicalize().ok(), Some(root.to_path_buf())]
        .into_iter()
        .flatten()
    {
        let staged = format!("{}{}", path.display(), std::path::MAIN_SEPARATOR);
        message = under_folder(&message, &staged, folder);
    }
    if !message.contains(shown) {
        message = format!("'{shown}': {message}");
    }
    anyhow!(message)
}

/// `message` with each path under `staged` named under `folder` instead,
/// `/` between its parts on every system: Windows joins them with `\`.
fn under_folder(message: &str, staged: &str, folder: &str) -> String {
    let mut named = String::with_capacity(message.len());
    let mut rest = message;
    while let Some(at) = rest.find(staged) {
        named.push_str(&rest[..at]);
        named.push_str(folder);
        rest = &rest[at + staged.len()..];
        let end = rest
            .find(|c: char| c.is_whitespace() || matches!(c, '\'' | '"' | '`' | ',' | ':' | ')'))
            .unwrap_or(rest.len());
        named.push_str(&rest[..end].replace(std::path::MAIN_SEPARATOR, "/"));
        rest = &rest[end..];
    }
    named.push_str(rest);
    named
}

/// What one entry registers, as core's load of it gives it: its sprites in
/// frame order and its animations by their first frame.
struct Registered {
    sprites: Vec<(String, ResolvedSprite)>,
    clips: Vec<(String, ResolvedClip)>,
}

impl Registered {
    /// `loaded`'s sprites and clips, the load of `file`'s entry alone.
    fn of(loaded: ResolvedManifest, file: &Planned) -> Self {
        let sheet = as_sheet(&file.staged);
        let frame_of = |name: &str| frame_of(&file.id, sheet.as_ref(), name);
        let mut sprites: Vec<(String, ResolvedSprite)> = loaded.sprites.into_iter().collect();
        sprites.sort_by(|(a, _), (b, _)| (frame_of(a), a).cmp(&(frame_of(b), b)));
        let first = |clip: &ResolvedClip| {
            (clip.frames.iter())
                .filter_map(|(frame, _)| frame_of(frame))
                .min()
        };
        let mut clips: Vec<(String, ResolvedClip)> = loaded.clips.into_iter().collect();
        clips.sort_by(|(a, x), (b, y)| (first(x), a).cmp(&(first(y), b)));
        Self { sprites, clips }
    }

    /// `file`'s entry's registrations, a line each: its sprites, its
    /// animations, and its frames' points and boxes by name.
    fn lines(&self, file: &Planned) -> Vec<String> {
        let names: Vec<&str> = self.sprites.iter().map(|(name, _)| name.as_str()).collect();
        let mut lines = Vec::new();
        if file.section == "sprites" {
            let [width, height] = file.size.unwrap_or_default();
            lines.extend(
                (names.iter()).map(|name| format!("sprite {name}: {width} \u{d7} {height}")),
            );
        } else {
            let [width, height] = (self.sprites.first())
                .and_then(|(_, sprite)| sprite.rect)
                .map_or([0, 0], |rect| [rect[2], rect[3]]);
            let anchored = file.section == "aseprite"
                && self
                    .sprites
                    .iter()
                    .any(|(_, sprite)| sprite.anchor.is_some());
            lines.push(format!(
                "{}: {} of {width} \u{d7} {height}{}",
                sprite_names(&file.id, &names),
                count(names.len(), "frame"),
                if anchored {
                    ", anchored by its `anchor` slice"
                } else {
                    ""
                }
            ));
        }
        for (name, clip) in &self.clips {
            lines.push(format!("animation {name}: {}", played(clip)));
        }
        let points: BTreeSet<&str> = (self.sprites.iter())
            .flat_map(|(_, sprite)| sprite.points.keys().map(String::as_str))
            .collect();
        let boxes: BTreeSet<&str> = (self.sprites.iter())
            .flat_map(|(_, sprite)| sprite.boxes.keys().map(String::as_str))
            .collect();
        let joined = |names: &BTreeSet<&str>| names.iter().copied().collect::<Vec<_>>().join(", ");
        if !points.is_empty() && points == boxes {
            lines.push(format!("points and boxes {}", joined(&points)));
        } else {
            if !points.is_empty() {
                lines.push(format!("points {}", joined(&points)));
            }
            if !boxes.is_empty() {
                lines.push(format!("boxes {}", joined(&boxes)));
            }
        }
        lines
    }
}

/// `entry` as the sheet it is; `None` for one of another section, or one
/// core refuses.
pub(crate) fn as_sheet(entry: &Value) -> Option<SheetEntry> {
    serde_json::from_value(entry.clone()).ok()
}

/// The sprite frame `n` of entry `id` registers as: by the names of the
/// `sheet` it is, else `<id>_<n>`.
pub(crate) fn frame_id(id: &str, sheet: Option<&SheetEntry>, n: usize) -> String {
    sheet.map_or_else(|| format!("{id}_{n}"), |sheet| sheet.frame_id(id, n))
}

/// `n` when `name` is entry `id`'s frame `n`, as core names one
/// ([`frame_id`]).
fn frame_of(id: &str, sheet: Option<&SheetEntry>, name: &str) -> Option<u64> {
    if let Some(sheet) = sheet
        && let Some(names) = &sheet.names
    {
        let n = (0..names.len()).find(|&n| sheet.frame_id(id, n) == name)?;
        return Some(n as u64);
    }
    let n = name.strip_prefix(id)?.strip_prefix('_')?;
    let plain = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    if !plain || (n.len() > 1 && n.starts_with('0')) {
        return None;
    }
    n.parse().ok()
}

/// Entry `id`'s sprites as a report names them: a run of its frames from
/// `<id>_0` by its ends.
fn sprite_names(id: &str, names: &[&str]) -> String {
    let run = (names.iter().enumerate()).all(|(n, name)| *name == frame_id(id, None, n));
    match names {
        [] => "no sprite".to_owned(),
        [one] => format!("sprite {one}"),
        [first, .., last] if run => format!("sprites {first} to {last}"),
        many => format!("sprites {}", many.join(", ")),
    }
}

/// Refuses an ID an entry registers that another entry takes, as core's
/// load would (`D-017`): the game's, as `game` resolves them, or an
/// earlier file's of this command. A sprite's ID is no other sprite's or
/// animation's, and an animation's no sprite's, animation's or animation
/// file's. Under `--replace` a replaced entry's own IDs are not taken by
/// its new file, and a refusal of a replaced entry that registers nothing
/// in the game gives core's reason from `issues`, the game's load's.
fn refuse_taken(
    dir: &Path,
    json: &Value,
    game: &ResolvedManifest,
    issues: &[ManifestIssue],
    planned: &[Planned],
    registered: &[Registered],
    replace: bool,
) -> anyhow::Result<()> {
    let (taken_hint, twice_hint) = if replace {
        ("", "")
    } else {
        (
            "; `--id` names its entry another",
            "; add one apart, naming it with `--id`",
        )
    };
    let mut batch: HashMap<&str, &str> = HashMap::new();
    for (file, registered) in planned.iter().zip(registered) {
        // A replaced entry's own IDs, from its file as the game loads it,
        // are not taken by the file that replaces it, and by no other.
        let own: HashSet<String> = if replace {
            own_ids(game, file).into_iter().collect()
        } else {
            HashSet::new()
        };
        let sprites = (registered.sprites.iter()).map(|(name, _)| (name.as_str(), "sprite"));
        let clips = (registered.clips.iter()).map(|(name, _)| (name.as_str(), "animation"));
        for (name, kind) in sprites.chain(clips) {
            if !own.contains(name)
                && let Some(owner) = owner_of(dir, json, game, name, kind == "animation")
            {
                // A replaced entry that registers nothing now: core's why.
                let unloaded = (replace && own.is_empty())
                    .then(|| not_loaded(issues, file.section, &file.id))
                    .flatten()
                    .map_or_else(String::new, |why| {
                        format!(
                            "; {}.{}'s current file does not load: {why}",
                            file.section, file.id
                        )
                    });
                bail!(
                    "'{}' registers the {kind} `{name}`, an ID {owner} takes already{taken_hint}{unloaded}",
                    file.shown
                );
            }
            if let Some(other) = batch.insert(name, &file.shown) {
                bail!(
                    "'{}' registers the {kind} `{name}`, an ID '{other}' takes too{twice_hint}",
                    file.shown
                );
            }
        }
    }
    Ok(())
}

/// The game's entry that takes `name`, as a message names it: the entry
/// of the sprite or the animation of that name, or for an animation the
/// animation file; its file when no entry reads as its owner.
fn owner_of(
    dir: &Path,
    json: &Value,
    game: &ResolvedManifest,
    name: &str,
    animation: bool,
) -> Option<String> {
    let file = |path: &Path| format!("'{}'", game_relative(dir, path));
    if let Some(sprite) = game.sprites.get(name) {
        return Some(sprite_owner(json, name).unwrap_or_else(|| file(&sprite.path)));
    }
    if let Some(clip) = game.clips.get(name) {
        return Some(clip_owner(json, name).unwrap_or_else(|| file(&clip.path)));
    }
    (animation && game.animations.contains_key(name)).then(|| format!("animations.{name}"))
}

/// The entry in `json` sprite `name` is: a `sprites` entry, or a sheet's
/// or an Aseprite file's frame.
fn sprite_owner(json: &Value, name: &str) -> Option<String> {
    if json
        .get("sprites")
        .and_then(|entries| entries.get(name))
        .is_some()
    {
        return Some(format!("sprites.{name}"));
    }
    ["sheets", "aseprite"].into_iter().find_map(|section| {
        let entries = json.get(section)?.as_object()?;
        (entries.iter())
            .filter(|(id, entry)| frame_of(id, as_sheet(entry).as_ref(), name).is_some())
            .max_by_key(|(id, _)| id.len())
            .map(|(id, _)| format!("{section}.{id}"))
    })
}

/// The `aseprite` entry in `json` animation `name` is: the entry's own
/// clip, or one of its tags'.
fn clip_owner(json: &Value, name: &str) -> Option<String> {
    let entries = json.get("aseprite")?.as_object()?;
    (entries.keys())
        .filter(|id| {
            name == id.as_str()
                || (name.strip_prefix(id.as_str())).is_some_and(|tag| tag.starts_with('_'))
        })
        .max_by_key(|id| id.len())
        .map(|id| format!("aseprite.{id}"))
}

/// The IDs replaced entry `file` registers in the game, from its own
/// file: its sprite, or its frames and its animations.
fn own_ids(game: &ResolvedManifest, file: &Planned) -> Vec<String> {
    let Ok(old) = file.dest.canonicalize() else {
        return Vec::new();
    };
    let id = file.id.as_str();
    let sheet = as_sheet(&file.staged);
    let frame = |name: &str| {
        if file.section == "sprites" {
            name == id
        } else {
            frame_of(id, sheet.as_ref(), name).is_some()
        }
    };
    let clip =
        |name: &str| name == id || (name.strip_prefix(id)).is_some_and(|tag| tag.starts_with('_'));
    let sprites = (game.sprites.iter())
        .filter(|(name, sprite)| sprite.path == old && frame(name))
        .map(|(name, _)| name.clone());
    let clips = (game.clips.iter())
        .filter(|(name, found)| found.path == old && clip(name))
        .map(|(name, _)| name.clone());
    sprites.chain(clips).collect()
}

/// Core's reason, among the game's load's `issues`, that the entry `id` of
/// `section` registers nothing: a file of it missing, out of its folder or
/// not loading as its entry.
fn not_loaded(issues: &[ManifestIssue], section: &str, id: &str) -> Option<String> {
    let entry = format!("{section}.{id}");
    let names = |of: &str| {
        of == entry || (of.strip_prefix(entry.as_str())).is_some_and(|field| field.starts_with('.'))
    };
    (issues.iter())
        .map(|issue| &issue.error)
        .find(|error| match error {
            ManifestError::MissingFile { id: of, .. }
            | ManifestError::MissingNormalMapFile { id: of, .. }
            | ManifestError::MissingEmissiveMaskFile { id: of, .. } => of == id,
            ManifestError::InvalidSheet { id: of, .. } => section == "sheets" && of == id,
            ManifestError::InvalidAseprite { id: of, .. } => section == "aseprite" && of == id,
            ManifestError::PathEscapes { id: of, .. }
            | ManifestError::OutsideFolder { id: of, .. } => names(of),
            _ => false,
        })
        .map(ToString::to_string)
}

/// `a`, `a and b`, or `a, b and c`.
fn and_list(items: &[&str]) -> String {
    match items.split_last() {
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// How `clip` plays: its frames, with the steps they take when a repeat or
/// a ping-pong plays some again, their milliseconds (the shortest to the
/// longest when they differ) and whether it loops or holds its last step,
/// `4 frames of 150 ms, looping`.
fn played(clip: &ResolvedClip) -> String {
    let ms = clip.frames.iter().map(|&(_, ms)| ms);
    let (min, max) = (ms.clone().min().unwrap_or(0), ms.max().unwrap_or(0));
    let pace = if min == max {
        format!("{min} ms")
    } else {
        format!("{min} to {max} ms")
    };
    let distinct: BTreeSet<&str> = clip.frames.iter().map(|(id, _)| id.as_str()).collect();
    let mut frames = count(distinct.len(), "frame");
    if clip.frames.len() > distinct.len() {
        frames = format!("{frames} in {} steps", clip.frames.len());
    }
    let end = if clip.looping { "looping" } else { "then held" };
    format!("{frames} of {pace}, {end}")
}

fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

#[cfg(test)]
#[path = "tests/asset.rs"]
mod tests;
