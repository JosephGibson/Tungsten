//! Game over, pushed over gameplay when the player dies: across the screen
//! a dark band holding "YOU DIED" in spaced crimson serif capitals, which
//! fades in over [`theme::DIED_SECS`] while the world pixelates and dims
//! under a near-black crimson (the shell's post tail, [`passes`]), with a
//! sting and music of its own from the start. The entrance is a screen
//! change, so nothing acts during it; then Retry, Load and Quit to Title
//! fade in under the band, Retry focused. Quit to Title asks nothing, since
//! a dead run saves nothing. Gameplay holds the game clock while covered.
//! Retry loads the run's last good save at the run's difficulty, or starts
//! the run fresh when it has none.

use tungsten::core::post::PostPass;
use tungsten::core::ui::{UiKey, UiTree, Visibility, WidgetId, screen_build};
use tungsten::core::{Easing, World};
use tungsten::{GameState, RootCover, StateContext, StateId, StateMusic, TransitionEffect};

use super::saves::{Mode, SavesState};
use super::title::TitleState;
use super::{
    Menu, RunStart, Shell, SlotState, focus_in, goto, idle, play, push, read_slots, run, stack,
    start_run, theme,
};

pub const GAME_OVER: StateId = "game_over";
const RETRY: UiKey = UiKey::new("retry");
const LOAD: UiKey = UiKey::new("load");
const QUIT_TITLE: UiKey = UiKey::new("quit_title");
/// The panel that fades in first and the one holding the buttons, in
/// `assets/ui/screens/game_over.json`.
const BAND: UiKey = UiKey::new("band");
const CARD: UiKey = UiKey::new("card");

/// The game-over screen; its music plays while it is on top.
#[derive(Default)]
pub struct GameOverState {
    menu: Option<Menu>,
}

/// Game over's post passes `secs` into it: the world pixelated toward
/// [`theme::DIED_BLOCK_PX`] and dimmed toward [`theme::DIED_DIM`] under
/// [`theme::DIED_FADE`], eased out over the entrance.
#[must_use]
pub fn passes(secs: f32) -> [PostPass; 2] {
    let cover = Easing::QuadOut.apply((secs / theme::DIED_SECS).min(1.0));
    let block = theme::DIED_BLOCK_PX;
    let pixelate = TransitionEffect::Pixelate {
        max_block_px: block,
    };
    let fade = TransitionEffect::Fade {
        color: theme::DIED_FADE,
    };
    [
        pixelate.pass_at(cover),
        fade.pass_at(theme::DIED_DIM * cover),
    ]
}

/// The entrance's start, again after a reload rebuilds the screen: the band
/// fades in and the buttons stay hidden until [`reveal`].
fn cover(tree: &mut UiTree, root: WidgetId) {
    if let Some(card) = tree.find_key(root, CARD) {
        tree.set_visibility(card, Visibility::Hidden);
    }
    if let Some(band) = tree.find_key(root, BAND) {
        theme::fade_in(tree, band, theme::DIED_SECS);
    }
}

/// The entrance ended: game over's buttons, its `root`'s card, show and
/// fade in with the openings its file gives them, the first that can take
/// focus focused.
pub(super) fn reveal(world: &mut World, root: WidgetId) {
    let tree = world.resource_mut::<UiTree>();
    if let Some(card) = tree.find_key(root, CARD) {
        tree.set_visibility(card, Visibility::Visible);
        theme::fade_in(tree, card, theme::DIED_BUTTONS_SECS);
        focus_in(tree, card, None);
        screen_build::enter(world, card);
    }
}

/// Starts the run again: from the slot it last loaded or saved, when that
/// still reads, else fresh; at the run's difficulty either way.
pub fn retry(world: &mut World) {
    let Some((difficulty, from)) = run(world).map(|run| (run.difficulty, run.retry_from)) else {
        return;
    };
    let (slots, _) = read_slots(world);
    let ready = slots.into_iter().find_map(|(slot, state)| match state {
        SlotState::Ready(save, _) if from == Some(slot) => Some((slot, *save)),
        _ => None,
    });
    let (from, save) = ready.map_or((None, None), |(slot, save)| (Some(slot), Some(save)));
    start_run(world, RunStart { difficulty, save }, from);
}

impl GameState for GameOverState {
    fn id(&self) -> StateId {
        GAME_OVER
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let world = &mut *ctx.world;
        // The band across a clear modal root, the buttons under it.
        let menu = Menu::build(world, "game_over");
        cover(world.resource_mut::<UiTree>(), menu.root);
        stack(world).own_root(menu.root, RootCover::Show);
        let shell = world.resource_mut::<Shell>();
        (shell.entrance, shell.died) = (Some((0.0, menu.root)), Some(0.0));
        play(world, theme::GAME_OVER_SOUNDS[0], 0.0);
        self.menu = Some(menu);
    }

    fn on_exit(&mut self, ctx: &mut StateContext) {
        let shell = ctx.world.resource_mut::<Shell>();
        // Its passes go with it, as `shell_frame` writes the tail next.
        (shell.entrance, shell.died) = (None, None);
    }

    fn music(&self) -> Option<StateMusic> {
        let music = theme::GAME_OVER_SOUNDS[1];
        Some(StateMusic::new(music, theme::GAME_OVER_FADE))
    }

    fn on_resume(&mut self, ctx: &mut StateContext) {
        if let Some(menu) = &self.menu {
            menu.focus(ctx.world);
        }
    }

    fn update(&mut self, world: &mut World) {
        if let Some(menu) = self.menu.as_mut()
            && menu.revised(world)
            && world.resource::<Shell>().entrance.is_some()
        {
            cover(world.resource_mut::<UiTree>(), menu.root);
        }
        let Some(menu) = self.menu.as_mut().filter(|_| idle(world)) else {
            return;
        };
        match menu.chosen(world) {
            Some(RETRY) => retry(world),
            Some(LOAD) => push(world, SavesState::new(Mode::Load)),
            Some(QUIT_TITLE) => goto(world, TitleState::default()),
            _ => {}
        }
    }
}
