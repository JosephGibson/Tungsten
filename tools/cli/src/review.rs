//! `tungsten asset review` (redo 8.16): a page the owner reviews families'
//! art and sounds on, round by round. Each run writes `round-<n>/` in the
//! review's folder, one past the newest, or the newest again with
//! `--no-round`: a copy of the files it shows, as they are, and the images
//! the page shows. It records the round in `review.json` (each family's
//! files and their SHA-256, its entries, the scenes and the notes taken on
//! the round) and writes `index.html`, every round newest first.
//!
//! A family's items are its own entries and every other manifest entry that
//! names one of its files. The page shows each by its ID and file: a sprite,
//! a sheet's frames and an Aseprite file's at 1x and zoomed with their
//! anchor, points and boxes; their normal maps and emissive masks, a file
//! as it is and a recipe as core derives it; each clip playing; each
//! sound's player, waveform, length, peak and RMS against its
//! `expect.length`. Each file changed since the previous round, or at
//! round 1 since `asset unlock`'s copy, shows before and after, an image's
//! with its changed pixels marked.
//!
//! Each family's checks ([`crate::checks`]) run on its items as the round
//! reads them: the review prints `<family>: checks: P passed, M missed`
//! after the family's line, then each miss, shows them in a Checks table
//! and records them, and a miss makes it exit 1 once the page is written.
//!
//! Each scene in the families' files is shot through `tungsten render`'s
//! code, one game launch a scene, unless `--no-scenes`. It is shot again
//! only when its arguments, its variables, its files under
//! `tools/families/<family>/`, or the files and items of its family and the
//! families it uses changed since its last shot, or that shot is gone; else
//! the round links that shot in. `--reshoot` shoots every scene again, since
//! none of those is the game's code, a room, a prefab or a family the scene
//! shows and its own does not use.
//!
//! Each round's folder also holds `look.md`, `rubric.md`, the game's
//! `direction.md` and each look file the families name ([`crate::look`]), a
//! brief for a look at the round with no other context. `--look` records its
//! answer on the round it names, drawing nothing, while the round's files
//! still give the stamp `look.md` names; the page shows it after the round's
//! section, before the notes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use anyhow::{Context, anyhow, bail};
use serde_json::{Map, Value, json};
use tungsten_core::assets::manifest::{ResolvedSprite, is_aseprite_path};
use tungsten_core::assets::{
    AnimationData, AssetRegistry, ContractSection, ResolvedManifest, SoundData, aseprite,
};

use crate::asset::{as_sheet, frame_id};
use crate::checks::{self, ClipSubject, Frame, SoundSubject, Subject};
use crate::family::{self, Family, Scene};
use crate::generate::{self, Game, Inventory, Owned, key_path, value_at};
use crate::level::game_relative;
use crate::lock::LOCKED;
use crate::look::{self, Look};
use crate::png::{self, Rgba};
use crate::render::{self, RenderArgs};
use crate::review_page::{
    self, ANCHOR, BOX, CHANGED, Change, Clip, FamilyView, Img, Item, MapView, Note, POINT, Picture,
    RoundView, SceneView, Shown, Sound,
};
use crate::sha256::hex_digest;

/// The reviews' folder under the game's, machine-local.
pub(crate) const FOLDER: &str = "target/tungsten/review";
/// The record of the rounds, in a review's folder.
pub(crate) const RECORD: &str = "review.json";
/// The page, in a review's folder.
pub(crate) const PAGE: &str = "index.html";
/// A round's section of the page, in its folder, as the round drew it.
const SECTION: &str = "round.html";
/// The side a zoomed image fits, in device pixels.
const FIT: u32 = 256;
/// The most a review zooms.
const MOST_ZOOM: u32 = 8;
/// The columns of a sound's waveform.
const COLUMNS: usize = 480;
/// A mark's arm, in pixels of the zoomed image.
const ARM: i64 = 3;
/// The files a sound's change shows as two players.
const SOUNDS: [&str; 4] = ["wav", "ogg", "mp3", "flac"];

/// Which of the families' scenes a review shoots.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum SceneShots {
    /// Each whose last shot no longer stands; the others' are kept.
    #[default]
    Due,
    /// `--reshoot`: each, one whose shot stands too.
    Every,
    /// `--no-scenes`: none, and the page shows none.
    None,
}

/// `asset review`'s arguments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ReviewArgs {
    /// The families, each once, in the order given.
    pub(crate) families: Vec<String>,
    /// `-o`: the review's folder, from the game's, in place of
    /// `target/tungsten/review/<family>+<family>/`.
    pub(crate) out: Option<PathBuf>,
    /// `--notes`: a JSON array of `{ "id"?, "note", "answer"? }`.
    pub(crate) notes: Option<PathBuf>,
    /// `--no-round`: rewrite the newest round in place of adding one.
    pub(crate) no_round: bool,
    /// The scenes it shoots.
    pub(crate) scenes: SceneShots,
    /// `--look`: record this answer to a round's `look.md` on that round,
    /// drawing nothing.
    pub(crate) look: Option<PathBuf>,
    /// `--serve`: serve the review's folder once it is written.
    pub(crate) serve: bool,
    /// `--port`: the first port `--serve` tries.
    pub(crate) port: Option<u16>,
}

/// A review written.
#[derive(Debug)]
pub(crate) struct Written {
    /// The review's folder.
    pub(crate) folder: PathBuf,
    /// A line a family, then the page's.
    pub(crate) lines: Vec<String>,
    /// Whether each scene was shot or kept.
    pub(crate) passed: bool,
}

/// A family in a recorded round: its files, game-relative, with their
/// SHA-256, and its entries, by key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct FamilyRound {
    files: BTreeMap<String, String>,
    entries: BTreeSet<String>,
    /// What its checks found; none in a round recorded before them.
    checks: Option<checks::Recorded>,
}

/// A round as `review.json` records it.
#[derive(Debug, Clone, Default, PartialEq)]
struct Round {
    number: u32,
    families: BTreeMap<String, FamilyRound>,
    /// Each scene's shot, by `<family>.<scene>`, as `ShotRecord::json`
    /// writes it.
    scenes: Map<String, Value>,
    /// The notes taken on the round.
    notes: Vec<Note>,
    /// The look recorded on the round, while its files give its stamp.
    look: Option<Look>,
}

/// Runs `asset review` on the game in `dir`: writes the review, prints its
/// report and the page's path, then serves it with `--serve`. `held`, the
/// game's asset commands' lock, drops once the page is written, so a
/// served review holds up no other command.
pub(crate) fn run(
    dir: &Path,
    args: &ReviewArgs,
    held: crate::serial::Held,
) -> anyhow::Result<bool> {
    let written = review(dir, args)?;
    drop(held);
    for line in &written.lines {
        println!("{line}");
    }
    if args.serve {
        crate::serve::serve(&written.folder, args.port)?;
    }
    Ok(written.passed)
}

/// Shoots a scene, by its name: the game in the folder given run with the
/// render arguments and the variables given; `true` when its script
/// passed.
pub(crate) type Shooter<'a> =
    dyn FnMut(&str, &Path, &RenderArgs, &BTreeMap<String, String>) -> anyhow::Result<bool> + 'a;

/// Writes a round of the review of `args.families` in the game in `dir`,
/// with `review.json` and the page.
///
/// # Errors
///
/// Before anything is written: an unknown family, one the inventory has
/// not seen built, a check's skip that matches none of its items, a look
/// file [`look::files`] refuses, notes that do not read or with no earlier
/// round to take them on, a manifest core refuses, a `review.json` that is
/// not one; with `--look`, an answer that does not read, names a round not
/// recorded or one whose files no longer give its stamp, or answers an item
/// not the round's or one twice. Then a file that does not decode or a
/// write that fails.
pub(crate) fn review(dir: &Path, args: &ReviewArgs) -> anyhow::Result<Written> {
    review_with(dir, args, &mut |name, dir, render_args, env| {
        println!("shooting {name}");
        render::shoot(dir, render_args, env)
    })
}

/// `review`, each scene shot by `shoot`.
pub(crate) fn review_with(
    dir: &Path,
    args: &ReviewArgs,
    shoot: &mut Shooter<'_>,
) -> anyhow::Result<Written> {
    let all = family::load(dir)?;
    let mut families: Vec<&Family> = Vec::new();
    for name in &args.families {
        let Some(family) = all.iter().find(|family| family.name == *name) else {
            let names: Vec<&str> = all.iter().map(|family| family.name.as_str()).collect();
            bail!(
                "no family `{name}`: the game's are {}",
                if names.is_empty() {
                    "none".to_owned()
                } else {
                    names.join(", ")
                }
            );
        };
        families.push(family);
    }
    if families.is_empty() {
        bail!("name a family to review");
    }
    let folder = args.out.as_ref().map_or_else(
        || {
            let mut names: Vec<&str> = families.iter().map(|family| family.name.as_str()).collect();
            names.sort_unstable();
            dir.join(FOLDER).join(names.join("+"))
        },
        |out| dir.join(out),
    );
    if let Some(answer) = &args.look {
        return record_look(&dir.join(answer), &folder, &families);
    }
    let inventory = generate::read_inventory(dir)?;
    for family in &families {
        if !inventory.contains_key(&family.name) {
            bail!(
                "{0} has no outputs in '{1}': `tungsten asset build {0}` first",
                family.name,
                generate::INVENTORY
            );
        }
    }
    let notes = match &args.notes {
        Some(path) => Some(read_notes(&dir.join(path))?),
        None => None,
    };
    let game = Game::open(dir)?;
    let manifest = ResolvedManifest::load(&game.manifest)
        .with_context(|| format!("'{}'", game.manifest_rel))?;
    let raw: Value = serde_json::from_str(
        &std::fs::read_to_string(&game.manifest)
            .with_context(|| format!("cannot read '{}'", game.manifest_rel))?,
    )
    .with_context(|| format!("'{}' is not JSON", game.manifest_rel))?;
    for family in &families {
        let keys = items_of(&raw, &game, &inventory[&family.name]);
        let keys: Vec<&str> = keys.iter().map(String::as_str).collect();
        let scenes: Vec<&str> = (family.scenes.iter())
            .map(|scene| scene.name.as_str())
            .collect();
        checks::unmatched(&family.checks, &family.palette, &keys, &scenes)
            .map_err(|e| anyhow!("{}: {e}", family.file))?;
    }
    let looks = look::files(dir, &families)?;
    let mut rounds = read_record(&folder)?;
    let newest = rounds.iter().map(|round| round.number).max().unwrap_or(0);
    let round = if args.no_round {
        newest.max(1)
    } else {
        newest + 1
    };
    if notes.is_some() && !rounds.iter().any(|earlier| earlier.number + 1 == round) {
        bail!("--notes: round {round} has no round recorded before it to take them on");
    }

    // The round is drawn in a folder of its own and takes the place of the
    // one it redraws only once it is whole, so a draw that fails keeps it.
    let done = folder.join(format!("round-{round}"));
    let work = folder.join(format!("round-{round}.new"));
    let old = folder.join(format!("round-{round}.old"));
    for stale in [&work, &old] {
        if stale.exists() {
            std::fs::remove_dir_all(stale)
                .with_context(|| format!("cannot clear '{}'", stale.display()))?;
        }
    }
    std::fs::create_dir_all(&work).with_context(|| format!("cannot write '{}'", work.display()))?;
    let previous = rounds
        .iter()
        .find(|earlier| earlier.number + 1 == round)
        .cloned();
    let mut draw = Draw {
        game: &game,
        manifest: &manifest,
        dir: &work,
        round,
        images: BTreeMap::new(),
        pictures: BTreeMap::new(),
        frames: BTreeMap::new(),
    };
    let scene_run = SceneRun {
        game: &game,
        raw: &raw,
        inventory: &inventory,
        all: &all,
        rounds: &rounds,
        folder: &folder,
        work: &work,
        round,
        reshoot: args.scenes == SceneShots::Every,
    };
    let mut views = Vec::new();
    let mut recorded = BTreeMap::new();
    let mut shots = Map::new();
    let mut passed = true;
    let mut lines = Vec::new();
    for family in &families {
        let owned = &inventory[&family.name];
        let keys = items_of(&raw, &game, owned);
        let mut items = Vec::new();
        let mut subjects = Vec::new();
        for key in &keys {
            let (item, mut subject) = draw.item(&raw, key)?;
            subject.placeholder =
                (item.file.as_ref()).is_some_and(|file| owned.placeholders.contains(file));
            items.push(item);
            subjects.push(subject);
        }
        // The family's files, then each file an item names.
        let mut files: BTreeSet<String> = owned.files.union(&owned.placeholders).cloned().collect();
        files.extend(items.iter().filter_map(|item| item.file.clone()));
        let mut hashes = BTreeMap::new();
        for rel in &files {
            let Ok(bytes) = std::fs::read(game.dir.join(rel)) else {
                continue;
            };
            let to = work.join("files").join(rel);
            write(&to, &bytes)?;
            hashes.insert(rel.clone(), hex_digest(&bytes));
        }
        // A sound plays from the round's copy; one with no copy shows no
        // player.
        for item in &mut items {
            match item.file.as_ref().filter(|file| hashes.contains_key(*file)) {
                Some(file) => {
                    if let Some(sound) = &mut item.sound {
                        sound.src = format!("round-{round}/files/{file}");
                    }
                }
                None => item.sound = None,
            }
        }
        // The round before, when it showed the family; else what asset
        // unlock kept of it.
        let earlier = previous.as_ref().and_then(|earlier| {
            (earlier.families.get(&family.name)).map(|shown| (earlier.number, shown))
        });
        let before = match earlier {
            Some((number, shown)) => Some((
                format!("round {number}"),
                (shown.files.iter())
                    .map(|(rel, hash)| {
                        let src = format!("round-{number}/files/{rel}");
                        (rel.clone(), (folder.join(&src), src, hash.clone()))
                    })
                    .collect(),
            )),
            None => unlocked(dir, &family.name, &work, round)?,
        };
        let (since, changes) = match before {
            Some((since, before)) => {
                let changes = draw.changes(&before, &hashes)?;
                (Some(since), changes)
            }
            None => (None, Vec::new()),
        };
        let scenes = if args.scenes == SceneShots::None {
            Scenes::default()
        } else {
            scene_run.family(family, shoot)?
        };
        // The checks, on the items and the stills of each scene they read,
        // from the round's folder; the images they show, zoomed.
        let read = checks::scenes_read(&family.checks);
        let stills = (family.scenes.iter())
            .map(|scene| {
                let key = format!("{}.{}", family.name, scene.name);
                let files = (scenes.records.iter())
                    .find(|(shot, _)| *shot == key && read.contains(&scene.name))
                    .map(|(_, record)| record.files.as_slice())
                    .unwrap_or_default();
                let frames = (files.iter())
                    .map(|file| {
                        let path = work.join(file);
                        let bytes = std::fs::read(&path)
                            .with_context(|| format!("cannot read '{}'", path.display()))?;
                        let image =
                            png::decode(&bytes).with_context(|| format!("'{}'", path.display()))?;
                        Ok((file.clone(), image))
                    })
                    .collect::<anyhow::Result<_>>()?;
                Ok(checks::Stills {
                    scene: scene.name.clone(),
                    frames,
                })
            })
            .collect::<anyhow::Result<Vec<_>>>()?;
        let mut report = checks::run(
            &family.checks,
            &family.palette,
            family.texels,
            &subjects,
            &stills,
        )
        .map_err(|e| anyhow!("{}: {e}", family.file))?;
        let mut check_images = Vec::new();
        for shown in std::mem::take(&mut report.images) {
            let zoom = zoom(shown.image.size);
            let rel = format!(
                "images/checks/{}/{}@{zoom}x.png",
                family.name,
                file_name(&shown.file)
            );
            check_images.push((
                shown.caption,
                draw.write_image(&rel, &scale(&shown.image, zoom))?,
            ));
        }
        let mut line = format!(
            "{}: {} items, {} files",
            family.name,
            items.len(),
            hashes.len()
        );
        match &since {
            Some(since) => {
                let _ = write!(line, "; {} changed since {since}", changes.len());
            }
            None => line.push_str("; nothing to compare with"),
        }
        if !family.scenes.is_empty() {
            if args.scenes == SceneShots::None {
                line.push_str("; scenes skipped");
            } else {
                let _ = write!(line, "; scenes: {} shot, {} kept", scenes.shot, scenes.kept);
                if scenes.failed > 0 {
                    let _ = write!(line, ", {} failed", scenes.failed);
                }
            }
        }
        lines.push(line);
        if !report.counts.is_empty() {
            lines.push(report.line(&family.name));
            lines.extend(report.misses.iter().map(|miss| format!("  {miss}")));
        }
        passed &= scenes.failed == 0 && report.missed() == 0;
        shots.extend((scenes.records.into_iter()).map(|(key, record)| (key, record.json())));
        recorded.insert(
            family.name.clone(),
            FamilyRound {
                files: hashes,
                entries: keys.iter().cloned().collect(),
                checks: Some(checks::Recorded::of(&report)),
            },
        );
        views.push(FamilyView {
            name: family.name.clone(),
            palette: family.palette.clone(),
            notes: family.notes.clone(),
            items,
            since,
            changes,
            scenes: scenes.views,
            checks: report,
            check_images,
        });
    }

    let section = review_page::section(round, &views);
    write(&work.join(SECTION), section.as_bytes())?;
    let briefs: Vec<look::Brief> = (views.iter().zip(&families))
        .map(|(view, family)| look::Brief {
            view,
            look: family.look.as_deref(),
            expects: (view.items.iter())
                .filter_map(|item| {
                    let expect = value_at(&raw, &key_path(&item.key))?.get("expect")?;
                    Some((item.key.clone(), expect.to_string()))
                })
                .collect(),
        })
        .collect();
    let mut command = format!("tungsten asset review {}", args.families.join(" "));
    if let Some(out) = &args.out {
        let _ = write!(
            command,
            " -o {}",
            look::shell_word(&out.display().to_string())
        );
    }
    let stamp = look::write(&work, round, &command, &game.dir, &looks, &briefs)?;
    if done.exists() {
        std::fs::rename(&done, &old)
            .with_context(|| format!("cannot move '{}'", done.display()))?;
    }
    std::fs::rename(&work, &done).with_context(|| format!("cannot move '{}'", work.display()))?;
    if old.exists() {
        std::fs::remove_dir_all(&old)
            .with_context(|| format!("cannot clear '{}'", old.display()))?;
    }
    // A round rewritten keeps the notes taken on it, and its look while
    // its files give the look's stamp.
    let redrawn = rounds.iter().find(|earlier| earlier.number == round);
    let this = Round {
        number: round,
        families: recorded,
        scenes: shots,
        notes: redrawn
            .map(|earlier| earlier.notes.clone())
            .unwrap_or_default(),
        look: (redrawn.and_then(|earlier| earlier.look.clone())).filter(|look| look.stamp == stamp),
    };
    rounds.retain(|earlier| earlier.number != round);
    rounds.push(this);
    rounds.sort_by_key(|earlier| earlier.number);
    if let Some(notes) = notes
        && let Some(taken_on) = rounds
            .iter_mut()
            .find(|earlier| earlier.number + 1 == round)
    {
        // Notes given again, as a redrawn round's are, are taken once.
        for note in notes {
            if !taken_on.notes.contains(&note) {
                taken_on.notes.push(note);
            }
        }
    }
    write(&folder.join(RECORD), record_text(&rounds).as_bytes())?;
    let page_path = write_page(&folder, &families, &rounds)?;
    lines.push(format!("round {round}: '{}'", page_path.display()));
    Ok(Written {
        folder,
        lines,
        passed,
    })
}

/// Writes the page in `folder`: each round's section as it was drawn,
/// with the look recorded on it and the notes taken on it.
fn write_page(folder: &Path, families: &[&Family], rounds: &[Round]) -> anyhow::Result<PathBuf> {
    let shown: Vec<RoundView> = (rounds.iter())
        .map(|shown| RoundView {
            number: shown.number,
            section: std::fs::read_to_string(
                folder.join(format!("round-{}", shown.number)).join(SECTION),
            )
            .unwrap_or_else(|_| {
                format!("<h2>Round {}</h2><p>Its section is gone.</p>", shown.number)
            }),
            look: shown.look.clone(),
            notes: shown.notes.clone(),
        })
        .collect();
    let names: Vec<&str> = families.iter().map(|family| family.name.as_str()).collect();
    let page = review_page::page(&format!("Review: {}", names.join(" + ")), &shown);
    let path = folder.join(PAGE);
    write(&path, page.as_bytes())?;
    Ok(path)
}

/// Records the answer in `path` on the round of `folder`'s review it names
/// and rewrites the page, drawing nothing: the round must be recorded, its
/// files must still give the answer's stamp, and each item answered must
/// be one of its families'.
fn record_look(path: &Path, folder: &Path, families: &[&Family]) -> anyhow::Result<Written> {
    let answer = look::read_answer(path)?;
    let what = format!("--look '{}'", path.display());
    let mut rounds = read_record(folder)?;
    let numbers: Vec<String> = rounds
        .iter()
        .map(|round| round.number.to_string())
        .collect();
    let Some(round) = rounds.iter_mut().find(|round| round.number == answer.round) else {
        bail!(
            "{what}: round {} is not in '{}', whose rounds are {}",
            answer.round,
            folder.join(RECORD).display(),
            if numbers.is_empty() {
                "none".to_owned()
            } else {
                numbers.join(", ")
            }
        );
    };
    for family in families {
        if !round.families.contains_key(&family.name) {
            bail!(
                "{what}: round {} shows no family `{}`",
                round.number,
                family.name
            );
        }
    }
    let dir = folder.join(format!("round-{}", round.number));
    if !dir.is_dir() {
        bail!(
            "{what}: round {}'s folder '{}' is gone",
            round.number,
            dir.display()
        );
    }
    if look::stamp(&dir)? != answer.look.stamp {
        bail!(
            "{what}: round {}'s files no longer give the stamp the look judged: the round was redrawn, or a file in '{}' changed, since; look at it again",
            round.number,
            dir.display()
        );
    }
    let items: BTreeSet<&String> = (round.families.values())
        .flat_map(|shown| shown.entries.iter())
        .collect();
    if let Some(unknown) = (answer.look.items.iter()).find(|item| !items.contains(&item.id)) {
        bail!(
            "{what}: `{}` is no item of round {}",
            unknown.id,
            round.number
        );
    }
    let mut lines: Vec<String> = families
        .iter()
        .map(|family| {
            let (read, missed) = answer.look.counts(&round.families[&family.name].entries);
            format!("{}: look: {read} read, {missed} missed", family.name)
        })
        .collect();
    let number = round.number;
    round.look = Some(answer.look);
    write(&folder.join(RECORD), record_text(&rounds).as_bytes())?;
    let page_path = write_page(folder, families, &rounds)?;
    lines.push(format!("round {number}: '{}'", page_path.display()));
    Ok(Written {
        folder: folder.to_owned(),
        lines,
        passed: true,
    })
}

/// The file an entry names: a bare path, or an object's `path`.
fn entry_file(game: &Game, entry: &Value) -> Option<String> {
    match entry {
        Value::String(path) => game.entry_file(path),
        Value::Object(fields) => fields
            .get("path")
            .and_then(Value::as_str)
            .and_then(|path| game.entry_file(path)),
        _ => None,
    }
}

/// A scene's shot as `review.json` records it: the SHA-256 of what it was
/// shot from, the round that shot it, its PNGs from the round's folder, and
/// a loop's frames apart. With no PNG it is a `--reshoot` that failed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ShotRecord {
    hash: String,
    round: u32,
    files: Vec<String>,
    every: Option<u32>,
}

impl ShotRecord {
    fn json(&self) -> Value {
        let mut json = json!({ "hash": self.hash, "round": self.round, "files": self.files });
        if let Some(every) = self.every {
            json["every"] = json!(every);
        }
        json
    }

    /// The record `value` holds; `None` for one that does not read, whose
    /// scene is then shot again.
    fn of(value: &Value) -> Option<Self> {
        Some(Self {
            hash: value.get("hash")?.as_str()?.to_owned(),
            round: u32::try_from(value.get("round")?.as_u64()?).ok()?,
            files: (value.get("files")?.as_array()?.iter())
                .map(|file| file.as_str().map(str::to_owned))
                .collect::<Option<_>>()?,
            every: match value.get("every") {
                None => None,
                Some(every) => Some(u32::try_from(every.as_u64()?).ok()?),
            },
        })
    }
}

/// A family's scenes in a round: what the page shows, the records, and how
/// many were shot, kept and failed.
#[derive(Debug, Default)]
struct Scenes {
    views: Vec<SceneView>,
    records: Vec<(String, ShotRecord)>,
    shot: usize,
    kept: usize,
    failed: usize,
}

/// What a round shoots its scenes with: the game, its manifest's JSON and
/// inventory, every family, the rounds recorded before this run, the
/// review's folder, the folder the round is drawn in and its number.
struct SceneRun<'a> {
    game: &'a Game,
    raw: &'a Value,
    inventory: &'a Inventory,
    all: &'a [Family],
    rounds: &'a [Round],
    folder: &'a Path,
    work: &'a Path,
    round: u32,
    /// `--reshoot`: no shot is kept.
    reshoot: bool,
}

impl SceneRun<'_> {
    /// Each scene of `family`: its last shot linked in when what it is shot
    /// from is unchanged and the shot is there, else, or when each is to be
    /// shot again, shot by `shoot`.
    fn family(&self, family: &Family, shoot: &mut Shooter<'_>) -> anyhow::Result<Scenes> {
        let mut scenes = Scenes::default();
        for scene in &family.scenes {
            let key = format!("{}.{}", family.name, scene.name);
            let base = format!("scenes/{}/{}", family.name, scene.name);
            let hash = self.hash(family, scene)?;
            let every = match scene.args.shot {
                render::Shot::Loop { every, .. } => Some(every),
                render::Shot::Frame(_) => None,
            };
            // The newest round up to this one that holds the scene.
            let last = (self.rounds.iter())
                .filter(|earlier| earlier.number <= self.round)
                .filter_map(|earlier| earlier.scenes.get(&key).map(|shot| (earlier.number, shot)))
                .max_by_key(|(number, _)| *number)
                .and_then(|(number, shot)| ShotRecord::of(shot).map(|shot| (number, shot)));
            let kept = last.filter(|(number, last)| {
                !self.reshoot
                    && last.hash == hash
                    && last.every == every
                    && !last.files.is_empty()
                    && last.files.iter().all(|file| {
                        shot_file(file, &base)
                            && (self.folder.join(format!("round-{number}")).join(file)).is_file()
                    })
            });
            let record = match kept {
                Some((number, last)) => {
                    let from = self.folder.join(format!("round-{number}"));
                    for file in &last.files {
                        link(&from.join(file), &self.work.join(file))?;
                    }
                    scenes.kept += 1;
                    ShotRecord { hash, ..last }
                }
                None => match self.shoot(&key, scene, &base, every, shoot) {
                    Ok(files) => {
                        scenes.shot += 1;
                        ShotRecord {
                            hash,
                            round: self.round,
                            files,
                            every,
                        }
                    }
                    Err(e) => {
                        // What a failed shot wrote is no shot.
                        let _ = std::fs::remove_file(self.work.join(format!("{base}.png")));
                        let _ = std::fs::remove_dir_all(self.work.join(&base));
                        // The shot `--reshoot` was to replace has this hash
                        // too: this record, newer and with no PNG, keeps the
                        // next round from linking it in.
                        if self.reshoot {
                            let record = ShotRecord {
                                hash,
                                round: self.round,
                                files: Vec::new(),
                                every,
                            };
                            scenes.records.push((key, record));
                        }
                        scenes.failed += 1;
                        scenes.views.push(SceneView {
                            name: scene.name.clone(),
                            frames: Vec::new(),
                            every,
                            shot_in: self.round,
                            error: Some(format!("{e:#}")),
                        });
                        continue;
                    }
                },
            };
            let frames = (record.files.iter())
                .map(|file| self.img(file))
                .collect::<anyhow::Result<_>>()?;
            scenes.views.push(SceneView {
                name: scene.name.clone(),
                frames,
                every: record.every,
                shot_in: record.round,
                error: None,
            });
            scenes.records.push((key, record));
        }
        Ok(scenes)
    }

    /// Shoots `scene` into the round's `<base>.png`, or a loop's frames
    /// into `<base>/`; the PNGs it wrote, from the round's folder.
    fn shoot(
        &self,
        key: &str,
        scene: &Scene,
        base: &str,
        every: Option<u32>,
        shoot: &mut Shooter<'_>,
    ) -> anyhow::Result<Vec<String>> {
        let out = if every.is_some() {
            base.to_owned()
        } else {
            format!("{base}.png")
        };
        let path = self.work.join(&out);
        let folder = if every.is_some() {
            path.as_path()
        } else {
            path.parent().unwrap_or(self.work)
        };
        std::fs::create_dir_all(folder)
            .with_context(|| format!("cannot write '{}'", folder.display()))?;
        let mut args = scene.args.clone();
        args.out.clone_from(&path);
        if !shoot(key, &self.game.dir, &args, &scene.env)? {
            bail!("its script did not pass: the lines the run printed say why");
        }
        let files = if every.is_some() {
            let names = (files_under(&path)?.into_iter())
                .filter(|name| !name.contains('/') && is_png(name))
                .collect();
            (in_frame_order(names).into_iter())
                .map(|name| format!("{out}/{name}"))
                .collect()
        } else if path.is_file() {
            vec![out.clone()]
        } else {
            Vec::new()
        };
        if files.is_empty() {
            bail!("it wrote no PNG at '{out}'");
        }
        Ok(files)
    }

    /// The SHA-256 of what `scene` of `family` is shot from: its arguments
    /// and variables, the files under `tools/families/<family>/` and the
    /// file its `--scene` names, and the files and items of its family and
    /// each family it uses, through their uses. A code change alone is not
    /// in it (Q12), nor a room, a prefab or another family the scene shows:
    /// `--reshoot`, or deleting the shot, takes it again.
    fn hash(&self, family: &Family, scene: &Scene) -> anyhow::Result<String> {
        let mut names = BTreeSet::new();
        let mut next = vec![family.name.as_str()];
        while let Some(name) = next.pop() {
            if names.insert(name)
                && let Some(used) = self.all.iter().find(|other| other.name == name)
            {
                next.extend(used.uses.iter().map(String::as_str));
            }
        }
        let digest = |rel: &str| -> Value {
            std::fs::read(self.game.dir.join(rel))
                .map_or(Value::Null, |bytes| Value::String(hex_digest(&bytes)))
        };
        let own = format!("{}/{}", family::FOLDER, family.name);
        let mut own_files = Map::new();
        if self.game.dir.join(&own).is_dir() {
            for rel in files_under(&self.game.dir.join(&own))? {
                let rel = format!("{own}/{rel}");
                let hash = digest(&rel);
                own_files.insert(rel, hash);
            }
        }
        if let render::Subject::Scene(path) = &scene.args.subject {
            let rel = path.to_string_lossy().replace('\\', "/");
            let hash = (std::fs::read(self.game.dir.join(path)))
                .map_or(Value::Null, |bytes| Value::String(hex_digest(&bytes)));
            own_files.insert(rel, hash);
        }
        let mut families = Map::new();
        for name in names {
            let Some(owned) = self.inventory.get(name) else {
                families.insert(name.to_owned(), Value::Null);
                continue;
            };
            let mut files: BTreeSet<String> =
                owned.files.union(&owned.placeholders).cloned().collect();
            let mut items = Map::new();
            for key in items_of(self.raw, self.game, owned) {
                let entry = value_at(self.raw, &key_path(&key));
                files.extend(entry.and_then(|entry| entry_file(self.game, entry)));
                items.insert(key, entry.cloned().unwrap_or(Value::Null));
            }
            let files: Map<String, Value> = (files.iter())
                .map(|rel| (rel.clone(), digest(rel)))
                .collect();
            families.insert(name.to_owned(), json!({ "files": files, "items": items }));
        }
        let inputs = json!({
            "render": scene.render,
            "env": scene.env,
            "files": own_files,
            "families": families,
        });
        Ok(hex_digest(inputs.to_string().as_bytes()))
    }

    /// A shot's PNG at `file` in the round, its size from its header.
    fn img(&self, file: &str) -> anyhow::Result<Img> {
        let path = self.work.join(file);
        let mut head = [0_u8; 24];
        std::fs::File::open(&path)
            .and_then(|mut opened| opened.read_exact(&mut head))
            .with_context(|| format!("cannot read '{}'", path.display()))?;
        let size = png_size(&head).ok_or_else(|| anyhow!("'{}' is not a PNG", path.display()))?;
        Ok(Img {
            src: format!("round-{}/{file}", self.round),
            size,
        })
    }
}

/// Whether `file`, from a record, is a shot of the scene at `base`: its
/// still `<base>.png`, or a frame `<base>/<name>.png`.
fn shot_file(file: &str, base: &str) -> bool {
    file == format!("{base}.png")
        || (file.strip_prefix(base))
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|name| {
                is_png(name) && !name.contains(['/', '\\']) && !name.starts_with('.')
            })
}

/// A loop's frame names, `<frame>.png`, by their frame's number, so frame
/// 10000 plays after 9990; a name that is no number goes first.
fn in_frame_order(mut names: Vec<String>) -> Vec<String> {
    names.sort_by_cached_key(|name| {
        let frame = (Path::new(name).file_stem())
            .and_then(|stem| stem.to_str())
            .and_then(|stem| stem.parse::<u64>().ok());
        (frame, name.clone())
    });
    names
}

/// Whether `name` ends in `.png`, in any case.
fn is_png(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
}

/// `from` at `to`, a hard link where the file system takes one, else a
/// copy; `to`'s folder made.
fn link(from: &Path, to: &Path) -> anyhow::Result<()> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot write '{}'", parent.display()))?;
    }
    if std::fs::hard_link(from, to).is_err() {
        std::fs::copy(from, to)
            .with_context(|| format!("cannot copy '{}' to '{}'", from.display(), to.display()))?;
    }
    Ok(())
}

/// A PNG's width and height from its first 24 bytes; `None` when they are
/// not a PNG's signature and header.
fn png_size(head: &[u8; 24]) -> Option<[u32; 2]> {
    if head[..8] != *b"\x89PNG\r\n\x1a\n" || head[12..16] != *b"IHDR" {
        return None;
    }
    let side = |at: usize| u32::from_be_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    Some([side(16), side(20)])
}

/// Files a round compares with, by game-relative path: each one's copy,
/// its path on the page and its SHA-256.
type Before = BTreeMap<String, (PathBuf, String, String)>;

/// At round 1, the files `asset unlock` kept of `family`, copied into the
/// round's `before/`, and what the page calls them; `None` when it kept
/// none.
fn unlocked(
    dir: &Path,
    family: &str,
    round_dir: &Path,
    round: u32,
) -> anyhow::Result<Option<(String, Before)>> {
    let copies = dir.join(LOCKED).join(family);
    if !copies.is_dir() {
        return Ok(None);
    }
    let mut before = Before::new();
    for rel in files_under(&copies)? {
        let bytes = std::fs::read(copies.join(&rel))
            .with_context(|| format!("cannot read '{LOCKED}/{family}/{rel}'"))?;
        let to = round_dir.join("before").join(&rel);
        write(&to, &bytes)?;
        before.insert(
            rel.clone(),
            (
                to,
                format!("round-{round}/before/{rel}"),
                hex_digest(&bytes),
            ),
        );
    }
    Ok(Some(("the copy asset unlock kept".to_owned(), before)))
}

/// The files under `root`, `/`-separated from it, sorted.
pub(crate) fn files_under(root: &Path) -> anyhow::Result<Vec<String>> {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<String>) -> anyhow::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let rel = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            let kind = entry.file_type()?;
            if kind.is_dir() {
                walk(&entry.path(), &rel, out)?;
            } else if kind.is_file() {
                out.push(rel);
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(root, "", &mut out)?;
    out.sort();
    Ok(out)
}

/// Writes `bytes` to `path`, making its folder.
fn write(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot write '{}'", parent.display()))?;
    }
    std::fs::write(path, bytes).with_context(|| format!("cannot write '{}'", path.display()))
}

/// The manifest entries a family's review shows, by key: its own, and
/// every other entry naming one of its files, in the sections' order.
fn items_of(raw: &Value, game: &Game, owned: &Owned) -> Vec<String> {
    let files: BTreeSet<String> = owned.files.union(&owned.placeholders).cloned().collect();
    let mut keys: BTreeSet<String> = owned.entries.clone();
    let names_one = |entry: &Value| {
        let strings: Vec<&str> = match entry {
            Value::String(path) => vec![path.as_str()],
            Value::Object(fields) => fields.values().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        strings.iter().any(|text| {
            game.entry_file(text)
                .is_some_and(|rel| files.contains(&rel))
        })
    };
    if let Some(sections) = raw.as_object() {
        for (section, entries) in sections {
            let Some(entries) = entries.as_object() else {
                continue;
            };
            if section == "data" {
                for (kind, entries) in entries {
                    for (id, entry) in entries.as_object().into_iter().flatten() {
                        if names_one(entry) {
                            keys.insert(format!("data.{kind}.{id}"));
                        }
                    }
                }
            } else if family::SECTIONS.contains(&section.as_str())
                && !family::WHOLE.contains(&section.as_str())
            {
                for (id, entry) in entries {
                    if names_one(entry) {
                        keys.insert(format!("{section}.{id}"));
                    }
                }
            }
        }
    }
    let rank = |key: &str| {
        let section = key.split('.').next().unwrap_or_default();
        family::SECTIONS
            .iter()
            .position(|known| *known == section)
            .unwrap_or(family::SECTIONS.len())
    };
    let mut keys: Vec<String> = keys.into_iter().collect();
    keys.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.cmp(b)));
    keys
}

/// The largest whole zoom from 2 to 8 at which `size` fits 256 pixels a
/// side; 1 when even 2 does not.
pub(crate) fn zoom(size: [u32; 2]) -> u32 {
    (FIT / size[0].max(size[1]).max(1)).clamp(1, MOST_ZOOM)
}

/// `rect` (`[x, y, width, height]`) of `image`, or all of it for `None`;
/// `None` when the rect leaves the image.
pub(crate) fn crop(image: &Rgba, rect: Option<[u32; 4]>) -> Option<Rgba> {
    let [x, y, width, height] = rect.unwrap_or([0, 0, image.size[0], image.size[1]]);
    if x.checked_add(width)? > image.size[0] || y.checked_add(height)? > image.size[1] {
        return None;
    }
    let stride = image.size[0] as usize * 4;
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
    for row in y as usize..(y + height) as usize {
        let start = row * stride + x as usize * 4;
        pixels.extend_from_slice(&image.pixels[start..start + width as usize * 4]);
    }
    Some(Rgba {
        size: [width, height],
        pixels,
    })
}

/// `image` at `zoom` times its size, each pixel a square.
fn scale(image: &Rgba, zoom: u32) -> Rgba {
    let [width, height] = image.size;
    let zoom_ = zoom as usize;
    let mut pixels = Vec::with_capacity(image.pixels.len() * zoom_ * zoom_);
    for row in image.pixels.chunks_exact(width.max(1) as usize * 4) {
        let mut line = Vec::with_capacity(row.len() * zoom_);
        for pixel in row.as_chunks::<4>().0 {
            for _ in 0..zoom {
                line.extend_from_slice(pixel);
            }
        }
        for _ in 0..zoom {
            pixels.extend_from_slice(&line);
        }
    }
    Rgba {
        size: [width * zoom, height * zoom],
        pixels,
    }
}

/// Sets the pixel at `x`, `y` when it is in the image.
fn put(image: &mut Rgba, x: i64, y: i64, colour: [u8; 4]) {
    if let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) {
        image.set(x, y, colour);
    }
}

/// A cross at `x`, `y`.
fn cross(image: &mut Rgba, x: i64, y: i64, colour: [u8; 4]) {
    for d in -ARM..=ARM {
        put(image, x + d, y, colour);
        put(image, x, y + d, colour);
    }
}

/// Draws `sprite`'s boxes, then its points, then its anchor over its
/// image at `zoom`, each where its source pixel position falls.
fn mark(image: &mut Rgba, sprite: &ResolvedSprite, zoom: u32) {
    let at = |v: f32| (f64::from(v) * f64::from(zoom)).floor() as i64;
    let (width, height) = (i64::from(image.size[0]), i64::from(image.size[1]));
    for [x, y, w, h] in sprite.boxes.values() {
        let (left, top) = (at(*x), at(*y));
        let right = (at(x + w) - 1).max(left);
        let bottom = (at(y + h) - 1).max(top);
        // Each loop keeps to the image, however far a box runs.
        for x in left.max(0)..=right.min(width - 1) {
            put(image, x, top, BOX);
            put(image, x, bottom, BOX);
        }
        for y in top.max(0)..=bottom.min(height - 1) {
            put(image, left, y, BOX);
            put(image, right, y, BOX);
        }
    }
    for [x, y] in sprite.points.values() {
        cross(image, at(*x), at(*y), POINT);
    }
    if let Some([x, y]) = sprite.anchor {
        cross(image, at(x), at(y), ANCHOR);
    }
}

/// An Aseprite file's frames composed by core, side by side.
pub(crate) fn strip(bytes: &[u8]) -> anyhow::Result<Rgba> {
    let file = aseprite::parse(bytes)?;
    let (width, height) = (file.width() as usize, file.height() as usize);
    let count = file.frame_count();
    let mut strip = Rgba::filled([(width * count) as u32, height as u32], [0; 4]);
    for frame in 0..count {
        let rgba = file.compose(frame)?;
        for row in 0..height {
            let from = &rgba[row * width * 4..(row + 1) * width * 4];
            let at = (row * width * count + frame * width) * 4;
            strip.pixels[at..at + from.len()].copy_from_slice(from);
        }
    }
    Ok(strip)
}

/// A diff of two images: each pixel that differs, or that one of them
/// lacks, in red; each other one dimmed to grey.
pub(crate) fn diff(before: &Rgba, after: &Rgba) -> Rgba {
    let size = [
        before.size[0].max(after.size[0]),
        before.size[1].max(after.size[1]),
    ];
    let at = |image: &Rgba, x: u32, y: u32| {
        (x < image.size[0] && y < image.size[1]).then(|| image.get(x, y))
    };
    let mut out = Rgba::filled(size, [0; 4]);
    for y in 0..size[1] {
        for x in 0..size[0] {
            let (was, is) = (at(before, x, y), at(after, x, y));
            let pixel = match (was, is) {
                (Some(was), Some(is)) if was == is => {
                    let luma =
                        (u32::from(is[0]) * 299 + u32::from(is[1]) * 587 + u32::from(is[2]) * 114)
                            / 2000;
                    [luma as u8, luma as u8, luma as u8, is[3] / 2]
                }
                _ => CHANGED,
            };
            out.set(x, y, pixel);
        }
    }
    out
}

/// A file name for `id`'s images: its characters past `[A-Za-z0-9_.-]`
/// as `_`.
fn file_name(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// A level from 0 to 1 in dBFS, `-inf` for 0.
fn dbfs(level: f64) -> f64 {
    20.0 * level.log10()
}

/// What a round draws with: the game, its manifest, the folder the round
/// is drawn in, and each file decoded and each sprite drawn so far.
struct Draw<'a> {
    game: &'a Game,
    manifest: &'a ResolvedManifest,
    /// The round's folder while it is drawn; the page names its files as
    /// `round-<n>/`, where it goes once whole.
    dir: &'a Path,
    round: u32,
    images: BTreeMap<PathBuf, Rc<Rgba>>,
    pictures: BTreeMap<String, Option<Picture>>,
    /// Each sprite drawn, cut from its file with its normal map and its
    /// marks, for the checks.
    frames: BTreeMap<String, Rc<Frame>>,
}

impl Draw<'_> {
    fn rel(&self, path: &Path) -> String {
        game_relative(&self.game.dir, path)
    }

    /// Writes `image` as `<rel>` in the round's folder, and returns it as
    /// the page names it.
    fn write_image(&self, rel: &str, image: &Rgba) -> anyhow::Result<Img> {
        write(&self.dir.join(rel), &png::encode(image)?)?;
        Ok(Img {
            src: format!("round-{}/{rel}", self.round),
            size: image.size,
        })
    }

    /// The image at `path`: a PNG, or an Aseprite file's frames side by
    /// side, decoded once.
    fn image(&mut self, path: &Path) -> anyhow::Result<Rc<Rgba>> {
        if let Some(image) = self.images.get(path) {
            return Ok(Rc::clone(image));
        }
        let bytes =
            std::fs::read(path).with_context(|| format!("cannot read '{}'", self.rel(path)))?;
        let image = if is_aseprite_path(path) {
            strip(&bytes)
        } else {
            png::decode(&bytes)
        }
        .with_context(|| format!("'{}'", self.rel(path)))?;
        let image = Rc::new(image);
        self.images.insert(path.to_path_buf(), Rc::clone(&image));
        Ok(image)
    }

    /// The sprite `id` drawn, once: `None` when the manifest holds none.
    fn picture(&mut self, id: &str) -> anyhow::Result<Option<Picture>> {
        if let Some(picture) = self.pictures.get(id) {
            return Ok(picture.clone());
        }
        let manifest = self.manifest;
        let picture = match manifest.sprites.get(id) {
            Some(sprite) => Some(self.draw(id, sprite)?),
            None => None,
        };
        self.pictures.insert(id.to_owned(), picture.clone());
        Ok(picture)
    }

    /// Draws a sprite at 1x and zoomed with its marks, and its maps.
    fn draw(&mut self, id: &str, sprite: &ResolvedSprite) -> anyhow::Result<Picture> {
        let file = self.image(&sprite.path)?;
        let cut = crop(&file, sprite.rect).ok_or_else(|| {
            anyhow!(
                "sprite `{id}`: its frame {:?} leaves '{}'",
                sprite.rect.unwrap_or_default(),
                self.rel(&sprite.path)
            )
        })?;
        let zoom = zoom(cut.size);
        let name = file_name(id);
        let one = self.write_image(&format!("images/{name}.png"), &cut)?;
        let mut marked = scale(&cut, zoom);
        mark(&mut marked, sprite, zoom);
        let zoomed = self.write_image(&format!("images/{name}@{zoom}x.png"), &marked)?;
        let [width, height] = cut.size;
        let normal = match &sprite.normal_path {
            Some(path) => {
                let file = self.image(path)?;
                crop(&file, sprite.rect).map(|map| ("normal map, its file", "normal", map))
            }
            None => sprite.recipes.normal.map(|recipe| {
                let pixels = recipe.derive(&cut.pixels, width, height);
                (
                    "normal map, derived",
                    "normal",
                    Rgba {
                        size: cut.size,
                        pixels,
                    },
                )
            }),
        };
        let emissive = match &sprite.emissive_path {
            Some(path) => {
                let file = self.image(path)?;
                crop(&file, sprite.rect).map(|map| ("emissive mask, its file", "emissive", map))
            }
            None => sprite.recipes.emissive.as_ref().map(|recipe| {
                let pixels = recipe.derive(&cut.pixels);
                (
                    "emissive mask, derived",
                    "emissive",
                    Rgba {
                        size: cut.size,
                        pixels,
                    },
                )
            }),
        };
        let whole =
            |map: &Rgba| map.pixels.len() == map.size[0] as usize * map.size[1] as usize * 4;
        let frame = Frame {
            id: id.to_owned(),
            image: Rc::new(cut.clone()),
            normal: (normal.as_ref())
                .filter(|(_, _, map)| whole(map))
                .map(|(_, _, map)| Rc::new(map.clone())),
            emissive: (emissive.as_ref())
                .filter(|(_, _, map)| whole(map))
                .map(|(_, _, map)| Rc::new(map.clone())),
            anchor: sprite.anchor,
            points: sprite.points.clone(),
            boxes: sprite.boxes.clone(),
        };
        self.frames.insert(id.to_owned(), Rc::new(frame));
        let mut maps = Vec::new();
        for (what, slug, map) in [normal, emissive].into_iter().flatten() {
            if !whole(&map) {
                continue;
            }
            let one = self.write_image(&format!("images/{name}.{slug}.png"), &map)?;
            let zoomed = self.write_image(
                &format!("images/{name}.{slug}@{zoom}x.png"),
                &scale(&map, zoom),
            )?;
            maps.push(MapView {
                what: what.to_owned(),
                one,
                zoomed,
            });
        }
        Ok(Picture {
            id: id.to_owned(),
            one,
            zoomed,
            zoom,
            maps,
        })
    }

    /// A clip of `frames`, each sprite drawn.
    fn clip(
        &mut self,
        id: &str,
        looping: bool,
        frames: Vec<(String, u32)>,
    ) -> anyhow::Result<Clip> {
        let mut shown = Vec::new();
        for (sprite, ms) in frames {
            let image = self.picture(&sprite)?.map(|picture| picture.zoomed);
            shown.push((sprite, ms, image));
        }
        Ok(Clip {
            id: id.to_owned(),
            looping,
            frames: shown,
        })
    }

    /// The entry `key` as the page shows it, and as the checks read it.
    fn item(&mut self, raw: &Value, key: &str) -> anyhow::Result<(Item, Subject)> {
        let file = value_at(raw, &key_path(key)).and_then(|entry| entry_file(self.game, entry));
        let mut item = Item {
            key: key.to_owned(),
            file,
            pictures: Vec::new(),
            clips: Vec::new(),
            sound: None,
        };
        let (section, id) = key.split_once('.').unwrap_or((key, ""));
        let manifest = self.manifest;
        let mut subject = Subject {
            key: key.to_owned(),
            expect: (manifest.contracts.iter())
                .find(|contract| contract.section.name() == section && contract.id == id)
                .map(|contract| contract.expect.clone()),
            ..Subject::default()
        };
        match section {
            "sprites" => item.pictures.extend(self.picture(id)?),
            "sheets" | "aseprite" => {
                let sheet = value_at(raw, &key_path(key)).and_then(as_sheet);
                // As many as a named sheet's names, else to the first number
                // no sprite has.
                let named = sheet.as_ref().and_then(|sheet| sheet.names.as_ref());
                for n in 0..named.map_or(usize::MAX, Vec::len) {
                    match self.picture(&frame_id(id, sheet.as_ref(), n))? {
                        Some(picture) => item.pictures.push(picture),
                        None => break,
                    }
                }
                if section == "aseprite" {
                    let path = manifest
                        .sprites
                        .get(&format!("{id}_0"))
                        .map(|sprite| sprite.path.clone());
                    let mut clips: Vec<(&String, _)> = (manifest.clips.iter())
                        .filter(|(clip, resolved)| {
                            Some(&resolved.path) == path.as_ref()
                                && (clip.as_str() == id || clip.starts_with(&format!("{id}_")))
                        })
                        .collect();
                    clips.sort_by_key(|(clip, _)| *clip);
                    for (clip, resolved) in clips {
                        let clip = self.clip(clip, resolved.looping, resolved.frames.clone())?;
                        item.clips.push(clip);
                    }
                }
            }
            "animations" => {
                if let Some(resolved) = manifest.animations.get(id) {
                    let mut registry = AssetRegistry::new();
                    let data = AnimationData::load(&resolved.path, &mut registry)
                        .with_context(|| format!("`{key}`"))?;
                    let frames = (data.frames.iter())
                        .map(|frame| {
                            let sprite = registry.sprite_name(frame.sprite).unwrap_or_default();
                            (sprite.to_owned(), frame.duration_ms)
                        })
                        .collect();
                    let clip = self.clip(id, data.looping, frames)?;
                    item.clips.push(clip);
                }
            }
            "sounds" => {
                if let Some(resolved) = manifest.sounds.get(id) {
                    let (sound, mut read) = self.sound(id, &resolved.path)?;
                    read.looping = resolved.looping;
                    item.sound = Some(sound);
                    subject.sound = Some(read);
                }
            }
            _ => {}
        }
        for picture in &item.pictures {
            if let Some(frame) = self.frames.get(&picture.id) {
                subject.frames.push(Rc::clone(frame));
            }
        }
        for clip in &item.clips {
            subject.clips.push(ClipSubject {
                id: clip.id.clone(),
                looping: clip.looping,
                frames: (clip.frames.iter())
                    .map(|(sprite, ms, _)| (sprite.clone(), *ms, self.frames.get(sprite).cloned()))
                    .collect(),
            });
        }
        Ok((item, subject))
    }

    /// The sound `id` at `path`, decoded by core: its length, peak and
    /// RMS, its waveform and its entry's `expect.length`, and its samples
    /// for the checks. Its player's source is the round's copy, set when
    /// the copy is made.
    fn sound(&self, id: &str, path: &Path) -> anyhow::Result<(Sound, SoundSubject)> {
        let data = SoundData::decode(path).with_context(|| format!("'{}'", self.rel(path)))?;
        let channels = usize::from(data.channels.max(1));
        let frames = data.samples.len() / channels;
        let seconds = frames as f64 / f64::from(data.sample_rate.max(1));
        let peak =
            (data.samples.iter()).fold(0.0_f64, |most, sample| most.max(f64::from(sample.abs())));
        let rms = ((data.samples.iter())
            .map(|sample| f64::from(*sample).powi(2))
            .sum::<f64>()
            / data.samples.len().max(1) as f64)
            .sqrt();
        let mono: Vec<f32> = data
            .samples
            .chunks_exact(channels)
            .map(|frame| frame.iter().sum::<f32>() / channels as f32)
            .collect();
        let count = COLUMNS.min(mono.len());
        let columns = (0..count)
            .map(|column| {
                let start = column * mono.len() / count;
                let end = ((column + 1) * mono.len() / count).max(start + 1);
                let part = &mono[start..end];
                let low = part.iter().copied().fold(f32::INFINITY, f32::min);
                let high = part.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                [low, high]
            })
            .collect();
        let expect = (self.manifest.contracts.iter())
            .find(|contract| contract.section == ContractSection::Sounds && contract.id == id)
            .and_then(|contract| contract.expect.length);
        let read = SoundSubject {
            looping: false,
            seconds,
            peak: dbfs(peak),
            rms: dbfs(rms),
            channels,
            samples: Rc::new(data.samples),
        };
        Ok((
            Sound {
                src: String::new(),
                seconds,
                peak: dbfs(peak),
                rms: dbfs(rms),
                expect,
                columns,
            },
            read,
        ))
    }

    /// Each file that changed from `before` (each file's copy, its path on
    /// the page and its SHA-256) to this round's `hashes`, shown.
    fn changes(
        &self,
        before: &Before,
        hashes: &BTreeMap<String, String>,
    ) -> anyhow::Result<Vec<Change>> {
        let rels: BTreeSet<&String> = before.keys().chain(hashes.keys()).collect();
        let mut changes = Vec::new();
        for rel in rels {
            let was = before.get(rel);
            let is = hashes.get(rel);
            if was.map(|(_, _, hash)| hash) == is {
                continue;
            }
            let after_src = is.map(|_| format!("round-{}/files/{rel}", self.round));
            let before_src = was.map(|(_, src, _)| src.clone());
            let extension = Path::new(rel)
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            let decode = |path: &Path| -> Option<Rgba> {
                let bytes = std::fs::read(path).ok()?;
                if is_aseprite_path(path) {
                    strip(&bytes).ok()
                } else {
                    png::decode(&bytes).ok()
                }
            };
            let shown = if extension == "png" || is_aseprite_path(Path::new(rel)) {
                let old = was.and_then(|(path, _, _)| decode(path));
                let new = is.and_then(|_| decode(&self.dir.join("files").join(rel)));
                let side = |image: Option<&Rgba>, what: &str| -> anyhow::Result<Option<Img>> {
                    image
                        .map(|image| self.write_image(&format!("changes/{rel}.{what}.png"), image))
                        .transpose()
                };
                let before = side(old.as_ref(), "before")?;
                let after = side(new.as_ref(), "after")?;
                let marked = match (&old, &new) {
                    (Some(old), Some(new)) => side(Some(&diff(old, new)), "diff")?,
                    _ => None,
                };
                Shown::Image {
                    before,
                    after,
                    diff: marked,
                }
            } else if SOUNDS.contains(&extension.as_str()) {
                Shown::Sound {
                    before: before_src,
                    after: after_src,
                }
            } else {
                Shown::Other {
                    before: before_src,
                    after: after_src,
                }
            };
            changes.push(Change {
                file: rel.clone(),
                shown,
            });
        }
        Ok(changes)
    }
}

/// The notes file at `path`.
fn read_notes(path: &Path) -> anyhow::Result<Vec<Note>> {
    let what = format!("--notes '{}'", path.display());
    let text = std::fs::read_to_string(path).with_context(|| format!("{what}: cannot read it"))?;
    let json: Value = serde_json::from_str(&text).with_context(|| format!("{what}: not JSON"))?;
    notes_of(&json, &what)
}

/// A JSON array of `{ "id"?, "note", "answer"? }` as notes.
fn notes_of(json: &Value, what: &str) -> anyhow::Result<Vec<Note>> {
    let Value::Array(items) = json else {
        bail!("{what}: must be an array of {{ \"id\"?, \"note\", \"answer\"? }}");
    };
    items
        .iter()
        .enumerate()
        .map(|(at, item)| {
            let Value::Object(fields) = item else {
                bail!("{what}[{at}]: must be an object");
            };
            if let Some(unknown) = fields
                .keys()
                .find(|key| !["id", "note", "answer"].contains(&key.as_str()))
            {
                bail!("{what}[{at}]: unknown field `{unknown}`: id, note and answer");
            }
            let text = |field: &str| -> anyhow::Result<Option<String>> {
                match fields.get(field) {
                    None | Some(Value::Null) => Ok(None),
                    Some(Value::String(text)) => Ok(Some(text.clone())),
                    Some(_) => bail!("{what}[{at}].{field}: must be a string"),
                }
            };
            Ok(Note {
                id: text("id")?,
                text: text("note")?.ok_or_else(|| anyhow!("{what}[{at}]: needs a `note`"))?,
                answer: text("answer")?,
            })
        })
        .collect()
}

fn note_json(note: &Note) -> Value {
    let mut fields = Map::new();
    if let Some(id) = &note.id {
        fields.insert("id".to_owned(), json!(id));
    }
    fields.insert("note".to_owned(), json!(note.text));
    if let Some(answer) = &note.answer {
        fields.insert("answer".to_owned(), json!(answer));
    }
    Value::Object(fields)
}

/// `review.json`'s text: each round with each family's files and their
/// SHA-256, its entries and what its checks found, the scenes, the notes
/// taken on it and the look recorded on it.
fn record_text(rounds: &[Round]) -> String {
    let rounds: Vec<Value> = rounds
        .iter()
        .map(|round| {
            let families: Map<String, Value> = (round.families.iter())
                .map(|(name, shown)| {
                    let mut family = json!({ "files": shown.files, "entries": shown.entries });
                    if let Some(checks) = &shown.checks {
                        family["checks"] = checks.json();
                    }
                    (name.clone(), family)
                })
                .collect();
            let mut shown = json!({
                "round": round.number,
                "families": families,
                "scenes": round.scenes,
                "notes": round.notes.iter().map(note_json).collect::<Vec<_>>(),
            });
            if let Some(look) = &round.look {
                shown["look"] = look.json();
            }
            shown
        })
        .collect();
    generate::pretty(&json!({ "rounds": rounds }))
}

/// The rounds `review.json` in `folder` records; none without one.
fn read_record(folder: &Path) -> anyhow::Result<Vec<Round>> {
    let path = folder.join(RECORD);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e).with_context(|| format!("cannot read '{}'", path.display())),
    };
    let what = format!("'{}'", path.display());
    let json: Value = serde_json::from_str(&text).with_context(|| format!("{what} is not JSON"))?;
    let Some(rounds) = json.get("rounds").and_then(Value::as_array) else {
        bail!("{what}: no `rounds` array");
    };
    let strings = |value: Option<&Value>, at: &str| -> anyhow::Result<BTreeMap<String, String>> {
        (value.and_then(Value::as_object).into_iter().flatten())
            .map(|(key, value)| {
                value
                    .as_str()
                    .map(|text| (key.clone(), text.to_owned()))
                    .ok_or_else(|| anyhow!("{what}: {at}.{key} must be a string"))
            })
            .collect()
    };
    rounds
        .iter()
        .enumerate()
        .map(|(at, round)| {
            let number = (round.get("round").and_then(Value::as_u64))
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| *n > 0)
                .ok_or_else(|| {
                    anyhow!("{what}: rounds[{at}].round must be a whole number above 0")
                })?;
            let mut families = BTreeMap::new();
            for (name, shown) in (round.get("families").and_then(Value::as_object))
                .into_iter()
                .flatten()
            {
                let at = format!("rounds[{at}].families.{name}");
                let entries = (shown
                    .get("entries")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten())
                .map(|entry| {
                    entry
                        .as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| anyhow!("{what}: {at}.entries must be strings"))
                })
                .collect::<anyhow::Result<_>>()?;
                let checks = match shown.get("checks") {
                    None => None,
                    Some(checks) => Some(
                        checks::Recorded::from_json(checks, &format!("{at}.checks"))
                            .map_err(|e| anyhow!("{what}: {e}"))?,
                    ),
                };
                families.insert(
                    name.clone(),
                    FamilyRound {
                        files: strings(shown.get("files"), &format!("{at}.files"))?,
                        entries,
                        checks,
                    },
                );
            }
            Ok(Round {
                number,
                families,
                scenes: round
                    .get("scenes")
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_default(),
                notes: match round.get("notes") {
                    None => Vec::new(),
                    Some(notes) => notes_of(notes, &format!("{what}: rounds[{at}].notes"))?,
                },
                look: match round.get("look") {
                    None => None,
                    Some(look) => Some(Look::from_json(
                        look,
                        &format!("{what}: rounds[{at}].look"),
                    )?),
                },
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "tests/review.rs"]
mod tests;
