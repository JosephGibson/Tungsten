//! Normal maps and emissive masks derived from a sprite's own pixels (redo
//! 8.3): example 01's arithmetic, in its order of operations, in `f64`, each
//! channel rounded half to even, so a recipe with 01's numbers, the
//! defaults, gives 01's maps. Each map reads the pixels it is given alone: a
//! sprite's image, a sheet's cell or an Aseprite frame.

/// How a normal map derives from its sprite's pixels (redo 8.3).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum NormalRecipe {
    /// From the silhouette: a pixel tilts toward its clearer neighbours by
    /// the difference of its four neighbours' alpha times `edge`, plus a
    /// dome across the image times `dome`; a neighbour past the edge is the
    /// pixel itself.
    Bevel {
        /// The neighbours' weight, finite and at least 0.
        edge: f64,
        /// The dome's weight, finite and at least 0.
        dome: f64,
    },
    /// From the shading: a pixel's height is its luminance, from 0 to 1
    /// over the drawn pixels, and its tilt the slope between its
    /// neighbours times `scale`. An image drawn to every pixel wraps at its
    /// edges; in another, a pixel past the edge or clear is at height 0.
    Relief {
        /// The slope's weight, finite and above 0.
        scale: f64,
    },
}

impl NormalRecipe {
    /// A bevel by 01's numbers: `edge` 0.6 and `dome` 0.25.
    pub const BEVEL: Self = Self::Bevel {
        edge: 0.6,
        dome: 0.25,
    };

    /// A relief by 01's number: `scale` 1.1.
    pub const RELIEF: Self = Self::Relief { scale: 1.1 };

    /// The normal map of `rgba`, `width × height` RGBA pixels, by this
    /// recipe: [`bevel`] or [`relief`].
    ///
    /// # Panics
    ///
    /// When `rgba` is not `width × height` pixels.
    #[must_use]
    pub fn derive(self, rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
        match self {
            Self::Bevel { edge, dome } => bevel(rgba, width, height, edge, dome),
            Self::Relief { scale } => relief(rgba, width, height, scale),
        }
    }
}

/// An emissive mask derived from its sprite's pixels (redo 8.3): a pixel
/// that is exactly one of `colors`, its alpha included, glows in its own
/// colour; a clear pixel never does.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct EmissiveRecipe {
    /// The colours that glow, RGBA.
    pub colors: Vec<[u8; 4]>,
}

impl EmissiveRecipe {
    /// A recipe glowing at `colors`, RGBA.
    #[must_use]
    pub fn new(colors: Vec<[u8; 4]>) -> Self {
        Self { colors }
    }

    /// The emissive mask of `rgba`'s pixels: [`emissive`].
    ///
    /// # Panics
    ///
    /// When `rgba` is not whole RGBA pixels.
    #[must_use]
    pub fn derive(&self, rgba: &[u8]) -> Vec<u8> {
        emissive(rgba, &self.colors)
    }
}

/// The maps a sprite derives from its own pixels (redo 8.3): its entry's
/// recipes, each `None` where the entry names a file or nothing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapRecipes {
    /// The normal map's.
    pub normal: Option<NormalRecipe>,
    /// The emissive mask's.
    pub emissive: Option<EmissiveRecipe>,
}

impl MapRecipes {
    /// Whether it derives neither map.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.normal.is_none() && self.emissive.is_none()
    }
}

/// A clear pixel's normal: flat, and as clear as its pixel.
const CLEAR_NORMAL: [u8; 4] = [128, 128, 255, 0];

/// Checks that `rgba` is `width × height` RGBA pixels and gives the sides.
fn sides(rgba: &[u8], width: u32, height: u32) -> (usize, usize) {
    let bytes = width as usize * height as usize * 4;
    assert_eq!(
        rgba.len(),
        bytes,
        "{width} x {height} RGBA pixels take {bytes} bytes, not {}",
        rgba.len()
    );
    (width as usize, height as usize)
}

/// A normal's texel for tilt `(nx, ny)` and the pixel's `alpha`: each
/// channel `128 + 127 · n / |(nx, ny, 1)|`, the blue's `n` 1, rounded half
/// to even.
fn encode(nx: f64, ny: f64, alpha: u8) -> [u8; 4] {
    let length = (nx * nx + ny * ny + 1.0).sqrt();
    let channel = |n: f64| (128.0 + 127.0 * n / length).round_ties_even() as u8;
    [
        channel(nx),
        channel(ny),
        (128.0 + 127.0 / length).round_ties_even() as u8,
        alpha,
    ]
}

/// The bevel normal map of `rgba`, `width × height` RGBA pixels, by
/// [`NormalRecipe::Bevel`]'s rule: a clear pixel `(128, 128, 255, 0)`,
/// another its tilt encoded with its alpha.
///
/// # Panics
///
/// When `rgba` is not `width × height` pixels.
#[must_use]
pub fn bevel(rgba: &[u8], width: u32, height: u32, edge: f64, dome: f64) -> Vec<u8> {
    let (width, height) = sides(rgba, width, height);
    let alpha = |x: usize, y: usize| rgba[(y * width + x) * 4 + 3];
    let weight = |x: usize, y: usize| f64::from(alpha(x, y)) / 255.0;
    let mut out = Vec::with_capacity(rgba.len());
    for y in 0..height {
        for x in 0..width {
            if alpha(x, y) == 0 {
                out.extend_from_slice(&CLEAR_NORMAL);
                continue;
            }
            let left = weight(x.saturating_sub(1), y);
            let right = weight((x + 1).min(width - 1), y);
            let up = weight(x, y.saturating_sub(1));
            let down = weight(x, (y + 1).min(height - 1));
            let nx = (left - right) * edge + (x as f64 / width as f64 - 0.5) * dome;
            let ny = (up - down) * edge + (y as f64 / height as f64 - 0.5) * dome;
            out.extend_from_slice(&encode(nx, ny, alpha(x, y)));
        }
    }
    out
}

/// The relief normal map of `rgba`, `width × height` RGBA pixels, by
/// [`NormalRecipe::Relief`]'s rule: a clear pixel `(128, 128, 255, 0)`,
/// another its tilt encoded with its alpha.
///
/// # Panics
///
/// When `rgba` is not `width × height` pixels.
#[must_use]
pub fn relief(rgba: &[u8], width: u32, height: u32, scale: f64) -> Vec<u8> {
    let (width, height) = sides(rgba, width, height);
    // Each drawn pixel's luminance, then from 0 to 1 over the drawn ones.
    let mut heights: Vec<Option<f64>> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .map(|px| {
            let [red, green, blue] = [px[0], px[1], px[2]].map(f64::from);
            (px[3] != 0).then_some(0.3 * red + 0.59 * green + 0.11 * blue)
        })
        .collect();
    let drawn = || heights.iter().flatten().copied();
    let (Some(low), Some(high)) = (drawn().reduce(f64::min), drawn().reduce(f64::max)) else {
        return CLEAR_NORMAL.repeat(width * height);
    };
    let span = (high - low).max(1.0);
    for level in heights.iter_mut().flatten() {
        *level = (*level - low) / span;
    }
    let wraps = heights.iter().all(Option::is_some);
    let at = |x: isize, y: isize| -> f64 {
        let (x, y) = if wraps {
            (x.rem_euclid(width as isize), y.rem_euclid(height as isize))
        } else if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
            return 0.0;
        } else {
            (x, y)
        };
        heights[y as usize * width + x as usize].unwrap_or(0.0)
    };
    let mut out = Vec::with_capacity(rgba.len());
    for y in 0..height {
        for x in 0..width {
            let alpha = rgba[(y * width + x) * 4 + 3];
            if alpha == 0 {
                out.extend_from_slice(&CLEAR_NORMAL);
                continue;
            }
            let (x, y) = (x as isize, y as isize);
            let nx = (at(x - 1, y) - at(x + 1, y)) * scale;
            let ny = (at(x, y - 1) - at(x, y + 1)) * scale;
            out.extend_from_slice(&encode(nx, ny, alpha));
        }
    }
    out
}

/// The emissive mask of `rgba`'s pixels by [`EmissiveRecipe`]'s rule: a
/// drawn pixel that is exactly one of `colors` `(r, g, b, 255)`, every
/// other pixel `(0, 0, 0, 255)`.
///
/// # Panics
///
/// When `rgba` is not whole RGBA pixels.
#[must_use]
pub fn emissive(rgba: &[u8], colors: &[[u8; 4]]) -> Vec<u8> {
    let (pixels, rest) = rgba.as_chunks::<4>();
    assert!(
        rest.is_empty(),
        "{} bytes are not whole RGBA pixels",
        rgba.len()
    );
    let mut out = Vec::with_capacity(rgba.len());
    for px in pixels {
        if px[3] != 0 && colors.contains(px) {
            out.extend_from_slice(&[px[0], px[1], px[2], 255]);
        } else {
            out.extend_from_slice(&[0, 0, 0, 255]);
        }
    }
    out
}

#[cfg(test)]
#[path = "../tests/assets/derive.rs"]
mod tests;
