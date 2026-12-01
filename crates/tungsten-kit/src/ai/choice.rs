//! `explain` of a choice (redo 8.2's second plan, §2.6, PS-17): a mind's
//! candidates as it scores them, each consideration's reading, the
//! product, the weight with each of its lines and the score, and the
//! winner, printed as the simulation design's §10.3 table.

use std::fmt;

use serde_json::{Value, json};
use tungsten_core::script::ScriptHooks;
use tungsten_core::{Entity, Tag, Time, World};

use super::mind::{
    Candidate, Mind, MindEntry, Scorer, advert_of, candidates, entry_of, objects_in_order, ranked,
};
use super::smart::Reservations;
use crate::foundation::explain::{ExplainRecord, KitExplain, LineOutcome, LineRecord, filter_text};
use crate::foundation::saved::order_of;
use crate::foundation::stats::Modifier;
use crate::foundation::tags::Tags;
use crate::motion::drive::centre_of;
use crate::sim::clock::SimClock;

/// The probe that prints a holder's choice.
pub const EXPLAIN_CHOICE: &str = "explain_choice";

/// One consideration's reading of a candidate in a [`ChoiceRecord`]: its
/// input's raw value, the curve's output and the value compensated for the
/// count that applies, or why it was not read.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ConsiderationRecord {
    /// The input (`benefit`, `distance`, a stat's name).
    pub input: String,
    /// Its raw value, curve output and compensated value; `None` when
    /// skipped.
    pub reading: Option<[f64; 3]>,
    /// Why it was not read: its `with` failed the candidate, or a zero
    /// before it ended the product.
    pub skipped: Option<&'static str>,
}

/// One candidate of a [`ChoiceRecord`]: an advert of an object, its places
/// held and its capacity, the needs it satisfies, each consideration, the
/// product, the weight with each line and the score with the inertia it
/// was given.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct CandidateRecord {
    /// The object.
    pub object: Entity,
    /// The object's name in the listing: its prefab tag, else the entity.
    pub name: String,
    /// The advert's ID.
    pub advert: String,
    /// Its places held by others.
    pub held: usize,
    /// Its capacity.
    pub capacity: u16,
    /// Whether a place is free for the holder.
    pub free: bool,
    /// The needs it satisfies, by name.
    pub satisfies: Vec<(String, f32)>,
    /// Each consideration, in the mind's order.
    pub considerations: Vec<ConsiderationRecord>,
    /// The considerations' product.
    pub product: f64,
    /// The weight read in its context; 0 unread, after a zero product.
    pub weight: f64,
    /// The weight stat's lines as its context's read met them.
    pub lines: Vec<LineRecord>,
    /// The inertia added for the current choice.
    pub inertia: f64,
    /// Weight × product.
    pub score: f64,
}

/// A mind's choice as `explain` lists it (redo 8.2's second plan, PS-17):
/// the holder, its `minds` entry, the game and world times, every
/// candidate scored, the winner, the place it reserved and the draw a tie
/// took. `Display` prints the §10.3 table, a row a candidate with each
/// consideration's output, the product, the weight and the score, and the
/// weight's lines under it.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ChoiceRecord {
    /// The holder.
    pub entity: Entity,
    /// Its `minds` entry.
    pub mind: String,
    /// Game seconds at the choice.
    pub game: f64,
    /// The world time, with a sim clock.
    pub world: Option<u64>,
    /// Every candidate, in the kit's order.
    pub candidates: Vec<CandidateRecord>,
    /// The winner's index among the candidates; `None` when none scored
    /// above 0.
    pub winner: Option<usize>,
    /// The place the winner reserved, a choice `think` made; `None` for
    /// [`explain_choice`]'s, which reserves nothing.
    pub reserved: Option<u16>,
    /// The keyed draw that broke a tie for the lead.
    pub draw: Option<f64>,
}

impl ChoiceRecord {
    /// The winner's record.
    #[must_use]
    pub fn won(&self) -> Option<&CandidateRecord> {
        self.candidates.get(self.winner?)
    }

    /// The candidate of `object`'s advert `advert`.
    #[must_use]
    pub fn candidate(&self, object: Entity, advert: &str) -> Option<&CandidateRecord> {
        self.candidates
            .iter()
            .find(|candidate| candidate.object == object && candidate.advert == advert)
    }
}

/// The record of `holder`'s candidates as `scorer` scored them, `ranking`
/// their order with the draw that broke a tie.
pub(crate) fn record(
    scorer: &Scorer<'_>,
    list: &[Candidate],
    winner: Option<usize>,
    reserved: Option<u16>,
    draw: Option<f64>,
) -> ChoiceRecord {
    let world = scorer.world;
    let entry: &MindEntry = scorer.entry;
    let reservations = world.get_resource::<Reservations>();
    let candidates = list
        .iter()
        .filter_map(|candidate| {
            let advert = advert_of(world, entry, candidate.choice)?;
            let considerations = entry
                .considerations
                .iter()
                .enumerate()
                .map(|(i, consideration)| {
                    let applies = candidate.scored.applies & (1 << i) != 0;
                    let reading = candidate.scored.read[i];
                    let skipped = match (applies, reading) {
                        (false, _) => Some("`with` failed"),
                        (true, None) => Some("after a zero"),
                        (true, Some(_)) => None,
                    };
                    ConsiderationRecord {
                        input: consideration.input.name().to_owned(),
                        reading: reading
                            .map(|reading| [reading.raw, reading.curved, reading.compensated]),
                        skipped,
                    }
                })
                .collect();
            let lines = if candidate.scored.product > 0.0 {
                scorer.weight_lines(advert, candidate.choice.object, candidate.spot)
            } else {
                Vec::new()
            };
            let name = match candidate.choice.square {
                Some(square) => format!("cover {},{}", square.col, square.row),
                None => world.get::<Tag>(candidate.choice.object).map_or_else(
                    || format!("{:?}", candidate.choice.object),
                    |tag| tag.name.clone(),
                ),
            };
            Some(CandidateRecord {
                object: candidate.choice.object,
                name,
                advert: advert.id().to_owned(),
                held: reservations.map_or(0, |reservations| {
                    reservations.count(
                        candidate.choice.object,
                        candidate.choice.advert,
                        Some(scorer.holder),
                    )
                }),
                capacity: advert.capacity(),
                free: candidate.free,
                satisfies: advert
                    .satisfies()
                    .map(|(need, amount)| (need.to_owned(), amount))
                    .collect(),
                considerations,
                product: candidate.scored.product,
                weight: candidate.weight,
                lines,
                inertia: if candidate.current && candidate.score > 0.0 {
                    f64::from(entry.inertia)
                } else {
                    0.0
                },
                score: candidate.score,
            })
        })
        .collect();
    let mind = world
        .get::<Mind>(scorer.holder)
        .map_or_else(String::new, |mind| mind.mind().to_owned());
    ChoiceRecord {
        entity: scorer.holder,
        mind,
        game: world.get_resource::<Time>().map_or(0.0, Time::elapsed),
        world: world.get_resource::<SimClock>().map(SimClock::now),
        candidates,
        winner,
        reserved,
        draw,
    }
}

/// Keeps `record` in the World's [`KitExplain`], when it holds one.
pub(crate) fn keep(world: &World, record: &ChoiceRecord) {
    if let Some(explain) = world.get_resource::<KitExplain>() {
        explain.push(ExplainRecord::Choice(record.clone()));
    }
}

/// `entity`'s mind's choice as it would make it now (redo 8.2's second
/// plan, PS-17): every candidate within its search scored, the winner the
/// first by score with the current choice's inertia added whose place is
/// free; nothing reserved, started or drawn from a stream. `None` without
/// a mind, its entry or a centre. A World that holds [`KitExplain`] keeps
/// the record.
#[must_use]
pub fn explain_choice(world: &World, entity: Entity) -> Option<ChoiceRecord> {
    let mind = world.get::<Mind>(entity)?;
    let entry = entry_of(world, mind)?;
    let centre = centre_of(world, entity)?;
    let scorer = Scorer::new(world, entity, mind, entry, centre)?;
    let mut objects = Vec::new();
    objects_in_order(world, &mut objects);
    let current = mind
        .run
        .choice
        .filter(|_| mind.run.behaviour.is_some() && !mind.run.released);
    let mut list = Vec::new();
    candidates(&scorer, &objects, current, &mind.run.failed, &mut list);
    let key = order_of(world).key(entity).1;
    let mut order = Vec::new();
    let draw = ranked(
        world,
        &list,
        entry.inertia,
        key,
        mind.run.choices,
        &mut order,
    )
    .and_then(|(_, draw)| draw);
    let winner = order
        .iter()
        .take_while(|(_, score)| *score > 0.0)
        .find(|&&(at, _)| list[at].current || list[at].free)
        .map(|&(at, _)| at);
    let record = record(&scorer, &list, winner, None, draw);
    keep(world, &record);
    Some(record)
}

/// The world time as `explain` writes it: `day 1 19:10`.
fn world_text(at: Option<u64>) -> String {
    at.map_or_else(|| "no clock".to_owned(), crate::sim::explain::clock_text)
}

impl fmt::Display for ChoiceRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "choice of {:?} by `{}` at {}, game {:.2} s",
            self.entity,
            self.mind,
            world_text(self.world),
            self.game
        )?;
        let inputs: Vec<&str> = self
            .candidates
            .first()
            .map(|first| {
                first
                    .considerations
                    .iter()
                    .map(|consideration| consideration.input.as_str())
                    .collect()
            })
            .unwrap_or_default();
        write!(f, "  {:<28} {:<34}", "candidate", "satisfies")?;
        for input in &inputs {
            write!(f, " {input:>9}")?;
        }
        writeln!(f, " {:>8} {:>7} {:>8}", "product", "weight", "score")?;
        for (at, candidate) in self.candidates.iter().enumerate() {
            let places = format!(
                "{} {} {}/{}",
                candidate.name, candidate.advert, candidate.held, candidate.capacity
            );
            let satisfies: Vec<String> = candidate
                .satisfies
                .iter()
                .map(|(need, amount)| format!("{need} {amount:.2}"))
                .collect();
            write!(f, "  {places:<28} {:<34}", satisfies.join(", "))?;
            for consideration in &candidate.considerations {
                match consideration.reading {
                    Some([_, curved, _]) => write!(f, " {curved:>9.4}")?,
                    None => write!(f, " {:>9}", "-")?,
                }
            }
            let mark = if self.winner == Some(at) {
                "  winner"
            } else {
                ""
            };
            let inertia = if candidate.inertia > 0.0 {
                format!(" (+{:.2} inertia)", candidate.inertia)
            } else {
                String::new()
            };
            writeln!(
                f,
                " {:>8.4} {:>7.4} {:>8.4}{inertia}{mark}",
                candidate.product, candidate.weight, candidate.score
            )?;
            for line in &candidate.lines {
                write_weight_line(f, line)?;
            }
        }
        match self.won() {
            Some(winner) => {
                write!(f, "  winner {} {}", winner.name, winner.advert)?;
                if let Some(place) = self.reserved {
                    write!(f, ", place {} of {}", place + 1, winner.capacity)?;
                }
                if let Some(draw) = self.draw {
                    write!(f, ", a tie drawn at {draw:.4}")?;
                }
                writeln!(f)
            }
            None => writeln!(f, "  no candidate above 0: it stands"),
        }
    }
}

/// A weight line as the choice's listing writes it: `weight
/// trait:claustrophobic  mul 0.40  with space.enclosed  applied`.
fn write_weight_line(f: &mut fmt::Formatter<'_>, line: &LineRecord) -> fmt::Result {
    let (kind, value) = match line.modifier {
        Modifier::Add(v) => ("add", v),
        Modifier::Pct(v) => ("pct", v),
        Modifier::Mul(v) => ("mul", v),
        Modifier::Override(v) => ("set", v),
    };
    let outcome = match &line.outcome {
        LineOutcome::Applied | LineOutcome::ThroughHistory => "applied".to_owned(),
        LineOutcome::Deferred => "deferred".to_owned(),
        LineOutcome::Skipped(why) => format!("skipped: {why}"),
    };
    let filters = filter_text(&line.scope);
    if filters.is_empty() {
        writeln!(
            f,
            "    weight  {}  {kind} {value:.2}  {outcome}",
            line.source
        )
    } else {
        writeln!(
            f,
            "    weight  {}  {kind} {value:.2}  {filters}  {outcome}",
            line.source
        )
    }
}

/// Registers the `explain_choice` probe, once.
pub(crate) fn register_probe(world: &mut World) {
    if world
        .get_resource::<ScriptHooks>()
        .is_some_and(|hooks| hooks.has_probe(EXPLAIN_CHOICE))
    {
        return;
    }
    world.add_script_probe(
        EXPLAIN_CHOICE,
        "A holder's choice now: `{\"entity\": slot or tag}`, the record's text; null without a mind.",
        |world, args| {
            let entity = holder_arg(world, args)?;
            Ok(explain_choice(world, entity).map_or(Value::Null, |record| json!(record.to_string())))
        },
    );
}

/// The probe's holder: a slot number among the minds, or the first by
/// entity of those holding a tag.
fn holder_arg(world: &World, args: &Value) -> Result<Entity, String> {
    let named = &args["entity"];
    if let Some(slot) = named.as_u64() {
        return world
            .query::<(Entity, &Mind)>()
            .map(|(entity, _)| entity)
            .find(|entity| u64::from(entity.id()) == slot)
            .ok_or_else(|| format!("no mind in slot {slot}"));
    }
    if let Some(tag) = named.as_str() {
        return world
            .query::<(Entity, &Tags, &Mind)>()
            .filter(|(_, tags, _)| tags.has(tag))
            .map(|(entity, ..)| entity)
            .min_by_key(|entity| entity.id())
            .ok_or_else(|| format!("no mind holds `{tag}`"));
    }
    Err("`entity`: a slot number or a tag".to_owned())
}

#[cfg(test)]
#[path = "../tests/choice.rs"]
mod tests;
