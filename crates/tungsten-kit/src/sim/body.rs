//! Body plans and sites (redo 8.9): a plan's sites, each with its cover,
//! its tags and its share of the holder's capacities; the `body` that
//! names a holder's plan and keeps which instance sits at which site; the
//! `hit_site` a hazard aims at. A site travels as a byte, its index in the
//! plan's sites by name (0 for none), and every saved form holds its name.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tungsten_core::{
    DataRegistry, Entity, MissingAsset, Plugin, Schedule, SpawnContext, World, save,
};

use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, RPG, TOP_DOWN, describe,
    describe_kind, describe_shape, round_trip,
};
use crate::foundation::rng::KitRng;
use crate::foundation::stats::valid_stat;
use crate::foundation::tags::{check_declared, valid_tag};

/// The data kind, its entry's shape and its site's.
pub(crate) const BODY_PLANS: &str = "body_plans";
const BODY_PLAN: &str = "body_plan";
const BODY_SITE: &str = "body_site";
/// The scene components and their saves' names.
const BODY: &str = "body";
const HIT_SITE: &str = "hit_site";
/// The restore hook that maps saved site names back to indices.
const RESTORE_HOOK: &str = "kit.sites";

/// The most sites a plan holds: an index fits a byte, 0 for none.
const MOST_SITES: usize = 255;

/// One site of a plan: its name, its share of a hit's cover, its tags and
/// its share of each capacity.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Site {
    pub(crate) name: String,
    pub(crate) cover: f32,
    pub(crate) tags: Vec<String>,
    /// By capacity name.
    pub(crate) capacity: Vec<(String, f32)>,
}

/// A body plan, a `body_plans` entry (redo 8.9): its sites by name, each
/// with its cover, its tags and its share of the holder's capacities, the
/// shares of one capacity summing to at most 1.
///
/// Data form: `{ "sites": { "foot.left": { "cover": 0.03, "tags":
/// ["site.foot"], "capacity": { "moving": 0.25 } } } }`.
///
/// # Examples
///
/// ```
/// use tungsten_kit::sim::BodyPlan;
///
/// let plan: BodyPlan = serde_json::from_str(
///     r#"{ "sites": { "head": { "cover": 0.1 }, "foot.left": { "cover": 0.9, "capacity": { "moving": 0.5 } } } }"#,
/// ).unwrap();
/// assert_eq!(plan.sites().collect::<Vec<_>>(), ["foot.left", "head"], "by name");
/// assert_eq!(plan.index("head"), Some(2));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "BodyPlanDef", into = "BodyPlanDef")]
pub struct BodyPlan {
    /// By name.
    sites: Vec<Site>,
}

/// A plan as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BodyPlanDef {
    sites: BTreeMap<String, SiteDef>,
}

/// A site as data writes it.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SiteDef {
    cover: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    capacity: BTreeMap<String, f32>,
}

/// A site's own checks, whatever its plan: its cover finite and at least
/// 0, its tags and capacity names, each share in `[0, 1]`; the message
/// names the site's field.
fn check_site(site: &SiteDef) -> Result<(), String> {
    if !(site.cover.is_finite() && site.cover >= 0.0) {
        return Err(format!(
            "cover: must be finite and >= 0 (got {})",
            site.cover
        ));
    }
    if let Some(tag) = site.tags.iter().find(|tag| !valid_tag(tag)) {
        return Err(format!("tags: `{tag}` is not a tag name"));
    }
    for (capacity, &weight) in &site.capacity {
        if !valid_stat(capacity) {
            return Err(format!(
                "capacity: `{capacity}` is not a capacity name (`[a-z][a-z0-9_]*`)"
            ));
        }
        if !(weight.is_finite() && (0.0..=1.0).contains(&weight)) {
            return Err(format!(
                "capacity.{capacity}: a share in [0, 1] (got {weight})"
            ));
        }
    }
    Ok(())
}

/// The `body_site` description's round trip: a site alone, refusing what
/// its plan's load refuses of it.
fn round_trip_site(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let site: SiteDef = serde_json::from_value(value).map_err(|e| e.to_string())?;
    check_site(&site)?;
    serde_json::to_value(site).map_err(|e| e.to_string())
}

impl TryFrom<BodyPlanDef> for BodyPlan {
    type Error = String;

    fn try_from(def: BodyPlanDef) -> Result<Self, Self::Error> {
        if def.sites.is_empty() {
            return Err("sites: a plan has at least one site".to_string());
        }
        if def.sites.len() > MOST_SITES {
            return Err(format!(
                "sites: a plan holds at most {MOST_SITES} (got {})",
                def.sites.len()
            ));
        }
        let mut sites = Vec::with_capacity(def.sites.len());
        let mut capacities: BTreeMap<String, f64> = BTreeMap::new();
        for (name, site) in def.sites {
            if !valid_tag(&name) {
                return Err(format!(
                    "sites: `{name}` is not a site name (`[a-z][a-z0-9_]*` segments joined by dots)"
                ));
            }
            check_site(&site).map_err(|e| format!("sites.{name}.{e}"))?;
            for (capacity, &weight) in &site.capacity {
                *capacities.entry(capacity.clone()).or_default() += f64::from(weight);
            }
            let mut tags = site.tags;
            tags.sort();
            tags.dedup();
            sites.push(Site {
                name,
                cover: site.cover,
                tags,
                capacity: site.capacity.into_iter().collect(),
            });
        }
        if sites.iter().all(|site| site.cover == 0.0) {
            return Err("sites: a plan's covers sum above 0".to_string());
        }
        if let Some((capacity, sum)) = capacities.iter().find(|(_, sum)| **sum > 1.0 + 1e-6) {
            return Err(format!(
                "capacity `{capacity}`: its shares sum to {sum}, past 1"
            ));
        }
        Ok(Self { sites })
    }
}

impl From<BodyPlan> for BodyPlanDef {
    fn from(plan: BodyPlan) -> Self {
        Self {
            sites: plan
                .sites
                .into_iter()
                .map(|site| {
                    (
                        site.name,
                        SiteDef {
                            cover: site.cover,
                            tags: site.tags,
                            capacity: site.capacity.into_iter().collect(),
                        },
                    )
                })
                .collect(),
        }
    }
}

impl BodyPlan {
    /// Its sites' names, by name.
    pub fn sites(&self) -> impl Iterator<Item = &str> {
        self.sites.iter().map(|site| site.name.as_str())
    }

    /// The index `site` travels as: its place by name, from 1.
    #[must_use]
    pub fn index(&self, site: &str) -> Option<u8> {
        self.sites
            .binary_search_by(|held| held.name.as_str().cmp(site))
            .ok()
            .map(|at| (at + 1) as u8)
    }

    /// The site at `index`.
    pub(crate) fn site(&self, index: u8) -> Option<&Site> {
        usize::from(index)
            .checked_sub(1)
            .and_then(|at| self.sites.get(at))
    }

    /// Each site with its share of `capacity`.
    pub(crate) fn shares<'a>(&'a self, capacity: &'a str) -> impl Iterator<Item = (&'a Site, f32)> {
        self.sites.iter().filter_map(move |site| {
            site.capacity
                .iter()
                .find(|(name, _)| name == capacity)
                .map(|&(_, weight)| (site, weight))
        })
    }

    /// The index of the site a draw of `unit` in `[0, 1)` lands on, by
    /// cover.
    fn drawn(&self, unit: f64) -> u8 {
        let total: f64 = self.sites.iter().map(|site| f64::from(site.cover)).sum();
        let mut left = unit * total;
        for (at, site) in self.sites.iter().enumerate() {
            left -= f64::from(site.cover);
            if left < 0.0 {
                return (at + 1) as u8;
            }
        }
        self.sites
            .iter()
            .rposition(|site| site.cover > 0.0)
            .map_or(0, |at| (at + 1) as u8)
    }
}

/// A holder's body (redo 8.9), the scene component `body`: the
/// `body_plans` entry it follows and which of its status instances sits at
/// which site, by serial. A sited status keeps an instance per site.
///
/// Scene name `body`: `{ "plan": "humanoid" }`. It is data: a save holds
/// the plan and each instance's site by name.
///
/// # Examples
///
/// ```
/// use tungsten_kit::sim::Body;
///
/// let body = Body::new("humanoid");
/// assert_eq!(body.plan(), "humanoid");
/// assert_eq!(body.site_of(0), None);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Body {
    plan: String,
    /// By serial.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    sites: Vec<(u64, String)>,
}

impl Body {
    /// Takes `kept`'s sites of the serials in `held`, its own plan kept: a
    /// population row's, whose statuses its promotion gives back.
    pub(crate) fn adopt_sites(&mut self, kept: &Body, held: &[u64]) {
        self.sites = kept
            .sites
            .iter()
            .filter(|(serial, _)| held.contains(serial))
            .cloned()
            .collect();
    }

    /// A body of the plan `plan`, no instance sited.
    #[must_use]
    pub fn new(plan: impl Into<String>) -> Self {
        Self {
            plan: plan.into(),
            sites: Vec::new(),
        }
    }

    /// Its plan's `body_plans` entry.
    #[must_use]
    pub fn plan(&self) -> &str {
        &self.plan
    }

    /// The site the instance numbered `serial` sits at.
    #[must_use]
    pub fn site_of(&self, serial: u64) -> Option<&str> {
        self.sites
            .binary_search_by_key(&serial, |&(held, _)| held)
            .ok()
            .map(|at| self.sites[at].1.as_str())
    }

    /// Each sited instance's serial and site, by serial.
    pub fn sited(&self) -> impl Iterator<Item = (u64, &str)> {
        self.sites
            .iter()
            .map(|(serial, site)| (*serial, site.as_str()))
    }

    /// Sites the instance numbered `serial` at `site`, first dropping the
    /// serials `live` no longer holds: an instance's site outlives it until
    /// the next placement, so its end's outputs still find it.
    fn place(&mut self, serial: u64, site: &str, live: impl Fn(u64) -> bool) {
        self.sites.retain(|&(held, _)| held == serial || live(held));
        match self.sites.binary_search_by_key(&serial, |&(held, _)| held) {
            Ok(at) => site.clone_into(&mut self.sites[at].1),
            Err(at) => self.sites.insert(at, (serial, site.to_owned())),
        }
    }
}

/// The site a hazard's hits land at (redo 8.9), the scene component
/// `hit_site`, on the hitter beside its hitbox: `{ "site": "foot.left" }`.
/// A hit without one, or at a site the target's plan lacks, lands on a
/// body at a site its plan's covers draw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HitSite {
    site: String,
}

impl HitSite {
    /// Hits at `site`.
    #[must_use]
    pub fn new(site: impl Into<String>) -> Self {
        Self { site: site.into() }
    }

    /// The site.
    #[must_use]
    pub fn site(&self) -> &str {
        &self.site
    }
}

/// `entity`'s plan, when it has a body whose plan the World's data holds.
pub(crate) fn plan_of(world: &World, entity: Entity) -> Option<&BodyPlan> {
    let body = world.get::<Body>(entity)?;
    world
        .get_resource::<DataRegistry>()?
        .get::<BodyPlan>(&body.plan)
}

/// The index `site` travels as on `entity`: its place in the entity's
/// plan, 0 for none (no body, or no such site).
pub(crate) fn site_index(world: &World, entity: Entity, site: &str) -> u8 {
    plan_of(world, entity)
        .and_then(|plan| plan.index(site))
        .unwrap_or(0)
}

/// The name the site at `index` has on `entity`'s plan.
pub(crate) fn site_name(world: &World, entity: Entity, index: u8) -> Option<&str> {
    if index == 0 {
        return None;
    }
    plan_of(world, entity)?
        .site(index)
        .map(|site| site.name.as_str())
}

/// The tags of the site `site` on `entity`'s plan.
pub(crate) fn site_tags<'w>(world: &'w World, entity: Entity, site: &str) -> &'w [String] {
    plan_of(world, entity)
        .and_then(|plan| plan.index(site).and_then(|at| plan.site(at)))
        .map_or(&[], |site| site.tags.as_slice())
}

/// The site the instance numbered `serial` sits at on `entity`.
pub(crate) fn instance_site(world: &World, entity: Entity, serial: u64) -> Option<&str> {
    world.get::<Body>(entity)?.site_of(serial)
}

/// The index of the site the instance numbered `serial` sits at on
/// `entity`, 0 for none: what the outputs it sets off carry.
pub(crate) fn instance_site_index(world: &World, entity: Entity, serial: u64) -> u8 {
    instance_site(world, entity, serial).map_or(0, |site| site_index(world, entity, site))
}

/// Records the instance numbered `serial` at `site` on `entity`'s body,
/// dropping the serials `live` no longer holds.
pub(crate) fn place_site(
    world: &mut World,
    entity: Entity,
    serial: u64,
    site: &str,
    live: impl Fn(u64) -> bool,
) {
    if let Some(body) = world.get_mut::<Body>(entity) {
        body.place(serial, site, live);
    }
}

/// The site names a saved form holds beside its carriers, by position
/// (redo 8.9): a capture's copy names each sited carrier's site, and a
/// loaded value holds the names its restore maps back to the plans'
/// indices, so a plan that gains a site sorting before another moves no
/// injury. Live, it is empty.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct SavedSites(Vec<(u32, String)>);

impl SavedSites {
    /// Whether it names none.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The names of `carriers`' sites, each its holder and its site's
    /// index, by position.
    pub(crate) fn of(world: &World, carriers: impl Iterator<Item = (Entity, u8)>) -> Self {
        let mut names = Vec::new();
        for (position, (entity, site)) in carriers.enumerate() {
            if let Some(name) = site_name(world, entity, site) {
                names.push((position as u32, name.to_owned()));
            }
        }
        Self(names)
    }

    /// The name at `position`.
    pub(crate) fn name(&self, position: usize) -> Option<&str> {
        let position = u32::try_from(position).ok()?;
        self.0
            .binary_search_by_key(&position, |&(at, _)| at)
            .ok()
            .map(|at| self.0[at].1.as_str())
    }

    /// Holds `name` at `position`, after every position held.
    pub(crate) fn push(&mut self, position: usize, name: String) {
        let position =
            u32::try_from(position).expect("a saved list holds fewer than 2^32 carriers");
        self.0.push((position, name));
    }

    /// Takes the names held.
    pub(crate) fn take(&mut self) -> Vec<(u32, String)> {
        std::mem::take(&mut self.0)
    }
}

/// The index a saved site name loads as on `entity`: its place in the
/// plan of the day, or 0, unsited, for a name the plan lacks, warned once
/// a restore.
pub(crate) fn loaded_site(world: &World, entity: Entity, name: &str, warned: &mut bool) -> u8 {
    let index = site_index(world, entity, name);
    if index == 0 && !*warned {
        *warned = true;
        log::warn!("a saved site `{name}` is not on its holder's body plan: it loads unsited");
    }
    index
}

/// Maps each saved site name of the queued damage and effect requests and
/// the chemistry queue back to its plan's index, a restore's last work.
fn restore_sites(world: &mut World) {
    let mut warned = false;
    crate::damage::pipeline::restore_sites(world, &mut warned);
    crate::damage::effects::restore_sites(world, &mut warned);
    crate::chemistry::queue::restore_sites(world, &mut warned);
}

/// The site a hit on `entity` with no site of its own lands at: one its
/// plan's covers draw from the kit's stream; 0 without a body.
pub(crate) fn draw_site(world: &mut World, entity: Entity) -> u8 {
    if !world.has::<Body>(entity) || plan_of(world, entity).is_none() {
        return 0;
    }
    if !world.has_resource::<KitRng>() {
        world.insert_resource(KitRng::default());
    }
    let unit = f64::from(world.resource_mut::<KitRng>().unit());
    plan_of(world, entity).map_or(0, |plan| plan.drawn(unit))
}

/// `entity`'s capacity `capacity` (redo 8.9): `1 − Σ weight × min(1, Σ
/// impair at the site)` over its plan's sites that share in it, each
/// sited instance's impairment from `impair` (by its serial, 0 for one
/// gone); 1 without a body.
pub(crate) fn capacity(
    world: &World,
    entity: Entity,
    capacity: &str,
    impair: impl Fn(u64) -> f64,
) -> f64 {
    let (Some(body), Some(plan)) = (world.get::<Body>(entity), plan_of(world, entity)) else {
        return 1.0;
    };
    let mut lost = 0.0;
    for (site, weight) in plan.shares(capacity) {
        let at: f64 = body
            .sited()
            .filter(|(_, name)| *name == site.name)
            .map(|(serial, _)| impair(serial))
            .sum();
        lost += f64::from(weight) * at.min(1.0);
    }
    (1.0 - lost).max(0.0)
}

/// The body plans, the body and the hit site (redo 8.9): registers the
/// `body_plans` kind, the `body` and `hit_site` components, both saved.
#[derive(Debug, Default, Clone, Copy)]
pub struct BodyPlugin;

/// The `body` component as a scene writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BodyDef {
    plan: String,
}

impl Plugin for BodyPlugin {
    fn build(&self, _schedule: &mut Schedule, world: &mut World) {
        world.register_data_kind_with_assets::<BodyPlan>(BODY_PLANS, |plan, world| {
            for site in &plan.sites {
                for (i, tag) in site.tags.iter().enumerate() {
                    check_declared(world, &format!("sites.{}.tags.{i}", site.name), tag)?;
                }
            }
            Ok(())
        });
        world.register_saved::<Body>(BODY);
        world.register_saved::<HitSite>(HIT_SITE);
        save::on_restore(world, RESTORE_HOOK, restore_sites);
        world.register_component_with_assets(
            BODY,
            |def: &BodyDef, world: &World| {
                let known = world
                    .get_resource::<DataRegistry>()
                    .is_some_and(|data| data.get::<BodyPlan>(&def.plan).is_some());
                if known {
                    Ok(())
                } else {
                    Err(MissingAsset::new("plan", "body plan", def.plan.as_str()))
                }
            },
            |def: BodyDef, _: &SpawnContext<'_>| (Body::new(def.plan),),
        );
        world.register_component_with_assets(
            HIT_SITE,
            |def: &HitSite, _: &World| {
                if valid_tag(&def.site) {
                    Ok(())
                } else {
                    Err(MissingAsset::new("site", "site name", def.site.as_str()))
                }
            },
            |def: HitSite, _: &SpawnContext<'_>| (def,),
        );
        describe_kind(
            world,
            BODY_PLANS,
            "A `body_plan` by ID: the sites of a holder's body, their covers, tags and capacity shares (redo 8.9).",
        );
        describe_shape(
            world,
            ComponentDescription::new(
                BODY_PLAN,
                "A body plan: its sites by name, at most 255.",
            )
            .field(FieldDescription::new(
                "sites",
                FieldType::Object("site name → body_site"),
                "each site, a dotted name; one capacity's shares sum to at most 1, the covers above 0",
            ))
            .sample(r#"{ "sites": { "torso": { "cover": 1 } } }"#)
            .roundtrip(round_trip::<BodyPlan>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                BODY_SITE,
                "A site of a body plan: its share of a hit's cover, its tags and its shares of capacities.",
            )
            .field(FieldDescription::new(
                "cover",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "its weight when a hit with no site of its own draws one",
            ))
            .field(
                FieldDescription::new(
                    "tags",
                    FieldType::List(Box::new(FieldType::Tag)),
                    "tags a sited instance's reads take in its context; the load checks each",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "capacity",
                    FieldType::Object("capacity name → share in [0, 1]"),
                    "its share of each capacity: an impairment at it takes the share times `min(1, impairment)` off",
                )
                .default("null"),
            )
            .sample(r#"{ "cover": 0.1 }"#)
            .roundtrip(round_trip_site),
        );
        describe(
            world,
            ComponentDescription::new(
                BODY,
                "A holder's body: its plan, and the site each sited status instance sits at.",
            )
            .field(FieldDescription::new(
                "plan",
                FieldType::Data(BODY_PLANS),
                "the `body_plans` entry it follows; the load checks it",
            ))
            .genre(TOP_DOWN)
            .genre(RPG)
            .genre(ARPG)
            .sample(r#"{ "plan": "humanoid" }"#)
            .roundtrip(round_trip::<BodyDef>),
        );
        describe(
            world,
            ComponentDescription::new(
                HIT_SITE,
                "The site a hazard's hits land at, on the hitter beside its hitbox.",
            )
            .field(FieldDescription::new(
                "site",
                FieldType::Text,
                "a site name; on a target whose plan lacks it, the hit lands at a site the covers draw",
            ))
            .genre(TOP_DOWN)
            .genre(RPG)
            .genre(ARPG)
            .sample(r#"{ "site": "foot.left" }"#)
            .roundtrip(round_trip::<HitSite>),
        );
    }
}

#[cfg(test)]
#[path = "../tests/sim_body.rs"]
mod tests;
