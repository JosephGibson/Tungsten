//! What moves a stat of the sim's, in the parish's words: [`line`], which the
//! annals word an event's causes by.

use tungsten::core::{DataRegistry, Entity, World};
use tungsten::kit::sim::{InputRecord, RateRecord, SimClock, explain_rate};
use tungsten::kit::{Effects, Inventory, ItemBase, LineOutcome, LineRecord, Modifier, Stats};

use crate::features::parish::{self, HudWords};

/// A stat's line as [`line`] reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub text: String,
    /// Whether the stat holds a band.
    pub low: bool,
    /// Whether the sim has a change of it still to read: its inputs are
    /// the new ones and its bands' times the old motion's.
    pub pending: bool,
}

/// How near a stat's end counts as at it.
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
    let worn = serial.and_then(|serial| {
        let mut slots = world.get::<Inventory>(holder)?.slots();
        let (_, slot) = slots.find(|(_, slot)| slot.status() == Some(serial))?;
        let base = world
            .get_resource::<DataRegistry>()?
            .get::<ItemBase>(slot.item()?.base())?;
        Some(base.name().to_lowercase())
    });
    if let Some(worn) = worn {
        return worn;
    }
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

/// What moves `holder`'s `stat`: a stat on a rate as its rate an hour, the
/// cause of it and its next band (`-0.06/h  hungry at 14:20`), one moving
/// toward a target as its direction, the target and the cause (`falling to
/// 0.30  hunger`); the `steady` word for one that does not move, at its
/// target or held at one of its bounds by its rate. `None` while the sim
/// gives no record of it.
#[must_use]
pub fn line(world: &World, holder: Entity, stat: &str) -> Option<Line> {
    let words = &parish::data(world)?.hud;
    let clock = world.get_resource::<SimClock>()?;
    let record = explain_rate(world, holder, stat)?;
    let input = record.inputs.first()?;
    let way = if input.role == "rate" {
        let rate = input.value;
        let (least, most) = world.get::<Stats>(holder)?.bounds(stat)?;
        let left = [
            record.value - f64::from(least),
            f64::from(most) - record.value,
        ];
        (rate != 0.0 && left[usize::from(rate > 0.0)] > EDGE).then_some(rate)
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
