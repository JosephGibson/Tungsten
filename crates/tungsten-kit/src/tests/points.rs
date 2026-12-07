use super::*;
use serde_json::{Value, json};
use tungsten_core::{AssetRegistry, ComponentRegistry, Position, PrefabData, PrefabRegistry};

/// A World with the points component, prefabs, and the sprite `hero`'s
/// shape noted: anchored at its feet `(8, 16)`, its `hand` at `(14, 6)`
/// and its `head` at `(8, 0)`.
fn rig() -> World {
    let mut world = World::new();
    let mut schedule = Schedule::new();
    PointsPlugin.build(&mut schedule, &mut world);
    let mut assets = AssetRegistry::new();
    assets.note_sprite_shape(
        "hero",
        Some([8.0, 16.0]),
        BTreeMap::from([
            ("hand".to_owned(), [14.0, 6.0]),
            ("head".to_owned(), [8.0, 0.0]),
        ]),
        BTreeMap::new(),
    );
    assets.intern_sprite("bare");
    world.insert_resource(assets);
    world.insert_resource(PrefabRegistry::new());
    world
}

fn prefab(world: &mut World, id: &str, value: Value) {
    let data: PrefabData = serde_json::from_value(value).unwrap_or_else(|e| panic!("{id}: {e}"));
    world
        .resource_mut::<PrefabRegistry>()
        .insert(id.to_owned(), data);
}

fn check(world: &World, value: &Value) -> Result<(), String> {
    world
        .resource::<ComponentRegistry>()
        .check_in(POINTS, value, world)
        .map_err(|e| e.to_string())
}

fn facing_left() -> Facing {
    let mut facing = Facing::new();
    facing.face(Vec2::NEG_X);
    facing
}

#[test]
fn a_point_is_its_offset_from_the_position_mirrored_while_facing_left() {
    let mut world = rig();
    prefab(
        &mut world,
        "duelist",
        json!({ "components": { "points": { "blade": [8.0, -6.0], "boot": [0, 4] } } }),
    );
    let duelist = world.spawn_prefab("duelist", [100.0, 50.0]).unwrap();
    let points = world.get::<BodyPoints>(duelist).unwrap();
    assert_eq!(
        points.iter().collect::<Vec<_>>(),
        [
            ("blade", Vec2::new(8.0, -6.0)),
            ("boot", Vec2::new(0.0, 4.0))
        ]
    );
    // No `Position`: the transform's.
    assert_eq!(
        point(&world, duelist, "blade"),
        Some(Vec2::new(108.0, 44.0))
    );
    assert_eq!(point(&world, duelist, "sword"), None);
    // A body's `Position` before its transform's.
    world.insert(duelist, Position::new(10.0, 20.0));
    assert_eq!(point(&world, duelist, "blade"), Some(Vec2::new(18.0, 14.0)));
    world.insert(duelist, Facing::new());
    assert_eq!(point(&world, duelist, "blade"), Some(Vec2::new(18.0, 14.0)));
    world.insert(duelist, facing_left());
    assert_eq!(point(&world, duelist, "blade"), Some(Vec2::new(2.0, 14.0)));
    assert_eq!(point(&world, duelist, "boot"), Some(Vec2::new(10.0, 24.0)));
    // A facing straight up keeps the offset as written.
    let mut up = Facing::new();
    up.face(Vec2::NEG_Y);
    world.insert(duelist, up);
    assert_eq!(point(&world, duelist, "blade"), Some(Vec2::new(18.0, 14.0)));
    // An entity without points has none.
    let bare = world.spawn_with((Position::new(0.0, 0.0),));
    assert_eq!(point(&world, bare, "blade"), None);
}

#[test]
fn sprite_points_are_the_sprites_less_its_anchor_times_the_spawns_scale() {
    let mut world = rig();
    prefab(
        &mut world,
        "hero",
        json!({ "sprite": { "asset_id": "hero" }, "components": { "points": "sprite" } }),
    );
    prefab(
        &mut world,
        "giant",
        json!({
            "sprite": { "asset_id": "hero" },
            "scale": [2.0, 3.0],
            "components": { "points": "sprite" }
        }),
    );
    let hero = world.spawn_prefab("hero", [40.0, 80.0]).unwrap();
    assert_eq!(
        world.get::<BodyPoints>(hero).unwrap(),
        &BodyPoints::new()
            .with("hand", Vec2::new(6.0, -10.0))
            .with("head", Vec2::new(0.0, -16.0))
    );
    assert_eq!(point(&world, hero, "hand"), Some(Vec2::new(46.0, 70.0)));
    world.insert(hero, facing_left());
    assert_eq!(point(&world, hero, "hand"), Some(Vec2::new(34.0, 70.0)));
    let giant = world.spawn_prefab("giant", [0.0, 0.0]).unwrap();
    assert_eq!(
        world.get::<BodyPoints>(giant).unwrap().get("hand"),
        Some(Vec2::new(12.0, -30.0))
    );
    // A sprite with no points gives none.
    prefab(
        &mut world,
        "plain",
        json!({ "sprite": { "asset_id": "bare" }, "components": { "points": "sprite" } }),
    );
    let plain = world.spawn_prefab("plain", [0.0, 0.0]).unwrap();
    assert_eq!(world.get::<BodyPoints>(plain).unwrap().iter().count(), 0);
}

#[test]
fn the_scene_form_refuses_what_it_cannot_place() {
    let world = rig();
    assert_eq!(check(&world, &json!({ "hand": [1, 2] })), Ok(()));
    for (value, wanted) in [
        (json!({}), "no points"),
        (json!({ "": [0, 0] }), "not empty"),
        (json!({ "hand": [16385.0, 0.0] }), "within ±16384"),
        (json!({ "hand": [0.0] }), "length 2"),
        (json!("sprites"), "`\"sprite\"` or an object of points"),
        (json!(["hand"]), "`\"sprite\"` or an object of points"),
    ] {
        let error = check(&world, &value).unwrap_err();
        assert!(error.contains(wanted), "{value}: {error}");
    }
    // `"sprite"` reads a prefab's sprite: a scene entry has none.
    let error = check(&world, &json!("sprite")).unwrap_err();
    assert!(
        error.contains("(no sprite to read the points from)"),
        "{error}"
    );
    let mut world = rig();
    prefab(
        &mut world,
        "ghost",
        json!({ "components": { "points": "sprite" } }),
    );
    let error = world
        .spawn_prefab("ghost", [0.0, 0.0])
        .unwrap_err()
        .to_string();
    assert!(error.contains("no sprite to read"), "{error}");
}

#[test]
fn the_rows_name_each_point() {
    let points = BodyPoints::new()
        .with("hand", Vec2::new(6.0, -10.0))
        .with("head", Vec2::new(0.0, -16.0));
    assert_eq!(
        points.inspect_rows(),
        [(
            "points",
            "hand (6.00, -10.00), head (0.00, -16.00)".to_owned()
        )]
    );
    assert_eq!(
        BodyPoints::new().inspect_rows(),
        [("points", "none".to_owned())]
    );
}
