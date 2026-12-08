use super::*;

#[test]
fn review_page_escapes_text_and_attributes() {
    assert_eq!(
        escape(r#"<a href="x">Tom & Jerry's</a>"#),
        "&lt;a href=&quot;x&quot;&gt;Tom &amp; Jerry&#39;s&lt;/a&gt;"
    );
}

#[test]
fn review_page_percent_encodes_each_path_it_links() {
    assert_eq!(
        url("round-1/files/a b#c?d%e&f\"g'h+i\u{e9}~_@8x.png"),
        "round-1/files/a%20b%23c%3Fd%25e%26f%22g%27h%2Bi%C3%A9~_@8x.png"
    );
    let image = Img {
        src: "round-1/images/odd #1.png".to_owned(),
        size: [4, 4],
    };
    assert_eq!(
        figure(&image, "1x"),
        "<figure><img src=\"round-1/images/odd%20%231.png\" data-w=\"4\" data-h=\"4\" alt=\"1x\"><figcaption>1x</figcaption></figure>"
    );
    let mut out = String::new();
    change(
        &mut out,
        &Change {
            file: "data/a&b.txt".to_owned(),
            shown: Shown::Other {
                before: None,
                after: Some("round-2/files/data/a&b.txt".to_owned()),
            },
        },
    );
    assert!(out.contains(
        "<p>after: <a href=\"round-2/files/data/a%26b.txt\">round-2/files/data/a&amp;b.txt</a></p>"
    ));
}

#[test]
fn review_page_draws_a_waveform_a_line_a_column() {
    let svg = waveform(&[[-1.0, 1.0], [0.0, 0.0], [-0.5, 0.25]]);
    assert_eq!(
        svg,
        "<svg class=\"wave\" viewBox=\"0 0 3 100\" preserveAspectRatio=\"none\"><path d=\"M0.5 0.0V100.0M1.5 50.0V51.0M2.5 37.5V75.0\"/></svg>"
    );
}

#[test]
fn review_page_writes_decibels_and_the_notes_table() {
    assert_eq!(decibels(-6.0206), "-6.0 dBFS");
    assert_eq!(decibels(f64::NEG_INFINITY), "-\u{221e} dBFS");
    let table = notes_table(&[
        Note {
            id: Some("sprites.crate".to_owned()),
            text: "Too <b>flat</b>.".to_owned(),
            answer: None,
        },
        Note {
            id: None,
            text: "Reads fast.".to_owned(),
            answer: Some("Slowed.".to_owned()),
        },
    ]);
    assert_eq!(
        table,
        "<h3>Notes</h3><table class=\"notes\"><tr><th>ID</th><th>Note</th><th>Answer</th></tr><tr><td>sprites.crate</td><td>Too &lt;b&gt;flat&lt;/b&gt;.</td><td></td></tr><tr><td></td><td>Reads fast.</td><td>Slowed.</td></tr></table>"
    );
}

#[test]
fn review_page_shows_rounds_newest_first_with_their_notes() {
    let note = Note {
        id: None,
        text: "Darker.".to_owned(),
        answer: None,
    };
    let round = |number: u32, notes: Vec<Note>| RoundView {
        number,
        section: format!("<h2>Round {number}</h2>"),
        look: None,
        notes,
    };
    let page = page(
        "Review: crate",
        &[round(1, vec![note]), round(2, Vec::new())],
    );
    assert!(page.starts_with("<!DOCTYPE html>\n"));
    assert!(page.contains("<title>Review: crate</title>"));
    let two = page
        .find("<section class=\"round\" id=\"round-2\"><h2>Round 2</h2></section>")
        .unwrap();
    let one = page
        .find("<section class=\"round\" id=\"round-1\"><h2>Round 1</h2><h3>Notes</h3>")
        .unwrap();
    assert!(two < one);
    assert!(page.contains("devicePixelRatio"));
    assert!(!page.contains("http"));
}

#[test]
fn review_page_shows_the_checks_images_after_their_misses() {
    let report = crate::checks::Report {
        counts: vec![("overlay".to_owned(), 0, 1)],
        misses: vec!["overlay sprites.edge: it lifts red 14 to 59".to_owned()],
        images: Vec::new(),
    };
    let image = |name: &str| Img {
        src: format!("round-1/images/checks/fx/{name}"),
        size: [8, 4],
    };
    let mut out = String::new();
    checks(
        &mut out,
        &report,
        &[
            ("overlay edge, in linear light".to_owned(), image("a.png")),
            ("overlay edge, in sRGB".to_owned(), image("b.png")),
        ],
    );
    let misses = out.find("<ul class=\"misses\">").unwrap();
    let images = out.find("</ul><div><figure>").unwrap();
    assert!(misses < images);
    assert!(out.ends_with("<figcaption>overlay edge, in sRGB</figcaption></figure></div>"));
}

#[test]
fn review_page_shows_a_rounds_look_after_its_section_before_its_notes() {
    let look = crate::look::Look {
        stamp: "0123456789abcdef".to_owned(),
        items: vec![
            crate::look::Reading {
                id: "sprites.crate".to_owned(),
                reads: "a <red> square".to_owned(),
                miss: Some("no planks".to_owned()),
            },
            crate::look::Reading {
                id: "sounds.beep".to_owned(),
                reads: "a beep".to_owned(),
                miss: None,
            },
        ],
    };
    assert_eq!(
        look_table(&look),
        "<h3>Look</h3><p class=\"file\">A look with no other context, at the files of stamp 0123456789ab.</p><table class=\"notes\"><tr><th>ID</th><th>Reads as</th><th>Miss</th></tr><tr><td><code>sprites.crate</code></td><td>a &lt;red&gt; square</td><td class=\"miss\">no planks</td></tr><tr><td><code>sounds.beep</code></td><td>a beep</td><td class=\"miss\"></td></tr></table>"
    );
    let page = page(
        "Review: crate",
        &[RoundView {
            number: 1,
            section: "<h2>Round 1</h2>".to_owned(),
            look: Some(look),
            notes: vec![Note {
                id: None,
                text: "Darker.".to_owned(),
                answer: None,
            }],
        }],
    );
    assert!(page.contains("<section class=\"round\" id=\"round-1\"><h2>Round 1</h2><h3>Look</h3>"));
    assert!(page.find("<h3>Look</h3>").unwrap() < page.find("<h3>Notes</h3>").unwrap());
}
