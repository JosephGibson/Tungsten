//! Meetings (redo 8.14's second plan, §2.5): an advert on a character with
//! a `meet` block, reserved on both sides. The user holds its one place,
//! `distance` from the host on the line to the user, live; the host holds
//! the meeting, each side in one at most, an engaged host's `meet` adverts
//! reading as full. The host agrees by its own mind's score against its
//! current choice, a host without a mind always. The user's `meet` step
//! starts it (a player's use at once): both sides face each other and a
//! host with a mind runs the block's `host` behaviour on the user, held
//! from rechecks. It ends with the user's place, the advert's `when`, a
//! side gone, `within` passing unstarted, and once started the reach or the
//! host's run; both sides' runs end and their minds choose again.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use tungsten_core::{Entity, World};

use super::behaviour::{Ending, end, stand};
use super::mind::{Choice, Mind, MindCounts, Scorer, StepRun, advert_of, entry_of, refused};
use super::smart::{Advert, Reservations, SmartObject, leaving, release_place, spot_of};
use crate::TIME_EPSILON;
use crate::foundation::describe::{
    Bound, ComponentDescription, FieldDescription, FieldType, describe_shape, round_trip,
};
use crate::foundation::tags::Tags;
use crate::motion::drive::centre_of;
use crate::present::facing::face_toward;

/// The shape a `meet` block takes.
pub(crate) const MEET_SHAPE: &str = "meet";
/// The advert index a host's run chooses while it hosts: its object is the
/// meeting's user.
pub(crate) const MEET: u16 = u16::MAX - 1;
/// A meeting's default gap, in pixels.
const DISTANCE: f32 = 24.0;
/// The game seconds an agreed meeting waits for its start by default.
const WITHIN: f32 = 10.0;
/// A started meeting's reach past twice its distance, in pixels (Q13).
const REACH_SLACK: f32 = 16.0;

/// An advert's `meet` block (redo 8.14's second plan, §2.5): the advert is a
/// meeting with the character that carries it, the host. Its one place
/// stands `distance` pixels from the host on the line to the user, live; a
/// host with a mind runs the `host` behaviour on its user once the user's
/// `meet` step starts the meeting; an agreed meeting unstarted after
/// `within` game seconds ends.
///
/// Data form `{ "distance": 24, "host": "host_chat", "within": 10 }`,
/// `distance` (above 0, 24 px) and `within` (above 0, 10 s) optional; an
/// advert with it holds one place and names no `spot`, refused at load.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{Advert, Meet};
///
/// let chat = Advert::new("chat", "chat").with_meet(Meet::new("host_chat").with_distance(20.0));
/// let meet = chat.meet().unwrap();
/// assert_eq!((meet.host(), meet.distance(), meet.within()), ("host_chat", 20.0, 10.0));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "MeetFields", into = "MeetFields")]
pub struct Meet {
    distance: f32,
    host: String,
    within: f32,
}

impl Meet {
    /// A meeting whose host runs behaviour `host`, its user 24 px off, ended
    /// unstarted after 10 game seconds.
    #[must_use]
    pub fn new(host: impl Into<String>) -> Self {
        Self {
            distance: DISTANCE,
            host: host.into(),
            within: WITHIN,
        }
    }

    /// The same, its user `distance` pixels off.
    ///
    /// # Panics
    ///
    /// When `distance` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_distance(mut self, distance: f32) -> Self {
        assert!(
            distance.is_finite() && distance > 0.0,
            "Meet::with_distance: must be finite and above 0 (got {distance})"
        );
        self.distance = distance;
        self
    }

    /// The same, ended unstarted after `within` game seconds.
    ///
    /// # Panics
    ///
    /// When `within` is not finite and above 0.
    #[must_use]
    #[track_caller]
    pub fn with_within(mut self, within: f32) -> Self {
        assert!(
            within.is_finite() && within > 0.0,
            "Meet::with_within: must be finite and above 0 (got {within})"
        );
        self.within = within;
        self
    }

    /// The gap between its sides, in pixels.
    #[must_use]
    pub fn distance(&self) -> f32 {
        self.distance
    }

    /// The behaviour a host with a mind runs.
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }

    /// The game seconds an agreed meeting waits for its start.
    #[must_use]
    pub fn within(&self) -> f32 {
        self.within
    }
}

/// A `meet` block as data writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MeetFields {
    #[serde(default = "default_distance")]
    distance: f32,
    host: String,
    #[serde(default = "default_within")]
    within: f32,
}

fn default_distance() -> f32 {
    DISTANCE
}

fn default_within() -> f32 {
    WITHIN
}

impl TryFrom<MeetFields> for Meet {
    type Error = String;

    fn try_from(fields: MeetFields) -> Result<Self, Self::Error> {
        if fields.host.is_empty() {
            return Err("host: a behaviour's name".into());
        }
        for (field, value) in [("distance", fields.distance), ("within", fields.within)] {
            if !(value.is_finite() && value > 0.0) {
                return Err(format!("{field}: must be finite and above 0 (got {value})"));
            }
        }
        Ok(Self {
            distance: fields.distance,
            host: fields.host,
            within: fields.within,
        })
    }
}

impl From<Meet> for MeetFields {
    fn from(meet: Meet) -> Self {
        Self {
            distance: meet.distance,
            host: meet.host,
            within: meet.within,
        }
    }
}

/// One meeting (redo 8.14's second plan, §2.5), as [`meeting_of`] reads it:
/// the host whose advert it is, the user holding its place, and whether
/// the user's `meet` step, or a player's use, started it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meeting {
    host: Entity,
    user: Entity,
    /// The advert's index on the host.
    advert: u16,
    started: bool,
    /// Whether its start set its host's mind running the `host` behaviour.
    ran: bool,
    /// Game seconds since its agreement, while unstarted.
    since: f32,
}

impl Meeting {
    /// The character whose advert it is.
    #[must_use]
    pub fn host(&self) -> Entity {
        self.host
    }

    /// The character holding its place.
    #[must_use]
    pub fn user(&self) -> Entity {
        self.user
    }

    /// Whether it started; agreed and waiting otherwise.
    #[must_use]
    pub fn started(&self) -> bool {
        self.started
    }
}

/// Whether `meeting` stands: its user holds its place.
fn stands(reservations: &Reservations, meeting: &Meeting) -> bool {
    reservations
        .of(meeting.user)
        .is_some_and(|held| held.object == meeting.host && held.advert == meeting.advert)
}

/// The standing meeting `entity` is in, as host or user.
fn find(reservations: &Reservations, entity: Entity) -> Option<&Meeting> {
    reservations.meetings.iter().find(|meeting| {
        (meeting.host == entity || meeting.user == entity) && stands(reservations, meeting)
    })
}

/// `entity`'s meeting, as host or user (redo 8.14's second plan): agreed or
/// started, while its user holds its place; `None` in none.
///
/// ```
/// use tungsten_core::World;
/// use tungsten_kit::meeting_of;
///
/// let mut world = World::new();
/// let idle = world.spawn();
/// assert!(meeting_of(&world, idle).is_none());
/// ```
#[must_use]
pub fn meeting_of(world: &World, entity: Entity) -> Option<Meeting> {
    find(world.get_resource::<Reservations>()?, entity).copied()
}

/// Whether `holder` may take place `advert` of `host`'s meeting advert: the
/// host in no meeting but this one with `holder`, and `holder` hosting
/// none, so each side is in one at most.
pub(crate) fn open(reservations: &Reservations, host: Entity, advert: u16, holder: Entity) -> bool {
    let host_free = find(reservations, host).is_none_or(|meeting| {
        meeting.host == host && meeting.user == holder && meeting.advert == advert
    });
    host_free && find(reservations, holder).is_none_or(|meeting| meeting.user == holder)
}

/// Whether `holder` stands in `host`'s meeting at `advert` already.
pub(crate) fn between(
    reservations: &Reservations,
    host: Entity,
    advert: u16,
    holder: Entity,
) -> bool {
    reservations.meetings.iter().any(|meeting| {
        meeting.host == host
            && meeting.user == holder
            && meeting.advert == advert
            && stands(reservations, meeting)
    })
}

/// Whether `choice` is a place of a meeting's advert.
pub(crate) fn is_meeting(world: &World, choice: Choice) -> bool {
    choice.square.is_none()
        && world
            .get::<SmartObject>(choice.object)
            .and_then(|smart| smart.adverts().get(usize::from(choice.advert)))
            .is_some_and(|advert| advert.meet().is_some())
}

/// A candidate's score as a choice ranks it: its weight times its
/// considerations' product, 0 when nothing applies.
fn scored(scorer: &Scorer<'_>, advert: &Advert, object: Entity, spot: Vec2) -> f64 {
    let tags = scorer.world.get::<Tags>(object);
    scorer
        .score(advert, object, tags, true, spot)
        .map_or(0.0, |scored| {
            if scored.product > 0.0 {
                scorer.weight(advert, object, spot) * scored.product
            } else {
                0.0
            }
        })
}

/// Whether `host` agrees to meet `user` at `advert` (Q10): its mind scores
/// the meeting as one candidate, the user its object and the host's point
/// its place, drawing nothing, against its current choice scored again now
/// plus its inertia (a cover point's or a hosted meeting's at its kept
/// score); an idle host needs a score above 0. A host without a mind, one
/// refused or one that cannot score agrees.
pub(crate) fn agrees(world: &World, host: Entity, advert: &Advert, user: Entity) -> bool {
    let Some(mind) = world.get::<Mind>(host) else {
        return true;
    };
    if refused(world, host).is_some() {
        return true;
    }
    let (Some(entry), Some(centre)) = (entry_of(world, mind), centre_of(world, host)) else {
        return true;
    };
    let Some(scorer) = Scorer::new(world, host, mind, entry, centre) else {
        return true;
    };
    let meeting = scored(&scorer, advert, user, centre);
    let current = mind
        .run
        .choice
        .filter(|_| mind.run.behaviour.is_some() && !mind.run.released);
    let bar = current.map_or(0.0, |choice| {
        let now = match advert_of(world, entry, choice) {
            Some(advert) if choice.square.is_none() => {
                let place = world
                    .get_resource::<Reservations>()
                    .and_then(|reservations| reservations.of(host))
                    .filter(|held| held.object == choice.object && held.advert == choice.advert)
                    .map_or(0, |held| held.place);
                spot_of(world, choice.object, advert, place, host)
                    .map_or(0.0, |spot| scored(&scorer, advert, choice.object, spot))
            }
            _ => mind.run.score,
        };
        if now > 0.0 {
            now + f64::from(entry.inertia)
        } else {
            0.0
        }
    });
    meeting > bar
}

/// Records `user`'s agreed meeting with `host` at `advert`.
pub(crate) fn agree(reservations: &mut Reservations, host: Entity, advert: u16, user: Entity) {
    let meeting = Meeting {
        host,
        user,
        advert,
        started: false,
        ran: false,
        since: 0.0,
    };
    match reservations
        .meetings
        .iter_mut()
        .find(|kept| kept.host == host && kept.user == user && kept.advert == advert)
    {
        Some(kept) => *kept = meeting,
        None => reservations.meetings.push(meeting),
    }
}

/// Where a meeting's user stands: `distance` from the host's `anchor` on
/// the line to `user`, live; along +x while the user stands on the anchor.
pub(crate) fn place(world: &World, anchor: Vec2, meet: &Meet, user: Entity) -> Vec2 {
    let toward = centre_of(world, user).map_or(Vec2::X, |at| (at - anchor).normalize_or(Vec2::X));
    anchor + toward * meet.distance
}

/// A meeting's reach: past it a started meeting ends (Q13).
pub(crate) fn reach(distance: f32) -> f32 {
    2.0 * distance + REACH_SLACK
}

/// Starts `user`'s agreed meeting with `host`: both sides face each other
/// and a host with a mind ends its behaviour and runs the block's `host`
/// behaviour on the user. True when it stands started; false without one.
pub(crate) fn start(world: &mut World, user: Entity, host: Entity) -> bool {
    let Some(reservations) = world.get_resource::<Reservations>() else {
        return false;
    };
    let Some(at) = reservations.meetings.iter().position(|meeting| {
        meeting.host == host && meeting.user == user && stands(reservations, meeting)
    }) else {
        return false;
    };
    let meeting = reservations.meetings[at];
    if meeting.started {
        return true;
    }
    let behaviour = world
        .get::<SmartObject>(host)
        .and_then(|smart| smart.adverts().get(usize::from(meeting.advert)))
        .and_then(Advert::meet)
        .map(|meet| meet.host.clone());
    world.resource_mut::<Reservations>().meetings[at].started = true;
    if let (Some(from), Some(to)) = (centre_of(world, user), centre_of(world, host)) {
        face_toward(world, user, to);
        face_toward(world, host, from);
    }
    if behaviour.is_some_and(|behaviour| host_run(world, host, user, behaviour)) {
        world.resource_mut::<Reservations>().meetings[at].ran = true;
    }
    true
}

/// `host`'s mind running `behaviour` on `user` (§2.5): its behaviour ended
/// and its navigator stood first, and no timed recheck while it hosts; true
/// when it runs. A host without a mind, or one refused, runs nothing (Q29),
/// and its meeting outlasts a refusal that clears.
fn host_run(world: &mut World, host: Entity, user: Entity, behaviour: String) -> bool {
    if !world.has::<Mind>(host) || refused(world, host).is_some() {
        return false;
    }
    if world
        .get::<Mind>(host)
        .is_some_and(|mind| mind.run.behaviour.is_some())
    {
        end(world, host, Ending::Aborted);
    }
    stand(world, host);
    let Some(mind) = world.get_mut::<Mind>(host) else {
        return false;
    };
    let run = &mut mind.run;
    run.behaviour = Some(behaviour);
    run.step = 0;
    run.stepped = StepRun::default();
    run.choice = Some(Choice::advert(user, MEET));
    run.score = 0.0;
    run.due = false;
    run.queued = false;
    run.released = false;
    if let Some(counts) = world.get_resource_mut::<MindCounts>() {
        counts.started += 1;
    }
    true
}

/// Whether `host` hosts a started meeting with `user`: its hosting run's
/// loss is the meeting's end.
pub(crate) fn hosts(world: &World, host: Entity, user: Entity) -> bool {
    world
        .get_resource::<Reservations>()
        .is_some_and(|reservations| {
            reservations.meetings.iter().any(|meeting| {
                meeting.host == host
                    && meeting.user == user
                    && meeting.started
                    && stands(reservations, meeting)
            })
        })
}

/// `host`'s user while it hosts a meeting, as `Target`'s `object` reads it
/// for a host without a run.
pub(crate) fn user_of(world: &World, host: Entity) -> Option<Entity> {
    let reservations = world.get_resource::<Reservations>()?;
    find(reservations, host)
        .filter(|meeting| meeting.host == host)
        .map(|meeting| meeting.user)
}

/// Each step after the places' own checks (`smart_objects`), each meeting
/// that ends ended: its user's place gone (its behaviour ended, aborted or
/// released, its `go` lost, the advert's `when` failed, a player's focus
/// left), a side gone or leaving, `within` passed unstarted; once started
/// the reach broken or a host whose start ran its `host` behaviour no
/// longer running it on the user. `dt` is the step's game seconds.
pub(crate) fn keep(world: &mut World, dt: f32) {
    let mut at = 0;
    loop {
        let Some(reservations) = world.get_resource::<Reservations>() else {
            return;
        };
        let Some(&meeting) = reservations.meetings.get(at) else {
            return;
        };
        let since = if meeting.started {
            meeting.since
        } else {
            meeting.since + dt
        };
        if ends(world, reservations, &meeting, since) {
            finish(world, at, meeting);
        } else {
            world.resource_mut::<Reservations>().meetings[at].since = since;
            at += 1;
        }
    }
}

/// Whether `meeting` ends this step, `since` its seconds since agreement.
fn ends(world: &World, reservations: &Reservations, meeting: &Meeting, since: f32) -> bool {
    if !stands(reservations, meeting)
        || leaving(world, meeting.host)
        || leaving(world, meeting.user)
    {
        return true;
    }
    let Some(meet) = world
        .get::<SmartObject>(meeting.host)
        .and_then(|smart| smart.adverts().get(usize::from(meeting.advert)))
        .and_then(Advert::meet)
    else {
        return true;
    };
    if !meeting.started {
        return since >= meet.within - TIME_EPSILON;
    }
    let broken = match (
        centre_of(world, meeting.host),
        centre_of(world, meeting.user),
    ) {
        (Some(host), Some(user)) => host.distance(user) > reach(meet.distance),
        _ => true,
    };
    broken
        || (meeting.ran
            && world
                .get::<Mind>(meeting.host)
                .is_none_or(|mind| mind.run.choice != Some(Choice::advert(meeting.user, MEET))))
}

/// Ends `meeting`, at `at` in the list: its record dropped, its user's place
/// released, a host's hosting run ended done and a user's run on it, not
/// released, ended aborted; both minds choose at their next pass.
fn finish(world: &mut World, at: usize, meeting: Meeting) {
    world.resource_mut::<Reservations>().meetings.remove(at);
    let held = world
        .resource::<Reservations>()
        .of(meeting.user)
        .is_some_and(|held| held.object == meeting.host && held.advert == meeting.advert);
    if held {
        release_place(world, meeting.user);
    }
    if world
        .get::<Mind>(meeting.host)
        .is_some_and(|mind| mind.run.choice == Some(Choice::advert(meeting.user, MEET)))
    {
        end(world, meeting.host, Ending::Done);
    }
    if world.get::<Mind>(meeting.user).is_some_and(|mind| {
        !mind.run.released && mind.run.choice == Some(Choice::advert(meeting.host, meeting.advert))
    }) {
        end(world, meeting.user, Ending::Aborted);
    }
}

/// Describes the `meet` shape.
pub(crate) fn describe_meet(world: &mut World) {
    let positive = || FieldType::F32 {
        min: Bound::Exclusive(0.0),
        max: Bound::Open,
    };
    describe_shape(
        world,
        ComponentDescription::new(
            MEET_SHAPE,
            "An advert as a meeting with the character carrying it: its one place stands `distance` from the host on the line to the user; the user's `meet` step starts it and a host with a mind runs `host` on its user.",
        )
        .field(
            FieldDescription::new(
                "distance",
                positive(),
                "the pixels between the sides, the user's place on the line from the host",
            )
            .default("24.0"),
        )
        .field(FieldDescription::new(
            "host",
            FieldType::Text,
            "the `behaviours` entry a host with a mind runs on its user once started",
        ))
        .field(
            FieldDescription::new(
                "within",
                positive(),
                "game seconds an agreed meeting waits for its start before it ends",
            )
            .default("10.0"),
        )
        .sample(r#"{ "distance": 24, "host": "host_chat", "within": 10 }"#)
        .roundtrip(round_trip::<Meet>),
    );
}

#[cfg(test)]
#[path = "../tests/meetings.rs"]
mod tests;
