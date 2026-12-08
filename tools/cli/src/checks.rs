//! A family's checks (redo 8.16): its file's tenth field, `checks`, maps a
//! check's name to `false`, `true` or its settings, and `asset review` runs
//! each on the family's items as it reads them, each item passed or
//! missed. A check the field leaves out runs as its default: `expect` and
//! `loops` on, `palette` on when the family has a palette.
//!
//! ```json
//! "checks": { "expect": { "loudness": { "peak": [-6, -1] } }, "loops": { "skip": ["sounds.crate_*"] } }
//! ```
//!
//! Each check's settings may carry `skip`, the items it leaves out by
//! `<section>.<id>`, a trailing `*` allowed. These are refused, naming the
//! field: an unknown check or setting, a value that is not `false`, `true`
//! or an object, a setting out of shape, `palette` on with no palette, and
//! (when the review runs) a skip that matches no item.
//!
//! - `expect`: each item's `expect` block as the review measures it: a
//!   frame's `size`, `count`, a clip's frames, durations and looping, a
//!   sound's `length`; with `loudness`, each sound's peak and RMS in dBFS
//!   within their bounds. `feet`, `points`, `boxes` and `max_alive` stay
//!   `tungsten check`'s, which `asset build` runs.
//! - `palette`: each pixel with alpha above 0 in the items' images, their
//!   maps and placeholders aside, is a palette colour: `#rrggbbaa` by its
//!   four channels, `#rrggbb` by three at alpha 255.
//! - `loops`: a looping sound's step from its last sample to its first, in
//!   each channel, is no larger than its largest step inside; a looping
//!   clip's change from its last frame to its first, in pixels, is at most
//!   [`CLIP_WRAP`] times its largest change inside. A loop of fewer than
//!   three frames or samples, or a frame it cannot read, is not judged.

use std::collections::BTreeSet;
use std::rc::Rc;

use serde_json::{Map, Value, json};
use tungsten_core::assets::{ClipExpect, Durations, Expect};

use crate::png::Rgba;
use crate::review_page::decibels;

/// How far a looping clip's change from its last frame to its first may
/// pass its largest change inside: example 01's accepted cycles reach 1.33
/// times (`ex10_charge_streak`), a seam twice.
pub(crate) const CLIP_WRAP: f64 = 1.5;

/// A check as the format states it.
struct Spec {
    name: &'static str,
    /// Its settings besides `skip`.
    settings: &'static [&'static str],
    /// What it does, for the schema.
    about: &'static str,
}

/// The checks, in the order they run and report.
const SPECS: [Spec; 3] = [
    Spec {
        name: "expect",
        settings: &["loudness"],
        about: "On: each item's expect block as the review measures it (a frame's size, count, a clip's frames, durations and looping, a sound's length); with loudness, each sound's peak and RMS in dBFS within [lo, hi].",
    },
    Spec {
        name: "palette",
        settings: &[],
        about: "On when palette is set: each pixel with alpha above 0 in the items' images, maps and placeholders aside, is a palette colour (#rrggbbaa by its four channels, #rrggbb by three at alpha 255).",
    },
    Spec {
        name: "loops",
        settings: &[],
        about: "On: a looping sound's step from its last sample to its first, in each channel, no larger than its largest inside; a looping clip's change from its last frame to its first, in pixels, at most 1.5 times its largest inside.",
    },
];

/// The checks' names, in the order they run.
pub(crate) fn names() -> Vec<&'static str> {
    SPECS.iter().map(|spec| spec.name).collect()
}

/// A family's `checks` field: each check it names, with its settings, or
/// `None` where it turns the check off.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Checks(Vec<(String, Option<Map<String, Value>>)>);

impl Checks {
    /// The settings `check` runs with for a family with or without a
    /// palette, `None` when it does not run.
    fn settings(&self, check: &str, palette: bool) -> Option<Map<String, Value>> {
        match self.0.iter().find(|(name, _)| name == check) {
            Some((_, settings)) => settings.clone(),
            None if check == "palette" && !palette => None,
            None => Some(Map::new()),
        }
    }
}

/// The field `checks` from a family file, `None` when the file leaves it
/// out; `palette` is the family's. The error names the field.
pub(crate) fn parse(value: Option<&Value>, palette: &[String]) -> Result<Checks, String> {
    let Some(value) = value else {
        return Ok(Checks::default());
    };
    let Value::Object(named) = value else {
        return Err(
            "checks: must be an object of checks by name, each false, true or its settings"
                .to_owned(),
        );
    };
    let mut checks = Vec::new();
    for (name, value) in named {
        let Some(spec) = SPECS.iter().find(|spec| spec.name == name) else {
            return Err(format!(
                "checks.{name}: no check of that name; the checks are {}",
                names().join(", ")
            ));
        };
        let settings = match value {
            Value::Bool(false) => None,
            Value::Bool(true) => Some(Map::new()),
            Value::Object(settings) => {
                for key in settings.keys() {
                    if key != "skip" && !spec.settings.contains(&key.as_str()) {
                        let mut takes = vec!["skip"];
                        takes.extend(spec.settings);
                        return Err(format!(
                            "checks.{name}.{key}: no setting of that name; {name} takes {}",
                            takes.join(", ")
                        ));
                    }
                }
                skips(name, settings)?;
                if let Some(loudness) = settings.get("loudness") {
                    bounds(&format!("checks.{name}.loudness"), loudness)?;
                }
                Some(settings.clone())
            }
            _ => {
                return Err(format!(
                    "checks.{name}: must be false, true or its settings, an object"
                ));
            }
        };
        if name == "palette" && settings.is_some() && palette.is_empty() {
            return Err(
                "checks.palette: the family has no palette to hold its pixels to".to_owned(),
            );
        }
        checks.push((name.clone(), settings));
    }
    Ok(Checks(checks))
}

/// The items a check's settings `skip`, each `<section>.<id>` with a
/// trailing `*` allowed.
fn skips(check: &str, settings: &Map<String, Value>) -> Result<Vec<String>, String> {
    let refused =
        || format!("checks.{check}.skip: must be an array of <section>.<id>, a trailing * allowed");
    let Some(skip) = settings.get("skip") else {
        return Ok(Vec::new());
    };
    let Value::Array(patterns) = skip else {
        return Err(refused());
    };
    patterns
        .iter()
        .map(|pattern| {
            let text = pattern.as_str().ok_or_else(refused)?;
            let stem = text.strip_suffix('*').unwrap_or(text);
            let shaped = stem.split_once('.').is_some_and(|(section, _)| {
                !section.is_empty() && !stem.contains('*') && !stem.contains(char::is_whitespace)
            });
            if shaped {
                Ok(text.to_owned())
            } else {
                Err(format!(
                    "checks.{check}.skip: `{text}` is no <section>.<id>, a trailing * allowed"
                ))
            }
        })
        .collect()
}

/// Whether item `key` matches the skip `pattern`.
fn matches(pattern: &str, key: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => key.starts_with(prefix),
        None => key == pattern,
    }
}

/// A sound's loudness bounds in dBFS: `peak` and `rms`, each `[lo, hi]`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Loudness {
    peak: Option<[f64; 2]>,
    rms: Option<[f64; 2]>,
}

/// `loudness` at `path`: `{ "peak": [lo, hi], "rms": [lo, hi] }`, at least
/// one, each `lo` at most `hi`.
fn bounds(path: &str, value: &Value) -> Result<Loudness, String> {
    let shape = || format!("{path}: must be {{ \"peak\": [lo, hi], \"rms\": [lo, hi] }} in dBFS");
    let Value::Object(fields) = value else {
        return Err(shape());
    };
    let mut loudness = Loudness::default();
    for (field, value) in fields {
        let pair = value
            .as_array()
            .filter(|pair| pair.len() == 2)
            .and_then(|pair| Some([pair[0].as_f64()?, pair[1].as_f64()?]))
            .filter(|[lo, hi]| lo <= hi)
            .ok_or_else(|| format!("{path}.{field}: must be [lo, hi] in dBFS, lo at most hi"))?;
        match field.as_str() {
            "peak" => loudness.peak = Some(pair),
            "rms" => loudness.rms = Some(pair),
            _ => {
                return Err(format!(
                    "{path}.{field}: no bound of that name; peak or rms"
                ));
            }
        }
    }
    if loudness.peak.is_none() && loudness.rms.is_none() {
        return Err(shape());
    }
    Ok(loudness)
}

/// An item as the checks read it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Subject {
    /// `<section>.<id>`, or `data.<kind>.<id>`.
    pub(crate) key: String,
    /// Whether its file is a placeholder, a declared file no builder made.
    pub(crate) placeholder: bool,
    /// Its entry's `expect` block, as core reads it.
    pub(crate) expect: Option<Expect>,
    /// Each sprite it registers and its image, its maps aside.
    pub(crate) frames: Vec<(String, Rc<Rgba>)>,
    pub(crate) clips: Vec<ClipSubject>,
    pub(crate) sound: Option<SoundSubject>,
}

/// A clip as the checks read it.
#[derive(Debug, Clone, Default)]
pub(crate) struct ClipSubject {
    pub(crate) id: String,
    pub(crate) looping: bool,
    /// Each frame's sprite, its duration in milliseconds and its image,
    /// `None` for a sprite the manifest does not hold.
    pub(crate) frames: Vec<(String, u32, Option<Rc<Rgba>>)>,
}

/// A sound as the checks read it.
#[derive(Debug, Clone, Default)]
pub(crate) struct SoundSubject {
    pub(crate) looping: bool,
    pub(crate) seconds: f64,
    /// Its peak and RMS in dBFS, `-inf` for silence.
    pub(crate) peak: f64,
    pub(crate) rms: f64,
    pub(crate) channels: usize,
    /// Its samples, interleaved.
    pub(crate) samples: Rc<Vec<f32>>,
}

/// What a family's checks found: each check that ran with its items passed
/// and missed, and each miss's line, `<check> <key>: <what>`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) counts: Vec<(String, usize, usize)>,
    pub(crate) misses: Vec<String>,
}

impl Report {
    pub(crate) fn passed(&self) -> usize {
        self.counts.iter().map(|(_, passed, _)| passed).sum()
    }

    pub(crate) fn missed(&self) -> usize {
        self.counts.iter().map(|(_, _, missed)| missed).sum()
    }

    /// The family's line: `<family>: checks: P passed, M missed`.
    pub(crate) fn line(&self, family: &str) -> String {
        format!(
            "{family}: checks: {} passed, {} missed",
            self.passed(),
            self.missed()
        )
    }
}

/// A family's checks as `review.json` records them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Recorded {
    pub(crate) passed: usize,
    pub(crate) missed: usize,
    pub(crate) misses: Vec<String>,
}

impl Recorded {
    pub(crate) fn of(report: &Report) -> Self {
        Self {
            passed: report.passed(),
            missed: report.missed(),
            misses: report.misses.clone(),
        }
    }

    pub(crate) fn json(&self) -> Value {
        json!({ "passed": self.passed, "missed": self.missed, "misses": self.misses })
    }

    /// The record at `value`, which `at` names in an error.
    pub(crate) fn from_json(value: &Value, at: &str) -> Result<Self, String> {
        let count = |field: &str| {
            (value.get(field).and_then(Value::as_u64))
                .and_then(|n| usize::try_from(n).ok())
                .ok_or_else(|| format!("{at}.{field} must be a whole number"))
        };
        let misses = (value.get("misses").and_then(Value::as_array))
            .ok_or_else(|| format!("{at}.misses must be an array of strings"))?
            .iter()
            .map(|miss| {
                (miss.as_str().map(str::to_owned))
                    .ok_or_else(|| format!("{at}.misses must be an array of strings"))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            passed: count("passed")?,
            missed: count("missed")?,
            misses,
        })
    }
}

/// Refuses a skip that matches none of the family's items, by their
/// keys, naming the field; `palette` is the family's.
pub(crate) fn unmatched(checks: &Checks, palette: &[String], keys: &[&str]) -> Result<(), String> {
    for spec in &SPECS {
        let Some(settings) = checks.settings(spec.name, !palette.is_empty()) else {
            continue;
        };
        if let Some(pattern) = (skips(spec.name, &settings)?.iter())
            .find(|pattern| !keys.iter().any(|key| matches(pattern, key)))
        {
            return Err(format!(
                "checks.{}.skip: `{pattern}` matches no item",
                spec.name
            ));
        }
    }
    Ok(())
}

/// Runs the family's `checks` on its items, `subjects`; `palette` is the
/// family's. The error names a skip that matches no item.
pub(crate) fn run(
    checks: &Checks,
    palette: &[String],
    subjects: &[Subject],
) -> Result<Report, String> {
    let keys: Vec<&str> = subjects
        .iter()
        .map(|subject| subject.key.as_str())
        .collect();
    unmatched(checks, palette, &keys)?;
    let colours = colours(palette);
    let mut report = Report::default();
    for spec in &SPECS {
        let Some(settings) = checks.settings(spec.name, !palette.is_empty()) else {
            continue;
        };
        let skip = skips(spec.name, &settings)?;
        let loudness = match settings.get("loudness") {
            Some(value) => Some(bounds("loudness", value)?),
            None => None,
        };
        let (mut passed, mut missed) = (0, 0);
        for subject in subjects {
            if skip.iter().any(|pattern| matches(pattern, &subject.key)) {
                continue;
            }
            let found = match spec.name {
                "expect" => expect(subject, loudness),
                "palette" => in_palette(subject, &colours),
                _ => loops(subject),
            };
            match found {
                None => {}
                Some(misses) if misses.is_empty() => passed += 1,
                Some(misses) => {
                    missed += 1;
                    report.misses.push(format!(
                        "{} {}: {}",
                        spec.name,
                        subject.key,
                        misses.join("; ")
                    ));
                }
            }
        }
        report.counts.push((spec.name.to_owned(), passed, missed));
    }
    Ok(report)
}

/// `expect` on one item: its misses, `None` when it holds nothing the
/// review measures.
fn expect(subject: &Subject, loudness: Option<Loudness>) -> Option<Vec<String>> {
    let mut held = false;
    let mut misses = Vec::new();
    if let Some(expect) = &subject.expect {
        if let Some([width, height]) = expect.size
            && !subject.frames.is_empty()
        {
            held = true;
            let off: Vec<&(String, Rc<Rgba>)> = (subject.frames.iter())
                .filter(|(_, image)| image.size != [width, height])
                .collect();
            if let Some((sprite, image)) = off.first() {
                let [w, h] = image.size;
                misses.push(format!(
                    "{w} × {h}, not {width} × {height}, at {sprite}{}",
                    more(off.len())
                ));
            }
        }
        if let Some(count) = expect.count {
            held = true;
            let frames = subject.frames.len();
            if frames != count as usize {
                misses.push(format!("{frames} frames, not {count}"));
            }
        }
        if subject.key.starts_with("animations.")
            && let Some(clip) = subject.clips.first()
            && clip_held(&expect.clip)
        {
            held = true;
            clip_misses(clip, &expect.clip, &mut misses);
        }
        let id = subject.key.split_once('.').map_or("", |(_, id)| id);
        for (tag, wanted) in &expect.clips {
            held = true;
            let name = format!("{id}_{tag}");
            match subject.clips.iter().find(|clip| clip.id == name) {
                Some(clip) => clip_misses(clip, wanted, &mut misses),
                None => misses.push(format!("no clip `{name}`")),
            }
        }
        if let (Some([low, high]), Some(sound)) = (expect.length, &subject.sound) {
            held = true;
            if !(low..=high).contains(&sound.seconds) {
                misses.push(format!(
                    "{:.3} s long, not within [{low}, {high}] s",
                    sound.seconds
                ));
            }
        }
    }
    if let (Some(loudness), Some(sound)) = (loudness, &subject.sound) {
        held = true;
        for (what, level, bounds) in [
            ("peak", sound.peak, loudness.peak),
            ("RMS", sound.rms, loudness.rms),
        ] {
            if let Some([low, high]) = bounds
                && !(low..=high).contains(&level)
            {
                misses.push(format!(
                    "{what} {}, not within [{low}, {high}] dBFS",
                    decibels(level)
                ));
            }
        }
    }
    held.then_some(misses)
}

/// Whether a clip's block holds anything.
fn clip_held(expect: &ClipExpect) -> bool {
    expect.frames.is_some() || expect.durations.is_some() || expect.looping.is_some()
}

/// A clip against its block, each miss pushed.
fn clip_misses(clip: &ClipSubject, expect: &ClipExpect, misses: &mut Vec<String>) {
    let id = &clip.id;
    if let Some(frames) = expect.frames
        && clip.frames.len() != frames as usize
    {
        misses.push(format!("{id}: {} frames, not {frames}", clip.frames.len()));
    }
    let durations: Vec<u32> = clip.frames.iter().map(|(_, ms, _)| *ms).collect();
    match &expect.durations {
        Some(Durations::Each(each)) if durations != *each => {
            misses.push(format!("{id}: durations {durations:?} ms, not {each:?}"));
        }
        Some(Durations::Every(every)) => {
            if let Some((at, ms)) = (durations.iter().enumerate()).find(|(_, ms)| *ms != every) {
                misses.push(format!("{id}: frame {at} lasts {ms} ms, not {every}"));
            }
        }
        _ => {}
    }
    if let Some(looping) = expect.looping
        && clip.looping != looping
    {
        let says = |looping: bool| if looping { "loops" } else { "plays once" };
        misses.push(format!(
            "{id}: {}, not as expected: {}",
            says(clip.looping),
            says(looping)
        ));
    }
}

/// `, and N more` for `count` misses past the first.
fn more(count: usize) -> String {
    if count > 1 {
        format!(", and {} more", count - 1)
    } else {
        String::new()
    }
}

/// The palette's colours as RGBA: `#rrggbb` at alpha 255.
fn colours(palette: &[String]) -> BTreeSet<[u8; 4]> {
    palette
        .iter()
        .filter_map(|text| {
            let hex = text.strip_prefix('#')?;
            let channel = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
            let alpha = if hex.len() == 8 { channel(6)? } else { 255 };
            Some([channel(0)?, channel(2)?, channel(4)?, alpha])
        })
        .collect()
}

/// `palette` on one item: its misses, `None` for a placeholder or an item
/// with no image.
fn in_palette(subject: &Subject, colours: &BTreeSet<[u8; 4]>) -> Option<Vec<String>> {
    if subject.placeholder || subject.frames.is_empty() {
        return None;
    }
    let mut off = 0_usize;
    let mut first = None;
    for (sprite, image) in &subject.frames {
        let width = image.size[0].max(1) as usize;
        for (at, pixel) in image.pixels.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] > 0 && !colours.contains(pixel) {
                off += 1;
                first.get_or_insert((sprite, at % width, at / width, *pixel));
            }
        }
    }
    Some(match first {
        None => Vec::new(),
        Some((sprite, column, row, pixel)) => {
            let hex = u32::from_be_bytes(pixel);
            vec![format!(
                "{} off the palette, the first #{hex:08x} at ({column}, {row}) of {sprite}",
                pixels(off)
            )]
        }
    })
}

/// `loops` on one item: its misses, `None` when nothing in it loops.
fn loops(subject: &Subject) -> Option<Vec<String>> {
    let mut held = false;
    let mut misses = Vec::new();
    for clip in subject.clips.iter().filter(|clip| clip.looping) {
        let images: Option<Vec<&Rgba>> = (clip.frames.iter())
            .map(|(_, _, image)| image.as_deref())
            .collect();
        let Some(images) = images.filter(|images| images.len() > 2) else {
            continue;
        };
        held = true;
        let last = images.len() - 1;
        let inner = (images.windows(2))
            .map(|pair| changed(pair[0], pair[1]))
            .max()
            .unwrap_or(0);
        let wrap = changed(images[last], images[0]);
        if wrap as f64 > CLIP_WRAP * inner as f64 {
            misses.push(format!(
                "{}: frame {last} to frame 0 changes {}, past {CLIP_WRAP} times the largest change inside, {inner}",
                clip.id,
                pixels(wrap)
            ));
        }
    }
    if let Some(sound) = subject.sound.as_ref().filter(|sound| sound.looping) {
        let channels = sound.channels.max(1);
        for channel in 0..channels {
            let samples: Vec<f32> = (sound.samples.iter())
                .skip(channel)
                .step_by(channels)
                .copied()
                .collect();
            if samples.len() < 3 {
                continue;
            }
            held = true;
            let inner = (samples.windows(2))
                .map(|pair| (pair[1] - pair[0]).abs())
                .fold(0.0_f32, f32::max);
            let wrap = (samples[0] - samples[samples.len() - 1]).abs();
            if wrap > inner {
                misses.push(format!(
                    "channel {channel}: a step of {wrap:.4} from its last sample to its first, past the largest inside, {inner:.4}"
                ));
            }
        }
    }
    held.then_some(misses)
}

/// `1 pixel` or `<n> pixels`.
fn pixels(count: usize) -> String {
    if count == 1 {
        "1 pixel".to_owned()
    } else {
        format!("{count} pixels")
    }
}

/// The pixels that differ between `a` and `b`, a pixel one lacks counted.
pub(crate) fn changed(a: &Rgba, b: &Rgba) -> usize {
    fn pixel(image: &Rgba, x: u32, y: u32) -> Option<&[u8]> {
        if x >= image.size[0] || y >= image.size[1] {
            return None;
        }
        let at = (y as usize * image.size[0] as usize + x as usize) * 4;
        image.pixels.get(at..at + 4)
    }
    let (width, height) = (a.size[0].max(b.size[0]), a.size[1].max(b.size[1]));
    let mut count = 0;
    for y in 0..height {
        for x in 0..width {
            if pixel(a, x, y) != pixel(b, x, y) {
                count += 1;
            }
        }
    }
    count
}

/// The field's JSON Schema, for the family file's.
pub(crate) fn schema() -> Value {
    let skip = json!({
        "description": "The items the check leaves out, by <section>.<id>, a trailing * allowed; each must match an item.",
        "type": "array",
        "items": { "type": "string", "pattern": "^[^.*\\s]+\\.[^*\\s]*\\*?$" }
    });
    let range = json!({
        "type": "array",
        "prefixItems": [{ "type": "number" }, { "type": "number" }],
        "minItems": 2,
        "maxItems": 2
    });
    let mut properties = Map::new();
    for spec in &SPECS {
        let mut settings = Map::new();
        settings.insert("skip".to_owned(), skip.clone());
        for setting in spec.settings {
            let schema = match *setting {
                "loudness" => json!({
                    "description": "Each sound's peak and RMS in dBFS, each [lo, hi].",
                    "type": "object",
                    "additionalProperties": false,
                    "minProperties": 1,
                    "properties": { "peak": range, "rms": range }
                }),
                _ => json!({}),
            };
            settings.insert((*setting).to_owned(), schema);
        }
        properties.insert(
            spec.name.to_owned(),
            json!({
                "description": spec.about,
                "oneOf": [
                    { "type": "boolean" },
                    { "type": "object", "additionalProperties": false, "properties": settings }
                ]
            }),
        );
    }
    json!({
        "description": "What `tungsten asset review` holds the family's items to: each check false, true or its settings; one the field leaves out runs as its default. A miss is a line `<check> <section>.<id>: <what>`, and makes the review exit 1 once its page is written.",
        "type": "object",
        "additionalProperties": false,
        "properties": properties
    })
}

#[cfg(test)]
#[path = "tests/checks.rs"]
mod tests;
