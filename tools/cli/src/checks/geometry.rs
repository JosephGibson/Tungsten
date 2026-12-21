//! The review's geometry checks (redo 8.16): `tiles`, `stand`, `anchors`
//! and `hurtbox`. Each reads a frame's opaque pixels, alpha [`OPAQUE`] or
//! more as example 01's placement reads them, and its marks, in source
//! pixels from its top-left. `stand`'s and `anchors`' lengths are world px,
//! each the family's `texels` source pixels. An item of many frames misses
//! on one line: its first miss and how many more.

use std::collections::BTreeSet;
use std::rc::Rc;

use serde_json::{Map, Value};

use super::{ClipSubject, Frame, Subject, matches, more, patterns, pixels};
use crate::png::Rgba;

/// The alpha from which a pixel is opaque, as 01's placement reads it.
pub(super) const OPAQUE: u8 = 128;
/// A `tiles` set's seam band in pixels, when the set leaves it out.
pub(super) const SEAM: u32 = 2;
/// How far apart a wrapping frame's first and last columns' opaque counts
/// may be (01's `validate_backdrops`).
pub(super) const WRAP: usize = 3;
/// How far a foot may end from its anchor or its frame's bottom, or a top
/// start from its, in world px (01's `GAP`); its band is twice as tall.
pub(super) const GAP: f64 = 2.0;
/// How far a point may move between a clip's frames, in world px, when
/// `step` is left out: 03's walker's marks hold still and 01's fuse moves
/// at most 3.2 px a quarter, so a jump past 8 is a mark set on the wrong
/// frame, and a swing that needs more says so.
pub(super) const STEP: f64 = 8.0;
/// How near a point lies to an opaque pixel, and a twin's mark to its
/// mirror, in world px.
pub(super) const NEAR: f64 = 1.0;
/// `hurtbox`'s box and its least opaque share, when the settings leave
/// them out. Its least share of a frame's opaque pixels, `cover`, has no
/// default: 03's walker's hood, arms and shadow leave its `hurt` box 0.77
/// of them (frame 37), where a box over 0.8 of a body is short.
pub(super) const BOX: &str = "hurt";
pub(super) const FILL: f64 = 0.5;
/// The facings whose clips mirror with `facings`: the second is the
/// first's twin.
const FACINGS: [(&str, &str); 3] = [("e", "w"), ("ne", "nw"), ("se", "sw")];
/// Room for rounding in a distance or a share.
const EPSILON: f64 = 1e-6;

/// The edges a set's tiles meet on: their side columns, their top and
/// bottom rows, or both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Join {
    X,
    Y,
    Xy,
}

impl Join {
    fn name(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Xy => "xy",
        }
    }
}

/// A `tiles` set: its items, the edges its tiles meet on and the seam
/// band's width.
#[derive(Debug, Clone, PartialEq)]
struct Set {
    ids: Vec<String>,
    join: Join,
    seam: u32,
}

/// `tiles`' settings: its sets, and the items whose frames wrap sideways.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Tiles {
    sets: Vec<Set>,
    wrap: Vec<String>,
}

impl Tiles {
    /// The settings read; the error names the field.
    pub(super) fn read(settings: &Map<String, Value>) -> Result<Self, String> {
        if !settings.contains_key("sets") && !settings.contains_key("wrap") {
            return Err("checks.tiles: needs sets or wrap".to_owned());
        }
        let mut tiles = Self::default();
        if let Some(sets) = settings.get("sets") {
            let Value::Array(sets) = sets else {
                return Err("checks.tiles.sets: must be an array of { ids, join, seam }".to_owned());
            };
            for (n, set) in sets.iter().enumerate() {
                tiles
                    .sets
                    .push(read_set(&format!("checks.tiles.sets[{n}]"), set)?);
            }
        }
        if let Some(wrap) = settings.get("wrap") {
            tiles.wrap = drawn("checks.tiles.wrap", patterns("checks.tiles.wrap", wrap)?)?;
        }
        Ok(tiles)
    }

    /// Its lists of items, each with its field.
    pub(super) fn lists(&self) -> Vec<(String, &[String])> {
        let mut lists: Vec<(String, &[String])> = (self.sets.iter().enumerate())
            .map(|(n, set)| (format!("checks.tiles.sets[{n}].ids"), set.ids.as_slice()))
            .collect();
        lists.push(("checks.tiles.wrap".to_owned(), self.wrap.as_slice()));
        lists
    }
}

/// `patterns`, at field `path`, each naming items with images: the
/// sections whose items the review cuts frames from.
pub(super) fn drawn(path: &str, patterns: Vec<String>) -> Result<Vec<String>, String> {
    match (patterns.iter()).find(|pattern| {
        !["sprites.", "sheets.", "aseprite."]
            .iter()
            .any(|section| pattern.starts_with(section))
    }) {
        Some(pattern) => Err(format!(
            "{path}: `{pattern}` names no image; the checks read sprites, sheets and aseprite items"
        )),
        None => Ok(patterns),
    }
}

/// The set at field `at`.
fn read_set(at: &str, set: &Value) -> Result<Set, String> {
    let Value::Object(fields) = set else {
        return Err(format!("{at}: must be {{ ids, join, seam }}"));
    };
    if let Some(key) = (fields.keys()).find(|key| !["ids", "join", "seam"].contains(&key.as_str()))
    {
        return Err(format!(
            "{at}.{key}: no field of that name; a set takes ids, join, seam"
        ));
    }
    let ids = match fields.get("ids") {
        Some(ids) => drawn(&format!("{at}.ids"), patterns(&format!("{at}.ids"), ids)?)?,
        None => return Err(format!("{at}.ids: a set names its items")),
    };
    let join = match fields.get("join").and_then(Value::as_str) {
        Some("x") => Join::X,
        Some("y") => Join::Y,
        Some("xy") => Join::Xy,
        _ => return Err(format!("{at}.join: must be x, y or xy")),
    };
    let seam = match fields.get("seam") {
        None => SEAM,
        Some(seam) => (seam.as_f64())
            .filter(|seam| seam.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(seam))
            .map(|seam| seam as u32)
            .ok_or_else(|| format!("{at}.seam: must be a whole number of pixels, 1 or more"))?,
    };
    Ok(Set { ids, join, seam })
}

/// `tiles` on the family's items: each set's tiles, its items' frames in
/// the order its patterns name them, against the set's first, the first
/// frame of the first item `skip` leaves in; each wrapping frame's
/// columns.
pub(super) fn tiles(subjects: &[&Subject], tiles: &Tiles) -> Vec<Option<Vec<String>>> {
    let mut found: Vec<Option<Vec<String>>> = vec![None; subjects.len()];
    for set in &tiles.sets {
        let mut members: Vec<usize> = Vec::new();
        for pattern in &set.ids {
            for (at, subject) in subjects.iter().enumerate() {
                if matches(pattern, &subject.key)
                    && !subject.frames.is_empty()
                    && !members.contains(&at)
                {
                    members.push(at);
                }
            }
        }
        let Some(first) = (members.first()).map(|at| Rc::clone(&subjects[*at].frames[0])) else {
            continue;
        };
        for at in members {
            let misses = found[at].get_or_insert_with(Vec::new);
            for frame in &subjects[at].frames {
                if !Rc::ptr_eq(frame, &first) {
                    misses.extend(seam(frame, &first, set));
                }
            }
        }
    }
    for (at, subject) in subjects.iter().enumerate() {
        if subject.frames.is_empty()
            || !(tiles.wrap.iter()).any(|pattern| matches(pattern, &subject.key))
        {
            continue;
        }
        let misses = found[at].get_or_insert_with(Vec::new);
        misses.extend(subject.frames.iter().filter_map(|frame| wraps(frame)));
    }
    found
        .into_iter()
        .map(|misses| misses.map(condensed))
        .collect()
}

/// Where `frame` differs from the set's `first` on the set's seam band,
/// its normal map included.
fn seam(frame: &Frame, first: &Frame, set: &Set) -> Vec<String> {
    let (id, theirs) = (&frame.id, &first.id);
    if frame.image.size != first.image.size {
        let ([w, h], [their_w, their_h]) = (frame.image.size, first.image.size);
        return vec![format!(
            "{w} × {h}, not {their_w} × {their_h} as {theirs}, at {id}"
        )];
    }
    let band = format!("{} seam band", set.join.name());
    let mut misses = Vec::new();
    if let Some((count, [x, y])) = differs(&frame.image, &first.image, set) {
        misses.push(format!(
            "its {band} differs from {theirs}'s in {}, the first at ({x}, {y}) of {id}",
            pixels(count)
        ));
    }
    match (&frame.normal, &first.normal) {
        (Some(normal), Some(their_normal)) if normal.size != their_normal.size => {
            misses.push(format!(
                "its normal map's size differs from {theirs}'s, at {id}"
            ));
        }
        (Some(normal), Some(their_normal)) => {
            if let Some((count, [x, y])) = differs(normal, their_normal, set) {
                misses.push(format!(
                    "its normal map's {band} differs from {theirs}'s in {}, the first at ({x}, {y}) of {id}",
                    pixels(count)
                ));
            }
        }
        (None, Some(_)) => misses.push(format!("no normal map, where {theirs} has one, at {id}")),
        (Some(_), None) => misses.push(format!("a normal map, where {theirs} has none, at {id}")),
        (None, None) => {}
    }
    misses
}

/// The pixels on `set`'s seam band where `a` and `b`, of one size, differ,
/// two clear pixels alike: their count and the first's place.
fn differs(a: &Rgba, b: &Rgba, set: &Set) -> Option<(usize, [u32; 2])> {
    let [width, height] = a.size;
    let columns = matches!(set.join, Join::X | Join::Xy);
    let rows = matches!(set.join, Join::Y | Join::Xy);
    let mut count = 0;
    let mut place = None;
    for y in 0..height {
        for x in 0..width {
            let on = (columns && (x < set.seam || x >= width.saturating_sub(set.seam)))
                || (rows && (y < set.seam || y >= height.saturating_sub(set.seam)));
            let (p, q) = (a.get(x, y), b.get(x, y));
            if on && p != q && (p[3] > 0 || q[3] > 0) {
                count += 1;
                place.get_or_insert([x, y]);
            }
        }
    }
    place.map(|place| (count, place))
}

/// A wrapping frame whose first and last columns' opaque counts lie more
/// than [`WRAP`] apart.
fn wraps(frame: &Frame) -> Option<String> {
    let image = &frame.image;
    let [width, height] = image.size;
    if width == 0 {
        return None;
    }
    let count = |x: u32| {
        (0..height)
            .filter(|y| image.get(x, *y)[3] >= OPAQUE)
            .count()
    };
    let (left, right) = (count(0), count(width - 1));
    (left.abs_diff(right) > WRAP).then(|| {
        format!(
            "its first column holds {left} opaque pixels and its last {right}, more than {WRAP} apart, at {}",
            frame.id
        )
    })
}

/// `stand`'s settings: the items whose frames stand on their foot, and
/// those that hang from their top.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Stand {
    ids: Vec<String>,
    hang: Vec<String>,
}

impl Stand {
    /// The settings read; the error names the field.
    pub(super) fn read(settings: &Map<String, Value>) -> Result<Self, String> {
        if !settings.contains_key("ids") && !settings.contains_key("hang") {
            return Err("checks.stand: needs ids or hang".to_owned());
        }
        let list = |field: &str| {
            let path = format!("checks.stand.{field}");
            match settings.get(field) {
                Some(value) => drawn(&path, patterns(&path, value)?),
                None => Ok(Vec::new()),
            }
        };
        Ok(Self {
            ids: list("ids")?,
            hang: list("hang")?,
        })
    }

    /// Its lists of items, each with its field.
    pub(super) fn lists(&self) -> Vec<(String, &[String])> {
        vec![
            ("checks.stand.ids".to_owned(), self.ids.as_slice()),
            ("checks.stand.hang".to_owned(), self.hang.as_slice()),
        ]
    }
}

/// `stand` on the family's items: each frame of an item `ids` names on its
/// foot, of one `hang` names from its top, its art `texels` pixels a world
/// px.
pub(super) fn stand(subjects: &[&Subject], stand: &Stand, texels: u32) -> Vec<Option<Vec<String>>> {
    (subjects.iter())
        .map(|subject| {
            let named = |list: &[String]| list.iter().any(|pattern| matches(pattern, &subject.key));
            let (feet, tops) = (named(&stand.ids), named(&stand.hang));
            if subject.frames.is_empty() || !(feet || tops) {
                return None;
            }
            let mut misses = Vec::new();
            for frame in &subject.frames {
                if feet {
                    misses.extend(rests(frame, false, texels));
                }
                if tops {
                    misses.extend(rests(frame, true, texels));
                }
            }
            Some(condensed(misses))
        })
        .collect()
}

/// Where `frame`'s foot, its lowest opaque row and the row over it as 01's
/// `stands` reads them, or with `top` its highest and the row under it,
/// meets its anchor, else its frame's edge: a miss past [`GAP`] either way,
/// or for one that leaves its anchor's x. At `texels` pixels a world px the
/// gap is `texels` times [`GAP`] pixels and the foot's rows `texels` times
/// two.
fn rests(frame: &Frame, top: bool, texels: u32) -> Option<String> {
    let image = &frame.image;
    let [width, height] = image.size;
    let opaque = |x: u32, y: u32| image.get(x, y)[3] >= OPAQUE;
    let rows: Vec<u32> = (0..height)
        .filter(|y| (0..width).any(|x| opaque(x, *y)))
        .collect();
    let (Some(&high), Some(&low)) = (rows.first(), rows.last()) else {
        return Some(format!("no opaque pixel, at {}", frame.id));
    };
    let limit = GAP * f64::from(texels);
    // The band's rows past its edge row, inside the frame.
    let beyond = texels.max(1).saturating_mul(2) - 1;
    let (part, verb, edge, band) = if top {
        let under = high.saturating_add(beyond).min(height - 1);
        ("top", "starts", f64::from(high), [high, under])
    } else {
        (
            "foot",
            "ends",
            f64::from(low + 1),
            [low.saturating_sub(beyond), low],
        )
    };
    let line = match frame.anchor {
        Some([_, y]) => f64::from(y),
        None if top => 0.0,
        None => f64::from(height),
    };
    // Short of its line is positive: a foot over it, a top under it.
    let gap = if top { edge - line } else { line - edge };
    if gap.abs() > limit + EPSILON {
        let side = if (gap > 0.0) == top { "under" } else { "over" };
        let to = match (frame.anchor, top) {
            (Some(_), _) => "its anchor",
            (None, true) => "its frame's top",
            (None, false) => "its frame's bottom",
        };
        return Some(format!(
            "its {part} {verb} {} px {side} {to}, past {}, at {}",
            number(gap.abs()),
            number(limit),
            frame.id
        ));
    }
    let [x, _] = frame.anchor?;
    let columns: Vec<u32> = (0..width)
        .filter(|column| (band[0]..=band[1]).any(|row| row < height && opaque(*column, row)))
        .collect();
    let (left, right) = (columns.first()?, columns.last()?);
    let x = f64::from(x);
    (x < f64::from(*left) - EPSILON || x > f64::from(right + 1) + EPSILON).then(|| {
        format!(
            "its {part}, x {left} to {}, leaves its anchor's x, {}, at {}",
            right + 1,
            number(x),
            frame.id
        )
    })
}

/// `anchors`' settings.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Anchors {
    step: f64,
    facings: bool,
}

impl Anchors {
    /// The settings read; the error names the field.
    pub(super) fn read(settings: &Map<String, Value>) -> Result<Self, String> {
        let step = match settings.get("step") {
            None => STEP,
            Some(step) => (step.as_f64())
                .filter(|step| *step > 0.0 && step.is_finite())
                .ok_or_else(|| {
                    "checks.anchors.step: must be a number of pixels above 0".to_owned()
                })?,
        };
        let facings = match settings.get("facings") {
            None => false,
            Some(facings) => (facings.as_bool())
                .ok_or_else(|| "checks.anchors.facings: must be true or false".to_owned())?,
        };
        Ok(Self { step, facings })
    }
}

/// `anchors` on the family's items: those with points, a `<name>_left`
/// twin whose pair has marks, and with `facings` those with anchors.
/// `all` holds the items `skip` leaves out too, a twin's pair among them.
/// Its art is `texels` pixels a world px, its step and nearness world px.
pub(super) fn anchors(
    subjects: &[&Subject],
    all: &[Subject],
    anchors: &Anchors,
    texels: u32,
) -> Vec<Option<Vec<String>>> {
    let [step, within] = [anchors.step, NEAR].map(|px| px * f64::from(texels));
    (subjects.iter())
        .map(|subject| {
            let pair = (subject.key.strip_suffix("_left"))
                .and_then(|key| all.iter().find(|other| other.key == key));
            let clipped = (subject.clips.iter()).flat_map(|clip| {
                clip.frames
                    .iter()
                    .filter_map(|(_, _, frame)| frame.as_deref())
            });
            // Its frames and its clips', each once: an animation's points
            // are judged with its steps.
            let mut seen = BTreeSet::new();
            let frames: Vec<&Frame> = (subject.frames.iter())
                .map(|frame| &**frame)
                .chain(clipped)
                .filter(|frame| seen.insert(frame.id.as_str()))
                .collect();
            let marked = |frames: &[Rc<Frame>]| {
                (frames.iter()).any(|frame| frame.anchor.is_some() || !frame.points.is_empty())
            };
            let pointed = frames.iter().any(|frame| !frame.points.is_empty());
            let paired = pair.filter(|pair| marked(&pair.frames) || marked(&subject.frames));
            let faced = anchors.facings && frames.iter().any(|frame| frame.anchor.is_some());
            if !(pointed || paired.is_some() || faced) {
                return None;
            }
            let mut misses = Vec::new();
            for frame in &frames {
                for (name, at) in &frame.points {
                    misses.extend(near(frame, name, *at, within));
                }
            }
            for clip in &subject.clips {
                steps(clip, step, &mut misses);
            }
            if let Some(pair) = paired {
                let (mine, theirs) = (subject.frames.len(), pair.frames.len());
                if mine != theirs {
                    misses.push(format!("{mine} frames, where {} has {theirs}", pair.key));
                }
                for (frame, their_frame) in subject.frames.iter().zip(&pair.frames) {
                    mirror(frame, their_frame, within, &mut misses);
                }
            }
            if anchors.facings {
                facings(subject, within, &mut misses);
            }
            Some(condensed(misses))
        })
        .collect()
}

/// Point `name` at `at` with no opaque pixel of `frame` within `within`
/// pixels, [`NEAR`] world px.
fn near(frame: &Frame, name: &str, at: [f32; 2], within: f64) -> Option<String> {
    let image = &frame.image;
    let [x, y] = [f64::from(at[0]), f64::from(at[1])];
    let reach = within.ceil() + 1.0;
    let span = |centre: f64, size: u32| {
        let low = (centre - reach).floor().max(0.0) as u32;
        let high = ((centre + reach).ceil().max(0.0) as u32).min(size);
        low..high
    };
    let found = span(y, image.size[1]).any(|row| {
        span(x, image.size[0]).any(|column| {
            let dx = (f64::from(column) - x)
                .max(x - f64::from(column + 1))
                .max(0.0);
            let dy = (f64::from(row) - y).max(y - f64::from(row + 1)).max(0.0);
            image.get(column, row)[3] >= OPAQUE && dx.hypot(dy) <= within + EPSILON
        })
    });
    (!found).then(|| {
        format!(
            "point `{name}` at {} has no opaque pixel within {} px, at {}",
            spot([x, y]),
            number(within),
            frame.id
        )
    })
}

/// Each point's moves between `clip`'s frames, and over its wrap when it
/// loops, past `step` px, against each frame's anchor when both have one;
/// a clip with a frame the manifest lacks is not judged.
fn steps(clip: &ClipSubject, step: f64, misses: &mut Vec<String>) {
    let Some(frames) = (clip.frames.iter())
        .map(|(_, _, frame)| frame.as_deref())
        .collect::<Option<Vec<&Frame>>>()
    else {
        return;
    };
    let count = frames.len();
    let mut pairs: Vec<(usize, usize)> = (1..count).map(|at| (at - 1, at)).collect();
    if clip.looping && count > 2 {
        pairs.push((count - 1, 0));
    }
    for (from, to) in pairs {
        let (a, b) = (frames[from], frames[to]);
        let origin = |frame: &Frame| match (a.anchor, b.anchor, frame.anchor) {
            (Some(_), Some(_), Some(anchor)) => place(anchor),
            _ => [0.0, 0.0],
        };
        let (from_origin, to_origin) = (origin(a), origin(b));
        for (name, at) in &a.points {
            let Some(next) = b.points.get(name) else {
                continue;
            };
            let ([x, y], [next_x, next_y]) = (place(*at), place(*next));
            let moved = ((next_x - to_origin[0]) - (x - from_origin[0]))
                .hypot((next_y - to_origin[1]) - (y - from_origin[1]));
            if moved > step + EPSILON {
                misses.push(format!(
                    "point `{name}` moves {} px from frame {from} to frame {to}, past {}, in {}",
                    number(moved),
                    number(step),
                    clip.id
                ));
            }
        }
    }
}

/// With `facings`: each clip facing e, ne or se against its twin facing
/// w, nw or sw, frame by frame, each mark within `within` pixels.
fn facings(subject: &Subject, within: f64, misses: &mut Vec<String>) {
    for clip in &subject.clips {
        for (east, west) in FACINGS {
            let Some(stem) = clip.id.strip_suffix(&format!("_{east}")) else {
                continue;
            };
            let name = format!("{stem}_{west}");
            let Some(twin) = subject.clips.iter().find(|other| other.id == name) else {
                misses.push(format!("no clip `{name}` to mirror `{}`", clip.id));
                continue;
            };
            if twin.frames.len() != clip.frames.len() {
                misses.push(format!(
                    "{} frames, where {} has {}, in {name}",
                    twin.frames.len(),
                    clip.id,
                    clip.frames.len()
                ));
                continue;
            }
            for ((_, _, frame), (_, _, their_frame)) in twin.frames.iter().zip(&clip.frames) {
                if let (Some(frame), Some(their_frame)) = (frame, their_frame) {
                    mirror(frame, their_frame, within, misses);
                }
            }
        }
    }
}

/// `frame`'s marks against its twin's, `theirs`, mirrored: the anchor
/// about the frame's middle, the points about the anchor, else the
/// middle; each within `within` pixels, [`NEAR`] world px.
fn mirror(frame: &Frame, theirs: &Frame, within: f64, misses: &mut Vec<String>) {
    let middle = |of: &Frame| {
        [
            f64::from(of.image.size[0]) / 2.0,
            f64::from(of.image.size[1]) / 2.0,
        ]
    };
    // `at` about `from`'s x in their frame, mirrored about `to`'s in this.
    let mirrored = |at: [f64; 2], from: [f64; 2], to: [f64; 2]| {
        [to[0] - (at[0] - from[0]), to[1] + (at[1] - from[1])]
    };
    let (id, their_id) = (&frame.id, &theirs.id);
    match (frame.anchor, theirs.anchor) {
        (Some(anchor), Some(their_anchor)) => {
            let want = mirrored(place(their_anchor), middle(theirs), middle(frame));
            misses.extend(off(
                frame,
                "its anchor",
                place(anchor),
                want,
                their_id,
                within,
            ));
        }
        (None, Some(_)) => misses.push(format!("no anchor, where {their_id} has one, at {id}")),
        (Some(_), None) => misses.push(format!("an anchor, where {their_id} has none, at {id}")),
        (None, None) => {}
    }
    let axis = |of: &Frame| of.anchor.map_or_else(|| middle(of), place);
    for (name, at) in &theirs.points {
        match frame.points.get(name) {
            Some(mine) => {
                let want = mirrored(place(*at), axis(theirs), axis(frame));
                misses.extend(off(
                    frame,
                    &format!("point `{name}`"),
                    place(*mine),
                    want,
                    their_id,
                    within,
                ));
            }
            None => misses.push(format!(
                "no point `{name}`, where {their_id} has one, at {id}"
            )),
        }
    }
    for name in (frame.points.keys()).filter(|name| !theirs.points.contains_key(*name)) {
        misses.push(format!(
            "a point `{name}`, where {their_id} has none, at {id}"
        ));
    }
}

/// A mark of `frame` at `at` more than `within` pixels from `want`, where
/// its twin's mirrored lies.
fn off(
    frame: &Frame,
    what: &str,
    at: [f64; 2],
    want: [f64; 2],
    their_id: &str,
    within: f64,
) -> Option<String> {
    let distance = (at[0] - want[0]).hypot(at[1] - want[1]);
    (distance > within + EPSILON).then(|| {
        format!(
            "{what} at {} lies {} px from {their_id}'s mirrored, {}, at {}",
            spot(at),
            number(distance),
            spot(want),
            frame.id
        )
    })
}

/// `hurtbox`'s settings.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Hurtbox {
    name: String,
    cover: f64,
    fill: f64,
}

impl Hurtbox {
    /// The settings read; the error names the field.
    pub(super) fn read(settings: &Map<String, Value>) -> Result<Self, String> {
        let name = match settings.get("box") {
            None => BOX.to_owned(),
            Some(name) => (name.as_str())
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .ok_or_else(|| "checks.hurtbox.box: must be a box's name".to_owned())?,
        };
        let share = |field: &str, default: Option<f64>| match settings.get(field) {
            None => default.ok_or_else(|| format!("checks.hurtbox: needs {field}")),
            Some(value) => (value.as_f64())
                .filter(|share| (0.0..=1.0).contains(share))
                .ok_or_else(|| format!("checks.hurtbox.{field}: must be a share from 0 to 1")),
        };
        Ok(Self {
            name,
            cover: share("cover", None)?,
            fill: share("fill", Some(FILL))?,
        })
    }
}

/// `hurtbox` on the family's items: each frame with the box.
pub(super) fn hurtbox(subjects: &[&Subject], hurtbox: &Hurtbox) -> Vec<Option<Vec<String>>> {
    (subjects.iter())
        .map(|subject| {
            let boxed: Vec<(&Frame, [f32; 4])> = (subject.frames.iter())
                .filter_map(|frame| frame.boxes.get(&hurtbox.name).map(|at| (&**frame, *at)))
                .collect();
            if boxed.is_empty() {
                return None;
            }
            let mut misses = Vec::new();
            for (frame, at) in boxed {
                misses.extend(holds(frame, at, hurtbox));
            }
            Some(condensed(misses))
        })
        .collect()
}

/// Whether box `at` holds `cover` of `frame`'s opaque pixels, by their
/// centres, and is `fill` opaque within the frame.
fn holds(frame: &Frame, at: [f32; 4], hurtbox: &Hurtbox) -> Vec<String> {
    let image = &frame.image;
    let [x, y, width, height] = at.map(f64::from);
    let (mut opaque, mut inside) = (0_usize, 0_usize);
    for row in 0..image.size[1] {
        for column in 0..image.size[0] {
            if image.get(column, row)[3] < OPAQUE {
                continue;
            }
            opaque += 1;
            let (centre_x, centre_y) = (f64::from(column) + 0.5, f64::from(row) + 0.5);
            if (x..x + width).contains(&centre_x) && (y..y + height).contains(&centre_y) {
                inside += 1;
            }
        }
    }
    let (id, name) = (&frame.id, &hurtbox.name);
    if opaque == 0 {
        return vec![format!("no opaque pixel for box `{name}` to hold, at {id}")];
    }
    let cover = inside as f64 / opaque as f64;
    // The box's area within the frame, where its pixels lie.
    let [frame_width, frame_height] = image.size.map(f64::from);
    let area = ((x + width).min(frame_width) - x.max(0.0)).max(0.0)
        * ((y + height).min(frame_height) - y.max(0.0)).max(0.0);
    let fill = if area > 0.0 {
        inside as f64 / area
    } else {
        0.0
    };
    let mut misses = Vec::new();
    if cover + EPSILON < hurtbox.cover {
        misses.push(format!(
            "box `{name}` holds {cover:.2} of its opaque pixels, under {}, at {id}",
            hurtbox.cover
        ));
    }
    if fill + EPSILON < hurtbox.fill {
        misses.push(format!(
            "box `{name}` is {fill:.2} opaque, under {}, at {id}",
            hurtbox.fill
        ));
    }
    misses
}

/// One line for an item of many frames: its first miss and how many more.
pub(super) fn condensed(mut misses: Vec<String>) -> Vec<String> {
    let count = misses.len();
    misses.truncate(1);
    if let Some(first) = misses.first_mut() {
        first.push_str(&more(count));
    }
    misses
}

/// A mark's `[x, y]` as `f64`.
fn place([x, y]: [f32; 2]) -> [f64; 2] {
    [f64::from(x), f64::from(y)]
}

/// `(x, y)`, each to two places.
fn spot([x, y]: [f64; 2]) -> String {
    format!("({}, {})", number(x), number(y))
}

/// `value` to two places, without trailing zeros.
fn number(value: f64) -> String {
    format!("{}", (value * 100.0).round() / 100.0 + 0.0)
}
