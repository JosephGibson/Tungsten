use std::path::PathBuf;

use super::*;
use serde_json::{Value, json};
use tungsten_core::assets::{AnimationData, AnimationFrame, FilterMode, TextureHandle, UvRect};
use tungsten_core::{AnimationState, ComponentRegistry, Stage};

use crate::{
    AnimationPlugin, HitStopPlugin, Inventory, Item, ItemBase, ItemPlace, KitPlugins, TagsPlugin,
    hit_stop, move_item,
};

const DT: f32 = 1.0 / 60.0;
const WHITE: [u8; 4] = [255; 4];

/// A World with a clock and the plugins that dress a body: tags, hit stops,
/// pieces and clips, the dresser between what runs after it and before.
fn rig() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(AssetRegistry::new());
    world.insert_resource(AnimationRegistry::new());
    let mut schedule = Schedule::new();
    TagsPlugin::new().build(&mut schedule, &mut world);
    HitStopPlugin.build(&mut schedule, &mut world);
    PiecesPlugin.build(&mut schedule, &mut world);
    AnimationPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

/// Registers sprite `name`, 16 × 16 and anchored at `anchor`, with `points`.
fn picture(world: &mut World, name: &str, anchor: [f32; 2], points: &[(&str, [f32; 2])]) {
    let assets = world.resource_mut::<AssetRegistry>();
    assets.register_sprite(
        name.to_owned(),
        FilterMode::Nearest,
        16,
        16,
        PathBuf::from(format!("{name}.png")),
        TextureHandle(0),
        UvRect::FULL,
        None,
        None,
        None,
    );
    assets.set_sprite_frame(name, None, Some(anchor));
    let points = points.iter().map(|&(name, at)| (name.to_owned(), at));
    assets.set_sprite_points(name, points.collect());
}

/// Registers the looping clip `id`, 100 ms a frame, of `<id>_0` and on, one
/// for each of `points`, anchored at (8, 14).
fn clip(world: &mut World, id: &str, points: &[&[(&str, [f32; 2])]]) {
    let mut frames = Vec::new();
    for (n, points) in points.iter().enumerate() {
        let name = format!("{id}_{n}");
        picture(world, &name, [8.0, 14.0], points);
        frames.push(AnimationFrame {
            sprite: world.resource::<AssetRegistry>().sprite_id(&name).unwrap(),
            duration_ms: 100,
            sound: None,
        });
    }
    let clip = AnimationData {
        looping: true,
        frames,
    };
    let clips = world.resource_mut::<AnimationRegistry>();
    clips.insert(id.to_owned(), clip);
}

/// Adds each of `entries`, an object of them by ID, to the `pieces` data.
fn pieces(world: &mut World, entries: Value) {
    let entries: BTreeMap<String, Piece> = serde_json::from_value(entries).unwrap();
    for (id, piece) in entries {
        world.resource_mut::<DataRegistry>().insert(id, piece);
    }
}

/// Someone playing `clip` in `wear`.
fn person(world: &mut World, clip: &str, wear: Pieces) -> Entity {
    let assets = world.resource::<AssetRegistry>();
    let first = assets.sprite_id(&format!("{clip}_0")).unwrap();
    world.spawn_with((Sprite::new(first), AnimationState::new(clip), wear))
}

/// `person` in `wear`, in that order.
fn wearing(wear: &[&str]) -> Pieces {
    wear.iter()
        .fold(Pieces::new("person"), |pieces, &id| pieces.with_piece(id))
}

/// One frame of `seconds`: the clock and its fixed steps, then
/// `post_update`.
fn frame(world: &mut World, schedule: &mut Schedule, seconds: f32) {
    world.resource_mut::<Time>().advance_frame(seconds);
    for _ in 0..world.resource::<Time>().fixed_steps_this_frame() {
        world.resource_mut::<Time>().enter_fixed_step();
        schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    }
    world.resource_mut::<Time>().leave_fixed_steps();
    schedule.run_stage(Stage::PostUpdate, world, |_, _| {});
}

/// `holder`'s stack, back to front: each picture's name, place and tint.
fn stack(world: &World, holder: Entity) -> Vec<(&str, [i32; 2], [u8; 4])> {
    let assets = world.resource::<AssetRegistry>();
    let layers = world.get::<SpriteLayers>(holder).unwrap();
    let layers = layers.0.iter();
    layers
        .map(|layer| {
            let name = assets.sprite_name(layer.sprite).unwrap();
            (name, layer.at, layer.color)
        })
        .collect()
}

/// The names alone.
fn names(world: &World, holder: Entity) -> Vec<&str> {
    let stack = stack(world, holder);
    stack.into_iter().map(|(name, _, _)| name).collect()
}

#[test]
fn clothes_keep_the_bodys_frame_and_a_hat_takes_its_points_picture() {
    let (mut world, mut schedule) = rig();
    clip(
        &mut world,
        "person_walk_se",
        &[
            &[("hand_se", [1.0, 1.0]), ("head_se", [8.0, 4.0])],
            &[("head_se_bowed", [10.5, 6.4])],
            &[("header_se", [8.0, 4.0])],
            &[("head", [8.0, 5.0])],
        ],
    );
    for n in 0..4 {
        picture(&mut world, &format!("smock_walk_se_{n}"), [6.0, 10.0], &[]);
    }
    picture(&mut world, "hat_se", [3.0, 5.0], &[]);
    picture(&mut world, "hat_se_bowed", [3.0, 7.0], &[]);
    picture(&mut world, "heap", [8.0, 14.0], &[]);
    pieces(
        &mut world,
        json!({ "smock": { "sprite": "smock" }, "hat": { "sprite": "hat", "at": "head" } }),
    );
    let walker = person(&mut world, "person_walk_se", wearing(&["smock", "hat"]));

    // The smock's anchor (6, 10) on the body's (8, 14), the hat's on the
    // head's point, each frame's own: a half texel goes up.
    let mut seen = Vec::new();
    for _ in 0..4 {
        frame(&mut world, &mut schedule, 0.0);
        seen.push(
            stack(&world, walker)
                .into_iter()
                .map(|(name, at, _)| (name.to_owned(), at))
                .collect::<Vec<_>>(),
        );
        frame(&mut world, &mut schedule, 0.1);
    }
    let body = |n: usize| {
        [
            (format!("person_walk_se_{n}"), [0, 0]),
            (format!("smock_walk_se_{n}"), [2, 4]),
        ]
    };
    let hat = |name: &str, at| (name.to_owned(), at);
    assert_eq!(seen[0], [&body(0)[..], &[hat("hat_se", [5, -1])]].concat());
    assert_eq!(
        seen[1],
        [&body(1)[..], &[hat("hat_se_bowed", [8, -1])]].concat()
    );
    assert_eq!(seen[2], body(2), "no point of the head's: no hat");
    assert_eq!(
        seen[3],
        [&body(3)[..], &[hat("hat_se", [5, 0])]].concat(),
        "a point named `head` alone asks for the body's facing"
    );

    // A sprite that is none of the person's draws alone, and he dresses
    // again once he is back.
    let heap = world.resource::<AssetRegistry>().sprite_id("heap").unwrap();
    world.remove_component::<AnimationState>(walker);
    let shown = world.get::<Sprite>(walker).unwrap().asset_id;
    world.get_mut::<Sprite>(walker).unwrap().asset_id = heap;
    frame(&mut world, &mut schedule, 0.0);
    assert!(stack(&world, walker).is_empty());
    world.get_mut::<Sprite>(walker).unwrap().asset_id = shown;
    frame(&mut world, &mut schedule, 0.0);
    assert_eq!(names(&world, walker).len(), 3);
}

#[test]
fn of_two_points_that_start_alike_the_one_with_the_facing_is_taken() {
    let (mut world, mut schedule) = rig();
    let off = ("hand_off_se", [2.0, 2.0]);
    clip(
        &mut world,
        "person_hold_se",
        &[
            &[off, ("hand_se", [9.0, 9.0])],
            &[off, ("hand_se_low", [9.0, 9.0])],
            // Turned further round than the body: neither has its facing.
            &[off, ("hand_w", [9.0, 9.0])],
            &[off],
        ],
    );
    for tail in ["se", "se_low", "w", "off_se"] {
        picture(&mut world, &format!("lamp_{tail}"), [0.0, 0.0], &[]);
    }
    pieces(
        &mut world,
        json!({ "lamp": { "sprite": "lamp", "at": "hand" } }),
    );
    let holder = person(&mut world, "person_hold_se", wearing(&["lamp"]));
    for (seconds, lamp, at) in [
        (0.0, "lamp_se", [9, 9]),
        (0.1, "lamp_se_low", [9, 9]),
        (0.1, "lamp_w", [9, 9]),
        (0.1, "lamp_off_se", [2, 2]),
    ] {
        frame(&mut world, &mut schedule, seconds);
        assert_eq!(stack(&world, holder)[1], (lamp, at, WHITE));
    }
}

#[test]
fn a_point_named_behind_is_a_pieces_point_too() {
    let (mut world, mut schedule) = rig();
    let (near, far) = ([2.0, 8.0], [5.0, 5.0]);
    clip(
        &mut world,
        "person_turn_n",
        &[
            &[("hand_behind", near)],
            &[("hand_n_low_behind", near)],
            &[("hand_n", near), ("hand_n_behind", far)],
        ],
    );
    for tail in ["n", "n_low"] {
        picture(&mut world, &format!("glove_{tail}"), [1.0, 1.0], &[]);
    }
    pieces(
        &mut world,
        json!({ "glove": { "sprite": "glove", "at": "hand" } }),
    );
    let holder = person(&mut world, "person_turn_n", wearing(&["glove"]));
    for (seconds, glove) in [(0.0, "glove_n"), (0.1, "glove_n_low"), (0.1, "glove_n")] {
        frame(&mut world, &mut schedule, seconds);
        assert_eq!(stack(&world, holder)[1], (glove, [1, 7], WHITE));
    }
}

#[test]
fn a_later_piece_stands_in_for_the_parts_it_names() {
    let (mut world, mut schedule) = rig();
    clip(&mut world, "person_idle_s", &[&[("head", [8.0, 4.0])]]);
    for name in ["trunk", "smock", "plate"] {
        picture(&mut world, &format!("{name}_idle_s_0"), [8.0, 14.0], &[]);
    }
    for name in ["head", "hat", "helm", "cap"] {
        picture(&mut world, &format!("{name}_s"), [3.0, 5.0], &[]);
    }
    pieces(
        &mut world,
        json!({
            "trunk": { "sprite": "trunk", "parts": ["trunk"] },
            "smock": { "sprite": "smock", "parts": ["clothes"] },
            "head": { "sprite": "head", "at": "head", "parts": ["head"] },
            "hat": { "sprite": "hat", "at": "head", "parts": ["hat"] },
            "plate": { "sprite": "plate", "parts": ["body", "trunk", "clothes"] },
            "helm": { "sprite": "helm", "at": "head", "parts": ["head", "hat"] },
            "lost_helm": { "sprite": "helm", "at": "neck", "parts": ["head", "hat"] },
            "cap": { "sprite": "cap", "at": "head", "parts": ["hat"] },
        }),
    );
    let townsman = ["trunk", "smock", "head", "hat"];
    for (over, want) in [
        (
            &[][..],
            &[
                "person_idle_s_0",
                "trunk_idle_s_0",
                "smock_idle_s_0",
                "head_s",
                "hat_s",
            ][..],
        ),
        // The plate is the body too, and a helm the head and its hat.
        (&["plate", "helm"], &["plate_idle_s_0", "helm_s"]),
        // The cap has the hat's place, so the helm is not drawn and takes
        // no head's.
        (
            &["plate", "helm", "cap"],
            &["head_s", "plate_idle_s_0", "cap_s"],
        ),
        // What a frame has no point for takes no part.
        (
            &["plate", "lost_helm"],
            &["head_s", "hat_s", "plate_idle_s_0"],
        ),
    ] {
        let wear = wearing(&[&townsman[..], over].concat());
        let holder = person(&mut world, "person_idle_s", wear);
        frame(&mut world, &mut schedule, DT);
        assert_eq!(names(&world, holder), want, "{over:?}");
    }
}

#[test]
fn a_piece_shows_while_its_tags_hold() {
    let (mut world, mut schedule) = rig();
    clip(&mut world, "person_idle_s", &[&[("head", [8.0, 4.0])]]);
    picture(&mut world, "hat_s", [3.0, 5.0], &[]);
    picture(&mut world, "lamp_s", [3.0, 5.0], &[]);
    pieces(
        &mut world,
        json!({
            "hat": { "sprite": "hat", "at": "head", "when": { "none": ["bareheaded"] } },
            "lamp": { "sprite": "lamp", "at": "head", "when": { "all": ["working"] } },
        }),
    );
    let holder = person(&mut world, "person_idle_s", wearing(&["hat", "lamp"]));
    let mut shown = Vec::new();
    for tags in [
        None,
        Some(Tags::new(["working"])),
        Some(Tags::new(["bareheaded", "working"])),
        Some(Tags::new(["working.late"])),
    ] {
        if let Some(tags) = tags {
            world.insert(holder, tags);
        }
        frame(&mut world, &mut schedule, DT);
        shown.push(names(&world, holder)[1..].join(" "));
    }
    assert_eq!(shown, ["hat_s", "hat_s lamp_s", "lamp_s", "hat_s lamp_s"]);
}

#[test]
fn a_dye_tints_the_pieces_that_name_it_alone() {
    let (mut world, mut schedule) = rig();
    clip(&mut world, "person_idle_s", &[&[]]);
    for name in ["smock", "sash", "belt"] {
        picture(&mut world, &format!("{name}_idle_s_0"), [8.0, 14.0], &[]);
    }
    pieces(
        &mut world,
        json!({
            "smock": { "sprite": "smock", "dye": "cloth" },
            "sash": { "sprite": "sash", "dye": "sash" },
            "belt": { "sprite": "belt" },
        }),
    );
    let (madder, woad) = ([150, 40, 40, 255], [40, 60, 150, 255]);
    let wear = wearing(&["smock", "sash", "belt"]);
    let holder = person(
        &mut world,
        "person_idle_s",
        wear.clone().with_dye("cloth", madder),
    );
    let tints = |world: &World| -> Vec<[u8; 4]> {
        let stack = stack(world, holder);
        stack.into_iter().map(|(_, _, tint)| tint).collect()
    };
    frame(&mut world, &mut schedule, DT);
    assert_eq!(tints(&world), [WHITE, madder, WHITE, WHITE]);
    let both = wear.with_dye("cloth", woad).with_dye("sash", madder);
    world.insert(holder, both);
    frame(&mut world, &mut schedule, DT);
    assert_eq!(tints(&world), [WHITE, woad, madder, WHITE]);
}

#[test]
fn a_loop_runs_while_its_holder_stands_still() {
    let (mut world, mut schedule) = rig();
    clip(&mut world, "person_idle_s", &[&[("hand", [3.0, 9.0])]]);
    for n in 0..3 {
        picture(&mut world, &format!("sparks_s_{n}"), [3.0, 5.0], &[]);
    }
    pieces(
        &mut world,
        json!({ "sparks": { "sprite": "sparks", "at": "hand", "loop": { "frames": 3, "seconds": 0.055 } } }),
    );
    let holder = person(&mut world, "person_idle_s", wearing(&["sparks"]));
    let shown = |world: &mut World, schedule: &mut Schedule, frames: &[f32]| -> String {
        let shown = frames.iter().map(|&seconds| {
            frame(world, schedule, seconds);
            let shown = names(world, holder)[1];
            shown.strip_prefix("sparks_s_").unwrap().to_owned()
        });
        shown.collect()
    };
    // Each picture 0.055 s, 3.3 frames.
    let run = shown(&mut world, &mut schedule, &[DT; 11]);
    assert_eq!(run, "00011122200");
    // A stop of four steps holds it as it holds his clip, and it goes on
    // from there.
    hit_stop(&mut world, holder, 4.0 * DT);
    let run = shown(&mut world, &mut schedule, &[DT; 10]);
    assert_eq!(run, "0000001112");
    // Of a frame of two steps, one of them stopped, it runs the other.
    hit_stop(&mut world, holder, DT);
    let run = shown(&mut world, &mut schedule, &[2.0 * DT, DT, DT]);
    assert_eq!(run, "220");
}

#[test]
fn a_builds_own_picture_goes_first() {
    let (mut world, mut schedule) = rig();
    clip(&mut world, "person_idle_s", &[&[("head", [8.0, 4.0])]]);
    for name in ["smock_idle_s_0", "smock_lean_idle_s_0", "hat_s"] {
        picture(&mut world, name, [8.0, 14.0], &[]);
    }
    pieces(
        &mut world,
        json!({ "smock": { "sprite": "smock" }, "hat": { "sprite": "hat", "at": "head" } }),
    );
    let wear = wearing(&["smock", "hat"]);
    for (wear, want) in [
        (wear.clone(), "smock_idle_s_0"),
        (wear.clone().with_build("lean"), "smock_lean_idle_s_0"),
        (wear.with_build("heavy"), "smock_idle_s_0"),
    ] {
        let holder = person(&mut world, "person_idle_s", wear);
        frame(&mut world, &mut schedule, DT);
        assert_eq!(names(&world, holder), ["person_idle_s_0", want, "hat_s"]);
    }
    assert!(world.resource::<Wardrobe>().missed.is_empty());
}

#[test]
fn pieces_go_by_their_pictures_place() {
    let (mut world, mut schedule) = rig();
    clip(&mut world, "person_turn_s", &[&[], &[]]);
    for name in ["cloak", "smock", "apron", "arm"] {
        for n in 0..2 {
            picture(&mut world, &format!("{name}_turn_s_{n}"), [8.0, 14.0], &[]);
        }
    }
    // The arm before the body in the first frame and behind it in the
    // second; the body's own place in the second lies over the smock's.
    let assets = world.resource_mut::<AssetRegistry>();
    for (name, place) in [
        ("arm_turn_s_0", 900),
        ("arm_turn_s_1", -900),
        ("person_turn_s_1", 60),
    ] {
        assets.set_sprite_place(name, Some(place));
    }
    pieces(
        &mut world,
        json!({
            "arm": { "sprite": "arm", "place": 70 },
            "apron": { "sprite": "apron", "place": 50 },
            "smock": { "sprite": "smock", "place": 50 },
            "cloak": { "sprite": "cloak", "place": -1 },
        }),
    );
    let holder = person(
        &mut world,
        "person_turn_s",
        wearing(&["arm", "smock", "apron", "cloak"]),
    );
    frame(&mut world, &mut schedule, 0.0);
    let order = |world: &World| -> Vec<String> {
        let names = names(world, holder).into_iter();
        names
            .map(|name| name.split('_').next().unwrap().to_owned())
            .collect()
    };
    assert_eq!(order(&world), ["cloak", "person", "smock", "apron", "arm"]);
    frame(&mut world, &mut schedule, 0.1);
    assert_eq!(order(&world), ["arm", "cloak", "smock", "apron", "person"]);
}

#[test]
fn a_missing_picture_is_said_once() {
    let (mut world, mut schedule) = rig();
    clip(&mut world, "person_walk_s", &[&[], &[]]);
    picture(&mut world, "smock_walk_s_0", [8.0, 14.0], &[]);
    pieces(&mut world, json!({ "smock": { "sprite": "smock" } }));
    let wear = wearing(&["smock", "gone"]).with_build("lean");
    let holder = person(&mut world, "person_walk_s", wear.clone());
    let other = person(&mut world, "person_walk_s", wear);
    // Its name goes in as it is said, and once in it is not said again.
    let said = |world: &World| world.resource::<Wardrobe>().missed.clone();
    frame(&mut world, &mut schedule, 0.0);
    assert_eq!(names(&world, holder), ["person_walk_s_0", "smock_walk_s_0"]);
    assert_eq!(said(&world), ["the piece `gone`".to_owned()].into());
    for _ in 0..4 {
        frame(&mut world, &mut schedule, 0.1);
    }
    frame(&mut world, &mut schedule, 0.1);
    for holder in [holder, other] {
        assert_eq!(names(&world, holder), ["person_walk_s_1"]);
    }
    assert_eq!(
        said(&world),
        ["the piece `gone`", "the sprite `smock_walk_s_1`"]
            .map(str::to_owned)
            .into()
    );
    let mut missed = said(&world);
    assert!(!miss(&mut missed, "the piece `gone`".to_owned()));
    assert!(miss(&mut missed, "the piece `lost`".to_owned()));
}

#[test]
fn a_holder_that_stands_still_looks_nothing_up() {
    type Change = fn(&mut World, Entity);

    let (mut world, mut schedule) = rig();
    clip(&mut world, "person_idle_s", &[&[], &[]]);
    for n in 0..2 {
        picture(&mut world, &format!("smock_idle_s_{n}"), [8.0, 14.0], &[]);
    }
    pieces(&mut world, json!({ "smock": { "sprite": "smock" } }));
    let holder = person(&mut world, "person_idle_s", wearing(&["smock"]));
    frame(&mut world, &mut schedule, DT);
    assert_eq!(names(&world, holder).len(), 2);
    // A stack emptied by hand stays so while nothing it hangs on changes,
    // and is made again by each thing that does.
    let undress = |world: &mut World| world.get_mut::<SpriteLayers>(holder).unwrap().0.clear();
    let changes: [(&str, Change); 5] = [
        ("a frame", |world, holder| {
            let state = world.get_mut::<AnimationState>(holder).unwrap();
            state.frame_index = 1;
        }),
        ("a tag", |world, holder| {
            world.insert(holder, Tags::new(["cold"]));
        }),
        ("what he wears", |world, holder| {
            let wear = wearing(&["smock"]).with_dye("cloth", [9; 4]);
            world.insert(holder, wear);
        }),
        ("the data", |world, _| {
            pieces(world, json!({ "hat": { "sprite": "hat", "at": "head" } }));
        }),
        ("the sprites", |world, _| {
            let assets = world.resource_mut::<AssetRegistry>();
            assets.set_sprite_place("smock_idle_s_1", Some(4));
        }),
    ];
    for (what, change) in changes {
        undress(&mut world);
        for _ in 0..3 {
            frame(&mut world, &mut schedule, 0.001);
        }
        assert!(names(&world, holder).is_empty(), "before {what}");
        change(&mut world, holder);
        frame(&mut world, &mut schedule, 0.001);
        assert_eq!(names(&world, holder).len(), 2, "{what}");
    }
}

#[test]
fn a_bodys_names_are_checked_at_the_load() {
    let (mut world, _) = rig();
    clip(&mut world, "person_idle_s", &[&[]]);
    pieces(&mut world, json!({ "smock": { "sprite": "smock" } }));
    let check = |value: Value| {
        let components = world.resource::<ComponentRegistry>();
        components
            .check_in(PIECES, &value, &world)
            .map_err(|error| error.to_string())
    };
    assert_eq!(
        check(json!({ "frames": "person", "wear": ["smock"] })),
        Ok(())
    );
    for (value, want) in [
        (
            json!({ "frames": "person_idle_s" }),
            "field `frames`: unknown animation prefix `person_idle_s`",
        ),
        (
            json!({ "frames": "pers" }),
            "field `frames`: unknown animation prefix `pers`",
        ),
        (
            json!({ "frames": "person", "wear": ["smock", "smok"] }),
            "field `wear.1`: unknown pieces `smok`",
        ),
        (
            json!({ "frames": "person", "worn": [] }),
            "unknown field `worn`",
        ),
    ] {
        let error = check(value).unwrap_err();
        assert!(error.contains(want), "{error}");
    }
    let cold = json!({ "all": ["cold"] });
    for (value, want) in [
        (json!({ "sprite": "hat", "when": cold }), "hat.when.all.0"),
        (
            json!({ "sprite": "hat", "poses": [{ "show": {} }, { "when": cold, "show": {} }] }),
            "hat.poses.1.when.all.0",
        ),
    ] {
        let hat = serde_json::from_value::<DataRef<Piece>>(value).unwrap();
        let missing = hat.check(&world, "hat").unwrap_err();
        assert_eq!((&*missing.field, &*missing.id), (want, "cold"));
    }
}

// Hands (Sexton's step 12d): limbs, their poses, and which of two is over.

/// The rig with someone's idle and walk clips, two frames each, facing
/// south-east, shoulders on each, and an arm each side in `poses`.
fn armed_rig(poses: &[&str]) -> (World, Schedule) {
    let (mut world, schedule) = rig();
    let shoulders: &[(&str, [f32; 2])] = &[
        ("shoulder_left", [11.0, 6.0]),
        ("shoulder_right", [5.0, 6.0]),
    ];
    clip(&mut world, "person_idle_se", &[shoulders; 2]);
    clip(&mut world, "person_walk_se", &[shoulders; 2]);
    for pose in poses {
        for held in ["arm", "saw", "lamp"] {
            picture(&mut world, &format!("{held}_{pose}_se"), [3.0, 2.0], &[]);
        }
    }
    pieces(
        &mut world,
        json!({
            "right_arm": { "sprite": "arm", "limb": "right", "at": "shoulder_right" },
            "left_arm": { "sprite": "arm", "limb": "left", "at": "shoulder_left" },
        }),
    );
    (world, schedule)
}

/// Puts `holder` in `clip`, as an animator does: from its first frame.
fn play(world: &mut World, holder: Entity, clip: &str) {
    world.insert(holder, AnimationState::new(clip));
    let assets = world.resource::<AssetRegistry>();
    let first = assets.sprite_id(&format!("{clip}_0")).unwrap();
    world.get_mut::<Sprite>(holder).unwrap().asset_id = first;
}

/// Whether `holder` has the tag `name` from now on.
fn tag(world: &mut World, holder: Entity, name: &str, on: bool) {
    let tags = world.get_mut::<Tags>(holder).unwrap();
    if on {
        tags.insert(name);
    } else {
        tags.remove(name);
    }
}

#[test]
fn a_limbs_pose_is_the_last_worn_pieces_that_names_it() {
    let (mut world, mut schedule) = armed_rig(&["low", "held", "raised", "carried", "swung"]);
    pieces(
        &mut world,
        json!({
            "rest": { "sprite": "none", "at": "none", "poses": [{ "show": { "right": "low", "left": "low" } }] },
            "saw": { "sprite": "saw", "limb": "right", "at": "shoulder_right", "when": { "none": ["away"] }, "poses": [
                { "clip": "walk", "show": { "right": "carried" } },
                { "when": { "all": ["working"] }, "show": { "right": "raised" } },
                { "show": { "right": "held" } },
            ] },
            "glove": { "sprite": "none", "at": "none", "poses": [{ "clip": "walk", "show": { "right": "swung" } }] },
        }),
    );
    let holds = ["rest", "right_arm", "left_arm", "saw"];
    let holder = person(&mut world, "person_idle_se", wearing(&holds));
    world.insert(holder, Tags::default());
    let mut held = |world: &mut World| {
        frame(world, &mut schedule, 0.0);
        names(world, holder)[1..].join(" ")
    };
    // The saw says how the right hand is held, and nothing of the left,
    // which the piece before it does.
    assert_eq!(held(&mut world), "arm_held_se arm_low_se saw_held_se");
    // The first of its rows that fits, by the tags and by the clip.
    tag(&mut world, holder, "working", true);
    assert_eq!(held(&mut world), "arm_raised_se arm_low_se saw_raised_se");
    play(&mut world, holder, "person_walk_se");
    assert_eq!(held(&mut world), "arm_carried_se arm_low_se saw_carried_se");
    // A piece worn later with a row for the walk alone wins there alone.
    let gloved = wearing(&holds).with_piece("glove");
    world.insert(holder, gloved);
    assert_eq!(held(&mut world), "arm_swung_se arm_low_se saw_swung_se");
    play(&mut world, holder, "person_idle_se");
    assert_eq!(held(&mut world), "arm_raised_se arm_low_se saw_raised_se");
    // Put away, the saw holds nothing.
    tag(&mut world, holder, "away", true);
    assert_eq!(held(&mut world), "arm_low_se arm_low_se");
    // One whose part a later piece has still says how its limb is held,
    // which may be its own arm in brass.
    pieces(
        &mut world,
        json!({
            "right_arm": { "sprite": "arm", "limb": "right", "at": "shoulder_right", "parts": ["right"],
                "poses": [{ "show": { "right": "held" } }] },
            "brass": { "sprite": "saw", "limb": "right", "at": "shoulder_right", "parts": ["right"] },
        }),
    );
    let brass = wearing(&["right_arm", "brass"]);
    world.insert(holder, brass);
    assert_eq!(held(&mut world), "saw_held_se");
}

#[test]
fn a_clip_that_names_no_facing_has_its_whole_name() {
    let (mut world, mut schedule) = armed_rig(&["low", "held"]);
    pieces(
        &mut world,
        json!({ "saw": { "sprite": "saw", "limb": "right", "at": "shoulder_right", "poses": [
            { "clip": "rise", "show": { "right": "held" } },
            { "show": { "right": "low" } },
        ] } }),
    );
    let holder = person(&mut world, "person_idle_se", wearing(&["saw"]));
    // One fall for every way he may face, its name ending as his facing
    // does, on a picture that has one.
    let rise = world.resource::<AnimationRegistry>().get("person_idle_se");
    let rise = rise.unwrap().clone();
    let clips = world.resource_mut::<AnimationRegistry>();
    clips.insert("person_rise".to_owned(), rise);
    for (clip, want) in [
        ("person_idle_se", "saw_low_se"),
        ("person_rise", "saw_held_se"),
    ] {
        world.insert(holder, AnimationState::new(clip));
        frame(&mut world, &mut schedule, 0.0);
        assert_eq!(names(&world, holder)[1..], [want], "{clip}");
    }
}

#[test]
fn a_blow_moves_every_limb_on_the_bodys_frame() {
    let (mut world, mut schedule) = armed_rig(&["guard", "up", "back", "across", "down"]);
    // A clip that borrows its frames, the first of them twice.
    let shoulders: &[(&str, [f32; 2])] = &[
        ("shoulder_left", [11.0, 6.0]),
        ("shoulder_right", [5.0, 6.0]),
    ];
    clip(&mut world, "person_fight_se", &[shoulders; 3]);
    let assets = world.resource::<AssetRegistry>();
    let fight = [0, 0, 1, 2].map(|n| {
        let sprite = assets.sprite_id(&format!("person_fight_se_{n}")).unwrap();
        AnimationFrame {
            sprite,
            duration_ms: 100,
            sound: None,
        }
    });
    let strike = AnimationData {
        looping: false,
        frames: fight.to_vec(),
    };
    let clips = world.resource_mut::<AnimationRegistry>();
    clips.insert("person_strike_se".to_owned(), strike);
    pieces(
        &mut world,
        json!({ "saw": { "sprite": "saw", "limb": "right", "at": "shoulder_right", "poses": [
            { "clip": "strike", "show": { "right": ["up", "back", "across", "down"], "left": ["guard", "guard", "up"] } },
        ] } }),
    );
    let holder = person(
        &mut world,
        "person_fight_se",
        wearing(&["right_arm", "left_arm", "saw"]),
    );
    // His own clip has no row. The strike has, and begins on the picture he
    // shows.
    frame(&mut world, &mut schedule, 0.0);
    assert_eq!(names(&world, holder), ["person_fight_se_0"]);
    world.insert(holder, AnimationState::new("person_strike_se"));
    let mut seen = Vec::new();
    for _ in 0..4 {
        frame(&mut world, &mut schedule, 0.0);
        seen.push(names(&world, holder).join(" "));
        frame(&mut world, &mut schedule, 0.1);
    }
    assert_eq!(
        seen,
        [
            "person_fight_se_0 arm_up_se arm_guard_se saw_up_se",
            "person_fight_se_0 arm_back_se arm_guard_se saw_back_se",
            "person_fight_se_1 arm_across_se arm_up_se saw_across_se",
            // The left hand's list is a pose short: its last stays.
            "person_fight_se_2 arm_down_se arm_up_se saw_down_se",
        ]
    );
}

/// The pose of `holder`'s right arm, `-` for none, on each of `count`
/// frames at 60 a second, its first letter.
fn arm_poses(world: &mut World, schedule: &mut Schedule, holder: Entity, count: usize) -> String {
    (0..count)
        .map(|_| {
            frame(world, schedule, DT);
            let names = names(world, holder);
            let arm = names.iter().find_map(|name| name.strip_prefix("arm_"));
            arm.map_or('-', |pose| pose.chars().next().unwrap())
        })
        .collect()
}

#[test]
fn an_arms_own_clip_runs_on_when_the_bodys_changes() {
    for (again, want) in [
        (false, "lllmmmuuuuuuuuuuuuuu"),
        (true, "lllmmmuuuuuulllmmmuu"),
    ] {
        let (mut world, mut schedule) = armed_rig(&["low", "mid", "up"]);
        // 3, 3 and 6 frames, on whatever clip the body plays.
        pieces(
            &mut world,
            json!({ "wave": { "sprite": "none", "at": "none", "poses": [
                { "seconds": [0.05, 0.05, 0.1], "loop": again, "show": { "right": ["low", "mid", "up"] } },
            ] } }),
        );
        let wear = wearing(&["right_arm", "wave"]);
        let holder = person(&mut world, "person_walk_se", wear);
        // He stops halfway through the second pose and walks on in the
        // third.
        let mut seen = arm_poses(&mut world, &mut schedule, holder, 4);
        play(&mut world, holder, "person_idle_se");
        seen += &arm_poses(&mut world, &mut schedule, holder, 4);
        play(&mut world, holder, "person_walk_se");
        seen += &arm_poses(&mut world, &mut schedule, holder, 12);
        assert_eq!(seen, want, "loop {again}");
    }
}

#[test]
fn an_arms_own_clip_starts_over_each_time_it_is_chosen() {
    use tungsten_core::save::{self, capture_world, restore_world};
    #[derive(Clone)]
    struct Marker;

    let street = || {
        let (mut world, schedule) = armed_rig(&["low", "mid", "up", "held"]);
        let poses = ["low", "mid", "up"];
        pieces(
            &mut world,
            json!({
                "wave": { "sprite": "none", "at": "none", "poses": [
                    { "when": { "all": ["working"] }, "show": { "right": "held" } },
                    { "when": { "all": ["waving"] }, "seconds": 0.05, "show": { "right": poses } },
                ] },
                "sign": { "sprite": "none", "at": "none", "poses": [
                    { "clip": "swim", "show": { "right": "held" } },
                    { "when": { "all": ["signing"] }, "seconds": 0.05, "show": { "right": poses } },
                ] },
            }),
        );
        picture(&mut world, "heap", [8.0, 14.0], &[]);
        let wear = wearing(&["right_arm", "wave", "sign"]);
        let holder = person(&mut world, "person_idle_se", wear);
        world.insert(holder, Tags::default());
        save::name(&mut world, holder, None, "waver").unwrap();
        (world, schedule, holder)
    };
    let (mut world, mut schedule, holder) = street();
    let mut run = |world: &mut World, count| arm_poses(world, &mut schedule, holder, count);
    assert_eq!(run(&mut world, 2), "--");
    tag(&mut world, holder, "waving", true);
    assert_eq!(run(&mut world, 5), "lllmm");
    // Another row takes the arm, and gives it back.
    tag(&mut world, holder, "working", true);
    assert_eq!(run(&mut world, 3), "hhh");
    tag(&mut world, holder, "working", false);
    assert_eq!(run(&mut world, 5), "lllmm");
    // Another piece's row, second there too, and gives it back.
    for signing in [true, false] {
        tag(&mut world, holder, "signing", signing);
        assert_eq!(run(&mut world, 5), "lllmm");
    }
    // None fits for a while.
    tag(&mut world, holder, "waving", false);
    assert_eq!(run(&mut world, 3), "---");
    tag(&mut world, holder, "waving", true);
    assert_eq!(run(&mut world, 4), "lllm");
    // A sprite of another name, in which he draws alone.
    let own = world.get::<Sprite>(holder).unwrap().asset_id;
    let heap = world.resource::<AssetRegistry>().sprite_id("heap").unwrap();
    world.get_mut::<Sprite>(holder).unwrap().asset_id = heap;
    world.remove_component::<AnimationState>(holder);
    assert_eq!(run(&mut world, 2), "--");
    world.insert(holder, AnimationState::new("person_idle_se"));
    world.get_mut::<Sprite>(holder).unwrap().asset_id = own;
    assert_eq!(run(&mut world, 4), "lllm");
    // A hit stop holds it: four steps, then the two the pose had left.
    hit_stop(&mut world, holder, 4.0 * DT);
    assert_eq!(run(&mut world, 9), "mmmmmmuuu");
    // Loaded into a fresh world, it begins again.
    let saved = capture_world(&world).unwrap();
    let (mut loaded, mut schedule, holder) = street();
    restore_world(&mut loaded, &saved, &(Marker,)).unwrap();
    assert_eq!(arm_poses(&mut loaded, &mut schedule, holder, 4), "lllm");
}

#[test]
fn a_limb_without_a_pose_is_not_drawn() {
    let (mut world, mut schedule) = armed_rig(&["low"]);
    pieces(
        &mut world,
        json!({
            "sleeve": { "sprite": "arm", "limb": "right", "at": "shoulder_right", "parts": ["sleeve"] },
            "rest": { "sprite": "none", "at": "none", "poses": [
                { "clip": "walk", "show": { "left": "low", "right": [] } },
            ] },
        }),
    );
    let wear = wearing(&["sleeve", "right_arm", "left_arm", "rest"]);
    let holder = person(&mut world, "person_idle_se", wear);
    frame(&mut world, &mut schedule, DT);
    assert_eq!(names(&world, holder), ["person_idle_se_0"]);
    // A row for one of them, and an empty list for the other.
    play(&mut world, holder, "person_walk_se");
    frame(&mut world, &mut schedule, 0.0);
    assert_eq!(names(&world, holder), ["person_walk_se_0", "arm_low_se"]);
    assert_eq!(stack(&world, holder)[1].1, [8, 4], "on the left shoulder");
    assert!(world.resource::<Wardrobe>().missed.is_empty());
}

#[test]
fn a_row_puts_the_first_hand_under_the_second() {
    let (mut world, mut schedule) = armed_rig(&["across", "low", "up"]);
    picture(&mut world, "cuff_across_se", [3.0, 2.0], &[]);
    let table: PieceOrders = serde_json::from_value(json!({
        "from": 90, "under": { "saw_across_se": { "lamp_low_se": 60 } }
    }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("people", table);
    pieces(
        &mut world,
        json!({
            "right_arm": { "sprite": "arm", "limb": "right", "at": "shoulder_right", "place": 92 },
            "left_arm": { "sprite": "arm", "limb": "left", "at": "shoulder_left", "place": 90 },
            "cuff": { "sprite": "cuff", "limb": "right", "at": "shoulder_right", "place": 80 },
            "saw": { "sprite": "saw", "limb": "right", "at": "shoulder_right", "place": 95,
                "poses": [{ "show": { "right": "across" } }] },
            "lamp": { "sprite": "lamp", "limb": "left", "at": "shoulder_left", "place": 94, "poses": [
                { "when": { "all": ["raised"] }, "show": { "left": "up" } },
                { "show": { "left": "low" } },
            ] },
        }),
    );
    let wear = wearing(&["saw", "cuff", "right_arm", "left_arm", "lamp"]);
    let holder = person(&mut world, "person_idle_se", wear);
    world.insert(holder, Tags::default());
    let mut order = |world: &mut World| {
        frame(world, &mut schedule, 0.0);
        names(world, holder)[1..].join(" ")
    };
    // The saw is across a lamp held low: the arm and the saw, both from 90
    // up, go down to 60 in their own order, under the cuff, which stays.
    assert_eq!(
        order(&mut world),
        "arm_across_se saw_across_se cuff_across_se arm_low_se lamp_low_se"
    );
    // The lamp raised has no row: each hand by its own place.
    tag(&mut world, holder, "raised", true);
    assert_eq!(
        order(&mut world),
        "cuff_across_se arm_up_se arm_across_se lamp_up_se saw_across_se"
    );
    // Three rows for the one hand: under the lowest thing it crosses,
    // whichever is worn first.
    tag(&mut world, holder, "raised", false);
    let table: PieceOrders = serde_json::from_value(json!({ "from": 90, "under": {
        "saw_across_se": { "arm_low_se": 85, "lamp_low_se": 60 },
        "arm_across_se": { "arm_low_se": 85 },
    } }))
    .unwrap();
    world.resource_mut::<DataRegistry>().insert("people", table);
    for wear in [
        ["saw", "cuff", "right_arm", "left_arm", "lamp"],
        ["right_arm", "cuff", "saw", "lamp", "left_arm"],
    ] {
        world.insert(holder, wearing(&wear));
        assert_eq!(
            order(&mut world),
            "arm_across_se saw_across_se cuff_across_se arm_low_se lamp_low_se"
        );
    }
}

/// The `piece_orders` entries `tables`, an object of them by ID.
fn orders(world: &mut World, tables: Value) {
    let tables: BTreeMap<String, PieceOrders> = serde_json::from_value(tables).unwrap();
    for (id, table) in tables {
        world.resource_mut::<DataRegistry>().insert(id, table);
    }
}

#[test]
fn a_picture_stands_elsewhere_while_another_shows() {
    let (mut world, mut schedule) = rig();
    clip(&mut world, "person_idle_s", &[&[("head", [8.0, 4.0])]]);
    let places = [
        ("mail", 30),
        ("pad", 40),
        ("hood", 50),
        ("cape", 60),
        ("none", 70),
    ];
    for (name, place) in places {
        if name != "none" {
            picture(&mut world, &format!("{name}_s"), [8.0, 8.0], &[]);
        }
        let piece = json!({ name: { "sprite": name, "at": "head", "place": place } });
        pieces(&mut world, piece);
    }
    let mut order = |world: &mut World, wear: &[&str]| {
        let holder = person(world, "person_idle_s", wearing(wear));
        frame(world, &mut schedule, 0.0);
        names(world, holder)[1..].join(" ").replace("_s", "")
    };
    let all = ["cape", "hood", "pad", "mail"];
    assert_eq!(
        order(&mut world, &all),
        "mail pad hood cape",
        "each its own"
    );

    // Up over the hood with the mail, and the cape down under it all with
    // any of two; alone, or with a picture that is missing, each stays.
    orders(
        &mut world,
        json!({ "b": { "places": {
            "pad_s": [{ "with": ["mail_s"], "place": 55 }],
            "cape_s": [{ "with": ["bell_s", "hood_s"], "place": 10 }],
            "mail_s": [{ "with": ["none_s"], "place": 90 }],
        } } }),
    );
    assert_eq!(order(&mut world, &all), "cape mail hood pad");
    assert_eq!(order(&mut world, &["pad", "hood"]), "pad hood");
    assert_eq!(order(&mut world, &["cape", "pad"]), "pad cape");
    assert_eq!(order(&mut world, &["mail", "pad", "none"]), "mail pad");

    // The first row that fits is taken, whichever is lower, and a second
    // entry's rows come after the first's, by their IDs.
    orders(
        &mut world,
        json!({
            "b": { "places": { "pad_s": [
                { "with": ["bell_s"], "place": 1 },
                { "with": ["hood_s"], "place": 55 },
                { "with": ["mail_s"], "place": 10 },
            ] } },
            "c": { "places": { "pad_s": [{ "with": ["cape_s"], "place": 65 }] } },
        }),
    );
    assert_eq!(order(&mut world, &all), "mail hood pad cape");
    assert_eq!(order(&mut world, &["cape", "pad", "mail"]), "pad mail cape");
    assert_eq!(order(&mut world, &["cape", "pad"]), "cape pad");
    orders(
        &mut world,
        json!({ "a": { "places": { "pad_s": [{ "with": ["hood_s"], "place": 70 }] } } }),
    );
    assert_eq!(order(&mut world, &all), "mail hood cape pad");

    // A row moves its picture among those of its new place as if it were its
    // own: the later worn is over.
    orders(
        &mut world,
        json!({ "a": { "places": { "pad_s": [{ "with": ["hood_s"], "place": 60 }] } } }),
    );
    assert_eq!(order(&mut world, &all), "mail hood cape pad");
    let turned = ["pad", "cape", "hood", "mail"];
    assert_eq!(order(&mut world, &turned), "mail hood pad cape");
}

#[test]
fn an_under_asks_for_the_place_a_row_has_given() {
    let (mut world, mut schedule) = armed_rig(&["across", "low"]);
    pieces(
        &mut world,
        json!({
            "right_arm": { "sprite": "arm", "limb": "right", "at": "shoulder_right", "place": 92 },
            "saw": { "sprite": "saw", "limb": "right", "at": "shoulder_right", "place": 95,
                "poses": [{ "show": { "right": "across" } }] },
            "lamp": { "sprite": "lamp", "limb": "left", "at": "shoulder_left", "place": 70,
                "poses": [{ "show": { "left": "low" } }] },
        }),
    );
    let wear = wearing(&["right_arm", "saw", "lamp"]);
    let holder = person(&mut world, "person_idle_se", wear);
    let mut order = |world: &mut World| {
        frame(world, &mut schedule, 0.0);
        names(world, holder)[1..].join(" ").replace("_se", "")
    };
    let under = json!({ "from": 90, "under": { "saw_across_se": { "lamp_low_se": 60 } } });
    let row = |picture: &str, place: i32| json!({ picture: [{ "with": ["lamp_low_se"], "place": place }] });
    orders(&mut world, json!({ "a": under }));
    assert_eq!(order(&mut world), "arm_across saw_across lamp_low");

    // A later entry's row doesn't undo an earlier one's `under`: all rows
    // are given first.
    orders(
        &mut world,
        json!({ "b": { "places": row("saw_across_se", 99) } }),
    );
    assert_eq!(order(&mut world), "arm_across saw_across lamp_low");

    // Carried below `from`, the arm is out of the rule and keeps its row.
    orders(
        &mut world,
        json!({ "b": { "places": row("arm_across_se", 80) } }),
    );
    assert_eq!(order(&mut world), "saw_across lamp_low arm_across");

    // Carried over it, the arm is under the rule, where it was not.
    pieces(
        &mut world,
        json!({ "right_arm": { "sprite": "arm", "limb": "right", "at": "shoulder_right", "place": 75 } }),
    );
    orders(&mut world, json!({ "b": {} }));
    assert_eq!(order(&mut world), "saw_across lamp_low arm_across");
    orders(
        &mut world,
        json!({ "b": { "places": row("arm_across_se", 91) } }),
    );
    assert_eq!(order(&mut world), "arm_across saw_across lamp_low");

    // Left out, `from` is 0 and lowers all that stands at it or over.
    orders(
        &mut world,
        json!({ "a": { "under": { "saw_across_se": { "lamp_low_se": 60 } } }, "b": {} }),
    );
    assert_eq!(order(&mut world), "arm_across saw_across lamp_low");
}

// What a worn item shows (Sexton's step 12d).

/// The rig with every kit plugin, someone standing with a head, bare or in
/// a hat of his own, and the item `bases`, an object of them by ID.
fn outfitter(bases: Value) -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(AssetRegistry::new());
    world.insert_resource(AnimationRegistry::new());
    let mut schedule = Schedule::new();
    KitPlugins::set().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    clip(&mut world, "person_idle_s", &[&[("head", [8.0, 4.0])]]);
    for name in ["hat", "hood", "crown", "plume"] {
        picture(&mut world, &format!("{name}_s"), [3.0, 5.0], &[]);
    }
    pieces(
        &mut world,
        json!({
            "hat": { "sprite": "hat", "at": "head", "parts": ["hat"] },
            "hood": { "sprite": "hood", "at": "head", "parts": ["hat"] },
            "crown": { "sprite": "crown", "at": "head", "parts": ["hat"] },
            "plume": { "sprite": "plume", "at": "head" },
        }),
    );
    let bases: BTreeMap<String, ItemBase> = serde_json::from_value(bases).unwrap();
    for (id, base) in bases {
        world.resource_mut::<DataRegistry>().insert(id, base);
    }
    (world, schedule)
}

/// The names of what `holder` shows over his body after a frame.
fn over_body(world: &mut World, schedule: &mut Schedule, holder: Entity) -> String {
    frame(world, schedule, 0.0);
    names(world, holder)[1..].join(" ")
}

#[test]
fn a_worn_bases_piece_shows_until_the_take_off() {
    let (mut world, mut schedule) = outfitter(json!({
        "hood": { "name": "Hood", "icon": "hood", "slot": "hood", "pieces": ["hood", "plume"] },
    }));
    let holder = person(&mut world, "person_idle_s", wearing(&["hat"]));
    let bag = Inventory::new(2).with_slot("over", "hood");
    world.insert(holder, bag.with_item(Item::new("hood")));
    let (cell, worn) = (|| ItemPlace::Cell(0), || ItemPlace::worn("over"));
    // Carried it shows nothing; worn it comes after his own hat, and takes
    // the hat's place until it is off.
    assert_eq!(over_body(&mut world, &mut schedule, holder), "hat_s");
    move_item(&mut world, holder, cell(), worn()).unwrap();
    assert_eq!(
        over_body(&mut world, &mut schedule, holder),
        "hood_s plume_s"
    );
    move_item(&mut world, holder, worn(), cell()).unwrap();
    assert_eq!(over_body(&mut world, &mut schedule, holder), "hat_s");

    // Someone who is not drawn in pieces wears it all the same.
    let bag = Inventory::new(1).with_slot("over", "hood");
    let other = world.spawn_with((bag.with_item(Item::new("hood")),));
    move_item(&mut world, other, cell(), worn()).unwrap();
    frame(&mut world, &mut schedule, 0.0);
    assert!(!world.has::<SpriteLayers>(other));
}

#[test]
fn a_later_slots_piece_wins_its_part() {
    let (mut world, mut schedule) = outfitter(json!({
        "hood": { "name": "Hood", "icon": "hood", "slot": "head", "pieces": ["hood"] },
        "crown": { "name": "Crown", "icon": "crown", "slot": "head", "pieces": [
            "crown", { "piece": "plume", "slot": "a_first" },
        ] },
    }));
    let holder = person(&mut world, "person_idle_s", wearing(&["hat"]));
    let bag = Inventory::new(2)
        .with_slot("b_second", "head")
        .with_slot("a_first", "head")
        .with_item(Item::new("hood"))
        .with_item(Item::new("crown"));
    world.insert(holder, bag);
    let mut wear = |world: &mut World, moves: [(ItemPlace, &str); 2]| {
        for (from, to) in moves {
            move_item(world, holder, from, ItemPlace::worn(to)).unwrap();
        }
        over_body(world, &mut schedule, holder)
    };
    // The last slot by name has the hat's part, whichever was put on last;
    // the plume is the first slot's alone.
    let (hood, crown) = (ItemPlace::Cell(0), ItemPlace::Cell(1));
    let shown = wear(&mut world, [(crown, "b_second"), (hood, "a_first")]);
    assert_eq!(shown, "crown_s");
    let (first, second) = (ItemPlace::worn("a_first"), ItemPlace::worn("b_second"));
    let shown = wear(&mut world, [(first, "b_second"), (second, "b_second")]);
    assert_eq!(shown, "plume_s hood_s");
}

#[test]
fn a_piece_that_two_items_show_is_drawn_once() {
    let (mut world, mut schedule) = outfitter(json!({
        "feather": { "name": "Feather", "icon": "plume", "slot": "head", "pieces": ["plume"] },
    }));
    let holder = person(&mut world, "person_idle_s", wearing(&["plume", "hat"]));
    let bag = Inventory::new(2)
        .with_slot("a_first", "head")
        .with_slot("b_second", "head")
        .with_item(Item::new("feather"))
        .with_item(Item::new("feather"));
    world.insert(holder, bag);
    assert_eq!(
        over_body(&mut world, &mut schedule, holder),
        "plume_s hat_s"
    );
    // Over the hat now, where the last of them comes.
    for (cell, slot) in [(0, "a_first"), (1, "b_second")] {
        move_item(
            &mut world,
            holder,
            ItemPlace::Cell(cell),
            ItemPlace::worn(slot),
        )
        .unwrap();
        assert_eq!(
            over_body(&mut world, &mut schedule, holder),
            "hat_s plume_s",
            "{slot}"
        );
    }
}

#[test]
fn a_base_that_names_no_such_piece_fails_the_load() {
    let (world, _) = outfitter(json!({}));
    let check = |pieces: Value| {
        let base = json!({ "name": "Hood", "icon": "hood_s", "slot": "hood", "pieces": pieces });
        let base = serde_json::from_value::<ItemBase>(base).map_err(|e| e.to_string())?;
        let missing = DataRef::inline(base).check(&world, "").err();
        missing.map_or(Ok(()), |missing| {
            Err(format!(
                "{}: {} `{}`",
                missing.field, missing.kind, missing.id
            ))
        })
    };
    assert_eq!(
        check(json!(["hood", { "piece": "plume", "slot": "over" }])),
        Ok(())
    );
    for (pieces, want) in [
        (json!(["hood", "hod"]), "pieces.1: pieces `hod`"),
        (
            json!([{ "piece": "hod", "slot": "over" }]),
            "pieces.0: pieces `hod`",
        ),
        (
            json!([{ "piece": "hood", "slot": "Over" }]),
            "pieces.0.slot: `Over`",
        ),
        (
            json!([{ "piece": "hood" }]),
            "a `pieces` ID, or { piece, slot }",
        ),
        (json!(vec!["hood"; 9]), "pieces: at most 8"),
    ] {
        let error = check(pieces).unwrap_err();
        assert!(error.contains(want), "{error}");
    }
    let bare = json!({ "name": "Rag", "icon": "hood_s", "pieces": ["hood"] });
    let error = serde_json::from_value::<ItemBase>(bare).unwrap_err();
    assert!(error.to_string().contains("no `slot`"), "{error}");
}
