//! The session (the roadmap's §2.3): what a tester's run needs beside the
//! game, each behind a switch read once at launch.
//!
//! - **The truth log** ([`Truth`], `SEXTON_TRUTH`): the annals written
//!   whole to `logs/truth.jsonl` in the user folder each time they change,
//!   a line an event with its causes and how it reached the Sexton, if it
//!   did. The notebook shows what he knows; this is what happened, for
//!   whoever sits beside the tester.
//! - **The tester's keys** ([`Tester`], `SEXTON_TESTER`): from the first
//!   frame the engine's ten debug actions are bound to nothing, so no key
//!   of a tester's opens a debug view, and their own bindings are saved as
//!   ever. The engine has no switch that leaves the views out of a build
//!   (the forced-change log's row 16).
//! - **The ten days**: the script actions `keep`, his meals and rest
//!   stood in for, and `night`, the game's skip to the next waking hour,
//!   which with the kit's `sim_speed` make an idle day a script can play.

use std::path::{Path, PathBuf};

use tungsten::Plugin;
use tungsten::core::persist::write_atomic;
use tungsten::core::save::Value;
use tungsten::core::{ActionMap, SaveSlots, Schedule, Stage, World, system};
use tungsten::kit::sim::{Skipped, add_delta};

use crate::features::annals::Annals;
use crate::features::notebook::{self, Notebook};
use crate::features::sexton::{self, sleep};
use crate::features::spiral;

/// The switches' variables: set to anything but nothing or `0`, on.
pub const TRUTH_VAR: &str = "SEXTON_TRUTH";
pub const TESTER_VAR: &str = "SEXTON_TESTER";

/// The truth log's folder, beside the saves' folder, and its file.
pub const LOGS: &str = "logs";
pub const FILE: &str = "truth.jsonl";

/// The systems' names in the schedule.
pub const WRITE: &str = "session_truth";
pub const UNBIND: &str = "session_keys";

/// The engine's ten debug actions, on F1 to F8, F10 and the middle button
/// by default: the eight views' toggles, the inspector's pick and the
/// level editor.
pub const DEBUG_ACTIONS: [&str; 10] = [
    "engine_toggle_physics_debug",
    "engine_toggle_systems_overlay",
    "engine_toggle_inspector",
    "engine_inspector_pick",
    "engine_toggle_hud",
    "engine_toggle_ui_bounds",
    "engine_toggle_ui",
    "engine_toggle_ui_inspector",
    "engine_toggle_log_console",
    "engine_toggle_level_editor",
];

/// His needs `keep` fills.
const KEPT: [&str; 2] = ["food", "rest"];

/// Whether the truth log is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Truth {
    pub on: bool,
}

/// Whether the tester's keys hold: the debug actions bound to nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tester {
    pub on: bool,
}

/// Whether the variable `name` switches something on.
fn switched(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| !value.is_empty() && value != "0")
}

/// Reads the two switches into [`Truth`] and [`Tester`], adds [`write`]
/// and [`unbind`] to the frame's update, and the script actions `keep`
/// and `night`.
pub struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        let on = switched(TRUTH_VAR);
        world.insert_resource(Truth { on });
        let on = switched(TESTER_VAR);
        world.insert_resource(Tester { on });
        let mut written = None;
        let write = system(WRITE, move |world: &mut World| write(world, &mut written));
        schedule.add(Stage::Update, write);
        schedule.add(Stage::Update, system(UNBIND, unbind));
        world.add_script_action(
            "keep",
            "Fills the Sexton's food and rest by the sim's delta: his meals and his bed, stood in for.",
            |world, _| keep(world),
        );
        world.add_script_action(
            "night",
            "Passes world time to the next waking hour by the game's skip, the Sexton watched: a night slept where he stands, ended early if he starts to starve.",
            |world, _| night(world).map(|_| ()),
        );
    }
}

/// Where the truth log is written: [`FILE`] in [`LOGS`] beside the saves'
/// folder. `None` with no user folder.
#[must_use]
pub fn path(world: &World) -> Option<PathBuf> {
    let saves = world.get_resource::<SaveSlots>().and_then(SaveSlots::dir)?;
    Some(saves.parent()?.join(LOGS).join(FILE))
}

/// The truth log's text: a line an event, oldest first, each a JSON
/// object `{id, day, hour, kind, subject, detail, causes, reached}`: the
/// event's number, its day and its hour as `02:10`, its kind, who it is
/// about, what happened as the parish's word key, its causes as `{word,
/// amount, event}` and how it reached him, `{day, hour, how, by}`, or
/// null where it has not; `by` null where no one is named.
#[must_use]
pub fn lines(world: &World) -> String {
    let none = (Annals::default(), Notebook::default());
    let annals = world.get_resource::<Annals>().unwrap_or(&none.0);
    let notebook = world.get_resource::<Notebook>().unwrap_or(&none.1);
    let hour = |at: u64| {
        let (day, hour, minute) = notebook::dated(world, at);
        (
            Value::from(day),
            Value::from(format!("{hour:02}:{minute:02}")),
        )
    };
    let mut text = String::new();
    for event in &annals.events {
        let causes = event.causes.iter().map(|cause| {
            Value::from_iter([
                ("word", Value::from(cause.word.as_str())),
                ("amount", Value::from(cause.amount)),
                ("event", Value::from(cause.event)),
            ])
        });
        let reached = notebook.entry(event.id).map(|entry| {
            let (day, hour) = hour(entry.at);
            Value::from_iter([
                ("day", day),
                ("hour", hour),
                ("how", Value::from(entry.how.name())),
                ("by", Value::from(entry.by.clone())),
            ])
        });
        let (day, hour) = hour(event.at);
        let line = Value::from_iter([
            ("id", Value::from(event.id)),
            ("day", day),
            ("hour", hour),
            ("kind", Value::from(event.kind.name())),
            ("subject", Value::from(event.subject.name.as_str())),
            ("detail", Value::from(event.detail.as_str())),
            ("causes", causes.collect()),
            ("reached", reached.unwrap_or(Value::Null)),
        ]);
        text.push_str(&line.to_string());
        text.push('\n');
    }
    text
}

/// What of the annals a change moves: each event's number and time and
/// when it reached him, folded into one number.
fn mark(annals: &Annals) -> u64 {
    let mut mark: u64 = 0xcbf2_9ce4_8422_2325;
    let mut fold = |value: u64| {
        mark = (mark ^ value).wrapping_mul(0x0100_0000_01b3);
    };
    for event in &annals.events {
        fold(u64::from(event.id));
        fold(event.at);
        fold(event.reach.map_or(u64::MAX, |reach| reach.at));
    }
    mark
}

/// `session_truth`, each frame: with [`Truth`] on and a user folder, the
/// log is written whole when the annals have changed since the last
/// write, `written` keeping what that one held. A write that fails is
/// logged and not tried again until the annals change.
pub fn write(world: &mut World, written: &mut Option<u64>) {
    let on = world.get_resource::<Truth>().is_some_and(|truth| truth.on);
    let Some(annals) = world.get_resource::<Annals>().filter(|_| on) else {
        *written = None;
        return;
    };
    let now = mark(annals);
    if *written == Some(now) {
        return;
    }
    let Some(path) = path(world) else {
        return;
    };
    if let Err(err) = write_atomic(&path, lines(world).as_bytes()) {
        log::warn!("The truth log is not written: {err}");
    }
    *written = Some(now);
}

/// `session_keys`, each frame: with [`Tester`] on and a debug action
/// bound, the ten of [`DEBUG_ACTIONS`] come off the shipped bindings and
/// the player's file is laid over them again. So a save of the bindings
/// writes none of it, a reset gives no key back, and a reload of
/// `input.json` gives one back for a frame at most.
pub fn unbind(world: &mut World) {
    let on = world
        .get_resource::<Tester>()
        .is_some_and(|tester| tester.on);
    let Some(map) = world.get_resource_mut::<ActionMap>().filter(|_| on) else {
        return;
    };
    let mut bound = DEBUG_ACTIONS.iter().map(|action| map.bindings(action));
    if bound.all(<[_]>::is_empty) {
        return;
    }
    let unbound = |mut map: ActionMap| {
        for action in DEBUG_ACTIONS {
            map.replace_bindings(action, Vec::new());
        }
        map
    };
    let player = map.user_layer_path().map(Path::to_path_buf);
    let mut shipped = std::mem::replace(map, ActionMap::new());
    shipped.reset_all();
    // Once under the player's file and once over it, for a debug key of
    // their own.
    *map = unbound(unbound(shipped).with_user_layer(player.as_deref()));
}

/// The `keep` action: his food and his rest filled, each by a delta of
/// its whole range, which the sim clamps at its full.
///
/// # Errors
///
/// With no run live.
pub fn keep(world: &mut World) -> Result<(), String> {
    let sexton = sexton::entity(world).ok_or("no run is live")?;
    for stat in KEPT {
        add_delta(world, sexton, stat, 1.0);
    }
    Ok(())
}

/// The `night` action: the game's skip to the next waking hour, the
/// Sexton watched, so a night of the spiral passes as a slept one does.
///
/// # Errors
///
/// With no run live, before the clock's first step, or as the skip
/// refuses.
pub fn night(world: &mut World) -> Result<Skipped, String> {
    let sexton = sexton::entity(world).ok_or("no run is live")?;
    let wake = sleep::next_wake(world).ok_or("the clock has not started")?;
    spiral::pass(world, wake, &[sexton]).map_err(|err| format!("the skip refused: {err:?}"))
}
