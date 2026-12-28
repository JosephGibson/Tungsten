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
//!
//! An entry about somebody whose act he knows of, and the law has yet to
//! judge, has a deed under it: to tell the law ([`report`]), with the favour
//! it is worth or why he cannot. Down from its causes, or right where none
//! opens, goes to it; its own key does it from anywhere on the page.

use std::cmp::Reverse;

use tungsten::core::ui::{
    InputDevice, UiBindings, UiEvent, UiRouter, UiRow, UiTrack, UiTree, WidgetId, screen_build,
};
use tungsten::core::{Easing, Entity, World};
use tungsten::screens::ModalScreen;
use tungsten::{GameState, StateContext, StateId};

use super::causes::{Glass, Keys, causes};
use super::{ACTION, DAY, Known, NONE, NOTEBOOK, Notebook};
use super::{dated, given, known, named, unseen, way, what, when};
use crate::features::body::SECOND;
use crate::features::law::report;
use crate::features::rail::list::{Names, along, names_ways, node, parts, set_ways};
use crate::features::{annals, hud, parish, rail};
use crate::shell;

/// The page's file, by its manifest ID.
pub const SCREEN: &str = "notebook";

/// The action that sorts the list the other way.
pub const SORT: &str = "page_sort";

/// The parish's words for how the list is sorted.
pub const BY_DAY: &str = "notebook.by_day";
pub const BY_PERSON: &str = "notebook.by_person";

/// And for the deed under an entry, and what it is worth.
pub const TELL: &str = "deed.tell";
pub const FAVOUR: &str = "deed.favour";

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

/// The deed of the entry on the glass, where it has one: whom he can tell the
/// law's of its subject's act by, or the parish's word for why he cannot.
/// Never of someone he could not see.
fn deed(world: &World) -> Option<Result<Entity, &'static str>> {
    let entry = on_glass(world).filter(|entry| !unseen(world, *entry))?;
    report::deed(world, &entry.0.subject).map(|(_, law)| law)
}

/// Whether the deed can be done.
fn can(world: &World) -> bool {
    deed(world).is_some_and(|law| law.is_ok())
}

/// What `notebook.json` reads.
pub(super) fn bind(bindings: &mut UiBindings) {
    bindings
        .rows("notebook_groups", group_rows)
        .rows("notebook_entries", entry_rows)
        .rows("notebook_deeds", deed_rows)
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
        .text("notebook_deed", |world| {
            annals::word(world, TELL).to_lowercase()
        })
        .visible("notebook_does", |world| held(world) == Some(Control::Deed))
        .visible("notebook_seconds", |world| {
            can(world) && held(world) != Some(Control::Deed)
        })
        .visible("notebook_goes_back", goes_back)
        .visible("notebook_closes", |world| !goes_back(world));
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

/// The deed's row: its `name`, its `price`, the favour or why not, and whether
/// it `can` be done.
fn deed_rows(world: &World) -> Vec<UiRow> {
    let row = |law: Result<Entity, &'static str>| {
        let price = match law {
            Ok(_) => format!("+1 {}", annals::word(world, FAVOUR)),
            Err(why) => annals::word(world, why),
        };
        let row = UiRow::new("tell").with("name", annals::word(world, TELL));
        row.with("price", price).flag("can", law.is_ok())
    };
    deed(world).map(row).into_iter().collect()
}

/// Whether Back has a step to go before it closes the page.
fn goes_back(world: &World) -> bool {
    let followed = page(world).is_some_and(|page| !page.trail.is_empty());
    followed || matches!(held(world), Some(Control::Cause(_) | Control::Deed))
}

/// One of the page's controls: an event's entry, a group by its key, the one
/// that sorts, a cause by the event it opens, and the deed.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Control {
    Entry(u32),
    Group(String),
    Sort,
    Cause(u32),
    Deed,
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
        Some(("deeds", _)) => Some(Control::Deed),
        _ => (key == "sort").then_some(Control::Sort),
    }
}

/// The page's control that holds the focus.
fn held(world: &World) -> Option<Control> {
    control(world, world.get_resource::<UiTree>()?.focused()?)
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

/// Does the deed, where it can be done: he tells the law, who hears it once
/// the page is closed. The keys go back to the list, for it is done.
fn tell(world: &mut World, root: WidgetId) {
    let subject = on_glass(world).map(|(event, _)| event.subject.clone());
    let Some(subject) = subject.filter(|_| can(world)) else {
        return;
    };
    report::ask(world, &subject);
    screen_build::refresh(world, root);
    to_list(world, root);
}

/// Back: to the entry he followed a cause from, on that cause, else from the
/// glass to the list. False with neither left, which closes the page.
fn back(world: &mut World, root: WidgetId) -> bool {
    let in_glass = matches!(held(world), Some(Control::Cause(_) | Control::Deed));
    let page = world.resource_mut::<Page>();
    match (page.trail.pop(), page.at) {
        (Some(from), Some(to)) => {
            show(world, root, from, Keys::On(to));
            to_list(world, root);
        }
        _ if in_glass => to_list(world, root),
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
    if shell::pressed(world, SECOND, false) {
        return tell(world, root);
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
                let first = first.or_else(|| can_focus(world.resource::<UiTree>(), root));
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
            Some(Control::Deed) if accepted => return tell(world, root),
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

/// The deed's button, while the keys may stand on it.
fn can_focus(tree: &UiTree, root: WidgetId) -> Option<WidgetId> {
    let mut deeds = parts(tree, root, "deeds").into_iter();
    deeds.find(|deed| tree.can_focus(*deed))
}

/// Sets where a press goes from what he may stand on: along the names shown
/// and on to the control that sorts them, down from them to `entry`, the one
/// on the glass; from that up and down the list, past its head to the group
/// that is the `open`th, and right to the first cause that opens, or with none
/// to the deed; from a cause along the glass, down from the nearest to the
/// deed, or left to the list; and from the deed up to the first cause, or left
/// too.
fn wire(tree: &mut UiTree, root: WidgetId, glass: &Glass, open: Option<usize>, entry: WidgetId) {
    let (mut names, list) = (parts(tree, root, "groups"), parts(tree, root, "entries"));
    let open = open.and_then(|open| names.get(open).copied());
    names.extend(node(tree, root, "sort"));
    let mut ways = names_ways(tree, names, entry);
    let [above, below] = along(&list, entry);
    let (first, deed) = (glass.first(), can_focus(tree, root));
    ways.push((entry, [above.or(open), below, None, first.or(deed)]));
    for (pane, [up, down, right]) in glass.ways() {
        // The nearest brought about the entry itself, which is no pane.
        let down = deed.filter(|_| down == pane).unwrap_or(down);
        ways.push((pane, [Some(up), Some(down), Some(entry), Some(right)]));
    }
    ways.extend(deed.map(|deed| (deed, [first, None, Some(entry), None])));
    set_ways(tree, ways);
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
        rail::over(world, NOTEBOOK);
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
