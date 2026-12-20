//! `registry.json`: shadcn's registry format, with what Rust needs under `meta.rune`.

use std::collections::BTreeMap;
use std::path::{Component, Path};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};

/// Where the registry lives on GitHub. Its items refer to each other as `<REPO>/<name>`, because a
/// bare name means one of shadcn's own.
pub const REPO: &str = "paulcedrick/runecn";

/// The folder every item's `target` is in. An app can move it, with `dir` in `runecn.toml`.
pub const TARGET: &str = "~/src/ui/";

#[derive(Debug, Serialize, Deserialize)]
pub struct Registry {
    #[serde(rename = "$schema")]
    pub schema: String,
    pub name: String,
    pub homepage: String,
    pub items: Vec<Item>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub registry_dependencies: Vec<String>,
    pub files: Vec<File>,
    pub meta: Meta,
}

/// One file to copy: from a path in the registry, to a path inside the app's `ui` folder.
pub struct Copy<'a> {
    pub from: &'a str,
    pub to: &'a str,
}

impl Item {
    /// The module it becomes: `aspect-ratio` is `aspect_ratio.rs`.
    pub fn module(&self) -> String {
        self.name.replace('-', "_")
    }

    /// The items it needs, by name.
    pub fn needs(&self) -> impl Iterator<Item = &str> {
        self.registry_dependencies
            .iter()
            .map(|item| item.rsplit('/').next().unwrap_or(item))
    }

    pub fn copies(&self) -> Result<Vec<Copy<'_>>> {
        let source = self.files.first().context("it has no files")?;
        let folder = source.path.rsplit_once('/').map_or("", |(dir, _)| dir);
        let files = self
            .files
            .iter()
            .map(|file| (&file.path, file.target.strip_prefix(TARGET)));
        let assets = self.meta.rune.assets.iter().map(|path| {
            let inside = path.strip_prefix(folder);
            (path, inside.and_then(|path| path.strip_prefix('/')))
        });
        files
            .chain(assets)
            .map(|(from, to)| {
                let to = to.with_context(|| format!("{from} doesn't go into the ui folder"))?;
                ensure!(is_inside(to), "{to} would be written outside the ui folder");
                Ok(Copy { from, to })
            })
            .collect()
    }
}

/// Whether a relative path stays in the folder it is joined to.
pub fn is_inside(path: &str) -> bool {
    !path.is_empty()
        && Path::new(path)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

#[derive(Debug, Serialize, Deserialize)]
pub struct File {
    pub path: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub target: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Meta {
    pub rune: Rune,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Rune {
    /// The Rune commit the item was tested on.
    pub rev: String,
    /// Rune crates it uses besides `rune`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub crates: BTreeMap<String, CrateOptions>,
    /// Binary files, kept out of `files` because shadcn's CLI would copy them as text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assets: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct CrateOptions {
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub default_features: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub features: Vec<String>,
}

fn yes() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}
