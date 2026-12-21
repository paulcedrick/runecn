//! The runecn gallery: the theme's tokens and every component, in light and dark.
//!
//! `cargo run` opens the window. `cargo run -- --snap out.png --scene button-dark` renders a
//! scene to a PNG with no display.

mod form_pages;
mod icons;
mod layout;
mod new_project;
mod pages;
mod view;

use rune::{AppSpec, Image, ImageCache, TextEdit, Waker};

pub struct State {
    /// A name from `pages::PAGES`.
    pub page: &'static str,
    /// `None` follows the system.
    pub dark: Option<bool>,
    pub presses: u32,
    pub project: TextEdit,
    pub submitted: String,
    /// The open dialog, by its trigger's key.
    pub dialog: Option<&'static str>,
    pub name: TextEdit,
    pub username: TextEdit,
    /// The open select, by its key.
    pub select: Option<&'static str>,
    pub fruit: Option<String>,
    pub timezone: Option<String>,
    pub form: form_pages::Form,
    images: Option<Images>,
    /// Drawing one scene to a file, so its pictures have to be ready.
    scene: bool,
}

impl State {
    fn new() -> Self {
        Self {
            page: "button",
            dark: None,
            presses: 0,
            project: TextEdit::default(),
            submitted: String::new(),
            dialog: None,
            name: TextEdit::new("Ada Lovelace"),
            username: TextEdit::new("@ada"),
            select: None,
            fruit: Some("blueberry".into()),
            timezone: Some("eat".into()),
            form: form_pages::Form::new(),
            images: None,
            scene: false,
        }
    }

    fn show(&mut self, page: &'static str, dark: bool) {
        (self.page, self.dark, self.scene) = (page, Some(dark), true);
        match page {
            "dialog" => self.dialog = Some("edit-profile"),
            "select" => self.select = Some("fruit"),
            "select-scroll" => self.select = Some("timezone"),
            _ => {}
        }
    }

    /// Runs after `show`.
    fn setup(&mut self, waker: Waker) {
        let images = Images::load(waker);
        if self.scene {
            for image in images.faces.iter().chain([&images.cover]) {
                image.wait().expect("a built-in picture decodes");
            }
        }
        self.images = Some(images);
    }

    pub fn images(&self) -> &Images {
        self.images.as_ref().expect("loaded in setup")
    }
}

/// Plain gradients, standing in for photos. They decode in the background, then wake the window.
pub struct Images {
    pub faces: [Image; 3],
    pub cover: Image,
}

impl Images {
    fn load(waker: Waker) -> Self {
        let cache = ImageCache::new(waker);
        Self {
            faces: [
                cache.load(include_bytes!("../assets/face-1.png").as_slice()),
                cache.load(include_bytes!("../assets/face-2.png").as_slice()),
                cache.load(include_bytes!("../assets/face-3.png").as_slice()),
            ],
            cover: cache.load(include_bytes!("../assets/cover.png").as_slice()),
        }
    }
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: pages::SCENES,
        setup: Some(State::setup),
        fonts: runecn::ui::geist::FONTS,
        families: runecn::ui::geist::FAMILIES,
        ..AppSpec::new("runecn", (880.0, 720.0), State::new, view::view)
    });
}
