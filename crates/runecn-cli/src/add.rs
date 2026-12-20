//! `init`, `add`, `update`, `diff` and `list`.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

use crate::app::{App, Config};
use crate::merge::{Merge, merge};
use crate::modules::{Modules, join};
use crate::plan::Plan;
use crate::registry::{Item, REPO, module};
use crate::source::{Snapshot, Source, short};
use crate::{From, Options};

/// What every app starts with. Components name the theme themselves; nothing names the font.
const BASE: [&str; 2] = ["theme", "geist"];

const MOD_RS: &str = "\
//! Components from runecn. They are yours to edit.

// An app rarely uses every part of every component.
#![allow(dead_code)]

";

/// What to do with the plan.
#[derive(Clone, Copy, PartialEq)]
enum Then {
    Write,
    List,
    Diff,
}

impl Options {
    fn then(&self) -> Then {
        if self.dry_run {
            Then::List
        } else {
            Then::Write
        }
    }
}

pub fn init(options: &Options) -> Result<()> {
    let app = App::find(&std::env::current_dir()?)?;
    if app.config.is_some() {
        println!("This app is already set up: it has a {}.", Config::FILE);
        return Ok(());
    }
    copy(app, &[], false, &options.from, options.then())?;
    Ok(())
}

pub fn add(components: &[String], overwrite: bool, options: &Options) -> Result<()> {
    let app = App::find(&std::env::current_dir()?)?;
    let root = app.root.clone();
    let written = copy(app, components, overwrite, &options.from, options.then())?;
    written.map_or(Ok(()), |fit| fit.check(&root, "add", components))
}

pub fn update(components: &[String], overwrite: bool, options: &Options) -> Result<()> {
    let mut app = App::find(&std::env::current_dir()?)?;
    let root = app.root.clone();
    let names = installed(&mut app, components)?;
    let written = copy(app, &names, overwrite, &options.from, options.then())?;
    written.map_or(Ok(()), |fit| fit.check(&root, "update", components))
}

pub fn diff(components: &[String], from: &From) -> Result<()> {
    let mut app = App::find(&std::env::current_dir()?)?;
    let names = installed(&mut app, components)?;
    copy(app, &names, false, from, Then::Diff)?;
    Ok(())
}

/// The components to update: those named, or all the app has. One whose file is gone was removed by
/// the user, so it is forgotten rather than brought back.
fn installed(app: &mut App, components: &[String]) -> Result<Vec<String>> {
    let root = &app.root;
    let Some(config) = &mut app.config else {
        bail!("nothing from runecn is in this app yet; start with `runecn add`");
    };
    if components.is_empty() {
        let ui = root.join(&config.dir);
        config
            .installed
            .retain(|name, _| ui.join(module(name)).with_extension("rs").is_file());
        return Ok(config.installed.keys().cloned().collect());
    }
    for name in components {
        ensure!(
            config.installed.contains_key(name),
            "`{name}` isn't in this app; to get it, run `runecn add {name}`"
        );
    }
    Ok(components.to_vec())
}

pub fn list(from: &From) -> Result<()> {
    let source = Source::open(from.registry.as_deref())?;
    let latest = source.snapshot(from.at.as_deref())?;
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

/// Brings items, and what they need, to the newest version, setting the app up first if that hasn't
/// been done. Returns nothing if nothing was written.
fn copy(
    mut app: App,
    names: &[String],
    overwrite: bool,
    from: &From,
    then: Then,
) -> Result<Option<Fit>> {
    let is_new_app = app.config.is_none();
    let had = app.config.as_ref().map(|config| config.installed.clone());
    let mut config = app.config.take().unwrap_or_else(Config::new);
    let source = Source::open(from.registry.as_deref())?;
    let new = source.snapshot(from.at.as_deref())?;

    let mut wanted = names.to_vec();
    if is_new_app {
        wanted.extend(BASE.map(String::from));
    }
    let items = new.resolve(&wanted)?;
    let fit = Fit {
        uses: app.rune_commit(),
        tested: items
            .first()
            .map_or(String::new(), |item| item.meta.rune.rev.clone()),
    };

    let mut plan = Plan::new(&app.root);
    let ui = app.root.join(&config.dir);
    for item in &items {
        let replace = overwrite && names.contains(&item.name);
        let was = config.installed.get(&item.name).map(String::as_str);
        plan_item(&mut plan, item, &new, was, replace, &ui)?;
    }
    let left_behind = left_behind(&config, &items, &new, !plan.changes.is_empty())?;
    for item in &items {
        config
            .installed
            .insert(item.name.clone(), new.commit.clone());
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

    if then == Then::Diff {
        plan.diff()?;
    }
    if !plan.problems.is_empty() {
        for problem in &plan.problems {
            eprintln!("\n{problem}");
        }
        eprintln!();
        bail!(if then == Then::Diff {
            "updating would stop here"
        } else {
            "nothing was written"
        });
    }
    if plan.changes.is_empty() && had.is_some_and(|had| had.keys().eq(config.installed.keys())) {
        println!("Nothing to change: this version is in the app already.");
        return Ok(None);
    }
    if then == Then::Diff {
        return Ok(None);
    }
    // Last, so that stopping halfway never records a file that wasn't written.
    let path = app.root.join(Config::FILE);
    let what = if is_new_app { "create" } else { "edit" };
    let note = format!("from runecn {}", short(&new.commit));
    plan.push(path, what, note, config.render());

    plan.print();
    // With an older commit asked for, what they have is not older than this.
    if !left_behind.is_empty() && from.at.is_none() {
        let names = left_behind.join(" ");
        println!("\nThere are newer versions of other components: runecn update {names}");
    }
    if !fit.is_tested() {
        println!("\n{}", fit.describe());
    }
    if then == Then::List {
        println!("\nThis was a dry run: nothing was written.");
        return Ok(None);
    }
    plan.write()?;
    if is_new_app {
        print_setup(needs_mod_line);
    }
    Ok(Some(fit))
}

/// Plans the files of one item. `was` is the commit the app's copy came from.
fn plan_item(
    plan: &mut Plan,
    item: &Item,
    new: &Snapshot,
    was: Option<&str>,
    replace: bool,
    ui: &Path,
) -> Result<()> {
    let name = &item.name;
    let take_ours = format!("runecn add {name} --overwrite");
    for copy in item.copies().with_context(|| name.clone())? {
        let path = ui.join(copy.to);
        let theirs = new.read(copy.from)?;
        if !path.exists() {
            plan.push(path, "create", String::new(), theirs);
            continue;
        }
        let mine = fs::read(&path)?;
        if mine == theirs {
            continue;
        }
        if replace {
            plan.push(path, "replace", "with ours".to_owned(), theirs);
            continue;
        }
        let shown = plan.show(&path);
        let base = match was {
            Some(commit) => original(new, commit, name, copy.to).with_context(|| {
                format!(
                    "can't tell your changes to {shown} from ours; to take ours, run `{take_ours}`"
                )
            })?,
            None => None,
        };
        let Some(base) = base else {
            plan.problems.push(format!(
                "{shown} already exists, and isn't from runecn.\n  Move it away, or replace it with ours: {take_ours}"
            ));
            continue;
        };
        match merge(&mine, &base, &theirs)? {
            Merge::Keep => {}
            Merge::Replace(text) => plan.push(path, "update", String::new(), text),
            Merge::Merged(text) => {
                plan.push(path, "merge", "your changes are kept".to_owned(), text);
            }
            Merge::Conflict(text) => {
                plan.push(path, "conflict", String::new(), text);
                plan.problems.push(format!(
                    "{shown}: you and runecn changed the same lines.\n  See them:    runecn diff {name}\n  Merge them:  change those lines to ours, run this again, then redo your change\n  Take ours:   {take_ours}"
                ));
            }
        }
    }
    Ok(())
}

/// A file as an item had it at an earlier commit, if it had it.
fn original(new: &Snapshot, commit: &str, name: &str, to: &str) -> Result<Option<Vec<u8>>> {
    let old = new.source.at(commit)?;
    let Some(item) = old.item(name) else {
        return Ok(None);
    };
    let copies = item.copies()?;
    let copy = copies.iter().find(|copy| copy.to == to);
    copy.map(|copy| old.read(copy.from)).transpose()
}

/// Components the app has that use something this plan changes, and have a newer version themselves.
/// They may need it: a component is only tested with the theme from its own commit.
fn left_behind(
    config: &Config,
    items: &[&Item],
    new: &Snapshot,
    changes: bool,
) -> Result<Vec<String>> {
    let mut names = Vec::new();
    if !changes {
        return Ok(names);
    }
    for (name, commit) in &config.installed {
        let planned = |name: &str| items.iter().any(|item| item.name == name);
        let Some(item) = new
            .item(name)
            .filter(|item| !planned(&item.name) && item.needs().any(planned))
        else {
            continue;
        };
        for copy in item.copies()? {
            // Only advice, so a commit that can't be found is no reason to stop.
            let Ok(old) = original(new, commit, name, copy.to) else {
                continue;
            };
            if old != Some(new.read(copy.from)?) {
                names.push(name.clone());
                break;
            }
        }
    }
    Ok(names)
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
        .map(|item| module(&item.name))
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

/// The app's Rune commit beside the one the components were tested on. They rarely match, because
/// `rune new` takes the newest, and it rarely matters.
struct Fit {
    uses: Option<String>,
    tested: String,
}

impl Fit {
    fn is_tested(&self) -> bool {
        // The app may have a short hash.
        let uses = self.uses.as_ref();
        uses.is_some_and(|uses| uses.len() >= 7 && self.tested.starts_with(uses.as_str()))
    }

    fn describe(&self) -> String {
        let uses = self.uses.as_ref().map_or_else(
            || "This app's Rune commit can't be told".to_owned(),
            |uses| format!("This app uses Rune {}", short(uses)),
        );
        let tested = short(&self.tested);
        format!("{uses}; the components were tested on {tested}.")
    }

    /// Lets the compiler decide whether the app and the components fit together.
    fn check(&self, root: &Path, command: &str, names: &[String]) -> Result<()> {
        println!("\nRunning cargo check");
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
        let status = Command::new(cargo)
            .arg("check")
            .current_dir(root)
            .status()
            .context("can't run cargo")?;
        if status.success() {
            return Ok(());
        }
        if self.is_tested() {
            eprintln!(
                "\nThe components were tested on this app's Rune commit, so the cause is likely elsewhere."
            );
        } else {
            let names = names
                .iter()
                .map(|name| format!(" {name}"))
                .collect::<String>();
            eprintln!(
                "
{}
If the errors are in the copied files, there are two ways out.

  Move the app to the Rune commit they were tested on:
    rune pins sync --rev {}

  Or take an older version of them, from https://github.com/{REPO}/commits/main/registry.json:
    runecn {command}{names} --at <commit>
",
                self.describe(),
                self.tested
            );
        }
        bail!("the files were copied, but the app doesn't compile")
    }
}
