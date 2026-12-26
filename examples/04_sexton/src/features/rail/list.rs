//! What the pages of the notebook's layout share (`tools/ui.md`): the names of
//! a list's groups on their line, and where a press goes from what the keys
//! may stand on.

use tungsten::core::ui::{NavDirection, Sizing, UiKey, UiTree, Visibility, WidgetId};

/// The space between two groups' names, what a chevron takes beside them and
/// the space before the control that sorts them, in UI units.
const APART: f32 = 16.0;
const CHEVRON: f32 = 23.0;
const GAP: f32 = 10.0;

/// The node of the page at `root` keyed `key`.
#[must_use]
pub fn node(tree: &UiTree, root: WidgetId, key: &str) -> Option<WidgetId> {
    tree.find_key(root, UiKey::new(key))
}

/// The nodes in the node of the page at `root` keyed `key`.
#[must_use]
pub fn parts(tree: &UiTree, root: WidgetId, key: &str) -> Vec<WidgetId> {
    let part = node(tree, root, key);
    part.map_or_else(Vec::new, |part| tree.children(part).to_vec())
}

/// What stands before `at` in `of`, and what after.
#[must_use]
pub fn along(of: &[WidgetId], at: WidgetId) -> [Option<WidgetId>; 2] {
    let place = of.iter().position(|it| *it == at);
    let before = place.and_then(|place| of.get(place.checked_sub(1)?));
    let after = place.and_then(|place| of.get(place + 1));
    [before.copied(), after.copied()]
}

/// A widget, and where a press goes from it: up, down, left and right.
pub type Way = (WidgetId, [Option<WidgetId>; 4]);

/// The ways along the `open`th's neighbours: the groups' names shown and what
/// follows them on their line, each down to `entry`.
#[must_use]
pub fn names_ways(tree: &UiTree, mut names: Vec<WidgetId>, entry: WidgetId) -> Vec<Way> {
    names.retain(|name| tree.visibility(*name) == Some(Visibility::Visible));
    let way = |name: &WidgetId| {
        let [left, right] = along(&names, *name);
        (*name, [None, Some(entry), left, right])
    };
    names.iter().map(way).collect()
}

/// Sets each of `ways`, to the widget itself where there is nothing.
pub fn set_ways(tree: &mut UiTree, ways: Vec<Way>) {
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
pub struct Names {
    /// Each name's own width at `scale`, once a layout has told it.
    wide: Vec<(WidgetId, Option<f32>)>,
    scale: f32,
    /// Whether more lie to the left and to the right.
    pub more: [bool; 2],
}

impl Names {
    /// Shows the names round the `open`th that have room, beside the control
    /// that sorts them where the page has one, its neighbours always and
    /// shrunk where they must be; new ones, or at another size of the words,
    /// hidden for a layout first.
    pub fn fit(&mut self, tree: &mut UiTree, root: WidgetId, open: Option<usize>) {
        let nodes = ["groups", "line"].map(|key| node(tree, root, key));
        let ([Some(groups), Some(line)], Some(open)) = (nodes, open) else {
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
        let Some(line) = tree.rect(line) else {
            return;
        };
        let sort = node(tree, root, "sort").and_then(|sort| tree.rect(sort));
        let room = line.width() - sort.map_or(0.0, |sort| sort.width() + GAP);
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
