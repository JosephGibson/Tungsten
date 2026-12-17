//! Threat and cover (redo 8.2's second plan, §2.7, P8-10): a mind's threat,
//! the freshest hostile record of its perception's memory, and cover
//! points on the terrain: places a holder's footprint stands beside a
//! blocked cell that blocks its line to the threat, each offered to its
//! mind as an advert of one place. With no grid (redo 8.4), as a side
//! view's holder has, cover is a body's own: a spot is covered when its
//! line to the threat meets a tile or the collider of its advert's object,
//! so a crate's adverts either side cover from the side the crate shields.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::physics::{SpatialFilter, cast_ray_where};
use tungsten_core::{Entity, World};

use super::mind::MindEntry;
use super::perception::Perception;
use super::smart::Advert;
use crate::motion::drive::centre_of;
use crate::nav::grid::{Grid, NavGrids, Sight, footprint};
use crate::nav::navigator::{Navigator, body_size, mover_filter};
use crate::nav::walker::Walker;

/// How many cells past a footprint's edge a cover walk reads.
const COVER_REACH: f32 = 2.0;
/// The most cover points a mind's `cover` gathers.
const MOST_POINTS: u32 = 64;

/// A mind's threat (redo 8.2's second plan): its target, where it was
/// sensed and how long ago.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Threat {
    pub(crate) target: Option<Entity>,
    pub(crate) point: Vec2,
    pub(crate) age: f32,
}

/// `holder`'s threat: the freshest record of its perception's memory whose
/// target lives and passes its entry's `hostile`, by the target's tags and
/// `holder`'s stance toward it; a noise with no living source counts none.
pub(crate) fn threat_of(world: &World, holder: Entity, entry: &MindEntry) -> Option<Threat> {
    let perception = world.get::<Perception>(holder)?;
    perception
        .memory()
        .iter()
        .filter(|record| {
            record.target().is_some_and(|target| {
                world.is_alive(target)
                    && entry
                        .hostile
                        .as_ref()
                        .is_none_or(|hostile| hostile.matches(world, holder, target))
            })
        })
        .min_by(|a, b| a.age().total_cmp(&b.age()))
        .map(|record| Threat {
            target: record.target(),
            point: record.point(),
            age: record.age(),
        })
}

/// A cover point's square on its grid: its top-left cell and side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Square {
    pub(crate) col: u16,
    pub(crate) row: u16,
    pub(crate) k: u8,
}

impl Square {
    /// Whether it shares a cell with `other`.
    pub(crate) fn overlaps(self, other: Square) -> bool {
        let (a, b) = (
            (u32::from(self.col), u32::from(self.row), u32::from(self.k)),
            (
                u32::from(other.col),
                u32::from(other.row),
                u32::from(other.k),
            ),
        );
        a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.2 && b.1 < a.1 + a.2
    }
}

/// A mind's `cover` (redo 8.2's second plan): with a threat, the cover
/// points within `radius` of the holder, nearest first, at most `max`,
/// each an advert of the template `advert` with one place at its
/// footprint's centre.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "CoverFields", into = "CoverFields")]
pub(crate) struct CoverRule {
    pub(crate) advert: Advert,
    pub(crate) radius: f32,
    pub(crate) max: u32,
}

/// A mind's `cover` as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CoverFields {
    advert: CoverAdvert,
    #[serde(default = "cover_radius")]
    radius: f32,
    #[serde(default = "cover_max")]
    max: u32,
}

/// A cover advert's template as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CoverAdvert {
    id: String,
    #[serde(default)]
    tags: Vec<String>,
    behaviour: String,
    #[serde(default)]
    hours: f32,
}

fn cover_radius() -> f32 {
    256.0
}

fn cover_max() -> u32 {
    16
}

impl TryFrom<CoverFields> for CoverRule {
    type Error = String;

    fn try_from(fields: CoverFields) -> Result<Self, Self::Error> {
        let CoverAdvert {
            id,
            tags,
            behaviour,
            hours,
        } = fields.advert;
        if id.is_empty() || behaviour.is_empty() {
            return Err("cover.advert: its `id` and `behaviour`".into());
        }
        if !(hours.is_finite() && hours >= 0.0) {
            return Err(format!(
                "cover.advert.hours: {hours} is not finite and at least 0"
            ));
        }
        if !(fields.radius.is_finite() && fields.radius > 0.0) {
            return Err(format!(
                "cover.radius: must be finite and > 0 (got {})",
                fields.radius
            ));
        }
        if !(1..=MOST_POINTS).contains(&fields.max) {
            return Err(format!("cover.max: {}, 1 to {MOST_POINTS}", fields.max));
        }
        Ok(Self {
            advert: Advert::new(id, behaviour).with_tags(tags).with_hours(hours),
            radius: fields.radius,
            max: fields.max,
        })
    }
}

impl From<CoverRule> for CoverFields {
    fn from(rule: CoverRule) -> Self {
        Self {
            advert: CoverAdvert {
                id: rule.advert.id().to_owned(),
                tags: rule.advert.tags().to_vec(),
                behaviour: rule.advert.behaviour().to_owned(),
                hours: rule.advert.hours(),
            },
            radius: rule.radius,
            max: rule.max,
        }
    }
}

/// `holder`'s grid, its navigator's for its mover's filter, as last built,
/// and its footprint's side on it.
pub(crate) fn grid_of(world: &World, holder: Entity, at: Vec2) -> Option<(&Grid, u8)> {
    let grids = world.get_resource::<NavGrids>()?;
    let grid = grids.built_at(at, Sight::of(&mover_filter(world, holder)))?;
    Some((grid, footprint(body_size(world, holder), grid.cell)))
}

/// Builds `holder`'s grid at `at` when the World has none yet, as its
/// navigator's first search would, the resource kept in place.
pub(crate) fn build_grid(world: &mut World, holder: Entity, at: Vec2) {
    let sight = Sight::of(&mover_filter(world, holder));
    let Some(grids) = world.get_resource_mut::<NavGrids>() else {
        return;
    };
    let mut grids = std::mem::take(grids);
    grids.refresh(world);
    grids.grid_at(world, at, sight);
    *world.resource_mut::<NavGrids>() = grids;
}

/// Whether the cell at `(col, row)` is on `grid` and blocked.
fn blocked(grid: &Grid, col: i64, row: i64) -> bool {
    col >= 0
        && row >= 0
        && col < i64::from(grid.width)
        && row < i64::from(grid.height)
        && grid.blocked[grid.index(col as u32, row as u32)] != 0
}

/// Whether a cell sharing a side with `square` is blocked.
fn beside_blocked(grid: &Grid, square: Square) -> bool {
    let (col, row, k) = (
        i64::from(square.col),
        i64::from(square.row),
        i64::from(square.k),
    );
    (0..k).any(|i| {
        blocked(grid, col - 1, row + i)
            || blocked(grid, col + k, row + i)
            || blocked(grid, col + i, row - 1)
            || blocked(grid, col + i, row + k)
    })
}

/// Whether `holder` stands side on (redo 8.4): a walker drives it and no
/// navigator, so its mind builds no grid and reads cover by [`shielded`].
pub(crate) fn side_on(world: &World, holder: Entity) -> bool {
    world.has::<Walker>(holder) && !world.has::<Navigator>(holder)
}

/// Whether `spot` is covered from `threat` with no grid (redo 8.4): the
/// segment between them meets a tile or the collider of `object`, the
/// advert's own. A spot inside either reads no cover from it, a ray
/// starting past what it starts in: a cover advert's spot stands beside
/// its object.
pub(crate) fn shielded(world: &World, object: Entity, spot: Vec2, threat: Vec2) -> bool {
    let toward = threat - spot;
    let length = toward.length();
    if length <= f32::EPSILON {
        return false;
    }
    cast_ray_where(
        world,
        spot,
        toward / length,
        length,
        &SpatialFilter::new(),
        |hit| hit.entity.is_none_or(|entity| entity == object),
    )
    .is_some()
}

/// Whether `square` is covered from `threat`: the grid walk from its
/// centre toward the threat meets a blocked cell within two cells of its
/// edge, before the threat.
pub(crate) fn covered(grid: &Grid, square: Square, threat: Vec2) -> bool {
    let index = grid.index(u32::from(square.col), u32::from(square.row));
    let centre = grid.footprint_centre(index, square.k);
    // In cell units, the grid's cells unit squares.
    let from = (centre - grid.origin) / grid.cell;
    let to = (threat - grid.origin) / grid.cell;
    let toward = to - from;
    let length = toward.length();
    if length <= f32::EPSILON {
        return false;
    }
    let dir = toward / length;
    let half = f32::from(square.k) * 0.5;
    let exit = half / dir.x.abs().max(dir.y.abs());
    let reach = (exit + COVER_REACH).min(length);
    // Amanatides–Woo through the cells the ray crosses.
    let (mut col, mut row) = (from.x.floor() as i64, from.y.floor() as i64);
    let step_x: i64 = if dir.x > 0.0 { 1 } else { -1 };
    let step_y: i64 = if dir.y > 0.0 { 1 } else { -1 };
    let next = |at: f32, cell: i64, step: i64, d: f32| -> f32 {
        if d == 0.0 {
            f32::INFINITY
        } else {
            let edge = if step > 0 {
                cell as f32 + 1.0
            } else {
                cell as f32
            };
            (edge - at) / d
        }
    };
    let mut t_x = next(from.x, col, step_x, dir.x);
    let mut t_y = next(from.y, row, step_y, dir.y);
    let delta_x = if dir.x == 0.0 {
        f32::INFINITY
    } else {
        1.0 / dir.x.abs()
    };
    let delta_y = if dir.y == 0.0 {
        f32::INFINITY
    } else {
        1.0 / dir.y.abs()
    };
    let inside = |col: i64, row: i64| {
        col >= i64::from(square.col)
            && row >= i64::from(square.row)
            && col < i64::from(square.col) + i64::from(square.k)
            && row < i64::from(square.row) + i64::from(square.k)
    };
    loop {
        let t = t_x.min(t_y);
        if t > reach {
            return false;
        }
        if t_x < t_y {
            col += step_x;
            t_x += delta_x;
        } else {
            row += step_y;
            t_y += delta_y;
        }
        if col < 0 || row < 0 || col >= i64::from(grid.width) || row >= i64::from(grid.height) {
            return false;
        }
        if !inside(col, row) && blocked(grid, col, row) {
            return true;
        }
    }
}

/// The cover points of a `k`-cell footprint on `grid` within `radius` of
/// `centre` from `threat`, each its square and spot, nearest first, ties by
/// cell index.
pub(crate) fn points(
    grid: &Grid,
    k: u8,
    centre: Vec2,
    threat: Vec2,
    radius: f32,
    out: &mut Vec<(f32, Square, Vec2)>,
) {
    out.clear();
    let side = u32::from(k);
    if grid.width < side || grid.height < side {
        return;
    }
    let low = ((centre - Vec2::splat(radius) - grid.origin) / grid.cell).floor();
    let high = ((centre + Vec2::splat(radius) - grid.origin) / grid.cell).ceil();
    let cols = (low.x.max(0.0) as u32)..=(high.x.max(0.0) as u32).min(grid.width - side);
    let rows = (low.y.max(0.0) as u32)..=(high.y.max(0.0) as u32).min(grid.height - side);
    for row in rows {
        for col in cols.clone() {
            let index = grid.index(col, row);
            if !grid.holds(index, k) {
                continue;
            }
            let spot = grid.footprint_centre(index, k);
            let distance = spot.distance(centre);
            if distance > radius {
                continue;
            }
            let (Ok(c), Ok(r)) = (u16::try_from(col), u16::try_from(row)) else {
                continue;
            };
            let square = Square { col: c, row: r, k };
            if beside_blocked(grid, square) && covered(grid, square, threat) {
                out.push((distance, square, spot));
            }
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
}

/// The cover points `holder` would take from a threat at `threat` within
/// `radius` of it (redo 8.2's second plan, P8-10): on its navigator's grid
/// as last built, each the centre of a free footprint of its box beside a
/// blocked cell that blocks the walk toward the threat within two cells of
/// its edge, nearest first. Empty without a grid there or a centre.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::{World};
/// use tungsten_kit::cover_points;
///
/// let mut world = World::new();
/// let holder = world.spawn_with((tungsten_core::physics::Position(Vec2::ZERO),));
/// assert!(cover_points(&world, holder, Vec2::new(100.0, 0.0), 256.0).is_empty(), "no grid");
/// ```
#[must_use]
pub fn cover_points(world: &World, holder: Entity, threat: Vec2, radius: f32) -> Vec<Vec2> {
    let Some(centre) = centre_of(world, holder) else {
        return Vec::new();
    };
    let Some((grid, k)) = grid_of(world, holder, centre) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    points(grid, k, centre, threat, radius, &mut out);
    out.into_iter().map(|(_, _, spot)| spot).collect()
}

#[cfg(test)]
#[path = "../tests/cover.rs"]
mod tests;
