//! Aseprite files read as they are, with no export step (redo 8.3, `D-336`).
//!
//! [`parse`] reads a `.aseprite` or `.ase` file from the format's spec
//! (Aseprite's `docs/ase-file-specs.md`): the header, each frame's duration,
//! the layers, tags, slices and palettes, keeping each cel's pixels as a
//! range of the file's bytes. [`AsepriteFile::compose`] inflates one frame's
//! cels and draws them as RGBA:
//!
//! - **Layers drawn:** image layers, bottom first, when the layer and every
//!   group above it are visible and it is not a reference layer.
//! - **Cel order:** layer index plus z-index, ties by z-index (the spec's
//!   NOTE.5).
//! - **Opacity:** a cel's times its layer's, the layer's read only when the
//!   header's flag 1 says it is valid.
//! - **Blend:** Normal only, Aseprite's straight-alpha *over* in 8-bit
//!   integers with rounding.
//! - **Colour:** RGBA as it is; grayscale `(v, a)` as `(v, v, v, a)`;
//!   indexed through the frame's palette, the transparent index clear on
//!   every layer but the background.
//! - **Linked cels** draw their frame's cel at their own place, opacity
//!   and z-index.
//!
//! Refused, each error naming its frame, layer or chunk: a visible tilemap
//! layer (or a cel of another type on a drawn layer), a drawn layer whose
//! blend mode is not Normal, a visible group that is not Normal at full
//! opacity when the header's flag 2 makes its blend valid, a colour depth
//! other than 8, 16 or 32, a canvas side outside 1 to [`MAX_SIDE`], frames
//! past [`MAX_PIXELS`] pixels together, a drawn cel past them alone, bad magic,
//! truncated data and pixels that inflate to the wrong size. Every length is
//! checked before it is read, so a corrupt file is an error, never a panic.
//! The colour profile is ignored and colours read as sRGB; cel extras,
//! external files, masks, paths, user data, tilesets and unknown chunks are
//! skipped, so a newer file's chunks pass.

use std::borrow::Cow;
use std::ops::Range;

use thiserror::Error;

/// A canvas side's longest length, in pixels.
pub const MAX_SIDE: u32 = 4096;

/// The most pixels a file's frames hold together, frames × width × height;
/// a cel holds no more alone.
pub const MAX_PIXELS: u64 = 1 << 24;

/// The header's magic number.
const FILE_MAGIC: u16 = 0xA5E0;
/// Each frame header's magic number.
const FRAME_MAGIC: u16 = 0xF1FA;
/// The header's size in bytes.
const HEADER_BYTES: usize = 128;
/// A frame header's size in bytes.
const FRAME_HEADER_BYTES: usize = 16;
/// A chunk header's size in bytes: its size, then its type.
const CHUNK_HEADER_BYTES: usize = 6;

/// Header flag 1: a layer's opacity is valid.
const HEADER_LAYER_OPACITY: u32 = 1;
/// Header flag 2: a group's blend mode and opacity are valid.
const HEADER_GROUP_BLEND: u32 = 2;

/// Layer flag: visible.
const LAYER_VISIBLE: u16 = 1;
/// Layer flag: the background, whose transparent index draws.
const LAYER_BACKGROUND: u16 = 8;
/// Layer flag: a reference layer, never drawn.
const LAYER_REFERENCE: u16 = 64;

/// Layer types.
const LAYER_IMAGE: u16 = 0;
const LAYER_GROUP: u16 = 1;
const LAYER_TILEMAP: u16 = 2;

/// Chunk types read; every other type is skipped.
const CHUNK_OLD_PALETTE: u16 = 0x0004;
const CHUNK_OLD_PALETTE_64: u16 = 0x0011;
const CHUNK_LAYER: u16 = 0x2004;
const CHUNK_CEL: u16 = 0x2005;
const CHUNK_TAGS: u16 = 0x2018;
const CHUNK_PALETTE: u16 = 0x2019;
const CHUNK_SLICE: u16 = 0x2022;

/// Why an Aseprite file did not read or compose; each names its place: the
/// header, a frame, a chunk, a layer or a tag.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum AsepriteError {
    /// The file ends inside `place`.
    #[error("{place}: the file ends inside it")]
    Truncated {
        /// Where the bytes ran out.
        place: String,
    },
    /// `place` breaks the format: a magic number, a size, an index.
    #[error("{place}: {why}")]
    Malformed {
        /// Where.
        place: String,
        /// What is wrong.
        why: String,
    },
    /// `place` uses what the reader refuses (`D-336`): a blend mode, a
    /// tilemap, a colour depth, a size past the caps.
    #[error("{place}: {why}")]
    Refused {
        /// Where.
        place: String,
        /// What is refused.
        why: String,
    },
}

fn truncated(place: impl Into<String>) -> AsepriteError {
    AsepriteError::Truncated {
        place: place.into(),
    }
}

fn malformed(place: impl Into<String>, why: impl Into<String>) -> AsepriteError {
    AsepriteError::Malformed {
        place: place.into(),
        why: why.into(),
    }
}

fn refused(place: impl Into<String>, why: impl Into<String>) -> AsepriteError {
    AsepriteError::Refused {
        place: place.into(),
        why: why.into(),
    }
}

/// A tag's direction (`0x2018`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum AsepriteDirection {
    /// From its first frame to its last.
    Forward,
    /// From its last frame to its first.
    Reverse,
    /// Forward, then back.
    PingPong,
    /// Back, then forward.
    PingPongReverse,
}

/// A tag (`0x2018`): a named run of frames.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AsepriteTag {
    /// Its name, as the file spells it.
    pub name: String,
    /// Its first frame.
    pub from: u16,
    /// Its last frame, at least `from` and inside the file.
    pub to: u16,
    /// How it plays.
    pub direction: AsepriteDirection,
    /// How many passes it plays, a ping-pong's each one way; 0 leaves it
    /// unspecified, which Aseprite plays without end.
    pub repeat: u16,
}

/// A slice's bounds from one frame on (`0x2022`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AsepriteSliceKey {
    /// The frame it holds from, until the next key's.
    pub frame: u32,
    /// Its origin's x in canvas pixels.
    pub x: i32,
    /// Its origin's y in canvas pixels.
    pub y: i32,
    /// Its width; 0 hides the slice from its frame.
    pub width: u32,
    /// Its height; 0 hides the slice from its frame.
    pub height: u32,
    /// Its pivot, relative to its origin, when the slice has pivots.
    pub pivot: Option<[i32; 2]>,
}

/// A slice (`0x2022`): a named rectangle keyed by frame. Its 9-patch is
/// read and ignored.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct AsepriteSlice {
    /// Its name, as the file spells it.
    pub name: String,
    /// Its keys, sorted by frame.
    pub keys: Vec<AsepriteSliceKey>,
}

impl AsepriteSlice {
    /// Its key on `frame`: the last key at or before it, `None` before its
    /// first key or when that key's width or height is 0.
    #[must_use]
    pub fn at(&self, frame: u32) -> Option<&AsepriteSliceKey> {
        let key = self.keys.iter().rev().find(|key| key.frame <= frame)?;
        (key.width > 0 && key.height > 0).then_some(key)
    }
}

/// A pixel's colour mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Depth {
    Rgba,
    Grayscale,
    Indexed,
}

impl Depth {
    /// A pixel's bytes.
    fn bytes(self) -> usize {
        match self {
            Depth::Rgba => 4,
            Depth::Grayscale => 2,
            Depth::Indexed => 1,
        }
    }
}

/// A layer (`0x2004`).
#[derive(Debug, Clone)]
struct Layer {
    name: String,
    flags: u16,
    kind: u16,
    child_level: u16,
    blend: u16,
    opacity: u8,
    /// Whether [`AsepriteFile::compose`] draws its cels, settled once every
    /// layer is read.
    drawn: bool,
}

/// A cel's pixels.
#[derive(Debug, Clone)]
enum CelPixels {
    /// Uncompressed, `width × height` pixels at `range` of the file.
    Raw {
        width: u16,
        height: u16,
        range: Range<usize>,
    },
    /// A zlib stream at `range` of the file, inflating to `width × height`
    /// pixels.
    Compressed {
        width: u16,
        height: u16,
        range: Range<usize>,
    },
    /// The same layer's cel on an earlier frame.
    Linked(u16),
    /// A tilemap cel (3), or a type the reader does not know.
    Other(u16),
}

/// A cel (`0x2005`).
#[derive(Debug, Clone)]
struct Cel {
    layer: u16,
    x: i16,
    y: i16,
    opacity: u8,
    z: i16,
    pixels: CelPixels,
}

/// An Aseprite file's metadata, its cels' pixels left in its bytes until a
/// frame is composed.
#[derive(Debug, Clone)]
pub struct AsepriteFile<'a> {
    width: u32,
    height: u32,
    durations: Vec<u32>,
    tags: Vec<AsepriteTag>,
    slices: Vec<AsepriteSlice>,
    depth: Depth,
    flags: u32,
    transparent: u8,
    layers: Vec<Layer>,
    /// Each frame's cels, one a layer.
    frames: Vec<Vec<Cel>>,
    /// The palette from each frame that changes it on, its first 256
    /// entries.
    palettes: Vec<(usize, Vec<[u8; 4]>)>,
    bytes: &'a [u8],
}

/// A bounds-checked little-endian reader over `bytes[at..end]`.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
    end: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8], at: usize, end: usize) -> Self {
        Self {
            bytes,
            at,
            end: end.min(bytes.len()),
        }
    }

    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        if end > self.end {
            return None;
        }
        let out = self.bytes.get(self.at..end)?;
        self.at = end;
        Some(out)
    }

    fn skip(&mut self, n: usize) -> Option<()> {
        self.take(n).map(|_| ())
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn u16(&mut self) -> Option<u16> {
        let b = self.take(2)?;
        Some(u16::from_le_bytes([b[0], b[1]]))
    }

    fn i16(&mut self) -> Option<i16> {
        let b = self.take(2)?;
        Some(i16::from_le_bytes([b[0], b[1]]))
    }

    fn u32(&mut self) -> Option<u32> {
        let b = self.take(4)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn i32(&mut self) -> Option<i32> {
        let b = self.take(4)?;
        Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// A `STRING`: its byte length, then UTF-8, read lossily.
    fn string(&mut self) -> Option<String> {
        let len = usize::from(self.u16()?);
        Some(String::from_utf8_lossy(self.take(len)?).into_owned())
    }
}

/// Reads an Aseprite file's metadata from `bytes`, inflating no pixels.
///
/// # Errors
///
/// Bad magic, truncated data, a malformed chunk, or anything the reader
/// refuses (see the [module docs](self)), each naming its place.
pub fn parse(bytes: &[u8]) -> Result<AsepriteFile<'_>, AsepriteError> {
    let mut reader = Reader::new(bytes, 0, bytes.len());
    let head = reader
        .take(HEADER_BYTES)
        .ok_or_else(|| truncated("the header"))?;
    let word = |at: usize| u16::from_le_bytes([head[at], head[at + 1]]);
    let magic = word(4);
    if magic != FILE_MAGIC {
        return Err(malformed(
            "the header",
            format!("magic number {magic:#06x}, not an Aseprite file's {FILE_MAGIC:#06x}"),
        ));
    }
    let frame_count = usize::from(word(6));
    let width = u32::from(word(8));
    let height = u32::from(word(10));
    let depth = match word(12) {
        32 => Depth::Rgba,
        16 => Depth::Grayscale,
        8 => Depth::Indexed,
        other => {
            return Err(refused(
                "the header",
                format!("colour depth {other}; 8, 16 and 32 are read"),
            ));
        }
    };
    let flags = u32::from_le_bytes([head[14], head[15], head[16], head[17]]);
    let speed = u32::from(word(18));
    let transparent = head[28];
    if !(1..=MAX_SIDE).contains(&width) || !(1..=MAX_SIDE).contains(&height) {
        return Err(refused(
            "the header",
            format!("a {width} x {height} canvas; each side is 1 to {MAX_SIDE}"),
        ));
    }
    if frame_count == 0 {
        return Err(malformed("the header", "no frames"));
    }
    if frame_count as u64 * u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(refused(
            "the header",
            format!("{frame_count} frames of {width} x {height} pass {MAX_PIXELS} pixels"),
        ));
    }

    let mut file = AsepriteFile {
        width,
        height,
        durations: Vec::new(),
        tags: Vec::new(),
        slices: Vec::new(),
        depth,
        flags,
        transparent,
        layers: Vec::new(),
        frames: Vec::new(),
        palettes: Vec::new(),
        bytes,
    };
    let mut palette: Vec<[u8; 4]> = Vec::new();
    let mut new_palette_seen = false;
    let mut at = HEADER_BYTES;
    for frame in 0..frame_count {
        let place = || format!("frame {frame}");
        let (size, magic, old_count, duration, new_count) =
            read_frame_header(&mut Reader::new(bytes, at, bytes.len()))
                .ok_or_else(|| truncated(place()))?;
        if magic != FRAME_MAGIC {
            return Err(malformed(
                place(),
                format!("magic number {magic:#06x}, not a frame's {FRAME_MAGIC:#06x}"),
            ));
        }
        if size < FRAME_HEADER_BYTES {
            return Err(malformed(
                place(),
                format!("size {size} is less than its {FRAME_HEADER_BYTES}-byte header"),
            ));
        }
        let end = at
            .checked_add(size)
            .filter(|&end| end <= bytes.len())
            .ok_or_else(|| truncated(place()))?;
        file.durations.push(if duration > 0 {
            u32::from(duration)
        } else {
            speed
        });
        let mut cels: Vec<Cel> = Vec::new();
        let palette_before = palette.clone();
        let count = if new_count != 0 {
            new_count
        } else {
            u32::from(old_count)
        };
        let mut chunk_at = at + FRAME_HEADER_BYTES;
        for _ in 0..count {
            let mut chunk = Reader::new(bytes, chunk_at, end);
            let (chunk_size, kind) = read_chunk_header(&mut chunk)
                .ok_or_else(|| truncated(format!("frame {frame}, a chunk header")))?;
            let chunk_place = || format!("frame {frame}, chunk {kind:#06x}");
            if chunk_size < CHUNK_HEADER_BYTES {
                return Err(malformed(
                    chunk_place(),
                    format!("size {chunk_size} is less than its {CHUNK_HEADER_BYTES}-byte header"),
                ));
            }
            let chunk_end = chunk_at
                .checked_add(chunk_size)
                .filter(|&chunk_end| chunk_end <= end)
                .ok_or_else(|| truncated(chunk_place()))?;
            let mut body = Reader::new(bytes, chunk_at + CHUNK_HEADER_BYTES, chunk_end);
            match kind {
                CHUNK_OLD_PALETTE | CHUNK_OLD_PALETTE_64 if !new_palette_seen => {
                    read_old_palette(&mut body, kind == CHUNK_OLD_PALETTE_64, &mut palette)
                        .ok_or_else(|| truncated(chunk_place()))?;
                }
                CHUNK_PALETTE => {
                    read_palette(&mut body, &mut palette)
                        .ok_or_else(|| truncated(chunk_place()))?;
                    new_palette_seen = true;
                }
                CHUNK_LAYER => {
                    let layer = read_layer(&mut body).ok_or_else(|| truncated(chunk_place()))?;
                    file.layers.push(layer);
                }
                CHUNK_CEL => {
                    let cel = read_cel(&mut body, depth).ok_or_else(|| truncated(chunk_place()))?;
                    file.check_cel(frame, &cel)?;
                    match cels.iter_mut().find(|old| old.layer == cel.layer) {
                        Some(old) => *old = cel,
                        None => cels.push(cel),
                    }
                }
                CHUNK_TAGS => {
                    let tags = read_tags(&mut body).ok_or_else(|| truncated(chunk_place()))?;
                    for tag in tags {
                        file.tags.push(tag.checked(frame_count)?);
                    }
                }
                CHUNK_SLICE => {
                    let slice = read_slice(&mut body).ok_or_else(|| truncated(chunk_place()))?;
                    file.slices.push(slice);
                }
                // The colour profile, cel extras, external files, masks,
                // paths, user data, tilesets and unknown types.
                _ => {}
            }
            chunk_at = chunk_end;
        }
        if palette != palette_before {
            file.palettes.push((frame, palette.clone()));
        }
        file.frames.push(cels);
        at = end;
    }
    file.settle_layers()?;
    Ok(file)
}

/// A frame header: its size, magic number, old chunk count, duration and
/// new chunk count.
fn read_frame_header(reader: &mut Reader<'_>) -> Option<(usize, u16, u16, u16, u32)> {
    let size = reader.u32()? as usize;
    let magic = reader.u16()?;
    let old_count = reader.u16()?;
    let duration = reader.u16()?;
    reader.skip(2)?;
    let new_count = reader.u32()?;
    Some((size, magic, old_count, duration, new_count))
}

/// A chunk header: its size, its own six bytes included, and its type.
fn read_chunk_header(reader: &mut Reader<'_>) -> Option<(usize, u16)> {
    Some((reader.u32()? as usize, reader.u16()?))
}

/// An old palette chunk (`0x0004`, or `0x0011` with 6-bit values): packets
/// of colours after a skip, every entry opaque.
fn read_old_palette(
    reader: &mut Reader<'_>,
    six_bit: bool,
    palette: &mut Vec<[u8; 4]>,
) -> Option<()> {
    let packets = reader.u16()?;
    let mut index = 0usize;
    for _ in 0..packets {
        index += usize::from(reader.u8()?);
        let count = match reader.u8()? {
            0 => 256,
            count => usize::from(count),
        };
        for _ in 0..count {
            let mut rgb = [reader.u8()?, reader.u8()?, reader.u8()?];
            if six_bit {
                for value in &mut rgb {
                    *value = (*value << 2) | (*value >> 4);
                }
            }
            set_entry(palette, index, [rgb[0], rgb[1], rgb[2], 255]);
            index += 1;
        }
    }
    Some(())
}

/// A palette chunk (`0x2019`): the palette's new size, which grows it with
/// opaque black or cuts it, as Aseprite resizes one, then entries
/// `first..=last`, each RGBA and an optional name.
fn read_palette(reader: &mut Reader<'_>, palette: &mut Vec<[u8; 4]>) -> Option<()> {
    let size = reader.u32()?;
    let first = reader.u32()?;
    let last = reader.u32()?;
    reader.skip(8)?;
    palette.resize(size.min(256) as usize, [0, 0, 0, 255]);
    let mut index = first;
    while index <= last {
        let flags = reader.u16()?;
        let rgba = [reader.u8()?, reader.u8()?, reader.u8()?, reader.u8()?];
        if flags & 1 != 0 {
            reader.string()?;
        }
        set_entry(palette, index as usize, rgba);
        let Some(next) = index.checked_add(1) else {
            break;
        };
        index = next;
    }
    Some(())
}

/// Sets palette entry `index` when it is among the 256 an indexed pixel
/// reaches, growing the palette with opaque black.
fn set_entry(palette: &mut Vec<[u8; 4]>, index: usize, rgba: [u8; 4]) {
    if index < 256 {
        if palette.len() <= index {
            palette.resize(index + 1, [0, 0, 0, 255]);
        }
        palette[index] = rgba;
    }
}

/// A layer chunk (`0x2004`); a tilemap's tileset index and a UUID after
/// the name are left unread.
fn read_layer(reader: &mut Reader<'_>) -> Option<Layer> {
    let flags = reader.u16()?;
    let kind = reader.u16()?;
    let child_level = reader.u16()?;
    reader.skip(4)?;
    let blend = reader.u16()?;
    let opacity = reader.u8()?;
    reader.skip(3)?;
    let name = reader.string()?;
    Some(Layer {
        name,
        flags,
        kind,
        child_level,
        blend,
        opacity,
        drawn: false,
    })
}

/// A cel chunk (`0x2005`) of a file whose pixels are `depth`.
fn read_cel(reader: &mut Reader<'_>, depth: Depth) -> Option<Cel> {
    let layer = reader.u16()?;
    let x = reader.i16()?;
    let y = reader.i16()?;
    let opacity = reader.u8()?;
    let kind = reader.u16()?;
    let z = reader.i16()?;
    reader.skip(5)?;
    let pixels = match kind {
        0 => {
            let width = reader.u16()?;
            let height = reader.u16()?;
            let start = reader.at;
            let len = usize::from(width)
                .checked_mul(usize::from(height))?
                .checked_mul(depth.bytes())?;
            reader.skip(len)?;
            CelPixels::Raw {
                width,
                height,
                range: start..start + len,
            }
        }
        1 => CelPixels::Linked(reader.u16()?),
        2 => {
            let width = reader.u16()?;
            let height = reader.u16()?;
            CelPixels::Compressed {
                width,
                height,
                range: reader.at..reader.end,
            }
        }
        other => CelPixels::Other(other),
    };
    Some(Cel {
        layer,
        x,
        y,
        opacity,
        z,
        pixels,
    })
}

/// A tag as the chunk gives it, before its frames and direction are
/// checked.
struct RawTag {
    name: String,
    from: u16,
    to: u16,
    direction: u8,
    repeat: u16,
}

impl RawTag {
    /// The tag, its frames inside a file of `frames` and its direction one
    /// the spec names.
    fn checked(self, frames: usize) -> Result<AsepriteTag, AsepriteError> {
        let place = || format!("tag `{}`", self.name);
        if self.from > self.to || usize::from(self.to) >= frames {
            return Err(malformed(
                place(),
                format!(
                    "frames {} to {} are not inside the file's {frames}",
                    self.from, self.to
                ),
            ));
        }
        let direction = match self.direction {
            0 => AsepriteDirection::Forward,
            1 => AsepriteDirection::Reverse,
            2 => AsepriteDirection::PingPong,
            3 => AsepriteDirection::PingPongReverse,
            other => return Err(malformed(place(), format!("direction {other}"))),
        };
        Ok(AsepriteTag {
            name: self.name,
            from: self.from,
            to: self.to,
            direction,
            repeat: self.repeat,
        })
    }
}

/// A tags chunk (`0x2018`).
fn read_tags(reader: &mut Reader<'_>) -> Option<Vec<RawTag>> {
    let count = reader.u16()?;
    reader.skip(8)?;
    let mut tags = Vec::new();
    for _ in 0..count {
        let from = reader.u16()?;
        let to = reader.u16()?;
        let direction = reader.u8()?;
        let repeat = reader.u16()?;
        // Six reserved bytes, the deprecated colour and an extra byte.
        reader.skip(10)?;
        let name = reader.string()?;
        tags.push(RawTag {
            name,
            from,
            to,
            direction,
            repeat,
        });
    }
    Some(tags)
}

/// A slice chunk (`0x2022`): its keys sorted by frame, the 9-patch read
/// and dropped.
fn read_slice(reader: &mut Reader<'_>) -> Option<AsepriteSlice> {
    let count = reader.u32()?;
    let flags = reader.u32()?;
    reader.skip(4)?;
    let name = reader.string()?;
    let mut keys = Vec::new();
    for _ in 0..count {
        let frame = reader.u32()?;
        let x = reader.i32()?;
        let y = reader.i32()?;
        let width = reader.u32()?;
        let height = reader.u32()?;
        if flags & 1 != 0 {
            reader.skip(16)?;
        }
        let pivot = if flags & 2 != 0 {
            Some([reader.i32()?, reader.i32()?])
        } else {
            None
        };
        keys.push(AsepriteSliceKey {
            frame,
            x,
            y,
            width,
            height,
            pivot,
        });
    }
    keys.sort_by_key(|key| key.frame);
    Some(AsepriteSlice { name, keys })
}

/// Aseprite's `MUL_UN8`: `a × b / 255`, rounded.
fn mul_un8(a: i32, b: i32) -> i32 {
    let t = a * b + 0x80;
    ((t >> 8) + t) >> 8
}

/// Aseprite's Normal blend of `src` at `opacity` over `backdrop`, straight
/// alpha in 8-bit integers (its `rgba_blender_normal`).
fn blend_normal(backdrop: [u8; 4], src: [u8; 4], opacity: i32) -> [u8; 4] {
    if backdrop[3] == 0 {
        let alpha = mul_un8(i32::from(src[3]), opacity);
        return [src[0], src[1], src[2], alpha as u8];
    }
    if src[3] == 0 {
        return backdrop;
    }
    let src_alpha = mul_un8(i32::from(src[3]), opacity);
    let back_alpha = i32::from(backdrop[3]);
    let alpha = src_alpha + back_alpha - mul_un8(back_alpha, src_alpha);
    let channel = |b: u8, s: u8| {
        let b = i32::from(b);
        (b + (i32::from(s) - b) * src_alpha / alpha) as u8
    };
    [
        channel(backdrop[0], src[0]),
        channel(backdrop[1], src[1]),
        channel(backdrop[2], src[2]),
        alpha as u8,
    ]
}

impl AsepriteFile<'_> {
    /// The canvas's width in pixels, 1 to [`MAX_SIDE`].
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// The canvas's height in pixels, 1 to [`MAX_SIDE`].
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// How many frames the file holds, at least 1.
    #[must_use]
    pub fn frame_count(&self) -> usize {
        self.durations.len()
    }

    /// Each frame's duration in milliseconds, in order: the frame's own, or
    /// the header's speed where the frame gives 0.
    #[must_use]
    pub fn durations(&self) -> &[u32] {
        &self.durations
    }

    /// The tags, in the file's order.
    #[must_use]
    pub fn tags(&self) -> &[AsepriteTag] {
        &self.tags
    }

    /// The slices, in the file's order.
    #[must_use]
    pub fn slices(&self) -> &[AsepriteSlice] {
        &self.slices
    }

    /// Where layer `layer`'s cel on `frame` is, for an error.
    fn layer_place(&self, frame: usize, layer: u16) -> String {
        match self.layers.get(usize::from(layer)) {
            Some(found) => format!("frame {frame}, layer `{}`", found.name),
            None => format!("frame {frame}, layer {layer}"),
        }
    }

    /// Checks a cel read on `frame` against the layers read so far.
    fn check_cel(&self, frame: usize, cel: &Cel) -> Result<(), AsepriteError> {
        if usize::from(cel.layer) >= self.layers.len() {
            return Err(malformed(
                format!("frame {frame}, chunk {CHUNK_CEL:#06x}"),
                format!(
                    "a cel names layer {} of the file's {}",
                    cel.layer,
                    self.layers.len()
                ),
            ));
        }
        Ok(())
    }

    /// Settles which layers draw, refusing what the reader does not draw
    /// on a visible layer: a tilemap, a blend mode other than Normal, a
    /// group not Normal at full opacity when its blend is valid. On a drawn
    /// layer it refuses a cel of a type other than an image or a link, a
    /// cel past [`MAX_PIXELS`], and a link that names no earlier cel of its
    /// layer; a cel on a layer that is not drawn is never composed, so it
    /// passes.
    fn settle_layers(&mut self) -> Result<(), AsepriteError> {
        let groups_blend = self.flags & HEADER_GROUP_BLEND != 0;
        // Each level's last group: a layer's parent is the one a level up.
        let mut parents: Vec<usize> = Vec::new();
        let mut visible = vec![false; self.layers.len()];
        for index in 0..self.layers.len() {
            let layer = &self.layers[index];
            let level = usize::from(layer.child_level);
            parents.truncate(level);
            let parent_visible = parents.last().is_none_or(|&parent| visible[parent]);
            visible[index] = layer.flags & LAYER_VISIBLE != 0 && parent_visible;
            let place = || format!("layer `{}`", layer.name);
            if visible[index] {
                match layer.kind {
                    LAYER_IMAGE if layer.flags & LAYER_REFERENCE == 0 && layer.blend != 0 => {
                        return Err(refused(
                            place(),
                            format!(
                                "blend mode {}; only Normal is read",
                                blend_name(layer.blend)
                            ),
                        ));
                    }
                    LAYER_GROUP if groups_blend && (layer.blend != 0 || layer.opacity != 255) => {
                        return Err(refused(
                            place(),
                            format!(
                                "a group blending {} at opacity {}; only Normal at 255 is read",
                                blend_name(layer.blend),
                                layer.opacity
                            ),
                        ));
                    }
                    LAYER_TILEMAP => {
                        return Err(refused(
                            place(),
                            "a visible tilemap layer; tilemaps are not read",
                        ));
                    }
                    LAYER_IMAGE | LAYER_GROUP => {}
                    other => {
                        return Err(refused(place(), format!("a visible layer of type {other}")));
                    }
                }
            }
            if layer.kind == LAYER_GROUP {
                parents.push(index);
            }
            let drawn =
                visible[index] && layer.kind == LAYER_IMAGE && layer.flags & LAYER_REFERENCE == 0;
            self.layers[index].drawn = drawn;
        }
        for (frame, cels) in self.frames.iter().enumerate() {
            for cel in cels {
                if !self.layers[usize::from(cel.layer)].drawn {
                    continue;
                }
                let place = || self.layer_place(frame, cel.layer);
                match cel.pixels {
                    CelPixels::Other(kind) => {
                        let why = if kind == 3 {
                            "a tilemap cel; tilemaps are not read".to_string()
                        } else {
                            format!("a cel of type {kind}")
                        };
                        return Err(refused(place(), why));
                    }
                    CelPixels::Raw { width, height, .. }
                    | CelPixels::Compressed { width, height, .. }
                        if u64::from(width) * u64::from(height) > MAX_PIXELS =>
                    {
                        return Err(refused(
                            place(),
                            format!("a {width} x {height} cel passes {MAX_PIXELS} pixels"),
                        ));
                    }
                    // A link names an earlier frame's cel on its layer, so
                    // following links ends.
                    CelPixels::Linked(target) => {
                        let target = usize::from(target);
                        let linked = target < frame
                            && self.frames[target]
                                .iter()
                                .any(|other| other.layer == cel.layer);
                        if !linked {
                            return Err(malformed(
                                place(),
                                format!(
                                    "a linked cel names frame {target}, which holds no cel of its layer before it"
                                ),
                            ));
                        }
                    }
                    CelPixels::Raw { .. } | CelPixels::Compressed { .. } => {}
                }
            }
        }
        Ok(())
    }

    /// The palette in effect on `frame`.
    fn palette_at(&self, frame: usize) -> &[[u8; 4]] {
        self.palettes
            .iter()
            .rev()
            .find(|(from, _)| *from <= frame)
            .map_or(&[], |(_, palette)| palette.as_slice())
    }

    /// The pixels `cel` on `frame` draws, through a link to the cel it
    /// names: `(width, height, bytes)`.
    fn cel_pixels(
        &self,
        frame: usize,
        cel: &Cel,
    ) -> Result<(usize, usize, Cow<'_, [u8]>), AsepriteError> {
        let place = || self.layer_place(frame, cel.layer);
        let mut source = &cel.pixels;
        // Each link names an earlier frame, so this ends.
        while let CelPixels::Linked(target) = *source {
            source = self
                .frames
                .get(usize::from(target))
                .and_then(|cels| cels.iter().find(|other| other.layer == cel.layer))
                .map(|other| &other.pixels)
                .ok_or_else(|| malformed(place(), format!("a linked cel names frame {target}")))?;
        }
        match source {
            CelPixels::Raw {
                width,
                height,
                range,
            } => Ok((
                usize::from(*width),
                usize::from(*height),
                Cow::Borrowed(&self.bytes[range.clone()]),
            )),
            CelPixels::Compressed {
                width,
                height,
                range,
            } => {
                let (width, height) = (usize::from(*width), usize::from(*height));
                let expected = width * height * self.depth.bytes();
                let pixels = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(
                    &self.bytes[range.clone()],
                    expected,
                )
                .map_err(|e| malformed(place(), format!("its pixels do not inflate: {e}")))?;
                if pixels.len() != expected {
                    return Err(malformed(
                        place(),
                        format!(
                            "its pixels inflate to {} bytes, not the {expected} its {width} x {height} gives",
                            pixels.len()
                        ),
                    ));
                }
                Ok((width, height, Cow::Owned(pixels)))
            }
            CelPixels::Linked(_) | CelPixels::Other(_) => {
                Err(malformed(place(), "a cel without pixels"))
            }
        }
    }

    /// Frame `frame` composed as RGBA, `width × height` pixels, row by row.
    ///
    /// # Errors
    ///
    /// A frame past the file's, or a cel whose pixels do not inflate to its
    /// size, naming its frame and layer.
    pub fn compose(&self, frame: usize) -> Result<Vec<u8>, AsepriteError> {
        let cels = self.frames.get(frame).ok_or_else(|| {
            malformed(
                format!("frame {frame}"),
                format!("past the file's {} frames", self.frames.len()),
            )
        })?;
        let (width, height) = (self.width as usize, self.height as usize);
        let mut out = vec![0u8; width * height * 4];
        let palette = self.palette_at(frame);
        let mut order: Vec<&Cel> = cels
            .iter()
            .filter(|cel| self.layers[usize::from(cel.layer)].drawn)
            .collect();
        order.sort_by_key(|cel| (i32::from(cel.layer) + i32::from(cel.z), cel.z));
        let bytes = self.depth.bytes();
        for cel in order {
            let layer = &self.layers[usize::from(cel.layer)];
            let layer_opacity = if self.flags & HEADER_LAYER_OPACITY != 0 {
                layer.opacity
            } else {
                255
            };
            let opacity = mul_un8(i32::from(cel.opacity), i32::from(layer_opacity));
            let background = layer.flags & LAYER_BACKGROUND != 0;
            let (cel_width, cel_height, pixels) = self.cel_pixels(frame, cel)?;
            for row in 0..cel_height {
                let y = i64::from(cel.y) + row as i64;
                if y < 0 || y >= height as i64 {
                    continue;
                }
                for column in 0..cel_width {
                    let x = i64::from(cel.x) + column as i64;
                    if x < 0 || x >= width as i64 {
                        continue;
                    }
                    let at = (row * cel_width + column) * bytes;
                    let pixel = &pixels[at..at + bytes];
                    let src = match self.depth {
                        Depth::Rgba => [pixel[0], pixel[1], pixel[2], pixel[3]],
                        Depth::Grayscale => [pixel[0], pixel[0], pixel[0], pixel[1]],
                        Depth::Indexed => {
                            if pixel[0] == self.transparent && !background {
                                continue;
                            }
                            palette
                                .get(usize::from(pixel[0]))
                                .copied()
                                .unwrap_or([0; 4])
                        }
                    };
                    let index = (y as usize * width + x as usize) * 4;
                    let backdrop = [out[index], out[index + 1], out[index + 2], out[index + 3]];
                    out[index..index + 4].copy_from_slice(&blend_normal(backdrop, src, opacity));
                }
            }
        }
        Ok(out)
    }
}

/// A blend mode's name, as Aseprite's spec lists it.
fn blend_name(mode: u16) -> String {
    const NAMES: [&str; 19] = [
        "Normal",
        "Multiply",
        "Screen",
        "Overlay",
        "Darken",
        "Lighten",
        "Color Dodge",
        "Color Burn",
        "Hard Light",
        "Soft Light",
        "Difference",
        "Exclusion",
        "Hue",
        "Saturation",
        "Color",
        "Luminosity",
        "Addition",
        "Subtract",
        "Divide",
    ];
    NAMES
        .get(usize::from(mode))
        .map_or_else(|| format!("{mode}"), |name| (*name).to_string())
}

#[cfg(test)]
#[path = "../tests/assets/aseprite.rs"]
mod tests;
