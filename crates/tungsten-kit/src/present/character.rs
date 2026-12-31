//! The character animator: an animated sprite's clip picked each frame by
//! the entity's motion and facing, its rules over tags and motion, and the
//! one-shots played over them.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};
use std::fmt;

use glam::Vec2;
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use tungsten_core::physics::{BodyKind, Position, PrevPosition, RigidBody, Velocity};
use tungsten_core::{
    AnimationRegistry, AnimationState, Entity, Inspectable, MissingAsset, Orientation, Plugin,
    Schedule, SpawnContext, Sprite, Time, World, system,
};

use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, PLATFORMER, RPG, TOP_DOWN,
    describe, describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::non_negative;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::tags::{TagFilter, TagFilterDef, Tags, check_declared};
use crate::intent::aim::Aim;
use crate::lifecycle::hit_stop::HitStops;
use crate::motion::platformer::PlatformerController;
use crate::present::animation::ANIMATION_TICK;
use crate::present::facing::{FACING, Facing, write_flip};

/// [`CharacterAnimatorPlugin`]'s system, in the present phase.
pub const CHARACTER_ANIMATOR: &str = "character_animator";

/// The scene component the plugin registers.
const CHARACTER_ANIMATOR_COMPONENT: &str = "character_animator";

/// The shape of a `character_animator`'s `rules` entry.
const CLIP_RULE: &str = "clip_rule";

/// The data form of a [`Clips`], as every description of one writes it.
pub(crate) const CLIPS_FORM: &str = "an animation ID; { left, right, up, down } of animation IDs by facing, `right` flipped when `left` is left out, or by the aim with `side: aim`, a one-shot keeping its first frame's aim; or { aim: [..] }, two or more drawn facing right from straight down to straight up; or { aim: { right, left, from } }, a strip a side whose frame nearest the aim holds, from straight down or with `from: up` from straight up, `right` flipped when `left` is left out; or { eight: { e, se, s, sw, w, nw, n, ne } }, one a screen direction by the 45° sector of the facing as drawn, or { eight: \"walk\" } for walk_e, walk_se, … walk_ne; `sw`, `w` and `nw` may be left out, and a prefix's may be missing, `se`, `e` and `ne` showing flipped in their place, or with { eight: \"walk\", west: \"walk_west\" } walk_west_se, walk_west_e and walk_west_ne";

/// The default speed from which a character moves, in world pixels per
/// second.
pub(crate) const DEFAULT_MIN_SPEED: f32 = 10.0;

/// Game milliseconds a one-shot treats as already shown, so a clip of whole
/// frames ends on its last frame whatever the sum's rounding.
const ONE_SHOT_EPSILON_MS: f32 = 1e-3;

/// The clip a [`CharacterAnimator`] state, rule or one-shot shows: one
/// animation, a set by the way the entity faces, or aim poses. A set names
/// `right` and may name `left`, `up` and `down`; a set without `up` and
/// `down` shows the last side faced while the entity faces up or down. A
/// set without `left` shows `right` flipped while the entity faces left:
/// the animator writes its `SpriteFlip` while such a set shows, for art
/// drawn facing right (redo 7.9). A set picks by the way the entity faces,
/// or ([`by_aim`](Self::by_aim)) by its [`Aim`](crate::Aim) direction,
/// else its facing's: its side the aim's, kept while the aim points
/// straight up or down, a one-shot of it keeping the aim its first frame
/// read. Aim poses ([`aim`](Self::aim)) are drawn facing right from
/// straight down to straight up, and show the one nearest the elevation of
/// the entity's `Aim` direction, else its facing's, flipped on the left as
/// a `right`-only set is; or they are the frames of one strip a side
/// ([`aim_strip`](Self::aim_strip), [`aim_strips`](Self::aim_strips)),
/// the frame nearest that elevation held. An eight-way set
/// ([`eight`](Self::eight), [`eight_prefixed`](Self::eight_prefixed))
/// names one animation for each of the screen's eight directions and shows
/// the one whose 45° sector holds the way the entity faces; a west-side
/// sector without its own shows its east-side mirror's flipped, for art
/// drawn facing east, or another prefix's
/// ([`with_west`](Self::with_west)), for what may not change sides.
///
/// Under the isometric view ([`Orientation`], redo 8.12) every clip picks
/// by the direction as drawn, `to_view` of the facing, velocity or aim: a
/// set's sides and an eight-way set's sectors are the screen's. A mirror
/// of the screen there is a mirror of the facing too, across the ground's
/// diagonal, so a flipped clip faces the mirrored way.
///
/// Data form: a manifest animation ID, `"hero_run"`, or
/// `{ "left": "seeker_walk_left", "right": "seeker_walk_right", "up": "seeker_walk_up", "down": "seeker_walk_down" }`,
/// or `{ "right": "hero_run" }` for one set of frames on both sides, a set
/// taking `"side": "aim"` to pick by the aim (`"facing"` by default), or
/// `{ "aim": ["cast_down", "cast_fwd", "cast_up"] }`, two or more, or
/// `{ "aim": { "right": "staff_right", "left": "staff_left", "from": "up" } }`,
/// a strip a side (`left` optional, `from` `down` by default), or
/// `{ "eight": { "e": "walk_e", "se": "walk_se", "s": "walk_s", "sw": "walk_sw", "w": "walk_w", "nw": "walk_nw", "n": "walk_n", "ne": "walk_ne" } }`,
/// screen compass on a y-down screen, `sw`, `w` and `nw` optional, or
/// `{ "eight": "walk" }`, the same eight by their prefix, any of the west
/// side's missing from the manifest, or `{ "eight": "walk", "west":
/// "walk_west" }`, whose west side is `walk_west_se`, `_e` and `_ne`
/// flipped.
///
/// # Examples
///
/// ```
/// use tungsten_kit::Clips;
///
/// let run = Clips::sides("hero_run_left", "hero_run_right");
/// let data = serde_json::to_value(&run).unwrap();
/// assert_eq!(data, serde_json::json!({ "left": "hero_run_left", "right": "hero_run_right" }));
/// assert_eq!(serde_json::from_value::<Clips>(data).unwrap(), run);
/// let thrust = Clips::sides("thrust_left", "thrust_right").by_aim();
/// let data = serde_json::to_value(&thrust).unwrap();
/// assert_eq!(data, serde_json::json!({ "left": "thrust_left", "right": "thrust_right", "side": "aim" }));
/// assert_eq!(serde_json::from_value::<Clips>(data).unwrap(), thrust);
/// assert_eq!(Clips::from("hero_idle"), Clips::one("hero_idle"));
/// let cast: Clips = serde_json::from_str(r#"{ "aim": ["cast_down", "cast_fwd", "cast_up"] }"#).unwrap();
/// assert_eq!(cast, Clips::aim(["cast_down", "cast_fwd", "cast_up"]));
/// assert!(serde_json::from_str::<Clips>(r#"{ "aim": ["cast_fwd"] }"#).is_err(), "two or more");
/// let pose = Clips::aim_strips("staff_left", "staff_right").from_up();
/// let data = serde_json::to_value(&pose).unwrap();
/// assert_eq!(data, serde_json::json!({ "aim": { "right": "staff_right", "left": "staff_left", "from": "up" } }));
/// assert_eq!(serde_json::from_value::<Clips>(data).unwrap(), pose);
/// let walk = Clips::eight(["walk_e", "walk_se", "walk_s", "walk_sw", "walk_w", "walk_nw", "walk_n", "walk_ne"]);
/// let data = serde_json::to_value(&walk).unwrap();
/// assert_eq!(data["eight"]["sw"], "walk_sw");
/// assert_eq!(serde_json::from_value::<Clips>(data).unwrap(), walk);
/// let walk = Clips::eight_prefixed("walk");
/// let data = serde_json::to_value(&walk).unwrap();
/// assert_eq!(data, serde_json::json!({ "eight": "walk" }));
/// assert_eq!(serde_json::from_value::<Clips>(data).unwrap(), walk);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clips {
    kind: ClipsKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ClipsKind {
    One(String),
    Set(ClipSet),
    /// Poses drawn facing right, from straight down to straight up.
    Aim(Vec<String>),
    /// Poses as the frames of one strip a side, held.
    Strip(AimStrip),
    /// One animation a screen direction, boxed so a clip keeps its size.
    Eight(Box<EightClips>),
}

/// An eight-way set: one animation for each of the screen's eight
/// directions, by screen compass on a y-down screen, the west side's
/// optional.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EightClips {
    /// The prefix data names the set by, `None` when it names each clip.
    prefix: Option<String>,
    /// The prefix beside it whose east side is this one's west.
    west: Option<String>,
    ids: EightIds,
}

/// An eight-way set's animations as its object form writes them: `sw`, `w`
/// and `nw` optional, the others needed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EightIds {
    e: String,
    se: String,
    s: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    w: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    nw: Option<String>,
    n: String,
    ne: String,
}

impl EightClips {
    /// The set `prefix` names: `<prefix>_e`, `<prefix>_se` and on round.
    fn by_prefix(prefix: String) -> Self {
        let id = |direction: &str| format!("{prefix}_{direction}");
        let ids = EightIds {
            e: id("e"),
            se: id("se"),
            s: id("s"),
            sw: Some(id("sw")),
            w: Some(id("w")),
            nw: Some(id("nw")),
            n: id("n"),
            ne: id("ne"),
        };
        Self {
            prefix: Some(prefix),
            west: None,
            ids,
        }
    }

    /// The prefix's set, its west side `west`'s east side turned over.
    fn with_west(mut self, west: String) -> Self {
        let id = |direction: &str| Some(format!("{west}_{direction}"));
        (self.ids.sw, self.ids.w, self.ids.nw) = (id("se"), id("e"), id("ne"));
        self.west = Some(west);
        self
    }

    /// The animations a load checks, with their names, east first and on
    /// clockwise around the y-down screen: every one the set names, but a
    /// prefix's own west side, which shows only when the manifest has it.
    fn needed(&self) -> impl Iterator<Item = (&'static str, &str)> {
        let ids = &self.ids;
        let named = self.prefix.is_none() || self.west.is_some();
        let [sw, w, nw] = [&ids.sw, &ids.w, &ids.nw].map(|id| id.as_deref().filter(|_| named));
        [
            ("e", Some(ids.e.as_str())),
            ("se", Some(ids.se.as_str())),
            ("s", Some(ids.s.as_str())),
            ("sw", sw),
            ("w", w),
            ("nw", nw),
            ("n", Some(ids.n.as_str())),
            ("ne", Some(ids.ne.as_str())),
        ]
        .into_iter()
        .filter_map(|(name, id)| Some((name, id?)))
    }

    /// The animation of the 45° sector `direction` points into, `e` within
    /// 22.5° of its angle 0 and `s` a quarter turn down the screen, with
    /// whether it shows mirrored: a west-side sector whose animation the
    /// set leaves out, or a prefix's that `registry` lacks, shows its
    /// east-side mirror's, `se` for `sw`, `e` for `w` and `ne` for `nw`.
    /// A clip the object form names shows as given, and a west prefix's
    /// mirrored.
    fn pick(&self, direction: Vec2, registry: &AnimationRegistry) -> (&str, bool) {
        let ids = &self.ids;
        let sector = (direction.to_angle() / FRAC_PI_4).round() as i32;
        let (own, mirror) = match sector.rem_euclid(8) {
            0 => return (&ids.e, false),
            1 => return (&ids.se, false),
            2 => return (&ids.s, false),
            3 => (&ids.sw, &ids.se),
            4 => (&ids.w, &ids.e),
            5 => (&ids.nw, &ids.ne),
            6 => return (&ids.n, false),
            _ => return (&ids.ne, false),
        };
        match own {
            Some(id) if self.west.is_some() => (id, true),
            Some(id) if self.prefix.is_none() || registry.get(id).is_some() => (id, false),
            _ => (mirror, true),
        }
    }

    /// The set in a line, for inspector rows.
    fn summary(&self) -> String {
        if let Some(prefix) = &self.prefix {
            let west = self.west.as_ref();
            let west = west.map_or_else(String::new, |west| format!(", west {west}_* flipped"));
            return format!("eight {prefix}_*{west}");
        }
        let ids = &self.ids;
        let west = |own: &Option<String>, mirror: &str| {
            own.clone().unwrap_or_else(|| format!("{mirror} flipped"))
        };
        format!(
            "eight {} | {} | {} | {} | {} | {} | {} | {}",
            ids.e,
            ids.se,
            ids.s,
            west(&ids.sw, &ids.se),
            west(&ids.w, &ids.e),
            west(&ids.nw, &ids.ne),
            ids.n,
            ids.ne
        )
    }
}

impl Serialize for EightClips {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.prefix {
            Some(prefix) => serializer.serialize_str(prefix),
            None => self.ids.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for EightClips {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct EightVisitor;

        impl<'de> Visitor<'de> for EightVisitor {
            type Value = EightClips;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(
                    "a prefix, or { e, se, s, sw, w, nw, n, ne }, `sw`, `w` and `nw` optional",
                )
            }

            fn visit_str<E: de::Error>(self, prefix: &str) -> Result<EightClips, E> {
                if prefix.is_empty() {
                    return Err(E::custom("eight: a prefix, not empty"));
                }
                Ok(EightClips::by_prefix(prefix.to_owned()))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<EightClips, A::Error> {
                EightIds::deserialize(de::value::MapAccessDeserializer::new(map)).map(|ids| {
                    EightClips {
                        prefix: None,
                        west: None,
                        ids,
                    }
                })
            }
        }

        deserializer.deserialize_any(EightVisitor)
    }
}

/// Aim poses as one strip's frames a side, as data writes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AimStrip {
    right: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    left: Option<String>,
    #[serde(default, skip_serializing_if = "Start::is_down")]
    from: Start,
}

/// Where a strip's frames start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Start {
    /// Its first frame is straight down, its last straight up.
    #[default]
    Down,
    /// Its first frame is straight up, its last straight down.
    Up,
}

impl Start {
    /// Whether it is the default, which data leaves unwritten.
    #[allow(clippy::trivially_copy_pass_by_ref)]
    fn is_down(&self) -> bool {
        *self == Start::Down
    }
}

/// A clip set by facing or by the aim, as data writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct ClipSet {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    left: Option<String>,
    right: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    up: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    down: Option<String>,
    #[serde(skip_serializing_if = "Side::is_facing")]
    side: Side,
}

/// What a clip set picks its entry by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Side {
    /// The way the entity faces.
    #[default]
    Facing,
    /// The entity's aim, else its facing.
    Aim,
}

impl Side {
    /// Whether it is the default, which data leaves unwritten.
    #[allow(clippy::trivially_copy_pass_by_ref)]
    fn is_facing(&self) -> bool {
        *self == Side::Facing
    }
}

impl Clips {
    /// One animation, whichever way the entity faces.
    #[must_use]
    pub fn one(id: impl Into<String>) -> Self {
        Self {
            kind: ClipsKind::One(id.into()),
        }
    }

    /// An animation for each side: `left` while the entity faces left,
    /// `right` while it faces right, and the last side's while it faces up
    /// or down.
    #[must_use]
    pub fn sides(left: impl Into<String>, right: impl Into<String>) -> Self {
        Self {
            kind: ClipsKind::Set(ClipSet {
                left: Some(left.into()),
                right: right.into(),
                up: None,
                down: None,
                side: Side::Facing,
            }),
        }
    }

    /// One animation for both sides: `right` while the entity faces right,
    /// the same flipped (its `SpriteFlip`) while it faces left, for art
    /// drawn facing right.
    #[must_use]
    pub fn mirrored(right: impl Into<String>) -> Self {
        Self {
            kind: ClipsKind::Set(ClipSet {
                left: None,
                right: right.into(),
                up: None,
                down: None,
                side: Side::Facing,
            }),
        }
    }

    /// An animation for each of four ways the entity faces, by its
    /// direction's dominant axis.
    #[must_use]
    pub fn four(
        left: impl Into<String>,
        right: impl Into<String>,
        up: impl Into<String>,
        down: impl Into<String>,
    ) -> Self {
        Self {
            kind: ClipsKind::Set(ClipSet {
                left: Some(left.into()),
                right: right.into(),
                up: Some(up.into()),
                down: Some(down.into()),
                side: Side::Facing,
            }),
        }
    }

    /// An animation for each of the screen's eight directions, `ids` by
    /// screen compass on a y-down screen: east, south-east, south,
    /// south-west, west, north-west, north and north-east. It shows the one
    /// whose 45° sector holds the way the entity faces as drawn, its facing
    /// else its velocity, and writes its `SpriteFlip` unflipped while it
    /// shows, so no frame of it mirrors.
    #[must_use]
    pub fn eight(ids: [impl Into<String>; 8]) -> Self {
        let [e, se, s, sw, w, nw, n, ne] = ids.map(Into::into);
        Self {
            kind: ClipsKind::Eight(Box::new(EightClips {
                prefix: None,
                west: None,
                ids: EightIds {
                    e,
                    se,
                    s,
                    sw: Some(sw),
                    w: Some(w),
                    nw: Some(nw),
                    n,
                    ne,
                },
            })),
        }
    }

    /// The eight-way set `prefix` names, as data's `"eight": "<prefix>"`:
    /// `<prefix>_e`, `_se`, `_s`, `_sw`, `_w`, `_nw`, `_n` and `_ne`, picked
    /// as [`eight`](Self::eight)'s. The load checks the east side's and
    /// the middle's five; a west-side sector whose animation the manifest
    /// lacks shows its east-side mirror's with its `SpriteFlip` flipped,
    /// `_se` for `_sw`, `_e` for `_w` and `_ne` for `_nw`, so art drawn
    /// facing east needs only the five.
    #[must_use]
    pub fn eight_prefixed(prefix: impl Into<String>) -> Self {
        Self {
            kind: ClipsKind::Eight(Box::new(EightClips::by_prefix(prefix.into()))),
        }
    }

    /// An [`eight_prefixed`](Self::eight_prefixed) set whose west side is
    /// drawn for itself facing east, as data's `"west": "<prefix>"` beside
    /// `"eight"`: `<prefix>_se`, `_e` and `_ne` show flipped for the
    /// south-west, the west and the north-west, so what may not change
    /// sides, a shield on the left arm, is drawn on the right one there.
    /// The load checks the three. Any other clip is left as it is.
    #[must_use]
    pub fn with_west(mut self, prefix: impl Into<String>) -> Self {
        if let ClipsKind::Eight(eight) = &mut self.kind
            && eight.prefix.is_some()
        {
            **eight = eight.as_ref().clone().with_west(prefix.into());
        }
        self
    }

    /// Aim poses: `ids` drawn facing right, from straight down to straight
    /// up, evenly spread over the half turn. The one nearest the elevation
    /// of the entity's [`Aim`](crate::Aim) direction, else its facing's,
    /// shows on the side it points to, flipped on the left as a
    /// [`mirrored`](Self::mirrored) set is; a straight-up or straight-down
    /// direction keeps the last side. Any state, rule or one-shot takes it.
    ///
    /// # Panics
    ///
    /// With fewer than two IDs.
    #[must_use]
    #[track_caller]
    pub fn aim(ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let ids: Vec<String> = ids.into_iter().map(Into::into).collect();
        assert!(
            ids.len() >= 2,
            "Clips::aim: two or more animation IDs (got {})",
            ids.len()
        );
        Self {
            kind: ClipsKind::Aim(ids),
        }
    }

    /// Aim poses as the frames of one strip, `right`, drawn facing right
    /// from straight down to straight up: the frame nearest the elevation
    /// of the entity's [`Aim`](crate::Aim) direction, else its facing's,
    /// shows held on the side it points to, flipped on the left as a
    /// [`mirrored`](Self::mirrored) set is; a straight-up or straight-down
    /// direction keeps the last side. Each pass writes the frame, its
    /// sprite and `playing` false, so a turn within the strip moves only
    /// the frame; leaving the pose is a change of clip, its own animation
    /// included. A strip with no frames shows nothing new.
    #[must_use]
    pub fn aim_strip(right: impl Into<String>) -> Self {
        Self {
            kind: ClipsKind::Strip(AimStrip {
                right: right.into(),
                left: None,
                from: Start::Down,
            }),
        }
    }

    /// Aim poses as a strip a side, as [`aim_strip`](Self::aim_strip):
    /// `left`'s frames on the left, drawn facing left, so no flip is
    /// written, as with [`sides`](Self::sides).
    #[must_use]
    pub fn aim_strips(left: impl Into<String>, right: impl Into<String>) -> Self {
        Self {
            kind: ClipsKind::Strip(AimStrip {
                right: right.into(),
                left: Some(left.into()),
                from: Start::Down,
            }),
        }
    }

    /// The clips, a strip's frames from straight up to straight down; any
    /// other clip is left as it is.
    #[must_use]
    pub fn from_up(mut self) -> Self {
        if let ClipsKind::Strip(strip) = &mut self.kind {
            strip.from = Start::Up;
        }
        self
    }

    /// The clips, a set picking by the entity's [`Aim`](crate::Aim)
    /// direction, else its facing's: its side the aim's whenever the aim
    /// leans either way, kept while it points straight up or down, and `up`
    /// and `down` by the aim's dominant axis. A one-shot of it keeps the aim
    /// its first frame read, so a gesture faces where it was cast. One
    /// animation and aim poses are left as they are.
    #[must_use]
    pub fn by_aim(mut self) -> Self {
        if let ClipsKind::Set(set) = &mut self.kind {
            set.side = Side::Aim;
        }
        self
    }

    /// Whether it is a set by the aim, whose one-shot keeps its first aim.
    fn keeps_its_aim(&self) -> bool {
        matches!(&self.kind, ClipsKind::Set(set) if set.side == Side::Aim)
    }

    /// Every animation ID it names, with its field under `field` (`move`,
    /// `move.left`, `clip.aim.1`), for a load's check.
    pub(crate) fn ids<'a>(&'a self, field: &'a str) -> Vec<(String, &'a str)> {
        match &self.kind {
            ClipsKind::One(id) => vec![(field.to_string(), id.as_str())],
            ClipsKind::Aim(ids) => ids
                .iter()
                .enumerate()
                .map(|(i, id)| (format!("{field}.aim.{i}"), id.as_str()))
                .collect(),
            ClipsKind::Strip(strip) => {
                let mut ids = vec![(format!("{field}.aim.right"), strip.right.as_str())];
                if let Some(left) = &strip.left {
                    ids.push((format!("{field}.aim.left"), left.as_str()));
                }
                ids
            }
            ClipsKind::Set(set) => {
                let mut ids = vec![(format!("{field}.right"), set.right.as_str())];
                if let Some(left) = &set.left {
                    ids.insert(0, (format!("{field}.left"), left.as_str()));
                }
                if let Some(up) = &set.up {
                    ids.push((format!("{field}.up"), up.as_str()));
                }
                if let Some(down) = &set.down {
                    ids.push((format!("{field}.down"), down.as_str()));
                }
                ids
            }
            ClipsKind::Eight(eight) => eight
                .needed()
                .map(|(name, id)| (format!("{field}.eight.{name}"), id))
                .collect(),
        }
    }

    /// The animation for `direction`, the way the entity faces or moves:
    /// a set's side by the dominant axis, `up` and `down` when it names them
    /// and the last side faced otherwise, a set by the aim reading `aim` in
    /// its place, its side as any lean of it; aim poses by `aim`'s
    /// elevation, on its side, and a strip by `aim`'s side. `left` is the
    /// last side, updated as the entity faces or aims left or right. With
    /// it comes the `SpriteFlip` to write, for a set or a strip without
    /// `left` and aim poses alone: flipped while it shows frames drawn
    /// facing right for the left side. An eight-way set picks the sector
    /// `direction` points into, its side as any lean of it, or at rest with
    /// no direction the side last faced (`w` or `e`), and writes the flip
    /// on while a west-side sector shows its east-side mirror, its own left
    /// out or, by a prefix, not in `registry`, and off otherwise. The
    /// caller passes each direction as drawn.
    fn pick(
        &self,
        direction: Vec2,
        aim: Vec2,
        left: &mut bool,
        registry: &AnimationRegistry,
    ) -> (&str, Option<bool>) {
        let set = match &self.kind {
            ClipsKind::One(id) => return (id, None),
            ClipsKind::Aim(ids) => return (pose(ids, aim, left), Some(*left)),
            ClipsKind::Eight(eight) => {
                if direction.x != 0.0 {
                    *left = direction.x < 0.0;
                }
                // At rest with no direction, the side last faced, as the
                // other kinds keep it.
                let direction = if direction != Vec2::ZERO && direction.is_finite() {
                    direction
                } else if *left {
                    Vec2::NEG_X
                } else {
                    Vec2::X
                };
                let (id, mirrored) = eight.pick(direction, registry);
                return (id, Some(mirrored));
            }
            ClipsKind::Strip(strip) => {
                if aim.x != 0.0 {
                    *left = aim.x < 0.0;
                }
                return match &strip.left {
                    Some(side) if *left => (side, None),
                    Some(_) => (&strip.right, None),
                    None => (&strip.right, Some(*left)),
                };
            }
            ClipsKind::Set(set) => set,
        };
        let direction = match set.side {
            Side::Facing => direction,
            // The aim's side whenever it leans, as a pose's.
            Side::Aim => {
                if aim.x != 0.0 {
                    *left = aim.x < 0.0;
                }
                aim
            }
        };
        let vertical = if direction.x.abs() >= direction.y.abs() {
            if direction.x != 0.0 {
                *left = direction.x < 0.0;
            }
            None
        } else if direction.y < 0.0 {
            set.up.as_deref()
        } else {
            set.down.as_deref()
        };
        match (vertical, &set.left) {
            (Some(vertical), None) => (vertical, Some(false)),
            (Some(vertical), Some(_)) => (vertical, None),
            (None, Some(side)) if *left => (side, None),
            (None, Some(_)) => (&set.right, None),
            (None, None) => (&set.right, Some(*left)),
        }
    }

    /// For a strip pose, the frame of a strip of `frames` nearest `aim`'s
    /// elevation, within its length: frame 0 of one with none. `None` for
    /// any other clip.
    fn strip_frame(&self, aim: Vec2, frames: usize) -> Option<usize> {
        let ClipsKind::Strip(strip) = &self.kind else {
            return None;
        };
        let Some(last) = frames.checked_sub(1) else {
            return Some(0);
        };
        let at = nearest(aim, last);
        Some(match strip.from {
            Start::Down => at,
            Start::Up => last - at,
        })
    }

    /// The clip in a line, for inspector rows.
    fn summary(&self) -> String {
        match &self.kind {
            ClipsKind::One(id) => id.clone(),
            ClipsKind::Aim(ids) => format!("aim {}", ids.join(" | ")),
            ClipsKind::Strip(strip) => {
                let left = strip
                    .left
                    .clone()
                    .unwrap_or_else(|| format!("{} flipped", strip.right));
                let from = match strip.from {
                    Start::Down => "down",
                    Start::Up => "up",
                };
                format!("aim strip {left} | {} from {from}", strip.right)
            }
            ClipsKind::Set(set) => {
                let left = set
                    .left
                    .clone()
                    .unwrap_or_else(|| format!("{} flipped", set.right));
                let sides = match (&set.up, &set.down) {
                    (Some(up), Some(down)) => format!("{left} | {} | {up} | {down}", set.right),
                    (Some(up), None) => format!("{left} | {} | {up} | -", set.right),
                    (None, Some(down)) => format!("{left} | {} | - | {down}", set.right),
                    (None, None) => format!("{left} | {}", set.right),
                };
                match set.side {
                    Side::Facing => sides,
                    Side::Aim => format!("{sides} by aim"),
                }
            }
            ClipsKind::Eight(eight) => eight.summary(),
        }
    }
}

/// The pose of `ids`, drawn facing right from straight down to straight up,
/// nearest `aim`'s elevation; `left` follows `aim`'s side, kept while it
/// points straight up or down.
fn pose<'a>(ids: &'a [String], aim: Vec2, left: &mut bool) -> &'a str {
    if aim.x != 0.0 {
        *left = aim.x < 0.0;
    }
    &ids[nearest(aim, ids.len() - 1)]
}

/// Of `last + 1` poses evenly spread from straight down (0) to straight up
/// (`last`), the one nearest `aim`'s elevation.
fn nearest(aim: Vec2, last: usize) -> usize {
    // y points down: up is a negative y.
    let elevation = (-aim.y).atan2(aim.x.abs());
    let at = ((elevation + FRAC_PI_2) / PI * last as f32).round();
    (at.max(0.0) as usize).min(last)
}

impl From<&str> for Clips {
    fn from(id: &str) -> Self {
        Self::one(id)
    }
}

impl From<String> for Clips {
    fn from(id: String) -> Self {
        Self::one(id)
    }
}

/// Aim poses as data writes them.
#[derive(Serialize)]
struct AimForm<'a> {
    aim: &'a [String],
}

/// A strip a side as data writes it.
#[derive(Serialize)]
struct StripForm<'a> {
    aim: &'a AimStrip,
}

/// An eight-way set as data writes it.
#[derive(Serialize)]
struct EightForm<'a> {
    eight: &'a EightClips,
    #[serde(skip_serializing_if = "Option::is_none")]
    west: Option<&'a str>,
}

/// What `aim` holds: poses by their IDs, or a strip a side.
enum AimField {
    Poses(Vec<String>),
    Strip(AimStrip),
}

impl<'de> Deserialize<'de> for AimField {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct AimVisitor;

        impl<'de> Visitor<'de> for AimVisitor {
            type Value = AimField;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a list of animation IDs, or { right, left, from }")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<AimField, A::Error> {
                Vec::<String>::deserialize(de::value::SeqAccessDeserializer::new(seq))
                    .map(AimField::Poses)
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<AimField, A::Error> {
                AimStrip::deserialize(de::value::MapAccessDeserializer::new(map))
                    .map(AimField::Strip)
            }
        }

        deserializer.deserialize_any(AimVisitor)
    }
}

/// A clip's object form, before its fields are checked: a set's sides, or
/// aim poses or strips alone, or an eight-way set alone.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipsForm {
    #[serde(default)]
    left: Option<String>,
    #[serde(default)]
    right: Option<String>,
    #[serde(default)]
    up: Option<String>,
    #[serde(default)]
    down: Option<String>,
    #[serde(default)]
    aim: Option<AimField>,
    #[serde(default)]
    side: Option<Side>,
    #[serde(default)]
    eight: Option<EightClips>,
    #[serde(default)]
    west: Option<String>,
}

impl ClipsForm {
    fn into_clips<E: de::Error>(self) -> Result<Clips, E> {
        if let Some(west) = &self.west
            && (west.is_empty()
                || self
                    .eight
                    .as_ref()
                    .is_none_or(|eight| eight.prefix.is_none()))
        {
            return Err(E::custom("west: a prefix, not empty, beside `eight`'s"));
        }
        if let Some(eight) = self.eight {
            if self.left.is_some()
                || self.right.is_some()
                || self.up.is_some()
                || self.down.is_some()
                || self.aim.is_some()
                || self.side.is_some()
            {
                return Err(E::custom(
                    "eight: alone, without left, right, up, down, aim or side",
                ));
            }
            let eight = match self.west {
                Some(west) => eight.with_west(west),
                None => eight,
            };
            return Ok(Clips {
                kind: ClipsKind::Eight(Box::new(eight)),
            });
        }
        let Some(aim) = self.aim else {
            let Some(right) = self.right else {
                return Err(E::missing_field("right"));
            };
            return Ok(Clips {
                kind: ClipsKind::Set(ClipSet {
                    left: self.left,
                    right,
                    up: self.up,
                    down: self.down,
                    side: self.side.unwrap_or_default(),
                }),
            });
        };
        if self.left.is_some()
            || self.right.is_some()
            || self.up.is_some()
            || self.down.is_some()
            || self.side.is_some()
        {
            return Err(E::custom(
                "aim: alone, without left, right, up, down or side",
            ));
        }
        let ids = match aim {
            AimField::Poses(ids) => ids,
            AimField::Strip(strip) => {
                return Ok(Clips {
                    kind: ClipsKind::Strip(strip),
                });
            }
        };
        if ids.len() < 2 {
            return Err(E::custom(format!(
                "aim: two or more animation IDs (got {})",
                ids.len()
            )));
        }
        Ok(Clips {
            kind: ClipsKind::Aim(ids),
        })
    }
}

impl Serialize for Clips {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match &self.kind {
            ClipsKind::One(id) => serializer.serialize_str(id),
            ClipsKind::Set(set) => set.serialize(serializer),
            ClipsKind::Aim(ids) => AimForm { aim: ids }.serialize(serializer),
            ClipsKind::Strip(strip) => StripForm { aim: strip }.serialize(serializer),
            ClipsKind::Eight(eight) => EightForm {
                eight,
                west: eight.west.as_deref(),
            }
            .serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for Clips {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ClipsVisitor;

        impl<'de> Visitor<'de> for ClipsVisitor {
            type Value = Clips;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(
                    "an animation ID, { left, right, up, down } of animation IDs, or { aim: [..] } or { aim: { right, left, from } }, or { eight: { e, se, s, sw, w, nw, n, ne } } or { eight: \"<prefix>\", west: \"<prefix>\" }",
                )
            }

            fn visit_str<E: de::Error>(self, id: &str) -> Result<Clips, E> {
                Ok(Clips::one(id))
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Clips, A::Error> {
                ClipsForm::deserialize(de::value::MapAccessDeserializer::new(map))?.into_clips()
            }
        }

        deserializer.deserialize_any(ClipsVisitor)
    }
}

/// What a character is doing, by which its clip is picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum State {
    #[default]
    Idle,
    Move,
    Rise,
    Fall,
}

impl State {
    /// The motion names, as data writes them.
    const NAMES: &'static [&'static str] = &["idle", "move", "rise", "fall"];

    fn name(self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Move => "move",
            State::Rise => "rise",
            State::Fall => "fall",
        }
    }

    fn named(name: &str) -> Option<Self> {
        match name {
            "idle" => Some(State::Idle),
            "move" => Some(State::Move),
            "rise" => Some(State::Rise),
            "fall" => Some(State::Fall),
            _ => None,
        }
    }
}

/// A [`CharacterAnimator`]'s rule: while the entity's tags pass its
/// filter, while its motion is its own, or while both hold, its clip shows
/// over the motion state's. The first rule that passes picks; a one-shot
/// ([`CharacterAnimator::play`]) wins over every rule. A state a game sets
/// is a tag it inserts, `state.charging` by convention, so the rules, the
/// looks and the hit filters read one vocabulary.
///
/// Data form, an entry of a `character_animator`'s `rules`:
/// `{ "when": { "all": ["state.charging"] }, "motion": "idle", "clip": "brute_charge" }`,
/// each with `when` or `motion` or both, `motion` one of `idle`, `move`,
/// `rise` and `fall`, `clip` a [`Clips`]; the load checks the tags and IDs.
///
/// # Examples
///
/// ```
/// use tungsten_kit::{ClipRule, TagFilter};
///
/// let charge = ClipRule::when(TagFilter::new().all(["state.charging"]), "brute_charge").with_motion("idle");
/// let data = serde_json::to_value(&charge).unwrap();
/// assert_eq!(data["motion"], "idle");
/// assert_eq!(serde_json::from_value::<ClipRule>(data).unwrap(), charge);
/// assert!(serde_json::from_str::<ClipRule>(r#"{ "clip": "brute_charge" }"#).is_err(), "when or motion");
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "ClipRuleFields", into = "ClipRuleFields")]
pub struct ClipRule {
    when: Option<TagFilter>,
    motion: Option<State>,
    clips: Clips,
}

impl ClipRule {
    /// A rule showing `clips` while the entity's tags pass `when`.
    #[must_use]
    pub fn when(when: TagFilter, clips: impl Into<Clips>) -> Self {
        Self {
            when: Some(when),
            motion: None,
            clips: clips.into(),
        }
    }

    /// A rule showing `clips` while the entity's motion is `motion`:
    /// `"idle"`, `"move"`, `"rise"` or `"fall"`.
    ///
    /// # Panics
    ///
    /// When `motion` names none of the four.
    #[must_use]
    #[track_caller]
    pub fn motion(motion: &str, clips: impl Into<Clips>) -> Self {
        Self {
            when: None,
            motion: Some(motion_named("ClipRule::motion", motion)),
            clips: clips.into(),
        }
    }

    /// The rule, also needing the entity's motion to be `motion`.
    ///
    /// # Panics
    ///
    /// When `motion` names none of `idle`, `move`, `rise` and `fall`.
    #[must_use]
    #[track_caller]
    pub fn with_motion(mut self, motion: &str) -> Self {
        self.motion = Some(motion_named("ClipRule::with_motion", motion));
        self
    }

    /// Whether the rule passes an entity with `tags` in `state`.
    fn passes(&self, tags: Option<&Tags>, state: State) -> bool {
        self.motion.is_none_or(|motion| motion == state)
            && self.when.as_ref().is_none_or(|when| when.matches(tags))
    }
}

#[track_caller]
fn motion_named(method: &str, name: &str) -> State {
    State::named(name).unwrap_or_else(|| {
        panic!("{method}: `{name}` is not a motion (`idle`, `move`, `rise` or `fall`)")
    })
}

/// A rule as its own data writes it, before its fields are checked.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipRuleFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    when: Option<TagFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    motion: Option<State>,
    clip: Clips,
}

/// The check every rule's form shares: `when`, `motion` or both.
fn rule_needs(when: bool, motion: bool) -> Result<(), String> {
    if when || motion {
        Ok(())
    } else {
        Err("a rule needs `when`, `motion` or both".to_string())
    }
}

impl TryFrom<ClipRuleFields> for ClipRule {
    type Error = String;

    fn try_from(fields: ClipRuleFields) -> Result<Self, Self::Error> {
        rule_needs(fields.when.is_some(), fields.motion.is_some())?;
        Ok(Self {
            when: fields.when,
            motion: fields.motion,
            clips: fields.clip,
        })
    }
}

impl From<ClipRule> for ClipRuleFields {
    fn from(rule: ClipRule) -> Self {
        Self {
            when: rule.when,
            motion: rule.motion,
            clip: rule.clips,
        }
    }
}

/// A rule as a scene writes it: its filter's names kept in the written
/// order, so a load's error names them as written.
#[derive(Serialize, Deserialize)]
#[serde(try_from = "ClipRuleDefFields")]
struct ClipRuleDef {
    when: Option<TagFilterDef>,
    motion: Option<State>,
    clip: Clips,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ClipRuleDefFields {
    #[serde(default)]
    when: Option<TagFilterDef>,
    #[serde(default)]
    motion: Option<State>,
    clip: Clips,
}

impl TryFrom<ClipRuleDefFields> for ClipRuleDef {
    type Error = String;

    fn try_from(fields: ClipRuleDefFields) -> Result<Self, Self::Error> {
        rule_needs(fields.when.is_some(), fields.motion.is_some())?;
        Ok(Self {
            when: fields.when,
            motion: fields.motion,
            clip: fields.clip,
        })
    }
}

impl From<ClipRuleDef> for ClipRule {
    fn from(def: ClipRuleDef) -> Self {
        Self {
            when: def.when.map(TagFilter::from),
            motion: def.motion,
            clips: def.clip,
        }
    }
}

/// A clip shown once over the state's: its clips, the game milliseconds it
/// has shown at the entity's animation speed, whether a pass started it,
/// and for a set by the aim the aim its first pass read, which it keeps.
#[derive(Debug, Clone, PartialEq)]
struct OneShot {
    clips: Clips,
    shown_ms: f32,
    started: bool,
    aim: Option<Vec2>,
}

/// Picks its entity's animation clip each frame by what the entity is
/// doing: `rise` or `fall` while a
/// [`PlatformerController`](crate::PlatformerController) is off the ground,
/// by its velocity's sign; `move` at its minimum speed or faster; else
/// `idle`. A platformer standing on a kinematic body with a `Velocity`, its
/// controller's [`ground`](crate::PlatformerController::ground), counts its
/// own velocity, the body's taken off, for its state and its side: a rider
/// standing still on a moving deck idles. A state's clip is one animation,
/// or a set ([`Clips`]) whose entry is picked by the entity's
/// [`Facing`](crate::Facing) by its dominant axis, else by its velocity's
/// side, an eight-way set's by its sector; under the isometric view each
/// by the direction as drawn. `move`, `rise` and `fall` fall back to `idle`
/// when not given. A
/// strip pose ([`Clips::aim_strip`]) holds its frame: each pass writes the
/// frame nearest the aim, its sprite and `playing` false, over another
/// writer's clip too.
/// Its [`ClipRule`]s pick over the motion state's clip by the entity's tags
/// and motion, the first that passes. A one-shot
/// ([`play`](Self::play)), such as a landing, a hurt or an attack a cue's
/// `clip` action or an ability's `clip` plays, shows once over both. While
/// the entity's tags pass its `hold` filter, its clip holds its frame
/// (`AnimationState::playing` false), a one-shot's count with it, and a
/// clip picked meanwhile starts held; an animator with a hold owns its
/// entity's `playing`.
///
/// [`CharacterAnimatorPlugin`]'s system runs after the animation tick: on a
/// change of clip it replaces the entity's `AnimationState` and writes the
/// new clip's first frame into `Sprite.asset_id`, so the frame that picks a
/// clip shows its first frame however short, and the clip advances from
/// the next frame. It needs an `AnimationRegistry` and a `Sprite`, and works
/// on children.
///
/// Scene name `character_animator`:
/// `{ "idle": "hero_idle", "move": "hero_run", "rise": "hero_jump", "fall": "hero_fall", "min_speed": 10, "rules": [{ "when": { "all": ["state.charging"] }, "clip": "hero_charge" }], "hold": { "all": ["state.frozen"] } }`,
/// each clip an animation ID, a set by facing, an eight-way set or aim
/// poses, `idle` needed,
/// `min_speed` in world pixels per second, 10 by default, and `rules` and
/// `hold` none by default; the load checks every ID against the manifest's
/// animations, naming the field (`move.left`), and each rule's tags and
/// the hold's. It is data: a game's save can hold it, but a one-shot.
///
/// # Examples
///
/// ```
/// use glam::Vec2;
/// use tungsten_core::assets::AnimationFrame;
/// use tungsten_core::physics::Velocity;
/// use tungsten_core::{
///     AnimationData, AnimationRegistry, AnimationState, Plugin, Schedule, Sprite,
///     SpriteAssetId, Stage, World,
/// };
/// use tungsten_kit::{CharacterAnimator, CharacterAnimatorPlugin, Clips};
///
/// let clip = |first: u32| AnimationData {
///     looping: true,
///     frames: vec![AnimationFrame { sprite: SpriteAssetId::new(first), duration_ms: 100, sound: None }],
/// };
/// let mut clips = AnimationRegistry::new();
/// for (id, first) in [("hero_idle", 0), ("hero_run_left", 1), ("hero_run_right", 2)] {
///     clips.insert(id.to_string(), clip(first));
/// }
/// let mut world = World::new();
/// world.insert_resource(clips);
/// let mut schedule = Schedule::new();
/// CharacterAnimatorPlugin.build(&mut schedule, &mut world);
/// schedule.resolve().unwrap();
///
/// let animator = CharacterAnimator::new("hero_idle")
///     .with_move(Clips::sides("hero_run_left", "hero_run_right"))
///     .with_min_speed(20.0);
/// assert_eq!(animator.state(), "idle", "idle until its first frame");
/// let hero = world.spawn_with((animator, Velocity(Vec2::new(-90.0, 0.0)), Sprite::new(SpriteAssetId::new(0))));
/// schedule.run_stage(Stage::PostUpdate, &mut world, |_, _| {});
/// // Running left: the left clip, its first frame shown at once.
/// assert_eq!(world.get::<CharacterAnimator>(hero).unwrap().state(), "move");
/// assert_eq!(world.get::<AnimationState>(hero).unwrap().animation_id, "hero_run_left");
/// assert_eq!(world.get::<Sprite>(hero).unwrap().asset_id, SpriteAssetId::new(1));
///
/// let saved = serde_json::to_string(world.get::<CharacterAnimator>(hero).unwrap()).unwrap();
/// let loaded: CharacterAnimator = serde_json::from_str(&saved).unwrap();
/// assert_eq!(&loaded, world.get::<CharacterAnimator>(hero).unwrap());
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "CharacterAnimatorFields", into = "CharacterAnimatorFields")]
pub struct CharacterAnimator {
    idle: Clips,
    moving: Option<Clips>,
    rise: Option<Clips>,
    fall: Option<Clips>,
    min_speed: f32,
    /// In order: the first that passes picks over the motion state's clip.
    rules: Vec<ClipRule>,
    /// While the entity's tags pass it, the clip holds its frame.
    hold: Option<TagFilter>,
    /// The state at its last frame.
    state: State,
    /// The animation it showed at its last frame; `None` when the next pass
    /// shows its pick from its first frame.
    clip: Option<String>,
    /// Whether the entity last faced left, for a set without `up` and
    /// `down`.
    left: bool,
    /// The clip shown once over the rest; unsaved presentation.
    one_shot: Option<OneShot>,
    /// Whether its last frame showed a strip pose, which leaving changes
    /// the clip even to its own animation; unsaved presentation.
    posed: bool,
}

/// An animator as a save writes it, before its values are checked.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CharacterAnimatorFields {
    idle: Clips,
    #[serde(rename = "move", default, skip_serializing_if = "Option::is_none")]
    moving: Option<Clips>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rise: Option<Clips>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fall: Option<Clips>,
    #[serde(default = "default_min_speed")]
    min_speed: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    rules: Vec<ClipRule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hold: Option<TagFilter>,
    #[serde(default)]
    state: State,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    clip: Option<String>,
    #[serde(default)]
    left: bool,
}

fn default_min_speed() -> f32 {
    DEFAULT_MIN_SPEED
}

impl TryFrom<CharacterAnimatorFields> for CharacterAnimator {
    type Error = String;

    fn try_from(fields: CharacterAnimatorFields) -> Result<Self, Self::Error> {
        if !(fields.min_speed.is_finite() && fields.min_speed >= 0.0) {
            return Err(format!(
                "min_speed: must be finite and >= 0 (got {})",
                fields.min_speed
            ));
        }
        Ok(Self {
            idle: fields.idle,
            moving: fields.moving,
            rise: fields.rise,
            fall: fields.fall,
            min_speed: fields.min_speed,
            rules: fields.rules,
            hold: fields.hold,
            state: fields.state,
            clip: fields.clip,
            left: fields.left,
            one_shot: None,
            posed: false,
        })
    }
}

impl From<CharacterAnimator> for CharacterAnimatorFields {
    fn from(animator: CharacterAnimator) -> Self {
        Self {
            idle: animator.idle,
            moving: animator.moving,
            rise: animator.rise,
            fall: animator.fall,
            min_speed: animator.min_speed,
            rules: animator.rules,
            hold: animator.hold,
            state: animator.state,
            clip: animator.clip,
            left: animator.left,
        }
    }
}

impl CharacterAnimator {
    /// An animator that shows `idle` in every state, moving from 10 world
    /// pixels per second, until the builders give the others.
    #[must_use]
    pub fn new(idle: impl Into<Clips>) -> Self {
        Self {
            idle: idle.into(),
            moving: None,
            rise: None,
            fall: None,
            min_speed: DEFAULT_MIN_SPEED,
            rules: Vec::new(),
            hold: None,
            state: State::Idle,
            clip: None,
            left: false,
            one_shot: None,
            posed: false,
        }
    }

    /// The animator, with `rule` after its others.
    #[must_use]
    pub fn with_rule(mut self, rule: ClipRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// The animator, holding its clip's frame while the entity's tags pass
    /// `hold`: the clip stands, a one-shot's count with it, and a clip
    /// picked meanwhile starts held; it plays on once they stop passing.
    /// The animator then owns the entity's `AnimationState::playing`.
    #[must_use]
    pub fn with_hold(mut self, hold: TagFilter) -> Self {
        self.hold = Some(hold);
        self
    }

    /// Shows `clips` once over the state's clip and every rule, from its
    /// first frame, for its length: its frames' durations at the entity's
    /// animation speed, counted by the game clock, so a pause holds it.
    /// Then the state's clip shows from its first frame. A play during one
    /// restarts with the new clip, the same one included. A set by the aim
    /// ([`Clips::by_aim`]) keeps the aim its first frame reads to its end.
    /// Unsaved: a load shows the state's clip.
    pub fn play(&mut self, clips: impl Into<Clips>) {
        self.one_shot = Some(OneShot {
            clips: clips.into(),
            shown_ms: 0.0,
            started: false,
            aim: None,
        });
        self.clip = None;
    }

    /// Ends the one-shot, if one plays: the state's clip shows from its
    /// first frame at the next pass.
    pub fn stop(&mut self) {
        if self.one_shot.take().is_some() {
            self.clip = None;
        }
    }

    /// The one-shot playing, if any.
    #[must_use]
    pub fn playing(&self) -> Option<&Clips> {
        self.one_shot.as_ref().map(|shot| &shot.clips)
    }

    /// The animator, showing `clips` while the entity moves.
    #[must_use]
    pub fn with_move(mut self, clips: impl Into<Clips>) -> Self {
        self.moving = Some(clips.into());
        self
    }

    /// The animator, showing `clips` while a platformer rises.
    #[must_use]
    pub fn with_rise(mut self, clips: impl Into<Clips>) -> Self {
        self.rise = Some(clips.into());
        self
    }

    /// The animator, showing `clips` while a platformer falls.
    #[must_use]
    pub fn with_fall(mut self, clips: impl Into<Clips>) -> Self {
        self.fall = Some(clips.into());
        self
    }

    /// The animator, moving from `speed` world pixels per second.
    ///
    /// # Panics
    ///
    /// When `speed` is not finite and at least 0.
    #[must_use]
    #[track_caller]
    pub fn with_min_speed(mut self, speed: f32) -> Self {
        assert!(
            speed.is_finite() && speed >= 0.0,
            "CharacterAnimator::with_min_speed: speed must be finite and >= 0 (got {speed})"
        );
        self.min_speed = speed;
        self
    }

    /// What the entity was doing at its last frame: `"idle"`, `"move"`,
    /// `"rise"` or `"fall"`.
    #[must_use]
    pub fn state(&self) -> &'static str {
        self.state.name()
    }

    /// The clips of `state`: its own, else the idle ones.
    fn clips(&self, state: State) -> &Clips {
        let own = match state {
            State::Idle => None,
            State::Move => self.moving.as_ref(),
            State::Rise => self.rise.as_ref(),
            State::Fall => self.fall.as_ref(),
        };
        own.unwrap_or(&self.idle)
    }
}

/// Registers the `character_animator` scene component and
/// [`CHARACTER_ANIMATOR`] in the present phase, after
/// [`FACING`](crate::FACING) and [`ANIMATION_TICK`](crate::ANIMATION_TICK)
/// when they are registered, so it reads the frame's facing and replaces
/// the frame the tick showed. Its system picks every [`CharacterAnimator`]'s
/// clip once a frame.
#[derive(Debug, Default, Clone, Copy)]
pub struct CharacterAnimatorPlugin;

impl Plugin for CharacterAnimatorPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<CharacterAnimator>(world, "CharacterAnimator");
        let clip = |name: &'static str, doc: &'static str| {
            FieldDescription::new(name, FieldType::Object(CLIPS_FORM), doc)
        };
        describe(
            world,
            ComponentDescription::new(
                CHARACTER_ANIMATOR_COMPONENT,
                "Picks the entity's animation clip each frame: idle, move, rise or fall, by its facing when a clip is a set, its rules over that, a one-shot over both.",
            )
            .field(clip(
                "idle",
                "what it shows standing; the load checks each ID",
            ))
            .field(
                clip("move", "what it shows moving; `idle` when left out").default("null"),
            )
            .field(
                clip(
                    "rise",
                    "what a platformer shows rising; `idle` when left out",
                )
                .default("null"),
            )
            .field(
                clip(
                    "fall",
                    "what a platformer shows falling; `idle` when left out",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "min_speed",
                    FieldType::F32 {
                        min: Bound::Inclusive(0.0),
                        max: Bound::Open,
                    },
                    "world pixels per second from which it moves",
                )
                .default("10.0"),
            )
            .field(
                FieldDescription::new(
                    "rules",
                    FieldType::List(Box::new(FieldType::Shape(CLIP_RULE))),
                    "clips over the motion state's by the entity's tags and motion, the first that passes; the load checks each tag and ID",
                )
                .default("[]"),
            )
            .field(
                FieldDescription::new(
                    "hold",
                    FieldType::Filter,
                    "while the entity's tags pass it, its clip holds its frame, a clip picked meanwhile starting held; the load checks each tag",
                )
                .default("null"),
            )
            .genre(PLATFORMER)
            .genre(TOP_DOWN)
            .genre(RPG)
            .genre(ARPG)
            .sample(r#"{ "idle": "hero_idle" }"#)
            .roundtrip(round_trip::<CharacterAnimatorDef>),
        );
        describe_shape(
            world,
            ComponentDescription::new(
                CLIP_RULE,
                "A clip shown over the motion state's while the entity's tags pass `when`, its motion is `motion`, or both.",
            )
            .field(
                FieldDescription::new(
                    "when",
                    FieldType::Filter,
                    "the entity's tags, `state.*` by convention for a state the game sets; the load checks each",
                )
                .default("null"),
            )
            .field(
                FieldDescription::new(
                    "motion",
                    FieldType::Enum(State::NAMES),
                    "the motion state it needs",
                )
                .default("null"),
            )
            .field(clip("clip", "what it shows; the load checks each ID"))
            .sample(r#"{ "motion": "move", "clip": "hero_run" }"#)
            .roundtrip(round_trip::<ClipRuleDef>),
        );
        world.register_component_with_assets(
            CHARACTER_ANIMATOR_COMPONENT,
            |def: &CharacterAnimatorDef, world: &World| {
                for (i, rule) in def.rules.iter().enumerate() {
                    for (field, name) in rule.when.iter().flat_map(TagFilterDef::names) {
                        check_declared(world, &format!("rules.{i}.when.{field}"), name)?;
                    }
                }
                for (field, name) in def.hold.iter().flat_map(TagFilterDef::names) {
                    check_declared(world, &format!("hold.{field}"), name)?;
                }
                let clips = [
                    ("idle".to_string(), Some(&def.idle)),
                    ("move".to_string(), def.moving.as_ref()),
                    ("rise".to_string(), def.rise.as_ref()),
                    ("fall".to_string(), def.fall.as_ref()),
                ]
                .into_iter()
                .chain(
                    def.rules
                        .iter()
                        .enumerate()
                        .map(|(i, rule)| (format!("rules.{i}.clip"), Some(&rule.clip))),
                );
                for (field, clips) in clips {
                    let Some(clips) = clips else {
                        continue;
                    };
                    check_clips(world, &field, clips)?;
                }
                Ok(())
            },
            |def: CharacterAnimatorDef, _: &SpawnContext<'_>| {
                let mut animator = CharacterAnimator::new(def.idle).with_min_speed(def.min_speed);
                animator.moving = def.moving;
                animator.rise = def.rise;
                animator.fall = def.fall;
                animator.rules = def.rules.into_iter().map(ClipRule::from).collect();
                animator.hold = def.hold.map(TagFilter::from);
                (animator,)
            },
        );
        let mut entities = Vec::new();
        schedule.add(
            Phase::Present.stage(),
            Phase::Present
                .join(system(CHARACTER_ANIMATOR, move |world: &mut World| {
                    character_animator(world, &mut entities);
                }))
                .after_if_present(FACING)
                .after_if_present(ANIMATION_TICK),
        );
    }
}

/// `components.character_animator` as a scene writes it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CharacterAnimatorDef {
    idle: Clips,
    #[serde(rename = "move", default)]
    moving: Option<Clips>,
    #[serde(default)]
    rise: Option<Clips>,
    #[serde(default)]
    fall: Option<Clips>,
    #[serde(default = "default_min_speed", deserialize_with = "non_negative")]
    min_speed: f32,
    #[serde(default)]
    rules: Vec<ClipRuleDef>,
    #[serde(default)]
    hold: Option<TagFilterDef>,
}

/// The load's check of `clips` at `field`: each animation ID against the
/// manifest's animations, when the World has them.
pub(crate) fn check_clips(world: &World, field: &str, clips: &Clips) -> Result<(), MissingAsset> {
    let Some(registry) = world.get_resource::<AnimationRegistry>() else {
        return Ok(());
    };
    for (field, id) in clips.ids(field) {
        if registry.get(id).is_none() {
            return Err(MissingAsset::new(field, "animation", id));
        }
    }
    Ok(())
}

/// The game milliseconds clip `id` lasts at speed 1: its frames' durations
/// summed, 0 for an ID the registry lacks.
fn clip_ms(registry: &AnimationRegistry, id: &str) -> f32 {
    registry.get(id).map_or(0.0, |clip| {
        clip.frames
            .iter()
            .map(|frame| frame.duration_ms as f32)
            .sum()
    })
}

/// Picks every animator's clip for its entity's state and facing, a rule's
/// over it and a one-shot's over both; on a change, replaces its
/// `AnimationState` and shows the new clip's first frame; a stopped entity's
/// one-shot shows by the share of the frame it ran free. `entities` is the
/// frame's scratch list. Without an `AnimationRegistry` it does nothing.
fn character_animator(world: &mut World, entities: &mut Vec<Entity>) {
    let Some(registry) = world.remove_resource::<AnimationRegistry>() else {
        return;
    };
    let (step, delta) = world
        .get_resource::<Time>()
        .map_or((0.0, 0.0), |time| (time.fixed_step(), time.delta()));
    let stopping = world
        .get_resource::<HitStops>()
        .is_some_and(|stops| !stops.is_empty());
    let orientation = Orientation::of(world);
    entities.clear();
    entities.extend(
        world
            .query::<(Entity, &CharacterAnimator)>()
            .map(|(entity, _)| entity),
    );
    for &entity in entities.iter() {
        let controller = world.get::<PlatformerController>(entity);
        let airborne = controller.is_some_and(|controller| !controller.grounded());
        let velocity = own_velocity(world, entity, controller, step);
        let direction = world
            .get::<Facing>(entity)
            .map_or(velocity, Facing::direction);
        let aim = world
            .get::<Aim>(entity)
            .and_then(Aim::direction)
            .unwrap_or(direction);
        // The clips pick by the directions as drawn: the ground's own in
        // the plain view.
        let (direction, aim) = (orientation.to_view(direction), orientation.to_view(aim));
        let speed = world
            .get::<AnimationState>(entity)
            .map_or(1.0, AnimationState::speed);
        let share = if stopping {
            world.resource::<HitStops>().free_share(entity)
        } else {
            1.0
        };
        let (state, rule, held) = {
            let animator = world.get::<CharacterAnimator>(entity).unwrap();
            let state = if airborne {
                // y points down: a rise is a negative velocity.
                if velocity.y < 0.0 {
                    State::Rise
                } else {
                    State::Fall
                }
            } else if velocity.length() >= animator.min_speed && velocity != Vec2::ZERO {
                State::Move
            } else {
                State::Idle
            };
            let tags = (!animator.rules.is_empty() || animator.hold.is_some())
                .then(|| world.get::<Tags>(entity))
                .flatten();
            let rule = animator
                .rules
                .iter()
                .position(|rule| rule.passes(tags, state));
            // `Some` while the animator owns the clip's playing.
            let held = animator.hold.as_ref().map(|hold| hold.matches(tags));
            (state, rule, held)
        };
        let animator = world.get_mut::<CharacterAnimator>(entity).unwrap();
        animator.state = state;
        let mut left = animator.left;
        // A one-shot first: once its length has shown, the state's clip,
        // or a rule's, shows from its first frame.
        let mut shot_pick = None;
        let mut ended = false;
        if let Some(shot) = animator.one_shot.as_mut() {
            // A set by the aim keeps the aim its first pass read.
            if !shot.started && shot.clips.keeps_its_aim() {
                shot.aim = Some(aim);
            }
            let aim = shot.aim.unwrap_or(aim);
            let (id, flip) = shot.clips.pick(direction, aim, &mut left, &registry);
            let length = clip_ms(&registry, id);
            let frame = shot.clips.strip_frame(aim, frames_of(&registry, id));
            let id = id.to_owned();
            if shot.started && held != Some(true) {
                shot.shown_ms += delta.max(0.0) * 1000.0 * speed * share;
                ended = shot.shown_ms + ONE_SHOT_EPSILON_MS >= length;
            }
            shot.started = true;
            if !ended {
                shot_pick = Some((id, flip, frame));
            }
        }
        if ended {
            animator.one_shot = None;
            animator.clip = None;
        }
        let (id, flip, frame) = shot_pick.unwrap_or_else(|| {
            let clips = rule.map_or_else(|| animator.clips(state), |i| &animator.rules[i].clips);
            let (id, flip) = clips.pick(direction, aim, &mut left, &registry);
            let frame = clips.strip_frame(aim, frames_of(&registry, id));
            (id.to_owned(), flip, frame)
        });
        animator.left = left;
        // Leaving a strip pose changes the clip even to its own animation,
        // so no pose's hold outlives it.
        let posed = frame.is_some();
        let unchanged = animator.clip.as_deref() == Some(id.as_str()) && (posed || !animator.posed);
        animator.posed = posed;
        if !unchanged {
            animator.clip = Some(id.clone());
        }
        // A set without `left` turns the same frames by the sprite's flip,
        // which changes with no change of clip.
        if let Some(flip) = flip {
            write_flip(world, entity, flip);
        }
        if let Some(frame) = frame {
            hold_pose(world, entity, &registry, (id, frame), unchanged, speed);
            continue;
        }
        if unchanged {
            if let Some(held) = held
                && let Some(state) = world.get_mut::<AnimationState>(entity)
            {
                state.playing = !held;
            }
            continue;
        }
        let first = registry
            .get(&id)
            .and_then(|clip| clip.frames.first())
            .map(|frame| frame.sprite);
        // Redo 7.9: the entity's speed carries across its clip changes.
        let mut shown = AnimationState::new(id).with_speed(speed);
        if let Some(held) = held {
            shown.playing = !held;
        }
        world.insert(entity, shown);
        if let (Some(first), Some(sprite)) = (first, world.get_mut::<Sprite>(entity)) {
            sprite.asset_id = first;
        }
    }
    world.insert_resource(registry);
}

/// How many frames clip `id` has, 0 for an ID the registry lacks.
fn frames_of(registry: &AnimationRegistry, id: &str) -> usize {
    registry.get(id).map_or(0, |clip| clip.frames.len())
}

/// Shows strip pose `id`'s `frame` held on `entity`: into its state of that
/// clip, `unchanged`, the frame and `playing` false, holding back what
/// another writer gave it; else, over another writer's clip too, a fresh
/// state of the clip, so held, at `speed`. Then the frame's sprite, none
/// for a strip with no frames.
fn hold_pose(
    world: &mut World,
    entity: Entity,
    registry: &AnimationRegistry,
    (id, frame): (String, usize),
    unchanged: bool,
    speed: f32,
) {
    let sprite = registry
        .get(&id)
        .and_then(|clip| clip.frames.get(frame))
        .map(|frame| frame.sprite);
    match world.get_mut::<AnimationState>(entity) {
        Some(state) if unchanged && state.animation_id == id => {
            state.frame_index = frame as u32;
            state.accumulated_ms = 0.0;
            state.playing = false;
        }
        _ => {
            let mut shown = AnimationState::new(id).with_speed(speed);
            shown.frame_index = frame as u32;
            shown.playing = false;
            world.insert(entity, shown);
        }
    }
    if let (Some(sprite), Some(drawn)) = (sprite, world.get_mut::<Sprite>(entity)) {
        drawn.asset_id = sprite;
    }
}

/// The velocity `entity` moves at by itself: its own, less what the floor
/// its `controller` stands on carries it at.
pub(crate) fn own_velocity(
    world: &World,
    entity: Entity,
    controller: Option<&PlatformerController>,
    step: f32,
) -> Vec2 {
    let floor = controller
        .filter(|controller| controller.grounded())
        .and_then(PlatformerController::ground);
    velocity_of(world, entity, step) - floor.map_or(Vec2::ZERO, |floor| carry(world, floor))
}

/// The velocity `floor` carries what stands on it at: a kinematic body's
/// `Velocity`, else nothing.
fn carry(world: &World, floor: Entity) -> Vec2 {
    let kinematic = world
        .get::<RigidBody>(floor)
        .is_some_and(|body| body.kind == BodyKind::Kinematic);
    match world.get::<Velocity>(floor) {
        Some(velocity) if kinematic => velocity.0,
        _ => Vec2::ZERO,
    }
}

/// An entity's velocity: its `Velocity`, else its last step's move over the
/// step, else nothing.
fn velocity_of(world: &World, entity: Entity, step: f32) -> Vec2 {
    if let Some(velocity) = world.get::<Velocity>(entity) {
        return velocity.0;
    }
    match (
        world.get::<Position>(entity),
        world.get::<PrevPosition>(entity),
    ) {
        (Some(position), Some(prev)) if step > 0.0 => (position.0 - prev.0) / step,
        _ => Vec2::ZERO,
    }
}

impl Inspectable for CharacterAnimator {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let clips = match self.state {
            State::Idle => &self.idle,
            State::Move => self.moving.as_ref().unwrap_or(&self.idle),
            State::Rise => self.rise.as_ref().unwrap_or(&self.idle),
            State::Fall => self.fall.as_ref().unwrap_or(&self.idle),
        };
        vec![
            ("state", self.state.name().to_string()),
            (
                "clip",
                self.clip
                    .clone()
                    .unwrap_or_else(|| format!("none yet ({})", clips.summary())),
            ),
        ]
    }
}

#[cfg(test)]
#[path = "../tests/character.rs"]
mod tests;
