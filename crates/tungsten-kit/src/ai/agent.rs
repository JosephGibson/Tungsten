//! [`describe_agent`] and the `agent` probe (redo 8.14's second plan, §2.8,
//! Q26): one character's relations, records of acts, attack tokens, slot,
//! meeting and threats, read at once for a test, a script or a report.

use glam::Vec2;
use serde_json::{Value, json};
use tungsten_core::script::ScriptHooks;
use tungsten_core::{Entity, World};

use super::acts::{Now, forgotten};
use super::meetings::meeting_of;
use super::relations::{Relations, stance};
use super::slots::{HeldSlot, SlotKind, slot_of};
use super::threat::ThreatTable;
use super::tokens::AttackTokens;
use crate::foundation::saved::order_of;
use crate::foundation::tags::Tags;

/// The probe.
pub(crate) const AGENT_PROBE: &str = "agent";
/// The threat entries a record lists at most.
const TOP_THREATS: usize = 3;

/// An act a character keeps a record of (§2.8), as [`describe_agent`]
/// reads it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AgentAct {
    /// Its `acts` ID.
    pub act: String,
    /// Who did it.
    pub actor: Entity,
    /// The game second it was done, run on over a load.
    pub at: f64,
    /// The world time it was done at, in world milliseconds; `None` for an
    /// act made without a sim clock.
    pub world: Option<u64>,
    /// Where its actor stood, or was said to.
    pub point: Option<Vec2>,
    /// The act's number ([`Witnessed::number`](crate::Witnessed::number)).
    pub number: u64,
    /// Whether it was told of rather than witnessed.
    pub told: bool,
    /// Who told of it; `None` for one witnessed, or whose teller did not
    /// come back from a save.
    pub teller: Option<Entity>,
    /// Whether it was made up ([`tell_lie`](crate::tell_lie)).
    pub lie: bool,
}

/// A character's meeting (§2.5), as [`describe_agent`] reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct AgentMeeting {
    /// Whether it hosts the meeting; else it is the user.
    pub hosting: bool,
    /// The other side.
    pub partner: Entity,
    /// Whether the meeting started; else it is agreed and waits.
    pub started: bool,
}

/// One character's AI state, as [`describe_agent`] reads it (redo 8.14's
/// second plan, §2.8).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct AgentRecord {
    /// Its faction's `factions` ID; `None` without one.
    pub faction: Option<String>,
    /// The opinions it keeps, by the World's order of whom they are of.
    pub opinions: Vec<(Entity, i8)>,
    /// The acts it keeps records of and has not forgotten, in the order
    /// kept.
    pub records: Vec<AgentAct>,
    /// The attack tokens it holds: each pool's holder, its target, and
    /// the token's kind.
    pub tokens: Vec<(Entity, String)>,
    /// The holders of its own pool's tokens, in the order taken: each
    /// attacker and kind.
    pub holders: Vec<(Entity, String)>,
    /// Its slot about an anchor.
    pub slot: Option<HeldSlot>,
    /// Its meeting.
    pub meeting: Option<AgentMeeting>,
    /// Its threat table's top entries, highest first, at most 3; equals
    /// in the order held.
    pub threats: Vec<(Entity, f32)>,
}

/// `entity`'s AI state (redo 8.14's second plan, §2.8): its faction, the
/// opinions it keeps in the World's order, the acts it keeps records of,
/// the attack tokens it holds and its own pool's holders, its slot, its
/// meeting and its threat table's top entries; each empty or `None`
/// without what it reads.
///
/// ```
/// use tungsten_core::World;
/// use tungsten_kit::{Relations, describe_agent};
///
/// let mut world = World::new();
/// let watchman = world.spawn_with((Relations::new("watch"),));
/// let record = describe_agent(&world, watchman);
/// assert_eq!(record.faction.as_deref(), Some("watch"));
/// assert!(record.opinions.is_empty() && record.meeting.is_none());
/// ```
#[must_use]
pub fn describe_agent(world: &World, entity: Entity) -> AgentRecord {
    let order = order_of(world);
    let relations = world.get::<Relations>(entity);
    let mut opinions: Vec<(Entity, i8)> = relations.map_or_else(Vec::new, |relations| {
        relations
            .opinions
            .iter()
            .map(|opinion| (opinion.of, opinion.value))
            .collect()
    });
    opinions.sort_by_key(|&(of, _)| order.key(of));
    let now = Now::of(world);
    let records = relations.map_or_else(Vec::new, |relations| {
        relations
            .records
            .iter()
            .filter(|record| !forgotten(world, relations.keep(), record, &now))
            .map(|record| AgentAct {
                act: record.act.clone(),
                actor: record.actor,
                at: record.at,
                world: record.world,
                point: record.point,
                number: record.number,
                told: record.told,
                teller: record.teller,
                lie: record.lie,
            })
            .collect()
    });
    let mut tokens: Vec<(Entity, String)> = if world.has_any::<AttackTokens>() {
        world
            .query::<(Entity, &AttackTokens)>()
            .flat_map(|(target, pool)| {
                pool.held()
                    .filter(|&(attacker, _, _)| attacker == entity)
                    .map(move |(_, kind, _)| (target, kind.to_owned()))
            })
            .collect()
    } else {
        Vec::new()
    };
    tokens.sort_by_key(|&(target, _)| order.key(target));
    let holders = world
        .get::<AttackTokens>(entity)
        .map_or_else(Vec::new, |pool| {
            pool.held()
                .map(|(attacker, kind, _)| (attacker, kind.to_owned()))
                .collect()
        });
    let meeting = meeting_of(world, entity).map(|meeting| {
        let hosting = meeting.host() == entity;
        AgentMeeting {
            hosting,
            partner: if hosting {
                meeting.user()
            } else {
                meeting.host()
            },
            started: meeting.started(),
        }
    });
    let threats = world
        .get::<ThreatTable>(entity)
        .map_or_else(Vec::new, |table| {
            let mut entries: Vec<(Entity, f32)> = table.entries().collect();
            // Stable: equals stay in the order held.
            entries.sort_by(|a, b| b.1.total_cmp(&a.1));
            entries.truncate(TOP_THREATS);
            entries
        });
    AgentRecord {
        faction: relations.and_then(|relations| relations.faction().map(str::to_owned)),
        opinions,
        records,
        tokens,
        holders,
        slot: slot_of(world, entity),
        meeting,
        threats,
    }
}

/// The first entity, by its ID, whose tags hold `tag`.
fn first_tagged(world: &World, tag: &str) -> Option<Entity> {
    world
        .query::<(Entity, &Tags)>()
        .filter(|(_, tags)| tags.has(tag))
        .map(|(entity, _)| entity)
        .min_by_key(|entity| entity.id())
}

/// The `agent` probe (Q26): the first entity holding `tag`'s record, as
/// JSON with entities by ID, and with `toward` its stance toward the first
/// entity holding that tag.
fn agent_probe(world: &World, args: &Value) -> Result<Value, String> {
    let tag = args
        .get("tag")
        .and_then(Value::as_str)
        .ok_or("`tag` is required")?;
    let toward = match args.get("toward") {
        None | Some(Value::Null) => None,
        Some(Value::String(toward)) => Some(toward.as_str()),
        Some(_) => return Err("`toward` must be a tag".to_owned()),
    };
    let Some(entity) = first_tagged(world, tag) else {
        return Ok(Value::Null);
    };
    let record = describe_agent(world, entity);
    let pairs = |pairs: &[(Entity, String)], who: &str| -> Vec<Value> {
        pairs
            .iter()
            .map(|(other, kind)| json!({ who: other.id(), "kind": kind }))
            .collect()
    };
    let mut found = json!({
        "entity": entity.id(),
        "faction": record.faction,
        "opinions": record
            .opinions
            .iter()
            .map(|(of, value)| json!({ "of": of.id(), "value": value }))
            .collect::<Vec<_>>(),
        "records": record
            .records
            .iter()
            .map(|act| json!({
                "act": act.act,
                "actor": act.actor.id(),
                "at": act.at,
                "world": act.world,
                "point": act.point.map(|point| point.to_array()),
                "number": act.number,
                "told": act.told,
                "teller": act.teller.map(Entity::id),
                "lie": act.lie,
            }))
            .collect::<Vec<_>>(),
        "tokens": pairs(&record.tokens, "target"),
        "holders": pairs(&record.holders, "attacker"),
        "slot": record.slot.map(|slot| json!({
            "anchor": slot.anchor().id(),
            "kind": match slot.kind() {
                SlotKind::Surround => "surround",
                SlotKind::Formation => "formation",
            },
            "ring": slot.ring(),
            "slot": slot.slot(),
        })),
        "meeting": record.meeting.map(|meeting| json!({
            "role": if meeting.hosting { "host" } else { "user" },
            "partner": meeting.partner.id(),
            "started": meeting.started,
        })),
        "threats": record
            .threats
            .iter()
            .map(|(other, level)| json!({ "entity": other.id(), "level": level }))
            .collect::<Vec<_>>(),
    });
    if let Some(toward) = toward {
        found["stance"] = first_tagged(world, toward).map_or(Value::Null, |other| {
            Value::from(stance(world, entity, other).name())
        });
    }
    Ok(found)
}

/// Registers the `agent` probe once (redo 8.14's second plan, Q26).
pub(crate) fn register_agent_probe(world: &mut World) {
    if world
        .get_resource::<ScriptHooks>()
        .is_some_and(|hooks| hooks.has_probe(AGENT_PROBE))
    {
        return;
    }
    world.add_script_probe(
        AGENT_PROBE,
        "The first entity holding `{\"tag\": t}`: `{entity, faction, opinions: [{of, value}], records: [{act, actor, at, told}], tokens: [{target, kind}], holders: [{attacker, kind}], slot: {anchor, kind, ring, slot} or null, meeting: {role, partner, started} or null, threats: [{entity, level}]}`, entities by ID; with `\"toward\": t2`, its `stance` toward the first entity holding `t2`, null for none; null for none.",
        agent_probe,
    );
}

#[cfg(test)]
#[path = "../tests/agent.rs"]
mod tests;
