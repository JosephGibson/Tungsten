//! Supports (redo 8.7, PA-17): the `supports` kind, lines a skill takes
//! while its holder's entry links them, from §4.4 of the ARPG design.

use serde::{Deserialize, Serialize};
use tungsten_core::{MissingAsset, Plugin, Schedule, World};

use crate::build::handlers::{HandlerRef, Hook, check_handler};
use crate::foundation::describe::{
    ComponentDescription, FieldDescription, FieldType, describe_kind, describe_shape, round_trip,
};
use crate::foundation::stats::valid_stat;
use crate::foundation::tags::{TagFilter, check_declared, covers, valid_tag};
use crate::intent::ability::filter_lists;
use crate::intent::sheet::SkillLine;

/// The data kind of supports, and its manifest section.
pub const SUPPORTS: &str = "supports";

/// The shape of a `supports` entry.
const SUPPORT: &str = "support";

/// The tags a support adds, at most.
const MAX_ADDS_TAGS: usize = 8;

/// A support: a `supports` entry, one a file. Linked to a skill by its
/// holder's entry (`{ "id": "cinder_volley", "supports": ["threefold"] }`
/// or [`Abilities::link`](crate::Abilities::link)), it applies at each use
/// while its filter passes the skill's own tags and no earlier applied
/// support shares its group: its lines join the skill's under
/// `support:<id>`, and its `adds_tags` join the context its lines and the
/// rest read, never another support's filter, and its handler is called
/// once at the use ([`Hook::Use`]). Read from the kind at each use, so a
/// reload or a load reads the data of the day.
///
/// Data form, §4.4's:
///
/// ```json
/// { "supports": { "all": ["skill.projectile"] }, "group": "volley",
///   "lines": [{ "stat": "projectile_count", "modifier": { "add": 2 } }] }
/// ```
///
/// # Examples
///
/// ```
/// use tungsten_kit::build::Support;
/// use tungsten_kit::{Line, Modifier, SkillLine, TagFilter};
///
/// let threefold = Support::new()
///     .supporting(TagFilter::new().all(["skill.projectile"]))
///     .with_group("volley")
///     .with_line(SkillLine::stat("projectile_count", Line::new(Modifier::Add(2.0))));
/// let data = serde_json::to_value(&threefold).unwrap();
/// assert_eq!(serde_json::from_value::<Support>(data).unwrap(), threefold);
/// assert_eq!(threefold.group(), Some("volley"));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SupportDef", into = "SupportDef")]
pub struct Support {
    supports: Option<TagFilter>,
    group: Option<String>,
    adds_tags: Vec<String>,
    lines: Vec<SkillLine>,
    handler: Option<HandlerRef>,
}

impl Support {
    /// A support of every skill, in no group, adding nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The support, for the skills whose own tags pass `filter` alone.
    #[must_use]
    pub fn supporting(mut self, filter: TagFilter) -> Self {
        self.supports = Some(filter);
        self
    }

    /// The support, in `group`: a second applied support of one group on
    /// one skill is inert.
    ///
    /// # Panics
    ///
    /// When `group` is not `[a-z][a-z0-9_]*`.
    #[must_use]
    #[track_caller]
    pub fn with_group(mut self, group: &str) -> Self {
        assert!(
            valid_stat(group),
            "Support::with_group: `{group}` is not a group name (`[a-z][a-z0-9_]*`)"
        );
        self.group = Some(group.to_owned());
        self
    }

    /// The support, adding `tags` to its skill's context while applied.
    ///
    /// # Panics
    ///
    /// When a tag is no tag name, or past 8 would be added.
    #[must_use]
    #[track_caller]
    pub fn adding_tags(mut self, tags: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.adds_tags.extend(tags.into_iter().map(Into::into));
        if let Err(error) = check_adds_tags(&self.adds_tags) {
            panic!("Support::adding_tags: {error}");
        }
        self
    }

    /// The support, with `line` after its others.
    #[must_use]
    pub fn with_line(mut self, line: SkillLine) -> Self {
        self.lines.push(line);
        self
    }

    /// The support, calling `handler` once at each use it applies to; the
    /// load refuses a handler not registered on [`Hook::Use`].
    #[must_use]
    pub fn with_handler(mut self, handler: HandlerRef) -> Self {
        self.handler = Some(handler);
        self
    }

    /// The filter a skill's own tags pass for it to apply; `None`: every
    /// skill.
    #[must_use]
    pub fn supports(&self) -> Option<&TagFilter> {
        self.supports.as_ref()
    }

    /// Its group, if any.
    #[must_use]
    pub fn group(&self) -> Option<&str> {
        self.group.as_deref()
    }

    /// The tags it adds to its skill's context.
    #[must_use]
    pub fn adds_tags(&self) -> &[String] {
        &self.adds_tags
    }

    /// Its lines, in order.
    #[must_use]
    pub fn lines(&self) -> &[SkillLine] {
        &self.lines
    }

    /// The handler it calls at each use it applies to.
    #[must_use]
    pub fn handler(&self) -> Option<&HandlerRef> {
        self.handler.as_ref()
    }

    /// Whether its filter passes a skill's `own` tags.
    pub(crate) fn passes(&self, own: &[String]) -> bool {
        self.supports
            .as_ref()
            .is_none_or(|filter| filter.matches_by(|tag| own.iter().any(|name| covers(name, tag))))
    }

    /// The names that keep its filter from passing a skill's `own` tags,
    /// for a record: each `all` name missing, every `any` name when none
    /// is there, each `none` name there. Empty when it supports the skill.
    pub(crate) fn misses(&self, own: &[String]) -> Vec<String> {
        let Some(filter) = &self.supports else {
            return Vec::new();
        };
        let has = |tag: &str| own.iter().any(|name| covers(name, tag));
        let [all, any, none] = filter_lists(filter);
        let mut missing: Vec<String> = all.into_iter().filter(|tag| !has(tag.as_str())).collect();
        if !any.iter().any(|tag| has(tag.as_str())) {
            missing.extend(any);
        }
        missing.extend(none.into_iter().filter(|tag| has(tag.as_str())));
        missing
    }
}

/// The tags a support adds: tag names, at most 8.
fn check_adds_tags(tags: &[String]) -> Result<(), String> {
    if tags.len() > MAX_ADDS_TAGS {
        return Err(format!(
            "adds_tags: {} tags, past {MAX_ADDS_TAGS}",
            tags.len()
        ));
    }
    match tags.iter().find(|tag| !valid_tag(tag)) {
        Some(tag) => Err(format!("adds_tags: `{tag}` is not a tag name")),
        None => Ok(()),
    }
}

/// A support as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SupportDef {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    supports: Option<TagFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    group: Option<String>,
    #[serde(default)]
    adds_tags: Vec<String>,
    #[serde(default)]
    lines: Vec<SkillLine>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    handler: Option<HandlerRef>,
}

impl TryFrom<SupportDef> for Support {
    type Error = String;

    fn try_from(def: SupportDef) -> Result<Self, Self::Error> {
        if let Some(group) = &def.group
            && !valid_stat(group)
        {
            return Err(format!(
                "group: `{group}` is not a group name (`[a-z][a-z0-9_]*`)"
            ));
        }
        check_adds_tags(&def.adds_tags)?;
        Ok(Self {
            supports: def.supports,
            group: def.group,
            adds_tags: def.adds_tags,
            lines: def.lines,
            handler: def.handler,
        })
    }
}

impl From<Support> for SupportDef {
    fn from(support: Support) -> Self {
        Self {
            supports: support.supports,
            group: support.group,
            adds_tags: support.adds_tags,
            lines: support.lines,
            handler: support.handler,
        }
    }
}

/// The load's check of a `supports` entry: its filter's and its added
/// tags declared, its lines' stats and tags, and its handler registered on
/// `use` (Q6 of redo 8.7's second plan).
pub(crate) fn check_support(support: &Support, world: &World) -> Result<(), MissingAsset> {
    if let Some(filter) = &support.supports {
        filter.check(world, "supports")?;
    }
    for (i, tag) in support.adds_tags.iter().enumerate() {
        check_declared(world, &format!("adds_tags.{i}"), tag)?;
    }
    for (i, line) in support.lines.iter().enumerate() {
        line.check_in(world, &format!("lines.{i}"))?;
    }
    if let Some(handler) = &support.handler {
        check_handler(world, "handler", handler, Some(Hook::Use))?;
    }
    Ok(())
}

/// Registers the `supports` data kind with its check and description.
/// An `abilities` entry's `supports` link by its IDs; a skill reads each
/// linked support at its use (§2.6 of redo 8.7's first plan).
///
/// # Examples
///
/// ```
/// use tungsten_core::{DataRegistry, Plugin, Schedule, World};
/// use tungsten_kit::build::{SUPPORTS, Support, SupportsPlugin};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// SupportsPlugin.build(&mut schedule, &mut world);
/// let data = world.resource_mut::<DataRegistry>();
/// data.insert("echo", Support::new());
/// assert!(data.get::<Support>("echo").is_some());
/// assert_eq!(data.kind_of::<Support>(), Some(SUPPORTS));
/// ```
#[derive(Debug, Default, Clone, Copy)]
pub struct SupportsPlugin;

impl Plugin for SupportsPlugin {
    fn build(&self, _schedule: &mut Schedule, world: &mut World) {
        world.register_data_kind_with_assets(SUPPORTS, check_support);
        describe_supports(world);
    }
}

/// The `supports` kind's description and its entry's shape.
fn describe_supports(world: &mut World) {
    describe_kind(
        world,
        SUPPORTS,
        "A `support`: lines a skill takes while its holder's entry links it, by its own tags and group.",
    );
    describe_shape(
        world,
        ComponentDescription::new(
            SUPPORT,
            "A `supports` entry: the skills it supports, its group, the tags it adds, its lines and its handler; an entry's `supports` link it by ID.",
        )
        .field(
            FieldDescription::new(
                "supports",
                FieldType::Filter,
                "what the skill's own tags pass for it to apply, never the tags supports add; null supports every skill; the load checks each tag",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "group",
                FieldType::Text,
                "`[a-z][a-z0-9_]*`; a later linked support of a group already applied on the skill is inert",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "adds_tags",
                FieldType::List(Box::new(FieldType::Tag)),
                "at most 8 tags the skill's context takes while it applies, which line scopes read, at the use and at the hit; the load checks each",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "lines",
                FieldType::List(Box::new(FieldType::Shape("skill_line"))),
                "the skill-local lines it adds, under `support:<id>`, `per` included",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "handler",
                FieldType::Object("{ name, ...parameters }"),
                "the handler it calls once at each use it applies to, by a name `add_handler` registered on `use`, its other fields the call's parameters; the load checks it",
            )
            .default("null"),
        )
        .sample(r#"{ "supports": { "all": ["skill.projectile"] }, "group": "volley" }"#)
        .roundtrip(round_trip::<Support>),
    );
}

#[cfg(test)]
#[path = "../tests/build_supports.rs"]
mod tests;
