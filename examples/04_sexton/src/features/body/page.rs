//! The body's page (`tools/ui.md`), over `body.json`: at the left a slip for
//! each of his six parts, a cord from each to its pin on him, and on the glass
//! the card of the part he stands on ([`card`]). The same column holds the
//! bench for a part, and the bodies that wait at the slab ([`List`]), with a
//! cord to the part the chosen one is for. A deed of the card's opens the
//! bench, or closes the page and is done on the slab.
//!
//! To stand on a slip, by the keys or a pad, is to pick it; a pointer picks
//! with its click. Right, or accept on what is picked, goes to the card's
//! first deed, and up from there along its lines where they scroll. Back
//! returns to the slip, then from the bench or the dead to his parts, then
//! closes the page.

use tungsten::core::ui::{
    Direction, InputDevice, Justify, NavDirection, UiBindings, UiEvent, UiKey, UiRouter, UiRow,
    UiTrack, UiTree, WidgetId, screen_build,
};
use tungsten::core::{Easing, StyledText, TextSpan, Time, Vec2, World};
use tungsten::screens::ModalScreen;
use tungsten::{GameState, StateContext, StateId};

use super::card::{Act, Card, List, On, Row, caption, card, items, pending, slip, slot_of, wrong};
use super::cords::{Cords, End, Tone, cover, light, ticks};
use super::{ACTION, BODY, SECOND};
use crate::features::annals::word;
use crate::features::graft::slab::{self, Why};
use crate::features::graft::{Deed as Job, SLOTS};
use crate::features::{parish, rail};
use crate::shell;

/// The page's file, by its manifest ID.
pub const SCREEN: &str = "body";

/// The looks of the slips' sheets of paper, so that no two beside each other
/// are of one, and what a picked one's ends in.
const SHEETS: [&str; 3] = ["slip", "slip_b", "slip_c"];
const PICKED: &str = "_open";
/// The words' scale past which a slip says what its graft gives on a line of
/// its own: six slips of two lines then no longer stand in their column.
pub const STACKS: f32 = 1.25;
/// The room for what it gives beside the graft's name, and the part's name
/// beside its state, in UI units, and how high that line is at the words' own
/// size: a name that shrinks leaves its state the height it has.
const BONUS: f32 = 126.0;
const PART: f32 = 178.0;
const LINE: f32 = 24.5;
/// How far left of its right side a slip's cord leaves it.
const EYELET: f32 = 14.0;
/// Between two slips: with fewer than his parts, and at the least.
const APART: f32 = 25.0;
const CLOSE: f32 = 8.0;
/// The real seconds the glass's words take to come in and those before, its
/// print's, and a line of light's over it.
const COMES: f32 = 0.22;
const AFTER: f32 = 0.05;
const PRINTS: f32 = 0.34;
const CROSSES: f64 = 0.62;
/// And those the glass takes no deed for once its list has turned: the deeds
/// of what comes stand where those of what went did, so the second click of
/// two would be one of theirs.
const PAUSE: f64 = 0.35;
/// The colour and the weight of a number under him.
const NUMBER: ([u8; 4], u16) = ([0xdc, 0xf2, 0xd2, 0xff], 600);

/// The page while it is open: a `World` resource its state owns.
#[derive(Debug, Clone, Default)]
pub struct Page {
    list: List,
    items: Vec<On>,
    /// The one whose card stands on the glass, by its place in the list.
    at: usize,
    card: Card,
    pub cords: Cords,
    /// The print's line of light: its mount, its mesh, and when it set off.
    scan: (Option<WidgetId>, Option<WidgetId>, f64),
    /// What held the focus when the file was last read again for it.
    on: Option<WidgetId>,
    /// When its list last turned, or lost one.
    turned: f64,
}

impl Page {
    /// What the list holds, and of it what the glass does.
    #[must_use]
    pub fn list(&self) -> List {
        self.list
    }
    #[must_use]
    pub fn on(&self) -> Option<On> {
        self.items.get(self.at).copied()
    }

    /// The card on the glass.
    #[must_use]
    pub fn card(&self) -> &Card {
        &self.card
    }
}

fn page(world: &World) -> Option<&Page> {
    world.get_resource::<Page>()
}

/// What `of` reads of the card on the glass; empty with none.
fn says(world: &World, of: fn(&Card) -> &String) -> String {
    page(world).map_or_else(String::new, |page| of(&page.card).clone())
}

/// What `body.json` reads.
pub(super) fn bind(bindings: &mut UiBindings) {
    bindings
        .rows("body_slips", slip_rows)
        .rows("body_gauges", gauge_rows)
        .rows("body_rows", card_rows)
        .rows("body_deeds", deed_rows)
        .text("body_title", |world| says(world, |card| &card.title))
        .text("body_whose", |world| says(world, |card| &card.whose))
        .text("body_from", |world| says(world, |card| &card.from))
        .image("body_print", |world| {
            let print = says(world, |card| &card.print);
            if print.is_empty() {
                format!("ui_print_{}", SLOTS[0].0)
            } else {
                print
            }
        })
        .text("body_accepts", |world| match held(world) {
            Some(Control::Deed(at)) => deed(world, at),
            _ => word(world, "body.to_deeds"),
        })
        .text("body_seconds", |world| {
            second(world).map_or_else(String::new, |at| deed(world, at))
        })
        .text("body_backs", |world| {
            let inside = matches!(held(world), Some(Control::Deed(_) | Control::Line));
            let away = page(world).is_some_and(|page| page.list != List::Parts);
            word(
                world,
                ["body.close", "body.back"][usize::from(inside || away)],
            )
        })
        .visible("body_accepts", |world| match held(world) {
            Some(Control::Deed(_)) => true,
            Some(Control::Slip(_)) => can(world).any(|can| can),
            _ => false,
        })
        .visible("body_seconds", |world| {
            second(world).and_then(|at| can(world).nth(at)) == Some(true)
        })
        .mount("body_cords", |world, mount| {
            if let Some(page) = world.get_resource_mut::<Page>() {
                page.cords.mount(mount);
            }
        })
        .mount("body_scan", |world, mount| {
            if let Some(page) = world.get_resource_mut::<Page>() {
                (page.scan.0, page.scan.1) = (Some(mount), None);
            }
        });
}

/// The slips' rows: `part`, its `state` in `state_style`, what it `wears`,
/// its `bonus` where it `gives` one, its `look` and what it `says` in one.
fn slip_rows(world: &World) -> Vec<UiRow> {
    let Some(page) = page(world) else {
        return Vec::new();
    };
    let row = |(place, on): (usize, &On)| {
        let it = slip(world, *on);
        let picked = if page.at == place { PICKED } else { "" };
        let comma = if it.state.is_empty() { "" } else { ", " };
        let says = format!("{}{comma}{}: {} {}", it.part, it.state, it.wears, it.bonus);
        UiRow::new(on.key())
            .with("part", it.part)
            .with("state", it.state)
            .with("state_style", ["state", "state_bad"][usize::from(it.bad)])
            .with("wears", it.wears)
            .flag("gives", !it.bonus.is_empty())
            .with("bonus", it.bonus)
            .with("look", format!("{}{picked}", SHEETS[place % SHEETS.len()]))
            .with("says", says.trim_end())
    };
    page.items.iter().enumerate().map(row).collect()
}

fn gauge_rows(world: &World) -> Vec<UiRow> {
    let gauges = page(world).map(|page| page.card.gauges.iter());
    let row = |gauge: &super::card::Gauge| {
        let row = UiRow::new(gauge.key).with("name", gauge.name.as_str());
        let row = row.with("look", ["gauge", "gauge_low"][usize::from(gauge.bad)]);
        worded(row, &gauge.why, &gauge.much, gauge.bad)
    };
    gauges.into_iter().flatten().map(row).collect()
}

/// `row` with its `why` and how `much`, in amber where it is `bad`.
fn worded(row: UiRow, why: &str, much: &str, bad: bool) -> UiRow {
    row.with("why", why)
        .with("why_style", ["why_line", "why_bad"][usize::from(bad)])
        .with("much", much)
        .with("much_style", ["number", "number_bad"][usize::from(bad)])
}

/// The card's rows, a `band` or a `line` each.
fn card_rows(world: &World) -> Vec<UiRow> {
    let rows = page(world).map(|page| page.card.rows.iter().enumerate());
    let row = |(at, row): (usize, &Row)| {
        let (what, why, much, bad) = match row {
            Row::Band(what) => (what, "", "", false),
            Row::Line {
                what,
                why,
                much,
                bad,
            } => (what, why.as_str(), much.as_str(), *bad),
        };
        let band = matches!(row, Row::Band(_));
        let row = UiRow::new(at.to_string()).with("what", what.as_str());
        worded(row.flag("band", band).flag("line", !band), why, much, bad)
    };
    rows.into_iter().flatten().map(row).collect()
}

fn deed_rows(world: &World) -> Vec<UiRow> {
    let deeds = page(world).map(|page| page.card.deeds.iter());
    let row = |deed: &super::card::Deed| {
        let (Ok(price) | Err(price)) = &deed.price;
        let row = UiRow::new(deed.act.name()).with("name", deed.name.as_str());
        row.with("price", price.as_str())
            .flag("can", deed.price.is_ok())
    };
    deeds.into_iter().flatten().map(row).collect()
}

/// Draws each gauge's ticks in its bar. Not by a mount of its row's: rows with
/// one are built anew at each refresh, and the focus would be lost with them.
fn bars(tree: &mut UiTree, root: WidgetId, gauges: &[super::card::Gauge]) {
    for gauge in gauges {
        let Some(bar) = node(tree, root, &format!("gauges/{}/bar", gauge.key)) else {
            continue;
        };
        let mesh = tree
            .children(bar)
            .first()
            .copied()
            .unwrap_or_else(|| cover(tree, bar));
        let ticks = ticks(Vec2::new(84.0, 10.0), gauge.share, gauge.bad);
        if tree.mesh_vertices(mesh) != ticks {
            tree.set_mesh(mesh, &ticks);
        }
    }
}

/// One of the page's controls: a slip or a deed by its place, or a line of
/// the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Control {
    Slip(usize),
    Deed(usize),
    Line,
}

fn control(world: &World, widget: WidgetId) -> Option<Control> {
    let key = world.get_resource::<UiTree>()?.key_name(widget)?;
    let (list, row) = key.split_once('/')?;
    match list {
        "slips" => {
            let mut items = page(world)?.items.iter();
            items.position(|on| on.key() == row).map(Control::Slip)
        }
        "deeds" => {
            let mut deeds = page(world)?.card.deeds.iter();
            deeds
                .position(|deed| deed.act.name() == row)
                .map(Control::Deed)
        }
        "gauges" | "rows" => Some(Control::Line),
        _ => None,
    }
}

/// The page's control that holds the focus.
fn held(world: &World) -> Option<Control> {
    control(world, world.get_resource::<UiTree>()?.focused()?)
}

/// Whether each of the card's deeds can be done.
fn can(world: &World) -> impl Iterator<Item = bool> + '_ {
    let deeds = page(world).map(|page| page.card.deeds.iter());
    deeds.into_iter().flatten().map(|deed| deed.price.is_ok())
}

/// The place of the deed that has a key: the second, or an only one that
/// opens the bench. An only one that is done has none, so the key that opened
/// the bench never takes a graft off.
fn second(world: &World) -> Option<usize> {
    let deeds = &page(world)?.card.deeds;
    match &deeds[..] {
        [only] => matches!(only.act, Act::Swap | Act::Replace).then_some(0),
        all => all.len().checked_sub(1),
    }
}

/// The name of the deed at `at`, as the foot says it.
fn deed(world: &World, at: usize) -> String {
    let deed = page(world).and_then(|page| page.card.deeds.get(at));
    deed.map_or_else(String::new, |deed| deed.name.to_lowercase())
}

fn node(tree: &UiTree, root: WidgetId, key: &str) -> Option<WidgetId> {
    tree.find_key(root, UiKey::new(key))
}

/// Puts the card of the slip at `at` on the glass.
fn choose(world: &mut World, at: usize) {
    let on = page(world).and_then(|page| page.items.get(at).copied());
    let card = on.map_or_else(Card::default, |on| card(world, on));
    let now = world.resource::<Time>().real_elapsed();
    let page = world.resource_mut::<Page>();
    (page.at, page.card, page.scan.2) = (at, card, now);
}

/// Picks the slip at `at`; the one on the glass stays.
fn pick(world: &mut World, root: WidgetId, at: usize) {
    if page(world).is_some_and(|page| page.at == at) {
        return;
    }
    choose(world, at);
    screen_build::refresh(world, root);
    let tree = world.resource_mut::<UiTree>();
    if let Some(lines) = node(tree, root, "lines") {
        tree.set_scroll(lines, 0.0);
    }
    come(tree, root);
}

/// Has the column hold `list`, with what `on` is chosen, or the slip nearest
/// to where he stood.
fn turn_to(world: &mut World, root: WidgetId, list: List, on: Option<On>) {
    let items = items(world, list);
    let now = world.resource::<Time>().real_elapsed();
    let page = world.resource_mut::<Page>();
    let at = on.and_then(|on| items.iter().position(|it| *it == on));
    let at = at.unwrap_or_else(|| page.at.min(items.len().saturating_sub(1)));
    (page.list, page.items, page.turned) = (list, items, now);
    choose(world, at);
    screen_build::refresh(world, root);
    say(world, root);
    let tree = world.resource_mut::<UiTree>();
    for key in ["parts", "lines"] {
        if let Some(scrolls) = node(tree, root, key) {
            tree.set_scroll(scrolls, 0.0);
        }
    }
    come(tree, root);
    to_slip(world, root);
}

/// Fades in what the glass holds but its deeds.
fn come(tree: &mut UiTree, root: WidgetId) {
    let words = ["title", "whose", "lines"].map(|key| (key, COMES, AFTER));
    for (key, secs, after) in words.into_iter().chain([("part", PRINTS, 0.0)]) {
        if let Some(it) = node(tree, root, key) {
            let fade = UiTrack::opacity(0.0, 1.0, secs).with_easing(Easing::CubicOut);
            tree.animate(it, fade.with_delay(after));
        }
    }
}

/// The key of the slip on the glass.
fn on_glass(world: &World) -> Option<String> {
    Some(format!("slips/{}", page(world)?.on()?.key()))
}

/// Focuses the slip on the glass.
fn to_slip(world: &mut World, root: WidgetId) {
    let key = on_glass(world);
    let tree = world.resource_mut::<UiTree>();
    if let Some(slip) = key.and_then(|key| node(tree, root, &key)) {
        tree.focus(slip);
    }
}

/// Where the keys go in the glass: its first deed that can be done, else the
/// first of its lines while they scroll.
fn inside(tree: &UiTree, root: WidgetId) -> Option<WidgetId> {
    let [lines, deeds] = stops(tree, root);
    deeds.first().or(lines.first()).copied()
}

/// What the keys may stand on in the glass: its lines while they scroll, its
/// deeds that can be done.
fn stops(tree: &UiTree, root: WidgetId) -> [Vec<WidgetId>; 2] {
    let of = |key: &str| {
        let list = node(tree, root, key).map_or_else(Vec::new, |list| tree.children(list).to_vec());
        list.into_iter().filter(|&it| tree.can_focus(it)).collect()
    };
    [[of("gauges"), of("rows")].concat(), of("deeds")]
}

/// Does the deed at `at` of the card, when it can be done and the list has
/// stood for [`PAUSE`]: one that takes hours closes the page, for the slab to
/// run them.
fn ask(world: &mut World, root: WidgetId, at: usize) {
    let now = world.resource::<Time>().real_elapsed();
    let stands = page(world).filter(|page| now - page.turned >= PAUSE);
    let asked = stands.and_then(|page| {
        let deed = page.card.deeds.get(at)?;
        deed.price
            .is_ok()
            .then_some((page.list, page.on()?, deed.act))
    });
    let Some((list, on, act)) = asked else {
        return;
    };
    let job = match (act, on) {
        (Act::Swap | Act::Replace, On::Part(slot)) => {
            world.resource_mut::<Page>().at = 0;
            return turn_to(world, root, List::Bench(slot), None);
        }
        (Act::BreakUp, On::Graft(uid, slot)) => {
            slab::scrap(world, uid);
            return rest(world, root, list, On::Part(slot));
        }
        (Act::Feed, On::Body(body)) => {
            slab::feed(world, body);
            return rest(world, root, list, On::Part(SLOTS[0].0));
        }
        (Act::GoOn, _) => slab::open(world).map(|open| open.deed.clone()),
        (Act::Mend, On::Part(slot)) => Some(Job::Mend {
            slot: slot.to_owned(),
        }),
        (Act::PutOn, On::Graft(graft, slot)) => Some(Job::Wear {
            slot: slot.to_owned(),
            graft,
        }),
        (Act::TakeOff, On::Nothing(slot)) => Some(Job::TakeOff {
            slot: slot.to_owned(),
        }),
        (Act::Render, On::Body(body)) => Some(Job::Render { body }),
        _ => None,
    };
    if job
        .ok_or(Why::Nothing)
        .and_then(|job| slab::begin(world, job))
        .is_ok()
    {
        shell::pop(world);
    }
}

/// What is left of `list` once one of it went, on the one nearest to where he
/// stood, or with none his parts at `part`. Never on nothing, whose deed is
/// no more of the same.
fn rest(world: &mut World, root: WidgetId, list: List, part: On) {
    let mut left = items(world, list);
    left.retain(|on| !matches!(on, On::Nothing(_)));
    let at = page(world).map_or(0, |page| page.at);
    let near = left.get(at).or(left.last()).copied();
    let list = near.map_or(List::Parts, |_| list);
    turn_to(world, root, list, near.or(Some(part)));
}

/// Back: from the glass to the list, then from the bench or the dead to his
/// parts. False with nowhere to go, which closes the page.
fn back(world: &mut World, root: WidgetId) -> bool {
    if matches!(held(world), Some(Control::Deed(_) | Control::Line)) {
        to_slip(world, root);
        return true;
    }
    let list = page(world).map(|page| page.list);
    match list {
        Some(List::Bench(slot)) => turn_to(world, root, List::Parts, Some(On::Part(slot))),
        Some(List::Dead) => turn_to(world, root, List::Parts, Some(On::Part(SLOTS[0].0))),
        _ => return false,
    }
    true
}

/// What the page's keys and its controls did at this routing.
fn act(world: &mut World, root: WidgetId) {
    if shell::pressed(world, ACTION, false) {
        return shell::pop(world);
    }
    if rail::turn(world, root, BODY) {
        return;
    }
    if shell::pressed(world, SECOND, false) {
        if let Some(at) = second(world) {
            ask(world, root, at);
        }
        return;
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
            Some(Control::Slip(at)) => {
                let picked = page(world).is_some_and(|page| page.at == at);
                pick(world, root, at);
                let tree = world.resource_mut::<UiTree>();
                if let Some(first) = inside(tree, root).filter(|_| picked && accepted && !points) {
                    tree.focus(first);
                }
            }
            Some(Control::Deed(at)) if accepted => return ask(world, root, at),
            _ => {}
        }
    }
}

/// One turn of the page while it may act: what was pressed, then what waits
/// for a layout, the slips' lines, the cords and the print's light, and where
/// each press goes next.
fn turn(world: &mut World, root: WidgetId) {
    act(world, root);
    let slip = on_glass(world);
    let slots: Vec<Option<&str>> = page(world).map_or_else(Vec::new, |page| {
        page.items.iter().map(|on| slot_of(world, *on)).collect()
    });
    let bad: Vec<bool> = page(world).map_or_else(Vec::new, |page| {
        page.items.iter().map(|on| wrong(world, *on)).collect()
    });
    let Some(mut page) = world.remove_resource::<Page>() else {
        return;
    };
    let tree = world.resource_mut::<UiTree>();
    stack(tree, root, &page.items);
    bars(tree, root, &page.card.gauges);
    wire(tree, root, slip.as_deref());
    // The first line's heading and the gauges come back with it.
    let on = tree.focused();
    let lines = node(tree, root, "lines");
    let [first, _] = stops(tree, root);
    if on.is_some()
        && first.first() == on.as_ref()
        && page.on != on
        && let Some(lines) = lines
    {
        tree.set_scroll(lines, 0.0);
    }
    let leaves = leaves(tree, root, &page.items);
    cross(world, &mut page);
    // Each of his parts has its cord; of the bench and the dead the chosen
    // one has, to where it would be.
    let mut ends: [End; 6] = Default::default();
    for (place, slot) in slots.iter().enumerate() {
        let chosen = place == page.at;
        let end = slot.and_then(|slot| SLOTS.iter().position(|(name, _)| *name == slot));
        let Some(end) = end.filter(|_| chosen || page.list == List::Parts) else {
            continue;
        };
        let tone = match (chosen, bad[place]) {
            (true, _) => Tone::Open,
            (false, true) => Tone::Bad,
            (false, false) => Tone::Rest,
        };
        ends[end] = (leaves[place], tone);
    }
    page.cords.hang(world, ends);
    let stale = page.on != on;
    page.on = on;
    world.insert_resource(page);
    if stale {
        // The foot's words.
        screen_build::refresh(world, root);
    }
}

/// Has each slip say what its graft gives beside its name, or under it once the
/// words are past [`STACKS`], and holds its part's name, the button's own words
/// that a file cannot size, to its side of the state and to the state's height.
fn stack(tree: &mut UiTree, root: WidgetId, items: &[On]) {
    let under = tree.text_scale() > STACKS;
    let (way, most) = if under {
        (Direction::Column, None)
    } else {
        (Direction::Row, Some(BONUS))
    };
    // Six spread over the column, with less between them as words grow; fewer
    // stand as far apart from the top.
    let few = items.len() < SLOTS.len();
    let (spread, gap) = if few {
        (Justify::Start, APART)
    } else {
        (Justify::SpaceBetween, CLOSE)
    };
    if let Some(slips) = node(tree, root, "slips")
        && tree
            .layout_style(slips)
            .is_some_and(|style| style.justify_content != spread)
    {
        tree.edit_layout(slips, |style| {
            (style.justify_content, style.gap) = (spread, gap)
        });
    }
    for on in items {
        let slip = node(tree, root, &format!("slips/{}", on.key()));
        let part = slip.and_then(|slip| tree.children(slip).first().copied());
        let second = node(tree, root, &format!("slips/{}/second", on.key()));
        let Some((part, second)) = part.zip(second) else {
            continue;
        };
        let box_of = (Some(PART), Some(LINE * tree.text_scale()));
        if tree
            .layout_style(part)
            .is_some_and(|style| (style.max_width, style.min_height) != box_of)
        {
            tree.edit_layout(part, |style| {
                (style.max_width, style.min_height) = box_of;
            });
        }
        if tree
            .layout_style(second)
            .is_some_and(|style| style.direction == way)
        {
            continue;
        }
        tree.edit_layout(second, |style| style.direction = way);
        if let Some(bonus) = tree.children(second).get(1).copied() {
            tree.edit_layout(bonus, |style| style.max_width = most);
        }
    }
}

/// Where each slip's cord leaves it on the page, as the slips are scrolled;
/// `None` for one out of view.
fn leaves(tree: &UiTree, root: WidgetId, items: &[On]) -> Vec<Option<Vec2>> {
    let box_of = |key: &str| node(tree, root, key).and_then(|it| Some((it, tree.rect(it)?)));
    let (Some((_, page)), Some((parts, view))) = (box_of("page"), box_of("parts")) else {
        return vec![None; items.len()];
    };
    let scrolled = tree.scroll(parts).unwrap_or(0.0);
    let leave = |on: &On| {
        let from = box_of(&format!("slips/{}", on.key())).map(|(slip, rect)| {
            let leant = tree.translation(slip).unwrap_or_default().x;
            Vec2::new(
                rect.max.x - EYELET + leant,
                (rect.min.y + rect.max.y) / 2.0 - scrolled,
            )
        });
        let seen = from.filter(|from| (view.min.y + 6.5..view.max.y - 6.5).contains(&from.y));
        seen.map(|from| from - page.min)
    };
    items.iter().map(leave).collect()
}

/// Moves the line of light over the print.
fn cross(world: &mut World, page: &mut Page) {
    let now = world.resource::<Time>().real_elapsed();
    let tree = world.resource_mut::<UiTree>();
    let Some(mount) = page.scan.0.filter(|mount| tree.contains(*mount)) else {
        return;
    };
    let Some(size) = tree.rect(mount).map(|rect| rect.size()) else {
        return;
    };
    let mesh = *page.scan.1.get_or_insert_with(|| {
        if let Some(print) = tree.parent(mount) {
            tree.set_clip_children(print, true);
        }
        cover(tree, mount)
    });
    let share = ((now - page.scan.2) / CROSSES).clamp(0.0, 1.0) as f32;
    let crosses = share < 1.0;
    if crosses || !tree.mesh_vertices(mesh).is_empty() {
        let light = if crosses {
            light(size, share * share)
        } else {
            Vec::new()
        };
        tree.set_mesh(mesh, &light);
    }
}

/// Sets where a press goes from what he may stand on: up and down the slips,
/// right from any to the glass; and in the glass along its lines, while they
/// scroll, and its deeds, or left to the chosen `slip`.
fn wire(tree: &mut UiTree, root: WidgetId, slip: Option<&str>) {
    let list = |tree: &UiTree, key: &str| {
        node(tree, root, key).map_or_else(Vec::new, |list| tree.children(list).to_vec())
    };
    let scrolls = node(tree, root, "lines").and_then(|lines| tree.scroll_max(lines));
    let scrolls = scrolls.is_some_and(|most| most > 0.5);
    let gauges = list(tree, "gauges")
        .into_iter()
        .map(|row| (row, true))
        .collect::<Vec<_>>();
    // A row of the card's is a heading or a line, its second child.
    let rows = list(tree, "rows").into_iter().map(|row| {
        let line = tree.children(row).get(1).copied();
        (row, line.is_some_and(|line| tree.rect(line).is_some()))
    });
    let rows = rows.collect::<Vec<_>>();
    for (row, line) in gauges.into_iter().chain(rows) {
        if tree.focusable(row) != (scrolls && line) {
            tree.set_focusable(row, scrolls && line);
        }
    }
    let slips = list(tree, "slips");
    let at = slip.and_then(|slip| node(tree, root, slip));
    let into = inside(tree, root);
    let glass = stops(tree, root).concat();
    let mut ways: Vec<(WidgetId, [Option<WidgetId>; 4])> = Vec::new();
    for (of, [left, right]) in [(&slips, [None, into]), (&glass, [at, None])] {
        for (place, it) in of.iter().enumerate() {
            let up = place
                .checked_sub(1)
                .and_then(|place| of.get(place))
                .copied();
            ways.push((*it, [up, of.get(place + 1).copied(), left, right]));
        }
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

/// Writes the three lines under him, their numbers bright.
fn say(world: &mut World, root: WidgetId) {
    let lines = caption(world, page(world).map_or(List::Parts, |page| page.list));
    let tree = world.resource_mut::<UiTree>();
    for (key, pieces) in ["machine", "opinion", "supply"].into_iter().zip(lines) {
        let Some(line) = node(tree, root, key) else {
            continue;
        };
        let spans = pieces.into_iter().map(|(text, number)| {
            let mut span = TextSpan::new(text);
            if number {
                span = span.with_weight(NUMBER.1);
                span.color = Some(NUMBER.0);
            }
            span
        });
        let text = StyledText {
            spans: spans.collect(),
        };
        tree.set_text(line, text);
    }
}

/// The page's state: over gameplay, which holds the clock. It opens where
/// the slab's work was broken off, else on the first part that is wrong, else
/// on his head; or on the dead ([`dead`](Self::dead)). The last Back and
/// [`ACTION`] close it.
#[derive(Default)]
pub struct BodyState {
    screen: Option<ModalScreen>,
    list: List,
}

impl BodyState {
    /// The page opened on the bodies that wait at the slab.
    #[must_use]
    pub fn dead() -> Self {
        Self {
            list: List::Dead,
            ..Self::default()
        }
    }
}

impl GameState for BodyState {
    fn id(&self) -> StateId {
        BODY
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let world = &mut *ctx.world;
        let items = items(world, self.list);
        let first = |is: fn(&World, On) -> bool| items.iter().position(|on| is(world, *on));
        let worst = first(pending).or_else(|| first(wrong));
        world.insert_resource(Page {
            list: self.list,
            items,
            ..Page::default()
        });
        shell::stack(world).own_resource::<Page>();
        choose(world, worst.unwrap_or(0));
        rail::over(world, BODY);
        let root = shell::Menu::build(world, SCREEN).root;
        self.screen = Some(ModalScreen::adopt(world, root, root));
        say(world, root);
        let tree = world.resource_mut::<UiTree>();
        come(tree, root);
        rail::wire(tree, root);
        to_slip(world, root);
    }

    fn on_resume(&mut self, ctx: &mut StateContext) {
        if let Some(screen) = &self.screen {
            to_slip(ctx.world, screen.root);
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
            // As the notebook's: a pop waits for the screens to be idle, so the
            // press that opened it does not close it.
            screen.update(world);
        }
        if shell::idle(world) {
            turn(world, root);
        }
    }
}

/// The parish's name for `slot`, as the tests read it.
#[must_use]
pub fn part_name(world: &World, slot: &str) -> String {
    parish::capital(&word(world, &format!("part.{slot}")))
}
