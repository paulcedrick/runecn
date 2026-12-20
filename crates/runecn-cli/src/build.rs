//! `runecn build`: makes `registry.json` from the components' source, so the two can't disagree.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use toml_edit::{DocumentMut, TableLike};

use crate::registry::{CrateOptions, File, Item, Meta, REPO, Registry, Rune, TARGET};

const UI: &str = "crates/runecn/src/ui";

pub fn run() -> Result<()> {
    let here = std::env::current_dir()?;
    let root = here
        .ancestors()
        .find(|dir| dir.join(UI).is_dir())
        .context("run this inside the runecn repository")?;
    let path = root.join("registry.json");
    fs::write(&path, generate(root)?)?;
    println!("Wrote {}", path.display());
    Ok(())
}

/// The text of `registry.json` for the source in the repository at `root`.
pub fn generate(root: &Path) -> Result<String> {
    let deps = Dependencies::read(root)?;
    let names = component_names(&root.join(UI))?;
    let items = names
        .iter()
        .map(|name| item(root, name, &names, &deps).with_context(|| format!("in {UI}/{name}.rs")))
        .collect::<Result<_>>()?;
    let registry = Registry {
        schema: "https://ui.shadcn.com/schema/registry.json".into(),
        name: "runecn".into(),
        homepage: format!("https://github.com/{REPO}"),
        items,
    };
    Ok(serde_json::to_string_pretty(&registry)? + "\n")
}

/// Every module in `ui/`, by file name.
fn component_names(ui: &Path) -> Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(ui)? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            let stem = path.file_stem().unwrap_or_default().to_string_lossy();
            names.insert(stem.into_owned());
        }
    }
    names.remove("mod");
    Ok(names)
}

fn item(
    root: &Path,
    module: &str,
    modules: &BTreeSet<String>,
    deps: &Dependencies,
) -> Result<Item> {
    let path = format!("{UI}/{module}.rs");
    let source = fs::read_to_string(root.join(&path))?;
    let uses = Uses::read(&source)?;

    for sibling in &uses.siblings {
        ensure!(
            modules.contains(sibling),
            "`super::{sibling}` is used, but there is no {UI}/{sibling}.rs"
        );
    }
    let mut crates = BTreeMap::new();
    for (name, options) in &deps.crates {
        if name == "rune" || !uses.idents.contains(&name.replace('-', "_")) {
            continue;
        }
        ensure!(
            name.starts_with("rune-"),
            "it uses `{name}`, and the registry can only list Rune's own crates"
        );
        crates.insert(name.clone(), options.clone());
    }

    Ok(Item {
        name: item_name(module),
        kind: "registry:item".into(),
        title: source
            .lines()
            .next()
            .and_then(|line| line.strip_prefix("//! "))
            .context("the first line must be `//! Title.`")?
            .trim_end_matches('.')
            .into(),
        registry_dependencies: uses
            .siblings
            .iter()
            .map(|sibling| format!("{REPO}/{}", item_name(sibling)))
            .collect(),
        files: vec![File {
            path,
            kind: "registry:file".into(),
            target: format!("{TARGET}{module}.rs"),
        }],
        meta: Meta {
            rune: Rune {
                rev: deps.rune_rev.clone(),
                crates,
                assets: assets(root, module)?,
            },
        },
    })
}

/// `aspect_ratio` is `aspect-ratio` to shadcn.
fn item_name(module: &str) -> String {
    module.replace('_', "-")
}

/// The files in the folder named after a component, such as `geist/`.
fn assets(root: &Path, module: &str) -> Result<Vec<String>> {
    let dir = root.join(UI).join(module);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        ensure!(
            entry.file_type()?.is_file(),
            "{module}/{name} is a folder; assets are one level deep"
        );
        files.push(format!("{UI}/{module}/{name}"));
    }
    files.sort();
    Ok(files)
}

/// What a component's source refers to outside itself.
#[derive(Default)]
struct Uses {
    /// `theme` for `super::theme::Tokens`.
    siblings: BTreeSet<String>,
    /// Every identifier, to look crate names up in.
    idents: BTreeSet<String>,
}

impl Uses {
    fn read(source: &str) -> Result<Self> {
        let tokens: TokenStream = source
            .parse()
            .map_err(|error| anyhow::anyhow!("not valid Rust: {error}"))?;
        let mut uses = Self::default();
        uses.scan(tokens, 0)?;
        Ok(uses)
    }

    /// Reads tokens rather than text, so grouped imports, paths in code and macro arguments all
    /// count and comments don't. `depth` is how many inline `mod { }`s the tokens are in: there,
    /// `super` is still this file.
    fn scan(&mut self, tokens: TokenStream, depth: usize) -> Result<()> {
        let tokens: Vec<TokenTree> = tokens.into_iter().collect();
        let mut i = 0;
        while i < tokens.len() {
            match &tokens[i] {
                TokenTree::Group(group) => self.scan(group.stream(), depth)?,
                TokenTree::Ident(ident) if ident == "mod" => {
                    if let Some(TokenTree::Group(body)) = tokens.get(i + 2) {
                        self.scan(body.stream(), depth + 1)?;
                        i += 2;
                    }
                }
                TokenTree::Ident(ident) if ident == "crate" && is_path(&tokens[i + 1..]) => {
                    bail!("`crate::` doesn't exist in the app this gets copied into; use `super::`")
                }
                TokenTree::Ident(ident) if ident == "super" => {
                    let mut up = 1;
                    while is_path(&tokens[i + 1..])
                        && matches!(tokens.get(i + 3), Some(TokenTree::Ident(id)) if id == "super")
                    {
                        up += 1;
                        i += 3;
                    }
                    if is_path(&tokens[i + 1..]) && up > depth {
                        ensure!(up == depth + 1, "`super::super::` leaves ui/");
                        self.add_siblings(tokens.get(i + 3))?;
                    }
                }
                TokenTree::Ident(ident) => {
                    self.idents.insert(ident.to_string());
                }
                _ => {}
            }
            i += 1;
        }
        Ok(())
    }

    /// `after` follows `super::`: a name, or a `{group, of::names}`.
    fn add_siblings(&mut self, after: Option<&TokenTree>) -> Result<()> {
        match after {
            Some(TokenTree::Ident(name)) => {
                self.siblings.insert(name.to_string());
            }
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                let mut at_start = true;
                for token in group.stream() {
                    if at_start {
                        self.add_siblings(Some(&token))?;
                    }
                    at_start = matches!(&token, TokenTree::Punct(p) if p.as_char() == ',');
                }
            }
            _ => bail!("name what `super::` brings in, so the registry can list it"),
        }
        Ok(())
    }
}

/// Whether `tokens` starts with `::`.
fn is_path(tokens: &[TokenTree]) -> bool {
    matches!(
        tokens,
        [TokenTree::Punct(a), TokenTree::Punct(b), ..] if a.as_char() == ':' && b.as_char() == ':'
    )
}

/// The crates the components are built with, and how.
struct Dependencies {
    crates: BTreeMap<String, CrateOptions>,
    rune_rev: String,
}

impl Dependencies {
    fn read(root: &Path) -> Result<Self> {
        let workspace = manifest(root.join("Cargo.toml"))?;
        let shared = workspace["workspace"]["dependencies"]
            .as_table_like()
            .context("Cargo.toml has no [workspace.dependencies]")?;
        let package = manifest(root.join("crates/runecn/Cargo.toml"))?;
        let own = package["dependencies"]
            .as_table_like()
            .context("crates/runecn/Cargo.toml has no [dependencies]")?;

        let mut crates = BTreeMap::new();
        for (name, dep) in own.iter() {
            let layers: Vec<&dyn TableLike> = [shared.get(name), Some(dep)]
                .into_iter()
                .flatten()
                .filter_map(|item| item.as_table_like())
                .collect();
            let default_features = layers
                .iter()
                .filter_map(|layer| layer.get("default-features")?.as_bool())
                .all(|on| on);
            let features = layers
                .iter()
                .filter_map(|layer| layer.get("features")?.as_array())
                .flatten()
                .filter_map(|feature| Some(feature.as_str()?.to_owned()))
                .collect();
            let options = CrateOptions {
                default_features,
                features,
            };
            crates.insert(name.to_owned(), options);
        }
        let rune_rev = shared
            .get("rune")
            .and_then(|rune| rune.as_table_like()?.get("rev")?.as_str())
            .context("Cargo.toml doesn't pin `rune` to a commit")?
            .to_owned();
        Ok(Self { crates, rune_rev })
    }
}

fn manifest(path: PathBuf) -> Result<DocumentMut> {
    let text = fs::read_to_string(&path).with_context(|| path.display().to_string())?;
    text.parse().with_context(|| path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn siblings(source: &str) -> Vec<String> {
        Uses::read(source).unwrap().siblings.into_iter().collect()
    }

    #[test]
    fn finds_siblings_however_they_are_written() {
        assert_eq!(
            siblings("use super::{button::Button, theme::{Tokens, fade}};"),
            ["button", "theme"]
        );
        assert_eq!(
            siblings("fn f() { vec![super::kbd::Kbd::new()]; }"),
            ["kbd"]
        );
    }

    /// The theme's own `mod shadow { use super::{Color, Shadow}; }` is not two components.
    #[test]
    fn super_inside_an_inline_module_is_the_same_file() {
        assert!(siblings("mod shadow { use super::{Color, Shadow}; }").is_empty());
        assert_eq!(siblings("mod a { use super::super::theme::X; }"), ["theme"]);
    }

    #[test]
    fn refuses_paths_that_leave_the_folder() {
        assert!(Uses::read("use crate::theme::Tokens;").is_err());
        assert!(Uses::read("use super::super::theme::Tokens;").is_err());
        assert!(Uses::read("pub(crate) fn f() {} // crate::theme").is_ok());
    }
}
