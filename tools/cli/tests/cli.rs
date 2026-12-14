//! The `tungsten` binary end to end.

use std::path::Path;
use std::process::Command;

fn tungsten() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tungsten"))
}

#[test]
fn help_prints_the_usage_and_exits_0() {
    let output = tungsten().arg("--help").output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.starts_with("Usage: tungsten <command>\n"),
        "{stdout}"
    );
    assert!(stdout.ends_with("RUST_LOG=info shows them.\n"), "{stdout}");
    assert!(output.stderr.is_empty());
}

#[test]
fn version_prints_the_workspace_version() {
    let output = tungsten().arg("-V").output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("tungsten {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn an_unknown_command_prints_the_usage_to_stderr_and_exits_2() {
    let output = tungsten().arg("frobnicate").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("tungsten: unknown command `frobnicate`\n\nCommands:\n  new <path>"),
        "{stderr}"
    );
    assert!(
        stderr.ends_with("`tungsten --help` prints every command's options.\n"),
        "{stderr}"
    );
    assert!(
        !stderr.contains("Options of"),
        "the commands alone: {stderr}"
    );
}

#[test]
fn new_makes_a_game_once() {
    let root = std::env::temp_dir().join(format!("tungsten_cli_new_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let game = root.join("my-game");
    let output = tungsten().arg("new").arg(&game).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "tungsten.json",
        "input.json",
        "assets/manifest.json",
        "src/main.rs",
        ".gitignore",
    ] {
        assert!(game.join(file).is_file(), "{file}");
    }
    let again = tungsten().arg("new").arg(&game).output().unwrap();
    assert_eq!(again.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&again.stderr).contains("exists"));
    let refused = tungsten()
        .arg("new")
        .arg(root.join("Bad"))
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(1));
    assert!(!root.join("Bad").exists());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn new_adds_a_part_to_the_game_here() {
    let lone = tungsten().args(["new", "enemy"]).output().unwrap();
    assert_eq!(lone.status.code(), Some(2));
    let stderr = String::from_utf8(lone.stderr).unwrap();
    assert!(
        stderr.starts_with("tungsten: `new enemy` needs a name: "),
        "{stderr}"
    );
    assert!(
        stderr.contains("`tungsten new ./enemy` makes a game in the folder enemy"),
        "{stderr}"
    );
    assert!(stderr.contains("\n    new enemy <name>\n"), "{stderr}");

    let root = std::env::temp_dir().join(format!("tungsten_cli_part_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    // Outside a game nothing is written, not even the asset verbs' lock.
    let outside = tungsten()
        .args(["new", "feature", "beacon"])
        .current_dir(&root)
        .output()
        .unwrap();
    assert_eq!(outside.status.code(), Some(1));
    let stderr = String::from_utf8(outside.stderr).unwrap();
    assert!(
        stderr.starts_with("tungsten new: no tungsten.json here: "),
        "{stderr}"
    );
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 0);
    // A feature needs no build: in a new game it is written whole.
    let game = root.join("my-game");
    let made = tungsten().arg("new").arg(&game).output().unwrap();
    assert_eq!(made.status.code(), Some(0), "{made:?}");
    let feature = tungsten()
        .args(["new", "feature", "beacon"])
        .current_dir(&game)
        .output()
        .unwrap();
    assert_eq!(feature.status.code(), Some(0), "{feature:?}");
    let stdout = String::from_utf8(feature.stdout).unwrap();
    assert!(
        stdout.starts_with("tungsten new feature beacon:\n  made   src/features/beacon/mod.rs\n"),
        "{stdout}"
    );
    assert!(
        stdout.ends_with("Next: cargo test --test game beacon\n"),
        "{stdout}"
    );
    assert!(game.join("tests/game/beacon.rs").is_file());
    let again = tungsten()
        .args(["new", "feature", "beacon"])
        .current_dir(&game)
        .output()
        .unwrap();
    assert_eq!(again.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&again.stderr).ends_with("; nothing written\n"));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn engine_prints_the_engines_root() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    // Example 01 is a game in the workspace, so its engine is this repository.
    let engine = tungsten()
        .arg("engine")
        .current_dir(repository.join("examples/01_platformer"))
        .output()
        .unwrap();
    assert_eq!(engine.status.code(), Some(0), "{engine:?}");
    let stdout = String::from_utf8(engine.stdout).unwrap();
    assert_eq!(Path::new(stdout.trim_end()), repository);
    assert!(
        Path::new(stdout.trim_end())
            .join("docs/getting-started.md")
            .is_file()
    );
    // An empty folder is no game.
    let root = std::env::temp_dir().join(format!("tungsten_cli_engine_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let outside = tungsten()
        .arg("engine")
        .current_dir(&root)
        .output()
        .unwrap();
    assert_eq!(outside.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(outside.stderr).unwrap(),
        "tungsten engine: no tungsten.json here: run `tungsten engine` in the game's folder\n"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn run_without_its_script_and_a_misplaced_option_exit_2() {
    let output = tungsten().arg("run").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("tungsten: `run` needs --script <file>\n\n  run         Run the game"),
        "{stderr}"
    );
    assert!(
        stderr.contains("Options of run:\n  --script <file>"),
        "{stderr}"
    );
    assert!(
        !stderr.contains("Verbs of level"),
        "run's own usage: {stderr}"
    );
    let output = tungsten().args(["check", "--json"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("tungsten: `--json` is an option of `describe`, not of `check`"),
        "{stderr}"
    );
}

#[test]
fn a_bad_script_exits_1_with_its_field_path_before_any_build() {
    let dir = std::env::temp_dir().join(format!("tungsten_cli_bad_script_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // A game folder, so only the script can stop the run before cargo.
    std::fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"never-built\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("bad.json"),
        r#"{ "version": 1, "frames": 5, "steps": [{ "frame": 1, "captur": "a.png" }] }"#,
    )
    .unwrap();
    let output = tungsten()
        .args(["run", "--script", "bad.json"])
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("tungsten run: invalid script '"),
        "{stderr}"
    );
    assert!(stderr.contains("steps[0].captur"), "{stderr}");
    assert!(!dir.join("target").exists(), "nothing was built");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn render_without_its_output_exits_2() {
    let output = tungsten()
        .args(["render", "--sheet", "goblin"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("tungsten: `render` needs -o <path>\n\n  render      Render the game"),
        "{stderr}"
    );
    assert!(stderr.contains("  -o <path>         The PNG"), "{stderr}");
}

#[test]
fn schema_prints_each_format() {
    for (name, title) in [
        ("ui_screen", "Tungsten UI screen"),
        ("ui_theme", "Tungsten UI theme"),
    ] {
        let output = tungsten().args(["schema", name]).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{name}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.contains(&format!("\"title\": \"{title}\"")),
            "{stdout}"
        );
        assert!(stdout.contains("draft/2020-12"), "{name}");
    }
}

#[test]
fn schema_writes_its_file() {
    let dir = std::env::temp_dir().join(format!("tungsten-schema-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("screen.schema.json");
    let output = tungsten()
        .args(["schema", "ui_screen", "-o"])
        .arg(&out)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty(), "the file, not stdout");
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(text.starts_with('{') && text.ends_with("}\n"), "{text}");
    assert!(text.contains("\"root_node\""));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_unknown_schema_exits_2_naming_each_format() {
    let output = tungsten().args(["schema", "prefab"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with(
            "tungsten: unknown schema `prefab`: ui_screen, ui_theme, room, tileset, batch, script or family\n"
        ),
        "{stderr}"
    );
}

#[test]
fn a_level_mistake_prints_a_few_lines_and_level_help_prints_its_own() {
    let output = tungsten().args(["level", "bogus"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("tungsten: unknown level verb `bogus`: new, apply, query, map,"),
        "{stderr}"
    );
    assert!(stderr.lines().count() < 30, "{}", stderr.lines().count());
    let output = tungsten()
        .args(["level", "apply", "cave"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with(
            "tungsten: `level apply` needs <room> <batch>, <room> --undo or <room> --redo\n\n  apply <room> <batch>\n"
        ),
        "{stderr}"
    );
    assert!(stderr.lines().count() < 15, "{stderr}");
    for (args, start) in [
        (
            &["level", "--help"][..],
            "Usage: tungsten level <verb> [arguments]\n",
        ),
        (
            &["level", "apply", "--help"],
            "tungsten level apply:\n  apply <room> <batch>\n",
        ),
    ] {
        let output = tungsten().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{args:?}");
        assert!(output.stderr.is_empty());
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.starts_with(start), "{stdout}");
        assert!(stdout.contains("Batch commands, each an object with one verb"));
    }
}

#[test]
fn a_closed_pipe_ends_the_command_without_a_panic() {
    // A pipe whose reader is gone before the command writes.
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let output = tungsten()
        .arg("--help")
        .stdout(writer)
        .stderr(std::process::Stdio::piped())
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.is_empty(), "no panic message: {stderr}");
    assert_eq!(output.status.code(), Some(141));
}
