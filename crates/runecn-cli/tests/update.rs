//! Newer components reaching an app whose copies may have been edited.

mod common;

use common::{App, Registry};

/// The theme's `--radius-sm`, which these tests change on either side.
const RADIUS: &str = "self.radius * 0.6";
const OURS: &str = "self.radius * 0.5";
const YOURS: &str = "self.radius * 0.7";
/// A line far away from it.
const RING: &str = "pub const RING_WIDTH: f32 = 3.0;";
const NEW_RING: &str = "pub const RING_WIDTH: f32 = 4.0;";

const THEME: &str = "src/ui/theme.rs";
const BUTTON: &str = "src/ui/button.rs";

fn app_with(registry: &Registry, components: &[&str]) -> App {
    let app = App::new();
    let out = app.run(registry, &[&["add"], components].concat());
    assert!(out.ok, "{}", out.text);
    app
}

#[test]
fn adding_a_component_merges_the_newer_theme_into_an_edited_one() {
    let registry = Registry::new();
    let first = registry.commit();
    let app = app_with(&registry, &["button"]);
    app.edit(THEME, RADIUS, YOURS);
    registry.edit("theme.rs", RING, NEW_RING);
    registry.edit("button.rs", "pad: 10.0", "pad: 11.0");
    let second = registry.commit();
    let button = app.read(BUTTON);

    let out = app.run(&registry, &["add", "badge"]);
    assert!(out.ok, "{}", out.text);
    let theme = app.read(THEME);
    assert!(theme.contains(YOURS), "the user's edit is gone");
    assert!(theme.contains(NEW_RING), "the newer theme didn't arrive");
    assert!(app.read("src/ui/mod.rs").contains("pub mod badge;"));

    // Button wasn't asked for, so it stays as it was, and the user hears that it is behind.
    assert!(app.read(BUTTON) == button);
    assert!(out.text.contains("runecn update button"), "{}", out.text);
    let record = app.read("runecn.toml");
    assert!(record.contains(&format!("button = \"{first}\"")));
    assert!(record.contains(&format!("theme = \"{second}\"")));
}

#[test]
fn a_conflict_stops_with_nothing_written_until_it_is_settled() {
    let registry = Registry::new();
    let app = app_with(&registry, &["button"]);
    app.edit(THEME, RADIUS, YOURS);
    registry.edit("theme.rs", RADIUS, OURS);
    registry.commit();
    let before = app.files();

    let out = app.run(&registry, &["add", "badge"]);
    assert!(!out.ok && out.text.contains(THEME), "{}", out.text);
    assert!(app.files() == before, "something was written");

    let out = app.run(&registry, &["diff", "theme"]);
    assert!(
        !out.ok && out.text.contains(OURS) && out.text.contains(YOURS),
        "{}",
        out.text
    );
    assert!(app.files() == before, "diff wrote something");

    // Making our change by hand settles it.
    app.edit(THEME, YOURS, OURS);
    let out = app.run(&registry, &["add", "badge"]);
    assert!(out.ok, "{}", out.text);
}

#[test]
fn overwrite_takes_our_version_of_what_is_named_and_nothing_else() {
    let registry = Registry::new();
    let app = app_with(&registry, &["kbd"]);
    app.write(BUTTON, "// the app's own button\n");
    app.edit(THEME, RADIUS, YOURS);

    let out = app.run(&registry, &["add", "button", "--overwrite"]);
    assert!(out.ok, "{}", out.text);
    assert!(app.read(BUTTON).contains("pub struct Button"));
    assert!(app.read(THEME).contains(YOURS), "the theme wasn't named");

    let out = app.run(&registry, &["update", "theme", "--overwrite"]);
    assert!(out.ok, "{}", out.text);
    assert!(app.read(THEME).contains(RADIUS));
}

#[test]
fn update_brings_everything_up_to_date_except_what_was_removed() {
    let registry = Registry::new();
    let app = app_with(&registry, &["button", "kbd"]);
    std::fs::remove_file(app.path().join("src/ui/kbd.rs")).unwrap();
    app.edit("src/ui/mod.rs", "pub mod kbd;\n", "");
    let before = app.files();
    let out = app.run(&registry, &["update"]);
    assert!(out.ok && app.files() == before, "{}", out.text);

    registry.edit("theme.rs", RING, NEW_RING);
    registry.edit("button.rs", "pad: 10.0", "pad: 11.0");
    registry.commit();
    let out = app.run(&registry, &["update"]);
    assert!(out.ok, "{}", out.text);
    assert!(app.read(THEME).contains(NEW_RING));
    assert!(app.read(BUTTON).contains("pad: 11.0"));
    assert!(!app.path().join("src/ui/kbd.rs").exists());
    assert!(!app.read("runecn.toml").contains("kbd"));
}

#[test]
fn diff_shows_the_lines_that_would_change() {
    let registry = Registry::new();
    let app = app_with(&registry, &["button"]);
    registry.edit("theme.rs", RING, NEW_RING);
    registry.commit();
    let before = app.files();
    let out = app.run(&registry, &["diff", "button"]);
    let lines = format!("-{RING}\n+{NEW_RING}\n");
    assert!(out.ok && out.text.contains(&lines), "{}", out.text);
    assert!(app.files() == before);
}

/// Git for Windows checks files out with them, so every line would look edited.
#[test]
fn windows_line_endings_are_not_an_edit() {
    let registry = Registry::new();
    let app = app_with(&registry, &["button"]);
    app.write(THEME, &app.read(THEME).replace('\n', "\r\n"));
    registry.edit("theme.rs", RADIUS, OURS);
    registry.commit();
    assert!(app.run(&registry, &["update"]).ok);
    let theme = app.read(THEME);
    assert!(theme.contains(OURS));
    assert_eq!(theme.matches('\n').count(), theme.matches("\r\n").count());
}

#[test]
fn update_refuses_what_is_not_in_the_app() {
    let registry = Registry::new();
    let out = App::new().run(&registry, &["update"]);
    assert!(!out.ok && out.text.contains("runecn add"), "{}", out.text);
    let app = app_with(&registry, &["button"]);
    let out = app.run(&registry, &["update", "badge"]);
    assert!(
        !out.ok && out.text.contains("runecn add badge"),
        "{}",
        out.text
    );
    assert!(!app.path().join("src/ui/badge.rs").exists());
}
