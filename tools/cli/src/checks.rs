//! A family's checks (redo 8.16): its file's tenth field, `checks`, maps a
//! check's name to `false`, `true` or its settings, and `asset review` runs
//! each on the family's items as it reads them, each item passed or
//! missed. A check the field leaves out runs as its default: `expect`,
//! `loops` and `anchors` on, `palette` on when the family has a palette,
//! and `tiles`, `stand`, `hurtbox`, `lit`, `overlay` and `seams` off, since
//! they need their settings.
//!
//! ```json
//! "checks": { "expect": { "loudness": { "peak": [-6, -1] } }, "loops": { "skip": ["sounds.crate_*"] } }
//! ```
//!
//! Each check's settings may carry `skip`, the items it leaves out by
//! `<section>.<id>`, a trailing `*` allowed; `tiles`, `stand` and
//! `overlay` name their items the same way, and `seams` the family's
//! scenes by name, its `skip` naming one `scenes.<name>`. These are
//! refused, naming the field: an
//! unknown check or setting, a value that is not `false`, `true` or an
//! object, `true` for a check that needs its settings, a setting out of
//! shape, `palette` on with no palette, and (when the review runs) a
//! pattern that matches no item or a scene the family does not have.
//!
//! - `expect`: each item's `expect` block as the review measures it: a
//!   frame's `size` and `anchor`, `count`, a clip's frames, sprites,
//!   durations and looping, a sound's `length`; with `loudness`, each
//!   sound's peak and RMS in dBFS within their bounds. `feet`, `points`,
//!   `boxes` and `max_alive` stay `tungsten check`'s, which `asset build`
//!   runs.
//! - `palette`: each pixel with alpha above 0 in the items' images, their
//!   maps and placeholders aside, is a palette colour: `#rrggbbaa` by its
//!   four channels, `#rrggbb` by three at alpha 255.
//! - `loops`: a looping sound's step from its last sample to its first, in
//!   each channel, is no larger than its largest step inside; a looping
//!   clip's change from its last frame to its first, in pixels, is at most
//!   [`CLIP_WRAP`] times its largest change inside. A loop of fewer than
//!   three frames or samples, or a frame it cannot read, is not judged.
//! - `tiles`, `stand`, `anchors` and `hurtbox`: the frames' seams, feet,
//!   marks and boxes, in [`geometry`].
//! - `lit`, `overlay` and `seams`: the frames lit and laid over a colour,
//!   and the scenes' stills, in [`light`].

mod geometry;
mod light;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use serde_json::{Map, Value, json};
use tungsten_core::assets::{AnchorExpect, ClipExpect, Durations, Expect};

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
    /// The settings it runs only with, as its refusals name them: off
    /// when the field leaves it out, and `true` refused.
    needs: Option<&'static str>,
    /// What it does, for the schema.
    about: &'static str,
}

/// The checks, in the order they run and report.
const SPECS: [Spec; 10] = [
    Spec {
        name: "expect",
        settings: &["loudness"],
        needs: None,
        about: "On: each item's expect block as the review measures it (a frame's size and anchor, count, a clip's frames, sprites, durations and looping, a sound's length); with loudness, each sound's peak and RMS in dBFS within [lo, hi].",
    },
    Spec {
        name: "palette",
        settings: &[],
        needs: None,
        about: "On when palette is set: each pixel with alpha above 0 in the items' images, maps and placeholders aside, is a palette colour (#rrggbbaa by its four channels, #rrggbb by three at alpha 255).",
    },
    Spec {
        name: "loops",
        settings: &[],
        needs: None,
        about: "On: a looping sound's step from its last sample to its first, in each channel, no larger than its largest inside; a looping clip's change from its last frame to its first, in pixels, at most 1.5 times its largest inside.",
    },
    Spec {
        name: "tiles",
        settings: &["sets", "wrap"],
        needs: Some("sets or wrap"),
        about: "With its settings: each tile of a set (its items' frames, in the order its ids name them) equals the set's first on its seam band, seam px (2) at the edges join names (x, y or xy), its normal map included; each frame of the items wrap names holds as many opaque pixels in its first column as in its last, within 3.",
    },
    Spec {
        name: "stand",
        settings: &["ids", "hang"],
        needs: Some("ids or hang"),
        about: "With its settings: the foot (its lowest opaque row and the row over it) of each frame of the items ids names ends at its anchor within 2 px and spans the anchor's x, or, unanchored, within 2 px of the frame's bottom; hang's items likewise at their top.",
    },
    Spec {
        name: "anchors",
        settings: &["step", "facings"],
        needs: None,
        about: "On for items with points: each point within 1 px of an opaque pixel; between a clip's frames, and over its wrap when it loops, a point moves at most step px (8); an item <name>_left mirrors <name>'s anchor about the frame's middle and its points about its anchor, else the middle, within 1 px, and with facings so do a clip's e and w, ne and nw, se and sw frames.",
    },
    Spec {
        name: "hurtbox",
        settings: &["box", "cover", "fill"],
        needs: Some("cover"),
        about: "With cover: the box (box, hurt) of each frame that has it holds at least cover of the frame's opaque pixels and is at least fill (0.5) opaque. No cover fits every body: 03's walker's hood, arms and shadow leave its hurt box 0.77 of them.",
    },
    Spec {
        name: "lit",
        settings: &["ambient", "light", "orientation", "clip", "dark"],
        needs: Some("ambient and light"),
        about: "With ambient and light: each frame with a normal map lit on the CPU as the lit sprite shader lights it, under the ambient and one point light, on ground drawn as orientation says, orthogonal unless it is isometric; with clip, at most that share of its opaque pixels reach 255 in a channel on the lit surface, its glow aside, and with dark, at most that share stay under 0.02 linear luminance, glow and all. Neither has a default: a flame is meant to clip and a cave's back to stay dark. The page shows each item's lit frame, its first that misses, else its first.",
    },
    Spec {
        name: "overlay",
        settings: &["ids", "over", "most"],
        needs: Some("ids, over and most"),
        about: "With ids, over and most: each frame of the items ids names, laid over the colour over in linear light as the game's sRGB target blends, lifts it at most most sRGB levels. No most fits every veil: what reads heavy depends on the colour under it. The page shows the frame that lifts it most in linear light and in sRGB, as a sheet blends it, side by side.",
    },
    Spec {
        name: "seams",
        settings: &["scenes", "least"],
        needs: Some("scenes"),
        about: "With scenes: no still of the scenes it names holds a run of least px (16) or more, down a column or along a row, at 60 to 92 % of the luma of both its sides where they agree within 3 %, the seam a tile on a half pixel draws. A scene not shot, or reviewed with --no-scenes, is not judged.",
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
    /// The settings `spec` runs with for a family with or without a
    /// palette, `None` when it does not run.
    fn settings(&self, spec: &Spec, palette: bool) -> Option<Map<String, Value>> {
        match self.0.iter().find(|(name, _)| name == spec.name) {
            Some((_, settings)) => settings.clone(),
            None if spec.needs.is_some() || (spec.name == "palette" && !palette) => None,
            None => Some(Map::new()),
        }
    }
}

/// A check's settings as it runs with them.
enum Settings {
    Expect(Option<Loudness>),
    Palette,
    Loops,
    Tiles(geometry::Tiles),
    Stand(geometry::Stand),
    Anchors(geometry::Anchors),
    Hurtbox(geometry::Hurtbox),
    Lit(light::Lit),
    Overlay(light::Overlay),
    Seams(light::Seams),
}

impl Settings {
    /// `spec`'s settings read, each checked; the error names the field.
    fn read(spec: &Spec, settings: &Map<String, Value>) -> Result<Self, String> {
        let name = spec.name;
        Ok(match name {
            "expect" => Self::Expect(match settings.get("loudness") {
                Some(value) => Some(bounds(&format!("checks.{name}.loudness"), value)?),
                None => None,
            }),
            "palette" => Self::Palette,
            "loops" => Self::Loops,
            "tiles" => Self::Tiles(geometry::Tiles::read(settings)?),
            "stand" => Self::Stand(geometry::Stand::read(settings)?),
            "anchors" => Self::Anchors(geometry::Anchors::read(settings)?),
            "hurtbox" => Self::Hurtbox(geometry::Hurtbox::read(settings)?),
            "lit" => Self::Lit(light::Lit::read(settings)?),
            "overlay" => Self::Overlay(light::Overlay::read(settings)?),
            "seams" => Self::Seams(light::Seams::read(settings)?),
            _ => return Err(format!("checks.{name}: no check of that name")),
        })
    }

    /// The lists of items these settings name, each with its field, which
    /// must each match an item.
    fn lists(&self) -> Vec<(String, &[String])> {
        match self {
            Self::Tiles(tiles) => tiles.lists(),
            Self::Stand(stand) => stand.lists(),
            Self::Overlay(overlay) => overlay.lists(),
            _ => Vec::new(),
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
            Value::Bool(true) if spec.needs.is_some() => {
                return Err(format!(
                    "checks.{name}: needs its settings, an object with {}",
                    spec.needs.unwrap_or_default()
                ));
            }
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
                Settings::read(spec, settings)?;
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
    match settings.get("skip") {
        Some(skip) => patterns(&format!("checks.{check}.skip"), skip),
        None => Ok(Vec::new()),
    }
}

/// The items `value`, at field `path`, names: an array of `<section>.<id>`,
/// a trailing `*` allowed.
fn patterns(path: &str, value: &Value) -> Result<Vec<String>, String> {
    let refused = || format!("{path}: must be an array of <section>.<id>, a trailing * allowed");
    let Value::Array(patterns) = value else {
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
                    "{path}: `{text}` is no <section>.<id>, a trailing * allowed"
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
    /// Each sprite it registers.
    pub(crate) frames: Vec<Rc<Frame>>,
    pub(crate) clips: Vec<ClipSubject>,
    pub(crate) sound: Option<SoundSubject>,
}

/// A sprite as the checks read it: its image cut from its file, its
/// normal map, and its marks in source pixels from its top-left.
#[derive(Debug, Clone)]
pub(crate) struct Frame {
    pub(crate) id: String,
    pub(crate) image: Rc<Rgba>,
    /// Its normal map, its file's or derived, cut as its image is.
    pub(crate) normal: Option<Rc<Rgba>>,
    /// Its emissive mask, its file's or derived, cut likewise.
    pub(crate) emissive: Option<Rc<Rgba>>,
    pub(crate) anchor: Option<[f32; 2]>,
    pub(crate) points: BTreeMap<String, [f32; 2]>,
    /// `[x, y, width, height]`.
    pub(crate) boxes: BTreeMap<String, [f32; 4]>,
}

/// A clip as the checks read it.
#[derive(Debug, Clone, Default)]
pub(crate) struct ClipSubject {
    pub(crate) id: String,
    pub(crate) looping: bool,
    /// Each frame's sprite, its duration in milliseconds and the sprite,
    /// `None` for one the manifest does not hold.
    pub(crate) frames: Vec<(String, u32, Option<Rc<Frame>>)>,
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

/// A scene's stills as `seams` reads them: the scene's name and each still,
/// by the file it was read from; none for a scene not shot or not read.
#[derive(Debug, Clone, Default)]
pub(crate) struct Stills {
    pub(crate) scene: String,
    pub(crate) frames: Vec<(String, Rgba)>,
}

/// An image a check shows on the page: its caption, a name for its file
/// and the image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckImage {
    pub(crate) caption: String,
    pub(crate) file: String,
    pub(crate) image: Rgba,
}

/// What a family's checks found: each check that ran with its items passed
/// and missed, each miss's line, `<check> <key>: <what>`, and the images
/// they show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) counts: Vec<(String, usize, usize)>,
    pub(crate) misses: Vec<String>,
    pub(crate) images: Vec<CheckImage>,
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

/// Refuses a pattern that matches none of the family's items, by their
/// keys, naming the field: a skip, or an item list of `tiles`, `stand` or
/// `overlay`; and a scene `seams` names that is none of the family's,
/// `scenes`, against whose keys, `scenes.<name>`, its skip is matched.
/// `palette` is the family's.
pub(crate) fn unmatched(
    checks: &Checks,
    palette: &[String],
    keys: &[&str],
    scenes: &[&str],
) -> Result<(), String> {
    let scene_keys: Vec<String> = (scenes.iter())
        .map(|scene| format!("scenes.{scene}"))
        .collect();
    for spec in &SPECS {
        let Some(settings) = checks.settings(spec, !palette.is_empty()) else {
            continue;
        };
        let skip = skips(spec.name, &settings)?;
        let read = Settings::read(spec, &settings)?;
        let (keys, what): (Vec<&str>, &str) = match &read {
            Settings::Seams(seams) => {
                if let Some(scene) =
                    (seams.scenes.iter()).find(|scene| !scenes.contains(&scene.as_str()))
                {
                    return Err(format!(
                        "checks.seams.scenes: `{scene}` is no scene of the family's"
                    ));
                }
                (scene_keys.iter().map(String::as_str).collect(), "scene")
            }
            _ => (keys.to_vec(), "item"),
        };
        let mut lists = vec![(format!("checks.{}.skip", spec.name), skip.as_slice())];
        lists.extend(read.lists());
        for (field, patterns) in lists {
            if let Some(pattern) =
                (patterns.iter()).find(|pattern| !keys.iter().any(|key| matches(pattern, key)))
            {
                return Err(format!("{field}: `{pattern}` matches no {what}"));
            }
        }
    }
    Ok(())
}

/// The scenes whose stills the family's checks read: those `seams` names.
pub(crate) fn scenes_read(checks: &Checks) -> Vec<String> {
    let Some(spec) = SPECS.iter().find(|spec| spec.name == "seams") else {
        return Vec::new();
    };
    match (checks.settings(spec, false)).map(|settings| Settings::read(spec, &settings)) {
        Some(Ok(Settings::Seams(seams))) => seams.scenes,
        _ => Vec::new(),
    }
}

/// Runs the family's `checks` on its items, `subjects`, and its scenes'
/// stills, `stills`, one for each scene it has; `palette` is the family's,
/// and its art holds `texels` pixels a world px, which `stand`, `anchors`
/// and `lit` read their lengths in. The error names a pattern that matches
/// no item, or a scene it lacks.
pub(crate) fn run(
    checks: &Checks,
    palette: &[String],
    texels: u32,
    subjects: &[Subject],
    stills: &[Stills],
) -> Result<Report, String> {
    let keys: Vec<&str> = subjects
        .iter()
        .map(|subject| subject.key.as_str())
        .collect();
    let scenes: Vec<&str> = stills.iter().map(|still| still.scene.as_str()).collect();
    unmatched(checks, palette, &keys, &scenes)?;
    let colours = colours(palette);
    let mut report = Report::default();
    for spec in &SPECS {
        let Some(settings) = checks.settings(spec, !palette.is_empty()) else {
            continue;
        };
        let skip = skips(spec.name, &settings)?;
        let skipped = |key: &str| skip.iter().any(|pattern| matches(pattern, key));
        let judged: Vec<&Subject> = (subjects.iter())
            .filter(|subject| !skipped(&subject.key))
            .collect();
        let keyed = |found: Vec<Option<Vec<String>>>| -> Vec<(String, Option<Vec<String>>)> {
            (judged.iter().map(|subject| subject.key.clone()))
                .zip(found)
                .collect()
        };
        let found = match Settings::read(spec, &settings)? {
            Settings::Expect(loudness) => keyed(
                (judged.iter())
                    .map(|subject| expect(subject, loudness))
                    .collect(),
            ),
            Settings::Palette => keyed(
                (judged.iter())
                    .map(|subject| in_palette(subject, &colours))
                    .collect(),
            ),
            Settings::Loops => keyed(judged.iter().map(|subject| loops(subject)).collect()),
            Settings::Tiles(tiles) => keyed(geometry::tiles(&judged, &tiles)),
            Settings::Stand(stand) => keyed(geometry::stand(&judged, &stand, texels)),
            Settings::Anchors(anchors) => {
                keyed(geometry::anchors(&judged, subjects, &anchors, texels))
            }
            Settings::Hurtbox(hurtbox) => keyed(geometry::hurtbox(&judged, &hurtbox)),
            Settings::Lit(lit) => keyed(light::lit(&judged, &lit.at(texels), &mut report.images)),
            Settings::Overlay(overlay) => {
                keyed(light::overlay(&judged, &overlay, &mut report.images))
            }
            Settings::Seams(seams) => (stills.iter())
                .map(|still| (format!("scenes.{}", still.scene), still))
                .filter(|(key, still)| seams.scenes.contains(&still.scene) && !skipped(key))
                .map(|(key, still)| (key, light::seams(still, &seams)))
                .collect(),
        };
        let (mut passed, mut missed) = (0, 0);
        for (key, found) in found {
            match found {
                None => {}
                Some(misses) if misses.is_empty() => passed += 1,
                Some(misses) => {
                    missed += 1;
                    report
                        .misses
                        .push(format!("{} {key}: {}", spec.name, misses.join("; ")));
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
            let off: Vec<&Rc<Frame>> = (subject.frames.iter())
                .filter(|frame| frame.image.size != [width, height])
                .collect();
            if let Some(frame) = off.first() {
                let [w, h] = frame.image.size;
                misses.push(format!(
                    "{w} × {h}, not {width} × {height}, at {}{}",
                    frame.id,
                    more(off.len())
                ));
            }
        }
        if let Some(anchor) = expect.anchor
            && !subject.frames.is_empty()
        {
            held = true;
            misses.extend(anchor_miss(&subject.frames, anchor));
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

/// The frames whose anchor is not as `expect` states it: the first one's
/// and how many more.
fn anchor_miss(frames: &[Rc<Frame>], expect: AnchorExpect) -> Option<String> {
    let off: Vec<&Rc<Frame>> = (frames.iter())
        .filter(|frame| match expect {
            AnchorExpect::Held(held) => frame.anchor.is_some() != held,
            AnchorExpect::At(at) => frame.anchor != Some(at),
            _ => false,
        })
        .collect();
    let first = off.first()?;
    let point = |[x, y]: [f32; 2]| format!("[{x}, {y}]");
    let found = (first.anchor).map_or_else(
        || "no anchor".to_owned(),
        |at| format!("anchor {}", point(at)),
    );
    let wanted = match expect {
        AnchorExpect::At(at) => format!(", not {},", point(at)),
        AnchorExpect::Held(false) => ", not none,".to_owned(),
        _ => String::new(),
    };
    Some(format!(
        "{found}{wanted} at {}{}",
        first.id,
        more(off.len())
    ))
}

/// Whether a clip's block holds anything.
fn clip_held(expect: &ClipExpect) -> bool {
    expect.frames.is_some()
        || !expect.sprites.is_empty()
        || expect.durations.is_some()
        || expect.looping.is_some()
}

/// A clip against its block, each miss pushed.
fn clip_misses(clip: &ClipSubject, expect: &ClipExpect, misses: &mut Vec<String>) {
    let id = &clip.id;
    if let Some(frames) = expect.frames
        && clip.frames.len() != frames as usize
    {
        misses.push(format!("{id}: {} frames, not {frames}", clip.frames.len()));
    }
    if !expect.sprites.is_empty() {
        // The first place the two part, one past the end of either too.
        let played = |at: usize| clip.frames.get(at).map(|(sprite, ..)| sprite);
        let places = clip.frames.len().max(expect.sprites.len());
        if let Some(at) = (0..places).find(|at| played(*at) != expect.sprites.get(*at)) {
            let says =
                |sprite: Option<&String>| sprite.map_or("nothing", String::as_str).to_owned();
            misses.push(format!(
                "{id}: frame {at} plays {}, not {}",
                says(played(at)),
                says(expect.sprites.get(at))
            ));
        }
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
    for frame in &subject.frames {
        let width = frame.image.size[0].max(1) as usize;
        for (at, pixel) in frame.image.pixels.as_chunks::<4>().0.iter().enumerate() {
            if pixel[3] > 0 && !colours.contains(pixel) {
                off += 1;
                first.get_or_insert((&frame.id, at % width, at / width, *pixel));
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
            .map(|(_, _, frame)| frame.as_deref().map(|frame| &*frame.image))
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
    let items = |description: &str| {
        let mut items = skip.clone();
        items["description"] = json!(description);
        items
    };
    let share = |description: &str| json!({ "description": description, "type": "number", "minimum": 0, "maximum": 1 });
    let rgb = json!({
        "type": "array",
        "items": { "type": "number", "minimum": 0 },
        "minItems": 3,
        "maxItems": 3
    });
    let mut properties = Map::new();
    for spec in &SPECS {
        let mut settings = Map::new();
        settings.insert("skip".to_owned(), skip.clone());
        for setting in spec.settings {
            let schema = match (spec.name, *setting) {
                (_, "loudness") => json!({
                    "description": "Each sound's peak and RMS in dBFS, each [lo, hi].",
                    "type": "object",
                    "additionalProperties": false,
                    "minProperties": 1,
                    "properties": { "peak": range, "rms": range }
                }),
                (_, "sets") => json!({
                    "description": "Sets of tiles that must meet: each tile equals the set's first on its seam band.",
                    "type": "array",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": ["ids", "join"],
                        "properties": {
                            "ids": items("The set's items, by <section>.<id>, a trailing * allowed; its tiles are their frames, in this order."),
                            "join": { "description": "The edges the tiles meet on: x (the side columns), y (the top and bottom rows) or xy.", "enum": ["x", "y", "xy"] },
                            "seam": { "description": "The seam band's width in pixels (2).", "type": "integer", "minimum": 1 }
                        }
                    }
                }),
                (_, "wrap") => items(
                    "Items whose frames wrap sideways: each frame's first and last columns hold as many opaque pixels, within 3.",
                ),
                ("stand", "ids") => items("Items whose frames stand on their foot."),
                (_, "hang") => items("Items whose frames hang from their top."),
                (_, "step") => json!({
                    "description": "How far a point may move between a clip's frames, in pixels (8).",
                    "type": "number",
                    "exclusiveMinimum": 0
                }),
                (_, "facings") => json!({
                    "description": "Whether a clip's e and w, ne and nw, se and sw frames mirror each other's marks.",
                    "type": "boolean"
                }),
                (_, "box") => {
                    json!({ "description": "The box's name (hurt).", "type": "string", "minLength": 1 })
                }
                (_, "cover") => {
                    share("The least share of the frame's opaque pixels the box holds.")
                }
                (_, "fill") => share("The least share of the box that is opaque (0.5)."),
                (_, "ambient") => {
                    let mut ambient = rgb.clone();
                    ambient["description"] = json!("The ambient light, linear [r, g, b].");
                    ambient
                }
                (_, "light") => json!({
                    "description": "One point light: its colour, linear [r, g, b] (white), its intensity, its radius in pixels and where it is, [x, y] in pixels from the frame's middle, y down.",
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["intensity", "radius", "at"],
                    "properties": {
                        "color": rgb,
                        "intensity": { "type": "number", "minimum": 0 },
                        "radius": { "type": "number", "exclusiveMinimum": 0 },
                        "at": range
                    }
                }),
                (_, "orientation") => json!({
                    "description": "How the game's rooms draw the ground the light falls on, as a room's orientation says it: orthogonal, the default, or isometric, where the light reaches the square root of two times its radius to the sides and half that up and down.",
                    "enum": ["orthogonal", "isometric"]
                }),
                (_, "clip") => share(
                    "The most share of a frame's opaque pixels whose lit surface reaches 255 in a channel, its glow aside; judged only when set.",
                ),
                (_, "dark") => share(
                    "The most share of them that stay under 0.02 linear luminance; judged only when set.",
                ),
                ("overlay", "ids") => items("Items laid over the colour."),
                (_, "over") => {
                    json!({ "description": "The colour they lie over, #rrggbb.", "type": "string", "pattern": "^#[0-9a-fA-F]{6}$" })
                }
                (_, "most") => {
                    json!({ "description": "The most sRGB levels they may lift it.", "type": "integer", "minimum": 0, "maximum": 255 })
                }
                (_, "scenes") => json!({
                    "description": "The family's scenes whose stills it reads, by name.",
                    "type": "array",
                    "items": { "type": "string", "minLength": 1 }
                }),
                (_, "least") => {
                    json!({ "description": "The shortest run that misses, in pixels (16).", "type": "integer", "minimum": 2 })
                }
                _ => json!({}),
            };
            settings.insert((*setting).to_owned(), schema);
        }
        let mut object =
            json!({ "type": "object", "additionalProperties": false, "properties": settings });
        let flag = match spec.needs {
            // It runs only with one of the settings it needs.
            Some(needs) => {
                object["anyOf"] = (needs.split(" or "))
                    .map(|settings| {
                        let required: Vec<&str> = (settings.split(" and "))
                            .flat_map(|part| part.split(", "))
                            .collect();
                        json!({ "required": required })
                    })
                    .collect();
                json!({ "const": false })
            }
            None => json!({ "type": "boolean" }),
        };
        properties.insert(
            spec.name.to_owned(),
            json!({ "description": spec.about, "oneOf": [flag, object] }),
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
