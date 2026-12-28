//! The Law page (`tools/ui.md`), over `law.json`, the notebook's layout: at the
//! left the parish's edicts, those in force first, under what the law holds
//! against him, in words, and the favour it owes him, a number, since he
//! spends it; on the glass the one he stands on, under what brought it about:
//! what it forbids, since when, what breaking it costs, and its licence, which
//! he buys there with the law by ([`super::sells`]).
//!
//! To stand on an edict, by the keys or a pad, is to pick it; a pointer picks
//! with its click. Right, or accept on what is picked, goes to its deed, and
//! accept there does it; the deed's own key does it from anywhere on the page.
//! Back goes from the glass to the list, then closes the page.

use std::cmp::Reverse;

use tungsten::core::ui::{
    InputDevice, UiBindings, UiEvent, UiRouter, UiRow, UiTrack, UiTree, WidgetId, screen_build,
};
use tungsten::core::{Easing, Schedule, Stage, World, system};
use tungsten::kit::Counters;
use tungsten::screens::{self, ModalScreen};
use tungsten::{GameState, StateContext, StateId};

use super::search::{self, Want};
use super::stocks;
use super::{HERESY, buy, came, edict, edicts, in_force, licensed, now, report, sells, since};
use crate::features::annals::{self, word};
use crate::features::body::SECOND;
use crate::features::hud::marks;
use crate::features::notebook::causes::{Cause, Glass, Keys};
use crate::features::notebook::{self, dated};
use crate::features::parish::{self, capital};
use crate::features::rail::list::{along, node, parts, set_ways};
use crate::features::{hud, rail, sexton};
use crate::shell;

/// The page's state, and its file by its manifest ID.
pub const LAW: StateId = "law";

/// The action that opens the page over gameplay and closes it.
pub const ACTION: &str = "law";

/// [`open`]'s name in the schedule.
pub const OPEN: &str = "law_open";

/// The parish's words for what the law holds against him: nothing, something,
/// all but enough for the stocks, and enough.
pub const AGAINST: [&str; 4] = ["law.none", "law.some", "law.more", "law.stocks"];

/// And for the deed on the glass.
pub const LICENCE: &str = "deed.licence";

/// The real seconds the glass's words take to come in, and those before.
const COMES: f32 = 0.22;
const AFTER: f32 = 0.05;

/// The page while it is open: a `World` resource its state owns.
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// The edict on the glass.
    pub at: String,
    glass: Glass,
    /// What held the focus when the file was last read again for it.
    on: Option<WidgetId>,
}

/// Registers the page by its name with what its file reads and adds [`open`]
/// to the frame's update.
pub(super) fn register(schedule: &mut Schedule, world: &mut World) {
    bind(UiBindings::of(world));
    screens::register(world, LAW, || Box::new(LawState::default()));
    schedule.add(Stage::Update, system(OPEN, open));
}

/// `law_open`, each frame: opens the page when it is asked for, by its key or
/// its sign.
pub fn open(world: &mut World) {
    if rail::asked(world, LAW, ACTION) {
        shell::push(world, LawState::default());
    }
}

/// What `law.json` reads.
fn bind(bindings: &mut UiBindings) {
    bindings
        .rows("law_entries", entry_rows)
        .rows("law_lines", line_rows)
        .rows("law_deeds", deed_rows)
        .mount("law_causes", |world, mount| {
            if let Some(page) = world.get_resource_mut::<Page>() {
                page.glass.mount(mount);
            }
        })
        .text("law_against", |world| capital(&word(world, against(world))))
        .text("law_favour", |world| {
            format!("{} {}", favour(world), word(world, notebook::page::FAVOUR))
        })
        .text("law_title", |world| {
            on_glass(world).map_or_else(String::new, |edict| edict.name.clone())
        })
        .text("law_forbids", |world| {
            on_glass(world).map_or_else(String::new, |edict| edict.words.forbids.clone())
        })
        .text("law_deed", |world| word(world, LICENCE).to_lowercase())
        .visible("law_does", |world| held(world) == Some(Control::Deed))
        .visible("law_seconds", |world| {
            can(world) && held(world) != Some(Control::Deed)
        })
        .text("law_backs", |world| {
            let words = ["skills.close", "skills.back"];
            word(world, words[usize::from(inside(world))])
        });
}

fn page(world: &World) -> Option<&Page> {
    world.get_resource::<Page>()
}

/// The edict on the glass.
fn on_glass(world: &World) -> Option<&super::Edict> {
    edict(world, &page(world)?.at)
}

/// The parish's edicts by ID: those in force, the newest first, then the rest.
#[must_use]
pub fn listed(world: &World) -> Vec<String> {
    let since = |id: &str| in_force(world, id).then(|| since(world, id).unwrap_or(0));
    let mut all: Vec<(Option<u64>, &str)> = edicts(world).map(|(id, _)| (since(id), id)).collect();
    // One not in force has no time, which is before any other.
    all.sort_by_key(|&(since, _)| Reverse(since));
    all.into_iter().map(|(_, id)| id.to_owned()).collect()
}

/// What the law holds against him, as the one of [`AGAINST`] that says it.
#[must_use]
pub fn against(world: &World) -> &'static str {
    let him = sexton::entity(world);
    let counters = him.and_then(|him| world.get::<Counters>(him));
    let heresy = counters.map_or(0, |counters| counters.get(HERESY));
    let takes = stocks::terms(world).map(|(_, terms)| terms.heresy);
    let stocks = him.and_then(|him| search::wanted(world, him)) == Some(Want::Arrest);
    AGAINST[match () {
        () if stocks => 3,
        () if takes == Some(heresy + 1) => 2,
        () => usize::from(heresy > 0),
    }]
}

/// The favour the law owes him.
fn favour(world: &World) -> i64 {
    let him = sexton::entity(world);
    let counters = him.and_then(|him| world.get::<Counters>(him));
    counters.map_or(0, |counters| counters.get(report::FAVOUR))
}

/// Until when his licence for the edict `id` runs, as `until 14:20 tomorrow`;
/// `None` with none.
fn until(world: &World, id: &str) -> Option<String> {
    let words = &parish::data(world)?.hud;
    let until = licensed(world, id, sexton::entity(world)?, now(world))?;
    Some(marks::when(world, words, "until", until))
}

/// Whether he can buy the licence of the edict on the glass.
fn can(world: &World) -> bool {
    let sold = page(world).and_then(|page| sells(world, &page.at));
    sold.is_some_and(|(_, may)| may.is_ok())
}

/// The edicts' rows: `what` each is, `how`, what it forbids or how long his
/// licence for it runs, and the day it came as `when` on one in force, which
/// lies on lit paper.
fn entry_rows(world: &World) -> Vec<UiRow> {
    let Some(page) = page(world) else {
        return Vec::new();
    };
    let day = |id: &str| {
        let came = since(world, id).filter(|_| in_force(world, id))?;
        let (day, ..) = dated(world, came);
        Some(format!("{} {day}", word(world, notebook::DAY)))
    };
    let row = |id: String| {
        let edict = edict(world, &id)?;
        let held = until(world, &id).map(|until| format!("{} {until}", word(world, "law.leave")));
        let look = match () {
            () if id == page.at => "entry_open",
            () if in_force(world, &id) => "entry",
            () => "entry_read",
        };
        let row = UiRow::new(id.as_str()).with("what", edict.name.as_str());
        let row = row.with("how", held.unwrap_or_else(|| edict.words.forbids.clone()));
        Some(
            row.with("when", day(&id).unwrap_or_default())
                .with("look", look),
        )
    };
    listed(world).into_iter().filter_map(row).collect()
}

/// The glass's lines for the edict on it: since when it is in force, what a
/// confrontation over it costs and how much it counts toward the stocks, and
/// its licence's hours and price.
fn line_rows(world: &World) -> Vec<UiRow> {
    let Some((id, edict)) = page(world).zip(on_glass(world)) else {
        return Vec::new();
    };
    let id = id.at.as_str();
    let line = |key: &str, what: &str, why: String, much: String| {
        let what = match what {
            "" => String::new(),
            what => word(world, what),
        };
        UiRow::new(key)
            .with("what", what)
            .with("why", why)
            .with("much", much)
    };
    let came = since(world, id).filter(|_| in_force(world, id));
    let mut lines = vec![match came {
        None => line("since", super::IDLE, String::new(), String::new()),
        Some(came) => {
            let (day, hour, minute) = dated(world, came);
            let [from, on] = ["law.from", notebook::DAY].map(|key| word(world, key));
            let from = format!("{from} {on} {day}, {hour:02}:{minute:02}");
            line("since", "law.since", from, String::new())
        }
    }];
    for (at, penance) in edict.penance.iter().enumerate() {
        let stat = word(world, &format!("stat.{}", penance.stat));
        let much = format!("{:+.0} %", penance.delta * 100.0);
        let what = if at == 0 { "law.penance" } else { "" };
        lines.push(line(&penance.stat, what, stat, much));
    }
    let counts = word(world, &format!("law.counts.{}", edict.heresy));
    lines.push(line("counts", "law.counts", counts, String::new()));
    let Some((licence, _)) = sells(world, id) else {
        let none = word(world, "law.sold_none");
        lines.push(line("licence", "law.licence", none, String::new()));
        return lines;
    };
    let hours = format!("{} {}", licence.hours, word(world, "prompt.hours"));
    let price = format!("{} {}", licence.favour, word(world, notebook::page::FAVOUR));
    let (why, much) = match until(world, id) {
        Some(until) => (until, word(world, "law.yours")),
        None => (hours, price),
    };
    lines.push(line("licence", "law.licence", why, much));
    lines
}

/// The deed's row, on an edict that sells a licence: its `name`, its `price`,
/// or why he cannot have it, and whether he `can`.
fn deed_rows(world: &World) -> Vec<UiRow> {
    let row = |(licence, may): (super::Licence, Result<(), &'static str>)| {
        let price = match may {
            Ok(()) => format!("{} {}", licence.favour, word(world, notebook::page::FAVOUR)),
            Err(why) => word(world, why),
        };
        let row = UiRow::new("licence").with("name", word(world, LICENCE));
        row.with("price", price).flag("can", may.is_ok())
    };
    let sold = page(world).and_then(|page| sells(world, &page.at));
    sold.map(row).into_iter().collect()
}

/// What brought about the edict `id`, while it is in force, by the annals.
fn causes(world: &World, id: &str) -> Vec<Cause> {
    let came = came(world, id).filter(|_| in_force(world, id));
    let causes = came.into_iter().flat_map(|came| &came.causes);
    let heard = |cause: &annals::Cause| Cause {
        words: cause.word.clone(),
        entry: None,
        told: false,
        of: None,
    };
    causes.map(heard).collect()
}

/// One of the page's controls: an edict's entry by its ID, the deed, and a line
/// of the glass while they scroll.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Control {
    Edict(String),
    Deed,
    Line,
}

/// What `widget` is of the page.
fn control(world: &World, widget: WidgetId) -> Option<Control> {
    page(world)?;
    let key = world.resource::<UiTree>().key_name(widget)?;
    match key.split_once('/')? {
        ("entries", id) => Some(Control::Edict(id.to_owned())),
        ("deeds", _) => Some(Control::Deed),
        ("rows", _) => Some(Control::Line),
        _ => None,
    }
}

/// The page's control that holds the focus.
fn held(world: &World) -> Option<Control> {
    control(world, world.get_resource::<UiTree>()?.focused()?)
}

/// Whether the keys stand on the glass, from where Back goes to the list.
fn inside(world: &World) -> bool {
    matches!(held(world), Some(Control::Deed | Control::Line))
}

/// Focuses the edict on the glass, in the list.
fn to_list(world: &mut World, root: WidgetId) {
    let at = page(world).map(|page| format!("entries/{}", page.at));
    let tree = world.resource_mut::<UiTree>();
    if let Some(entry) = at.and_then(|at| node(tree, root, &at)) {
        tree.focus(entry);
    }
}

/// The deed's button, while the keys may stand on it.
fn can_focus(tree: &UiTree, root: WidgetId) -> Option<WidgetId> {
    let mut deeds = parts(tree, root, "deeds").into_iter();
    deeds.find(|deed| tree.can_focus(*deed))
}

/// Has the page hold the edict `id` as the one on its glass.
fn choose(world: &mut World, id: &str) {
    let causes = causes(world, id);
    let page = world.resource_mut::<Page>();
    id.clone_into(&mut page.at);
    page.glass.hang(causes, Keys::Stay);
}

/// Puts the edict `id` on the glass; the one there stays.
fn pick(world: &mut World, root: WidgetId, id: &str) {
    if page(world).is_none_or(|page| page.at == id) {
        return;
    }
    choose(world, id);
    screen_build::refresh(world, root);
    let tree = world.resource_mut::<UiTree>();
    if let Some(lines) = node(tree, root, "lines") {
        tree.set_scroll(lines, 0.0);
    }
    come(tree, root);
}

/// Fades in the words on the glass.
fn come(tree: &mut UiTree, root: WidgetId) {
    for key in ["title", "lines"] {
        if let Some(words) = node(tree, root, key) {
            let fade = UiTrack::opacity(0.0, 1.0, COMES).with_easing(Easing::CubicOut);
            tree.animate(words, fade.with_delay(AFTER));
        }
    }
}

/// Buys the licence of the edict on the glass, where he can, and the keys go
/// back to the list.
fn deal(world: &mut World, root: WidgetId) {
    let at = page(world).map(|page| page.at.clone()).unwrap_or_default();
    if buy(world, &at) {
        screen_build::refresh(world, root);
        hud::refresh(world);
        to_list(world, root);
    }
}

/// What the page's keys and its controls did at this routing.
fn act(world: &mut World, root: WidgetId) {
    if shell::pressed(world, ACTION, false) {
        return shell::pop(world);
    }
    if rail::turn(world, root, LAW) {
        return;
    }
    if shell::pressed(world, SECOND, false) {
        return deal(world, root);
    }
    let points = world.resource::<UiRouter>().last_device() == InputDevice::Pointer;
    for event in shell::events(world) {
        let (widget, accepted) = match event {
            UiEvent::Activated { widget, .. } => (widget, true),
            // A press of the pointer's focuses too, but its click picks.
            UiEvent::FocusGained { widget, .. } if !points => (widget, false),
            _ => continue,
        };
        match control(world, widget) {
            Some(Control::Edict(id)) => {
                let picked = page(world).is_some_and(|page| page.at == id);
                pick(world, root, &id);
                let into = can_focus(world.resource::<UiTree>(), root);
                if let Some(into) = into.filter(|_| picked && accepted && !points) {
                    world.resource_mut::<UiTree>().focus(into);
                }
            }
            Some(Control::Deed) if accepted => return deal(world, root),
            _ => {}
        }
    }
}

/// One turn of the page while it may act: what was pressed, then the glass,
/// which waits for a layout, and where each press goes next.
fn turn(world: &mut World, root: WidgetId) {
    act(world, root);
    let Some(mut page) = world.remove_resource::<Page>() else {
        return;
    };
    page.glass.step(world);
    let tree = world.resource_mut::<UiTree>();
    if let Some(entry) = node(tree, root, &format!("entries/{}", page.at)) {
        wire(tree, root, entry);
    }
    let on = tree.focused();
    let stale = page.on != on;
    let first = parts(tree, root, "rows").first().copied();
    if let Some(lines) = node(tree, root, "lines").filter(|_| stale && first == on) {
        // What it forbids stands over the first line, and comes back with it.
        tree.set_scroll(lines, 0.0);
    }
    page.on = on;
    world.insert_resource(page);
    if stale {
        // The foot's words.
        screen_build::refresh(world, root);
    }
}

/// Sets where a press goes from what he may stand on: from `entry`, the one on
/// the glass, up and down the list, and right to the glass, its lines while
/// they scroll and under them the deed.
fn wire(tree: &mut UiTree, root: WidgetId, entry: WidgetId) {
    let list = parts(tree, root, "entries");
    let [above, below] = along(&list, entry);
    let deed = can_focus(tree, root);
    let lines = node(tree, root, "lines").and_then(|lines| tree.scroll_max(lines));
    let scrolls = lines.is_some_and(|most| most > 0.5);
    let mut lines = parts(tree, root, "rows");
    for line in &lines {
        if tree.focusable(*line) != scrolls {
            tree.set_focusable(*line, scrolls);
        }
    }
    lines.retain(|_| scrolls);
    let (first, last) = (lines.first().copied(), lines.last().copied());
    let mut ways = vec![(entry, [above, below, None, first.or(deed)])];
    for line in &lines {
        let [up, down] = along(&lines, *line);
        ways.push((*line, [up, down.or(deed), Some(entry), deed]));
    }
    ways.extend(deed.map(|deed| (deed, [last, None, Some(entry), None])));
    set_ways(tree, ways);
}

/// The page's state: over gameplay, which holds the clock. It opens on the
/// newest edict in force; Back and [`ACTION`] close it.
#[derive(Default)]
pub struct LawState {
    screen: Option<ModalScreen>,
}

impl GameState for LawState {
    fn id(&self) -> StateId {
        LAW
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let world = &mut *ctx.world;
        world.insert_resource(Page::default());
        shell::stack(world).own_resource::<Page>();
        if let Some(first) = listed(world).first() {
            choose(world, first);
        }
        rail::over(world, LAW);
        let root = shell::Menu::build(world, LAW).root;
        self.screen = Some(ModalScreen::adopt(world, root, root));
        let tree = world.resource_mut::<UiTree>();
        come(tree, root);
        rail::wire(tree, root);
        to_list(world, root);
    }

    fn on_resume(&mut self, ctx: &mut StateContext) {
        if let Some(screen) = &self.screen {
            to_list(ctx.world, screen.root);
        }
    }

    fn on_exit(&mut self, _ctx: &mut StateContext) {}

    fn update(&mut self, world: &mut World) {
        let Some(screen) = self.screen.as_mut() else {
            return;
        };
        let root = screen.root;
        let cancelled = shell::idle(world) && shell::cancelled(world, root);
        if cancelled && inside(world) {
            to_list(world, root);
        } else {
            // As the notebook's: a pop waits for the screens to be idle, so the
            // press that opened it does not close it.
            screen.update(world);
        }
        if shell::idle(world) {
            turn(world, root);
        }
    }
}
