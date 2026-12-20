//! Every change to an app, worked out before any of it is written.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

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

    /// A path as the user would write it.
    pub fn show(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .display()
            .to_string()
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
