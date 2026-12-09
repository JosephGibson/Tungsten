//! The isometric view's art (redo 8.12): the `iso` family's contract, which
//! `tools/generate.py`'s placeholders and the view's asset session's drawings
//! both meet, read from the fixtures' manifest as the loader resolves it: an
//! image's size from its header, a sheet's frames as the loader cuts them and
//! a clip as the loader reads it. The look is the art's.
//!
//! - Tiles: each at its size, nearest-filtered and lit through a normal map
//!   of its size, the brazier with an emissive mask of its size; each floor
//!   opaque exactly where a pixel's centre lies inside its cell's diamond,
//!   (32, 0), (64, 16), (32, 32), (0, 16), and clear elsewhere, so floors
//!   32 px across and 16 px down from one another cover each pixel once.
//! - Sheets: the walker's sixteen, a clip and a facing each, cut into 48 × 64
//!   frames anchored at (24, 60), the feet on the ground point, and lit
//!   through a normal map of the image's size.
//! - Animations: one a sheet, of its ID, looping its frames in order, 400 ms
//!   each for an idle and 100 ms for a walk.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use tungsten::core::{AnimationData, AssetRegistry, FilterMode, ResolvedManifest};

/// Each tile and its size; a cell's diamond is 64 × 32.
const TILES: [(&str, [u32; 2]); 9] = [
    ("iso_floor_0", [64, 32]),
    ("iso_floor_1", [64, 32]),
    ("iso_floor_2", [64, 32]),
    ("iso_floor_3", [64, 32]),
    ("iso_wall_0", [64, 96]),
    ("iso_wall_1", [64, 96]),
    ("iso_wall_cut", [64, 48]),
    ("iso_pillar", [64, 112]),
    ("iso_brazier", [64, 64]),
];
/// The screen directions the walker faces, `s` toward the viewer.
const FACINGS: [&str; 8] = ["e", "se", "s", "sw", "w", "nw", "n", "ne"];
/// Each clip: its name, its frames and each frame's time in ms.
const CLIPS: [(&str, usize, u32); 2] = [("idle", 2, 400), ("walk", 6, 100)];
/// A walker frame's size.
const FRAME: [u32; 2] = [48, 64];
/// A walker frame's anchor: its feet, on the ground point.
const FEET: [f32; 2] = [24.0, 60.0];

/// The fixtures' manifest, resolved as the loader resolves it.
fn manifest() -> ResolvedManifest {
    ResolvedManifest::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/manifest.json"))
        .expect("the fixtures' manifest resolves")
}

/// A PNG's `[width, height]`, from its header.
fn size_of(path: &Path) -> [u32; 2] {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert!(
        bytes.len() >= 24 && bytes[..8] == *b"\x89PNG\r\n\x1a\n" && bytes[12..16] == *b"IHDR",
        "{}: a PNG",
        path.display()
    );
    let be = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
    [be(16), be(20)]
}

/// The IDs of the family's whole sprites, or of its sheets' frames.
fn family(manifest: &ResolvedManifest, frames: bool) -> BTreeSet<String> {
    manifest
        .sprites
        .iter()
        .filter(|(id, sprite)| id.starts_with("iso_") && sprite.rect.is_some() == frames)
        .map(|(id, _)| id.clone())
        .collect()
}

/// Whether a floor's pixel at (x, y) is on its cell's diamond: its centre,
/// (x + 0.5, y + 0.5), inside |x − 32| / 32 + |y − 16| / 16 < 1, here times
/// 64 in whole numbers. The left side is odd, so no centre lies on an edge.
fn on_the_diamond(x: i32, y: i32) -> bool {
    (2 * x - 63).abs() + 2 * (2 * y - 31).abs() < 64
}

#[test]
fn the_tiles_are_lit_at_their_sizes() {
    let manifest = manifest();
    let tiles: BTreeSet<String> = TILES.iter().map(|(id, _)| (*id).to_owned()).collect();
    assert_eq!(
        family(&manifest, false),
        tiles,
        "the family's whole sprites are its tiles"
    );
    for (id, size) in TILES {
        let tile = &manifest.sprites[id];
        assert_eq!(size_of(&tile.path), size, "{id}'s size");
        assert_eq!(tile.filter, FilterMode::Nearest, "{id} is nearest-filtered");
        let normal = tile
            .normal_path
            .as_deref()
            .unwrap_or_else(|| panic!("{id} is lit: it names a normal map"));
        assert_eq!(size_of(normal), size, "{id}'s normal map is its size");
    }
    let mask = manifest.sprites["iso_brazier"]
        .emissive_path
        .as_deref()
        .expect("the brazier's coals glow: it names an emissive mask");
    assert_eq!(size_of(mask), [64, 64], "the brazier's mask is its size");
}

#[test]
fn the_floors_are_opaque_exactly_on_their_diamond() {
    let manifest = manifest();
    for id in ["iso_floor_0", "iso_floor_1", "iso_floor_2", "iso_floor_3"] {
        let floor = Rgba::read(&manifest.sprites[id].path);
        assert_eq!([floor.width, floor.height], [64, 32], "{id}'s size");
        let off: Vec<(i32, i32)> = (0..32)
            .flat_map(|y| (0..64).map(move |x| (x, y)))
            .filter(|&(x, y)| floor.alpha(x, y) != if on_the_diamond(x, y) { 255 } else { 0 })
            .collect();
        assert!(
            off.is_empty(),
            "{id}: {} pixels are not opaque on the diamond and clear off it, first {:?}",
            off.len(),
            &off[..off.len().min(8)]
        );
        // Its neighbours, 32 px across and 16 px down from one another, cover
        // each pixel of a 128 × 64 window once at zoom 1.
        let mut cover = vec![0u8; 128 * 64];
        for a in -6..=6 {
            for b in -6..=6 {
                let (left, top) = (32 * (a - b), 16 * (a + b));
                for y in 0..32 {
                    for x in 0..64 {
                        let (at_x, at_y) = (left + x, top + y);
                        if floor.alpha(x, y) == 255
                            && (0..128).contains(&at_x)
                            && (0..64).contains(&at_y)
                        {
                            cover[(at_y * 128 + at_x) as usize] += 1;
                        }
                    }
                }
            }
        }
        let wrong = cover.iter().filter(|&&n| n != 1).count();
        assert_eq!(
            wrong, 0,
            "{id}: its neighbours leave {wrong} pixels of 8,192 bare or covered twice"
        );
    }
}

#[test]
fn the_sheets_cut_the_walker_at_its_feet() {
    let manifest = manifest();
    let mut frames = BTreeSet::new();
    for (clip, count, _) in CLIPS {
        for facing in FACINGS {
            let sheet = format!("iso_walker_{clip}_{facing}");
            for n in 0..count {
                let id = format!("{sheet}_{n}");
                let frame = manifest
                    .sprites
                    .get(&id)
                    .unwrap_or_else(|| panic!("{sheet} cuts a frame {n}"));
                let rect = frame
                    .rect
                    .unwrap_or_else(|| panic!("{id} is a sheet's frame"));
                assert_eq!([rect[2], rect[3]], FRAME, "{id}'s size");
                assert_eq!(frame.anchor, Some(FEET), "{id}'s anchor: its feet");
                assert_eq!(
                    frame.filter,
                    FilterMode::Nearest,
                    "{id} is nearest-filtered"
                );
                let normal = frame
                    .normal_path
                    .as_deref()
                    .unwrap_or_else(|| panic!("{id} is lit: its sheet names a normal map"));
                assert_eq!(
                    size_of(normal),
                    size_of(&frame.path),
                    "{sheet}'s normal map is its image's size"
                );
                frames.insert(id);
            }
        }
    }
    assert_eq!(
        family(&manifest, true),
        frames,
        "the family's frames: each sheet cuts its clip's count, and no more"
    );
}

#[test]
fn the_animations_loop_each_sheet_at_its_timing() {
    let manifest = manifest();
    let mut sprites = AssetRegistry::new();
    let mut clips = BTreeSet::new();
    for (clip, count, ms) in CLIPS {
        for facing in FACINGS {
            let id = format!("iso_walker_{clip}_{facing}");
            let entry = manifest
                .animations
                .get(&id)
                .unwrap_or_else(|| panic!("an animation {id}"));
            let data = AnimationData::load(&entry.path, &mut sprites)
                .unwrap_or_else(|e| panic!("{id} loads: {e}"));
            assert!(data.looping, "{id} loops");
            let shown: Vec<(String, u32)> = data
                .frames
                .iter()
                .map(|frame| {
                    let name = sprites.sprite_name(frame.sprite).expect("an interned name");
                    (name.to_owned(), frame.duration_ms)
                })
                .collect();
            let sheet: Vec<(String, u32)> = (0..count).map(|n| (format!("{id}_{n}"), ms)).collect();
            assert_eq!(
                shown, sheet,
                "{id} shows its sheet's frames in order, {ms} ms each"
            );
            clips.insert(id);
        }
    }
    let family: BTreeSet<String> = manifest
        .animations
        .keys()
        .filter(|id| id.starts_with("iso_"))
        .cloned()
        .collect();
    assert_eq!(family, clips, "the family's animations: one a sheet");
}

/// A PNG as RGBA bytes, by the minimal reader `seams_regression` carries
/// too, so the suite needs no image crate of its own: 8-bit RGBA without
/// interlace, as `tools/generate.py` writes; zlib's stored, fixed and
/// dynamic blocks (RFC 1950, RFC 1951) and the five scanline filters.
struct Rgba {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Rgba {
    fn read(path: &Path) -> Self {
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(
            &bytes[..8],
            b"\x89PNG\r\n\x1a\n",
            "{}: a PNG",
            path.display()
        );
        let be = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
        let (mut at, mut width, mut height, mut packed) = (8, 0, 0, Vec::new());
        while at + 8 <= bytes.len() {
            let len = be(at);
            let data = &bytes[at + 8..at + 8 + len];
            match &bytes[at + 4..at + 8] {
                b"IHDR" => {
                    (width, height) = (be(at + 8), be(at + 12));
                    assert_eq!(data[8..13], [8, 6, 0, 0, 0], "8-bit RGBA, no interlace");
                }
                b"IDAT" => packed.extend_from_slice(data),
                _ => {}
            }
            at += 12 + len;
        }
        // Past zlib's two-byte header; its checksum is not read.
        let raw = inflate(&packed[2..]);
        let stride = width * 4;
        assert_eq!(raw.len(), (stride + 1) * height, "one filtered line a row");
        let mut pixels = vec![0u8; stride * height];
        for y in 0..height {
            let filter = raw[y * (stride + 1)];
            for x in 0..stride {
                let left = if x >= 4 {
                    pixels[y * stride + x - 4]
                } else {
                    0
                };
                let up = if y > 0 {
                    pixels[(y - 1) * stride + x]
                } else {
                    0
                };
                let corner = if x >= 4 && y > 0 {
                    pixels[(y - 1) * stride + x - 4]
                } else {
                    0
                };
                let predicted = match filter {
                    0 => 0,
                    1 => left,
                    2 => up,
                    3 => u8::midpoint(left, up),
                    4 => paeth(left, up, corner),
                    other => panic!("scanline filter {other}"),
                };
                pixels[y * stride + x] = raw[y * (stride + 1) + 1 + x].wrapping_add(predicted);
            }
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    fn alpha(&self, x: i32, y: i32) -> u8 {
        self.pixels[(y as usize * self.width + x as usize) * 4 + 3]
    }
}

fn paeth(left: u8, up: u8, corner: u8) -> u8 {
    let p = i16::from(left) + i16::from(up) - i16::from(corner);
    let (to_left, to_up, to_corner) = (
        (p - i16::from(left)).abs(),
        (p - i16::from(up)).abs(),
        (p - i16::from(corner)).abs(),
    );
    if to_left <= to_up && to_left <= to_corner {
        left
    } else if to_up <= to_corner {
        up
    } else {
        corner
    }
}

/// A deflate stream's bits, least significant first.
struct Bits<'a> {
    data: &'a [u8],
    at: usize,
    bit: u32,
}

impl Bits<'_> {
    fn take(&mut self, count: u32) -> usize {
        let mut value = 0;
        for i in 0..count {
            value |= usize::from(self.data[self.at] >> self.bit & 1) << i;
            self.bit += 1;
            if self.bit == 8 {
                (self.at, self.bit) = (self.at + 1, 0);
            }
        }
        value
    }
}

/// A canonical Huffman code: how many codes of each length, and the symbols
/// in code order.
struct Huffman {
    counts: [usize; 16],
    symbols: Vec<usize>,
}

impl Huffman {
    fn new(lengths: &[u8]) -> Self {
        let mut counts = [0; 16];
        for &length in lengths {
            counts[usize::from(length)] += 1;
        }
        counts[0] = 0;
        let mut next = [0; 16];
        for length in 1..16 {
            next[length] = next[length - 1] + counts[length - 1];
        }
        let mut symbols = vec![0; lengths.len()];
        for (symbol, &length) in lengths.iter().enumerate() {
            if length != 0 {
                symbols[next[usize::from(length)]] = symbol;
                next[usize::from(length)] += 1;
            }
        }
        Self { counts, symbols }
    }

    fn decode(&self, bits: &mut Bits<'_>) -> usize {
        let (mut code, mut first, mut index) = (0, 0, 0);
        for length in 1..16 {
            code |= bits.take(1);
            let count = self.counts[length];
            if code < first + count {
                return self.symbols[index + code - first];
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        panic!("no Huffman code");
    }
}

/// A raw deflate stream's bytes.
fn inflate(data: &[u8]) -> Vec<u8> {
    const LENGTH_BASE: [usize; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115,
        131, 163, 195, 227, 258,
    ];
    const LENGTH_EXTRA: [u32; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DISTANCE_BASE: [usize; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
        2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DISTANCE_EXTRA: [u32; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12,
        13, 13,
    ];
    /// The order a dynamic block lists its code-length code's lengths in.
    const ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let mut bits = Bits {
        data,
        at: 0,
        bit: 0,
    };
    let mut out = Vec::new();
    loop {
        let last = bits.take(1) == 1;
        let (literals, distances) = match bits.take(2) {
            0 => {
                // Stored: from the next byte, its length, the length's
                // complement and the bytes.
                if bits.bit != 0 {
                    (bits.at, bits.bit) = (bits.at + 1, 0);
                }
                let len = usize::from(u16::from_le_bytes([data[bits.at], data[bits.at + 1]]));
                out.extend_from_slice(&data[bits.at + 4..bits.at + 4 + len]);
                bits.at += 4 + len;
                if last {
                    break;
                }
                continue;
            }
            1 => {
                let mut lengths = [8u8; 288];
                lengths[144..256].fill(9);
                lengths[256..280].fill(7);
                (Huffman::new(&lengths), Huffman::new(&[5; 30]))
            }
            2 => {
                let literals = bits.take(5) + 257;
                let distances = bits.take(5) + 1;
                let mut code_lengths = [0u8; 19];
                for &index in &ORDER[..bits.take(4) + 4] {
                    code_lengths[index] = bits.take(3) as u8;
                }
                let code = Huffman::new(&code_lengths);
                let mut lengths = Vec::with_capacity(literals + distances);
                while lengths.len() < literals + distances {
                    let (length, repeat) = match code.decode(&mut bits) {
                        length @ 0..=15 => (length as u8, 1),
                        16 => (
                            *lengths.last().expect("a length to repeat"),
                            3 + bits.take(2),
                        ),
                        17 => (0, 3 + bits.take(3)),
                        _ => (0, 11 + bits.take(7)),
                    };
                    lengths.extend(std::iter::repeat_n(length, repeat));
                }
                (
                    Huffman::new(&lengths[..literals]),
                    Huffman::new(&lengths[literals..]),
                )
            }
            kind => panic!("deflate block type {kind}"),
        };
        loop {
            let symbol = literals.decode(&mut bits);
            match symbol {
                0..=255 => out.push(symbol as u8),
                256 => break,
                _ => {
                    let length = LENGTH_BASE[symbol - 257] + bits.take(LENGTH_EXTRA[symbol - 257]);
                    let index = distances.decode(&mut bits);
                    let distance = DISTANCE_BASE[index] + bits.take(DISTANCE_EXTRA[index]);
                    let start = out.len() - distance;
                    for i in 0..length {
                        out.push(out[start + i]);
                    }
                }
            }
        }
        if last {
            break;
        }
    }
    out
}
