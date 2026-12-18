//! The HUD (SX52's share): the Sexton's three needs at the top left, each
//! a row of its label, a meter of its level and a line of what moves it,
//! read from the sim's own record of the stat's rate
//! ([`explain_rate`](tungsten::kit::sim::explain_rate)): the rate an hour,
//! the cause that moves it most and the next band with its time by the
//! calendar. Labels and words are the parish's data. A root gameplay owns,
//! drawn and frozen under a pause, with no node the pointer can hit, so a
//! click over it still reaches the ground.

pub mod systems;

use tungsten::Plugin;
use tungsten::core::ui::widgets::{self, Meter};
use tungsten::core::ui::{Anchor, LayoutStyle, Sizing, UiLayer, UiTree, WidgetId};
use tungsten::core::{Schedule, Stage, World, system};

use crate::features::parish;

/// [`systems::update`]'s name in the schedule.
pub const UPDATE: &str = "hud_update";

/// The stats its rows show, in order: the parish's `hud` names each.
pub const STATS: [&str; 3] = ["food", "rest", "mood"];

/// The game seconds between two reads of the lines.
pub const EVERY: f32 = 0.5;

/// A meter's size and a label's width, in UI units.
const METER: [f32; 2] = [96.0, 8.0];
const LABEL: f32 = 56.0;

/// One need's row.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    pub row: WidgetId,
    pub label: WidgetId,
    /// Its fill as wide as the level over the row's `max`.
    pub meter: Meter,
    /// What moves it, in the mono family.
    pub line: WidgetId,
}

/// The HUD's widgets: a `World` resource while gameplay runs.
#[derive(Debug, Clone, Copy)]
pub struct Hud {
    pub root: WidgetId,
    /// A row a stat of [`STATS`], in its order.
    pub rows: [Row; 3],
    /// The game seconds since the lines were read.
    since: f32,
    /// Whether each stat holds a band: its meter in the danger colour.
    low: [bool; 3],
}

/// Adds [`systems::update`] to the frame's update.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, schedule: &mut Schedule, _world: &mut World) {
        schedule.add(Stage::Update, system(UPDATE, systems::update));
    }
}

/// Makes `id` and every node under it pass the pointer through.
fn pass_through(tree: &mut UiTree, id: WidgetId) {
    tree.set_hit_testable(id, false);
    for child in tree.children(id).to_vec() {
        pass_through(tree, child);
    }
}

/// Builds the HUD at the top left, its rows labelled from the parish and
/// its lines due at the next [`systems::update`].
pub fn build(world: &mut World) -> Hud {
    let labels = parish::data(world).map_or_else(Default::default, |parish| {
        let hud = &parish.hud;
        [&hud.food, &hud.rest, &hud.mood].map(|row| row.label.clone())
    });
    let tree = world.resource_mut::<UiTree>();
    let spacing = tree.theme().tokens.spacing;
    let style = LayoutStyle::column()
        .with_gap(spacing.sm)
        .with_padding(spacing.sm)
        .anchored(Anchor::TopStart, [spacing.lg; 2].into());
    let root = tree.add_root(UiLayer::Game, style);
    let rows = labels.map(|text: String| {
        let row = widgets::row(tree, root);
        let label = tree.label(row, text);
        widgets::set_width(tree, label, Sizing::Px(LABEL));
        let meter = widgets::meter(tree, row, METER[0], METER[1]);
        let line = tree.label(row, "");
        widgets::mono(tree, line);
        Row {
            row,
            label,
            meter,
            line,
        }
    });
    pass_through(tree, root);
    Hud {
        root,
        rows,
        since: EVERY,
        low: [false; 3],
    }
}
