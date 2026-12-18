//! The parish's data: the game's `parish` kind, one entry, read as
//! strictly as any data file.

use serde::Deserialize;

/// The `parish` entry: the town's own numbers and words, each a data edit.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parish {
    /// The seed every fresh run starts on: the sim clock's and the kit's
    /// random stream's.
    pub seed: u64,
    /// The hour's light.
    pub light: HourLight,
}

/// The light the hour gives: the ambient by day and by night, the hours
/// dawn and dusk ease between them over, and a lamp's full intensity.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HourLight {
    /// The ambient in full daylight, linear.
    pub day: [f32; 3],
    /// The ambient at night, linear.
    pub night: [f32; 3],
    /// Dawn's first and last hours: the daylight rises from 0 to 1 over
    /// them.
    pub dawn: [f32; 2],
    /// Dusk's first and last hours: the daylight falls from 1 to 0 over
    /// them.
    pub dusk: [f32; 2],
    /// A lamp's intensity in full night.
    pub lamp: f32,
}

/// 0 at and below `from`, 1 at and above `to`, eased between (smoothstep);
/// a span of no length steps at `from`.
fn eased([from, to]: [f32; 2], hour: f32) -> f32 {
    if to <= from {
        return f32::from(hour >= from);
    }
    let t = ((hour - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl HourLight {
    /// The daylight at `hour` of the day: 0 by night, 1 by day, eased over
    /// dawn and over dusk.
    #[must_use]
    pub fn daylight(&self, hour: f32) -> f32 {
        eased(self.dawn, hour) * (1.0 - eased(self.dusk, hour))
    }

    /// The ambient at `daylight`: the night's colour at 0, the day's at 1.
    #[must_use]
    pub fn ambient(&self, daylight: f32) -> [f32; 3] {
        std::array::from_fn(|i| self.night[i] + (self.day[i] - self.night[i]) * daylight)
    }

    /// A lamp's intensity at `daylight`: full at 0, out at 1.
    #[must_use]
    pub fn lamp_at(&self, daylight: f32) -> f32 {
        self.lamp * (1.0 - daylight)
    }
}
