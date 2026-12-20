//! `registry.json`: shadcn's registry format, with what Rust needs under `meta.rune`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Where the registry lives on GitHub. Its items refer to each other as `<REPO>/<name>`, because a
/// bare name means one of shadcn's own.
pub const REPO: &str = "paulcedrick/runecn";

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
