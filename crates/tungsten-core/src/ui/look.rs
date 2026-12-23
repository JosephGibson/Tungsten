//! Looks: what a node that names one in its theme's `looks` wears by state,
//! between its kind's style and its own text style and overrides: what an
//! overrides object changes, a picture in its box in place of the fill and
//! the border, a frame over it, inks for the text styles named under it, and
//! a scroll panel's track. A look names its sprites, which paint finds in
//! the registry; a theme without looks paints as it did.

use std::collections::BTreeMap;

use super::id::WidgetId;
use super::node::Node;
use super::theme::{StyleOverrides, WidgetState};
use super::tree::UiTree;

/// A named look: what a node takes at rest and what each of its states
/// changes, layered as a kind's are: `focused`, `hovered` and `pressed` in
/// that order, each over the last, or `disabled` alone (`D-149`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    /// At rest, and under every state.
    pub rest: LookState,
    /// While the widget holds keyboard focus and focus is visible.
    pub focused: LookState,
    /// Alone, while the widget is disabled.
    pub disabled: LookState,
    /// Over `focused`, while the pointer is over the widget.
    pub hovered: LookState,
    /// Over `hovered`, while the widget is pressed.
    pub pressed: LookState,
    /// A scroll panel's track and thumb; without one the thumb paints alone,
    /// in the panel's text colour.
    pub track: Option<LookTrack>,
}

/// What a [`Look`] changes at rest or in one state; what is unset is as the
/// layer under it has it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LookState {
    /// The fill, the border, the corners and the text.
    pub style: StyleOverrides,
    /// A sprite by its manifest name, painted in the node's box in place of
    /// its fill and border, cut by its own nine-slice insets.
    pub picture: Option<String>,
    /// A sprite by its manifest name, painted over the box and under what it
    /// holds, `outset` outside it: a mark round what the keys stand on.
    pub frame: Option<String>,
    /// How far outside the box the frame reaches on each side, in UI units;
    /// inside it when negative, on its edges when unset.
    pub outset: Option<f32>,
    /// Text colours by text style name: the node, and each one under it,
    /// that names the style takes the colour over the style's own, before
    /// its own overrides. A look under it with inks of its own ends them.
    pub inks: BTreeMap<String, [u8; 4]>,
}

/// A scroll panel's track and its thumb, painted while the panel scrolls,
/// their corners the panel's corner radius up to half their width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LookTrack {
    /// How wide both are, in UI units, at the panel's inner right edge.
    pub width: f32,
    /// The track's colour, down the panel's inner height.
    pub color: [u8; 4],
    /// The thumb's colour.
    pub thumb: [u8; 4],
}

/// The states whose levels a widget applies, in order; `Normal` fills the
/// slots not applied.
pub(crate) type States = [WidgetState; 3];

impl Look {
    /// Every level, by the name a theme file gives its state; the rest's is
    /// empty.
    fn levels(&self) -> [(&'static str, &LookState); 5] {
        [
            ("", &self.rest),
            ("focused", &self.focused),
            ("hovered", &self.hovered),
            ("pressed", &self.pressed),
            ("disabled", &self.disabled),
        ]
    }

    /// The level `state` adds; none for `Normal`.
    fn variant(&self, state: WidgetState) -> Option<&LookState> {
        match state {
            WidgetState::Normal => None,
            WidgetState::Focused => Some(&self.focused),
            WidgetState::Disabled => Some(&self.disabled),
            WidgetState::Hovered => Some(&self.hovered),
            WidgetState::Pressed => Some(&self.pressed),
        }
    }

    /// The levels a widget in `states` applies, the rest first.
    pub(crate) fn applied(
        &self,
        states: &[WidgetState],
    ) -> impl DoubleEndedIterator<Item = &LookState> {
        let variants = states.iter().filter_map(|state| self.variant(*state));
        std::iter::once(&self.rest).chain(variants)
    }

    /// What the last level applied in `states` that sets it, by `of`, has.
    fn last<'a, T>(
        &'a self,
        states: &[WidgetState],
        of: impl Fn(&'a LookState) -> Option<T>,
    ) -> Option<T> {
        self.applied(states).rev().find_map(of)
    }

    /// The picture a widget in `states` shows.
    pub(crate) fn picture(&self, states: &[WidgetState]) -> Option<&str> {
        self.last(states, |level| level.picture.as_deref())
    }

    /// The frame a widget in `states` shows, and its outset.
    pub(crate) fn frame(&self, states: &[WidgetState]) -> Option<(&str, f32)> {
        let frame = self.last(states, |level| level.frame.as_deref())?;
        let outset = self.last(states, |level| level.outset);
        Some((frame, outset.unwrap_or(0.0)))
    }

    /// Text style `style`'s colour under a widget in `states`.
    pub(crate) fn ink(&self, states: &[WidgetState], style: &str) -> Option<[u8; 4]> {
        self.last(states, |level| level.inks.get(style).copied())
    }

    /// Whether any level has inks.
    pub(crate) fn has_inks(&self) -> bool {
        self.levels()
            .iter()
            .any(|(_, level)| !level.inks.is_empty())
    }

    /// Each sprite the look names, with its field's path in a theme file's
    /// look (`focused.frame`): what `tungsten check` holds to the manifest.
    #[must_use]
    pub fn sprites(&self) -> Vec<(String, &str)> {
        let mut sprites = Vec::new();
        for (state, level) in self.levels() {
            for (field, sprite) in [("picture", &level.picture), ("frame", &level.frame)] {
                if let Some(sprite) = sprite {
                    let path = if state.is_empty() {
                        field.to_owned()
                    } else {
                        format!("{state}.{field}")
                    };
                    sprites.push((path, sprite.as_str()));
                }
            }
        }
        sprites
    }
}

impl UiTree {
    /// Names the theme look `id` takes ([`Look`]), or clears it with `None`:
    /// a layer over its kind's states and under its text style and its own
    /// overrides, whose levels follow `id`'s own state. Its text passes down
    /// as any text does, and its inks colour what under it names their text
    /// styles. A bare panel paints what its look sets. A name the theme
    /// lacks warns once at the resolution that meets it and applies nothing.
    /// Marks the styles from `id` down and paint; an equal name marks
    /// nothing.
    pub fn set_look(&mut self, id: WidgetId, name: Option<&str>) {
        let Some(node) = self.node_mut(id) else {
            return;
        };
        if node.look() == name {
            return;
        }
        node.names.get_or_insert_default().look = name.map(Into::into);
        self.mark_subtree_style_dirty(id);
        self.mark_paint_dirty();
    }

    /// The look `id` names; `None` when it names none or for an invalid ID.
    #[must_use]
    pub fn look(&self, id: WidgetId) -> Option<&str> {
        self.node(id)?.look()
    }

    /// The look `node`, which is `id`'s, has in the theme, and the states it
    /// applies.
    pub(crate) fn worn(&self, id: WidgetId, node: &Node) -> Option<(&Look, States)> {
        let look = self.theme.look(node.look()?)?;
        Some((look, self.style_layers(id, node)))
    }
}

#[cfg(test)]
#[path = "../tests/ui/look.rs"]
mod tests;
