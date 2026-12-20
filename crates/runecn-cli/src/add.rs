//! `init`, `add` and `list`.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

use crate::From;
use crate::app::{App, Config};
use crate::modules::{Modules, join};
use crate::plan::Plan;
use crate::registry::Item;
use crate::source::{Snapshot, Source, short};

/// What every app starts with. Components name the theme themselves; nothing names the font.
const BASE: [&str; 2] = ["theme", "geist"];

const MOD_RS: &str = "\
//! Components from runecn. They are yours to edit.

// An app rarely uses every part of every component.
#![allow(dead_code)]

";

pub fn init(from: &From, dry_run: bool) -> Result<()> {
    let app = App::find(&std::env::current_dir()?)?;
    if app.config.is_some() {
        println!("This app is already set up: it has a {}.", Config::FILE);
        return Ok(());
    }
    copy(app, &[], from, dry_run)?;
    Ok(())
}

pub fn add(components: &[String], from: &From, dry_run: bool) -> Result<()> {
    let app = App::find(&std::env::current_dir()?)?;
    let root = app.root.clone();
    if copy(app, components, from, dry_run)? {
        check(&root)?;
    }
    Ok(())
}

pub fn list(from: &From) -> Result<()> {
    let source = Source::open(from.registry.as_deref())?;
    let latest = source.latest()?;
    let app = App::find(&std::env::current_dir()?).ok();
    let installed = app.and_then(|app| app.config).map(|c| c.installed);
    for item in &latest.registry.items {
        let commit = installed.as_ref().and_then(|have| have.get(&item.name));
        let mark = commit.map_or(String::new(), |commit| {
            format!("in this app, {}", short(commit))
        });
        let line = format!("  {:<14} {mark:<21} {}", item.name, item.title);
        println!("{}", line.trim_end());
    }
    Ok(())
}

/// Copies items and what they need into the app, setting it up first if that hasn't been done.
/// Returns whether anything was written.
fn copy(mut app: App, names: &[String], from: &From, dry_run: bool) -> Result<bool> {
    let source = Source::open(from.registry.as_deref())?;
    let new = source.latest()?;
    let is_new_app = app.config.is_none();
    let mut config = app.config.take().unwrap_or_else(Config::new);

    let mut wanted = names.to_vec();
    if is_new_app {
        wanted.extend(BASE.map(String::from));
    }
    let items = new.resolve(&wanted)?;

    let mut plan = Plan::new(&app.root);
    let ui = app.root.join(&config.dir);
    let had = config.installed.clone();
    for item in &items {
        if plan_item(&mut plan, item, &new, &ui)? || !config.installed.contains_key(&item.name) {
            config
                .installed
                .insert(item.name.clone(), new.commit.clone());
        }
    }
    plan_modules(&mut plan, &items, &ui)?;
    let mut needs_mod_line = false;
    if is_new_app {
        needs_mod_line = !plan_crate_roots(&mut plan, &app.root)?;
    }
    let crates: BTreeMap<_, _> = items
        .iter()
        .flat_map(|item| item.meta.rune.crates.clone())
        .collect();
    for (path, text, added) in app.add_crates(&crates)? {
        plan.push(path, "edit", format!("+ {}", added.join(", ")), text);
    }

    if !plan.problems.is_empty() {
        for problem in &plan.problems {
            eprintln!("  stop    {problem}");
        }
        bail!("nothing was written");
    }
    if plan.changes.is_empty() && config.installed == had {
        println!("Nothing to change: the app has the newest version.");
        return Ok(false);
    }
    // Last, so that stopping halfway never records a file that wasn't written.
    let path = app.root.join(Config::FILE);
    let what = if is_new_app { "create" } else { "edit" };
    let note = format!("from runecn {}", short(&new.commit));
    plan.push(path, what, note, config.render());

    plan.print();
    if dry_run {
        println!("\nThis was a dry run: nothing was written.");
        return Ok(false);
    }
    plan.write()?;
    if is_new_app {
        print_setup(needs_mod_line);
    }
    Ok(true)
}

/// Plans the files of one item. Returns whether any of them change.
fn plan_item(plan: &mut Plan, item: &Item, new: &Snapshot, ui: &Path) -> Result<bool> {
    let mut changed = false;
    for copy in item.copies().with_context(|| item.name.clone())? {
        let path = ui.join(copy.to);
        let theirs = new.read(copy.from)?;
        if !path.exists() {
            plan.push(path, "create", String::new(), theirs);
            changed = true;
        } else if fs::read(&path)? != theirs {
            let shown = plan.show(&path);
            plan.problems
                .push(format!("{shown} already exists and is different"));
        }
    }
    Ok(changed)
}

/// Declares each item in the `ui` module.
fn plan_modules(plan: &mut Plan, items: &[&Item], ui: &Path) -> Result<()> {
    let beside = ui.with_extension("rs");
    let path = if beside.is_file() {
        beside
    } else {
        ui.join("mod.rs")
    };
    let is_new = !path.is_file();
    let text = if is_new {
        MOD_RS.to_owned()
    } else {
        fs::read_to_string(&path)?
    };
    let modules = Modules::read(&text).with_context(|| plan.show(&path))?;
    let missing: Vec<String> = items
        .iter()
        .map(|item| item.module())
        .filter(|module| !modules.has(module))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let lines: Vec<String> = missing.iter().map(|m| format!("pub mod {m};")).collect();
    let text = modules
        .insert(&text, &lines)
        .unwrap_or_else(|| join(&text, &lines));
    let what = if is_new { "create" } else { "edit" };
    plan.push(path, what, format!("+ mod {}", missing.join(", ")), text);
    Ok(())
}

/// Adds `mod ui;` to `main.rs` and `lib.rs`, each of which is a crate of its own. Returns whether
/// the app has the line anywhere afterwards.
fn plan_crate_roots(plan: &mut Plan, root: &Path) -> Result<bool> {
    let mut found = false;
    for name in ["src/main.rs", "src/lib.rs"] {
        let path = root.join(name);
        if !path.is_file() {
            continue;
        }
        let text = fs::read_to_string(&path)?;
        let modules = Modules::read(&text).with_context(|| name)?;
        if modules.has("ui") {
            found = true;
        } else if let Some(text) = modules.insert(&text, &["mod ui;".to_owned()]) {
            plan.push(path, "edit", "+ mod ui".to_owned(), text);
            found = true;
        }
    }
    Ok(found)
}

fn print_setup(needs_mod_line: bool) {
    if needs_mod_line {
        println!(
            "\nAdd this line to src/main.rs or src/lib.rs, where its other items are:\n\n    mod ui;"
        );
    }
    println!(
        "
For text in shadcn's font, add these lines to your AppSpec:

    fonts: crate::ui::geist::FONTS,
    families: crate::ui::geist::FAMILIES,

Components take a kit: `crate::ui::theme::kit(dark)`."
    );
}

/// Lets the compiler decide whether the app and the components fit together.
fn check(root: &PathBuf) -> Result<()> {
    println!("\nRunning cargo check");
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let status = Command::new(cargo)
        .arg("check")
        .current_dir(root)
        .status()
        .context("can't run cargo")?;
    ensure!(
        status.success(),
        "the files were copied, but the app doesn't compile"
    );
    Ok(())
}
