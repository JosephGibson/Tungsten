//! The HUD (SX52's share), as `tools/ui.md` has it in the world. What is well
//! is not there: the pages' signs stand down the left edge, the first of them
//! his health, and the hour at the top right; under it hangs what is wrong
//! with him ([`marks`]), at the foot come the windows of his skills, lit as
//! high as their fuels, with his health in beads over them ([`windows`]) while
//! there is a use for them, beside the notebook's sign what he has just
//! learned, by a thing in his reach what a press would do ([`prompt`]), over
//! whoever is struck by how much, with the health of the foe he struck last
//! ([`struck`]), and over each one he sees with an eye on him that eye.
//!
//! Its three files, [`SCREEN`], [`PROMPT`] and [`FOE`], hold what it is made
//! of, and the bindings [`HudPlugin`] registers what they read, [`EVERY`] so
//! many game seconds or at once on [`refresh`]; what moves between two reads,
//! a light, a shake, a part that comes and goes, [`update`] moves each frame
//! by the game clock. Its roots are gameplay's, drawn and frozen under a
//! pause but for the prompt. The signs alone take the pointer, and none the
//! focus, so a click over the rest still walks him.

pub mod marks;
pub mod prompt;
pub mod showing;
pub mod struck;
pub mod systems;
pub mod windows;

use tungsten::core::ui::{
    InputDevice, LayoutStyle, UiBindings, UiKey, UiLayer, UiRouter, UiRow, UiTree, Visibility,
    WidgetId, screen_build,
};
use tungsten::core::{
    Entity, EventCursor, InputState, ScaleFactor, Schedule, Stage, Time, Vec2, World, system,
};
use tungsten::kit::sim::{SimClock, settle};
use tungsten::kit::{Damaged, Health};
use tungsten::{Plugin, RootCover, StateStack};

use crate::features::harm::LastHarm;
use crate::features::law::eye::EYE;
use crate::features::notebook::{self, Notebook, dated};
use crate::features::parish::{self, Grade};
use crate::features::skills::Refusal;
use crate::features::{foes, sexton};
use crate::game::GAMEPLAY;
use crate::shell;

use marks::Mark;
use prompt::Offer;
use showing::{Showing, Turns};
use windows::Window;

/// [`update`]'s name in the schedule.
pub const UPDATE: &str = "hud_update";

/// Its files, by their manifest IDs.
pub const SCREEN: &str = "hud";
pub const PROMPT: &str = "prompt";
pub const FOE: &str = "foe";

/// The game seconds between two reads of what the files show.
pub const EVERY: f32 = 0.1;

/// The game seconds the windows stay after what brought them, a mark's words
/// in its turn after it came or worsened and after the pointer left it, and
/// news.
pub const STAYS: f64 = 4.0;
pub const SAID: f64 = 3.6;
const HELD: f64 = 0.1;
pub const NEWS: f64 = 5.0;

/// The pages' signs, by their pages' names.
pub const SIGNS: [&str; 5] = ["body", "skills", "notebook", "map", "law"];

/// How far off the window's edges the HUD stands, in UI units.
const EDGE: f32 = 12.0;

/// How high the heart's light is when he is whole, in UI units.
const HEART: f32 = 38.0;

/// The HUD while gameplay runs: a `World` resource gameplay owns.
#[derive(Debug, Clone, PartialEq)]
pub struct Hud {
    /// Its root and the prompt's.
    pub root: WidgetId,
    pub prompt: WidgetId,
    /// What is wrong with him, as last read.
    pub marks: Vec<Mark>,
    /// What a press would do, as last read.
    pub offer: Option<Offer>,
    /// A window a skill, in the parish's order.
    pub windows: Vec<Window>,
    /// What the pointer is over, by its name: a sign's page, a mark's stat or
    /// a skill's slot.
    over: Option<String>,
    /// When the foot and the news show, whose turn it is of the marks to say
    /// their words, and the one that does.
    foot: Showing,
    news: Showing,
    turns: Turns,
    speaks: Option<String>,
    /// What the last blows show: their numbers, the foe he struck last, the
    /// root of its bars and when they show.
    numbers: Vec<struck::Number>,
    pub foe: Option<Entity>,
    pub bar: WidgetId,
    bars: Showing,
    /// The eyes that stand over people, or wait to.
    pub eyes: Vec<marks::Eye>,
    /// How many entries the notebook held at the last look.
    known: usize,
    /// When the harm and the refusal it last showed were.
    harmed: Option<f64>,
    refused: Option<f64>,
    /// The game seconds since the files were refreshed; none before the
    /// first.
    since: f32,
}

/// Registers what the two files read and adds [`update`] to the frame's
/// update.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        bind(UiBindings::of(world));
        let mut heard = EventCursor::default();
        let update = system(UPDATE, move |world: &mut World| update(world, &mut heard));
        schedule.add(Stage::Update, update);
    }
}

/// What `hud.json`, `prompt.json` and `foe.json` read.
fn bind(bindings: &mut UiBindings) {
    bindings
        .text("hud_day", day)
        .text("hud_time", |world| {
            let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
            let (_, hour, minute) = dated(world, now);
            format!("{hour:02}:{minute:02}")
        })
        .image("hud_heart", |world| {
            let health = sexton::entity(world).and_then(|sexton| world.get::<Health>(sexton));
            let low = health.is_some_and(|health| windows::low(world, health));
            ["ui_sign_body", "ui_sign_body_low"][usize::from(low)].to_owned()
        })
        .image("hud_skills", |world| sign(world, "skills", "_rest"))
        .image("hud_notebook", |world| {
            let unread = notebook::unread(world);
            sign(world, "notebook", ["_rest", ""][usize::from(unread)])
        })
        .image("hud_map", |world| sign(world, "map", "_shut"))
        .image("hud_law", |world| sign(world, "law", "_rest"))
        .text("hud_news", |world| {
            notebook::news(world).map_or_else(String::new, |(what, _)| what)
        })
        .text("hud_news_how", |world| {
            notebook::news(world).map_or_else(String::new, |(_, how)| how)
        })
        .rows("hud_marks", mark_rows)
        .text("hud_said", |world| {
            said(world).map_or_else(String::new, |mark| mark.words.clone())
        })
        .look("hud_said_look", |world| {
            let grade = said(world).map_or(Grade::Noted, |mark| mark.grade);
            format!("said_{}", grade.name())
        })
        .rows("hud_beads", windows::beads)
        .rows("hud_skills", windows::rows)
        .rows("hud_foe", struck::bars)
        .text("hud_line", windows::line)
        .style("hud_line_style", windows::line_style)
        .look("prompt_look", prompt::look)
        .visible("prompt_keyed", prompt::keyed)
        .visible("prompt_can", prompt::can)
        .visible("prompt_priced", prompt::priced)
        .text("prompt_deed", prompt::deed)
        .text("prompt_price", prompt::price_or_why);
}

/// The day and whether it is night: `fourth night`.
fn day(world: &World) -> String {
    let Some(words) = parish::data(world).map(|parish| &parish.hud) else {
        return String::new();
    };
    let now = world.get_resource::<SimClock>().map_or(0, SimClock::now);
    let (day, ..) = dated(world, now);
    let half = words.word(["day", "night"][usize::from(parish::night(world))]);
    let named = (day as usize)
        .checked_sub(1)
        .and_then(|day| words.days.get(day));
    named.map_or_else(
        || format!("{} {day}, {half}", words.word("day")),
        |named| format!("{named} {half}"),
    )
}

/// The picture of `page`'s sign: its own under the pointer, else as `rest`
/// has it.
fn sign(world: &World, page: &str, rest: &str) -> String {
    let hud = world.get_resource::<Hud>();
    let under = hud.is_some_and(|hud| hud.over.as_deref() == Some(page));
    format!("ui_sign_{page}{}", if under { "" } else { rest })
}

/// The mark whose words stand beside it.
fn said(world: &World) -> Option<&Mark> {
    let hud = world.get_resource::<Hud>()?;
    let stat = hud.speaks.as_ref()?;
    hud.marks.iter().find(|mark| mark.stat == *stat)
}

/// The marks' rows: `tile` names the look of its tile and `sign` its picture.
fn mark_rows(world: &World) -> Vec<UiRow> {
    let marks = world.get_resource::<Hud>().map(|hud| hud.marks.iter());
    let row = |mark: &Mark| {
        let grade = mark.grade.name();
        UiRow::new(mark.stat.as_str())
            .with("tile", format!("mark_{grade}"))
            .with("sign", format!("ui_sign_{}_{grade}", mark.sign))
    };
    marks.into_iter().flatten().map(row).collect()
}

/// Has the next [`update`] read everything again, whatever the time since the
/// last: for a change a player should see at once.
pub fn refresh(world: &mut World) {
    if let Some(hud) = world.get_resource_mut::<Hud>() {
        hud.since = EVERY;
    }
}

/// The skill in `slot` ran: its window's frame flashes, over a refusal's
/// red, and the foot comes.
pub fn used(world: &mut World, slot: &str) {
    let now = world.get_resource::<Time>().map_or(0.0, Time::elapsed);
    let skills = parish::data(world).map(|parish| parish.skills.iter());
    let at = skills.and_then(|mut skills| skills.position(|skill| skill.slot == slot));
    let Some(hud) = world.get_resource_mut::<Hud>() else {
        return;
    };
    if let Some(window) = at.and_then(|at| hud.windows.get_mut(at)) {
        (window.used, window.refused) = (now, f64::NEG_INFINITY);
    }
    hud.foot.show(now, STAYS);
}

/// Whether he pressed the sign of the page `name` at this routing.
#[must_use]
pub fn asked(world: &World, name: &str) -> bool {
    let root = world.get_resource::<Hud>().map(|hud| hud.root);
    let pressed = root.and_then(|root| shell::activated(world, root));
    pressed.is_some_and(|(_, key)| key == UiKey::new(&format!("sign_{name}")))
}

/// He has the notebook open: its news is no longer that, and its sign is read
/// again.
pub fn opened(world: &mut World) {
    if let Some(hud) = world.get_resource_mut::<Hud>() {
        (hud.news, hud.since) = (Showing::default(), EVERY);
    }
}

/// Builds the HUD for the run that starts, from its two files, and gives its
/// roots and itself to the state entering, gameplay. Its first read waits for
/// the clock's first step.
pub fn build(world: &mut World) {
    // Under the HUD's own parts.
    let eyes = marks::eyes(world);
    let [root, prompt, bar] = [SCREEN, PROMPT, FOE].map(|file| {
        let built = screen_build::build(world, file).map(|built| built.root);
        built.unwrap_or_else(|| {
            let tree = world.resource_mut::<UiTree>();
            tree.add_root(UiLayer::Game, LayoutStyle::column())
        })
    });
    let skills = parish::data(world).map_or(0, |parish| parish.skills.len());
    let known = entries(world);
    world.insert_resource(Hud {
        root,
        prompt,
        marks: Vec::new(),
        offer: None,
        windows: vec![Window::default(); skills],
        over: None,
        foot: Showing::default(),
        news: Showing::default(),
        turns: Turns::default(),
        speaks: None,
        numbers: Vec::new(),
        foe: None,
        bar,
        bars: Showing::default(),
        eyes,
        known,
        harmed: world.get_resource::<LastHarm>().map(|harm| harm.at),
        refused: None,
        since: f32::INFINITY,
    });
    let hud = world.resource::<Hud>().clone();
    dress(world.resource_mut::<UiTree>(), &hud, false);
    shell::enter(world, root);
    let stack = world.resource_mut::<StateStack>();
    stack.own_root(prompt, RootCover::Hide);
    stack.own_root(bar, RootCover::Hide);
    for eye in &hud.eyes {
        stack.own_root(eye.root, RootCover::Hide);
    }
    stack.own_resource::<Hud>();
}

/// How many entries the notebook holds.
fn entries(world: &World) -> usize {
    let notebook = world.get_resource::<Notebook>();
    notebook.map_or(0, |notebook| notebook.entries.len())
}

/// `hud_update`, each frame while a run lives: looks for what brings a part of
/// the HUD, reads the files' bindings again when that is due, a frame later
/// while the sim has a change of his still to read, and moves what moves. He
/// has none once he is dead.
pub fn update(world: &mut World, heard: &mut EventCursor<Damaged>) {
    let clock = world.get_resource::<SimClock>();
    let started = clock.is_some_and(SimClock::started);
    let Some(sexton) = sexton::entity(world).filter(|_| started) else {
        return;
    };
    let Some(mut hud) = world.remove_resource::<Hud>() else {
        return;
    };
    struck::hear(world, &mut hud, heard, sexton);
    if hud.since >= EVERY {
        // What a sprint's step has just changed is read now, not once it
        // rests.
        settle(world, sexton);
    }
    let due = look(world, &mut hud, sexton);
    let (root, prompt, bar) = (hud.root, hud.prompt, hud.bar);
    // Back before the files read it.
    world.insert_resource(hud);
    if due {
        screen_build::refresh(world, root);
        screen_build::refresh(world, prompt);
        screen_build::refresh(world, bar);
    }
    let Some(mut hud) = world.remove_resource::<Hud>() else {
        return;
    };
    let struck = hud.harmed.unwrap_or(f64::NEG_INFINITY);
    windows::play(world, &mut hud, sexton, struck);
    play(world, &hud, sexton);
    struck::play(world, &hud);
    marks::play(world, &hud);
    world.insert_resource(hud);
}

/// What brings a part of the HUD this frame, and whether the files are to
/// read again.
fn look(world: &World, hud: &mut Hud, sexton: Entity) -> bool {
    let time = world.resource::<Time>();
    let now = time.elapsed();
    hud.since += time.game_delta();
    let harmed = world.get_resource::<LastHarm>().map(|harm| harm.at);
    if harmed > hud.harmed {
        hud.harmed = harmed;
        hud.foot.show(now, STAYS);
    }
    let refusal = world.get_resource::<Refusal>();
    if let Some(refusal) = refusal.filter(|refusal| Some(refusal.at) > hud.refused) {
        hud.refused = Some(refusal.at);
        hud.foot.show(now, STAYS);
        let skills = parish::data(world).map(|parish| parish.skills.iter());
        for (skill, window) in skills.into_iter().flatten().zip(&mut hud.windows) {
            if skill.fuel == refusal.fuel {
                window.refused = refusal.at;
            }
        }
    }
    let known = entries(world);
    if known > hud.known {
        hud.news.show(now, NEWS);
    }
    hud.known = known;
    let over = pointed(world, hud);
    if let Some(over) = &over {
        if hud.marks.iter().any(|mark| mark.stat == *over) {
            hud.turns.point(over, now, HELD);
        } else if !SIGNS.contains(&over.as_str()) {
            hud.foot.show(now, STAYS);
        }
    }
    let turn = |hud: &mut Hud| {
        let hangs = |who: &str| hud.marks.iter().any(|mark| mark.stat == who);
        hud.turns.pass(now, SAID, hangs);
        hud.turns.speaks(now).map(|(who, _)| who.to_owned())
    };
    let speaks = turn(hud);
    let first = hud.since == f32::INFINITY;
    if hud.over == over && hud.speaks == speaks && hud.since < EVERY {
        return false;
    }
    (hud.over, hud.speaks) = (over, speaks);
    if foes::in_sight(world, sexton) {
        hud.foot.show(now, STAYS);
    }
    hud.offer = prompt::offer(world, sexton);
    marks::look(world, hud, sexton);
    if let Some(marks) = marks::read(world, sexton) {
        // The law's eye goes on and off all day: it speaks of an offence
        // alone, again when that changes, and no longer than it stands.
        let calls = |mark: &&Mark| mark.stat != EYE || mark.grade == Grade::Once;
        for mark in marks.iter().filter(calls) {
            let was = hud.marks.iter().find(|was| was.stat == mark.stat);
            let news = |was: &Mark| mark.stat == EYE && was.words != mark.words;
            if !first && was.is_none_or(|was| was.grade < mark.grade || news(was)) {
                hud.turns.add(&mark.stat, now, SAID);
            }
        }
        let red = |marks: &[Mark]| marks.iter().any(|mark| mark.stat == EYE && calls(&mark));
        if red(&hud.marks) && !red(&marks) {
            hud.turns.pass(now, SAID, |who| who != EYE);
        }
        (hud.marks, hud.since) = (marks, 0.0);
        hud.speaks = turn(hud);
    }
    true
}

/// What of the HUD the pointer is over while he plays, by its name; the keys
/// may drive him meanwhile, since the mouse aims the gun.
fn pointed(world: &World, hud: &Hud) -> Option<String> {
    let pad = world.resource::<UiRouter>().last_device() == InputDevice::Gamepad;
    if pad || shell::top(world) != Some(GAMEPLAY) {
        return None;
    }
    let (x, y) = world.resource::<InputState>().cursor_position()?;
    let at = Vec2::new(x, y) / world.resource::<ScaleFactor>().get();
    let tree = world.resource::<UiTree>();
    let under = |key: &str| {
        let node = tree.find_key(hud.root, UiKey::new(key));
        let rect = node.and_then(|node| tree.rect(node));
        rect.is_some_and(|rect| at.cmpge(rect.min).all() && at.cmplt(rect.max).all())
    };
    let sign = SIGNS.iter().find(|page| under(&format!("sign_{page}")));
    let stats = hud.marks.iter().map(|mark| &mark.stat);
    let mark = || {
        stats
            .clone()
            .find(|stat| under(&format!("marks/{stat}/tile")))
    };
    let skills = parish::data(world).map(|parish| parish.skills.iter());
    let mut slots = skills.into_iter().flatten().map(|skill| &skill.slot);
    let sign = sign.map(|page| (*page).to_owned());
    sign.or_else(|| mark().cloned()).or_else(|| {
        slots
            .find(|slot| under(&format!("skills/{slot}/window")))
            .cloned()
    })
}

/// Moves the parts of the HUD that come and go, the heart's light and the
/// prompt with its thing.
fn play(world: &mut World, hud: &Hud, sexton: Entity) {
    let now = world.resource::<Time>().elapsed();
    let health = world.get::<Health>(sexton);
    let share = health.map_or(0.0, |health| health.current() / health.max().max(1.0));
    let dead = health.is_some_and(Health::is_dead);
    let tree = world.resource::<UiTree>();
    let high = tree.rect(hud.prompt).map_or(0.0, |rect| rect.height());
    let offer = hud.offer.as_ref();
    let place = offer.and_then(|offer| prompt::place(world, offer.on, high));
    let tree = world.resource_mut::<UiTree>();
    dress(tree, hud, dead);
    let find = |tree: &UiTree, key: &str| tree.find_key(hud.root, UiKey::new(key));
    if let Some(heart) = find(tree, "heart") {
        clip(tree, heart, 2.0 + (1.0 - share.clamp(0.0, 1.0)) * HEART);
    }
    let foot = find(tree, "foot");
    come(tree, foot, hud.foot.share(now), Vec2::new(0.0, 10.0));
    // The sign's own name stands in the news' place under the pointer.
    let named = hud.over.as_deref() == Some("notebook");
    let (news, share) = (find(tree, "news"), hud.news.share(now));
    come(
        tree,
        news,
        if named { 0.0 } else { share },
        Vec2::new(-8.0, 0.0),
    );
    // The words of the mark that speaks, their middle at its tile's.
    let (speaks, share) = hud.turns.speaks(now).unwrap_or_default();
    let (words, tile) = (
        find(tree, "said"),
        find(tree, &format!("marks/{speaks}/tile")),
    );
    come(tree, words, share, Vec2::new(6.0, 0.0));
    let rects = [words, tile].map(|node| node.and_then(|node| tree.rect(node)));
    if let ([Some(at), Some(tile)], Some(words)) = (rects, words) {
        let least = hud_edge(tree, hud.root) - at.height();
        let middle = 0.5 * (tile.min.y + tile.max.y);
        let top = (middle - 0.5 * at.height()).min(least).max(EDGE);
        let from = tree.translation(words).unwrap_or(Vec2::ZERO);
        tree.set_translation(words, Vec2::new(from.x, top - at.min.y));
    }
    if let Some((point, offset)) = place {
        tree.anchor_to_world(hud.prompt, point, offset);
    }
}

/// How far down the HUD's parts may stand, [`EDGE`] short of its foot.
fn hud_edge(tree: &UiTree, root: WidgetId) -> f32 {
    tree.rect(root)
        .map_or(f32::INFINITY, |rect| rect.max.y - EDGE)
}

/// Sets on the nodes what the files cannot say: the signs alone take the
/// pointer and none the focus, a sign's name and its key show beside it under
/// the pointer, the prompt while there is a deed, and nothing once he is
/// `dead`.
fn dress(tree: &mut UiTree, hud: &Hud, dead: bool) {
    let signs = SIGNS.map(|page| {
        let sign = tree.find_key(hud.root, UiKey::new(&format!("sign_{page}")));
        (page, sign)
    });
    for root in [hud.root, hud.prompt, hud.bar] {
        let mut left = vec![root];
        while let Some(id) = left.pop() {
            left.extend(tree.children(id));
            let sign = signs.iter().any(|(_, sign)| *sign == Some(id));
            tree.set_hit_testable(id, sign);
            if tree.focusable(id) {
                tree.set_focusable(id, false);
            }
        }
    }
    let shown = |on: bool| [Visibility::Hidden, Visibility::Visible][usize::from(on)];
    for (page, sign) in signs {
        // The caption only names the button.
        if let Some(caption) = sign.and_then(|sign| tree.children(sign).first().copied()) {
            tree.set_visibility(caption, Visibility::Hidden);
        }
        for part in ["name", "key"] {
            if let Some(id) = tree.find_key(hud.root, UiKey::new(&format!("{part}_{page}"))) {
                tree.set_visibility(id, shown(hud.over.as_deref() == Some(page)));
            }
        }
    }
    if let Some(offer) = tree.find_key(hud.prompt, UiKey::new("offer")) {
        tree.set_visibility(offer, shown(hud.offer.is_some()));
    }
    tree.set_visibility(hud.root, shown(!dead));
}

/// Shows `node` as far as `share` says, 1 in its place, on its way `from` that
/// far from it, and hidden at 0, where it keeps its box.
fn come(tree: &mut UiTree, node: Option<WidgetId>, share: f32, from: Vec2) {
    let Some(node) = node else {
        return;
    };
    let eased = 1.0 - (1.0 - share) * (1.0 - share);
    tree.set_opacity(node, eased);
    tree.set_translation(node, from * (1.0 - eased));
    let shown = [Visibility::Hidden, Visibility::Visible][usize::from(share > 0.0)];
    tree.set_visibility(node, shown);
}

/// Cuts what is in `node` off `down` units from its top: the node moves down
/// and what is in it back up, so its picture stands and its light falls.
fn clip(tree: &mut UiTree, node: WidgetId, down: f32) {
    tree.set_clip_children(node, true);
    tree.set_translation(node, Vec2::new(0.0, down));
    for child in tree.children(node).to_vec() {
        tree.set_translation(child, Vec2::new(0.0, -down));
    }
}
