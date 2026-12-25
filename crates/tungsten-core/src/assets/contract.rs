//! Asset contracts (redo 8.3): an entry's `expect` block states what code
//! assumes of its file, and `tungsten check` holds the file to it, every
//! miss one error. A load parses each block, refusing a field outside its
//! section, and keeps it in
//! [`ResolvedManifest::contracts`](super::ResolvedManifest::contracts);
//! nothing at run time reads one (Q7).
//!
//! ```json
//! "sheets": { "walk": { "path": "walk.png", "frame": [32, 32],
//!     "expect": { "size": [32, 32], "feet": 31, "count": 8, "points": ["hand"] } } }
//! ```

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::{Map, Value};

use super::manifest::{normalise_name, valid_layer_name};

/// The manifest sections whose entries take an `expect` block.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ContractSection {
    /// `sprites`: the image.
    Sprites,
    /// `sheets`: each frame alike.
    Sheets,
    /// `aseprite`: the canvas, each frame alike, and the clips its tags give.
    Aseprite,
    /// `animations`: the animation file's clip.
    Animations,
    /// `sounds`: the decoded sound.
    Sounds,
    /// `particles`: the particle config.
    Particles,
}

impl ContractSection {
    /// The section's name in a manifest.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Sprites => "sprites",
            Self::Sheets => "sheets",
            Self::Aseprite => "aseprite",
            Self::Animations => "animations",
            Self::Sounds => "sounds",
            Self::Particles => "particles",
        }
    }

    /// The fields its `expect` block takes.
    #[must_use]
    pub fn fields(self) -> &'static [&'static str] {
        match self {
            Self::Sprites => &["size", "feet", "anchor", "points", "boxes"],
            Self::Sheets => &["size", "feet", "anchor", "points", "boxes", "count"],
            Self::Aseprite => &[
                "size", "feet", "anchor", "points", "boxes", "count", "clips",
            ],
            Self::Animations => CLIP_FIELDS,
            Self::Sounds => &["length"],
            Self::Particles => &["max_alive"],
        }
    }
}

/// The fields a clip's block takes: an animation's `expect`, or one of an
/// Aseprite entry's `clips`.
const CLIP_FIELDS: &[&str] = &["frames", "sprites", "durations", "duration", "looping"];

/// What a contract states of every frame's anchor (Sexton's step 8e).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnchorExpect {
    /// `true` or `false`: whether each has one.
    Held(bool),
    /// `[x, y]`: each has one, at this point exactly.
    At([f32; 2]),
}

/// A clip's frame durations as a contract states them.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Durations {
    /// `durations`: each frame's in milliseconds, in the order it plays.
    Each(Vec<u32>),
    /// `duration`: every frame's in milliseconds.
    Every(u32),
}

/// What a clip is held to: an animation's `expect`, or one of an Aseprite
/// entry's `clips`. Each field is unset unless the block gives it.
#[non_exhaustive]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClipExpect {
    /// `frames`: how many frames it plays.
    pub frames: Option<u32>,
    /// `sprites`: the sprites it plays, by ID, in order, one a frame.
    pub sprites: Vec<String>,
    /// `durations` or `duration`.
    pub durations: Option<Durations>,
    /// `looping`: whether it loops.
    pub looping: Option<bool>,
}

/// An entry's `expect` block: each field unset unless the block gives it,
/// and only its section's given ([`ContractSection::fields`]).
#[non_exhaustive]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Expect {
    /// `size`: `[width, height]` in pixels: the image's, a sheet frame's or
    /// an Aseprite file's canvas.
    pub size: Option<[u32; 2]>,
    /// `feet`: every frame's lowest row holding a pixel of alpha above 0.
    pub feet: Option<u32>,
    /// `anchor`: whether every frame has an anchor, or the point it is at.
    pub anchor: Option<AnchorExpect>,
    /// `points`: the point names every frame has.
    pub points: Vec<String>,
    /// `boxes`: the box names every frame has.
    pub boxes: Vec<String>,
    /// `count`: how many frames the entry registers.
    pub count: Option<u32>,
    /// `clips`: an Aseprite file's clips by tag, each registered as
    /// `<id>_<tag>`.
    pub clips: BTreeMap<String, ClipExpect>,
    /// An animation's `frames`, `sprites`, `durations` or `duration`, and
    /// `looping`.
    pub clip: ClipExpect,
    /// `length`: the bounds a sound's decoded length lies within,
    /// `[min, max]` in seconds.
    pub length: Option<[f64; 2]>,
    /// `max_alive`: the most a particle config's `max_alive` may be.
    pub max_alive: Option<u32>,
}

/// An entry's contract as a load keeps it (redo 8.3), for `tungsten check`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub struct Contract {
    /// The manifest that states it.
    pub manifest: PathBuf,
    /// The entry's section.
    pub section: ContractSection,
    /// The entry's ID.
    pub id: String,
    /// The entry's file, resolved.
    pub file: PathBuf,
    /// The sprite IDs the entry registered, in order: a sprite's own, a
    /// sheet's or an Aseprite file's frames; empty in other sections.
    pub frames: Vec<String>,
    /// What it expects.
    pub expect: Expect,
}

/// Parses an entry's `expect` block in `section`: each field must be the
/// section's, and each error names its path from `expect`.
pub(crate) fn parse_expect(section: ContractSection, value: &Value) -> Result<Expect, String> {
    let Value::Object(fields) = value else {
        return Err(format!(
            "expect: must be an object of what the file holds (got {value})"
        ));
    };
    let mut expect = Expect::default();
    if section == ContractSection::Animations {
        expect.clip = parse_clip("expect", fields, &entry_takes(section))?;
        return Ok(expect);
    }
    let takes = |field: &str| section.fields().contains(&field);
    for (field, value) in fields {
        let path = format!("expect.{field}");
        match field.as_str() {
            "size" if takes(field) => expect.size = Some(size(&path, value)?),
            "feet" if takes(field) => {
                expect.feet = Some(whole(&path, value, 0, "a row, a whole number")?);
            }
            "anchor" if takes(field) => expect.anchor = Some(anchor(&path, value)?),
            "points" if takes(field) => expect.points = names(&path, value, "point")?,
            "boxes" if takes(field) => expect.boxes = names(&path, value, "box")?,
            "count" if takes(field) => {
                expect.count = Some(whole(&path, value, 1, "a whole number above 0")?);
            }
            "clips" if takes(field) => expect.clips = clips(&path, value)?,
            "length" if takes(field) => expect.length = Some(length(&path, value)?),
            "max_alive" if takes(field) => {
                expect.max_alive = Some(whole(&path, value, 1, "a whole number above 0")?);
            }
            _ => return Err(format!("{path}: {}, not `{field}`", entry_takes(section))),
        }
    }
    Ok(expect)
}

/// "a `sprites` entry's `expect` takes `size`, …": what `section`'s block
/// takes.
fn entry_takes(section: ContractSection) -> String {
    let name = section.name();
    let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!(
        "{article} `{name}` entry's `expect` takes {}",
        listed(section.fields())
    )
}

/// A clip's block at `path`; `takes` says what it takes when a field is
/// not a clip's.
fn parse_clip(path: &str, fields: &Map<String, Value>, takes: &str) -> Result<ClipExpect, String> {
    let mut clip = ClipExpect::default();
    if fields.contains_key("durations") && fields.contains_key("duration") {
        return Err(format!(
            "{path}: gives `durations` and `duration`; a clip takes one"
        ));
    }
    for (field, value) in fields {
        let at = format!("{path}.{field}");
        match field.as_str() {
            "frames" => clip.frames = Some(whole(&at, value, 1, "a whole number above 0")?),
            "sprites" => clip.sprites = played(&at, value)?,
            "durations" => {
                let Some(list) = value.as_array().filter(|list| !list.is_empty()) else {
                    return Err(format!(
                        "{at}: must list each frame's milliseconds (got {value})"
                    ));
                };
                let each = list
                    .iter()
                    .enumerate()
                    .map(|(i, ms)| whole(&format!("{at}[{i}]"), ms, 0, "whole milliseconds"))
                    .collect::<Result<_, _>>()?;
                clip.durations = Some(Durations::Each(each));
            }
            "duration" => {
                let every = whole(&at, value, 0, "whole milliseconds")?;
                clip.durations = Some(Durations::Every(every));
            }
            "looping" => clip.looping = Some(flag(&at, value)?),
            _ => return Err(format!("{at}: {takes}, not `{field}`")),
        }
    }
    Ok(clip)
}

/// An Aseprite entry's `clips`: an object of clip blocks by tag, each tag
/// as it registers, normalised.
fn clips(path: &str, value: &Value) -> Result<BTreeMap<String, ClipExpect>, String> {
    let Value::Object(tags) = value else {
        return Err(format!(
            "{path}: must be an object of clips by tag (got {value})"
        ));
    };
    let takes = format!("a clip takes {}", listed(CLIP_FIELDS));
    let mut clips = BTreeMap::new();
    for (tag, block) in tags {
        match normalise_name(tag) {
            Some(name) if name == *tag => {}
            Some(name) => {
                return Err(format!(
                    "{path}: tag `{tag}` registers as `{name}`; name it so"
                ));
            }
            None => {
                return Err(format!(
                    "{path}: `{tag}` names no tag, since it leaves no name that starts with a letter"
                ));
            }
        }
        let at = format!("{path}.{tag}");
        let Value::Object(fields) = block else {
            return Err(format!("{at}: must be an object (got {block})"));
        };
        clips.insert(tag.clone(), parse_clip(&at, fields, &takes)?);
    }
    Ok(clips)
}

/// A whole number from `min` that fits a `u32`, else an error saying it
/// must be `what`.
fn whole(path: &str, value: &Value, min: u32, what: &str) -> Result<u32, String> {
    value
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .filter(|&n| n >= min)
        .ok_or_else(|| format!("{path}: must be {what} (got {value})"))
}

/// `true`, `false` or `[x, y]`, the point read as an entry's own `anchor`
/// is, so the two compare exactly.
fn anchor(path: &str, value: &Value) -> Result<AnchorExpect, String> {
    if let Value::Bool(held) = value {
        return Ok(AnchorExpect::Held(*held));
    }
    serde_json::from_value(value.clone())
        .map(AnchorExpect::At)
        .map_err(|_| format!("{path}: must be `true`, `false` or a point `[x, y]` (got {value})"))
}

/// The sprites a clip plays, by ID and in order: one at least, each as
/// often as it plays.
fn played(path: &str, value: &Value) -> Result<Vec<String>, String> {
    let Some(list) = value.as_array().filter(|list| !list.is_empty()) else {
        return Err(format!(
            "{path}: must list the sprites it plays, by ID (got {value})"
        ));
    };
    (list.iter().enumerate())
        .map(|(i, id)| {
            (id.as_str().filter(|id| !id.is_empty()))
                .map(str::to_owned)
                .ok_or_else(|| format!("{path}[{i}]: must be a sprite's ID (got {id})"))
        })
        .collect()
}

fn flag(path: &str, value: &Value) -> Result<bool, String> {
    value
        .as_bool()
        .ok_or_else(|| format!("{path}: must be `true` or `false` (got {value})"))
}

/// `[width, height]`, each a whole number above 0.
fn size(path: &str, value: &Value) -> Result<[u32; 2], String> {
    let pair = value.as_array().and_then(|pair| match pair.as_slice() {
        [w, h] => Some([w, h].map(|n| n.as_u64().and_then(|n| u32::try_from(n).ok()))),
        _ => None,
    });
    match pair {
        Some([Some(width), Some(height)]) if width > 0 && height > 0 => Ok([width, height]),
        _ => Err(format!(
            "{path}: must be `[width, height]`, whole numbers above 0 (got {value})"
        )),
    }
}

/// `[min, max]` seconds, finite, with `0 <= min <= max`.
fn length(path: &str, value: &Value) -> Result<[f64; 2], String> {
    let pair = value.as_array().and_then(|pair| match pair.as_slice() {
        [min, max] => Some([min.as_f64(), max.as_f64()]),
        _ => None,
    });
    match pair {
        Some([Some(min), Some(max)])
            if min.is_finite() && max.is_finite() && 0.0 <= min && min <= max =>
        {
            Ok([min, max])
        }
        _ => Err(format!(
            "{path}: must be `[min, max]` seconds, finite, with 0 <= min <= max (got {value})"
        )),
    }
}

/// A list of `kind` names, each `[a-z][a-z0-9_]*` and listed once.
fn names(path: &str, value: &Value, kind: &str) -> Result<Vec<String>, String> {
    let Some(list) = value.as_array() else {
        return Err(format!(
            "{path}: must be a list of {kind} names (got {value})"
        ));
    };
    let mut names: Vec<String> = Vec::with_capacity(list.len());
    for (i, name) in list.iter().enumerate() {
        let Some(name) = name.as_str().filter(|name| valid_layer_name(name)) else {
            return Err(format!(
                "{path}[{i}]: must be a {kind} name, `[a-z][a-z0-9_]*` (got {name})"
            ));
        };
        if names.iter().any(|held| held == name) {
            return Err(format!("{path}: lists `{name}` twice"));
        }
        names.push(name.to_owned());
    }
    Ok(names)
}

/// "`a`, `b` and `c`".
fn listed(fields: &[&str]) -> String {
    let quoted: Vec<String> = fields.iter().map(|field| format!("`{field}`")).collect();
    match quoted.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => quoted.concat(),
    }
}

#[cfg(test)]
#[path = "../tests/assets/contract.rs"]
mod tests;
