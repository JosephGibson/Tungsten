//! PNG through the workspace's `image`, PNG only (`D-338`): `asset build`
//! compares a PNG by its size and decoded pixels, since zlib builds write
//! different bytes for the same pixels, and writes placeholders and the
//! review page's images (redo 8.16).

use anyhow::{Context, bail};
use image::{ImageFormat, RgbaImage};

/// A decoded image: its `[width, height]` and its RGBA bytes, rows top
/// first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rgba {
    pub(crate) size: [u32; 2],
    pub(crate) pixels: Vec<u8>,
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "placeholders draw PNGs (redo 8.16, Step 4)")
)]
impl Rgba {
    /// A `size` image of `pixel` everywhere.
    pub(crate) fn filled(size: [u32; 2], pixel: [u8; 4]) -> Self {
        let count = size[0] as usize * size[1] as usize;
        Self {
            size,
            pixels: pixel.repeat(count),
        }
    }

    /// The pixel at `x`, `y`.
    pub(crate) fn get(&self, x: u32, y: u32) -> [u8; 4] {
        let at = (y as usize * self.size[0] as usize + x as usize) * 4;
        self.pixels[at..at + 4].try_into().expect("4 bytes")
    }

    /// Sets the pixel at `x`, `y`; one outside the image is left out.
    pub(crate) fn set(&mut self, x: u32, y: u32, pixel: [u8; 4]) {
        if x < self.size[0] && y < self.size[1] {
            let at = (y as usize * self.size[0] as usize + x as usize) * 4;
            self.pixels[at..at + 4].copy_from_slice(&pixel);
        }
    }
}

/// Decodes a PNG to RGBA, 8 bits a channel.
pub(crate) fn decode(bytes: &[u8]) -> anyhow::Result<Rgba> {
    let image = image::load_from_memory_with_format(bytes, ImageFormat::Png)
        .context("not a PNG that decodes")?
        .to_rgba8();
    Ok(Rgba {
        size: [image.width(), image.height()],
        pixels: image.into_raw(),
    })
}

/// Encodes `image` as an RGBA PNG; the same image gives the same bytes.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "placeholders write PNGs (redo 8.16, Step 4)")
)]
pub(crate) fn encode(image: &Rgba) -> anyhow::Result<Vec<u8>> {
    let [width, height] = image.size;
    if image.pixels.len() != width as usize * height as usize * 4 {
        bail!("{width}x{height} RGBA takes {} bytes", width * height * 4);
    }
    let buffer = RgbaImage::from_raw(width, height, image.pixels.clone())
        .context("the pixels fit no image")?;
    let mut bytes = std::io::Cursor::new(Vec::new());
    buffer
        .write_to(&mut bytes, ImageFormat::Png)
        .context("cannot encode the PNG")?;
    Ok(bytes.into_inner())
}

/// Whether two PNGs hold the same size and pixels, whatever their bytes;
/// `false` when either does not decode.
pub(crate) fn same_pixels(a: &[u8], b: &[u8]) -> bool {
    a == b
        || match (decode(a), decode(b)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
}

#[cfg(test)]
#[path = "tests/png.rs"]
mod tests;
