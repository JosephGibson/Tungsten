use super::*;
use tungsten_core::assets::ResolvedManifest;
use tungsten_core::rng::Pcg32;
use wgpu::naga;

use crate::LIT_SPRITE_SHADER_SOURCE;
use crate::sprite::{PAGE_ENTRIES, PALETTE_BINDINGS, SPRITE_SHADER_SOURCE};

const UI_SHADER_SOURCE: &str = include_str!("../ui.wgsl");

/// A texel of a picture, of its normal map and of its glow.
type Texel = [[u8; 4]; 3];

/// The `n`th of 2^24 RGB values, each once.
fn scattered(n: u32) -> [u8; 3] {
    let [r, g, b, _] = (n.wrapping_mul(0x009E_3779)).to_le_bytes();
    [r, g, b]
}

/// A texel of pair `pair` and normal `normal`, each number a value of its
/// own. Two pairs in a row share a color and differ in their glow alone.
fn texel(pair: u32, normal: u32) -> Texel {
    let with = |[red, green, blue]: [u8; 3], alpha: u8| [red, green, blue, alpha];
    [
        with(scattered(pair / 2), 1 + (pair / 2 % 255) as u8),
        with(scattered(normal), 255),
        with(scattered(pair), 255),
    ]
}

/// `texels` as a picture, its normal map and its glow.
fn maps(texels: &[Texel]) -> [Vec<u8>; 3] {
    [0, 1, 2].map(|which| texels.iter().flat_map(|texel| texel[which]).collect())
}

fn packed(set: &mut PagePalettes, texels: &[Texel]) -> Option<Vec<[u8; 4]>> {
    let [picture, normal, glow] = maps(texels);
    let words = set.pack(&picture, &normal, Some(&glow))?;
    assert_eq!(words.len(), 4 * texels.len());
    Some(words.as_chunks::<4>().0.to_vec())
}

/// What a texel reads back as: its maps have no alpha left.
fn kept([picture, normal, glow]: Texel) -> Texel {
    let rgb = |[r, g, b, _]: [u8; 4]| [r, g, b, 0];
    [picture, rgb(normal), rgb(glow)]
}

/// The pair's number and the normal's.
fn numbers(word: [u8; 4]) -> (u32, u32) {
    let word = u32::from_le_bytes(word);
    (word & 0x1fff, word >> 13)
}

#[test]
fn a_word_reads_back_its_picture_its_glow_and_its_normal() {
    let mut set = PagePalettes::default();
    // Every number there is, each once: a pair a texel until they run out.
    let (pairs, normals) = (8191, 524_288);
    let all: Vec<Texel> = (0..normals).map(|n| texel(n % pairs, n)).collect();
    let words = packed(&mut set, &all).expect("it fits to the last");
    assert_eq!(numbers(words[0]), (1, 0), "pair 0 is the clear texel's");
    assert_eq!(numbers(words[8190]), (8191, 8190));
    assert_eq!(numbers(words[normals as usize - 1]).1, 524_287);
    assert_eq!(set.counts(), [8192, 524_288]);
    for (word, &texel) in words.iter().zip(&all) {
        assert_eq!(set.texel(*word), kept(texel));
    }

    // Any of them in any order, and among them clear texels of any color.
    let mut rng = Pcg32::seeded(0x13F);
    let seeded: Vec<Texel> = (0..100_000)
        .map(|_| {
            let mut texel = texel(rng.next_u32() % pairs, rng.next_u32() % normals);
            if rng.next_u32().is_multiple_of(8) {
                texel[0][3] = 0;
            }
            texel
        })
        .collect();
    let words = packed(&mut set, &seeded).expect("the set has them all");
    for (word, &texel) in words.iter().zip(&seeded) {
        if texel[0][3] == 0 {
            assert_eq!(*word, [0; 4], "{texel:?}");
        } else {
            assert_eq!(set.texel(*word), kept(texel));
        }
    }
    assert_eq!(set.counts(), [8192, 524_288], "nothing was added twice");

    // A picture with no glow is the one whose glow is black.
    let [picture, normal, _] = texel(3, 4);
    let mut set = PagePalettes::default();
    let dark = set.pack(&picture, &normal, None).expect("it fits");
    assert_eq!(Some(dark), set.pack(&picture, &normal, Some(&[0; 4])));
}

#[test]
fn a_picture_past_the_room_changes_nothing() {
    // Two pairs beside the clear one, and two normals.
    let mut set = PagePalettes::with_room([3, 2]);
    let first = packed(&mut set, &[texel(0, 0), texel(1, 0)]).expect("it fits");
    let before = set.clone();
    // A pair too many behind a normal that would fit, and the other way.
    assert_eq!(packed(&mut set, &[texel(0, 1), texel(2, 1)]), None);
    assert_eq!(packed(&mut set, &[texel(0, 1), texel(1, 2)]), None);
    assert_eq!(set, before);
    // What the set has packs as it did, and what fits takes the next number.
    assert_eq!(
        packed(&mut set, &[texel(0, 0), texel(1, 0)]).as_ref(),
        Some(&first)
    );
    let last = packed(&mut set, &[texel(1, 1)]).expect("the last normal fits");
    assert_eq!(numbers(last[0]), (2, 1));
    // With no room at all nothing fits.
    for none in [[0, 1], [2, 0]] {
        let mut set = PagePalettes::with_room(none);
        assert_eq!(packed(&mut set, &[texel(0, 0)]), None, "{none:?}");
    }
    // No room asks for more numbers than a word holds.
    let mut set = PagePalettes::with_room([usize::MAX; 2]);
    let many = |pairs: u32| -> Vec<Texel> { (0..pairs).map(|n| texel(n, 0)).collect() };
    assert_eq!(packed(&mut set, &many(8192)), None);
    assert!(packed(&mut set, &many(8191)).is_some());
}

/// Packs `pictures` in turn and, beside that, ahead of their turns against
/// the set as it stands and then merged in order: both give each the same
/// words, or refuse it, and leave the same set. Which were refused.
fn merged_as_packed(set: &mut PagePalettes, pictures: &[Vec<Texel>]) -> Vec<bool> {
    let ahead = |picture: &Vec<Texel>| {
        let [rgba, normal, glow] = maps(picture);
        set.pack_ahead(&rgba, &normal, Some(&glow))
    };
    let (ahead, ends): (Vec<_>, _) = (pictures.iter().map(ahead).collect(), set.counts());
    let mut serial = set.clone();
    let mut refused = Vec::new();
    for (at, (picture, ahead)) in pictures.iter().zip(ahead).enumerate() {
        let words = ahead.and_then(|(mut words, lacked)| {
            let merged = set.merge(&mut words, &lacked, ends);
            merged.then(|| words.as_chunks::<4>().0.to_vec())
        });
        assert_eq!(words, packed(&mut serial, picture), "picture {at}");
        assert_eq!(*set, serial, "after picture {at}");
        refused.push(words.is_none());
    }
    refused
}

#[test]
fn palettes_merged_in_order_are_the_serial_ones() {
    // Pictures whose values come again in the ones after them, clear texels
    // among them, in batches of several lengths, with room for them all and
    // with room for some.
    let mut rng = Pcg32::seeded(0x13F);
    let mut seeded = |texels: u32| -> Vec<Texel> {
        let texels = (0..texels).map(|_| {
            let mut texel = texel(rng.next_u32() % 400, rng.next_u32() % 500);
            if rng.next_u32().is_multiple_of(8) {
                texel[0][3] = 0;
            }
            texel
        });
        texels.collect()
    };
    let pictures: Vec<Vec<Texel>> = (0..48).map(|at| seeded(1 + at % 40)).collect();
    let all = usize::MAX;
    for (room, some_refused) in [
        ([all, all], false),
        ([150, all], true),
        ([all, 150], true),
        ([150, 150], true),
    ] {
        for batch in [1, 2, 7, 48] {
            let mut set = PagePalettes::with_room(room);
            let refused: Vec<bool> = pictures
                .chunks(batch)
                .flat_map(|pictures| merged_as_packed(&mut set, pictures))
                .collect();
            let case = format!("{batch} at a time in {room:?}");
            assert_eq!(refused.contains(&true), some_refused, "{case}");
            assert!(refused.contains(&false), "{case}");
        }
    }

    // Two pictures after one last place, a pair's and then a normal's: the
    // first takes it, and the second fits if that is what it brings too. A
    // clear one and one the set has all of fit whatever is left.
    let clear = vec![[[7, 7, 7, 0], [9; 4], [9; 4]]];
    for (room, first, second) in [
        ([3, all], texel(1, 0), texel(2, 0)),
        ([all, 2], texel(0, 1), texel(0, 2)),
    ] {
        let known = vec![texel(0, 0)];
        for (then, refused) in [(second, true), (first, false)] {
            let mut set = PagePalettes::with_room(room);
            packed(&mut set, &known).expect("it fits");
            let pictures = [vec![first], vec![then], clear.clone(), known.clone()];
            let expected = [false, refused, false, false];
            assert_eq!(merged_as_packed(&mut set, &pictures), expected, "{room:?}");
        }
    }
    let mut none = PagePalettes::with_room([0, 0]);
    assert_eq!(
        merged_as_packed(&mut none, &[vec![texel(0, 0)], clear]),
        [true, false]
    );
}

/// A word read as the three files read it, by the lines that
/// `the_shaders_read_a_word_as_it_is_written` holds them to, from the
/// palettes' textures as `rows` fills them.
fn shaded(word: [u8; 4], [colors, glows, normals]: &[(u32, Vec<u8>); 3]) -> Texel {
    let b = word.map(|byte| (f32::from(byte) / 255.0 * 255.0).round() as u32);
    let c = b[0] | ((b[1] & 31) << 8);
    let n = (b[1] >> 5) | (b[2] << 3) | (b[3] << 11);
    let load = |(first, rows): &(u32, Vec<u8>), width: u32, [x, y]: [u32; 2]| {
        let at = ((y - first) * width + x) as usize;
        rows.as_chunks::<4>().0[at]
    };
    [
        load(colors, 128, [c & 127, c >> 7]),
        load(normals, 1024, [n & 1023, n >> 10]),
        load(glows, 128, [c & 127, c >> 7]),
    ]
}

#[test]
fn the_shaders_read_a_word_as_it_is_written() {
    let pair = [
        "let c = b.x | ((b.y & 31u) << 8u);",
        "textureLoad(t_colors, vec2<u32>(c & 127u, c >> 7u), 0);",
    ];
    let maps = [
        "let n = (b.y >> 5u) | (b.z << 3u) | (b.w << 11u);",
        "textureLoad(t_glows, vec2<u32>(c & 127u, c >> 7u), 0);",
        "textureLoad(t_normals, vec2<u32>(n & 1023u, n >> 10u), 0);",
    ];
    for (file, source, byte, maps) in [
        ("sprite", SPRITE_SHADER_SOURCE, "s_page, uv", &maps[..0]),
        ("ui", UI_SHADER_SOURCE, "s_page, in.uv", &maps[..0]),
        ("lit_sprite", LIT_SPRITE_SHADER_SOURCE, "s_lit, uv", &maps),
    ] {
        let byte = format!("let b = vec4<u32>(round(textureSample(t_page, {byte}) * 255.0));");
        for line in pair.iter().chain(maps).copied().chain([byte.as_str()]) {
            assert!(
                source.lines().any(|read| read.ends_with(line)),
                "{file}.wgsl no longer reads `{line}`: update `shaded` to match"
            );
        }
    }

    // A set whose numbers reach past a row of each palette, written in two
    // parts as a load writes it: the second from the row it goes on in.
    let mut set = PagePalettes::default();
    let texels: Vec<Texel> = (0..5000).map(|n| texel(n, n)).collect();
    let mut words = packed(&mut set, &texels[..1500]).expect("it fits");
    let from = set.counts();
    words.extend(packed(&mut set, &texels[1500..]).expect("it fits"));
    let (all, more) = (set.rows([0, 0]), set.rows(from));
    for (word, &texel) in words.iter().zip(&texels) {
        assert_eq!(shaded(*word, &all), kept(texel));
    }
    for (word, &texel) in words.iter().zip(&texels).skip(1500) {
        assert_eq!(shaded(*word, &more), kept(texel));
    }
    assert_eq!(more.map(|(first, _)| first), [11, 11, 1]);
    assert!(
        set.rows(set.counts())
            .iter()
            .all(|(_, rows)| rows.len() <= 4096)
    );
}

/// The bindings of group 1 that fragment entry `name` of `source` reads, and
/// what each is.
fn reads(source: &str, name: &str) -> Vec<(u32, &'static str)> {
    use naga::valid::{Capabilities, ValidationFlags, Validator};
    let module = naga::front::wgsl::parse_str(source).expect("the file parses");
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .expect("the file is valid");
    let entry =
        |entry: &naga::EntryPoint| entry.name == name && entry.stage == naga::ShaderStage::Fragment;
    let index = module.entry_points.iter().position(entry);
    let uses = info.get_entry_point(index.unwrap_or_else(|| panic!("no entry `{name}`")));
    let mut reads = Vec::new();
    for (handle, variable) in module.global_variables.iter() {
        let Some(binding) = &variable.binding else {
            continue;
        };
        if binding.group == 1 && !uses[handle].is_empty() {
            let kind = match module.types[variable.ty].inner {
                naga::TypeInner::Sampler { comparison: false } => "sampler",
                naga::TypeInner::Image {
                    dim: naga::ImageDimension::D2,
                    arrayed: false,
                    class:
                        naga::ImageClass::Sampled {
                            kind: naga::ScalarKind::Float,
                            multi: false,
                        },
                } => "texture",
                _ => "something else",
            };
            reads.push((binding.binding, kind));
        }
    }
    reads.sort_unstable();
    reads
}

#[test]
fn every_palette_entry_binds_its_layout() {
    let layout = PALETTE_BINDINGS.map(|entry| {
        let kind = match entry.ty {
            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering) => "sampler",
            wgpu::BindingType::Texture { .. } => "texture",
            _ => "something else",
        };
        assert_eq!(entry.visibility, wgpu::ShaderStages::FRAGMENT);
        (entry.binding, kind)
    });
    let [tested, solid] = PALETTE_ENTRIES;
    for entry in [tested, solid] {
        // A batch that is not lit reads the sampler, the page and the colors.
        assert_eq!(reads(SPRITE_SHADER_SOURCE, entry), layout[..3]);
        assert_eq!(reads(LIT_SPRITE_SHADER_SOURCE, entry), layout);
    }
    assert_eq!(reads(UI_SHADER_SOURCE, tested), layout[..3]);
    // The entries beside them read none of the page or the palettes.
    for entry in PAGE_ENTRIES {
        let page = |&(binding, _): &(u32, &str)| binding >= layout[1].0;
        assert!(!reads(SPRITE_SHADER_SOURCE, entry).iter().any(page));
        assert!(!reads(LIT_SPRITE_SHADER_SOURCE, entry).iter().any(page));
    }
}

#[test]
fn a_file_draws_a_palette_page_when_it_has_both_entries() {
    // The engine's two, as its manifest lists them.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let manifest = ResolvedManifest::load(root.join("manifest.json")).unwrap();
    for (name, source) in [
        ("sprite", SPRITE_SHADER_SOURCE),
        ("lit_sprite", LIT_SPRITE_SHADER_SOURCE),
    ] {
        assert!(manifest.shaders.contains_key(name), "{name}");
        assert!(has_palette_entries(name, source), "{name}");
        // A game's own that lacks one, or has both in a comment alone.
        let mut noted = source.to_string();
        for entry in PALETTE_ENTRIES {
            let first = format!("fn {entry}(");
            let without = source.replace(&first, "fn fs_other(");
            assert!(!has_palette_entries(name, &without), "{name}: {entry}");
            let start = noted.find(&format!("@fragment\n{first}")).unwrap();
            let end = start + noted[start..].find("\n}").unwrap() + 2;
            let lines = format!("// {}", noted[start..end].replace('\n', "\n// "));
            noted.replace_range(start..end, &lines);
        }
        assert!(
            !reads(&noted, "fs_main").is_empty(),
            "{name} is whole without"
        );
        assert!(!has_palette_entries(name, &noted), "{name}");
    }
}
