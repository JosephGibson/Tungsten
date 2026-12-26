//! The Skills page (`tools/ui.md`), over `skills.json`, the notebook's layout:
//! at the left his skills in a group a fuel, by what each burns; on the glass
//! the one he stands on, what it does, what it costs him and what it does with
//! what he is, over his four windows.
//!
//! To stand on a skill or a group, by the keys or a pad, is to pick it; a
//! pointer picks with its click. Right, or accept on what is picked, goes to
//! its window, and accept there sets it, as a pointer's click on the window
//! does; a click on another window picks what stands in that. Nothing is set
//! with a foe in his sight. Back goes from the window to the list, then closes
//! the page.

use tungsten::core::ui::{
    InputDevice, PromptText, UiBindings, UiEvent, UiRouter, UiRow, UiTrack, UiTree, WidgetId,
    screen_build,
};
use tungsten::core::{ActionMap, DataRegistry, Easing, Entity, Schedule, Stage, World, system};
use tungsten::kit::build::explain_stat;
use tungsten::kit::{Ability, Stats};
use tungsten::screens::{self, ModalScreen};
use tungsten::{GameState, StateContext, StateId};

use super::{burns, choose, chosen, cooldown, family, locked, part, slot_of};
use crate::features::annals::word;
use crate::features::hud::windows::{self, Window};
use crate::features::parish::{self, Slot, capital};
use crate::features::rail::list::{Names, along, names_ways, node, parts, set_ways};
use crate::features::{foes, hud, rail, sexton};
use crate::shell;

/// The page's state, and its file by its manifest ID.
pub const SKILLS: StateId = "skills";

/// The action that opens the page over gameplay and closes it.
pub const ACTION: &str = "skills";

/// [`open`]'s name in the schedule.
pub const OPEN: &str = "skills_open";

/// The real seconds the glass's words take to come in, and those before.
const COMES: f32 = 0.22;
const AFTER: f32 = 0.05;

/// The page while it is open: a `World` resource its state owns.
#[derive(Debug, Clone, Default)]
pub struct Page {
    /// The skill on the glass.
    pub at: String,
    names: Names,
    windows: Vec<Window>,
    /// Whether the list has still to bring the skill into view.
    seek: bool,
    /// What held the focus when the file was last read again for it.
    on: Option<WidgetId>,
}

/// Registers the page by its name with what its file reads and adds [`open`]
/// to the frame's update.
pub(super) fn register(schedule: &mut Schedule, world: &mut World) {
    bind(UiBindings::of(world));
    screens::register(world, SKILLS, || Box::new(SkillsState::default()));
    schedule.add(Stage::Update, system(OPEN, open));
}

/// `skills_open`, each frame: opens the page when it is asked for, by its key
/// or its sign.
pub fn open(world: &mut World) {
    if rail::asked(world, SKILLS, ACTION) {
        shell::push(world, SkillsState::default());
    }
}

/// What `skills.json` reads.
fn bind(bindings: &mut UiBindings) {
    bindings
        .rows("skills_groups", group_rows)
        .rows("skills_entries", entry_rows)
        .rows("skills_lines", line_rows)
        .image("skills_print", |world| {
            let part = page(world).and_then(|page| part(world, &page.at));
            format!("ui_print_{}", part.unwrap_or("torso"))
        })
        .text("skills_title", |world| {
            page(world).map_or_else(String::new, |page| capital(&name(world, &page.at)))
        })
        .text("skills_does", |world| {
            let words = parish::data(world).map(|parish| &parish.hud.words);
            let does = page(world).and_then(|page| words?.get(&format!("does.{}", page.at)));
            does.cloned().unwrap_or_default()
        })
        .text("skills_why", |world| word(world, "skills.not"))
        .visible("skills_refused", |world| {
            page(world).is_some_and(|page| !stands(world, &page.at)) && busy(world)
        })
        .visible("skills_more_left", |world| {
            page(world).is_some_and(|page| page.names.more[0])
        })
        .visible("skills_more_right", |world| {
            page(world).is_some_and(|page| page.names.more[1])
        })
        .visible("skills_accepts", |world| {
            let sets = page(world).is_some_and(|page| !stands(world, &page.at));
            sets && !busy(world)
                && matches!(held(world), Some(Control::Skill(_) | Control::Slot(_)))
        })
        .text("skills_accepts", |world| {
            let on = matches!(held(world), Some(Control::Slot(_)));
            word(world, ["skills.to", "skills.set"][usize::from(on)])
        })
        .text("skills_backs", |world| {
            word(
                world,
                ["skills.close", "skills.back"][usize::from(inside(world))],
            )
        });
}

fn page(world: &World) -> Option<&Page> {
    world.get_resource::<Page>()
}

/// The parish's slots.
fn slots(world: &World) -> &[Slot] {
    parish::data(world).map_or(&[], |parish| &parish.skills)
}

/// The parish's name for the skill `name`.
fn name(world: &World, name: &str) -> String {
    let own = parish::data(world).and_then(|parish| {
        let words = &parish.hud.words;
        words.get(&format!("skill.{name}"))
    });
    own.map_or(name, String::as_str).to_owned()
}

/// Whether the skill `name` stands in its slot.
fn stands(world: &World, name: &str) -> bool {
    slot_of(world, name).is_some_and(|slot| chosen(world, slot) == name)
}

/// Whether his hands are full: a foe is in his sight.
fn busy(world: &World) -> bool {
    sexton::entity(world).is_some_and(|sexton| foes::in_sight(world, sexton))
}

/// `slot`'s skills: its first, then the rest by what each burns and by name.
#[must_use]
pub fn listed(world: &World, slot: &Slot) -> Vec<String> {
    let Some(sexton) = sexton::entity(world) else {
        return Vec::new();
    };
    let mut all: Vec<(f64, String)> = family(world, &slot.slot)
        .into_iter()
        .map(|name| (burns(world, sexton, slot, name), name.to_owned()))
        .collect();
    let later = |name: &String| *name != slot.first;
    all.sort_by(|(a, one), (b, other)| {
        let first = later(one).cmp(&later(other));
        first.then(a.total_cmp(b)).then_with(|| one.cmp(other))
    });
    all.into_iter().map(|(_, name)| name).collect()
}

/// `much` of `slot`'s fuel as the page writes it, a sixteenth as `6 %` and
/// three points of flesh as `3`; nothing for the forbidden one's, since his
/// corruption is never a number.
fn much(world: &World, slot: &Slot, much: f64) -> String {
    let whole = sexton::entity(world).and_then(|sexton| {
        let stats = world.get::<Stats>(sexton)?;
        stats.bounds(&slot.fuel).map(|(_, most)| most <= 1.0)
    });
    match (&slot.cap, whole) {
        (Some(_), _) => String::new(),
        (None, Some(true)) => format!("{:.0} %", much * 100.0),
        (None, _) => short(much),
    }
}

/// `value` with as many of two decimals as it has.
fn short(value: f64) -> String {
    let text = format!("{value:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The groups' rows, one a slot: its `name`, its fuel's, its `look`, and
/// `open` over the line that marks the one on the glass.
fn group_rows(world: &World) -> Vec<UiRow> {
    let Some(at) = page(world).and_then(|page| slot_of(world, &page.at)) else {
        return Vec::new();
    };
    let row = |slot: &Slot| {
        let open = slot.slot == at.slot;
        let name = capital(&word(world, &format!("fuel.{}", slot.fuel)));
        let row = UiRow::new(slot.slot.as_str()).with("name", name);
        let look = ["group", "group_open"][usize::from(open)];
        row.with("look", look).flag("open", open)
    };
    slots(world).iter().map(row).collect()
}

/// The open group's skills' rows: `what` each is, `how` much it burns, its
/// slot's key as `when` on the one that stands there, which lies on lit paper.
fn entry_rows(world: &World) -> Vec<UiRow> {
    let (Some(page), Some(sexton)) = (page(world), sexton::entity(world)) else {
        return Vec::new();
    };
    let Some(slot) = slot_of(world, &page.at) else {
        return Vec::new();
    };
    let (fuel, set) = (
        word(world, &format!("fuel.{}", slot.fuel)),
        chosen(world, slot),
    );
    let device = world.resource::<UiRouter>().last_device();
    let mut press = PromptText::new(&format!("{{short:skill_{}}}", slot.slot));
    let key = press.text(world.get_resource::<ActionMap>(), device);
    let row = |skill: String| {
        let much = much(world, slot, burns(world, sexton, slot, &skill));
        let look = match () {
            () if skill == page.at => "entry_open",
            () if skill == set => "entry",
            () => "entry_read",
        };
        let stands = if skill == set { key } else { "" };
        UiRow::new(skill.as_str())
            .with("what", capital(&name(world, &skill)))
            .with("how", format!("{much} {fuel}").trim().to_owned())
            .with("when", stands)
            .with("look", look)
    };
    listed(world, slot).into_iter().map(row).collect()
}

/// The glass's lines for the skill on it: what a use costs and how long the
/// next waits, what a blow of it does, and the part it is done with.
fn line_rows(world: &World) -> Vec<UiRow> {
    let on = page(world).and_then(|page| {
        let slot = slot_of(world, &page.at)?;
        Some((page.at.as_str(), slot, sexton::entity(world)?))
    });
    let Some((skill, slot, sexton)) = on else {
        return Vec::new();
    };
    let line = |key: &str, why: String, much: String, bad: bool| {
        UiRow::new(key)
            .with("what", word(world, &format!("skills.{key}")))
            .with("why", why)
            .with("why_style", ["why", "why_bad"][usize::from(bad)])
            .with("much", much)
    };
    let fuel = word(world, &format!("fuel.{}", slot.fuel));
    let cost = burns(world, sexton, slot, skill);
    let secs = word(world, "skills.secs");
    let waits = format!("{} {secs}", short(waits(world, sexton, skill)));
    let mut lines = vec![
        line("use", fuel, much(world, slot, cost), false),
        line("wait", String::new(), waits, false),
    ];
    if let Some((base, own)) = blow(world, sexton, skill) {
        let by = (own / base - 1.0) * 100.0;
        let why = if by.abs() < 0.5 {
            String::new()
        } else {
            format!("{} {by:+.0} % {}", short(base), word(world, "skills.yours"))
        };
        lines.push(line("blow", why, short(own), false));
    }
    if let Some(part) = part(world, skill) {
        let shut = locked(world, sexton, skill);
        let why = word(world, &format!("part.{part}"));
        lines.push(line("part", why, String::new(), shut));
    }
    lines
}

/// The seconds between two uses of the skill `name` by `sexton`, at the rate
/// his skills come ready by.
fn waits(world: &World, sexton: Entity, name: &str) -> f64 {
    let rate = world
        .get::<Stats>(sexton)
        .and_then(|stats| stats.get(Stats::COOLDOWN_RATE));
    let seconds = cooldown(world, sexton, name);
    f64::from(seconds / rate.unwrap_or(1.0).max(0.01))
}

/// What a blow of the skill `name` does by its make, and in `sexton`'s hands;
/// `None` for one that strikes nobody.
fn blow(world: &World, sexton: Entity, name: &str) -> Option<(f64, f64)> {
    let ability = world.get_resource::<DataRegistry>()?.get::<Ability>(name)?;
    let kinds = ability.skill()?.damage();
    let base: f32 = kinds.map(|(_, [least, most])| 0.5 * (least + most)).sum();
    let dealt = explain_stat(world, sexton, "damage_dealt", Some(name), None)?;
    (base > 0.0).then(|| (f64::from(base), f64::from(base * dealt.stat.value)))
}

/// One of the page's controls: a skill's entry, a group and a window by their
/// slot, and a line of the glass while they scroll.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Control {
    Skill(String),
    Group(String),
    Slot(String),
    Line,
}

/// What `widget` is of the page.
fn control(world: &World, widget: WidgetId) -> Option<Control> {
    page(world)?;
    let key = world.resource::<UiTree>().key_name(widget)?;
    let of = |key: &str| key.to_owned();
    match key.split_once('/')? {
        ("entries", skill) => Some(Control::Skill(of(skill))),
        ("groups", slot) => Some(Control::Group(of(slot))),
        ("skills", window) => Some(Control::Slot(of(window.strip_suffix("/window")?))),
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
    matches!(held(world), Some(Control::Slot(_) | Control::Line))
}

/// Focuses the skill on the glass, in the list.
fn to_list(world: &mut World, root: WidgetId) {
    let at = page(world).map(|page| format!("entries/{}", page.at));
    let tree = world.resource_mut::<UiTree>();
    if let Some(entry) = at.and_then(|at| node(tree, root, &at)) {
        tree.focus(entry);
    }
}

/// The window the skill on the glass goes in.
fn window(world: &World, root: WidgetId) -> Option<WidgetId> {
    let slot = slot_of(world, &page(world)?.at)?;
    let key = format!("skills/{}/window", slot.slot);
    node(world.resource::<UiTree>(), root, &key)
}

/// Puts the skill `name` on the glass; the one there stays.
fn pick(world: &mut World, root: WidgetId, name: &str) {
    let page = world.resource_mut::<Page>();
    if page.at == name {
        return;
    }
    (page.at, page.seek) = (name.to_owned(), true);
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

/// Sets the skill on the glass in its window, and the keys go back to the
/// list; nothing with a foe in his sight.
fn set(world: &mut World, root: WidgetId) {
    let at = world.resource::<Page>().at.clone();
    if choose(world, &at) {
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
    if rail::turn(world, root, SKILLS) {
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
        let at = page(world).map(|page| page.at.clone()).unwrap_or_default();
        let own = |slot: &str| slots(world).iter().find(|it| it.slot == slot);
        match control(world, widget) {
            Some(Control::Skill(skill)) => {
                pick(world, root, &skill);
                let into = window(world, root);
                if let Some(into) = into.filter(|_| skill == at && accepted && !points) {
                    world.resource_mut::<UiTree>().focus(into);
                }
            }
            Some(Control::Group(slot)) => {
                if slot_of(world, &at).is_none_or(|on| on.slot != slot)
                    && let Some(first) = own(&slot).map(|slot| chosen(world, slot))
                {
                    pick(world, root, &first);
                }
            }
            Some(Control::Slot(slot)) if accepted => {
                if slot_of(world, &at).is_some_and(|on| on.slot == slot) {
                    set(world, root);
                } else if let Some(there) = own(&slot).map(|slot| chosen(world, slot)) {
                    pick(world, root, &there);
                    // The keys go on from there, whose window takes them now.
                    to_list(world, root);
                }
            }
            _ => {}
        }
    }
}

/// One turn of the page while it may act: what was pressed, then what waits
/// for a layout, the names on their line and the list's scroll, the windows'
/// lights, and where each press goes next.
fn turn(world: &mut World, root: WidgetId) {
    act(world, root);
    let Some(sexton) = sexton::entity(world) else {
        return;
    };
    let fuels = windows::stands(world, sexton);
    let slot = page(world).and_then(|page| slot_of(world, &page.at));
    let open = slot.and_then(|slot| slots(world).iter().position(|it| it.slot == slot.slot));
    let window = window(world, root);
    let Some(mut page) = world.remove_resource::<Page>() else {
        return;
    };
    let more = page.names.more;
    let tree = world.resource_mut::<UiTree>();
    page.names.fit(tree, root, open);
    windows::stand(tree, root, &fuels, &mut page.windows, 0.0);
    if let Some(entry) = node(tree, root, &format!("entries/{}", page.at)) {
        if page.seek && tree.rect(entry).is_some() {
            tree.scroll_into_view(entry);
            page.seek = false;
        }
        wire(tree, root, open, entry, window);
    }
    let on = tree.focused();
    let stale = page.on != on || page.names.more != more;
    let first = parts(tree, root, "rows").first().copied();
    if let Some(lines) = node(tree, root, "lines").filter(|_| stale && first == on) {
        // What it does stands over the first line, and comes back with it.
        tree.set_scroll(lines, 0.0);
    }
    page.on = on;
    world.insert_resource(page);
    if stale {
        // The foot's words and the chevrons.
        screen_build::refresh(world, root);
    }
}

/// Sets where a press goes from what he may stand on: along the names shown,
/// down from them to `entry`, the one on the glass; from that up and down the
/// list, past its head to the group that is the `open`th, and right to the
/// glass, its lines while they scroll and under them its `window`, the one of
/// the four the keys may stand on.
fn wire(
    tree: &mut UiTree,
    root: WidgetId,
    open: Option<usize>,
    entry: WidgetId,
    window: Option<WidgetId>,
) {
    let (names, list) = (parts(tree, root, "groups"), parts(tree, root, "entries"));
    let open = open.and_then(|open| names.get(open).copied());
    let mut ways = names_ways(tree, names, entry);
    let [above, below] = along(&list, entry);
    let lines = node(tree, root, "lines").and_then(|lines| tree.scroll_max(lines));
    let scrolls = lines.is_some_and(|most| most > 0.5);
    let mut lines = parts(tree, root, "rows");
    for line in &lines {
        if tree.focusable(*line) != scrolls {
            tree.set_focusable(*line, scrolls);
        }
    }
    lines.retain(|_| scrolls);
    let last = lines.last().copied();
    ways.push((
        entry,
        [
            above.or(open),
            below,
            None,
            lines.first().copied().or(window),
        ],
    ));
    for line in &lines {
        let [up, down] = along(&lines, *line);
        ways.push((*line, [up, down.or(window), Some(entry), window]));
    }
    ways.extend(window.map(|window| (window, [last, None, Some(entry), None])));
    for whole in parts(tree, root, "skills") {
        let of = tree.children(whole).first().copied();
        if let Some(of) = of.filter(|&of| tree.focusable(of) != (Some(of) == window)) {
            tree.set_focusable(of, Some(of) == window);
        }
    }
    set_ways(tree, ways);
}

/// The page's state: over gameplay, which holds the clock. It opens on what
/// stands in his first window; Back and [`ACTION`] close it.
#[derive(Default)]
pub struct SkillsState {
    screen: Option<ModalScreen>,
}

impl GameState for SkillsState {
    fn id(&self) -> StateId {
        SKILLS
    }

    fn on_enter(&mut self, ctx: &mut StateContext) {
        let world = &mut *ctx.world;
        let first = slots(world).first().map(|slot| chosen(world, slot));
        world.insert_resource(Page {
            at: first.unwrap_or_default(),
            seek: true,
            windows: vec![Window::default(); slots(world).len()],
            ..Page::default()
        });
        shell::stack(world).own_resource::<Page>();
        rail::over(world, SKILLS);
        let root = shell::Menu::build(world, SKILLS).root;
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
