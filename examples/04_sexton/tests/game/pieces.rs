//! The people's pieces, held to the painter who drew them (`tools/people/`):
//! every picture the kit would ask for is there, both hands do with every two
//! things what he has them do, and people he rolled are put together as he puts
//! them. What he says of the last two is `people_cases.json`, which
//! `tools/people/cases.py` writes.

use std::collections::{BTreeMap, BTreeSet};

use example_04_sexton::game;
use serde::Deserialize;
use tungsten::core::save::Value;
use tungsten::core::{
    AnimationRegistry, AnimationState, AssetRegistry, DataRegistry, Sprite, SpriteLayers, Transform,
};
use tungsten::kit::{Piece, Pieces, Tags};
use tungsten::testing::UiHarness;

use super::harness;

/// The bodies that are in the game. The painter has five, and the champion.
const BODIES: [&str; 1] = ["man_lean"];
const GIANT: &str = "giant";
const FACINGS: [&str; 5] = ["s", "se", "e", "ne", "n"];
/// The tags that say whose arms they are, in a case of the painter's.
const PLATED: &str = "arms.plate";
const CHAMPION: &str = "arms.champion";
/// How many people a step dresses.
const CROWD: usize = 4000;

/// What is never seen, so nobody drew it: of which pieces, in which of the
/// body's clips, and the line of `tools/people.md` that says so.
const NEVER: [(&[&str], &[&str], &str); 1] = [(
    &["p_plate"],
    &["work", "shovel", "haul"],
    "A Warden does not work, shovel or haul.",
)];

/// What the champion never holds: what the town works with, and the claw, of
/// which they have one of their own size.
const NOT_THEIRS: [&str; 6] = ["cell", "claw", "claw_l", "crate", "hammer", "shovel"];

/// Whether `body` may wear a piece. "The champion shares nothing": they have a
/// Warden's plate and what it is worn with, and things of their own size,
/// which are nobody else's.
fn may_wear(body: &str, piece: &Value) -> bool {
    let sprite = text(piece, "sprite").trim_start_matches("p_");
    let (stowed, thing) = (sprite.strip_prefix("st_"), sprite.starts_with("xl_"));
    let held = text(piece, "limb").contains("thing") && !NOT_THEIRS.contains(&sprite);
    if body != GIANT {
        return !(thing || stowed.is_some_and(|its| its.starts_with("xl_")));
    }
    let plate = ["neck", "leg_boot", "plate", "mail", "pad", "visor"];
    held || stowed.is_some() || plate.iter().any(|its| past(sprite, its).is_some())
}

#[derive(Deserialize)]
struct Cases {
    people: Vec<Person>,
    holds: Holds,
}

/// Somebody as the game is told of them, and the painter's own list of what
/// they show, back to front: each picture's name, where its corner is from
/// that of the body's own, and its dye.
#[derive(Deserialize)]
struct Person {
    body: String,
    clip: String,
    facing: String,
    frame: u32,
    wear: Vec<String>,
    tags: Vec<String>,
    dyes: BTreeMap<String, [u8; 4]>,
    list: Vec<(String, i32, i32, Option<String>)>,
    /// For each of the list, those before it that share some texels with it.
    over: Vec<Vec<usize>>,
    /// The two of each pair the places have the other way about.
    #[serde(default)]
    other_way: Vec<[usize; 2]>,
}

/// What both hands do with every two things in them.
#[derive(Deserialize)]
struct Holds {
    /// What is worn for a thing in the right hand, and for one in the left.
    things: BTreeMap<String, Vec<String>>,
    lefts: BTreeMap<String, Vec<String>>,
    /// The limbs' poses, one or one a frame.
    answers: Vec<BTreeMap<String, Poses>>,
    cases: Vec<Hold>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Poses {
    One(String),
    Each(Vec<String>),
}

impl Poses {
    fn at(&self, frame: u32) -> &str {
        match self {
            Self::One(pose) => pose,
            Self::Each(poses) => &poses[frame as usize],
        }
    }

    fn all(&self) -> &[String] {
        match self {
            Self::One(pose) => std::slice::from_ref(pose),
            Self::Each(poses) => poses,
        }
    }
}

/// What the limbs do in some clips, by their place among the answers, of
/// anyone with these tags who has one of these pairs.
#[derive(Deserialize)]
struct Hold {
    tags: Vec<String>,
    shown: BTreeMap<String, usize>,
    of: Vec<[Option<String>; 2]>,
}

impl Hold {
    /// Whether `body` may be in it: the champion holds all in hands of their
    /// own.
    fn is_for(&self, body: &str) -> bool {
        (body == GIANT) == self.tags.iter().any(|tag| tag == CHAMPION)
    }

    fn plated(&self) -> bool {
        self.tags.iter().any(|tag| tag == PLATED)
    }
}

impl Holds {
    /// What is worn of two things in `clip`. Nobody digs without a shovel,
    /// whatever else they had.
    fn worn(&self, clip: &str, right: Option<&str>, left: Option<&str>) -> Vec<&str> {
        let right = if clip == "shovel" {
            Some("shovel")
        } else {
            right
        };
        (right.iter().flat_map(|&right| &self.things[right]))
            .chain(left.iter().flat_map(|&left| &self.lefts[left]))
            .map(String::as_str)
            .collect()
    }
}

/// Somebody to dress, on a frame of a clip.
struct Who<'a> {
    body: &'a str,
    clip: String,
    frame: u32,
    wear: Vec<&'a str>,
    tags: &'a [String],
    dyes: Option<&'a BTreeMap<String, [u8; 4]>>,
}

/// A picture somebody shows: its name, its place and its tint.
type Shown = (String, [i32; 2], [u8; 4]);

fn json(path: &str) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|err| panic!("{path}: {err}"));
    text.parse().unwrap_or_else(|err| panic!("{path}: {err}"))
}

fn cases() -> Cases {
    Cases::deserialize(json("tests/game/people_cases.json")).expect("the cases parse")
}

/// The game with the size, the anchor and the points of every sprite, which a
/// headless load leaves out.
fn dressed() -> UiHarness {
    let mut harness = harness();
    let sprites = harness.harness_mut().register_sprites(game::MANIFEST);
    sprites.expect("the sprites register");
    harness
}

/// Every `pieces` entry of the people's, as its file has it.
fn entries() -> BTreeMap<String, Value> {
    let (folder, _) = game::MANIFEST.rsplit_once('/').expect("it is in a folder");
    let manifest = json(game::MANIFEST);
    let pieces = manifest["data"]["pieces"]
        .as_object()
        .expect("the game has pieces");
    pieces
        .iter()
        .map(|(id, entry)| {
            (
                id.clone(),
                json(&format!("{folder}/{}", text(entry, "path"))),
            )
        })
        .filter(|(_, piece)| text(piece, "sprite").starts_with("p_"))
        .collect()
}

fn text<'a>(piece: &'a Value, field: &str) -> &'a str {
    piece[field].as_str().unwrap_or_default()
}

/// The picture the kit takes for `tail`: a body's own, else the one all
/// share. Of the champion's only their own will do: what the others share
/// would be drawn at a lean man's size.
fn picture(assets: &AssetRegistry, sprite: &str, body: &str, tail: &str) -> Option<String> {
    let shared = (body != GIANT).then(|| format!("{sprite}_{tail}"));
    [Some(format!("{sprite}_{body}_{tail}")), shared]
        .into_iter()
        .flatten()
        .find(|name| assets.get_sprite(name).is_some())
}

/// What each of `crowd` shows once dressed, back to front.
fn shown(harness: &mut UiHarness, crowd: &[Who]) -> Vec<Vec<Shown>> {
    let world = harness.harness_mut().world_mut();
    let clips = world.resource::<AnimationRegistry>();
    let frames: Vec<_> = crowd
        .iter()
        .map(|who| {
            let clip = clips
                .get(&who.clip)
                .unwrap_or_else(|| panic!("no clip {}", who.clip));
            clip.frames[who.frame as usize].sprite
        })
        .collect();
    let mut them = Vec::with_capacity(crowd.len());
    for (who, frame) in crowd.iter().zip(frames) {
        let mut clip = AnimationState::new(who.clip.clone());
        clip.frame_index = who.frame;
        let mut pieces = Pieces::new(format!("p_{}", who.body)).with_build(who.body);
        for &id in &who.wear {
            pieces = pieces.with_piece(id);
        }
        for (name, &color) in who.dyes.into_iter().flatten() {
            pieces = pieces.with_dye(name.as_str(), color);
        }
        let tags = Tags::new(who.tags.iter().map(String::as_str));
        them.push(world.spawn_with((Transform::default(), Sprite::new(frame), clip, tags, pieces)));
    }
    harness.step(1);
    let world = harness.harness_mut().world_mut();
    let assets = world.resource::<AssetRegistry>();
    let all = them
        .iter()
        .map(|&who| {
            let layers = world.get::<SpriteLayers>(who).expect("they are dressed");
            let name = |sprite| {
                assets
                    .sprite_name(sprite)
                    .expect("it has a name")
                    .to_owned()
            };
            (layers.0.iter())
                .map(|layer| (name(layer.sprite), layer.at, layer.color))
                .collect()
        })
        .collect();
    for who in them {
        world.despawn(who);
    }
    all
}

/// What follows `start` in a name, a `_` between them apart.
fn past<'a>(name: &'a str, start: &str) -> Option<&'a str> {
    let rest = name.strip_prefix(start)?;
    if rest.is_empty() {
        Some(rest)
    } else {
        rest.strip_prefix('_')
    }
}

/// Every pose a body's limbs are in, in some case of the painter's.
#[derive(Default)]
struct Posed<'a> {
    /// Of an arm, by whether it is in plate and by its limb.
    arms: BTreeMap<(bool, &'a str), BTreeSet<&'a str>>,
    /// Of what is in a hand, by the `pieces` entry and by its limb.
    things: BTreeMap<(&'a str, &'a str), BTreeSet<&'a str>>,
}

impl<'a> Posed<'a> {
    fn of(holds: &'a Holds, body: &str) -> Self {
        let mut posed = Self::default();
        let mut done = BTreeSet::new();
        for case in holds.cases.iter().filter(|case| case.is_for(body)) {
            for (clips, &answer) in &case.shown {
                for [right, left] in &case.of {
                    for clip in clips.split(' ') {
                        let worn = holds.worn(clip, right.as_deref(), left.as_deref());
                        if done.insert((case.plated(), answer, worn.clone())) {
                            posed.add(case.plated(), &worn, &holds.answers[answer]);
                        }
                    }
                }
            }
        }
        posed
    }

    fn add(&mut self, plated: bool, worn: &[&'a str], answer: &'a BTreeMap<String, Poses>) {
        for (limb, poses) in answer {
            let all = || poses.all().iter().map(String::as_str);
            if limb.contains("thing") {
                for id in worn {
                    self.things.entry((id, limb)).or_default().extend(all());
                }
            } else {
                self.arms.entry((plated, limb)).or_default().extend(all());
            }
        }
    }

    /// Those of a `pieces` entry.
    fn poses(&self, id: &str, piece: &Value) -> BTreeSet<&'a str> {
        let limb = text(piece, "limb");
        let poses = if limb.contains("thing") {
            self.things.get(&(id, limb))
        } else {
            self.arms
                .get(&(text(piece, "sprite").starts_with("p_mail_"), limb))
        };
        poses.cloned().unwrap_or_default()
    }
}

#[test]
fn every_piece_has_its_picture() {
    let harness = dressed();
    let world = harness.world();
    let assets = world.resource::<AssetRegistry>();
    let pieces = entries();
    let holds = cases().holds;
    let (mut asked, mut missing) = (0, BTreeSet::new());
    for body in BODIES {
        let start = format!("p_{body}");
        let posed = Posed::of(&holds, body);
        // Every frame some clip of this body shows: its name past the body's.
        let frames: BTreeSet<&str> = world
            .resource::<AnimationRegistry>()
            .iter()
            .filter(|(id, _)| past(id, &start).is_some())
            .flat_map(|(_, clip)| &clip.frames)
            .map(|frame| {
                let name = assets.sprite_name(frame.sprite).expect("it has a name");
                past(name, &start).expect("a clip has its own body's frames")
            })
            .collect();
        assert!(frames.len() > 300, "{body}: {} frames", frames.len());
        for (id, piece) in pieces.iter().filter(|(_, piece)| may_wear(body, piece)) {
            let (sprite, at) = (text(piece, "sprite"), text(piece, "at"));
            let mut tails = BTreeSet::new();
            if let Some(limb) = piece["limb"].as_str() {
                let poses = posed.poses(id, piece);
                // Both hands are always on some things: those are worn for
                // the rows they have, and shown by another entry.
                if poses.is_empty() && !piece["poses"].is_array() {
                    missing.insert(format!("{id}: nobody has it in a `{limb}`"));
                }
                // Turned over, nobody is seen from before or behind.
                let facings = if limb.ends_with("_west") {
                    &FACINGS[1..4]
                } else {
                    &FACINGS
                };
                for facing in facings {
                    tails.extend(poses.iter().map(|pose| format!("{pose}_{facing}")));
                }
            } else if at.is_empty() {
                let drawn = |frame: &&&str| {
                    !NEVER.iter().any(|(whose, clips, _)| {
                        whose.contains(&sprite)
                            && clips.iter().any(|clip| past(frame, clip).is_some())
                    })
                };
                tails.extend(frames.iter().filter(drawn).map(|&frame| frame.to_owned()));
            } else {
                for frame in &frames {
                    let facing = frame.rsplit('_').nth(1).expect("a frame has a facing");
                    let name = format!("{start}_{frame}");
                    let points = &assets.get_sprite(&name).expect("it is registered").points;
                    tails.extend(
                        (points.keys().filter_map(|point| past(point, at)))
                            .min_by_key(|tail| (past(tail, facing).is_none(), tail.len()))
                            .map(str::to_owned),
                    );
                }
                assert!(!tails.is_empty(), "`{id}`: no frame has its point `{at}`");
            }
            let turns = piece["loop"]["frames"].as_u64();
            for tail in tails {
                let each: Vec<_> = match turns {
                    Some(turns) => (0..turns).map(|n| format!("{tail}_{n}")).collect(),
                    None => vec![tail],
                };
                asked += each.len();
                missing.extend(
                    (each.into_iter())
                        .filter(|tail| picture(assets, sprite, body, tail).is_none())
                        .map(|tail| format!("{id}: {sprite}_{tail}")),
                );
            }
        }
    }
    println!("{asked} pictures of {} pieces", pieces.len());
    assert!(
        missing.is_empty(),
        "{} pictures are missing: {:#?}",
        missing.len(),
        missing.iter().take(4000).collect::<Vec<_>>()
    );
}

/// A line for each limb that does not do what the painter has it do, on every
/// frame of every case whose body is in the game, or of those alone of one
/// `thing` in the right hand; and how many frames that was.
fn otherwise(harness: &mut UiHarness, thing: Option<&str>) -> (usize, Vec<String>) {
    let holds = cases().holds;
    let pieces = entries();
    let clips: BTreeMap<&str, u32> = (holds.cases.iter())
        .flat_map(|case| case.shown.keys())
        .flat_map(|clips| clips.split(' '))
        .filter_map(|clip| {
            let all = harness.world().resource::<AnimationRegistry>();
            let its = all.get(&format!("p_man_lean_{clip}_se"))?;
            Some((clip, its.frames.len() as u32))
        })
        .collect();
    let arms = |sprites: [&str; 2]| -> Vec<&str> {
        (pieces.iter())
            .filter(|(_, piece)| sprites.contains(&text(piece, "sprite")))
            .map(|(id, _)| &**id)
            .collect()
    };
    let (flesh, mail) = (
        arms(["p_arm_flesh_r", "p_arm_flesh_l"]),
        arms(["p_mail_r", "p_mail_l"]),
    );
    let mut asked = Vec::new();
    for case in holds.cases.iter().filter(|case| case.is_for("man_lean")) {
        for [right, left] in &case.of {
            if thing.is_some() && right.as_deref() != thing {
                continue;
            }
            for (clip, answer) in (case.shown.iter())
                .flat_map(|(clips, &answer)| clips.split(' ').map(move |clip| (clip, answer)))
            {
                let mut wear = vec!["neck"];
                wear.extend(if case.plated() { &mail } else { &flesh });
                wear.extend(holds.worn(clip, right.as_deref(), left.as_deref()));
                for frame in 0..clips[clip] {
                    let who = Who {
                        body: "man_lean",
                        clip: format!("p_man_lean_{clip}_se"),
                        frame,
                        wear: wear.clone(),
                        tags: &case.tags,
                        dyes: None,
                    };
                    let what = [right, left].map(|its| its.as_deref().unwrap_or("nothing"));
                    asked.push((who, &holds.answers[answer], what));
                }
            }
        }
    }
    let mut lines = Vec::new();
    for some in asked.chunks(CROWD) {
        let crowd: Vec<_> = some
            .iter()
            .map(|(who, ..)| Who {
                body: who.body,
                clip: who.clip.clone(),
                wear: who.wear.clone(),
                ..*who
            })
            .collect();
        let all = shown(harness, &crowd);
        let assets = harness.world().resource::<AssetRegistry>();
        for ((who, answer, [right, left]), shown) in some.iter().zip(all) {
            let mut shown: BTreeSet<_> = (shown.into_iter())
                .map(|(name, ..)| name)
                .filter(|name| !name.starts_with("p_neck_") && !name.starts_with("p_man_lean_"))
                .collect();
            let mut say = |what: String| {
                lines.push(format!(
                    "{right} and {left}, {} {}, {:?}: {what}",
                    who.clip, who.frame, who.tags
                ));
            };
            for (limb, poses) in answer.iter() {
                let pose = poses.at(who.frame);
                let mut drawn = 0;
                for id in &who.wear {
                    let piece = &pieces[*id];
                    if text(piece, "limb") != limb {
                        continue;
                    }
                    let first = if piece["loop"].is_null() { "" } else { "_0" };
                    let tail = format!("{pose}_se{first}");
                    match picture(assets, text(piece, "sprite"), who.body, &tail) {
                        Some(name) if shown.remove(&name) => drawn += 1,
                        _ => say(format!("`{id}` is not in `{pose}`")),
                    }
                }
                if drawn == 0 {
                    say(format!("nothing is in the {limb}'s `{pose}`"));
                }
            }
            for name in shown {
                say(format!("`{name}` shows as well"));
            }
        }
    }
    (asked.len(), lines)
}

#[test]
fn every_hold_is_the_painters() {
    let mut harness = dressed();
    let (frames, lines) = otherwise(&mut harness, None);
    println!("{frames} frames of a hold");
    assert!(
        lines.is_empty(),
        "{} limbs do otherwise: {:#?}",
        lines.len(),
        &lines[..lines.len().min(40)]
    );
    // And some of them by name: the list may not have lost them.
    let holds = cases().holds;
    let says = |things: [Option<&str>; 2], clip: &str, tags: &[&str]| {
        let case = holds.cases.iter().find(|case| {
            case.tags == tags
                && (case.of.iter()).any(|of| [of[0].as_deref(), of[1].as_deref()] == things)
        });
        let case = case.unwrap_or_else(|| panic!("no case of {things:?} with {tags:?}"));
        let answer = (case.shown.iter())
            .find(|(clips, _)| clips.split(' ').any(|its| its == clip))
            .unwrap_or_else(|| panic!("no {clip} of {things:?} with {tags:?}"));
        (holds.answers[*answer.1].iter())
            .map(|(limb, poses)| format!("{limb} {}", poses.at(0)))
            .collect::<Vec<_>>()
    };
    let shield = Some("shield");
    for (things, clip, tags, said) in [
        (
            [Some("sword"), None],
            "sit",
            &["arms.away"][..],
            &["left sit0", "right sit0"][..],
        ),
        (
            [Some("longgun"), None],
            "crouch",
            &["arms.ready"],
            &[
                "left_both l_aim",
                "right_both l_aim",
                "right_thing_both l_aim",
            ],
        ),
        (
            [Some("sack"), None],
            "carry",
            &[],
            &["left walk0", "right_shut y_over", "right_thing y_over"],
        ),
        (
            [Some("slugger"), None],
            "walk",
            &["arms.ready"],
            &[
                "left_both p_aim2",
                "right_both p_aim2",
                "right_thing_both p_aim2",
            ],
        ),
        (
            [Some("slugger"), Some("slugger")],
            "walk",
            &["arms.pair", "arms.ready"],
            &[
                "left_shut aim",
                "left_thing aim",
                "right_shut p_aim",
                "right_thing p_aim",
            ],
        ),
        (
            [Some("slugger"), shield],
            "walk",
            &["arms.ready", "arms.shield"],
            &[
                "left_shut sguard",
                "left_thing sguard",
                "right_shut p_aim",
                "right_thing p_aim",
            ],
        ),
    ] {
        assert_eq!(says(things, clip, tags), said, "{things:?} {clip} {tags:?}");
    }
}

/// The test above says which arm is gone where a row is: the slug pistol's
/// for the hands at a walk.
#[test]
fn a_hold_without_its_row_is_told() {
    let mut harness = dressed();
    assert_eq!(otherwise(&mut harness, Some("slugger")).1, [""; 0]);
    let mut slugger = entries().remove("slugger").expect("it is a piece");
    let rows = slugger["poses"].as_array_mut().expect("it has rows");
    let low = rows
        .iter()
        .position(|row| row["show"]["right_thing"] == "p_low");
    rows.remove(low.expect("a row has it held low"));
    let slugger: Piece = Piece::deserialize(slugger).expect("it is still a piece");
    let world = harness.harness_mut().world_mut();
    world
        .resource_mut::<DataRegistry>()
        .insert("slugger", slugger);
    let (_, lines) = otherwise(&mut harness, Some("slugger"));
    for what in [
        "nothing is in the right_thing's `p_low`",
        "`arm_flesh_r_shut` is not in `p_low`",
    ] {
        assert!(
            lines.iter().any(|line| line.ends_with(what)),
            "{what}: {lines:#?}"
        );
    }
}

#[test]
fn people_stack_as_the_painter_stacks_them() {
    let mut harness = dressed();
    let people = cases().people;
    let (here, left_out): (Vec<&Person>, Vec<&Person>) =
        (people.iter()).partition(|who| BODIES.contains(&&*who.body));
    println!(
        "{} people, and {} of bodies that are not in the game",
        here.len(),
        left_out.len()
    );
    assert!(here.len() >= 32 * BODIES.len());
    let crowd: Vec<_> = (here.iter())
        .map(|who| Who {
            body: &who.body,
            clip: format!("p_{}_{}_{}", who.body, who.clip, who.facing),
            frame: who.frame,
            wear: who.wear.iter().map(String::as_str).collect(),
            tags: &who.tags,
            dyes: Some(&who.dyes),
        })
        .collect();
    let all = shown(&mut harness, &crowd);
    for (who, shown) in here.iter().zip(all) {
        let n = people.iter().position(|other| std::ptr::eq(other, *who));
        let whose = format!("person {}, a {} in {}", n.unwrap(), who.body, who.clip);
        let list: Vec<Shown> = (who.list.iter())
            .map(|(name, x, y, dye)| {
                let dye = dye.as_deref().map_or([255; 4], |dye| {
                    let level = |n| u8::from_str_radix(&dye[n..n + 2], 16).expect("a colour");
                    [level(1), level(3), level(5), 255]
                });
                (name.clone(), [*x, *y], dye)
            })
            .collect();
        let sorted = |its: &[Shown]| its.iter().cloned().collect::<BTreeSet<_>>();
        let (ours, theirs) = (sorted(&shown), sorted(&list));
        assert!(
            ours == theirs && shown.len() == list.len(),
            "{whose}: shows {:#?}, and not {:#?}",
            ours.difference(&theirs).collect::<Vec<_>>(),
            theirs.difference(&ours).collect::<Vec<_>>()
        );
        let at = |n: usize| shown.iter().position(|its| *its == list[n]);
        for (n, under) in who.over.iter().enumerate() {
            for &m in under {
                let lies = at(m) < at(n);
                assert!(
                    lies != who.other_way.contains(&[m, n]),
                    "{whose}: `{}` under `{}`: {lies}",
                    list[m].0,
                    list[n].0
                );
            }
        }
    }
}
