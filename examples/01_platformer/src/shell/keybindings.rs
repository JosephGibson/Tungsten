//! Keybindings: a row per action `input.json`'s `labels` lists, on one grid
//! under the card: its label, its Primary and Alternate key or mouse
//! binding and its Gamepad binding (`ActionMap::binding_at`), and a Reset,
//! each column as wide as its widest cell, so the cells line up; the card
//! scrolls only when the rows outgrow the viewport.
//! A cell captures the next press for 5 real seconds; a press of the other
//! device class is refused, and a binding another listed action holds asks
//! to swap. Each change persists through the action map's user layer;
//! Reset and Reset all return to the shipped bindings (`ActionMap::reset`).
//! The action map refuses a label for a `ui_*` or `engine_*` action, so the
//! menus cannot be lost. The screen is `assets/ui/screens/keybindings.json`,
//! its rows what [`bind`] registers.

use tungsten::core::ui::{UiBindings, UiEvent, UiKey, UiRouter, UiRow, UiTree, screen_build};
use tungsten::core::{ActionMap, ActionMapError, Binding, BindingDevice, World};
use tungsten::screens::{self, Confirm, toast};
use tungsten::{GameState, StateContext, StateId};

use super::{Menu, events};

pub const KEYBINDINGS: StateId = "keybindings";
/// A row's binding columns.
pub const COLUMNS: [&str; 3] = ["Primary", "Alternate", "Gamepad"];
/// Real seconds a capture waits for a press.
pub const CAPTURE_SECS: f32 = 5.0;
const RESET_ALL: UiKey = UiKey::new("reset_all");
/// Each column's control in the file's row, its Reset last.
const CONTROLS: [&str; 4] = ["primary", "alternate", "gamepad", "reset"];
/// Each column's cell: the device and the index among the action's
/// bindings on it.
const CELLS: [(BindingDevice, usize); 3] = [
    (BindingDevice::Keyboard, 0),
    (BindingDevice::Keyboard, 1),
    (BindingDevice::Gamepad, 0),
];

/// The key of `action`'s cell in `column`, its Reset at column 3, as
/// `keys/jump/primary`.
fn cell_key(action: &str, column: usize) -> String {
    format!("keys/{action}/{}", CONTROLS[column])
}

/// The action and the column of the control keyed `key`.
fn cell_of(world: &World, key: UiKey) -> Option<(String, usize)> {
    let map = world.get_resource::<ActionMap>()?;
    map.labelled().iter().find_map(|(action, _)| {
        let column = (0..4).find(|column| UiKey::new(&cell_key(action, *column)) == key)?;
        Some((action.clone(), column))
    })
}

/// The rows `keybindings.json` repeats, `key_bindings`: the action's
/// `label`, `reset_name`, and for each of `primary`, `alternate` and
/// `gamepad` the binding, or the seconds left while its cell waits for a
/// press, with its `<column>_name` and its `<column>_look`, `key_waiting`
/// while it waits.
pub(super) fn bind(bindings: &mut UiBindings) {
    bindings.rows("key_bindings", |world| {
        let Some(map) = world.get_resource::<ActionMap>() else {
            return Vec::new();
        };
        let router = world.resource::<UiRouter>();
        let tree = world.resource::<UiTree>();
        let waiting = router.capturing().and_then(|cell| tree.key(cell));
        let left = router.capture_remaining().unwrap_or_default().ceil();
        let row = |(action, label): &(String, String)| {
            let row = UiRow::new(action.as_str())
                .with("label", label.as_str())
                .with("reset_name", format!("Reset {label}"));
            (0..COLUMNS.len()).fold(row, |row, column| {
                let (device, index) = CELLS[column];
                let waits = waiting == Some(UiKey::new(&cell_key(action, column)));
                let binding = map.binding_at(action, device, index);
                let text = match binding.map(|binding| binding.label().into_owned()) {
                    _ if waits => {
                        let wanted = ["key", "button"][usize::from(column == 2)];
                        format!("Press a {wanted}… ({left} s)")
                    }
                    bound => bound.unwrap_or_else(|| "—".to_owned()),
                };
                let field = CONTROLS[column];
                row.with(field, text)
                    .with(
                        format!("{field}_name"),
                        format!("{label} {}", COLUMNS[column]),
                    )
                    .with(
                        format!("{field}_look"),
                        ["", "key_waiting"][usize::from(waits)],
                    )
            })
        };
        map.labelled().iter().map(row).collect()
    });
}

/// Persists the action map's user layer; without a user folder the change
/// lasts the run.
fn persist(world: &mut World) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    match map.persist() {
        Ok(()) | Err(ActionMapError::MissingSourcePath) => {}
        Err(error) => log::warn!("Bindings not saved: {error}"),
    }
}

/// Returns every action, or only `only`, to its shipped bindings, and
/// persists.
pub fn reset(world: &mut World, only: Option<&str>) {
    let Some(map) = world.get_resource_mut::<ActionMap>() else {
        return;
    };
    match only {
        Some(action) => map.reset(action),
        None => map.reset_all(),
    }
    persist(world);
}

/// `action`'s cell in `column` took `binding`.
fn captured(world: &mut World, action: String, column: usize, binding: Binding) {
    let (device, index) = CELLS[column];
    if binding.device() != device {
        let wanted = ["keys", "keys", "pad buttons"][column];
        return toast(world, format!("{} takes {wanted}", COLUMNS[column]));
    }
    let map = world.resource_mut::<ActionMap>();
    let old = map.binding_at(&action, device, index);
    let holder = map
        .labelled()
        .iter()
        .find(|(other, _)| *other != action && map.bindings(other).contains(&binding));
    let Some((other, label)) = holder.cloned() else {
        map.set_binding_at(&action, device, index, binding);
        return persist(world);
    };
    let swap = move |world: &mut World| {
        let map = world.resource_mut::<ActionMap>();
        let theirs = map.bindings(&other).iter();
        let theirs = theirs.filter_map(|each| if *each == binding { old } else { Some(*each) });
        map.replace_bindings(other.as_str(), theirs.collect());
        map.set_binding_at(&action, device, index, binding);
        persist(world);
    };
    let ask = Confirm::new(&format!("Already used by {label}. Swap?"), "Swap", "Cancel");
    screens::ask(world, ask.on_yes(swap));
}

/// The keybindings screen.
#[derive(Default)]
pub struct KeybindingsState {
    menu: Option<Menu>,
    /// The action and the column capturing, which the router times out.
    capture: Option<(String, usize)>,
}

impl GameState for KeybindingsState {
    fn id(&self) -> StateId {
        KEYBINDINGS
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        self.menu = Some(Menu::new(ctx.world, "keybindings"));
    }

    fn on_exit(&mut self, ctx: &mut StateContext) {
        if self.capture.take().is_some() {
            ctx.world.resource_mut::<UiRouter>().cancel_capture();
        }
    }

    fn on_resume(&mut self, ctx: &mut StateContext) {
        if let Some(menu) = &self.menu {
            menu.focus(ctx.world);
            screen_build::refresh(ctx.world, menu.root);
        }
    }

    fn update(&mut self, world: &mut World) {
        // A cancel or Back closes the screen there; nothing while capturing.
        let Some(menu) = self.menu.as_mut() else {
            return;
        };
        let (root, chosen) = (menu.root, menu.chosen(world));
        if let Some((action, column)) = self.capture.take() {
            let ended = events(world).into_iter().find_map(|event| match event {
                UiEvent::InputCaptured { binding, .. } => Some(Some(binding)),
                UiEvent::CaptureCancelled { .. } => Some(None),
                _ => None,
            });
            match ended {
                Some(Some(binding)) => captured(world, action, column, binding),
                Some(None) => {}
                None => self.capture = Some((action, column)),
            }
        } else if chosen == Some(RESET_ALL) {
            reset(world, None);
        } else if let Some((action, column)) = chosen.and_then(|key| cell_of(world, key)) {
            let cell = screen_build::node(world, root, &cell_key(&action, column));
            match cell.filter(|_| column < COLUMNS.len()) {
                Some(cell) => {
                    let router = world.resource_mut::<UiRouter>();
                    router.capture_next_input_for(cell, CAPTURE_SECS);
                    self.capture = Some((action, column));
                }
                None => reset(world, Some(&action)),
            }
        }
        screen_build::refresh(world, root);
    }
}
