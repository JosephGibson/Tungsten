//! What is wrong with his body, for the HUD's column: one mark for his
//! wounds, one for a part that is worn or gone, one for heat and one for
//! power, each on the worst of its kind with how many more there are.

use tungsten::core::{Entity, World};
use tungsten::kit::sim::SimClock;

use super::{SLOTS, State, by_use, dark, darkens, gone, hour_ms, left, seizes, state, worn};
use crate::features::harm;
use crate::features::hud::marks::{Mark, when};
use crate::features::parish::{self, Grade, HudWords, capital};

/// The hours ahead at which his grafts' going dark is worth a mark.
const SOON: f64 = 6.0;

/// The slot whose site is `site`.
#[must_use]
pub fn slot_of(site: &str) -> Option<&'static str> {
    SLOTS
        .iter()
        .find(|(_, at)| *at == site)
        .map(|&(slot, _)| slot)
}

/// `text` as a mark of `kind`, with `, and 2 more` for `more` of them.
fn mark(words: &HudWords, kind: &str, sign: &str, grade: Grade, text: String, more: usize) -> Mark {
    let more = match more {
        0 => String::new(),
        more => format!(", {} {more} {}", words.word("and"), words.word("more")),
    };
    Mark {
        stat: kind.to_owned(),
        sign: sign.to_owned(),
        grade,
        words: capital(&(text + &more)),
    }
}

/// The name of `slot`, or of a site with none.
fn part(words: &HudWords, slot: &str) -> String {
    words.word(&format!("part.{slot}")).to_owned()
}

/// The mark of the parts of him that wear out and of those that are gone,
/// named by the one with the least use left, a gone one after them all. Use
/// alone says so: a part too hot or in the dark is no further from its end.
fn wear(world: &World, sexton: Entity, words: &HudWords, now: u64) -> Option<Mark> {
    let mut all = Vec::new();
    for (slot, _) in SLOTS {
        match worn(world, sexton, slot) {
            Some(item) if by_use(world, item, now) != State::Sound => {
                all.push((left(world, item, now), slot, Some(item)));
            }
            None if gone(world, sexton, slot).is_some() => all.push((1.0, slot, None)),
            _ => {}
        }
    }
    let &(least, slot, item) = all.iter().min_by(|a, b| a.0.total_cmp(&b.0))?;
    let (grade, says) = match item {
        None => (Grade::Mind, words.word("gone").to_owned()),
        Some(_) if least <= 0.0 => (Grade::Failing, words.word("seized").to_owned()),
        Some(item) => {
            let at = seizes(world, sexton, item).map(|at| when(world, words, "seizes", at));
            let fails = || words.word("body.failing").to_owned();
            (Grade::Failing, at.unwrap_or_else(fails))
        }
    };
    let text = format!("{} {says}", part(words, slot));
    Some(mark(words, "wear", slot, grade, text, all.len() - 1))
}

/// The marks of `sexton`'s body, in the order they hang.
#[must_use]
pub fn read(world: &World, sexton: Entity) -> Vec<Mark> {
    let (Some(parish), Some(clock)) = (parish::data(world), world.get_resource::<SimClock>())
    else {
        return Vec::new();
    };
    let words = &parish.hud;
    let mut marks = Vec::new();
    let wounds = harm::wounds(world, sexton);
    if let Some((site, at)) = wounds.iter().max_by_key(|(_, at)| *at) {
        let slot = slot_of(site).unwrap_or(site);
        let closes = when(world, words, "closes", *at);
        let text = format!("{} {}, {closes}", part(words, slot), words.word("cut"));
        marks.push(mark(
            words,
            "wounds",
            "bleeding",
            Grade::Once,
            text,
            wounds.len() - 1,
        ));
    }
    marks.extend(wear(world, sexton, words, clock.now()));
    let states = SLOTS.map(|(slot, _)| (slot, state(world, sexton, slot)));
    let hot = states
        .iter()
        .filter(|(_, state)| *state == Some(State::Hot));
    let hot: Vec<&str> = hot.map(|(slot, _)| *slot).collect();
    if let Some(slot) = hot.first() {
        let text = format!("{} {}", part(words, slot), words.word("hot"));
        let more = hot.len() - 1;
        marks.push(mark(words, "heat", "heat", Grade::Failing, text, more));
    }
    // One that has seized asks for no power.
    let asks = |state: State| state != State::Seized;
    if states.iter().any(|(_, state)| state.is_some_and(asks)) {
        let soon = clock.now() + (SOON * hour_ms(world)) as u64;
        let ahead = darkens(world, sexton).filter(|&at| at <= soon);
        if dark(world, sexton) {
            let text = words.word("power.none").to_owned();
            marks.push(mark(words, "power", "supply", Grade::Failing, text, 0));
        } else if let Some(at) = ahead {
            let text = format!(
                "{} {}",
                words.word("power.ends"),
                when(world, words, "at", at)
            );
            marks.push(mark(words, "power", "supply", Grade::Mind, text, 0));
        }
    }
    marks
}
