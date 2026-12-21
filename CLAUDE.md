# runecn

shadcn/ui's look and feel for the Rune native UI framework. See `README.md` for commands and pinned
versions, `docs/components.md` for what to build next, `docs/parity.md` for known differences.

The goal is shadcn's model: a CLI will copy a component's source into someone's app, and they own it
from there. Write each component to be read and edited by a stranger.

## Adding a component

1. Read its source in shadcn at the pinned commit: `apps/v4/registry/bases/base/ui/<name>.tsx` for
   structure, and its "MARK" block in `apps/v4/registry/styles/style-nova.css` for looks. Take values
   from there, not from memory or from other shadcn styles: they differ a lot.
2. Write `crates/runecn/src/ui/<name>.rs` and add it to `ui/mod.rs`.
   - Behaviour comes from `rune-headless`; paint is written here. Don't wrap `rune-kit` components
     (`docs/parity.md` says why).
   - One file, depending only on Rune and `super::theme`. Use another component only where shadcn's
     source imports it, through `super::` too. Nothing in `ui/` may reach outside the folder: it gets
     copied into apps as it is.
   - Read colours from `k.ext::<Tokens>()`. If a value is missing from `ui/theme.rs`, add it under
     shadcn's name.
   - Same variant and size names as shadcn. Builder shape: `Name::new(..).option(..).build(&k)`, as
     in `rune-kit`.
   - Mark doc examples `ignore`. They name `runecn`, which an app they are copied into doesn't have.
   - Interactive components take `.state(State)` to force one look, so the gallery can show them all.
3. Add a page to `gallery/src/pages.rs`, or `form_pages.rs` for a form control. The `pages!` list in
   `pages.rs` makes the `<name>-light` and `<name>-dark` scenes.
4. Add `reference/<name>.html`, laid out like the gallery page, with shadcn's CSS for the component.
   `gallery.css` and `gallery.js` there hold the tokens, layout, Button and icons.
   Run `reference/compare.sh <name>` and look at both images. Box edges should land on the same
   pixel; only glyph and corner anti-aliasing should differ.
5. Run `cargo run -p runecn-cli -- build` after any change in `ui/` that adds a file, an import or a
   crate. It rewrites `registry.json`, which is generated: don't edit it by hand.
6. Write down what you couldn't match in `docs/parity.md`, and tick it off in `docs/components.md`.

## CSS to Rune

- A Tailwind border takes up layout space; Rune's doesn't unless you add `.border_layout()`.
- `bg-clip-padding` over a transparent border: paint the fill on an absolutely placed child, as
  Button does.
- `focus-visible:` is `.focus_ring()` and `.focus_border()`, which follow the keyboard only.
  `.outline()` always shows; use it for a forced state.
- `group-hover:` is `.hover_group_pointer()` on the parent and `.group_fill()` or `.group_opacity()`
  on the child. A group's own fill needs `.hover_fill()`; `.group_fill()` on it does nothing.
- `overflow-hidden` with rounded corners is `.clip_rounded()`, which also cuts off the element's own
  `.outline()`: put the outline on a box around it, as Card does.
- Text colour and font don't reach children. Set them on each `text()` and `icon()`.
- `underline-offset-*` counts from the baseline; Rune's `TextDecoration::offset` adds to the font's
  own underline position.

## Tests

`crates/runecn/tests/<name>.rs` drives the component through `rune::Runtime`, with no window. Run them
with `cargo test -p runecn`; plain `cargo test` only covers the gallery, which has none. Test
what a user would notice: that live hover and focus look like the forced states the gallery shows,
that presses run handlers, that disabled ones don't, that icon-only controls have a name. Looks are
checked with `reference/compare.sh`, not with tests that repeat constants.

`ElementInfo::fill` and `border_color` leave out hover and focus. Use `effective_fill`, or what was
painted in `rt.instances`.

The CLI's tests (`cargo test -p runecn-cli`) run the real `runecn` on apps in temporary folders.
`tests/app.rs` compiles one and presses the copied Button. To try the CLI by hand, make the app outside
this repository, or Cargo takes it for part of this workspace:

```sh
cd <the app> && <this repository>/target/debug/runecn add button --registry <this repository>
```

## Rune

Rune is pre-release and changes daily. Every Rune crate stays on one commit; to move it, change every
`rev` in `Cargo.toml` together, then rerun the tests and comparisons. Read the source at the pinned
commit (`docs/api-index.md`, `docs/kit-api-index.md`) rather than guessing an API.

## Architecture boundaries

@AGENTS.md
