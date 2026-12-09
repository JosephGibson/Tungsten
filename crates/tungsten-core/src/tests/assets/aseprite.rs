use super::*;

#[path = "aseprite_writer.rs"]
mod writer;

use writer::{Ase, Cel, CelData, Frame, Layer, Slice, SliceKey, Tag};

/// `count` pixels of `rgba`.
fn fill(count: usize, rgba: [u8; 4]) -> Vec<u8> {
    rgba.repeat(count)
}

/// The pixel at `(x, y)` of a composed frame `width` wide.
fn pixel(image: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * width + x) * 4) as usize;
    [image[at], image[at + 1], image[at + 2], image[at + 3]]
}

/// A 4 × 4 RGBA file of one layer `base`, one 100 ms frame holding `cels`.
fn one_layer(cels: Vec<Cel>) -> Ase {
    let mut ase = Ase::new(4, 4, 32);
    ase.layers.push(Layer::image("base"));
    ase.frames.push(Frame::new(100, cels));
    ase
}

fn compose(ase: &Ase, frame: usize) -> Vec<u8> {
    let bytes = ase.to_bytes();
    let file = parse(&bytes).unwrap();
    file.compose(frame).unwrap()
}

/// The error parsing `ase` gives, composing every frame of a file that
/// parses.
fn error(ase: &Ase) -> AsepriteError {
    let bytes = ase.to_bytes();
    match parse(&bytes) {
        Err(err) => err,
        Ok(file) => (0..file.frame_count())
            .find_map(|frame| file.compose(frame).err())
            .expect("an error"),
    }
}

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const CLEAR: [u8; 4] = [0; 4];

#[test]
fn the_header_frames_and_durations_read() {
    let mut ase = one_layer(vec![Cel::image(0, 0, 0, 1, 1, RED.to_vec())]);
    ase.frames.push(Frame::new(0, Vec::new()));
    ase.speed = 70;
    let bytes = ase.to_bytes();
    let file = parse(&bytes).unwrap();
    assert_eq!((file.width(), file.height()), (4, 4));
    assert_eq!(file.frame_count(), 2);
    // A frame's own duration, else the header's speed.
    assert_eq!(file.durations(), [100, 70]);
    assert!(file.tags().is_empty() && file.slices().is_empty());
}

#[test]
fn rgba_cels_draw_at_their_place_clipped_to_the_canvas() {
    let one = one_layer(vec![Cel::image(0, 1, 1, 2, 2, fill(4, RED))]);
    let image = compose(&one, 0);
    assert_eq!(image.len(), 4 * 4 * 4);
    for (x, y) in [(1, 1), (2, 1), (1, 2), (2, 2)] {
        assert_eq!(pixel(&image, 4, x, y), RED);
    }
    for (x, y) in [(0, 0), (3, 3), (0, 1), (3, 2)] {
        assert_eq!(pixel(&image, 4, x, y), CLEAR);
    }
    // A cel over the canvas's corner draws its part inside; a second cel
    // on the same layer replaces the first, one cel a layer a frame.
    let ase = one_layer(vec![
        Cel::image(0, 1, 1, 2, 2, fill(4, RED)),
        Cel::image(0, -1, 3, 2, 2, fill(4, BLUE)),
    ]);
    let image = compose(&ase, 0);
    assert_eq!(
        pixel(&image, 4, 0, 3),
        BLUE,
        "clipped at the left and bottom"
    );
    assert_eq!(pixel(&image, 4, 1, 3), CLEAR);
    assert_eq!(pixel(&image, 4, 1, 1), CLEAR, "the first cel was replaced");
}

#[test]
fn grayscale_reads_as_its_value_on_every_channel() {
    let mut ase = Ase::new(2, 1, 16);
    ase.layers.push(Layer::image("grey"));
    ase.frames.push(Frame::new(
        100,
        vec![Cel::image(0, 0, 0, 2, 1, vec![100, 255, 50, 128])],
    ));
    let image = compose(&ase, 0);
    assert_eq!(pixel(&image, 2, 0, 0), [100, 100, 100, 255]);
    assert_eq!(pixel(&image, 2, 1, 0), [50, 50, 50, 128]);
}

#[test]
fn indexed_reads_through_the_palette_the_transparent_index_clear_but_on_the_background() {
    let mut ase = Ase::new(3, 1, 8);
    ase.transparent = 0;
    ase.palette = Some(vec![[9, 9, 9, 255], RED, [0, 255, 0, 128]]);
    ase.layers.push(Layer::image("bg").with_flags(8));
    ase.layers.push(Layer::image("top"));
    ase.frames.push(Frame::new(
        100,
        vec![
            Cel::image(0, 0, 0, 2, 1, vec![0, 1]),
            Cel::image(1, 0, 0, 3, 1, vec![0, 2, 0]),
        ],
    ));
    let image = compose(&ase, 0);
    // The background draws index 0; the layer above leaves it.
    assert_eq!(pixel(&image, 3, 0, 0), [9, 9, 9, 255]);
    // Half-clear green over red: Aseprite's integer over.
    assert_eq!(pixel(&image, 3, 1, 0), [127, 128, 0, 255]);
    assert_eq!(
        pixel(&image, 3, 1, 0),
        blend_normal(RED, [0, 255, 0, 128], 255)
    );
    // Index 0 on a layer that is not the background is clear.
    assert_eq!(pixel(&image, 3, 2, 0), CLEAR);
}

#[test]
fn old_palettes_read_their_six_bit_values_and_the_new_chunk_wins() {
    let indexed = |old: Option<(u16, Vec<[u8; 3]>)>, new: Option<Vec<[u8; 4]>>| {
        let mut ase = Ase::new(1, 1, 8);
        ase.transparent = 5;
        ase.old_palette = old;
        ase.palette = new;
        ase.layers.push(Layer::image("ink"));
        ase.frames
            .push(Frame::new(100, vec![Cel::image(0, 0, 0, 1, 1, vec![0])]));
        pixel(&compose(&ase, 0), 1, 0, 0)
    };
    assert_eq!(
        indexed(Some((0x0004, vec![[1, 2, 3]])), None),
        [1, 2, 3, 255]
    );
    // 6-bit values scale as v << 2 | v >> 4: 63 to 255, 32 to 130.
    assert_eq!(
        indexed(Some((0x0011, vec![[63, 0, 32]])), None),
        [255, 0, 130, 255]
    );
    assert_eq!(
        indexed(Some((0x0004, vec![[1, 2, 3]])), Some(vec![[9, 8, 7, 6]])),
        [9, 8, 7, 6]
    );
    // An old chunk after the new one is ignored.
    let mut ase = Ase::new(1, 1, 8);
    ase.transparent = 5;
    ase.palette = Some(vec![[9, 8, 7, 255]]);
    ase.layers.push(Layer::image("ink"));
    let mut frame = Frame::new(100, vec![Cel::image(0, 0, 0, 1, 1, vec![0])]);
    frame.chunks.push((0x0004, vec![1, 0, 0, 1, 50, 50, 50]));
    ase.frames.push(frame);
    assert_eq!(pixel(&compose(&ase, 0), 1, 0, 0), [9, 8, 7, 255]);
}

/// A palette chunk's body setting entries from `first`.
fn palette_chunk(first: u32, entries: &[[u8; 4]]) -> Vec<u8> {
    let mut body = Vec::new();
    let last = first + entries.len() as u32 - 1;
    body.extend_from_slice(&(last + 1).to_le_bytes());
    body.extend_from_slice(&first.to_le_bytes());
    body.extend_from_slice(&last.to_le_bytes());
    body.extend_from_slice(&[0; 8]);
    for rgba in entries {
        body.extend_from_slice(&[0, 0]);
        body.extend_from_slice(rgba);
    }
    body
}

#[test]
fn a_palette_a_later_frame_changes_holds_from_that_frame() {
    let mut ase = Ase::new(1, 1, 8);
    ase.transparent = 9;
    ase.palette = Some(vec![RED]);
    ase.layers.push(Layer::image("ink"));
    ase.frames
        .push(Frame::new(100, vec![Cel::image(0, 0, 0, 1, 1, vec![0])]));
    let mut second = Frame::new(100, vec![Cel::linked(0, 0, 0, 0)]);
    second.chunks.push((0x2019, palette_chunk(0, &[BLUE])));
    ase.frames.push(second);
    ase.frames
        .push(Frame::new(100, vec![Cel::linked(0, 0, 0, 0)]));
    assert_eq!(pixel(&compose(&ase, 0), 1, 0, 0), RED);
    assert_eq!(pixel(&compose(&ase, 1), 1, 0, 0), BLUE);
    assert_eq!(pixel(&compose(&ase, 2), 1, 0, 0), BLUE);
}

#[test]
fn a_palette_chunk_resizes_the_palette_as_aseprite_does() {
    let mut ase = Ase::new(2, 1, 8);
    ase.transparent = 9;
    ase.palette = Some(vec![RED, BLUE]);
    ase.layers.push(Layer::image("ink"));
    ase.frames
        .push(Frame::new(100, vec![Cel::image(0, 0, 0, 2, 1, vec![0, 1])]));
    // Frame 1 cuts the palette to one entry; frame 2 grows it to three,
    // the new entries opaque black.
    let mut cut = Frame::new(100, vec![Cel::linked(0, 0, 0, 0)]);
    cut.chunks.push((0x2019, palette_chunk(0, &[RED])));
    ase.frames.push(cut);
    let mut grown = Frame::new(100, vec![Cel::linked(0, 0, 0, 0)]);
    let mut body = palette_chunk(0, &[BLUE]);
    body[..4].copy_from_slice(&3u32.to_le_bytes());
    grown.chunks.push((0x2019, body));
    ase.frames.push(grown);
    let colours = |frame| {
        let image = compose(&ase, frame);
        [pixel(&image, 2, 0, 0), pixel(&image, 2, 1, 0)]
    };
    assert_eq!(colours(0), [RED, BLUE]);
    assert_eq!(
        colours(1),
        [RED, CLEAR],
        "an index past the palette is clear"
    );
    assert_eq!(colours(2), [BLUE, [0, 0, 0, 255]]);
}

#[test]
fn raw_and_linked_cels_draw_the_linked_at_its_own_place() {
    let mut ase = one_layer(vec![Cel {
        data: CelData::Raw {
            width: 1,
            height: 1,
            pixels: vec![10, 20, 30, 255],
        },
        ..Cel::image(0, 0, 0, 1, 1, Vec::new())
    }]);
    ase.frames
        .push(Frame::new(100, vec![Cel::linked(0, 2, 1, 0)]));
    // A link to a link reads the first cel's pixels.
    ase.frames
        .push(Frame::new(100, vec![Cel::linked(0, 3, 3, 1)]));
    assert_eq!(pixel(&compose(&ase, 0), 4, 0, 0), [10, 20, 30, 255]);
    let linked = compose(&ase, 1);
    assert_eq!(pixel(&linked, 4, 2, 1), [10, 20, 30, 255]);
    assert_eq!(pixel(&linked, 4, 0, 0), CLEAR);
    assert_eq!(pixel(&compose(&ase, 2), 4, 3, 3), [10, 20, 30, 255]);

    // A link to a later frame, or to a frame without a cel on its layer,
    // is malformed on a drawn layer and passes on a hidden one.
    for target in [1, 5] {
        let mut ase = one_layer(vec![Cel::linked(0, 0, 0, target)]);
        ase.frames.push(Frame::new(100, Vec::new()));
        let err = error(&ase);
        assert!(matches!(err, AsepriteError::Malformed { .. }), "{err}");
        assert!(err.to_string().contains("frame 0, layer `base`"), "{err}");
        ase.layers[0] = Layer::image("base").hidden();
        assert!(parse(&ase.to_bytes()).is_ok());
    }
}

#[test]
fn layer_and_cel_opacity_multiply_the_layers_only_when_valid() {
    let src = [200, 100, 50, 255];
    let opaque = |cel_opacity: u8, layer_opacity: u8, flags: u32| {
        let mut ase = Ase::new(1, 1, 32);
        ase.flags = flags;
        ase.layers.push(Layer {
            opacity: layer_opacity,
            ..Layer::image("half")
        });
        ase.frames.push(Frame::new(
            100,
            vec![Cel {
                opacity: cel_opacity,
                ..Cel::image(0, 0, 0, 1, 1, src.to_vec())
            }],
        ));
        pixel(&compose(&ase, 0), 1, 0, 0)[3]
    };
    assert_eq!(opaque(255, 128, 1), 128);
    // 128 × 128 / 255 rounds to 64.
    assert_eq!(opaque(128, 128, 1), 64);
    // Without the header's flag 1 the layer's opacity is not read.
    assert_eq!(opaque(128, 128, 0), 128);
    assert_eq!(opaque(255, 0, 0), 255);
}

#[test]
fn z_index_orders_cels_by_layer_plus_z_ties_by_z() {
    let order = |z_red: i16, z_blue: i16| {
        let mut ase = Ase::new(1, 1, 32);
        ase.layers.push(Layer::image("red"));
        ase.layers.push(Layer::image("blue"));
        ase.frames.push(Frame::new(
            100,
            vec![
                Cel {
                    z: z_red,
                    ..Cel::image(0, 0, 0, 1, 1, RED.to_vec())
                },
                Cel {
                    z: z_blue,
                    ..Cel::image(1, 0, 0, 1, 1, BLUE.to_vec())
                },
            ],
        ));
        pixel(&compose(&ase, 0), 1, 0, 0)
    };
    assert_eq!(order(0, 0), BLUE, "the upper layer draws last");
    assert_eq!(order(2, 0), RED, "red at 0 + 2 passes blue at 1");
    // Red at 0 + 1 ties blue at 1 + 0: the larger z draws last.
    assert_eq!(order(1, 0), RED);
    assert_eq!(order(0, -1), RED, "blue at 1 - 1 ties red, z -1 first");
}

#[test]
fn hidden_layers_hidden_groups_and_reference_layers_are_not_drawn() {
    let mut ase = Ase::new(6, 1, 32);
    ase.layers = vec![
        Layer::group("off").hidden(),
        Layer::image("inside_off").at(1),
        Layer::image("shown"),
        Layer::image("reference").with_flags(64),
        Layer::image("hidden").hidden(),
        Layer::group("outer"),
        Layer::group("inner").at(1).hidden(),
        Layer::image("deep").at(2),
        Layer::image("sibling").at(1),
    ];
    let cels = [1u16, 2, 3, 4, 7, 8]
        .iter()
        .enumerate()
        .map(|(x, &layer)| Cel::image(layer, x as i16, 0, 1, 1, RED.to_vec()))
        .collect();
    ase.frames.push(Frame::new(100, cels));
    let image = compose(&ase, 0);
    let drawn: Vec<bool> = (0..6).map(|x| pixel(&image, 6, x, 0) == RED).collect();
    // inside a hidden group, shown, reference, hidden, inside a hidden
    // group inside a visible one, a visible group's child.
    assert_eq!(drawn, [false, true, false, false, false, true]);
}

#[test]
fn slices_hold_each_key_until_the_next_and_hide_on_a_zero_size_key() {
    let mut ase = one_layer(Vec::new());
    for _ in 0..5 {
        ase.frames.push(Frame::new(100, Vec::new()));
    }
    ase.slices.push(Slice::new(
        "hurt",
        vec![
            SliceKey::new(2, [1, 2, 3, 4]).pivot([1, 3]),
            SliceKey::new(0, [0, 0, 4, 4]).pivot([2, 4]),
            SliceKey::new(4, [0, 0, 0, 4]),
        ],
    ));
    ase.slices.push(Slice::new(
        "patch",
        vec![SliceKey {
            nine: Some([1, 1, 2, 2]),
            ..SliceKey::new(1, [-2, -1, 5, 6])
        }],
    ));
    let bytes = ase.to_bytes();
    let file = parse(&bytes).unwrap();
    let [hurt, patch] = file.slices() else {
        panic!("two slices")
    };
    assert_eq!(hurt.name, "hurt");
    let frames: Vec<u32> = hurt.keys.iter().map(|key| key.frame).collect();
    assert_eq!(frames, [0, 2, 4], "sorted by frame");
    let bounds = |frame: u32| {
        hurt.at(frame).map(|key| {
            (
                [key.x, key.y, key.width as i32, key.height as i32],
                key.pivot,
            )
        })
    };
    assert_eq!(bounds(0), Some(([0, 0, 4, 4], Some([2, 4]))));
    assert_eq!(bounds(1), Some(([0, 0, 4, 4], Some([2, 4]))), "held");
    assert_eq!(bounds(3), Some(([1, 2, 3, 4], Some([1, 3]))));
    assert_eq!(bounds(4), None, "a zero-size key hides it");
    assert_eq!(bounds(5), None, "and keeps it hidden");
    // The 9-patch is read past and dropped; no pivot.
    assert_eq!(patch.at(0), None, "before its first key");
    let key = patch.at(1).unwrap();
    assert_eq!((key.x, key.y, key.width, key.height), (-2, -1, 5, 6));
    assert_eq!(key.pivot, None);
}

#[test]
fn tags_read_each_direction_and_repeat() {
    let mut ase = one_layer(Vec::new());
    for _ in 0..3 {
        ase.frames.push(Frame::new(100, Vec::new()));
    }
    for (direction, name) in ["fwd", "rev", "ping", "pong"].iter().enumerate() {
        ase.tags.push(Tag {
            direction: direction as u8,
            repeat: direction as u16,
            ..Tag::new(name, 1, 3)
        });
    }
    let bytes = ase.to_bytes();
    let file = parse(&bytes).unwrap();
    let read: Vec<(&str, u16, u16, AsepriteDirection, u16)> = file
        .tags()
        .iter()
        .map(|tag| {
            (
                tag.name.as_str(),
                tag.from,
                tag.to,
                tag.direction,
                tag.repeat,
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            ("fwd", 1, 3, AsepriteDirection::Forward, 0),
            ("rev", 1, 3, AsepriteDirection::Reverse, 1),
            ("ping", 1, 3, AsepriteDirection::PingPong, 2),
            ("pong", 1, 3, AsepriteDirection::PingPongReverse, 3),
        ]
    );
    // A direction the spec does not name, a tag past the frames and one
    // running backwards are malformed, each naming the tag.
    for tag in [
        Tag {
            direction: 4,
            ..Tag::new("odd", 0, 1)
        },
        Tag::new("long", 2, 4),
        Tag::new("back", 3, 1),
    ] {
        let mut bad = ase.clone();
        let name = tag.name.clone();
        bad.tags = vec![tag];
        let err = error(&bad);
        assert!(matches!(err, AsepriteError::Malformed { .. }), "{err}");
        assert!(err.to_string().contains(&format!("tag `{name}`")), "{err}");
    }
}

#[test]
fn every_refusal_names_its_place() {
    let refused_with = |ase: &Ase, place: &str| {
        let err = error(ase);
        assert!(matches!(err, AsepriteError::Refused { .. }), "{err}");
        assert!(err.to_string().contains(place), "{place}: {err}");
    };
    // A visible tilemap layer.
    let mut tilemap = one_layer(Vec::new());
    tilemap.layers.push(Layer {
        kind: 2,
        ..Layer::image("tiles")
    });
    refused_with(&tilemap, "layer `tiles`");
    // A hidden one is skipped.
    tilemap.layers[1] = Layer {
        kind: 2,
        ..Layer::image("tiles").hidden()
    };
    assert!(parse(&tilemap.to_bytes()).is_ok());
    // A tilemap cel on a drawn image layer.
    let tile_cel = one_layer(vec![Cel {
        data: CelData::Other(3, vec![1, 0, 1, 0, 32, 0]),
        ..Cel::image(0, 0, 0, 1, 1, Vec::new())
    }]);
    refused_with(&tile_cel, "frame 0, layer `base`");
    // A drawn layer blending Multiply; hidden, it is skipped.
    let mut multiply = one_layer(Vec::new());
    multiply.layers[0].blend = 1;
    refused_with(&multiply, "layer `base`");
    assert!(error(&multiply).to_string().contains("Multiply"));
    multiply.layers[0] = multiply.layers[0].clone().hidden();
    assert!(parse(&multiply.to_bytes()).is_ok());
    // A group not Normal at 255 when the header's flag 2 makes its blend
    // valid; without the flag its blend is not read.
    let mut group = one_layer(Vec::new());
    group.layers.insert(
        0,
        Layer {
            opacity: 128,
            ..Layer::group("set")
        },
    );
    group.layers[1].child_level = 1;
    assert!(parse(&group.to_bytes()).is_ok());
    group.flags |= 2;
    refused_with(&group, "layer `set`");
    group.layers[0].opacity = 255;
    group.layers[0].blend = 2;
    refused_with(&group, "layer `set`");
    // Colour depths other than 8, 16 and 32.
    for depth in [0, 1, 24, 64] {
        let mut ase = one_layer(Vec::new());
        ase.depth = depth;
        refused_with(&ase, "the header");
    }
    // Canvas sides outside 1 to 4,096.
    for (width, height) in [(0, 4), (4, 0), (4097, 1), (1, 4097)] {
        let mut ase = one_layer(Vec::new());
        ase.width = width;
        ase.height = height;
        refused_with(&ase, "the header");
    }
    let mut edge = Ase::new(4096, 4096, 32);
    edge.layers.push(Layer::image("base"));
    edge.frames.push(Frame::new(100, Vec::new()));
    assert!(parse(&edge.to_bytes()).is_ok(), "2^24 pixels exactly");
    // Frames past 2^24 pixels together.
    edge.frames.push(Frame::new(100, Vec::new()));
    refused_with(&edge, "the header");
    // A cel past them alone.
    let big = one_layer(vec![Cel {
        data: CelData::Zlib {
            width: 4097,
            height: 4097,
            stream: Vec::new(),
        },
        ..Cel::image(0, 0, 0, 1, 1, Vec::new())
    }]);
    refused_with(&big, "frame 0, layer `base`");
    // On a layer never drawn, hidden or a reference, it is never composed,
    // so it passes.
    for layer in [
        Layer::image("base").hidden(),
        Layer::image("base").with_flags(64),
    ] {
        let mut quiet = big.clone();
        quiet.layers[0] = layer;
        let bytes = quiet.to_bytes();
        let file = parse(&bytes).unwrap();
        assert_eq!(file.compose(0).unwrap(), vec![0; 4 * 4 * 4]);
    }
}

#[test]
fn bad_magic_truncation_and_wrong_inflated_sizes_are_malformed() {
    let ase = one_layer(vec![Cel::image(0, 0, 0, 2, 2, fill(4, RED))]);
    let bytes = ase.to_bytes();
    let mut file_magic = bytes.clone();
    file_magic[4] = 0;
    let err = parse(&file_magic).unwrap_err();
    assert!(matches!(err, AsepriteError::Malformed { .. }));
    assert!(err.to_string().starts_with("the header"), "{err}");
    let mut frame_magic = bytes.clone();
    frame_magic[128 + 4] = 0;
    let err = parse(&frame_magic).unwrap_err();
    assert!(err.to_string().starts_with("frame 0"), "{err}");
    let err = parse(&bytes[..bytes.len() - 1]).unwrap_err();
    assert!(matches!(err, AsepriteError::Truncated { .. }), "{err}");
    assert!(matches!(
        parse(&bytes[..100]).unwrap_err(),
        AsepriteError::Truncated { .. }
    ));
    // A stream that inflates short of the cel's size, or past it.
    for pixels in [fill(3, RED), fill(5, RED)] {
        let short = one_layer(vec![Cel {
            data: CelData::Zlib {
                width: 2,
                height: 2,
                stream: writer::zlib_stored(&pixels),
            },
            ..Cel::image(0, 0, 0, 1, 1, Vec::new())
        }]);
        let err = error(&short);
        assert!(matches!(err, AsepriteError::Malformed { .. }), "{err}");
        assert!(err.to_string().contains("frame 0, layer `base`"), "{err}");
    }
    // A stream that is not zlib.
    let garbage = one_layer(vec![Cel {
        data: CelData::Zlib {
            width: 1,
            height: 1,
            stream: vec![1, 2, 3, 4],
        },
        ..Cel::image(0, 0, 0, 1, 1, Vec::new())
    }]);
    assert!(matches!(error(&garbage), AsepriteError::Malformed { .. }));
    // A cel naming a layer the file lacks.
    let stray = one_layer(vec![Cel::image(3, 0, 0, 1, 1, RED.to_vec())]);
    assert!(matches!(error(&stray), AsepriteError::Malformed { .. }));
    // No frames.
    let mut empty = one_layer(Vec::new());
    empty.frames.clear();
    assert!(matches!(error(&empty), AsepriteError::Malformed { .. }));
}

#[test]
fn real_deflate_streams_inflate() {
    let pixels = fill(16, [1, 2, 3, 4]);
    let ase = one_layer(vec![Cel {
        data: CelData::Zlib {
            width: 4,
            height: 4,
            stream: miniz_oxide::deflate::compress_to_vec_zlib(&pixels, 6),
        },
        ..Cel::image(0, 0, 0, 1, 1, Vec::new())
    }]);
    assert_eq!(compose(&ase, 0), pixels);
}

#[test]
fn unknown_and_skipped_chunks_pass() {
    let cels = vec![Cel::image(0, 1, 0, 1, 1, RED.to_vec())];
    let plain = compose(&one_layer(cels.clone()), 0);
    let mut ase = one_layer(cels);
    ase.flags |= 4;
    for (kind, body) in [
        (0x7777, vec![1, 2, 3]),
        (0x2007, vec![1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
        (0x2006, vec![0; 36]),
        (0x2008, vec![0; 12]),
        (0x2016, vec![0; 20]),
        (0x2017, Vec::new()),
        (0x2020, vec![1, 0, 0, 0, 2, 0, b'h', b'i']),
        (0x2023, vec![0; 34]),
    ] {
        ase.frames[0].chunks.push((kind, body));
    }
    // Layer UUIDs (the header's flag 4) follow a layer's name, unread.
    assert_eq!(compose(&ase, 0), plain);
}

#[test]
fn blend_normal_is_asepritess_integer_over() {
    assert_eq!(
        blend_normal(CLEAR, [10, 20, 30, 200], 255),
        [10, 20, 30, 200]
    );
    assert_eq!(
        blend_normal(CLEAR, [10, 20, 30, 200], 128),
        [10, 20, 30, 100]
    );
    assert_eq!(blend_normal(RED, CLEAR, 255), RED);
    assert_eq!(blend_normal(RED, BLUE, 255), BLUE);
    // Half-clear over half-clear: alpha 128 + 128 - 64 = 192.
    assert_eq!(
        blend_normal([255, 0, 0, 128], [0, 0, 255, 128], 255),
        [85, 0, 170, 192]
    );
    assert_eq!(mul_un8(255, 255), 255);
    assert_eq!(mul_un8(128, 255), 128);
    assert_eq!(mul_un8(0, 255), 0);
}

/// A file that meets every chunk the reader reads: two frames, a group,
/// compressed, raw and linked cels, tags, slices with pivots and a 9-patch,
/// a palette and user data.
fn sweep_sample() -> Ase {
    let mut ase = Ase::new(4, 3, 32);
    ase.palette = Some(vec![RED, BLUE]);
    ase.layers = vec![
        Layer::group("body"),
        Layer::image("torso").at(1),
        Layer::image("arm").at(1),
        Layer::image("shadow").hidden(),
    ];
    ase.frames.push(Frame::new(
        100,
        vec![
            Cel::image(1, 0, 0, 2, 2, fill(4, RED)),
            Cel {
                data: CelData::Raw {
                    width: 1,
                    height: 2,
                    pixels: fill(2, BLUE),
                },
                z: 1,
                ..Cel::image(2, 1, 1, 1, 1, Vec::new())
            },
            Cel::image(3, 0, 0, 1, 1, RED.to_vec()),
        ],
    ));
    ase.frames.push(Frame::new(
        80,
        vec![
            Cel::linked(1, 1, 1, 0),
            Cel::image(2, 3, 2, 1, 1, BLUE.to_vec()),
        ],
    ));
    ase.tags.push(Tag {
        direction: 2,
        repeat: 2,
        ..Tag::new("walk", 0, 1)
    });
    ase.slices.push(Slice::new(
        "anchor",
        vec![SliceKey::new(0, [1, 1, 2, 2]).pivot([1, 2])],
    ));
    ase.slices.push(Slice::new(
        "nine",
        vec![SliceKey {
            nine: Some([0, 0, 1, 1]),
            ..SliceKey::new(1, [0, 0, 3, 3])
        }],
    ));
    ase
}

#[test]
fn every_truncation_and_every_header_byte_change_errs_or_reads_never_panics() {
    let ase = sweep_sample();
    let (bytes, headers) = ase.write();
    let file = parse(&bytes).unwrap();
    for frame in 0..file.frame_count() {
        file.compose(frame).unwrap();
    }
    // Every truncation.
    for len in 0..bytes.len() {
        assert!(parse(&bytes[..len]).is_err(), "a file cut to {len} bytes");
    }
    // Every byte of every header, the file's, each frame's and each
    // chunk's, set to each other value: an error or a file, whose frames
    // compose or err.
    let (mut runs, mut read) = (0usize, 0usize);
    let mut corrupt = bytes.clone();
    for &(start, len) in &headers {
        for at in start..start + len {
            let original = bytes[at];
            for value in 0..=255u8 {
                if value == original {
                    continue;
                }
                corrupt[at] = value;
                runs += 1;
                if let Ok(file) = parse(&corrupt) {
                    read += 1;
                    for frame in 0..file.frame_count() {
                        let _ = file.compose(frame);
                    }
                }
            }
            corrupt[at] = original;
        }
    }
    assert!(headers.len() >= 15, "{} headers", headers.len());
    assert!(runs > 40_000, "{runs} runs");
    assert!(read > 0 && read < runs, "{read} of {runs} read");
}
