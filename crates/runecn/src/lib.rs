//! shadcn/ui's look and feel for Rune.
//!
//! [`ui`] is like `components/ui/` in a shadcn app: one file per component, with the theme and font
//! they use. The files are copied into an app and owned there, so they depend on Rune and on each
//! other (`super::theme`), never on anything outside the folder.

pub mod ui;

pub use ui::theme;
