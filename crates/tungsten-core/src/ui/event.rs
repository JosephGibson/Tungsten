//! UI events (`D-149`): what the router publishes into
//! `EventQueue<UiEvent>` once a frame, before the systems that read them,
//! under `D-040`'s rotation. M55 adds a control's [`UiValue`] (`D-162`);
//! M56 adds a finished animation track's event and the capture mode's; M57
//! the wheel's scroll event and the end of a window drag.

use crate::ecs::EventQueue;
use crate::input::{Binding, MouseButton};

use super::anim::UiProperty;
use super::id::{UiKey, WidgetId};

/// Something that happened to a widget at a routing (`D-149`). A
/// widget's events come only while it is the target of the pointer or of
/// focus: the nearest enabled interactive ancestor-or-self of the hit, or
/// the focused widget. Read a click with [`EventQueue::activated`], which
/// sees each activation in one frame only, or a keyed widget's with
/// [`EventQueue::activated_key`]; the router fills each event's key from
/// the tree.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UiEvent {
    /// The pointer moved onto the widget, which now hovers.
    #[non_exhaustive]
    PointerEntered {
        /// The widget.
        widget: WidgetId,
    },
    /// The pointer moved off the widget, or it stopped hovering.
    #[non_exhaustive]
    PointerLeft {
        /// The widget.
        widget: WidgetId,
    },
    /// A button went down over the widget. The primary button also captures
    /// the pointer until its release.
    #[non_exhaustive]
    Pressed {
        /// The widget.
        widget: WidgetId,
        /// The button.
        button: MouseButton,
    },
    /// The button of an earlier `Pressed` went up, over the widget or not.
    #[non_exhaustive]
    Released {
        /// The widget.
        widget: WidgetId,
        /// The button.
        button: MouseButton,
    },
    /// A press ended without a release: focus loss, the pointer leaving the
    /// window, or the widget removed, hidden or disabled.
    #[non_exhaustive]
    PressCancelled {
        /// The widget.
        widget: WidgetId,
    },
    /// The widget was activated: a primary click released over it, or
    /// `ui_accept` pressed while it holds focus.
    #[non_exhaustive]
    Activated {
        /// The widget.
        widget: WidgetId,
        /// Its key, when it has one.
        key: Option<UiKey>,
    },
    /// A second click activated the widget soon after and near the first.
    /// Follows that click's `Activated`.
    #[non_exhaustive]
    DoubleClicked {
        /// The widget.
        widget: WidgetId,
        /// Its key, when it has one.
        key: Option<UiKey>,
    },
    /// The widget took keyboard focus, through the UI or the game.
    #[non_exhaustive]
    FocusGained {
        /// The widget.
        widget: WidgetId,
        /// Its key, when it has one.
        key: Option<UiKey>,
    },
    /// The widget lost keyboard focus.
    #[non_exhaustive]
    FocusLost {
        /// The widget.
        widget: WidgetId,
    },
    /// `ui_cancel` was pressed while the UI had the keyboard: back out of
    /// `scope`, the focused widget's scope, or the shown modal root.
    #[non_exhaustive]
    Cancel {
        /// The scope to back out of.
        scope: WidgetId,
    },
    /// A toggle or a slider took a new value from the pointer or a `ui_*`
    /// action (`D-162`). One per change, after the press's own events; a
    /// toggle's follows its `Activated`. The `UiTree` setters send none.
    /// Read it with [`EventQueue::value_changed`].
    #[non_exhaustive]
    ValueChanged {
        /// The toggle or slider.
        widget: WidgetId,
        /// Its key, when it has one.
        key: Option<UiKey>,
        /// Its new value.
        value: UiValue,
    },
    /// A control's value to apply (redo 7.17): a slider's once the press
    /// that dragged it ends, when the press moved it; a key or pad step's
    /// at once; a toggle's after its `ValueChanged`. A game applies here a
    /// value whose change costs, such as the UI scale. Read it with
    /// [`EventQueue::value_committed`].
    #[non_exhaustive]
    ValueCommitted {
        /// The toggle or slider.
        widget: WidgetId,
        /// Its key, when it has one.
        key: Option<UiKey>,
        /// The value.
        value: UiValue,
    },
    /// A text field's value changed at an edit: typed text, Backspace,
    /// Delete or Escape's restore (redo 8.1). Read the value with
    /// [`UiTree::field_value`](super::UiTree::field_value).
    #[non_exhaustive]
    FieldChanged {
        /// The field.
        widget: WidgetId,
        /// Its key, when it has one.
        key: Option<UiKey>,
    },
    /// A text field committed its value on Enter (redo 8.1), followed by
    /// its `Activated`, so a screen file's `on` runs at the commit.
    #[non_exhaustive]
    FieldCommitted {
        /// The field.
        widget: WidgetId,
        /// Its key, when it has one.
        key: Option<UiKey>,
    },
    /// A capture started with
    /// [`UiRouter::capture_next_input`](super::UiRouter::capture_next_input)
    /// took the next key, mouse button, pad button or stick direction press
    /// (M56). The press and its release are the UI's. Read it with
    /// [`EventQueue::input_captured`].
    #[non_exhaustive]
    InputCaptured {
        /// The widget the capture was for.
        widget: WidgetId,
        /// What was pressed; a key with no `input.json` name is reported
        /// too, and persisting skips it (`D-159`).
        binding: Binding,
    },
    /// A pending capture ended without an input: window focus loss,
    /// [`UiRouter::cancel_capture`](super::UiRouter::cancel_capture), a new
    /// capture, or the widget removed, hidden, disabled or frozen (M56).
    #[non_exhaustive]
    CaptureCancelled {
        /// The widget the capture was for.
        widget: WidgetId,
    },
    /// An animation track that plays `Once` or `Times` reached its end and
    /// wrote its end value (M56). `ui_animate` sends it, after the routing;
    /// a replaced or stopped track sends none. Read it with
    /// [`EventQueue::animation_finished`].
    #[non_exhaustive]
    AnimationFinished {
        /// The animated widget.
        widget: WidgetId,
        /// The property the track moved.
        property: UiProperty,
        /// The track's tag.
        tag: u32,
    },
    /// The wheel or a drag of its thumb moved a scroll panel (M57): one per
    /// panel per routing, after the routing's other events, with the offset
    /// it left.
    /// [`UiTree::set_scroll`](super::UiTree::set_scroll) and focus scrolling
    /// into view send none.
    #[non_exhaustive]
    Scrolled {
        /// The scroll panel.
        widget: WidgetId,
        /// Its offset in UI units.
        offset: f32,
    },
    /// A drag on a drag handle moved its root and ended (M57): after the
    /// release's `Released`, which then activates nothing, or after the
    /// `PressCancelled` of a press that ended without one, the root left
    /// where the drag put it. The root's placement holds its new top-left
    /// at once, [`UiTree::window_position`](super::UiTree::window_position)
    /// after the next layout.
    #[non_exhaustive]
    WindowMoved {
        /// The root the handle moved.
        window: WidgetId,
    },
    /// A primary press on a drag source moved past the drag threshold
    /// (`D-317`): the drag carries it toward a drop target until its
    /// `Dropped` or `DragCancelled`, and activates nothing.
    #[non_exhaustive]
    DragStarted {
        /// The source.
        widget: WidgetId,
        /// Its key, when it has one.
        key: Option<UiKey>,
    },
    /// A source's drag was released over a drop target, after the press's
    /// `Released`. The target's key is [`UiTree::key`]'s: an event holds one
    /// key, so the event keeps its size.
    ///
    /// [`UiTree::key`]: super::UiTree::key
    #[non_exhaustive]
    Dropped {
        /// The source.
        widget: WidgetId,
        /// Its key, when it had one at the drag's start.
        key: Option<UiKey>,
        /// The drop target under the pointer.
        target: WidgetId,
    },
    /// A source's drag ended without a drop: released over no target,
    /// `ui_cancel` (which then reaches no screen), the pointer leaving the
    /// window, focus loss, or the source removed, hidden or disabled.
    #[non_exhaustive]
    DragCancelled {
        /// The source.
        widget: WidgetId,
        /// Its key, when it had one at the drag's start.
        key: Option<UiKey>,
    },
}

/// A control's value, as [`UiEvent::ValueChanged`] carries it.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UiValue {
    /// A toggle's state.
    Bool(bool),
    /// A slider's value, inside its range and on its step.
    Number(f32),
}

impl UiValue {
    /// A toggle's state; `None` for a slider's value.
    #[must_use]
    pub const fn as_bool(self) -> Option<bool> {
        match self {
            Self::Bool(on) => Some(on),
            Self::Number(_) => None,
        }
    }

    /// A slider's value; `None` for a toggle's state.
    #[must_use]
    pub const fn as_number(self) -> Option<f32> {
        match self {
            Self::Number(value) => Some(value),
            Self::Bool(_) => None,
        }
    }
}

impl UiEvent {
    /// The widget the event is about; a `Cancel`'s scope, a `WindowMoved`'s
    /// root.
    #[must_use]
    pub const fn widget(&self) -> WidgetId {
        match *self {
            Self::PointerEntered { widget }
            | Self::PointerLeft { widget }
            | Self::Pressed { widget, .. }
            | Self::Released { widget, .. }
            | Self::PressCancelled { widget }
            | Self::Activated { widget, .. }
            | Self::DoubleClicked { widget, .. }
            | Self::FocusGained { widget, .. }
            | Self::FocusLost { widget }
            | Self::ValueChanged { widget, .. }
            | Self::ValueCommitted { widget, .. }
            | Self::FieldChanged { widget, .. }
            | Self::FieldCommitted { widget, .. }
            | Self::AnimationFinished { widget, .. }
            | Self::InputCaptured { widget, .. }
            | Self::CaptureCancelled { widget }
            | Self::Scrolled { widget, .. }
            | Self::WindowMoved { window: widget }
            | Self::DragStarted { widget, .. }
            | Self::Dropped { widget, .. }
            | Self::DragCancelled { widget, .. }
            | Self::Cancel { scope: widget } => widget,
        }
    }
}

impl EventQueue<UiEvent> {
    /// Whether `widget` was activated at this frame's routing. Reads
    /// [`iter_current`](Self::iter_current), so a reader that runs every
    /// frame sees one activation once, where [`iter`](Self::iter) would show
    /// it in two frames (`D-149`).
    #[must_use]
    pub fn activated(&self, widget: WidgetId) -> bool {
        self.iter_current()
            .any(|event| matches!(event, UiEvent::Activated { widget: w, .. } if *w == widget))
    }

    /// The widget keyed `key` that was activated at this frame's routing;
    /// `None` when none was. Reads [`iter_current`](Self::iter_current), as
    /// [`activated`](Self::activated) does.
    #[must_use]
    pub fn activated_key(&self, key: UiKey) -> Option<WidgetId> {
        self.iter_current().find_map(|event| match *event {
            UiEvent::Activated {
                widget,
                key: Some(own),
            } if own == key => Some(widget),
            _ => None,
        })
    }

    /// The value `widget` took last at this frame's routing; `None` when it
    /// took none. Reads [`iter_current`](Self::iter_current), as
    /// [`activated`](Self::activated) does, so a reader that runs every
    /// frame sees each change once.
    #[must_use]
    pub fn value_changed(&self, widget: WidgetId) -> Option<UiValue> {
        self.iter_current()
            .filter_map(|event| match *event {
                UiEvent::ValueChanged {
                    widget: w, value, ..
                } if w == widget => Some(value),
                _ => None,
            })
            .last()
    }

    /// The value the widget keyed `key` took last at this frame's routing;
    /// `None` when it took none. Reads [`iter_current`](Self::iter_current),
    /// as [`value_changed`](Self::value_changed) does.
    #[must_use]
    pub fn value_changed_key(&self, key: UiKey) -> Option<UiValue> {
        self.iter_current()
            .filter_map(|event| match *event {
                UiEvent::ValueChanged {
                    key: Some(own),
                    value,
                    ..
                } if own == key => Some(value),
                _ => None,
            })
            .last()
    }

    /// The value `widget` committed last at this frame's routing; `None`
    /// when it committed none. Reads [`iter_current`](Self::iter_current),
    /// as [`activated`](Self::activated) does.
    #[must_use]
    pub fn value_committed(&self, widget: WidgetId) -> Option<UiValue> {
        self.iter_current()
            .filter_map(|event| match *event {
                UiEvent::ValueCommitted {
                    widget: w, value, ..
                } if w == widget => Some(value),
                _ => None,
            })
            .last()
    }

    /// The value the widget keyed `key` committed last at this frame's
    /// routing; `None` when it committed none.
    #[must_use]
    pub fn value_committed_key(&self, key: UiKey) -> Option<UiValue> {
        self.iter_current()
            .filter_map(|event| match *event {
                UiEvent::ValueCommitted {
                    key: Some(own),
                    value,
                    ..
                } if own == key => Some(value),
                _ => None,
            })
            .last()
    }

    /// What a capture for `widget` took at this frame's routing; `None` when
    /// it took nothing. Reads [`iter_current`](Self::iter_current), as
    /// [`activated`](Self::activated) does.
    #[must_use]
    pub fn input_captured(&self, widget: WidgetId) -> Option<Binding> {
        self.iter_current().find_map(|event| match *event {
            UiEvent::InputCaptured { widget: w, binding } if w == widget => Some(binding),
            _ => None,
        })
    }

    /// Whether a track tagged `tag` on `widget` finished at this frame's
    /// tick. Reads [`iter_current`](Self::iter_current), as
    /// [`activated`](Self::activated) does.
    #[must_use]
    pub fn animation_finished(&self, widget: WidgetId, tag: u32) -> bool {
        self.iter_current().any(|event| {
            matches!(event, UiEvent::AnimationFinished { widget: w, tag: t, .. } if *w == widget && *t == tag)
        })
    }
}
