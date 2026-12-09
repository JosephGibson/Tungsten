//! One asset command at a time in a game (redo 8.16): every `asset` verb
//! holds `target/tungsten/serial.lock`, beside the build's stamps, while
//! it works, so subagents' commands queue instead of interleaving their
//! writes to the manifest, the stamps and the review. The operating system
//! releases the lock when a process exits, a crash included; builders and
//! render children take none. The lock only orders commands: where it
//! cannot be opened or taken (a read-only folder, a file system without
//! locks) a command says so and runs as before, and `cargo clean` while one
//! runs deletes the file it holds, so the next does not wait.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

use anyhow::Context;

/// The lock's file, game-relative.
pub(crate) const LOCK: &str = "target/tungsten/serial.lock";

/// The game's asset commands' lock, held until dropped; none where it
/// could not be taken.
#[derive(Debug)]
pub(crate) struct Held {
    _file: Option<File>,
}

/// Takes the lock of the game in `root`, waiting while another command
/// holds it: the wait is said once, on stderr. Where the lock cannot be
/// opened or taken, the command runs without it, saying so.
pub(crate) fn hold(root: &Path) -> anyhow::Result<Held> {
    hold_then(root, || {
        eprintln!("waiting for another asset command ({LOCK})");
    })
}

/// [`hold`], calling `waiting` once before it waits.
pub(crate) fn hold_then(root: &Path, waiting: impl FnOnce()) -> anyhow::Result<Held> {
    let path = root.join(LOCK);
    let opened = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(&path)
        });
    let file = match opened {
        Ok(file) => file,
        Err(e) => return Ok(unlocked("open", &e)),
    };
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            waiting();
            file.lock()
                .with_context(|| format!("cannot lock '{}'", path.display()))?;
        }
        Err(TryLockError::Error(e)) => return Ok(unlocked("lock", &e)),
    }
    Ok(Held { _file: Some(file) })
}

/// No lock, the reason said.
fn unlocked(verb: &str, e: &std::io::Error) -> Held {
    eprintln!("cannot {verb} {LOCK} ({e}): asset commands may overlap");
    Held { _file: None }
}

#[cfg(test)]
#[path = "tests/serial.rs"]
mod tests;
