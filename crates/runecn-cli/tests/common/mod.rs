//! A registry and an app in temporary folders, and the real `runecn` to run between them.
#![allow(dead_code, reason = "each test file uses its own part")]

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

pub const UI: &str = "crates/runecn/src/ui";

pub fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A git repository holding this repository's components as they are on disk.
pub struct Registry {
    dir: TempDir,
}

impl Registry {
    pub fn new() -> Self {
        let registry = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        copy_dir(&repo().join(UI), &registry.path().join(UI));
        fs::copy(
            repo().join("registry.json"),
            registry.path().join("registry.json"),
        )
        .unwrap();
        registry.git(&["init", "-q"]);
        registry.commit();
        registry
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Replaces text that is in a component once. Does nothing for an app until [`Self::commit`].
    pub fn edit(&self, file: &str, from: &str, to: &str) {
        edit(&self.path().join(UI).join(file), from, to);
    }

    /// Commits everything and returns the commit.
    pub fn commit(&self) -> String {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", "x"]);
        self.git(&["rev-parse", "HEAD"])
    }

    pub fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "core.autocrlf=false", "-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(self.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }
}

pub struct App {
    dir: TempDir,
}

pub struct Run {
    pub ok: bool,
    /// Everything it printed.
    pub text: String,
}

impl App {
    /// What `rune new` writes, as far as `runecn` cares.
    pub fn new() -> Self {
        let app = Self::empty();
        app.write(
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nrune = { git = \"https://github.com/anomalyco/rune\", rev = \"4dcea31\" }\n\n# Keep me.\n[profile.rune-hot]\ninherits = \"dev\"\n",
        );
        app.write(
            "src/main.rs",
            "#![forbid(unsafe_code)]\n\nmod view;\n\nfn main() {}\n",
        );
        app.write("src/view.rs", "");
        app
    }

    pub fn empty() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.path().join(file)).unwrap()
    }

    pub fn write(&self, file: &str, text: &str) {
        let path = self.path().join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn edit(&self, file: &str, from: &str, to: &str) {
        edit(&self.path().join(file), from, to);
    }

    /// Every file and what is in it, to compare before and after.
    pub fn files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        read_dir(self.path(), &mut files);
        files
    }

    /// Runs `runecn` in the app, with a `cargo check` that does nothing and passes.
    pub fn run(&self, registry: &Registry, args: &[&str]) -> Run {
        let mut command = self.command(".", args);
        command.arg("--registry").arg(registry.path());
        run(&mut command)
    }

    /// `runecn`, to be run in a folder of the app.
    pub fn command(&self, dir: &str, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_runecn"));
        command
            .args(args)
            .current_dir(self.path().join(dir))
            .env("CARGO", "true");
        command
    }
}

pub fn run(command: &mut Command) -> Run {
    let output = command.output().unwrap();
    let text = [output.stdout, output.stderr].concat();
    Run {
        ok: output.status.success(),
        text: String::from_utf8(text).unwrap(),
    }
}

fn edit(path: &Path, from: &str, to: &str) {
    let text = fs::read_to_string(path).unwrap();
    assert_eq!(text.matches(from).count(), 1, "{from:?} in {path:?}");
    fs::write(path, text.replace(from, to)).unwrap();
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let to = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_dir(&path, &to);
        } else {
            fs::copy(path, to).unwrap();
        }
    }
}

fn read_dir(dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            read_dir(&path, files);
        } else {
            files.insert(path.clone(), fs::read(path).unwrap());
        }
    }
}
