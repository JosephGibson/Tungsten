use std::cell::RefCell;
use std::rc::Rc;

use glam::Vec2;
use tungsten_core::ui::{
    ScreenFile, Theme, ThemeFile, UiAction, UiBindings, UiKey, UiLayer, UiRow, UiScreenRegistry,
    UiTree, UiValue, widgets,
};
use tungsten_core::{Config, KeyCode, Settings, World};

use super::*;
use crate::App;
use crate::state::{StateContext, StateId};
use crate::testing::UiHarness;

type Heard = Rc<RefCell<Vec<String>>>;

/// A screen of keyed buttons on a [`ModalScreen`]: it records each key its
/// update hands it, and on `open` pushes `then` when one is set.
struct Menu {
    id: StateId,
    buttons: &'static [(&'static str, &'static str)],
    heard: Heard,
    screen: Option<ModalScreen>,
    then: Option<fn(&Heard) -> Menu>,
}

impl Menu {
    fn new(id: StateId, buttons: &'static [(&'static str, &'static str)], heard: &Heard) -> Self {
        Self {
            id,
            buttons,
            heard: heard.clone(),
            screen: None,
            then: None,
        }
    }
}

impl GameState for Menu {
    fn id(&self) -> StateId {
        self.id
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let screen = ModalScreen::open(ctx.world, 260.0);
        let tree = ctx.world.resource_mut::<UiTree>();
        for (key, caption) in self.buttons {
            let button = widgets::button(tree, screen.card, caption);
            tree.set_key(button, key);
        }
        screen.resume(ctx.world);
        self.screen = Some(screen);
    }

    fn on_exit(&mut self, _ctx: &mut StateContext) {}

    fn on_resume(&mut self, ctx: &mut StateContext) {
        if let Some(screen) = &self.screen {
            screen.resume(ctx.world);
        }
    }

    fn update(&mut self, world: &mut World) {
        let Some(mut screen) = self.screen else {
            return;
        };
        let key = screen.update(world);
        self.screen = Some(screen);
        let Some(key) = key else {
            return;
        };
        let name = self
            .buttons
            .iter()
            .find(|(name, _)| UiKey::new(name) == key)
            .map_or("?", |(name, _)| *name);
        self.heard.borrow_mut().push(format!("{}:{name}", self.id));
        if name == "open"
            && let Some(then) = self.then
        {
            push(world, then(&self.heard));
        }
    }
}

const PLAIN: &[(&str, &str)] = &[("open", "Open"), ("other", "Other")];

fn child(heard: &Heard) -> Menu {
    Menu::new("child", PLAIN, heard)
}

fn harness() -> (UiHarness, Heard) {
    let mut app = App::new(Config::default()).expect("App::new failed");
    app.add_plugin(ScreensPlugin);
    (UiHarness::new(app), Rc::new(RefCell::new(Vec::new())))
}

fn stack(harness: &UiHarness) -> &StateStack {
    harness.world().resource::<StateStack>()
}

/// The front-most modal root.
fn front(harness: &UiHarness) -> WidgetId {
    let tree = harness.tree();
    tree.roots()
        .iter()
        .rev()
        .copied()
        .find(|root| tree.modal(*root))
        .expect("a modal root")
}

/// Opens `menu` with a plain push and lets its slide in finish.
fn opened(harness: &mut UiHarness, menu: Menu) {
    harness
        .world_mut()
        .resource_mut::<StateStack>()
        .request_push(menu);
    harness.step(12);
}

fn tap(harness: &mut UiHarness, key: KeyCode) {
    harness.key_down(key);
    harness.step(1);
    harness.key_up(key);
    harness.step(1);
}

#[test]
fn a_pushed_screen_slides_in_and_takes_focus() {
    let (mut harness, heard) = harness();
    harness
        .world_mut()
        .resource_mut::<StateStack>()
        .request_push(Menu::new("menu", PLAIN, &heard));
    harness.step(1);
    let root = front(&harness);
    let tree = harness.tree();
    assert!(
        tree.opacity(root).is_some_and(|alpha| alpha < 1.0),
        "fading in"
    );
    assert!(
        tree.translation(root).is_some_and(|at| at.y > 0.0),
        "sliding up"
    );
    let first = harness.find("Open").expect("its button");
    assert_eq!(
        harness.tree().focused(),
        Some(first),
        "focus on its first control"
    );
    harness.step(12);
    let tree = harness.tree();
    assert_eq!(tree.opacity(root), Some(1.0));
    assert_eq!(tree.translation(root), Some(Vec2::ZERO));
}

#[test]
fn cancel_pops_the_front_screen_after_its_slide() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    opened(&mut harness, child(&heard));
    assert_eq!(stack(&harness).depth(), 2);
    let root = front(&harness);
    harness.key_down(KeyCode::Escape);
    harness.step(1);
    harness.key_up(KeyCode::Escape);
    assert!(transitioning(harness.world()), "sliding out");
    assert_eq!(stack(&harness).depth(), 2, "it pops after its slide");
    harness.step(2);
    assert!(
        harness
            .tree()
            .opacity(root)
            .is_some_and(|alpha| alpha < 1.0)
    );
    harness.step(8);
    assert_eq!(stack(&harness).depth(), 1);
    assert_eq!(stack(&harness).active_id(), Some("menu"));
    assert!(idle(harness.world()));
}

#[test]
fn a_back_button_pops() {
    const BACKED: &[(&str, &str)] = &[("other", "Other"), ("back", "Back")];
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    opened(&mut harness, Menu::new("child", BACKED, &heard));
    let back = harness.find("Back").expect("the back button");
    harness.click(back);
    harness.step(12);
    assert_eq!(stack(&harness).depth(), 1, "its cancel popped the screen");
    assert!(heard.borrow().is_empty(), "the back key reaches no handler");
}

#[test]
fn focus_returns_to_the_opener_on_resume() {
    let (mut harness, heard) = harness();
    let mut menu = Menu::new("menu", PLAIN, &heard);
    menu.then = Some(child);
    opened(&mut harness, menu);
    let open = harness.find("Open").expect("the opener");
    harness.click(open);
    harness.step(12);
    assert_eq!(stack(&harness).depth(), 2);
    assert_eq!(*heard.borrow(), ["menu:open"]);
    tap(&mut harness, KeyCode::Escape);
    harness.step(12);
    assert_eq!(stack(&harness).depth(), 1);
    assert_eq!(harness.tree().focused(), Some(open), "back on the opener");
}

#[test]
fn a_screen_acts_only_when_idle() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    let other = harness.find("Other").expect("a button");
    // A capture pending: the screen hears nothing.
    harness
        .world_mut()
        .resource_mut::<tungsten_core::UiRouter>()
        .capture_next_input(other);
    assert!(!idle(harness.world()));
    harness
        .world_mut()
        .resource_mut::<tungsten_core::UiRouter>()
        .cancel_capture();
    harness.step(1);
    // A change waiting: an activation goes unheard.
    harness
        .world_mut()
        .resource_mut::<StateStack>()
        .request_push(child(&heard));
    assert!(!idle(harness.world()));
    harness.step(12);
    assert!(heard.borrow().is_empty());
    tap(&mut harness, KeyCode::Escape);
    harness.step(12);
    harness.click(other);
    harness.step(1);
    assert_eq!(*heard.borrow(), ["menu:other"], "idle, it acts");
}

#[test]
fn one_change_runs_at_a_time() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    let world = harness.world_mut();
    assert!(push(world, child(&heard)));
    assert!(
        !push(world, child(&heard)),
        "a second change waits for none"
    );
    assert!(!pop(world));
    harness.step(12);
    assert_eq!(stack(&harness).depth(), 2);
    let world = harness.world_mut();
    assert!(pop(world));
    assert!(!pop(world), "one pop slides at a time");
    assert!(!push(world, child(&heard)));
    harness.step(12);
    assert_eq!(stack(&harness).depth(), 1);
}

/// A marker the reset's swap inserts.
struct Swapped;

#[test]
fn a_reset_swaps_the_run_under_its_fade() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    opened(&mut harness, child(&heard));
    let world = harness.world_mut();
    assert!(reset(world, Menu::new("title", PLAIN, &heard), |world| {
        world.insert_resource(Swapped);
    }));
    assert!(!idle(harness.world()));
    harness.step(3);
    let covered = front(&harness);
    assert!(
        harness.tree().fade(covered).is_some_and(|fade| fade < 1.0),
        "the screens fade out"
    );
    assert!(!harness.world().has_resource::<Swapped>());
    harness.step(4);
    assert!(
        harness.world().has_resource::<Swapped>(),
        "swapped on the covered frame"
    );
    assert_eq!(stack(&harness).depth(), 1);
    assert_eq!(stack(&harness).active_id(), Some("title"));
    harness.step(10);
    assert!(idle(harness.world()));
}

/// The answers a confirm took, in order.
fn asked(world: &mut World, heard: &Heard, countdown: Option<f32>) {
    let (yes, no) = (heard.clone(), heard.clone());
    let mut confirm = Confirm::new("Quit?", "Quit", "Stay")
        .on_yes(move |_| yes.borrow_mut().push("yes".to_owned()))
        .on_no(move |_| no.borrow_mut().push("no".to_owned()));
    if let Some(secs) = countdown {
        confirm = confirm.countdown(secs);
    }
    assert!(ask(world, confirm));
}

#[test]
fn an_answer_without_a_callback_closes_the_dialog() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    let yes = heard.clone();
    let confirm = Confirm::new("Quit?", "Quit", "Stay")
        .on_yes(move |_| yes.borrow_mut().push("yes".to_owned()));
    assert!(ask(harness.world_mut(), confirm));
    harness.step(12);
    tap(&mut harness, KeyCode::Escape);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("menu"), "Stay closed it");
    assert!(heard.borrow().is_empty());
    let no = heard.clone();
    let confirm = Confirm::new("Keep?", "Keep", "Revert")
        .on_no(move |_| no.borrow_mut().push("no".to_owned()));
    assert!(ask(harness.world_mut(), confirm));
    harness.step(12);
    let keep = harness.find("Keep").unwrap();
    harness.click(keep);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("menu"), "Keep closed it");
    assert!(
        heard.borrow().is_empty(),
        "the other answer's callback dropped"
    );
}

#[test]
fn a_countdown_names_the_answer_it_takes() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    let confirm = Confirm::new("Keep these display settings?", "Keep", "Revert").countdown(10.0);
    assert!(ask(harness.world_mut(), confirm));
    harness.step(1);
    assert_eq!(stack(&harness).active_id(), Some(CONFIRM));
    // The dialog's texts, its root's subtree in tree order.
    let texts = |harness: &UiHarness| {
        let tree = harness.tree();
        let (mut nodes, mut texts) = (vec![harness.front_modal().unwrap()], Vec::new());
        while let Some(id) = nodes.pop() {
            texts.push(tree.plain_text(id));
            nodes.extend(tree.children(id).iter().rev());
        }
        texts
    };
    let line = |harness: &UiHarness, text: &str| texts(harness).iter().any(|each| each == text);
    assert!(line(&harness, "Revert in 10 s"), "{:?}", texts(&harness));
    harness.step(90);
    assert!(line(&harness, "Revert in 9 s"), "{:?}", texts(&harness));
}

#[test]
fn confirm_takes_the_safe_answer_on_cancel_countdown_and_exit() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    asked(harness.world_mut(), &heard, None);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some(CONFIRM));
    assert_eq!(
        harness.tree().focused(),
        harness.find("Stay"),
        "the safe answer focused"
    );
    tap(&mut harness, KeyCode::Escape);
    harness.step(12);
    assert_eq!(*heard.borrow(), ["no"], "a cancel");
    assert_eq!(stack(&harness).active_id(), Some("menu"));

    asked(harness.world_mut(), &heard, Some(0.5));
    harness.step(12);
    harness.step(30);
    assert_eq!(*heard.borrow(), ["no", "no"], "the countdown's end");
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("menu"));

    asked(harness.world_mut(), &heard, None);
    harness.step(12);
    crate::request_exit(harness.world_mut());
    harness.step(2);
    assert_eq!(*heard.borrow(), ["no", "no", "no"], "the exit");
}

#[test]
fn the_first_answer_is_final() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    asked(harness.world_mut(), &heard, Some(0.5));
    harness.step(12);
    let quit = harness.find("Quit").expect("the answer");
    harness.click(quit);
    harness.step(1);
    assert_eq!(*heard.borrow(), ["yes"]);
    // Sliding out, a cancel, the countdown's end and the exit answer
    // nothing more.
    harness.key_down(KeyCode::Escape);
    crate::request_exit(harness.world_mut());
    harness.step(40);
    assert_eq!(*heard.borrow(), ["yes"]);
}

#[test]
fn toasts_stay_above_a_reset_and_leave_on_the_real_clock() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    toast(harness.world_mut(), "Saved");
    harness.step(1);
    let toasts = |harness: &UiHarness| harness.world().resource::<Toasts>().texts(harness.tree());
    assert_eq!(toasts(&harness), ["Saved"]);
    assert!(reset(
        harness.world_mut(),
        Menu::new("title", PLAIN, &heard),
        |_| {}
    ));
    harness.step(3);
    let tree = harness.tree();
    let toast_root = *tree.roots().last().expect("roots");
    assert!(
        !tree.modal(toast_root),
        "the toasts are front-most, over the screens"
    );
    assert_eq!(
        tree.fade(toast_root),
        Some(1.0),
        "unowned, they do not fade"
    );
    assert_eq!(toasts(&harness), ["Saved"]);
    // A paused game clock does not hold them: 2.5 s of real time does.
    harness
        .world_mut()
        .resource_mut::<tungsten_core::Time>()
        .pause();
    harness.step(150);
    harness.step(3);
    assert!(toasts(&harness).is_empty(), "gone after 2.5 s");
    toast(harness.world_mut(), "Again");
    assert_eq!(toasts(&harness), ["Again"], "and the next one shows alone");
}

#[test]
fn a_toast_takes_the_themes_notice() {
    let shown = |theme: &str| {
        let theme = ThemeFile::from_json(theme).expect("a theme").into_theme();
        let (mut harness, _) = harness();
        harness
            .world_mut()
            .resource_mut::<UiTree>()
            .set_theme(theme);
        toast(harness.world_mut(), "Saved");
        harness.step(2);
        let tree = harness.tree();
        let root = *tree.roots().last().expect("the toasts' root");
        let panel = tree.children(root)[0];
        let label = tree.children(panel)[0];
        assert_eq!(tree.plain_text(label), "Saved");
        let view = tree.layer_viewport(UiLayer::GamePopup).expect("laid out");
        let bottom = tree.rect(panel).expect("laid out").max.y;
        let named = |name: Option<&str>| name.map(str::to_owned);
        (
            named(tree.look(panel)),
            named(tree.text_style(label)),
            view.y - bottom,
        )
    };
    let lg = Theme::default().tokens.spacing.lg;
    assert_eq!(shown("{}"), (None, None, lg), "as without looks");
    let name = Some("notice".to_owned());
    assert_eq!(
        shown(
            r#"{"text_styles": {"notice": {"size": 20}}, "looks": {"notice": {"border_width": 0}},
                "sizes": {"notice_offset": 40}}"#
        ),
        (name.clone(), name, 40.0)
    );
}

#[test]
fn a_registered_screen_opens_by_id() {
    let (mut harness, _heard) = harness();
    fn settings() -> Box<dyn GameState> {
        Box::new(Menu::new(
            "settings",
            PLAIN,
            &Rc::new(RefCell::new(Vec::new())),
        ))
    }
    let world = harness.world_mut();
    register(world, "settings", settings);
    assert_eq!(world.resource::<ScreenRegistry>().ids(), ["settings"]);
    assert!(open(world, "settings"));
    assert!(!open(world, "nowhere"), "an unknown ID opens nothing");
    harness.step(1);
    assert_eq!(stack(&harness).active_id(), Some("settings"));
}

/// The idle-screen guard (redo 7.17): a screen past its entrance lays out
/// nothing while nothing changes; a focus move only repaints, and one
/// label's new text lays out its root alone.
#[test]
fn an_idle_screen_lays_out_no_root() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    let before = harness.layout_totals();
    harness.step(60);
    assert_eq!(
        harness.layout_totals(),
        before,
        "60 frames without input lay nothing out"
    );
    let focused = harness.tree().focused();
    assert!(
        harness
            .focus_next()
            .is_some_and(|next| Some(next) != focused)
    );
    harness.step(1);
    assert_eq!(
        harness.layout_totals(),
        before,
        "a focused look repaints only"
    );
    let other = harness.find("Other").expect("a button");
    assert!(harness.tree_mut().set_plain_text(other, "Others"));
    harness.step(1);
    assert_eq!(
        harness.layout_totals().roots_laid_out,
        before.roots_laid_out + 1,
        "a new text lays out its root"
    );
}

/// The reveal guard (redo 8.1): a label shown a character more each frame
/// lays nothing out, and each frame's paint list carries its count.
#[test]
fn a_revealing_label_lays_out_no_root() {
    let (mut harness, heard) = harness();
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    let label = harness.find("Other").expect("a button");
    let before = harness.layout_totals();
    for count in 0..60 {
        tungsten_core::ui::UiReveals::of(harness.world_mut()).set(label, Some(count));
        harness.step(1);
        let ui = &harness.harness().draw().expect("a frame ran").ui;
        assert_eq!(ui.reveals.len(), 1, "frame {count}");
        assert_eq!(ui.reveals[0].1, count, "frame {count}");
    }
    assert_eq!(harness.layout_totals(), before, "60 counts lay nothing out");
    tungsten_core::ui::UiReveals::of(harness.world_mut()).set(label, None);
    harness.step(1);
    let ui = &harness.harness().draw().expect("a frame ran").ui;
    assert!(ui.reveals.is_empty(), "every character again");
}

// ---- data screens (redo 7.20) ----

/// What the data screens' bindings read, and the actions they heard.
#[derive(Debug, Default)]
struct Board {
    text: String,
    shown: bool,
    enabled: bool,
    on: bool,
    heard: Vec<UiAction>,
}

fn board(world: &World) -> &Board {
    world.resource::<Board>()
}

fn board_text(world: &World) -> String {
    board(world).text.clone()
}

fn board_shown(world: &World) -> bool {
    board(world).shown
}

fn board_enabled(world: &World) -> bool {
    board(world).enabled
}

fn board_on(world: &World) -> UiValue {
    UiValue::Bool(board(world).on)
}

fn board_rows(_world: &World) -> Vec<UiRow> {
    vec![UiRow::new("a"), UiRow::new("b")]
}

fn record(world: &mut World, action: UiAction) {
    world.resource_mut::<Board>().heard.push(action);
}

/// A screen file whose card, 260 units wide, holds `children`.
fn file(children: &str) -> String {
    format!(
        r#"{{"version": 1, "root": {{"kind": "screen", "width": 260, "children": [{children}]}}}}"#
    )
}

/// A harness whose `ui_screens` are `files` (ID, JSON), with the board's
/// bindings and actions; `plugin` adds [`ScreensPlugin`].
fn data_harness(files: &[(&str, &str)], plugin: bool) -> UiHarness {
    let mut app = App::new(Config::default()).expect("App::new failed");
    if plugin {
        app.add_plugin(ScreensPlugin);
    }
    let world = app.world_mut();
    let mut registry = UiScreenRegistry::new();
    for (id, json) in files {
        let file = ScreenFile::from_json(json).unwrap_or_else(|e| panic!("{id}: {e}"));
        registry.insert(*id, file);
    }
    world.insert_resource(registry);
    world.insert_resource(Board {
        shown: true,
        enabled: true,
        ..Board::default()
    });
    UiBindings::of(world)
        .text("text", board_text)
        .visible("shown", board_shown)
        .enabled("enabled", board_enabled)
        .value("on", board_on)
        .rows("rows", board_rows)
        .action("record", record);
    UiHarness::new(app)
}

#[test]
fn a_screen_with_an_enter_stands_still_and_goes_at_once() {
    let moving = file(
        r#"{"kind": "button", "key": "go", "text": "Go", "enter": {"from": [-14, 0], "secs": 0.2}}"#,
    );
    let plain = file(r#"{"kind": "button", "key": "go", "text": "Go"}"#);
    let mut harness = data_harness(&[("moving", &moving), ("plain", &plain)], true);
    let at = |harness: &UiHarness, id: WidgetId| {
        let tree = harness.tree();
        (tree.translation(id).unwrap(), tree.opacity(id).unwrap())
    };
    let place = (Vec2::ZERO, 1.0);

    assert!(open(harness.world_mut(), "moving"));
    harness.step(1);
    let root = front(&harness);
    let go = harness.find("Go").expect("its button");
    assert_eq!(at(&harness, root), place, "in place from its first frame");
    assert!(at(&harness, go).0.x < 0.0, "and its button comes in");
    harness.step(2);
    assert_eq!(at(&harness, root), place);
    harness.step(12);
    assert_eq!(at(&harness, go), place);
    assert!(pop(harness.world_mut()));
    assert_eq!(at(&harness, root), place, "it slides nowhere");
    assert!(!pop(harness.world_mut()), "one change at a time");
    harness.step(1);
    assert!(!harness.tree().contains(root), "gone as its state pops");
    assert_eq!(stack(&harness).depth(), 0);

    // A file without one rises and falls.
    assert!(open(harness.world_mut(), "plain"));
    harness.step(1);
    let root = front(&harness);
    let (rise, alpha) = at(&harness, root);
    assert!(rise.y > 0.0 && alpha < 1.0, "{rise} {alpha}");
    harness.step(12);
    tap(&mut harness, KeyCode::Escape);
    assert!(harness.tree().contains(root), "sliding out");
    harness.step(12);
    assert!(!harness.tree().contains(root));
}

/// The game's own question: a card over the game with the parts in it.
const ASKING: &str = r#"
    {"kind": "heading", "key": "question", "text": "?", "centred": true},
    {"kind": "panel", "children": [{"kind": "note", "key": "count", "text": "0"}]},
    {"kind": "row", "children": [
        {"kind": "button", "key": "yes", "text": "Yes"},
        {"kind": "button", "key": "no", "text": "No"}]}"#;

#[test]
fn a_question_is_asked_on_the_games_file() {
    let mut harness = data_harness(&[(QUESTION, &file(ASKING))], true);
    let heard: Heard = Rc::new(RefCell::new(Vec::new()));
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    asked(harness.world_mut(), &heard, Some(0.5));
    harness.step(1);
    assert_eq!(stack(&harness).active_id(), Some(CONFIRM));
    let root = front(&harness);
    let part = |harness: &UiHarness, key: &str| {
        let node = harness.tree().find_key(root, UiKey::new(key));
        node.unwrap_or_else(|| panic!("no {key}"))
    };
    let [question, count, yes, no] =
        ["question", "count", "yes", "no"].map(|key| part(&harness, key));
    let tree = harness.tree();
    let kept = tree.parent(count).and_then(|panel| tree.parent(panel));
    assert_eq!(kept, tree.parent(question), "the file's own tree");
    assert_eq!(tree.plain_text(question), "Quit?");
    assert_eq!(tree.plain_text(count), "Stay in 1 s");
    assert_eq!(
        (harness.find("Quit"), harness.find("Stay")),
        (Some(yes), Some(no))
    );
    assert_eq!(tree.focused(), Some(no), "the safe answer");
    // A reload's new nodes are filled too, and the focus stays on it.
    tungsten_core::ui::screen_build::reload(harness.world_mut(), QUESTION);
    harness.step(1);
    let no = part(&harness, "no");
    assert_eq!(harness.tree().plain_text(no), "Stay");
    assert_eq!(harness.tree().focused(), Some(no));
    harness.step(40);
    assert_eq!(*heard.borrow(), ["no"], "its countdown ended");
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("menu"));

    // Without a countdown its line is out of the way, and yes answers.
    asked(harness.world_mut(), &heard, None);
    harness.step(12);
    let root = front(&harness);
    let tree = harness.tree();
    let count = tree.find_key(root, UiKey::new("count")).unwrap();
    assert!(!tree.visibility(count).unwrap().is_visible());
    harness.click(harness.find("Quit").expect("the answer"));
    harness.step(12);
    assert_eq!(*heard.borrow(), ["no", "yes"]);
    assert_eq!(stack(&harness).active_id(), Some("menu"));
}

#[test]
fn a_question_file_short_of_a_part_asks_on_the_built_in_card() {
    let short = file(&ASKING.replace(r#""key": "count""#, r#""key": "counted""#));
    let mut harness = data_harness(&[(QUESTION, &short)], true);
    let heard: Heard = Rc::new(RefCell::new(Vec::new()));
    opened(&mut harness, Menu::new("menu", PLAIN, &heard));
    asked(harness.world_mut(), &heard, None);
    harness.step(12);
    assert_eq!(harness.tree().focused(), harness.find("Stay"));
    assert_eq!(harness.find("Yes"), None, "not the file's");
    tap(&mut harness, KeyCode::Escape);
    assert_eq!(*heard.borrow(), ["no"]);
}

/// `id` opened and its slide in finished.
fn opened_file(harness: &mut UiHarness, id: &str) {
    assert!(open(harness.world_mut(), id), "{id} opens");
    harness.step(12);
}

fn keyed(harness: &UiHarness, key: &str) -> WidgetId {
    harness
        .find_key(UiKey::new(key))
        .unwrap_or_else(|| panic!("no widget keyed {key}"))
}

fn heard(harness: &UiHarness) -> &[UiAction] {
    &harness.world().resource::<Board>().heard
}

/// Activates `widget` from the keyboard: focused, then `ui_accept`.
fn accept(harness: &mut UiHarness, widget: WidgetId) {
    assert!(harness.focus(widget));
    tap(harness, KeyCode::Enter);
}

#[test]
fn open_pushes_a_screen_file_by_id() {
    let pause = file(
        r#"{"kind": "heading", "text": "Paused", "centred": true},
           {"kind": "button", "key": "resume", "text": "Resume", "on": "pop"}"#,
    );
    let mut harness = data_harness(&[("pause", &pause)], true);
    opened_file(&mut harness, "pause");
    assert_eq!(stack(&harness).active_id(), Some("pause"));
    assert!(harness.shows("Paused"));
    let resume = keyed(&harness, "resume");
    assert_eq!(harness.tree().focused(), Some(resume), "its first control");
    assert!(!open(harness.world_mut(), "nowhere"));
    assert_eq!(
        refusal(harness.world(), "nowhere").as_deref(),
        Some("no registered screen or ui_screens file is named 'nowhere'")
    );
}

#[test]
fn a_data_screen_runs_each_action() {
    let menu = file(
        r#"{"kind": "button", "key": "named", "text": "Named", "on": {"action": "record"}},
           {"kind": "button", "key": "push", "text": "Push", "on": {"push": "other"}},
           {"kind": "button", "key": "pop", "text": "Pop", "on": "pop"}"#,
    );
    let other = file(r#"{"kind": "button", "key": "back", "text": "Back", "on": "pop"}"#);
    let mut harness = data_harness(&[("menu", &menu), ("other", &other)], true);
    opened_file(&mut harness, "menu");
    let named = keyed(&harness, "named");
    harness.click(named);
    harness.step(1);
    assert_eq!(
        heard(&harness),
        [UiAction {
            key: Some("named".into()),
            row: None,
            value: None
        }]
    );
    let push = keyed(&harness, "push");
    harness.click(push);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("other"));
    let back = keyed(&harness, "back");
    harness.click(back);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("menu"));
    let pop = keyed(&harness, "pop");
    harness.click(pop);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), None);
}

#[test]
fn each_control_runs_its_action_once() {
    let menu = file(
        r#"{"kind": "toggle_row", "key": "toggle", "caption": "Toggle", "on": {"action": "record"}},
           {"kind": "slider_row", "key": "slider", "caption": "Slider",
            "range": {"min": 0, "max": 1, "step": 0.25}, "on": {"action": "record"}},
           {"kind": "button", "key": "button", "text": "Button", "on": {"action": "record"}}"#,
    );
    let mut harness = data_harness(&[("menu", &menu)], true);
    opened_file(&mut harness, "menu");
    let values = |harness: &UiHarness| -> Vec<Option<UiValue>> {
        heard(harness).iter().map(|action| action.value).collect()
    };
    harness.click(keyed(&harness, "toggle"));
    harness.step(1);
    assert_eq!(
        values(&harness),
        [Some(UiValue::Bool(true))],
        "a toggle's click"
    );

    let slider = keyed(&harness, "slider");
    let rect = harness.rect(slider).expect("laid out");
    let y = f32::midpoint(rect.min.y, rect.max.y);
    let x = |share: f32| rect.min.x + (rect.max.x - rect.min.x) * share;
    harness.pointer_to(x(0.05), y);
    harness.pointer_down();
    harness.step(1);
    for share in [0.3, 0.6] {
        harness.pointer_to(x(share), y);
        harness.step(1);
    }
    harness.step(1);
    harness.pointer_up();
    harness.step(1);
    assert_eq!(values(&harness).len(), 2, "a drag over frames commits once");

    // A click where the value changes: one at the value it has commits
    // nothing.
    harness.pointer_to(x(0.97), y);
    harness.pointer_down();
    harness.pointer_up();
    harness.step(1);
    assert_eq!(values(&harness).len(), 3, "a slider's click");

    // At its most, a step down.
    assert!(harness.focus(slider));
    tap(&mut harness, KeyCode::ArrowLeft);
    assert_eq!(values(&harness).len(), 4, "a key's step");

    harness.click(keyed(&harness, "button"));
    harness.step(1);
    assert_eq!(values(&harness).len(), 5);
    assert_eq!(values(&harness)[4], None, "a button carries no value");
}

#[test]
fn a_dragged_setting_slider_commits_its_draft() {
    let menu = file(
        r#"{"kind": "slider_row", "key": "volume", "caption": "Volume",
            "range": {"min": 0, "max": 1, "step": 0.25}, "on": {"setting": "master_volume"}}"#,
    );
    let mut harness = data_harness(&[("menu", &menu)], true);
    opened_file(&mut harness, "menu");
    let slider = keyed(&harness, "volume");
    assert_eq!(
        harness.tree().slider_value(slider),
        Some(1.0),
        "the setting as it runs: the shipped volume"
    );
    let rect = harness.rect(slider).expect("laid out");
    let y = f32::midpoint(rect.min.y, rect.max.y);
    let middle = f32::midpoint(rect.min.x, rect.max.x);
    harness.pointer_to(rect.max.x - 1.0, y);
    harness.pointer_down();
    harness.step(1);
    harness.pointer_to(middle, y);
    harness.step(1);
    // Off the slider: the draft holds, every frame's refresh leaves it.
    harness.pointer_to(middle, y + 200.0);
    harness.step(1);
    harness.step(1);
    assert_eq!(harness.tree().slider_value(slider), Some(0.5));
    assert_eq!(harness.world().resource::<Settings>().master_volume(), None);
    harness.pointer_up();
    harness.step(1);
    assert_eq!(
        harness.world().resource::<Settings>().master_volume(),
        Some(0.5)
    );
    harness.step(1);
    assert_eq!(harness.tree().slider_value(slider), Some(0.5));
}

#[test]
fn a_setting_action_writes_and_applies_settings() {
    let menu = file(
        r#"{"kind": "toggle_row", "key": "vsync", "caption": "VSync", "on": {"setting": "vsync"}},
           {"kind": "slider_row", "key": "scale", "caption": "UI scale",
            "range": {"min": 0.5, "max": 2, "step": 0.25}, "on": {"setting": "ui_scale"}}"#,
    );
    let mut harness = data_harness(&[("menu", &menu)], true);
    opened_file(&mut harness, "menu");
    let vsync = keyed(&harness, "vsync");
    let was = harness.tree().toggled(vsync).expect("a toggle");
    harness.click(vsync);
    harness.step(1);
    assert_eq!(harness.world().resource::<Settings>().vsync(), Some(!was));
    let scale = keyed(&harness, "scale");
    assert_eq!(harness.tree().slider_value(scale), Some(1.0));
    assert!(harness.focus(scale));
    tap(&mut harness, KeyCode::ArrowRight);
    let world = harness.world();
    assert_eq!(world.resource::<Settings>().ui_scale(), Some(1.25));
    assert_eq!(
        world.resource::<tungsten_core::ScaleFactor>().ui_scale(),
        1.25,
        "applied"
    );
}

#[test]
fn a_named_action_gets_its_key_and_value() {
    let menu = file(
        r#"{"kind": "toggle_row", "key": "music", "caption": "Music", "bind": {"value": "on"},
            "on": {"action": "record"}},
           {"kind": "button", "text": "Unkeyed", "on": {"action": "record"}}"#,
    );
    let mut harness = data_harness(&[("menu", &menu)], true);
    opened_file(&mut harness, "menu");
    harness.click(keyed(&harness, "music"));
    harness.step(1);
    let unkeyed = harness.find("Unkeyed").expect("a button");
    accept(&mut harness, unkeyed);
    assert_eq!(
        heard(&harness),
        [
            UiAction {
                key: Some("music".into()),
                row: None,
                value: Some(UiValue::Bool(true))
            },
            UiAction {
                key: None,
                row: None,
                value: None
            }
        ]
    );
}

/// A screen file's text field (redo 8.1): its text binding read once, at
/// build, so typing is never written over; its `on` runs at its commit.
#[test]
fn a_screen_file_field_binds_and_runs_its_action_at_commit() {
    let menu = file(
        r#"{"kind": "text_field", "key": "name", "bind": {"text": "text"}, "placeholder": "Your name",
            "max": 8, "on": {"action": "record"}},
           {"kind": "button", "key": "ok", "text": "OK"}"#,
    );
    let mut harness = data_harness(&[("menu", &menu)], true);
    harness.world_mut().resource_mut::<Board>().text = "Ada".into();
    opened_file(&mut harness, "menu");
    let name = keyed(&harness, "name");
    assert_eq!(
        harness.tree().field_value(name),
        Some("Ada"),
        "read at build"
    );
    assert!(harness.focus(name));
    harness.step(1);
    harness.type_text("mson-Byron");
    harness.step(1);
    assert_eq!(
        harness.tree().field_value(name),
        Some("Adamson-"),
        "held to 8"
    );
    harness.world_mut().resource_mut::<Board>().text = "Eve".into();
    harness.step(3);
    assert_eq!(
        harness.tree().field_value(name),
        Some("Adamson-"),
        "a refresh never writes over it"
    );
    assert!(heard(&harness).is_empty(), "nothing before the commit");
    tap(&mut harness, KeyCode::Enter);
    assert_eq!(
        heard(&harness),
        [UiAction {
            key: Some("name".into()),
            row: None,
            value: None,
        }],
        "the action at the commit"
    );
    assert_eq!(
        stack(&harness).active_id(),
        Some("menu"),
        "the screen stays up"
    );
}

#[test]
fn a_row_action_names_its_row() {
    let menu = file(
        r#"{"kind": "repeat", "key": "slots", "rows": "rows",
            "row": {"kind": "button", "text": "Slot", "on": {"action": "record"},
                    "children": [{"kind": "button", "key": "delete", "text": "x", "on": {"action": "record"}}]}}"#,
    );
    let mut harness = data_harness(&[("menu", &menu)], true);
    opened_file(&mut harness, "menu");
    let row_b = keyed(&harness, "slots/b");
    accept(&mut harness, row_b);
    let delete_a = keyed(&harness, "slots/a/delete");
    accept(&mut harness, delete_a);
    assert_eq!(
        heard(&harness),
        [
            UiAction {
                key: Some("slots".into()),
                row: Some("b".into()),
                value: None
            },
            UiAction {
                key: Some("delete".into()),
                row: Some("a".into()),
                value: None
            }
        ]
    );
}

#[test]
fn open_works_without_the_plugin() {
    let pause = file(r#"{"kind": "button", "key": "resume", "text": "Resume", "on": "pop"}"#);
    let mut harness = data_harness(&[("pause", &pause)], false);
    assert!(!harness.world().has_resource::<Screens>());
    opened_file(&mut harness, "pause");
    let world = harness.world();
    assert!(world.has_resource::<Screens>());
    assert!(world.has_resource::<ScreenRegistry>());
    assert!(world.has_resource::<Toasts>());
    assert_eq!(stack(&harness).active_id(), Some("pause"));
    assert!(harness.shows("Resume"));
}

#[test]
fn open_refuses_a_file_off_the_popup_layer_or_not_modal() {
    let root = |layer: &str, modal: bool| {
        format!(
            r#"{{"version": 1, "root": {{"kind": "root", "layer": "{layer}", "modal": {modal},
                 "children": [{{"kind": "label", "text": "x"}}]}}}}"#
        )
    };
    let (hud, panel, popup) = (
        root("game", true),
        root("game_popup", false),
        root("game_popup", true),
    );
    let mut harness = data_harness(&[("hud", &hud), ("panel", &panel), ("popup", &popup)], true);
    for id in ["hud", "panel"] {
        assert!(!open(harness.world_mut(), id), "{id}");
        assert_eq!(
            refusal(harness.world(), id).as_deref(),
            Some(format!("ui screen '{id}': its root is not modal on the popup layer").as_str())
        );
    }
    harness.step(1);
    assert_eq!(stack(&harness).active_id(), None);
    opened_file(&mut harness, "popup");
    assert_eq!(stack(&harness).active_id(), Some("popup"));
}

#[test]
fn a_data_screen_pops_on_cancel_and_refocuses_its_opener() {
    let menu = file(
        r#"{"kind": "button", "key": "first", "text": "First"},
           {"kind": "button", "key": "open", "text": "Open", "on": {"push": "child"}}"#,
    );
    let child = file(r#"{"kind": "button", "key": "x", "text": "X"}"#);
    let mut harness = data_harness(&[("menu", &menu), ("child", &child)], true);
    opened_file(&mut harness, "menu");
    let opener = keyed(&harness, "open");
    accept(&mut harness, opener);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("child"));
    tap(&mut harness, KeyCode::Escape);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("menu"));
    assert_eq!(harness.tree().focused(), Some(opener), "back on its opener");
}

/// The idle data-screen guard (redo 7.20): a data screen whose bindings
/// refresh every frame lays out nothing while their values hold; one
/// binding's new value lays out its root once.
#[test]
fn an_idle_data_screen_lays_out_no_root() {
    let menu = file(
        r#"{"kind": "label", "key": "label", "bind": {"text": "text", "visible": "shown", "enabled": "enabled"}},
           {"kind": "toggle_row", "caption": "On", "bind": {"value": "on", "enabled": "enabled"}},
           {"kind": "button", "text": "Go", "bind": {"visible": "shown"}}"#,
    );
    let mut harness = data_harness(&[("menu", &menu)], true);
    harness.world_mut().resource_mut::<Board>().text = "hello".into();
    opened_file(&mut harness, "menu");
    let before = harness.layout_totals();
    harness.step(60);
    assert_eq!(
        harness.layout_totals(),
        before,
        "60 refreshed frames lay nothing out"
    );
    harness.world_mut().resource_mut::<Board>().text = "changed".into();
    harness.step(1);
    assert_eq!(
        harness.layout_totals().roots_laid_out,
        before.roots_laid_out + 1,
        "a binding's new value lays out its root"
    );
    harness.step(10);
    assert_eq!(
        harness.layout_totals().roots_laid_out,
        before.roots_laid_out + 1,
        "once"
    );
}

// ---- the reload guards (redo 7.20) ----

static RELOAD_DIRS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// A harness whose `ui_screens` are `files` (ID, JSON) written under a
/// fresh folder and loaded as a manifest loads them, so a reload finds them
/// by path; returns each file's path.
fn reload_harness(files: &[(&str, &str)]) -> (UiHarness, Vec<std::path::PathBuf>) {
    let n = RELOAD_DIRS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("tungsten_screens_{}_{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut manifest = tungsten_core::assets::ResolvedManifest::default();
    let mut paths = Vec::new();
    for (id, json) in files {
        let path = dir.join(format!("{id}.json"));
        std::fs::write(&path, json).unwrap();
        manifest.ui_screens.insert(
            (*id).to_owned(),
            tungsten_core::assets::manifest::ResolvedUiScreen { path: path.clone() },
        );
        paths.push(path);
    }
    let mut harness = data_harness(&[], true);
    crate::asset_loader::load_ui_screens(&manifest, harness.world_mut()).unwrap();
    (harness, paths)
}

/// Writes `json` to `path` and reloads it as the watcher's batch would.
fn rewrite(harness: &mut UiHarness, path: &std::path::Path, json: &str) {
    std::fs::write(path, json).unwrap();
    let errors =
        crate::asset_loader::reload_json_files(&[path.to_path_buf()], harness.world_mut(), false);
    assert!(errors.is_empty(), "{errors:?}");
}

/// How many nodes `root`'s subtree holds, `root` included.
fn nodes_under(tree: &UiTree, root: WidgetId) -> u32 {
    1 + tree
        .children(root)
        .iter()
        .map(|child| nodes_under(tree, *child))
        .sum::<u32>()
}

/// The reload guard (redo 7.20): a changed file rebuilds its screen under
/// the same root, and the next layout lays out that root alone, the
/// covered screen untouched; focus lands on the new node with the old key.
#[test]
fn a_reloaded_screen_lays_out_only_its_root() {
    let under = file(r#"{"kind": "button", "key": "go", "text": "Go"}"#);
    let top = file(
        r#"{"kind": "button", "key": "first", "text": "First"},
           {"kind": "button", "key": "ok", "text": "OK"}"#,
    );
    let (mut harness, paths) = reload_harness(&[("under", &under), ("top", &top)]);
    opened_file(&mut harness, "under");
    opened_file(&mut harness, "top");
    let ok = keyed(&harness, "ok");
    assert!(harness.focus(ok));
    harness.step(2);
    let before = harness.layout_totals();
    let top_root = front(&harness);
    rewrite(
        &mut harness,
        &paths[1],
        &file(
            r#"{"kind": "label", "text": "Reloaded"},
               {"kind": "button", "key": "first", "text": "First"},
               {"kind": "button", "key": "ok", "text": "Okay"}"#,
        ),
    );
    harness.step(1);
    let after = harness.layout_totals();
    assert_eq!(
        after.roots_laid_out,
        before.roots_laid_out + 1,
        "one root more"
    );
    assert_eq!(
        after.nodes_laid_out - before.nodes_laid_out,
        nodes_under(harness.tree(), top_root),
        "only the top root's nodes"
    );
    assert_eq!(front(&harness), top_root, "the root kept");
    let new_ok = keyed(&harness, "ok");
    assert_ne!(new_ok, ok);
    assert_eq!(harness.tree().focused(), Some(new_ok));
    assert!(harness.shows("Okay") && harness.shows("Reloaded"));
    harness.step(5);
    assert_eq!(harness.layout_totals(), after, "and idle again");
}

/// A covered screen's reload: its root lays out, focus stays on the top
/// screen, and closing the top screen focuses the covered one's new node
/// with its opener's key.
#[test]
fn a_covered_screens_reload_keeps_focus_and_its_opener() {
    let under = file(
        r#"{"kind": "button", "key": "first", "text": "First"},
           {"kind": "button", "key": "open", "text": "Open", "on": {"push": "top"}}"#,
    );
    let top = file(r#"{"kind": "button", "key": "x", "text": "X"}"#);
    let (mut harness, paths) = reload_harness(&[("under", &under), ("top", &top)]);
    opened_file(&mut harness, "under");
    let opener = keyed(&harness, "open");
    accept(&mut harness, opener);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("top"));
    let x = keyed(&harness, "x");
    assert_eq!(harness.tree().focused(), Some(x));
    let before = harness.layout_totals();
    rewrite(
        &mut harness,
        &paths[0],
        &file(
            r#"{"kind": "label", "text": "Again"},
               {"kind": "button", "key": "first", "text": "First"},
               {"kind": "button", "key": "open", "text": "Open it", "on": {"push": "top"}}"#,
        ),
    );
    harness.step(1);
    assert_eq!(
        harness.layout_totals().roots_laid_out,
        before.roots_laid_out + 1,
        "the covered root lays out"
    );
    assert_eq!(harness.tree().focused(), Some(x), "focus stays on top");
    tap(&mut harness, KeyCode::Escape);
    harness.step(12);
    assert_eq!(stack(&harness).active_id(), Some("under"));
    let new_opener = harness.find_key(UiKey::new("open")).expect("rebuilt");
    assert_ne!(new_opener, opener);
    assert_eq!(
        harness.tree().focused(),
        Some(new_opener),
        "the opener found again by its key"
    );
    assert_eq!(harness.tree().plain_text(new_opener), "Open it");
}

#[test]
fn a_screen_files_cells_drag_and_drop_by_key() {
    use tungsten_core::EventQueue;
    use tungsten_core::ui::UiEvent;
    let bag = file(
        r#"{"kind": "repeat", "key": "cells", "rows": "rows", "layout": {"columns": ["auto", "auto"]},
            "row": {"kind": "button", "text": "cell", "drag": true, "drop": true}},
           {"kind": "button", "key": "ground", "text": "Drop here", "drop": true}"#,
    );
    let mut harness = data_harness(&[("bag", &bag)], true);
    opened_file(&mut harness, "bag");
    let (a, b, ground) = (
        keyed(&harness, "cells/a"),
        keyed(&harness, "cells/b"),
        keyed(&harness, "ground"),
    );
    let tree = harness.tree();
    assert!(
        tree.draggable(a) && tree.drop_target(a),
        "rows take the flags"
    );
    assert!(tree.drop_target(ground) && !tree.draggable(ground));
    let dropped = |harness: &UiHarness| -> Vec<(Option<UiKey>, Option<UiKey>)> {
        harness
            .world()
            .resource::<EventQueue<UiEvent>>()
            .iter()
            .filter_map(|event| match *event {
                UiEvent::Dropped { key, target, .. } => Some((key, harness.tree().key(target))),
                _ => None,
            })
            .collect()
    };
    harness.drag(a, b);
    harness.step(1);
    assert_eq!(
        dropped(&harness),
        [(Some(UiKey::new("cells/a")), Some(UiKey::new("cells/b")))]
    );
    harness.step(2);
    harness.drag(b, ground);
    harness.step(1);
    assert_eq!(
        dropped(&harness),
        [(Some(UiKey::new("cells/b")), Some(UiKey::new("ground")))]
    );
    assert!(heard(&harness).is_empty(), "a drag activates nothing");
}
