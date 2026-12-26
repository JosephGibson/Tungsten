//! Screens built from files (redo 7.20): [`build`] makes a new root from a
//! `ui_screens` file through [`widgets`]' builders, in file order, and
//! records the live screen in [`UiScreens`]; [`refresh`] writes the game's
//! bindings ([`UiBindings`]) into it compare-on-write, so an equal value
//! marks nothing, writes a repeat's changed fields into the rows it has,
//! rebuilds them only when a row comes, goes or moves, and leaves the
//! control the router has captured alone; [`reload`] rebuilds every live
//! screen of a changed file under its root, keeping focus by key; the nodes
//! with an `enter` come in as a build ends and again at [`enter`];
//! [`action`], [`revision`] and [`node`] answer the screen's owner. A
//! binding is a plain `fn` a plugin registers by name in its `build`; none
//! takes arguments, so a screen's state that a binding shows lives in a
//! resource its state owns.

use std::collections::{BTreeMap, HashMap, HashSet};

use glam::Vec2;

use crate::assets::{AssetRegistry, SpriteAssetId};
use crate::ecs::World;
use crate::tween::Easing;

use super::anim::UiTrack;
use super::event::UiValue;
use super::id::{UiKey, WidgetId};
use super::node::UiLayer;
use super::route::UiRouter;
use super::screen_file::{
    AlignName, CornerName, DirectionName, EdgesFile, EnterFile, JustifyName, Kind, LayerName,
    LayoutFile, Length, LimitFile, Node, ScreenAction, ScreenNames, SizingFile, Spacing,
    TooltipFile, TrackFile, UiScreenRegistry,
};
use super::style::{
    Align, Anchor, Direction, Edges, Grid, Justify, LayoutStyle, Placement, Sizing, Track,
};
use super::theme_file::{Color, OverridesFile, resolve};
use super::tree::UiTree;
use super::widgets::{self, Meter};
use super::{SliderRange, Visibility};

/// A row a provider gives a `repeat`: its key, which keys the row's node
/// `<repeat key>/<row key>`, and its fields by name, which the row's nodes
/// read: `field` its text or its image's sprite, `style_field` its text
/// style, `look_field` its look, `enabled_field` and `visible_field` whether
/// it is enabled and shown, off for `false`, and `name_field` its accessible
/// name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UiRow {
    /// The row's key: a name without a `/`, unique among the rows.
    pub key: String,
    /// The row's fields by name.
    pub fields: BTreeMap<String, String>,
}

impl UiRow {
    /// A row keyed `key` with no fields.
    #[must_use]
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            fields: BTreeMap::new(),
        }
    }

    /// This row with `field` set to `value`.
    #[must_use]
    pub fn with(mut self, field: impl Into<String>, value: impl Into<String>) -> Self {
        self.fields.insert(field.into(), value.into());
        self
    }

    /// This row with `field` set to a flag, as `enabled_field` and
    /// `visible_field` read one: `true` or `false`.
    #[must_use]
    pub fn flag(self, field: impl Into<String>, on: bool) -> Self {
        self.with(field, on.to_string())
    }
}

/// What an `{"action": …}` gets: the control's key in the file (a repeat
/// row's node: the repeat's), the row it sits in, and a toggle's or a
/// slider's value.
#[derive(Debug, Clone, PartialEq)]
pub struct UiAction {
    /// The control's key in the file; `None` when it has none.
    pub key: Option<String>,
    /// The key of the repeat row the control sits in.
    pub row: Option<String>,
    /// A toggle's or a slider's value; `None` for a button or a choice row.
    pub value: Option<UiValue>,
}

/// A text binding: a text node's, a button's, a choice row's value or a
/// slider row's readout.
pub type TextBinding = fn(&World) -> String;
/// A value binding: a toggle's state, a slider's value or a tab rail's
/// selected tab.
pub type ValueBinding = fn(&World) -> UiValue;
/// A meter's fill, 0 to 1.
pub type FillBinding = fn(&World) -> f32;
/// A visible or enabled binding.
pub type FlagBinding = fn(&World) -> bool;
/// A repeat's rows.
pub type RowProvider = fn(&World) -> Vec<UiRow>;
/// A mount: fills the node it is called with.
pub type MountFn = fn(&mut World, WidgetId);
/// An action a control's `on` names.
pub type ActionFn = fn(&mut World, UiAction);

/// The names a game gives its screens' bindings, row providers, mounts and
/// actions: a `World` resource ([`UiBindings::of`] inserts it) a plugin
/// registers into from its `build`. A second registration of a name
/// replaces the first.
#[derive(Debug, Clone, Default)]
pub struct UiBindings {
    text: HashMap<&'static str, TextBinding>,
    value: HashMap<&'static str, ValueBinding>,
    fill: HashMap<&'static str, FillBinding>,
    visible: HashMap<&'static str, FlagBinding>,
    enabled: HashMap<&'static str, FlagBinding>,
    rows: HashMap<&'static str, RowProvider>,
    mounts: HashMap<&'static str, MountFn>,
    actions: HashMap<&'static str, ActionFn>,
    image: HashMap<&'static str, TextBinding>,
    style: HashMap<&'static str, TextBinding>,
    look: HashMap<&'static str, TextBinding>,
}

impl UiBindings {
    /// The world's bindings, inserted empty when it has none.
    pub fn of(world: &mut World) -> &mut Self {
        if !world.has_resource::<Self>() {
            world.insert_resource(Self::default());
        }
        world.resource_mut::<Self>()
    }

    /// Registers text binding `name`.
    pub fn text(&mut self, name: &'static str, read: TextBinding) -> &mut Self {
        self.text.insert(name, read);
        self
    }

    /// Registers value binding `name`: a toggle's [`UiValue::Bool`], a
    /// slider's [`UiValue::Number`] or a tab rail's selected tab's index as
    /// a number.
    pub fn value(&mut self, name: &'static str, read: ValueBinding) -> &mut Self {
        self.value.insert(name, read);
        self
    }

    /// Registers fill binding `name`, a meter's share.
    pub fn fill(&mut self, name: &'static str, read: FillBinding) -> &mut Self {
        self.fill.insert(name, read);
        self
    }

    /// Registers visible binding `name`: a node shown, or taken out of the
    /// layout.
    pub fn visible(&mut self, name: &'static str, read: FlagBinding) -> &mut Self {
        self.visible.insert(name, read);
        self
    }

    /// Registers enabled binding `name`.
    pub fn enabled(&mut self, name: &'static str, read: FlagBinding) -> &mut Self {
        self.enabled.insert(name, read);
        self
    }

    /// Registers image binding `name` (`D-317`): an image's sprite by its
    /// manifest name; an empty or unknown name collapses the image.
    pub fn image(&mut self, name: &'static str, read: TextBinding) -> &mut Self {
        self.image.insert(name, read);
        self
    }

    /// Registers style binding `name` (`D-317`): a text kind's theme text
    /// style by name; an empty name gives the node back the style it was
    /// built with.
    pub fn style(&mut self, name: &'static str, read: TextBinding) -> &mut Self {
        self.style.insert(name, read);
        self
    }

    /// Registers look binding `name`: a node's theme look by name
    /// ([`UiTree::set_look`]); an empty name gives the node back the look it
    /// was built with.
    pub fn look(&mut self, name: &'static str, read: TextBinding) -> &mut Self {
        self.look.insert(name, read);
        self
    }

    /// Registers row provider `name`, a repeat's rows.
    pub fn rows(&mut self, name: &'static str, read: RowProvider) -> &mut Self {
        self.rows.insert(name, read);
        self
    }

    /// Registers mount `name`, called with its node after each build.
    pub fn mount(&mut self, name: &'static str, fill: MountFn) -> &mut Self {
        self.mounts.insert(name, fill);
        self
    }

    /// Registers action `name`.
    pub fn action(&mut self, name: &'static str, run: ActionFn) -> &mut Self {
        self.actions.insert(name, run);
        self
    }

    /// The action registered as `name`.
    #[must_use]
    pub fn action_named(&self, name: &str) -> Option<ActionFn> {
        self.actions.get(name).copied()
    }

    /// The registered names by kind, in a [`ScreenNames`] whose styles,
    /// looks, sizes and screens are left empty.
    #[must_use]
    pub fn names(&self) -> ScreenNames {
        fn names<T>(map: &HashMap<&'static str, T>) -> std::collections::BTreeSet<String> {
            map.keys().map(|name| (*name).to_owned()).collect()
        }
        ScreenNames {
            text: names(&self.text),
            value: names(&self.value),
            fill: names(&self.fill),
            visible: names(&self.visible),
            enabled: names(&self.enabled),
            rows: names(&self.rows),
            mounts: names(&self.mounts),
            actions: names(&self.actions),
            image: names(&self.image),
            style: names(&self.style),
            look: names(&self.look),
            ..ScreenNames::default()
        }
    }
}

/// A control's action in a built screen, from its `on`: what to do, the key
/// and row its [`UiAction`] carries, and whether it runs at the control's
/// commit, as a toggle's and a slider's do, or at its activation, as a
/// button's and a choice row's do.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyedAction {
    /// What the file's `on` says.
    pub action: ScreenAction,
    /// The control's key in the file: a repeat row's node takes the
    /// repeat's.
    pub key: Option<String>,
    /// The key of the repeat row the control sits in.
    pub row: Option<String>,
    /// Whether it runs at the control's commit rather than its activation.
    pub on_commit: bool,
    /// Whether a value binding shows the control's value; a setting's
    /// control without one shows the setting.
    pub value_bound: bool,
}

/// A screen [`build`] made: its root, and where the file's children went,
/// a `screen`'s card or a bare root itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltScreen {
    /// The root.
    pub root: WidgetId,
    /// A `screen`'s card; a bare root itself.
    pub card: WidgetId,
}

/// The live screens built from files, a `World` resource [`build`] inserts:
/// each one's ID, root, revision, bound nodes, repeats and keyed actions.
/// Entries whose root is gone are pruned at the next build.
#[derive(Debug, Default)]
pub struct UiScreens {
    live: Vec<Live>,
    warned: HashSet<String>,
}

impl UiScreens {
    /// The live screens' roots and the IDs they were built from, in build
    /// order.
    pub fn roots(&self) -> impl Iterator<Item = (WidgetId, &str)> {
        self.live.iter().map(|live| (live.root, live.id.as_str()))
    }

    /// Logs `message` once per `once`.
    fn warn(&mut self, once: String, message: &str) {
        if self.warned.insert(once) {
            log::warn!("{message}");
        }
    }
}

#[derive(Debug)]
struct Live {
    id: String,
    root: WidgetId,
    /// A `screen`'s card; a bare root itself.
    card: WidgetId,
    shape: Shape,
    /// Whether its file has an `enter`.
    has_enter: bool,
    revision: u32,
    part: Part,
    repeats: Vec<Repeat>,
}

/// What a reload cannot change under a kept root: its kind, layer and
/// modality.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shape {
    kind: Kind,
    layer: Option<LayerName>,
    modal: bool,
}

impl Shape {
    fn of(root: &Node) -> Self {
        Self {
            kind: root.kind,
            layer: root.layer,
            modal: root.modal,
        }
    }
}

/// What a build records of a file's body or of a repeat's rows: the bound
/// nodes, the actions, each node's tooltip, and the images whose sprite the
/// file names, which the build resolves once its tree is free.
#[derive(Debug, Default)]
struct Part {
    bound: Vec<Bound>,
    actions: Vec<(WidgetId, KeyedAction)>,
    tooltips: Vec<(WidgetId, Tooltip)>,
    sprites: Vec<Sprite>,
    /// What each node with a style or a look binding names of its own,
    /// which an empty name restores.
    owns: Vec<(WidgetId, Named, Option<String>)>,
    /// Each tab rail's looks, when its open tab has one.
    rails: Vec<(WidgetId, TabLooks)>,
    /// The nodes that come in.
    enters: Vec<Enter>,
    /// What the fields of a repeat's rows set, written once the tree is
    /// free and again where one changed.
    fields: Vec<RowField>,
}

/// What shows beside a screen's widget while it is hovered or holds
/// visible focus (`D-317`): a line of text, or a `ui_screens` file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Tooltip {
    /// A line of text.
    Text(String),
    /// The `ui_screens` file with this ID.
    Screen(String),
}

/// The rows of a repeat that come in one after another; those past them come
/// with the last.
const STAGGERED_ROWS: usize = 10;

/// A node that comes in, by its file's `enter`.
#[derive(Debug, Clone, Copy)]
struct Enter {
    node: WidgetId,
    /// What moves: a setting row's caption goes with its control.
    moves: WidgetId,
    file: EnterFile,
    /// Its row's place in its repeat; 0 outside one.
    row: usize,
}

impl Enter {
    /// Puts it at its start and runs it into its place.
    fn play(self, tree: &mut UiTree) {
        let EnterFile { secs, .. } = self.file;
        let row = self.row.min(STAGGERED_ROWS - 1) as f32;
        let wait = self.file.delay + self.file.stagger * row;
        let eased = |track: UiTrack| track.with_easing(Easing::CubicOut).with_delay(wait);
        if let Some(from) = self.file.from {
            let track = UiTrack::translation(from.into(), Vec2::ZERO, secs);
            tree.animate(self.moves, eased(track));
        }
        if self.file.fade {
            tree.animate(self.moves, eased(UiTrack::opacity(0.0, 1.0, secs)));
        }
    }
}

/// The look of a rail's open tab and that of its others.
#[derive(Debug, Clone)]
struct TabLooks {
    chosen: String,
    look: Option<String>,
}

/// What of its theme a node names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Named {
    Style,
    Look,
}

impl Named {
    /// The one `id` names.
    fn of(self, tree: &UiTree, id: WidgetId) -> Option<&str> {
        match self {
            Self::Style => tree.text_style(id),
            Self::Look => tree.look(id),
        }
    }

    /// Has `id` name `name`.
    fn set(self, tree: &mut UiTree, id: WidgetId, name: Option<&str>) {
        match self {
            Self::Style => tree.set_text_style(id, name),
            Self::Look => tree.set_look(id, name),
        }
    }
}

#[derive(Debug)]
struct Repeat {
    container: WidgetId,
    key: String,
    rows_of: Option<RowProvider>,
    template: Node,
    /// Whether a row's children lie in the container's grid, with no node
    /// of the row's.
    cells: bool,
    /// The container's children before its rows, built once.
    head: usize,
    /// Whether the rows hold a mount, which only a rebuild fills again.
    mounted: bool,
    /// The rows last written; `None` before the first refresh.
    rows: Option<Vec<UiRow>>,
    part: Part,
}

impl Repeat {
    /// Whether `rows` go into the nodes it has: the same keys in the same
    /// order, and no mount in them.
    fn holds(&self, rows: &[UiRow]) -> bool {
        let same = |own: &Vec<UiRow>| {
            own.len() == rows.len() && own.iter().zip(rows).all(|(own, row)| own.key == row.key)
        };
        !self.mounted && self.rows.as_ref().is_some_and(same)
    }

    /// Whether the row `node` lies in reads otherwise in `rows`.
    fn changes(&self, tree: &UiTree, node: WidgetId, rows: &[UiRow]) -> bool {
        let mut built = tree.children(self.container).iter().skip(self.head);
        let Some(at) = built.position(|child| tree.is_within(node, *child)) else {
            return false;
        };
        let row = if self.cells {
            at / self.template.children.len()
        } else {
            at
        };
        self.rows.as_ref().and_then(|own| own.get(row)) != rows.get(row)
    }
}

/// A node a row's field writes: the row's place in its repeat, the node,
/// the field's name and what it sets.
#[derive(Debug, Clone)]
struct RowField {
    row: usize,
    node: WidgetId,
    field: String,
    sets: Sets,
}

impl RowField {
    /// Its value in `rows`; `None` in a row without the field.
    fn of<'a>(&self, rows: &'a [UiRow]) -> Option<&'a str> {
        let row = rows.get(self.row)?;
        row.fields.get(&self.field).map(String::as_str)
    }
}

/// What a row's field sets of its node.
#[derive(Debug, Clone)]
enum Sets {
    Text,
    Sprite(Fit),
    /// The text style or the look; an empty name gives back this one, the
    /// node's own.
    Named(Named, Option<String>),
    Enabled,
    /// Whether it is shown, and what it is while it is not.
    Visible(Visibility),
    /// The accessible name; an empty one gives back this one, the node's
    /// own.
    Name(Option<String>),
}

/// A bound node and its binding.
#[derive(Debug, Clone, Copy)]
enum Bound {
    Text(WidgetId, TextBinding),
    Toggle(WidgetId, ValueBinding),
    Slider(WidgetId, ValueBinding),
    Tabs(WidgetId, ValueBinding),
    Fill(Meter, [u8; 4], FillBinding),
    Visible(WidgetId, FlagBinding, Visibility),
    Enabled(WidgetId, FlagBinding),
    Image(WidgetId, TextBinding, Fit),
    Named(WidgetId, Named, TextBinding),
}

/// An image whose sprite a build resolves once the tree is free: its node,
/// the sprite's name and how it takes it.
type Sprite = (WidgetId, String, Fit);

/// How an image takes its sprite: which of its axes, width then height, the
/// file leaves to the sprite's own size, and what the image is without one.
#[derive(Debug, Clone, Copy)]
struct Fit {
    auto: [bool; 2],
    off: Visibility,
}

impl Fit {
    fn of(node: &Node, place: Place) -> Self {
        let auto = node.layout.as_ref().map_or([true, true], |layout| {
            [layout.width.is_none(), layout.height.is_none()]
        });
        Self {
            auto,
            off: place.off(),
        }
    }
}

/// Where a build puts a node: anywhere, as a repeat's row, or in a line of
/// a repeat of `cells`, whose head and rows share one grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Any,
    Row,
    Cell,
}

impl Place {
    /// What a node there is while it is not shown: a cell keeps its place in
    /// the grid, since one taken out would move every cell after it.
    fn off(self) -> Visibility {
        if self == Self::Cell {
            Visibility::Hidden
        } else {
            Visibility::Collapsed
        }
    }
}

/// Builds the `ui_screens` file `id` as a new root, in file order, records
/// it in [`UiScreens`], calls each mount with its node, [`refresh`]es it and
/// plays its opening ([`enter`]). `None` for an ID not loaded, warning once.
/// A name the world's
/// [`UiBindings`] lacks warns once and its binding, mount or action is
/// skipped; `tungsten check` refuses it.
pub fn build(world: &mut World, id: &str) -> Option<BuiltScreen> {
    let file = world
        .get_resource::<UiScreenRegistry>()
        .and_then(|registry| registry.get(id))
        .cloned();
    let mut screens = world.remove_resource::<UiScreens>().unwrap_or_default();
    let Some(file) = file else {
        screens.warn(
            format!("screen {id}"),
            &format!("no ui screen '{id}' is loaded"),
        );
        world.insert_resource(screens);
        return None;
    };
    let bindings = world
        .get_resource::<UiBindings>()
        .cloned()
        .unwrap_or_default();
    let tree = world.resource_mut::<UiTree>();
    screens.live.retain(|live| tree.contains(live.root));
    let mut builder = Builder::new(&bindings, id);
    let built = builder.root(tree, &file.root);
    let Builder {
        mut part,
        repeats,
        mounts,
        fields,
        warnings,
        ..
    } = builder;
    let sprites = std::mem::take(&mut part.sprites);
    for (once, message) in warnings {
        screens.warn(once, &message);
    }
    screens.live.push(Live {
        id: id.to_owned(),
        root: built.root,
        card: built.card,
        shape: Shape::of(&file.root),
        has_enter: file.has_enter(),
        revision: 0,
        part,
        repeats,
    });
    world.insert_resource(screens);
    for (mount, node) in mounts {
        mount(world, node);
    }
    for (field, read) in fields {
        let text = read(world);
        world.resource_mut::<UiTree>().set_field_value(field, text);
    }
    for (image, name, fit) in sprites {
        show_sprite(world, image, &name, fit);
    }
    refresh(world, built.root);
    enter(world, built.root);
    Some(built)
}

/// Plays the opening of `node` and of what lies under it, in a screen built
/// from a file: each with an `enter` goes to its start and comes in, eased
/// out, on the real clock. [`build`] plays the whole screen's; a refresh and
/// a [`reload`] play none, so a node they build is in its place at once.
pub fn enter(world: &mut World, node: WidgetId) {
    let (Some(live), Some(tree)) = (live_of(world, node), world.get_resource::<UiTree>()) else {
        return;
    };
    let enters = live.parts().flat_map(|part| &part.enters);
    let under: Vec<Enter> = enters
        .filter(|enter| tree.is_within(enter.node, node))
        .copied()
        .collect();
    let tree = world.resource_mut::<UiTree>();
    for enter in under {
        enter.play(tree);
    }
}

/// Whether a node of the screen built at `root` has an `enter`, so the
/// screen's root neither slides in nor out; `false` for a root no screen
/// was built at.
#[must_use]
pub fn has_enter(world: &World, root: WidgetId) -> bool {
    live(world, root).is_some_and(|live| live.has_enter)
}

/// Sets image `image`'s sprite to the one named `name` in the world's
/// assets and shows it, each axis `fit` leaves to it at the sprite's own
/// size, so the parent's stretch leaves it whole; an empty name collapses
/// it, or hides it in a line of cells, an unknown one too, warned once a
/// name (`D-317`).
fn show_sprite(world: &mut World, image: WidgetId, name: &str, fit: Fit) {
    let found = if name.is_empty() {
        None
    } else {
        world.get_resource::<AssetRegistry>().and_then(|assets| {
            let sprite = assets.sprite_id(name)?;
            let (w, h) = assets.sprite_size(sprite)?;
            Some((sprite, Vec2::new(w as f32, h as f32)))
        })
    };
    if found.is_none() && !name.is_empty() {
        let root = world
            .get_resource::<UiTree>()
            .and_then(|tree| tree.root_of(image));
        let screen = root
            .and_then(|root| live(world, root))
            .map(|live| live.id.clone())
            .unwrap_or_default();
        if let Some(screens) = world.get_resource_mut::<UiScreens>() {
            screens.warn(
                format!("sprite {screen} {name}"),
                &format!("ui screen '{screen}': no sprite '{name}' is loaded; its image collapses"),
            );
        }
    }
    let tree = world.resource_mut::<UiTree>();
    let size = found.map_or(Vec2::ZERO, |(_, size)| size);
    tree.edit_layout(image, |style| {
        if fit.auto[0] {
            style.width = Sizing::Px(size.x);
        }
        if fit.auto[1] {
            style.height = Sizing::Px(size.y);
        }
    });
    if let Some((sprite, size)) = found {
        tree.set_image(image, sprite, size);
        if tree.visibility(image) == Some(fit.off) {
            tree.set_visibility(image, Visibility::Visible);
        }
    } else {
        // Without a size it has no sprite to show, whatever its flags say.
        if let Some(old) = tree.node(image).and_then(|node| node.image) {
            tree.set_image(image, old.sprite, Vec2::ZERO);
        }
        tree.set_visibility(image, fit.off);
    }
}

/// The tooltip of `widget`, a node of a screen built from a file, as its
/// file's `tooltip` gives it; `None` for a node with none (`D-317`).
#[must_use]
pub fn tooltip(world: &World, widget: WidgetId) -> Option<&Tooltip> {
    let mut tooltips = live_of(world, widget)?
        .parts()
        .flat_map(|part| &part.tooltips);
    tooltips
        .find(|(id, _)| *id == widget)
        .map(|(_, tooltip)| tooltip)
}

/// Writes every binding of the screen built at `root` from the world,
/// compare-on-write, so equal values mark nothing. First each repeat takes
/// its provider's rows: the same keys in the same order write the fields
/// that changed into the nodes it has, so focus, a capture and a drag stand
/// while their control stays enabled and shown; any other rows, rows with a
/// mount or a change of the row a drag (`D-317`) carries, which ends it, are
/// built anew, and focus held in them goes to the node with the focused
/// one's key. It never writes the value of the control the
/// router has captured, from its press to its release or cancel, so a drag
/// keeps its draft. A root no screen was built at does nothing.
pub fn refresh(world: &mut World, root: WidgetId) {
    let changed: Vec<(usize, Vec<UiRow>, bool)> = {
        let shared: &World = world;
        let (Some(live), Some(tree)) = (live(shared, root), shared.get_resource::<UiTree>()) else {
            return;
        };
        let router = shared.get_resource::<UiRouter>();
        let carried = router.and_then(UiRouter::dragging);
        live.repeats
            .iter()
            .enumerate()
            .filter_map(|(at, repeat)| {
                let rows = (repeat.rows_of?)(shared);
                let ends = carried.is_some_and(|source| repeat.changes(tree, source, &rows));
                let holds = repeat.holds(&rows) && !ends;
                (repeat.rows.as_ref() != Some(&rows)).then_some((at, rows, holds))
            })
            .collect()
    };
    for (at, rows, holds) in changed {
        if holds {
            write_rows(world, root, at, rows);
        } else {
            rebuild_rows(world, root, at, rows);
        }
    }
    let captured = world
        .get_resource::<UiRouter>()
        .and_then(UiRouter::captured);
    let mut at = 0;
    while let Some(bound) = live(world, root).and_then(|live| live.bound(at)) {
        at += 1;
        write(world, bound, captured);
    }
}

/// Rebuilds every live screen built from `id` with the file the registry
/// now holds, a hot reload's: the root kept, so its state's ownership,
/// cover, tracks and slide stand; every child of the root and its card
/// removed and built again from the file, the root's and the card's own
/// `layout` and `overrides` edited in place; mounts called again, the
/// bindings refreshed and the revision raised. Focus moves only when it lay
/// under the root: to the new node with the focused node's key, else to the
/// root's first that can take focus. A root of the other kind, or a
/// changed `layer` or `modal`, waits for the next build and warns once.
/// Entries whose root is gone are pruned.
pub fn reload(world: &mut World, id: &str) {
    let Some(file) = world
        .get_resource::<UiScreenRegistry>()
        .and_then(|registry| registry.get(id))
        .cloned()
    else {
        return;
    };
    let bindings = world
        .get_resource::<UiBindings>()
        .cloned()
        .unwrap_or_default();
    let Some(mut screens) = world.remove_resource::<UiScreens>() else {
        return;
    };
    let tree = world.resource_mut::<UiTree>();
    screens.live.retain(|live| tree.contains(live.root));
    let shape = Shape::of(&file.root);
    let (mut mounts, mut warnings, mut rebuilt) = (Vec::new(), Vec::new(), Vec::new());
    let mut sprites: Vec<Sprite> = Vec::new();
    for live in screens.live.iter_mut().filter(|live| live.id == id) {
        if live.shape != shape {
            warnings.push((
                format!("shape {id}"),
                format!(
                    "ui screen '{id}': its root's kind, layer or modal changed; its open screens keep theirs until built again"
                ),
            ));
            continue;
        }
        let focused = tree
            .focused()
            .filter(|focused| tree.root_of(*focused) == Some(live.root));
        let key = focused.and_then(|focused| tree.key_name(focused).map(str::to_owned));
        let mut body = tree.children(live.card).to_vec();
        if live.card != live.root {
            let over = tree.children(live.root).iter().copied();
            body.extend(over.filter(|child| *child != live.card));
        }
        for child in body {
            tree.remove(child);
        }
        let mut builder = Builder::new(&bindings, id);
        builder.body(tree, live.root, live.card, &file.root);
        sprites.append(&mut builder.part.sprites);
        live.part = std::mem::take(&mut builder.part);
        live.repeats = std::mem::take(&mut builder.repeats);
        live.has_enter = file.has_enter();
        live.revision += 1;
        mounts.append(&mut builder.mounts);
        warnings.append(&mut builder.warnings);
        rebuilt.push((live.root, focused.map(|_| key)));
    }
    for (once, message) in warnings {
        screens.warn(once, &message);
    }
    world.insert_resource(screens);
    for (image, name, fit) in sprites {
        show_sprite(world, image, &name, fit);
    }
    for (mount, node) in mounts {
        mount(world, node);
    }
    for (root, focus) in rebuilt {
        refresh(world, root);
        if let Some(key) = focus {
            let tree = world.resource_mut::<UiTree>();
            let keyed = key.and_then(|key| tree.find_key(root, UiKey::new(&key)));
            let target = keyed
                .filter(|node| tree.can_focus(*node))
                .or_else(|| first_focusable(tree, root));
            if let Some(target) = target {
                tree.focus(target);
            }
        }
    }
}

/// The first node under `root`, depth first, that can take focus.
fn first_focusable(tree: &UiTree, root: WidgetId) -> Option<WidgetId> {
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        if tree.can_focus(id) {
            return Some(id);
        }
        stack.extend(tree.children(id).iter().rev());
    }
    None
}

/// The name of `kind` that bound node `id` was built with, which an empty
/// one restores.
fn own_name(world: &World, id: WidgetId, kind: Named) -> Option<&str> {
    let own = |(node, named, _): &&(WidgetId, Named, _)| (*node, *named) == (id, kind);
    let mut owns = live_of(world, id)?.parts().flat_map(|part| &part.owns);
    owns.find(own).and_then(|(.., name)| name.as_deref())
}

/// The looks of tab rail `rail`, when its open tab has one.
fn tab_looks(world: &World, rail: WidgetId) -> Option<&TabLooks> {
    let mut rails = live_of(world, rail)?.parts().flat_map(|part| &part.rails);
    rails.find(|(id, _)| *id == rail).map(|(_, looks)| looks)
}

/// The live screen `id` lies in.
fn live_of(world: &World, id: WidgetId) -> Option<&Live> {
    live(world, world.get_resource::<UiTree>()?.root_of(id)?)
}

/// The live screen built at `root`.
fn live(world: &World, root: WidgetId) -> Option<&Live> {
    let screens = world.get_resource::<UiScreens>()?;
    screens.live.iter().find(|live| live.root == root)
}

/// Repeat `at` of the live screen built at `root`.
fn repeat_mut(world: &mut World, root: WidgetId, at: usize) -> Option<&mut Repeat> {
    let screens = world.get_resource_mut::<UiScreens>()?;
    let live = screens.live.iter_mut().find(|live| live.root == root)?;
    live.repeats.get_mut(at)
}

impl Live {
    /// The body's part, then each repeat's rows'.
    fn parts(&self) -> impl Iterator<Item = &Part> {
        std::iter::once(&self.part).chain(self.repeats.iter().map(|repeat| &repeat.part))
    }

    /// The `at`th bound node: the body's, then each repeat's rows'.
    fn bound(&self, at: usize) -> Option<Bound> {
        let mut at = at;
        for part in self.parts() {
            if let Some(bound) = part.bound.get(at) {
                return Some(*bound);
            }
            at -= part.bound.len();
        }
        None
    }

    fn actions(&self) -> impl Iterator<Item = &(WidgetId, KeyedAction)> {
        self.parts().flat_map(|part| &part.actions)
    }
}

/// Reads `bound`'s binding from the world and writes it to its node.
fn write(world: &mut World, bound: Bound, captured: Option<WidgetId>) {
    match bound {
        Bound::Text(id, read) => {
            let text = read(world);
            world.resource_mut::<UiTree>().set_plain_text(id, &text);
        }
        Bound::Toggle(id, read) => {
            if let (Some(on), false) = (read(world).as_bool(), captured == Some(id)) {
                world.resource_mut::<UiTree>().set_toggled(id, on);
            }
        }
        Bound::Slider(id, read) => {
            if let (Some(value), false) = (read(world).as_number(), captured == Some(id)) {
                world.resource_mut::<UiTree>().set_slider_value(id, value);
            }
        }
        Bound::Tabs(rail, read) => {
            if let Some(selected) = read(world).as_number() {
                let looks = tab_looks(world, rail).cloned();
                let tree = world.resource_mut::<UiTree>();
                select(tree, rail, selected, looks.as_ref());
            }
        }
        Bound::Fill(meter, color, read) => {
            let share = read(world);
            meter.set(world.resource_mut::<UiTree>(), share, color);
        }
        Bound::Visible(id, read, off) => {
            let shown = read(world);
            show(world.resource_mut::<UiTree>(), id, shown, off);
        }
        Bound::Enabled(id, read) => {
            let enabled = read(world);
            world.resource_mut::<UiTree>().set_enabled(id, enabled);
        }
        Bound::Image(id, read, fit) => {
            let name = read(world);
            show_sprite(world, id, &name, fit);
        }
        Bound::Named(id, kind, read) => {
            let name = read(world);
            let shared: &World = world;
            let want = if name.is_empty() {
                own_name(shared, id, kind)
            } else {
                Some(name.as_str())
            };
            if kind.of(shared.resource::<UiTree>(), id) != want {
                let want = want.map(str::to_owned);
                kind.set(world.resource_mut::<UiTree>(), id, want.as_deref());
            }
        }
    }
}

/// Shows the bar of the tab rail's tab `selected` and hides the others',
/// as [`widgets::select_tab`] does, or with `looks` has it wear the open
/// tab's and takes every bar out of the layout, so a name stands alone in
/// its tab; a selection off the rail opens none.
fn select(tree: &mut UiTree, rail: WidgetId, selected: f32, looks: Option<&TabLooks>) {
    for at in 0..tree.children(rail).len() {
        let tab = tree.children(rail)[at];
        let open = at as f32 == selected;
        let mut shown = [Visibility::Hidden, Visibility::Visible][usize::from(open)];
        if let Some(looks) = looks {
            let look = if open {
                Some(&looks.chosen)
            } else {
                looks.look.as_ref()
            };
            tree.set_look(tab, look.map(String::as_str));
            shown = Visibility::Collapsed;
        }
        if let Some(&bar) = tree.children(tab).last() {
            tree.set_visibility(bar, shown);
        }
    }
}

/// Shows `id`, or makes it `off`, as an image that found no sprite stays.
fn show(tree: &mut UiTree, id: WidgetId, shown: bool, off: Visibility) {
    let image = tree.node(id).and_then(|node| node.image);
    let empty = image.is_some_and(|image| image.natural_size == Vec2::ZERO);
    let shown = shown && !empty;
    tree.set_visibility(id, if shown { Visibility::Visible } else { off });
}

/// What shows, hides or comes in for a node of `kind` built as `id`: a
/// setting row's caption goes with its control, which `id` is.
fn shown_by(tree: &UiTree, id: WidgetId, kind: Kind) -> WidgetId {
    match kind {
        Kind::ChoiceRow | Kind::ToggleRow | Kind::SliderRow => tree.parent(id).unwrap_or(id),
        _ => id,
    }
}

/// Writes the fields of `rows` that changed into the nodes repeat `at` of
/// the screen at `root` has, its rows' keys the same.
fn write_rows(world: &mut World, root: WidgetId, at: usize, rows: Vec<UiRow>) {
    let Some(repeat) = repeat_mut(world, root, at) else {
        return;
    };
    let old = repeat.rows.take().unwrap_or_default();
    let fields = repeat.part.fields.iter();
    let changed: Vec<RowField> = fields
        .filter(|field| field.of(&old) != field.of(&rows))
        .cloned()
        .collect();
    for field in &changed {
        write_field(world, root, field, &rows);
    }
    if let Some(repeat) = repeat_mut(world, root, at) {
        repeat.rows = Some(rows);
    }
}

/// Writes `field`'s value in `rows` to its node. A row without the field
/// leaves the node its own style, look and name, enabled and shown; a text
/// or an image shows empty, warned once a field.
fn write_field(world: &mut World, root: WidgetId, field: &RowField, rows: &[UiRow]) {
    let found = field.of(rows);
    let (id, value) = (field.node, found.unwrap_or_default());
    if found.is_none() && matches!(field.sets, Sets::Text | Sets::Sprite(_)) {
        let screen = live(world, root).map_or_else(String::new, |live| live.id.clone());
        let key = rows.get(field.row).map_or("", |row| row.key.as_str());
        let name = &field.field;
        world.resource_mut::<UiScreens>().warn(
            format!("field {screen} {name}"),
            &format!("ui screen '{screen}': row '{key}' has no field '{name}'; it shows empty"),
        );
    }
    let tree = world.resource_mut::<UiTree>();
    let named = Some(value).filter(|name| !name.is_empty());
    match &field.sets {
        Sets::Text => {
            tree.set_plain_text(id, value);
        }
        Sets::Sprite(fit) => show_sprite(world, id, value, *fit),
        Sets::Named(kind, own) => kind.set(tree, id, named.or(own.as_deref())),
        Sets::Enabled => tree.set_enabled(id, value != "false"),
        Sets::Visible(off) => show(tree, id, value != "false", *off),
        Sets::Name(own) => {
            let name = named.or(own.as_deref()).map(str::to_owned);
            tree.set_accessible_name(id, name);
        }
    }
}

/// Rebuilds repeat `at` of the screen at `root` with `rows`: its old rows
/// removed, its head kept, a node per row built from its template, keyed by
/// the row, or in a repeat of cells the row's children alone; a row whose
/// key repeats or holds a `/` warns once and builds unkeyed and actionless.
/// Focus the old rows held goes to the new node with its key, when that can
/// take it.
fn rebuild_rows(world: &mut World, root: WidgetId, at: usize, rows: Vec<UiRow>) {
    let Some((id, container, head, cells, key, template)) = live(world, root).and_then(|live| {
        let repeat = live.repeats.get(at)?;
        Some((
            live.id.clone(),
            repeat.container,
            repeat.head,
            repeat.cells,
            repeat.key.clone(),
            repeat.template.clone(),
        ))
    }) else {
        return;
    };
    let bindings = world
        .get_resource::<UiBindings>()
        .cloned()
        .unwrap_or_default();
    let tree = world.resource_mut::<UiTree>();
    let focused = tree
        .focused()
        .filter(|focused| tree.is_within(*focused, container))
        .and_then(|focused| tree.key(focused));
    let old = tree.children(container).iter().skip(head);
    for child in old.copied().collect::<Vec<_>>() {
        tree.remove(child);
    }
    let mut builder = Builder::new(&bindings, &id);
    let mut seen = HashSet::new();
    for (place, row) in rows.iter().enumerate() {
        let keyed = !row.key.is_empty() && !row.key.contains('/') && seen.insert(row.key.as_str());
        if !keyed {
            builder.warnings.push((
                format!("row {id} {key} {}", row.key),
                format!(
                    "ui screen '{id}': repeat '{key}' has row key '{}' twice or with a '/'; that row builds unkeyed and actionless",
                    row.key
                ),
            ));
        }
        builder.row = Some(RowScope {
            prefix: format!("{key}/{}", row.key),
            repeat: key.clone(),
            key: row.key.clone(),
            at: place,
            keyed,
        });
        if cells {
            for cell in &template.children {
                builder.node(tree, container, cell, Place::Cell);
            }
            continue;
        }
        let node = builder.node(tree, container, &template, Place::Row);
        if keyed {
            tree.set_key(node, &format!("{key}/{}", row.key));
        }
    }
    let Builder {
        mut part,
        mounts,
        warnings,
        ..
    } = builder;
    let screens = world.resource_mut::<UiScreens>();
    for (once, message) in warnings {
        screens.warn(once, &message);
    }
    for (image, name, fit) in std::mem::take(&mut part.sprites) {
        show_sprite(world, image, &name, fit);
    }
    for field in &part.fields {
        write_field(world, root, field, &rows);
    }
    if let Some(repeat) = repeat_mut(world, root, at) {
        repeat.rows = Some(rows);
        repeat.part = part;
        repeat.mounted = !mounts.is_empty();
    }
    for (mount, node) in mounts {
        mount(world, node);
    }
    // Set and not focused anew, so its scope keeps where focus came from.
    let tree = world.resource_mut::<UiTree>();
    if let (Some(key), None) = (focused, tree.focused())
        && let Some(node) = tree.find_key(container, key)
        && tree.can_focus(node)
    {
        tree.set_focused(Some(node));
    }
}

/// The action of `widget`, a control of the screen built at `root`, as its
/// file's `on` gives it; `None` for a control with none.
#[must_use]
pub fn action(world: &World, root: WidgetId, widget: WidgetId) -> Option<KeyedAction> {
    let live = live(world, root)?;
    live.actions()
        .find(|(id, _)| *id == widget)
        .map(|(_, action)| action.clone())
}

/// Every control of the screen built at `root` with an action, in build
/// order, the repeats' rows after the body; empty for a root no screen was
/// built at.
#[must_use]
pub fn actions(world: &World, root: WidgetId) -> Vec<(WidgetId, KeyedAction)> {
    live(world, root).map_or_else(Vec::new, |live| live.actions().cloned().collect())
}

/// The revision of the screen built at `root`: 0 when built, raised by
/// each [`reload`] of its file. A node read by key is read again after a
/// revision rises, since a reload rebuilds the nodes under new IDs.
#[must_use]
pub fn revision(world: &World, root: WidgetId) -> Option<u32> {
    live(world, root).map(|live| live.revision)
}

/// The first node under `root` keyed `key`, in tree order.
#[must_use]
pub fn node(world: &World, root: WidgetId, key: &str) -> Option<WidgetId> {
    world
        .get_resource::<UiTree>()?
        .find_key(root, UiKey::new(key))
}

/// The repeat row a build is inside: its key prefix, its repeat's key, its
/// own key and place among the rows, and whether it builds keyed.
struct RowScope {
    prefix: String,
    repeat: String,
    key: String,
    at: usize,
    keyed: bool,
}

/// Builds a file's nodes, recording what refreshes and actions need.
struct Builder<'a> {
    bindings: &'a UiBindings,
    id: &'a str,
    part: Part,
    repeats: Vec<Repeat>,
    mounts: Vec<(MountFn, WidgetId)>,
    /// The text fields whose text binding is read once, at build.
    fields: Vec<(WidgetId, TextBinding)>,
    warnings: Vec<(String, String)>,
    row: Option<RowScope>,
}

impl<'a> Builder<'a> {
    fn new(bindings: &'a UiBindings, id: &'a str) -> Self {
        Self {
            bindings,
            id,
            part: Part::default(),
            repeats: Vec::new(),
            mounts: Vec::new(),
            fields: Vec::new(),
            warnings: Vec::new(),
            row: None,
        }
    }

    /// The root node: a `screen`'s scrim and card, or a bare root.
    fn root(&mut self, tree: &mut UiTree, node: &Node) -> BuiltScreen {
        let (root, card) = if node.kind == Kind::Screen {
            let width = node.width.as_ref().map_or(0.0, |width| length(tree, width));
            widgets::screen(tree, width)
        } else {
            let layer = match node.layer {
                Some(LayerName::Game) => UiLayer::Game,
                _ => UiLayer::GamePopup,
            };
            let root = tree.add_root(layer, LayoutStyle::default());
            if node.modal {
                tree.set_modal(root, true);
            }
            (root, root)
        };
        self.body(tree, root, card, node);
        BuiltScreen { root, card }
    }

    /// The root node's own fields and everything under it: a `screen`'s
    /// card fields, its children in the card and `over` under the root.
    fn body(&mut self, tree: &mut UiTree, root: WidgetId, card: WidgetId, node: &Node) {
        if node.kind == Kind::Screen {
            let width = node.width.as_ref().map_or(0.0, |width| length(tree, width));
            tree.edit_layout(card, |style| style.max_width = Some(width));
            if let Some(file) = &node.card {
                if let Some(layout) = &file.layout {
                    apply_layout(tree, card, layout);
                }
                if let Some(overrides) = &file.overrides {
                    apply_overrides(tree, card, overrides);
                }
            }
        }
        self.common(tree, root, node, Place::Any);
        for child in &node.children {
            self.node(tree, card, child, Place::Any);
        }
        for child in &node.over {
            self.node(tree, root, child, Place::Any);
        }
    }

    /// Builds `node` at its `place` under `parent`, and its children. Its
    /// text is its literal, or empty until its row's field or its binding
    /// is written.
    fn node(&mut self, tree: &mut UiTree, parent: WidgetId, node: &Node, place: Place) -> WidgetId {
        let text = node.text.clone().unwrap_or_default();
        let caption = node.caption.as_deref().unwrap_or_default();
        let id = match node.kind {
            Kind::Row => widgets::row(tree, parent),
            Kind::Column => widgets::column(tree, parent),
            Kind::Panel => tree.panel(parent, LayoutStyle::default()),
            Kind::Scroll => widgets::scroll(tree, parent),
            Kind::Label => tree.label(parent, text.as_str()),
            Kind::Heading => widgets::heading(tree, parent, &text, node.centred),
            Kind::Display => {
                let style = node.style.as_deref().unwrap_or_default();
                widgets::display(tree, parent, &text, style)
            }
            Kind::Note => widgets::note(tree, parent, &text),
            Kind::Small => widgets::small(tree, parent, &text),
            Kind::Prompt => {
                let template = node.template.as_deref().unwrap_or_default();
                widgets::prompt_row(tree, parent, template)
            }
            Kind::Button => {
                let button = widgets::button(tree, parent, &text);
                if node.text.is_none() {
                    // Its name is the text a field or a binding writes.
                    tree.set_accessible_name(button, None);
                }
                button
            }
            Kind::TextField => {
                let field = tree.text_field(parent, text.as_str());
                tree.set_field_max(field, node.max.map(|max| max as usize));
                if let Some(placeholder) = &node.placeholder {
                    tree.set_placeholder(field, placeholder.as_str());
                }
                field
            }
            Kind::ChoiceRow => widgets::choice_row(tree, parent, caption, &text),
            Kind::ToggleRow => widgets::toggle_row(tree, parent, caption, false),
            Kind::SliderRow => {
                let range = node.range.map_or(SliderRange::new(0.0, 1.0), |range| {
                    SliderRange::new(range.min, range.max).with_step(range.step)
                });
                let (slider, readout) = widgets::slider_row(tree, parent, caption, range);
                let bindings = self.bindings;
                let readout_of = node.readout.as_deref();
                if let Some(read) =
                    readout_of.and_then(|name| self.find(name, "text binding", &bindings.text))
                {
                    self.part.bound.push(Bound::Text(readout, read));
                }
                slider
            }
            Kind::TabRail => {
                let captions: Vec<&str> =
                    node.tabs.iter().map(|tab| tab.caption.as_str()).collect();
                let (tabs, _) = widgets::tab_rail(tree, parent, &captions);
                for (tab, file) in tabs.iter().zip(&node.tabs) {
                    self.key(tree, *tab, &file.key);
                }
                let rail = tabs.first().and_then(|tab| tree.parent(*tab));
                let rail = rail.unwrap_or(parent);
                if let Some(chosen) = &node.chosen {
                    let looks = TabLooks {
                        chosen: chosen.clone(),
                        look: node.look.clone(),
                    };
                    self.part.rails.push((rail, looks));
                }
                rail
            }
            Kind::Meter => {
                let size =
                    |side: &Option<Length>| side.as_ref().map_or(0.0, |each| length(tree, each));
                let (width, height) = (size(&node.width), size(&node.height));
                let accent = tree.theme().tokens.colors.accent;
                let color = node
                    .color
                    .as_ref()
                    .map_or(accent, |color| color_of(tree, color));
                let meter = widgets::meter(tree, parent, width, height);
                let bindings = self.bindings;
                let fill_of = node.bind.fill.as_deref();
                if let Some(read) =
                    fill_of.and_then(|name| self.find(name, "fill binding", &bindings.fill))
                {
                    self.part.bound.push(Bound::Fill(meter, color, read));
                }
                meter.track
            }
            Kind::Group
            | Kind::Mount
            | Kind::Repeat
            | Kind::Include
            | Kind::Screen
            | Kind::Root => widgets::group(tree, parent, LayoutStyle::default(), Align::Stretch),
            Kind::Image => {
                let image = tree.image(
                    parent,
                    SpriteAssetId::new(0),
                    Vec2::ZERO,
                    LayoutStyle::default(),
                );
                tree.set_visibility(image, place.off());
                if let Some(tint) = &node.tint {
                    let tint = color_of(tree, tint);
                    tree.set_image_tint(image, tint);
                }
                // A literal sprite, resolved once the tree is free; a row's
                // field and `bind.image` are written.
                if let Some(name) = &node.sprite {
                    let fit = Fit::of(node, place);
                    self.part.sprites.push((image, name.clone(), fit));
                }
                image
            }
        };
        self.common(tree, id, node, place);
        let within = if node.cells { Place::Cell } else { Place::Any };
        for child in node.children.iter().chain(&node.included) {
            self.node(tree, id, child, within);
        }
        match node.kind {
            Kind::Mount => {
                let name = node.mount.as_deref().unwrap_or_default();
                let bindings = self.bindings;
                if let Some(mount) = self.find(name, "mount", &bindings.mounts) {
                    self.mounts.push((mount, id));
                }
            }
            Kind::Repeat => {
                let name = node.rows.as_deref().unwrap_or_default();
                let bindings = self.bindings;
                let rows_of = self.find(name, "row provider", &bindings.rows);
                if let Some(template) = &node.row {
                    self.repeats.push(Repeat {
                        container: id,
                        key: node.key.clone().unwrap_or_default(),
                        rows_of,
                        template: (**template).clone(),
                        cells: node.cells,
                        head: tree.children(id).len(),
                        mounted: false,
                        rows: None,
                        part: Part::default(),
                    });
                }
            }
            _ => {}
        }
        id
    }

    /// Records what the fields of the row a build is inside set of `id`.
    fn row_fields(&mut self, tree: &UiTree, id: WidgetId, node: &Node, place: Place) {
        let Some(scope) = &self.row else {
            return;
        };
        let shows = if node.kind == Kind::Image {
            Sets::Sprite(Fit::of(node, place))
        } else {
            Sets::Text
        };
        let own = |kind: Named| Sets::Named(kind, kind.of(tree, id).map(str::to_owned));
        let shown = shown_by(tree, id, node.kind);
        for (field, id, sets) in [
            (&node.field, id, shows),
            (&node.style_field, id, own(Named::Style)),
            (&node.look_field, id, own(Named::Look)),
            (&node.enabled_field, id, Sets::Enabled),
            (&node.visible_field, shown, Sets::Visible(place.off())),
            // A setting row's control is named by its caption.
            (&node.name_field, id, Sets::Name(node.caption.clone())),
        ] {
            if let Some(field) = field {
                self.part.fields.push(RowField {
                    row: scope.at,
                    node: id,
                    field: field.clone(),
                    sets,
                });
            }
        }
    }

    /// What every kind takes: a key, a layout, overrides, a text style, a
    /// look, the mono and danger text, its row's fields, the bindings, a
    /// tooltip, how it comes in and an action.
    fn common(&mut self, tree: &mut UiTree, id: WidgetId, node: &Node, place: Place) {
        if let Some(key) = node.key.as_deref().filter(|_| place != Place::Row) {
            self.key(tree, id, key);
        }
        if let Some(layout) = &node.layout {
            apply_layout(tree, id, layout);
        }
        if let Some(overrides) = &node.overrides {
            apply_overrides(tree, id, overrides);
        }
        // A reload keeps the root, and with it what the file named before.
        let kept = matches!(node.kind, Kind::Screen | Kind::Root);
        let rail = node.kind == Kind::TabRail;
        if kept || (node.style.is_some() && node.kind != Kind::Display && !rail) {
            tree.set_text_style(id, node.style.as_deref());
        }
        if !rail {
            tree.set_look(id, node.look.as_deref());
        }
        if node.mono {
            widgets::mono(tree, id);
        }
        if node.danger {
            widgets::danger(tree, id);
        }
        if rail && (node.style.is_some() || node.look.is_some()) {
            dress_tabs(tree, id, node);
        }
        if node.drag {
            tree.set_draggable(id, true);
        }
        if node.drop {
            tree.set_drop_target(id, true);
        }
        let (bind, bindings) = (&node.bind, self.bindings);
        if let Some(read) = bind
            .text
            .as_deref()
            .and_then(|name| self.find(name, "text binding", &bindings.text))
        {
            if node.kind == Kind::TextField {
                // A field's text binding is read once, at build, so a refresh
                // never writes over what the player types.
                self.fields.push((id, read));
            } else {
                self.part.bound.push(Bound::Text(id, read));
            }
        }
        if let Some(read) = bind
            .value
            .as_deref()
            .and_then(|name| self.find(name, "value binding", &bindings.value))
        {
            self.part.bound.push(match node.kind {
                Kind::ToggleRow => Bound::Toggle(id, read),
                Kind::SliderRow => Bound::Slider(id, read),
                _ => Bound::Tabs(id, read),
            });
        }
        if let Some(read) = bind
            .visible
            .as_deref()
            .and_then(|name| self.find(name, "visible binding", &bindings.visible))
        {
            let shown = shown_by(tree, id, node.kind);
            let bound = Bound::Visible(shown, read, place.off());
            self.part.bound.push(bound);
        }
        if let Some(read) = bind
            .enabled
            .as_deref()
            .and_then(|name| self.find(name, "enabled binding", &bindings.enabled))
        {
            self.part.bound.push(Bound::Enabled(id, read));
        }
        if let Some(read) = bind
            .image
            .as_deref()
            .and_then(|name| self.find(name, "image binding", &bindings.image))
        {
            let fit = Fit::of(node, place);
            self.part.bound.push(Bound::Image(id, read, fit));
        }
        for (name, kind, map, what) in [
            (&bind.style, Named::Style, &bindings.style, "style binding"),
            (&bind.look, Named::Look, &bindings.look, "look binding"),
        ] {
            let name = name.as_deref();
            if let Some(read) = name.and_then(|name| self.find(name, what, map)) {
                self.part.bound.push(Bound::Named(id, kind, read));
                let own = kind.of(tree, id).map(str::to_owned);
                self.part.owns.push((id, kind, own));
            }
        }
        self.row_fields(tree, id, node, place);
        if let Some(tooltip) = &node.tooltip {
            self.part.tooltips.push((
                id,
                match tooltip {
                    TooltipFile::Text(text) => Tooltip::Text(text.clone()),
                    TooltipFile::Screen { screen } => Tooltip::Screen(screen.clone()),
                },
            ));
        }
        if let Some(file) = node.enter {
            self.part.enters.push(Enter {
                node: id,
                moves: shown_by(tree, id, node.kind),
                file,
                row: self.row.as_ref().map_or(0, |scope| scope.at),
            });
        }
        if let Some(action) = &node.on {
            let (key, row) = match &self.row {
                Some(scope) if !scope.keyed => return,
                Some(scope) if place == Place::Row => {
                    (Some(scope.repeat.clone()), Some(scope.key.clone()))
                }
                Some(scope) => (node.key.clone(), Some(scope.key.clone())),
                None => (node.key.clone(), None),
            };
            let on_commit = matches!(node.kind, Kind::ToggleRow | Kind::SliderRow);
            self.part.actions.push((
                id,
                KeyedAction {
                    action: action.clone(),
                    key,
                    row,
                    on_commit,
                    value_bound: node.bind.value.is_some(),
                },
            ));
        }
    }

    /// Keys `id` by `key`, qualified inside a repeat's row, and not at all
    /// in an unkeyed row.
    fn key(&self, tree: &mut UiTree, id: WidgetId, key: &str) {
        match &self.row {
            Some(scope) if scope.keyed => tree.set_key(id, &format!("{}/{key}", scope.prefix)),
            Some(_) => {}
            None => tree.set_key(id, key),
        }
    }

    /// The binding `name` of `kind` in `map`; a name not there warns once.
    fn find<T: Copy>(
        &mut self,
        name: &str,
        kind: &str,
        map: &HashMap<&'static str, T>,
    ) -> Option<T> {
        let found = map.get(name).copied();
        if found.is_none() {
            let id = self.id;
            self.warnings.push((
                format!("{kind} {id} {name}"),
                format!("ui screen '{id}': no {kind} '{name}' is registered; it is skipped"),
            ));
        }
        found
    }
}

/// A length in UI units: its number, the theme's size, or a spacing token.
fn length(tree: &UiTree, length: &Length) -> f32 {
    let spacing = tree.theme().tokens.spacing;
    match length {
        Length::Units(units) => *units,
        Length::Size(name) => widgets::size(tree, name),
        Length::Spacing(Spacing::Xs) => spacing.xs,
        Length::Spacing(Spacing::Sm) => spacing.sm,
        Length::Spacing(Spacing::Md) => spacing.md,
        Length::Spacing(Spacing::Lg) => spacing.lg,
        Length::Spacing(Spacing::Xl) => spacing.xl,
    }
}

/// A colour: its literal, or its token's in the tree's theme.
fn color_of(tree: &UiTree, color: &Color) -> [u8; 4] {
    match color {
        Color::Rgba(rgba) => *rgba,
        Color::Token(name) => tree.theme().tokens.colors.named(name).unwrap_or_default(),
    }
}

/// Sets `layout`'s fields over `id`'s layout, the others kept.
fn apply_layout(tree: &mut UiTree, id: WidgetId, layout: &LayoutFile) {
    let Some(mut style) = tree.layout_style(id).cloned() else {
        return;
    };
    let sizing = |sizing: &SizingFile| match sizing {
        SizingFile::Auto => Sizing::Auto,
        SizingFile::Fill => Sizing::Fill,
        SizingFile::Percent(percent) => Sizing::Percent(*percent),
        SizingFile::Length(each) => Sizing::Px(length(tree, each)),
    };
    let limit = |limit: &LimitFile| match limit {
        LimitFile::None => None,
        LimitFile::Length(each) => Some(length(tree, each)),
    };
    if let Some(direction) = layout.direction {
        style.direction = match direction {
            DirectionName::Row => Direction::Row,
            DirectionName::Column => Direction::Column,
        };
    }
    for (field, slot) in [
        (&layout.width, &mut style.width),
        (&layout.height, &mut style.height),
    ] {
        if let Some(each) = field {
            *slot = sizing(each);
        }
    }
    for (field, slot) in [
        (&layout.min_width, &mut style.min_width),
        (&layout.min_height, &mut style.min_height),
        (&layout.max_width, &mut style.max_width),
        (&layout.max_height, &mut style.max_height),
    ] {
        if let Some(each) = field {
            *slot = limit(each);
        }
    }
    for (field, slot) in [
        (&layout.padding, &mut style.padding),
        (&layout.margin, &mut style.margin),
    ] {
        if let Some(each) = field {
            *slot = edges(tree, each, *slot);
        }
    }
    if let Some(gap) = &layout.gap {
        style.gap = length(tree, gap);
    }
    if let Some(align) = layout.align_items {
        style.align_items = align_of(align);
    }
    if let Some(align) = layout.align_self {
        style.align_self = Some(align_of(align));
    }
    if let Some(justify) = layout.justify_content {
        style.justify_content = match justify {
            JustifyName::Start => Justify::Start,
            JustifyName::Center => Justify::Center,
            JustifyName::End => Justify::End,
            JustifyName::SpaceBetween => Justify::SpaceBetween,
            JustifyName::SpaceAround => Justify::SpaceAround,
            JustifyName::SpaceEvenly => Justify::SpaceEvenly,
        };
    }
    if let Some(anchor) = &layout.anchor {
        let offset = anchor.offset.as_ref().map_or(Vec2::ZERO, |[x, y]| {
            Vec2::new(length(tree, x), length(tree, y))
        });
        let anchor = match anchor.corner {
            CornerName::TopStart => Anchor::TopStart,
            CornerName::TopCenter => Anchor::TopCenter,
            CornerName::TopEnd => Anchor::TopEnd,
            CornerName::CenterStart => Anchor::CenterStart,
            CornerName::Center => Anchor::Center,
            CornerName::CenterEnd => Anchor::CenterEnd,
            CornerName::BottomStart => Anchor::BottomStart,
            CornerName::BottomCenter => Anchor::BottomCenter,
            CornerName::BottomEnd => Anchor::BottomEnd,
        };
        style.placement = Placement::Anchored { anchor, offset };
    }
    tree.set_layout_style(id, style);
    if let Some(columns) = &layout.columns {
        let track = |track: &TrackFile| match track {
            TrackFile::Auto => Track::Auto,
            TrackFile::Fr(share) => Track::Fr(*share),
            TrackFile::Length(each) => Track::Px(length(tree, each).max(0.0)),
        };
        let columns = columns.iter().map(track).collect();
        let rows = layout.rows.iter().flatten().map(track).collect();
        if let Ok(grid) = Grid::try_new(columns, rows) {
            tree.set_grid(id, Some(grid));
        }
    }
}

fn align_of(align: AlignName) -> Align {
    match align {
        AlignName::Start => Align::Start,
        AlignName::Center => Align::Center,
        AlignName::End => Align::End,
        AlignName::Stretch => Align::Stretch,
    }
}

/// `file`'s edges over `base`: one length for every side, or the sides it
/// names, `x` and `y` first.
fn edges(tree: &UiTree, file: &EdgesFile, base: Edges) -> Edges {
    let sides = match file {
        EdgesFile::All(each) => return Edges::all(length(tree, each)),
        EdgesFile::Sides(sides) => sides,
    };
    let value = |side: &Option<Length>| side.as_ref().map(|each| length(tree, each));
    let mut edges = base;
    if let Some(x) = value(&sides.x) {
        (edges.start, edges.end) = (x, x);
    }
    if let Some(y) = value(&sides.y) {
        (edges.top, edges.bottom) = (y, y);
    }
    for (side, slot) in [
        (&sides.top, &mut edges.top),
        (&sides.right, &mut edges.end),
        (&sides.bottom, &mut edges.bottom),
        (&sides.left, &mut edges.start),
    ] {
        if let Some(each) = value(side) {
            *slot = each;
        }
    }
    edges
}

/// Gives each tab of `rail` the text style and the look `node` names, and
/// over them the text the rail overrides, as on any node that names them.
fn dress_tabs(tree: &mut UiTree, rail: WidgetId, node: &Node) {
    let text = tree.overrides(rail).map(|own| own.text.clone());
    let text = text.unwrap_or_default();
    for tab in tree.children(rail).to_vec() {
        tree.set_text_style(tab, node.style.as_deref());
        tree.set_look(tab, node.look.as_deref());
        tree.edit_overrides(tab, |own| own.text = text.clone());
    }
}

/// Sets `file`'s overrides over `id`'s own, the others kept, its colour
/// tokens resolved against the tree's theme.
fn apply_overrides(tree: &mut UiTree, id: WidgetId, file: &OverridesFile) {
    let tokens = tree.theme().tokens.colors;
    let mut file = file.clone();
    // Token names were checked when the file was read, so these resolve.
    let _ = resolve(&mut file.background, &tokens, &String::new);
    let _ = resolve(&mut file.border, &tokens, &String::new);
    let _ = file.text.resolve(&tokens, &|_| String::new());
    tree.edit_overrides(id, |own| file.apply_overrides(own));
}

#[cfg(test)]
#[path = "../tests/ui/screen_build.rs"]
mod tests;
