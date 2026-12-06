//! Writes Aseprite files to the spec for tests (redo 8.3): every case the
//! reader meets, built in a few lines. Core's, the umbrella's and the CLI's
//! tests include it by `#[path]`, so it is never public API, and it needs
//! no crate: compressed cels are zlib streams of stored blocks.
#![allow(dead_code)]

/// A layer chunk's fields.
#[derive(Debug, Clone)]
pub struct Layer {
    pub name: String,
    /// 1 visible, 2 editable, 8 background, 64 reference.
    pub flags: u16,
    /// 0 image, 1 group, 2 tilemap.
    pub kind: u16,
    pub child_level: u16,
    pub blend: u16,
    pub opacity: u8,
}

impl Layer {
    /// A visible, editable image layer at level 0, Normal at 255.
    pub fn image(name: &str) -> Self {
        Self {
            name: name.to_string(),
            flags: 3,
            kind: 0,
            child_level: 0,
            blend: 0,
            opacity: 255,
        }
    }

    /// A visible group at level 0, Normal at 255.
    pub fn group(name: &str) -> Self {
        Self {
            kind: 1,
            ..Self::image(name)
        }
    }

    /// The layer at child level `level`.
    pub fn at(mut self, level: u16) -> Self {
        self.child_level = level;
        self
    }

    /// The layer hidden.
    pub fn hidden(mut self) -> Self {
        self.flags &= !1;
        self
    }

    /// The layer with `flags` added.
    pub fn with_flags(mut self, flags: u16) -> Self {
        self.flags |= flags;
        self
    }
}

/// A cel's pixels.
#[derive(Debug, Clone)]
pub enum CelData {
    /// Type 0: uncompressed.
    Raw {
        width: u16,
        height: u16,
        pixels: Vec<u8>,
    },
    /// Type 2: zlib of stored blocks.
    Compressed {
        width: u16,
        height: u16,
        pixels: Vec<u8>,
    },
    /// Type 2 with the stream given as it is.
    Zlib {
        width: u16,
        height: u16,
        stream: Vec<u8>,
    },
    /// Type 1: the same layer's cel on frame `frame`.
    Linked(u16),
    /// Another type, its body after the common fields as given.
    Other(u16, Vec<u8>),
}

/// A cel chunk's fields.
#[derive(Debug, Clone)]
pub struct Cel {
    pub layer: u16,
    pub x: i16,
    pub y: i16,
    pub opacity: u8,
    pub z: i16,
    pub data: CelData,
}

impl Cel {
    /// A compressed cel of `pixels` on `layer` at `(x, y)`, opaque, z 0.
    pub fn image(layer: u16, x: i16, y: i16, width: u16, height: u16, pixels: Vec<u8>) -> Self {
        Self {
            layer,
            x,
            y,
            opacity: 255,
            z: 0,
            data: CelData::Compressed {
                width,
                height,
                pixels,
            },
        }
    }

    /// A cel on `layer` linking frame `frame`'s, at `(x, y)`.
    pub fn linked(layer: u16, x: i16, y: i16, frame: u16) -> Self {
        Self {
            layer,
            x,
            y,
            opacity: 255,
            z: 0,
            data: CelData::Linked(frame),
        }
    }
}

/// A frame: its duration, cels and any further chunks, written after the
/// cels as `(type, body)`.
#[derive(Debug, Clone, Default)]
pub struct Frame {
    pub duration: u16,
    pub cels: Vec<Cel>,
    pub chunks: Vec<(u16, Vec<u8>)>,
}

impl Frame {
    /// A frame of `duration` ms holding `cels`.
    pub fn new(duration: u16, cels: Vec<Cel>) -> Self {
        Self {
            duration,
            cels,
            chunks: Vec::new(),
        }
    }
}

/// A tag's fields.
#[derive(Debug, Clone)]
pub struct Tag {
    pub name: String,
    pub from: u16,
    pub to: u16,
    /// 0 forward, 1 reverse, 2 ping-pong, 3 ping-pong reverse.
    pub direction: u8,
    pub repeat: u16,
}

impl Tag {
    /// A forward tag over `from..=to`, repeat 0.
    pub fn new(name: &str, from: u16, to: u16) -> Self {
        Self {
            name: name.to_string(),
            from,
            to,
            direction: 0,
            repeat: 0,
        }
    }
}

/// A slice key's fields.
#[derive(Debug, Clone, Copy)]
pub struct SliceKey {
    pub frame: u32,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    /// The 9-patch's centre `[x, y, width, height]`, when the slice has one.
    pub nine: Option<[i32; 4]>,
    pub pivot: Option<[i32; 2]>,
}

impl SliceKey {
    /// A key from `frame` of `[x, y, width, height]`, without a 9-patch or
    /// a pivot.
    pub fn new(frame: u32, [x, y, width, height]: [i32; 4]) -> Self {
        Self {
            frame,
            x,
            y,
            width: width as u32,
            height: height as u32,
            nine: None,
            pivot: None,
        }
    }

    /// The key with pivot `pivot`, relative to its origin.
    pub fn pivot(mut self, pivot: [i32; 2]) -> Self {
        self.pivot = Some(pivot);
        self
    }
}

/// A slice's fields; its flags come from its keys.
#[derive(Debug, Clone)]
pub struct Slice {
    pub name: String,
    pub keys: Vec<SliceKey>,
}

impl Slice {
    pub fn new(name: &str, keys: Vec<SliceKey>) -> Self {
        Self {
            name: name.to_string(),
            keys,
        }
    }
}

/// A whole file.
#[derive(Debug, Clone)]
pub struct Ase {
    pub width: u16,
    pub height: u16,
    /// 32, 16 or 8.
    pub depth: u16,
    /// 1 layer opacity valid, 2 group blend valid, 4 layer UUIDs.
    pub flags: u32,
    pub speed: u16,
    pub transparent: u8,
    pub layers: Vec<Layer>,
    pub frames: Vec<Frame>,
    pub tags: Vec<Tag>,
    pub slices: Vec<Slice>,
    /// A palette chunk (`0x2019`) in frame 0.
    pub palette: Option<Vec<[u8; 4]>>,
    /// An old palette chunk in frame 0: `0x0004`, or `0x0011` with 6-bit
    /// values.
    pub old_palette: Option<(u16, Vec<[u8; 3]>)>,
}

impl Ase {
    /// A `width × height` file of colour depth `depth` with no layers or
    /// frames, layer opacity valid.
    pub fn new(width: u16, height: u16, depth: u16) -> Self {
        Self {
            width,
            height,
            depth,
            flags: 1,
            speed: 100,
            transparent: 0,
            layers: Vec::new(),
            frames: Vec::new(),
            tags: Vec::new(),
            slices: Vec::new(),
            palette: None,
            old_palette: None,
        }
    }

    /// The file's bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        self.write().0
    }

    /// The file's bytes and each header in them, `(offset, length)`: the
    /// file's, each frame's and each chunk's.
    pub fn write(&self) -> (Vec<u8>, Vec<(usize, usize)>) {
        let mut out = Vec::new();
        let mut headers = vec![(0, 128)];
        // The header; its size is patched at the end.
        put_u32(&mut out, 0);
        put_u16(&mut out, 0xA5E0);
        put_u16(&mut out, self.frames.len() as u16);
        put_u16(&mut out, self.width);
        put_u16(&mut out, self.height);
        put_u16(&mut out, self.depth);
        put_u32(&mut out, self.flags);
        put_u16(&mut out, self.speed);
        put_u32(&mut out, 0);
        put_u32(&mut out, 0);
        out.push(self.transparent);
        out.extend_from_slice(&[0; 3]);
        put_u16(
            &mut out,
            self.palette.as_ref().map_or(0, |p| p.len() as u16),
        );
        out.extend_from_slice(&[1, 1]);
        put_u16(&mut out, 0);
        put_u16(&mut out, 0);
        put_u16(&mut out, 16);
        put_u16(&mut out, 16);
        out.resize(128, 0);
        for (n, frame) in self.frames.iter().enumerate() {
            let mut chunks: Vec<(u16, Vec<u8>)> = Vec::new();
            if n == 0 {
                if let Some((kind, colours)) = &self.old_palette {
                    let mut body = Vec::new();
                    put_u16(&mut body, 1);
                    body.push(0);
                    body.push(colours.len() as u8);
                    for rgb in colours {
                        body.extend_from_slice(rgb);
                    }
                    chunks.push((*kind, body));
                }
                if let Some(palette) = &self.palette {
                    let mut body = Vec::new();
                    put_u32(&mut body, palette.len() as u32);
                    put_u32(&mut body, 0);
                    put_u32(&mut body, palette.len().saturating_sub(1) as u32);
                    body.extend_from_slice(&[0; 8]);
                    for rgba in palette {
                        put_u16(&mut body, 0);
                        body.extend_from_slice(rgba);
                    }
                    chunks.push((0x2019, body));
                }
                for layer in &self.layers {
                    let mut body = Vec::new();
                    put_u16(&mut body, layer.flags);
                    put_u16(&mut body, layer.kind);
                    put_u16(&mut body, layer.child_level);
                    put_u16(&mut body, 0);
                    put_u16(&mut body, 0);
                    put_u16(&mut body, layer.blend);
                    body.push(layer.opacity);
                    body.extend_from_slice(&[0; 3]);
                    put_string(&mut body, &layer.name);
                    if layer.kind == 2 {
                        put_u32(&mut body, 0);
                    }
                    if self.flags & 4 != 0 {
                        body.extend_from_slice(&[0xAB; 16]);
                    }
                    chunks.push((0x2004, body));
                }
                if !self.tags.is_empty() {
                    let mut body = Vec::new();
                    put_u16(&mut body, self.tags.len() as u16);
                    body.extend_from_slice(&[0; 8]);
                    for tag in &self.tags {
                        put_u16(&mut body, tag.from);
                        put_u16(&mut body, tag.to);
                        body.push(tag.direction);
                        put_u16(&mut body, tag.repeat);
                        body.extend_from_slice(&[0; 6]);
                        body.extend_from_slice(&[0, 0, 0, 0]);
                        put_string(&mut body, &tag.name);
                    }
                    chunks.push((0x2018, body));
                    // One user data chunk a tag, as Aseprite writes.
                    for _ in &self.tags {
                        let mut user = Vec::new();
                        put_u32(&mut user, 2);
                        user.extend_from_slice(&[255, 0, 0, 255]);
                        chunks.push((0x2020, user));
                    }
                }
            }
            for cel in &frame.cels {
                chunks.push((0x2005, Self::cel_body(cel)));
            }
            if n == 0 {
                for slice in &self.slices {
                    let nine = slice.keys.iter().any(|key| key.nine.is_some());
                    let pivot = slice.keys.iter().any(|key| key.pivot.is_some());
                    let mut body = Vec::new();
                    put_u32(&mut body, slice.keys.len() as u32);
                    put_u32(&mut body, u32::from(nine) | u32::from(pivot) << 1);
                    put_u32(&mut body, 0);
                    put_string(&mut body, &slice.name);
                    for key in &slice.keys {
                        put_u32(&mut body, key.frame);
                        put_i32(&mut body, key.x);
                        put_i32(&mut body, key.y);
                        put_u32(&mut body, key.width);
                        put_u32(&mut body, key.height);
                        if nine {
                            let [x, y, w, h] = key.nine.unwrap_or_default();
                            put_i32(&mut body, x);
                            put_i32(&mut body, y);
                            put_u32(&mut body, w as u32);
                            put_u32(&mut body, h as u32);
                        }
                        if pivot {
                            let [x, y] = key.pivot.unwrap_or_default();
                            put_i32(&mut body, x);
                            put_i32(&mut body, y);
                        }
                    }
                    chunks.push((0x2022, body));
                }
            }
            chunks.extend(frame.chunks.iter().cloned());

            let start = out.len();
            headers.push((start, 16));
            put_u32(&mut out, 0);
            put_u16(&mut out, 0xF1FA);
            put_u16(&mut out, chunks.len().min(0xFFFF) as u16);
            put_u16(&mut out, frame.duration);
            out.extend_from_slice(&[0, 0]);
            put_u32(&mut out, chunks.len() as u32);
            for (kind, body) in &chunks {
                headers.push((out.len(), 6));
                put_u32(&mut out, 6 + body.len() as u32);
                put_u16(&mut out, *kind);
                out.extend_from_slice(body);
            }
            let size = (out.len() - start) as u32;
            out[start..start + 4].copy_from_slice(&size.to_le_bytes());
        }
        let size = out.len() as u32;
        out[0..4].copy_from_slice(&size.to_le_bytes());
        (out, headers)
    }

    fn cel_body(cel: &Cel) -> Vec<u8> {
        let mut body = Vec::new();
        put_u16(&mut body, cel.layer);
        put_i16(&mut body, cel.x);
        put_i16(&mut body, cel.y);
        body.push(cel.opacity);
        let kind = match &cel.data {
            CelData::Raw { .. } => 0,
            CelData::Linked(_) => 1,
            CelData::Compressed { .. } | CelData::Zlib { .. } => 2,
            CelData::Other(kind, _) => *kind,
        };
        put_u16(&mut body, kind);
        put_i16(&mut body, cel.z);
        body.extend_from_slice(&[0; 5]);
        match &cel.data {
            CelData::Raw {
                width,
                height,
                pixels,
            } => {
                put_u16(&mut body, *width);
                put_u16(&mut body, *height);
                body.extend_from_slice(pixels);
            }
            CelData::Compressed {
                width,
                height,
                pixels,
            } => {
                put_u16(&mut body, *width);
                put_u16(&mut body, *height);
                body.extend_from_slice(&zlib_stored(pixels));
            }
            CelData::Zlib {
                width,
                height,
                stream,
            } => {
                put_u16(&mut body, *width);
                put_u16(&mut body, *height);
                body.extend_from_slice(stream);
            }
            CelData::Linked(frame) => put_u16(&mut body, *frame),
            CelData::Other(_, rest) => body.extend_from_slice(rest),
        }
        body
    }
}

/// `data` as a zlib stream of stored (uncompressed) deflate blocks.
pub fn zlib_stored(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut parts: Vec<&[u8]> = data.chunks(0xFFFF).collect();
    if parts.is_empty() {
        parts.push(&[]);
    }
    let last = parts.len() - 1;
    for (n, part) in parts.iter().enumerate() {
        out.push(u8::from(n == last));
        let len = part.len() as u16;
        put_u16(&mut out, len);
        put_u16(&mut out, !len);
        out.extend_from_slice(part);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    out.extend_from_slice(&((b << 16) | a).to_be_bytes());
    out
}

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_i16(out: &mut Vec<u8>, value: i16) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_i32(out: &mut Vec<u8>, value: i32) {
    out.extend_from_slice(&value.to_le_bytes());
}

fn put_string(out: &mut Vec<u8>, text: &str) {
    put_u16(out, text.len() as u16);
    out.extend_from_slice(text.as_bytes());
}
