//! The Taffy side of layout (`D-124`): the `LayoutStyle` conversion, one
//! solver tree per dirty root inside a synthetic viewport-sized parent, the
//! measure closure over [`TextNodeStore::measure`] and an image's natural
//! size, and the walk that writes viewport-space rects and commits text
//! boxes. The tree is built afresh for
//! each dirty root: a root is small, and the text engine caches shaping per
//! node, so a clean root costs nothing and a dirty one costs its solve. A
//! scroll panel (M57) hides its vertical overflow, so it can be shorter than
//! its content, and the walk sets its largest offset. A label commits at the
//! content size the solve gave it, and at its text's width when the solve
//! landed a rounding error under it, so a box sized to its text never wraps
//! it. A shrinking label (its named style's `shrink`) keeps to one line and
//! commits at the largest scale its content box holds, and the height it is
//! held to ([`line_room`]), never under its least share. A grid's container (`D-317`) holds synthetic flex rows
//! of its cells, which only its root's tree builds and [`place`] adds back
//! to their cells' locations; its `Auto` columns are solved at max-content
//! first and fixed at their widest cell.

use std::collections::HashMap;

use glam::Vec2;
use taffy::prelude::*;
use taffy::style_helpers::{auto, length, percent};
use taffy::{AvailableSpace, Display, FlexDirection, NodeId, Overflow, Position, TaffyTree};

use crate::text::{MeasureWidth, TextMetrics, TextNodeStore, TextOverflow, TextStyle, TextWrap};

use super::super::geometry::Rect;
use super::super::id::WidgetId;
use super::super::node::{ContentBox, Node, Visibility, WidgetKind};
use super::super::style::{
    Align, Anchor, Direction, Edges, Justify, LayoutStyle, Placement, Sizing, Track,
};
use super::super::tree::UiTree;

/// Counts from one root's solve.
#[derive(Debug, Default)]
pub(crate) struct RootLayout {
    pub(crate) nodes: u32,
    pub(crate) measure_calls: u32,
    pub(crate) commits: u32,
    /// Every node of the solver's tree: the widgets', the viewport's and a
    /// grid's synthetic rows.
    pub(crate) taffy_nodes: u32,
}

/// What a root's build adds beside its widgets: each grid cell's synthetic
/// row, and each `Auto` column's cells, measured before the solve.
#[derive(Default)]
struct GridParts {
    rows: HashMap<WidgetId, NodeId>,
    autos: Vec<Vec<NodeId>>,
}

/// Which way an anchor sits on one axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AxisAnchor {
    Start,
    Center,
    End,
}

/// The horizontal and vertical placement of `anchor`.
fn axes(anchor: Anchor) -> (AxisAnchor, AxisAnchor) {
    use AxisAnchor::{Center, End, Start};
    match anchor {
        Anchor::TopStart => (Start, Start),
        Anchor::TopCenter => (Center, Start),
        Anchor::TopEnd => (End, Start),
        Anchor::CenterStart => (Start, Center),
        Anchor::Center => (Center, Center),
        Anchor::CenterEnd => (End, Center),
        Anchor::BottomStart => (Start, End),
        Anchor::BottomCenter => (Center, End),
        Anchor::BottomEnd => (End, End),
    }
}

fn direction(direction: Direction) -> FlexDirection {
    match direction {
        Direction::Row => FlexDirection::Row,
        Direction::Column => FlexDirection::Column,
    }
}

fn align(align: Align) -> AlignItems {
    match align {
        Align::Start => AlignItems::START,
        Align::Center => AlignItems::CENTER,
        Align::End => AlignItems::END,
        Align::Stretch => AlignItems::STRETCH,
    }
}

fn justify(justify: Justify) -> JustifyContent {
    match justify {
        Justify::Start => JustifyContent::START,
        Justify::Center => JustifyContent::CENTER,
        Justify::End => JustifyContent::END,
        Justify::SpaceBetween => JustifyContent::SPACE_BETWEEN,
        Justify::SpaceAround => JustifyContent::SPACE_AROUND,
        Justify::SpaceEvenly => JustifyContent::SPACE_EVENLY,
    }
}

fn edges<T: FromLength>(edges: Edges) -> taffy::geometry::Rect<T> {
    taffy::geometry::Rect {
        left: length(edges.start),
        right: length(edges.end),
        top: length(edges.top),
        bottom: length(edges.bottom),
    }
}

fn limit(value: Option<f32>) -> LengthPercentageAuto {
    value.map_or_else(auto, length)
}

/// A fixed size, or `auto`, for an absolute item: `Fill` is the parent's
/// whole axis.
fn absolute_size(sizing: Sizing) -> Dimension {
    match sizing {
        Sizing::Auto => auto(),
        Sizing::Px(v) => length(v),
        Sizing::Percent(p) => percent(p / 100.0),
        Sizing::Fill => percent(1.0),
    }
}

/// Converts `style` for a widget whose parent flows along `parent_dir`
/// (`D-124`'s table). Main axis: `Auto` is content-sized and never shrinks,
/// `Fill` takes the remaining space, `Px` and `Percent` are fixed with shrink
/// 0. Cross axis: `Auto` follows the parent's `align_items`, `Fill`
/// stretches, `Px` and `Percent` are fixed. `Anchored` is an absolute item
/// with insets on its `Start` and `End` edges and inset 0 on a centred axis,
/// which [`place`] shifts after the solve.
pub(crate) fn to_taffy(style: &LayoutStyle, parent_dir: Direction) -> Style {
    let (main, cross) = match parent_dir {
        Direction::Row => (style.width, style.height),
        Direction::Column => (style.height, style.width),
    };
    let anchored = matches!(style.placement, Placement::Anchored { .. });
    let (main_size, flex_basis, flex_grow, flex_shrink) = if anchored {
        (absolute_size(main), auto(), 0.0, 0.0)
    } else {
        match main {
            Sizing::Auto => (auto(), auto(), 0.0, 0.0),
            Sizing::Fill => (auto(), length(0.0), 1.0, 1.0),
            Sizing::Px(v) => (length(v), auto(), 0.0, 0.0),
            Sizing::Percent(p) => (percent(p / 100.0), auto(), 0.0, 0.0),
        }
    };
    let (cross_size, stretch) = if anchored {
        (absolute_size(cross), None)
    } else {
        match cross {
            Sizing::Auto => (auto(), None),
            Sizing::Fill => (auto(), Some(AlignSelf::STRETCH)),
            Sizing::Px(v) => (length(v), None),
            Sizing::Percent(p) => (percent(p / 100.0), None),
        }
    };
    let size = match parent_dir {
        Direction::Row => Size {
            width: main_size,
            height: cross_size,
        },
        Direction::Column => Size {
            width: cross_size,
            height: main_size,
        },
    };
    let mut taffy = Style {
        display: Display::Flex,
        flex_direction: direction(style.direction),
        size,
        min_size: Size {
            width: limit(style.min_width),
            height: limit(style.min_height),
        },
        max_size: Size {
            width: limit(style.max_width),
            height: limit(style.max_height),
        },
        flex_basis,
        flex_grow,
        flex_shrink,
        align_self: stretch.or_else(|| style.align_self.map(align)),
        align_items: Some(align(style.align_items)),
        justify_content: Some(justify(style.justify_content)),
        gap: length(style.gap),
        padding: edges(style.padding),
        margin: edges(style.margin),
        ..Style::default()
    };
    if let Placement::Anchored { anchor, offset } = style.placement {
        taffy.position = Position::Absolute;
        let (x, y) = axes(anchor);
        taffy.inset = taffy::geometry::Rect {
            left: match x {
                AxisAnchor::Start => length(offset.x),
                AxisAnchor::Center => length(0.0),
                AxisAnchor::End => auto(),
            },
            right: match x {
                AxisAnchor::End => length(offset.x),
                _ => auto(),
            },
            top: match y {
                AxisAnchor::Start => length(offset.y),
                AxisAnchor::Center => length(0.0),
                AxisAnchor::End => auto(),
            },
            bottom: match y {
                AxisAnchor::End => length(offset.y),
                _ => auto(),
            },
        };
    }
    taffy
}

/// The synthetic parent every root sits in: a viewport-sized column with the
/// default `LayoutStyle`.
fn viewport_style(viewport: Vec2) -> Style {
    let mut style = to_taffy(&LayoutStyle::default(), Direction::Column);
    style.size = Size {
        width: length(viewport.x),
        height: length(viewport.y),
    };
    style
}

/// A scroll panel's additions (M57): its vertical overflow hidden, which
/// lets it be shorter than its content (Taffy's automatic minimum is then
/// 0), and shrink 1 when its main size is `Auto`, so it takes its content's
/// height up to what its parent's limits leave.
fn scroll_style(style: &mut Style, layout: &LayoutStyle, parent_dir: Direction) {
    style.overflow = taffy::Point {
        x: Overflow::Visible,
        y: Overflow::Hidden,
    };
    let main = match parent_dir {
        Direction::Row => layout.width,
        Direction::Column => layout.height,
    };
    if main == Sizing::Auto {
        style.flex_shrink = 1.0;
    }
}

/// Builds `id`'s subtree into `taffy`, skipping collapsed subtrees. Labels,
/// images, toggles, sliders and meshes are leaves carrying their widget as
/// context. A grid's container is a column of synthetic rows of its
/// flowed children (`grid`), its anchored ones its own.
fn build(
    tree: &UiTree,
    taffy: &mut TaffyTree<WidgetId>,
    id: WidgetId,
    parent_dir: Direction,
    map: &mut HashMap<WidgetId, NodeId>,
    grids: &mut GridParts,
) -> Option<NodeId> {
    let node = tree.node(id)?;
    if node.visibility == Visibility::Collapsed {
        return None;
    }
    let mut style = to_taffy(&node.layout_style, parent_dir);
    if node.scroll.is_some() {
        scroll_style(&mut style, &node.layout_style, parent_dir);
    }
    let grid = node.control.as_ref().and_then(|control| control.grid());
    let taffy_node = if node.kind.is_leaf() {
        taffy.new_leaf_with_context(style, id)
    } else if let Some(grid) = grid {
        return Some(grid_node(tree, taffy, id, style, grid, map, grids));
    } else {
        let children: Vec<NodeId> = node
            .children
            .iter()
            .filter_map(|child| build(tree, taffy, *child, node.layout_style.direction, map, grids))
            .collect();
        taffy.new_with_children(style, &children)
    }
    .expect("taffy tree building cannot fail");
    map.insert(id, taffy_node);
    Some(taffy_node)
}

/// A grid's container: a flex column, its gap between rows, of one
/// synthetic flex row a `columns.len()` of its flowed children in order,
/// the gap between cells, a `Px` row track fixing the row's height, its
/// cells aligned by the grid's `align_items` (`Stretch` as `Start`); its
/// anchored children stay its own. A cell's width is its column's: `Px`
/// fixed, `Fr(n)` growing by `n` from 0, `Auto` measured before the solve.
fn grid_node(
    tree: &UiTree,
    taffy: &mut TaffyTree<WidgetId>,
    id: WidgetId,
    mut style: Style,
    grid: &super::super::style::Grid,
    map: &mut HashMap<WidgetId, NodeId>,
    grids: &mut GridParts,
) -> NodeId {
    let node = tree.node(id).expect("built from the tree");
    let gap = node.layout_style.gap;
    // A cell keeps its own height in its row, aligned by the grid's
    // `align_items`; `Stretch` is reserved for a `Fill` cell.
    let cells_align = match node.layout_style.align_items {
        Align::Stretch | Align::Start => AlignItems::START,
        Align::Center => AlignItems::CENTER,
        Align::End => AlignItems::END,
    };
    style.flex_direction = FlexDirection::Column;
    style.align_items = Some(AlignItems::STRETCH);
    let columns = grid.columns();
    let mut autos: Vec<Option<usize>> = Vec::with_capacity(columns.len());
    for track in columns {
        if *track == Track::Auto {
            autos.push(Some(grids.autos.len()));
            grids.autos.push(Vec::new());
        } else {
            autos.push(None);
        }
    }
    let mut children = Vec::new();
    let mut cells: Vec<(WidgetId, NodeId)> = Vec::with_capacity(columns.len());
    let mut row_tracks = grid.rows().iter();
    let mut close_row = |taffy: &mut TaffyTree<WidgetId>,
                         cells: &mut Vec<(WidgetId, NodeId)>,
                         children: &mut Vec<NodeId>,
                         grids: &mut GridParts| {
        if cells.is_empty() {
            return;
        }
        let height = match row_tracks.next() {
            Some(Track::Px(v)) => length(*v),
            _ => auto(),
        };
        let row_style = Style {
            display: Display::Flex,
            flex_direction: FlexDirection::Row,
            align_items: Some(cells_align),
            gap: length(gap),
            size: Size {
                width: auto(),
                height,
            },
            flex_shrink: 0.0,
            ..Style::default()
        };
        let nodes: Vec<NodeId> = cells.iter().map(|(_, cell)| *cell).collect();
        let row = taffy
            .new_with_children(row_style, &nodes)
            .expect("taffy tree building cannot fail");
        for (widget, _) in cells.drain(..) {
            grids.rows.insert(widget, row);
        }
        children.push(row);
    };
    for child in &node.children {
        let anchored = tree.node(*child).is_some_and(|child| {
            matches!(child.layout_style.placement, Placement::Anchored { .. })
        });
        if anchored {
            if let Some(built) = build(tree, taffy, *child, Direction::Column, map, grids) {
                children.push(built);
            }
            continue;
        }
        let Some(cell) = build(tree, taffy, *child, Direction::Row, map, grids) else {
            continue;
        };
        let column = cells.len();
        let mut cell_style = taffy.style(cell).expect("built").clone();
        match columns[column] {
            Track::Px(width) => {
                cell_style.size.width = length(width);
                cell_style.flex_basis = auto();
                cell_style.flex_grow = 0.0;
                cell_style.flex_shrink = 0.0;
            }
            Track::Fr(share) => {
                cell_style.size.width = auto();
                cell_style.min_size.width = length(0.0);
                cell_style.flex_basis = length(0.0);
                cell_style.flex_grow = share;
                cell_style.flex_shrink = 1.0;
            }
            Track::Auto => {
                if let Some(at) = autos[column] {
                    grids.autos[at].push(cell);
                }
            }
        }
        taffy
            .set_style(cell, cell_style)
            .expect("taffy tree building cannot fail");
        cells.push((*child, cell));
        if cells.len() == columns.len() {
            close_row(taffy, &mut cells, &mut children, grids);
        }
    }
    close_row(taffy, &mut cells, &mut children, grids);
    let taffy_node = taffy
        .new_with_children(style, &children)
        .expect("taffy tree building cannot fail");
    map.insert(id, taffy_node);
    taffy_node
}

fn available(space: AvailableSpace) -> MeasureWidth {
    match space {
        AvailableSpace::Definite(width) => MeasureWidth::Definite(width),
        AvailableSpace::MinContent => MeasureWidth::MinContent,
        AvailableSpace::MaxContent => MeasureWidth::MaxContent,
    }
}

/// Writes `id`'s viewport-space rect from its solved layout under a parent at
/// `parent_pos` of `parent_size`, shifting a centred anchor by half the free
/// space plus its offset, then its children; collects the text leaves with
/// their content boxes, the box less Taffy's border and padding (M56). A
/// scroll panel then takes its largest offset (M57): how far its lowest
/// child's box, margin included, and its bottom padding and border reach
/// past its box, at least 0.
#[allow(clippy::too_many_arguments)]
fn place(
    tree: &mut UiTree,
    taffy: &TaffyTree<WidgetId>,
    map: &HashMap<WidgetId, NodeId>,
    rows: &HashMap<WidgetId, NodeId>,
    id: WidgetId,
    parent_pos: Vec2,
    parent_size: Vec2,
    text_leaves: &mut Vec<(WidgetId, Vec2)>,
) {
    let Some(taffy_node) = map.get(&id) else {
        return;
    };
    let layout = taffy
        .layout(*taffy_node)
        .expect("a built node has a layout");
    let size = Vec2::new(layout.size.width, layout.size.height);
    let mut pos = parent_pos + Vec2::new(layout.location.x, layout.location.y);
    let Some(node) = tree.node(id) else {
        return;
    };
    if let Placement::Anchored { anchor, offset } = node.layout_style.placement {
        let (x, y) = axes(anchor);
        if x == AxisAnchor::Center {
            pos.x += (parent_size.x - size.x) / 2.0 + offset.x;
        }
        if y == AxisAnchor::Center {
            pos.y += (parent_size.y - size.y) / 2.0 + offset.y;
        }
    }
    let children = node.children.clone();
    let is_label = node.kind == WidgetKind::Label;
    let scrolls = node.scroll.is_some();
    // The content size the solve gave a label, its box less border and
    // padding, kept apart from its rect: `max - min` at a far position can
    // land an ulp under it.
    let content = is_label.then(|| {
        let (padding, border) = (layout.padding, layout.border);
        let start = Vec2::new(padding.left + border.left, padding.top + border.top);
        let end = Vec2::new(padding.right + border.right, padding.bottom + border.bottom);
        (pos + start, (size - start - end).max(Vec2::ZERO))
    });
    if let Some(node) = tree.node_mut(id) {
        node.rect = Some(Rect::from_pos_size(pos, size));
        node.content = content.map_or(ContentBox::NONE, |(at, size)| {
            ContentBox::new(Rect::from_pos_size(at, size))
        });
    }
    if let Some((_, size)) = content {
        text_leaves.push((id, size));
    }
    for child in &children {
        // A grid's cell sits in its synthetic row, which no map holds.
        let (at, within) = match rows.get(child).and_then(|row| taffy.layout(*row).ok()) {
            Some(row) => (
                pos + Vec2::new(row.location.x, row.location.y),
                Vec2::new(row.size.width, row.size.height),
            ),
            None => (pos, size),
        };
        place(tree, taffy, map, rows, *child, at, within, text_leaves);
    }
    if scrolls {
        let insets = (
            layout.padding.top + layout.border.top,
            layout.padding.bottom + layout.border.bottom,
        );
        let furthest = children
            .iter()
            .filter_map(|child| {
                let rect = tree.node(*child)?.rect?;
                let margin = map
                    .get(child)
                    .and_then(|node| taffy.layout(*node).ok())
                    .map_or(0.0, |layout| layout.margin.bottom);
                Some(rect.max.y + margin)
            })
            .reduce(f32::max);
        let max = furthest.map_or(0.0, |furthest| {
            (furthest + insets.1 - (pos.y + size.y)).max(0.0)
        });
        if let Some(state) = tree.node_mut(id).and_then(|node| node.scroll.as_mut()) {
            state.measured(max, insets);
        }
    }
}

/// Clears the rects of `id`'s subtree, so a collapsed node has none.
fn clear_rects(tree: &mut UiTree, id: WidgetId) {
    let Some(node) = tree.node_mut(id) else {
        return;
    };
    node.rect = None;
    node.content = ContentBox::NONE;
    let children = node.children.clone();
    for child in children {
        clear_rects(tree, child);
    }
}

/// A label's least share of its text size when it shrinks to fit: its named
/// style's `shrink`, or, for a label that names none, the named style's of
/// the button it captions; `None` for a label that wraps instead.
fn shrink_of(tree: &UiTree, id: WidgetId) -> Option<f32> {
    let node = tree
        .node(id)
        .filter(|node| node.kind == WidgetKind::Label)?;
    let name = node.text_style().or_else(|| {
        let parent = tree.node(node.parent?)?;
        let captions = parent.kind == WidgetKind::Button;
        captions.then(|| parent.text_style()).flatten()
    })?;
    tree.theme().text_style(name)?.shrink
}

/// The height a shrinking label's line is held to: the first one fixed (a
/// `height` in units or a `max_height`, the smaller, but no less than a
/// `min_height`) of the label's own, then those of the boxes above it for as
/// long as it stands alone in each or in its one row, less the padding and
/// margins between. `None` when nothing fixes one, so the line sets the
/// height.
fn line_room(tree: &UiTree, id: WidgetId) -> Option<f32> {
    let mut at = id;
    let mut between = 0.0;
    loop {
        let node = tree.node(at)?;
        let style = &node.layout_style;
        between += style.padding.top + style.padding.bottom;
        let fixed = match style.height {
            Sizing::Px(height) => Some(height),
            _ => None,
        };
        if let Some(height) = fixed.into_iter().chain(style.max_height).reduce(f32::min) {
            let height = height.max(style.min_height.unwrap_or(0.0));
            return Some((height - between).max(0.0));
        }
        between += style.margin.top + style.margin.bottom;
        let parent = node.parent?;
        let above = tree.node(parent)?;
        let across = match (tree.grid(parent), above.layout_style.direction) {
            (Some(grid), _) => grid.columns().len(),
            (None, Direction::Row) => usize::MAX,
            (None, Direction::Column) => 1,
        };
        let flows = |child: &WidgetId| {
            tree.node(*child).is_some_and(|child| {
                child.visibility != Visibility::Collapsed
                    && child.layout_style.placement == Placement::Flow
            })
        };
        if !flows(&at) || above.children.iter().filter(|child| flows(child)).count() > across {
            return None;
        }
        at = parent;
    }
}

/// Whether `node`'s text keeps a number of its lines and cuts the rest.
fn cuts_lines(node: &Node) -> bool {
    node.resolved.as_ref().is_some_and(|resolved| {
        let overflow = resolved.text.layout.overflow;
        matches!(overflow, TextOverflow::Ellipsis { lines: Some(_), .. })
    })
}

/// The style a shrinking label lays out in: its resolved text at
/// `text_scale` times `fit`, on one line.
fn one_line(resolved: &TextStyle, text_scale: f32, fit: f32) -> TextStyle {
    let mut style = resolved.clone();
    style.size *= text_scale * fit;
    style.line_height *= text_scale * fit;
    style.layout.wrap = TextWrap::None;
    style
}

/// Sets each shrinking label under `id` at its full size on one line, so
/// the solve measures its whole line; the commit scales it down after.
fn unshrink(tree: &UiTree, id: WidgetId, text_scale: f32, store: &mut dyn TextNodeStore) {
    let Some(node) = tree.node(id) else {
        return;
    };
    if node.visibility == Visibility::Collapsed {
        return;
    }
    if shrink_of(tree, id).is_some()
        && let (Some(text_node), Some(content), Some(resolved)) =
            (node.text_id, &node.text, &node.resolved)
    {
        store.set_text(
            text_node,
            &content.text,
            &one_line(&resolved.text, text_scale, 1.0),
        );
    }
    for child in &node.children {
        unshrink(tree, *child, text_scale, store);
    }
}

/// How far a solved content width may fall under its text's measured width
/// and still hold it on one line: a rounding error's worth.
fn holds(content: f32, text: f32) -> bool {
    text <= content + text.abs().max(1.0) * 1e-5
}

/// Lays `root` out in a `viewport`-sized parent, its controls' line height
/// times `text_scale` (its layer's, M58), writes the rects and commits
/// every text leaf once.
pub(crate) fn lay_out_root(
    tree: &mut UiTree,
    root: WidgetId,
    viewport: Vec2,
    text_scale: f32,
    store: &mut dyn TextNodeStore,
) -> RootLayout {
    let mut result = RootLayout::default();
    clear_rects(tree, root);
    unshrink(tree, root, text_scale, store);

    let mut taffy: TaffyTree<WidgetId> = TaffyTree::new();
    taffy.disable_rounding();
    let mut map = HashMap::new();
    let mut grids = GridParts::default();
    let Some(root_node) = build(
        tree,
        &mut taffy,
        root,
        Direction::Column,
        &mut map,
        &mut grids,
    ) else {
        return result;
    };
    let viewport_node = taffy
        .new_with_children(viewport_style(viewport), &[root_node])
        .expect("taffy tree building cannot fail");
    result.nodes = map.len() as u32;
    result.taffy_nodes = taffy.total_node_count() as u32;

    let mut measure_calls = 0_u32;
    // Each label's unwrapped size as the solve measured it, for its box and
    // the commit.
    let mut natural: HashMap<WidgetId, TextMetrics> = HashMap::new();
    let tree_ref: &UiTree = tree;
    let mut measure = |inputs: taffy::LayoutInput,
                       _node: NodeId,
                       context: Option<&mut WidgetId>,
                       style: &Style|
     -> taffy::LayoutOutput {
        let tree = tree_ref;
        taffy::compute_leaf_layout(
            inputs,
            style,
            |_, _| 0.0,
            |known, space| {
                let Some(id) = context.map(|id| *id) else {
                    return Size::ZERO;
                };
                let Some(node) = tree.node(id) else {
                    return Size::ZERO;
                };
                if let (Some(width), Some(height)) = (known.width, known.height) {
                    // A box fixed both ways is asked for no size, and a
                    // shrinking line in it still for its scale.
                    if let Some(text_node) = node.text_id
                        && !natural.contains_key(&id)
                        && shrink_of(tree, id).is_some()
                    {
                        measure_calls += 1;
                        let line = store.measure(text_node, None, MeasureWidth::MaxContent);
                        natural.insert(id, line);
                    }
                    return Size { width, height };
                }
                if let Some(image) = node.image {
                    return Size {
                        width: known.width.unwrap_or(image.natural_size.x),
                        height: known.height.unwrap_or(image.natural_size.y),
                    };
                }
                if let Some(control) = &node.control {
                    // The text scale grows a control with its line
                    // height (M56), on the game layers (M58).
                    let line = node
                        .resolved
                        .as_ref()
                        .map_or(0.0, |resolved| resolved.text.line_height)
                        * text_scale;
                    let (width, height) = control.natural_size(line);
                    return Size {
                        width: known.width.unwrap_or(width),
                        height: known.height.unwrap_or(height),
                    };
                }
                let Some(text_node) = node.text_id else {
                    return Size::ZERO;
                };
                measure_calls += 1;
                if let Some(least) = shrink_of(tree, id) {
                    // One line at most the space's width and the height
                    // it is held to, never under its least share, its
                    // height in proportion.
                    let line = store.measure(text_node, None, MeasureWidth::MaxContent);
                    natural.insert(id, line);
                    let room = known.width.or(match space.width {
                        AvailableSpace::Definite(width) => Some(width),
                        AvailableSpace::MinContent => Some(0.0),
                        AvailableSpace::MaxContent => None,
                    });
                    let fit = shrink_fit(line.size.x, room, least).min(shrink_fit(
                        line.size.y,
                        line_room(tree, id),
                        least,
                    ));
                    return Size {
                        width: known.width.unwrap_or(line.size.x * fit),
                        height: known.height.unwrap_or(line.size.y * fit),
                    };
                }
                // A known width is the border box's; the available
                // width is then the content box's, where the text
                // commits (M56).
                let width = known.width.map(|width| match space.width {
                    AvailableSpace::Definite(content) => content,
                    _ => width,
                });
                // A box that took its line's width gives it back within
                // rounding, which holds the line here as at the commit.
                let room = width.or(match space.width {
                    AvailableSpace::Definite(width) => Some(width),
                    _ => None,
                });
                let metrics = match (room, natural.get(&id)) {
                    (Some(room), Some(line)) if holds(room, line.size.x) => *line,
                    _ => store.measure(text_node, width, available(space.width)),
                };
                let unbounded = width.is_none() && space.width == AvailableSpace::MaxContent;
                // One line of a text cut to so many may be a part of it.
                let whole = metrics.line_count == 1 && !cuts_lines(node);
                if unbounded || whole {
                    natural.insert(id, metrics);
                }
                Size {
                    width: known.width.unwrap_or(metrics.size.x),
                    height: known.height.unwrap_or(metrics.size.y),
                }
            },
        )
    };
    // Each `Auto` column's cells solved alone at max-content, then fixed
    // at the widest, before the root's solve.
    for column in &grids.autos {
        let mut widest = 0.0_f32;
        for cell in column {
            taffy
                .compute_layout_with_measure(
                    *cell,
                    Size {
                        width: AvailableSpace::MaxContent,
                        height: AvailableSpace::MaxContent,
                    },
                    &mut measure,
                )
                .expect("layout of a built tree cannot fail");
            let layout = taffy.layout(*cell).expect("solved");
            widest = widest.max(layout.size.width);
        }
        for cell in column {
            let mut style = taffy.style(*cell).expect("built").clone();
            style.size.width = length(widest);
            style.flex_basis = auto();
            style.flex_grow = 0.0;
            style.flex_shrink = 0.0;
            taffy
                .set_style(*cell, style)
                .expect("taffy tree building cannot fail");
        }
    }
    taffy
        .compute_layout_with_measure(
            viewport_node,
            Size {
                width: AvailableSpace::Definite(viewport.x),
                height: AvailableSpace::Definite(viewport.y),
            },
            &mut measure,
        )
        .expect("layout of a built tree cannot fail");
    result.measure_calls = measure_calls;

    let mut text_leaves = Vec::new();
    place(
        tree,
        &taffy,
        &map,
        &grids.rows,
        root,
        Vec2::ZERO,
        viewport,
        &mut text_leaves,
    );
    for (id, content) in text_leaves {
        let Some(node) = tree.node(id) else {
            continue;
        };
        let Some(text_node) = node.text_id else {
            continue;
        };
        let size = natural.get(&id).map(|metrics| metrics.size);
        let line = size.map(|size| size.x);
        let mut width = content.x;
        if let Some(least) = shrink_of(tree, id) {
            let tall = size.map_or(0.0, |size| size.y);
            let fit = shrink_fit(line.unwrap_or(0.0), Some(content.x), least).min(shrink_fit(
                tall,
                line_room(tree, id),
                least,
            ));
            if fit < 1.0
                && let (Some(text), Some(resolved)) = (&node.text, &node.resolved)
            {
                store.set_text(
                    text_node,
                    &text.text,
                    &one_line(&resolved.text, text_scale, fit),
                );
            }
            width = width.max(line.unwrap_or(0.0) * fit);
        } else if let Some(line) = line
            && line > width
            && holds(width, line)
        {
            width = line;
        }
        let laid = store.commit_layout(text_node, Vec2::new(width, content.y));
        // A run taller than its box shows no more of itself.
        if holds(content.y, laid.size.y)
            && let Some(node) = tree.node_mut(id)
        {
            node.content.overhang = laid.overhang;
        }
        result.commits += 1;
    }
    result
}

/// The scale a shrinking line `side` long, across or down, takes in `room`:
/// the largest at most 1 at which it fits, at least `least`; 1 without room
/// or a length.
fn shrink_fit(side: f32, room: Option<f32>, least: f32) -> f32 {
    match room {
        Some(room) if side > 0.0 && !holds(room, side) => (room / side).clamp(least, 1.0),
        _ => 1.0,
    }
}
