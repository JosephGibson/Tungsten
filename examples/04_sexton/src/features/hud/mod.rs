//! The HUD (SX52's share): the Sexton's health, his three needs and his
//! four fuels at the top left, each a row of its label, a meter of its
//! level and a line of what moves it. The rows are the parish's data, in
//! its order, each of a kind: a stat the sim moves reads the sim's own
//! record of its rate ([`explain_rate`](tungsten::kit::sim::explain_rate)),
//! the rate an hour, the cause that moves it most and the next band with
//! its time by the calendar; a plain stat reads what the effect that
//! restores it gives a second, or the tag that holds it; his health reads
//! `Health`. Labels and words are the parish's too. A root gameplay owns,
//! drawn and frozen under a pause, with no node the pointer can hit, so a
//! click over it still reaches the ground.

pub mod systems;

use tungsten::Plugin;
use tungsten::core::ui::widgets::{self, Meter};
use tungsten::core::ui::{Align, Anchor, Grid, LayoutStyle, Track, UiLayer, UiTree, WidgetId};
use tungsten::core::{Schedule, Stage, World, system};

use crate::features::parish;

/// [`systems::update`]'s name in the schedule.
pub const UPDATE: &str = "hud_update";

/// The game seconds between two reads of the lines.
pub const EVERY: f32 = 0.5;

/// A meter's size, in UI units.
const METER: [f32; 2] = [96.0, 8.0];

/// One row: three cells of the HUD's grid.
#[derive(Debug, Clone, Copy)]
pub struct Row {
    pub label: WidgetId,
    /// Its fill as wide as the level over the row's full.
    pub meter: Meter,
    /// What moves it, in the mono family.
    pub line: WidgetId,
    /// His level over the row's full, as last read; `None` hides it.
    share: Option<f32>,
    /// Whether its line said the stat is held or holds a band: its meter
    /// in the danger colour.
    low: bool,
}

/// The HUD's widgets: a `World` resource while gameplay runs.
#[derive(Debug, Clone)]
pub struct Hud {
    pub root: WidgetId,
    /// A row a row of the parish's `hud.rows`, in its order.
    pub rows: Vec<Row>,
    /// The game seconds since the lines were read.
    since: f32,
}

/// Adds [`systems::update`] to the frame's update.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, schedule: &mut Schedule, _world: &mut World) {
        schedule.add(Stage::Update, system(UPDATE, systems::update));
    }
}

/// Has the next [`systems::update`] read every line again, whatever the
/// time since the last: for a change a player should see at once.
pub fn refresh(world: &mut World) {
    if let Some(hud) = world.get_resource_mut::<Hud>() {
        hud.since = EVERY;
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
/// its lines due at the next [`systems::update`]: a grid of a label, a
/// meter and a line a row, the labels' column as wide as the widest, so
/// the meters line up at any text scale, and spaced to fit eight rows in
/// the smallest window at the largest text.
pub fn build(world: &mut World) -> Hud {
    let labels: Vec<String> = parish::data(world).map_or_else(Vec::new, |parish| {
        let rows = parish.hud.rows.iter();
        rows.map(|row| row.label().to_owned()).collect()
    });
    let tree = world.resource_mut::<UiTree>();
    let spacing = tree.theme().tokens.spacing;
    let style = LayoutStyle::column()
        .with_padding(spacing.xs)
        .anchored(Anchor::TopStart, [spacing.lg; 2].into());
    let root = tree.add_root(UiLayer::Game, style);
    let mut cells = LayoutStyle::column().with_gap(spacing.xs);
    cells.align_items = Align::Center;
    let grid = tree.group(root, cells);
    tree.set_grid(
        grid,
        Some(Grid::new([Track::Auto, Track::Px(METER[0]), Track::Auto])),
    );
    let row = |text: String| {
        let label = tree.label(grid, text);
        let meter = widgets::meter(tree, grid, METER[0], METER[1]);
        let line = tree.label(grid, "");
        widgets::mono(tree, line);
        Row {
            label,
            meter,
            line,
            share: None,
            low: false,
        }
    };
    let rows = labels.into_iter().map(row).collect();
    pass_through(tree, root);
    Hud {
        root,
        rows,
        since: EVERY,
    }
}
