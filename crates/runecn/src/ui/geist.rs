//! Geist, the font of shadcn's Nova style.

/// For `AppSpec::fonts`.
pub const FONTS: &[&[u8]] = &[include_bytes!("geist/Geist.ttf")];

/// `AppSpec::families`: (sans, mono).
pub const FAMILIES: (&str, &str) = ("Geist", "ui-monospace");
