//! The app components are copied into: its `Cargo.toml` files and its `runecn.toml`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use toml_edit::{Array, DocumentMut, InlineTable, Item, Table, TableLike, Value, value};

use crate::registry::{CrateOptions, is_inside};
use crate::source::git;

pub struct App {
    /// The folder of the app's crate.
    pub root: PathBuf,
    manifests: Vec<Manifest>,
    /// Which of `manifests` has the line that says where Rune comes from. The app's own is first;
    /// with `rune.workspace = true` this is the workspace's, which can be the same file.
    shared: usize,
    pub config: Option<Config>,
}

struct Manifest {
    path: PathBuf,
    toml: DocumentMut,
}

impl Manifest {
    fn read(path: PathBuf) -> Result<Self> {
        let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
        let toml = text.parse().with_context(|| path.display().to_string())?;
        Ok(Self { path, toml })
    }
}

impl App {
    /// The app whose crate `dir` is in.
    pub fn find(dir: &Path) -> Result<Self> {
        let path = dir
            .ancestors()
            .map(|dir| dir.join("Cargo.toml"))
            .find(|path| path.is_file())
            .context("there is no Cargo.toml here; run this in your app's folder")?;
        let own = Manifest::read(path)?;
        let shown = own.path.display();
        ensure!(
            own.toml.contains_key("package"),
            "{shown} is a workspace; run this in the folder of the app to add to"
        );
        let Some(rune) = dependencies(&own.toml).and_then(|deps| deps.get("rune")) else {
            bail!("{shown} doesn't depend on `rune`; `rune new` makes an app that does");
        };
        let is_shared = key(rune, "workspace").is_some();
        let root = own.path.parent().unwrap_or(dir).to_owned();
        let config = Config::read(&root)?;
        let mut manifests = vec![own];
        let mut shared = 0;
        if is_shared && !manifests[0].toml.contains_key("workspace") {
            manifests.push(workspace(&root)?);
            shared = 1;
        }
        Ok(Self {
            root,
            manifests,
            shared,
            config,
        })
    }

    /// The Rune commit the app is built with, if it can be told.
    pub fn rune_commit(&self) -> Option<String> {
        let mut manifest = &self.manifests[0];
        let mut rune = dependencies(&manifest.toml)?.get("rune")?;
        if key(rune, "workspace").is_some() {
            manifest = &self.manifests[self.shared];
            let workspace = manifest.toml.get("workspace")?;
            rune = workspace.get("dependencies")?.get("rune")?;
        }
        if let Some(rev) = key(rune, "rev").and_then(Value::as_str) {
            return Some(rev.to_owned());
        }
        if let Some(path) = key(rune, "path").and_then(Value::as_str) {
            let path = manifest.path.parent()?.join(path);
            let head = git(&path, ["rev-parse", "HEAD"]).ok()?;
            return Some(String::from_utf8(head).ok()?.trim().to_owned());
        }
        // A branch or a tag: Cargo.lock has the commit it stood for.
        let lock = self.root.ancestors().map(|dir| dir.join("Cargo.lock"));
        let lock: DocumentMut = fs::read_to_string(lock.into_iter().find(|path| path.is_file())?)
            .ok()?
            .parse()
            .ok()?;
        let mut packages = lock.get("package")?.as_array_of_tables()?.iter();
        let rune = packages.find(|package| package["name"].as_str() == Some("rune"))?;
        let (_, commit) = rune.get("source")?.as_str()?.rsplit_once('#')?;
        Some(commit.to_owned())
    }

    /// Adds each crate the app doesn't have, from wherever the app gets `rune`. Returns the edited
    /// files with the names added to each.
    pub fn add_crates(
        &mut self,
        crates: &BTreeMap<String, CrateOptions>,
    ) -> Result<Vec<(PathBuf, String, Vec<String>)>> {
        let mut added = vec![Vec::new(); self.manifests.len()];
        for (name, options) in crates {
            let own = own_dependencies(&mut self.manifests[0].toml)?;
            if own.contains_key(name) {
                continue;
            }
            let rune = own.get("rune").context("no `rune` dependency")?.clone();
            let uses_workspace = key(&rune, "workspace").is_some();
            own.insert(name, sibling(&rune, name, options)?);
            added[0].push(name.clone());
            if !uses_workspace {
                continue;
            }
            let shared = self.manifests[self.shared]
                .toml
                .get_mut("workspace")
                .and_then(|workspace| workspace.get_mut("dependencies")?.as_table_like_mut())
                .context("the workspace has no [workspace.dependencies]")?;
            if !shared.contains_key(name) {
                let rune = shared
                    .get("rune")
                    .context("[workspace.dependencies] has no `rune`")?;
                let line = sibling(rune, name, options)?;
                shared.insert(name, line);
                if self.shared != 0 {
                    added[self.shared].push(name.clone());
                }
            }
        }
        Ok(std::iter::zip(&self.manifests, added)
            .filter(|(_, added)| !added.is_empty())
            .map(|(manifest, added)| (manifest.path.clone(), manifest.toml.to_string(), added))
            .collect())
    }
}

/// The workspace the crate at `root` is in.
fn workspace(root: &Path) -> Result<Manifest> {
    for dir in root.ancestors().skip(1) {
        let path = dir.join("Cargo.toml");
        if path.is_file() {
            let manifest = Manifest::read(path)?;
            if manifest.toml.contains_key("workspace") {
                return Ok(manifest);
            }
        }
    }
    bail!("`rune` comes from a workspace, but no folder above this app has one")
}

fn dependencies(manifest: &DocumentMut) -> Option<&dyn TableLike> {
    manifest.get("dependencies")?.as_table_like()
}

fn own_dependencies(manifest: &mut DocumentMut) -> Result<&mut dyn TableLike> {
    manifest
        .get_mut("dependencies")
        .and_then(Item::as_table_like_mut)
        .context("Cargo.toml has no [dependencies]")
}

fn key<'a>(dependency: &'a Item, name: &str) -> Option<&'a Value> {
    dependency.as_table_like()?.get(name)?.as_value()
}

/// The dependency line for another of Rune's crates, from the same place as `rune`.
///
/// A version is only copied when it is all there is. Beside `git` or `path` it adds nothing, and it
/// stops resolving when Rune changes its version number.
fn sibling(rune: &Item, name: &str, options: &CrateOptions) -> Result<Item> {
    let mut line = InlineTable::new();
    for source in ["git", "rev", "branch", "tag", "workspace"] {
        if let Some(value) = key(rune, source) {
            line.insert(source, value.clone().decorated(" ", ""));
        }
    }
    if let Some(path) = key(rune, "path") {
        let path = path.as_str().context("`rune` has a path that isn't text")?;
        let path = path.trim_end_matches(['/', '\\']);
        let folder = path.rfind(['/', '\\']).map_or("", |at| &path[..=at]);
        line.insert("path", format!("{folder}{name}").into());
    }
    if line.is_empty() {
        let version = rune.as_str().or_else(|| key(rune, "version")?.as_str());
        let version = version.context("can't tell where `rune` comes from")?;
        line.insert("version", version.into());
        if let Some(registry) = key(rune, "registry") {
            line.insert("registry", registry.clone());
        }
    }
    // With `workspace = true`, Cargo takes default-features from the workspace's line.
    if !options.default_features && !line.contains_key("workspace") {
        line.insert("default-features", false.into());
    }
    if !options.features.is_empty() {
        line.insert(
            "features",
            options.features.iter().collect::<Array>().into(),
        );
    }
    line.fmt();
    Ok(value(line))
}

/// `runecn.toml`: where the components are, and the runecn commit each one came from.
pub struct Config {
    toml: DocumentMut,
    /// The folder of components, inside the app.
    pub dir: String,
    /// Item name to commit.
    pub installed: BTreeMap<String, String>,
}

impl Config {
    pub const FILE: &str = "runecn.toml";

    pub fn new() -> Self {
        let mut toml = DocumentMut::new();
        toml["dir"] = value("src/ui");
        Self {
            toml,
            dir: "src/ui".into(),
            installed: BTreeMap::new(),
        }
    }

    fn read(root: &Path) -> Result<Option<Self>> {
        let path = root.join(Self::FILE);
        if !path.is_file() {
            return Ok(None);
        }
        Self::parse(&fs::read_to_string(&path)?)
            .with_context(|| path.display().to_string())
            .map(Some)
    }

    fn parse(text: &str) -> Result<Self> {
        let toml: DocumentMut = text.parse()?;
        let dir = toml.get("dir").and_then(Item::as_str);
        let dir = dir.context("`dir` is missing")?.trim_end_matches('/');
        ensure!(is_inside(dir), "`dir` has to be a folder inside the app");
        let mut installed = BTreeMap::new();
        if let Some(table) = toml.get("installed").and_then(Item::as_table_like) {
            for (name, commit) in table.iter() {
                let commit = commit.as_str().unwrap_or_default();
                ensure!(
                    commit.len() >= 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()),
                    "`{name}` has to be a full commit hash"
                );
                installed.insert(name.to_owned(), commit.to_owned());
            }
        }
        Ok(Self {
            dir: dir.to_owned(),
            installed,
            toml,
        })
    }

    /// Its text, with `installed` as it is now.
    pub fn render(&self) -> String {
        let mut toml = self.toml.clone();
        let table = toml
            .entry("installed")
            .or_insert_with(|| Item::Table(Table::new()));
        if let Some(table) = table.as_table_like_mut() {
            let names: Vec<String> = table.iter().map(|(name, _)| name.to_owned()).collect();
            for name in names {
                if !self.installed.contains_key(&name) {
                    table.remove(&name);
                }
            }
            for (name, commit) in &self.installed {
                table.insert(name, value(commit));
            }
            table.sort_values();
        }
        toml.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What one line for `rune` gives for a crate that needs `default-features = false`.
    fn line(rune: &str) -> String {
        let toml: DocumentMut = rune.parse().unwrap();
        let options = CrateOptions {
            default_features: false,
            features: Vec::new(),
        };
        let line = sibling(&toml["rune"], "rune-kit-core", &options).unwrap();
        line.to_string().trim().to_owned()
    }

    #[test]
    fn a_new_crate_comes_from_where_rune_does() {
        assert_eq!(
            line(
                r#"rune = { git = "https://x.test/rune", rev = "abc", version = "0.0.1", features = ["hot"] }"#
            ),
            r#"{ git = "https://x.test/rune", rev = "abc", default-features = false }"#
        );
        assert_eq!(
            line(r#"rune = { path = "../rune/crates/rune" }"#),
            r#"{ path = "../rune/crates/rune-kit-core", default-features = false }"#
        );
        assert_eq!(line("rune.workspace = true"), "{ workspace = true }");
        assert_eq!(
            line(r#"rune = "1.2""#),
            r#"{ version = "1.2", default-features = false }"#
        );
    }
}
