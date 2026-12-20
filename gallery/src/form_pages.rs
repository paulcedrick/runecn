//! The form controls' pages, and what they hold between frames.

use rune::{El, TextEdit, col};
use rune_kit_core::{Kit, State as Look};
use runecn::ui::label::Label;
use runecn::ui::textarea::Textarea;

use crate::State;
use crate::view::{captioned, section};

#[derive(Default)]
pub struct Form {
    pub bio: TextEdit,
}

/// The looks a control without a hover one has.
const LOOKS: [(&str, Look, bool); 4] = [
    ("rest", Look::Rest, false),
    ("focus", Look::Focus, false),
    ("disabled", Look::Disabled, false),
    ("invalid", Look::Rest, true),
];

pub fn textarea(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let states = LOOKS.map(|(name, look, invalid)| {
        let areas = ["", "I make compilers.\nAnd tea."].map(|value| {
            Textarea::new(&TextEdit::new(value))
                .placeholder("Tell us about yourself")
                .label("Bio")
                .state(look)
                .invalid(invalid)
                .build(k)
                .w(240.0)
        });
        captioned(name, areas, k)
    });
    let tall = Textarea::new(&TextEdit::new("One\nTwo\nThree\nFour\nFive"))
        .label("Lines")
        .build(k)
        .w(240.0);
    let live = col()
        .w(320.0)
        .gap(8.0)
        .child(Label::new("Bio").build(k).key("bio-label"))
        .child(
            Textarea::new(&s.form.bio)
                .placeholder("It grows as you type")
                .labelled_by("bio-label")
                .on_edit(|s: &mut State| &mut s.form.bio)
                .build(k)
                .key("bio")
                .max_h(160.0),
        );
    col()
        .gap(32.0)
        .child(section("States", col().gap(16.0).children(states), k))
        .child(section("Grown", tall, k))
        .child(section("Live", live, k))
}
