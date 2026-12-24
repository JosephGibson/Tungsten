//! The save and load screen in a card that scrolls: the autosaves, newest
//! first, under a small "Autosaves" label, then the ten slots under
//! "Slots". Each row's button holds the slot's name and, smaller, muted and
//! in mono, its details: when, playtime, an older version's number and the
//! game's summary, or "Empty", "Saved by a newer version" or "Damaged". An
//! empty row reads quieter; a newer or damaged slot is neither loaded nor
//! overwritten, and any slot with a file can be deleted after a confirm, a
//! delete that fails saying so; Delete stays muted until its row has focus.
//! Save mode (from pause) saves to an empty slot at once and asks before it
//! overwrites; it shows no autosave, only a note on when they are written.
//! Load mode (from the title, pause and game over) starts the run from a
//! ready slot, asking first over an older version's save or a live run that
//! is not checkpointed. The screen is `assets/ui/screens/saves.json`, its
//! rows and words what [`bind`] registers over a [`SavesView`].

use std::cmp::Reverse;
use std::time::{SystemTime, UNIX_EPOCH};

use tungsten::core::save::SaveError;
use tungsten::core::ui::{UiBindings, UiKey, UiRow, UiTree, WidgetId, screen_build, widgets};
use tungsten::core::{SaveSlots, World};
use tungsten::screens::{self, Confirm, toast};
use tungsten::{GameState, StateContext, StateId};

use super::options::GameOptions;
use super::{Menu, SLOTS, Shell, SlotState, load, read_slots, save_to, stack, version_note};
use crate::save;

pub const SAVES: StateId = "saves";
/// A row's two controls in the file, its slot's button and its Delete.
const CONTROLS: [&str; 2] = ["use", "delete"];

/// What the screen does with a slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Save,
    Load,
}

/// What the screen shows: what it does with a slot, and the slots as it
/// last read them, the autosaves first, the newest first. A resource
/// [`SavesState`] owns; absent, every slot as it is while saving is off.
pub struct SavesView {
    pub mode: Mode,
    pub rows: Vec<(&'static str, SlotState)>,
}

impl Default for SavesView {
    fn default() -> Self {
        let rows = SLOTS.map(|slot| (slot, SlotState::Off)).to_vec();
        let mode = Mode::Load;
        Self { mode, rows }
    }
}

/// Runs `read` on what the screen shows.
fn viewed<T>(world: &World, read: impl FnOnce(&SavesView) -> T) -> T {
    match world.get_resource::<SavesView>() {
        Some(view) => read(view),
        None => read(&SavesView::default()),
    }
}

/// The words and the rows `saves.json` names: `saves_title` and
/// `autosave_note`, `saves_to_load` and `saves_to_write` by the mode, and
/// the two lists, `autosave_rows` and `slot_rows`.
pub(super) fn bind(bindings: &mut UiBindings) {
    bindings
        .text("saves_title", |w| {
            let saving = viewed(w, |view| view.mode == Mode::Save);
            ["Load", "Save"][usize::from(saving)].to_owned()
        })
        .text("autosave_note", |w| {
            let on = w.resource::<GameOptions>().autosave;
            let written = "Written as you play, when you pause and when you quit.";
            [written, "Autosave is off."][usize::from(!on)].to_owned()
        })
        .visible("saves_to_load", |w| {
            viewed(w, |view| view.mode == Mode::Load)
        })
        .visible("saves_to_write", |w| {
            viewed(w, |view| view.mode == Mode::Save)
        })
        .rows("autosave_rows", |w| viewed(w, |view| rows(w, view, true)))
        .rows("slot_rows", |w| viewed(w, |view| rows(w, view, false)));
}

/// The key of a control of `slot`'s row, as `slots/slot_1/use`.
fn row_key(slot: &str, control: &str) -> String {
    let list = ["slots", "autosaves"][usize::from(autosave(slot))];
    format!("{list}/{slot}/{control}")
}

/// The rows of `view`'s autosaves or of its slots. Each gives its slot's
/// `name`; `details`, all it tells in two lines, and apart, for a file that
/// lays them out itself, `place` (where the player was, else what is wrong
/// with the save or missing), `age` and `played`; `look`, by its state;
/// `usable` while the mode can use it, `written` while it has a file; and
/// its Delete's `delete_name` and `delete_look`, `delete_hot` while the row
/// has the focus.
fn rows(world: &World, view: &SavesView, autosaves: bool) -> Vec<UiRow> {
    let tree = world.resource::<UiTree>();
    let focused = tree.focused().and_then(|id| tree.key(id));
    let listed = view.rows.iter().filter(|row| autosave(row.0) == autosaves);
    let row = |(slot, state): &(&'static str, SlotState)| {
        let name = slot_name(slot);
        let hot = CONTROLS.map(|control| Some(UiKey::new(&row_key(slot, control))));
        let empty = matches!(state, SlotState::Empty);
        let usable = matches!(state, SlotState::Ready(..)) || (empty && view.mode == Mode::Save);
        let (look, place) = told(world, state);
        let (details, ago, played) = match state {
            SlotState::Ready(save, at) => {
                let (ago, played) = (age(*at), clock(save.meta.playtime_secs) + " played");
                let note = version_note(world, &save.meta.game_version);
                let note = note.map_or(String::new(), |note| format!(" · {note}"));
                let summary = save::summary(save);
                let details = format!("{ago} · {played}{note}\n{summary}");
                (details, ago, played)
            }
            _ => (place.clone(), String::new(), String::new()),
        };
        UiRow::new(*slot)
            .with("details", details)
            .with("place", place)
            .with("age", ago)
            .with("played", played)
            .with("look", look)
            .flag("usable", usable)
            .flag("written", !empty && !matches!(state, SlotState::Off))
            .with("delete_name", format!("Delete {name}"))
            .with(
                "delete_look",
                ["delete", "delete_hot"][usize::from(hot.contains(&focused))],
            )
            .with("name", name)
    };
    listed.map(row).collect()
}

/// The look of a slot's state in the theme, and where the player was in its
/// save, else what is wrong with it or missing.
fn told(world: &World, state: &SlotState) -> (&'static str, String) {
    let (look, words) = match state {
        SlotState::Ready(save, _) => match version_note(world, &save.meta.game_version) {
            Some(note) => return ("save_noted", note),
            None => return ("save_ready", save::summary(save)),
        },
        SlotState::Off => ("save_off", "Saving is off"),
        SlotState::Empty => ("save_empty", "Empty"),
        SlotState::Older(_) => ("save_older", "Saved by an older version"),
        SlotState::Newer => ("save_newer", "Saved by a newer version"),
        SlotState::Damaged => ("save_damaged", "Damaged"),
    };
    (look, words.to_owned())
}

/// The save and load screen.
pub struct SavesState {
    mode: Mode,
    menu: Option<Menu>,
    /// The place of the control that opened the screen above, its row and
    /// which of [`CONTROLS`]: what stands there takes focus back, since a
    /// deleted autosave's row moves below the others.
    opened: Option<(usize, usize)>,
}

impl SavesState {
    #[must_use]
    pub fn new(mode: Mode) -> Self {
        let (menu, opened) = (None, None);
        Self { mode, menu, opened }
    }

    /// Reads the slots, the autosaves newest first and none in Save mode.
    fn read(&self, world: &mut World) {
        let (mut rows, _) = read_slots(world);
        rows.retain(|(slot, _)| self.mode == Mode::Load || !autosave(slot));
        rows.sort_by_key(|(slot, state)| match state {
            SlotState::Ready(_, at) if autosave(slot) => (false, Reverse(Some(*at))),
            _ => (!autosave(slot), Reverse(None)),
        });
        let mode = self.mode;
        world.insert_resource(SavesView { mode, rows });
    }

    /// Focuses the control where the screen above was opened, else the
    /// first slot that can take focus, else Back.
    fn focus(&self, world: &mut World, root: WidgetId) {
        let rows = &world.resource::<SavesView>().rows;
        let slots = (0..rows.len()).map(|row| (row, 0));
        let places = self.opened.into_iter().chain(slots);
        let keys = places
            .filter_map(|(row, control)| Some(row_key(rows.get(row)?.0, CONTROLS[control])))
            .chain(["back".to_owned()]);
        let controls: Vec<_> = keys
            .filter_map(|key| screen_build::node(world, root, &key))
            .collect();
        widgets::focus_first(world.resource_mut::<UiTree>(), controls);
    }

    /// Reads the slots again and shows them.
    fn refresh(&self, world: &mut World) {
        self.read(world);
        if let Some(menu) = &self.menu {
            screen_build::refresh(world, menu.root);
            self.focus(world, menu.root);
        }
    }

    /// The row of `slot`, in `state`, activated.
    fn use_row(&self, world: &mut World, slot: &'static str, state: SlotState) {
        let name = slot_name(slot);
        match (state, self.mode) {
            (SlotState::Empty, Mode::Save) => {
                saved(world, slot);
                self.refresh(world);
            }
            (SlotState::Ready(..), Mode::Save) => {
                let ask = Confirm::new(&format!("Overwrite {name}?"), "Overwrite", "Cancel");
                screens::ask(world, ask.on_yes(move |world| saved(world, slot)));
            }
            (SlotState::Ready(save, _), Mode::Load) => load(world, slot, *save),
            _ => {}
        }
    }
}

/// Saves the run to `slot` and says how it went.
fn saved(world: &mut World, slot: &'static str) {
    let name = slot_name(slot);
    let text = match save_to(world, slot) {
        true => format!("Saved to {name}"),
        false => format!("{name} could not be saved"),
    };
    toast(world, text);
}

/// Deletes `slot`'s file, so it can be written again; a file that stays
/// keeps the slot read-only, and a toast says so.
fn delete(world: &mut World, slot: &'static str) {
    match world.resource::<SaveSlots>().delete(slot) {
        Ok(()) | Err(SaveError::NotFound { .. }) => {
            let shell = world.resource_mut::<Shell>();
            shell.read_only.retain(|kept| *kept != slot);
        }
        Err(error) => {
            log::warn!("Save slot '{slot}' not deleted: {error}");
            toast(world, format!("{} could not be deleted", slot_name(slot)));
        }
    }
}

/// A slot's name on screen: "Slot 1", "Autosave 1", or "Autosave" for the
/// old shell's one.
pub(crate) fn slot_name(slot: &str) -> String {
    match (slot.strip_prefix("slot_"), slot.strip_prefix("autosave_")) {
        (Some(number), _) => format!("Slot {number}"),
        (_, Some(number)) => format!("Autosave {number}"),
        _ => "Autosave".to_owned(),
    }
}

/// Whether `slot` is an autosave, the old shell's included.
fn autosave(slot: &str) -> bool {
    !slot.starts_with("slot_")
}

/// How long ago a save written at `at` (Unix ms) was, roughly.
pub(crate) fn age(at: u64) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let now = u64::try_from(now.as_millis()).unwrap_or(u64::MAX);
    match now.saturating_sub(at) / 60_000 {
        0 => "just now".to_owned(),
        minutes @ 1..60 => format!("{minutes} min ago"),
        minutes @ 60..1440 => format!("{} h ago", minutes / 60),
        minutes => format!("{} days ago", minutes / 1440),
    }
}

/// Seconds as `m:ss`, or `h:mm:ss` past an hour.
fn clock(secs: f64) -> String {
    let secs = secs.max(0.0) as u64;
    let (hours, minutes, seconds) = (secs / 3600, secs / 60 % 60, secs % 60);
    match hours {
        0 => format!("{minutes}:{seconds:02}"),
        _ => format!("{hours}:{minutes:02}:{seconds:02}"),
    }
}

impl GameState for SavesState {
    fn id(&self) -> StateId {
        SAVES
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        self.read(ctx.world);
        stack(ctx.world).own_resource::<SavesView>();
        let menu = Menu::new(ctx.world, "saves");
        self.focus(ctx.world, menu.root);
        self.menu = Some(menu);
    }

    fn on_exit(&mut self, _ctx: &mut StateContext) {}

    fn on_resume(&mut self, ctx: &mut StateContext) {
        self.refresh(ctx.world);
    }

    fn update(&mut self, world: &mut World) {
        // A cancel or Back closes the screen there.
        let Some(menu) = self.menu.as_mut() else {
            return;
        };
        let (root, chosen) = (menu.root, menu.chosen(world));
        // Each Delete's look follows the focus.
        screen_build::refresh(world, root);
        let Some(key) = chosen else {
            return;
        };
        let mut rows = world.resource::<SavesView>().rows.iter().enumerate();
        let row = rows.find_map(|(row, (slot, state))| {
            let keys = CONTROLS.map(|control| UiKey::new(&row_key(slot, control)));
            let control = keys.iter().position(|each| *each == key)?;
            Some((row, control, *slot, state.clone()))
        });
        let Some((row, control, slot, state)) = row else {
            return;
        };
        self.opened = Some((row, control));
        if control == 0 {
            return self.use_row(world, slot, state);
        }
        let question = format!("Delete {}?", slot_name(slot));
        let ask = Confirm::new(&question, "Delete", "Cancel");
        screens::ask(world, ask.on_yes(move |world| delete(world, slot)));
    }
}
