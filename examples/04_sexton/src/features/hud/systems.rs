//! The HUD's system, [`update`], and the words of a line, [`line`].

use tungsten::core::ui::UiTree;
use tungsten::core::ui::widgets;
use tungsten::core::{DataRegistry, Entity, Time, World};
use tungsten::kit::sim::{InputRecord, RateRecord, SimClock, SimState, explain_rate};
use tungsten::kit::{Effects, Health, LineOutcome, LineRecord, Modifier, Stats, Tags};

use super::{EVERY, Hud};
use crate::features::parish::{self, HudRow, HudWords};
use crate::features::{harm, sexton, skills};

/// A row's line as [`line`] reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub text: String,
    /// Whether the stat holds a band.
    pub low: bool,
    /// Whether the sim has a change of it still to read: its inputs are
    /// the new ones and its bands' times the old motion's.
    pub pending: bool,
}

/// How near a meter's end counts as at it.
const EDGE: f64 = 1e-6;

/// The word for the `source` of a line on `holder`'s input `stat`: an
/// effect's by its ID, a line the stat declares as `line:<stat>`, any
/// other by its source.
#[must_use]
pub fn source_word(
    world: &World,
    holder: Entity,
    stat: &str,
    source: &str,
    words: &HudWords,
) -> String {
    let serial = source.strip_prefix("effect#").and_then(|rest| {
        let digits = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest[..digits].parse::<u64>().ok()
    });
    let effect = serial.and_then(|serial| {
        let effects = world.get::<Effects>(holder)?;
        let mut instances = effects.instances();
        let instance = instances.find(|instance| instance.serial() == serial)?;
        instance.effect().id().map(str::to_owned)
    });
    let name = match effect {
        Some(id) => id,
        None if source == "stat" => format!("line:{stat}"),
        None => source.to_owned(),
    };
    words.word(&name).to_owned()
}

/// The word for the line that moves `input` most the way it goes, `way`'s
/// sign, among the lines its read applied, by what each adds, as
/// [`source_word`] words its source. `None` with no such line.
fn cause(
    world: &World,
    holder: Entity,
    input: &InputRecord,
    way: f64,
    words: &HudWords,
) -> Option<String> {
    let added = |line: &LineRecord| match line.modifier {
        Modifier::Add(by) if f64::from(by) * way > 0.0 => Some(by.abs()),
        _ => None,
    };
    let applied = |line: &&LineRecord| {
        matches!(
            line.outcome,
            LineOutcome::Applied | LineOutcome::ThroughHistory
        )
    };
    let most = input
        .lines
        .iter()
        .filter(applied)
        .filter_map(|line| Some((added(line)?, line)))
        .max_by(|a, b| a.0.total_cmp(&b.0))?
        .1;
    Some(source_word(world, holder, &input.stat, &most.source, words))
}

/// The band `record` flips next, as `hungry at 14:20`, or `until` for one
/// it holds, with `+1d` for each midnight before it. `None` with none
/// ahead.
fn band(clock: &SimClock, record: &RateRecord, words: &HudWords) -> Option<String> {
    let next = record
        .bands
        .iter()
        .filter_map(|band| Some((band.at?, band)))
        .min_by_key(|&(at, _)| at)?;
    let (at, band) = next;
    let calendar = clock.calendar_in_use();
    let time = calendar.read(at);
    let day_ms = calendar.day_ms().max(1);
    let today = clock.calendar().hour / f64::from(calendar.hours_per_day()) * day_ms as f64;
    let midnight = clock.now().saturating_sub(today as u64);
    let days = at.saturating_sub(midnight) / day_ms;
    let name = format!("{}.{}", record.stat, band.band);
    let when = words.word(if band.held { "until" } else { "at" });
    let mut text = format!(
        "{} {when} {:02}:{:02}",
        words.word(&name),
        time.whole_hour(),
        time.minute()
    );
    if days > 0 {
        text.push_str(&format!(" +{days}d"));
    }
    Some(text)
}

/// What moves `holder`'s `stat`, whose meter is full at `max`: a stat on
/// a rate as its rate an hour, the cause of it and its next band (`-0.06/h
/// hungry at 14:20`), one moving toward a target as its direction, the
/// target and the cause (`falling to 0.30  hunger`); the `steady` word
/// for one that does not move, at its target or held at an end of its
/// meter by its rate. `None` while the sim gives no record of it.
#[must_use]
pub fn line(world: &World, holder: Entity, stat: &str, max: f64) -> Option<Line> {
    let words = &parish::data(world)?.hud;
    let clock = world.get_resource::<SimClock>()?;
    let record = explain_rate(world, holder, stat)?;
    let input = record.inputs.first()?;
    let way = if input.role == "rate" {
        let rate = input.value;
        let moves =
            (rate > 0.0 && record.value < max - EDGE) || (rate < 0.0 && record.value > EDGE);
        moves.then_some(rate)
    } else {
        let gap = input.value - record.value;
        (gap.abs() >= 0.005).then_some(gap)
    };
    let mut text = match way {
        None => words.word("steady").to_owned(),
        // A slow rate, as the dark's on his corruption, by a third decimal.
        Some(rate) if input.role == "rate" && rate.abs() < 0.01 => format!("{rate:+.3}/h"),
        Some(rate) if input.role == "rate" => format!("{rate:+.2}/h"),
        Some(gap) => {
            let way = ["falling", "rising"][usize::from(gap > 0.0)];
            format!("{} {:.2}", words.word(way), input.value)
        }
    };
    let cause = way.and_then(|way| cause(world, holder, input, way, words));
    let parts = [cause, band(clock, &record, words)];
    for part in parts.into_iter().flatten() {
        text.push_str("  ");
        text.push_str(&part);
    }
    Some(Line {
        text,
        low: record.bands.iter().any(|band| band.held),
        pending: record.pending,
    })
}

/// What holds or restores `holder`'s plain `stat`, full at its stat
/// `max`'s value: the word of the tag that holds the effect restoring it,
/// else what that effect gives a second (`+2.0/s`), else the `steady`
/// word, as at its full. `None` while he does not carry the stat.
#[must_use]
pub fn regain(world: &World, holder: Entity, stat: &str, max: &str) -> Option<Line> {
    let words = &parish::data(world)?.hud;
    let data = world.get_resource::<DataRegistry>()?;
    let stats = world.get::<Stats>(holder)?;
    let level = f64::from(stats.get(stat)?);
    let full = stats
        .get(max)
        .is_some_and(|max| level >= f64::from(max) - EDGE);
    let instances = world.get::<Effects>(holder).into_iter();
    let restoring = instances
        .flat_map(Effects::instances)
        .filter_map(|instance| instance.effect().resolve(data))
        .find(|effect| effect.restore().is_some_and(|(to, ..)| to == stat));
    let tags = world.get::<Tags>(holder);
    let held = restoring.and_then(|effect| {
        let by = effect.suppressed_by().iter();
        by.map(String::as_str)
            .find(|tag| tags.is_some_and(|tags| tags.has(tag)))
    });
    let a_second = restoring.filter(|_| !full).and_then(|effect| {
        let (_, amount, _) = effect.restore()?;
        Some(amount / effect.period()?)
    });
    let text = match (held, a_second) {
        (Some(tag), _) => words.word(tag).to_owned(),
        (None, Some(rate)) => format!("{rate:+.1}/s"),
        (None, None) => words.word("steady").to_owned(),
    };
    Some(Line {
        text,
        low: held.is_some(),
        pending: false,
    })
}

/// `row`'s level over its full, 0 to 1: his health over its max, a sim
/// stat's value at `now` over the row's `max`, a plain stat's over its
/// `max` stat's. `None` for a stat `holder` does not carry, as on a save
/// from before it.
fn share(world: &World, holder: Entity, row: &HudRow, now: u64) -> Option<f32> {
    let (level, full) = match row {
        HudRow::Health { .. } => {
            let health = world.get::<Health>(holder)?;
            (f64::from(health.current()), f64::from(health.max()))
        }
        HudRow::Sim { stat, max, .. } => (world.get::<SimState>(holder)?.value(stat, now)?, *max),
        HudRow::Plain { stat, max, .. } => {
            let stats = world.get::<Stats>(holder)?;
            (f64::from(stats.get(stat)?), f64::from(stats.get(max)?))
        }
    };
    Some((level / full.max(f64::EPSILON)).clamp(0.0, 1.0) as f32)
}

/// `row`'s line: [`line`] for a sim stat, [`regain`] for a plain one,
/// and for his health the last harm while it is fresh, in the danger
/// colour; a fuel's row shows a fresh refusal of its skill first, in the
/// danger colour too.
fn read(world: &World, holder: Entity, row: &HudRow) -> Option<Line> {
    let alarm = |text| Line {
        text,
        low: true,
        pending: false,
    };
    if let Some(refused) = skills::shown(world, row.stat()) {
        return Some(alarm(refused));
    }
    match row {
        HudRow::Health { .. } => harm::shown(world).map(alarm),
        HudRow::Sim { stat, max, .. } => line(world, holder, stat, *max),
        HudRow::Plain { stat, max, .. } => regain(world, holder, stat, max),
    }
}

/// `hud_update`, each frame: each meter at his level over its row's
/// full, in the danger colour while its line says the stat is held or
/// holds a band, and every [`EVERY`] game seconds each line read again, a
/// frame later while the sim has a change of his still to read. A row
/// whose stat he does not carry, as on a save from before it, is hidden.
pub fn update(world: &mut World) {
    let Some(sexton) = sexton::entity(world) else {
        return;
    };
    let Some(now) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
        .map(SimClock::now)
    else {
        return;
    };
    let delta = world.get_resource::<Time>().map_or(0.0, Time::game_delta);
    let Some(hud) = world.get_resource_mut::<Hud>() else {
        return;
    };
    hud.since += delta;
    let due = hud.since >= EVERY;
    // Out of the resource while the World is read, and back below.
    let mut rows = std::mem::take(&mut hud.rows);
    let kinds = parish::data(world).map_or(&[][..], |parish| &parish.hud.rows);
    for (i, row) in rows.iter_mut().enumerate() {
        let kind = kinds.get(i);
        row.share = kind.and_then(|kind| share(world, sexton, kind, now));
    }
    let lines: Option<Vec<Option<Line>>> = due
        .then(|| kinds.iter().map(|row| read(world, sexton, row)).collect())
        .filter(|lines: &Vec<_>| !lines.iter().flatten().any(|line| line.pending));
    if let Some(lines) = &lines {
        for (row, line) in rows.iter_mut().zip(lines) {
            row.low = line.as_ref().is_some_and(|line| line.low);
        }
    }
    let tree = world.resource_mut::<UiTree>();
    let colors = tree.theme().tokens.colors;
    for (i, row) in rows.iter().enumerate() {
        for cell in [row.label, row.meter.track, row.line] {
            widgets::show(tree, cell, row.share.is_some());
        }
        let Some(share) = row.share else {
            continue;
        };
        let color = [colors.accent, colors.danger][usize::from(row.low)];
        row.meter.set(tree, share, color);
        if let Some(line) = lines.as_ref().and_then(|lines| lines.get(i)) {
            let text = line.as_ref().map_or("", |line| line.text.as_str());
            tree.set_plain_text(row.line, text);
        }
    }
    let hud = world.resource_mut::<Hud>();
    hud.rows = rows;
    if lines.is_some() {
        hud.since = 0.0;
    }
}
