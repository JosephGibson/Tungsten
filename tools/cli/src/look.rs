//! The review's fresh-context look (redo 8.16). Each round's folder holds
//! `look.md`, a brief an agent with no other context judges the round
//! from, `rubric.md`, the CLI's copy of `docs/art-rubric.md`, and
//! `direction.md`, the game's `tools/direction.md` when it has one.
//! `look.md` names the round and its stamp, the SHA-256 of every other
//! file in the round's folder by path and bytes, and asks what each item
//! reads as and where it misses its brief, the rubric and the direction
//! file by the owner's bar. `asset review --look` records the answer on
//! the round it names while the round's files still give that stamp.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, anyhow, bail};
use serde_json::{Map, Value, json};

use crate::review_page::{FamilyView, Img, decibels};
use crate::sha256::{Sha256, hex};

/// The brief, in a round's folder.
pub(crate) const BRIEF: &str = "look.md";
/// The rubric's copy, in a round's folder.
pub(crate) const RUBRIC_FILE: &str = "rubric.md";
/// The owner's recorded verdicts as rules, so a look needs no engine
/// checkout.
pub(crate) const RUBRIC: &str = include_str!("../../../docs/art-rubric.md");
/// A game's house style, from its folder.
pub(crate) const DIRECTION: &str = "tools/direction.md";
/// The direction file's copy, in a round's folder.
pub(crate) const DIRECTION_FILE: &str = "direction.md";

/// A look recorded on a round: the stamp of the files it judged and what
/// it found of each item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Look {
    pub(crate) stamp: String,
    pub(crate) items: Vec<Reading>,
}

/// What an item reads as, and its miss against its brief, the rubric and
/// the direction file, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reading {
    pub(crate) id: String,
    pub(crate) reads: String,
    pub(crate) miss: Option<String>,
}

/// An answer to a round's `look.md`: the round it judged, and its look.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answer {
    pub(crate) round: u32,
    pub(crate) look: Look,
}

/// A family as the brief shows it: the round's view of it and each item's
/// `expect`.
pub(crate) struct Brief<'a> {
    pub(crate) view: &'a FamilyView,
    /// Each item's `expect`, as its entry writes it, by key.
    pub(crate) expects: BTreeMap<String, String>,
}

impl Look {
    /// The items it read of `entries`, and those it found a miss in.
    pub(crate) fn counts(&self, entries: &BTreeSet<String>) -> (usize, usize) {
        let read: Vec<&Reading> = (self.items.iter())
            .filter(|item| entries.contains(&item.id))
            .collect();
        let missed = read.iter().filter(|item| item.miss.is_some()).count();
        (read.len(), missed)
    }

    /// As `review.json` records it.
    pub(crate) fn json(&self) -> Value {
        let items: Vec<Value> = (self.items.iter())
            .map(|item| {
                let mut fields = Map::new();
                fields.insert("id".to_owned(), json!(item.id));
                fields.insert("reads".to_owned(), json!(item.reads));
                if let Some(miss) = &item.miss {
                    fields.insert("miss".to_owned(), json!(miss));
                }
                Value::Object(fields)
            })
            .collect();
        json!({ "stamp": self.stamp, "items": items })
    }

    /// The look `review.json` records, or an answer's `stamp` and `items`;
    /// `fields` may hold no field but `allowed`.
    fn from_fields(
        fields: &Map<String, Value>,
        allowed: &[&str],
        what: &str,
    ) -> anyhow::Result<Self> {
        if let Some(unknown) = fields.keys().find(|key| !allowed.contains(&key.as_str())) {
            bail!("{what}: unknown field `{unknown}`: {}", allowed.join(", "));
        }
        let stamp = (fields.get("stamp").and_then(Value::as_str))
            .ok_or_else(|| anyhow!("{what}: `stamp` must be the stamp look.md names"))?;
        let Some(Value::Array(answered)) = fields.get("items") else {
            bail!("{what}: `items` must be an array of {{ \"id\", \"reads\", \"miss\"? }}");
        };
        let mut items = Vec::new();
        let mut seen = BTreeSet::new();
        for (at, item) in answered.iter().enumerate() {
            let Value::Object(item) = item else {
                bail!("{what}: items[{at}] must be an object");
            };
            if let Some(unknown) =
                (item.keys()).find(|key| !["id", "reads", "miss"].contains(&key.as_str()))
            {
                bail!("{what}: items[{at}]: unknown field `{unknown}`: id, reads and miss");
            }
            let text = |field: &str| -> anyhow::Result<Option<String>> {
                match item.get(field) {
                    None | Some(Value::Null) => Ok(None),
                    Some(Value::String(text)) if text.trim().is_empty() => Ok(None),
                    Some(Value::String(text)) => Ok(Some(text.clone())),
                    Some(_) => bail!("{what}: items[{at}].{field} must be a string"),
                }
            };
            let id = text("id")?.ok_or_else(|| anyhow!("{what}: items[{at}] needs an `id`"))?;
            if !seen.insert(id.clone()) {
                bail!("{what}: `{id}` is answered twice");
            }
            items.push(Reading {
                reads: text("reads")?
                    .ok_or_else(|| anyhow!("{what}: items[{at}] needs what `{id}` reads as"))?,
                miss: text("miss")?,
                id,
            });
        }
        Ok(Self {
            stamp: stamp.to_owned(),
            items,
        })
    }

    /// The look `review.json` records as `json`.
    pub(crate) fn from_json(json: &Value, what: &str) -> anyhow::Result<Self> {
        let Value::Object(fields) = json else {
            bail!("{what}: must be an object");
        };
        Self::from_fields(fields, &["stamp", "items"], what)
    }
}

/// The answer in `path`: `{ "round", "stamp", "items": [{ "id", "reads",
/// "miss"? }] }`, each id once.
pub(crate) fn read_answer(path: &Path) -> anyhow::Result<Answer> {
    let what = format!("--look '{}'", path.display());
    let text = std::fs::read_to_string(path).with_context(|| format!("{what}: cannot read it"))?;
    let json: Value = serde_json::from_str(&text).with_context(|| format!("{what}: not JSON"))?;
    let Value::Object(fields) = &json else {
        bail!("{what}: must be an object: {{ \"round\", \"stamp\", \"items\" }}");
    };
    let round = (fields.get("round").and_then(Value::as_u64))
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| anyhow!("{what}: `round` must be the round look.md names"))?;
    Ok(Answer {
        round,
        look: Look::from_fields(fields, &["round", "stamp", "items"], &what)?,
    })
}

/// The stamp of the round's folder `dir`: the SHA-256 of every file in it
/// but `look.md` and a desktop's clutter, each by its `/`-separated path
/// and its bytes, in path order.
pub(crate) fn stamp(dir: &Path) -> anyhow::Result<String> {
    let files = crate::review::files_under(dir)
        .with_context(|| format!("cannot read '{}'", dir.display()))?;
    let mut hash = Sha256::new();
    for rel in (files.iter()).filter(|rel| *rel != BRIEF && !clutter(rel)) {
        let path = dir.join(rel);
        let bytes =
            std::fs::read(&path).with_context(|| format!("cannot read '{}'", path.display()))?;
        hash.framed(rel.as_bytes());
        hash.framed(&bytes);
    }
    Ok(hex(&hash.finish()))
}

/// Whether `rel` is what a file manager leaves in a folder it shows, which
/// the review never writes: a dotfile or a file in a dot folder (macOS's
/// `.DS_Store`, KDE's `.directory`), `Thumbs.db` or `desktop.ini`.
fn clutter(rel: &str) -> bool {
    rel.split('/').any(|part| part.starts_with('.'))
        || rel.rsplit('/').next().is_some_and(|name| {
            name.eq_ignore_ascii_case("thumbs.db") || name.eq_ignore_ascii_case("desktop.ini")
        })
}

/// `text` as a Markdown code span, fenced by more backticks than any run in
/// it, and spaced from a backtick at either end.
pub(crate) fn code(text: &str) -> String {
    let longest = (text.split(|c| c != '`')).map(str::len).max().unwrap_or(0);
    let fence = "`".repeat(longest + 1);
    let pad = if text.starts_with('`') || text.ends_with('`') {
        " "
    } else {
        ""
    };
    format!("{fence}{pad}{text}{pad}{fence}")
}

/// `text` as one word of a POSIX shell's command line: as it is when it
/// holds nothing the shell reads, else in single quotes.
pub(crate) fn shell_word(text: &str) -> String {
    let plain = !text.is_empty()
        && (text.chars()).all(|c| c.is_ascii_alphanumeric() || "_./+:@%=,-".contains(c));
    if plain {
        text.to_owned()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

/// Writes `rubric.md`, then `direction.md`, a copy of the game's
/// direction file `direction` when it has one, then `look.md`, in the
/// round's folder `dir` once the round's other files are written; returns
/// the stamp `look.md` names. `command` is the review's, which `--look`
/// follows.
pub(crate) fn write(
    dir: &Path,
    round: u32,
    command: &str,
    direction: Option<&Path>,
    briefs: &[Brief],
) -> anyhow::Result<String> {
    let path = dir.join(RUBRIC_FILE);
    std::fs::write(&path, RUBRIC).with_context(|| format!("cannot write '{}'", path.display()))?;
    if let Some(direction) = direction {
        let path = dir.join(DIRECTION_FILE);
        std::fs::copy(direction, &path).with_context(|| {
            format!(
                "cannot copy '{}' to '{}'",
                direction.display(),
                path.display()
            )
        })?;
    }
    let stamp = stamp(dir)?;
    let path = dir.join(BRIEF);
    let text = brief(dir, round, &stamp, command, direction.is_some(), briefs);
    std::fs::write(&path, text).with_context(|| format!("cannot write '{}'", path.display()))?;
    Ok(stamp)
}

/// `look.md`'s text, for the round's folder `dir`, which holds
/// `direction.md` when `direction`.
fn brief(
    dir: &Path,
    round: u32,
    stamp: &str,
    command: &str,
    direction: bool,
    briefs: &[Brief],
) -> String {
    let prefix = format!("round-{round}/");
    let path = |image: &Img| -> String {
        (image.src.strip_prefix(&prefix))
            .unwrap_or(&image.src)
            .to_owned()
    };
    let (house, rules) = if direction {
        (
            format!(", and `{DIRECTION_FILE}` the game's house style, a copy of its `{DIRECTION}`"),
            format!("`{RUBRIC_FILE}` or `{DIRECTION_FILE}`"),
        )
    } else {
        (
            format!("; the game has no `{DIRECTION}`"),
            format!("`{RUBRIC_FILE}`"),
        )
    };
    let mut out = format!(
        "# Look: round {round}\n\nStamp: `{stamp}`\n\nYou judge this round of a game's generated art with no other context. Every image and file named here is in this folder, by its path from it. `{RUBRIC_FILE}` holds the owner's recorded verdicts as rules{house}. Zoomed images carry the review's marks, not the art's: the anchor in magenta, points in cyan, boxes in yellow.\n"
    );
    for brief in briefs {
        let family = brief.view;
        let _ = write!(out, "\n## Family `{}`\n\n", family.name);
        let _ = writeln!(
            out,
            "- Brief: {}",
            if family.notes.is_empty() {
                "none"
            } else {
                &family.notes
            }
        );
        if !family.palette.is_empty() {
            let _ = writeln!(out, "- Palette: `{}`", family.palette.join("`, `"));
        }
        if !family.checks.counts.is_empty() {
            let _ = writeln!(out, "- Checks: {}", code(&family.checks.line(&family.name)));
        }
        let keys: BTreeSet<&str> = family.items.iter().map(|item| item.key.as_str()).collect();
        let of = |miss: &&String| -> Option<String> {
            let (_, rest) = miss.split_once(' ')?;
            let (key, _) = rest.split_once(": ")?;
            Some(key.to_owned())
        };
        for miss in &family.checks.misses {
            if of(&miss).is_none_or(|key| !keys.contains(key.as_str())) {
                let _ = writeln!(out, "- Check miss: {}", code(miss));
            }
        }
        for (caption, image) in &family.check_images {
            let _ = writeln!(out, "- Check image, {caption}: `{}`", path(image));
        }
        for scene in &family.scenes {
            if let Some(error) = &scene.error {
                let _ = writeln!(out, "- Scene `{}`: not shot: {error}", scene.name);
            } else {
                let frames: Vec<String> = scene.frames.iter().map(path).collect();
                let _ = writeln!(out, "- Scene `{}`: `{}`", scene.name, frames.join("`, `"));
            }
        }
        for item in &family.items {
            let _ = write!(out, "\n### `{}`", item.key);
            // The round's copy of its file, which the folder holds.
            if let Some(file) = &item.file {
                if dir.join("files").join(file).is_file() {
                    let _ = write!(out, " (`files/{file}`)");
                } else {
                    let _ = write!(out, " (`{file}`, not in the round)");
                }
            }
            out.push_str("\n\n");
            match brief.expects.get(&item.key) {
                Some(expect) => {
                    let _ = writeln!(out, "- `expect`: {}", code(expect));
                }
                None => out.push_str("- `expect`: none\n"),
            }
            let misses: Vec<&String> = (family.checks.misses.iter())
                .filter(|miss| of(miss).is_some_and(|key| key == item.key))
                .collect();
            if family.checks.counts.is_empty() {
                out.push_str("- Checks: none set\n");
            } else if misses.is_empty() {
                out.push_str("- Checks: no miss\n");
            }
            for miss in misses {
                let _ = writeln!(out, "- Check miss: {}", code(miss));
            }
            for picture in &item.pictures {
                let _ = writeln!(
                    out,
                    "- `{}`: 1x `{}`, {}x marked `{}`",
                    picture.id,
                    path(&picture.one),
                    picture.zoom,
                    path(&picture.zoomed)
                );
                for map in &picture.maps {
                    let _ = writeln!(
                        out,
                        "  - {}: 1x `{}`, {}x `{}`",
                        map.what,
                        path(&map.one),
                        picture.zoom,
                        path(&map.zoomed)
                    );
                }
            }
            for clip in &item.clips {
                let frames: Vec<String> = (clip.frames.iter())
                    .map(|(sprite, ms, image)| match image {
                        Some(image) => format!("`{sprite}` {ms} ms `{}`", path(image)),
                        None => format!("`{sprite}` {ms} ms, not in the manifest"),
                    })
                    .collect();
                let _ = writeln!(
                    out,
                    "- Clip `{}`, {}: {}",
                    clip.id,
                    if clip.looping { "looping" } else { "once" },
                    frames.join(", ")
                );
            }
            if let Some(sound) = &item.sound {
                let _ = write!(
                    out,
                    "- Sound `{}`: {:.3} s, peak {}, RMS {}",
                    (sound.src.strip_prefix(&prefix)).unwrap_or(&sound.src),
                    sound.seconds,
                    decibels(sound.peak),
                    decibels(sound.rms)
                );
                if let Some([least, most]) = sound.expect {
                    let _ = write!(out, ", expected {least} to {most} s");
                }
                out.push('\n');
            }
        }
    }
    let _ = write!(
        out,
        "\n## The task\n\nFor each item above, from its images and measures alone:\n\n1. Open its 1x image, then its zoomed one.\n2. Name in a few words what it reads as at 1x: what a player would take it for, not what its key says.\n3. Name each miss, quoting the rule or the words it fails. Leave `miss` out when it misses nothing.\n\nA miss is what the owner would send the round back for, one of these:\n\n- At 1x the item reads as something other than its brief names, or shows less than its brief asks for.\n- It breaks a rule in {rules} as the rule is written. A rule judges only what its words name: a rule on one effect does not judge another.\n- A defect: art cut by its frame's edge, a seam or gap where pieces join, or a stray pixel.\n- A check's miss above, when you see it.\n\nLeave out the rest: taste, what the brief does not ask for, and calls outside the art, such as a HUD's layout. The owner has accepted rounds that had them.\n\nWrite the answer as JSON, each item once by its key, to a file outside this folder (a file added here changes the stamp):\n\n```json\n{{ \"round\": {round}, \"stamp\": \"{stamp}\", \"items\": [{{ \"id\": \"<key>\", \"reads\": \"<what it reads as>\", \"miss\": \"<its miss>\" }}] }}\n```\n\nIt is recorded with {}, from the game's folder, which refuses it once this round is redrawn over a changed file.\n",
        code(&format!("{command} --look <file>"))
    );
    out
}

#[cfg(test)]
#[path = "tests/look.rs"]
mod tests;
