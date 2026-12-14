use serde_json::json;

use super::*;

/// A Cargo graph holding the packages `(name, manifest_path)`.
fn graph(packages: &[(&str, &str)]) -> Value {
    let packages: Vec<Value> = packages
        .iter()
        .map(|(name, path)| json!({ "name": name, "manifest_path": path }))
        .collect();
    json!({ "packages": packages })
}

#[test]
fn a_path_pin_is_the_repository_itself() {
    let metadata = graph(&[
        ("my_game", "/home/me/my_game/Cargo.toml"),
        ("tungsten", "/home/me/Tungsten/crates/tungsten/Cargo.toml"),
        (
            "tungsten-core",
            "/home/me/Tungsten/crates/tungsten-core/Cargo.toml",
        ),
    ]);
    assert_eq!(root(&metadata).unwrap(), PathBuf::from("/home/me/Tungsten"));
}

#[test]
fn a_git_pin_is_cargos_checkout_at_the_locked_revision() {
    let checkout = "/home/me/.cargo/git/checkouts/tungsten-0123456789abcdef/fedcba9";
    let metadata = graph(&[
        (
            "tungsten",
            &format!("{checkout}/crates/tungsten/Cargo.toml"),
        ),
        (
            "tungsten-kit",
            &format!("{checkout}/crates/tungsten-kit/Cargo.toml"),
        ),
    ]);
    assert_eq!(root(&metadata).unwrap(), PathBuf::from(checkout));
}

#[test]
fn a_graph_with_no_engine_is_refused() {
    let metadata = graph(&[("my_game", "/home/me/my_game/Cargo.toml")]);
    assert_eq!(
        root(&metadata).unwrap_err().to_string(),
        "the game does not depend on the engine (no `tungsten` package in its Cargo graph)"
    );
}

#[test]
fn a_tungsten_package_outside_an_engine_repository_is_refused() {
    let metadata = graph(&[("tungsten", "/home/me/vendor/tungsten/Cargo.toml")]);
    assert_eq!(
        root(&metadata).unwrap_err().to_string(),
        "the game's `tungsten` package is at '/home/me/vendor/tungsten/Cargo.toml', which is no engine repository's crates/tungsten/Cargo.toml"
    );
}

#[test]
fn a_second_tungsten_package_beside_the_engine_is_refused() {
    let metadata = graph(&[
        ("tungsten", "/repo/crates/tungsten/Cargo.toml"),
        ("tungsten", "/vendor/tungsten/Cargo.toml"),
    ]);
    assert_eq!(
        root(&metadata).unwrap_err().to_string(),
        "the game's `tungsten` package is at '/vendor/tungsten/Cargo.toml', which is no engine repository's crates/tungsten/Cargo.toml"
    );
}

#[test]
fn two_engines_are_named() {
    let metadata = graph(&[
        ("tungsten", "/a/crates/tungsten/Cargo.toml"),
        ("tungsten", "/b/crates/tungsten/Cargo.toml"),
    ]);
    assert_eq!(
        root(&metadata).unwrap_err().to_string(),
        "the game's Cargo graph holds the engine at '/a' and '/b'"
    );
}
