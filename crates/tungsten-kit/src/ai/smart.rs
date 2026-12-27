//! Smart objects (redo 8.2's second plan, §2.3, PS-14): what an object
//! offers, as adverts that name the needs a use satisfies, the behaviour
//! that runs it and how many may use it at once, and the reservations that
//! hold those places, a player's use among them: a press's or
//! [`use_advert`]'s, run as a mind's is and ended with its place.

use std::collections::BTreeMap;

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::save;
use tungsten_core::{
    DataRef, DataRegistry, Entity, EventCursor, EventQueue, Inspectable, MissingAsset, Plugin,
    Schedule, SpawnContext, World, system,
};

use super::behaviour::Behaviour;
use super::cover::Square;
use super::meetings::{self, Meet, Meeting};
use super::mind::Mind;

use crate::damage::effects::{Effect, Effects, end_effect_serial_quietly};
use crate::damage::health::Health;
use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, RPG, SHOOTER, SIM,
    TOP_DOWN, describe, describe_shape, round_trip,
};
use crate::foundation::fast_hash::FastMap;
use crate::foundation::inspect::register_rows;
use crate::foundation::lines::Line;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::stats::{
    Dynamic, Modifier, StatLine, Stats, bounds_of, check_stat, declaration, valid_stat,
};
use crate::foundation::tags::check_declared;
use crate::lifecycle::ended::{Despawning, ending};
use crate::motion::drive::centre_of;
use crate::motion::slide::step_dt;
use crate::overlap::interact::{INTERACT, Interacted, Interactor};
use crate::sim::spaces::space_centre;
use crate::story::condition::{Condition, describe_conditions};

/// [`SmartObjectsPlugin`]'s system, in the intent phase after `interact`.
pub const SMART_OBJECTS: &str = "smart_objects";

/// The scene component.
const SMART_OBJECT: &str = "smart_object";
/// The shape an advert takes.
const ADVERT_SHAPE: &str = "advert";
/// The shape an advert's stock takes.
const STOCK_SHAPE: &str = "advert_stock";
/// The shape an advert's work takes.
const WORK_SHAPE: &str = "advert_work";
/// The start of a work line's source, its use's serial after it.
const WORK_SOURCE: &str = "work:";
/// The restore hook's name.
const RESTORE_HOOK: &str = "kit.smart_objects";

/// The most adverts an object holds.
const MOST_ADVERTS: usize = 16;
/// The most places an advert holds.
const MOST_PLACES: u32 = 64;

/// One use an object offers (redo 8.2): its `id`, unique on the object;
/// its declared `tags` (`activity.<name>` names the schedule activity it
/// serves); the need stats it `satisfies`, each by an amount in `[0, 1]`;
/// the `behaviour` that runs it; how many may hold it at once
/// (`capacity`, 1 to 64); how long a use lasts in world `hours`; a `when`
/// that must hold, the object the subject and the would-be user the
/// other; and where each place stands, one `spot` off the object's anchor
/// that every place shares, or a list, one a place. A use may also put a
/// status on its user while it holds the place (`using`, an advert with
/// hours) and draw a stock of its object (`stock`; redo 8.9's second
/// part, §2.3).
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_kit::Advert;
///
/// let ring = Advert::new("warm", "warm")
///     .with_tags(["advert.warm"])
///     .satisfying("warmth", 0.6)
///     .with_capacity(2)
///     .with_spots([Vec2::new(-16.0, 0.0), Vec2::new(16.0, 0.0)]);
/// assert_eq!((ring.id(), ring.capacity()), ("warm", 2));
/// assert_eq!(ring.spot(1), Vec2::new(16.0, 0.0));
/// assert_eq!(ring.satisfies().collect::<Vec<_>>(), [("warmth", 0.6)]);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "AdvertDef", into = "AdvertDef")]
pub struct Advert {
    id: String,
    tags: Vec<String>,
    /// By need name.
    satisfies: Vec<(String, f32)>,
    behaviour: String,
    capacity: u16,
    hours: f32,
    when: Option<Condition>,
    /// One offset every place shares, or one a place.
    spots: Vec<Vec2>,
    /// Whether the spots were written as a list.
    listed: bool,
    /// A meeting with the character carrying it.
    meet: Option<Meet>,
    /// What a use holds and draws, boxed: most adverts hold none.
    uses: Option<Box<Uses>>,
}

/// What a use holds and draws (redo 8.9's second part): the status its
/// user holds while it holds the place, the stock it draws and the work it
/// does.
#[derive(Debug, Clone, PartialEq, Default)]
struct Uses {
    using: Option<DataRef<Effect>>,
    stock: Option<Stock>,
    work: Option<Work>,
}

/// The stock a use draws (redo 8.9's second part, §2.3): `per` of its
/// object's stat `stat` a use, 1 by default. An object whose stat less
/// `per` would fall under its minimum offers no free place, so an empty
/// larder is never chosen, and a use that finds it so fails.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Advert, Stock};
///
/// let eat = Advert::new("eat", "eat").with_hours(0.5).with_stock(Stock::new("meals", 1.0));
/// assert_eq!(eat.stock().map(|stock| (stock.stat(), stock.per())), Some(("meals", 1.0)));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "StockDef", into = "StockDef")]
pub struct Stock {
    stat: String,
    per: f32,
}

impl Stock {
    /// `per` of `stat` a use.
    ///
    /// # Panics
    ///
    /// When `stat` is not a stat name or `per` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn new(stat: impl Into<String>, per: f32) -> Self {
        let def = StockDef {
            stat: stat.into(),
            per,
        };
        match Self::try_from(def) {
            Ok(stock) => stock,
            Err(e) => panic!("Stock::new: {e}"),
        }
    }

    /// The object's stat it draws.
    #[must_use]
    pub fn stat(&self) -> &str {
        &self.stat
    }

    /// How much a use draws.
    #[must_use]
    pub fn per(&self) -> f32 {
        self.per
    }
}

/// A stock as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StockDef {
    stat: String,
    #[serde(default = "one_unit")]
    per: f32,
}

fn one_unit() -> f32 {
    1.0
}

impl TryFrom<StockDef> for Stock {
    type Error = String;

    fn try_from(def: StockDef) -> Result<Self, Self::Error> {
        if !valid_stat(&def.stat) {
            return Err(format!(
                "stat: `{}` is not a stat name (`[a-z][a-z0-9_]*`)",
                def.stat
            ));
        }
        if !(def.per.is_finite() && def.per > 0.0) {
            return Err(format!("per: must be finite and > 0 (got {})", def.per));
        }
        Ok(Self {
            stat: def.stat,
            per: def.per,
        })
    }
}

impl From<Stock> for StockDef {
    fn from(stock: Stock) -> Self {
        Self {
            stat: stock.stat,
            per: stock.per,
        }
    }
}

/// The work a use does (redo 8.9's second part, §2.6): while its behaviour
/// holds the place, a line adding `rate` times its user's `skill` stat, as
/// the use began, to the rate of its object's dynamic stat `stat` (added
/// at 0 to an object that lacks it), a line for each use (skill 1 for a
/// user without the stat, or with no `skill` named, and 0 below 0). Its
/// behaviour's end, its `release`, its user's next work and a restore
/// remove the line, so two users add two lines and a loaded object's stat
/// stands still until a user comes back. The load checks that `stat` is
/// declared with a `rate`, and the skill.
///
/// Data form: `{ "stat": "progress", "skill": "building", "rate": 0.25 }`,
/// `rate` 1 a world hour by default.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Advert, Work};
///
/// let build = Advert::new("build", "build")
///     .with_work(Work::new("progress", 0.25).with_skill("building"));
/// let work = build.work().unwrap();
/// assert_eq!((work.stat(), work.skill(), work.rate()), ("progress", Some("building"), 0.25));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "WorkDef", into = "WorkDef")]
pub struct Work {
    stat: String,
    skill: Option<String>,
    rate: f32,
}

impl Work {
    /// Work on `stat` at `rate` a world hour, at skill 1.
    ///
    /// # Panics
    ///
    /// When `stat` is not a stat name or `rate` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn new(stat: impl Into<String>, rate: f32) -> Self {
        let def = WorkDef {
            stat: stat.into(),
            skill: None,
            rate,
        };
        match Self::try_from(def) {
            Ok(work) => work,
            Err(e) => panic!("Work::new: {e}"),
        }
    }

    /// The work, scaled by its user's stat `skill`.
    ///
    /// # Panics
    ///
    /// When `skill` is not a stat name.
    #[must_use]
    #[track_caller]
    pub fn with_skill(mut self, skill: impl Into<String>) -> Self {
        let skill = skill.into();
        assert!(
            valid_stat(&skill),
            "Work::with_skill: `{skill}` is not a stat name (`[a-z][a-z0-9_]*`)"
        );
        self.skill = Some(skill);
        self
    }

    /// The object's dynamic stat whose rate it adds to.
    #[must_use]
    pub fn stat(&self) -> &str {
        &self.stat
    }

    /// The user's stat it scales by, if any.
    #[must_use]
    pub fn skill(&self) -> Option<&str> {
        self.skill.as_deref()
    }

    /// How much it adds a world hour at skill 1.
    #[must_use]
    pub fn rate(&self) -> f32 {
        self.rate
    }
}

/// A work as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WorkDef {
    stat: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    skill: Option<String>,
    #[serde(default = "one_unit")]
    rate: f32,
}

impl TryFrom<WorkDef> for Work {
    type Error = String;

    fn try_from(def: WorkDef) -> Result<Self, Self::Error> {
        for (field, name) in [("stat", Some(&def.stat)), ("skill", def.skill.as_ref())] {
            if let Some(name) = name
                && !valid_stat(name)
            {
                return Err(format!(
                    "{field}: `{name}` is not a stat name (`[a-z][a-z0-9_]*`)"
                ));
            }
        }
        if !(def.rate.is_finite() && def.rate > 0.0) {
            return Err(format!("rate: must be finite and > 0 (got {})", def.rate));
        }
        Ok(Self {
            stat: def.stat,
            skill: def.skill,
            rate: def.rate,
        })
    }
}

impl From<Work> for WorkDef {
    fn from(work: Work) -> Self {
        Self {
            stat: work.stat,
            skill: work.skill,
            rate: work.rate,
        }
    }
}

impl Advert {
    /// An advert `id` run by behaviour `behaviour`: no tags, satisfying
    /// nothing, one place at the anchor, a use of no hours, no condition.
    #[must_use]
    pub fn new(id: impl Into<String>, behaviour: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            tags: Vec::new(),
            satisfies: Vec::new(),
            behaviour: behaviour.into(),
            capacity: 1,
            hours: 0.0,
            when: None,
            spots: vec![Vec2::ZERO],
            listed: false,
            meet: None,
            uses: None,
        }
    }

    /// The advert, its user holding status `effect` while it holds the
    /// place (redo 8.9's second part): applied when its behaviour's `use`
    /// step completes, ended by its `release`, its behaviour's end or a
    /// restore, and a sim status at the advert's hours at the latest; for
    /// a player's use (a press, [`use_advert`]), applied as it begins and
    /// ended with its place. An object refuses it on an advert of no
    /// hours.
    #[must_use]
    pub fn with_using(mut self, effect: DataRef<Effect>) -> Self {
        self.uses.get_or_insert_with(Box::default).using = Some(effect);
        self
    }

    /// The advert, each use drawing `stock` from its object.
    #[must_use]
    pub fn with_stock(mut self, stock: Stock) -> Self {
        self.uses.get_or_insert_with(Box::default).stock = Some(stock);
        self
    }

    /// The advert, each use doing `work` on its object while its behaviour,
    /// or a player's use, holds the place (redo 8.9's second part, §2.6).
    #[must_use]
    pub fn with_work(mut self, work: Work) -> Self {
        self.uses.get_or_insert_with(Box::default).work = Some(work);
        self
    }

    /// The advert, carrying these tags.
    #[must_use]
    pub fn with_tags<I, S>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.tags = tags.into_iter().map(Into::into).collect();
        self
    }

    /// The advert, satisfying need `need` by `amount`.
    ///
    /// # Panics
    ///
    /// When `amount` is outside `[0, 1]`.
    #[must_use]
    #[track_caller]
    pub fn satisfying(mut self, need: impl Into<String>, amount: f32) -> Self {
        assert!(
            (0.0..=1.0).contains(&amount),
            "Advert::satisfying: {amount} is outside 0 to 1"
        );
        let need = need.into();
        match self.satisfies.binary_search_by(|(name, _)| name.cmp(&need)) {
            Ok(at) => self.satisfies[at].1 = amount,
            Err(at) => self.satisfies.insert(at, (need, amount)),
        }
        self
    }

    /// The advert, holding `capacity` places.
    ///
    /// # Panics
    ///
    /// When `capacity` is outside 1 to 64, above the count of a spot list,
    /// or above 1 on a meeting.
    #[must_use]
    #[track_caller]
    pub fn with_capacity(mut self, capacity: u16) -> Self {
        assert!(
            (1..=MOST_PLACES).contains(&u32::from(capacity)),
            "Advert::with_capacity: {capacity} is outside 1 to {MOST_PLACES}"
        );
        assert!(
            self.meet.is_none() || capacity == 1,
            "Advert::with_capacity: a meeting holds one place"
        );
        assert!(
            !self.listed || usize::from(capacity) <= self.spots.len(),
            "Advert::with_capacity: {capacity} places past {} spots",
            self.spots.len()
        );
        self.capacity = capacity;
        self
    }

    /// The advert, a use lasting `hours` of world time.
    ///
    /// # Panics
    ///
    /// When `hours` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_hours(mut self, hours: f32) -> Self {
        assert!(
            hours.is_finite() && hours >= 0.0,
            "Advert::with_hours: {hours} is not finite and at least 0"
        );
        self.hours = hours;
        self
    }

    /// The advert, offered only while `when` holds.
    #[must_use]
    pub fn with_when(mut self, when: Condition) -> Self {
        self.when = Some(when);
        self
    }

    /// The advert, every place standing at `offset` off the anchor.
    ///
    /// # Panics
    ///
    /// On a meeting, whose place stands off its user.
    #[must_use]
    #[track_caller]
    pub fn with_spot(mut self, offset: Vec2) -> Self {
        assert!(
            self.meet.is_none(),
            "Advert::with_spot: a meeting names no spot"
        );
        self.spots = vec![offset];
        self.listed = false;
        self
    }

    /// The advert, each place standing at its own offset off the anchor,
    /// its capacity at most their count.
    ///
    /// # Panics
    ///
    /// When `offsets` is empty or shorter than the capacity, or on a
    /// meeting.
    #[must_use]
    #[track_caller]
    pub fn with_spots(mut self, offsets: impl IntoIterator<Item = Vec2>) -> Self {
        assert!(
            self.meet.is_none(),
            "Advert::with_spots: a meeting names no spot"
        );
        self.spots = offsets.into_iter().collect();
        assert!(
            !self.spots.is_empty() && usize::from(self.capacity) <= self.spots.len(),
            "Advert::with_spots: {} spots for {} places",
            self.spots.len(),
            self.capacity
        );
        self.listed = true;
        self
    }

    /// The advert, a meeting with the character carrying it (redo 8.14's
    /// second plan, §2.5): its one place stands `meet.distance()` from that
    /// host on the line to its user, and the user's `meet` step starts it.
    ///
    /// # Panics
    ///
    /// When it holds more than one place or names a spot.
    #[must_use]
    #[track_caller]
    pub fn with_meet(mut self, meet: Meet) -> Self {
        assert!(
            self.capacity == 1 && !self.listed && self.spots[0] == Vec2::ZERO,
            "Advert::with_meet: a meeting holds one place and names no spot"
        );
        self.meet = Some(meet);
        self
    }

    /// Its ID, unique on its object.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Its tags.
    #[must_use]
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Whether it carries tag `tag`.
    #[must_use]
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|held| held == tag)
    }

    /// The needs it satisfies and by how much, by name.
    pub fn satisfies(&self) -> impl Iterator<Item = (&str, f32)> {
        self.satisfies
            .iter()
            .map(|(need, amount)| (need.as_str(), *amount))
    }

    /// The behaviour that runs a use.
    #[must_use]
    pub fn behaviour(&self) -> &str {
        &self.behaviour
    }

    /// How many may hold it at once.
    #[must_use]
    pub fn capacity(&self) -> u16 {
        self.capacity
    }

    /// A use's length in world hours.
    #[must_use]
    pub fn hours(&self) -> f32 {
        self.hours
    }

    /// The condition it is offered under.
    #[must_use]
    pub fn when(&self) -> Option<&Condition> {
        self.when.as_ref()
    }

    /// Its `meet` block, on a meeting with the character carrying it.
    #[must_use]
    pub fn meet(&self) -> Option<&Meet> {
        self.meet.as_ref()
    }

    /// The status its user holds while it holds the place.
    #[must_use]
    pub fn using(&self) -> Option<&DataRef<Effect>> {
        self.uses.as_ref().and_then(|uses| uses.using.as_ref())
    }

    /// The stock a use draws from its object.
    #[must_use]
    pub fn stock(&self) -> Option<&Stock> {
        self.uses.as_ref().and_then(|uses| uses.stock.as_ref())
    }

    /// The work a use does on its object.
    #[must_use]
    pub fn work(&self) -> Option<&Work> {
        self.uses.as_ref().and_then(|uses| uses.work.as_ref())
    }

    /// Place `place`'s offset off the object's anchor; a meeting's place
    /// stands off its user ([`Meet`]).
    #[must_use]
    pub fn spot(&self, place: u16) -> Vec2 {
        if self.listed {
            self.spots
                .get(usize::from(place))
                .copied()
                .unwrap_or(Vec2::ZERO)
        } else {
            self.spots[0]
        }
    }

    /// Whether its `when` holds for `user` on `object`.
    pub(crate) fn offered(&self, world: &World, object: Entity, user: Entity) -> bool {
        self.when
            .as_ref()
            .is_none_or(|when| when.holds(world, Some(object), Some(user)))
    }
}

/// An advert as its data form writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AdvertDef {
    id: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    satisfies: BTreeMap<String, f32>,
    behaviour: String,
    #[serde(default = "one_place")]
    capacity: u32,
    #[serde(default)]
    hours: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    when: Option<Condition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    meet: Option<Meet>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    spot: Option<SpotDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    using: Option<DataRef<Effect>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stock: Option<Stock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    work: Option<Work>,
}

fn one_place() -> u32 {
    1
}

/// An advert's `spot`: one offset, or a list of them.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum SpotDef {
    One([f32; 2]),
    Many(Vec<[f32; 2]>),
}

impl Default for SpotDef {
    fn default() -> Self {
        SpotDef::One([0.0, 0.0])
    }
}

impl TryFrom<AdvertDef> for Advert {
    type Error = String;

    fn try_from(def: AdvertDef) -> Result<Self, Self::Error> {
        if def.id.is_empty() {
            return Err("id: an advert's name".into());
        }
        if def.behaviour.is_empty() {
            return Err(format!("{}: behaviour: a behaviour's name", def.id));
        }
        if !(1..=MOST_PLACES).contains(&def.capacity) {
            return Err(format!(
                "{}: capacity: {} is outside 1 to {MOST_PLACES}",
                def.id, def.capacity
            ));
        }
        if !(def.hours.is_finite() && def.hours >= 0.0) {
            return Err(format!(
                "{}: hours: {} is not finite and at least 0",
                def.id, def.hours
            ));
        }
        if let Some((need, amount)) = def
            .satisfies
            .iter()
            .find(|(need, amount)| need.is_empty() || !(0.0..=1.0).contains(*amount))
        {
            return Err(format!(
                "{}: satisfies: `{need}` by {amount}: a need's name, by 0 to 1",
                def.id
            ));
        }
        if def.meet.is_some() && def.capacity != 1 {
            return Err(format!(
                "{}: meet: a meeting holds one place, not {}",
                def.id, def.capacity
            ));
        }
        if def.meet.is_some() && def.spot.is_some() {
            return Err(format!(
                "{}: meet: a meeting names no spot, its place stands off its user",
                def.id
            ));
        }
        if def.using.is_some() && def.hours <= 0.0 {
            return Err(format!(
                "{}: using: a status held while used lasts the advert's hours; give it hours",
                def.id
            ));
        }
        let (spots, listed) = match def.spot.unwrap_or_default() {
            SpotDef::One(offset) => (vec![Vec2::from(offset)], false),
            SpotDef::Many(offsets) => (offsets.into_iter().map(Vec2::from).collect(), true),
        };
        if spots.iter().any(|spot| !spot.is_finite()) {
            return Err(format!("{}: spot: not finite", def.id));
        }
        if listed && (spots.is_empty() || spots.len() < def.capacity as usize) {
            return Err(format!(
                "{}: spot: {} spots for {} places",
                def.id,
                spots.len(),
                def.capacity
            ));
        }
        Ok(Self {
            id: def.id,
            tags: def.tags,
            satisfies: def.satisfies.into_iter().collect(),
            behaviour: def.behaviour,
            capacity: u16::try_from(def.capacity).expect("checked"),
            hours: def.hours,
            when: def.when,
            spots,
            listed,
            meet: def.meet,
            uses: (def.using.is_some() || def.stock.is_some() || def.work.is_some()).then(|| {
                Box::new(Uses {
                    using: def.using,
                    stock: def.stock,
                    work: def.work,
                })
            }),
        })
    }
}

impl From<Advert> for AdvertDef {
    fn from(advert: Advert) -> Self {
        let spot = if advert.meet.is_some() {
            None
        } else if advert.listed {
            Some(SpotDef::Many(
                advert.spots.iter().map(Vec2::to_array).collect(),
            ))
        } else {
            Some(SpotDef::One(advert.spots[0].to_array()))
        };
        Self {
            id: advert.id,
            tags: advert.tags,
            satisfies: advert.satisfies.into_iter().collect(),
            behaviour: advert.behaviour,
            capacity: u32::from(advert.capacity),
            hours: advert.hours,
            when: advert.when,
            meet: advert.meet,
            spot,
            using: advert.uses.as_ref().and_then(|uses| uses.using.clone()),
            stock: advert.uses.as_ref().and_then(|uses| uses.stock.clone()),
            work: advert.uses.and_then(|uses| uses.work),
        }
    }
}

/// What an object offers (redo 8.2's second plan, PS-14): one to sixteen
/// [`Advert`]s, each a use with the places it holds, anchored at the
/// object's centre ([`centre_of`]) or, for a space with none, its shape's
/// centre; an object with no anchor offers nothing. A mind
/// [`reserve`]s a place before its behaviour starts; a player's press on
/// an interactable holding one reserves the first advert with room and
/// stock while the player's focus stays on it and runs it as a mind's use
/// does, as [`use_advert`] runs the one it names, and a full object
/// refuses no press.
///
/// Scene name `smart_object`: `{ "adverts": [{ "id": "rest", "behaviour":
/// "rest", "tags": ["advert.rest"], "satisfies": { "rest": 0.8 },
/// "capacity": 1, "hours": 1, "when": { "flag": "open" }, "spot": [0, 8] }] }`;
/// the load checks the tags and the conditions' names.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Advert, SmartObject};
///
/// let bench = SmartObject::new([Advert::new("rest", "rest").with_capacity(2)]);
/// assert_eq!(bench.advert("rest").map(Advert::capacity), Some(2));
/// assert!(bench.advert("sit").is_none());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SmartObjectDef", into = "SmartObjectDef")]
pub struct SmartObject {
    adverts: Vec<Advert>,
}

impl SmartObject {
    /// An object offering `adverts`.
    ///
    /// # Panics
    ///
    /// When `adverts` holds none, more than sixteen, two of one ID, or one
    /// with a `using` and no hours.
    #[must_use]
    #[track_caller]
    pub fn new(adverts: impl IntoIterator<Item = Advert>) -> Self {
        let adverts: Vec<Advert> = adverts.into_iter().collect();
        if let Err(e) = check_adverts(&adverts) {
            panic!("SmartObject::new: {e}");
        }
        Self { adverts }
    }

    /// Its adverts, in order.
    #[must_use]
    pub fn adverts(&self) -> &[Advert] {
        &self.adverts
    }

    /// Its advert `id`.
    #[must_use]
    pub fn advert(&self, id: &str) -> Option<&Advert> {
        self.adverts.iter().find(|advert| advert.id == id)
    }

    /// The index of its advert `id`.
    pub(crate) fn index_of(&self, id: &str) -> Option<usize> {
        self.adverts.iter().position(|advert| advert.id == id)
    }
}

/// One to sixteen adverts, no two of one ID.
fn check_adverts(adverts: &[Advert]) -> Result<(), String> {
    if adverts.is_empty() || adverts.len() > MOST_ADVERTS {
        return Err(format!(
            "adverts: {} adverts, 1 to {MOST_ADVERTS}",
            adverts.len()
        ));
    }
    for (at, advert) in adverts.iter().enumerate() {
        if adverts[..at].iter().any(|before| before.id == advert.id) {
            return Err(format!("adverts: `{}` twice", advert.id));
        }
        if advert.using().is_some() && advert.hours <= 0.0 {
            return Err(format!(
                "adverts: `{}`'s `using` lasts the advert's hours; give it hours",
                advert.id
            ));
        }
    }
    Ok(())
}

/// `components.smart_object` as a scene writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SmartObjectDef {
    adverts: Vec<Advert>,
}

impl TryFrom<SmartObjectDef> for SmartObject {
    type Error = String;

    fn try_from(def: SmartObjectDef) -> Result<Self, Self::Error> {
        check_adverts(&def.adverts)?;
        Ok(Self {
            adverts: def.adverts,
        })
    }
}

impl From<SmartObject> for SmartObjectDef {
    fn from(object: SmartObject) -> Self {
        Self {
            adverts: object.adverts,
        }
    }
}

impl Inspectable for SmartObject {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let adverts: Vec<String> = self
            .adverts
            .iter()
            .map(|advert| format!("{} x{}", advert.id, advert.capacity))
            .collect();
        vec![("adverts", adverts.join(", "))]
    }
}

/// Checks an object's tags and conditions against the declared names.
fn check_object(object: &SmartObject, world: &World) -> Result<(), MissingAsset> {
    for (at, advert) in object.adverts.iter().enumerate() {
        for tag in &advert.tags {
            check_declared(world, &format!("adverts[{at}].tags"), tag)?;
        }
        if let Some(when) = &advert.when {
            when.check(world, &format!("adverts[{at}].when"))?;
        }
        if let Some(using) = advert.using() {
            using.check(world, &format!("adverts[{at}].using"))?;
        }
        if let Some(work) = advert.work() {
            if rate_stat_of(world, &work.stat).is_none() {
                return Err(MissingAsset::new(
                    format!("adverts[{at}].work.stat"),
                    "stat with a `rate`",
                    work.stat.as_str(),
                ));
            }
            if let Some(skill) = &work.skill {
                check_stat(world, &format!("adverts[{at}].work.skill"), skill)?;
            }
        }
        // Each behaviour named, once the minds' kinds are registered.
        if let Some(data) = world.get_resource::<DataRegistry>()
            && data.contains_kind("behaviours")
            && data.get::<Behaviour>(&advert.behaviour).is_none()
        {
            return Err(MissingAsset::new(
                format!("adverts[{at}].behaviour"),
                "behaviours entry",
                advert.behaviour.as_str(),
            ));
        }
        if let Some(meet) = &advert.meet
            && let Some(data) = world.get_resource::<DataRegistry>()
            && data.contains_kind("behaviours")
            && data.get::<Behaviour>(meet.host()).is_none()
        {
            return Err(MissingAsset::new(
                format!("adverts[{at}].meet.host"),
                "behaviours entry",
                meet.host(),
            ));
        }
    }
    Ok(())
}

/// A held place (redo 8.2): the object, the advert's ID, the place and
/// where it stands in world pixels, as [`reservation_of`] reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Reservation {
    object: Entity,
    advert: String,
    place: u16,
    spot: Vec2,
}

impl Reservation {
    /// The object whose advert it holds.
    #[must_use]
    pub fn object(&self) -> Entity {
        self.object
    }

    /// The advert's ID.
    #[must_use]
    pub fn advert(&self) -> &str {
        &self.advert
    }

    /// The place, from 0.
    #[must_use]
    pub fn place(&self) -> u16 {
        self.place
    }

    /// Where the place stands, in world pixels.
    #[must_use]
    pub fn spot(&self) -> Vec2 {
        self.spot
    }
}

/// The advert index a cover point's place holds (redo 8.2's second plan,
/// §2.7): its object is the grid's placement, its square the footprint.
pub(crate) const COVER: u16 = u16::MAX;

/// One held place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Held {
    pub(crate) holder: Entity,
    /// The advert's object, or a cover point's placement.
    pub(crate) object: Entity,
    /// The advert's index on its object; [`COVER`] for a cover point.
    pub(crate) advert: u16,
    pub(crate) place: u16,
    /// A press's place, held while its interactor's focus stays.
    pub(crate) by_use: bool,
    /// A cover point's square and spot.
    pub(crate) cover: Option<(Square, Vec2)>,
}

/// Who holds which places (redo 8.2's second plan), a World resource
/// [`SmartObjectsPlugin`] inserts: each holder holds at most one place, and
/// each place one holder; and the meetings on character adverts (redo
/// 8.14's second plan, §2.5), each character in one at most, as host or
/// user. A player's use, a press's or [`use_advert`]'s, is its place's: it
/// ends when the place goes, however it goes. Not saved: a restore drops
/// every place and meeting and ends every use, and the holders choose
/// again.
#[derive(Debug, Default)]
pub struct Reservations {
    /// The places held, in the order held.
    held: Vec<Held>,
    /// `held` by holder and by advert, kept in step with it.
    index: PlaceIndex,
    /// Agreed or started, each kept while its user holds its place.
    pub(crate) meetings: Vec<Meeting>,
    /// The players' uses that run, one a holder at most, apart from `held`,
    /// whose entries stay a mind's size: empty unless a player uses.
    uses: Vec<PlayerUse>,
    /// The uses whose place went, their status and work still to end: each
    /// path that drops or replaces a place moves its holder's use here, so
    /// none goes unseen, and [`end_dropped_uses`] ends them.
    ended: Vec<PlayerUse>,
}

/// A player's use that runs: what its place's end ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PlayerUse {
    holder: Entity,
    /// Its `using` status's serial.
    using: Option<u64>,
    /// Its work line's serial.
    work: Option<u64>,
}

/// Moves `holder`'s use, if it runs one, from `uses` to `ended`: its place
/// went.
fn end_use_of(uses: &mut Vec<PlayerUse>, ended: &mut Vec<PlayerUse>, holder: Entity) {
    if let Some(at) = uses.iter().position(|used| used.holder == holder) {
        ended.push(uses.remove(at));
    }
}

/// The reservation list's index (`D-342`'s KP2): each read answers by
/// lookups, and none from a map's order. Its map values hold no allocation
/// of their own (but an advert's places from 64), and each map keeps room
/// for twice the list's capacity: a map at most half full rehashes in
/// place, so the maps allocate only when the list grows, and the slot
/// table when a holder's slot passes its end.
#[derive(Default)]
struct PlaceIndex {
    /// Each holder's place by its entity's slot (`Entity::id`), read with
    /// the generation check.
    by_slot: Vec<Option<Held>>,
    /// The places of holders whose slot another generation's place fills
    /// (a holder gone and its slot reused before the stale pass drops its
    /// place).
    shared: FastMap<Entity, Held>,
    /// How many places of each `(object, advert)` are held, a cover
    /// point's [`COVER`] included, and which.
    by_advert: FastMap<(Entity, u16), AdvertHeld>,
    /// Each held place's holder by `(object, advert, place)`; cover
    /// points, which all hold place 0, are not in it. Each place has one
    /// holder at most, as `free_place` gives them.
    by_place: FastMap<(Entity, u16, u16), Entity>,
    /// The list capacity the maps were last sized for.
    room: usize,
}

/// The places of one `(object, advert)` held: how many, and for an
/// advert's places (not a cover point's) which, a bit each, set exactly
/// when `by_place` holds the place's key.
#[derive(Debug, Default)]
struct AdvertHeld {
    count: usize,
    /// Places 0 to 63.
    low: u64,
    /// Places from 64, 64 a word: allocated only for such a place.
    high: Vec<u64>,
}

impl AdvertHeld {
    fn set(&mut self, place: u16) {
        let (word, bit) = (usize::from(place) / 64, place % 64);
        if word == 0 {
            self.low |= 1 << bit;
            return;
        }
        if self.high.len() < word {
            self.high.resize(word, 0);
        }
        self.high[word - 1] |= 1 << bit;
    }

    fn unset(&mut self, place: u16) {
        let (word, bit) = (usize::from(place) / 64, place % 64);
        if word == 0 {
            self.low &= !(1 << bit);
        } else if let Some(bits) = self.high.get_mut(word - 1) {
            *bits &= !(1 << bit);
        }
    }

    /// Whether `place`'s bit is set.
    #[cfg(test)]
    fn is_set(&self, place: u16) -> bool {
        let (word, bit) = (usize::from(place) / 64, place % 64);
        let bits = if word == 0 {
            self.low
        } else {
            self.high.get(word - 1).copied().unwrap_or(0)
        };
        bits & (1 << bit) != 0
    }

    /// The places the bits cover, past which none is set.
    #[cfg(test)]
    fn span(&self) -> usize {
        64 * (1 + self.high.len())
    }

    /// The lowest place without its bit, below `capacity`.
    fn first_clear(&self, capacity: u16) -> Option<u16> {
        let capacity = usize::from(capacity);
        let mut from = 0;
        for bits in std::iter::once(self.low).chain(self.high.iter().copied()) {
            if from >= capacity {
                return None;
            }
            let ones = bits.trailing_ones() as usize;
            if ones < 64 {
                from += ones;
                break;
            }
            from += 64;
        }
        if from < capacity {
            u16::try_from(from).ok()
        } else {
            None
        }
    }
}

impl PlaceIndex {
    /// Sizes the maps for a list of `capacity` places, when it grew.
    fn fit(&mut self, capacity: usize) {
        if capacity <= self.room {
            return;
        }
        let want = 2 * capacity + 1;
        self.by_advert
            .reserve(want.saturating_sub(self.by_advert.len()));
        self.by_place
            .reserve(want.saturating_sub(self.by_place.len()));
        self.room = capacity;
    }

    /// `holder`'s place.
    fn held_by(&self, holder: Entity) -> Option<&Held> {
        match self.by_slot.get(holder.id() as usize) {
            Some(Some(held)) if held.holder == holder => Some(held),
            _ if self.shared.is_empty() => None,
            _ => self.shared.get(&holder),
        }
    }

    fn add(&mut self, held: &Held) {
        let slot = held.holder.id() as usize;
        if slot >= self.by_slot.len() {
            self.by_slot.resize(slot + 1, None);
        }
        match &mut self.by_slot[slot] {
            Some(taken) if taken.holder != held.holder => {
                self.shared.insert(held.holder, *held);
            }
            free => *free = Some(*held),
        }
        let advert = self
            .by_advert
            .entry((held.object, held.advert))
            .or_default();
        advert.count += 1;
        if held.advert != COVER {
            advert.set(held.place);
            let taker = self
                .by_place
                .insert((held.object, held.advert, held.place), held.holder);
            debug_assert!(
                taker.is_none_or(|taker| taker == held.holder),
                "reservation index: place {} of {:?}'s advert {} held twice",
                held.place,
                held.object,
                held.advert
            );
        }
        #[cfg(test)]
        self.check_bits(held.object, held.advert, held.place);
    }

    fn remove(&mut self, held: &Held) {
        match self.by_slot.get_mut(held.holder.id() as usize) {
            Some(slot)
                if slot
                    .as_ref()
                    .is_some_and(|taken| taken.holder == held.holder) =>
            {
                *slot = None;
            }
            _ => {
                self.shared.remove(&held.holder);
            }
        }
        let key = (held.object, held.advert);
        let place = (held.object, held.advert, held.place);
        let unset = held.advert != COVER && self.by_place.get(&place) == Some(&held.holder);
        if unset {
            self.by_place.remove(&place);
        }
        if let Some(advert) = self.by_advert.get_mut(&key) {
            if unset {
                advert.unset(held.place);
            }
            advert.count -= 1;
            if advert.count == 0 {
                debug_assert!(
                    advert.low == 0 && advert.high.iter().all(|&bits| bits == 0),
                    "reservation index: {:?}'s advert {} left with a place",
                    held.object,
                    held.advert
                );
                self.by_advert.remove(&key);
            }
        }
        #[cfg(test)]
        self.check_bits(held.object, held.advert, held.place);
    }

    fn clear(&mut self) {
        self.by_slot.clear();
        self.shared.clear();
        self.by_advert.clear();
        self.by_place.clear();
    }

    /// The places of `object`'s advert `advert` held, by anyone.
    fn held_on(&self, object: Entity, advert: u16) -> usize {
        self.by_advert
            .get(&(object, advert))
            .map_or(0, |advert| advert.count)
    }

    /// Whether `holder`'s place is one of `object`'s advert `advert`.
    fn holds_on(&self, holder: Entity, object: Entity, advert: u16) -> bool {
        self.held_by(holder)
            .is_some_and(|held| held.object == object && held.advert == advert)
    }

    /// The lowest place of `object`'s advert `advert` (not [`COVER`]),
    /// held by none or by `holder`, below `capacity`: the lowest place
    /// without its bit, or `holder`'s own place when lower, as a holder
    /// takes a place in `by_place` at its own place only (a hold drops
    /// the old place first).
    fn free_place(
        &self,
        object: Entity,
        advert: u16,
        capacity: u16,
        holder: Entity,
    ) -> Option<u16> {
        let Some(held) = self.by_advert.get(&(object, advert)) else {
            return (capacity > 0).then_some(0);
        };
        let free = held.first_clear(capacity);
        let own = self
            .held_by(holder)
            .filter(|own| {
                own.object == object
                    && own.advert == advert
                    && own.place < capacity
                    && self.by_place.get(&(object, advert, own.place)) == Some(&holder)
            })
            .map(|own| own.place);
        match (free, own) {
            (Some(free), Some(own)) => Some(free.min(own)),
            (free, own) => free.or(own),
        }
    }

    /// Each place's bit of `object`'s advert `advert` is set exactly when
    /// `by_place` holds its key, `written` (the place just written) and
    /// every place the bits cover (the first word's when none is held): the
    /// tests' check after each write.
    #[cfg(test)]
    fn check_bits(&self, object: Entity, advert: u16, written: u16) {
        if advert == COVER {
            return;
        }
        let held = self.by_advert.get(&(object, advert));
        let span = held.map_or(64, AdvertHeld::span);
        for place in (0..=u16::MAX).take(span).chain([written]) {
            assert_eq!(
                held.is_some_and(|held| held.is_set(place)),
                self.by_place.contains_key(&(object, advert, place)),
                "reservation index: place {place} of {object:?}'s advert {advert}'s bit"
            );
        }
    }
}

impl std::fmt::Debug for PlaceIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let holders = self.by_slot.iter().flatten().count() + self.shared.len();
        f.debug_struct("PlaceIndex")
            .field("holders", &holders)
            .finish_non_exhaustive()
    }
}

impl Reservations {
    /// The places held.
    #[must_use]
    pub fn len(&self) -> usize {
        self.held.len()
    }

    /// Whether none is held.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// `holder`'s place.
    pub(crate) fn of(&self, holder: Entity) -> Option<&Held> {
        let found = self.index.held_by(holder);
        #[cfg(test)]
        assert_eq!(
            found,
            self.scan_of(holder),
            "reservation index: the place of {holder:?}"
        );
        found
    }

    /// The places of `object`'s advert `advert` held by others than
    /// `except`.
    pub(crate) fn count(&self, object: Entity, advert: u16, except: Option<Entity>) -> usize {
        let own = except.is_some_and(|except| self.index.holds_on(except, object, advert));
        let count = self
            .index
            .held_on(object, advert)
            .saturating_sub(usize::from(own));
        #[cfg(test)]
        assert_eq!(
            count,
            self.scan_count(object, advert, except),
            "reservation index: the count of {object:?}'s advert {advert}"
        );
        count
    }

    /// The lowest place of `object`'s advert `advert` free of others than
    /// `holder`, below `capacity`.
    pub(crate) fn free_place(
        &self,
        object: Entity,
        advert: u16,
        capacity: u16,
        holder: Entity,
    ) -> Option<u16> {
        let free = if advert == COVER {
            self.scan_free_place(object, advert, capacity, holder)
        } else {
            self.index.free_place(object, advert, capacity, holder)
        };
        #[cfg(test)]
        assert_eq!(
            free,
            self.scan_free_place(object, advert, capacity, holder),
            "reservation index: the free place of {object:?}'s advert {advert}"
        );
        free
    }

    /// Drops `holder`'s place; whether it held one.
    pub(crate) fn drop_holder(&mut self, holder: Entity) -> bool {
        let Some(held) = self.index.held_by(holder).copied() else {
            #[cfg(test)]
            assert_eq!(
                self.scan_of(holder),
                None,
                "reservation index: a place the index lacks"
            );
            return false;
        };
        self.index.remove(&held);
        // A holder holds one place at most.
        let at = self.held.iter().position(|held| held.holder == holder);
        #[cfg(test)]
        assert!(at.is_some(), "reservation index: a place the list lacks");
        if let Some(at) = at {
            self.held.remove(at);
        }
        end_use_of(&mut self.uses, &mut self.ended, holder);
        true
    }

    /// Holds a place for `held.holder`, replacing its old one, the same
    /// place taken again included: a use the old one ran ends with it.
    fn hold(&mut self, held: Held) {
        self.drop_holder(held.holder);
        self.held.push(held);
        self.index.fit(self.held.capacity());
        self.index.add(&held);
    }

    /// Drops every place, and every use with it unended: a restore's,
    /// which ends each use's status and work itself.
    fn drop_every(&mut self) {
        self.held.clear();
        self.index.clear();
        self.uses.clear();
        self.ended.clear();
    }

    /// Drops every place held on `object`.
    fn drop_object(&mut self, object: Entity) {
        let Self {
            held,
            index,
            uses,
            ended,
            ..
        } = self;
        held.retain(|held| {
            let kept = held.object != object;
            if !kept {
                index.remove(held);
                end_use_of(uses, ended, held.holder);
            }
            kept
        });
    }

    /// Drops each place whose verdict in `keep`, by its place in the list,
    /// is false.
    fn drop_unkept(&mut self, keep: &[bool]) {
        let Self {
            held,
            index,
            uses,
            ended,
            ..
        } = self;
        let mut at = 0;
        held.retain(|held| {
            at += 1;
            let kept = keep[at - 1];
            if !kept {
                index.remove(held);
                end_use_of(uses, ended, held.holder);
            }
            kept
        });
    }

    /// Whether a holder other than `holder` holds a cover square on
    /// `placement` that shares a cell with `square`: read from the list
    /// only when another holds a cover square there.
    pub(crate) fn cover_taken(&self, placement: Entity, square: Square, holder: Entity) -> bool {
        let own = self.index.holds_on(holder, placement, COVER);
        let others = self.index.held_on(placement, COVER) > usize::from(own);
        let taken = others && self.scan_cover_taken(placement, square, holder);
        #[cfg(test)]
        assert_eq!(
            taken,
            self.scan_cover_taken(placement, square, holder),
            "reservation index: cover on {placement:?}"
        );
        taken
    }

    /// The scan the index replaced for [`of`](Self::of): the tests'
    /// reference.
    #[cfg(test)]
    fn scan_of(&self, holder: Entity) -> Option<&Held> {
        self.held.iter().find(|held| held.holder == holder)
    }

    /// The scan the index replaced for [`count`](Self::count): the tests'
    /// reference.
    #[cfg(test)]
    fn scan_count(&self, object: Entity, advert: u16, except: Option<Entity>) -> usize {
        self.held
            .iter()
            .filter(|held| {
                held.object == object && held.advert == advert && Some(held.holder) != except
            })
            .count()
    }

    /// The scan the index replaced for [`free_place`](Self::free_place):
    /// the tests' reference, and the live read for a [`COVER`] advert.
    fn scan_free_place(
        &self,
        object: Entity,
        advert: u16,
        capacity: u16,
        holder: Entity,
    ) -> Option<u16> {
        (0..capacity).find(|&place| {
            !self.held.iter().any(|held| {
                held.object == object
                    && held.advert == advert
                    && held.place == place
                    && held.holder != holder
            })
        })
    }

    /// The scan behind [`cover_taken`](Self::cover_taken): its live read
    /// once another holds a cover square on the placement, and the tests'
    /// reference.
    fn scan_cover_taken(&self, placement: Entity, square: Square, holder: Entity) -> bool {
        self.held.iter().any(|held| {
            held.holder != holder
                && held.object == placement
                && held.advert == COVER
                && held.cover.is_some_and(|(taken, _)| taken.overlaps(square))
        })
    }
}

/// An object's anchor: its centre, or for a space with none its shape's.
pub(crate) fn anchor_of(world: &World, object: Entity) -> Option<Vec2> {
    centre_of(world, object).or_else(|| space_centre(world, object))
}

/// Whether `entity` has left play or is leaving it: gone, despawning,
/// listed for the step's despawn, or dead.
pub(crate) fn leaving(world: &World, entity: Entity) -> bool {
    !world.is_alive(entity)
        || world.has::<Despawning>(entity)
        || ending(world, entity)
        || world.get::<Health>(entity).is_some_and(Health::is_dead)
}

/// Whether `holder` may take a place of `object`'s advert at `index` now:
/// both in play, the object anchored and the advert's `when` holding.
pub(crate) fn may_hold(world: &World, object: Entity, index: usize, holder: Entity) -> bool {
    if leaving(world, holder) || leaving(world, object) || anchor_of(world, object).is_none() {
        return false;
    }
    world
        .get::<SmartObject>(object)
        .and_then(|smart| smart.adverts.get(index))
        .is_some_and(|advert| advert.offered(world, object, holder))
}

/// Reserves for `holder` the lowest free place of `object`'s advert
/// `advert` (redo 8.2's second plan): its place, or `None` when the object
/// or the advert is unknown, `holder` is the object, either is leaving
/// play, the object has no anchor, the advert's `when` fails for `holder`
/// or every place is held. A meeting's advert (redo 8.14's second plan) is
/// full too while its host or `holder` is in another meeting or the host
/// refuses (Q10). Reserving anew releases the holder's old place, as each
/// holder holds one place at most; a player's use that place ran, its own
/// place taken again included, ends at the next [`SMART_OBJECTS`] step: a
/// place held this way is no use.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::{Plugin, Schedule, Transform, World};
/// use tungsten_kit::{Advert, SmartObject, SmartObjectsPlugin, reserve, reserved, reservation_of};
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// SmartObjectsPlugin.build(&mut schedule, &mut world);
/// let at = |x: f32| Transform::from_position(Vec2::new(x, 0.0));
/// let bench = world.spawn_with((at(40.0), SmartObject::new([Advert::new("rest", "rest")])));
/// let (tobin, mira) = (world.spawn_with((at(0.0),)), world.spawn_with((at(0.0),)));
/// assert_eq!(reserve(&mut world, bench, "rest", tobin), Some(0));
/// assert_eq!(reserve(&mut world, bench, "rest", mira), None, "one place");
/// assert_eq!(reserved(&world, bench, "rest"), 1);
/// assert_eq!(reservation_of(&world, tobin).unwrap().spot(), Vec2::new(40.0, 0.0));
/// ```
pub fn reserve(world: &mut World, object: Entity, advert: &str, holder: Entity) -> Option<u16> {
    let index = world.get::<SmartObject>(object)?.index_of(advert)?;
    reserve_at(world, object, index, holder, false)
}

/// [`reserve`] by the advert's index, a player's use when `by_use`.
pub(crate) fn reserve_at(
    world: &mut World,
    object: Entity,
    index: usize,
    holder: Entity,
    by_use: bool,
) -> Option<u16> {
    if !may_hold(world, object, index, holder) {
        return None;
    }
    let (place, agreed) = place_for(world, object, index, holder)?;
    let advert = u16::try_from(index).ok()?;
    let reservations = world.get_resource_mut::<Reservations>()?;
    reservations.hold(Held {
        holder,
        object,
        advert,
        place,
        by_use,
        cover: None,
    });
    if agreed {
        meetings::agree(reservations, object, advert, holder);
    }
    Some(place)
}

/// The place [`reserve_at`] takes for `holder` of `object`'s advert at
/// `index`, which it [`may_hold`], and whether it agrees a meeting there;
/// `None` for the object itself, with every place held, or when a meeting's
/// host is in another or refuses.
fn place_for(world: &World, object: Entity, index: usize, holder: Entity) -> Option<(u16, bool)> {
    if holder == object {
        return None;
    }
    let chosen = world.get::<SmartObject>(object)?.adverts.get(index)?;
    let advert = u16::try_from(index).ok()?;
    let reservations = world.get_resource::<Reservations>()?;
    // A meeting's agreement, unless `holder` stands in it already.
    let agreed = chosen.meet.is_some() && {
        if !meetings::open(reservations, object, advert, holder) {
            return None;
        }
        let between = meetings::between(reservations, object, advert, holder);
        if !between && !meetings::agrees(world, object, chosen, holder) {
            return None;
        }
        !between
    };
    let place = reservations.free_place(object, advert, chosen.capacity, holder)?;
    Some((place, agreed))
}

/// Reserves for `holder` the cover point of `square` on `placement`, its
/// spot `spot` (redo 8.2's second plan, §2.7): refused while another
/// holder holds a square on the placement that shares a cell with it.
pub(crate) fn reserve_cover(
    world: &mut World,
    placement: Entity,
    square: Square,
    spot: Vec2,
    holder: Entity,
) -> bool {
    if leaving(world, holder) || !world.is_alive(placement) {
        return false;
    }
    let Some(reservations) = world.get_resource_mut::<Reservations>() else {
        return false;
    };
    if reservations.cover_taken(placement, square, holder) {
        return false;
    }
    reservations.hold(Held {
        holder,
        object: placement,
        advert: COVER,
        place: 0,
        by_use: false,
        cover: Some((square, spot)),
    });
    true
}

/// Releases `holder`'s place (redo 8.2); whether it held one. A player's
/// use the place ran ends at once: its `using` status and its work.
pub fn release_place(world: &mut World, holder: Entity) -> bool {
    let Some(reservations) = world.get_resource_mut::<Reservations>() else {
        return false;
    };
    let released = reservations.drop_holder(holder);
    if !reservations.ended.is_empty() {
        end_dropped_uses(world);
    }
    released
}

/// Why [`use_advert`] began no use, or a press would begin none
/// ([`press_use`]). A refusal draws, applies and releases nothing: the
/// place and the use the holder had stay as they were.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UseRefused {
    /// The object is no smart object, or offers no advert of that ID.
    NoAdvert,
    /// No place of the advert can be held: each is taken, or [`reserve`]
    /// would refuse the holder (the advert's `when`, a side leaving play,
    /// an object with no anchor, a meeting its host is not open to).
    Full,
    /// The advert's stock is short of a use's draw.
    OutOfStock,
    /// The holder has a [`Mind`], whose uses are its behaviour's.
    Minded,
}

/// A player's use of `object`'s advert `advert` by `holder`, run as a
/// mind's use is: the lowest free place held as [`reserve`] holds it, the
/// advert's `stock` drawn, its `using` status put on the holder with the
/// object its source and its `work` begun; a meeting's started at once, as
/// a press starts it. Its place, or why nothing began ([`UseRefused`]).
///
/// The use is its place's: it runs until [`release_place`], or until the
/// place goes any other way (the advert's `when` failing, the holder or
/// the object leaving play or dying, another place reserved for the
/// holder), and ends there, its status and its work line with it, at once
/// for a release and a new use and at the next [`SMART_OBJECTS`] step
/// otherwise. A use the holder ran before ends before this one begins. The
/// stock drawn is not given back, and a status bounded by the advert's
/// `hours` may end before the place does. A press on an interactable smart
/// object runs its first advert with room and stock the same way, held
/// while the presser's focus stays ([`SmartObjectsPlugin`]).
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::{Plugin, Schedule, Transform, World};
/// use tungsten_kit::{
///     Advert, SmartObject, SmartObjectsPlugin, Stats, Stock, UseRefused, release_place,
///     reservation_of, use_advert,
/// };
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// SmartObjectsPlugin.build(&mut schedule, &mut world);
/// let at = |x: f32| Transform::from_position(Vec2::new(x, 0.0));
/// let feed = Advert::new("feed", "feed").with_stock(Stock::new("coal", 1.0));
/// let engine = world.spawn_with((
///     at(40.0),
///     Stats::new().with("coal", 1.0),
///     SmartObject::new([feed, Advert::new("repair", "repair")]),
/// ));
/// let sexton = world.spawn_with((at(0.0),));
/// assert_eq!(use_advert(&mut world, engine, "feed", sexton), Ok(0));
/// assert_eq!(world.get::<Stats>(engine).unwrap().base("coal"), Some(0.0));
/// assert_eq!(reservation_of(&world, sexton).unwrap().advert(), "feed");
/// assert!(release_place(&mut world, sexton));
/// assert_eq!(
///     use_advert(&mut world, engine, "feed", sexton),
///     Err(UseRefused::OutOfStock)
/// );
/// assert_eq!(use_advert(&mut world, engine, "repair", sexton), Ok(0));
/// ```
///
/// # Errors
///
/// [`UseRefused`], with nothing drawn, applied or released.
pub fn use_advert(
    world: &mut World,
    object: Entity,
    advert: &str,
    holder: Entity,
) -> Result<u16, UseRefused> {
    if world.has::<Mind>(holder) {
        return Err(UseRefused::Minded);
    }
    let index = world
        .get::<SmartObject>(object)
        .and_then(|smart| smart.index_of(advert))
        .ok_or(UseRefused::NoAdvert)?;
    if !stocked_now(world, object, index) {
        return Err(UseRefused::OutOfStock);
    }
    let place = reserve_at(world, object, index, holder, false).ok_or(UseRefused::Full)?;
    if !begin_player_use(world, holder, object, index) {
        return Err(UseRefused::OutOfStock);
    }
    Ok(place)
}

/// What a press on a smart object would do now ([`press_use`]).
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum PressUse<'a> {
    /// It runs this advert, the first with room and stock.
    Runs(&'a Advert),
    /// It does no more: the presser holds a place of this advert.
    Holds(&'a Advert),
    /// It runs none: the first advert offered to the presser, and why that
    /// one does not run.
    Refused(&'a Advert, UseRefused),
}

/// What a press on `object` by `presser` would do now, for a prompt that
/// says so before it is made: the advert it runs, the one whose place the
/// presser holds there already or, when it would run none, the first
/// offered to the presser with its reason, its stock asked before its room.
/// `None` when nothing there is offered to the presser. It reserves, draws
/// and settles nothing; whether the press reaches the object is its
/// interactor's focus to say ([`Interactor::focus`]).
///
/// The press reads the same after its step has settled the object and freed
/// the places left, so between two steps they differ by those alone: a
/// stock's crossing the sim has yet to land, and a place whose holder has
/// left, which reads as taken.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::{Plugin, Schedule, Transform, World};
/// use tungsten_kit::{
///     Advert, PressUse, SmartObject, SmartObjectsPlugin, UseRefused, press_use, reserve,
/// };
///
/// let mut world = World::new();
/// let mut schedule = Schedule::new();
/// SmartObjectsPlugin.build(&mut schedule, &mut world);
/// let at = |x: f32| Transform::from_position(Vec2::new(x, 0.0));
/// let cot = world.spawn_with((at(40.0), SmartObject::new([Advert::new("rest", "rest")])));
/// let (tobin, mira) = (world.spawn_with((at(0.0),)), world.spawn_with((at(0.0),)));
/// assert!(matches!(press_use(&world, cot, mira), Some(PressUse::Runs(rest)) if rest.id() == "rest"));
/// reserve(&mut world, cot, "rest", tobin).unwrap();
/// assert!(matches!(press_use(&world, cot, tobin), Some(PressUse::Holds(_))));
/// assert!(matches!(
///     press_use(&world, cot, mira),
///     Some(PressUse::Refused(rest, UseRefused::Full)) if rest.id() == "rest"
/// ));
/// ```
#[must_use]
pub fn press_use(world: &World, object: Entity, presser: Entity) -> Option<PressUse<'_>> {
    let adverts = &world.get::<SmartObject>(object)?.adverts;
    let held = world
        .get_resource::<Reservations>()
        .and_then(|reservations| reservations.of(presser))
        .filter(|held| held.object == object);
    if let Some(held) = held {
        return adverts.get(usize::from(held.advert)).map(PressUse::Holds);
    }
    let minded = world.has::<Mind>(presser);
    let mut refused = None;
    for (index, advert) in adverts.iter().enumerate() {
        if presser == object || !may_hold(world, object, index, presser) {
            continue;
        }
        let why = if minded {
            UseRefused::Minded
        } else if !advert_stocked(world, object, index) {
            UseRefused::OutOfStock
        } else if place_for(world, object, index, presser).is_none() {
            UseRefused::Full
        } else {
            return Some(PressUse::Runs(advert));
        };
        refused.get_or_insert((advert, why));
    }
    refused.map(|(advert, why)| PressUse::Refused(advert, why))
}

/// Whether `object`'s advert at `index` has its stock now, the object
/// settled first when the advert draws one: the value a player's use's
/// draw finds, read before its place is taken, so a use refused for its
/// stock has replaced no place and ended no use.
fn stocked_now(world: &mut World, object: Entity, index: usize) -> bool {
    let draws = world
        .get::<SmartObject>(object)
        .and_then(|smart| smart.adverts.get(index))
        .is_some_and(|advert| advert.stock().is_some());
    if draws {
        crate::sim::settle(world, object);
    }
    advert_stocked(world, object, index)
}

/// Begins the use of the place `holder` just took on `object`'s advert at
/// `index`, a press's or [`use_advert`]'s: the use its old place ran ended
/// first, then the advert's stock, status and work as a mind's use begins
/// them ([`begin_use`]), the use kept with its place, and a meeting's
/// started at once (Q14). Its callers found the stock on the settled
/// object ([`stocked_now`]), and ending the old use moves no stock, so the
/// draw finds it; false, the place released, should it not.
fn begin_player_use(world: &mut World, holder: Entity, object: Entity, index: usize) -> bool {
    end_dropped_uses(world);
    // The next work line's serial: this use's, if it begins one.
    let next = world.get_resource::<Works>().map_or(0, |works| works.next);
    let Ok(using) = begin_use(world, holder, object, index) else {
        release_place(world, holder);
        return false;
    };
    let work = world
        .get_resource::<Works>()
        .is_some_and(|works| works.next > next)
        .then_some(next);
    if using.is_some() || work.is_some() {
        let used = PlayerUse {
            holder,
            using,
            work,
        };
        let reservations = world.resource_mut::<Reservations>();
        // A place its own beginning dropped ends the use with it.
        let holds = reservations
            .of(holder)
            .is_some_and(|held| held.object == object);
        if holds {
            reservations.uses.push(used);
        } else {
            reservations.ended.push(used);
        }
    }
    if world
        .get::<SmartObject>(object)
        .is_some_and(|smart| smart.adverts[index].meet.is_some())
    {
        meetings::start(world, holder, object);
    }
    true
}

/// Ends each player's use whose place went (a release, a replacement, a
/// stale place, its object's places dropped): its `using` status, the
/// holder settled first, and its own work line, whatever place its holder
/// holds now.
fn end_dropped_uses(world: &mut World) {
    while let Some(used) = world
        .get_resource_mut::<Reservations>()
        .and_then(|reservations| {
            (!reservations.ended.is_empty()).then(|| reservations.ended.remove(0))
        })
    {
        if let Some(serial) = used.using {
            end_using(world, used.holder, serial);
        }
        let work = used.work.and_then(|serial| {
            world
                .get_resource::<Works>()?
                .held
                .iter()
                .copied()
                .find(|held| held.holder == used.holder && held.serial == serial)
        });
        if let Some(work) = work {
            end_work_held(world, work);
        }
    }
}

/// How many places of `object`'s advert `advert` are held (redo 8.2).
#[must_use]
pub fn reserved(world: &World, object: Entity, advert: &str) -> usize {
    let (Some(reservations), Some(index)) = (
        world.get_resource::<Reservations>(),
        world
            .get::<SmartObject>(object)
            .and_then(|smart| smart.index_of(advert)),
    ) else {
        return 0;
    };
    u16::try_from(index).map_or(0, |index| reservations.count(object, index, None))
}

/// `holder`'s place (redo 8.2): the object, the advert, the place and its
/// spot in world pixels; `None` when it holds none.
#[must_use]
pub fn reservation_of(world: &World, holder: Entity) -> Option<Reservation> {
    let held = *world.get_resource::<Reservations>()?.of(holder)?;
    if let Some((_, spot)) = held.cover {
        let advert = world
            .get::<Mind>(holder)
            .and_then(|mind| super::mind::entry_of(world, mind))
            .and_then(|entry| entry.cover.as_ref())
            .map_or_else(|| "cover".to_owned(), |cover| cover.advert.id.clone());
        return Some(Reservation {
            object: held.object,
            advert,
            place: 0,
            spot,
        });
    }
    let advert = world
        .get::<SmartObject>(held.object)?
        .adverts
        .get(usize::from(held.advert))?;
    Some(Reservation {
        object: held.object,
        advert: advert.id.clone(),
        place: held.place,
        spot: spot_of(world, held.object, advert, held.place, holder)?,
    })
}

/// Place `place` of `advert` on `object` for `user`, in world pixels: a
/// meeting's on the line from its host to `user`.
pub(crate) fn spot_of(
    world: &World,
    object: Entity,
    advert: &Advert,
    place: u16,
    user: Entity,
) -> Option<Vec2> {
    let anchor = anchor_of(world, object)?;
    Some(match &advert.meet {
        Some(meet) => meetings::place(world, anchor, meet, user),
        None => anchor + advert.spot(place),
    })
}

/// Registers the `smart_object` scene component and its `advert` shape,
/// the [`Reservations`] resource, a restore hook that drops every place,
/// and [`SMART_OBJECTS`] in the intent phase after `interact`: each step it
/// drops the places whose holder or object left play, whose holder died
/// or whose advert's `when` fails, and a press's place that its focus
/// left, ends the players' uses whose place went, and ends the meetings
/// that end (redo 8.14's second plan, §2.5); then for each `Interacted` on
/// an object by an interactor with no mind it reserves the first advert
/// with room and stock and runs it as [`use_advert`] does, its stock, its
/// `using` status and its `work`, held while the focus stays, a meeting's
/// started at once; a press on the object it uses already does nothing.
/// It does nothing in a World with no smart object, no place held and no
/// use to end.
#[derive(Debug, Default, Clone, Copy)]
pub struct SmartObjectsPlugin;

impl Plugin for SmartObjectsPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<SmartObject>(world, "SmartObject");
        if !world.has_resource::<Reservations>() {
            world.insert_resource(Reservations::default());
        }
        describe_smart_objects(world);
        world.register_component_with_assets(
            SMART_OBJECT,
            check_object,
            |object: SmartObject, _: &SpawnContext<'_>| (object,),
        );
        save::on_restore(world, RESTORE_HOOK, drop_every_place);
        save::on_area_unload(world, RESTORE_HOOK, end_area_work);
        let mut runner = Runner::default();
        schedule.add(
            Phase::Intent.stage(),
            Phase::Intent.join(
                system(SMART_OBJECTS, move |world: &mut World| runner.run(world))
                    .after_if_present(INTERACT),
            ),
        );
    }
}

/// The restore hook: every place dropped, and every status a use applied
/// and every work line it added ended, since the runs that would end them
/// are dropped too (redo 8.9's second part, §2.3, §2.6).
fn drop_every_place(world: &mut World) {
    if let Some(reservations) = world.get_resource_mut::<Reservations>() {
        reservations.drop_every();
        reservations.meetings.clear();
    }
    end_every_using(world);
    end_every_work(world);
}

/// The unload hook: the work done on `area`'s saved entities, or by one of
/// them or by a holder already gone, ends before the area's record is
/// captured, since the runs that held it leave with the area (redo 8.9's
/// second part, §2.6).
fn end_area_work(world: &mut World, area: &str) {
    let leaves = |entity: Entity| {
        world
            .get::<save::Saved>(entity)
            .is_some_and(|saved| saved.area() == Some(area))
    };
    let leaving: Vec<WorkHeld> = world
        .get_resource::<Works>()
        .map(|works| {
            works
                .held
                .iter()
                .copied()
                .filter(|work| {
                    !world.is_alive(work.holder) || leaves(work.holder) || leaves(work.object)
                })
                .collect()
        })
        .unwrap_or_default();
    for work in leaving {
        end_work_held(world, work);
    }
}

/// Ends the work `entity` does and the work done on it, as it is taken out
/// of the World into a row: no line of a run outlives the run in a row.
pub(crate) fn end_work_with(world: &mut World, entity: Entity) {
    let held: Vec<WorkHeld> = world
        .get_resource::<Works>()
        .map(|works| {
            works
                .held
                .iter()
                .copied()
                .filter(|work| work.holder == entity || work.object == entity)
                .collect()
        })
        .unwrap_or_default();
    for work in held {
        end_work_held(world, work);
    }
}

/// Ends, quietly, each status a use applied: an instance whose source is an
/// object one of whose adverts names its effect as its `using`, on every
/// entity. The same effect applied any other way stays.
fn end_every_using(world: &mut World) {
    if !world.has_any::<SmartObject>() || !world.has_any::<Effects>() {
        return;
    }
    let mut using: Vec<(Entity, DataRef<Effect>)> = Vec::new();
    for (object, smart) in world.query::<(Entity, &SmartObject)>() {
        for effect in smart.adverts.iter().filter_map(Advert::using) {
            if !using
                .iter()
                .any(|(named_by, named)| *named_by == object && named == effect)
            {
                using.push((object, effect.clone()));
            }
        }
    }
    if using.is_empty() {
        return;
    }
    // A holder settles as its status ends: on the loaded calendar, which
    // the sim clock's own hook may not have given back yet.
    if world.has_resource::<crate::sim::SimClock>() {
        crate::sim::clock::reattach_calendar(world);
    }
    let applied = |instance: &crate::damage::effects::EffectInstance| {
        instance.source().is_some_and(|source| {
            using
                .iter()
                .any(|(object, named)| *object == source && named == instance.effect())
        })
    };
    let ended: Vec<(Entity, u64)> = world
        .query::<(Entity, &Effects)>()
        .flat_map(|(entity, effects)| {
            effects
                .instances()
                .filter(|instance| applied(instance))
                .map(move |instance| (entity, instance.serial()))
                .collect::<Vec<_>>()
        })
        .collect();
    for (entity, serial) in ended {
        end_effect_serial_quietly(world, entity, serial);
    }
}

/// Whether `object` holds the stock `stock` draws: for a stat it
/// simulates, its value now less the draw at least the stat's minimum;
/// for any other, its base less the draw at least its minimum, 0 for a
/// stat unbounded below (redo 8.9's second part, §2.3).
pub(crate) fn stocked(world: &World, object: Entity, stock: &Stock) -> bool {
    use crate::foundation::stats::StatId;
    let simulated = world
        .get::<crate::sim::SimState>(object)
        .is_some_and(|state| state.span_of(StatId::of(&stock.stat)).is_some());
    if simulated {
        return crate::sim::pass::affords(world, object, &stock.stat, stock.per);
    }
    let Some(stats) = world.get::<Stats>(object) else {
        return false;
    };
    let Some(base) = stats.base(&stock.stat) else {
        return false;
    };
    let min = stats
        .bounds_id(StatId::of(&stock.stat))
        .or_else(|| bounds_of(world, &stock.stat))
        .map_or(0.0, |(min, _)| min);
    let min = if min.is_finite() { min } else { 0.0 };
    base - stock.per >= min
}

/// Whether the advert at `index` on `object` has its stock, or draws none.
pub(crate) fn advert_stocked(world: &World, object: Entity, index: usize) -> bool {
    world
        .get::<SmartObject>(object)
        .and_then(|smart| smart.adverts.get(index))
        .and_then(Advert::stock)
        .is_none_or(|stock| stocked(world, object, stock))
}

/// A use of `object`'s advert at `index` by `holder` begins (redo 8.9's
/// second part, §2.3): its stock drawn, the object settled first, as a
/// base delta; then its `using` status applied apart on the settled
/// holder, a sim status ending at the advert's hours at the latest. The
/// status's serial, or why the use fails: its stock short.
pub(crate) fn begin_use(
    world: &mut World,
    holder: Entity,
    object: Entity,
    index: usize,
) -> Result<Option<u64>, &'static str> {
    let Some(advert) = world
        .get::<SmartObject>(object)
        .and_then(|smart| smart.adverts.get(index))
    else {
        return Ok(None);
    };
    let (stock, using, work, hours) = (
        advert.stock().map(|stock| (stock.stat.clone(), stock.per)),
        advert.using().cloned(),
        advert.work().cloned(),
        advert.hours,
    );
    if let Some((stat, per)) = stock {
        crate::sim::settle(world, object);
        if !stocked(
            world,
            object,
            &Stock {
                stat: stat.clone(),
                per,
            },
        ) {
            return Err("out of stock");
        }
        if !crate::sim::add_delta(world, object, &stat, -f64::from(per))
            && let Some(stats) = world.get_mut::<Stats>(object)
            && let Some(base) = stats.base(&stat)
        {
            stats.set_base(&stat, base - per);
        }
    }
    if let Some(work) = work {
        begin_work(world, holder, object, &work);
    }
    let Some(using) = using else {
        return Ok(None);
    };
    crate::sim::settle(world, holder);
    let (_, serial) = crate::damage::effects::EffectRequest::new(holder, using)
        .with_source(object)
        .apply_apart(world);
    if let Some(serial) = serial {
        crate::sim::pass::bound_status(world, holder, serial, hours);
    }
    Ok(serial)
}

/// Ends the `using` status numbered `serial` on `holder`, the holder
/// settled first, as its use ends.
pub(crate) fn end_using(world: &mut World, holder: Entity, serial: u64) {
    crate::sim::settle(world, holder);
    crate::damage::effects::end_effect_serial(world, holder, serial);
}

/// The stat a dynamic stat `stat` moves by, its first declaration's
/// `rate`; `None` for a stat with another dynamic or none.
fn rate_stat_of(world: &World, stat: &str) -> Option<String> {
    match declaration(world, stat)?.dynamic.as_ref()? {
        Dynamic::Rate(rate) => Some(rate.clone()),
        _ => None,
    }
}

/// A work line's source: its own serial's, so an entity that takes a
/// gone user's slot never names that user's line.
fn work_source(serial: u64) -> String {
    format!("{WORK_SOURCE}{serial}")
}

/// A work line a use holds (redo 8.9's second part, §2.6): its user, its
/// object and its line's serial.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WorkHeld {
    holder: Entity,
    object: Entity,
    serial: u64,
}

/// The work lines the uses hold, a World resource, not saved: a restore
/// removes every work line, as it drops the runs that hold them.
#[derive(Debug, Default)]
pub(crate) struct Works {
    held: Vec<WorkHeld>,
    /// The next line's serial.
    next: u64,
}

/// `holder`'s use of `object` begins its `work`: `rate` times the
/// holder's skill as it reads now (one below 0 reads 0), 1 without it,
/// added as a line from the use to the rate of the object's dynamic stat,
/// that rate added at 0 when the object lacks it, the object settled
/// first; any work the holder did before ends first. Nothing for an
/// object without [`Stats`] or a stat without a `rate`.
fn begin_work(world: &mut World, holder: Entity, object: Entity, work: &Work) {
    let Some(rate) = rate_stat_of(world, &work.stat) else {
        return;
    };
    let skill = work
        .skill
        .as_deref()
        .and_then(|skill| world.get::<Stats>(holder)?.get(skill))
        .map_or(1.0, |skill| skill.max(0.0));
    let amount = work.rate * skill;
    if !amount.is_finite() || !world.has::<Stats>(object) {
        return;
    }
    end_work(world, holder);
    crate::sim::settle(world, object);
    if !world.has_resource::<Works>() {
        world.insert_resource(Works::default());
    }
    let works = world.resource_mut::<Works>();
    let serial = works.next;
    works.next += 1;
    works.held.push(WorkHeld {
        holder,
        object,
        serial,
    });
    let source = work_source(serial);
    let stats = world.get_mut::<Stats>(object).expect("checked");
    if stats.base(&rate).is_none() {
        stats.set_base(&rate, 0.0);
    }
    stats.add_line(&rate, &source, Line::new(Modifier::Add(amount)));
    crate::sim::pass::mark(world, object);
}

/// Removes `work`'s line from its object, the object settled first, and
/// its entry from the table.
fn end_work_held(world: &mut World, work: WorkHeld) {
    if let Some(works) = world.get_resource_mut::<Works>() {
        works.held.retain(|held| *held != work);
    }
    if !world.is_alive(work.object) || !world.has::<Stats>(work.object) {
        return;
    }
    crate::sim::settle(world, work.object);
    let source = work_source(work.serial);
    let removed = world
        .get_mut::<Stats>(work.object)
        .expect("checked")
        .remove_modifiers(&source);
    if removed > 0 {
        crate::sim::pass::mark(world, work.object);
    }
}

/// Ends the work `holder`'s use does, if any (redo 8.9's second part,
/// §2.6): its line taken off its object, as its use ends.
pub(crate) fn end_work(world: &mut World, holder: Entity) {
    while let Some(work) = world.get_resource::<Works>().and_then(|works| {
        works
            .held
            .iter()
            .copied()
            .find(|held| held.holder == holder)
    }) {
        end_work_held(world, work);
    }
}

/// The source of the work line `holder`'s use holds, if any.
#[cfg(test)]
pub(crate) fn work_source_of(world: &World, holder: Entity) -> Option<String> {
    let works = world.get_resource::<Works>()?;
    let held = works.held.iter().find(|held| held.holder == holder)?;
    Some(work_source(held.serial))
}

/// Ends each work whose user no longer holds a place on its object: a
/// place dropped as stale, its user or its object gone.
fn drop_idle_works(world: &mut World) {
    let Some(works) = world.get_resource::<Works>() else {
        return;
    };
    if works.held.is_empty() {
        return;
    }
    let reservations = world.get_resource::<Reservations>();
    let idle: Vec<WorkHeld> = works
        .held
        .iter()
        .copied()
        .filter(|work| {
            !reservations.is_some_and(|reservations| {
                reservations
                    .held
                    .iter()
                    .any(|held| held.holder == work.holder && held.object == work.object)
            })
        })
        .collect();
    for work in idle {
        end_work_held(world, work);
    }
}

/// Removes every work line a use put on its object, each line on an
/// advert's work stat's rate from a user, its object settled first: a
/// restore drops the runs that held them, so a loaded object's stat
/// stands still until a user comes back (redo 8.9's second part, §2.6).
fn end_every_work(world: &mut World) {
    if let Some(works) = world.get_resource_mut::<Works>() {
        works.held.clear();
    }
    if !world.has_any::<SmartObject>() {
        return;
    }
    let mut lines: Vec<(Entity, String)> = Vec::new();
    for (object, smart) in world.query::<(Entity, &SmartObject)>() {
        let Some(stats) = world.get::<Stats>(object) else {
            continue;
        };
        for work in smart.adverts.iter().filter_map(Advert::work) {
            let Some(rate) = rate_stat_of(world, &work.stat) else {
                continue;
            };
            for line in stats.lines_on(&rate) {
                let (StatLine::Modifier(source, _) | StatLine::Kept(source, _)) = line;
                if source.starts_with(WORK_SOURCE)
                    && !lines
                        .iter()
                        .any(|(named_by, named)| *named_by == object && named == source)
                {
                    lines.push((object, source.to_owned()));
                }
            }
        }
    }
    if lines.is_empty() {
        return;
    }
    if world.has_resource::<crate::sim::SimClock>() {
        crate::sim::clock::reattach_calendar(world);
    }
    for (object, source) in lines {
        crate::sim::settle(world, object);
        if let Some(stats) = world.get_mut::<Stats>(object) {
            stats.remove_modifiers(&source);
        }
        crate::sim::pass::mark(world, object);
    }
}

/// Drops every place held on `object` and every work done on it, as it
/// goes, its lines with it: a blueprint built (redo 8.9's second part,
/// §2.6).
pub(crate) fn release_object(world: &mut World, object: Entity) {
    if let Some(reservations) = world.get_resource_mut::<Reservations>() {
        reservations.drop_object(object);
    }
    if let Some(works) = world.get_resource_mut::<Works>() {
        works.held.retain(|held| held.object != object);
    }
}

/// The system's state between steps.
#[derive(Default)]
struct Runner {
    cursor: EventCursor<Interacted>,
    /// The step's uses, reused.
    uses: Vec<Interacted>,
    /// Which places stay, reused.
    keep: Vec<bool>,
}

impl Runner {
    fn run(&mut self, world: &mut World) {
        let idle = world
            .get_resource::<Reservations>()
            .is_none_or(|reservations| {
                reservations.is_empty()
                    && reservations.meetings.is_empty()
                    && reservations.ended.is_empty()
            });
        if idle && !world.has_any::<SmartObject>() {
            // Read past the step's uses, so a later object reads none.
            if let Some(queue) = world.get_resource::<EventQueue<Interacted>>() {
                let _ = self.cursor.read(queue);
            }
            return;
        }
        drop_lapsed(world, &mut self.keep);
        meetings::keep(world, step_dt(world));
        self.uses.clear();
        if let Some(queue) = world.get_resource::<EventQueue<Interacted>>() {
            self.uses.extend(self.cursor.read(queue).copied());
        }
        for at in 0..self.uses.len() {
            let used = self.uses[at];
            // A mind's use is its behaviour's, its place already held.
            if !world.has::<Mind>(used.interactor) {
                player_use(world, used.interactable, used.interactor);
            }
        }
    }
}

/// Drops the places whose holder or object left play, whose holder died,
/// whose advert is gone or whose `when` fails, and a press's place its
/// focus left; `keep` is the scratch list of verdicts.
fn drop_stale(world: &mut World, keep: &mut Vec<bool>) {
    let Some(reservations) = world.get_resource::<Reservations>() else {
        return;
    };
    keep.clear();
    keep.extend(reservations.held.iter().map(|held| {
        if held.advert == COVER {
            // A cover place's own check is its behaviour's, each step.
            return !leaving(world, held.holder) && world.is_alive(held.object);
        }
        may_hold(world, held.object, usize::from(held.advert), held.holder)
            && (!held.by_use
                || world
                    .get::<Interactor>(held.holder)
                    .and_then(Interactor::focus)
                    == Some(held.object))
    }));
    if keep.iter().all(|&kept| kept) {
        return;
    }
    world.resource_mut::<Reservations>().drop_unkept(keep);
}

/// Drops the places that lapsed ([`drop_stale`]) and ends the uses and the
/// works they held: what the [`SMART_OBJECTS`] step begins with, and a
/// storyteller's rule inside a skip, where no step runs, is followed by
/// (Sexton's step 11).
pub(crate) fn drop_lapsed(world: &mut World, keep: &mut Vec<bool>) {
    drop_stale(world, keep);
    end_dropped_uses(world);
    drop_idle_works(world);
}

/// A press on `object` by `interactor`, the object settled first when an
/// advert of its draws a stock: the advert [`press_use`] says it runs, the
/// first with room and stock, reserved for it and run as its use
/// ([`begin_player_use`]); a meeting's host agreeing and the meeting
/// started at once (Q14). Holding a place on the object already, or refused
/// by each of its adverts, it reserves nothing.
fn player_use(world: &mut World, object: Entity, interactor: Entity) {
    let draws = world
        .get::<SmartObject>(object)
        .is_some_and(|smart| smart.adverts.iter().any(|advert| advert.stock().is_some()));
    if draws {
        crate::sim::settle(world, object);
    }
    let Some(PressUse::Runs(advert)) = press_use(world, object, interactor) else {
        return;
    };
    let index = world
        .get::<SmartObject>(object)
        .and_then(|smart| smart.index_of(advert.id()));
    if let Some(index) = index
        && reserve_at(world, object, index, interactor, true).is_some()
    {
        begin_player_use(world, interactor, object, index);
    }
}

/// The descriptions of `smart_object` and its `advert` shape.
fn describe_smart_objects(world: &mut World) {
    describe(
        world,
        ComponentDescription::new(
            SMART_OBJECT,
            "What an object offers minds and players: adverts, each a use with its tags, the needs it satisfies, the behaviour that runs it and the places it holds; a mind reserves a place before its behaviour starts, a player's use while its focus stays.",
        )
        .field(FieldDescription::new(
            "adverts",
            FieldType::List(Box::new(FieldType::Shape(ADVERT_SHAPE))),
            "its adverts, 1 to 16, no two of one ID",
        ))
        .genre(PLATFORMER)
        .genre(TOP_DOWN)
        .genre(RPG)
        .genre(SHOOTER)
        .genre(ARPG)
        .genre(SIM)
        .sample(r#"{ "adverts": [{ "id": "rest", "behaviour": "rest" }] }"#)
        .roundtrip(round_trip::<SmartObject>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            ADVERT_SHAPE,
            "One use an object offers: its tags, the needs it satisfies, its behaviour, its places and where they stand.",
        )
        .field(FieldDescription::new(
            "id",
            FieldType::Text,
            "its name, unique on its object",
        ))
        .field(
            FieldDescription::new(
                "tags",
                FieldType::List(Box::new(FieldType::Tag)),
                "its declared tags; `activity.<name>` names the schedule activity it serves",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "satisfies",
                FieldType::Object("need stat names to the amounts a use satisfies, each 0 to 1"),
                "the needs a use satisfies",
            )
            .default("{}"),
        )
        .field(FieldDescription::new(
            "behaviour",
            FieldType::Text,
            "the `behaviours` entry that runs a use",
        ))
        .field(
            FieldDescription::new(
                "capacity",
                FieldType::U32 {
                    min: Some(1),
                    max: Some(MOST_PLACES),
                },
                "how many may hold it at once",
            )
            .default("1"),
        )
        .field(
            FieldDescription::new(
                "hours",
                FieldType::F32 {
                    min: Bound::Inclusive(0.0),
                    max: Bound::Open,
                },
                "a use's length in world hours",
            )
            .default("0.0"),
        )
        .field(
            FieldDescription::new(
                "when",
                FieldType::Shape("condition"),
                "offered only while it holds, the object the subject and the user the other",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "meet",
                FieldType::Shape(meetings::MEET_SHAPE),
                "a meeting with the character carrying it: one place, standing off its user, and no `spot`",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "spot",
                FieldType::Object("an offset [x, y] off the object's anchor every place shares, or a list of them, one a place"),
                "where its places stand; none on a meeting",
            )
            .default("[0.0, 0.0]"),
        )
        .field(
            FieldDescription::new(
                "using",
                FieldType::Data("effects"),
"the status its user holds while it holds the place, from its `use` step to its `release` or its behaviour's end, or for a player's use (a press, `use_advert`) from its start to its place's end; a sim status ends at the advert's hours at the latest, and an advert with it has hours",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "stock",
                FieldType::Shape(STOCK_SHAPE),
                "the object's stat a use draws; an object it would leave under its minimum has no free place",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "work",
                FieldType::Shape(WORK_SHAPE),
                "the work a use does: while its user holds the place, a line from the user on the rate of the object's dynamic stat, ended with the use and at a restore",
            )
            .default("null"),
        )
        .sample(r#"{ "id": "rest", "behaviour": "rest" }"#)
        .roundtrip(round_trip::<Advert>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            STOCK_SHAPE,
            "The stock a use draws from its object: `per` of its stat a use, a base delta at the `use` step.",
        )
        .field(FieldDescription::new(
            "stat",
            FieldType::Text,
            "the object's stat",
        ))
        .field(
            FieldDescription::new(
                "per",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "how much a use draws",
            )
            .default("1.0"),
        )
        .sample(r#"{ "stat": "meals" }"#)
        .roundtrip(round_trip::<Stock>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            WORK_SHAPE,
            "The work a use does on its object: `rate` times its user's skill stat as the use began, 1 without it, added to the rate of the object's dynamic stat while the user holds the place.",
        )
        .field(FieldDescription::new(
            "stat",
            FieldType::Text,
            "the object's dynamic stat, declared with a `rate`; the load checks it",
        ))
        .field(
            FieldDescription::new(
                "skill",
                FieldType::Text,
                "the user's stat the rate scales by; skill 1 without it or the stat",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "rate",
                FieldType::F32 {
                    min: Bound::Exclusive(0.0),
                    max: Bound::Open,
                },
                "what it adds a world hour at skill 1",
            )
            .default("1.0"),
        )
        .sample(r#"{ "stat": "progress", "skill": "building", "rate": 0.25 }"#)
        .roundtrip(round_trip::<Work>),
    );
    describe_conditions(world);
    meetings::describe_meet(world);
}

#[cfg(test)]
#[path = "../tests/smart.rs"]
mod tests;
