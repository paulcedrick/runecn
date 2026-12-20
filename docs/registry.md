# The registry

How someone will run one command and get a component's source, and everything it needs, in their own
app. The design is agreed and was tested with a throwaway script. Steps 1 to 6 of the
[build order](#build-order) are done: everything here works except what needs the repo to be public.

```
runecn add button

  git fetch runecn        read registry.json       plan every write        write, then check
 ┌──────────────────┐    ┌───────────────────┐    ┌──────────────────┐    ┌──────────────────┐
 │ any commit, from │───▶│ button            │───▶│ new file: create │───▶│ src/ui/*.rs      │
 │ GitHub or a      │    │  └ needs theme    │    │ untouched: update│    │ mod ui;          │
 │ local folder     │    │ crates: headless, │    │ edited: merge    │    │ Cargo.toml       │
 │                  │    │  kit-core         │    │ conflict: stop,  │    │ runecn.toml      │
 └──────────────────┘    └───────────────────┘    │  write nothing   │    │ cargo check      │
                                                  └──────────────────┘    └──────────────────┘
```

Three rules hold the rest together:

1. **The file you get is the file in this repo, byte for byte.** Nothing is rewritten on copy, so
   comparing, updating and reading the source on GitHub all work on the same text.
2. **`runecn.toml` records the commit each file came from.** That is all it takes to tell your edits
   from ours later.
3. **The CLI never changes your Rune version.**

## Decisions

| | Question | Decision | Main alternative |
| --- | --- | --- | --- |
| 1 | Item format | shadcn's `registry.json`, with Rust details under `meta.rune` | Our own format |
| 2 | Editing a project | Plan everything first; stop on a conflict | Ask about each file, as shadcn does |
| 3 | Finding the theme | Move it to `ui/theme.rs` and import `super::theme` | Keep `crate::theme`, rewrite when needed |
| 4 | Rune versions | Use the app's commit, warn, run `cargo check` | Refuse unless the commits match |
| 5 | Hosting and fetching | This GitHub repo, read with `git` | JSON files on a website |
| 6 | Staying in step | Generate `registry.json` from the source | Write it by hand |
| 7 | Command | `runecn add button`, also `rune cn add button` | Only a Rune subcommand |
| 8 | Updating | Three-way merge with `runecn update` | Show a diff, as shadcn does |

### 1. What an item looks like

Use shadcn's [item schema][item]. Its `registry:item` type with `registry:file` files is meant for
any kind of project, and `meta` is a free-form field. In return, `shadcn view`, `search` and its MCP
server can read our registry without any work from us.

| What | Where it goes |
| --- | --- |
| Source files | `files`, with a `target` such as `~/src/ui/button.rs` |
| Other components, the theme | `registryDependencies` |
| Crates and their features | `meta.rune.crates` |
| The Rune commit it was tested on | `meta.rune.rev` |
| Fonts and other binary files | `meta.rune.assets` |
| Theme tokens | Nothing per component: they live in the `theme` item |
| Icons | Nothing: a component that needs one holds it as a `static`, as Spinner does |

Three traps in the format:

- `dependencies` means npm packages. A crate listed there would be installed from npm.
- A bare name in `registryDependencies` means shadcn's own item, so `theme` has to be written
  `paulcedrick/runecn/theme`.
- Files are handled as text. shadcn's CLI damaged the Geist font in the spike, which is why binary
  files are listed under `meta.rune.assets`, where only our CLI looks.

*Alternative: our own format.* It would read a little better, but we would have to build the viewing,
searching and agent support ourselves.

### 2. What `init` and `add` do

`add` runs `init` first if there is no `runecn.toml`, so one command is enough in a new app.

| Step | `init` | `add button` |
| --- | --- | --- |
| Files | `src/ui/theme.rs`, `src/ui/geist.rs` and the font with its licence | `src/ui/button.rs`, and any missing component it uses |
| `src/ui/mod.rs` | Creates it, with `#![allow(dead_code)]` | Appends `pub mod button;` |
| `src/main.rs`, `src/lib.rs` | Adds `mod ui;` after the last `mod` line of each one that exists | – |
| `Cargo.toml` | Adds `rune-kit-core` | Adds `rune-headless` |
| `runecn.toml` | Creates it | Records the commit |
| Last | Prints the `fonts` and `families` lines for `AppSpec` | Runs `cargo check` |

`src/ui/` is where `rune new` already looks for files to hot patch.

**Editing `Cargo.toml`.** Use the `toml_edit` crate, which keeps comments and layout. Each new Rune
crate copies the source of the app's own `rune` line, whether that is a commit, a branch, a path or
`workspace = true`. Never write a commit of our own. `cargo add` nearly does this, but it also writes
`version = "0.0.1"`, which would stop resolving once Rune changes its version number.

**Editing `mod` lines.** Only insert after an existing `mod` line. If there is none, print the line for
the user to add. Putting it at the top breaks files that start with `//!` or `#![...]`.

**When a file already exists:**

| The file is | `add` does |
| --- | --- |
| The same as the new one | Nothing |
| As we wrote it, and we have a newer one | Replaces it |
| Edited by the user | Merges the new changes into it |
| Edited on the same lines we changed | Stops and writes nothing |
| Not from runecn | Stops and writes nothing |

`--dry-run` shows the plan. All reading and merging happens before the first write.

`--overwrite` takes our version of the components named in the command, and only those. `add badge
--overwrite` still merges the theme, so nobody loses their colours by accident.

Line endings are not an edit: a file that Git for Windows checked out with `\r\n` counts as untouched, and
keeps them.

*Alternative: ask "overwrite?" for each file.* That is shadcn's way. It can't tell an edited file from
an old one, because it doesn't record where files came from.

### 3. How copied source finds the theme

`crate::theme` works unchanged if the theme is at `src/theme.rs`. It stops working anywhere else, and
`theme.rs` is a name many apps already use.

Move the theme into `ui/` and import it as `super::theme`. Components reach each other the same way:
`super::button::Button`. The folder then works wherever it is put, needs one `mod ui;` line, and can't
clash with the app's own theme.

In this repo that meant:

- `src/theme.rs` became `src/ui/theme.rs`, and components import `super::theme`.
- The font and the `FONTS` and `FAMILIES` constants moved from `lib.rs` to `src/ui/geist.rs` and
  `src/ui/geist/`. The theme then compiles without the font, so an app can use another one.
- `lib.rs` re-exports `theme`, so `runecn::theme` still works for the gallery and tests.
- Doc examples are marked `ignore`. They say `use runecn::...`, which fails `cargo test` in an app that
  has a `lib.rs`.

All 12 components and their tests passed after this change in a scratch copy.

*Alternative: keep `crate::theme`.* No change here, but the CLI has to rewrite paths for any app that
needs the theme elsewhere, and rule 1 is lost for those apps.

### 4. Rune versions

A different commit is the normal case. `rune new` pins whatever `dev` is at that minute, and `dev` had
about 2,500 commits in the week before this was written.

So `add` uses the app's commit. If it isn't the one the component was tested on, `add` says so, copies
the files, and lets `cargo check` decide. If that fails, it offers two ways out:

- `rune pins sync --rev <tested commit>`, to move the app to the commit we tested.
- `runecn add button --at <runecn commit>`, to take an older version of the component.

If the commits do match, it says that instead, because neither would help. The app's commit comes from its
`rune` line, or from `Cargo.lock` when that line names a branch or a tag.

*Alternative: refuse unless the commits match.* Safe, but it would refuse almost everyone, including an
app made a minute ago, for changes that rarely matter.

### 5. Hosting and fetching

The registry is this repository. The CLI keeps a small copy in the user's cache folder and reads files
at a commit with `git show`. Rune's own CLI gets Rune's manifest in a similar way.

`git` brings the user's existing GitHub login, has no API limits, handles binary files, and can fetch
any old commit, which updates need. Without a connection, it uses the copy from last time.

`--registry <folder or git URL>` reads from somewhere else, such as a local clone with changes that
aren't pushed. Only committed changes count, because an app records the commit.

| | Private, as now | Public |
| --- | --- | --- |
| People with access to the repo | Works | Works |
| Everyone else | – | Works |
| `shadcn view paulcedrick/runecn/button` | Through the GitHub CLI's login | Works |
| `cargo install --git` for the CLI | With access | Works |

The repo goes public under the MIT licence once `add` works. Until it has a licence, nobody has
permission to use what they copy.

*Alternative: publish JSON files on a website.* shadcn's main registry does this. It means a site to run,
it can't serve the private repo without its own login, and text JSON can't hold the font.

### 6. Keeping entries in step

`registry.json` sits at the root of the repo and is generated. Everything in it is already in the source:

| Field | Read from |
| --- | --- |
| `name`, `files` | The file name in `ui/` |
| `title` | The first `//!` line |
| `registryDependencies` | `use super::...` |
| `meta.rune.crates` | `use rune_...`, with features from `crates/runecn/Cargo.toml` |
| `meta.rune.assets` | The folder with the component's name |
| `meta.rune.rev` | The workspace `Cargo.toml` |

`runecn build` writes it, and a test fails if the committed file is out of date. Imports are read from
the parsed tokens rather than by matching text, so grouped imports aren't missed and comments don't
count. `build` also stops if a component reaches outside `ui/` or uses a crate that isn't Rune's.

*Alternative: write it by hand.* Fine for one component, and wrong soon after.

### 7. The command

`runecn add button`, from a program called `runecn`. It works without Rune's CLI and is the name people
will look for.

Install the same program as `rune-cn` too. `rune` runs any `rune-<name>` program it finds, so
`rune cn add button` works and `rune --list` shows it. `rune` passes the app's folder and Rune commit in
`RUNE_WORKSPACE_ROOT` and `RUNE_PINNED_REV`. Plain `runecn` has to find them itself, so both names do it
the same way.

*Alternative: only a Rune subcommand.* It fits Rune's advice for component libraries, but everyone
would need Rune's CLI, and `rune runecn add` reads badly.

### 8. Updating later

`runecn update button` merges three versions: the file as we first wrote it, the user's file, and the
newest one. `runecn diff button` shows the same without writing. The first version comes from git, using
the commit in `runecn.toml`.

**A component and the things it uses always come from the same runecn commit.** Badge shows why: it uses
`underline_on_hover`, which was added to the theme after Button. Adding Badge to an app with the first
theme fails to compile. So `add badge` also merges the newer theme in, keeping the user's colours.

Button then has a newer theme than it was tested with. Nobody asked for Button to change, so `add badge`
leaves it, and says to run `runecn update button` if Button has a newer version too.

`runecn update` without names updates everything. A component whose file was deleted counts as removed,
and isn't brought back.

*Alternative: only show a diff.* That is what shadcn does, with the advice to ask an agent to merge. A
merge is little extra work here, because rule 1 keeps the first version available.

## Example: Button

Generated from the source, in the layout from decision 3, and accepted by shadcn's
`registry validate`:

```json
{
  "name": "button",
  "type": "registry:item",
  "title": "Button",
  "registryDependencies": ["paulcedrick/runecn/theme"],
  "files": [
    {
      "path": "crates/runecn/src/ui/button.rs",
      "type": "registry:file",
      "target": "~/src/ui/button.rs"
    }
  ],
  "meta": {
    "rune": {
      "rev": "587c2ec8fe121739e8c9bc3b48549c00f2b4f5d0",
      "crates": {
        "rune-headless": {},
        "rune-kit-core": { "default-features": false }
      }
    }
  }
}
```

After `runecn add button` in a new app, `src/ui/` holds `mod.rs`, `theme.rs`, `geist.rs`, `geist/` and
`button.rs`, and two tracked files have changed:

```diff
 # Cargo.toml
 rune = { git = "https://github.com/anomalyco/rune", rev = "4dcea31…" }
+rune-headless = { git = "https://github.com/anomalyco/rune", rev = "4dcea31…" }
+rune-kit-core = { git = "https://github.com/anomalyco/rune", rev = "4dcea31…", default-features = false }

 // src/main.rs
 mod view;
+mod ui;
```

`runecn.toml` is new:

```toml
dir = "src/ui"

[installed]
button = "<runecn commit>"
geist = "<runecn commit>"
theme = "<runecn commit>"
```

## What the spike showed

Apps were made with `rune new`, changed by a script that follows the steps above, and rendered without a
display on Linux. Button looked right and its press handler ran.

**What held up**

- The theme and Button compile in a new app with no edits, on a Rune commit newer than ours.
- Merging real changes from this repo into an edited theme and an edited Button gave no conflicts, and
  the result compiled. A real conflict stopped the script with nothing written.
- `rune check --pins-only` and `rune pins sync` accept the added crates.
- An app's own `src/theme.rs` was left alone.
- shadcn's CLI (4.24.1) accepted the generated registry and copied the `.rs` files exactly. This was
  tried from local files, not from GitHub.

**What broke, and the answer**

| What happened | Answer |
| --- | --- |
| Badge doesn't compile against an older theme | Update what a component uses along with it |
| The font was left behind, so text fell back to another typeface | `geist` is its own item |
| 11 compiler warnings about unused code from using one Button | `#![allow(dead_code)]` in `ui/mod.rs` |
| `rune new --android` has both `main.rs` and `lib.rs`, and needs `mod ui;` in each | Edit every crate root |
| Doc examples fail `cargo test` in an app with a `lib.rs` | Mark them `ignore` |
| shadcn's CLI turned the 169 KB font into a broken file | Binary files go in `meta.rune.assets` |

**How far apart Rune versions can be.** The same files, checked against older commits:

| Rune commit from | Result |
| --- | --- |
| 20 Dec, newer than ours | Compiles |
| 19, 17, 15 and 13 Dec | Compiles |
| 11 Dec | Fails: `KitExt` didn't exist yet |
| 6 Dec and before | Fails: `rune-kit-core` didn't exist yet |

This covers compiling Button and the theme, not whether they look the same.

**Not tested in the spike:** macOS and Windows, a desktop window, hot patching the copied files, and the
`workspace = true` and path forms of the `rune` line. The finished CLI has since been tried with both
forms, and with `rune new --android`: each app compiled.

## First version

**In:** `init`, `add`, `diff`, `update`, `list` and `build`; `--dry-run`, `--overwrite` and `--at`; this
registry or a local folder; one app crate at a time.

**Left out:**

- Other people's registries. The `owner/repo/item` form leaves room for them.
- A website and an MCP server. shadcn's tools can read the registry meanwhile.
- A choice of base colour or style. There is only one so far.
- Removing a component. Delete the file and its `mod` line.
- Finding the best runecn commit for an app's Rune version automatically.
- crates.io. `cargo install --git` is enough until Rune has releases to build on.

## Build order

1. Rearrange `ui/` as in decision 3, and update `CLAUDE.md` to match.
2. Add `crates/runecn-cli` with `build`, commit the generated `registry.json`, and add the test that
   keeps it current.
3. Write `init` and `add` for a clean app, with `--dry-run`. Test them by making an app and running
   `cargo check` on it.
4. Add merging: `update`, `diff`, and the existing-file rules for `add`.
5. Handle Rune versions: the warning, `--at`, and the advice when `cargo check` fails.
6. Add the `rune-cn` name and the install steps in the README.
7. Add the MIT licence, then make the repo public.
8. Set up a daily check that the registry still builds on the newest Rune commit.

Steps 1 to 6 work while the repo is private.

## Sources

- shadcn at `b37b8de`: `packages/registry/src/registry/schema.ts`,
  `packages/registry/src/updaters/update-files.ts`, and the docs for the [CLI][cli],
  [`components.json`][config], [registry items][item] and [GitHub registries][github].
- Rune at `587c2ec`: `external.rs`, `new.rs`, `pins.rs` and `pins_sync/` in `crates/rune-cli/src`, and
  "Third-party component libraries" in `crates/rune-kit/README.md`.
- [dither-kit-rune][dither] at `bd59dfd`. Its `add` copies a short usage example and prints the
  dependencies to add by hand; the components stay in a crate. Its `mod` line handling is the same idea
  as ours.

[cli]: https://ui.shadcn.com/docs/cli
[config]: https://ui.shadcn.com/docs/components-json
[item]: https://ui.shadcn.com/docs/registry/registry-item-json
[github]: https://ui.shadcn.com/docs/registry/github
[dither]: https://github.com/ufraaan/dither-kit-rune
