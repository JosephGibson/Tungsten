//! The notebook (SX37, SX11's panel): what the Sexton knows of what went
//! wrong. The annals hold the truth of a run; an event of theirs reaches
//! him once, by the first of three ways ([`reach`]), and only then has an
//! entry here:
//!
//! - **felt**: the event is his own, his stage, his fuel, his
//!   confrontation, at the event's own time; or it was done to him by
//!   someone he could not see, a witnessing of his own neither told nor
//!   seen, and its row names nobody.
//! - **saw**: a witnessing of his own whose actor he saw, matched to the
//!   event that keeps that act and its time; the engine or the lamps
//!   failing this step, his last look on the engine or a lamp the step
//!   before; or, for an event whose state still stands (the engine silent,
//!   the lamps dark by night, a townsperson at the marks or turned, the
//!   body a death left), his last look saw its subject, checked twice a
//!   game second.
//! - **told**: a meeting begun with him, whose other side tells the oldest
//!   event he has not heard that anyone may tell, or their own whispers,
//!   and is named for it; or a witnessing of his own that was told, which
//!   names no teller.
//!
//! His last look outlives a skip. So what failed as he slept is no failure
//! he saw, and what still stands waits half a second, for a look since.
//!
//! The screen is the state [`NOTEBOOK`], pushed over gameplay by the
//! action [`ACTION`]: one row an entry, oldest first, each dated, sourced
//! and with its causes under it ([`rows`]). The clock stands while it
//! shows, since gameplay holds it under any screen.

pub mod components;

use tungsten::core::save::{Saved, Value};
use tungsten::core::text::TextAlign;
use tungsten::core::ui::{Align, Direction, Sizing, UiTree, WidgetId, widgets};
use tungsten::core::{
    Entity, EventCursor, EventQueue, Position, Schedule, Stage, Time, Vec2, World, system,
};
use tungsten::kit::sim::SimClock;
use tungsten::kit::{Perception, Phase, Tags, Witnessed, ensure_phases, meeting_of};
use tungsten::screens::ModalScreen;
use tungsten::{GameState, Plugin, StateContext, StateId};

pub use components::{Entry, Lying, Notebook};

use crate::features::annals::{self, ActRef, Annals, Cause, Event, How, Kind};
use crate::features::parish::{self, capital, night};
use crate::features::stages::{self, Stages};
use crate::features::{dead, hud, law, sexton, site, spiral};
use crate::game::GAMEPLAY;
use crate::shell;

/// The name a save holds [`Notebook`] under.
pub const SAVED: &str = "notebook";

/// The script probe that reads the notebook.
pub const PROBE: &str = "notebook";

/// The screen's state.
pub const NOTEBOOK: StateId = "notebook";

/// The action that opens the screen over gameplay, and closes it.
pub const ACTION: &str = "notebook";

/// The systems' names in the schedule.
pub const REACH: &str = "notebook_reach";
pub const OPEN: &str = "notebook_open";

/// The parish's words the screen is written in: its heading, the line of
/// an empty one, a day, the three ways with a telling no one is named
/// for, what opens the causes, and the cause of what someone he could not
/// see did to him.
pub const TITLE: &str = "notebook.title";
pub const NONE: &str = "notebook.none";
pub const DAY: &str = "notebook.day";
pub const FELT: &str = "notebook.felt";
pub const SAW: &str = "notebook.saw";
pub const TOLD: &str = "notebook.told";
pub const HEARD: &str = "notebook.heard";
pub const BECAUSE: &str = "notebook.because";
pub const UNSEEN: &str = "notebook.unseen";

/// The game seconds between two looks for what still stands.
const LOOK: f32 = 0.5;

/// How near a body lies to where its death's hit landed, in pixels, to
/// be that death's.
const NEAR: f32 = 24.0;

/// Registers [`Notebook`] as a saved resource and adds [`reach`] to the
/// tick phase, after the systems that record a step's events and the
/// law's hearing of its witnessings, [`open`] to the frame's update and
/// the [`PROBE`] probe.
pub struct NotebookPlugin;

impl Plugin for NotebookPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_saved_resource::<Notebook>(SAVED);
        world.register_event::<Witnessed>();
        let (mut heard, mut since) = (EventCursor::<Witnessed>::new(), 0.0);
        let mut before = Before::default();
        let reach = system(REACH, move |world: &mut World| {
            reach(world, &mut heard, &mut since, &mut before);
        });
        let reach = Phase::Tick.join(reach);
        schedule.add(
            Phase::Tick.stage(),
            reach
                .after(stages::ANSWER)
                .after(spiral::ENACT)
                .after(law::HEAR),
        );
        schedule.add(Stage::Update, system(OPEN, open));
        world.add_script_probe(
            PROBE,
            "The notebook: `{entries, last}`, how many events have reached the Sexton and the newest entry, `{event, at, how, by, line}`: the event's number in the annals, the world time it reached him, `felt`, `saw` or `told`, who told him (`null` where no one is named) and its row as the screen writes it; `null` with none.",
            probe,
        );
    }
}

/// Starts a run's notebook, with its annals: empty. A continue's restore
/// then puts the save's over it.
pub fn begin_run(world: &mut World) {
    world.insert_resource(Notebook::default());
}

/// Keeps where the hit of the death numbered `event` landed, which is
/// where its body is left ([`bodies`]).
pub fn lay(world: &mut World, event: u32, at: Vec2) {
    if let Some(notebook) = world.get_resource_mut::<Notebook>() {
        let (at, body) = (at.to_array(), None);
        notebook.lying.push(Lying { event, at, body });
    }
}

/// `entity`'s save ID.
fn saved(world: &World, entity: Entity) -> Option<u64> {
    world.get::<Saved>(entity).map(|saved| saved.id().0)
}

/// Gives each death its body, at world time `now`: the nearest `remains`
/// no death has yet, within [`NEAR`] of where its hit landed. A death
/// whose body is gone, laid to rest or left with its room, is forgotten
/// here, and so is one a world hour old that never had one: the sight of
/// it is past, and only a telling reaches him.
fn bodies(world: &mut World, now: u64) {
    let Some(notebook) = world.get_resource::<Notebook>() else {
        return;
    };
    if notebook.lying.is_empty() {
        return;
    }
    let mut lying = notebook.lying.clone();
    let remains: Vec<(u64, Vec2)> = world
        .query::<(&Tags, &Saved, &Position)>()
        .filter(|(tags, ..)| tags.has(dead::REMAINS))
        .map(|(_, saved, at)| (saved.id().0, at.0))
        .collect();
    let hour = world.get_resource::<SimClock>().map_or(0, |clock| {
        let calendar = clock.calendar_in_use();
        calendar.day_ms() / u64::from(calendar.hours_per_day().max(1))
    });
    let annals = world.get_resource::<Annals>();
    let mut taken: Vec<u64> = lying.iter().filter_map(|lying| lying.body).collect();
    lying.retain_mut(|lying| {
        if let Some(body) = lying.body {
            return remains.iter().any(|&(id, _)| id == body);
        }
        let fell = Vec2::from_array(lying.at);
        let free = remains.iter().filter(|(id, _)| !taken.contains(id));
        let near = free
            .map(|&(id, at)| (id, at.distance(fell)))
            .filter(|&(_, far)| far <= NEAR)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((id, _)) = near {
            lying.body = Some(id);
            taken.push(id);
            return true;
        }
        let died = annals.and_then(|annals| annals.event(lying.event));
        died.is_some_and(|died| now.saturating_sub(died.at) < hour)
    });
    if notebook.lying != lying {
        world.resource_mut::<Notebook>().lying = lying;
    }
}

/// The events that have not reached him and pass `test`, oldest first:
/// each one's number and its time.
fn unreached(world: &World, test: impl Fn(&Event) -> bool) -> Vec<(u32, u64)> {
    let annals = world.get_resource::<Annals>();
    let events = annals.map_or(&[][..], |annals| &annals.events);
    let open = events.iter();
    let open = open.filter(|event| event.reach.is_none() && test(event));
    open.map(|event| (event.id, event.at)).collect()
}

/// A step as [`reach`] keeps it for the next: its world time, and whether
/// his last look then held the engine and a lamp.
#[derive(Debug, Clone, Copy, Default)]
pub struct Before {
    at: u64,
    engine: bool,
    lamp: bool,
}

/// `notebook_reach`, each step in the tick phase: what reaches the Sexton
/// this step, each event once and by the first way that holds, in the
/// module's order.
pub fn reach(
    world: &mut World,
    heard: &mut EventCursor<Witnessed>,
    since: &mut f32,
    before: &mut Before,
) {
    let witnessed: Vec<Witnessed> = world
        .get_resource::<EventQueue<Witnessed>>()
        .map_or_else(Vec::new, |queue| heard.read(queue).cloned().collect());
    let clock = world.get_resource::<SimClock>();
    let now = clock.filter(|clock| clock.started()).map(SimClock::now);
    let (Some(sexton), Some(now)) = (sexton::entity(world), now) else {
        return;
    };
    // Felt: his own, at the event.
    let him = annals::subject(world, sexton);
    for (event, at) in unreached(world, |event| event.subject == him) {
        annals::reach(world, event, at, How::Felt, None);
    }
    // A witnessing of his own: seen, or told with no teller named.
    for seen in witnessed.iter().filter(|seen| seen.witness == sexton) {
        let act = Some(ActRef {
            id: seen.act.clone(),
            at: seen.world.unwrap_or(now),
        });
        // Two who made one act in one step: the actor's own event first,
        // where the actor is someone a save knows.
        let actor = annals::subject(world, seen.actor);
        let own = unreached(world, |event| {
            event.act == act && actor.id.is_some() && event.subject == actor
        });
        let kept = own
            .first()
            .copied()
            .or_else(|| unreached(world, |event| event.act == act).first().copied());
        if let Some((event, _)) = kept {
            // Neither told nor seen: done to him, by someone he could not see.
            let how = match (seen.told, seen.saw) {
                (true, _) => How::Told,
                (false, true) => How::Saw,
                (false, false) => How::Felt,
            };
            annals::reach(world, event, now, how, None);
        }
    }
    // The engine or the lamps failing as he looked on: his last look held
    // them the step before, while they burned; one of this step's may be by
    // the dark they left. Past more time than a step adds a skip passed, and
    // that look with it: what stands then waits for a later one.
    let last = std::mem::replace(before, looked(world, sexton, now));
    if now.saturating_sub(last.at) > world.resource::<SimClock>().step_ms() {
        *since = 0.0;
    } else {
        let failed = |event: &Event| {
            let burned = match event.kind {
                Kind::Engine => last.engine,
                Kind::Lamps => last.lamp,
                _ => false,
            };
            burned && event.at >= last.at
        };
        for (event, _) in unreached(world, failed) {
            annals::reach(world, event, now, How::Saw, None);
        }
    }
    // What still stands, in his sight.
    *since += world.resource::<Time>().fixed_step();
    if *since >= LOOK {
        *since = 0.0;
        bodies(world, now);
        for (event, _) in unreached(world, |event| stands_seen(world, sexton, event)) {
            annals::reach(world, event, now, How::Saw, None);
        }
    }
    // A meeting begun: its other side tells one thing, once a meeting,
    // kept by save ID so a load inside it tells no second.
    let meeting = meeting_of(world, sexton).filter(|meeting| meeting.started());
    let partner = meeting.map(|meeting| {
        if meeting.host() == sexton {
            meeting.user()
        } else {
            meeting.host()
        }
    });
    let with = partner.map(|partner| saved(world, partner).unwrap_or(u64::MAX));
    let told = world.get_resource::<Notebook>();
    if told.is_some_and(|told| told.meeting != with) {
        world.resource_mut::<Notebook>().meeting = with;
        if let Some(partner) = partner {
            tell(world, partner, now);
        }
    }
}

/// The step at world time `at`, with what `sexton`'s last look held.
fn looked(world: &World, sexton: Entity, at: u64) -> Before {
    let sight = world.get::<Perception>(sexton);
    let tagged = world.query::<(Entity, &Tags)>();
    let seen = tagged.filter(|(it, _)| sight.is_some_and(|sight| sight.sees(*it)));
    let none = Before {
        at,
        ..Before::default()
    };
    seen.fold(none, |held, (_, tags)| Before {
        engine: held.engine || tags.has(parish::MACHINE),
        lamp: held.lamp || tags.has(parish::LAMP),
        ..held
    })
}

/// `partner` tells him the oldest event he has not heard that anyone may
/// tell, or that is their own, at world time `now`. One no save knows has
/// none of their own: every such one reads as the same someone.
fn tell(world: &mut World, partner: Entity, now: u64) {
    let teller = annals::subject(world, partner);
    let told = unreached(world, |event| {
        event.public || (teller.id.is_some() && event.subject == teller)
    });
    if let Some(&(event, _)) = told.first() {
        annals::reach(world, event, now, How::Told, Some(teller.name));
    }
}

/// Whether `event`'s state still stands and `sexton`'s last look saw its
/// subject: the engine while this silence lasts, a lamp while the lamps
/// of this night are dark, a townsperson while they bear the marks, their
/// turned body, a body where the death left it. Nothing else is seen so:
/// whispers show on no one.
fn stands_seen(world: &World, sexton: Entity, event: &Event) -> bool {
    let Some(perception) = world.get::<Perception>(sexton) else {
        return false;
    };
    let sees = |entity: Entity| perception.sees(entity);
    let tagged = |tag: &str| {
        let tagged = world.query::<(Entity, &Tags)>();
        let tagged = tagged.filter(|(_, tags)| tags.has(tag));
        tagged.map(|(entity, _)| entity).collect::<Vec<Entity>>()
    };
    let subject = |entity: &Entity| {
        let saved = saved(world, *entity);
        saved.is_some() && saved == event.subject.id
    };
    match event.kind {
        Kind::Engine => {
            let stages = world.get_resource::<Stages>();
            let silent = stages.and_then(|stages| stages.silent);
            silent.is_some_and(|silent| silent.event == event.id)
                && parish::engine(world).is_some_and(sees)
        }
        Kind::Lamps => {
            let annals = world.get_resource::<Annals>();
            let last = annals.and_then(|annals| annals.of(Kind::Lamps).last());
            last.is_some_and(|last| last.id == event.id)
                && parish::silent(world)
                && night(world)
                && tagged(parish::LAMP).into_iter().any(sees)
        }
        Kind::Stage if event.detail == format!("{}.{}", spiral::CORRUPTION, stages::MARKED) => {
            let marked = tagged(stages::MARKS).into_iter();
            marked.filter(subject).any(sees)
        }
        Kind::Stage if event.detail == format!("{}.{}", spiral::CORRUPTION, stages::TURN) => {
            let turned = tagged(spiral::TURNED).into_iter();
            turned.filter(subject).any(sees)
        }
        Kind::Death => {
            let notebook = world.get_resource::<Notebook>();
            let lying = notebook.and_then(|notebook| {
                let mut lying = notebook.lying.iter();
                lying.find(|lying| lying.event == event.id)
            });
            let Some(body) = lying.and_then(|lying| lying.body) else {
                return false;
            };
            let its = |remains: &Entity| saved(world, *remains) == Some(body);
            tagged(dead::REMAINS).into_iter().filter(its).any(sees)
        }
        _ => false,
    }
}

/// The world time `at` by the run's days and the calendar's clock: its
/// day, from 1, its hour and its minute.
#[must_use]
pub fn dated(world: &World, at: u64) -> (u32, u32, u32) {
    let day = site::day_at(world, at).unwrap_or(0);
    let clock = world.get_resource::<SimClock>();
    let (hour, minute) = clock.map_or((0, 0), |clock| {
        let time = clock.calendar_in_use().read(at);
        (time.whole_hour(), time.minute())
    });
    (day, hour, minute)
}

/// The world time `at` as the screen dates it: `Day 4, 01:10` at a row's
/// `head`, `day 4 08:20` inside it.
fn when(world: &World, at: u64, head: bool) -> String {
    let (day, hour, minute) = dated(world, at);
    let word = annals::word(world, DAY);
    if head {
        format!("{} {day}, {hour:02}:{minute:02}", capital(&word))
    } else {
        format!("{word} {day} {hour:02}:{minute:02}")
    }
}

/// A cause as the screen writes it: its word, a whole count before it,
/// `2 stokers short`; a rate or a delta's size is left to the truth log.
fn cause(cause: &Cause) -> String {
    match cause.amount {
        Some(count) if count >= 1.0 && count.fract() == 0.0 => format!("{count} {}", cause.word),
        _ => cause.word.clone(),
    }
}

/// One entry as the screen writes it: the event dated, what happened and
/// how it reached him, as `Day 4, 01:10 · The engine fell silent · told
/// by Berta Holt, day 4 08:20`, and under it its causes, as `because:
/// its tallow burned out · 2 stokers short`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub line: String,
    pub because: String,
}

/// The notebook's rows, oldest entry first.
#[must_use]
pub fn rows(world: &World) -> Vec<Row> {
    let notebook = world.get_resource::<Notebook>();
    let annals = world.get_resource::<Annals>();
    let (Some(notebook), Some(annals)) = (notebook, annals) else {
        return Vec::new();
    };
    let entries = notebook.entries.iter();
    let rows = entries.filter_map(|entry| Some(row(world, annals.event(entry.event)?, entry)));
    rows.collect()
}

/// Whether `entry` is of what someone he could not see did to him. By his
/// save ID: the parish's word for him may have changed since.
fn unseen(world: &World, event: &Event, entry: &Entry) -> bool {
    let him = sexton::entity(world).map(|sexton| annals::subject(world, sexton));
    entry.how == How::Felt && him.is_some_and(|him| him.id != event.subject.id)
}

/// What happened, as `The engine fell silent`.
fn what(world: &World, event: &Event, entry: &Entry) -> String {
    let did = annals::word(world, &format!("event.{}", event.detail));
    let name = match unseen(world, event, entry) {
        true => annals::word(world, annals::SOMEONE),
        false => event.subject.name.clone(),
    };
    capital(&format!("{name} {did}"))
}

/// How it reached him, as `seen` or `told by Berta Holt`.
fn way(world: &World, entry: &Entry) -> String {
    match (entry.how, &entry.by) {
        (How::Felt, _) => annals::word(world, FELT),
        (How::Saw, _) => annals::word(world, SAW),
        (How::Told, Some(by)) => format!("{} {by}", annals::word(world, TOLD)),
        (How::Told, None) => annals::word(world, HEARD),
    }
}

/// The newest entry as the HUD says it: what happened, and how it reached
/// him.
#[must_use]
pub fn news(world: &World) -> Option<(String, String)> {
    let entry = world.get_resource::<Notebook>()?.entries.last()?;
    let event = world.get_resource::<Annals>()?.event(entry.event)?;
    Some((what(world, event, entry), way(world, entry)))
}

fn row(world: &World, event: &Event, entry: &Entry) -> Row {
    let (what, mut how) = (what(world, event, entry), way(world, entry));
    if entry.how != How::Felt {
        how = format!("{how}, {}", when(world, entry.at, false));
    }
    let causes: Vec<String> = match unseen(world, event, entry) {
        true => vec![annals::word(world, UNSEEN)],
        false => event.causes.iter().map(cause).collect(),
    };
    let because = annals::word(world, BECAUSE);
    Row {
        line: format!("{} · {what} · {how}", when(world, event.at, true)),
        because: format!("{because} {}", causes.join(" · ")),
    }
}

/// `notebook_open`, each frame: [`ACTION`] pressed, or the HUD's sign, with
/// gameplay on top, no screen change running and no cutscene playing opens
/// the screen.
pub fn open(world: &mut World) {
    let open = shell::idle(world) && shell::top(world) == Some(GAMEPLAY);
    let cutscene = tungsten::kit::cutscene::running(world).is_some();
    let asked = shell::pressed(world, ACTION, true) || hud::asked(world);
    if open && !cutscene && asked {
        shell::push(world, NotebookState::default());
    }
}

/// The notebook's screen: a card over gameplay, a heading, a row an entry
/// and Back. Each row is a button, so keys and a pad scroll the card by
/// focus; it opens on the newest. Back, Cancel and [`ACTION`] close it.
#[derive(Default)]
pub struct NotebookState {
    screen: Option<ModalScreen>,
}

/// One entry's row on `card`: a button as wide as the card, its line over
/// its causes, both from the start and wrapping.
fn entry(tree: &mut UiTree, card: WidgetId, row: &Row) -> WidgetId {
    let button = widgets::button(tree, card, &row.line);
    let tokens = tree.theme().tokens.clone();
    let mut style = tree.layout_style(button).cloned().unwrap_or_default();
    (style.width, style.direction) = (Sizing::Fill, Direction::Column);
    (style.align_items, style.gap) = (Align::Stretch, tokens.spacing.xs);
    tree.set_layout_style(button, style);
    let line = tree.children(button)[0];
    widgets::restyle(tree, line, |text| text.align = Some(TextAlign::Start));
    let because = widgets::small(tree, button, &row.because);
    widgets::restyle(tree, because, |text| {
        text.align = Some(TextAlign::Start);
        text.color = Some(tokens.colors.text_muted);
    });
    button
}

impl GameState for NotebookState {
    fn id(&self) -> StateId {
        NOTEBOOK
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        hud::opened(ctx.world);
        let rows = rows(ctx.world);
        let title = annals::word(ctx.world, TITLE);
        let none = annals::word(ctx.world, NONE);
        let tree = ctx.world.resource_mut::<UiTree>();
        let width = widgets::size(tree, "wide_width");
        let (root, card) = widgets::screen(tree, width);
        widgets::heading(tree, card, &title, false);
        if rows.is_empty() {
            widgets::note(tree, card, &none);
        }
        let entries: Vec<WidgetId> = rows.iter().map(|row| entry(tree, card, row)).collect();
        let back = widgets::button(tree, card, "Back");
        tree.set_key(back, "back");
        // The newest, at the card's end: the offset follows the end from
        // the first layout, which a focus alone would not move.
        widgets::focus_first(tree, entries.last().copied().into_iter().chain([back]));
        tree.set_scroll(card, f32::INFINITY);
        self.screen = Some(ModalScreen::adopt(ctx.world, root, card));
    }

    fn on_exit(&mut self, _ctx: &mut StateContext) {}

    fn update(&mut self, world: &mut World) {
        let Some(screen) = self.screen.as_mut() else {
            return;
        };
        // Its Cancel and its Back pop it there; the action here, which a
        // pop takes only once the screens are idle, so the press that
        // opened it does not close it.
        screen.update(world);
        if shell::pressed(world, ACTION, false) {
            shell::pop(world);
        }
    }
}

/// The [`PROBE`] probe's value: `{entries, last}`.
///
/// # Errors
///
/// None; a World with no run reads none.
pub fn probe(world: &World, _: &Value) -> Result<Value, String> {
    let none = Notebook::default();
    let notebook = world.get_resource::<Notebook>().unwrap_or(&none);
    let rows = rows(world);
    let last = notebook
        .entries
        .last()
        .zip(rows.last())
        .map(|(entry, row)| {
            let by = entry.by.clone().map_or(Value::Null, Value::from);
            Value::from_iter([
                ("event", Value::from(entry.event)),
                ("at", Value::from(entry.at)),
                ("how", Value::from(entry.how.name())),
                ("by", by),
                ("line", Value::from(row.line.clone())),
            ])
        });
    Ok([
        ("entries", Value::from(notebook.entries.len())),
        ("last", last.unwrap_or(Value::Null)),
    ]
    .into_iter()
    .collect())
}
