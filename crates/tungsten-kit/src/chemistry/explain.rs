//! Why-records of reactions (Sexton's step 11, `D-241`'s chemistry): what a
//! stimulus met on a receiver or a tile cell as its entry ran, kept while
//! the World holds [`KitExplain`].

use std::fmt;

use glam::Vec2;
use tungsten_core::{Entity, Time, World};

use crate::chemistry::outputs::{Reaction, TileCell};
use crate::chemistry::queue::Receiver;
use crate::chemistry::rules::Interaction;
use crate::foundation::explain::{ExplainRecord, KitExplain, reasons, tags_text};
use crate::foundation::tags::{TagFilter, Tags, covers};

/// What a reaction ran on, as its record keeps it: an entity, or a tile
/// cell by what [`TileCell`] names it by.
#[derive(Debug, Clone, PartialEq)]
pub enum ReactedOn {
    /// An entity.
    Entity(Entity),
    /// A tile cell.
    Cell {
        /// The placed map's ID.
        map: String,
        /// The placement's top-left.
        origin: Vec2,
        /// The layer's index in the map's layers.
        layer: usize,
        /// The cell's column, from the map's left.
        col: u32,
        /// The cell's row, from the map's top.
        row: u32,
    },
}

impl From<Entity> for ReactedOn {
    fn from(entity: Entity) -> Self {
        Self::Entity(entity)
    }
}

impl From<TileCell<'_>> for ReactedOn {
    fn from(cell: TileCell<'_>) -> Self {
        Self::Cell {
            map: cell.map.to_owned(),
            origin: cell.origin,
            layer: cell.layer,
            col: cell.col,
            row: cell.row,
        }
    }
}

/// What a match did with a rule that answers its stimulus.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum RuleOutcome {
    /// It ran: the most specific that passed.
    Ran,
    /// It passed, and a more specific rule, or one of a lower ID, ran.
    Outranked,
    /// The stimulus's amount was under its `min`.
    BelowMin,
    /// The tags did not pass its `on`, and why (`material.wood not on the
    /// receiver`).
    Skipped(String),
}

/// A rule that answers a reaction's stimulus, as the match met it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct RuleRecord {
    /// Its `interactions` ID.
    pub rule: String,
    /// The stimulus it names: the reaction's, or one over it.
    pub stimulus: String,
    /// The filter it reads the receiver's tags by.
    pub on: TagFilter,
    /// The least amount it answers.
    pub min: f32,
    /// What the match did with it.
    pub outcome: RuleOutcome,
}

/// An output a reaction ran, by its action (`consume`), with why it did
/// nothing when it did not run. A status or damage on an entity is a
/// request its own system answers afterwards, as is a spawn: a record says
/// it was made, and nothing of what it came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct OutputRecord {
    /// The action.
    pub action: &'static str,
    /// Why it did nothing (`it carries no such status`).
    pub skipped: Option<&'static str>,
}

/// Why a stimulus met a rule, or none, on a receiver: what reached it, of
/// what amount and from whom, the tags the rules were read against, each
/// rule that answers the stimulus with what the match did with it, the one
/// that ran and its outputs. One is made as each queued entry runs while
/// the World holds [`KitExplain`], a status's own list (`burning#on_end`)
/// among them, which names itself as its rule and meets no other; a
/// stimulus no rule answers is never queued and an entry whose receiver is
/// gone runs nothing, so neither leaves one. `Display` prints it a line
/// each.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ReactionRecord {
    /// What it ran on.
    pub on: ReactedOn,
    /// The site of the receiver's body it ran at.
    pub site: Option<String>,
    /// The stimulus's name; for a status's own list, its label.
    pub stimulus: String,
    /// The stimulus's amount: its hits' raw amounts summed.
    pub amount: f32,
    /// The entity it is credited to: the first hit's source.
    pub credit: Option<Entity>,
    /// How many reactions led to it, from 0.
    pub depth: u8,
    /// Game seconds as it ran.
    pub game: f64,
    /// The world time as it ran, with a sim clock.
    pub world: Option<u64>,
    /// The tags the rules were read against.
    pub tags: Vec<String>,
    /// The rule that ran, or a status's own label; `None` when no rule
    /// passed.
    pub rule: Option<String>,
    /// Each rule that answers the stimulus, by ID.
    pub rules: Vec<RuleRecord>,
    /// The outputs run, in order.
    pub outputs: Vec<OutputRecord>,
}

/// The record of `reaction` at the site numbered `site`, before its outputs
/// run: `rules` as the match met them on `tags`, `won` the one that runs.
/// `None` in a World that keeps none.
pub(crate) fn record(
    world: &World,
    reaction: &Reaction,
    site: u8,
    tags: Option<&Tags>,
    rules: &[(String, Interaction)],
    won: Option<&str>,
) -> Option<ReactionRecord> {
    if !world.has_resource::<KitExplain>() {
        return None;
    }
    let (on, site) = match &reaction.receiver {
        Receiver::Entity(entity) => (
            ReactedOn::Entity(*entity),
            crate::sim::body::site_name(world, *entity, site).map(str::to_owned),
        ),
        Receiver::Cell(_) => (reaction.cell()?.into(), None),
    };
    let rules = rules
        .iter()
        .filter(|(_, rule)| covers(&reaction.stimulus, rule.stimulus()))
        .map(|(id, rule)| RuleRecord {
            rule: id.clone(),
            stimulus: rule.stimulus().to_owned(),
            on: rule.on().clone(),
            min: rule.min(),
            outcome: if won == Some(id.as_str()) {
                RuleOutcome::Ran
            } else if !rule.on().matches(tags) {
                let has = |tag: &str| tags.is_some_and(|tags| tags.has(tag));
                RuleOutcome::Skipped(reasons(rule.on(), has, "on the receiver"))
            } else if reaction.raw < f64::from(rule.min()) {
                RuleOutcome::BelowMin
            } else {
                RuleOutcome::Outranked
            },
        })
        .collect();
    Some(ReactionRecord {
        on,
        site,
        stimulus: reaction.stimulus.clone(),
        amount: reaction.amount(),
        credit: reaction.credit,
        depth: reaction.depth,
        game: world.get_resource::<Time>().map_or(0.0, Time::elapsed),
        world: world
            .get_resource::<crate::sim::SimClock>()
            .map(crate::sim::SimClock::now),
        tags: tags.map_or_else(Vec::new, |tags| tags.iter().map(str::to_owned).collect()),
        rule: won.map(str::to_owned),
        rules,
        outputs: Vec::new(),
    })
}

/// Keeps `record` in the World's ring, when it still holds one.
pub(crate) fn keep(world: &World, record: Option<ReactionRecord>) {
    if let (Some(record), Some(explain)) = (record, world.get_resource::<KitExplain>()) {
        explain.push(ExplainRecord::Reaction(record));
    }
}

/// The `back`-th latest reaction on `on`, an entity or a [`TileCell`], that
/// the World's [`KitExplain`] holds, 0 the latest; `None` without the ring.
///
/// The ring is shared with every other record, and a spreading status fills
/// it, so a game that reads causes in play makes a larger one
/// ([`KitExplain::with_capacity`]) or takes its rule's `handler` output,
/// which hears its [`Reaction`] with no ring.
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, Plugin, Schedule, Stage, Time, World};
/// use tungsten_kit::{
///     ChemistryPlugin, Interaction, KitExplain, Tags, TagsPlugin, explain_reaction, stimulate,
/// };
///
/// let mut world = World::new();
/// world.insert_resource(Time::new());
/// let mut schedule = Schedule::new();
/// TagsPlugin::new()
///     .with_tags(["heat", "material.wood", "material.stone"])
///     .build(&mut schedule, &mut world);
/// ChemistryPlugin::new().build(&mut schedule, &mut world);
/// schedule.resolve()?;
/// let scorch: Interaction = serde_json::from_value(serde_json::json!({
///     "stimulus": "heat", "on": { "all": ["material.wood"] },
///     "outputs": [{ "remove": "damp" }]
/// }))?;
/// world.resource_mut::<DataRegistry>().insert("scorch", scorch);
/// world.insert_resource(KitExplain::new());
///
/// let block = world.spawn_with((Tags::new(["material.stone"]),));
/// stimulate(&mut world, block, "heat", 2.0, None);
/// schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
/// let record = explain_reaction(&world, block, 0).unwrap();
/// assert_eq!(record.rule, None);
/// assert!(record.to_string().contains("scorch  heat on material.wood  skipped: material.wood not on the receiver"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn explain_reaction(
    world: &World,
    on: impl Into<ReactedOn>,
    back: usize,
) -> Option<ReactionRecord> {
    world
        .get_resource::<KitExplain>()?
        .reaction_on(&on.into(), back)
}

impl fmt::Display for ReactedOn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Entity(entity) => write!(f, "{entity}"),
            Self::Cell {
                map,
                origin,
                layer,
                col,
                row,
            } => write!(
                f,
                "{map} at ({}, {}), layer {layer}, column {col}, row {row}",
                origin.x, origin.y
            ),
        }
    }
}

impl fmt::Display for ReactionRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "reaction on {}", self.on)?;
        if let Some(site) = &self.site {
            write!(f, " at {site}")?;
        }
        write!(f, ": {} {:.2}", self.stimulus, self.amount)?;
        if let Some(credit) = self.credit {
            write!(f, " from {credit}")?;
        }
        writeln!(f, ", depth {}", self.depth)?;
        if !self.tags.is_empty() {
            writeln!(f, "  tags {}", self.tags.join(", "))?;
        }
        for met in &self.rules {
            write!(f, "  {}  {}", met.rule, met.stimulus)?;
            let on = tags_text(&met.on);
            if !on.is_empty() {
                write!(f, " on {on}")?;
            }
            if met.min > 0.0 {
                write!(f, ", at least {:.2}", met.min)?;
            }
            match &met.outcome {
                RuleOutcome::Ran => writeln!(f, "  ran")?,
                RuleOutcome::Outranked => writeln!(f, "  outranked")?,
                RuleOutcome::BelowMin => writeln!(f, "  skipped: under its least amount")?,
                RuleOutcome::Skipped(why) => writeln!(f, "  skipped: {why}")?,
            }
        }
        match &self.rule {
            None => writeln!(f, "  no rule passed")?,
            Some(rule) if self.rules.is_empty() => writeln!(f, "  {rule}, its own list")?,
            Some(_) => {}
        }
        for output in &self.outputs {
            match output.skipped {
                None => writeln!(f, "    {}", output.action)?,
                Some(why) => writeln!(f, "    {}  skipped: {why}", output.action)?,
            }
        }
        Ok(())
    }
}
