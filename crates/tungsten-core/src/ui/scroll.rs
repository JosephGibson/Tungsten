//! Scroll panels (M57): vertical panels that clip their children and move
//! them under a paint-only offset. Layout rects never move: paint, hit
//! testing and [`UiTree::visual_rect`] map a panel's children through a
//! translation of minus its offset, rounded to whole physical pixels as
//! translations are, and directional focus reads each box with the offsets
//! above it applied. The router's wheel moves the innermost panel that can
//! move that way, every focus change scrolls the new focus into view, at
//! the layout that gives it a box when it had none, and a thumb shows where
//! the view sits in the content and is dragged to move it.

use glam::Vec2;

use super::geometry::{Rect, UiTransform};
use super::id::WidgetId;
use super::look::LookTrack;
use super::node::{Node, WidgetKind};
use super::style::LayoutStyle;
use super::tree::UiTree;

/// The thumb's width in UI units, without a look's track.
const THUMB_WIDTH: f32 = 4.0;

/// The thumb's shortest length in UI units.
const THUMB_MIN_LENGTH: f32 = 16.0;

/// How far in from a panel's inner right edge a press takes its thumb, in
/// UI units: wider than the thumb, which is thin to aim at.
const THUMB_REACH: f32 = 12.0;

/// A scroll panel's state.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct ScrollState {
    /// The offset as set: 0 or more, `+∞` to follow the end. Clamped to
    /// `0..=max` where it is used.
    pub(crate) offset: f32,
    /// The largest offset the last layout left; 0 before it.
    pub(crate) max: f32,
    /// The content box's top and bottom insets at the last layout, padding
    /// and border, which bound the view [`UiTree::scroll_into_view`] fits.
    pub(crate) insets: (f32, f32),
    /// Whether a layout has measured the panel.
    pub(crate) laid_out: bool,
}

impl ScrollState {
    /// The offset in use: the one set, clamped to `0..=max`.
    pub(crate) fn current(self) -> f32 {
        self.offset.clamp(0.0, self.max)
    }

    /// The top and bottom of the view inside the padding of a panel of box
    /// `rect`, in the units of the box.
    pub(crate) fn view(self, rect: Rect) -> (f32, f32) {
        (rect.min.y + self.insets.0, rect.max.y - self.insets.1)
    }

    /// `offset` against a known `max`: at or past the end, it follows the
    /// end; a panel whose content fits keeps 0 as it is.
    fn settle(offset: f32, max: f32) -> f32 {
        if offset > max || (max > 0.0 && offset >= max) {
            f32::INFINITY
        } else {
            offset
        }
    }

    /// A layout's measurement: the new maximum and insets. An offset at or
    /// past the new end follows it through later layouts.
    pub(crate) fn measured(&mut self, max: f32, insets: (f32, f32)) {
        self.max = max;
        self.insets = insets;
        self.laid_out = true;
        self.offset = Self::settle(self.offset, max);
    }
}

/// A scroll panel's thumb and the track it runs in, both in the panel's own
/// units, and the look they are drawn with.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Thumb {
    pub(crate) rect: Rect,
    /// The panel's inner height, at its inner right edge.
    pub(crate) track: Rect,
    /// `None` draws the thumb alone, in the panel's text colour.
    pub(crate) look: Option<LookTrack>,
}

/// A scroll panel's thumb held by the pointer.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ThumbDrag {
    /// The scroll panel.
    pub(crate) panel: WidgetId,
    /// The pointer's height at the last step, in the panel's units.
    at: f32,
    /// The offset the pointer asks for, past either end too: a pointer that
    /// overshot an end comes back to it before the thumb leaves it.
    wanted: f32,
    /// The panel's offset after the last step: another now, and something
    /// else has moved it.
    left: f32,
}

/// The map a node's children paint and hit through on top of the node's
/// own: for a scroll panel, a translation of minus its offset, rounded to
/// whole physical pixels at `paint_scale`; the identity for anything else.
pub(crate) fn children_transform(node: &Node, paint_scale: f32) -> UiTransform {
    let Some(state) = node.scroll else {
        return UiTransform::IDENTITY;
    };
    let offset = state.current();
    if offset == 0.0 {
        return UiTransform::IDENTITY;
    }
    let offset = if paint_scale > 0.0 && paint_scale.is_finite() {
        (offset * paint_scale).round() / paint_scale
    } else {
        offset
    };
    UiTransform {
        scale: 1.0,
        offset: Vec2::new(0.0, -offset),
    }
}

impl UiTree {
    /// A scroll panel under `parent` (M57): a panel that clips its children
    /// and scrolls them vertically. Its main size, when `Auto`, takes its
    /// content's height up to what its parent's limits leave, so a
    /// `max_height`, a fixed size or `Fill` makes it scroll. While the
    /// content does not fit, a thumb paints at its inner right edge after
    /// its children, in its text colour at half its alpha, or on the track
    /// its look gives it ([`LookTrack`]); a primary press within 12 units of
    /// that edge, or on a wider thumb, on its length, drags it. The offset
    /// starts at 0. Panics when `parent` is not in the tree.
    pub fn scroll_panel(&mut self, parent: WidgetId, style: LayoutStyle) -> WidgetId {
        let id = self.add_child(parent, WidgetKind::Panel, style);
        if let Some(node) = self.node_mut(id) {
            node.clip_children = true;
            node.scroll = Some(ScrollState::default());
        }
        id
    }

    /// Sets a scroll panel's offset in UI units from the top of its
    /// content. It is clamped to `0..=`[`Self::scroll_max`] where it is
    /// used, so it can be set before a layout; an offset at or past the end
    /// follows the end through later layouts, and `f32::INFINITY` follows it
    /// from the start. NaN, `-∞` and negative offsets are 0. Set after the
    /// focus went to a widget in the panel that has no box yet, it stands:
    /// the layout that gives the widget one scrolls nothing. Returns whether
    /// the stored offset changed, and then marks paint, never layout; does
    /// nothing for a widget that is not a scroll panel.
    pub fn set_scroll(&mut self, id: WidgetId, offset: f32) -> bool {
        if self.scroll(id).is_none() {
            return false;
        }
        if self
            .focused
            .is_some_and(|focused| self.is_within(focused, id))
        {
            self.focus_unplaced = false;
        }
        let Some(state) = self.node_mut(id).and_then(|node| node.scroll.as_mut()) else {
            return false;
        };
        let offset = if offset.is_nan() {
            0.0
        } else {
            offset.max(0.0)
        };
        let offset = if state.laid_out {
            ScrollState::settle(offset, state.max)
        } else {
            offset
        };
        if state.offset == offset {
            return false;
        }
        state.offset = offset;
        self.mark_paint_dirty();
        true
    }

    /// A scroll panel's offset in use, the one set clamped to
    /// `0..=`[`Self::scroll_max`]; `None` for a widget that is not a scroll
    /// panel.
    #[must_use]
    pub fn scroll(&self, id: WidgetId) -> Option<f32> {
        self.node(id)?.scroll.map(ScrollState::current)
    }

    /// A scroll panel's largest offset from the last layout: how far its
    /// lowest child's box, margin included, and its bottom padding reach
    /// past its box; 0 before the first layout or while the content fits.
    /// `None` for a widget that is not a scroll panel.
    #[must_use]
    pub fn scroll_max(&self, id: WidgetId) -> Option<f32> {
        self.node(id)?.scroll.map(|state| state.max)
    }

    /// Scrolls each scroll panel above `id`, innermost first, the least
    /// that shows `id`'s box inside the panel's padding, from the last
    /// layout's rects; a box taller than the view shows its top. The panels
    /// further out fit the box where the inner ones leave it. Returns
    /// whether any panel moved, and then marks paint; before a first layout
    /// nothing moves. Every focus change, the router's or the game's, calls
    /// it for the new focus, and the layout that gives a focused widget its
    /// first box calls it then.
    pub fn scroll_into_view(&mut self, id: WidgetId) -> bool {
        let Some(mut target) = self.rect(id) else {
            return false;
        };
        let mut moved = false;
        let mut current = self.parent(id);
        while let Some(panel) = current {
            let Some(node) = self.node_mut(panel) else {
                break;
            };
            current = node.parent;
            let (Some(rect), Some(state)) = (node.rect, node.scroll.as_mut()) else {
                continue;
            };
            if !state.laid_out {
                continue;
            }
            let (top, bottom) = state.view(rect);
            let offset = state.current();
            let mut next = offset;
            if target.max.y > bottom + next {
                next = target.max.y - bottom;
            }
            if target.min.y < top + next {
                next = target.min.y - top;
            }
            let next = next.clamp(0.0, state.max);
            if next != offset {
                state.offset = ScrollState::settle(next, state.max);
                moved = true;
            }
            let shift = Vec2::new(0.0, next);
            target = Rect::new(target.min - shift, target.max - shift);
        }
        if moved {
            self.mark_paint_dirty();
        }
        moved
    }

    /// Moves a scroll panel's offset by `change` UI units, positive towards
    /// the end, as [`Self::scroll_to`] does.
    pub(crate) fn scroll_by(&mut self, id: WidgetId, change: f32) -> Option<f32> {
        self.scroll_to(id, self.scroll(id)? + change)
    }

    /// Moves a scroll panel's offset to `offset`, clamped; reaching the end
    /// follows it. Returns the offset it has now, or `None` when `id` is not
    /// a scroll panel or already lay there.
    pub(crate) fn scroll_to(&mut self, id: WidgetId, offset: f32) -> Option<f32> {
        let state = self.node_mut(id)?.scroll.as_mut()?;
        let next = offset.clamp(0.0, state.max);
        if next == state.current() {
            return None;
        }
        state.offset = ScrollState::settle(next, state.max);
        self.mark_paint_dirty();
        Some(next)
    }

    /// Scroll panel `node`'s thumb: as wide as its look's track, else 4
    /// units, at the inner right edge, as long as the visible share of the
    /// content and at least 16 units, placed along the inner height as far
    /// as the offset is along the maximum. `None` while the content fits or
    /// the box has no inner height.
    pub(crate) fn thumb(&self, node: &Node) -> Option<Thumb> {
        let (rect, state) = (node.rect?, node.scroll?);
        let border = node.resolved.as_ref()?.border_width.max(0.0);
        let (right, top) = (rect.max.x - border, rect.min.y + border);
        let height = rect.max.y - border - top;
        if state.max <= 0.0 || height <= 0.0 {
            return None;
        }
        let look = node.look().and_then(|name| self.theme.look(name));
        let look = look.and_then(|look| look.track);
        let width = look.map_or(THUMB_WIDTH, |track| track.width);
        let visible = rect.height() / (rect.height() + state.max);
        let length = (height * visible).max(THUMB_MIN_LENGTH).min(height);
        let start = top + (height - length) * (state.current() / state.max);
        let along = |from: f32, length: f32| {
            Rect::from_pos_size(Vec2::new(right - width, from), Vec2::new(width, length))
        };
        Some(Thumb {
            rect: along(start, length),
            track: along(top, height),
            look,
        })
    }

    /// Scroll panel `id`'s thumb, and how far the content moves for each
    /// unit the thumb does; `None` without a thumb, or with one that fills
    /// its track.
    fn thumb_of(&self, id: WidgetId) -> Option<(Rect, f32)> {
        let node = self.node(id)?;
        let thumb = self.thumb(node)?;
        let travel = thumb.track.height() - thumb.rect.height();
        (travel > 0.0).then_some((thumb.rect, node.scroll?.max / travel))
    }

    /// The hold a press at `point`, in viewport space, takes on panel
    /// `id`'s thumb; `None` off the thumb's length or farther in than
    /// [`THUMB_REACH`] and the thumb itself.
    pub(crate) fn take_thumb(&self, id: WidgetId, point: Vec2) -> Option<ThumbDrag> {
        let (thumb, _) = self.thumb_of(id)?;
        let at = self.to_layout(id, point)?;
        let reach = thumb.width().max(THUMB_REACH);
        let over = at.x >= thumb.max.x - reach && at.y >= thumb.min.y && at.y <= thumb.max.y;
        let offset = self.scroll(id)?;
        over.then_some(ThumbDrag {
            panel: id,
            at: at.y,
            wanted: offset,
            left: offset,
        })
    }

    /// Scrolls `drag`'s panel by the pointer's way to `point`, in viewport
    /// space, in the proportion of its track, on from wherever something
    /// else (the wheel, the game, content that grew under a panel at its
    /// end) has moved it since. Returns whether it scrolled.
    pub(crate) fn drag_thumb(&mut self, drag: &mut ThumbDrag, point: Vec2) -> bool {
        let at = self.to_layout(drag.panel, point);
        let Some(at) = at.map(|at| at.y).filter(|at| at.is_finite()) else {
            return false;
        };
        let way = at - std::mem::replace(&mut drag.at, at);
        let (Some((_, ratio)), Some(offset)) = (self.thumb_of(drag.panel), self.scroll(drag.panel))
        else {
            return false;
        };
        if offset != drag.left {
            drag.wanted = offset;
        }
        drag.wanted += way * ratio;
        let moved = self.scroll_to(drag.panel, drag.wanted);
        drag.left = moved.unwrap_or(offset);
        moved.is_some()
    }
}

#[cfg(test)]
#[path = "../tests/ui/scroll.rs"]
mod tests;
