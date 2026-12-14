//! `tungsten`, the engine's command line for a game project (`D-182`):
//! `new` starts a game from the engine's template, `check` loads every file
//! the game reads and reports every error, `package` builds the game's
//! release archives, `run` runs it from a script, `render` renders it to PNG
//! and `describe` prints its components, script hooks and asset IDs (redo
//! 7.2); `schema` prints a file format's JSON Schema (redo 7.20); `level`
//! edits, reads, checks and renders its rooms (redo 7.12); `asset add`
//! copies drawn PNG and Aseprite files in, lists them and checks the game
//! (redo 8.3); a game's family files (redo 8.16) state its generated art,
//! which `asset build` builds, `asset lock` locks, `asset unlock` unlocks
//! and `asset review` writes a page to review them on, with a brief for a
//! look at each round with no other context ([`look`]); a game's `asset`
//! commands run one at a time ([`serial`]).

mod args;
mod asset;
mod cargo;
mod check;
mod checks;
mod describe;
mod elf;
mod engine;
mod family;
mod generate;
mod level;
mod lock;
mod look;
mod new;
mod notices;
mod package;
mod placeholder;
mod png;
mod render;
mod review;
mod review_page;
mod run;
mod scaffold;
mod schema;
mod serial;
mod serve;
mod sha256;

/// The files `build.rs` embeds, by their path in the engine's repository.
mod embedded {
    include!(concat!(env!("OUT_DIR"), "/embedded.rs"));

    /// The embedded file at `path`.
    pub(crate) fn file(path: &str) -> Option<&'static [u8]> {
        FILES
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, data)| *data)
    }
}

use std::process::ExitCode;

use args::Command;

/// The exit code of a command whose reader closed the pipe: 128 + SIGPIPE,
/// as a tool the signal ends exits.
const CLOSED_PIPE: i32 = 141;

/// Ends the command quietly when its reader closes the pipe early
/// (`tungsten level map cave | head`): `println!` panics on a closed
/// stdout, and this hook exits in the panic's place, with no message.
fn quiet_on_a_closed_pipe() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let closed = info
            .payload()
            .downcast_ref::<String>()
            .is_some_and(|message| message.starts_with("failed printing to stdout"));
        if closed {
            std::process::exit(CLOSED_PIPE);
        }
        default(info);
    }));
}

fn main() -> ExitCode {
    quiet_on_a_closed_pipe();
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let command = match args::parse(arguments.clone()) {
        Ok(command) => command,
        Err(args::UsageError(reason)) => {
            // The reason, then its command's own usage: a mistake is
            // answered in a few lines, and `--help` prints the rest.
            eprintln!("tungsten: {reason}\n\n{}", args::usage_for(&arguments));
            return ExitCode::from(2);
        }
    };
    match command {
        Command::Help(topic) => {
            println!("{}", args::help(&topic));
            ExitCode::SUCCESS
        }
        Command::Version => {
            println!("tungsten {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Command::New(path) => finish("new", new::run(&path)),
        // It takes the asset verbs' lock itself, once the folder is a game's.
        Command::Scaffold(part, name) => finish(
            "new",
            current_dir().and_then(|dir| scaffold::run(&dir, part, &name)),
        ),
        Command::Check(seeds) => finish(
            "check",
            current_dir().and_then(|dir| check::run(&dir, seeds)),
        ),
        Command::Package => finish("package", current_dir().and_then(|dir| package::run(&dir))),
        Command::Run(args) => finish("run", current_dir().and_then(|dir| run::run(&dir, &args))),
        Command::Render(args) => finish(
            "render",
            current_dir().and_then(|dir| render::run(&dir, &args)),
        ),
        Command::Describe(args) => finish(
            "describe",
            current_dir().and_then(|dir| describe::run(&dir, &args)),
        ),
        Command::Schema(args) => finish("schema", schema::run(&args)),
        Command::Engine => finish("engine", current_dir().and_then(|dir| engine::run(&dir))),
        Command::Level(args) => finish(
            "level",
            current_dir().and_then(|dir| level::run(&dir, &args)),
        ),
        Command::AssetAdd(args) => finish("asset add", held(|dir| asset::run(dir, &args))),
        Command::AssetBuild(args) => finish("asset build", held(|dir| generate::run(dir, &args))),
        Command::AssetLock(names) => finish("asset lock", held(|dir| lock::run_lock(dir, &names))),
        Command::AssetUnlock(names) => {
            finish("asset unlock", held(|dir| lock::run_unlock(dir, &names)))
        }
        // The review drops the lock once its page is written, before it
        // serves.
        Command::AssetReview(args) => finish(
            "asset review",
            current_dir().and_then(|dir| {
                let held = serial::hold(&dir)?;
                review::run(&dir, &args, held)
            }),
        ),
    }
}

/// The current folder, the game's for every command but `new <path>`.
fn current_dir() -> anyhow::Result<std::path::PathBuf> {
    std::env::current_dir().map_err(|e| anyhow::anyhow!("no current folder: {e}"))
}

/// Runs an `asset` verb on the game in the current folder, one at a time:
/// it holds [`serial::hold`]'s lock until its work ends.
fn held(work: impl FnOnce(&std::path::Path) -> anyhow::Result<bool>) -> anyhow::Result<bool> {
    let dir = current_dir()?;
    let _held = serial::hold(&dir)?;
    work(&dir)
}

/// A command's exit: 0 when it succeeded, 1 when it found errors or failed,
/// its failure printed first.
fn finish(command: &str, result: anyhow::Result<bool>) -> ExitCode {
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("tungsten {command}: {e:#}");
            ExitCode::FAILURE
        }
    }
}
