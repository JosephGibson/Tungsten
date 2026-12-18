//! The HUD's system, [`update`], and the words of a line, [`line`].

use tungsten::core::ui::UiTree;
use tungsten::core::ui::widgets;
use tungsten::core::{Entity, Time, World};
use tungsten::kit::sim::{InputRecord, RateRecord, SimClock, SimState, explain_rate};
use tungsten::kit::{Effects, LineOutcome, LineRecord, Modifier};

use super::{EVERY, Hud, STATS};
use crate::features::parish::{self, HudWords};
use crate::features::sexton;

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

/// The word for the line that moves `input` most the way it goes, `way`'s
/// sign, among the lines its read applied, by what each adds: an effect's
/// by its ID, a line the stat declares as `line:<stat>`, any other by its
/// source. `None` with no such line.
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
    let serial = most.source.strip_prefix("effect#").and_then(|rest| {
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
        None if most.source == "stat" => format!("line:{}", input.stat),
        None => most.source.clone(),
    };
    Some(words.word(&name).to_owned())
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

/// `hud_update`, each frame: each meter at his level over its row's
/// `max`, in the danger colour while the stat holds a band, and every
/// [`EVERY`] game seconds each line read again, a frame later while the
/// sim has a change of his still to read. A stat he does not simulate, as
/// on a save from before his needs, hides its row.
pub fn update(world: &mut World) {
    let (Some(mut hud), Some(sexton)) =
        (world.get_resource::<Hud>().copied(), sexton::entity(world))
    else {
        return;
    };
    let Some(clock) = world
        .get_resource::<SimClock>()
        .filter(|clock| clock.started())
    else {
        return;
    };
    let now = clock.now();
    let maxes = parish::data(world).map_or([1.0; 3], |parish| {
        let hud = &parish.hud;
        [hud.food.max, hud.rest.max, hud.mood.max]
    });
    let state = world.get::<SimState>(sexton);
    let levels = STATS.map(|stat| state.and_then(|state| state.value(stat, now)));
    hud.since += world.get_resource::<Time>().map_or(0.0, Time::game_delta);
    let lines = (hud.since >= EVERY)
        .then(|| std::array::from_fn(|i| line(world, sexton, STATS[i], maxes[i])))
        .filter(|lines: &[Option<Line>; 3]| !lines.iter().flatten().any(|line| line.pending));
    if let Some(lines) = &lines {
        hud.since = 0.0;
        for (low, line) in hud.low.iter_mut().zip(lines) {
            *low = line.as_ref().is_some_and(|line| line.low);
        }
    }
    let tree = world.resource_mut::<UiTree>();
    let colors = tree.theme().tokens.colors;
    for (i, row) in hud.rows.iter().enumerate() {
        widgets::show(tree, row.row, levels[i].is_some());
        let Some(level) = levels[i] else {
            continue;
        };
        let color = [colors.accent, colors.danger][usize::from(hud.low[i])];
        let share = (level / maxes[i].max(f64::EPSILON)).clamp(0.0, 1.0);
        row.meter.set(tree, share as f32, color);
        if let Some(lines) = &lines {
            let text = lines[i].as_ref().map_or("", |line| line.text.as_str());
            tree.set_plain_text(row.line, text);
        }
    }
    *world.resource_mut::<Hud>() = hud;
}
