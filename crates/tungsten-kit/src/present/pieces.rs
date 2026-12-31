//! A body in pieces: what an entity is made of, wears and holds, each
//! piece's picture picked by the frame its body shows, and all of them
//! drawn as one stack over it (core's `SpriteLayers`). Nothing is spawned.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use tungsten_core::assets::data::DataStamp;
use tungsten_core::{
    AnimationRegistry, AssetRegistry, DataRef, DataRegistry, Entity, Inspectable, MissingAsset,
    Plugin, Schedule, SpawnContext, Sprite, SpriteAsset, SpriteAssetId, SpriteLayer, SpriteLayers,
    Time, World, system,
};

use crate::foundation::describe::{
    ARPG, Bound, ComponentDescription, FieldDescription, FieldType, RPG, describe, describe_kind,
    describe_shape, round_trip,
};
use crate::foundation::inspect::register_rows;
use crate::foundation::phases::{Phase, ensure_phases};
use crate::foundation::positive;
use crate::foundation::tags::{TagFilter, Tags};
use crate::lifecycle::hit_stop::{HIT_STOP_PRESENT, HitStops};
use crate::present::animation::ANIMATION_TICK;
use crate::present::at_point::POINT_FOLLOW;
use crate::present::character::CHARACTER_ANIMATOR;

/// [`PiecesPlugin`]'s system, in the present phase after the animation
/// tick and the character animator, before the hit stop's present and the
/// point follower.
pub const PIECES_DRESS: &str = "pieces_dress";

/// The scene component's name and the data kind's, the kind's shape and
/// its loop's.
pub(crate) const PIECES: &str = "pieces";
const PIECE: &str = "piece";
const PIECE_LOOP: &str = "piece_loop";

/// The part the body itself is.
const BODY: &str = "body";

/// One piece of a body, a `pieces` entry: the pictures it shows on each
/// frame of whoever wears it ([`Pieces`]).
///
/// Data form, `sprite` alone needed: `{ "sprite": "hat", "at": "head",
/// "place": 11300, "parts": ["hat"], "dye": "cloth", "when": { "none":
/// ["bareheaded"] }, "loop": { "frames": 3, "seconds": 0.1 } }`.
///
/// - `sprite`: how its pictures' names start. The picture is
///   `<sprite>_<build>_<tail>`, else `<sprite>_<tail>`, and without either
///   it is not drawn, which is said once a name.
/// - `at`: a point of the body's frame. Without it the tail is the body's
///   own name past its `frames`, so a coat keeps the body's frame, its
///   anchor on the body's. With it the tail is what follows `at` in the
///   name of the frame's point, so the point `head_se_bowed` asks for
///   `hat_se_bowed`, and a point named `head` alone for the body's facing,
///   `hat_se`; its anchor stands on the point. Of two such points, `hand_se`
///   and `hand_off_se` for `hand`, it takes the one that goes on with the
///   body's facing, else the shorter. A frame without one shows none.
/// - `place`: where it stands from back to front, a higher one nearer, when
///   its picture's manifest entry has no `place` of its own; equal ones go
///   as they are worn.
/// - `parts`: the parts it stands in for. The last piece drawn of a part
///   has it, and an earlier one that names the same is not drawn: a helm
///   in place of the head. `body` is the body's own picture.
/// - `dye`: the wearer's colour of that name tints it.
/// - `when`: it shows while the wearer's tags pass.
/// - `loop`: its pictures end in `_0`, `_1` and on, each shown `seconds` of
///   the wearer's own time, which a hit stop holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Piece {
    sprite: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    at: Option<String>,
    #[serde(default)]
    place: i32,
    #[serde(default)]
    parts: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dye: Option<String>,
    #[serde(default)]
    when: TagFilter,
    #[serde(default, rename = "loop", skip_serializing_if = "Option::is_none")]
    cycle: Option<PieceLoop>,
}

/// A piece's loop: how many pictures it goes round, and the seconds each
/// shows.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PieceLoop {
    frames: std::num::NonZeroU32,
    #[serde(deserialize_with = "positive")]
    seconds: f32,
}

impl PieceLoop {
    /// The picture it shows at `time`, and the time it turns to the next.
    fn at(self, time: f64) -> (u64, f64) {
        let seconds = f64::from(self.seconds);
        let turns = (time / seconds).floor();
        (
            turns as u64 % u64::from(self.frames.get()),
            (turns + 1.0) * seconds,
        )
    }
}

/// A body and the pieces it wears, drawn as one: each frame its
/// [`Sprite`]'s picture and theirs fill its [`SpriteLayers`], so they
/// step, sort, flip, flash and tint together.
///
/// Its sprites are named `<frames>_<clip>_<facing>_<n>` and its clips
/// `<frames>_<clip>_<facing>`; while it shows a sprite of another name it
/// draws alone. Each piece it wears, a `pieces` entry ([`Piece`]) by ID,
/// finds its own picture for that frame, in this `build` when it has one.
/// Its `dyes` are the colours its pieces name, as a sprite's `color`, times
/// that colour. They are looked up again only when something they hang on
/// has changed.
///
/// Scene name `pieces`: `{ "frames": "person", "build": "lean", "wear":
/// ["smock", "hat"], "dyes": { "cloth": [120, 60, 50, 255] } }`, `frames`
/// alone needed; the load checks that a clip starts so, and each ID. It is
/// data, but the kit does not save it: a game that changes it in play
/// registers it as saved. One that takes it off takes the [`SpriteLayers`]
/// off with it, or the last stack stays.
///
/// # Examples
///
/// ```
/// use tungsten_kit::Pieces;
///
/// let porter = Pieces::new("person")
///     .with_piece("smock")
///     .with_piece("hat")
///     .with_dye("cloth", [120, 60, 50, 255]);
/// let data = serde_json::json!({
///     "frames": "person",
///     "wear": ["smock", "hat"],
///     "dyes": { "cloth": [120, 60, 50, 255] },
/// });
/// assert_eq!(serde_json::from_value::<Pieces>(data).unwrap(), porter);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pieces {
    frames: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    build: Option<String>,
    #[serde(default)]
    wear: Vec<String>,
    #[serde(default)]
    dyes: BTreeMap<String, [u8; 4]>,
}

impl Pieces {
    /// A body whose sprites' and clips' names start with `frames`, wearing
    /// nothing.
    #[must_use]
    pub fn new(frames: impl Into<String>) -> Self {
        Self {
            frames: frames.into(),
            ..Self::default()
        }
    }

    /// The body, of this build: a piece's picture for it goes before the
    /// one every build shares.
    #[must_use]
    pub fn with_build(mut self, build: impl Into<String>) -> Self {
        self.build = Some(build.into());
        self
    }

    /// The body, wearing the `pieces` entry `id` after the others.
    #[must_use]
    pub fn with_piece(mut self, id: impl Into<String>) -> Self {
        self.wear.push(id.into());
        self
    }

    /// The body, the pieces that name the dye `name` tinted `color`.
    #[must_use]
    pub fn with_dye(mut self, name: impl Into<String>, color: [u8; 4]) -> Self {
        self.dyes.insert(name.into(), color);
        self
    }

    /// The IDs of the pieces it wears, in order.
    #[must_use]
    pub fn wear(&self) -> &[String] {
        &self.wear
    }
}

impl Inspectable for Pieces {
    fn inspect_rows(&self) -> Vec<(&'static str, String)> {
        let build = self.build.as_deref().unwrap_or("any build");
        vec![
            ("body", format!("{}, {build}", self.frames)),
            ("wear", self.wear.join(", ")),
        ]
    }
}

/// Registers the `pieces` data kind and scene component with their
/// descriptions, and [`PIECES_DRESS`] in the present phase.
#[derive(Debug, Default, Clone, Copy)]
pub struct PiecesPlugin;

impl Plugin for PiecesPlugin {
    fn build(&self, schedule: &mut Schedule, world: &mut World) {
        ensure_phases(schedule);
        register_rows::<Pieces>(world, "Pieces");
        world.register_data_kind_with_assets(PIECES, |piece: &Piece, world: &World| {
            piece.when.check(world, "when")
        });
        describe_pieces(world);
        world.register_component_with_assets(
            PIECES,
            check_pieces,
            |pieces: Pieces, _: &SpawnContext<'_>| (pieces,),
        );
        if !world.has_resource::<Wardrobe>() {
            world.insert_resource(Wardrobe::default());
        }
        schedule.add(
            Phase::Present.stage(),
            Phase::Present.join(
                system(PIECES_DRESS, pieces_dress)
                    .after_if_present(ANIMATION_TICK)
                    .after_if_present(CHARACTER_ANIMATOR)
                    .before_if_present(HIT_STOP_PRESENT)
                    .before_if_present(POINT_FOLLOW),
            ),
        );
    }
}

/// The load's check of a `pieces` component: its clips and each piece.
fn check_pieces(pieces: &Pieces, world: &World) -> Result<(), MissingAsset> {
    if let Some(clips) = world.get_resource::<AnimationRegistry>()
        && !clips
            .iter()
            .any(|(id, _)| past(id, &pieces.frames).is_some_and(|clip| !clip.is_empty()))
    {
        return Err(MissingAsset::new(
            "frames",
            "animation prefix",
            pieces.frames.as_str(),
        ));
    }
    for (i, id) in pieces.wear.iter().enumerate() {
        DataRef::<Piece>::by_id(id.as_str()).check(world, &format!("wear.{i}"))?;
    }
    Ok(())
}

/// What follows `start` in `name` and its `_`, empty for `start` alone;
/// `None` for a name that starts otherwise.
fn past<'a>(name: &'a str, start: &str) -> Option<&'a str> {
    let rest = name.strip_prefix(start)?;
    if rest.is_empty() {
        Some(rest)
    } else {
        rest.strip_prefix('_')
    }
}

/// What a holder's stack was made from, kept beside it.
#[derive(Debug, Default)]
struct Dressed {
    /// Its own time, in seconds: the game's less what hit stops held of it.
    time: f64,
    /// The time at which a loop of its next turns.
    turn: f64,
    frame: Option<SpriteAssetId>,
    sprites: u64,
    data: Option<DataStamp>,
    tags: Option<Tags>,
    pieces: Pieces,
}

/// The dresser's scratch, and what it has said is missing.
#[derive(Debug, Default)]
struct Wardrobe {
    holders: Vec<Entity>,
    missed: BTreeSet<String>,
}

/// Fills every holder's [`SpriteLayers`] for the frame its body shows; one
/// for whom nothing has changed keeps its own. A World with none runs no
/// query (`D-247`).
fn pieces_dress(world: &mut World) {
    if !world.has_any::<Pieces>() {
        return;
    }
    let mut wardrobe = std::mem::take(world.resource_mut::<Wardrobe>());
    wardrobe.holders.clear();
    wardrobe.holders.extend(
        world
            .query::<(Entity, &Pieces, &Sprite)>()
            .map(|(holder, _, _)| holder),
    );
    let delta = world.get_resource::<Time>().map_or(0.0, Time::delta);
    for &holder in &wardrobe.holders {
        if !world.has::<Dressed>(holder) || !world.has::<SpriteLayers>(holder) {
            world.insert_bundle(holder, (Dressed::default(), SpriteLayers::default()));
        }
        let mut dressed = std::mem::take(world.get_mut::<Dressed>(holder).unwrap());
        let share = world
            .get_resource::<HitStops>()
            .map_or(1.0, |stops| stops.free_share(holder));
        dressed.time += f64::from(delta * share);
        if let Some(layers) = dressed.dress(world, holder, &mut wardrobe.missed) {
            world.get_mut::<SpriteLayers>(holder).unwrap().0 = layers;
        }
        *world.get_mut::<Dressed>(holder).unwrap() = dressed;
    }
    *world.resource_mut::<Wardrobe>() = wardrobe;
}

impl Dressed {
    /// `holder`'s stack from the back to the front, or `None` while all it
    /// hangs on is as it was.
    fn dress(
        &mut self,
        world: &World,
        holder: Entity,
        missed: &mut BTreeSet<String>,
    ) -> Option<Vec<SpriteLayer>> {
        let assets = world.get_resource::<AssetRegistry>()?;
        let data = world.get_resource::<DataRegistry>()?;
        let pieces = world.get::<Pieces>(holder)?;
        let frame = world.get::<Sprite>(holder)?.asset_id;
        let tags = world.get::<Tags>(holder);
        if self.time < self.turn
            && self.frame == Some(frame)
            && self.sprites == assets.sprite_epoch()
            && self.data.as_ref() == Some(data.stamp())
            && self.tags.as_ref() == tags
            && self.pieces == *pieces
        {
            return None;
        }
        self.frame = Some(frame);
        self.sprites = assets.sprite_epoch();
        self.data = Some(data.stamp().clone());
        self.tags = tags.cloned();
        self.pieces.clone_from(pieces);
        self.turn = f64::INFINITY;
        let name = assets.sprite_name(frame).unwrap_or_default();
        let (Some(body), Some(own)) = (assets.sprite(frame), past(name, &pieces.frames)) else {
            return Some(Vec::new());
        };
        let facing = own
            .rsplit('_')
            .find(|part| !part.bytes().all(|byte| byte.is_ascii_digit()))
            .unwrap_or_default();
        let mut taken: Vec<&str> = Vec::new();
        let mut shown = Vec::with_capacity(pieces.wear.len() + 1);
        // From the last worn, which keeps the parts it stands in for.
        for id in pieces.wear.iter().rev() {
            let Some(piece) = data.get::<Piece>(id) else {
                miss(missed, format!("the piece `{id}`"));
                continue;
            };
            if !piece.when.matches(tags) || piece.parts.iter().any(|part| taken.contains(&&**part))
            {
                continue;
            }
            let (mut tail, spot) = match &piece.at {
                None => (own.to_owned(), body.anchor),
                Some(at) => {
                    let Some((tail, spot)) = body
                        .points
                        .iter()
                        .filter_map(|(name, &spot)| Some((past(name, at)?, spot)))
                        .min_by_key(|(tail, _)| (past(tail, facing).is_none(), tail.len()))
                    else {
                        continue;
                    };
                    let tail = if tail.is_empty() { facing } else { tail };
                    (tail.to_owned(), Some(spot))
                }
            };
            if let Some(cycle) = piece.cycle {
                let (n, turn) = cycle.at(self.time);
                tail = format!("{tail}_{n}");
                self.turn = self.turn.min(turn);
            }
            let Some((sprite, picture)) = piece.picture(assets, pieces.build.as_deref(), &tail)
            else {
                miss(missed, format!("the sprite `{}_{tail}`", piece.sprite));
                continue;
            };
            let dye = piece.dye.as_ref().and_then(|dye| pieces.dyes.get(dye));
            let layer = SpriteLayer {
                sprite,
                at: over(spot, picture.anchor),
                color: dye.copied().unwrap_or([255; 4]),
            };
            taken.extend(piece.parts.iter().map(String::as_str));
            shown.push((picture.place.unwrap_or(piece.place), layer));
        }
        if !taken.contains(&BODY) {
            shown.push((body.place.unwrap_or_default(), SpriteLayer::new(frame)));
        }
        shown.reverse();
        shown.sort_by_key(|&(place, _)| place);
        Some(shown.into_iter().map(|(_, layer)| layer).collect())
    }
}

impl Piece {
    /// Its picture for `tail`: `build`'s own, else the one all share.
    fn picture<'a>(
        &self,
        assets: &'a AssetRegistry,
        build: Option<&str>,
        tail: &str,
    ) -> Option<(SpriteAssetId, &'a SpriteAsset)> {
        let find = |name: String| {
            let id = assets.sprite_id(&name)?;
            Some((id, assets.sprite(id)?))
        };
        build
            .and_then(|build| find(format!("{}_{build}_{tail}", self.sprite)))
            .or_else(|| find(format!("{}_{tail}", self.sprite)))
    }
}

/// Where the top-left of a picture anchored at `anchor` stands in the
/// body's frame, the anchor on `spot`: the nearest texel.
fn over(spot: Option<[f32; 2]>, anchor: Option<[f32; 2]>) -> [i32; 2] {
    let ([x, y], [left, top]) = (spot.unwrap_or_default(), anchor.unwrap_or_default());
    [x - left, y - top].map(|gap| (gap + 0.5).floor() as i32)
}

/// Says once that `what` is missing, and whether it did now.
fn miss(missed: &mut BTreeSet<String>, what: String) -> bool {
    let new = !missed.contains(&what);
    if new {
        log::warn!("pieces: {what} is missing, so it is not drawn");
        missed.insert(what);
    }
    new
}

/// Describes the `pieces` kind and component, a piece and its loop.
fn describe_pieces(world: &mut World) {
    describe_kind(
        world,
        PIECES,
        "A piece of a body in the shape piece: the pictures it shows on each frame of whoever wears it.",
    );
    describe(
        world,
        ComponentDescription::new(
            PIECES,
            "Draws the entity's sprite and the pieces it wears as one body, each piece's picture picked by the frame the sprite shows, so they step, sort, flip, flash and tint together; unsaved, so a game that changes it in play registers it.",
        )
        .field(FieldDescription::new(
            "frames",
            FieldType::Text,
            "how its sprites' and clips' names start: `<frames>_<clip>_<facing>_<n>` and `<frames>_<clip>_<facing>`; the load checks that a clip does; it draws alone while it shows another sprite",
        ))
        .field(
            FieldDescription::new(
                "build",
                FieldType::Text,
                "a piece's picture for this build, `<sprite>_<build>_…`, goes before the one all builds share",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "wear",
                FieldType::List(Box::new(FieldType::Text)),
                "`pieces` IDs, over the body in this order where their places are equal; the load checks each",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "dyes",
                FieldType::Object("dye name → [r, g, b, a], each 0 to 255, as a sprite's `color`"),
                "the colours its pieces name, each times the sprite's own",
            )
            .default("{}"),
        )
        .genre(RPG)
        .genre(ARPG)
        .sample(r#"{ "frames": "person" }"#)
        .roundtrip(round_trip::<Pieces>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PIECE,
            "A piece of a body, a `pieces` entry: its picture is `<sprite>_<build>_<tail>`, else `<sprite>_<tail>`, the tail given by the body's frame.",
        )
        .field(FieldDescription::new(
            "sprite",
            FieldType::Text,
            "how its pictures' names start; a missing one is said once and not drawn",
        ))
        .field(
            FieldDescription::new(
                "at",
                FieldType::Text,
                "the start of a point's name on the body's frame: what follows it is the tail, the body's facing where nothing does, and the picture's anchor stands on it; of two, the one that goes on with the body's facing, else the shorter; none, none shown; without `at` the tail is the body's own name past `frames`, anchor on anchor",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "place",
                FieldType::I64 {
                    min: Some(i64::from(i32::MIN)),
                    max: Some(i64::from(i32::MAX)),
                },
                "from back to front, a higher one nearer, for a picture whose manifest entry has no `place`",
            )
            .default("0"),
        )
        .field(
            FieldDescription::new(
                "parts",
                FieldType::List(Box::new(FieldType::Text)),
                "the parts it stands in for, `body` the body's own picture: the last piece drawn of a part has it, and an earlier one that names it is not drawn",
            )
            .default("[]"),
        )
        .field(
            FieldDescription::new(
                "dye",
                FieldType::Text,
                "the wearer's dye of this name tints it",
            )
            .default("null"),
        )
        .field(
            FieldDescription::new(
                "when",
                FieldType::Filter,
                "it shows while the wearer's tags pass; the load checks each",
            )
            .default("{}"),
        )
        .field(
            FieldDescription::new(
                "loop",
                FieldType::Shape(PIECE_LOOP),
                "its pictures end in `_0`, `_1` and on, by turns",
            )
            .default("null"),
        )
        .sample(r#"{ "sprite": "smock" }"#)
        .roundtrip(round_trip::<Piece>),
    );
    describe_shape(
        world,
        ComponentDescription::new(
            PIECE_LOOP,
            "A piece's pictures shown by turns, over and over, on its wearer's own time, which a hit stop holds.",
        )
        .field(FieldDescription::new(
            "frames",
            FieldType::U32 {
                min: Some(1),
                max: None,
            },
            "how many",
        ))
        .field(FieldDescription::new(
            "seconds",
            FieldType::F32 {
                min: Bound::Exclusive(0.0),
                max: Bound::Open,
            },
            "how long each shows",
        ))
        .sample(r#"{ "frames": 3, "seconds": 0.1 }"#)
        .roundtrip(round_trip::<PieceLoop>),
    );
}

#[cfg(test)]
#[path = "../tests/pieces.rs"]
mod tests;
