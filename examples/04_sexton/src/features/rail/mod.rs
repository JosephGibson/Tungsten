//! The rail of a page (`tools/ui.md`): the strip that names his five pages,
//! four of which stand yet. `rail.json` holds it, with the keys at its ends and
//! the hour, and each page's file includes it. A page opens over gameplay by
//! its own key or its sign on the HUD ([`asked`]), and turns to another by a
//! name on the strip or by the keys at its ends ([`turn`]).

pub mod list;

use tungsten::core::ui::{UiBindings, UiKey, UiTree, WidgetId};
use tungsten::core::{Schedule, World};
use tungsten::{GameState, Plugin};

use crate::features::body::{self, BodyState};
use crate::features::hud;
use crate::features::law::page::{LAW, LawState};
use crate::features::notebook::{self, NotebookState};
use crate::features::skills::page::{SKILLS, SkillsState};
use crate::game::GAMEPLAY;
use crate::shell;

/// The actions that turn to the page before and to the next.
pub const PREV: &str = "page_prev";
pub const NEXT: &str = "page_next";

/// What turns to a page.
type Turn = fn(&mut World);

/// The pages that stand, in the rail's order, with what turns to each.
const PAGES: [(&str, Turn); 4] = [
    (body::BODY, turn_to::<BodyState>),
    (SKILLS, turn_to::<SkillsState>),
    (notebook::NOTEBOOK, turn_to::<NotebookState>),
    (LAW, turn_to::<LawState>),
];

/// The page the rail stands over: a resource its state owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Here(&'static str);

/// Binds what `rail.json` reads.
pub struct RailPlugin;

impl Plugin for RailPlugin {
    fn build(&self, _schedule: &mut Schedule, world: &mut World) {
        let bindings = UiBindings::of(world);
        bindings
            .look("rail_body", |world| look(world, body::BODY))
            .look("rail_skills", |world| look(world, SKILLS))
            .look("rail_notebook", |world| look(world, notebook::NOTEBOOK))
            .look("rail_map", |world| look(world, "map"))
            .look("rail_law", |world| look(world, LAW))
            .image("rail_body_sign", |world| sign(world, body::BODY))
            .image("rail_skills_sign", |world| sign(world, SKILLS))
            .image("rail_notebook_sign", |world| {
                sign(world, notebook::NOTEBOOK)
            })
            .image("rail_map_sign", |world| sign(world, "map"))
            .image("rail_law_sign", |world| sign(world, LAW))
            // No such page is there to turn to yet.
            .enabled("rail_shut", |_| false);
    }
}

/// Whether the page `name` is the one that stands.
fn stands(world: &World, name: &str) -> bool {
    world
        .get_resource::<Here>()
        .is_some_and(|here| here.0 == name)
}

/// The look of the tab of the page `name`, and its sign's picture.
fn look(world: &World, name: &str) -> String {
    ["tab", "tab_open"][usize::from(stands(world, name))].to_owned()
}
fn sign(world: &World, name: &str) -> String {
    let on = ["", "_on"][usize::from(stands(world, name))];
    format!("ui_sign_{name}_rail{on}")
}

/// Has the rail stand over the page `here`, whose state enters: before its
/// file is built.
pub fn over(world: &mut World, here: &'static str) {
    world.insert_resource(Here(here));
    shell::stack(world).own_resource::<Here>();
}

/// Puts a page in the place of the one on top.
fn turn_to<S: GameState + Default>(world: &mut World) {
    shell::stack(world).request_replace(S::default());
}

/// Whether a page may open: gameplay is on top, no screen change runs and no
/// cutscene plays.
#[must_use]
pub fn free(world: &World) -> bool {
    let open = shell::idle(world) && shell::top(world) == Some(GAMEPLAY);
    open && tungsten::kit::cutscene::running(world).is_none()
}

/// Whether the page `name` is asked for and may open: its `action` pressed, or
/// its sign on the HUD.
#[must_use]
pub fn asked(world: &World, name: &str, action: &str) -> bool {
    free(world) && (shell::pressed(world, action, true) || hud::asked(world, name))
}

/// Leaves the rail's names at `root` to the pointer: the keys that turn a page
/// do what they do.
pub fn wire(tree: &mut UiTree, root: WidgetId) {
    for (name, _) in PAGES {
        if let Some(tab) = tree.find_key(root, UiKey::new(&format!("page_{name}"))) {
            tree.set_focusable(tab, false);
        }
    }
}

/// Turns from the page `here` at `root` to another, by its name on the rail or
/// by a key that turns, past the ends too. Whether it did.
pub fn turn(world: &mut World, root: WidgetId, here: &str) -> bool {
    let named = shell::activated(world, root).and_then(|(_, key)| {
        let mut pages = PAGES.iter();
        pages.position(|(name, _)| key == UiKey::new(&format!("page_{name}")))
    });
    let at = PAGES
        .iter()
        .position(|(name, _)| *name == here)
        .unwrap_or(0);
    let by = |action: &str, step: usize| {
        let pressed = shell::pressed(world, action, false);
        pressed.then_some((at + step) % PAGES.len())
    };
    let to = named
        .or_else(|| by(PREV, PAGES.len() - 1))
        .or_else(|| by(NEXT, 1));
    let Some(to) = to.filter(|&to| to != at) else {
        return false;
    };
    PAGES[to].1(world);
    true
}
