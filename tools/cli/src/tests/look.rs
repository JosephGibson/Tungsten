use std::path::PathBuf;

use serde_json::json;

use super::*;
use crate::generate::tests::Fixture;

/// Writes `json` as `<name>.json` beside the game, and returns its path.
fn answer(f: &Fixture, name: &str, json: &Value) -> PathBuf {
    let path = f.root.join(format!("{name}.json"));
    std::fs::write(&path, json.to_string()).unwrap();
    path
}

#[test]
fn a_look_answer_reads_its_round_stamp_and_each_item_once() {
    let f = Fixture::new("{}");
    let read = read_answer(&answer(
        &f,
        "answer",
        &json!({ "round": 2, "stamp": "ab", "items": [
            { "id": "sprites.crate", "reads": "a wooden crate" },
            { "id": "sprites.rock", "reads": "a grey blob", "miss": "a blob, not the brief's rock" },
            { "id": "sprites.keg", "reads": "a keg", "miss": " " }
        ] }),
    ))
    .unwrap();
    let reading = |id: &str, reads: &str, miss: Option<&str>| Reading {
        id: id.to_owned(),
        reads: reads.to_owned(),
        miss: miss.map(str::to_owned),
    };
    assert_eq!(
        read,
        Answer {
            round: 2,
            look: Look {
                stamp: "ab".to_owned(),
                items: vec![
                    reading("sprites.crate", "a wooden crate", None),
                    reading(
                        "sprites.rock",
                        "a grey blob",
                        Some("a blob, not the brief's rock")
                    ),
                    reading("sprites.keg", "a keg", None),
                ],
            },
        }
    );
    // As the record keeps it: a miss only where there is one.
    assert_eq!(
        read.look.json(),
        json!({ "stamp": "ab", "items": [
            { "id": "sprites.crate", "reads": "a wooden crate" },
            { "id": "sprites.rock", "reads": "a grey blob", "miss": "a blob, not the brief's rock" },
            { "id": "sprites.keg", "reads": "a keg" }
        ] })
    );
    assert_eq!(
        Look::from_json(&read.look.json(), "look").unwrap(),
        read.look
    );
    let entries = BTreeSet::from(["sprites.crate".to_owned(), "sprites.rock".to_owned()]);
    assert_eq!(read.look.counts(&entries), (2, 1));

    for (json, error) in [
        (
            json!([]),
            "must be an object: { \"round\", \"stamp\", \"items\" }",
        ),
        (
            json!({ "round": 0, "stamp": "ab", "items": [] }),
            "`round` must be the round look.md names",
        ),
        (
            json!({ "round": 1, "items": [] }),
            "`stamp` must be the stamp look.md names",
        ),
        (
            json!({ "round": 1, "stamp": "ab" }),
            "`items` must be an array of { \"id\", \"reads\", \"miss\"? }",
        ),
        (
            json!({ "round": 1, "stamp": "ab", "items": [], "verdict": "fine" }),
            "unknown field `verdict`: round, stamp, items",
        ),
        (
            json!({ "round": 1, "stamp": "ab", "items": [{ "id": "a", "reads": "x", "why": "y" }] }),
            "items[0]: unknown field `why`: id, reads and miss",
        ),
        (
            json!({ "round": 1, "stamp": "ab", "items": [{ "reads": "x" }] }),
            "items[0] needs an `id`",
        ),
        (
            json!({ "round": 1, "stamp": "ab", "items": [{ "id": "a" }] }),
            "items[0] needs what `a` reads as",
        ),
        (
            json!({ "round": 1, "stamp": "ab", "items": [{ "id": "a", "reads": 3 }] }),
            "items[0].reads must be a string",
        ),
        (
            json!({ "round": 1, "stamp": "ab", "items": [
                { "id": "a", "reads": "x" }, { "id": "a", "reads": "y" }
            ] }),
            "`a` is answered twice",
        ),
    ] {
        let path = answer(&f, "refused", &json);
        assert_eq!(
            format!("{:#}", read_answer(&path).unwrap_err()),
            format!("--look '{}': {error}", path.display())
        );
    }
}

#[test]
fn a_looks_stamp_takes_every_file_but_look_md_by_path_and_bytes() {
    let f = Fixture::new("{}");
    let dir = f.root.join("round-1");
    std::fs::create_dir_all(dir.join("images")).unwrap();
    std::fs::write(dir.join("images/a.png"), b"a").unwrap();
    std::fs::write(dir.join("round.html"), b"<h2>").unwrap();
    let first = stamp(&dir).unwrap();
    assert_eq!(first.len(), 64);
    std::fs::write(dir.join(BRIEF), b"anything").unwrap();
    assert_eq!(stamp(&dir).unwrap(), first);
    // A file's bytes, its path, a file added: each moves it.
    std::fs::write(dir.join("images/a.png"), b"b").unwrap();
    assert_ne!(stamp(&dir).unwrap(), first);
    std::fs::write(dir.join("images/a.png"), b"a").unwrap();
    assert_eq!(stamp(&dir).unwrap(), first);
    std::fs::rename(dir.join("images/a.png"), dir.join("images/b.png")).unwrap();
    assert_ne!(stamp(&dir).unwrap(), first);
    std::fs::rename(dir.join("images/b.png"), dir.join("images/a.png")).unwrap();
    // What a file manager leaves in a folder it shows does not.
    std::fs::write(dir.join(".directory"), b"[Dolphin]").unwrap();
    std::fs::write(dir.join("images/.DS_Store"), b"x").unwrap();
    std::fs::write(dir.join("images/Thumbs.db"), b"x").unwrap();
    std::fs::write(dir.join("Desktop.ini"), b"x").unwrap();
    assert_eq!(stamp(&dir).unwrap(), first);
    std::fs::write(dir.join("answer.json"), b"{}").unwrap();
    assert_ne!(stamp(&dir).unwrap(), first);
}

#[test]
fn a_looks_brief_fences_its_code_and_quotes_its_command() {
    assert_eq!(code("{\"size\":[4,4]}"), "`{\"size\":[4,4]}`");
    assert_eq!(code("faces `left`"), "`` faces `left` ``");
    assert_eq!(code("a``b"), "```a``b```");
    assert_eq!(code(""), "``");
    assert_eq!(shell_word("target/reviews+1"), "target/reviews+1");
    assert_eq!(shell_word("my reviews/hero"), "'my reviews/hero'");
    assert_eq!(shell_word("it's"), "'it'\\''s'");
    assert_eq!(shell_word(""), "''");
}
