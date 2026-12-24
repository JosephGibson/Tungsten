//! What of the HUD comes and goes, by the game clock, so a pause holds it as
//! it is: a part that shows for a while ([`Showing`]), a shake, a flash.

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

    /// How much of it shows at `now`: 0 is gone, 1 is there.
    #[must_use]
    pub fn share(&self, now: f64) -> f32 {
        let (come, go) = (now - self.came, self.goes + FADE - now);
        ((come.min(go) / FADE).clamp(0.0, 1.0)) as f32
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
