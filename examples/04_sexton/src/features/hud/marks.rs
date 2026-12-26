//! What is wrong with him, as the column of marks under the hour has it: a
//! need once a band of its stat holds or comes within hours, and his
//! corruption by its stage. What is well has no mark.

use tungsten::core::{Entity, World};
use tungsten::kit::sim::{RateRecord, SimClock, explain_rate};

use crate::features::graft;
use crate::features::notebook::dated;
use crate::features::parish::{self, Grade, HudWords, MarkRule, capital};

/// One mark as it hangs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub stat: String,
    /// Its picture's name, `ui_sign_<sign>_<grade>`.
    pub sign: String,
    pub grade: Grade,
    /// `Hungry at 14:20`, `Hungry, starving at 02:00 tomorrow`, `Whispers`.
    pub words: String,
}

/// `holder`'s marks in the parish's order; `None` while the sim has a change
/// of one of their stats still to read, whose bands' times are the old
/// motion's.
#[must_use]
pub fn read(world: &World, holder: Entity) -> Option<Vec<Mark>> {
    let words = &parish::data(world)?.hud;
    let mut marks = graft::marks::read(world, holder);
    for rule in &words.marks {
        // None for a stat a save from before it does not hold.
        let Some(record) = explain_rate(world, holder, &rule.stat) else {
            continue;
        };
        if record.pending {
            return None;
        }
        marks.extend(hang(world, words, rule, &record));
    }
    Some(marks)
}

/// The mark `rule` hangs by its stat's `record`, if any.
fn hang(world: &World, words: &HudWords, rule: &MarkRule, record: &RateRecord) -> Option<Mark> {
    let clock = world.get_resource::<SimClock>()?;
    let calendar = clock.calendar_in_use();
    let hour = calendar.day_ms() as f64 / f64::from(calendar.hours_per_day());
    let name = |band: usize| {
        let (stat, own) = (&rule.stat, format!("mark.{}.{band}", rule.stat));
        let word = words.words.get(&own).cloned();
        word.unwrap_or_else(|| words.word(&format!("{stat}.{band}")).to_owned())
    };
    let held = record.bands.iter().filter(|band| band.held);
    let ahead = record.bands.iter().filter(|band| !band.held);
    let next = ahead
        .filter_map(|band| Some((band.at?, band.band)))
        .min_by_key(|&(at, _)| at);
    let (grade, text) = match held.max_by_key(|band| band.band) {
        None => {
            let (at, band) = next?;
            let soon = clock.now() + (rule.soon? * hour) as u64;
            let words = format!("{} {}", name(band), when(world, words, "at", at));
            (Grade::Noted, (at <= soon).then_some(words)?)
        }
        Some(band) => {
            let grade = rule.grades.get(band.band).or(rule.grades.last())?;
            let mut text = name(band.band);
            match (rule.soon, band.at, next) {
                (Some(_), Some(at), _) => {
                    text = format!("{text} {}", when(world, words, "until", at));
                }
                (Some(_), None, Some((at, next))) => {
                    text = format!("{text}, {} {}", name(next), when(world, words, "at", at));
                }
                _ => {}
            }
            (*grade, text)
        }
    };
    Some(Mark {
        stat: rule.stat.clone(),
        sign: rule.sign.clone(),
        grade,
        words: capital(&text),
    })
}

/// The world time `at` after the word `by`, as `at 02:00 tomorrow` or `until
/// 09:30 on day 5`; the day's own hours are the time alone.
#[must_use]
pub fn when(world: &World, words: &HudWords, by: &str, at: u64) -> String {
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let ((today, ..), (day, hour, minute)) = (dated(world, now), dated(world, at));
    let time = format!("{} {hour:02}:{minute:02}", words.word(by));
    match day.saturating_sub(today) {
        0 => time,
        1 => format!("{time} {}", words.word("tomorrow")),
        _ => format!("{time} {} {day}", words.word("on")),
    }
}
