//! Family files (redo 8.16, `D-334`): a game's `tools/families/<name>.json`,
//! a brief's contract as data. Each names its builder, the inputs that stamp
//! it and the families it uses, and holds its manifest entries with their
//! `expect` blocks (`D-337`), its palette and notes, the look file its art
//! is judged by ([`crate::look`]), the scenes its review shoots and the
//! checks it runs ([`crate::checks`]). They sit outside `assets/`, where
//! `tungsten check` would load an unlisted JSON file as a scene.
//!
//! ```json
//! {
//!   "builder": ["python3", "-B", "tools/crate.py", "--out", "{out}"],
//!   "inputs": ["tools/crate.py", "tools/sprites.py"],
//!   "assets": { "sprites": { "crate": { "path": "sprites/crate.png", "expect": { "size": [24, 24] } } } },
//!   "palette": ["#2b2118", "#9c7a4b"],
//!   "texels": 1,
//!   "notes": "Oak planks with iron corners.",
//!   "scenes": [{ "name": "sheet", "render": ["--sheet", "sprite:crate"] }],
//!   "checks": { "expect": { "loudness": { "peak": [-6, -1] } } }
//! }
//! ```
//!
//! Every field is checked when the file loads, and every error names the
//! file and the field: an unknown field, a builder that is empty, a name
//! outside `[a-z][a-z0-9_]*`, a use that is no family, the family itself
//! or a cycle, an absolute input, an `expect` key outside the contract's
//! sections, an entry core's manifest parse refuses, a `texels` that is no
//! whole number from 1, a `look` that is no path in the game's folder, a
//! scene whose name repeats or whose arguments `tungsten render` refuses,
//! and a check [`crate::checks::parse`] refuses.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use serde_json::{Map, Value, json};
use tungsten_core::assets::manifest::RawManifest;

use crate::render::RenderArgs;

/// The folder of a game's family files, under its folder.
pub(crate) const FOLDER: &str = "tools/families";

/// The manifest's sections an `assets` fragment may hold: those keyed by
/// ID, then `data` (kind, then ID), then the two owned whole.
pub(crate) const SECTIONS: [&str; 23] = [
    "sprites",
    "sheets",
    "aseprite",
    "animations",
    "fonts",
    "sounds",
    "tilemaps",
    "particles",
    "shaders",
    "materials",
    "post_effects",
    "particle_meshes",
    "font_families",
    "ui_themes",
    "ui_screens",
    "prefabs",
    "tilesets",
    "rooms",
    "physics_layers",
    "physics_materials",
    "data",
    "font_fallback",
    "boot",
];

/// The sections owned whole, not entry by entry.
pub(crate) const WHOLE: [&str; 2] = ["font_fallback", "boot"];

/// The sections whose entries take an `expect` block (`D-337`).
pub(crate) const CONTRACT_SECTIONS: [&str; 6] = [
    "sprites",
    "sheets",
    "aseprite",
    "animations",
    "sounds",
    "particles",
];

/// A family file's fields.
const FIELDS: [&str; 12] = [
    "builder", "inputs", "uses", "lock", "assets", "expect", "palette", "texels", "notes", "look",
    "scenes", "checks",
];

/// One family, as its file states it.
#[derive(Debug, Clone)]
pub(crate) struct Family {
    /// Its name, the file's stem.
    pub(crate) name: String,
    /// Its file, relative to the game's folder, `/`-separated.
    pub(crate) file: String,
    /// The builder's command, `{out}` and `{stage}` not yet replaced;
    /// `None` for a brief, whose declared files are placeholders.
    pub(crate) builder: Option<Vec<String>>,
    /// Files and globs from the game's folder that stamp the family.
    pub(crate) inputs: Vec<String>,
    /// The families it uses, in the file's order.
    pub(crate) uses: Vec<String>,
    /// Whether `asset lock` may lock it.
    pub(crate) lock: bool,
    /// Its manifest fragment: section, then ID (`data`: kind, then ID),
    /// each entry's JSON as the file gives it, `expect` included.
    pub(crate) assets: Map<String, Value>,
    /// `expect` blocks for entries its builder writes, by `<section>.<id>`.
    pub(crate) expect: BTreeMap<String, Value>,
    /// Its colours, `#rrggbb` or `#rrggbbaa`, which its review shows.
    pub(crate) palette: Vec<String>,
    /// The texels its art holds a world px, a whole number from 1, 1 by
    /// default: its checks' px are world px, each times this.
    pub(crate) texels: u32,
    /// Its brief's words, which its review shows.
    pub(crate) notes: String,
    /// The look file its art is judged by, from the game's folder,
    /// `/`-separated: its review's rounds hold a copy.
    pub(crate) look: Option<String>,
    /// The scenes its review shoots.
    pub(crate) scenes: Vec<Scene>,
    /// The checks its review runs.
    pub(crate) checks: crate::checks::Checks,
}

/// One scene its review shoots.
#[derive(Debug, Clone)]
pub(crate) struct Scene {
    pub(crate) name: String,
    /// `tungsten render`'s arguments, without `-o`.
    pub(crate) render: Vec<String>,
    /// The variables the game runs with.
    pub(crate) env: BTreeMap<String, String>,
    /// The arguments as render's parser reads them, `-o` a placeholder.
    pub(crate) args: RenderArgs,
}

/// Whether `name` is a family's or a scene's name: `[a-z][a-z0-9_]*`.
pub(crate) fn valid_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// The game's families in `dir`, by name; none when it has no folder.
///
/// # Errors
///
/// A family file that does not read or is refused, a use that is no
/// family, or a cycle of uses.
pub(crate) fn load(dir: &Path) -> anyhow::Result<Vec<Family>> {
    let folder = dir.join(FOLDER);
    let mut families = Vec::new();
    if !folder.is_dir() {
        return Ok(families);
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(&folder).with_context(|| format!("cannot read '{FOLDER}'"))? {
        let path = entry
            .with_context(|| format!("cannot read '{FOLDER}'"))?
            .path();
        let json = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
        if path.is_file() && json {
            paths.push(path);
        }
    }
    paths.sort();
    for path in paths {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let file = format!("{FOLDER}/{name}");
        let Some(stem) = name.strip_suffix(".json") else {
            bail!("{file}: a family file's name ends in .json, lowercase");
        };
        let text =
            std::fs::read_to_string(&path).with_context(|| format!("cannot read '{file}'"))?;
        families.push(parse(stem, &text).map_err(|e| anyhow::anyhow!("{file}: {e}"))?);
    }
    check_uses(&families)?;
    check_declared(&families)?;
    Ok(families)
}

/// Refuses an entry two families declare, in `assets` or as an `expect`
/// key, naming both files.
fn check_declared(families: &[Family]) -> anyhow::Result<()> {
    let mut owner: BTreeMap<String, &str> = BTreeMap::new();
    for family in families {
        for key in declared(family) {
            if let Some(first) = owner.insert(key.clone(), &family.file) {
                bail!(
                    "{}: `{key}` is declared by {first} too; one family makes an entry",
                    family.file
                );
            }
        }
    }
    Ok(())
}

/// The entries a family declares by ownership key: `<section>.<id>`,
/// `data.<kind>.<id>`, a whole section by its name, and its `expect` keys.
pub(crate) fn declared(family: &Family) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for (section, value) in &family.assets {
        if WHOLE.contains(&section.as_str()) {
            keys.insert(section.clone());
            continue;
        }
        for (id, entry) in value.as_object().into_iter().flatten() {
            if section == "data" {
                for data_id in entry.as_object().into_iter().flatten().map(|(id, _)| id) {
                    keys.insert(format!("data.{id}.{data_id}"));
                }
            } else {
                keys.insert(format!("{section}.{id}"));
            }
        }
    }
    keys.extend(family.expect.keys().cloned());
    keys
}

/// The first key an object in `text`, which parsed as JSON, repeats, as its
/// path (`assets.sprites.crate`): `serde_json` keeps the last silently,
/// where the manifest's own parse refuses a repeated ID (`D-017`).
fn repeated_key(text: &str) -> Option<String> {
    fn space(b: &[u8], i: &mut usize) {
        while matches!(b.get(*i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            *i += 1;
        }
    }
    fn string(b: &[u8], i: &mut usize) {
        *i += 1;
        while let Some(&c) = b.get(*i) {
            *i += if c == b'\\' { 2 } else { 1 };
            if c == b'"' {
                return;
            }
        }
    }
    fn value(text: &str, i: &mut usize, path: &str) -> Option<String> {
        let b = text.as_bytes();
        space(b, i);
        match b.get(*i) {
            Some(b'{') => {
                *i += 1;
                let mut seen = BTreeSet::new();
                loop {
                    space(b, i);
                    match b.get(*i) {
                        Some(b'"') => {}
                        Some(b'}') | None => {
                            *i += 1;
                            return None;
                        }
                        Some(_) => *i += 1,
                    }
                    let start = *i;
                    string(b, i);
                    let key: String = serde_json::from_str(&text[start..*i]).unwrap_or_default();
                    let at = if path.is_empty() {
                        key.clone()
                    } else {
                        format!("{path}.{key}")
                    };
                    if !seen.insert(key) {
                        return Some(at);
                    }
                    space(b, i);
                    *i += 1;
                    if let Some(found) = value(text, i, &at) {
                        return Some(found);
                    }
                    space(b, i);
                    if b.get(*i) == Some(&b',') {
                        *i += 1;
                    }
                }
            }
            Some(b'[') => {
                *i += 1;
                let mut at = 0;
                loop {
                    space(b, i);
                    if matches!(b.get(*i), Some(b']') | None) {
                        *i += 1;
                        return None;
                    }
                    if let Some(found) = value(text, i, &format!("{path}[{at}]")) {
                        return Some(found);
                    }
                    at += 1;
                    space(b, i);
                    if b.get(*i) == Some(&b',') {
                        *i += 1;
                    }
                }
            }
            Some(b'"') => {
                string(b, i);
                None
            }
            _ => {
                while !matches!(
                    b.get(*i),
                    None | Some(b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r')
                ) {
                    *i += 1;
                }
                None
            }
        }
    }
    value(text, &mut 0, "")
}

/// The family `name` from its file's `text`; the error names the field.
pub(crate) fn parse(name: &str, text: &str) -> Result<Family, String> {
    if !valid_name(name) {
        return Err(format!(
            "the file's name `{name}` is no family name: [a-z][a-z0-9_]*, then .json"
        ));
    }
    let json: Value = serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
    if let Some(path) = repeated_key(text) {
        return Err(format!("{path}: given twice"));
    }
    let Value::Object(fields) = json else {
        return Err("must be a JSON object".to_owned());
    };
    if let Some(field) = fields.keys().find(|key| !FIELDS.contains(&key.as_str())) {
        return Err(format!(
            "{field}: unknown field; a family file takes {}",
            FIELDS.join(", ")
        ));
    }
    let strings = |field: &str| -> Result<Vec<String>, String> {
        match fields.get(field) {
            None => Ok(Vec::new()),
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| {
                    item.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| format!("{field}: must be an array of strings"))
                })
                .collect(),
            Some(_) => Err(format!("{field}: must be an array of strings")),
        }
    };
    let builder = if fields.contains_key("builder") {
        let command = strings("builder")?;
        if command.first().is_none_or(String::is_empty) {
            return Err(
                "builder: must name a program and its arguments, as [\"python3\", \"tools/make.py\", \"--out\", \"{out}\"]"
                    .to_owned(),
            );
        }
        Some(command)
    } else {
        None
    };
    let inputs = strings("inputs")?;
    for input in &inputs {
        if input.is_empty() || input.starts_with('/') || input.starts_with('\\') || has_drive(input)
        {
            return Err(format!(
                "inputs: `{input}` must be a path or glob from the game's folder, not absolute"
            ));
        }
    }
    let uses = strings("uses")?;
    let mut seen = BTreeSet::new();
    for used in &uses {
        if used == name {
            return Err(format!("uses: `{name}` uses itself"));
        }
        if !seen.insert(used) {
            return Err(format!("uses: `{used}` is given twice"));
        }
    }
    let lock = match fields.get("lock") {
        None => true,
        Some(Value::Bool(lock)) => *lock,
        Some(_) => return Err("lock: must be true or false".to_owned()),
    };
    let assets = match fields.get("assets") {
        None => Map::new(),
        Some(Value::Object(assets)) => assets.clone(),
        Some(_) => return Err("assets: must be a manifest fragment, an object".to_owned()),
    };
    check_assets(&assets)?;
    let expect = match fields.get("expect") {
        None => BTreeMap::new(),
        Some(Value::Object(blocks)) => blocks
            .iter()
            .map(|(key, block)| (key.clone(), block.clone()))
            .collect(),
        Some(_) => return Err("expect: must be an object of blocks by <section>.<id>".to_owned()),
    };
    for (key, block) in &expect {
        check_expect(&assets, key, block)?;
    }
    let palette = strings("palette")?;
    if let Some(colour) = palette.iter().find(|colour| !is_colour(colour)) {
        return Err(format!(
            "palette: `{colour}` is no colour: #rrggbb or #rrggbbaa"
        ));
    }
    let texels = match fields.get("texels") {
        None => 1,
        Some(texels) => (texels.as_u64())
            .and_then(|n| u32::try_from(n).ok())
            .filter(|&n| n >= 1)
            .ok_or("texels: must be a whole number from 1, the texels the art holds a world px")?,
    };
    let notes = match fields.get("notes") {
        None => String::new(),
        Some(Value::String(notes)) => notes.clone(),
        Some(_) => return Err("notes: must be a string".to_owned()),
    };
    let look = match fields.get("look") {
        None => None,
        Some(Value::String(path)) => Some(inside(path).ok_or_else(|| {
            format!("look: `{path}` must be a file's path from the game's folder, inside it")
        })?),
        Some(_) => {
            return Err("look: must be a string, a file's path from the game's folder".to_owned());
        }
    };
    let scenes = match fields.get("scenes") {
        None => Vec::new(),
        Some(Value::Array(items)) => items
            .iter()
            .enumerate()
            .map(|(at, item)| scene(at, item))
            .collect::<Result<Vec<_>, _>>()?,
        Some(_) => return Err("scenes: must be an array of scenes".to_owned()),
    };
    for (at, scene) in scenes.iter().enumerate() {
        if scenes[..at].iter().any(|other| other.name == scene.name) {
            return Err(format!("scenes: `{}` is named twice", scene.name));
        }
    }
    let checks = crate::checks::parse(fields.get("checks"), &palette)?;
    Ok(Family {
        name: name.to_owned(),
        file: format!("{FOLDER}/{name}.json"),
        builder,
        inputs,
        uses,
        lock,
        assets,
        expect,
        palette,
        texels,
        notes,
        look,
        scenes,
        checks,
    })
}

/// `path` from the game's folder, `/`-separated and without its `.` and
/// `..`; `None` when it is absolute, climbs out or names nothing (`D-224`'s
/// lexical rule).
fn inside(path: &str) -> Option<String> {
    if path.starts_with(['/', '\\']) || has_drive(path) {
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
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Whether `path` starts with a drive, `C:`.
fn has_drive(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

/// Whether `text` is `#rrggbb` or `#rrggbbaa`.
fn is_colour(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|hex| {
        (hex.len() == 6 || hex.len() == 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
    })
}

/// Checks a fragment: each section the manifest's, and each entry parsed
/// alone by core's manifest parse, so its error names the entry.
pub(crate) fn check_assets(assets: &Map<String, Value>) -> Result<(), String> {
    for (section, value) in assets {
        if !SECTIONS.contains(&section.as_str()) {
            return Err(format!(
                "assets.{section}: no manifest section of that name"
            ));
        }
        if WHOLE.contains(&section.as_str()) {
            core_parse(&json!({ section.as_str(): value }))
                .map_err(|e| format!("assets.{section}: {e}"))?;
            continue;
        }
        let Value::Object(entries) = value else {
            return Err(format!("assets.{section}: must be an object of entries"));
        };
        for (id, entry) in entries {
            if section == "data" {
                let Value::Object(kind) = entry else {
                    return Err(format!("assets.data.{id}: must be an object of entries"));
                };
                for (data_id, body) in kind {
                    core_parse(&json!({ "data": { id.as_str(): { data_id.as_str(): body } } }))
                        .map_err(|e| format!("assets.data.{id}.{data_id}: {e}"))?;
                }
                continue;
            }
            core_parse(&json!({ section.as_str(): { id.as_str(): entry } }))
                .map_err(|e| format!("assets.{section}.{id}: {e}"))?;
        }
    }
    Ok(())
}

/// Core's manifest parse of `fragment`, its error as text.
fn core_parse(fragment: &Value) -> Result<RawManifest, String> {
    serde_json::from_value::<RawManifest>(fragment.clone()).map_err(|e| e.to_string())
}

/// Checks one key and block of the `expect` map: a contract section, an
/// ID, no entry of `assets` (whose block goes in the entry), and a block
/// core's parse takes for that section.
fn check_expect(assets: &Map<String, Value>, key: &str, block: &Value) -> Result<(), String> {
    let field = format!("expect.{key}");
    let Some((section, id)) = key.split_once('.') else {
        return Err(format!(
            "{field}: the key needs its section, <section>.<id>, the section one of {}",
            CONTRACT_SECTIONS.join(", ")
        ));
    };
    if !CONTRACT_SECTIONS.contains(&section) {
        return Err(format!(
            "{field}: `{section}` takes no expect block; one of {} does",
            CONTRACT_SECTIONS.join(", ")
        ));
    }
    if id.is_empty() {
        return Err(format!("{field}: the key names no ID"));
    }
    if assets
        .get(section)
        .and_then(|entries| entries.get(id))
        .is_some()
    {
        return Err(format!(
            "{field}: `{key}` is in assets; its block goes in the entry"
        ));
    }
    let mut entry = json!({ "path": "file", "expect": block });
    if section == "sheets" {
        entry["frame"] = json!([1, 1]);
    }
    core_parse(&json!({ section: { id: entry } })).map_err(|e| format!("{field}: {e}"))?;
    Ok(())
}

/// The scene at `at` of `scenes`, checked by render's own parser.
fn scene(at: usize, item: &Value) -> Result<Scene, String> {
    let field = format!("scenes[{at}]");
    let Value::Object(fields) = item else {
        return Err(format!(
            "{field}: must be an object: {{ \"name\", \"render\", \"env\"? }}"
        ));
    };
    if let Some(key) = fields
        .keys()
        .find(|key| !["name", "render", "env"].contains(&key.as_str()))
    {
        return Err(format!(
            "{field}.{key}: unknown field; a scene takes name, render and env"
        ));
    }
    let name = match fields.get("name") {
        Some(Value::String(name)) if valid_name(name) => name.clone(),
        _ => return Err(format!("{field}.name: must be a name, [a-z][a-z0-9_]*")),
    };
    let field = format!("scenes.{name}");
    let render: Vec<String> = match fields.get("render") {
        Some(Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_owned))
            .collect::<Option<_>>()
            .ok_or_else(|| format!("{field}.render: must be an array of strings"))?,
        _ => {
            return Err(format!(
                "{field}.render: must be `tungsten render`'s arguments, an array of strings"
            ));
        }
    };
    let env = match fields.get("env") {
        None => BTreeMap::new(),
        Some(Value::Object(vars)) => vars
            .iter()
            .map(|(key, value)| match value {
                Value::String(value) if is_variable(key) => Ok((key.clone(), value.clone())),
                _ => Err(format!(
                    "{field}.env.{key}: must be a variable, [A-Z_][A-Z0-9_]*, with a string"
                )),
            })
            .collect::<Result<_, _>>()?,
        Some(_) => return Err(format!("{field}.env: must be an object of strings")),
    };
    let args = crate::args::scene_render(&render).map_err(|e| format!("{field}.render: {e}"))?;
    Ok(Scene {
        name,
        render,
        env,
        args,
    })
}

/// Whether `name` is an environment variable's name: `[A-Z_][A-Z0-9_]*`.
fn is_variable(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_uppercase() || first == b'_')
        && bytes.all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

/// Checks the families' uses across files: each a family, and no cycle,
/// which the error names in order from the first family on it.
fn check_uses(families: &[Family]) -> anyhow::Result<()> {
    let by_name: BTreeMap<&str, &Family> = families.iter().map(|f| (f.name.as_str(), f)).collect();
    for family in families {
        if let Some(unknown) = family
            .uses
            .iter()
            .find(|used| !by_name.contains_key(used.as_str()))
        {
            bail!("{}: uses: `{unknown}` is no family", family.file);
        }
    }
    if let Some(cycle) = cycle(families) {
        let first = by_name[cycle[0].as_str()];
        bail!("{}: uses: a cycle: {}", first.file, cycle.join(", "));
    }
    Ok(())
}

/// The first cycle of uses, from the family it starts at back to it; the
/// search runs in name order and each family's uses in its file's order.
fn cycle(families: &[Family]) -> Option<Vec<String>> {
    fn visit<'a>(
        name: &'a str,
        by_name: &BTreeMap<&'a str, &'a Family>,
        stack: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> Option<Vec<String>> {
        if let Some(at) = stack.iter().position(|on| *on == name) {
            let mut cycle: Vec<String> = stack[at..].iter().map(|s| (*s).to_owned()).collect();
            cycle.push(name.to_owned());
            return Some(cycle);
        }
        if done.contains(name) {
            return None;
        }
        stack.push(name);
        for used in &by_name.get(name)?.uses {
            if let Some(cycle) = visit(used, by_name, stack, done) {
                return Some(cycle);
            }
        }
        stack.pop();
        done.insert(name);
        None
    }
    let by_name: BTreeMap<&str, &Family> = families.iter().map(|f| (f.name.as_str(), f)).collect();
    let mut done = BTreeSet::new();
    for family in families {
        if let Some(cycle) = visit(&family.name, &by_name, &mut Vec::new(), &mut done) {
            return Some(cycle);
        }
    }
    None
}

/// The family file's JSON Schema, draft 2020-12, hand-built as the other
/// formats' are.
pub(crate) fn json_schema() -> Value {
    let name = json!({ "type": "string", "pattern": "^[a-z][a-z0-9_]*$" });
    json!({
        "$schema": "https://json-schema.org/draft/2020-12/schema",
        "title": "Tungsten asset family",
        "description": "A game's tools/families/<name>.json (redo 8.16): a brief's contract as data. `tungsten asset build` runs its builder and writes its files and entries, placeholders for the declared files no builder made; `tungsten asset review` shows them; `tungsten asset lock` locks them. The name is the file's stem, [a-z][a-z0-9_]*.",
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "builder": {
                "description": "The builder's command, run from the game's folder: the program, then its arguments, with {out} (where it writes its outputs, at their game-relative paths; its manifest entries as a fragment at the manifest's path) and {stage} (the game's files as the build will leave them) replaced. None makes the family a brief, its declared files placeholders.",
                "type": "array",
                "prefixItems": [{ "type": "string", "minLength": 1 }],
                "items": { "type": "string" },
                "minItems": 1
            },
            "inputs": {
                "description": "Files and globs (*, **) from the game's folder whose paths and bytes stamp the family; `..` may climb out. The family file is always one; a file a family makes, the inventory and the locks are never.",
                "type": "array",
                "items": { "type": "string", "minLength": 1, "pattern": "^(?![/\\\\])(?![A-Za-z]:)" }
            },
            "uses": {
                "description": "The families whose outputs its builder reads or whose code it draws on: they build first, and a change to one builds it again. No cycle.",
                "type": "array",
                "items": name,
                "uniqueItems": true
            },
            "lock": {
                "description": "Whether `tungsten asset lock` may lock it; false for a family driven by its sources.",
                "type": "boolean",
                "default": true
            },
            "assets": {
                "description": "A manifest fragment: the family's entries, each with its expect block, as the manifest takes them.",
                "type": "object",
                "propertyNames": { "enum": SECTIONS }
            },
            "expect": {
                "description": "expect blocks for entries the builder writes, by <section>.<id>, the section one that takes a block.",
                "type": "object",
                "propertyNames": { "pattern": "^(sprites|sheets|aseprite|animations|sounds|particles)\\..+$" },
                "additionalProperties": { "type": "object" }
            },
            "palette": {
                "description": "The family's colours, shown on its review page.",
                "type": "array",
                "items": { "type": "string", "pattern": "^#([0-9a-fA-F]{6}|[0-9a-fA-F]{8})$" }
            },
            "texels": {
                "description": "The texels its art holds a world px, 1 by default: the px of `stand`, `anchors` and `lit` are world px, each this many of the art's.",
                "type": "integer",
                "minimum": 1
            },
            "notes": {
                "description": "The brief's notes, shown on its review page.",
                "type": "string"
            },
            "look": {
                "description": "A look file of the family's own, the rules its art is judged by beside the art rubric and the game's tools/direction.md: its path from the game's folder, inside it. A review copies it into its round's folder under its own name, once however many families name it, and look.md names it.",
                "type": "string",
                "minLength": 1,
                "pattern": "^(?![/\\\\])(?![A-Za-z]:)"
            },
            "scenes": {
                "description": "What its review shoots: each `tungsten render`'s arguments without -o, and the variables the game runs with. Files a scene names sit in tools/families/<name>/.",
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["name", "render"],
                    "properties": {
                        "name": name,
                        "render": { "type": "array", "items": { "type": "string" } },
                        "env": {
                            "type": "object",
                            "propertyNames": { "pattern": "^[A-Z_][A-Z0-9_]*$" },
                            "additionalProperties": { "type": "string" }
                        }
                    }
                }
            },
            "checks": crate::checks::schema()
        },
        "examples": [{
            "builder": ["python3", "-B", "tools/crate.py", "--out", "{out}"],
            "inputs": ["tools/crate.py", "tools/sprites.py", "tools/toolkit/*.py"],
            "assets": {
                "sprites": { "crate": { "path": "sprites/crate.png", "filter": "nearest", "expect": { "size": [24, 24], "feet": 23 } } },
                "sheets": { "crate_open": { "path": "sprites/crate_open.png", "frame": [24, 24], "expect": { "count": 4 } } },
                "sounds": { "crate_hit": { "path": "sounds/crate_hit.wav", "expect": { "length": [0.1, 0.4] } } }
            },
            "palette": ["#2b2118", "#5a4128", "#9c7a4b", "#c9b48a"],
            "notes": "Oak planks with iron corners; reads as a crate at 1x.",
            "scenes": [{ "name": "sheet", "render": ["--sheet", "sprite:crate,sprite:crate_open_0,sprite:crate_open_3"] }],
            "checks": { "expect": { "loudness": { "peak": [-6, -1] } }, "loops": { "skip": ["sounds.crate_*"] } }
        }]
    })
}

#[cfg(test)]
#[path = "tests/family.rs"]
mod tests;
