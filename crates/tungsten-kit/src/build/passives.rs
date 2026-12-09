//! Passive trees (redo 8.7, PA-18): the `passive_trees` kind, the
//! `passives` component and allocation, from §4.5 of the ARPG design. A
//! node's lines go on its holder under `passive:<node>`, as a worn item's
//! go under `item:<uid>`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use tungsten_core::save::on_restore;
use tungsten_core::{
    DataRef, DataRegistry, Entity, Inspectable, MissingAsset, Plugin, Schedule, SpawnContext,
    World, system,
};

use crate::foundation::describe::{
    ARPG, ComponentDescription, FieldDescription, FieldType, RPG, describe, describe_kind,
    describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::lines::Line;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::stats::{STATS_APPLY, Stats, valid_stat};
use crate::intent::ability::Abilities;
use crate::intent::sheet::SkillLine;
use crate::react::counters::Counters;
use crate::sim::pass::mark;
use crate::sim::settle;

/// The data kind of passive trees, and its manifest section.
pub const PASSIVE_TREES: &str = "passive_trees";

/// The `passives` component's scene and save name.
pub const PASSIVES: &str = "passives";

/// The system that applies each holder's allocated nodes once, at its
/// first step (redo 8.7): in the tick phase, before
/// [`STATS_APPLY`](crate::STATS_APPLY).
pub const PASSIVES_APPLY: &str = "passives_apply";

/// The shapes of a tree and of its node.
const PASSIVE_TREE: &str = "passive_tree";
const PASSIVE_NODE: &str = "passive_node";

/// The restore hook that rebuilds every holder's nodes.
const RESTORE_HOOK: &str = "kit.passives";

/// The source prefix of a node's lines.
const SOURCE: &str = "passive:";

/// A node of a [`PassiveTree`]: the nodes it links, either side naming
/// the other, and the lines it gives its holder while allocated.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PassiveNode {
    #[serde(default)]
    links: Vec<String>,
    #[serde(default)]
    lines: Vec<SkillLine>,
}

impl PassiveNode {
    /// A node with no link and no line.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The node, linked to `node` as well.
    #[must_use]
    pub fn linked_to(mut self, node: &str) -> Self {
        self.links.push(node.to_owned());
        self
    }

    /// The node, with `line` after its others.
    #[must_use]
    pub fn with_line(mut self, line: SkillLine) -> Self {
        self.lines.push(line);
        self
    }

    /// The nodes it names as linked.
    #[must_use]
    pub fn links(&self) -> &[String] {
        &self.links
    }

    /// Its lines, in order.
    #[must_use]
    pub fn lines(&self) -> &[SkillLine] {
        &self.lines
    }
}

/// A passive tree: a `passive_trees` entry, one a file. Its start nodes,
/// each allocatable alone, and its nodes by ID, each linked to others
/// either way. The load refuses a link to no node or to itself, a start
/// that is no node, and a node no start reaches.
///
/// Data form, §4.5's:
///
/// ```json
/// { "start": ["root"],
///   "nodes": { "root": {},
///              "spellcraft": { "links": ["root"],
///                "lines": [{ "stat": "damage", "modifier": { "pct": 0.4 } }] } } }
/// ```
///
/// # Examples
///
/// ```
/// use tungsten_kit::build::PassiveTree;
///
/// let tree: PassiveTree = serde_json::from_value(serde_json::json!({
///     "start": ["root"],
///     "nodes": { "root": {}, "grit": { "links": ["root"] } }
/// }))
/// .unwrap();
/// assert!(tree.linked("root", "grit") && tree.linked("grit", "root"));
/// let island = serde_json::json!({ "start": ["root"], "nodes": { "root": {}, "far": {} } });
/// assert!(serde_json::from_value::<PassiveTree>(island).is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "PassiveTreeDef", into = "PassiveTreeDef")]
pub struct PassiveTree {
    start: Vec<String>,
    nodes: BTreeMap<String, PassiveNode>,
}

/// A tree as data writes it.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PassiveTreeDef {
    start: Vec<String>,
    nodes: BTreeMap<String, PassiveNode>,
}

impl TryFrom<PassiveTreeDef> for PassiveTree {
    type Error = String;

    fn try_from(def: PassiveTreeDef) -> Result<Self, Self::Error> {
        if def.start.is_empty() {
            return Err("start: a tree needs a start".to_owned());
        }
        for (i, start) in def.start.iter().enumerate() {
            if !def.nodes.contains_key(start) {
                return Err(format!("start.{i}: `{start}` is no node"));
            }
            if def.start[..i].contains(start) {
                return Err(format!("start.{i}: `{start}` is named twice"));
            }
        }
        for (id, node) in &def.nodes {
            if !valid_stat(id) {
                return Err(format!(
                    "nodes: `{id}` is not a node ID (`[a-z][a-z0-9_]*`)"
                ));
            }
            for (i, link) in node.links.iter().enumerate() {
                if link == id {
                    return Err(format!("nodes.{id}.links.{i}: a node links to itself"));
                }
                if !def.nodes.contains_key(link) {
                    return Err(format!("nodes.{id}.links.{i}: `{link}` is no node"));
                }
            }
        }
        let tree = Self {
            start: def.start,
            nodes: def.nodes,
        };
        let all: Vec<&str> = tree.nodes.keys().map(String::as_str).collect();
        let reached = tree.reached(&all);
        if let Some(island) = all.iter().find(|id| !reached.contains(*id)) {
            return Err(format!("nodes.{island}: no start reaches it"));
        }
        Ok(tree)
    }
}

impl From<PassiveTree> for PassiveTreeDef {
    fn from(tree: PassiveTree) -> Self {
        Self {
            start: tree.start,
            nodes: tree.nodes,
        }
    }
}

impl PassiveTree {
    /// Its start nodes.
    #[must_use]
    pub fn start(&self) -> &[String] {
        &self.start
    }

    /// The node `id`, if it has one.
    #[must_use]
    pub fn node(&self, id: &str) -> Option<&PassiveNode> {
        self.nodes.get(id)
    }

    /// Its nodes with their IDs, by ID.
    pub fn nodes(&self) -> impl Iterator<Item = (&str, &PassiveNode)> {
        self.nodes.iter().map(|(id, node)| (id.as_str(), node))
    }

    /// Whether `a` and `b` are linked, either naming the other.
    #[must_use]
    pub fn linked(&self, a: &str, b: &str) -> bool {
        let names = |from: &str, to: &str| {
            self.nodes
                .get(from)
                .is_some_and(|node| node.links.iter().any(|link| link == to))
        };
        names(a, b) || names(b, a)
    }

    /// The nodes of `within` a start of `within` reaches through `within`.
    fn reached<'a>(&self, within: &[&'a str]) -> BTreeSet<&'a str> {
        let mut reached: BTreeSet<&'a str> = within
            .iter()
            .copied()
            .filter(|id| self.start.iter().any(|start| start == id))
            .collect();
        let mut frontier: Vec<&'a str> = reached.iter().copied().collect();
        while let Some(from) = frontier.pop() {
            for &to in within {
                if !reached.contains(to) && self.linked(from, to) {
                    reached.insert(to);
                    frontier.push(to);
                }
            }
        }
        reached
    }
}

/// The load's check of a `passive_trees` entry: each node's lines.
fn check_tree(tree: &PassiveTree, world: &World) -> Result<(), MissingAsset> {
    for (id, node) in &tree.nodes {
        for (i, line) in node.lines.iter().enumerate() {
            line.check_in(world, &format!("nodes.{id}.lines.{i}"))?;
        }
    }
    Ok(())
}

/// The passive nodes an entity holds on its tree, and the counter whose
/// value is the points it has earned: each allocated node spends one, and
/// the tree never writes the counter. A start is allocatable alone, any
/// other node next to an allocated one; a refund keeps every allocated
/// node reaching an allocated start. Each allocated node's lines go on the
/// holder under `passive:<node>`, read from the data of the day: its stat
/// lines on its [`Stats`], its other lines on its [`Abilities`]' skills.
///
/// Data form: `{ "tree": "talents", "allocated": ["root", "spellcraft"],
/// "points": "passive_points" }`; without `points`, nothing limits it.
///
/// # Examples
///
/// ```
/// use tungsten_kit::build::Passives;
///
/// let passives = Passives::new("talents").with_allocated(["root"]).with_points("passive_points");
/// assert_eq!((passives.tree(), passives.points()), ("talents", Some("passive_points")));
/// let data = serde_json::to_value(&passives).unwrap();
/// assert_eq!(serde_json::from_value::<Passives>(data).unwrap(), passives);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "PassivesDef", into = "PassivesDef")]
pub struct Passives {
    tree: String,
    allocated: Vec<String>,
    points: Option<String>,
    /// Whether its nodes' lines are on its holder; unsaved, so a spawn's
    /// and a load's first step put them on.
    applied: bool,
}

impl PartialEq for Passives {
    fn eq(&self, other: &Self) -> bool {
        (&self.tree, &self.allocated, &self.points)
            == (&other.tree, &other.allocated, &other.points)
    }
}

/// The component as data and a save write it.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PassivesDef {
    tree: String,
    #[serde(default)]
    allocated: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    points: Option<String>,
}

impl TryFrom<PassivesDef> for Passives {
    type Error = String;

    fn try_from(def: PassivesDef) -> Result<Self, Self::Error> {
        for (i, id) in def.allocated.iter().enumerate() {
            if def.allocated[..i].contains(id) {
                return Err(format!("allocated.{i}: `{id}` is named twice"));
            }
        }
        Ok(Self {
            tree: def.tree,
            allocated: def.allocated,
            points: def.points,
            applied: false,
        })
    }
}

impl From<Passives> for PassivesDef {
    fn from(passives: Passives) -> Self {
        Self {
            tree: passives.tree,
            allocated: passives.allocated,
            points: passives.points,
        }
    }
}

impl Passives {
    /// No node allocated on the tree `tree`, nothing limiting it.
    #[must_use]
    pub fn new(tree: &str) -> Self {
        Self {
            tree: tree.to_owned(),
            allocated: Vec::new(),
            points: None,
            applied: false,
        }
    }

    /// The passives, `nodes` allocated, unchecked until a load or a use.
    #[must_use]
    pub fn with_allocated(mut self, nodes: impl IntoIterator<Item = impl Into<String>>) -> Self {
        for node in nodes {
            let node = node.into();
            if !self.allocated.contains(&node) {
                self.allocated.push(node);
            }
        }
        self
    }

    /// The passives, its points the counter `counter`'s value.
    #[must_use]
    pub fn with_points(mut self, counter: &str) -> Self {
        self.points = Some(counter.to_owned());
        self
    }

    /// Its tree's ID.
    #[must_use]
    pub fn tree(&self) -> &str {
        &self.tree
    }

    /// Its allocated nodes, in allocation order.
    #[must_use]
    pub fn allocated(&self) -> &[String] {
        &self.allocated
    }

    /// The counter whose value is its points, when limited.
    #[must_use]
    pub fn points(&self) -> Option<&str> {
        self.points.as_deref()
    }
}

impl Inspectable for Passives {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let mut rows = vec![
            ("tree", self.tree.clone()),
            ("allocated", self.allocated.join(", ")),
        ];
        if let Some(points) = &self.points {
            rows.push(("points", points.clone()));
        }
        rows
    }
}

/// The load's check of a `passives` component: its tree, and each
/// allocated node one of it that an allocated start reaches. Points are
/// not checked, so a designer's build may hold more nodes than points.
fn check_passives(passives: &Passives, world: &World) -> Result<(), MissingAsset> {
    DataRef::<PassiveTree>::by_id(passives.tree.clone()).check(world, "tree")?;
    let Some(tree) = tree_of(world, &passives.tree) else {
        return Ok(());
    };
    for (i, id) in passives.allocated.iter().enumerate() {
        if tree.node(id).is_none() {
            return Err(MissingAsset::new(
                format!("allocated.{i}"),
                "passive node",
                id.clone(),
            ));
        }
    }
    let allocated: Vec<&str> = passives.allocated.iter().map(String::as_str).collect();
    let reached = tree.reached(&allocated);
    for (i, id) in allocated.iter().enumerate() {
        if !reached.contains(id) {
            return Err(MissingAsset::new(
                format!("allocated.{i}"),
                "passive node an allocated start reaches",
                (*id).to_owned(),
            ));
        }
    }
    Ok(())
}

/// Why [`allocate`] or [`refund`] refused. A match outside this crate
/// needs a wildcard arm, since later reasons are additions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PassiveRefusal {
    /// The entity has no [`Passives`].
    NoPassives,
    /// Its tree has no such node, or the data no such tree.
    Unknown,
    /// The node is allocated already.
    Allocated,
    /// The node is no start and links to no allocated node.
    NotNext,
    /// Every point is spent.
    NoPoints,
    /// The node is not allocated.
    NotAllocated,
    /// Without it, an allocated node would reach no allocated start.
    Disconnects,
}

impl fmt::Display for PassiveRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoPassives => "no_passives",
            Self::Unknown => "unknown",
            Self::Allocated => "allocated",
            Self::NotNext => "not_next",
            Self::NoPoints => "no_points",
            Self::NotAllocated => "not_allocated",
            Self::Disconnects => "disconnects",
        })
    }
}

/// The tree `id` as the data holds it now.
fn tree_of<'a>(world: &'a World, id: &str) -> Option<&'a PassiveTree> {
    world.get_resource::<DataRegistry>()?.get::<PassiveTree>(id)
}

/// Allocates `node` on `entity`'s tree and puts its lines on at once: a
/// start, or a node linked to an allocated one, while a point is left.
///
/// # Errors
///
/// [`PassiveRefusal::NoPassives`], [`Unknown`](PassiveRefusal::Unknown),
/// [`Allocated`](PassiveRefusal::Allocated),
/// [`NotNext`](PassiveRefusal::NotNext) or
/// [`NoPoints`](PassiveRefusal::NoPoints); nothing changes.
pub fn allocate(world: &mut World, entity: Entity, node: &str) -> Result<(), PassiveRefusal> {
    let passives = world
        .get::<Passives>(entity)
        .ok_or(PassiveRefusal::NoPassives)?;
    let tree = tree_of(world, &passives.tree).ok_or(PassiveRefusal::Unknown)?;
    if tree.node(node).is_none() {
        return Err(PassiveRefusal::Unknown);
    }
    if passives.allocated.iter().any(|id| id == node) {
        return Err(PassiveRefusal::Allocated);
    }
    let next = tree.start.iter().any(|start| start == node)
        || passives.allocated.iter().any(|id| tree.linked(id, node));
    if !next {
        return Err(PassiveRefusal::NotNext);
    }
    if unspent(world, entity).is_some_and(|left| left <= 0) {
        return Err(PassiveRefusal::NoPoints);
    }
    if let Some(passives) = world.get_mut::<Passives>(entity) {
        passives.allocated.push(node.to_owned());
    }
    apply(world, entity);
    Ok(())
}

/// Refunds `node` from `entity`'s tree and takes its lines off at once,
/// while every other allocated node still reaches an allocated start.
///
/// # Errors
///
/// [`PassiveRefusal::NoPassives`],
/// [`NotAllocated`](PassiveRefusal::NotAllocated) or
/// [`Disconnects`](PassiveRefusal::Disconnects); nothing changes.
pub fn refund(world: &mut World, entity: Entity, node: &str) -> Result<(), PassiveRefusal> {
    let passives = world
        .get::<Passives>(entity)
        .ok_or(PassiveRefusal::NoPassives)?;
    let Some(at) = passives.allocated.iter().position(|id| id == node) else {
        return Err(PassiveRefusal::NotAllocated);
    };
    if let Some(tree) = tree_of(world, &passives.tree) {
        // A node the data no longer has, after a reload, connects nothing
        // and is left for the restore to drop.
        let rest: Vec<&str> = passives
            .allocated
            .iter()
            .filter(|id| *id != node && tree.node(id).is_some())
            .map(String::as_str)
            .collect();
        if tree.reached(&rest).len() != rest.len() {
            return Err(PassiveRefusal::Disconnects);
        }
    }
    if let Some(passives) = world.get_mut::<Passives>(entity) {
        passives.allocated.remove(at);
    }
    apply(world, entity);
    Ok(())
}

/// The nodes [`allocate`] would take on `entity` now, by ID: none without
/// [`Passives`], its tree, or a point left.
#[must_use]
pub fn allocatable(world: &World, entity: Entity) -> Vec<String> {
    let Some(passives) = world.get::<Passives>(entity) else {
        return Vec::new();
    };
    let Some(tree) = tree_of(world, &passives.tree) else {
        return Vec::new();
    };
    if unspent(world, entity).is_some_and(|left| left <= 0) {
        return Vec::new();
    }
    tree.nodes()
        .map(|(id, _)| id)
        .filter(|id| !passives.allocated.iter().any(|held| held == id))
        .filter(|id| {
            tree.start.iter().any(|start| start == id)
                || passives.allocated.iter().any(|held| tree.linked(held, id))
        })
        .map(str::to_owned)
        .collect()
}

/// `entity`'s points left: its counter's value less its allocated nodes,
/// below 0 for a build holding more than it earned. `None` without
/// [`Passives`] or with nothing limiting it.
#[must_use]
pub fn unspent(world: &World, entity: Entity) -> Option<i64> {
    let passives = world.get::<Passives>(entity)?;
    let counter = passives.points.as_deref()?;
    let earned = world
        .get::<Counters>(entity)
        .map_or(0, |counters| counters.get(counter));
    let spent = i64::try_from(passives.allocated.len()).unwrap_or(i64::MAX);
    Some(earned.saturating_sub(spent))
}

/// Puts `entity`'s allocated nodes' lines on it again: a sim holder
/// settled first, every `passive:` source off its [`Stats`] and its
/// [`Abilities`], the allocated nodes' lines back from the data of the
/// day, and the holder marked after (`D-319`), so a rate a node changes
/// moves at this world time.
pub(crate) fn apply(world: &mut World, entity: Entity) {
    settle(world, entity);
    if let Some(stats) = world.get_mut::<Stats>(entity) {
        stats.remove_modifiers_under(SOURCE);
    }
    if let Some(abilities) = world.get_mut::<Abilities>(entity) {
        let mut sources: Vec<String> = abilities
            .holder_lines()
            .filter(|(source, _)| source.starts_with(SOURCE))
            .map(|(source, _)| source.to_owned())
            .collect();
        sources.sort();
        sources.dedup();
        for source in sources {
            abilities.remove_lines(&source);
        }
    }
    let Some(passives) = world.get::<Passives>(entity) else {
        return;
    };
    let lines: Vec<(String, SkillLine)> = tree_of(world, &passives.tree)
        .map(|tree| {
            passives
                .allocated
                .iter()
                .filter_map(|id| Some((id, tree.node(id)?)))
                .flat_map(|(id, node)| {
                    node.lines
                        .iter()
                        .map(move |line| (format!("{SOURCE}{id}"), line.clone()))
                })
                .collect()
        })
        .unwrap_or_default();
    let mut skill: Vec<(String, SkillLine)> = Vec::new();
    for (source, line) in lines {
        let Some((stat, modifier)) = line.as_stat() else {
            skill.push((source, line));
            continue;
        };
        let Some(stats) = world.get_mut::<Stats>(entity) else {
            log::warn!("{source}: a `{stat}` line is left off: the holder has no stats");
            continue;
        };
        let made = match Line::scoped(modifier, line.scope().clone()) {
            Ok(made) => made,
            Err(error) => {
                log::warn!("{source}: a `{stat}` line is left off: {error}");
                continue;
            }
        };
        match line.per() {
            Some(per) => match stats.per_conflict(stat, per) {
                Some(error) => log::warn!("{source}: a `{stat}` line is left off: {error}"),
                None => stats.add_line_per(stat, &source, made, per.clone()),
            },
            None => stats.add_line(stat, &source, made),
        }
    }
    if !skill.is_empty() {
        match world.get_mut::<Abilities>(entity) {
            Some(abilities) => {
                for (source, line) in skill {
                    abilities.add_lines(&source, [line]);
                }
            }
            None => log::warn!(
                "{}: {} skill line(s) left off: the holder has no abilities",
                skill[0].0,
                skill.len()
            ),
        }
    }
    if let Some(passives) = world.get_mut::<Passives>(entity) {
        passives.applied = true;
    }
    mark(world, entity);
}

/// [`PASSIVES_APPLY`]: applies each holder whose lines are not on yet, a
/// spawn's or a load's, so its first step reads its nodes.
fn passives_apply(world: &mut World) {
    if !world.has_any::<Passives>() {
        return;
    }
    let pending: Vec<Entity> = world
        .query::<(Entity, &Passives)>()
        .filter(|(_, passives)| !passives.applied)
        .map(|(entity, _)| entity)
        .collect();
    for entity in pending {
        apply(world, entity);
    }
}

/// The restore hook: each holder keeps the allocated nodes its tree still
/// has and an allocated start still reaches, with a warning for each it
/// drops, and puts its lines on again from the data of the day. A holder
/// whose tree is gone keeps its nodes, applying none, as a worn item whose
/// base is gone stays worn.
fn rebuild_passives(world: &mut World) {
    if !world.has_any::<Passives>() {
        return;
    }
    let holders: Vec<Entity> = world
        .query::<(Entity, &Passives)>()
        .map(|(entity, _)| entity)
        .collect();
    for entity in holders {
        let Some(passives) = world.get::<Passives>(entity) else {
            continue;
        };
        let Some(tree) = tree_of(world, &passives.tree) else {
            log::warn!(
                "passives on `{}`: no such tree at the restore; its {} node(s) are kept and apply nothing",
                passives.tree,
                passives.allocated.len()
            );
            apply(world, entity);
            continue;
        };
        let known: Vec<&str> = passives
            .allocated
            .iter()
            .map(String::as_str)
            .filter(|id| tree.node(id).is_some())
            .collect();
        let reached = tree.reached(&known);
        let kept: Vec<String> = known
            .iter()
            .filter(|id| reached.contains(*id))
            .map(|id| (*id).to_owned())
            .collect();
        if kept.len() != passives.allocated.len() {
            let dropped: Vec<&str> = passives
                .allocated
                .iter()
                .map(String::as_str)
                .filter(|id| !kept.iter().any(|held| held == id))
                .collect();
            log::warn!(
                "passives on `{}`: {} refunded at the restore, the data no longer holding them connected",
                passives.tree,
                dropped.join(", ")
            );
        }
        if let Some(passives) = world.get_mut::<Passives>(entity) {
            passives.allocated = kept;
        }
        apply(world, entity);
    }
}

/// Registers the `passive_trees` data kind with its check, the `passives`
/// component (saved at version 1, with inspector rows), the restore hook
/// that rebuilds every holder's nodes, and [`PASSIVES_APPLY`] in the tick
/// phase before [`STATS_APPLY`](crate::STATS_APPLY), idle in a World
/// without a holder.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, Plugin, Schedule, World};
/// use tungsten_kit::build::{PassiveTree, PassivesPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// PassivesPlugin.build(&mut schedule, &mut world);
/// let tree: PassiveTree =
///     serde_json::from_value(serde_json::json!({ "start": ["root"], "nodes": { "root": {} } })).unwrap();
/// world.resource_mut::<DataRegistry>().insert("main", tree);
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct PassivesPlugin;

impl Plugin for PassivesPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        world.register_data_kind_with_assets(PASSIVE_TREES, check_tree);
        register_rows::<Passives>(world, "Passives");
        world.register_saved::<Passives>(PASSIVES);
        world.register_component_with_assets(
            PASSIVES,
            check_passives,
            |passives: Passives, _: &SpawnContext<'_>| (passives,),
        );
        on_restore(world, RESTORE_HOOK, rebuild_passives);
        describe_passives(world);
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick
                .join(system(PASSIVES_APPLY, passives_apply))
                .before_if_present(STATS_APPLY),
        );
    }
}

/// The descriptions of `passives`, the `passive_trees` kind and its shapes.
fn describe_passives(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            PASSIVES,
            "The nodes the entity holds on a passive tree, and the counter whose value is its points; each node's lines on it under `passive:<node>`.",
        )
        .field(FieldDescription::new(
            "tree",
            FieldType::Text,
            "a `passive_trees` entry's ID; the load checks it",
        ))
        .field(
            FieldDescription::new(
                "allocated",
                FieldType::List(Box::new(FieldType::Text)),
                "its nodes, each once; the load checks each is the tree's and reaches an allocated start through allocated nodes; points are not checked",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "points",
                FieldType::Text,
                "the counter whose value is the points earned, each allocated node spending one, which the tree never writes; null: nothing limits it",
            )
            .default("null"),
        )
        .genre(RPG)
        .genre(ARPG)
        .sample(r#"{ "tree": "talents", "allocated": ["root"] }"#)
        .roundtrip(round_trip::<Passives>),
    );
    describe_kind(
        world,
        PASSIVE_TREES,
        "A `passive_tree`: its starts and its nodes, linked either way, each with lines its holder takes while it is allocated.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PASSIVE_TREE,
            "A `passive_trees` entry: its start nodes and its nodes by ID; the load refuses a link to no node or to itself, a start that is no node and a node no start reaches.",
        )
        .field(FieldDescription::new(
            "start",
            FieldType::List(Box::new(FieldType::Text)),
            "at least one node ID, each allocatable alone",
        ))
        .field(FieldDescription::new(
            "nodes",
            FieldType::Object("node ID (`[a-z][a-z0-9_]*`) → passive_node"),
            "the nodes, by ID",
        ))
        .sample(r#"{ "start": ["root"], "nodes": { "root": {}, "grit": { "links": ["root"] } } }"#)
        .roundtrip(round_trip::<PassiveTree>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PASSIVE_NODE,
            "A passive tree's node: the nodes it links, either side naming the other, and the lines it gives while allocated.",
        )
        .field(
            FieldDescription::new(
                "links",
                FieldType::List(Box::new(FieldType::Text)),
                "the tree's other nodes it links",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "lines",
                FieldType::List(Box::new(FieldType::Shape("skill_line"))),
                "the skill-line form, `per` included, under `passive:<node>`: a stat line on the holder's `stats`, the rest on its skills",
            )
            .default("[]"),
        )
        .sample(r#"{ "links": ["root"] }"#)
        .roundtrip(round_trip::<PassiveNode>),
    );
}

#[cfg(test)]
#[path = "../tests/build_passives.rs"]
mod tests;
