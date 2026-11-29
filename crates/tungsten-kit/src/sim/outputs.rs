//! Sim outputs (redo 8.9): what a sim status's band, end or expiry runs on
//! its holder at the event's world time, and the load's check that a sim
//! list runs only them. A sim list applies, builds, consumes and removes
//! sim statuses, adds a delta to a dynamic stat and plays a world cue of
//! presentation alone; it spawns, damages, emits and calls nothing, so no
//! chain from a sim event reaches game-time work.

use tungsten_core::{DataRef, Entity, MissingAsset, World};

use crate::chemistry::Output;
use crate::chemistry::outputs::{SimOutput, check_outputs, point_of, world_cue};
use crate::damage::effects::{Effect, EffectRequest, consume_at, definition, end_effect_at};
use crate::foundation::stats::Stats;
use crate::sim::pass::{SimRuntime, add_delta};

/// The world cue actions a sim `cue` may play: presentation alone.
const PRESENTATION: &[&str] = &["sound", "shake", "burst", "label"];

/// Runs `outputs` on `holder` as sim outputs, in order, each at once: a
/// status applied or built starts or moves its span at the holder's event
/// time, a removal or a consumption ends it there, a delta moves a dynamic
/// stat there. A sited status's lists run at its site, numbered `site` on
/// the holder's plan (0 for none): its applies and builds land there, its
/// removals and consumptions take the status sited there. A skip plays no
/// cue.
pub(crate) fn run(world: &mut World, holder: Entity, site: u8, outputs: &[Output]) {
    for output in outputs {
        match output.sim() {
            SimOutput::Apply { status, lines, .. } => {
                let request = EffectRequest::new(holder, status.clone())
                    .with_lines(lines.iter().map(|line| line.clone().into_line()))
                    .at_site_index(site);
                request.apply(world);
            }
            SimOutput::Build {
                status,
                amount,
                per,
                ..
            } => {
                let mut amount = amount.unwrap_or(1.0);
                if let Some(per) = per
                    && let Some(value) = world.get::<Stats>(holder).and_then(|stats| stats.get(per))
                {
                    if !(value.is_finite() && value > 0.0) {
                        continue;
                    }
                    amount = (amount / value).min(f32::MAX);
                }
                EffectRequest::new(holder, status.clone())
                    .with_amount(amount)
                    .at_site_index(site)
                    .apply(world);
            }
            SimOutput::Consume { status, amount } => {
                consume_at(world, holder, status, amount, site, 0);
            }
            SimOutput::Remove(status) => {
                end_effect_at(world, holder, status, site, 0);
            }
            SimOutput::Delta { stat, amount } => {
                add_delta(world, holder, stat, f64::from(amount));
            }
            SimOutput::Cue { name, amount } => {
                let skipping = world
                    .get_resource::<SimRuntime>()
                    .is_some_and(|runtime| runtime.skipping);
                if !skipping {
                    let at = point_of(world, holder).unwrap_or_default();
                    let mut cue = crate::react::world_cues::WorldCue::new(name, at);
                    if let Some(amount) = amount {
                        cue = cue.with_amount(amount);
                    }
                    cue.play(world);
                }
            }
            SimOutput::Other(_) => {}
        }
    }
}

/// The load's check of a sim list at `field` (redo 8.9): each output's IDs
/// as any list's, then the sim contract: `apply`, `build`, `consume` and
/// `remove` of sim statuses alone, each checked in turn, a `delta`, and a
/// `cue` whose world cue plays `sound`, `shake`, `burst` and labels alone.
/// `seen` holds the statuses checked already.
pub(crate) fn check_list(
    world: &World,
    field: &str,
    outputs: &[Output],
    seen: &mut Vec<String>,
) -> Result<(), MissingAsset> {
    for (i, output) in outputs.iter().enumerate() {
        let at = format!("{field}.{i}.{}", output.name());
        match output.sim() {
            SimOutput::Apply { dot: true, .. } => {
                return Err(MissingAsset::new(
                    at,
                    "sim output without a damage rate (`dot`)",
                    output.name(),
                ));
            }
            SimOutput::Build { scale: true, .. } => {
                return Err(MissingAsset::new(
                    at,
                    "sim build with an `amount`, not a `scale` of a chemistry entry's hits",
                    output.name(),
                ));
            }
            SimOutput::Apply { status, .. }
            | SimOutput::Build { status, .. }
            | SimOutput::Consume { status, .. }
            | SimOutput::Remove(status) => {
                check_status(world, &format!("{at}.status"), status, seen)?;
            }
            SimOutput::Delta { .. } => {}
            SimOutput::Cue { name, .. } => {
                if let Some(actions) = world_cue(world, name)
                    && let Some(action) = actions
                        .0
                        .iter()
                        .find(|action| !PRESENTATION.contains(&action.name()))
                {
                    return Err(MissingAsset::new(
                        format!("{at}.name"),
                        "world cue of presentation alone (`sound`, `shake`, `burst`, `label`)",
                        format!("{name} ({})", action.name()),
                    ));
                }
            }
            SimOutput::Other(name) => {
                return Err(MissingAsset::new(
                    at,
                    "sim output (`apply`, `build`, `consume`, `remove`, `delta` or `cue`)",
                    name,
                ));
            }
        }
    }
    check_outputs(world, field, outputs)
}

/// The status a sim list names, at `field`: a sim status, its own lists
/// held to the same contract, once each by ID.
fn check_status(
    world: &World,
    field: &str,
    status: &DataRef<Effect>,
    seen: &mut Vec<String>,
) -> Result<(), MissingAsset> {
    let Some(effect) = definition(world, status) else {
        return Ok(());
    };
    if !effect.is_sim_status() {
        return Err(MissingAsset::new(
            field,
            "sim status (an intensity with a `rate`)",
            status.id().unwrap_or("an effect in place"),
        ));
    }
    if let Some(id) = status.id() {
        if seen.iter().any(|held| held == id) {
            return Ok(());
        }
        seen.push(id.to_owned());
    }
    check_status_lists(world, field, effect, seen)
}

/// A sim status's lists, each a sim list: its bands' `enter` and `exit`,
/// its `on_end`, and its `on_expire`, which must be a sim status.
pub(crate) fn check_status_lists(
    world: &World,
    field: &str,
    effect: &Effect,
    seen: &mut Vec<String>,
) -> Result<(), MissingAsset> {
    let prefix = if field.is_empty() {
        String::new()
    } else {
        format!("{field}.")
    };
    for band in 0..effect.band_count() {
        if let Some(enter) = effect.band_enter(band) {
            check_list(world, &format!("{prefix}bands.{band}.enter"), enter, seen)?;
        }
        if let Some(exit) = effect.band_exit(band) {
            check_list(world, &format!("{prefix}bands.{band}.exit"), exit, seen)?;
        }
    }
    check_list(world, &format!("{prefix}on_end"), effect.on_end(), seen)?;
    if let Some(on_expire) = effect.on_expire() {
        check_status(world, &format!("{prefix}on_expire"), on_expire, seen)?;
    }
    Ok(())
}
