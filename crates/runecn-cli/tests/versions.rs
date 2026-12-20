//! Apps on another Rune commit than ours, and older versions of runecn.

mod common;

use common::{App, Registry, repo, run};

const THEME: &str = "src/ui/theme.rs";
const RADIUS: &str = "self.radius * 0.6";
const NEWER: &str = "self.radius * 0.5";

/// The Rune commit this repository is pinned to.
fn tested_on() -> String {
    let toml = std::fs::read_to_string(repo().join("Cargo.toml")).unwrap();
    let rest = toml.split("rev = \"").nth(1).unwrap();
    rest.split('"').next().unwrap().to_owned()
}

#[test]
fn a_failed_check_offers_both_ways_out() {
    let registry = Registry::new();
    let fail = |app: &App, args| {
        let mut command = app.command(".", args);
        command.arg("--registry").arg(registry.path());
        run(command.env("CARGO", "false"))
    };
    let app = App::new();
    let out = fail(&app, &["add", "button", "kbd"]);
    assert!(!out.ok);
    let sync = format!("rune pins sync --rev {}", tested_on());
    assert!(out.text.contains(&sync), "{}", out.text);
    assert!(
        out.text.contains("runecn add button kbd --at"),
        "{}",
        out.text
    );

    // On the commit we tested, neither would help.
    let app = App::new();
    app.edit("Cargo.toml", "4dcea31", &tested_on());
    let out = fail(&app, &["add", "button"]);
    assert!(
        !out.ok && !out.text.contains("rune pins sync"),
        "{}",
        out.text
    );
}

#[test]
fn says_when_the_app_is_on_another_rune_commit() {
    let (registry, app) = (Registry::new(), App::new());
    let out = app.run(&registry, &["add", "button"]);
    assert!(
        out.ok && out.text.contains("uses Rune 4dcea31"),
        "{}",
        out.text
    );

    // Following a branch, only Cargo.lock has the commit.
    let app = App::new();
    app.edit("Cargo.toml", "rev = \"4dcea31\"", "branch = \"dev\"");
    app.write(
        "Cargo.lock",
        "version = 4\n\n[[package]]\nname = \"rune\"\nversion = \"0.0.1\"\nsource = \"git+https://github.com/anomalyco/rune?branch=dev#cf16c6a1109477a8efe848cc8884134ba3d01334\"\n",
    );
    let out = app.run(&registry, &["add", "button"]);
    assert!(
        out.ok && out.text.contains("uses Rune cf16c6a"),
        "{}",
        out.text
    );

    let app = App::new();
    app.edit("Cargo.toml", "4dcea31", &tested_on());
    let out = app.run(&registry, &["add", "button"]);
    assert!(out.ok && !out.text.contains("uses Rune"), "{}", out.text);
}

#[test]
fn at_takes_a_component_from_an_older_commit() {
    let (registry, app) = (Registry::new(), App::new());
    let first = registry.commit();
    registry.edit("theme.rs", RADIUS, NEWER);
    registry.commit();
    let out = app.run(&registry, &["add", "button", "--at", &first[..10]]);
    assert!(out.ok, "{}", out.text);
    assert!(app.read(THEME).contains(RADIUS));
    assert!(
        app.read("runecn.toml")
            .contains(&format!("theme = \"{first}\""))
    );

    assert!(app.run(&registry, &["update"]).ok);
    assert!(app.read(THEME).contains(NEWER));
}

/// A commit outside the main history, which the cached copy never has: one from a pull request, say.
#[test]
fn at_fetches_what_the_cached_copy_does_not_have() {
    let (registry, app, cache) = (Registry::new(), App::new(), tempfile::tempdir().unwrap());
    let main = registry.git(&["branch", "--show-current"]);
    registry.git(&["switch", "-q", "-c", "other"]);
    registry.edit("theme.rs", RADIUS, NEWER);
    registry.commit();
    registry.git(&["switch", "-q", &main]);
    let url = format!("file://{}", registry.path().display());
    let mut add = app.command(".", &["add", "button", "--at", "other", "--registry", &url]);
    let out = run(add.env("XDG_CACHE_HOME", cache.path()));
    assert!(out.ok, "{}", out.text);
    assert!(app.read(THEME).contains(NEWER));
}
