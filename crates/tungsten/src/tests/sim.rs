use super::*;
use tungsten_core::{CommandBuffer, Plugin, Schedule, Stage, Time};

use crate::kit::sim::{SimPlugin, SimState, SkipReason};
use crate::kit::{Stats, StatsPlugin};
use crate::state::{GameState, StateContext, StateId, StateStack};

/// A screen to push, which does nothing.
struct Menu;

impl GameState for Menu {
    fn id(&self) -> StateId {
        "menu"
    }

    fn on_enter(&mut self, _: &mut StateContext) {}

    fn on_exit(&mut self, _: &mut StateContext) {}

    fn update(&mut self, _: &mut World) {}
}

#[test]
fn a_skip_waits_for_idle_screens() {
    let mut world = World::new();
    world.insert_resource(Time::new());
    world.insert_resource(CommandBuffer::new());
    let mut schedule = Schedule::new();
    StatsPlugin::new().build(&mut schedule, &mut world);
    SimPlugin::new().build(&mut schedule, &mut world);
    schedule.resolve().unwrap();
    let holder = world.spawn_with((Stats::new().with("food", 1.0), SimState::new()));
    world.resource_mut::<Time>().advance_frame(1.0 / 60.0);
    schedule.run_stage(Stage::FixedUpdate, &mut world, |_, _| {});
    // A screen change waiting: refused, the clock where it was.
    let mut stack = StateStack::new();
    stack.request_push(Menu);
    world.insert_resource(stack);
    assert_eq!(
        skip(&mut world, 3_600_000, &[holder]),
        Err(SkipError::NotIdle)
    );
    assert_eq!(world.resource::<crate::kit::sim::SimClock>().now(), 0);
    // Idle again: the kit's skip runs.
    world.insert_resource(StateStack::new());
    let done = skip(&mut world, 3_600_000, &[holder]).unwrap();
    assert_eq!((done.reached, done.reason), (3_600_000, SkipReason::Until));
}
