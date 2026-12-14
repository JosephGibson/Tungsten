//! Safety-net slab sweep against statics (D-064) and the statics-only grid
//! that answers it once a frame's queries outnumber the statics (D-080).

use super::gather::TileCache;
use super::pairs::{PairGrid, PairSet};
use super::solver::one_way_holds;
use super::{Proxy, ProxyLayers, TouchObs, tile_hit};
use crate::physics::PhysicsConfig;
use crate::physics::broadphase::{ProxyId, SpatialGrid, for_each_distinct_run_in_both};
use crate::physics::collision::{
    Aabb, FACE_ALL, FACE_BOTTOM, FACE_LEFT, FACE_ONE_WAY, FACE_RIGHT, FACE_TOP, sweep_aabb_vs_aabb,
};
use crate::physics::components::Shape;
use crate::physics::events::CollisionEvent;
use glam::Vec2;

/// Statics-only grid for the safety-net sweep (D-080).
///
/// It returns the static candidates a query of the pair grid returns, in the
/// same order, so which grid answers a sweep query is a matter of cost alone.
/// Staging one static costs about as much as one query of the pair grid, so
/// the sweep rents the pair grid until the frame's sweep queries reach the
/// static count and then stages this grid for the rest of the frame. A tile
/// map with a few fast bodies never stages it; thousands of fast bodies
/// between a few walls stage it after a handful of queries. It stages the
/// entity statics; the tiles come from the pair grid's tile grid, which
/// holds them with the same inflation, walked as one grid.
#[derive(Debug, Default)]
pub(super) struct SweepGrid {
    pub(super) grid: SpatialGrid,
    pub(super) staged: bool,
    /// Sweep queries the pair grid answered this frame.
    pub(super) pair_queries: usize,
    /// Static proxies, counted by every pair build.
    pub(super) statics: usize,
}

impl SweepGrid {
    /// Gather changes the proxy set, so staged ids are stale.
    pub(super) fn begin_frame(&mut self) {
        self.staged = false;
        self.pair_queries = 0;
    }

    /// True when this grid answers the next sweep query, staging it first if
    /// the pair grid has answered as many queries as there are statics.
    fn answers_query(&mut self, config: &PhysicsConfig, bodies: &[Proxy]) -> bool {
        if !self.staged {
            if self.pair_queries < self.statics {
                self.pair_queries += 1;
                return false;
            }
            self.stage(config, bodies);
        }
        true
    }

    /// Stage every static entity proxy of `bodies` with the `2·linear_slop`
    /// inflation a pair build gives it, in proxy order. Statics never move
    /// within a frame, so one staging serves every substep; kinematic
    /// proxies move, so they are not statics here.
    pub(super) fn stage(&mut self, config: &PhysicsConfig, bodies: &[Proxy]) {
        let grid = &mut self.grid;
        if (grid.cell_size() - config.broadphase_cell_size).abs() > f32::EPSILON {
            grid.set_cell_size(config.broadphase_cell_size);
        }
        grid.clear();
        // Each static stages once: a distinct grid, walked as the pair
        // grid's are.
        grid.set_distinct();
        let inflation = Vec2::splat(2.0 * config.linear_slop);
        for (id, proxy) in bodies.iter().enumerate() {
            if proxy.is_dynamic || proxy.kinematic {
                continue;
            }
            let mut aabb = proxy.world_aabb();
            aabb.half_extents += inflation;
            grid.insert(id as ProxyId, &aabb);
        }
        self.staged = true;
    }

    /// The statics overlapping `query`, the tiles' from `pairs`' tile grid,
    /// in the pair grid's order.
    fn query(&mut self, pairs: &mut PairGrid, query: &Aabb, out: &mut Vec<ProxyId>) {
        out.clear();
        // With no tiles and a few statics, test their cells before walking:
        // a body away from the walls meets nothing (the test stays out of
        // the walk, whose inlined code `build_pairs` shares).
        if pairs.tiles.misses_few(query, 0) && self.grid.misses_few(query, 8) {
            return;
        }
        self.grid.prepare();
        pairs.tiles.prepare();
        for_each_distinct_run_in_both(
            &self.grid,
            &pairs.tiles,
            pairs.tile_base,
            query,
            |mut run| run.each(None, |id| out.push(id)),
        );
    }
}

/// Safety-net slab sweep (D-064): clamp fast dynamics to the first static
/// sweep hit. Speculative contacts are the primary CCD; this pass only
/// catches trajectories the pair admission never saw — velocity injected by
/// the solver after contacts were built (impulse chains, deep-recovery bias).
/// Static circles promote conservatively to their bounding squares.
///
/// Only statics can be hit, never a kinematic body, and only those whose
/// layers meet the body's. The pair grid answers the query until the
/// statics-only grid is worth staging (D-080); both return the same statics
/// in the same order, so the first hit is the same. A move that ends within
/// `4 · linear_slop` past the face it enters, and within its smallest half
/// extent, is left to the contacts (D-064). Each clamp's event names
/// the speed it stopped and a tile's cell, and with `touches`, the contact
/// record's, it is a touch too.
#[allow(clippy::too_many_arguments)]
pub(super) fn speculative_pass(
    config: &PhysicsConfig,
    proxies: &mut [Proxy],
    bodies: usize,
    layers: &ProxyLayers,
    grid: &mut PairGrid,
    static_grid: &mut SweepGrid,
    candidates: &mut Vec<ProxyId>,
    events: &mut Vec<CollisionEvent>,
    sent: &mut PairSet,
    tiles: &TileCache,
    mut touches: Option<&mut Vec<TouchObs>>,
) {
    const BACKOFF: f32 = 1.0e-3;
    let slack = 4.0 * config.linear_slop;

    // Tile proxies are never dynamic: only the entity proxies sweep.
    for a_idx in 0..bodies {
        let proxy = &proxies[a_idx];
        if !proxy.is_dynamic {
            continue;
        }
        let min_extent = proxy.min_half_extent();
        if min_extent <= 0.0 {
            continue;
        }
        let travel_sq = (proxy.center - proxy.prev_center).length_squared();
        // Travel beyond the smallest half-extent can skip a thin wall
        // (`D-064`); compared squared.
        if travel_sq <= min_extent * min_extent {
            continue;
        }

        let swept = proxy.swept_aabb();
        if static_grid.answers_query(config, &proxies[..bodies]) {
            static_grid.query(grid, &swept, candidates);
        } else {
            grid.query(&swept, Some(a_idx as ProxyId), candidates);
        }

        let a_prev = proxy.prev_center;
        let a_cur = proxy.center;
        let a_half = proxy.half_extents();

        let mut best: Option<(f32, Vec2, usize)> = None;
        for &b_id in candidates.iter() {
            let b_idx = b_id as usize;
            let target = &proxies[b_idx];
            if target.is_dynamic || target.kinematic || !layers.meet(a_idx, b_idx) {
                continue;
            }
            let b_half = match target.shape {
                Shape::Aabb { half_extents } => half_extents,
                // Conservative circle->AABB promotion: the bounding square
                // can clamp a diagonal pass slightly early; acceptable for a
                // last-resort net.
                Shape::Circle { radius } => Vec2::splat(radius),
            };
            // A slope cell is swept as its polygon under its mask, a masked
            // side a rounding behind the face entering through the face as
            // the casts do; every other static as a box.
            let hit = if target.slope != 0 {
                let poly = super::slope::polygon(target.slope, target.center, b_half);
                super::slope::box_sweep(a_prev, a_cur, a_half, &poly, target.face_mask)
            } else {
                sweep_aabb_vs_aabb(a_prev, a_cur, a_half, target.center, b_half)
            };
            if let Some((t, n)) = hit {
                // A sweep that starts touching the static is no hit, as one
                // that starts overlapping is none: the narrow phase holds a
                // body at 0 px, where a clamp to `t = 0` would undo its
                // whole move along the face.
                if t <= 0.0 {
                    continue;
                }
                // Skip hits on internal tile faces; a slope's face is always
                // exposed.
                let face_bit = if n.x != 0.0 && n.y != 0.0 {
                    FACE_ALL
                } else if n.x < 0.0 {
                    FACE_LEFT
                } else if n.x > 0.0 {
                    FACE_RIGHT
                } else if n.y < 0.0 {
                    FACE_TOP
                } else {
                    FACE_BOTTOM
                };
                if target.face_mask & face_bit == 0 && face_bit != FACE_ALL {
                    continue;
                }
                // A one-way tile stops a body through its top face alone,
                // one whose previous bottom lay above it, within the narrow
                // phase's slack.
                if target.face_mask & FACE_ONE_WAY != 0
                    && (face_bit != FACE_TOP
                        || a_prev.y + a_half.y > target.center.y - b_half.y + slack)
                {
                    continue;
                }
                // A move that ends within the narrow phase's slack past the
                // face, and within the body's smallest half extent, is no
                // hit: the next substep's contact holds the body there, as
                // it holds one it admitted, where a clamp to `t` would undo
                // the move's slide along the face (a one-way top by the
                // admission's own test).
                let depth = (1.0 - t) * -(a_cur - a_prev).dot(n);
                let held = if target.face_mask & FACE_ONE_WAY != 0 {
                    one_way_holds(proxy, a_cur, target, target.center, n, slack)
                } else {
                    depth <= slack
                };
                if held && depth <= min_extent {
                    continue;
                }
                if best.is_none_or(|(best_t, _, _)| t < best_t) {
                    best = Some((t, n, b_idx));
                }
            }
        }

        let Some((t_hit, normal, b_idx)) = best else {
            continue;
        };
        let t_safe = (t_hit - BACKOFF).max(0.0);
        let clamped = a_prev + (a_cur - a_prev) * t_safe;
        proxies[a_idx].center = clamped;

        // Reflect closing velocity along contact normal.
        let v = proxies[a_idx].velocity;
        let v_along_normal = v.dot(normal);
        if v_along_normal < 0.0 {
            let restitution = proxies[a_idx].restitution;
            let impulse = -(1.0 + restitution) * v_along_normal;
            proxies[a_idx].velocity = v + normal * impulse;
        }
        let speed = (-v_along_normal).max(0.0);
        if let Some(touches) = touches.as_deref_mut() {
            touches.push(TouchObs {
                a: a_idx as u32,
                b: b_idx as u32,
                normal,
                speed,
            });
        }

        // The clamp sends the pair's event unless the pair sent one this
        // step, from the pair loop or from an earlier clamp (D-270).
        if sent.insert(a_idx as u32, b_idx as u32)
            && let Some(a_entity) = proxies[a_idx].entity
        {
            events.push(CollisionEvent {
                a: a_entity,
                b: proxies[b_idx].entity,
                normal,
                penetration: 0.0,
                speed,
                tile: tile_hit(tiles, bodies, b_idx, &proxies[b_idx]),
            });
        }
    }
}
