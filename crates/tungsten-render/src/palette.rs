//! A palette page's texels (`sexton` step 13f): 32-bit words. A word's low
//! bits number a pair, a picture's RGBA with its glow's RGB, and the rest a
//! normal's RGB, in the one set every palette page reads. While a game runs
//! the set is only added to, so a word keeps its meaning. The `fs_palette`
//! entries of `sprite.wgsl`, `lit_sprite.wgsl` and `ui.wgsl` read it. Nothing
//! here needs a device: `sprite.rs` holds the set's textures.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// A word's low bits, which number its pair; the rest number its normal.
pub(crate) const PAIR_BITS: u32 = 13;
/// The palettes' sizes in texels, the pairs' two and the normals'. Number
/// `n` is at `(n % width, n / width)`.
pub(crate) const PALETTE_SIZES: [[u32; 2]; 2] = [[128, 64], [1024, 512]];

/// The fragment entries that draw a palette page, a batch's and a solid one's.
pub(crate) const PALETTE_ENTRIES: [&str; 2] = ["fs_palette", "fs_palette_solid"];

/// Whether `wgsl`, shader `name` as a game has it, can draw a palette page.
/// A file without the entries leaves those pages the pipelines they have,
/// the engine's own where no file before it had them.
pub(crate) fn has_palette_entries(name: &str, wgsl: &str) -> bool {
    let module = wgpu::naga::front::wgsl::parse_str(wgsl).unwrap_or_default();
    let has = |entry: &str| module.entry_points.iter().any(|one| one.name == entry);
    let missing = PALETTE_ENTRIES.iter().find(|entry| !has(entry));
    if let Some(entry) = missing {
        log::warn!("shader '{name}' has no `{entry}`: palette pages keep the engine's");
    }
    missing.is_none()
}

/// The pairs and the normals that the palette pages' words number. Pair 0
/// is kept for the clear texel: word 0 is every texel of alpha 0, which
/// draws nothing whatever its other channels hold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PagePalettes {
    /// The pairs, a picture's RGBA under its glow's RGB, and the normals.
    numbers: [Numbers; 2],
    room: [usize; 2],
}

/// Values in the order they came, and each one's place among them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Numbers {
    values: Vec<u64>,
    places: HashMap<u64, u32, BuildHasherDefault<Mix>>,
}

impl Numbers {
    fn add(&mut self, value: u64) -> u32 {
        let place = self.values.len() as u32;
        self.values.push(value);
        self.places.insert(value, place);
        place
    }
}

/// What a picture brings that the set lacks, and the last value looked up,
/// since a texel's is often the one before it's.
#[derive(Default)]
struct Lacked {
    new: Numbers,
    last: Option<(u64, u32)>,
}

/// One multiplication. A start looks up a value or two a texel, and by the
/// standard hash its packing takes twice as long.
#[derive(Debug, Clone, Default)]
struct Mix(u64);

impl Hasher for Mix {
    fn write(&mut self, _: &[u8]) {
        unreachable!("a palette's value is one u64")
    }

    fn write_u64(&mut self, value: u64) {
        let mixed = value.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = mixed ^ (mixed >> 32);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

impl Default for PagePalettes {
    /// A set with all the room the palettes' textures have.
    fn default() -> Self {
        Self::with_room([usize::MAX; 2])
    }
}

impl PagePalettes {
    /// A set that holds at most `room` pairs, the clear one counted, and
    /// normals, and no more than the palettes' textures do.
    #[must_use]
    pub fn with_room(room: [usize; 2]) -> Self {
        let mut numbers = [Numbers::default(), Numbers::default()];
        numbers[0].add(0);
        let size = |which: usize| PALETTE_SIZES[which].iter().product::<u32>() as usize;
        Self {
            numbers,
            room: [room[0].min(size(0)), room[1].min(size(1))],
        }
    }

    /// How many pairs, the clear one counted, and normals it holds.
    #[must_use]
    pub fn counts(&self) -> [usize; 2] {
        [0, 1].map(|which| self.numbers[which].values.len())
    }

    /// A picture's texels as a palette page holds them, a word each, with
    /// what the set lacks of them added to it. `None`, and nothing added,
    /// for a picture that brings more than there is room for. The maps are
    /// RGBA, of one size; without a `glow` the picture glows nowhere.
    #[inline]
    pub fn pack(&mut self, rgba: &[u8], normal: &[u8], glow: Option<&[u8]>) -> Option<Vec<u8>> {
        let ends = self.counts();
        let (mut words, lacked) = self.pack_ahead(rgba, normal, glow)?;
        self.merge(&mut words, &lacked, ends).then_some(words)
    }

    /// [`Self::pack`] as far as it goes before the picture's turn, while
    /// others may still come into the set: its words, and the pairs and the
    /// normals that the set lacks of it, numbered on from its counts. Once
    /// it is the picture's turn [`Self::merge`] does the rest. `None` for a
    /// picture that has no room then either: a value another adds first
    /// takes the room it spares this one.
    // Inline, as `number` and `merge` are: a development build optimizes the
    // loader's crate and not this one, and packs in a third of the time there.
    #[inline]
    #[must_use]
    pub fn pack_ahead(
        &self,
        rgba: &[u8],
        normal: &[u8],
        glow: Option<&[u8]>,
    ) -> Option<(Vec<u8>, [Vec<u64>; 2])> {
        let texels = |map: &[u8], at: usize| {
            let texel = map.as_chunks::<4>().0[at];
            u64::from(u32::from_le_bytes(texel))
        };
        let rgb = |map: &[u8], at: usize| texels(map, at) & 0xff_ffff;
        let (mut pairs, mut normals) = (Lacked::default(), Lacked::default());
        let mut words = vec![0; rgba.len()];
        for (at, word) in words.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let color = texels(rgba, at);
            if color >> 24 == 0 {
                continue;
            }
            let glow = glow.map_or(0, |glow| rgb(glow, at));
            let pair = self.number(0, color | glow << 32, &mut pairs)?;
            let normal = self.number(1, rgb(normal, at), &mut normals)?;
            *word = (pair | normal << PAIR_BITS).to_le_bytes();
        }
        Some((words, [pairs.new.values, normals.new.values]))
    }

    /// Ends what [`Self::pack_ahead`] began when the set's counts were
    /// `ends`: adds what it still lacks of the picture, and turns the
    /// numbers in `words` that are not what [`Self::pack`] would give now.
    /// False, and nothing changed, when there is no room for it.
    #[inline]
    pub fn merge(&mut self, words: &mut [u8], lacked: &[Vec<u64>; 2], ends: [usize; 2]) -> bool {
        let fits = (0..2).all(|which| {
            let set = &self.numbers[which];
            let held = |value: &&u64| set.places.contains_key(*value);
            let new = lacked[which].len() - lacked[which].iter().filter(held).count();
            new == 0 || set.values.len() + new <= self.room[which]
        });
        if !fits {
            return false;
        }
        let places = [0, 1].map(|which| {
            let set = &mut self.numbers[which];
            let place = |&value: &u64| match set.places.get(&value) {
                Some(&place) => place,
                None => set.add(value),
            };
            lacked[which].iter().map(place).collect::<Vec<_>>()
        });
        // In a set that is as it was each has the number it was given.
        let as_given = |which: usize| {
            let mut places = places[which].iter().zip(ends[which]..);
            places.all(|(&place, given)| place as usize == given)
        };
        if as_given(0) && as_given(1) {
            return true;
        }
        let place = |which: usize, number: u32| {
            let new = number.checked_sub(ends[which] as u32);
            new.map_or(number, |new| places[which][new as usize])
        };
        for bytes in words.as_chunks_mut::<4>().0 {
            let word = u32::from_le_bytes(*bytes);
            // Word 0 is the clear texel's: it numbers no pair and no normal.
            if word != 0 {
                let pair = place(0, word & ((1 << PAIR_BITS) - 1));
                let normal = place(1, word >> PAIR_BITS);
                *bytes = (pair | normal << PAIR_BITS).to_le_bytes();
            }
        }
        true
    }

    /// The number of `value` in the set, or past its end in what the picture
    /// `lacked`, where it is put if it is new. `None` past the room.
    #[inline]
    fn number(&self, which: usize, value: u64, lacked: &mut Lacked) -> Option<u32> {
        if let Some((last, number)) = lacked.last
            && last == value
        {
            return Some(number);
        }
        let set = &self.numbers[which];
        let end = set.values.len() as u32;
        let number = match (set.places.get(&value), lacked.new.places.get(&value)) {
            (Some(&place), _) => place,
            (None, Some(&place)) => end + place,
            (None, None) => {
                if set.values.len() + lacked.new.values.len() >= self.room[which] {
                    return None;
                }
                end + lacked.new.add(value)
            }
        };
        lacked.last = Some((value, number));
        Some(number)
    }

    /// What `word` stands for, as the shaders read it: the picture's texel,
    /// its normal and its glow, RGBA each, the last two at an alpha of 0.
    #[must_use]
    pub fn texel(&self, word: [u8; 4]) -> [[u8; 4]; 3] {
        let word = u32::from_le_bytes(word);
        let value = |which: usize, number: u32| {
            let values = &self.numbers[which].values;
            values.get(number as usize).copied().unwrap_or_default()
        };
        let pair = value(0, word & ((1 << PAIR_BITS) - 1));
        let normal = value(1, word >> PAIR_BITS);
        [pair, normal, pair >> 32].map(|texel| (texel as u32).to_le_bytes())
    }

    /// The rows of each palette's texture, the pairs' colors, their glows
    /// and the normals, that hold the numbers from `from` on: the first
    /// row's place and their texels.
    pub(crate) fn rows(&self, from: [usize; 2]) -> [(u32, Vec<u8>); 3] {
        [(0, 0), (0, 32), (1, 0)].map(|(which, shift)| {
            let width = PALETTE_SIZES[which][0] as usize;
            let row = from[which] / width;
            let values = &self.numbers[which].values[row * width..];
            let texels = values.iter().map(|value| (value >> shift) as u32);
            let mut rows: Vec<u8> = texels.flat_map(u32::to_le_bytes).collect();
            rows.resize(rows.len().next_multiple_of(4 * width), 0);
            (row as u32, rows)
        })
    }
}

#[cfg(test)]
#[path = "tests/palette.rs"]
mod tests;
