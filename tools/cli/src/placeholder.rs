//! Placeholders (redo 8.16): the file `tungsten asset build` writes for an
//! entry of a family's `assets` whose file no builder made, so a game runs
//! and `tungsten check` passes before its art exists. Each honours the
//! entry's `expect`, and the same entry gives the same bytes run to run:
//!
//! - a sprite, `expect.size` (else 32×32), is one flat colour, a tint of
//!   its own from its key, `<section>.<id>`, in a 1-pixel frame a third of
//!   the way to white, so two side by side tell apart and a camera's move
//!   changes edges, not surfaces; its lowest opaque row is `expect.feet`
//!   (else the last), the entry's anchor a cross, its points single pixels
//!   and its boxes outlines, each kind its own colour, drawn on the body's
//!   pixels only so the lowest opaque row stays `feet`;
//! - a sheet is the entry's `count` frames, as core registers them (else
//!   `expect.count`, else 4), of its `frame` in one row, each a sprite's
//!   body numbered from 0 in a 3×5 digit font, with its frame's marks;
//! - an animation's clip file plays its `expect.sprites`, else the sprites
//!   it is given (its family's first sheet's frames, else its first
//!   sprite), for `expect`'s frames (else one an expected sprite, else one
//!   a duration, else 4), durations or duration and looping (else 100 ms
//!   each, looping);
//! - a sound is a 22,050 Hz mono 16-bit WAV of a 440 Hz sine at −18 dBFS,
//!   the lower bound of `expect.length` long (else 0.25 s).
//!
//! Other sections take none: an entry there whose file is missing is
//! refused by the build.

use std::f64::consts::TAU;

use serde_json::{Value, json};
use tungsten_core::assets::manifest::{
    AnimationEntry, SheetBox, SheetEntry, SheetPoint, SoundEntry, SpriteEntry,
};
use tungsten_core::assets::{ClipExpect, Durations};

use crate::generate::pretty;
use crate::png::{self, Rgba};
use crate::sha256::Sha256;

/// The sections whose entries take a placeholder, in the order a family's
/// are made: a clip may play its family's sheet frames or sprite.
pub(crate) const SECTIONS: [&str; 4] = ["sprites", "sheets", "sounds", "animations"];

/// A sprite's size when its `expect` gives none.
pub(crate) const SPRITE_SIZE: [u32; 2] = [32, 32];
/// A sheet's or a clip's frames when nothing gives them.
pub(crate) const FRAMES: u32 = 4;
/// A clip frame's milliseconds when its `expect` gives none.
pub(crate) const FRAME_MS: u32 = 100;
/// A sound's samples a second.
pub(crate) const RATE: u32 = 22_050;
/// A sound's length when its `expect` gives none.
pub(crate) const SECONDS: f64 = 0.25;
/// The longest sound a placeholder makes, and its images' longest side, a
/// sheet's row included.
const MOST_SECONDS: f64 = 600.0;
const MOST_SIDE: u32 = 16_384;
/// The tone and its level.
const TONE_HZ: f64 = 440.0;
const LEVEL_DBFS: f64 = -18.0;

/// The drawing's version, which the stamp of a family with placeholders holds:
/// one more whenever an entry's placeholder changes, so a family whose
/// placeholders an earlier CLI drew is built again.
pub(crate) const DRAWING: &[u8] = b"2";

const CLEAR: [u8; 4] = [0, 0, 0, 0];
/// A body's brightest channel, one of these by its key: middle values, on
/// which its number and its marks read.
const VALUES: [u32; 4] = [112, 136, 160, 184];
/// A sheet frame's number.
pub(crate) const NUMBER: [u8; 4] = [255, 255, 255, 255];
/// The anchor's cross, the points and the boxes' outlines.
pub(crate) const ANCHOR: [u8; 4] = [0, 255, 255, 255];
pub(crate) const POINT: [u8; 4] = [255, 255, 0, 255];
pub(crate) const BOX: [u8; 4] = [0, 255, 0, 255];

/// The digits 0 to 9, 3 pixels wide and 5 tall, a row's 3 bits from the
/// left and the top row first.
const DIGITS: [u16; 10] = [
    0b111_101_101_101_111,
    0b010_110_010_010_111,
    0b111_001_111_100_111,
    0b111_001_111_001_111,
    0b101_101_111_001_001,
    0b111_100_111_001_111,
    0b111_100_111_101_111,
    0b111_001_001_001_001,
    0b111_101_111_101_111,
    0b111_101_111_001_111,
];

/// One frame's marks, in its pixels.
#[derive(Default)]
struct Marks {
    anchor: Option<[f32; 2]>,
    points: Vec<[f32; 2]>,
    boxes: Vec<[f32; 4]>,
}

/// `entry` as core's parse reads it, as `$kind`, its error as text.
macro_rules! parse {
    ($entry:expr, $kind:ty) => {
        serde_json::from_value::<$kind>($entry.clone()).map_err(|e| e.to_string())
    };
}

/// The colour of `key`'s body, from the SHA-256 of `<section>.<id>`: a hue
/// from its first two bytes, its brightest channel one of [`VALUES`] by the
/// third and its darkest two fifths of that.
fn tint(key: &str) -> [u8; 4] {
    let mut hash = Sha256::new();
    hash.update(key.as_bytes());
    let digest = hash.finish();
    let high = VALUES[usize::from(digest[2]) % VALUES.len()];
    let low = high * 2 / 5;
    // The hue as a sixth of the wheel and how far along it.
    let turn = u32::from(u16::from_be_bytes([digest[0], digest[1]])) * 6;
    let (sixth, along) = (turn >> 16, turn & 0xffff);
    let rising = low + (((high - low) * along) >> 16);
    let falling = high - (((high - low) * along) >> 16);
    let [r, g, b] = match sixth {
        0 => [high, rising, low],
        1 => [falling, high, low],
        2 => [low, high, rising],
        3 => [low, falling, high],
        4 => [rising, low, high],
        _ => [high, low, falling],
    };
    [r as u8, g as u8, b as u8, 255]
}

/// The frame round a body of `tint`: that colour a third of the way to
/// white.
fn frame_of(tint: [u8; 4]) -> [u8; 4] {
    tint.map(|channel| channel + (255 - channel) / 3)
}

/// The placeholder PNG of the sprite entry `key`, `<section>.<id>`.
///
/// # Errors
///
/// An entry core's parse refuses, or a side past 16,384 pixels.
pub(crate) fn sprite(key: &str, entry: &Value) -> Result<Vec<u8>, String> {
    let entry = parse!(entry, SpriteEntry)?;
    let expect = entry.expect.unwrap_or_default();
    let size = expect.size.unwrap_or(SPRITE_SIZE);
    if size.iter().any(|side| *side > MOST_SIDE) {
        return Err(format!(
            "`expect.size` [{}, {}] passes a placeholder's {MOST_SIDE} pixels a side",
            size[0], size[1]
        ));
    }
    let mut image = Rgba::filled(size, CLEAR);
    let marks = Marks {
        anchor: entry.anchor,
        points: entry.points.into_values().collect(),
        boxes: entry.boxes.into_values().collect(),
    };
    body(
        &mut image,
        [0, 0],
        size,
        tint(key),
        expect.feet,
        &marks,
        None,
    );
    encode(&image)
}

/// How many frames a sheet entry's placeholder draws: its `count` or one a
/// name, which core registers, else `expect.count`, else [`FRAMES`].
///
/// # Errors
///
/// An entry core's parse refuses.
pub(crate) fn sheet_count(entry: &Value) -> Result<u32, String> {
    let entry = parse!(entry, SheetEntry)?;
    Ok(entry
        .frame_count()
        .or_else(|| entry.expect.and_then(|expect| expect.count))
        .unwrap_or(FRAMES))
}

/// The placeholder PNG of the sheet entry `key`, `<section>.<id>`: its
/// frames in one row, each numbered.
///
/// # Errors
///
/// An entry core's parse refuses, or a row or a frame past 16,384 pixels.
pub(crate) fn sheet(key: &str, entry: &Value) -> Result<Vec<u8>, String> {
    let count = sheet_count(entry)?;
    let entry = parse!(entry, SheetEntry)?;
    let expect = entry.expect.clone().unwrap_or_default();
    let [width, height] = entry.frame;
    if width == 0 || height == 0 {
        return Err(format!("`frame` [{width}, {height}] has no pixels"));
    }
    if height > MOST_SIDE {
        return Err(format!(
            "`frame` [{width}, {height}] passes a placeholder's {MOST_SIDE} pixels a side"
        ));
    }
    let row = width
        .checked_mul(count)
        .filter(|row| *row <= MOST_SIDE)
        .ok_or_else(|| {
            format!("{count} frames {width} pixels wide pass a placeholder's {MOST_SIDE}")
        })?;
    let mut image = Rgba::filled([row, height], CLEAR);
    for n in 0..count {
        let at = n as usize;
        let on_frame = |point: &SheetPoint| match point {
            SheetPoint::Every(point) => Some(*point),
            SheetPoint::Frames(points) => points.get(at).copied().flatten(),
        };
        let marks = Marks {
            anchor: entry.anchor.as_ref().and_then(on_frame),
            points: entry.points.values().filter_map(on_frame).collect(),
            boxes: (entry.boxes.values())
                .filter_map(|area| match area {
                    SheetBox::Every(area) => Some(*area),
                    SheetBox::Frames(areas) => areas.get(at).copied(),
                })
                .collect(),
        };
        body(
            &mut image,
            [n * width, 0],
            [width, height],
            tint(key),
            expect.feet,
            &marks,
            Some(n),
        );
    }
    encode(&image)
}

/// An animation entry's placeholder clip file, playing its expected sprites
/// in turn, else `sprites`.
///
/// # Errors
///
/// An entry core's parse refuses, or no sprite to play: neither its
/// `expect` nor `sprites` names one.
pub(crate) fn clip(entry: &Value, sprites: &[String]) -> Result<Vec<u8>, String> {
    let entry = parse!(entry, AnimationEntry)?;
    let ClipExpect {
        frames,
        sprites: expected,
        durations,
        looping,
        ..
    } = entry.expect.map(|expect| expect.clip).unwrap_or_default();
    let sprites = if expected.is_empty() {
        sprites
    } else {
        &expected
    };
    if sprites.is_empty() {
        return Err("its family makes no sheet or sprite for the clip to play".to_owned());
    }
    let each: Option<Vec<u32>> = match &durations {
        Some(Durations::Each(each)) => Some(each.clone()),
        _ => None,
    };
    let every = match durations {
        Some(Durations::Every(every)) => every,
        _ => FRAME_MS,
    };
    let count = frames
        .or_else(|| (!expected.is_empty()).then_some(expected.len() as u32))
        .or_else(|| each.as_ref().map(|each| each.len() as u32))
        .unwrap_or(FRAMES);
    let frames: Vec<Value> = (0..count as usize)
        .map(|n| {
            let ms = each.as_ref().map_or(every, |each| each[n % each.len()]);
            json!({ "sprite": sprites[n % sprites.len()], "duration_ms": ms })
        })
        .collect();
    Ok(pretty(&json!({ "looping": looping.unwrap_or(true), "frames": frames })).into_bytes())
}

/// A sound entry's placeholder WAV.
///
/// # Errors
///
/// An entry core's parse refuses, or a length past 600 s.
pub(crate) fn sound(entry: &Value) -> Result<Vec<u8>, String> {
    let entry = parse!(entry, SoundEntry)?;
    let length = entry.expect.and_then(|expect| expect.length);
    let frames = match length {
        None => (SECONDS * f64::from(RATE)).ceil(),
        Some([min, max]) => {
            if min > MOST_SECONDS {
                return Err(format!(
                    "expect.length's {min} s passes a placeholder's {MOST_SECONDS} s"
                ));
            }
            // At least `min`, at most `max`, and a sample when there is room.
            let rate = f64::from(RATE);
            let mut frames = (min * rate).ceil();
            if frames / rate > max {
                frames = (min * rate).floor();
            }
            if frames == 0.0 && 1.0 / rate <= max {
                frames = 1.0;
            }
            frames
        }
    };
    Ok(wav(frames as u32))
}

/// A mono 16-bit WAV of `frames` samples of the tone.
fn wav(frames: u32) -> Vec<u8> {
    let amplitude = 10_f64.powf(LEVEL_DBFS / 20.0) * f64::from(i16::MAX);
    let data = frames * 2;
    let mut bytes = Vec::with_capacity(44 + data as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    // PCM, one channel, the rate, its bytes a second, 2 bytes a frame and
    // 16 bits a sample.
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for n in 0..frames {
        let phase = TAU * TONE_HZ * f64::from(n) / f64::from(RATE);
        let sample = (amplitude * phase.sin()).round() as i16;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

/// Draws a frame's body at `origin`: `size`, its rows to `feet` opaque (to
/// the last without), `tint` in a 1-pixel frame of its own, then `number`
/// and the marks, each on the body's pixels only.
fn body(
    image: &mut Rgba,
    origin: [u32; 2],
    size: [u32; 2],
    tint: [u8; 4],
    feet: Option<u32>,
    marks: &Marks,
    number: Option<u32>,
) {
    let [width, height] = size;
    let bottom = feet.map_or(height - 1, |feet| feet.min(height - 1));
    for y in 0..=bottom {
        for x in 0..width {
            let edge = x == 0 || y == 0 || x == width - 1 || y == bottom;
            let colour = if edge { frame_of(tint) } else { tint };
            image.set(origin[0] + x, origin[1] + y, colour);
        }
    }
    let mut mark = |x: i64, y: i64, colour: [u8; 4]| {
        if (0..i64::from(width)).contains(&x) && (0..=i64::from(bottom)).contains(&y) {
            image.set(origin[0] + x as u32, origin[1] + y as u32, colour);
        }
    };
    if let Some(number) = number {
        for (place, digit) in number.to_string().bytes().enumerate() {
            let glyph = DIGITS[usize::from(digit - b'0')];
            for row in 0..5_i64 {
                for column in 0..3_i64 {
                    if (glyph >> (14 - (row * 3 + column))) & 1 == 1 {
                        mark(2 + place as i64 * 4 + column, 2 + row, NUMBER);
                    }
                }
            }
        }
    }
    // The casts saturate, and each loop keeps to the body, however far a
    // box runs.
    for [x, y, w, h] in &marks.boxes {
        let (left, top) = (x.floor() as i64, y.floor() as i64);
        let right = ((x + w).ceil() as i64).saturating_sub(1).max(left);
        let low = ((y + h).ceil() as i64).saturating_sub(1).max(top);
        for x in left.max(0)..=right.min(i64::from(width) - 1) {
            mark(x, top, BOX);
            mark(x, low, BOX);
        }
        for y in top.max(0)..=low.min(i64::from(bottom)) {
            mark(left, y, BOX);
            mark(right, y, BOX);
        }
    }
    for [x, y] in &marks.points {
        mark(x.floor() as i64, y.floor() as i64, POINT);
    }
    if let Some([x, y]) = marks.anchor {
        let (x, y) = (x.floor() as i64, y.floor() as i64);
        for d in -2..=2 {
            mark(x.saturating_add(d), y, ANCHOR);
            mark(x, y.saturating_add(d), ANCHOR);
        }
    }
}

/// `image` as PNG, its error as text.
fn encode(image: &Rgba) -> Result<Vec<u8>, String> {
    png::encode(image).map_err(|e| format!("{e:#}"))
}

#[cfg(test)]
#[path = "tests/placeholder.rs"]
mod tests;
