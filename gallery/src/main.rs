//! The runecn gallery: the theme's tokens and every component, in light and dark.
//!
//! `cargo run` opens the window. `cargo run -- --snap out.png --scene button-dark` renders a
//! scene to a PNG with no display.

mod icons;
mod view;

use rune::AppSpec;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Page {
    Theme,
    #[default]
    Button,
}

#[derive(Default)]
pub struct State {
    pub page: Page,
    /// `None` follows the system.
    pub dark: Option<bool>,
    pub presses: u32,
}

fn scene(s: &mut State, page: Page, dark: bool) {
    (s.page, s.dark) = (page, Some(dark));
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[
            ("theme-light", |s| scene(s, Page::Theme, false)),
            ("theme-dark", |s| scene(s, Page::Theme, true)),
            ("button-light", |s| scene(s, Page::Button, false)),
            ("button-dark", |s| scene(s, Page::Button, true)),
        ],
        fonts: runecn::FONTS,
        families: runecn::FAMILIES,
        ..AppSpec::new("runecn", (880.0, 720.0), State::default, view::view)
    });
}
