//! Particle lifecycle: count refresh -> emit -> tick -> command flush -> event flush.
//!
//! Spawn/despawn visibility waits for command flush; burst/drain events flush after it.
//!
//! M31 (`D-093`): a config with `render.kind = "mesh"` spawns `MeshParticle`
//! in place of `Sprite`; `extract_mesh_particles` batches those entities per
//! mesh for the renderer's instanced draw.
//!
//! Redo 8.12 (`D-333`): under the isometric view (`Orientation`) a
//! particle's position and velocity stay on the ground, and its config's
//! `gravity` and the launch velocity a spawn samples (a direction override's
//! included) read as screen vectors: the tick adds `to_ground` of the
//! gravity and a spawn stores `to_ground` of its velocity, so each particle
//! moves on the screen as its config says. A start colour's direction curve
//! reads the sampled screen velocity; a stop's ray and an attractor's pull
//! stay on the ground. A stretched sprite lies along `to_view` of its
//! velocity, and a mesh particle's instance draws at `to_view` of its point.
//!
//! Redo 8.13 (`D-321`): under a `Floors` table an emitter gives its
//! particles its `Floor` at spawn, and a stop's ray meets its layers on
//! that floor. Sprite particles are sprites, lifted,
//! banded and hidden by the sprite extract; a mesh particle draws after
//! every sprite batch, outside the bands, so its instance is lifted by its
//! floor's lift and left out on a floor the view hides or below the
//! focus's.

use std::collections::HashSet;
use std::sync::Arc;

use glam::Vec2;

use tungsten_core::assets::particle::{LayerRef, ParticleStop, StartColor};
use tungsten_core::physics::{PhysicsLayers, SpatialFilter, cast_ray};
use tungsten_core::{
    AnimationRegistry, AssetRegistry, CommandBuffer, Curve, EmissionKind, Entity, EventQueue,
    Floor, Floors, InitialVelocity, MeshParticle, Orientation, Particle, ParticleActive,
    ParticleBudget, ParticleConfig, ParticleConfigRegistry, ParticleEmitter, ParticleEmitterState,
    ParticleMeshAssetId, ParticleMeshRegistry, ParticleRender, PendingEntity, Range, Sprite,
    SpriteAssetId, Time, Transform, Visibility, With, World, WorldRngSeed, floor_filter, floor_of,
};
use tungsten_render::{MeshParticleBatch, MeshParticleInstance};

/// Redo 7.9: the attracting emitters' positions this frame, which
/// `particle_emit_system` fills and the tick reads; inserted with the first
/// attracting emitter and kept, so a warm frame allocates nothing.
#[derive(Default)]
pub(crate) struct ParticleScratch {
    attractors: Vec<(Entity, Vec2)>,
}

/// Discrete emission event; `count` is post-budget clipping.
#[derive(Debug, Clone, Copy)]
pub struct ParticleBurstEmitted {
    pub emitter: Entity,
    pub count: u32,
}

/// One-shot event after emitter drains and live particles age out.
#[derive(Debug, Clone, Copy)]
pub struct ParticleSystemDrained {
    pub emitter: Entity,
}

/// Rebuild active counts before emission budget clipping.
pub fn particle_count_refresh_system(world: &mut World) {
    for (_e, state, _emitter) in
        world.query_mut::<(Entity, &mut ParticleEmitterState, &mut ParticleEmitter)>()
    {
        state.active_count = 0;
    }

    // Owner writes are random-access; gather owners columnar first.
    let mut total: u32 = 0;
    let mut owners: Vec<Entity> = Vec::new();
    for (_p_ent, particle) in world.query::<(Entity, &Particle)>() {
        total = total.saturating_add(1);
        if let Some(owner) = particle.emitter {
            owners.push(owner);
        }
    }
    for owner in owners {
        if let Some(state) = world.get_mut::<ParticleEmitterState>(owner) {
            state.active_count = state.active_count.saturating_add(1);
        }
    }

    if let Some(active) = world.get_resource_mut::<ParticleActive>() {
        active.count = total;
    }
}

/// A config's `render`, resolved for one emitter's spawns this frame.
#[derive(Clone, Copy)]
enum SpawnRender {
    Quad(SpriteAssetId),
    Mesh(ParticleMeshAssetId),
}

/// The draw component a new particle carries.
enum ParticleDraw {
    Sprite(Sprite),
    Mesh(MeshParticle),
}

/// Emit particles via command buffer; discrete emissions enqueue burst events.
///
/// A config's sprite or mesh name is resolved once per emitting emitter per frame.
/// A sprite name is interned, so one a later reload registers draws from then on;
/// an unknown mesh name logs a warning and that emitter emits nothing this frame.
pub fn particle_emit_system(world: &mut World) {
    let dt = world.get_resource::<Time>().map_or(0.0, Time::delta);
    // Under the isometric view a launch velocity is a screen vector.
    let orientation = Orientation::of(world);

    let budget = world
        .get_resource::<ParticleBudget>()
        .copied()
        .unwrap_or_default();
    let mut global_active = world
        .get_resource::<ParticleActive>()
        .map_or(0, |a| a.count);

    let emitter_entities = world
        .query_filtered::<Entity, (
            With<ParticleEmitter>,
            With<ParticleEmitterState>,
            With<Transform>,
        )>()
        .collect::<Vec<_>>();
    if let Some(scratch) = world.get_resource_mut::<ParticleScratch>() {
        scratch.attractors.clear();
    }

    for emitter_ent in emitter_entities {
        let Some(emitter) = world.get::<ParticleEmitter>(emitter_ent).copied() else {
            continue;
        };
        let (config_id, seed_override) = (emitter.config, emitter.seed_override);

        // Redo 7.9: a changed config takes its snapshot now, keeping the
        // emitter's random stream; a reload alone changes no live emitter.
        let changed = world
            .get::<ParticleEmitterState>(emitter_ent)
            .is_some_and(|s| s.first_tick_done && s.snapshot_of.is_some_and(|of| of != config_id));
        if changed {
            let snapshot = world
                .get_resource::<ParticleConfigRegistry>()
                .and_then(|r| r.get(config_id).cloned());
            if let (Some(snapshot), Some(state)) =
                (snapshot, world.get_mut::<ParticleEmitterState>(emitter_ent))
            {
                state.config_snapshot = Some(snapshot);
                state.snapshot_of = Some(config_id);
            }
        }

        // Config snapshot resolved once, on first tick.
        let needs_snapshot = world
            .get::<ParticleEmitterState>(emitter_ent)
            .is_some_and(|s| !s.first_tick_done);

        if needs_snapshot {
            let snapshot = world
                .get_resource::<ParticleConfigRegistry>()
                .and_then(|r| r.get(config_id).cloned());
            let Some(snapshot) = snapshot else {
                continue;
            };

            let seed = if let Some(s) = seed_override {
                s
            } else if let Some(s) = snapshot.seed {
                s
            } else if let Some(ws) = world.get_resource_mut::<WorldRngSeed>() {
                ws.derive_seed()
            } else {
                0
            };
            if let Some(state) = world.get_mut::<ParticleEmitterState>(emitter_ent) {
                state.config_snapshot = Some(snapshot);
                state.rng = tungsten_core::Pcg32::seeded(seed);
                state.first_tick_done = true;
                state.snapshot_of = Some(config_id);
            }
        }

        let Some(snapshot) = world
            .get::<ParticleEmitterState>(emitter_ent)
            .and_then(|s| s.config_snapshot.clone())
        else {
            continue;
        };

        let Some(origin) = world.get::<Transform>(emitter_ent).map(|t| t.position) else {
            continue;
        };
        // Its particles take its floor (redo 8.13).
        let floor = world
            .has_resource::<Floors>()
            .then(|| world.get::<Floor>(emitter_ent).copied())
            .flatten();
        if snapshot.attractor.is_some() {
            if world.get_resource::<ParticleScratch>().is_none() {
                world.insert_resource(ParticleScratch::default());
            }
            world
                .resource_mut::<ParticleScratch>()
                .attractors
                .push((emitter_ent, origin));
        }

        let (to_emit, is_discrete) = plan_emission(world, emitter_ent, dt, &snapshot, &emitter);

        if to_emit == 0 {
            maybe_emit_drained(world, emitter_ent);
            continue;
        }

        let (active_count, max_alive) = {
            let state = world.get::<ParticleEmitterState>(emitter_ent);
            (state.map_or(0, |s| s.active_count), snapshot.max_alive)
        };
        let per_emitter_headroom = max_alive.saturating_sub(active_count);
        let global_headroom = budget.global_cap.saturating_sub(global_active);
        let n_eff = to_emit.min(per_emitter_headroom).min(global_headroom);

        if n_eff == 0 {
            maybe_emit_drained(world, emitter_ent);
            continue;
        }

        let render = match &snapshot.render {
            ParticleRender::Quad => {
                SpawnRender::Quad(sprite_registry(world).intern_sprite(&snapshot.sprite))
            }
            ParticleRender::Mesh { mesh } => {
                let id = world
                    .get_resource::<ParticleMeshRegistry>()
                    .and_then(|registry| registry.id_for_name(mesh));
                let Some(id) = id else {
                    if first_unknown_mesh(world, mesh) {
                        log::warn!(
                            "particle emitter {emitter_ent:?}: particle mesh '{mesh}' is not registered; emitters naming it emit nothing (warned once)"
                        );
                    }
                    maybe_emit_drained(world, emitter_ent);
                    continue;
                };
                SpawnRender::Mesh(id)
            }
        };

        // Batch spawn without holding a `&mut World` resource borrow.
        let Some(mut buf) = world.remove_resource::<CommandBuffer>() else {
            continue;
        };

        for _ in 0..n_eff {
            let (particle, transform, draw) = build_particle(
                world,
                emitter_ent,
                &snapshot,
                origin,
                render,
                emitter.direction,
                orientation,
            );
            let pending = buf.spawn();
            buf.insert_pending(pending, particle);
            buf.insert_pending(pending, transform);
            match draw {
                ParticleDraw::Sprite(sprite) => buf.insert_pending(pending, sprite),
                ParticleDraw::Mesh(mesh) => buf.insert_pending(pending, mesh),
            }
            buf.insert_pending(pending, Visibility { visible: true });
            if let Some(floor) = floor {
                buf.insert_pending(pending, floor);
            }
        }
        world.insert_resource(buf);

        // Pre-flush bookkeeping; next count refresh reconciles archetype state.
        if let Some(state) = world.get_mut::<ParticleEmitterState>(emitter_ent) {
            state.active_count = state.active_count.saturating_add(n_eff);
        }
        global_active = global_active.saturating_add(n_eff);
        if let Some(active) = world.get_resource_mut::<ParticleActive>() {
            active.count = global_active;
        }

        if is_discrete && let Some(q) = world.get_resource_mut::<EventQueue<ParticleBurstEmitted>>()
        {
            q.send(ParticleBurstEmitted {
                emitter: emitter_ent,
                count: n_eff,
            });
        }

        maybe_emit_drained(world, emitter_ent);
    }
}

/// Age/integrate particles; despawns deferred to command flush.
pub fn particle_tick_system(world: &mut World) {
    let dt = world.get_resource::<Time>().map_or(0.0, Time::delta);
    if dt <= 0.0 {
        return;
    }
    // Under the isometric view a config's gravity is a screen vector.
    let orientation = Orientation::of(world);

    let Some(mut buf) = world.remove_resource::<CommandBuffer>() else {
        return;
    };
    // Redo 7.9: the attracting emitters' positions, empty without one; the
    // loops' queries keep their columns, since each further element
    // allocates per call.
    let attractors = world
        .get_resource_mut::<ParticleScratch>()
        .map(|scratch| std::mem::take(&mut scratch.attractors))
        .unwrap_or_default();
    let (mut clips, mut stretches) = (false, false);

    for (entity, p, t, s) in
        world.query_mut::<(Entity, &mut Particle, &mut Transform, &mut Sprite)>()
    {
        clips |= p.config.clip.is_some();
        stretches |= p.config.stretch > 0.0;
        match integrate_particle(p, t, dt, attraction(p, &attractors), orientation) {
            Some(color) => s.color = color,
            None => buf.despawn(entity),
        }
    }

    for (entity, p, t, m) in
        world.query_mut::<(Entity, &mut Particle, &mut Transform, &mut MeshParticle)>()
    {
        match integrate_particle(p, t, dt, attraction(p, &attractors), orientation) {
            Some(color) => m.color = color,
            None => buf.despawn(entity),
        }
    }

    world.insert_resource(buf);
    if let Some(scratch) = world.get_resource_mut::<ParticleScratch>() {
        scratch.attractors = attractors;
    }
    if clips {
        show_clip_frames(world);
    }
    if stretches {
        stretch_along_velocity(world, orientation);
    }
}

/// The emitter position an attracting particle pulls toward this frame.
#[inline(always)]
fn attraction(p: &Particle, attractors: &[(Entity, Vec2)]) -> Option<Vec2> {
    p.config.attractor?;
    let emitter = p.emitter?;
    attractors
        .iter()
        .find(|(e, _)| *e == emitter)
        .map(|(_, at)| *at)
}

/// Redo 7.9: each clip particle shows its clip's frame for its age, looping
/// as the clip does, a one-shot holding its last.
fn show_clip_frames(world: &mut World) {
    let Some(clips) = world.remove_resource::<AnimationRegistry>() else {
        return;
    };
    for (p, s) in world.query_mut::<(&Particle, &mut Sprite)>() {
        if let Some(sprite) = p
            .config
            .clip
            .as_deref()
            .and_then(|clip| clip_frame(&clips, clip, p.age))
        {
            s.asset_id = sprite;
        }
    }
    world.insert_resource(clips);
}

/// The sprite `clip` shows `age` seconds in; `None` for an unknown or empty
/// clip.
fn clip_frame(clips: &AnimationRegistry, clip: &str, age: f32) -> Option<SpriteAssetId> {
    let clip = clips.get(clip)?;
    let last = clip.frames.last()?;
    let total = clip.total_duration_ms().max(1) as f32;
    let mut at = age.max(0.0) * 1000.0;
    if clip.looping {
        at %= total;
    } else if at >= total {
        return Some(last.sprite);
    }
    for frame in &clip.frames {
        let duration = (frame.duration_ms as f32).max(1.0);
        if at < duration {
            return Some(frame.sprite);
        }
        at -= duration;
    }
    Some(last.sprite)
}

/// Redo 7.9: each stretching particle lies along its velocity, its length
/// grown by |v| × `stretch` pixels; its angular velocity is ignored. Under
/// the isometric view it lies along its drawn velocity, `to_view` of its
/// ground velocity (redo 8.12).
fn stretch_along_velocity(world: &mut World, orientation: Orientation) {
    let Some(sprites) = world.remove_resource::<AssetRegistry>() else {
        return;
    };
    let iso = orientation.is_isometric();
    for (p, t, s) in world.query_mut::<(&Particle, &mut Transform, &Sprite)>() {
        if p.config.stretch > 0.0 {
            let velocity = if iso {
                Orientation::Isometric.to_view(p.velocity)
            } else {
                p.velocity
            };
            stretch(t, velocity, p.config.stretch, &sprites, s.asset_id);
        }
    }
    world.insert_resource(sprites);
}

/// Lays `t` along `velocity`, a screen velocity (the drawn one under the
/// isometric view), its x scale lengthened by |v| × `stretch` pixels of the
/// sprite's width.
fn stretch(
    t: &mut Transform,
    velocity: Vec2,
    stretch: f32,
    sprites: &AssetRegistry,
    sprite: SpriteAssetId,
) {
    let width = sprites
        .sprite(sprite)
        .map_or(1.0, |asset| asset.width.max(1) as f32);
    let speed = velocity.length();
    if speed > 0.0 {
        t.rotation = velocity.y.atan2(velocity.x);
    }
    t.scale.x += speed * stretch / width;
}

/// Ages and integrates one particle. Returns its new color, or `None` when it
/// aged out and nothing was written. Inlined into both loops of
/// `particle_tick_system`: an outlined copy costs the sprite loop a call per
/// particle.
#[inline(always)]
fn integrate_particle(
    p: &mut Particle,
    t: &mut Transform,
    dt: f32,
    attractor_at: Option<Vec2>,
    orientation: Orientation,
) -> Option<[u8; 4]> {
    let age_new = p.age + dt;
    if age_new >= p.lifetime {
        return None;
    }

    let u = (age_new / p.lifetime).clamp(0.0, 1.0);

    let drag_factor = (-p.config.drag_per_sec * dt).exp();
    let mut gravity = Vec2::new(p.config.gravity[0], p.config.gravity[1]);
    // Redo 8.12: under the isometric view the config's gravity is a screen
    // vector, its ground one `to_ground` of it.
    if orientation.is_isometric() {
        gravity = Orientation::Isometric.to_ground(gravity);
    }
    // Redo 7.9: the pull toward the live emitter, and the swirl across it.
    if let (Some(at), Some(attractor)) = (attractor_at, p.config.attractor) {
        let toward = (at - t.position).normalize_or_zero();
        gravity += toward * attractor.pull + toward.perp() * attractor.swirl;
    }
    let new_vel = (p.velocity + gravity * dt) * drag_factor;

    p.age = age_new;
    p.velocity = new_vel;

    t.position += new_vel * dt;
    t.rotation += p.angular_velocity * dt;
    let scale = p.start_scale * sample_or_one(p.config.scale_over_life.as_ref(), u);
    t.scale = Vec2::splat(scale);

    let mut rgba = match p.config.color_over_life.as_ref() {
        Some(c) => c.sample(u),
        None => [1.0, 1.0, 1.0, 1.0],
    };
    if let Some(alpha_curve) = p.config.alpha_over_life.as_ref() {
        rgba[3] *= alpha_curve.sample(u);
    }
    let final_rgba = [
        (rgba[0] * p.base_rgba[0]).clamp(0.0, 1.0),
        (rgba[1] * p.base_rgba[1]).clamp(0.0, 1.0),
        (rgba[2] * p.base_rgba[2]).clamp(0.0, 1.0),
        (rgba[3] * p.base_rgba[3]).clamp(0.0, 1.0),
    ];
    Some([
        (final_rgba[0] * 255.0) as u8,
        (final_rgba[1] * 255.0) as u8,
        (final_rgba[2] * 255.0) as u8,
        (final_rgba[3] * 255.0) as u8,
    ])
}

fn plan_emission(
    world: &mut World,
    emitter_ent: Entity,
    dt: f32,
    cfg: &Arc<ParticleConfig>,
    emitter: &ParticleEmitter,
) -> (u32, bool) {
    // Redo 7.9: a paused emitter holds every timer, so a burst not yet
    // fired fires on resume.
    if emitter.paused {
        return (0, false);
    }
    let Some(state) = world.get_mut::<ParticleEmitterState>(emitter_ent) else {
        return (0, false);
    };
    state.elapsed += dt;

    if state.drained {
        return (0, false);
    }

    match cfg.emission {
        EmissionKind::Burst { count, once } => {
            // Fired until `rearm_burst`; a `once` burst drains (`D-143`).
            if state.burst_fired {
                return (0, true);
            }
            state.burst_fired = true;
            if once {
                state.drained = true;
            }
            (count, true)
        }
        EmissionKind::Continuous { rate_hz } => {
            let scale = if emitter.rate_scale.is_finite() {
                emitter.rate_scale.max(0.0)
            } else {
                1.0
            };
            state.continuous_accum += rate_hz * scale * dt;
            let n = state.continuous_accum.floor().max(0.0) as u32;
            state.continuous_accum -= n as f32;
            (n, false)
        }
        EmissionKind::Pulse {
            count_per_pulse,
            interval_sec,
            total_pulses,
        } => {
            // Zero pulses: nothing to fire, so drain at once (`D-143`).
            if total_pulses == Some(0) {
                state.drained = true;
                return (0, true);
            }
            state.pulse_timer += dt;
            // At most one pulse per tick; overflow waits.
            if state.pulse_timer < interval_sec {
                return (0, true);
            }
            state.pulse_timer -= interval_sec;
            state.pulses_fired = state.pulses_fired.saturating_add(1);
            if let Some(total) = total_pulses
                && state.pulses_fired >= total
            {
                state.drained = true;
            }
            (count_per_pulse, true)
        }
    }
}

fn maybe_emit_drained(world: &mut World, emitter_ent: Entity) {
    let (drained, active, already) = match world.get::<ParticleEmitterState>(emitter_ent) {
        Some(s) => (s.drained, s.active_count, s.drain_reported),
        None => return,
    };
    if !drained || active != 0 || already {
        return;
    }
    if let Some(state) = world.get_mut::<ParticleEmitterState>(emitter_ent) {
        state.drain_reported = true;
    }
    if let Some(q) = world.get_resource_mut::<EventQueue<ParticleSystemDrained>>() {
        q.send(ParticleSystemDrained {
            emitter: emitter_ent,
        });
    }
}

/// The particle mesh names emitters named unregistered, each warned once.
#[derive(Default)]
struct UnknownParticleMeshes(HashSet<String>);

/// Whether `mesh` is the first miss of its name, recording it.
fn first_unknown_mesh(world: &mut World, mesh: &str) -> bool {
    if world.get_resource::<UnknownParticleMeshes>().is_none() {
        world.insert_resource(UnknownParticleMeshes::default());
    }
    world
        .get_resource_mut::<UnknownParticleMeshes>()
        .is_some_and(|seen| seen.0.insert(mesh.to_string()))
}

/// The world's sprite registry. A world without one (a bare test world) gets an
/// empty one, so quad particles still spawn, age and despawn; they draw nothing.
fn sprite_registry(world: &mut World) -> &mut AssetRegistry {
    if world.get_resource::<AssetRegistry>().is_none() {
        world.insert_resource(AssetRegistry::new());
    }
    world
        .get_resource_mut::<AssetRegistry>()
        .expect("AssetRegistry inserted above")
}

fn build_particle(
    world: &mut World,
    emitter_ent: Entity,
    cfg: &Arc<ParticleConfig>,
    origin: Vec2,
    render: SpawnRender,
    direction: Option<Vec2>,
    orientation: Orientation,
) -> (Particle, Transform, ParticleDraw) {
    let state = world.get_mut::<ParticleEmitterState>(emitter_ent).unwrap();
    let lifetime = sample_range(&mut state.rng, cfg.lifetime).max(1.0e-4);
    let start_scale = sample_range(&mut state.rng, cfg.start_scale).max(0.0);
    let angular_velocity = sample_range(&mut state.rng, cfg.angular_velocity);
    let velocity = sample_initial_velocity(&mut state.rng, &cfg.initial_velocity, direction);
    // Redo 7.9: only a start-colour range draws, after the rest, so every
    // existing stream stays.
    let start_draw =
        matches!(cfg.start_color, Some(StartColor::Range(_))).then(|| state.rng.next_f32_unit());
    // Redo 8.12: under the isometric view the sampled velocity is a screen
    // vector; the particle moves, and a stop's ray runs, on the ground.
    let ground_velocity = if orientation.is_isometric() {
        Orientation::Isometric.to_ground(velocity)
    } else {
        velocity
    };
    let lifetime = match &cfg.stop {
        Some(stop) => stopped_lifetime(
            world,
            emitter_ent,
            stop,
            origin,
            ground_velocity,
            cfg.drag_per_sec,
            lifetime,
        ),
        None => lifetime,
    };

    let mut rgba = match cfg.color_over_life.as_ref() {
        Some(c) => c.sample(0.0),
        None => [1.0, 1.0, 1.0, 1.0],
    };
    if let Some(alpha_curve) = cfg.alpha_over_life.as_ref() {
        rgba[3] *= alpha_curve.sample(0.0);
    }
    let start = start_colour(cfg.start_color.as_ref(), start_draw, velocity);
    let base_rgba = [
        cfg.tint[0] * start[0],
        cfg.tint[1] * start[1],
        cfg.tint[2] * start[2],
        cfg.tint[3] * start[3],
    ];
    let initial_color = [
        (rgba[0] * base_rgba[0] * 255.0).clamp(0.0, 255.0) as u8,
        (rgba[1] * base_rgba[1] * 255.0).clamp(0.0, 255.0) as u8,
        (rgba[2] * base_rgba[2] * 255.0).clamp(0.0, 255.0) as u8,
        (rgba[3] * base_rgba[3] * 255.0).clamp(0.0, 255.0) as u8,
    ];

    let particle = Particle {
        config: cfg.clone(),
        emitter: Some(emitter_ent),
        age: 0.0,
        lifetime,
        velocity: ground_velocity,
        angular_velocity,
        start_scale,
        base_rgba,
    };
    let mut transform = Transform {
        position: origin,
        rotation: 0.0,
        scale: Vec2::splat(start_scale),
    };
    let draw = match render {
        SpawnRender::Quad(asset_id) => {
            // Redo 7.9: the newborn draws at its depth, its clip's first
            // frame and its stretch from its spawn, along the sampled
            // velocity, which is its drawn one under the isometric view.
            let asset_id = cfg
                .clip
                .as_deref()
                .and_then(|clip| {
                    world
                        .get_resource::<AnimationRegistry>()
                        .and_then(|c| clip_frame(c, clip, 0.0))
                })
                .unwrap_or(asset_id);
            if cfg.stretch > 0.0
                && let Some(sprites) = world.get_resource::<AssetRegistry>()
            {
                stretch(&mut transform, velocity, cfg.stretch, sprites, asset_id);
            }
            ParticleDraw::Sprite(Sprite {
                asset_id,
                color: initial_color,
                z_order: cfg.z_order,
                material_id: None,
            })
        }
        SpawnRender::Mesh(mesh) => ParticleDraw::Mesh(MeshParticle {
            mesh,
            color: initial_color,
        }),
    };
    (particle, transform, draw)
}

fn sample_range(rng: &mut tungsten_core::Pcg32, r: Range) -> f32 {
    if r.max <= r.min {
        r.min
    } else {
        rng.next_range(r.min, r.max)
    }
}

/// Redo 7.9: the newborn's colour factor: a range's draw between its two
/// colours, or a direction curve at the velocity's angle in turns.
fn start_colour(start: Option<&StartColor>, draw: Option<f32>, velocity: Vec2) -> [f32; 4] {
    match start {
        Some(StartColor::Range([a, b])) => {
            let t = draw.unwrap_or(0.0);
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
        }
        Some(StartColor::ByDirection(curve)) => {
            let turns = velocity.y.atan2(velocity.x) / std::f32::consts::TAU;
            curve.sample(turns.rem_euclid(1.0))
        }
        None => [1.0; 4],
    }
}

/// Redo 7.9: a stopping particle's lifetime: where a ray along its first
/// velocity meets a body or tile on the stop's layers, the time it takes to
/// get there with its drag, gravity not counted; else its own lifetime.
/// Under a `Floors` table the layers are `emitter`'s floor's (redo 8.13).
fn stopped_lifetime(
    world: &World,
    emitter: Entity,
    stop: &ParticleStop,
    origin: Vec2,
    velocity: Vec2,
    drag: f32,
    lifetime: f32,
) -> f32 {
    let speed = velocity.length();
    if speed <= 0.0 {
        return lifetime;
    }
    let layers = world.get_resource::<PhysicsLayers>();
    let mask = stop.mask.iter().fold(0u32, |mask, layer| match layer {
        LayerRef::Number(n) => mask | (1 << n.min(&31)),
        LayerRef::Name(name) => layers
            .and_then(|layers| layers.layer(name))
            .map_or(mask, |n| mask | (1 << n.min(31))),
    });
    let reach = if drag > 0.0 {
        speed / drag * (1.0 - (-drag * lifetime).exp())
    } else {
        speed * lifetime
    };
    let filter = SpatialFilter::new().with_sensors(false).with_mask(mask);
    let filter = floor_filter(world, emitter, filter);
    let Some(hit) = cast_ray(world, origin, velocity / speed, reach, &filter) else {
        return lifetime;
    };
    let time = if drag > 0.0 {
        let left = 1.0 - hit.distance * drag / speed;
        if left <= 0.0 {
            return lifetime;
        }
        -left.ln() / drag
    } else {
        hit.distance / speed
    };
    time.clamp(1.0e-4, lifetime)
}

fn sample_initial_velocity(
    rng: &mut tungsten_core::Pcg32,
    iv: &InitialVelocity,
    turned: Option<Vec2>,
) -> Vec2 {
    match iv {
        InitialVelocity::Cone {
            direction,
            spread_deg,
            speed,
        } => {
            let base = turned
                .unwrap_or(Vec2::new(direction[0], direction[1]))
                .normalize_or_zero();
            let spread_rad = spread_deg.to_radians();
            let jitter = rng.next_range(-spread_rad * 0.5, spread_rad * 0.5);
            let (sj, cj) = jitter.sin_cos();
            let dir = Vec2::new(base.x * cj - base.y * sj, base.x * sj + base.y * cj);
            dir * sample_range(rng, *speed)
        }
        InitialVelocity::Radial { speed } => rng.next_unit_vec2() * sample_range(rng, *speed),
        InitialVelocity::Vector { direction, speed } => {
            let base = turned
                .unwrap_or(Vec2::new(direction[0], direction[1]))
                .normalize_or_zero();
            base * sample_range(rng, *speed)
        }
    }
}

fn sample_or_one(curve: Option<&Curve<f32>>, t: f32) -> f32 {
    curve.map_or(1.0, |c| c.sample(t))
}

/// Spawn a fully formed particle without the emit system.
///
/// Always spawns a `Sprite`, whatever the config's `render` says; a mesh
/// config spawns through [`spawn_mesh_particle_via`]. `sprite` is the config's
/// sprite name interned by the caller (`AssetRegistry::intern_sprite`), resolved
/// once rather than per particle. `position` and `velocity` are stored as
/// given: ground ones under the isometric view, which the emit system's
/// screen-vector reading of a config does not touch.
///
/// Returns the pending particle, so a caller can add to it: under a
/// `Floors` table (redo 8.13) the `Floor` the emit system gives its own
/// particles, its emitter's; without one it is on floor 0.
#[allow(clippy::too_many_arguments)]
pub fn spawn_particle_via(
    cmd: &mut CommandBuffer,
    emitter_ent: Option<Entity>,
    config: Arc<ParticleConfig>,
    sprite: SpriteAssetId,
    position: Vec2,
    velocity: Vec2,
    lifetime: f32,
    start_scale: f32,
) -> PendingEntity {
    let base = config.tint;
    let z_order = config.z_order;
    let particle = Particle {
        config,
        emitter: emitter_ent,
        age: 0.0,
        lifetime,
        velocity,
        angular_velocity: 0.0,
        start_scale,
        base_rgba: base,
    };
    let pending = cmd.spawn();
    cmd.insert_pending(pending, particle);
    cmd.insert_pending(
        pending,
        Transform {
            position,
            rotation: 0.0,
            scale: Vec2::splat(start_scale),
        },
    );
    cmd.insert_pending(
        pending,
        Sprite {
            asset_id: sprite,
            color: [255, 255, 255, 255],
            z_order,
            material_id: None,
        },
    );
    cmd.insert_pending(pending, Visibility { visible: true });
    pending
}

/// `spawn_particle_via` for a mesh config: `MeshParticle` in place of
/// `Sprite`, its pending particle returned as that one's is.
#[allow(clippy::too_many_arguments)]
pub fn spawn_mesh_particle_via(
    cmd: &mut CommandBuffer,
    emitter_ent: Option<Entity>,
    config: Arc<ParticleConfig>,
    mesh: ParticleMeshAssetId,
    position: Vec2,
    velocity: Vec2,
    lifetime: f32,
    start_scale: f32,
) -> PendingEntity {
    let base = config.tint;
    let particle = Particle {
        config,
        emitter: emitter_ent,
        age: 0.0,
        lifetime,
        velocity,
        angular_velocity: 0.0,
        start_scale,
        base_rgba: base,
    };
    let pending = cmd.spawn();
    cmd.insert_pending(pending, particle);
    cmd.insert_pending(
        pending,
        Transform {
            position,
            rotation: 0.0,
            scale: Vec2::splat(start_scale),
        },
    );
    cmd.insert_pending(
        pending,
        MeshParticle {
            mesh,
            color: [255, 255, 255, 255],
        },
    );
    cmd.insert_pending(pending, Visibility { visible: true });
    pending
}

/// Visible mesh particles, one batch per mesh in first-seen order. Under the
/// isometric view each instance draws at its ground point's view point,
/// `Orientation::to_view` of its position (redo 8.12). Under a `Floors`
/// table (redo 8.13) it is lifted by its floor's lift, and left out on a
/// floor the view hides or below the focus's.
///
/// Allocates nothing when the world holds no mesh particle.
#[must_use]
pub fn extract_mesh_particles(world: &World) -> Vec<MeshParticleBatch> {
    let mut batches: Vec<MeshParticleBatch> = Vec::new();
    let iso = Orientation::of(world).is_isometric();
    let floors = crate::tilemap_extract::FloorView::of(world);
    // Entities of one archetype usually share a mesh: try the last batch first.
    let mut last = 0usize;
    for (entity, transform, particle, visibility) in
        world.query::<(Entity, &Transform, &MeshParticle, &Visibility)>()
    {
        if !visibility.visible {
            continue;
        }
        let mut lift = 0.0;
        if let Some(floors) = &floors {
            // Read under a table alone, so the query keeps its shape.
            let floor = floor_of(world, entity);
            if floors.hidden(floor, transform.position)
                || floors.focus.is_some_and(|focus| floor < focus)
            {
                continue;
            }
            lift = floors.lift(floor);
        }
        let mut position = if iso {
            Orientation::Isometric.to_view(transform.position)
        } else {
            transform.position
        };
        position.y -= lift;
        let instance = MeshParticleInstance {
            position: [position.x, position.y],
            scale: [transform.scale.x, transform.scale.y],
            rotation: transform.rotation,
            color: particle.color,
        };
        if batches.get(last).is_none_or(|b| b.mesh != particle.mesh) {
            last = if let Some(index) = batches.iter().position(|b| b.mesh == particle.mesh) {
                index
            } else {
                batches.push(MeshParticleBatch {
                    mesh: particle.mesh,
                    instances: Vec::new(),
                });
                batches.len() - 1
            };
        }
        batches[last].instances.push(instance);
    }
    batches
}

#[cfg(test)]
#[path = "tests/particles.rs"]
mod tests;
