//! `runecn add` in an app that has nothing from runecn yet.

mod common;

use std::fs;
use std::process::Command;

use common::{App, Registry, UI, repo, run};

#[test]
fn one_command_copies_a_component_and_all_it_needs() {
    let (registry, app) = (Registry::new(), App::new());
    let commit = registry.commit();
    let out = app.run(&registry, &["add", "button"]);
    assert!(out.ok, "{}", out.text);

    for file in [
        "button.rs",
        "theme.rs",
        "geist.rs",
        "geist/Geist.ttf",
        "geist/OFL.txt",
    ] {
        let ours = fs::read(repo().join(UI).join(file)).unwrap();
        let copied = fs::read(app.path().join("src/ui").join(file)).unwrap();
        assert!(ours == copied, "{file} was changed on the way");
    }
    let modules = app.read("src/ui/mod.rs");
    assert!(modules.ends_with("pub mod button;\npub mod geist;\npub mod theme;\n"));
    assert_eq!(
        app.read("src/main.rs"),
        "#![forbid(unsafe_code)]\n\nmod view;\nmod ui;\n\nfn main() {}\n"
    );
    let source = r#"git = "https://github.com/anomalyco/rune", rev = "4dcea31""#;
    assert!(app.read("Cargo.toml").contains(&format!(
        "rune = {{ {source} }}\nrune-headless = {{ {source} }}\nrune-kit-core = {{ {source}, default-features = false }}\n\n# Keep me.\n"
    )));
    assert_eq!(
        app.read("runecn.toml"),
        format!(
            "dir = \"src/ui\"\n\n[installed]\nbutton = \"{commit}\"\ngeist = \"{commit}\"\ntheme = \"{commit}\"\n"
        )
    );
    // The user has to set the font up by hand, so they have to be told.
    assert!(out.text.contains("fonts: crate::ui::geist::FONTS,"));

    // A second component only adds itself.
    let before = app.files();
    let out = app.run(&registry, &["add", "aspect-ratio"]);
    assert!(out.ok, "{}", out.text);
    assert!(app.read("src/ui/mod.rs").contains("pub mod aspect_ratio;"));
    let changed: Vec<_> = app
        .files()
        .into_iter()
        .filter(|(path, text)| before.get(path) != Some(text))
        .map(|(path, _)| path.file_name().unwrap().to_owned())
        .collect();
    assert_eq!(changed, ["runecn.toml", "aspect_ratio.rs", "mod.rs"]);
}

#[test]
fn a_dry_run_shows_the_plan_and_writes_nothing() {
    let (registry, app) = (Registry::new(), App::new());
    let before = app.files();
    let out = app.run(&registry, &["add", "button", "--dry-run"]);
    assert!(
        out.ok && out.text.contains("src/ui/button.rs"),
        "{}",
        out.text
    );
    assert!(app.files() == before);
}

#[test]
fn a_file_that_is_not_ours_stops_everything() {
    let (registry, app) = (Registry::new(), App::new());
    app.write("src/ui/button.rs", "// the app's own button\n");
    let before = app.files();
    let out = app.run(&registry, &["add", "button"]);
    assert!(
        !out.ok && out.text.contains("src/ui/button.rs"),
        "{}",
        out.text
    );
    assert!(app.files() == before);
}

#[test]
fn refuses_what_it_cannot_do() {
    let (registry, app) = (Registry::new(), App::new());
    let before = app.files();
    let out = app.run(&registry, &["add", "buton"]);
    assert!(!out.ok && out.text.contains("`buton`"), "{}", out.text);
    assert!(app.files() == before);

    app.edit("Cargo.toml", "rune = {", "other = {");
    let out = app.run(&registry, &["add", "button"]);
    assert!(!out.ok && out.text.contains("rune new"), "{}", out.text);
}

/// `rune new --android` makes one, and each root is compiled on its own.
#[test]
fn an_app_with_two_crate_roots_gets_the_module_in_both() {
    let (registry, app) = (Registry::new(), App::new());
    app.write("src/lib.rs", "mod view;\n");
    assert!(app.run(&registry, &["init"]).ok);
    assert_eq!(app.read("src/lib.rs"), "mod view;\nmod ui;\n");
    assert!(app.read("src/main.rs").contains("\nmod ui;\n"));
}

#[test]
fn says_which_line_to_add_when_there_is_no_place_for_it() {
    let (registry, app) = (Registry::new(), App::new());
    app.write("src/main.rs", "fn main() {}\n");
    let out = app.run(&registry, &["init"]);
    assert!(out.ok && out.text.contains("    mod ui;"), "{}", out.text);
    assert_eq!(app.read("src/main.rs"), "fn main() {}\n");
}

/// Cargo rejects an app that inherits a crate its workspace doesn't list.
#[test]
fn crates_shared_by_a_workspace_are_added_where_cargo_wants_them() {
    let (registry, app) = (Registry::new(), App::empty());
    app.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"app\"]\n\n[workspace.dependencies]\nrune = { git = \"https://github.com/anomalyco/rune\", branch = \"dev\" }\n",
    );
    app.write(
        "app/Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nrune.workspace = true\n",
    );
    app.write("app/src/main.rs", "mod view;\nfn main() {}\n");
    let mut add = app.command("app/src", &["add", "button"]);
    let out = run(add.arg("--registry").arg(registry.path()));
    assert!(out.ok, "{}", out.text);
    let source = r#"git = "https://github.com/anomalyco/rune", branch = "dev""#;
    assert!(app.read("Cargo.toml").ends_with(&format!(
        "rune-headless = {{ {source} }}\nrune-kit-core = {{ {source}, default-features = false }}\n"
    )));
    let metadata = Command::new(env!("CARGO"))
        .args(["metadata", "--no-deps", "--offline", "--format-version=1"])
        .current_dir(app.path())
        .output()
        .unwrap();
    assert!(metadata.status.success(), "{metadata:?}");
}

#[test]
fn reports_an_app_that_no_longer_compiles() {
    let (registry, app) = (Registry::new(), App::new());
    let mut add = app.command(".", &["add", "button"]);
    add.arg("--registry").arg(registry.path());
    let out = run(add.env("CARGO", "false"));
    assert!(
        !out.ok && out.text.contains("doesn't compile"),
        "{}",
        out.text
    );
}

/// The way most people get components: over the network, then from the copy that was kept.
#[test]
fn a_remote_registry_still_works_offline() {
    let (registry, app, cache) = (Registry::new(), App::new(), tempfile::tempdir().unwrap());
    let url = format!("file://{}", registry.path().display());
    let add = |component| {
        let mut command = app.command(".", &["add", component, "--registry", &url]);
        run(command.env("XDG_CACHE_HOME", cache.path()))
    };
    let out = add("button");
    assert!(out.ok, "{}", out.text);

    drop(registry);
    let out = add("badge");
    assert!(out.ok && out.text.contains("can't fetch"), "{}", out.text);
    assert!(app.read("src/ui/mod.rs").contains("pub mod badge;"));
}
