//! The notebook's page (`tools/ui.md`), over `notebook.json`: at the left the
//! entries, newest first, in groups by the day of what happened or by whom it
//! is about; on the glass the entry he stands on, over what brought it about
//! ([`causes`]).
//!
//! To stand on an entry or a group, by the keys or a pad, is to pick it; a
//! pointer picks with its click. Right, or accept on what is picked, goes to
//! the first cause that opens, and accept there follows it to its entry. Back
//! returns along the causes he followed, then from the glass to the list,
//! then closes the page.

use std::cmp::Reverse;

use tungsten::core::ui::{
    InputDevice, NavDirection, Sizing, UiBindings, UiEvent, UiKey, UiRouter, UiRow, UiTrack,
    UiTree, Visibility, WidgetId, screen_build,
};
use tungsten::core::{Easing, World};
use tungsten::screens::ModalScreen;
use tungsten::{GameState, StateContext, StateId};

use super::causes::{Glass, Keys, causes};
use super::{ACTION, DAY, Known, NONE, NOTEBOOK, Notebook};
use super::{dated, given, known, named, way, what, when};
use crate::features::{annals, hud, parish, rail};
use crate::shell;

/// The page's file, by its manifest ID.
pub const SCREEN: &str = "notebook";

/// The action that sorts the list the other way.
pub const SORT: &str = "page_sort";

/// The parish's words for how the list is sorted.
pub const BY_DAY: &str = "notebook.by_day";
pub const BY_PERSON: &str = "notebook.by_person";

/// The space between two groups' names, what a chevron takes beside them and
/// the space before the control that sorts them, in UI units.
const APART: f32 = 16.0;
const CHEVRON: f32 = 23.0;
const GAP: f32 = 10.0;
/// The real seconds the glass's words take to come in, and those before.
const COMES: f32 = 0.22;
const AFTER: f32 = 0.05;

/// What the list is grouped by.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Day,
    Person,
}

/// The page while it is open: a `World` resource its state owns.
#[derive(Debug, Clone, Default)]
pub struct Page {
    pub sort: Sort,
    /// The event whose entry stands on the glass; `None` with no entry.
    pub at: Option<u32>,
    /// The events he followed a cause from to come to it, the last at the end.
    trail: Vec<u32>,
    glass: Glass,
    names: Names,
    /// Whether the list has still to bring the entry into view.
    seek: bool,
    /// What held the focus when the file was last read again for it.
    on: Option<WidgetId>,
}

/// One group of the list: its key, its name, and its entries' events, newest
/// first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub key: String,
    pub name: String,
    pub events: Vec<u32>,
}

/// The notebook's entries grouped by `sort`: by day from the last, or by whom
/// they are about, in the order of their names.
#[must_use]
pub fn groups(world: &World, sort: Sort) -> Vec<Group> {
    let entries = world.get_resource::<Notebook>();
    let entries = entries.map(|notebook| notebook.entries.iter());
    let entries = entries.into_iter().flatten();
    let mut entries: Vec<Known> = entries
        .filter_map(|entry| known(world, entry.event))
        .collect();
    entries.sort_by_key(|(event, _)| Reverse((event.at, event.id)));
    let mut groups: Vec<Group> = Vec::new();
    for entry in entries {
        let (day, ..) = dated(world, entry.0.at);
        let (key, name) = match sort {
            Sort::Day => (day.to_string(), day_name(world, day)),
            Sort::Person => (named(world, entry), String::new()),
        };
        match groups.iter_mut().find(|group| group.key == key) {
            Some(group) => group.events.push(entry.0.id),
            None => groups.push(Group {
                key,
                name,
                events: vec![entry.0.id],
            }),
        }
    }
    if sort == Sort::Person {
        // Two of one given name keep their whole names.
        let keys: Vec<String> = groups.iter().map(|group| group.key.clone()).collect();
        for group in &mut groups {
            let own = given(&group.key);
            let same = keys.iter().filter(|key| given(key) == own).count();
            group.name = [own, &group.key][usize::from(same > 1)].to_owned();
        }
        groups.sort_by(|a, b| a.name.cmp(&b.name));
    }
    groups
}

/// The day numbered `day` as a group names it: `fourth day`, or `day 21` past
/// the parish's names.
fn day_name(world: &World, day: u32) -> String {
    let word = annals::word(world, DAY);
    let days = parish::data(world).map(|parish| &parish.hud.days);
    let named = (day as usize).checked_sub(1).and_then(|day| days?.get(day));
    named.map_or_else(
        || format!("{word} {day}"),
        |named| format!("{named} {word}"),
    )
}

/// The page while it is open, and the entry on its glass.
fn page(world: &World) -> Option<&Page> {
    world.get_resource::<Page>()
}
fn on_glass(world: &World) -> Option<Known<'_>> {
    known(world, page(world)?.at?)
}

/// What `notebook.json` reads.
pub(super) fn bind(bindings: &mut UiBindings) {
    bindings
        .rows("notebook_groups", group_rows)
        .rows("notebook_entries", entry_rows)
        .mount("notebook_causes", |world, mount| {
            if let Some(page) = world.get_resource_mut::<Page>() {
                page.glass.mount(mount);
            }
        })
        .text("notebook_by", |world| {
            let person = page(world).is_some_and(|page| page.sort == Sort::Person);
            annals::word(world, [BY_DAY, BY_PERSON][usize::from(person)])
        })
        .text("notebook_none", |world| annals::word(world, NONE))
        .text("notebook_title", |world| {
            on_glass(world).map_or_else(String::new, |entry| what(world, entry))
        })
        .text("notebook_how", |world| {
            on_glass(world).map_or_else(String::new, |(event, entry)| {
                let at = when(world, event.at, false);
                format!("{at}, {}", way(world, entry))
            })
        })
        .visible("notebook_full", |world| on_glass(world).is_some())
        .visible("notebook_empty", |world| on_glass(world).is_none())
        .visible("notebook_more_left", |world| {
            page(world).is_some_and(|page| page.names.more[0])
        })
        .visible("notebook_more_right", |world| {
            page(world).is_some_and(|page| page.names.more[1])
        })
        .visible("notebook_on_sort", |world| {
            held(world) == Some(Control::Sort)
        })
        .visible("notebook_opens", |world| {
            let opens = page(world).is_some_and(|page| page.glass.opens());
            opens && matches!(held(world), Some(Control::Entry(_) | Control::Cause(_)))
        })
        .visible("notebook_goes_back", goes_back)
        .visible("notebook_closes", |world| !goes_back(world))
        // No other page is there to turn to yet.
        .enabled("page_opens", |_| false);
}

/// The groups' rows: `name`, `look`, and `open` for the one whose entry
/// stands on the glass.
fn group_rows(world: &World) -> Vec<UiRow> {
    let Some(page) = page(world) else {
        return Vec::new();
    };
    let row = |group: &Group| {
        let open = page.at.is_some_and(|at| group.events.contains(&at));
        let look = ["group", "group_open"][usize::from(open)];
        let row = UiRow::new(group.key.as_str()).with("name", group.name.as_str());
        row.with("look", look).flag("open", open)
    };
    groups(world, page.sort).iter().map(row).collect()
}

/// The open group's entries' rows: `what` happened, `how` it reached him,
/// `when`, its hour or by person its day, and its `look`.
fn entry_rows(world: &World) -> Vec<UiRow> {
    let Some((sort, at)) = page(world).and_then(|page| Some((page.sort, page.at?))) else {
        return Vec::new();
    };
    let groups = groups(world, sort);
    let open = groups.iter().find(|group| group.events.contains(&at));
    let entries = open.map(|group| group.events.iter());
    let entries = entries.into_iter().flatten();
    let entries = entries.filter_map(|event| known(world, *event));
    let row = |(event, entry): Known| {
        let (day, hour, minute) = dated(world, event.at);
        let when = match sort {
            Sort::Day => format!("{hour:02}:{minute:02}"),
            Sort::Person => format!("{} {day}", annals::word(world, DAY)),
        };
        let look = match () {
            () if event.id == at => "entry_open",
            () if entry.read => "entry_read",
            () => "entry",
        };
        let row = UiRow::new(event.id.to_string()).with("what", what(world, (event, entry)));
        let row = row.with("how", way(world, entry)).with("when", when);
        row.with("look", look)
    };
    entries.map(row).collect()
}

/// Whether Back has a step to go before it closes the page.
fn goes_back(world: &World) -> bool {
    let followed = page(world).is_some_and(|page| !page.trail.is_empty());
    followed || matches!(held(world), Some(Control::Cause(_)))
}

/// One of the page's controls: an event's entry, a group by its key, the one
/// that sorts, and a cause by the event it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Control {
    Entry(u32),
    Group(String),
    Sort,
    Cause(u32),
}

/// What `widget` is of the page.
fn control(world: &World, widget: WidgetId) -> Option<Control> {
    if let Some(event) = page(world)?.glass.event(widget) {
        return Some(Control::Cause(event));
    }
    let key = world.resource::<UiTree>().key_name(widget)?;
    match key.split_once('/') {
        Some(("entries", event)) => Some(Control::Entry(event.parse().ok()?)),
        Some(("groups", key)) => Some(Control::Group(key.to_owned())),
        _ => (key == "sort").then_some(Control::Sort),
    }
}

/// The page's control that holds the focus.
fn held(world: &World) -> Option<Control> {
    control(world, world.get_resource::<UiTree>()?.focused()?)
}

/// The node of the page at `root` keyed `key`.
fn node(tree: &UiTree, root: WidgetId, key: &str) -> Option<WidgetId> {
    tree.find_key(root, UiKey::new(key))
}

/// Puts the entry of `event` on the glass, read from now on; the keys go to
/// `keys` once its causes stand.
fn show(world: &mut World, root: WidgetId, event: u32, keys: Keys) {
    choose(world, event, keys);
    screen_build::refresh(world, root);
    come(world.resource_mut::<UiTree>(), root);
}

/// Has the page hold `event` as the one on its glass.
fn choose(world: &mut World, event: u32, keys: Keys) {
    if let Some(notebook) = world.get_resource_mut::<Notebook>() {
        let mut entries = notebook.entries.iter_mut();
        if let Some(entry) = entries.find(|entry| entry.event == event) {
            entry.read = true;
        }
    }
    let causes = causes(world, event);
    let page = world.resource_mut::<Page>();
    (page.at, page.seek) = (Some(event), true);
    page.glass.hang(causes, keys);
}

/// Fades in the words on the glass.
fn come(tree: &mut UiTree, root: WidgetId) {
    for key in ["title", "how"] {
        if let Some(words) = node(tree, root, key) {
            let fade = UiTrack::opacity(0.0, 1.0, COMES).with_easing(Easing::CubicOut);
            tree.animate(words, fade.with_delay(AFTER));
        }
    }
}

/// Focuses the entry on the glass.
fn to_list(world: &mut World, root: WidgetId) {
    let at = page(world).and_then(|page| page.at);
    let tree = world.resource_mut::<UiTree>();
    if let Some(entry) = at.and_then(|at| node(tree, root, &format!("entries/{at}"))) {
        tree.focus(entry);
    }
}

/// Picks the first of `events`, a group's, or an entry's alone; one of them
/// on the glass already stays, and with it the way he came.
fn pick(world: &mut World, root: WidgetId, events: &[u32]) {
    let at = page(world).and_then(|page| page.at);
    if at.is_some_and(|at| events.contains(&at)) {
        return;
    }
    if let Some(&event) = events.first() {
        world.resource_mut::<Page>().trail.clear();
        show(world, root, event, Keys::Stay);
    }
}

/// Goes from the entry on the glass to the one of `event`, a cause of it, and
/// on to that one's first cause.
fn follow(world: &mut World, root: WidgetId, event: u32) {
    let page = world.resource_mut::<Page>();
    page.trail.extend(page.at);
    show(world, root, event, Keys::First);
    to_list(world, root);
}

/// Sorts the list the other way, with the same entry on the glass.
fn sort(world: &mut World, root: WidgetId) {
    let page = world.resource_mut::<Page>();
    page.sort = match page.sort {
        Sort::Day => Sort::Person,
        Sort::Person => Sort::Day,
    };
    page.seek = true;
    screen_build::refresh(world, root);
    // The group he stood on is gone.
    if held(world).is_none() {
        to_list(world, root);
    }
}

/// Back: to the entry he followed a cause from, on that cause, else from the
/// glass to the list. False with neither left, which closes the page.
fn back(world: &mut World, root: WidgetId) -> bool {
    let on_cause = matches!(held(world), Some(Control::Cause(_)));
    let page = world.resource_mut::<Page>();
    match (page.trail.pop(), page.at) {
        (Some(from), Some(to)) => {
            show(world, root, from, Keys::On(to));
            to_list(world, root);
        }
        _ if on_cause => to_list(world, root),
        _ => return false,
    }
    true
}

/// What the page's keys and its controls did at this routing.
fn act(world: &mut World, root: WidgetId) {
    let device = world.resource::<UiRouter>().last_device();
    // The key that opens the notebook closes it, one a player gave the sort or
    // the rail as well too; a pad's north does both, and sorts.
    let sorts = on_glass(world).is_some() && shell::pressed(world, SORT, false);
    let closes = shell::pressed(world, ACTION, false);
    if closes && !(sorts && device == InputDevice::Gamepad) {
        return shell::pop(world);
    }
    if rail::turn(world, root, NOTEBOOK) {
        return;
    }
    if sorts {
        return sort(world, root);
    }
    let points = device == InputDevice::Pointer;
    for event in shell::events(world) {
        let (widget, accepted) = match event {
            UiEvent::Activated { widget, .. } => (widget, true),
            // A press of the pointer's focuses too, but its click picks.
            UiEvent::FocusGained { widget, .. } if !points => (widget, false),
            _ => continue,
        };
        match control(world, widget) {
            Some(Control::Entry(event)) => {
                let picked = page(world).is_some_and(|page| page.at == Some(event));
                pick(world, root, &[event]);
                let first = page(world).and_then(|page| page.glass.first());
                if let Some(first) = first.filter(|_| picked && accepted && !points) {
                    world.resource_mut::<UiTree>().focus(first);
                }
            }
            Some(Control::Group(key)) => {
                let sort = page(world).map_or(Sort::Day, |page| page.sort);
                let groups = groups(world, sort);
                if let Some(group) = groups.iter().find(|group| group.key == key) {
                    pick(world, root, &group.events);
                }
            }
            Some(Control::Sort) if accepted => sort(world, root),
            Some(Control::Cause(event)) if accepted => follow(world, root, event),
            _ => {}
        }
    }
}

/// One turn of the page while it may act: what was pressed, then what waits
/// for a layout, the names on their line, the list's scroll and the glass,
/// and then where each press goes next.
fn turn(world: &mut World, root: WidgetId) {
    act(world, root);
    let Some(mut page) = world.remove_resource::<Page>() else {
        return;
    };
    let groups = groups(world, page.sort);
    let open = page.at.and_then(|at| {
        let mut groups = groups.iter();
        groups.position(|group| group.events.contains(&at))
    });
    let more = page.names.more;
    page.glass.step(world);
    let tree = world.resource_mut::<UiTree>();
    page.names.fit(tree, root, open);
    let entry = page.at.map(|at| format!("entries/{at}"));
    let entry = entry.and_then(|entry| node(tree, root, &entry));
    if let Some(entry) = entry {
        if page.seek && tree.rect(entry).is_some() {
            tree.scroll_into_view(entry);
            page.seek = false;
        }
        wire(tree, root, &page.glass, open, entry);
    }
    let on = tree.focused();
    let stale = page.on != on || page.names.more != more;
    page.on = on;
    world.insert_resource(page);
    if stale {
        // The foot's words, the sort's line and the chevrons.
        screen_build::refresh(world, root);
    }
}

/// Sets where a press goes from what he may stand on: along the names shown
/// and on to the control that sorts them, down from them to `entry`, the one
/// on the glass; from that up and down the list, past its head to the group
/// that is the `open`th, and right to the first cause that opens; and from a
/// cause along the glass, or left to the list.
fn wire(tree: &mut UiTree, root: WidgetId, glass: &Glass, open: Option<usize>, entry: WidgetId) {
    let parts = |key: &str| {
        let part = node(tree, root, key);
        part.map_or_else(Vec::new, |part| tree.children(part).to_vec())
    };
    let (mut names, list) = (parts("groups"), parts("entries"));
    let open = open.and_then(|open| names.get(open).copied());
    names.retain(|name| tree.visibility(*name) == Some(Visibility::Visible));
    names.extend(node(tree, root, "sort"));
    let along = |of: &[WidgetId], at: WidgetId| {
        let place = of.iter().position(|it| *it == at);
        let before = place.and_then(|place| of.get(place.checked_sub(1)?));
        let after = place.and_then(|place| of.get(place + 1));
        [before.copied(), after.copied()]
    };
    // Up, down, left and right; a widget itself where there is nothing.
    let mut ways: Vec<(WidgetId, [Option<WidgetId>; 4])> = Vec::new();
    for name in &names {
        let [left, right] = along(&names, *name);
        ways.push((*name, [None, Some(entry), left, right]));
    }
    let [above, below] = along(&list, entry);
    ways.push((entry, [above.or(open), below, None, glass.first()]));
    for (pane, [up, down, right]) in glass.ways() {
        ways.push((pane, [Some(up), Some(down), Some(entry), Some(right)]));
    }
    let sides = [
        NavDirection::Up,
        NavDirection::Down,
        NavDirection::Left,
        NavDirection::Right,
    ];
    for (from, to) in ways {
        for (side, to) in sides.into_iter().zip(to) {
            tree.set_focus_neighbor(from, side, Some(to.unwrap_or(from)));
        }
    }
}

/// The groups' names on their line: whole ones, as many as have room round
/// the open one, by what each measures.
#[derive(Debug, Clone, Default)]
struct Names {
    /// Each name's own width at `scale`, once a layout has told it.
    wide: Vec<(WidgetId, Option<f32>)>,
    scale: f32,
    /// Whether more lie to the left and to the right.
    more: [bool; 2],
}

impl Names {
    /// Shows the names round the `open`th that have room beside the control
    /// that sorts them, its neighbours always and shrunk where they must be;
    /// new ones, or at another size of the words, hidden for a layout first.
    fn fit(&mut self, tree: &mut UiTree, root: WidgetId, open: Option<usize>) {
        let nodes = ["groups", "line", "sort"].map(|key| node(tree, root, key));
        let ([Some(groups), Some(line), Some(sort)], Some(open)) = (nodes, open) else {
            return;
        };
        let names = tree.children(groups).to_vec();
        let scale = tree.text_scale();
        if scale != self.scale || self.wide.iter().map(|(name, _)| name).ne(&names) {
            self.scale = scale;
            self.wide = names.iter().map(|name| (*name, None)).collect();
            for name in names {
                tree.set_visibility(name, Visibility::Hidden);
                tree.edit_layout(name, |style| style.width = Sizing::Auto);
            }
            return;
        }
        for (name, wide) in &mut self.wide {
            *wide = wide.or_else(|| Some(tree.rect(*name)?.width()));
        }
        let wide = self.wide.iter().map(|(_, wide)| *wide);
        let Some(wide) = wide.collect::<Option<Vec<f32>>>() else {
            return;
        };
        let (Some(line), Some(sort)) = (tree.rect(line), tree.rect(sort)) else {
            return;
        };
        let room = line.width() - sort.width() - GAP;
        let last = wide.len().saturating_sub(1);
        let beside = |from: usize, to: usize| {
            let chevrons = usize::from(from > 0) + usize::from(to < last);
            APART * (to - from) as f32 + CHEVRON * chevrons as f32
        };
        let holds =
            |from: usize, to: usize| wide[from..=to].iter().sum::<f32>() + beside(from, to) <= room;
        let (mut from, mut to) = (open.saturating_sub(1), (open + 1).min(last));
        while to < last && holds(from, to + 1) {
            to += 1;
        }
        while from > 0 && holds(from - 1, to) {
            from -= 1;
        }
        let own: f32 = wide[from..=to].iter().sum();
        let share = ((room - beside(from, to)) / own.max(1.0)).clamp(0.0, 1.0);
        for (at, (name, wide)) in names.iter().zip(&wide).enumerate() {
            let shown = (from..=to).contains(&at);
            let shown = [Visibility::Collapsed, Visibility::Visible][usize::from(shown)];
            tree.set_visibility(*name, shown);
            tree.edit_layout(*name, |style| style.width = Sizing::Px(wide * share));
        }
        self.more = [from > 0, to < last];
    }
}

/// The notebook's state: its page over gameplay, which holds the clock. It
/// opens on the newest entry; the last Back and [`ACTION`] close it.
#[derive(Default)]
pub struct NotebookState {
    screen: Option<ModalScreen>,
}

impl GameState for NotebookState {
    fn id(&self) -> StateId {
        NOTEBOOK
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let world = &mut *ctx.world;
        hud::opened(world);
        world.insert_resource(Page::default());
        shell::stack(world).own_resource::<Page>();
        let newest = world.get_resource::<Notebook>();
        let newest = newest.and_then(|notebook| notebook.entries.last());
        if let Some(event) = newest.map(|entry| entry.event) {
            choose(world, event, Keys::Stay);
        }
        let root = shell::Menu::build(world, SCREEN).root;
        self.screen = Some(ModalScreen::adopt(world, root, root));
        come(world.resource_mut::<UiTree>(), root);
        rail::wire(world.resource_mut::<UiTree>(), root);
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
        if !(cancelled && back(world, root)) {
            // The last Back pops it there. A pop waits for the screens to be
            // idle, so the press that opened it does not close it.
            screen.update(world);
        }
        if shell::idle(world) {
            turn(world, root);
        }
    }
}
