//! Input typed into and submitted, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, TextEdit, col, text};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::input::Input;

#[derive(Default)]
struct App {
    edit: TextEdit,
    dark: bool,
    look: Option<State>,
    invalid: bool,
    disabled: bool,
    changes: u32,
    submitted: Option<String>,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(s.dark);
    let mut input = Input::new(&s.edit)
        .placeholder("you@example.com")
        .labelled_by("label")
        .description("Use your work address.")
        .invalid(s.invalid)
        .disabled(s.disabled)
        .on_edit(|s: &mut App| &mut s.edit)
        .on_change(|s: &mut App, _| s.changes += 1)
        .on_submit(|s: &mut App, _| s.submitted = Some(s.edit.text.clone()));
    if let Some(look) = s.look {
        input = input.state(look);
    }
    col()
        .padding(40.0)
        .child(text("Email").key("label"))
        .child(input.build(&k).key("field"))
}

fn start(app: App) -> Runtime<App> {
    let dark = app.dark;
    run(app, view, (320.0, 160.0), dark)
}

/// Just inside the field's left or right border, on its padding.
fn edges(rt: &Runtime<App>) -> [(f32, f32); 2] {
    let [x, y, w, h] = element(rt, "field").unwrap().rect;
    [(x + 4.0, y + h / 2.0), (x + w - 4.0, y + h / 2.0)]
}

#[test]
fn a_press_on_the_padding_starts_typing_and_enter_submits() {
    let mut rt = start(App::default());
    let [left, _] = edges(&rt);
    click_at(&mut rt, left);
    type_text(&mut rt, "ada");
    assert_eq!(
        (rt.state.edit.text.as_str(), rt.state.changes),
        ("ada", 3),
        "each letter lands and is reported"
    );
    assert_eq!(rt.state.submitted, None);
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.submitted.as_deref(), Some("ada"));
    assert_eq!(rt.state.edit.text, "ada", "Enter adds no new line");
}

#[test]
fn dragging_across_the_field_selects_what_typing_replaces() {
    let mut rt = start(App {
        edit: TextEdit::new("ada"),
        ..App::default()
    });
    let [(left, y), (right, _)] = edges(&rt);
    rt.pointer_move(left, y);
    rt.pointer_down(left, y);
    rt.pointer_move(right, y);
    rt.pointer_up(right, y);
    settle(&mut rt);
    type_text(&mut rt, "g");
    assert_eq!(rt.state.edit.text, "g");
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
        click(&mut clicked, "field");
        assert_eq!(borders(&clicked), forced, "clicked, dark: {dark}");

        let mut tabbed = start(app());
        press(&mut tabbed, Key::Tab);
        assert_eq!(borders(&tabbed), forced, "tabbed, dark: {dark}");
    }
}

#[test]
fn a_disabled_field_takes_no_focus_or_text_and_looks_faded() {
    let mut rt = start(App {
        edit: TextEdit::new("ada"),
        disabled: true,
        ..App::default()
    });
    click(&mut rt, "field");
    type_text(&mut rt, "x");
    press(&mut rt, Key::Tab);
    type_text(&mut rt, "x");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.edit.text, "ada");
    assert_eq!(rt.state.submitted, None);
    assert_eq!(focused(&rt), None);
    assert!(spoken(&mut rt, "input").unwrap().is("disabled"));
    assert_eq!(element(&rt, "field").unwrap().layer_opacity, 0.5);
}

#[test]
fn screen_readers_hear_the_label_the_help_and_that_it_is_invalid() {
    let mut rt = start(App::default());
    let field = spoken(&mut rt, "input").unwrap();
    assert_eq!(field.role(), "text-input");
    assert_eq!(field.name(), "Email", "the label, not the placeholder");
    assert_eq!(field.description(), "Use your work address.");
    assert!(!field.is("invalid"));

    let mut rt = start(App {
        invalid: true,
        ..App::default()
    });
    assert!(spoken(&mut rt, "input").unwrap().is("invalid"));
}
