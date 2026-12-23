//! A modal question with two answers (redo 7.17): the safe one, the
//! second, focused and taken by a cancel, by an optional countdown on the
//! real clock when it ends, and by the game's exit. The first answer is
//! final: it runs its callback, then the dialog slides out and pops, unless
//! the callback changed the stack, which takes the dialog too. It asks on
//! the game's `ui_screens` file [`QUESTION`] when the manifest lists one,
//! else on a card of the theme's.

use tungsten_core::text::TextAlign;
use tungsten_core::ui::{
    UiEvent, UiKey, UiScreenRegistry, UiTree, WidgetId, screen_build, widgets,
};
use tungsten_core::{EventQueue, Time, Timer, World};

use super::{ModalScreen, idle, pop};
use crate::app::Exiting;
use crate::state::{GameState, StateContext, StateId};

/// The confirm dialog's state ID.
pub const CONFIRM: StateId = "confirm";

/// The `ui_screens` file a question is asked on, when the manifest lists
/// one: text keyed `question` and `count`, the countdown's line, shown while
/// one runs, and buttons keyed `yes` and `no`. `tungsten check` refuses a
/// file without one of the four, or with an `on`, which a question would not
/// run, and a run asks on the built-in card then.
pub const QUESTION: &str = "question";

/// The keys of a question's parts.
const ASKED: &str = "question";
const COUNT: &str = "count";
const YES: &str = "yes";
const NO: &str = "no";

type Answer = Box<dyn FnOnce(&mut World)>;

/// The confirm dialog; push it with [`ask`].
pub struct Confirm {
    question: String,
    yes: String,
    no: String,
    on_yes: Option<Answer>,
    on_no: Option<Answer>,
    /// The real-clock timer that takes the safe answer when it ends.
    countdown: Option<Timer>,
    /// The screen, once entered.
    screen: Option<ModalScreen>,
    /// An answer was taken: the first is final.
    answered: bool,
}

impl Confirm {
    /// Asks `question` with the answers `yes` and `no`, the safe one,
    /// their buttons keyed `yes` and `no`.
    #[must_use]
    pub fn new(question: &str, yes: &str, no: &str) -> Self {
        Self {
            question: question.to_owned(),
            yes: yes.to_owned(),
            no: no.to_owned(),
            on_yes: None,
            on_no: None,
            countdown: None,
            screen: None,
            answered: false,
        }
    }

    /// Runs `answer` on `yes`.
    #[must_use]
    pub fn on_yes(mut self, answer: impl FnOnce(&mut World) + 'static) -> Self {
        self.on_yes = Some(Box::new(answer));
        self
    }

    /// Runs `answer` on `no`, a cancel, the countdown's end or the exit.
    #[must_use]
    pub fn on_no(mut self, answer: impl FnOnce(&mut World) + 'static) -> Self {
        self.on_no = Some(Box::new(answer));
        self
    }

    /// Takes `no` after `secs` real seconds, counting them down on the
    /// dialog.
    #[must_use]
    pub fn countdown(mut self, secs: f32) -> Self {
        self.countdown = Some(Timer::once(secs));
        self
    }

    /// Runs the chosen answer's callback, when it has one, and drops the
    /// other's, so the first answer is final; then the dialog pops unless the
    /// callback changed the stack. An answer with no callback closes it too.
    fn answer(&mut self, world: &mut World, yes: bool) {
        if std::mem::replace(&mut self.answered, true) {
            return;
        }
        let answers = [self.on_no.take(), self.on_yes.take()];
        if let Some(answer) = answers.into_iter().nth(usize::from(yes)).flatten() {
            answer(world);
        }
        if idle(world) {
            pop(world);
        }
    }

    /// The question on the game's own file, or `None` without one it can be
    /// asked on, warned with why not.
    fn from_file(world: &mut World) -> Option<ModalScreen> {
        let file = world.get_resource::<UiScreenRegistry>()?.get(QUESTION)?;
        if let Some(why) = file.question_refusal() {
            log::warn!("ui screen '{QUESTION}': {why}; the built-in question asks");
            return None;
        }
        let built = screen_build::build(world, QUESTION)?;
        Some(ModalScreen::adopt(world, built.root, built.card))
    }

    /// The question on a card of the theme's.
    fn built_in(world: &mut World) -> ModalScreen {
        let width = widgets::size(world.resource::<UiTree>(), "menu_width");
        let screen = ModalScreen::open(world, width);
        let tree = world.resource_mut::<UiTree>();
        let question = tree.label(screen.card, "");
        tree.set_key(question, ASKED);
        let count = widgets::note(tree, screen.card, "");
        tree.set_key(count, COUNT);
        for label in [question, count] {
            widgets::restyle(tree, label, |text| text.align = Some(TextAlign::Center));
        }
        for key in [YES, NO] {
            let button = widgets::button(tree, screen.card, "");
            tree.set_key(button, key);
        }
        screen
    }

    /// Writes the question, its answers and the countdown into the parts of
    /// the screen at `root`, compare-on-write, so a reload's new nodes take
    /// them too.
    fn fill(&self, world: &mut World, root: WidgetId) {
        let count = self.countdown.as_ref();
        let count = count.map(|timer| count_text(&self.no, timer));
        let tree = world.resource_mut::<UiTree>();
        let part = |tree: &UiTree, key: &str| tree.find_key(root, UiKey::new(key));
        if let Some(label) = part(tree, ASKED) {
            tree.set_plain_text(label, &self.question);
        }
        for (key, answer) in [(YES, &self.yes), (NO, &self.no)] {
            if let Some(button) = part(tree, key) {
                tree.set_plain_text(button, answer);
                tree.set_accessible_name(button, Some(answer.clone()));
            }
        }
        if let Some(label) = part(tree, COUNT) {
            widgets::show(tree, label, count.is_some());
            tree.set_plain_text(label, count.as_deref().unwrap_or_default());
        }
    }
}

/// Asks `confirm` over the screen on top, which stays drawn under its
/// scrim; `false` unless the screens are idle.
pub fn ask(world: &mut World, confirm: Confirm) -> bool {
    super::push(world, confirm)
}

/// The countdown's line: the answer it takes and its whole seconds left,
/// as `Revert in 10 s`.
fn count_text(no: &str, timer: &Timer) -> String {
    format!("{no} in {} s", timer.remaining().ceil())
}

impl GameState for Confirm {
    fn id(&self) -> StateId {
        CONFIRM
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let world = &mut *ctx.world;
        let screen = Self::from_file(world).unwrap_or_else(|| Self::built_in(world));
        self.fill(world, screen.root);
        let tree = world.resource_mut::<UiTree>();
        if let Some(no) = tree.find_key(screen.root, UiKey::new(NO)) {
            tree.focus(no);
        }
        self.screen = Some(screen);
    }

    fn on_exit(&mut self, _ctx: &mut StateContext) {}

    fn update(&mut self, world: &mut World) {
        let Some(mut screen) = self.screen else {
            return;
        };
        // The run's last frame takes the safe answer, so a change the
        // question guards reverts before the exit saves.
        if world.has_resource::<Exiting>() {
            return self.answer(world, false);
        }
        let cancelled = idle(world)
            && world.resource::<EventQueue<UiEvent>>().iter_current().any(
                |event| matches!(event, UiEvent::Cancel { scope, .. } if *scope == screen.root),
            );
        if cancelled {
            return self.answer(world, false);
        }
        let key = screen.update(world);
        self.screen = Some(screen);
        for (answer, yes) in [(YES, true), (NO, false)] {
            if key == Some(UiKey::new(answer)) {
                return self.answer(world, yes);
            }
        }
        if !idle(world) {
            return;
        }
        let dt = world.resource::<Time>().real_delta();
        let timer = self.countdown.as_mut();
        let ended = timer.is_some_and(|timer| timer.tick(dt) > 0);
        screen_build::refresh(world, screen.root);
        self.fill(world, screen.root);
        if ended {
            self.countdown = None;
            self.answer(world, false);
        }
    }
}
