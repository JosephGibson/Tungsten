//! Squads (redo 8.2's second plan, §2.8, P8-10): members that share an id
//! share a board: its freshest hostile sighting told to every member, its
//! losses and morale, and a break below its line that applies an effect to
//! each living member and makes every one choose again.

use std::collections::HashSet;

use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tungsten_core::save;
use tungsten_core::script::ScriptHooks;
use tungsten_core::{
    DataRef, Entity, EventCursor, EventQueue, Inspectable, MissingAsset, Plugin, Schedule,
    SpawnContext, World, system,
};

use super::mind::rethink;
use super::perception::{PERCEIVE, Perception, Sense};
#[cfg(test)]
use super::relations::TagsOnly;
use super::relations::{Stances, WHO_SHAPE, Who, describe_who};
use crate::damage::effects::{Effect, EffectRequest};
use crate::damage::health::{Damaged, Health};
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, SHOOTER, TOP_DOWN,
    describe, describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::saved::order_of;
use crate::foundation::tags::{TagFilter, Tags};
use crate::motion::drive::centre_of;

/// [`SquadPlugin`]'s system, in the tick phase after `perceive`.
pub const SQUADS: &str = "squads";

/// The scene component and the probe.
const SQUAD: &str = "squad";
/// The morale's shape.
const SQUAD_MORALE: &str = "squad_morale";
/// The restore hook's name.
const RESTORE_HOOK: &str = "kit.squads";

/// A squad's morale (redo 8.2's second plan): each member that dies takes
/// `loss` from it, and strictly under `below` the squad breaks once,
/// `effect` applied to each living member.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "MoraleFields", into = "MoraleFields")]
pub(crate) struct Morale {
    loss: f32,
    below: f32,
    effect: DataRef<Effect>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MoraleFields {
    loss: f32,
    below: f32,
    effect: DataRef<Effect>,
}

impl TryFrom<MoraleFields> for Morale {
    type Error = String;

    fn try_from(fields: MoraleFields) -> Result<Self, Self::Error> {
        for (field, value) in [("loss", fields.loss), ("below", fields.below)] {
            if !(0.0..=1.0).contains(&value) {
                return Err(format!("morale.{field}: must be 0 to 1 (got {value})"));
            }
        }
        Ok(Self {
            loss: fields.loss,
            below: fields.below,
            effect: fields.effect,
        })
    }
}

impl From<Morale> for MoraleFields {
    fn from(morale: Morale) -> Self {
        Self {
            loss: morale.loss,
            below: morale.below,
            effect: morale.effect,
        }
    }
}

/// A squad's member (redo 8.2's second plan, P8-10): members that share an
/// `id` across the World share a [`SquadBoard`], its settings its first
/// member's in the kit's order, a member that differs warned once. The
/// board tells its freshest sighting of a target passing `hostile` to
/// every member's perception; each member that dies takes `morale.loss`
/// off its morale, and strictly under `morale.below` it breaks once:
/// `morale.effect` applied to each living member, and each one made to
/// choose again.
///
/// Scene name `squad`: `{ "id": "a", "hostile": { "any": ["team.player"] },
/// "morale": { "loss": 0.4, "below": 0.3, "effect": "routed" } }`, `hostile`
/// and `morale` optional. Not saved: a restore drops every board.
///
/// # Examples
///
/// ```
/// use tungsten_kit::Squad;
///
/// let squad: Squad = serde_json::from_value(serde_json::json!({ "id": "a" })).unwrap();
/// assert_eq!(squad.id(), "a");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "SquadFields", into = "SquadFields")]
pub struct Squad {
    id: String,
    hostile: Option<Who>,
    morale: Option<Morale>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SquadFields {
    id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hostile: Option<Who>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    morale: Option<Morale>,
}

impl TryFrom<SquadFields> for Squad {
    type Error = String;

    fn try_from(fields: SquadFields) -> Result<Self, Self::Error> {
        if fields.id.is_empty() {
            return Err("id: the squad's name".into());
        }
        Ok(Self {
            id: fields.id,
            hostile: fields.hostile,
            morale: fields.morale,
        })
    }
}

impl From<Squad> for SquadFields {
    fn from(squad: Squad) -> Self {
        Self {
            id: squad.id,
            hostile: squad.hostile,
            morale: squad.morale,
        }
    }
}

impl Squad {
    /// Its squad's name.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}

impl Inspectable for Squad {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        vec![
            ("id", self.id.clone()),
            (
                "hostile",
                self.hostile
                    .as_ref()
                    .map_or_else(|| "every target".to_owned(), Who::summary),
            ),
            (
                "morale",
                self.morale.as_ref().map_or_else(
                    || "none".to_owned(),
                    |morale| format!("-{:.2} a loss, under {:.2}", morale.loss, morale.below),
                ),
            ),
        ]
    }
}

/// Checks a squad's filter tags and its morale's effect.
fn check_squad(squad: &Squad, world: &World) -> Result<(), MissingAsset> {
    if let Some(hostile) = &squad.hostile {
        hostile.check(world, "hostile")?;
    }
    if let Some(morale) = &squad.morale {
        morale.effect.check(world, "morale.effect")?;
    }
    Ok(())
}

/// A squad board's threat: what was sensed, where and how long ago.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SquadThreat {
    target: Option<Entity>,
    point: Vec2,
    age: f32,
}

impl SquadThreat {
    /// What it was.
    #[must_use]
    pub fn target(&self) -> Option<Entity> {
        self.target
    }

    /// Where it was sensed.
    #[must_use]
    pub fn point(&self) -> Vec2 {
        self.point
    }

    /// Seconds since.
    #[must_use]
    pub fn age(&self) -> f32 {
        self.age
    }
}

/// One squad's shared state (redo 8.2's second plan): its living members
/// in the kit's order, its losses and morale, whether it broke, its
/// threat and its members' mean centre.
#[derive(Debug, Clone, PartialEq)]
pub struct SquadBoard {
    id: String,
    members: Vec<Entity>,
    /// The members it has counted as losses.
    fallen: Vec<Entity>,
    losses: u32,
    morale: f32,
    broken: bool,
    threat: Option<SquadThreat>,
    centre: Vec2,
    /// Its first member's settings: the filter, and the stance in a byte
    /// the board leaves spare (redo 8.14's second plan).
    hostile: Option<TagFilter>,
    hostile_stance: Stances,
    rule: Option<Morale>,
    /// Seen at this pass.
    seen: bool,
}

impl SquadBoard {
    /// Its squad's name.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Its living members, in the kit's order.
    #[must_use]
    pub fn members(&self) -> &[Entity] {
        &self.members
    }

    /// Its members that died.
    #[must_use]
    pub fn losses(&self) -> u32 {
        self.losses
    }

    /// `1 − loss × losses`, at least 0; 1 without a morale.
    #[must_use]
    pub fn morale(&self) -> f32 {
        self.morale
    }

    /// Whether its morale fell under its line.
    #[must_use]
    pub fn broken(&self) -> bool {
        self.broken
    }

    /// Its freshest hostile sighting.
    #[must_use]
    pub fn threat(&self) -> Option<SquadThreat> {
        self.threat
    }

    /// Its members' mean centre.
    #[must_use]
    pub fn centre(&self) -> Vec2 {
        self.centre
    }
}

/// The squads' boards (redo 8.2's second plan), a World resource
/// [`SquadPlugin`] inserts. Not saved: a restore drops every board, and a
/// board with no member is dropped, so a squad loaded again starts afresh.
#[derive(Debug, Default)]
pub struct Squads {
    boards: Vec<SquadBoard>,
}

impl Squads {
    /// The board of squad `id`.
    #[must_use]
    pub fn board(&self, id: &str) -> Option<&SquadBoard> {
        self.boards.iter().find(|board| board.id == id)
    }

    /// The boards, by first member in the kit's order.
    pub fn boards(&self) -> impl Iterator<Item = &SquadBoard> {
        self.boards.iter()
    }
}

/// The board of `entity`'s squad.
#[must_use]
pub fn squad_of(world: &World, entity: Entity) -> Option<&SquadBoard> {
    let squad = world.get::<Squad>(entity)?;
    world.get_resource::<Squads>()?.board(&squad.id)
}

/// The restore hook: every board dropped.
fn drop_boards(world: &mut World) {
    if let Some(squads) = world.get_resource_mut::<Squads>() {
        squads.boards.clear();
    }
}

/// The system's state between steps.
/// `board`'s freshest hostile record among its members: each member's
/// memory walked in place, in the board's order, a record kept when its
/// target lives and passes the board's `hostile` for the member that holds
/// it, by the target's tags and that member's stance toward it; the first
/// of the freshest wins, as a scan of the members' records in order finds
/// it. It allocates nothing.
fn freshest(world: &World, board: &SquadBoard) -> Option<SquadThreat> {
    let mut best: Option<SquadThreat> = None;
    for &member in &board.members {
        let Some(perception) = world.get::<Perception>(member) else {
            continue;
        };
        for record in perception.memory() {
            let Some(target) = record.target() else {
                continue;
            };
            if best.is_some_and(|best| record.age().total_cmp(&best.age).is_ge())
                || !world.is_alive(target)
                || board
                    .hostile
                    .as_ref()
                    .is_some_and(|hostile| !hostile.matches(world.get::<Tags>(target)))
                || !board.hostile_stance.passes(world, member, target)
            {
                continue;
            }
            best = Some(SquadThreat {
                target: Some(target),
                point: record.point(),
                age: record.age(),
            });
        }
    }
    best
}

/// The merge [`freshest`] replaced (redo 8.14's second plan, Step 1): the
/// members' records flattened and filtered by the board's tags alone, the
/// reference its equivalence test compares against.
#[cfg(test)]
fn freshest_by_tags(world: &World, board: &SquadBoard) -> Option<SquadThreat> {
    board
        .members
        .iter()
        .filter_map(|&member| world.get::<Perception>(member))
        .flat_map(Perception::memory)
        .filter(|record| {
            record.target().is_some_and(|target| {
                world.is_alive(target)
                    && board
                        .hostile
                        .as_ref()
                        .is_none_or(|hostile| hostile.matches(world.get::<Tags>(target)))
            })
        })
        .min_by(|a, b| a.age().total_cmp(&b.age()))
        .map(|record| SquadThreat {
            target: record.target(),
            point: record.point(),
            age: record.age(),
        })
}

#[derive(Default)]
struct Runner {
    cursor: EventCursor<Damaged>,
    killed: Vec<Entity>,
    members: Vec<((bool, u64), Entity)>,
    warned: HashSet<Entity>,
    told: Vec<Entity>,
}

impl Runner {
    fn run(&mut self, world: &mut World) {
        let boards = world
            .get_resource::<Squads>()
            .is_some_and(|squads| !squads.boards.is_empty());
        if !boards && !world.has_any::<Squad>() {
            // No squad to lose a member: the step's hits are read past.
            if let Some(queue) = world.get_resource::<EventQueue<Damaged>>() {
                let _ = self.cursor.read(queue);
            }
            return;
        }
        self.killed.clear();
        if let Some(queue) = world.get_resource::<EventQueue<Damaged>>() {
            let read = self.cursor.read(queue);
            self.killed.extend(
                read.filter(|damaged| damaged.killed)
                    .map(|damaged| damaged.entity),
            );
        }
        let Some(mut squads) = world.get_resource_mut::<Squads>().map(std::mem::take) else {
            return;
        };
        self.count_losses(world, &mut squads);
        self.gather(world, &mut squads);
        let mut breaks = Vec::new();
        for board in &mut squads.boards {
            let Some(rule) = &board.rule else {
                board.morale = 1.0;
                continue;
            };
            board.morale = (1.0 - rule.loss * board.losses as f32).max(0.0);
            if !board.broken && board.morale < rule.below {
                board.broken = true;
                breaks.push((board.members.clone(), rule.effect.clone()));
            }
        }
        let rethinks = self.tell(world, &mut squads);
        *world.resource_mut::<Squads>() = squads;
        for (members, effect) in breaks {
            for member in members {
                EffectRequest::new(member, effect.clone()).queue(world);
                rethink(world, member);
            }
        }
        for member in rethinks {
            rethink(world, member);
        }
    }

    /// Each board's members that died since its last pass: a lethal hit
    /// about a member it held, or a held member found dead, once each.
    fn count_losses(&self, world: &World, squads: &mut Squads) {
        for board in &mut squads.boards {
            for &member in &board.members {
                if board.fallen.contains(&member) {
                    continue;
                }
                let dead = self.killed.contains(&member)
                    || world.get::<Health>(member).is_some_and(Health::is_dead);
                if dead {
                    board.fallen.push(member);
                    board.losses += 1;
                }
            }
        }
    }

    /// The living members by board, in the kit's order, each board's
    /// settings its first member's; boards with no member dropped.
    fn gather(&mut self, world: &World, squads: &mut Squads) {
        let order = order_of(world);
        self.members.clear();
        self.members.extend(
            world
                .query::<(Entity, &Squad)>()
                .map(|(entity, _)| (order.key(entity), entity)),
        );
        self.members.sort_by_key(|&(key, _)| key);
        for board in &mut squads.boards {
            board.members.clear();
            board.seen = false;
        }
        for &(_, entity) in &self.members {
            if world.get::<Health>(entity).is_some_and(Health::is_dead) {
                continue;
            }
            let squad = world.get::<Squad>(entity).expect("queried");
            let at = if let Some(at) = squads.boards.iter().position(|board| board.id == squad.id) {
                at
            } else {
                squads.boards.push(SquadBoard {
                    id: squad.id.clone(),
                    members: Vec::new(),
                    fallen: Vec::new(),
                    losses: 0,
                    morale: 1.0,
                    broken: false,
                    threat: None,
                    centre: Vec2::ZERO,
                    hostile: None,
                    hostile_stance: Stances::ANY,
                    rule: None,
                    seen: false,
                });
                squads.boards.len() - 1
            };
            let board = &mut squads.boards[at];
            if board.seen {
                let hostile = squad.hostile.as_ref();
                if (
                    board.hostile.as_ref(),
                    board.hostile_stance,
                    board.rule.as_ref(),
                ) != (
                    hostile.map(Who::filter),
                    hostile.map_or(Stances::ANY, Who::stances),
                    squad.morale.as_ref(),
                ) && self.warned.insert(entity)
                {
                    log::warn!(
                        "Squad on {entity:?}: its settings differ from squad `{}`'s first member's; the first's hold",
                        squad.id
                    );
                }
            } else {
                board.seen = true;
                if let Some(hostile) = &squad.hostile {
                    board.hostile = Some(hostile.filter().clone());
                    board.hostile_stance = hostile.stances();
                } else {
                    board.hostile = None;
                    board.hostile_stance = Stances::ANY;
                }
                board.rule.clone_from(&squad.morale);
            }
            board.members.push(entity);
        }
        squads.boards.retain(|board| !board.members.is_empty());
        for board in &mut squads.boards {
            let (sum, count) = board
                .members
                .iter()
                .filter_map(|&member| centre_of(world, member))
                .fold((Vec2::ZERO, 0_u32), |(sum, count), at| {
                    (sum + at, count + 1)
                });
            board.centre = if count == 0 {
                Vec2::ZERO
            } else {
                sum / count as f32
            };
        }
    }

    /// Each board's freshest hostile record among its members (each held
    /// hostile by the member that keeps it), told to every member; the
    /// members of a board whose threat's target is new, to choose again.
    fn tell(&mut self, world: &mut World, squads: &mut Squads) -> Vec<Entity> {
        let mut rethinks = Vec::new();
        for board in &mut squads.boards {
            #[cfg(test)]
            let freshest = if world.has_resource::<TagsOnly>() {
                freshest_by_tags(world, board)
            } else {
                freshest(world, board)
            };
            #[cfg(not(test))]
            let freshest = freshest(world, board);
            let new_target = freshest
                .is_some_and(|threat| board.threat.is_none_or(|old| old.target != threat.target));
            board.threat = freshest;
            let Some(threat) = freshest else {
                continue;
            };
            self.told.clear();
            self.told.extend_from_slice(&board.members);
            for &member in &self.told {
                if let Some(perception) = world.get_mut::<Perception>(member) {
                    perception.remember(threat.target, threat.point, Sense::Told, threat.age);
                }
            }
            if new_target {
                rethinks.extend_from_slice(&board.members);
            }
        }
        rethinks
    }
}

/// Registers the `squad` scene component and its morale's shape, the
/// [`Squads`] resource, the `squad` probe, a restore hook that drops every
/// board, and [`SQUADS`] in the tick phase after `perceive`: each step it
/// counts the members that died, gathers the living by squad, sets each
/// board's morale and breaks it under its line, and tells each board's
/// freshest hostile sighting to its members. It does nothing in a World
/// with no squad member and no board.
#[derive(Debug, Default, Clone, Copy)]
pub struct SquadPlugin;

impl Plugin for SquadPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Squad>(world, "Squad");
        if !world.has_resource::<Squads>() {
            world.insert_resource(Squads::default());
        }
        describe_squads(world);
        world.register_component_with_assets(
            SQUAD,
            check_squad,
            |squad: Squad, _: &SpawnContext<'_>| (squad,),
        );
        register_probe(world);
        save::on_restore(world, RESTORE_HOOK, drop_boards);
        let mut runner = Runner::default();
        schedule.add(
            Phase::Tick.stage(),
            Phase::Tick.join(
                system(SQUADS, move |world: &mut World| runner.run(world))
                    .after_if_present(PERCEIVE),
            ),
        );
    }
}

/// The `squad` probe: a squad's board.
fn register_probe(world: &mut World) {
    if world
        .get_resource::<ScriptHooks>()
        .is_some_and(|hooks| hooks.has_probe(SQUAD))
    {
        return;
    }
    world.add_script_probe(
        SQUAD,
        "Squad `{\"id\": name}`'s board: `{members, losses, morale, broken, threat: [x, y] or null, centre: [x, y]}`; null for none.",
        |world, args| {
            let id = args
                .get("id")
                .and_then(Value::as_str)
                .ok_or("`id` is required")?;
            Ok(world
                .get_resource::<Squads>()
                .and_then(|squads| squads.board(id))
                .map_or(Value::Null, |board| {
                    json!({
                        "members": board.members.len(),
                        "losses": board.losses,
                        "morale": board.morale,
                        "broken": board.broken,
                        "threat": board.threat.map(|threat| [threat.point.x, threat.point.y]),
                        "centre": [board.centre.x, board.centre.y],
                    })
                }))
        },
    );
}

/// The descriptions of `squad` and its morale.
fn describe_squads(world: &mut World) {
    describe_who(world);
    let share = |name: &'static str, what: &'static str| {
        FieldDescription::new(
            name,
            FieldType::F32 {
                min: Bound::Inclusive(0.0),
                max: Bound::Inclusive(1.0),
            },
            what,
        )
    };
    describe(
        world,
        ComponentDescription::new(
            SQUAD,
            "A squad's member: members of one id share a board, its freshest hostile sighting told to each, its morale falling by each death and breaking once under its line.",
        )
        .field(FieldDescription::new(
            "id",
            FieldType::Text,
            "the squad's name, shared across the World",
        ))
        .field(
            FieldDescription::new(
                "hostile",
                FieldType::Shape(WHO_SHAPE),
                "the remembered targets the board tells, by their tags and, when given, the stance toward them of the member that remembers each; every target without one",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "morale",
                FieldType::Shape(SQUAD_MORALE),
                "how deaths break it; it never breaks without one",
            )
            .default("null"),
        )
        .genre(PLATFORMER)
        .genre(TOP_DOWN)
        .genre(SHOOTER)
        .sample(r#"{ "id": "a" }"#)
        .roundtrip(round_trip::<Squad>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            SQUAD_MORALE,
            "A squad's morale: `1 − loss × losses`; strictly under `below` it breaks once, `effect` applied to each living member and each made to choose again.",
        )
        .field(share("loss", "what each member that dies takes from it"))
        .field(share("below", "the line strictly under which it breaks"))
        .field(FieldDescription::new(
            "effect",
            FieldType::Data("effects"),
            "the effect each living member takes at the break",
        ))
        .sample(r#"{ "loss": 0.4, "below": 0.3, "effect": "routed" }"#)
        .roundtrip(round_trip::<Morale>),
    );
}

#[cfg(test)]
#[path = "../tests/squads.rs"]
mod tests;
