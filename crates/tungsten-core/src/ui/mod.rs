//! The core UI model (`D-125`): the [`UiTree`] resource with generational
//! [`WidgetId`]s, roots on [`UiLayer`]s, a closed set of widget kinds, roles
//! and labels in node data, Tungsten-owned layout style types solved by Taffy
//! (`D-124`), a theme-token style model with text-only inheritance,
//! viewport-space [`Rect`]s, hit testing, keyboard focus, and a
//! [`FixedAdvanceMeasure`] text double for headless tests. M2 adds the
//! [`PaintList`] the tree paints into, in physical pixels under one rounding
//! rule (`D-127`), and the theme file behind the manifest's `ui_themes`. M3
//! adds input (`D-149`): hover, press and focus visibility layered into
//! styles, hit testing through the paint clip stack, modal roots,
//! directional focus, cursors, [`UiEvent`], [`UiRouter`] and the `ui_*`
//! actions. M55 adds the checkbox and slider kinds, [`SliderRange`] and
//! [`UiValue`]. M56 adds paint-only opacity, translation and scale, a
//! root's fade and freeze, content-box text, disabled ancestors' look,
//! [`UiTrack`] animations on the real clock, binding-aware prompts (and, from redo 8.1, [`PromptText`] outside a
//! tree and [`UiReveals`], text shown by count) and the router's capture-next-input mode for rebinding. M57 adds the mesh kind,
//! its [`UiVertex`] triangles and their paint command, vertical scroll
//! panels (paint-only offsets, the wheel, scrolling focus into view), drag
//! handles that move their root, [`WindowPlacements`], the file that keeps
//! named windows' places, and [`WidgetDirty`], what a widget waits on. M58
//! gives the debug layers a scale of their own, raises a pressed window,
//! paints [`UiShadow`]s as meshes, keeps a line limit in the measure double
//! and a zoom in the placements file. The UI pass (redo 7.17) adds widget
//! keys, bare groups, named text styles, sizes and sounds in the theme,
//! text outlines and shadows, shrinking labels and [`widgets`], the
//! template shell's builders. Screens as data (redo 7.20) add screen files,
//! the manifest's `ui_screens`, built with the game's bindings. Nothing here
//! draws: the render crate consumes the paint list.

pub mod anim;
pub mod control;
pub mod event;
pub mod field;
pub mod focus;
pub mod geometry;
pub mod hit;
pub mod id;
pub mod layout;
pub mod look;
pub mod measure;
pub mod node;
pub mod paint;
pub mod prompt;
pub mod reveal;
pub mod route;
pub mod screen_build;
pub mod screen_file;
pub mod scroll;
pub mod style;
pub mod theme;
pub mod theme_file;
pub mod tree;
pub mod widgets;
pub mod window;

pub use anim::{UiChain, UiProperty, UiTrack, ui_animate_system};
pub use control::SliderRange;
pub use event::{UiEvent, UiValue};
pub use focus::NavDirection;
pub use geometry::Rect;
pub use id::{UiKey, WidgetId};
pub use look::{Look, LookState, LookTrack};
pub use measure::{FixedAdvanceMeasure, MeasureCounts};
pub use node::{
    CursorIcon, PointerSprite, Role, UiLayer, UiShadow, UiVertex, Visibility, WidgetKind,
};
pub use paint::{ClipRect, PaintCommand, PaintList, UiDebug, to_physical};
pub use prompt::PromptText;
pub use reveal::UiReveals;
pub use route::{
    BACK_KEY, InputDevice, UI_ACCEPT, UI_CANCEL, UI_DOWN, UI_LEFT, UI_NEXT, UI_PREV, UI_RIGHT,
    UI_UP, UiRouteSettings, UiRouter, ui_route_system,
};
pub use screen_build::{BuiltScreen, KeyedAction, Tooltip, UiAction, UiBindings, UiRow, UiScreens};
pub use screen_file::{
    SCREEN_VERSION, ScreenAction, ScreenError, ScreenFile, ScreenFileError, ScreenNames,
    ScreenSetting, UiScreenRegistry,
};
pub use style::{
    Align, Anchor, Direction, Edges, Grid, Justify, LayoutStyle, Placement, Sizing, Track,
};
pub use theme::{
    ColorTokens, FontTokens, KindStyle, KindStyles, NamedStyle, RadiusTokens, ResolvedStyle,
    SpacingTokens, StyleOverrides, TextOverrides, TextTokens, Theme, ThemeEpoch, ThemeNames,
    ThemeSounds, Tokens, VisualStyle, WidgetState, contrast_ratio,
};
pub use theme_file::{ThemeFile, ThemeFileError, UiThemeRegistry};
pub use tree::{LayoutStats, POINTER_KEY, UiTree, WidgetDirty};
pub use window::WindowPlacements;
