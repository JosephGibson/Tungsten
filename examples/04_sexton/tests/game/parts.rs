//! The parts the game's screens are made of (`tools/ui.md`), each once in
//! one screen file of literals, `tests/fixtures/parts.json`: the ground, the
//! rail, groups, a list with its track, entries new and read, a slip, the
//! print, a title, gauges, a band, lines, deeds, the other account, a
//! difficulty, a setting of each control, a save row, a mark, the hour,
//! skills and beads.

use tungsten::core::ui::{ScreenFile, ScreenNames, UiBindings, UiScreenRegistry};

use example_04_sexton::game;

use super::{harness, reached_by_the_pad, set_scales, settle};

#[test]
fn a_screen_made_of_the_parts_needs_no_rust() {
    warnings::install();
    let mut harness = harness();
    let sized = harness.harness_mut().note_sprite_sizes(game::MANIFEST);
    sized.expect("the manifest's sprites have sizes");
    let file = ScreenFile::load("tests/fixtures/parts.json").expect("the fixture loads");
    // No binding, provider, mount or action: the theme's names are all it
    // may use.
    let theme = &harness.tree().theme().names;
    let known = ScreenNames {
        styles: theme.text_styles.keys().cloned().collect(),
        looks: theme.looks.keys().cloned().collect(),
        sizes: theme.sizes.keys().cloned().collect(),
        ..ScreenNames::default()
    };
    assert_eq!(file.check(&known), []);
    let world = harness.world_mut();
    world.insert_resource(UiBindings::default());
    world
        .resource_mut::<UiScreenRegistry>()
        .insert("parts", file);
    // What the title shows as it opens, and the pointer, whose pictures no
    // headless run registers, warns first.
    harness.step(60);
    warnings::take();
    let world = harness.world_mut();
    assert!(tungsten::screens::open(world, "parts"));
    settle(&mut harness);
    assert_eq!(warnings::take(), Vec::<String>::new());
    for words in [0.5, 1.0, 2.0] {
        set_scales(&mut harness, [1280, 720], [1.0, 1.0, words]);
        harness.assert_fits(&format!("the parts, words at {words}"));
        reached_by_the_pad(&mut harness, &format!("the parts, words at {words}"));
    }
}

/// The warnings logged on the calling thread: tests run on threads of
/// their own, so each reads its own.
mod warnings {
    use std::sync::Mutex;
    use std::thread::{self, ThreadId};

    static LINES: Mutex<Vec<(ThreadId, String)>> = Mutex::new(Vec::new());

    struct Capture;

    impl log::Log for Capture {
        fn enabled(&self, metadata: &log::Metadata) -> bool {
            metadata.level() <= log::Level::Warn
        }

        fn log(&self, record: &log::Record) {
            if self.enabled(record.metadata()) {
                let line = (thread::current().id(), record.args().to_string());
                LINES.lock().unwrap().push(line);
            }
        }

        fn flush(&self) {}
    }

    static LOGGER: Capture = Capture;

    /// Captures from here on; a second call keeps the first logger.
    pub(super) fn install() {
        if log::set_logger(&LOGGER).is_ok() {
            log::set_max_level(log::LevelFilter::Warn);
        }
    }

    /// The calling thread's warnings since its last call.
    pub(super) fn take() -> Vec<String> {
        let me = thread::current().id();
        let mut lines = LINES.lock().unwrap();
        let (mine, others) = std::mem::take(&mut *lines)
            .into_iter()
            .partition(|(thread, _)| *thread == me);
        *lines = others;
        mine.into_iter().map(|(_, line)| line).collect()
    }
}
