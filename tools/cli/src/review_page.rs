//! The review page's HTML (redo 8.16): a round's section as the round drew
//! it, and the page around every round, newest first, each with the look
//! recorded on it and the notes taken on it. Every path is relative to the page and it names no URL, so
//! it opens from its file as well as through `asset review --serve`. A
//! script sizes each image by the display's `devicePixelRatio`, so 1x is
//! one image pixel a device pixel at any display scale, and plays the
//! clips at their durations.

use std::fmt::Write as _;

/// An image on the page: its path from the page and its size in pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Img {
    pub(crate) src: String,
    pub(crate) size: [u32; 2],
}

/// One sprite, at 1x and zoomed with its marks.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Picture {
    pub(crate) id: String,
    pub(crate) one: Img,
    pub(crate) zoomed: Img,
    pub(crate) zoom: u32,
    /// Its normal map and emissive mask, each at 1x and zoomed.
    pub(crate) maps: Vec<MapView>,
}

/// A sprite's map: what it is, at 1x and zoomed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MapView {
    /// `normal map, derived`, `emissive mask, its file` and so on.
    pub(crate) what: String,
    pub(crate) one: Img,
    pub(crate) zoomed: Img,
}

/// A clip: its frames in the order they play.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Clip {
    pub(crate) id: String,
    pub(crate) looping: bool,
    /// Each frame's sprite, its duration in milliseconds and its zoomed
    /// image, `None` for a sprite the manifest does not hold.
    pub(crate) frames: Vec<(String, u32, Option<Img>)>,
}

/// A sound: its player, its waveform and its measures.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Sound {
    pub(crate) src: String,
    pub(crate) seconds: f64,
    /// Its peak and RMS in dBFS, `-inf` for silence.
    pub(crate) peak: f64,
    pub(crate) rms: f64,
    /// Its entry's `expect.length`, in seconds.
    pub(crate) expect: Option<[f64; 2]>,
    /// Each column's lowest and highest sample, from -1 to 1.
    pub(crate) columns: Vec<[f32; 2]>,
}

impl Sound {
    /// Whether its length meets its `expect.length`, as `tungsten check`
    /// holds it; `None` with no `expect.length`.
    pub(crate) fn meets(&self) -> Option<bool> {
        self.expect
            .map(|[least, most]| (least..=most).contains(&self.seconds))
    }
}

/// One item of a family: a manifest entry, by its key, and what the page
/// shows of it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Item {
    /// `<section>.<id>`, or `data.<kind>.<id>`.
    pub(crate) key: String,
    /// Its file, game-relative.
    pub(crate) file: Option<String>,
    pub(crate) pictures: Vec<Picture>,
    pub(crate) clips: Vec<Clip>,
    pub(crate) sound: Option<Sound>,
}

/// How a changed file is shown: an image's before, after and the diff
/// marking its changed pixels; a sound's two players; another file's two
/// copies. A side is `None` where the file is new or gone.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Shown {
    Image {
        before: Option<Img>,
        after: Option<Img>,
        diff: Option<Img>,
    },
    Sound {
        before: Option<String>,
        after: Option<String>,
    },
    Other {
        before: Option<String>,
        after: Option<String>,
    },
}

/// A file that changed since the round compared with.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Change {
    pub(crate) file: String,
    pub(crate) shown: Shown,
}

/// A scene's shot as the page shows it: a still, or a loop's frames
/// played at `every` frames at 60 Hz; or why it was not shot.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SceneView {
    pub(crate) name: String,
    pub(crate) frames: Vec<Img>,
    /// A loop's frames apart, at 60 Hz; `None` for a still.
    pub(crate) every: Option<u32>,
    /// The round that shot it.
    pub(crate) shot_in: u32,
    pub(crate) error: Option<String>,
}

/// A family in a round.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FamilyView {
    pub(crate) name: String,
    pub(crate) palette: Vec<String>,
    pub(crate) notes: String,
    pub(crate) items: Vec<Item>,
    /// What its files were compared with (`round 1`, `the copy asset
    /// unlock kept`), `None` when there was nothing to compare with.
    pub(crate) since: Option<String>,
    pub(crate) changes: Vec<Change>,
    /// Its scenes' shots; none with `--no-scenes`.
    pub(crate) scenes: Vec<SceneView>,
    /// What its checks found.
    pub(crate) checks: crate::checks::Report,
    /// The images its checks show, each under its caption.
    pub(crate) check_images: Vec<(String, Img)>,
}

/// A round as the page shows it: its section as drawn, the look recorded
/// on it and the notes taken on it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RoundView {
    pub(crate) number: u32,
    pub(crate) section: String,
    pub(crate) look: Option<crate::look::Look>,
    pub(crate) notes: Vec<Note>,
}

/// A note the owner took on a round, and its answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Note {
    pub(crate) id: Option<String>,
    pub(crate) text: String,
    pub(crate) answer: Option<String>,
}

/// The marks' colours, as the round's images draw them.
pub(crate) const ANCHOR: [u8; 4] = [255, 0, 255, 255];
pub(crate) const POINT: [u8; 4] = [0, 255, 255, 255];
pub(crate) const BOX: [u8; 4] = [255, 255, 0, 255];
/// A changed pixel in a diff.
pub(crate) const CHANGED: [u8; 4] = [255, 0, 0, 255];

const STYLE: &str = "\
body { background: #1d1f24; color: #d8dae0; font: 14px/1.45 system-ui, sans-serif; margin: 24px; }
h1, h2, h3, h4 { font-weight: 600; margin: 1.2em 0 0.4em; }
h4 { font-size: 14px; }
code, .file { font-family: ui-monospace, monospace; font-size: 13px; }
.file { color: #9aa0ac; margin-left: 0.6em; }
section.round { border-top: 1px solid #3a3d45; margin-top: 2em; }
.item, .change, .scene { margin: 0.8em 0 1.4em; }
figure { display: inline-block; margin: 0 1.2em 0.8em 0; vertical-align: top; }
figcaption { color: #9aa0ac; font-size: 12px; }
img { image-rendering: pixelated; background: repeating-conic-gradient(#2c2f36 0% 25%, #34373f 0% 50%) 0 0 / 16px 16px; display: block; }
.swatch { display: inline-block; width: 28px; height: 28px; border: 1px solid #555; vertical-align: middle; margin-right: 4px; }
.palette span.code { margin-right: 1em; }
svg.wave { display: block; width: 480px; height: 100px; background: #24262c; }
svg.wave path { stroke: #8fb4ff; stroke-width: 1; fill: none; }
.pass { color: #7fd38a; } .miss { color: #ff7b72; }
table.notes { border-collapse: collapse; } table.notes td, table.notes th { border: 1px solid #3a3d45; padding: 4px 8px; text-align: left; vertical-align: top; }
.legend span { font-weight: 600; }
";

const SCRIPT: &str = "\
function size() {
  var ratio = window.devicePixelRatio || 1;
  document.querySelectorAll('img[data-w]').forEach(function (img) {
    img.style.width = img.dataset.w / ratio + 'px';
    img.style.height = img.dataset.h / ratio + 'px';
  });
}
size();
window.addEventListener('resize', size);
document.querySelectorAll('img[data-frames]').forEach(function (img) {
  var frames = JSON.parse(img.dataset.frames);
  var durations = JSON.parse(img.dataset.durations);
  var looping = img.dataset.loop === '1';
  var at = 0;
  function show() {
    img.src = frames[at];
    if (at + 1 < frames.length) {
      setTimeout(function () { at += 1; show(); }, durations[at]);
    } else if (looping) {
      setTimeout(function () { at = 0; show(); }, durations[at]);
    }
  }
  if (frames.length > 0) { show(); }
});
";

/// `text` for HTML, in an element or a quoted attribute.
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// `path` as a URL path: each byte but a letter, a digit, `-`, `.`, `_`,
/// `~`, `@` or `/` percent-encoded, which leaves nothing for HTML to
/// escape.
pub(crate) fn url(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~@/".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// A level in dBFS, to a tenth; silence is `-∞`.
pub(crate) fn decibels(level: f64) -> String {
    if level.is_finite() {
        format!("{level:.1} dBFS")
    } else {
        "-\u{221e} dBFS".to_owned()
    }
}

/// An `img` element of `image`, its size for the script.
fn img(image: &Img, alt: &str) -> String {
    format!(
        "<img src=\"{}\" data-w=\"{}\" data-h=\"{}\" alt=\"{}\">",
        url(&image.src),
        image.size[0],
        image.size[1],
        escape(alt)
    )
}

/// A figure of `image` under `caption`.
fn figure(image: &Img, caption: &str) -> String {
    format!(
        "<figure>{}<figcaption>{}</figcaption></figure>",
        img(image, caption),
        escape(caption)
    )
}

/// The waveform as an inline SVG: a line a column from its lowest sample
/// to its highest.
pub(crate) fn waveform(columns: &[[f32; 2]]) -> String {
    let mut path = String::new();
    for (x, [low, high]) in columns.iter().enumerate() {
        let y = |sample: f32| 50.0 - f64::from(sample.clamp(-1.0, 1.0)) * 50.0;
        // A column of one level still shows as a dot a pixel tall.
        let (top, bottom) = (y(*high), y(*low).max(y(*high) + 1.0));
        let _ = write!(path, "M{x}.5 {top:.1}V{bottom:.1}");
    }
    format!(
        "<svg class=\"wave\" viewBox=\"0 0 {} 100\" preserveAspectRatio=\"none\"><path d=\"{path}\"/></svg>",
        columns.len().max(1)
    )
}

fn picture(out: &mut String, picture: &Picture) {
    let _ = write!(
        out,
        "<div class=\"picture\"><h4><code>{}</code></h4>{}{}",
        escape(&picture.id),
        figure(&picture.one, "1x"),
        figure(&picture.zoomed, &format!("{}x, marked", picture.zoom)),
    );
    for map in &picture.maps {
        out.push_str(&figure(&map.one, &format!("{}, 1x", map.what)));
        out.push_str(&figure(
            &map.zoomed,
            &format!("{}, {}x", map.what, picture.zoom),
        ));
    }
    out.push_str("</div>");
}

/// A figure playing `frames`, each for its `durations` in milliseconds,
/// looping when `looping`; nothing with no frame.
fn player(
    frames: &[&Img],
    durations: &[String],
    looping: bool,
    alt: &str,
    caption: &str,
) -> String {
    let Some(first) = frames.first() else {
        return String::new();
    };
    let srcs: Vec<String> = (frames.iter())
        .map(|img| format!("\"{}\"", url(&img.src)))
        .collect();
    format!(
        "<figure><img src=\"{}\" data-w=\"{}\" data-h=\"{}\" data-frames=\"{}\" data-durations=\"{}\" data-loop=\"{}\" alt=\"{}\"><figcaption>{}</figcaption></figure>",
        url(&first.src),
        first.size[0],
        first.size[1],
        escape(&format!("[{}]", srcs.join(","))),
        escape(&format!("[{}]", durations.join(","))),
        u8::from(looping),
        escape(alt),
        escape(caption),
    )
}

fn clip(out: &mut String, clip: &Clip) {
    let shown: Vec<&Img> = clip
        .frames
        .iter()
        .filter_map(|(_, _, img)| img.as_ref())
        .collect();
    let _ = write!(
        out,
        "<div class=\"clip\"><h4><code>{}</code> <span class=\"file\">{} frames, {}</span></h4>",
        escape(&clip.id),
        clip.frames.len(),
        if clip.looping { "looping" } else { "once" }
    );
    let durations: Vec<String> = (clip.frames.iter())
        .filter(|(_, _, img)| img.is_some())
        .map(|(_, ms, _)| ms.to_string())
        .collect();
    out.push_str(&player(
        &shown,
        &durations,
        clip.looping,
        &format!("{} playing", clip.id),
        "playing",
    ));
    out.push_str("<ol class=\"frames\">");
    for (sprite, ms, img) in &clip.frames {
        let missing = if img.is_none() {
            " (no such sprite)"
        } else {
            ""
        };
        let _ = write!(
            out,
            "<li><code>{}</code> {ms} ms{missing}</li>",
            escape(sprite)
        );
    }
    out.push_str("</ol></div>");
}

fn sound(out: &mut String, sound: &Sound) {
    let _ = write!(
        out,
        "<div class=\"sound\"><audio controls preload=\"none\" src=\"{}\"></audio>{}<p>{:.3} s; peak {}; RMS {}",
        url(&sound.src),
        waveform(&sound.columns),
        sound.seconds,
        decibels(sound.peak),
        decibels(sound.rms),
    );
    if let (Some([least, most]), Some(meets)) = (sound.expect, sound.meets()) {
        let _ = write!(
            out,
            "; <code>expect.length</code> [{least}, {most}] s: <span class=\"{}\">{}</span>",
            if meets { "pass" } else { "miss" },
            if meets { "pass" } else { "miss" },
        );
    }
    out.push_str("</p></div>");
}

/// A scene's still or loop, or why it was not shot, in round `round`.
fn scene(out: &mut String, scene: &SceneView, round: u32) {
    let when = if scene.shot_in == round {
        "shot this round".to_owned()
    } else {
        format!("shot in round {}", scene.shot_in)
    };
    let _ = write!(
        out,
        "<div class=\"scene\"><h4><code>{}</code></h4>",
        escape(&scene.name)
    );
    if let Some(error) = &scene.error {
        let _ = write!(
            out,
            "<p><span class=\"miss\">not shot</span>: {}</p>",
            escape(error)
        );
    } else if let Some(every) = scene.every {
        let ms = f64::from(every) * 1000.0 / 60.0;
        let frames: Vec<&Img> = scene.frames.iter().collect();
        out.push_str(&player(
            &frames,
            &vec![format!("{ms:.1}"); frames.len()],
            true,
            &format!("{} playing", scene.name),
            &format!("{} frames, every {every} at 60 Hz; {when}", frames.len()),
        ));
    } else if let Some(still) = scene.frames.first() {
        out.push_str(&figure(still, &when));
    }
    out.push_str("</div>");
}

fn item(out: &mut String, item: &Item) {
    let _ = write!(
        out,
        "<div class=\"item\"><h4><code>{}</code>",
        escape(&item.key)
    );
    if let Some(file) = &item.file {
        let _ = write!(out, "<span class=\"file\">{}</span>", escape(file));
    }
    out.push_str("</h4>");
    for one in &item.pictures {
        picture(out, one);
    }
    for one in &item.clips {
        clip(out, one);
    }
    if let Some(one) = &item.sound {
        sound(out, one);
    }
    out.push_str("</div>");
}

fn change(out: &mut String, change: &Change) {
    let _ = write!(
        out,
        "<div class=\"change\"><h4><span class=\"file\">{}</span></h4>",
        escape(&change.file)
    );
    let side = |out: &mut String, link: Option<&String>, what: &str| match link {
        Some(src) => {
            let _ = write!(
                out,
                "<p>{what}: <a href=\"{}\">{}</a></p>",
                url(src),
                escape(src)
            );
        }
        None => {
            let _ = write!(out, "<p>{what}: none</p>");
        }
    };
    match &change.shown {
        Shown::Image {
            before,
            after,
            diff,
        } => {
            for (image, caption) in [
                (before, "before, 1x"),
                (after, "after, 1x"),
                (diff, "changed pixels"),
            ] {
                match image {
                    Some(image) => out.push_str(&figure(image, caption)),
                    None => {
                        let _ = write!(
                            out,
                            "<figure><figcaption>{caption}: none</figcaption></figure>"
                        );
                    }
                }
            }
        }
        Shown::Sound { before, after } => {
            for (src, what) in [(before, "before"), (after, "after")] {
                match src {
                    Some(src) => {
                        let _ = write!(
                            out,
                            "<figure><audio controls preload=\"none\" src=\"{}\"></audio><figcaption>{what}</figcaption></figure>",
                            url(src)
                        );
                    }
                    None => {
                        let _ = write!(
                            out,
                            "<figure><figcaption>{what}: none</figcaption></figure>"
                        );
                    }
                }
            }
        }
        Shown::Other { before, after } => {
            side(out, before.as_ref(), "before");
            side(out, after.as_ref(), "after");
        }
    }
    out.push_str("</div>");
}

/// A round's section: each family's palette, notes and items, then what
/// changed.
pub(crate) fn section(round: u32, families: &[FamilyView]) -> String {
    let mut out = format!("<h2>Round {round}</h2>");
    for family in families {
        let _ = write!(out, "<h3>{}</h3>", escape(&family.name));
        if !family.palette.is_empty() {
            out.push_str("<p class=\"palette\">");
            for colour in &family.palette {
                let colour = escape(colour);
                let _ = write!(
                    out,
                    "<span class=\"swatch\" style=\"background: {colour}\"></span><code>{colour}</code> "
                );
            }
            out.push_str("</p>");
        }
        if !family.notes.is_empty() {
            let _ = write!(out, "<p class=\"brief\">{}</p>", escape(&family.notes));
        }
        checks(&mut out, &family.checks, &family.check_images);
        for one in &family.items {
            item(&mut out, one);
        }
        if !family.scenes.is_empty() {
            out.push_str("<h3>Scenes</h3><p class=\"file\">A scene is shot again when what it is shot from changes, not for a code change alone: delete its shot in the newest round to take it again.</p>");
            for one in &family.scenes {
                scene(&mut out, one, round);
            }
        }
        if let Some(since) = &family.since {
            if family.changes.is_empty() {
                let _ = write!(out, "<p>No file changed since {}.</p>", escape(since));
            } else {
                let _ = write!(out, "<h3>Changed since {}</h3>", escape(since));
                for one in &family.changes {
                    change(&mut out, one);
                }
            }
        }
    }
    out
}

/// A family's Checks table: each check that ran with its items passed and
/// missed, then each miss, then the images the checks show.
fn checks(out: &mut String, report: &crate::checks::Report, images: &[(String, Img)]) {
    if report.counts.is_empty() {
        return;
    }
    out.push_str(
        "<h4>Checks</h4><table class=\"notes\"><tr><th>Check</th><th>Passed</th><th>Missed</th></tr>",
    );
    for (name, passed, missed) in &report.counts {
        let class = if *missed > 0 { "miss" } else { "pass" };
        let _ = write!(
            out,
            "<tr><td><code>{}</code></td><td>{passed}</td><td class=\"{class}\">{missed}</td></tr>",
            escape(name)
        );
    }
    out.push_str("</table>");
    if !report.misses.is_empty() {
        out.push_str("<ul class=\"misses\">");
        for miss in &report.misses {
            let _ = write!(out, "<li class=\"miss\"><code>{}</code></li>", escape(miss));
        }
        out.push_str("</ul>");
    }
    if !images.is_empty() {
        out.push_str("<div>");
        for (caption, image) in images {
            out.push_str(&figure(image, caption));
        }
        out.push_str("</div>");
    }
}

/// The notes table of a round: `| ID | Note | Answer |`.
pub(crate) fn notes_table(notes: &[Note]) -> String {
    let mut out = String::from(
        "<h3>Notes</h3><table class=\"notes\"><tr><th>ID</th><th>Note</th><th>Answer</th></tr>",
    );
    for note in notes {
        let _ = write!(
            out,
            "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
            escape(note.id.as_deref().unwrap_or("")),
            escape(&note.text),
            escape(note.answer.as_deref().unwrap_or(""))
        );
    }
    out.push_str("</table>");
    out
}

/// The look recorded on a round: `| ID | Reads as | Miss |`, under the
/// stamp of the files it judged.
pub(crate) fn look_table(look: &crate::look::Look) -> String {
    let mut out = format!(
        "<h3>Look</h3><p class=\"file\">A look with no other context, at the files of stamp {}.</p><table class=\"notes\"><tr><th>ID</th><th>Reads as</th><th>Miss</th></tr>",
        escape(look.stamp.get(..12).unwrap_or(&look.stamp))
    );
    for item in &look.items {
        let _ = write!(
            out,
            "<tr><td><code>{}</code></td><td>{}</td><td class=\"miss\">{}</td></tr>",
            escape(&item.id),
            escape(&item.reads),
            escape(item.miss.as_deref().unwrap_or(""))
        );
    }
    out.push_str("</table>");
    out
}

/// The page: its title, the marks' legend, then each round's section as
/// it was drawn, newest first, with the look recorded on it and the notes
/// taken on it.
pub(crate) fn page(title: &str, rounds: &[RoundView]) -> String {
    let mut out = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n<h1>{}</h1>\n",
        escape(title),
        escape(title)
    );
    let colour = |rgba: [u8; 4]| format!("#{:02x}{:02x}{:02x}", rgba[0], rgba[1], rgba[2]);
    let _ = writeln!(
        out,
        "<p class=\"legend\">Marks on each zoomed image: <span style=\"color: {}\">anchor</span>, <span style=\"color: {}\">points</span>, <span style=\"color: {}\">boxes</span>; changed pixels in <span style=\"color: {}\">red</span>. 1x is one image pixel a device pixel.</p>",
        colour(ANCHOR),
        colour(POINT),
        colour(BOX),
        colour(CHANGED)
    );
    let mut rounds: Vec<&RoundView> = rounds.iter().collect();
    rounds.sort_by_key(|round| std::cmp::Reverse(round.number));
    for round in rounds {
        let _ = write!(
            out,
            "<section class=\"round\" id=\"round-{}\">{}",
            round.number, round.section
        );
        if let Some(look) = &round.look {
            out.push_str(&look_table(look));
        }
        if !round.notes.is_empty() {
            out.push_str(&notes_table(&round.notes));
        }
        out.push_str("</section>\n");
    }
    let _ = write!(out, "<script>\n{SCRIPT}</script>\n</body>\n</html>\n");
    out
}

#[cfg(test)]
#[path = "tests/review_page.rs"]
mod tests;
