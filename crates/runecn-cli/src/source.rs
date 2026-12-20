//! Where components come from: a git repository, read at one commit.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail, ensure};

use crate::registry::{Item, REPO, Registry};

/// The newest commit seen on the remote's default branch, in the cached copy.
const LATEST: &str = "refs/runecn/latest";

pub struct Source {
    /// A repository on this computer: the folder given, or the cached copy of `remote`.
    repo: PathBuf,
    remote: Option<String>,
}

impl Source {
    /// `registry` is a folder or a git URL; runecn's own repository if not given.
    pub fn open(registry: Option<&str>) -> Result<Self> {
        if let Some(folder) = registry.filter(|path| Path::new(path).is_dir()) {
            return Ok(Self {
                repo: folder.into(),
                remote: None,
            });
        }
        let url = registry.map_or_else(|| format!("https://github.com/{REPO}"), str::to_owned);
        let name: String = url
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let repo = cache_dir()?.join("runecn").join(name);
        if !repo.join("HEAD").is_file() {
            fs::create_dir_all(&repo).with_context(|| repo.display().to_string())?;
            git(&repo, ["init", "--quiet", "--bare"])?;
        }
        Ok(Self {
            repo,
            remote: Some(url),
        })
    }

    /// The registry at `commit`, or at the newest one.
    pub fn snapshot(&self, commit: Option<&str>) -> Result<Snapshot<'_>> {
        match commit {
            Some(commit) => self.at(commit),
            None => self.latest(),
        }
    }

    fn latest(&self) -> Result<Snapshot<'_>> {
        if let Some(url) = &self.remote {
            if let Err(error) = self.fetch(url) {
                // Offline, the last copy is still good.
                if self.resolve(LATEST).is_err() {
                    return Err(error);
                }
                eprintln!("note: {error:#}\nUsing the copy from last time.");
            }
            return self.at(LATEST);
        }
        let dirty = git(&self.repo, ["status", "--porcelain", "--", "."])?;
        if !dirty.is_empty() {
            eprintln!(
                "note: {} has uncommitted changes, which are not used",
                self.repo.display()
            );
        }
        self.at("HEAD")
    }

    /// Brings the cached copy up to date with the remote's default branch.
    fn fetch(&self, url: &str) -> Result<()> {
        eprintln!("Fetching {url}");
        let refspec = format!("+HEAD:{LATEST}");
        git(&self.repo, ["fetch", "--quiet", "--", url, &refspec])
            .with_context(|| format!("can't fetch {url}"))?;
        Ok(())
    }

    /// Any commit, fetched if the cached copy doesn't have it.
    pub fn at(&self, rev: &str) -> Result<Snapshot<'_>> {
        let commit = match (self.resolve(rev), &self.remote) {
            (Err(_), Some(url)) => self.find(url, rev)?,
            (commit, _) => commit?,
        };
        let json = self.read(&commit, "registry.json").with_context(|| {
            format!("runecn {} is from before it had a registry", short(&commit))
        })?;
        let registry = serde_json::from_slice(&json)
            .with_context(|| format!("can't read registry.json at {}", short(&commit)))?;
        Ok(Snapshot {
            source: self,
            commit,
            registry,
        })
    }

    /// A commit the cached copy doesn't have yet. Only the newest history can turn a short hash into
    /// a commit; a branch, or a full hash outside that history, has to be asked for.
    fn find(&self, url: &str, rev: &str) -> Result<String> {
        self.fetch(url)?;
        self.resolve(rev).or_else(|_| {
            git(&self.repo, ["fetch", "--quiet", "--", url, rev])
                .with_context(|| format!("can't get {rev} from {url}"))?;
            self.resolve("FETCH_HEAD")
        })
    }

    /// The full hash of a commit this repository has.
    fn resolve(&self, rev: &str) -> Result<String> {
        let commit = format!("{rev}^{{commit}}");
        let args = ["rev-parse", "--verify", "--quiet", "--end-of-options"];
        let hash = git(&self.repo, args.into_iter().chain([commit.as_str()]))
            .map_err(|_| anyhow!("there is no commit {rev}"))?;
        Ok(String::from_utf8(hash)?.trim().to_owned())
    }

    /// A file's exact bytes at a commit.
    fn read(&self, commit: &str, path: &str) -> Result<Vec<u8>> {
        git(&self.repo, ["show", &format!("{commit}:{path}")])
    }
}

/// The registry at one commit.
pub struct Snapshot<'a> {
    pub source: &'a Source,
    pub commit: String,
    pub registry: Registry,
}

impl Snapshot<'_> {
    pub fn item(&self, name: &str) -> Option<&Item> {
        self.registry.items.iter().find(|item| item.name == name)
    }

    /// `names` and everything they need, each once, in registry order.
    pub fn resolve(&self, names: &[String]) -> Result<Vec<&Item>> {
        let mut wanted = BTreeSet::new();
        let mut todo: Vec<&str> = names.iter().map(String::as_str).collect();
        while let Some(name) = todo.pop() {
            let Some(item) = self.item(name) else {
                bail!("there is no component called `{name}`; `runecn list` shows them all");
            };
            if wanted.insert(name) {
                todo.extend(item.needs());
            }
        }
        let items = self.registry.items.iter();
        Ok(items
            .filter(|item| wanted.contains(item.name.as_str()))
            .collect())
    }

    pub fn read(&self, path: &str) -> Result<Vec<u8>> {
        self.source.read(&self.commit, path)
    }
}

/// The first characters of a commit's hash, as people write them.
pub fn short(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}

/// Runs git in `dir` and returns what it printed.
pub fn git<S: Into<OsString>>(dir: &Path, args: impl IntoIterator<Item = S>) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args.into_iter().map(Into::into))
        // Set when runecn is started from a git hook, and would send git to the app's repository.
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .output()
        .context("can't run git; is it installed?")?;
    ensure!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    Ok(output.stdout)
}

fn cache_dir() -> Result<PathBuf> {
    let set = |name| std::env::var_os(name).filter(|value| !value.is_empty());
    if let Some(dir) = set("XDG_CACHE_HOME").or_else(|| set("LOCALAPPDATA")) {
        return Ok(dir.into());
    }
    let home = std::env::home_dir().context("can't find your home folder")?;
    Ok(home.join(if cfg!(target_os = "macos") {
        "Library/Caches"
    } else {
        ".cache"
    }))
}
