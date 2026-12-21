//! Textarea typed into, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, TextEdit, col, text};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::button::Button;
use runecn::ui::textarea::Textarea;

#[derive(Default)]
struct App {
    edit: TextEdit,
    dark: bool,
    look: Option<State>,
    invalid: bool,
    disabled: bool,
    max_h: Option<f32>,
    changes: u32,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(s.dark);
    let mut area = Textarea::new(&s.edit)
        .placeholder("Tell us about yourself")
        .labelled_by("label")
        .description("Shown on your profile.")
        .invalid(s.invalid)
        .disabled(s.disabled)
        .on_edit(|s: &mut App| &mut s.edit)
        .on_change(|s: &mut App, _| s.changes += 1);
    if let Some(look) = s.look {
        area = area.state(look);
    }
    let mut area = area.build(&k).key("area");
    if let Some(max) = s.max_h {
        area = area.max_h(max);
    }
    col()
        .padding(40.0)
        .child(text("Bio").key("label"))
        .child(area)
        .child(Button::new("Next").build(&k).key("next"))
}

fn start(app: App) -> Runtime<App> {
    let dark = app.dark;
    run(app, view, (320.0, 480.0), dark)
}

fn height(rt: &Runtime<App>) -> f32 {
    element(rt, "area").unwrap().rect[3]
}

#[test]
fn return_adds_lines_and_the_box_grows_and_shrinks_with_them() {
    let mut rt = start(App::default());
    assert_eq!(height(&rt), 64.0);
    // The blank part under the first line also starts typing.
    let [x, y, _, h] = element(&rt, "area").unwrap().rect;
    click_at(&mut rt, (x + 30.0, y + h - 6.0));
    type_text(&mut rt, "a");
    for line in ["b", "c", "d", "e"] {
        press(&mut rt, Key::Enter);
        type_text(&mut rt, line);
    }
    assert_eq!(rt.state.edit.text, "a\nb\nc\nd\ne");
    assert_eq!(rt.state.changes, 9);
    // Five 20 point lines, the padding and the border.
    assert_eq!(height(&rt), 5.0 * 20.0 + 16.0 + 2.0);
    for _ in 0..8 {
        press(&mut rt, Key::Backspace);
    }
    assert_eq!(rt.state.edit.text, "a");
    assert_eq!(height(&rt), 64.0);
}

#[test]
fn a_long_line_wraps_and_a_maximum_height_scrolls_to_the_caret() {
    let long = "one two three four five six seven eight nine ten ".repeat(6);
    let free = start(App {
        edit: TextEdit::new(&long),
        ..App::default()
    });
    assert!(height(&free) > 100.0, "{}", height(&free));

    let mut rt = start(App {
        edit: TextEdit::new(&long),
        max_h: Some(100.0),
        ..App::default()
    });
    assert_eq!(height(&rt), 100.0);
    click(&mut rt, "area");
    press_with(&mut rt, Key::End, CTRL);
    type_text(&mut rt, "!");
    assert!(
        rt.state.edit.text.ends_with("!"),
        "{:?}",
        rt.state.edit.text
    );
    assert_eq!(height(&rt), 100.0);
    let [_, y, _, h] = element(&rt, "area").unwrap().rect;
    let [_, text_y, _, text_h] = element(&rt, "input").unwrap().rect;
    let end = text_y + text_h;
    assert!(
        end > y && end <= y + h,
        "the last line, ending at {end}, is inside {y}..{}",
        y + h
    );
}

#[test]
fn tab_leaves_the_field_and_adds_nothing_to_it() {
    let mut rt = start(App::default());
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "a");
    press(&mut rt, Key::Tab);
    assert_eq!(rt.state.edit.text, "a");
    assert_eq!(focused(&rt).as_deref(), Some("next"));
}

#[test]
fn focus_from_a_press_or_tab_paints_the_focus_look_the_gallery_shows() {
    for (dark, invalid) in [(false, false), (true, false), (false, true), (true, true)] {
        let app = || App {
            dark,
            invalid,
            ..App::default()
        };
        let rest = borders(&start(app()));
        let forced = borders(&start(App {
            look: Some(State::Focus),
            ..app()
        }));
        // An invalid field keeps its red look when focused, as shadcn's does.
        assert_eq!(forced == rest, invalid, "dark: {dark}, invalid: {invalid}");

        let mut clicked = start(app());
        click(&mut clicked, "area");
        assert_eq!(borders(&clicked), forced, "clicked, dark: {dark}");

        let mut tabbed = start(app());
        press(&mut tabbed, Key::Tab);
        assert_eq!(borders(&tabbed), forced, "tabbed, dark: {dark}");
    }
}

#[test]
fn a_disabled_field_takes_no_focus_or_text_and_looks_faded() {
    let mut rt = start(App {
        disabled: true,
        ..App::default()
    });
    click(&mut rt, "area");
    type_text(&mut rt, "x");
    assert_eq!(rt.state.edit.text, "");
    assert_eq!(focused(&rt), None);
    assert!(spoken(&mut rt, "input").unwrap().is("disabled"));
    assert_eq!(element(&rt, "area").unwrap().layer_opacity, 0.5);
}

#[test]
fn screen_readers_hear_the_label_the_help_and_that_it_is_invalid() {
    let mut rt = start(App {
        invalid: true,
        ..App::default()
    });
    let field = spoken(&mut rt, "input").unwrap();
    assert_eq!(field.role(), "multiline-text-input");
    assert_eq!(field.name(), "Bio", "the label, not the placeholder");
    assert_eq!(field.description(), "Shown on your profile.");
    assert!(field.is("invalid"));
}
