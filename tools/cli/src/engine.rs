//! `tungsten engine` (8.5): where the engine's files are, for a game's
//! reader: the root of the repository its `tungsten` package comes from, as
//! Cargo holds it. A path pin's is the repository itself; a Git pin's is
//! Cargo's checkout at `Cargo.lock`'s revision.

use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail};
use serde_json::Value;

use crate::cargo;

/// The `tungsten` package's manifest under the engine's root.
const MANIFEST: &str = "crates/tungsten/Cargo.toml";

/// Prints the engine's root for the game in `dir`.
pub(crate) fn run(dir: &Path) -> anyhow::Result<bool> {
    if !dir.join("tungsten.json").is_file() {
        bail!("no tungsten.json here: run `tungsten engine` in the game's folder");
    }
    let root = root(&cargo::metadata(dir)?)?;
    println!("{}", root.display());
    Ok(true)
}

/// The engine's root in the game's Cargo graph `metadata`: its `tungsten`
/// package's `manifest_path` less [`MANIFEST`]. A `tungsten` package
/// elsewhere, or two roots, are refused, each named.
pub(crate) fn root(metadata: &Value) -> anyhow::Result<PathBuf> {
    let manifests: Vec<&Path> = cargo::packages(metadata)
        .filter(|package| package["name"] == "tungsten")
        .filter_map(|package| package["manifest_path"].as_str())
        .map(Path::new)
        .collect();
    if let Some(odd) = manifests.iter().find(|path| !path.ends_with(MANIFEST)) {
        bail!(
            "the game's `tungsten` package is at '{}', which is no engine repository's {MANIFEST}",
            odd.display()
        );
    }
    let mut roots: Vec<&Path> = manifests
        .iter()
        .filter_map(|path| path.ancestors().nth(3))
        .collect();
    roots.sort();
    roots.dedup();
    match roots.as_slice() {
        [root] => Ok(root.to_path_buf()),
        [] => Err(anyhow!(
            "the game does not depend on the engine (no `tungsten` package in its Cargo graph)"
        )),
        several => Err(anyhow!(
            "the game's Cargo graph holds the engine at {}",
            several
                .iter()
                .map(|root| format!("'{}'", root.display()))
                .collect::<Vec<_>>()
                .join(" and ")
        )),
    }
}

#[cfg(test)]
#[path = "tests/engine.rs"]
mod tests;
