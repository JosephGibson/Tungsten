use super::*;
use tungsten_core::input::GamepadButton;
use tungsten_core::ui::ui_route_system;
use tungsten_core::{
    Binding, DataRegistry, GamepadId, InputState, KeyCode, Stage, Time, Transform,
};

use crate::foundation::trace::KitTrace;
use crate::intent::action_input::ActionInputPlugin;
use crate::react::counters::{CountersPlugin, Flags};
use crate::react::cues::{CueAction, Cues, CuesPlugin};
use crate::story::dialogue::{Conversation, DialoguePlugin, Speaker};
use crate::story::runner::{Dialogue, talk};

const E: Binding = Binding::Key {
    code: KeyCode::KeyE,
};
const PAD_WEST: Binding = Binding::GamepadButton {
    button: GamepadButton::West,
};

fn world() -> (World, Schedule) {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(WorldLabels::default());
    let mut schedule = Schedule::new();
    InteractPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    (world, schedule)
}

fn at(x: f32, y: f32) -> Transform {
    Transform::from_position(Vec2::new(x, y))
}

/// One fixed step and one frame's presentation; the step's presses.
fn step(world: &mut World, schedule: &mut Schedule) -> Vec<Interacted> {
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::FixedUpdate, world, |_, _| {});
    let sent = world
        .resource::<EventQueue<Interacted>>()
        .iter_current()
        .copied()
        .collect();
    world.flush_events();
    sent
}

fn focus(world: &World, interactor: Entity) -> Option<Entity> {
    world.get::<Interactor>(interactor).unwrap().focus()
}

fn press(world: &mut World, interactor: Entity, down: bool) {
    world
        .get_mut::<Intent>(interactor)
        .unwrap()
        .set_slot("interact", down, down);
}

/// The frame's prompts: (text, anchor, offset).
fn prompts(world: &mut World, schedule: &mut Schedule) -> Vec<(String, Vec2, Vec2)> {
    schedule.run_stage(Stage::PostUpdate, world, |_, _| {});
    world
        .resource_mut::<WorldLabels>()
        .drain()
        .map(|label| (label.text, label.anchor, label.offset))
        .collect()
}

#[test]
fn the_nearest_interactable_in_reach_takes_the_focus() {
    let (mut world, mut schedule) = world();
    let warden = world.spawn_with((at(0.0, 0.0), Interactor::new(), Intent::default()));
    let lamp = world.spawn_with((at(0.0, 40.0), Interactable::new("Light")));
    let keeper = world.spawn_with((at(30.0, 0.0), Interactable::new("Talk")));
    let _far = world.spawn_with((at(100.0, 0.0), Interactable::new("Read")));
    step(&mut world, &mut schedule);
    assert_eq!(
        focus(&world, warden),
        Some(keeper),
        "the nearer of two in reach"
    );

    world.despawn(keeper);
    step(&mut world, &mut schedule);
    assert_eq!(focus(&world, warden), Some(lamp));

    // A radius widens the reach: 60 px off, reach 48 plus 20.
    world.despawn(lamp);
    let board = world.spawn_with((at(-60.0, 0.0), Interactable::new("Read").with_radius(20.0)));
    step(&mut world, &mut schedule);
    assert_eq!(focus(&world, warden), Some(board));

    // A tie goes to the earlier in the step's order.
    let left = world.spawn_with((at(-20.0, 0.0), Interactable::new("Talk")));
    let right = world.spawn_with((at(20.0, 0.0), Interactable::new("Talk")));
    step(&mut world, &mut schedule);
    let first = if left.id() < right.id() { left } else { right };
    assert_eq!(focus(&world, warden), Some(first));

    // Out of reach of everything: no focus.
    world.get_mut::<Transform>(warden).unwrap().position = Vec2::new(500.0, 0.0);
    step(&mut world, &mut schedule);
    assert_eq!(focus(&world, warden), None);
    assert_eq!(Interactor::new().with_reach(0.0).reach(), 0.0);
}

#[test]
fn a_failed_when_or_who_hides_an_interactable() {
    let (mut world, mut schedule) = world();
    CountersPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let warden = world.spawn_with((
        at(0.0, 0.0),
        Interactor::new(),
        Intent::default(),
        Tags::new(["team.player"]),
    ));
    let lamp = world.spawn_with((
        at(10.0, 0.0),
        Interactable::new("Light")
            .with_when(Condition::not(Condition::flag("lamp.lit").for_game())),
    ));
    let guard = world.spawn_with((
        at(20.0, 0.0),
        Interactable::new("Talk").with_who(TagFilter::new().all(["team.npc"])),
    ));
    let keeper = world.spawn_with((
        at(30.0, 0.0),
        Interactable::new("Talk").with_when(Condition::flag("trusted").for_other()),
    ));
    step(&mut world, &mut schedule);
    assert_eq!(focus(&world, warden), Some(lamp));

    world.resource_mut::<Flags>().set("lamp.lit", true);
    step(&mut world, &mut schedule);
    assert_eq!(
        focus(&world, warden),
        None,
        "the lamp lit, the guard's who fails and the keeper's when"
    );

    world.insert(warden, Flags::new().with("trusted"));
    step(&mut world, &mut schedule);
    assert_eq!(focus(&world, warden), Some(keeper), "past the guard");
    let _ = guard;
}

#[test]
fn one_press_sends_one_interacted_cue() {
    let (mut world, mut schedule) = world();
    CountersPlugin.build(&mut schedule, &mut world);
    CuesPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    world.insert_resource(KitTrace::default());
    let warden = world.spawn_with((at(0.0, 0.0), Interactor::new(), Intent::default()));
    let notice = world.spawn_with((
        at(16.0, 8.0),
        Interactable::new("Read"),
        Cues::new().on(
            "interacted",
            [
                CueAction::counter_add("reads", 1).for_other(),
                CueAction::flag("read", true),
            ],
        ),
    ));
    let reads = |world: &World| {
        world
            .get::<crate::react::counters::Counters>(warden)
            .map_or(0, |counters| counters.get("reads"))
    };

    step(&mut world, &mut schedule);
    assert_eq!(reads(&world), 0, "no press yet");
    press(&mut world, warden, true);
    let sent = step(&mut world, &mut schedule);
    assert_eq!(
        sent,
        [Interacted::new(notice, warden, Vec2::new(16.0, 8.0))]
    );
    assert_eq!(reads(&world), 1, "the interactor is the cue's other");
    assert!(world.get::<Flags>(notice).unwrap().has("read"));
    // Held, not pressed again: nothing more.
    world
        .get_mut::<Intent>(warden)
        .unwrap()
        .set_slot("interact", true, false);
    assert!(step(&mut world, &mut schedule).is_empty());
    assert_eq!(reads(&world), 1);
    // A press with no focus sends nothing.
    world.get_mut::<Transform>(warden).unwrap().position = Vec2::new(400.0, 0.0);
    press(&mut world, warden, true);
    assert!(step(&mut world, &mut schedule).is_empty());
    assert_eq!(reads(&world), 1);
    let traced = world
        .resource::<KitTrace>()
        .iter()
        .filter(|entry| {
            matches!(
                entry.kind,
                TraceKind::Event {
                    name: "interacted",
                    ..
                }
            )
        })
        .count();
    assert_eq!(traced, 1);
}

#[test]
fn the_prompt_reads_the_binding_for_the_last_device() {
    let (mut world, mut schedule) = world();
    ActionInputPlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let mut actions = ActionMap::new();
    actions.replace_bindings("use", vec![E, PAD_WEST]);
    world.insert_resource(actions);
    world.insert_resource(InputState::new());
    let warden = world.spawn_with((
        at(0.0, 0.0),
        Interactor::new(),
        ActionInput::new("left", "right").with_slot("interact", "use"),
        Intent::default(),
    ));
    let keeper = world.spawn_with((
        at(20.0, 0.0),
        Interactable::new("Talk").with_offset(Vec2::new(0.0, -24.0)),
    ));
    assert!(
        prompts(&mut world, &mut schedule).is_empty(),
        "no focus yet"
    );
    step(&mut world, &mut schedule);
    let keys = format!("{} Talk", E.label());
    assert_eq!(
        prompts(&mut world, &mut schedule),
        [(keys.clone(), Vec2::new(20.0, 0.0), Vec2::new(0.0, -24.0))]
    );

    // A pad press routed: the pad's binding.
    world
        .resource_mut::<InputState>()
        .gamepad_button_down(GamepadId::new(0), GamepadButton::South);
    ui_route_system(&mut world);
    assert_eq!(
        world.resource::<UiRouter>().last_device(),
        InputDevice::Gamepad
    );
    let pad = format!("{} Talk", PAD_WEST.label());
    assert_ne!(pad, keys);
    assert_eq!(prompts(&mut world, &mut schedule)[0].0, pad);

    // Rebound: the prompt follows the map.
    world
        .resource_mut::<ActionMap>()
        .replace_bindings("use", vec![E]);
    assert_eq!(
        prompts(&mut world, &mut schedule)[0].0,
        keys,
        "no pad binding"
    );

    // No slot binding: the slot's own name as the action, unbound.
    world.remove_component::<ActionInput>(warden);
    world.get_mut::<Interactor>(warden).unwrap().prompt = None;
    assert_eq!(prompts(&mut world, &mut schedule)[0].0, "Unbound Talk");

    // The focus gone: no prompt.
    world.despawn(keeper);
    assert!(prompts(&mut world, &mut schedule).is_empty());
}

/// A warden focused on a keeper who has a conversation, `keeper.evening`,
/// to start: (world, schedule, warden, keeper).
fn talker() -> (World, Schedule, Entity, Entity) {
    let (mut world, mut schedule) = world();
    DialoguePlugin.build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let chat: Conversation = serde_json::from_str(
        r#"{ "speaker": "keeper", "start": "hi", "nodes": { "hi": { "lines": ["Evening."] } } }"#,
    )
    .unwrap();
    let data = world.resource_mut::<DataRegistry>();
    data.insert("keeper", Speaker::new("Old Tamsin"));
    data.insert("keeper.evening", chat);
    let warden = world.spawn_with((at(0.0, 0.0), Interactor::new(), Intent::default()));
    let keeper = world.spawn_with((at(20.0, 0.0), Interactable::new("Talk")));
    step(&mut world, &mut schedule);
    assert_eq!(focus(&world, warden), Some(keeper));
    (world, schedule, warden, keeper)
}

#[test]
fn no_prompt_while_the_game_clock_stops() {
    // The focus is found on the fixed step a stopped clock skips, so a
    // prompt drawn then would float over whatever covers the game.
    let (mut world, mut schedule, ..) = talker();
    let shown = prompts(&mut world, &mut schedule);
    assert_eq!(shown.len(), 1, "the clock runs");
    type Stop = fn(&mut Time, bool);
    let stops: [(&str, Stop); 4] = [
        ("the game's pause", Time::set_paused),
        ("the stack's hold", Time::set_held),
        ("the editor's stop", Time::set_editing),
        ("a room change's load", Time::set_loading),
    ];
    for (name, stop) in stops {
        stop(world.resource_mut::<Time>(), true);
        for _ in 0..2 {
            step(&mut world, &mut schedule);
            assert!(prompts(&mut world, &mut schedule).is_empty(), "{name}");
        }
        stop(world.resource_mut::<Time>(), false);
        assert_eq!(prompts(&mut world, &mut schedule), shown, "{name} lifted");
    }
}

#[test]
fn no_prompt_while_a_talk_runs() {
    let (mut world, mut schedule, warden, keeper) = talker();
    assert_eq!(prompts(&mut world, &mut schedule).len(), 1, "no talk yet");
    assert!(talk(&mut world, "keeper.evening", keeper, warden));
    // The clock runs on under this talk, and the focus with it: still none.
    for _ in 0..3 {
        step(&mut world, &mut schedule);
        assert_eq!(focus(&world, warden), Some(keeper));
        assert!(prompts(&mut world, &mut schedule).is_empty(), "a talk runs");
    }
    Dialogue::end(&mut world);
    assert_eq!(
        prompts(&mut world, &mut schedule).len(),
        1,
        "the talk ended"
    );
}

#[test]
fn the_prompt_draws_again_once_the_clock_runs_and_the_talk_ends() {
    // A dialogue box's shape: the talk starts and the clock stops under it.
    let (mut world, mut schedule, warden, keeper) = talker();
    let shown = prompts(&mut world, &mut schedule);
    assert!(talk(&mut world, "keeper.evening", keeper, warden));
    world.resource_mut::<Time>().set_held(true);
    for _ in 0..3 {
        step(&mut world, &mut schedule);
        assert!(prompts(&mut world, &mut schedule).is_empty());
    }
    let built = |world: &World| {
        world
            .get::<Interactor>(warden)
            .unwrap()
            .prompt
            .as_ref()
            .map(|(focus, _)| *focus)
    };
    assert_eq!(
        built(&world),
        Some(keeper),
        "the held prompt keeps its text"
    );
    Dialogue::end(&mut world);
    assert!(
        prompts(&mut world, &mut schedule).is_empty(),
        "the talk ended, the clock still held"
    );
    world.resource_mut::<Time>().set_held(false);
    assert_eq!(
        prompts(&mut world, &mut schedule),
        shown,
        "back on the first frame both have ended"
    );
    assert_eq!(built(&world), Some(keeper));
}

#[test]
fn a_world_without_an_interactor_queries_nothing() {
    let (mut world, mut schedule) = world();
    let lamp = world.spawn_with((at(0.0, 0.0), Interactable::new("Light")));
    let walker = world.spawn_with((at(4.0, 0.0), Intent::default()));
    press(&mut world, walker, true);
    for _ in 0..3 {
        assert!(step(&mut world, &mut schedule).is_empty());
        assert!(prompts(&mut world, &mut schedule).is_empty());
    }
    assert!(!world.has_any::<Interactor>());
    // The gate is the holder's presence: the scratch lists stay empty.
    let _ = lamp;

    // An interactor arriving is served from its first step.
    world.insert(walker, Interactor::new());
    step(&mut world, &mut schedule);
    assert_eq!(focus(&world, walker), Some(lamp));
}

/// A `Floors` table: layer `world` (0) the base, `world_1` (1) floor 1's
/// copy of it.
fn floors_table(world: &mut World) {
    use tungsten_core::{Above, Floors, PhysicsLayers, insert_floors};
    let physics = PhysicsLayers::new([("world".to_owned(), 0), ("world_1".to_owned(), 1)]);
    let levels: [(i8, &[&str]); 1] = [(1, &["world_1"])];
    let table = Floors::new(24.0, Above::Hide, &["world"], &levels, &physics).unwrap();
    assert!(insert_floors(world, table));
}

#[test]
fn two_floors_an_interactor_ignores_a_nearer_target_upstairs() {
    use tungsten_core::set_floor;
    // A lamp 10 px off upstairs and a keeper 30 px off downstairs. Under a
    // table a warden on floor 0 focuses the keeper, its prompt on floor 0,
    // and cannot use the lamp; upstairs it focuses the lamp, its prompt on
    // floor 1. Without one the nearer lamp takes the focus, its prompt on
    // no floor.
    let floors = |world: &mut World, schedule: &mut Schedule| -> Vec<Option<i8>> {
        schedule.run_stage(Stage::PostUpdate, world, |_, _| {});
        world
            .resource_mut::<WorldLabels>()
            .drain()
            .map(|label| label.floor)
            .collect()
    };
    for table in [false, true] {
        let (mut world, mut schedule) = world();
        if table {
            floors_table(&mut world);
        }
        let warden = world.spawn_with((at(0.0, 0.0), Interactor::new(), Intent::default()));
        let lamp = world.spawn_with((at(0.0, 10.0), Interactable::new("Light")));
        let keeper = world.spawn_with((at(30.0, 0.0), Interactable::new("Talk")));
        set_floor(&mut world, lamp, 1);
        step(&mut world, &mut schedule);
        let near = if table { keeper } else { lamp };
        assert_eq!(focus(&world, warden), Some(near), "table {table}");
        assert_eq!(floors(&mut world, &mut schedule), [table.then_some(0)]);
        assert_eq!(
            use_object(&mut world, warden, lamp),
            !table,
            "table {table}"
        );
        if table {
            set_floor(&mut world, warden, 1);
            step(&mut world, &mut schedule);
            assert_eq!(focus(&world, warden), Some(lamp));
            assert_eq!(floors(&mut world, &mut schedule), [Some(1)]);
            assert!(use_object(&mut world, warden, lamp));
        }
    }
}

#[test]
fn a_mind_driven_interactor_draws_no_prompt() {
    use crate::ai::mind::Mind;
    let (mut world, mut schedule) = world();
    // The villager prefab's shape: an interactor bounding its reach and a
    // mind, which no `action_input` sits beside.
    let villager = world.spawn_with((
        at(0.0, 0.0),
        Interactor::new().with_reach(24.0),
        Intent::default(),
        Mind::new("villager"),
        Tags::new(["villager"]),
    ));
    let bed = world.spawn_with((
        at(16.0, 0.0),
        Interactable::new("Sleep").with_who(TagFilter::new().all(["villager"])),
    ));
    step(&mut world, &mut schedule);
    assert_eq!(focus(&world, villager), Some(bed), "it may use the bed");
    let shown: Vec<String> = prompts(&mut world, &mut schedule)
        .into_iter()
        .map(|(text, ..)| text)
        .collect();
    assert_eq!(
        shown,
        Vec::<String>::new(),
        "no input reaches a mind: no prompt for the player to read"
    );
}

#[test]
fn an_interactor_with_no_prompt_draws_none_and_presses_as_before() {
    let quiet: Interactor = serde_json::from_str(r#"{ "prompt": false }"#).unwrap();
    assert_eq!(quiet, Interactor::new().with_prompt(false));
    assert_ne!(quiet, Interactor::new());
    let written = serde_json::to_value(&quiet).unwrap();
    assert_eq!(written["prompt"], serde_json::json!(false));
    let plain: Interactor = serde_json::from_str("{}").unwrap();
    assert_eq!(plain, Interactor::new().with_prompt(true), "on by default");

    let (mut world, mut schedule) = world();
    let warden = world.spawn_with((at(0.0, 0.0), quiet, Intent::default()));
    let keeper = world.spawn_with((at(20.0, 0.0), Interactable::new("Talk")));
    step(&mut world, &mut schedule);
    assert_eq!(focus(&world, warden), Some(keeper));
    assert!(prompts(&mut world, &mut schedule).is_empty(), "none drawn");
    press(&mut world, warden, true);
    let sent = step(&mut world, &mut schedule);
    assert_eq!(sent.len(), 1, "the press goes out");
    assert_eq!((sent[0].interactable, sent[0].interactor), (keeper, warden));
    assert!(prompts(&mut world, &mut schedule).is_empty());

    // Another's prompt draws beside it, and its own once it is on.
    let porter = world.spawn_with((at(10.0, 0.0), Interactor::new(), Intent::default()));
    step(&mut world, &mut schedule);
    assert_eq!(prompts(&mut world, &mut schedule).len(), 1);
    world.despawn(porter);
    let on = world.get::<Interactor>(warden).unwrap().clone();
    world.insert(warden, on.with_prompt(true));
    step(&mut world, &mut schedule);
    assert_eq!(prompts(&mut world, &mut schedule).len(), 1);
}
