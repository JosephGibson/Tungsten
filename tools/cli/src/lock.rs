//! `tungsten asset lock` and `unlock` (redo 8.16, `D-223`). `lock` records
//! the SHA-256 of each file a family makes, by its bytes in the game, once
//! the game holds the files a fresh build of the family makes, with
//! today's UTC date; every build then holds the family to them. `unlock` is the
//! owner's: it keeps a copy of the locked files under
//! `target/tungsten/locked/<family>/`, which the next review compares
//! against, and drops the family's lock, every other byte of the locks
//! kept.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Component, Path};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, anyhow, bail};

use crate::family;
use crate::generate::{self, BuildArgs, Fate, LOCKS, Lock, locks_text, read_locks, some};
use crate::level::{self, Writer, write_file};
use crate::sha256;

/// Where `unlock` keeps each family's locked files, under the game's
/// folder: `<LOCKED>/<family>/<game-relative path>`.
pub(crate) const LOCKED: &str = "target/tungsten/locked";

/// Runs `asset lock` on the game in `dir`, its report printed.
pub(crate) fn run_lock(dir: &Path, names: &[String]) -> anyhow::Result<bool> {
    for line in lock(dir, names, &today()?, &mut write_file)? {
        println!("{line}");
    }
    Ok(true)
}

/// Runs `asset unlock` on the game in `dir`, its report printed.
pub(crate) fn run_unlock(dir: &Path, names: &[String]) -> anyhow::Result<bool> {
    for line in unlock(dir, names, &mut write_file)? {
        println!("{line}");
    }
    Ok(true)
}

/// Locks the families `names` on `date`: each file a fresh build of the
/// family makes, hashed by its bytes in the game. Returns the report.
///
/// # Errors
///
/// Before anything is written: an unknown family, one whose file sets
/// `lock: false`, one locked already, one with a placeholder, one whose
/// files in the game differ from a fresh build of it, or one that makes no
/// file, each named; a refusal of the build. Then a write that fails.
pub(crate) fn lock(
    dir: &Path,
    names: &[String],
    date: &str,
    write: &mut Writer<'_>,
) -> anyhow::Result<Vec<String>> {
    let families = family::load(dir)?;
    for name in names {
        let Some(family) = families.iter().find(|family| family.name == *name) else {
            let all: Vec<&str> = families.iter().map(|family| family.name.as_str()).collect();
            bail!(
                "no family `{name}`: the game's are {}",
                if all.is_empty() {
                    "none".to_owned()
                } else {
                    all.join(", ")
                }
            );
        };
        if !family.lock {
            bail!("{name}: its family file sets `lock: false`, so it is never locked");
        }
    }
    let mut locks = read_locks(dir)?;
    for name in names {
        if let Some(lock) = locks.get(name) {
            bail!(
                "{name} is locked already ({}): its lock changes only after `tungsten asset unlock {name}`, which is the owner's (D-223)",
                lock.date
            );
        }
    }
    let fresh = BuildArgs {
        families: names.to_vec(),
        check: true,
        ..BuildArgs::default()
    };
    let built = generate::build(dir, &fresh, write)?.built;
    let mut lines = Vec::new();
    for name in names {
        let family = &built[name];
        if !family.placeholders.is_empty() {
            let shown: Vec<String> = family.placeholders.iter().cloned().collect();
            bail!(
                "{name} has placeholders ({}): it locks once its builder makes every file",
                some(&shown)
            );
        }
        let differ: Vec<String> = (family.files.iter())
            .filter_map(|(rel, fate)| match fate {
                Fate::New => Some(format!("'{rel}' missing")),
                Fate::Changed => Some(format!("'{rel}' changed")),
                Fate::Kept => None,
            })
            .chain(
                family
                    .obsolete
                    .iter()
                    .map(|rel| format!("'{rel}' obsolete")),
            )
            .collect();
        if !differ.is_empty() {
            bail!(
                "{name}: the game's files are not a fresh build's ({}): `tungsten asset build {name}` first",
                some(&differ)
            );
        }
        if family.files.is_empty() {
            bail!("{name} makes no files: there is nothing to lock");
        }
        let mut files = BTreeMap::new();
        for rel in family.files.keys() {
            let bytes =
                std::fs::read(dir.join(rel)).with_context(|| format!("cannot read '{rel}'"))?;
            files.insert(rel.clone(), sha256::hex_digest(&bytes));
        }
        lines.push(format!("{name}: locked {} files ({date})", files.len()));
        locks.insert(
            name.clone(),
            Lock {
                date: date.to_owned(),
                files,
            },
        );
    }
    write(&dir.join(LOCKS), Some(locks_text(&locks).as_bytes()))?;
    Ok(lines)
}

/// Unlocks the families `names`, the owner's call (`D-223`): each locked
/// file the game holds as it was locked copied to `LOCKED/<family>/`, the
/// last unlock's copies gone first, then the families' locks dropped from
/// the locks, every other byte kept. Returns the report.
///
/// # Errors
///
/// Before anything is written: a family that is not locked, a locked path
/// that is absolute or climbs out of the game's folder, or a lock that
/// cannot be dropped in place. Then a write that fails.
pub(crate) fn unlock(
    dir: &Path,
    names: &[String],
    write: &mut Writer<'_>,
) -> anyhow::Result<Vec<String>> {
    let locks = read_locks(dir)?;
    for name in names {
        let Some(lock) = locks.get(name) else {
            let locked: Vec<&str> = locks.keys().map(String::as_str).collect();
            bail!(
                "{name} is not locked: {}",
                if locked.is_empty() {
                    "no family is".to_owned()
                } else {
                    format!("the locked families are {}", locked.join(", "))
                }
            );
        };
        if let Some(rel) = lock.files.keys().find(|rel| !game_relative(rel)) {
            bail!("'{LOCKS}': {name}'s '{rel}' is not a path in the game's folder");
        }
    }
    let path = dir.join(LOCKS);
    let mut text =
        std::fs::read_to_string(&path).with_context(|| format!("cannot read '{LOCKS}'"))?;
    for name in names {
        text = level::remove_member(&text, &[name])
            .ok_or_else(|| anyhow!("cannot drop `{name}` from '{LOCKS}' and keep its bytes"))?;
    }
    let mut lines = Vec::new();
    for name in names {
        let lock = &locks[name];
        let folder = dir.join(LOCKED).join(name);
        match std::fs::remove_dir_all(&folder) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                bail!("cannot clear '{LOCKED}/{name}': {e}");
            }
            _ => {}
        }
        let mut others = Vec::new();
        for (rel, hash) in &lock.files {
            match std::fs::read(dir.join(rel)) {
                Ok(bytes) if sha256::hex_digest(&bytes) == *hash => {
                    write(&folder.join(rel), Some(&bytes))?;
                }
                _ => others.push(rel.clone()),
            }
        }
        let mut line = format!(
            "{name}: unlocked; {} of its {} locked files copied to '{LOCKED}/{name}/'",
            lock.files.len() - others.len(),
            lock.files.len()
        );
        if !others.is_empty() {
            let _ = write!(
                line,
                "; the game holds other bytes or none of {}",
                some(&others)
            );
        }
        lines.push(line);
    }
    write(&path, Some(text.as_bytes()))?;
    Ok(lines)
}

/// Whether `rel` is a relative path that stays in the game's folder: no
/// root, drive or `..`, by this system's reading and with either slash.
fn game_relative(rel: &str) -> bool {
    !rel.is_empty()
        && !rel.starts_with(['/', '\\'])
        && rel.split(['/', '\\']).all(|part| part != "..")
        && (Path::new(rel).components())
            .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
}

/// Today's date by the UTC clock, `YYYY-MM-DD`.
fn today() -> anyhow::Result<String> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| anyhow!("the clock reads before 1970"))?
        .as_secs();
    Ok(civil_date(i64::try_from(seconds / 86_400)?))
}

/// The proleptic Gregorian date `days` after 1970-01-01, `YYYY-MM-DD`
/// (Howard Hinnant's `civil_from_days`).
pub(crate) fn civil_date(days: i64) -> String {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // Months from March, so February's leap day ends the year.
    let month_from_march = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_from_march + 2) / 5 + 1;
    let month = if month_from_march < 10 {
        month_from_march + 3
    } else {
        month_from_march - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
#[path = "tests/lock.rs"]
mod tests;
