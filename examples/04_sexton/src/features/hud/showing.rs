//! What of the HUD comes and goes, by the game clock, so a pause holds it as
//! it is: a part that shows for a while ([`Showing`]), words that show one at
//! a time ([`Turns`]), a shake, a flash.

use std::collections::VecDeque;

/// How long a part takes to come and to go, in game seconds.
pub const FADE: f64 = 0.2;

/// A part of the HUD that shows for a while: from when it comes, and to when
/// it starts to go, by the game's clock.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Showing {
    came: f64,
    goes: f64,
}

/// Gone.
impl Default for Showing {
    fn default() -> Self {
        let (came, goes) = (f64::NEG_INFINITY, f64::NEG_INFINITY);
        Self { came, goes }
    }
}

impl Showing {
    /// Shows it at `now` for `secs` more at the least: one on its way out
    /// turns back from where it is.
    pub fn show(&mut self, now: f64, secs: f64) {
        if now >= self.goes {
            self.came = now - f64::from(self.share(now)) * FADE;
        }
        self.goes = self.goes.max(now + secs);
    }

    /// Whether it is gone at `now`.
    #[must_use]
    pub fn gone(&self, now: f64) -> bool {
        now >= self.goes + FADE
    }

    /// How much of it shows at `now`: 0 is gone, 1 is there.
    #[must_use]
    pub fn share(&self, now: f64) -> f32 {
        let (come, go) = (now - self.came, self.goes + FADE - now);
        ((come.min(go) / FADE).clamp(0.0, 1.0)) as f32
    }
}

/// Whose words show, of those that hang in a column and would lie over one
/// another: one at a time, each in its turn, and before them all the one
/// under the pointer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Turns {
    /// Whose turn is on, then those that wait for theirs.
    all: VecDeque<String>,
    turn: Showing,
    /// The one last under the pointer.
    under: Option<String>,
    held: Showing,
}

impl Turns {
    /// Gives `who` a turn of `secs` once the others have had theirs. The one
    /// whose turn is on goes on for as long again, and one that waits keeps
    /// its place.
    pub fn add(&mut self, who: &str, now: f64, secs: f64) {
        let place = self.all.iter().position(|other| other == who);
        if place.is_none() {
            self.all.push_back(who.to_owned());
        }
        if self.all.front().is_some_and(|first| first == who) {
            self.turn.show(now, secs);
        }
    }

    /// Shows `who`, which the pointer is over, at once and for `secs` more.
    pub fn point(&mut self, who: &str, now: f64, secs: f64) {
        if self.under.as_deref() != Some(who) {
            let on = self.all.front().is_some_and(|first| first == who);
            self.held = if on { self.turn } else { Showing::default() };
            self.under = Some(who.to_owned());
        }
        self.held.show(now, secs);
    }

    /// Ends the turn that is over at `now` and whatever is of one `stays`
    /// has no more, and begins the next one's, of `secs`.
    pub fn pass(&mut self, now: f64, secs: f64, stays: impl Fn(&str) -> bool) {
        self.under = self.under.take().filter(|who| stays(who));
        let on = self.all.front().cloned();
        if self.turn.gone(now) {
            self.all.pop_front();
        }
        self.all.retain(|who| stays(who));
        if self.all.front() != on.as_ref() {
            self.turn = Showing::default();
            if !self.all.is_empty() {
                self.turn.show(now, secs);
            }
        }
    }

    /// Who speaks at `now`, and how much of the words shows.
    #[must_use]
    pub fn speaks(&self, now: f64) -> Option<(&str, f32)> {
        let under = self.under.as_deref().map(|who| (who, self.held.share(now)));
        let under = under.filter(|(_, share)| *share > 0.0 || now < self.held.goes);
        let first = self
            .all
            .front()
            .map(|who| (who.as_str(), self.turn.share(now)));
        under.or(first)
    }
}

/// How far to the right a thing stands `since` seconds into a shake of
/// `secs`: `by` to the left, as far to the right, and back.
#[must_use]
pub fn shake(since: f64, secs: f64, by: f32) -> f32 {
    let share = since / secs;
    let part = |from: f64, to: f64| (share - from) / (to - from);
    let at = match share {
        share if !(0.0..1.0).contains(&share) => 0.0,
        share if share < 0.25 => -part(0.0, 0.25),
        share if share < 0.75 => part(0.25, 0.75) * 2.0 - 1.0,
        _ => 1.0 - part(0.75, 1.0),
    };
    at as f32 * by
}

/// The light of a thing that blinks once every `secs`: 1, down to `to` at the
/// middle of each turn, and back.
#[must_use]
pub fn blink(now: f64, secs: f64, to: f32) -> f32 {
    let turn = (now / secs).rem_euclid(1.0) as f32;
    let down = 1.0 - (turn * 2.0 - 1.0).abs();
    1.0 - (1.0 - to) * down
}
