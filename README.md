# runecn

An experiment: can something like [shadcn/ui](https://ui.shadcn.com) exist for
[Rune](https://github.com/anomalyco/rune), a pre-release native UI framework for Rust? It starts by
rebuilding shadcn's foundational components and checking how closely they match the originals.

So far: the theme and Button. [docs/components.md](docs/components.md) has the rest in build order,
and [docs/parity.md](docs/parity.md) says how close Button is and what is still different.

| Path | Holds |
| --- | --- |
| `crates/runecn/src/theme.rs` | shadcn's tokens, and the Rune `Kit` made from them |
| `crates/runecn/src/ui/` | One file per component |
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

Scenes: `theme-light`, `theme-dark`, `button-light`, `button-dark`. This needs no GPU.
`cargo run -- --help` lists the other flags, such as `--script` for scripted input.

## Compare with shadcn

```sh
reference/compare.sh button
```

Writes `target/compare/button-light.png` and `button-dark.png`: shadcn in Chromium, runecn in Rune,
then the difference. Set `CHROMIUM` if Chromium or Chrome isn't on your `PATH`.

## Versions

- Rune: `587c2ec8fe121739e8c9bc3b48549c00f2b4f5d0` (branch `dev`, 2026-12-20). Every Rune crate is
  pinned to it in `Cargo.toml`.
- shadcn/ui: `b37b8de86abf8da35698ac8a0249118959330ed6` (2026-12-18, CLI 4.24.1), style Nova, base
  colour neutral, on Base UI. That is what `shadcn init --defaults` installs.

## Third-party files

The Geist font is under the SIL Open Font License (`crates/runecn/assets/fonts/Geist-OFL.txt`). The
gallery's icons are from Lucide, under the ISC License.
