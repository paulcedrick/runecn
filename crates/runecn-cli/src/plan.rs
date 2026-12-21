//! Every change to an app, worked out before any of it is written.

use std::fs;
use std::path::{MAIN_SEPARATOR, Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, ensure};

pub struct Plan {
    root: PathBuf,
    pub changes: Vec<Change>,
    /// Why nothing can be written.
    pub problems: Vec<String>,
}

pub struct Change {
    path: PathBuf,
    what: &'static str,
    note: String,
    after: Vec<u8>,
}

impl Plan {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_owned(),
            changes: Vec::new(),
            problems: Vec::new(),
        }
    }

    pub fn push(
        &mut self,
        path: PathBuf,
        what: &'static str,
        note: String,
        after: impl Into<Vec<u8>>,
    ) {
        self.changes.push(Change {
            path,
            what,
            note,
            after: after.into(),
        });
    }

    /// A path as the user would write it: `src/main.rs`, or `../Cargo.toml` for a workspace's. With
    /// `/` on Windows too, where the parts we join would otherwise mix both kinds.
    pub fn show(&self, path: &Path) -> String {
        for (up, dir) in self.root.ancestors().enumerate() {
            if let Ok(inside) = path.strip_prefix(dir) {
                let inside = inside.display().to_string();
                return "../".repeat(up) + &inside.replace(MAIN_SEPARATOR, "/");
            }
        }
        path.display().to_string()
    }

    pub fn print(&self) {
        let width = self.changes.iter().map(|c| self.show(&c.path).len()).max();
        for change in &self.changes {
            let path = self.show(&change.path);
            let line = format!(
                "  {:<7} {path:<width$}  {}",
                change.what,
                change.note,
                width = width.unwrap_or(0)
            );
            println!("{}", line.trim_end());
        }
    }

    /// Shows the changes line by line, as `git diff` would after writing them.
    pub fn diff(&self) -> Result<()> {
        let dir = tempfile::tempdir()?;
        for change in &self.changes {
            // Only a workspace's Cargo.toml is outside the app.
            let outside =
                || Path::new("workspace").join(change.path.file_name().unwrap_or_default());
            let path = change.path.strip_prefix(&self.root);
            let path = path.map_or_else(|_| outside(), Path::to_owned);
            let before = fs::read(&change.path).ok();
            for (side, text) in [("a", before.as_ref()), ("b", Some(&change.after))] {
                let path = dir.path().join(side).join(&path);
                if let (Some(text), Some(dir)) = (text, path.parent()) {
                    fs::create_dir_all(dir)?;
                    fs::write(&path, text)?;
                }
            }
        }
        // Either side can have no files at all.
        fs::create_dir_all(dir.path().join("a"))?;
        fs::create_dir_all(dir.path().join("b"))?;
        let status = Command::new("git")
            .args([
                "-c",
                "core.autocrlf=false",
                "diff",
                "--no-index",
                "--no-prefix",
                "a",
                "b",
            ])
            .current_dir(dir.path())
            .status()
            .context("can't run git; is it installed?")?;
        // 1 means that there are differences.
        ensure!(matches!(status.code(), Some(0 | 1)), "git diff failed");
        Ok(())
    }

    pub fn write(&self) -> Result<()> {
        for change in &self.changes {
            let shown = || format!("can't write {}", self.show(&change.path));
            if let Some(dir) = change.path.parent() {
                fs::create_dir_all(dir).with_context(shown)?;
            }
            fs::write(&change.path, &change.after).with_context(shown)?;
        }
        Ok(())
    }
}
