//! What brought about the entry on the glass, as a window's tracery (the
//! causes of `tools/ui.md`): it stands on what happened, and what brought
//! that about rises from it. A cause he has an entry for is a pane that opens
//! it, its day on a tab; one he only heard is words; a chevron marks a pane
//! whose own causes found no room.
//!
//! The tree measures the words: [`Glass::step`] lays them out hidden, each
//! way they may break, and the frame after fits panes to what they measured
//! ([`fit`]), builds them in their places and lights them from the sill up.

use std::collections::VecDeque;

use tungsten::core::ui::{
    Align, Anchor, Edges, Justify, LayoutStyle, Sizing, UiTrack, UiTree, Visibility, WidgetId,
    widgets,
};
use tungsten::core::{Easing, Time, Vec2, World};

use super::tracery::{BARE, FOOT, Ink, OVER, SIDE, TAB, Way, Window, fit};
use super::{DAY, UNSEEN, cause, dated, known, short, unseen};
use crate::features::annals;

/// How far a day's tab stands out at its pane's side, and its words' room at
/// each end, in UI units.
const OUT: f32 = 5.0;
const ENDS: f32 = 4.0;
/// How far the letters' tails hang under a line as low as a cause's, by its
/// height: a label's box cuts what leaves it.
const TAILS: f32 = 0.1;
/// The real seconds from one row's light to the next, how long before its
/// panes a row's lines light, and what each of either takes.
const ROW: f32 = 0.075;
const BEFORE: f32 = 0.04;
const LINE: f32 = 0.16;
const RISE: f32 = 0.18;

/// The tracery's colours: a line of light, its glint and its edge, the line
/// to a cause he only heard, a joint and its edge, and the sill and its foot.
const LIGHT: [u8; 3] = [0x5f, 0x9a, 0x67];
const GLINT: [u8; 3] = [0xb9, 0xe0, 0xb0];
const EDGE: [u8; 3] = [0x03, 0x05, 0x03];
const HEARD: [u8; 3] = [0x35, 0x57, 0x3f];
const JOINT: [u8; 3] = [0xd9, 0xc0, 0x70];
const RIM: [u8; 3] = [0x1f, 0x1a, 0x0e];
const SILL: [u8; 3] = [0xb8, 0x98, 0x48];
const UNDER: [u8; 3] = [0x22, 0x38, 0x2a];

/// One cause as the window shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cause {
    /// `Berta marked`, or `2 stokers short`.
    pub words: String,
    /// The event it is and the day of that, where he has an entry for it.
    pub entry: Option<(u32, u32)>,
    /// Whether that event stands in the window already, with its own causes
    /// over it there.
    pub told: bool,
    /// The cause this one brought about, by its place in the list; `None` for
    /// the entry itself.
    pub of: Option<usize>,
}

/// What brought about the event numbered `event`, as far as he knows, the
/// nearest first: its causes, then theirs, wherever he has an entry for one.
#[must_use]
pub fn causes(world: &World, event: u32) -> Vec<Cause> {
    let heard = |words: String, of: Option<usize>| Cause {
        words,
        entry: None,
        told: false,
        of,
    };
    let (mut causes, mut told) = (Vec::new(), vec![event]);
    let mut left = VecDeque::from([(event, None)]);
    while let Some((event, of)) = left.pop_front() {
        let Some(its) = known(world, event) else {
            continue;
        };
        if unseen(world, its) {
            causes.push(heard(annals::word(world, UNSEEN), of));
            continue;
        }
        for its in &its.0.causes {
            let Some(its) = its.event.and_then(|event| known(world, event)) else {
                causes.push(heard(cause(its), of));
                continue;
            };
            let event = its.0;
            let again = told.contains(&event.id);
            if !again {
                told.push(event.id);
                left.push_back((event.id, Some(causes.len())));
            }
            causes.push(Cause {
                words: short(world, its),
                entry: Some((event.id, dated(world, event.at).0)),
                told: again,
                of,
            });
        }
    }
    causes
}

/// Where the keys go as the panes come to stand: nowhere, to the first that
/// opens, or to the one of an event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Keys {
    #[default]
    Stay,
    First,
    On(u32),
}

/// The window's causes and its nodes, in the page's mount.
#[derive(Debug, Clone, Default)]
pub struct Glass {
    /// The node of the page's file it stands in, and in that the mesh of its
    /// lines.
    mount: Option<WidgetId>,
    mesh: Option<WidgetId>,
    causes: Vec<Cause>,
    keys: Keys,
    /// Whether the causes are to be measured, and whether they light up then.
    due: bool,
    lights: bool,
    /// Each cause's words, each way they may break, with the hidden label
    /// that measures it, until they are read.
    measures: Option<Vec<Vec<(String, WidgetId)>>>,
    window: Window,
    /// Each cause's node once it stands; `None` for one with no room.
    nodes: Vec<Option<WidgetId>>,
    /// The mount's size and the words' scale the window fits.
    fitted: Option<(Vec2, f32)>,
    /// When it was lit, by the real clock, while the light still rises.
    lit: Option<f64>,
}

impl Glass {
    /// Stands the window in `mount`, a node just built.
    pub fn mount(&mut self, mount: WidgetId) {
        *self = Self {
            mount: Some(mount),
            causes: std::mem::take(&mut self.causes),
            due: true,
            lights: true,
            ..Self::default()
        };
    }

    /// Shows `causes` from the next steps on, the keys then going to `keys`.
    pub fn hang(&mut self, causes: Vec<Cause>, keys: Keys) {
        (self.causes, self.keys) = (causes, keys);
        (self.due, self.lights) = (true, true);
    }

    /// Whether one of its causes has an entry to open.
    #[must_use]
    pub fn opens(&self) -> bool {
        self.causes.iter().any(|cause| cause.entry.is_some())
    }

    /// The panes that open an entry, the nearest first: each one's node, the
    /// event it opens and its cause's place.
    fn panes(&self) -> impl Iterator<Item = (WidgetId, u32, usize)> {
        let nodes = self.nodes.iter().zip(&self.causes).enumerate();
        nodes.filter_map(|(at, (node, cause))| Some(((*node)?, cause.entry?.0, at)))
    }

    /// The first pane that opens an entry.
    #[must_use]
    pub fn first(&self) -> Option<WidgetId> {
        self.panes().next().map(|(pane, ..)| pane)
    }

    /// The event `node`, a pane, opens.
    #[must_use]
    pub fn event(&self, node: WidgetId) -> Option<u32> {
        let mut panes = self.panes();
        panes.find_map(|(pane, event, _)| (pane == node).then_some(event))
    }

    /// Where a press goes from each pane that opens, `[up, down, right]`: to
    /// the first of its own causes that opens, to what it brought about and
    /// to the next in its row, or to itself where there is none.
    #[must_use]
    pub fn ways(&self) -> Vec<(WidgetId, [WidgetId; 3])> {
        let depth = |at: usize| self.window.panes[at].as_ref().map(|pane| pane.depth);
        let ways = self.panes().map(|(pane, _, at)| {
            let up = |other: usize| self.causes[other].of == Some(at);
            let down = |other: usize| self.causes[at].of == Some(other);
            let right = |other: usize| other > at && depth(other) == depth(at);
            let ways: [&dyn Fn(usize) -> bool; 3] = [&up, &down, &right];
            let to = ways.map(|way| {
                let to = self.panes().find(|(.., other)| way(*other));
                to.map_or(pane, |(to, ..)| to)
            });
            (pane, to)
        });
        ways.collect()
    }

    /// One step, each update: has the words measured, builds the window from
    /// what they measured, or moves its light. Another size of the mount or of
    /// the words has it fitted anew.
    pub fn step(&mut self, world: &mut World) {
        let now = world.resource::<Time>().real_elapsed();
        let day = annals::word(world, DAY);
        let tree = world.resource_mut::<UiTree>();
        let Some(mount) = self.mount.filter(|mount| tree.contains(*mount)) else {
            return;
        };
        let size = tree.rect(mount).map(|rect| rect.size());
        let fitted = size.map(|size| (size, tree.text_scale()));
        if !self.due && self.measures.is_none() && self.fitted != fitted {
            // As it stands, with no new light.
            (self.due, self.lights) = (true, false);
            let on = tree.focused().and_then(|on| self.event(on));
            self.keys = on.map_or(Keys::Stay, Keys::On);
        }
        if self.due {
            self.measure(tree, mount);
        } else if let Some(ways) = self.read(tree)
            && let Some(fitted) = fitted
        {
            self.fitted = Some(fitted);
            self.build(tree, mount, &ways, &day);
            self.lit = Some(if self.lights { now } else { f64::NEG_INFINITY });
        }
        self.light(tree, now);
    }

    /// Takes the window down and lays each cause's words out in the mount,
    /// hidden, in one line and broken at each space, over the lines' mesh.
    fn measure(&mut self, tree: &mut UiTree, mount: WidgetId) {
        self.clear(tree, mount);
        self.mesh.get_or_insert_with(|| {
            let whole = LayoutStyle::default().anchored(Anchor::TopStart, Vec2::ZERO);
            let whole = whole.with_size(Sizing::Percent(100.0), Sizing::Percent(100.0));
            let mesh = tree.mesh(mount, whole);
            tree.set_look(mesh, Some("clear"));
            tree.set_hit_testable(mesh, false);
            mesh
        });
        (self.due, self.lit) = (false, Some(f64::NEG_INFINITY));
        let measure = |cause: &Cause| {
            let words = &cause.words;
            let broken = words.match_indices(' ').map(|(at, space)| {
                let (top, foot) = (&words[..at], &words[at + space.len()..]);
                format!("{top}\n{foot}")
            });
            let ways = std::iter::once(words.clone()).chain(broken);
            let ways = ways.map(|way| {
                let label = tree.label(mount, way.as_str());
                tree.set_text_style(label, Some(style(cause)));
                let place = LayoutStyle::default().anchored(Anchor::TopStart, Vec2::ZERO);
                tree.set_layout_style(label, place);
                tree.set_visibility(label, Visibility::Hidden);
                (way, label)
            });
            ways.collect()
        };
        self.measures = Some(self.causes.iter().map(measure).collect());
    }

    /// Takes the window down, but for its lines' mesh.
    fn clear(&mut self, tree: &mut UiTree, mount: WidgetId) {
        for child in tree.children(mount).to_vec() {
            if Some(child) != self.mesh {
                tree.remove(child);
            }
        }
        self.nodes.clear();
        self.window = Window::default();
    }

    /// What the labels measured, once: `None` before a layout.
    fn read(&mut self, tree: &UiTree) -> Option<Vec<Vec<Way>>> {
        let way = |(words, label): &(String, WidgetId)| {
            let size = tree.rect(*label)?.size();
            let words = words.clone();
            Some(Way { words, size })
        };
        let ways = self.measures.as_ref()?.iter();
        let ways = ways.map(|ways| ways.iter().map(way).collect::<Option<Vec<Way>>>());
        let ways = ways.collect::<Option<Vec<Vec<Way>>>>()?;
        self.measures = None;
        Some(ways)
    }

    /// Builds the window in `mount` from what its words measured.
    fn build(&mut self, tree: &mut UiTree, mount: WidgetId, ways: &[Vec<Way>], day: &str) {
        let (size, scale) = self.fitted.unwrap_or_default();
        let room = Vec2::new(size.x - 2.0 * SIDE, size.y - FOOT);
        self.clear(tree, mount);
        self.window = fit(&self.causes, ways, room, scale);
        let words = self.window.words;
        let place = |min: Vec2, size: Vec2| {
            let style = LayoutStyle::default().anchored(Anchor::TopStart, min);
            style.with_size(Sizing::Px(size.x), Sizing::Px(size.y))
        };
        for ((cause, pane), ways) in self.causes.iter().zip(&self.window.panes).zip(ways) {
            let Some(pane) = pane else {
                self.nodes.push(None);
                continue;
            };
            let way = ways[pane.way].words.as_str();
            // The first way is one line.
            let tails = TAILS * ways[0].size.y * words;
            let (node, label) = if cause.entry.is_some() {
                let button = widgets::button(tree, mount, way);
                let mut style = place(pane.min, pane.size);
                (style.align_items, style.justify_content) = (Align::Center, Justify::Center);
                tree.set_layout_style(button, style);
                let look = ["cause", "cause_told"][usize::from(cause.told)];
                tree.set_look(button, Some(look));
                tree.set_key(button, &format!("cause/{}", self.nodes.len()));
                tree.set_accessible_name(button, Some(cause.words.clone()));
                let label = tree.children(button)[0];
                let high = Sizing::Px(ways[pane.way].size.y * words + tails);
                let mut style = LayoutStyle::default().with_size(Sizing::Auto, high);
                style.margin.bottom = -tails;
                tree.set_layout_style(label, style);
                (button, label)
            } else {
                let label = tree.label(mount, way);
                let over = Vec2::new(0.0, BARE.y / 2.0);
                let size = pane.size - 2.0 * over + Vec2::new(0.0, tails);
                tree.set_layout_style(label, place(pane.min + over, size));
                (label, label)
            };
            tree.set_text_style(label, Some(style(cause)));
            shrink(tree, label, words);
            self.nodes.push(Some(node));
        }
        // Over every pane, the days.
        let mut tabs = Vec::new();
        for (cause, pane) in self.causes.iter().zip(&self.window.panes) {
            let (Some((_, its)), Some(pane)) = (cause.entry, pane) else {
                continue;
            };
            let high = TAB * scale * words;
            let mut style = place(pane.min + Vec2::new(-OUT, OVER - high), Vec2::splat(high));
            (style.width, style.align_items) = (Sizing::Auto, Align::Center);
            style.padding = Edges::symmetric(ENDS, 0.0);
            let tab = tree.panel(mount, style);
            tree.set_look(tab, Some("cause_tab"));
            let label = tree.label(tab, format!("{day} {its}"));
            tree.set_text_style(label, Some("cause_day"));
            shrink(tree, label, words);
            for node in [tab, label] {
                tree.set_hit_testable(node, false);
            }
            tabs.push((tab, pane.depth));
        }
        if self.lights {
            let panes = self.nodes.iter().zip(&self.window.panes);
            let panes = panes.filter_map(|(node, pane)| Some(((*node)?, pane.as_ref()?.depth)));
            for (node, depth) in panes.chain(tabs) {
                rise(tree, node, depth);
            }
        }
        let to = match self.keys {
            Keys::Stay => None,
            Keys::First => self.first(),
            Keys::On(event) => {
                let mut panes = self.panes();
                let on = panes.find(|(_, opens, _)| *opens == event);
                on.map(|(pane, ..)| pane).or_else(|| self.first())
            }
        };
        if let Some(to) = to {
            tree.focus(to);
        }
        self.keys = Keys::Stay;
    }

    /// Draws the sill, the lines and the joints as far as they are lit at
    /// `now`, until all are.
    fn light(&mut self, tree: &mut UiTree, now: f64) {
        let (Some(mesh), Some(lit)) = (self.mesh, self.lit) else {
            return;
        };
        let size = tree.rect(mesh).map(|rect| rect.size());
        let Some(size) = size.filter(|size| size.min_element() > 0.0) else {
            return;
        };
        let since = (now - lit).min(60.0) as f32;
        let share = |row: f32| ((since - row * ROW + BEFORE) / LINE).clamp(0.0, 1.0);
        let window = &self.window;
        let mut ink = Ink::new(size);
        for (inset, down, wide, color) in [(-6.0, 0.5, 1.6, SILL), (6.0, 4.5, 1.0, UNDER)] {
            let ends = [SIDE + inset, size.x - SIDE - inset];
            let ends = ends.map(|x| Vec2::new(x, size.y - FOOT + down));
            ink.line(&ends, wide, color, 1.0);
        }
        let lines = || {
            let lines = window.lines.iter();
            lines.map(|line| (line, share(line.depth as f32 + 1.0)))
        };
        for (line, lit) in lines() {
            ink.line(&line.path, 7.5, EDGE, lit);
        }
        for (line, lit) in lines() {
            if line.heard {
                ink.line(&line.path, 2.2, HEARD, lit);
                continue;
            }
            ink.line(&line.path, 3.4, LIGHT, lit);
            let glint = line.path.iter().map(|at| *at - Vec2::splat(0.7));
            ink.line(&glint.collect::<Vec<Vec2>>(), 1.0, GLINT, lit);
        }
        for (at, reach, row) in &window.joints {
            ink.diamond(*at, reach + 0.6, RIM, share(*row));
            ink.diamond(*at, reach - 0.8, JOINT, share(*row));
        }
        for (at, row) in &window.chevrons {
            let ends = [(-7.0, -8.0), (0.0, -15.0), (7.0, -8.0)];
            let ends = ends.map(|(x, y)| *at + Vec2::new(x, y));
            ink.line(&ends, 2.0, JOINT, share(*row));
        }
        tree.set_mesh(mesh, &ink.triangles);
        let rows = window.lines.iter().map(|line| line.depth as f32 + 1.0);
        let rows = rows.chain(window.joints.iter().map(|(.., row)| *row));
        if share(rows.fold(0.0, f32::max)) >= 1.0 {
            self.lit = None;
        }
    }
}

/// The text style of `cause`'s words.
fn style(cause: &Cause) -> &'static str {
    ["cause_heard", "cause"][usize::from(cause.entry.is_some())]
}

/// Sets `label`'s words `words` of its style's size.
fn shrink(tree: &mut UiTree, label: WidgetId, words: f32) {
    let style = tree.text_style(label);
    let style = style.and_then(|style| tree.theme().text_style(style));
    let sizes = style.map(|style| (style.text.size, style.text.line_height));
    if let Some((size, high)) = sizes.filter(|_| words < 1.0) {
        widgets::restyle(tree, label, |text| {
            text.size = size.map(|size| size * words);
            text.line_height = high.map(|high| high * words);
        });
    }
}

/// Fades `node` in and up to its place as the light comes to its row, `depth`
/// over the first.
fn rise(tree: &mut UiTree, node: WidgetId, depth: usize) {
    let after = (depth as f32 + 1.0) * ROW;
    let ease = |track: UiTrack| track.with_easing(Easing::CubicOut).with_delay(after);
    tree.animate(node, ease(UiTrack::opacity(0.0, 1.0, RISE)));
    let from = Vec2::new(0.0, 5.0);
    tree.animate(node, ease(UiTrack::translation(from, Vec2::ZERO, RISE)));
}
