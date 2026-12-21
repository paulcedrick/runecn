# runecn

[shadcn/ui](https://ui.shadcn.com)'s look and feel for native apps, in Rust, on
[Rune](https://github.com/anomalyco/rune).

> [!WARNING]
> **In progress.** This is an early experiment. It has 26 components so far, and APIs will change
> without notice. Rune itself is pre-release.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/gallery-dark.png">
  <img alt="The runecn gallery: three cards with buttons, one of them with a picture" src="docs/images/gallery-light.png">
</picture>

The question it is trying to answer: can something like shadcn/ui exist for a native UI framework?
It uses shadcn's own model: a CLI copies a component's source into your app and you own it from there. It starts by rebuilding shadcn's foundational components and checking how closely they
match the originals.

## Status

| Part | State |
| --- | --- |
| Theme: shadcn's Nova style, neutral, light and dark | Done |
| Button: 6 variants, 4 sizes, icons, hover, press, focus, disabled | Done |
| Badge, Separator, Label, Kbd, Card, Alert, Skeleton, Spinner, Avatar, Aspect Ratio, Empty | Done |
| Input, Dialog, Select | Done |
| Textarea, Field, Checkbox, Switch, Radio Group, Toggle, Toggle Group, Slider, Progress, Button Group, Input Group | Done |
| Tabs, Collapsible, Accordion, Scroll Area | Next |
| Other overlays: Popover, Menu, Toast and others | Planned |
| Larger pieces: Table, Calendar, Sidebar and others | Planned |
| CLI that copies components into an app | Done, tried on Linux only. [How it works](docs/registry.md) |

[docs/components.md](docs/components.md) is the full checklist, in build order.
[docs/parity.md](docs/parity.md) compares each component with shadcn's pixel by pixel and lists what
still differs. So far the gallery has only been rendered without a display, on Linux; it hasn't been tried
in a desktop window yet.

## Add components to your app

Install the CLI. You need `git`, and Rust through [rustup](https://rustup.rs):

```sh
cargo install --locked --git https://github.com/paulcedrick/runecn runecn-cli
```

Then, in an app made with `rune new`:

```sh
runecn add button
```

That copies Button into `src/ui/`, with the theme and font it uses, adds the Rune crates it needs to
`Cargo.toml`, and runs `cargo check`. The files are yours to edit.

| Command | Does |
| --- | --- |
| `runecn list` | Shows the components, and which ones your app has |
| `runecn add badge card` | Copies components and what they need |
| `runecn add badge --dry-run` | Shows which files would change |
| `runecn diff` | Shows what is newer than your copies, line by line |
| `runecn update` | Brings your copies up to date and keeps your edits |

If you and runecn changed the same lines, `add` and `update` stop and write nothing. `runecn.toml`
records which version each file came from, so commit it with your app.

With Rune's own CLI installed, `rune cn add button` does the same.

## What using it looks like

```rust
use crate::ui::{button::{Button, ButtonVariant}, theme};

let k = theme::kit(false); // true for dark

Button::new("Save").on_press(|s: &mut App| s.saved = true).build(&k);
Button::icon(&ARROW_UP, "Submit").variant(ButtonVariant::Outline).build(&k);
```

## What's in here

| Path | Holds |
| --- | --- |
| `crates/runecn/src/ui/` | One file per component |
| `crates/runecn/src/ui/theme.rs` | shadcn's tokens, and the Rune `Kit` made from them |
| `crates/runecn/src/ui/geist.rs` | The Geist font |
| `registry.json` | What each component needs, generated from its source by `runecn build` |
| `crates/runecn-cli/` | The `runecn` command, which copies components into an app |
| `gallery/` | An app showing the theme and every component |
| `reference/` | shadcn's own CSS for each component as a web page, and a script to compare against it |

## Run the gallery

You need Rust through [rustup](https://rustup.rs); the toolchain version comes from
`rust-toolchain.toml`. Linux also needs `libwayland-client` (`libwayland-client0` on Debian and
Ubuntu) to open a window.

```sh
cargo run
```

## Render without a display

```sh
cargo run -- --snap button-dark.png --scene button-dark --settle
cargo run -- --snap theme-light.png --scene theme-light --settle --size 880x960
```

Every page has a `-light` and a `-dark` scene: `card-light`, `aspect-ratio-dark`. This needs no GPU.
`cargo run -- --help` lists the other flags, such as `--script` for scripted input.

## Compare with shadcn

```sh
reference/compare.sh button
```

Writes `target/compare/button-light.png` and `button-dark.png`: shadcn in Chromium, runecn in Rune,
then the difference. Set `CHROMIUM` if Chromium or Chrome isn't on your `PATH`.

## Checks

GitHub Actions runs two workflows:

| Workflow | When | What |
| --- | --- | --- |
| [Check](.github/workflows/check.yml) | Every pull request, and every push to `main` | Formatting and clippy on Linux; all tests on Linux, macOS and Windows |
| [Newest Rune](.github/workflows/newest-rune.yml) | Daily, or by hand from the Actions tab | All tests on the newest Rune commit, and a new `rune new` app with every component added |

The same checks on your machine:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

**When Newest Rune fails**, the run's summary names the Rune commit and says which side broke:

- **Rune itself failed to build.** There is nothing to fix here. Wait for the next run, or report it to
  Rune if it lasts.
- **runecn failed on it.** New users are hitting this now. On a branch, move to that commit with
  `rune pins sync --rev <commit>`, from Rune's CLI, and `cargo run -p runecn-cli -- build`. Then fix
  what `cargo test --workspace` shows, and update the commit under [Versions](#versions).

The workflow never changes the pinned commit itself. GitHub turns daily runs off after 60 days without
activity in the repository; turn them back on from the Actions tab.

## Versions

- Rune: `587c2ec8fe121739e8c9bc3b48549c00f2b4f5d0` (branch `dev`, 2026-12-20). Every Rune crate is
  pinned to it in `Cargo.toml`.
- shadcn/ui: `b37b8de86abf8da35698ac8a0249118959330ed6` (2026-12-18, CLI 4.24.1), style Nova, base
  colour neutral, on Base UI. That is what `shadcn init --defaults` installs.

## License

[MIT](LICENSE). The font and icons have their own licenses, listed below.

## Credits

The design, and the values in the theme and components, come from
[shadcn/ui](https://github.com/shadcn-ui/ui), under the MIT License. The Geist font is under the SIL
Open Font License (`crates/runecn/src/ui/geist/OFL.txt`). The gallery's icons are from
[Lucide](https://lucide.dev), under the ISC License.

runecn is not affiliated with shadcn/ui or Rune.
