//! The `UiTree` resource (`D-125`): slots behind generational IDs, roots on
//! layers, building, queries, the behaviour flags, the interaction state and
//! the dirty flags. Every mutation is a method call that marks only what it
//! changes: text, visibility, an image's size and layout style mark layout
//! (and so paint); enabled, a tint, the clip flag, opacity, translation,
//! scale and a root's fade mark paint (M56), as a mesh's triangles do (M57),
//! and a shadow and raising a root (M58); the debug scale marks the debug
//! roots for layout (M58); hover, press and focus visibility mark the
//! widgets' styles; roles, names, keys, the behaviour flags and a root's
//! freeze mark nothing.

use std::collections::HashSet;

use glam::Vec2;

use crate::assets::SpriteAssetId;
use crate::text::{FontEpoch, StyledText, TextNodeId, TextStyle};

use super::anim::RunningTrack;
use super::id::{UiKey, WidgetId};
use super::look::States;
use super::node::{
    CursorIcon, ImageContent, Node, PointerSprite, Role, TextContent, UiLayer, UiShadow, UiVertex,
    Visibility, WidgetKind,
};
use super::prompt::Prompt;
use super::style::LayoutStyle;
use super::style::{Anchor, Grid, Sizing};
use super::theme::{self, Layers, ResolvedStyle, StyleOverrides, Theme, ThemeEpoch, WidgetState};

/// The key of the root that draws the pointer sprite (redo 7.17).
pub const POINTER_KEY: UiKey = UiKey::new("pointer");

/// The smallest scale [`UiTree::set_scale`] takes, and the composed scale
/// below which a subtree paints and hits nothing.
pub(crate) const MIN_SCALE: f32 = 1.0 / 64.0;

struct Slot {
    generation: u32,
    node: Option<Node>,
}

/// Something [`UiTree`] warns about once.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Warned {
    /// An image named a sprite the registry had not registered.
    Sprite(SpriteAssetId),
    /// A key set twice under one root.
    Key(UiKey),
    /// A text style name the theme lacked at a resolution.
    Style(Box<str>),
    /// A look name the theme lacked at a resolution.
    Look(Box<str>),
    /// A look named a sprite the registry had not registered.
    LookSprite(Box<str>),
}

/// Counts from one style resolution pass.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct StyleStats {
    /// Nodes resolved: the style-dirty ones, those under a parent whose text
    /// changed and those under a style-dirty one whose look has inks.
    pub(crate) resolved: u32,
    /// Resolved nodes whose text style changed in any property.
    pub(crate) text_changed: u32,
    /// Resolved nodes whose text style changed in a property that measures:
    /// anything but the colour.
    pub(crate) measurement_changed: u32,
}

/// Counts from one [`UiTree::layout`] pass.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayoutStats {
    /// Roots laid out: the dirty ones.
    pub roots_laid_out: u32,
    /// Nodes under those roots that were laid out.
    pub nodes_laid_out: u32,
    /// Calls the solver made into the text store's `measure`.
    pub measure_calls: u32,
    /// Text nodes committed.
    pub commits: u32,
}

impl std::ops::Add for LayoutStats {
    type Output = Self;

    /// The two passes' counts summed, saturating (redo 7.17): a harness's
    /// totals over many layouts.
    fn add(self, other: Self) -> Self {
        Self {
            roots_laid_out: self.roots_laid_out.saturating_add(other.roots_laid_out),
            nodes_laid_out: self.nodes_laid_out.saturating_add(other.nodes_laid_out),
            measure_calls: self.measure_calls.saturating_add(other.measure_calls),
            commits: self.commits.saturating_add(other.commits),
        }
    }
}

impl std::ops::AddAssign for LayoutStats {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

/// The work a widget waits on, from [`UiTree::widget_dirty`] (M57).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WidgetDirty {
    /// Its style resolves at the next layout.
    pub style: bool,
    /// A label's text node is set again at the next layout: new, changed
    /// text or a changed text style.
    pub text: bool,
    /// Its root is laid out at the next layout.
    pub layout: bool,
}

/// The UI: one `World` resource holding every root, on layers, with the
/// theme, focus and the solver state. Every mutation is a method call that
/// marks what it changes layout- or paint-dirty; nothing draws (`D-125`).
#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // Independent flags; no two are a state machine.
pub struct UiTree {
    slots: Vec<Slot>,
    free: Vec<u32>,
    /// Roots by layer, then insertion order.
    pub(crate) roots: Vec<WidgetId>,
    next_root_seq: u64,
    pub(crate) paint_dirty: bool,
    pub(crate) theme: Theme,
    pub(crate) theme_epoch: ThemeEpoch,
    /// The `ui_themes` ID the theme came from, for a reload to re-apply
    /// (Q9); `None` for the built-in theme or one set by hand. A boxed
    /// `str`, as the scales below are bare: the tree keeps its size, which
    /// the app re-inserts each frame it paints.
    pub(crate) theme_id: Option<Box<str>>,
    /// The viewport of the last layout pass; `None` before the first.
    pub(crate) viewport: Option<Vec2>,
    /// What the tree warned about, each once. One set, so a new kind of
    /// warning leaves the tree's size alone: the app re-inserts the tree
    /// each frame it paints.
    pub(crate) warned: HashSet<Warned>,
    /// The widget holding keyboard focus.
    pub(crate) focused: Option<WidgetId>,
    /// Text nodes of removed labels, freed at the next layout.
    pub(crate) pending_text_release: Vec<TextNodeId>,
    /// The store's font epoch at the last layout; `None` before the first.
    pub(crate) font_epoch: Option<FontEpoch>,
    /// Per focus scope entered, the focus left behind, restored when the
    /// scope is removed, hidden or collapsed.
    pub(crate) focus_return: Vec<(WidgetId, Option<WidgetId>)>,
    /// The widget under the pointer that the router hovers.
    pub(crate) hovered: Option<WidgetId>,
    /// The widget the router shows pressed.
    pub(crate) pressed: Option<WidgetId>,
    /// Whether focus is hidden, after pointer use; visible on a new tree.
    pub(crate) focus_hidden: bool,
    /// Whether the focused widget had no box when it took focus: the layout
    /// that gives it one scrolls it into view.
    pub(crate) focus_unplaced: bool,
    /// Whether every root but a debug one paints on whole pixels.
    pub(crate) snap: bool,
    /// The scale of the last [`Self::paint`]; translations round to its
    /// whole pixels, in hit testing too. `None` before the first.
    pub(crate) paint_scale: Option<f32>,
    /// Running animation tracks, in start order (M56).
    pub(crate) tracks: Vec<RunningTrack>,
    /// Labels' prompts (M56).
    pub(crate) prompts: Vec<Prompt>,
    /// The text scale (M56); 0, never set, reads 1.
    pub(crate) text_scale: f32,
    /// Roots whose text runs the next [`Self::paint_prewarm`] paints (M56).
    pub(crate) prewarm_roots: Vec<WidgetId>,
    /// The debug layers' scale as set (M58); 0, never set, reads 1.
    pub(crate) debug_scale: f32,
    /// The debug scale of the last layout pass, which the debug roots' rects
    /// are in; `None` before the first.
    pub(crate) laid_debug_scale: Option<f32>,
}

impl std::fmt::Debug for UiTree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UiTree")
            .field(
                "nodes",
                &self.slots.iter().filter(|s| s.node.is_some()).count(),
            )
            .field("roots", &self.roots)
            .field("paint_dirty", &self.paint_dirty)
            .finish_non_exhaustive()
    }
}

impl UiTree {
    /// An empty tree with the built-in theme.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // ---- slots ----

    pub(crate) fn node(&self, id: WidgetId) -> Option<&Node> {
        self.slots
            .get(id.index() as usize)
            .filter(|slot| slot.generation == id.generation())
            .and_then(|slot| slot.node.as_ref())
    }

    pub(crate) fn node_mut(&mut self, id: WidgetId) -> Option<&mut Node> {
        self.slots
            .get_mut(id.index() as usize)
            .filter(|slot| slot.generation == id.generation())
            .and_then(|slot| slot.node.as_mut())
    }

    fn insert(&mut self, make: impl FnOnce(WidgetId) -> Node) -> WidgetId {
        if let Some(index) = self.free.pop() {
            let slot = &mut self.slots[index as usize];
            let id = WidgetId::new(index, slot.generation);
            slot.node = Some(make(id));
            return id;
        }
        let index = u32::try_from(self.slots.len()).expect("widget count fits in u32");
        let id = WidgetId::new(index, 0);
        self.slots.push(Slot {
            generation: 0,
            node: Some(make(id)),
        });
        id
    }

    /// Frees `id`'s slot; its generation moves on.
    fn release(&mut self, id: WidgetId) -> Option<Node> {
        let slot = self.slots.get_mut(id.index() as usize)?;
        if slot.generation != id.generation() {
            return None;
        }
        let node = slot.node.take()?;
        slot.generation = slot.generation.wrapping_add(1);
        self.free.push(id.index());
        Some(node)
    }

    // ---- dirt ----

    /// Marks `id`'s root for the next layout pass, and paint with it.
    pub(crate) fn mark_layout_dirty(&mut self, id: WidgetId) {
        let Some(root) = self.node(id).map(|node| node.root) else {
            return;
        };
        if let Some(root) = self.node_mut(root) {
            root.layout_dirty = true;
        }
        self.paint_dirty = true;
    }

    pub(crate) fn mark_paint_dirty(&mut self) {
        self.paint_dirty = true;
    }

    /// Whether any root needs a layout pass.
    #[must_use]
    pub fn is_layout_dirty(&self) -> bool {
        self.roots
            .iter()
            .any(|root| self.node(*root).is_some_and(|node| node.layout_dirty))
    }

    /// Whether anything changed since [`Self::clear_paint_dirty`]. M2's
    /// extract reads it after the layout pass.
    #[must_use]
    pub fn is_paint_dirty(&self) -> bool {
        self.paint_dirty
    }

    /// Marks the tree painted.
    pub fn clear_paint_dirty(&mut self) {
        self.paint_dirty = false;
    }

    // ---- building ----

    /// A new root panel on `layer`. Roots on the same layer keep their
    /// insertion order, a later root in front, until [`Self::raise`] moves
    /// one.
    pub fn add_root(&mut self, layer: UiLayer, style: LayoutStyle) -> WidgetId {
        let seq = self.next_root_seq;
        self.next_root_seq += 1;
        let id = self.insert(|id| {
            let mut node = Node::new(WidgetKind::Panel, None, id, layer, style);
            node.root_seq = seq;
            node
        });
        let at = self
            .roots
            .iter()
            .position(|root| self.node(*root).is_some_and(|node| node.layer > layer))
            .unwrap_or(self.roots.len());
        self.roots.insert(at, id);
        self.paint_dirty = true;
        id
    }

    /// Moves `root` after the other roots of its layer (M58), so it paints
    /// over them and hit testing finds it first. Returns whether the order
    /// changed, and then marks paint; `false` for a root already in front or
    /// a widget that is not a root. The router raises a
    /// [`Role::Window`] root on a primary press over it.
    pub fn raise(&mut self, root: WidgetId) -> bool {
        let Some(layer) = self
            .node(root)
            .filter(|node| node.parent.is_none())
            .map(|node| node.layer)
        else {
            return false;
        };
        let Some(from) = self.roots.iter().position(|id| *id == root) else {
            return false;
        };
        let end = self.roots[from..]
            .iter()
            .position(|id| self.node(*id).is_some_and(|node| node.layer != layer))
            .map_or(self.roots.len(), |offset| from + offset);
        if from + 1 == end {
            return false;
        }
        self.roots[from..end].rotate_left(1);
        self.paint_dirty = true;
        true
    }

    pub(crate) fn add_child(
        &mut self,
        parent: WidgetId,
        kind: WidgetKind,
        style: LayoutStyle,
    ) -> WidgetId {
        let (root, layer) = self.node(parent).map_or_else(
            || panic!("UiTree: parent {parent:?} is not in the tree"),
            |node| {
                assert!(
                    !node.kind.is_leaf(),
                    "UiTree: a {:?} holds no children ({parent:?})",
                    node.kind
                );
                (node.root, node.layer)
            },
        );
        let id = self.insert(|_| Node::new(kind, Some(parent), root, layer, style));
        if let Some(parent) = self.node_mut(parent) {
            parent.children.push(id);
        }
        self.mark_layout_dirty(id);
        self.mark_style_dirty(id);
        id
    }

    /// A panel under `parent`. Panics when `parent` is not in the tree.
    pub fn panel(&mut self, parent: WidgetId, style: LayoutStyle) -> WidgetId {
        self.add_child(parent, WidgetKind::Panel, style)
    }

    /// A layout-only panel under `parent`: a bare panel ([`Self::set_bare`]),
    /// which paints no surface and no border under any theme, only what its
    /// own overrides set. Panics when `parent` is not in the tree.
    pub fn group(&mut self, parent: WidgetId, style: LayoutStyle) -> WidgetId {
        let id = self.panel(parent, style);
        self.set_bare(id, true);
        id
    }

    /// A label under `parent` with `text`. Panics when `parent` is not in
    /// the tree.
    pub fn label(&mut self, parent: WidgetId, text: impl Into<StyledText>) -> WidgetId {
        let id = self.add_child(parent, WidgetKind::Label, LayoutStyle::default());
        if let Some(node) = self.node_mut(id) {
            node.text = Some(TextContent::new(text.into()));
        }
        id
    }

    /// A button under `parent`: a `Button` holding one `Label` with `text`,
    /// focusable and interactive. Its text inherits the button's text style
    /// (w01 §14). Panics when `parent` is not in the tree.
    pub fn button(&mut self, parent: WidgetId, text: impl Into<StyledText>) -> WidgetId {
        let id = self.add_child(parent, WidgetKind::Button, LayoutStyle::default());
        self.label(id, text);
        id
    }

    /// An image under `parent`: a leaf drawing `sprite` stretched into its
    /// box, or nine-sliced when the sprite has insets. An `Auto` axis takes
    /// `natural_size` (Q4); the tint starts opaque white. Panics when
    /// `parent` is not in the tree.
    pub fn image(
        &mut self,
        parent: WidgetId,
        sprite: SpriteAssetId,
        natural_size: Vec2,
        style: LayoutStyle,
    ) -> WidgetId {
        let id = self.add_child(parent, WidgetKind::Image, style);
        if let Some(node) = self.node_mut(id) {
            node.image = Some(ImageContent {
                sprite,
                natural_size,
                tint: [255, 255, 255, 255],
            });
        }
        id
    }

    /// Replaces an image's sprite and natural size: marks layout when the
    /// size changed, paint when only the sprite did, nothing when both are
    /// equal. Does nothing for a widget that is not an image.
    pub fn set_image(&mut self, id: WidgetId, sprite: SpriteAssetId, natural_size: Vec2) {
        let Some(image) = self.node_mut(id).and_then(|node| node.image.as_mut()) else {
            return;
        };
        let size_changed = image.natural_size != natural_size;
        let sprite_changed = image.sprite != sprite;
        image.sprite = sprite;
        image.natural_size = natural_size;
        if size_changed {
            self.mark_layout_dirty(id);
        } else if sprite_changed {
            self.mark_paint_dirty();
        }
    }

    /// The first image at or under `id`, depth first: its sprite, its
    /// laid-out size (its natural size before a layout) and its tint, for a
    /// drag's ghost (`D-317`).
    pub(crate) fn first_image(&self, id: WidgetId) -> Option<(SpriteAssetId, Vec2, [u8; 4])> {
        let node = self.node(id)?;
        if let Some(image) = node.image {
            let size = node.rect.map_or(image.natural_size, |rect| rect.size());
            return Some((image.sprite, size, image.tint));
        }
        node.children
            .iter()
            .find_map(|child| self.first_image(*child))
    }

    /// An image's sprite; `None` for a widget that is not an image.
    #[must_use]
    pub fn image_sprite(&self, id: WidgetId) -> Option<SpriteAssetId> {
        self.node(id)?.image.map(|image| image.sprite)
    }

    /// Sets the colour an image's pixels are multiplied by. Marks paint; an
    /// equal tint marks nothing.
    pub fn set_image_tint(&mut self, id: WidgetId, tint: [u8; 4]) {
        let Some(image) = self.node_mut(id).and_then(|node| node.image.as_mut()) else {
            return;
        };
        if image.tint == tint {
            return;
        }
        image.tint = tint;
        self.mark_paint_dirty();
    }

    /// A mesh under `parent` (M57): a leaf drawing the triangles
    /// [`Self::set_mesh`] gives it, over its own box, which takes the panel's
    /// kind style. It has no natural size, so an `Auto` axis measures 0; it
    /// starts with no triangle. Panics when `parent` is not in the tree.
    pub fn mesh(&mut self, parent: WidgetId, style: LayoutStyle) -> WidgetId {
        self.add_child(parent, WidgetKind::Mesh, style)
    }

    /// Replaces a mesh's triangles: every three of `vertices` make one, in
    /// fractions of the widget's box. Keeps the whole triangles whose six
    /// coordinates are finite and drops a trailing partial one. Returns
    /// whether the stored mesh changed, and then marks paint, never layout;
    /// does nothing for a widget that is not a mesh.
    pub fn set_mesh(&mut self, id: WidgetId, vertices: &[UiVertex]) -> bool {
        let Some(node) = self
            .node_mut(id)
            .filter(|node| node.kind == WidgetKind::Mesh)
        else {
            return false;
        };
        let (triangles, _partial) = vertices.as_chunks::<3>();
        let kept = triangles
            .iter()
            .filter(|triangle| triangle.iter().all(|vertex| vertex.position.is_finite()));
        if kept.clone().flatten().eq(node.mesh.iter()) {
            return false;
        }
        node.mesh.clear();
        node.mesh.extend(kept.flatten().copied());
        self.mark_paint_dirty();
        true
    }

    /// A mesh's stored triangles; empty for a widget that is not a mesh.
    #[must_use]
    pub fn mesh_vertices(&self, id: WidgetId) -> &[UiVertex] {
        self.node(id).map_or(&[], |node| node.mesh.as_slice())
    }

    /// Keeps `id`'s children's paint inside its box: the paint list clips
    /// them to the intersection of the box and the enclosing clip, and skips
    /// them when it is empty. Off by default; roots are clipped by the
    /// viewport alone (Q6). Marks paint; an equal flag marks nothing.
    pub fn set_clip_children(&mut self, id: WidgetId, on: bool) {
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.clip_children == on {
            return;
        }
        node.clip_children = on;
        self.mark_paint_dirty();
    }

    /// Whether `id` clips its children's paint; `false` for an invalid ID.
    #[must_use]
    pub fn clips_children(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|node| node.clip_children)
    }

    /// Removes `id` and its subtree. Focus, hover and a press held inside it
    /// are released, focus going back to where it was when a scope removed
    /// with it was entered, its animation tracks are dropped, and its text
    /// nodes are freed at the next layout. An invalid ID does nothing.
    pub fn remove(&mut self, id: WidgetId) {
        let Some(parent) = self.node(id).map(|node| node.parent) else {
            return;
        };
        if let Some(parent) = parent {
            self.mark_layout_dirty(parent);
            if let Some(parent) = self.node_mut(parent) {
                parent.children.retain(|child| *child != id);
            }
        } else {
            self.roots.retain(|root| *root != id);
            self.paint_dirty = true;
        }
        let mut stack = vec![id];
        let mut removed = Vec::new();
        while let Some(current) = stack.pop() {
            if self.focused == Some(current) {
                self.set_focused(None);
            }
            if self.hovered == Some(current) {
                self.hovered = None;
            }
            if self.pressed == Some(current) {
                self.pressed = None;
            }
            removed.push(current);
            if let Some(node) = self.release(current) {
                if let Some(text_node) = node.text_id {
                    self.pending_text_release.push(text_node);
                }
                if let Some(super::control::Control::Field(field)) = &node.control
                    && let Some(scratch) = field.scratch
                {
                    self.pending_text_release.push(scratch);
                }
                stack.extend(node.children);
            }
        }
        self.focus_after_removal(&removed);
        if !self.tracks.is_empty() {
            let mut tracks = std::mem::take(&mut self.tracks);
            tracks.retain(|running| self.contains(running.widget));
            self.tracks = tracks;
        }
        if !self.prompts.is_empty() {
            let mut prompts = std::mem::take(&mut self.prompts);
            prompts.retain(|prompt| self.contains(prompt.label));
            self.prompts = prompts;
        }
    }

    // ---- queries ----

    /// Whether `id` names a widget in the tree.
    #[must_use]
    pub fn contains(&self, id: WidgetId) -> bool {
        self.node(id).is_some()
    }

    /// The parent; `None` for a root or an invalid ID.
    #[must_use]
    pub fn parent(&self, id: WidgetId) -> Option<WidgetId> {
        self.node(id)?.parent
    }

    /// Children in sibling order; empty for an invalid ID.
    #[must_use]
    pub fn children(&self, id: WidgetId) -> &[WidgetId] {
        self.node(id).map_or(&[], |node| node.children.as_slice())
    }

    /// Roots by layer, then insertion order.
    #[must_use]
    pub fn roots(&self) -> &[WidgetId] {
        &self.roots
    }

    /// The widget's kind.
    #[must_use]
    pub fn kind(&self, id: WidgetId) -> Option<WidgetKind> {
        self.node(id).map(|node| node.kind)
    }

    /// The layer of the widget's root.
    #[must_use]
    pub fn layer(&self, id: WidgetId) -> Option<UiLayer> {
        self.node(id).map(|node| node.layer)
    }

    /// The root `id` belongs to; itself for a root.
    #[must_use]
    pub fn root_of(&self, id: WidgetId) -> Option<WidgetId> {
        self.node(id).map(|node| node.root)
    }

    // ---- text ----

    /// The node that holds `id`'s text: a label itself, a button's label.
    pub(crate) fn text_holder(&self, id: WidgetId) -> Option<WidgetId> {
        let node = self.node(id)?;
        match node.kind {
            WidgetKind::Label => Some(id),
            WidgetKind::Button => node.children.first().copied(),
            WidgetKind::Panel
            | WidgetKind::Image
            | WidgetKind::Toggle
            | WidgetKind::Slider
            | WidgetKind::Mesh
            | WidgetKind::TextField => None,
        }
    }

    /// Sets a label's or a button's text and clears its prompt (M56).
    /// Returns `false`, and marks nothing, when the text is equal
    /// (compare-on-write, w01 §2) or `id` holds no text.
    pub fn set_text(&mut self, id: WidgetId, text: impl Into<StyledText>) -> bool {
        let Some(target) = self.text_holder(id) else {
            return false;
        };
        if !self.prompts.is_empty() {
            self.prompts.retain(|prompt| prompt.label != target);
        }
        self.replace_text(target, text.into())
    }

    /// [`Self::set_text`] for one plain span (w01 §14's allocation-free
    /// values): a label, or a button's label, already holding `text` as one
    /// span with no overrides returns `false` without allocating, so a live
    /// value written with `write!` into a retained `String` costs a format
    /// and a compare. Clears the label's prompt.
    pub fn set_plain_text(&mut self, id: WidgetId, text: &str) -> bool {
        let Some(target) = self.text_holder(id) else {
            return false;
        };
        let equal = self
            .node(target)
            .and_then(|node| node.text.as_ref())
            .is_some_and(|content| match content.text.spans.as_slice() {
                [span] => {
                    span.text == text
                        && span.weight.is_none()
                        && span.italic.is_none()
                        && span.color.is_none()
                }
                _ => false,
            });
        if equal {
            if !self.prompts.is_empty() {
                self.prompts.retain(|prompt| prompt.label != target);
            }
            return false;
        }
        self.set_text(id, text)
    }

    /// Sets the text of `target`, a label, keeping its prompt.
    pub(crate) fn replace_text(&mut self, target: WidgetId, text: StyledText) -> bool {
        let Some(node) = self.node_mut(target) else {
            return false;
        };
        if node
            .text
            .as_ref()
            .is_some_and(|current| current.text == text)
        {
            return false;
        }
        node.text = Some(TextContent::new(text));
        node.text_stale = true;
        self.mark_layout_dirty(target);
        true
    }

    /// A label's text, or a button's label's.
    #[must_use]
    pub fn text(&self, id: WidgetId) -> Option<&StyledText> {
        let target = self.text_holder(id)?;
        self.node(target)?
            .text
            .as_ref()
            .map(|content| &content.text)
    }

    /// A label's or a button's text, its spans joined, whatever accessible
    /// name is set; empty for a widget that holds no text.
    #[must_use]
    pub fn plain_text(&self, id: WidgetId) -> String {
        self.text_holder(id)
            .and_then(|target| self.node(target)?.text.as_ref())
            .map(|content| content.flat.clone())
            .unwrap_or_default()
    }

    // ---- text scale (M56) ----

    /// Sets the scale every label's text size and line height take, and the
    /// controls whose natural size follows the line height, beside the UI
    /// scale, on the `Game` and `GamePopup` layers; the debug layers skip it
    /// (M58). Clamped to 0.25..=4.0, a value that is not finite or not
    /// positive ignored. Resolved styles and their inheritance stay
    /// unscaled; the scale applies where a label's text node is set. A
    /// change marks every game-layer label for a new text node set and every
    /// game-layer root for layout; an equal value marks nothing.
    pub fn set_text_scale(&mut self, scale: f32) {
        if !scale.is_finite() || scale <= 0.0 {
            return;
        }
        let scale = scale.clamp(0.25, 4.0);
        if self.text_scale() == scale {
            return;
        }
        self.text_scale = scale;
        for slot in &mut self.slots {
            if let Some(node) = &mut slot.node
                && !node.layer.is_debug()
            {
                node.text_stale |= node.kind == WidgetKind::Label;
                node.layout_dirty |= node.parent.is_none();
            }
        }
        self.paint_dirty = true;
    }

    /// The text scale; 1 on a new tree.
    #[must_use]
    pub fn text_scale(&self) -> f32 {
        if self.text_scale > 0.0 {
            self.text_scale
        } else {
            1.0
        }
    }

    /// The text scale labels and controls on `layer` take: the text scale on
    /// the game layers, 1 on the debug layers (M58).
    pub(crate) fn layer_text_scale(&self, layer: UiLayer) -> f32 {
        if layer.is_debug() {
            1.0
        } else {
            self.text_scale()
        }
    }

    // ---- debug scale (M58) ----

    /// Sets how many of the tree's UI units one unit of a `Debug` or
    /// `DebugPopup` root spans: such a root lays out in the viewport divided
    /// by it, and paints and is hit at the paint scale times it, so the
    /// debug layers keep a size of their own whatever scale the game's UI
    /// takes. Clamped to 1/64..=64 and otherwise kept as given, not rounded;
    /// a value that is not finite or not positive is ignored. A change marks
    /// the debug roots for layout and the tree for paint; an equal value
    /// marks nothing.
    pub fn set_debug_scale(&mut self, scale: f32) {
        if !scale.is_finite() || scale <= 0.0 {
            return;
        }
        let scale = scale.clamp(MIN_SCALE, 1.0 / MIN_SCALE);
        if self.debug_scale() == scale {
            return;
        }
        self.debug_scale = scale;
        for slot in &mut self.slots {
            if let Some(node) = &mut slot.node
                && node.layer.is_debug()
            {
                node.layout_dirty |= node.parent.is_none();
            }
        }
        self.paint_dirty = true;
    }

    /// The debug layers' scale; 1 on a new tree.
    #[must_use]
    pub fn debug_scale(&self) -> f32 {
        if self.debug_scale > 0.0 {
            self.debug_scale
        } else {
            1.0
        }
    }

    /// How many tree units one unit of a root on `layer` spans in the last
    /// layout: the debug scale it used on the debug layers, 1 on the game
    /// layers.
    pub(crate) fn layer_scale(&self, layer: UiLayer) -> f32 {
        if layer.is_debug() {
            self.laid_debug_scale.unwrap_or(1.0)
        } else {
            1.0
        }
    }

    // ---- layout style ----

    /// Replaces the layout style; an equal style marks nothing.
    pub fn set_layout_style(&mut self, id: WidgetId, style: LayoutStyle) {
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.layout_style == style {
            return;
        }
        node.layout_style = style;
        self.mark_layout_dirty(id);
    }

    /// The layout style.
    #[must_use]
    pub fn layout_style(&self, id: WidgetId) -> Option<&LayoutStyle> {
        self.node(id).map(|node| &node.layout_style)
    }

    /// Lays `id`'s flowed children out in `grid`'s rows and columns, or
    /// clears its grid with `None`; marks layout when it changes. False,
    /// changing nothing, for an invalid ID, a leaf kind or a node holding a
    /// toggle, slider or text field.
    pub fn set_grid(&mut self, id: WidgetId, grid: Option<Grid>) -> bool {
        let Some(node) = self.node_mut(id) else {
            return false;
        };
        if node.kind.is_leaf()
            || node
                .control
                .as_ref()
                .is_some_and(|control| control.grid().is_none())
        {
            return false;
        }
        let next = grid.map(|grid| super::control::Control::Grid(Box::new(grid)));
        if node.control == next {
            return true;
        }
        node.control = next;
        self.mark_layout_dirty(id);
        true
    }

    /// The grid `id` lays its children out in, when it has one.
    #[must_use]
    pub fn grid(&self, id: WidgetId) -> Option<&Grid> {
        self.node(id)?.control.as_ref()?.grid()
    }

    /// Edits the layout style in place: `edit` runs on a copy, which is set,
    /// marking layout, only when it differs. Does nothing for an invalid ID.
    pub fn edit_layout(&mut self, id: WidgetId, edit: impl FnOnce(&mut LayoutStyle)) {
        let Some(mut style) = self.layout_style(id).cloned() else {
            return;
        };
        edit(&mut style);
        self.set_layout_style(id, style);
    }

    // ---- paint-only properties (M56) ----

    /// Sets the opacity multiplied into the alpha of everything `id` and
    /// its subtree paint, clamped to 0..=1; NaN is ignored. A subtree at
    /// alpha 0 paints nothing and is still hit. Marks paint, never layout;
    /// an equal value marks nothing.
    pub fn set_opacity(&mut self, id: WidgetId, opacity: f32) {
        if opacity.is_nan() {
            return;
        }
        let opacity = opacity.clamp(0.0, 1.0);
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.opacity == opacity {
            return;
        }
        node.opacity = opacity;
        self.mark_paint_dirty();
    }

    /// The opacity set on `id` itself; `None` for an invalid ID.
    #[must_use]
    pub fn opacity(&self, id: WidgetId) -> Option<f32> {
        self.node(id).map(|node| node.opacity)
    }

    /// Moves `id` and its subtree by `translation` UI units in paint and hit
    /// testing, rounded to whole physical pixels at the paint scale; layout
    /// and directional focus keep the committed boxes. A non-finite value is
    /// ignored. Marks paint, never layout; an equal value marks nothing.
    pub fn set_translation(&mut self, id: WidgetId, translation: Vec2) {
        if !translation.is_finite() {
            return;
        }
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.translation == translation {
            return;
        }
        node.translation = translation;
        self.mark_paint_dirty();
    }

    /// The translation set on `id` itself; `None` for an invalid ID.
    #[must_use]
    pub fn translation(&self, id: WidgetId) -> Option<Vec2> {
        self.node(id).map(|node| node.translation)
    }

    /// Scales `id` and its subtree about its layout centre in paint and hit
    /// testing, clamped to 1/64..=64; a value that is not finite or not
    /// positive is ignored. Text draws at the composed scale rounded down to
    /// a multiple of 1/32, so it never outgrows its box; a subtree whose
    /// composed scale is below 1/64 paints and hits nothing. Marks paint,
    /// never layout; an equal value marks nothing.
    pub fn set_scale(&mut self, id: WidgetId, scale: f32) {
        if !scale.is_finite() || scale <= 0.0 {
            return;
        }
        let scale = scale.clamp(MIN_SCALE, 1.0 / MIN_SCALE);
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.scale == scale {
            return;
        }
        node.scale = scale;
        self.mark_paint_dirty();
    }

    /// The scale set on `id` itself; `None` for an invalid ID.
    #[must_use]
    pub fn scale(&self, id: WidgetId) -> Option<f32> {
        self.node(id).map(|node| node.scale)
    }

    /// Sets the shadow `id` paints under its box, or clears it with `None`
    /// (M58): one mesh before the box, under the node's map and opacity and
    /// in the clip the box paints in. Marks paint, never layout; an equal
    /// value marks nothing.
    pub fn set_shadow(&mut self, id: WidgetId, shadow: Option<UiShadow>) {
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.shadow == shadow {
            return;
        }
        node.shadow = shadow;
        self.mark_paint_dirty();
    }

    /// The shadow set on `id`; `None` when none is set or for an invalid ID.
    #[must_use]
    pub fn shadow(&self, id: WidgetId) -> Option<UiShadow> {
        self.node(id)?.shadow
    }

    /// Sets a root's fade, multiplied into its paint as opacity is and
    /// clamped to 0..=1; NaN is ignored. The state stack sets it during a
    /// screen transition, and a game may too. Does nothing for a widget that
    /// is not a root. Marks paint; an equal value marks nothing.
    pub fn set_fade(&mut self, root: WidgetId, fade: f32) {
        if fade.is_nan() {
            return;
        }
        let fade = fade.clamp(0.0, 1.0);
        let Some(node) = self.node_mut(root) else {
            return;
        };
        if node.parent.is_some() || node.fade == fade {
            return;
        }
        node.fade = fade;
        self.mark_paint_dirty();
    }

    /// A root's fade; `None` for any other widget or an invalid ID.
    #[must_use]
    pub fn fade(&self, root: WidgetId) -> Option<f32> {
        self.node(root)
            .filter(|node| node.parent.is_none())
            .map(|node| node.fade)
    }

    /// Freezes a root, or thaws it (M56): a frozen root keeps its look, is
    /// hit and blocks what is behind it, and a press over it is the UI's,
    /// but its widgets take no press, activation, value change or focus
    /// move, a press one held is cancelled at the next routing, and no
    /// `ui_*` action acts in it. A frozen modal root still takes every key
    /// press. Does nothing for a widget that is not a root. Marks nothing.
    pub fn set_frozen(&mut self, root: WidgetId, frozen: bool) {
        if let Some(node) = self.node_mut(root)
            && node.parent.is_none()
        {
            node.frozen = frozen;
        }
    }

    /// Whether `id` is a frozen root; `false` for any other widget or an
    /// invalid ID.
    #[must_use]
    pub fn frozen(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|node| node.frozen)
    }

    // ---- flags ----

    /// Shows, hides (keeping the box) or collapses `id` and its subtree.
    /// Hiding or collapsing releases focus, hover and a press held inside it;
    /// focus goes back to where it was when a scope under `id` was entered,
    /// as [`Self::remove`] does (`D-149`).
    pub fn set_visibility(&mut self, id: WidgetId, visibility: Visibility) {
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.visibility == visibility {
            return;
        }
        node.visibility = visibility;
        if visibility != Visibility::Visible {
            self.drop_pointer_under(id);
            self.hide_focus_under(id);
        }
        self.mark_layout_dirty(id);
    }

    /// The widget's own visibility, not its ancestors'.
    #[must_use]
    pub fn visibility(&self, id: WidgetId) -> Option<Visibility> {
        self.node(id).map(|node| node.visibility)
    }

    /// Enables or disables `id`. A disabled widget keeps its box and blocks
    /// what is behind it; it and every widget inside it take no focus,
    /// press or click (`D-125`), so disabling releases the focus, hover and
    /// press held anywhere under it. It and every widget inside it apply
    /// their `disabled` variants (M56). Marks paint, and the subtree's
    /// styles for the next resolution, which relayouts its root when a
    /// `disabled` variant changes how text measures.
    pub fn set_enabled(&mut self, id: WidgetId, enabled: bool) {
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.enabled == enabled {
            return;
        }
        node.enabled = enabled;
        if !enabled {
            if self
                .focused
                .is_some_and(|focused| self.is_within(focused, id))
            {
                self.set_focused(None);
            }
            self.drop_pointer_under(id);
        }
        self.mark_subtree_style_dirty(id);
        self.mark_paint_dirty();
    }

    /// Whether `id` itself is enabled, whatever its ancestors are; `false`
    /// for an invalid ID.
    #[must_use]
    pub fn enabled(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|node| node.enabled)
    }

    /// Sets the accessibility role. Marks nothing.
    pub fn set_role(&mut self, id: WidgetId, role: Role) {
        if let Some(node) = self.node_mut(id) {
            node.role = role;
        }
    }

    /// The accessibility role.
    #[must_use]
    pub fn role(&self, id: WidgetId) -> Option<Role> {
        self.node(id).map(|node| node.role)
    }

    /// Sets the name assistive technology would read, or clears it so a
    /// label's or button's text is the name again. Marks nothing.
    pub fn set_accessible_name(&mut self, id: WidgetId, name: Option<String>) {
        if let Some(node) = self.node_mut(id) {
            node.accessible_name = name;
        }
    }

    /// The accessible name: the one set, else a label's text or a button's
    /// label's text.
    #[must_use]
    pub fn accessible_name(&self, id: WidgetId) -> Option<&str> {
        let node = self.node(id)?;
        if let Some(name) = &node.accessible_name {
            return Some(name);
        }
        let target = self.text_holder(id)?;
        self.node(target)?
            .text
            .as_ref()
            .map(|content| content.flat.as_str())
    }

    /// Marks `id` as a widget the pointer acts on (`D-149`): a hit's target
    /// is its nearest enabled interactive ancestor-or-self, which hovers,
    /// presses and gets the `UiEvent`s. Buttons start interactive. Marks
    /// nothing.
    pub fn set_interactive(&mut self, id: WidgetId, on: bool) {
        if let Some(node) = self.node_mut(id) {
            node.interactive = on;
        }
    }

    /// Whether `id` is interactive; `false` for an invalid ID.
    #[must_use]
    pub fn interactive(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|node| node.interactive)
    }

    /// Lets `id` take keyboard focus. Marks nothing, except that the focused
    /// widget made unfocusable loses focus.
    pub fn set_focusable(&mut self, id: WidgetId, on: bool) {
        if let Some(node) = self.node_mut(id) {
            node.focusable = on;
        }
        if !on && self.focused == Some(id) {
            self.set_focused(None);
        }
    }

    /// Whether `id` may take focus; `false` for an invalid ID.
    #[must_use]
    pub fn focusable(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|node| node.focusable)
    }

    /// Keeps `focus_next` and `focus_prev` inside `id`'s subtree while focus
    /// is in it. Marks nothing.
    pub fn set_focus_scope(&mut self, id: WidgetId, on: bool) {
        if let Some(node) = self.node_mut(id) {
            node.focus_scope = on;
        }
    }

    /// Whether `id` is a focus scope; `false` for an invalid ID.
    #[must_use]
    pub fn focus_scope(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|node| node.focus_scope)
    }

    /// Whether the pointer sees `id`; off for pointer-transparent HUD text
    /// (w01 §6). Marks nothing.
    pub fn set_hit_testable(&mut self, id: WidgetId, on: bool) {
        if let Some(node) = self.node_mut(id) {
            node.hit_testable = on;
        }
    }

    /// Whether the pointer sees `id`; `false` for an invalid ID.
    #[must_use]
    pub fn hit_testable(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|node| node.hit_testable)
    }

    /// Makes `root` modal, or not (`D-149`). While a modal root is visible and
    /// laid out it blocks every root below it in hit order
    /// ([`Self::hit_test`]); roots above it, Debug roots among them, still
    /// hit, and the router gives the UI every key press. Does nothing for a
    /// widget that is not a root. Marks nothing.
    pub fn set_modal(&mut self, root: WidgetId, on: bool) {
        if let Some(node) = self.node_mut(root)
            && node.parent.is_none()
        {
            node.modal = on;
        }
    }

    /// Whether `id` is a modal root; `false` for any other widget or an
    /// invalid ID.
    #[must_use]
    pub fn modal(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|node| node.modal)
    }

    /// Sets the system cursor the pointer shows over `id` and over the
    /// widgets under it that set none, or clears it with `None` so `id`
    /// shows its nearest ancestor's (`D-149`). Marks nothing.
    pub fn set_cursor(&mut self, id: WidgetId, cursor: Option<CursorIcon>) {
        if let Some(node) = self.node_mut(id) {
            node.cursor = cursor;
        }
    }

    /// The cursor set on `id` itself, not inherited; `None` when none is set
    /// or for an invalid ID.
    #[must_use]
    pub fn cursor(&self, id: WidgetId) -> Option<CursorIcon> {
        self.node(id)?.cursor
    }

    // ---- interaction state ----

    /// The widget the pointer hovers: the target under it, or the captured
    /// widget while the pointer is over it (`D-149`). The router sets it;
    /// removal, hiding and disabling clear it.
    #[must_use]
    pub fn hovered(&self) -> Option<WidgetId> {
        self.hovered
    }

    /// The widget shown pressed: the captured widget while the pointer is
    /// over it (`D-149`). The router sets it; removal, hiding and disabling
    /// clear it.
    #[must_use]
    pub fn pressed(&self) -> Option<WidgetId> {
        self.pressed
    }

    /// Whether focus is visible, so the focused widget layers its `focused`
    /// variant: after keyboard use, not after pointer use (`D-149`). True on
    /// a new tree, so a focus set at build shows.
    #[must_use]
    pub fn focus_visible(&self) -> bool {
        !self.focus_hidden
    }

    /// Moves the hover to `next`, marking both widgets' styles.
    pub(crate) fn set_hovered(&mut self, next: Option<WidgetId>) {
        if self.hovered == next {
            return;
        }
        if let Some(previous) = self.hovered {
            self.mark_style_dirty(previous);
        }
        self.hovered = next;
        if let Some(next) = next {
            self.mark_style_dirty(next);
        }
    }

    /// Moves the press to `next`, marking both widgets' styles.
    pub(crate) fn set_pressed(&mut self, next: Option<WidgetId>) {
        if self.pressed == next {
            return;
        }
        if let Some(previous) = self.pressed {
            self.mark_style_dirty(previous);
        }
        self.pressed = next;
        if let Some(next) = next {
            self.mark_style_dirty(next);
        }
    }

    /// Shows or hides focus, marking the focused widget's style.
    pub(crate) fn set_focus_visible(&mut self, visible: bool) {
        let hidden = !visible;
        if self.focus_hidden == hidden {
            return;
        }
        self.focus_hidden = hidden;
        if let Some(focused) = self.focused {
            self.mark_style_dirty(focused);
        }
    }

    /// Clears the hover and the press when they sit on `id` or under it; for
    /// a widget that was hidden or collapsed.
    fn drop_pointer_under(&mut self, id: WidgetId) {
        if self
            .hovered
            .is_some_and(|hovered| self.is_within(hovered, id))
        {
            self.set_hovered(None);
        }
        if self
            .pressed
            .is_some_and(|pressed| self.is_within(pressed, id))
        {
            self.set_pressed(None);
        }
    }

    // ---- theme and style ----

    /// The theme.
    #[must_use]
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Replaces the theme: bumps the epoch, marks every node for resolution
    /// and every root for layout. The tree then follows no theme asset
    /// ([`Self::theme_id`] is `None`) until [`Self::set_theme_asset`].
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme_id = None;
        self.apply_theme(theme);
    }

    /// [`Self::set_theme`] with the `ui_themes` ID `theme` was loaded from,
    /// so a reload of that asset re-applies it to this tree (Q9).
    pub fn set_theme_asset(&mut self, id: &str, theme: Theme) {
        self.theme_id = Some(id.into());
        self.apply_theme(theme);
    }

    fn apply_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.theme_epoch = self.theme_epoch.next();
        for slot in &mut self.slots {
            if let Some(node) = &mut slot.node {
                node.style_dirty = true;
                node.style_dirty_subtree = true;
                node.layout_dirty = true;
            }
        }
        self.paint_dirty = true;
    }

    /// The `ui_themes` ID the theme came from; `None` for the built-in theme
    /// or one set by hand.
    #[must_use]
    pub fn theme_id(&self) -> Option<&str> {
        self.theme_id.as_deref()
    }

    /// Rises on every [`Self::set_theme`] and [`Self::set_theme_asset`].
    #[must_use]
    pub fn theme_epoch(&self) -> ThemeEpoch {
        self.theme_epoch
    }

    /// Replaces the node's own overrides, applied after the kind's state
    /// variant; equal overrides mark nothing.
    pub fn set_overrides(&mut self, id: WidgetId, overrides: StyleOverrides) {
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.overrides == overrides {
            return;
        }
        node.overrides = overrides;
        self.mark_style_dirty(id);
        self.mark_paint_dirty();
    }

    /// The node's own overrides.
    #[must_use]
    pub fn overrides(&self, id: WidgetId) -> Option<&StyleOverrides> {
        self.node(id).map(|node| &node.overrides)
    }

    /// Edits the node's own overrides in place: `edit` runs on a copy, which
    /// is set, marking the style and paint, only when it differs, so a
    /// background set this way keeps the text overrides. Does nothing for an
    /// invalid ID.
    pub fn edit_overrides(&mut self, id: WidgetId, edit: impl FnOnce(&mut StyleOverrides)) {
        let Some(mut overrides) = self.overrides(id).cloned() else {
            return;
        };
        edit(&mut overrides);
        self.set_overrides(id, overrides);
    }

    /// Makes a panel bare, or not: a bare panel, a root or a scroll panel
    /// among them, paints no surface and no border under any theme, only
    /// what its look and its own overrides set, and its kind's text still
    /// passes down.
    /// Does nothing for a widget that is not a panel. Marks its style and
    /// paint; an equal flag marks nothing.
    pub fn set_bare(&mut self, id: WidgetId, bare: bool) {
        let Some(node) = self
            .node_mut(id)
            .filter(|node| node.kind == WidgetKind::Panel)
        else {
            return;
        };
        if node.bare == bare {
            return;
        }
        node.bare = bare;
        self.mark_style_dirty(id);
        self.mark_paint_dirty();
    }

    /// Whether `id` is a bare panel; `false` for any other widget or an
    /// invalid ID.
    #[must_use]
    pub fn bare(&self, id: WidgetId) -> bool {
        self.node(id).is_some_and(|node| node.bare)
    }

    /// Names the theme text style `id` takes, or clears it with `None`: the
    /// style is a layer between the state variants, its look's among them,
    /// and the node's own overrides, applied at `id` alone, whose text then
    /// passes down as any text does; it is not applied again under it. A name
    /// the theme lacks warns once at the resolution that meets it and applies
    /// nothing. Marks the style; an equal name marks nothing.
    pub fn set_text_style(&mut self, id: WidgetId, name: Option<&str>) {
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.text_style() == name {
            return;
        }
        node.names.get_or_insert_default().text_style = name.map(Into::into);
        self.mark_style_dirty(id);
    }

    /// The text style `id` names; `None` when it names none or for an
    /// invalid ID.
    #[must_use]
    pub fn text_style(&self, id: WidgetId) -> Option<&str> {
        self.node(id)?.text_style()
    }

    // ---- pixel snapping and world anchors (redo 7.17) ----

    /// Paints `root`'s boxes on whole physical pixels, and its images at
    /// whole multiples of their natural size, at least one, so a pixel-art
    /// HUD stays crisp at any scale; a menu's root keeps sub-pixel boxes.
    /// Does nothing for a widget that is not a root. Marks paint; an equal
    /// flag marks nothing.
    pub fn set_pixel_snap(&mut self, root: WidgetId, on: bool) {
        let Some(node) = self.node_mut(root).filter(|node| node.parent.is_none()) else {
            return;
        };
        if node.pixel_snap == on {
            return;
        }
        node.pixel_snap = on;
        self.mark_paint_dirty();
    }

    /// Whether `root` snaps to whole pixels; `false` for any other widget.
    #[must_use]
    pub fn pixel_snap(&self, root: WidgetId) -> bool {
        self.node(root).is_some_and(|node| node.pixel_snap)
    }

    /// Paints every root but a debug one on whole physical pixels, a page's
    /// rule (`UiConfig::page`): each box, each part of a control, a scroll
    /// panel's track and thumb and each border, at least one pixel of what
    /// is not empty. An image paints at a whole multiple of its natural
    /// size, and fills a box smaller than that; a nine-sliced one keeps its
    /// box, its cuts on whole pixels. Off on a new tree, where
    /// [`Self::set_pixel_snap`] snaps one root. Marks paint; an equal flag
    /// marks nothing.
    pub fn set_snap(&mut self, on: bool) {
        if self.snap != on {
            self.snap = on;
            self.paint_dirty = true;
        }
    }

    /// Whether every root but a debug one paints on whole pixels.
    #[must_use]
    pub fn snap(&self) -> bool {
        self.snap
    }

    /// Anchors `root`'s top-left to the world `point`, moved by `offset` UI
    /// units after projection: the umbrella's camera update places it each
    /// frame, inside the viewport by its last size. Does nothing for a widget
    /// that is not a root, or a point or offset that is not finite. Marks
    /// nothing; the placement marks paint.
    pub fn anchor_to_world(&mut self, root: WidgetId, point: Vec2, offset: Vec2) {
        if !(point.is_finite() && offset.is_finite()) {
            return;
        }
        if let Some(node) = self.node_mut(root).filter(|node| node.parent.is_none()) {
            node.world_anchor = Some((point, offset));
        }
    }

    /// Ends `root`'s world anchor; it stays where the last placement put it.
    pub fn clear_world_anchor(&mut self, root: WidgetId) {
        if let Some(node) = self.node_mut(root) {
            node.world_anchor = None;
        }
    }

    /// `root`'s world anchor, its point and its offset; `None` when it has
    /// none.
    #[must_use]
    pub fn world_anchor(&self, root: WidgetId) -> Option<(Vec2, Vec2)> {
        self.node(root)?.world_anchor
    }

    /// Places every world-anchored root (redo 7.17): its top-left at
    /// `screen(point)`, the anchor's point in UI units on screen, plus its
    /// offset, moved inside its layer's viewport by its last size. The
    /// umbrella's camera update calls it each frame. Marks paint for a root
    /// that moved.
    pub fn place_world_anchors(&mut self, screen: impl Fn(Vec2) -> Option<Vec2>) {
        for at in 0..self.roots.len() {
            let root = self.roots[at];
            let Some(node) = self.node(root) else {
                continue;
            };
            let (Some((point, offset)), Some(rect)) = (node.world_anchor, node.rect) else {
                continue;
            };
            let Some(viewport) = self.layer_viewport(node.layer) else {
                continue;
            };
            let Some(on_screen) = screen(point) else {
                continue;
            };
            let room = (viewport - rect.size()).max(Vec2::ZERO);
            let target = (on_screen + offset).clamp(Vec2::ZERO, room);
            self.set_translation(root, target - rect.min);
        }
    }

    // ---- the pointer sprite (redo 7.17) ----

    /// The root that draws the pointer sprite: on the popup layer, keyed
    /// [`POINTER_KEY`].
    fn pointer_root(&self) -> Option<WidgetId> {
        self.roots
            .iter()
            .copied()
            .find(|root| self.key(*root) == Some(POINTER_KEY))
    }

    /// Sets the sprite drawn at the pointer, or removes it with `None`:
    /// a pointer-transparent root on the popup layer, keyed
    /// [`POINTER_KEY`], holding the image, hidden until
    /// [`Self::show_pointer_sprite`]. The game shows it, and the app places
    /// it at the pointer each frame and hides the system cursor while it is
    /// shown.
    pub fn set_pointer_sprite(&mut self, sprite: Option<PointerSprite>) {
        let Some(sprite) = sprite else {
            if let Some(root) = self.pointer_root() {
                self.remove(root);
            }
            return;
        };
        let root = self
            .pointer_root()
            .unwrap_or_else(|| self.add_pointer_root());
        let size = sprite.size.max(Vec2::ZERO);
        let style = LayoutStyle::default().with_size(Sizing::Px(size.x), Sizing::Px(size.y));
        let image = if let Some(image) = self.children(root).first().copied() {
            self.set_image(image, sprite.sprite, size);
            self.set_layout_style(image, style);
            image
        } else {
            let image = self.image(root, sprite.sprite, size, style);
            self.set_hit_testable(image, false);
            image
        };
        self.set_translation(image, -sprite.hotspot);
    }

    /// A new pointer root: keyed, bare, pointer-transparent and hidden.
    fn add_pointer_root(&mut self) -> WidgetId {
        let style = LayoutStyle::default().anchored(Anchor::TopStart, Vec2::ZERO);
        let root = self.add_root(UiLayer::GamePopup, style);
        self.set_key(root, "pointer");
        self.set_bare(root, true);
        self.set_hit_testable(root, false);
        self.set_visibility(root, Visibility::Hidden);
        root
    }

    /// The pointer sprite set; `None` without one.
    #[must_use]
    pub fn pointer_sprite(&self) -> Option<PointerSprite> {
        let image = *self.children(self.pointer_root()?).first()?;
        let content = self.node(image)?.image?;
        let hotspot = -self.translation(image)?;
        Some(PointerSprite::new(
            content.sprite,
            content.natural_size,
            hotspot,
        ))
    }

    /// Shows the pointer sprite, or hides it; nothing without one.
    pub fn show_pointer_sprite(&mut self, shown: bool) {
        if let Some(root) = self.pointer_root() {
            let visibility = [Visibility::Hidden, Visibility::Visible][usize::from(shown)];
            self.set_visibility(root, visibility);
            if shown {
                self.raise(root);
            }
        }
    }

    /// Whether the pointer sprite is set and shown, so the app hides the
    /// system cursor.
    #[must_use]
    pub fn pointer_sprite_shown(&self) -> bool {
        self.pointer_root()
            .and_then(|root| self.visibility(root))
            .is_some_and(Visibility::is_visible)
    }

    /// Puts the shown pointer sprite's hotspot at `point`, in UI units, in
    /// front of its layer's other roots; nothing while it is hidden. The app
    /// calls it each frame.
    pub fn place_pointer_sprite(&mut self, point: Vec2) {
        if !point.is_finite() || !self.pointer_sprite_shown() {
            return;
        }
        if let Some(root) = self.pointer_root() {
            self.set_translation(root, point);
            self.raise(root);
        }
    }

    // ---- keys ----

    /// Keys `id` by `name` ([`UiKey::new`]): its activations, double clicks,
    /// focus gains and value changes carry the key, and [`Self::find_key`]
    /// finds it. The tree keeps the name for dumps. A key already on another
    /// widget under the same root warns once per key; [`Self::find_key`]
    /// then takes the first in tree order. Marks nothing.
    pub fn set_key(&mut self, id: WidgetId, name: &str) {
        let key = UiKey::new(name);
        let Some(root) = self.root_of(id) else {
            return;
        };
        if self.find_key(root, key).is_some_and(|other| other != id)
            && self.warned.insert(Warned::Key(key))
        {
            log::warn!(
                "UiTree: key `{name}` is set twice under root {root:?}; find_key takes the first"
            );
        }
        if let Some(node) = self.node_mut(id) {
            node.key = Some((key, name.into()));
        }
    }

    /// The key set on `id`; `None` when none is set or for an invalid ID.
    #[must_use]
    pub fn key(&self, id: WidgetId) -> Option<UiKey> {
        self.node(id)?.key.as_ref().map(|(key, _)| *key)
    }

    /// The name `id`'s key was made from; `None` when none is set or for an
    /// invalid ID.
    #[must_use]
    pub fn key_name(&self, id: WidgetId) -> Option<&str> {
        self.node(id)?.key.as_ref().map(|(_, name)| &**name)
    }

    /// The first widget keyed `key` in `under`'s subtree, `under` included,
    /// depth first in sibling order; `None` when none is.
    #[must_use]
    pub fn find_key(&self, under: WidgetId, key: UiKey) -> Option<WidgetId> {
        let mut stack = vec![under];
        while let Some(id) = stack.pop() {
            let Some(node) = self.node(id) else {
                continue;
            };
            if node.key.as_ref().is_some_and(|(own, _)| *own == key) {
                return Some(id);
            }
            stack.extend(node.children.iter().rev());
        }
        None
    }

    /// The last resolution; `None` before the first [`Self::layout`].
    #[must_use]
    pub fn resolved_style(&self, id: WidgetId) -> Option<&ResolvedStyle> {
        self.node(id)?.resolved.as_ref()
    }

    /// The top state the node's style layers (`D-149`): `Disabled` when it
    /// or an ancestor is disabled (M56), else `Pressed`, `Hovered`, or
    /// `Focused` while it holds visible focus, else `Normal`.
    #[must_use]
    pub fn widget_state(&self, id: WidgetId) -> Option<WidgetState> {
        let node = self.node(id)?;
        Some(
            self.style_layers(id, node)
                .into_iter()
                .rev()
                .find(|state| *state != WidgetState::Normal)
                .unwrap_or_default(),
        )
    }

    /// What `id` waits on until the next layout (M57): its style, a label's
    /// text node and its root's layout. `None` for an invalid ID.
    #[must_use]
    pub fn widget_dirty(&self, id: WidgetId) -> Option<WidgetDirty> {
        let node = self.node(id)?;
        let layout = self.node(node.root).is_some_and(|root| root.layout_dirty);
        Some(WidgetDirty {
            style: node.style_dirty,
            text: node.kind == WidgetKind::Label && node.text_stale,
            layout,
        })
    }

    /// The states whose variants `id`'s style applies, in order: `disabled`
    /// alone under a disabled ancestor-or-self; otherwise `focused` while
    /// focus is on it and visible, then `hovered`, then `pressed`. `Normal`
    /// fills the slots not applied.
    pub(crate) fn style_layers(&self, id: WidgetId, node: &Node) -> States {
        let normal = WidgetState::Normal;
        if !node.enabled || !self.is_enabled_in_tree(id) {
            return [WidgetState::Disabled, normal, normal];
        }
        let layer = |on: bool, state: WidgetState| if on { state } else { normal };
        [
            layer(
                self.focused == Some(id) && !self.focus_hidden,
                WidgetState::Focused,
            ),
            layer(self.hovered == Some(id), WidgetState::Hovered),
            layer(self.pressed == Some(id), WidgetState::Pressed),
        ]
    }

    /// Marks `id` for the next resolution pass, and its root's subtree.
    pub(crate) fn mark_style_dirty(&mut self, id: WidgetId) {
        let Some(root) = self.node(id).map(|node| node.root) else {
            return;
        };
        if let Some(node) = self.node_mut(id) {
            node.style_dirty = true;
        }
        if let Some(root) = self.node_mut(root) {
            root.style_dirty_subtree = true;
        }
    }

    /// Marks `id` and every node under it for the next resolution pass.
    pub(crate) fn mark_subtree_style_dirty(&mut self, id: WidgetId) {
        let mut stack = vec![id];
        while let Some(current) = stack.pop() {
            self.mark_style_dirty(current);
            stack.extend_from_slice(self.children(current));
        }
    }

    /// Resolves every style-dirty node, every node under one whose resolved
    /// text changed and every one that takes its inks from a style-dirty one
    /// ([`Look`](super::Look)), on the roots that hold one. A node whose
    /// resolved text style changed in a property that measures marks its
    /// root for layout, since a label's text node must be re-set and
    /// committed again (`D-117`); a change of the text colour alone, or of a
    /// non-text property, marks paint (M56): the paint command carries the
    /// colour, so the text node is not re-set. [`Self::layout`] runs this
    /// first.
    pub(crate) fn resolve_styles(&mut self) -> StyleStats {
        let mut stats = StyleStats::default();
        let base = self.theme.base_text();
        let roots = self.roots.clone();
        for root in roots {
            if !self.node(root).is_some_and(|node| node.style_dirty_subtree) {
                continue;
            }
            self.resolve_subtree(root, &base, false, Inks::default(), &mut stats);
            if let Some(node) = self.node_mut(root) {
                node.style_dirty_subtree = false;
            }
        }
        stats
    }

    fn resolve_subtree(
        &mut self,
        id: WidgetId,
        parent_text: &TextStyle,
        parent_text_changed: bool,
        inks: Inks,
        stats: &mut StyleStats,
    ) {
        let Some(node) = self.node(id) else {
            return;
        };
        let children = node.children.clone();
        let mut text_changed = false;
        let worn = self.worn(id, node);
        let inks = match worn {
            Some((look, states)) if look.has_inks() => Inks {
                of: Some((id, states)),
                changed: node.style_dirty,
            },
            _ => inks,
        };
        if node.style_dirty || parent_text_changed || inks.changed {
            let states = worn.map_or_else(|| self.style_layers(id, node), |(_, states)| states);
            let (style, look) = (node.text_style(), node.look());
            let named = style.and_then(|name| self.theme.text_style(name));
            let missing = [
                style
                    .filter(|_| named.is_none())
                    .map(|name| Warned::Style(name.into())),
                look.filter(|_| worn.is_none())
                    .map(|name| Warned::Look(name.into())),
            ];
            let resolved = theme::resolve_layers(
                &self.theme,
                node.kind,
                &Layers {
                    states: &states,
                    bare: node.bare,
                    look: worn.map(|(look, _)| look),
                    named,
                    ink: style.and_then(|name| self.ink(inks, name)),
                },
                &node.overrides,
                parent_text,
            );
            // What a look paints beside the resolved style follows the state
            // too.
            let repaints = node.style_dirty && worn.is_some();
            let (changed_text, changed_measure, changed_visual) = match &node.resolved {
                Some(old) => (
                    old.text != resolved.text,
                    old.text_measures_differently(&resolved),
                    old.background != resolved.background
                        || old.border != resolved.border
                        || old.border_width != resolved.border_width
                        || old.corner_radius != resolved.corner_radius,
                ),
                None => (true, true, true),
            };
            stats.resolved += 1;
            stats.text_changed += u32::from(changed_text);
            stats.measurement_changed += u32::from(changed_measure);
            if let Some(node) = self.node_mut(id) {
                node.resolved = Some(resolved);
                node.style_dirty = false;
                node.text_stale |= changed_measure;
            }
            if changed_measure {
                self.mark_layout_dirty(id);
            } else if changed_text || changed_visual || repaints {
                self.paint_dirty = true;
            }
            for missing in missing.into_iter().flatten() {
                let what = match &missing {
                    Warned::Look(name) => format!("look `{name}`"),
                    Warned::Style(name) => format!("text style `{name}`"),
                    _ => continue,
                };
                if self.warned.insert(missing) {
                    log::warn!("UiTree: the theme has no {what}; {id:?} applies none");
                }
            }
            text_changed = changed_text;
        }
        let text = self
            .node(id)
            .and_then(|node| node.resolved.as_ref())
            .map_or_else(|| parent_text.clone(), |resolved| resolved.text.clone());
        for child in children {
            self.resolve_subtree(child, &text, text_changed, inks, stats);
        }
    }

    /// Text style `style`'s colour in the look `inks` come from.
    fn ink(&self, inks: Inks, style: &str) -> Option<[u8; 4]> {
        let (id, states) = inks.of?;
        self.theme.look(self.look(id)?)?.ink(&states, style)
    }
}

/// Where a style pass takes the inks of the nodes it is at: the nearest
/// widget at or above them whose look has any and the states it applies,
/// and whether that widget's own style was dirty.
#[derive(Debug, Clone, Copy, Default)]
struct Inks {
    of: Option<(WidgetId, States)>,
    changed: bool,
}

#[cfg(test)]
#[path = "../tests/ui/tree.rs"]
mod tests;
