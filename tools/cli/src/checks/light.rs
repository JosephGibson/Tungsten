//! The review's light checks (redo 8.16): `lit`, `overlay` and `seams`.
//! `lit` lights each frame that has a normal map on the CPU as the lit
//! sprite shader does (`assets/shaders/lit_sprite.wgsl`): unflipped,
//! untinted and its ground ratio 1, under the ambient and one point light
//! whose radius and place are world px, each the family's `texels` pixels.
//! With `orientation` `isometric` the ground ratio is 2, as that view's
//! rooms draw it: the light reaches √2 times its radius to the sides and
//! half that up and down.
//! It reads a clipped channel on the lit surface, its glow aside, since a
//! glow is meant bright, and a dark pixel with its glow. Its shares, and
//! `overlay`'s most lift, have no default, since the art's look sets them:
//! under example 01's own lights its flames clip, its cave backs stay
//! dark, and its accepted veils lift its backdrops' black past what read
//! heavy over a dark red (`D-340`).
//! `overlay` lays a frame over a colour in linear light, as the game's sRGB
//! target blends, where a sheet's sRGB blend shows it fainter. `seams`
//! reads a scene's stills for a line a shade darker than both its sides,
//! as a tile on a half pixel draws one. The page shows `lit`'s images and
//! `overlay`'s two composites.

use std::f64::consts::SQRT_2;

use serde_json::{Map, Value};
use tungsten_core::Orientation;

use super::geometry::{OPAQUE, condensed, drawn};
use super::{CheckImage, Frame, Stills, Subject, matches, patterns};
use crate::png::Rgba;

/// The linear luminance under which a lit pixel is dark.
const DIM: f64 = 0.02;
/// The shortest seam that misses, in pixels, when `least` is left out.
pub(super) const LEAST: u32 = 16;
/// A seam's luma as a share of each side's, at the least and the most.
const SHADE: [f64; 2] = [0.60, 0.92];
/// How near a seam's two sides' lumas agree: within 3 % of the brighter.
const AGREE: f64 = 0.03;
/// The channels' names, for a miss.
const CHANNELS: [&str; 3] = ["red", "green", "blue"];

/// `lit`'s point light: its colour, linear, its intensity, its radius in
/// world px and where it is, in world px from the frame's middle, y down;
/// [`Lit::at`] turns them into a frame's pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Light {
    pub(super) color: [f64; 3],
    pub(super) intensity: f64,
    pub(super) radius: f64,
    pub(super) at: [f64; 2],
}

/// `lit`'s settings: the ambient light, linear, the light, how the ground
/// it falls on is drawn, and the shares of a frame's opaque pixels that may
/// clip and stay dark, each judged only when set.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Lit {
    pub(super) ambient: [f64; 3],
    pub(super) light: Light,
    pub(super) orientation: Orientation,
    pub(super) clip: Option<f64>,
    pub(super) dark: Option<f64>,
}

impl Lit {
    /// The settings for art at `texels` pixels a world px: the light's
    /// radius and place in the frame's pixels.
    pub(super) fn at(&self, texels: u32) -> Self {
        let scale = f64::from(texels);
        let mut lit = self.clone();
        lit.light.radius *= scale;
        lit.light.at = lit.light.at.map(|at| at * scale);
        lit
    }

    /// The settings read; the error names the field.
    pub(super) fn read(settings: &Map<String, Value>) -> Result<Self, String> {
        let (Some(ambient), Some(light)) = (settings.get("ambient"), settings.get("light")) else {
            return Err("checks.lit: needs ambient and light".to_owned());
        };
        let share = |field: &str| match settings.get(field) {
            None => Ok(None),
            Some(value) => (value.as_f64())
                .filter(|share| (0.0..=1.0).contains(share))
                .map(Some)
                .ok_or_else(|| format!("checks.lit.{field}: must be a share from 0 to 1")),
        };
        let orientation = match settings.get("orientation") {
            None => Orientation::default(),
            Some(value) => serde_json::from_value(value.clone()).map_err(|_| {
                format!("checks.lit.orientation: must be orthogonal or isometric, not {value}")
            })?,
        };
        Ok(Self {
            ambient: linear("checks.lit.ambient", ambient)?,
            light: Light::read(light)?,
            orientation,
            clip: share("clip")?,
            dark: share("dark")?,
        })
    }
}

impl Light {
    /// The light at `checks.lit.light`; the error names the field.
    fn read(value: &Value) -> Result<Self, String> {
        const AT: &str = "checks.lit.light";
        let Value::Object(fields) = value else {
            return Err(format!("{AT}: must be {{ color, intensity, radius, at }}"));
        };
        if let Some(key) = (fields.keys())
            .find(|key| !["color", "intensity", "radius", "at"].contains(&key.as_str()))
        {
            return Err(format!(
                "{AT}.{key}: no field of that name; a light takes color, intensity, radius, at"
            ));
        }
        let needed =
            |field: &str| (fields.get(field)).ok_or_else(|| format!("{AT}: needs {field}"));
        let intensity = (needed("intensity")?.as_f64())
            .filter(|intensity| *intensity >= 0.0)
            .ok_or_else(|| format!("{AT}.intensity: must be a number, 0 or more"))?;
        let radius = (needed("radius")?.as_f64())
            .filter(|radius| *radius > 0.0)
            .ok_or_else(|| format!("{AT}.radius: must be a number of pixels above 0"))?;
        let at = match needed("at")? {
            Value::Array(xy) if xy.len() == 2 => (xy[0].as_f64()).zip(xy[1].as_f64()),
            _ => None,
        }
        .map(|(x, y)| [x, y])
        .ok_or_else(|| format!("{AT}.at: must be [x, y], in pixels from the frame's middle"))?;
        let color = match fields.get("color") {
            None => [1.0; 3],
            Some(color) => linear(&format!("{AT}.color"), color)?,
        };
        Ok(Self {
            color,
            intensity,
            radius,
            at,
        })
    }
}

/// `[r, g, b]` at field `path`, each linear, 0 or more.
fn linear(path: &str, value: &Value) -> Result<[f64; 3], String> {
    (value.as_array())
        .filter(|rgb| rgb.len() == 3)
        .and_then(|rgb| {
            (rgb.iter())
                .map(|channel| channel.as_f64().filter(|channel| *channel >= 0.0))
                .collect::<Option<Vec<f64>>>()
        })
        .map(|rgb| [rgb[0], rgb[1], rgb[2]])
        .ok_or_else(|| format!("{path}: must be [r, g, b], each linear, 0 or more"))
}

/// `lit` on the family's items: each frame with a normal map at its size
/// lit, as the loader drops one that is not; the image of each item's
/// first frame that misses, else its first, joins `images`. With neither
/// share set, it shows the images and judges nothing.
pub(super) fn lit(
    subjects: &[&Subject],
    lit: &Lit,
    images: &mut Vec<CheckImage>,
) -> Vec<Option<Vec<String>>> {
    (subjects.iter())
        .map(|subject| {
            let mut misses = Vec::new();
            let mut shown: Option<(bool, &Frame, Vec<Lighted>)> = None;
            for frame in &subject.frames {
                let Some(normal) =
                    (frame.normal.as_deref()).filter(|normal| normal.size == frame.image.size)
                else {
                    continue;
                };
                let rgb = light(frame, normal, lit);
                let found = judge(frame, &rgb, lit);
                let missed = !found.is_empty();
                if shown.as_ref().is_none_or(|(had, _, _)| missed && !had) {
                    shown = Some((missed, frame, rgb));
                }
                misses.extend(found);
            }
            let (_, frame, lighted) = shown?;
            images.push(CheckImage {
                caption: format!("lit {}", frame.id),
                file: format!("lit.{}", frame.id),
                image: encoded(&frame.image, &lighted),
            });
            (lit.clip.is_some() || lit.dark.is_some()).then(|| condensed(misses))
        })
        .collect()
}

/// A pixel lit, in linear light: its surface, the ambient's and the
/// light's, and its glow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Lighted {
    pub(super) surface: [f64; 3],
    pub(super) glow: [f64; 3],
}

impl Lighted {
    /// Its colour: the surface and the glow.
    pub(super) fn rgb(self) -> [f64; 3] {
        [0, 1, 2].map(|c| self.surface[c] + self.glow[c])
    }
}

/// `frame` lit as the lit sprite shader lights it: its albedo,
/// decoded from sRGB, times the ambient, plus the light's colour times its
/// intensity, `n·l` and the square of its falloff, `l` toward the light
/// raised half its radius off the sprite; its emissive mask, premultiplied
/// as the loader holds it, its glow. Under the isometric view the distance
/// is the ground's: the offset's with its y doubled, against √2 times the
/// radius, and `l` keeps the offset's own direction at that length. Each
/// pixel, rows top first; `normal` is the frame's map, at its size.
pub(super) fn light(frame: &Frame, normal: &Rgba, lit: &Lit) -> Vec<Lighted> {
    let image = &frame.image;
    let [width, height] = image.size;
    let light = &lit.light;
    let at = [
        f64::from(width) / 2.0 + light.at[0],
        f64::from(height) / 2.0 + light.at[1],
    ];
    let isometric = lit.orientation == Orientation::Isometric;
    let radius = if isometric {
        (light.radius * SQRT_2).max(1e-4)
    } else {
        light.radius.max(1e-4)
    };
    let strength = light.color.map(|channel| channel * light.intensity);
    let emissive = (frame.emissive.as_deref()).filter(|glow| glow.size == image.size);
    let mut pixels = Vec::with_capacity(width as usize * height as usize);
    for y in 0..height {
        for x in 0..width {
            let texel = image.get(x, y);
            let albedo = [0, 1, 2].map(|c| decode(texel[c]));
            let map = normal.get(x, y);
            let n = unit([0, 1, 2].map(|c| f64::from(map[c]) / 255.0 * 2.0 - 1.0));
            let mut rgb = [0, 1, 2].map(|c| albedo[c] * lit.ambient[c]);
            let to = [at[0] - (f64::from(x) + 0.5), at[1] - (f64::from(y) + 0.5)];
            let length = to[0].hypot(to[1]);
            // How far off it lies, and `l`'s share of the offset.
            let (reach, along) = if isometric {
                let reach = to[0].hypot(2.0 * to[1]);
                (reach, reach / length.max(1e-6))
            } else {
                (length, 1.0)
            };
            let falloff = (1.0 - reach / radius).clamp(0.0, 1.0);
            if falloff > 0.0 {
                let l = unit([to[0] * along, to[1] * along, radius * 0.5]);
                let n_dot_l = (n[0] * l[0] + n[1] * l[1] + n[2] * l[2]).max(0.0);
                let term = n_dot_l * falloff * falloff;
                rgb = [0, 1, 2].map(|c| rgb[c] + albedo[c] * strength[c] * term);
            }
            let glow = match emissive {
                Some(glow) => {
                    let glow = glow.get(x, y);
                    // Premultiplied and cut to a level, as `premultiplied`
                    // in the loader's atlas does.
                    let alpha = f32::from(glow[3]) / 255.0;
                    [0, 1, 2].map(|c| f64::from((f32::from(glow[c]) * alpha) as u8) / 255.0)
                }
                None => [0.0; 3],
            };
            pixels.push(Lighted { surface: rgb, glow });
        }
    }
    pixels
}

/// `frame`'s misses, lit as `lighted`: the share of its opaque pixels
/// whose surface reaches 255 in a channel as the sRGB target stores it,
/// from 0.9913 linear, and that stay under [`DIM`],
/// each against its share when set.
fn judge(frame: &Frame, lighted: &[Lighted], lit: &Lit) -> Vec<String> {
    let (mut opaque, mut clipped, mut dark) = (0_usize, 0_usize, 0_usize);
    for (pixel, lighted) in frame.image.pixels.as_chunks::<4>().0.iter().zip(lighted) {
        if pixel[3] < OPAQUE {
            continue;
        }
        opaque += 1;
        if lighted
            .surface
            .iter()
            .any(|channel| encode(*channel) == 255)
        {
            clipped += 1;
        }
        if luminance(lighted.rgb()) < DIM {
            dark += 1;
        }
    }
    let mut misses = Vec::new();
    if opaque == 0 {
        return misses;
    }
    let share = |count: usize| count as f64 / opaque as f64;
    if let Some(clip) = lit.clip.filter(|clip| share(clipped) > *clip) {
        misses.push(format!(
            "{:.2} of its opaque pixels reach 255 in a channel, over {clip}, at {}",
            share(clipped),
            frame.id
        ));
    }
    if let Some(most) = lit.dark.filter(|most| share(dark) > *most) {
        misses.push(format!(
            "{:.2} of its opaque pixels stay under {DIM} luminance, over {most}, at {}",
            share(dark),
            frame.id
        ));
    }
    misses
}

/// `lighted`, clamped and encoded to sRGB under `image`'s alpha.
fn encoded(image: &Rgba, lighted: &[Lighted]) -> Rgba {
    let mut pixels = Vec::with_capacity(image.pixels.len());
    for (pixel, lighted) in image.pixels.as_chunks::<4>().0.iter().zip(lighted) {
        pixels.extend(lighted.rgb().map(encode));
        pixels.push(pixel[3]);
    }
    Rgba {
        size: image.size,
        pixels,
    }
}

/// `overlay`'s settings: the items it lays over a colour, the colour, and
/// the most sRGB levels they may lift it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Overlay {
    ids: Vec<String>,
    over: [u8; 3],
    most: u8,
}

impl Overlay {
    /// The settings read; the error names the field.
    pub(super) fn read(settings: &Map<String, Value>) -> Result<Self, String> {
        let (Some(ids), Some(over), Some(most)) = (
            settings.get("ids"),
            settings.get("over"),
            settings.get("most"),
        ) else {
            return Err("checks.overlay: needs ids, over and most".to_owned());
        };
        let over = (over.as_str())
            .and_then(hex)
            .ok_or_else(|| "checks.overlay.over: must be a colour, #rrggbb".to_owned())?;
        let most = (most.as_f64())
            .filter(|most| most.fract() == 0.0 && (0.0..=255.0).contains(most))
            .map(|most| most as u8)
            .ok_or_else(|| {
                "checks.overlay.most: must be a whole number of sRGB levels from 0 to 255"
                    .to_owned()
            })?;
        Ok(Self {
            ids: drawn("checks.overlay.ids", patterns("checks.overlay.ids", ids)?)?,
            over,
            most,
        })
    }

    /// Its list of items, with its field.
    pub(super) fn lists(&self) -> Vec<(String, &[String])> {
        vec![("checks.overlay.ids".to_owned(), self.ids.as_slice())]
    }
}

/// `#rrggbb` as its levels.
fn hex(text: &str) -> Option<[u8; 3]> {
    let digits = (text.strip_prefix('#'))
        .filter(|digits| digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let level = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some([level(0)?, level(2)?, level(4)?])
}

/// The most a frame lifts the colour under it: in levels, in which
/// channel, to which level, and where.
struct Lift {
    levels: i32,
    channel: usize,
    to: u8,
    at: [u32; 2],
}

/// `overlay` on the family's items: each frame of those `ids` names laid
/// over `over` in linear light; the frame that lifts it most, else the
/// first, joins `images` in linear light and in sRGB, side by side.
pub(super) fn overlay(
    subjects: &[&Subject],
    overlay: &Overlay,
    images: &mut Vec<CheckImage>,
) -> Vec<Option<Vec<String>>> {
    (subjects.iter())
        .map(|subject| {
            if !(overlay.ids.iter()).any(|pattern| matches(pattern, &subject.key)) {
                return None;
            }
            let mut most: Option<(&Frame, Lift)> = None;
            for frame in &subject.frames {
                let lift = lifts(&frame.image, overlay.over);
                if most
                    .as_ref()
                    .is_none_or(|(_, top)| lift.levels > top.levels)
                {
                    most = Some((frame, lift));
                }
            }
            let (frame, lift) = most?;
            for (linear, how) in [
                (true, "in linear light, as the game blends it"),
                (false, "in sRGB, as a sheet blends it"),
            ] {
                images.push(CheckImage {
                    caption: format!("overlay {}, {how}", frame.id),
                    file: format!(
                        "overlay.{}.{}",
                        frame.id,
                        if linear { "linear" } else { "srgb" }
                    ),
                    image: composite(&frame.image, overlay.over, linear),
                });
            }
            let mut misses = Vec::new();
            if lift.levels > i32::from(overlay.most) {
                misses.push(format!(
                    "it lifts {} {} to {} in linear light, {} levels, past {}, at ({}, {}) of {}",
                    CHANNELS[lift.channel],
                    overlay.over[lift.channel],
                    lift.to,
                    lift.levels,
                    overlay.most,
                    lift.at[0],
                    lift.at[1],
                    frame.id
                ));
            }
            Some(misses)
        })
        .collect()
}

/// The most `image` lifts `over`, laid over it in linear light.
fn lifts(image: &Rgba, over: [u8; 3]) -> Lift {
    let mut top = Lift {
        levels: 0,
        channel: 0,
        to: over[0],
        at: [0, 0],
    };
    for y in 0..image.size[1] {
        for x in 0..image.size[0] {
            let pixel = image.get(x, y);
            if pixel[3] == 0 {
                continue;
            }
            for (channel, (to, under)) in blend(pixel, over, true).into_iter().zip(over).enumerate()
            {
                let levels = i32::from(to) - i32::from(under);
                if levels > top.levels {
                    top = Lift {
                        levels,
                        channel,
                        to,
                        at: [x, y],
                    };
                }
            }
        }
    }
    top
}

/// `pixel` over `over`: in linear light, as an sRGB target blends, or by
/// its sRGB levels, as a sheet does.
fn blend(pixel: [u8; 4], over: [u8; 3], linear: bool) -> [u8; 3] {
    let alpha = f64::from(pixel[3]) / 255.0;
    [0, 1, 2].map(|c| {
        if linear {
            encode(decode(pixel[c]) * alpha + decode(over[c]) * (1.0 - alpha))
        } else {
            (f64::from(pixel[c]) * alpha + f64::from(over[c]) * (1.0 - alpha)).round() as u8
        }
    })
}

/// `image` laid over `over`, opaque.
fn composite(image: &Rgba, over: [u8; 3], linear: bool) -> Rgba {
    let mut pixels = Vec::with_capacity(image.pixels.len());
    for pixel in image.pixels.as_chunks::<4>().0 {
        pixels.extend(blend(*pixel, over, linear));
        pixels.push(255);
    }
    Rgba {
        size: image.size,
        pixels,
    }
}

/// `seams`' settings: the family's scenes whose stills it reads, by name,
/// and the shortest run that misses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Seams {
    pub(super) scenes: Vec<String>,
    least: u32,
}

impl Seams {
    /// The settings read; the error names the field.
    pub(super) fn read(settings: &Map<String, Value>) -> Result<Self, String> {
        let Some(scenes) = settings.get("scenes") else {
            return Err("checks.seams: needs scenes".to_owned());
        };
        let scenes = (scenes.as_array())
            .and_then(|scenes| {
                (scenes.iter())
                    .map(|scene| (scene.as_str()).filter(|scene| !scene.is_empty()))
                    .map(|scene| scene.map(str::to_owned))
                    .collect::<Option<Vec<String>>>()
            })
            .ok_or_else(|| {
                "checks.seams.scenes: must be an array of the family's scene names".to_owned()
            })?;
        let least = match settings.get("least") {
            None => LEAST,
            Some(least) => (least.as_f64())
                .filter(|least| least.fract() == 0.0 && (2.0..=f64::from(u32::MAX)).contains(least))
                .map(|least| least as u32)
                .ok_or_else(|| {
                    "checks.seams.least: must be a whole number of pixels, 2 or more".to_owned()
                })?,
        };
        Ok(Self { scenes, least })
    }
}

/// `seams` on a scene's stills: each run of `least` pixels or more, down a
/// column or along a row, at 60 to 92 % of the luma of both its sides
/// where they agree within 3 %; `None` for a scene with no still, one not
/// shot or reviewed with `--no-scenes`.
pub(super) fn seams(stills: &Stills, seams: &Seams) -> Option<Vec<String>> {
    if stills.frames.is_empty() {
        return None;
    }
    let mut misses = Vec::new();
    for (file, image) in &stills.frames {
        let [width, height] = image.size;
        let lumas: Vec<f64> = (image.pixels.as_chunks::<4>().0.iter())
            .map(|pixel| {
                0.2126 * f64::from(pixel[0])
                    + 0.7152 * f64::from(pixel[1])
                    + 0.0722 * f64::from(pixel[2])
            })
            .collect();
        let luma = |x: u32, y: u32| lumas[y as usize * width as usize + x as usize];
        for x in 1..width.saturating_sub(1) {
            let line = (0..height).map(|y| shade(luma(x, y), luma(x - 1, y), luma(x + 1, y)));
            for (start, end, share) in runs(line, seams.least) {
                misses.push(format!(
                    "column {x}, rows {start} to {end}, at {:.0} % of its sides' luma, in {file}",
                    share * 100.0
                ));
            }
        }
        for y in 1..height.saturating_sub(1) {
            let line = (0..width).map(|x| shade(luma(x, y), luma(x, y - 1), luma(x, y + 1)));
            for (start, end, share) in runs(line, seams.least) {
                misses.push(format!(
                    "row {y}, columns {start} to {end}, at {:.0} % of its sides' luma, in {file}",
                    share * 100.0
                ));
            }
        }
    }
    Some(condensed(misses))
}

/// A pixel's luma as a share of its sides' mean, when it is 60 to 92 % of
/// each and they agree within 3 %.
fn shade(luma: f64, one: f64, other: f64) -> Option<f64> {
    let brighter = one.max(other);
    if brighter <= 0.0 || (one - other).abs() > AGREE * brighter {
        return None;
    }
    let range = SHADE[0]..=SHADE[1];
    (range.contains(&(luma / one)) && range.contains(&(luma / other)))
        .then(|| luma * 2.0 / (one + other))
}

/// The runs of `least` or more shades in `line`: where each starts and
/// ends, and its mean share.
fn runs(line: impl Iterator<Item = Option<f64>>, least: u32) -> Vec<(u32, u32, f64)> {
    let mut found = Vec::new();
    let (mut start, mut length, mut sum) = (0_u32, 0_u32, 0.0);
    for (at, shade) in (0_u32..).zip(line.chain([None])) {
        if let Some(share) = shade {
            if length == 0 {
                (start, sum) = (at, 0.0);
            }
            length += 1;
            sum += share;
        } else {
            if length >= least {
                found.push((start, at - 1, sum / f64::from(length)));
            }
            length = 0;
        }
    }
    found
}

/// An sRGB level as linear light.
pub(super) fn decode(level: u8) -> f64 {
    let c = f64::from(level) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Linear light as the nearest sRGB level, clamped to 0–1.
pub(super) fn encode(linear: f64) -> u8 {
    let c = linear.clamp(0.0, 1.0);
    let c = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (c * 255.0).round() as u8
}

/// `v` at length 1, or as it is at length 0.
pub(super) fn unit(v: [f64; 3]) -> [f64; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if length > 0.0 {
        v.map(|c| c / length)
    } else {
        v
    }
}

/// Linear RGB's luminance (Rec. 709).
fn luminance([r, g, b]: [f64; 3]) -> f64 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}
