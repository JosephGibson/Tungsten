//! What a save holds, part of the seam the shell calls: [`SaveGame`], how
//! a live run becomes one ([`capture`]) and the slot row's one line
//! ([`summary`]). The run is a `WorldSave`: the entities gameplay names
//! (the Sexton globally, each room's objects in its room's area), their
//! changes and the spawns they made, with the resources, captured and
//! restored in one call each, and `room`, the room the Sexton stood in,
//! which a continue starts. A change of shape bumps the schema and
//! writes `migrate_step` over `tungsten::core::save::Value` (`serde_json`'s,
//! re-exported).

use serde::{Deserialize, Serialize};
use tungsten::core::save::{WorldSave, capture_world};
use tungsten::core::{SaveData, World};
use tungsten::kit::Health;

use crate::features::sexton;
use crate::features::town::TOWN;
use crate::features::trip;
use crate::shell::{self, RunMeta};

/// A save: the shell's run data, the run's World and the room the Sexton
/// was in.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveGame {
    pub meta: RunMeta,
    pub world: WorldSave,
    /// The room he stood in, `None` in town: a continue starts it.
    pub room: Option<String>,
}

impl SaveData for SaveGame {
    /// Bump it when `SaveGame` changes shape, and add the step from the old
    /// schema to `migrate_step`. The template's sample wrote schemas 1 to 5,
    /// so a save it wrote while the copy still ran it reads as an older
    /// version's. Schema 7 gave the Sexton his four fuels with no step
    /// from 6, whose Sexton would carry none of them, schema 8 the
    /// townspeople their corruption and the town its district with no step
    /// from 7, whose people would carry none, and schema 9 the Sexton his
    /// sprint with no step from 8, whose Sexton would carry neither its
    /// ability nor his `wind`, schema 10 the site its packs with no step
    /// from 9, whose site no longer lays as it did, and schema 11 the law
    /// its eight edicts, what each has been judged for and what the town
    /// remembers with no step from 10, whose one edict kept neither: an older
    /// save is refused. A field that reads right where a save lacks it, as an
    /// entry's `read`, needs neither.
    const SCHEMA: u32 = 11;
}

/// The live run as a save; `None` with no run, no Sexton or a dead one.
/// A room change in flight saves too: the room is the one he stands in.
#[must_use]
pub fn capture(world: &World) -> Option<SaveGame> {
    let meta = shell::run_meta(world)?;
    let sexton = sexton::entity(world)?;
    if world.get::<Health>(sexton).is_none_or(Health::is_dead) {
        return None;
    }
    let room = trip::room(world).map(str::to_owned);
    let world = capture_world(world)
        .inspect_err(|err| log::warn!("The run was not saved: {err}"))
        .ok()?;
    Some(SaveGame { meta, world, room })
}

/// A save's line on its slot row: where the Sexton was, by the room's ID.
#[must_use]
pub fn summary(save: &SaveGame) -> String {
    format!("In the {}", save.room.as_deref().unwrap_or(TOWN))
}
