//! shadcn/ui's look and feel for Rune.
//!
//! [`theme`] holds shadcn's tokens and maps them onto Rune's `Kit`. [`ui`] holds one file per
//! component, like `components/ui/` in a shadcn app: each is meant to be copied into an app and
//! owned there, so it depends on [`theme`] and Rune only, never on another component's internals.

pub mod theme;
pub mod ui;

/// Geist (variable), the font of shadcn's Nova style, for `AppSpec::fonts`.
pub const FONTS: &[&[u8]] = &[include_bytes!("../assets/fonts/Geist[wght].ttf")];

/// `AppSpec::families`: (sans, mono).
pub const FAMILIES: (&str, &str) = ("Geist", "ui-monospace");
