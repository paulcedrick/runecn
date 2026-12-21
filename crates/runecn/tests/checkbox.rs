//! Checkbox pressed with a pointer and a keyboard, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, col, text};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::button::Button;
use runecn::ui::checkbox::Checkbox;

#[derive(Default)]
struct App {
    checked: bool,
    dark: bool,
    look: Option<State>,
    invalid: bool,
    indeterminate: bool,
    disabled: bool,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(s.dark);
    let mut checkbox = Checkbox::new(s.checked)
        .indeterminate(s.indeterminate)
        .labelled_by("label")
        .description("You can change this later.")
        .invalid(s.invalid)
        .disabled(s.disabled)
        .on_checked_change(|s: &mut App, checked| s.checked = checked);
    if let Some(look) = s.look {
        checkbox = checkbox.state(look);
    }
    col()
        .items_start()
        .padding(40.0)
        .gap(40.0)
        .child(text("Share usage").key("label"))
        .child(checkbox.build(&k).key("box"))
        .child(Button::new("Next").build(&k).key("next"))
}

fn start(app: App) -> Runtime<App> {
    let dark = app.dark;
    run(app, view, (320.0, 240.0), dark)
}

#[test]
fn a_press_on_it_or_just_outside_and_space_toggle_it() {
    let mut rt = start(App::default());
    let [x, y, w, h] = element(&rt, "box").unwrap().rect;
    assert_eq!([w, h], [16.0, 16.0]);
    click_at(&mut rt, (x + 8.0, y + 8.0));
    assert!(rt.state.checked);
    // shadcn's box takes presses 12 points to each side and 8 above and below.
    click_at(&mut rt, (x + w + 11.0, y + h + 7.0));
    assert!(!rt.state.checked, "pressed just outside");
    press(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.checked, "the press left focus on it");
    click_at(&mut rt, (x + w + 14.0, y + 8.0));
    assert!(rt.state.checked, "pressed too far away");
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Text(" ".into()));
    assert!(!rt.state.checked, "Space");
    press(&mut rt, Key::Enter);
    assert!(!rt.state.checked, "Enter is for submitting a form");
}

#[test]
fn keyboard_focus_paints_the_focus_look_the_gallery_shows_and_a_press_does_not() {
    for (dark, checked, invalid) in [
        (false, false, false),
        (true, false, false),
        (false, true, false),
        (true, true, false),
        (false, false, true),
        (true, true, true),
    ] {
        let app = || App {
            dark,
            checked,
            invalid,
            ..App::default()
        };
        let case = format!("dark: {dark}, checked: {checked}, invalid: {invalid}");
        let rest = borders(&start(app()));
        let forced = borders(&start(App {
            look: Some(State::Focus),
            ..app()
        }));
        // An invalid box keeps its red look when focused, as shadcn's does.
        assert_eq!(forced == rest, invalid, "{case}");

        let mut tabbed = start(app());
        press(&mut tabbed, Key::Tab);
        assert_eq!(borders(&tabbed), forced, "{case}");

        let mut clicked = start(app());
        click(&mut clicked, "box");
        click(&mut clicked, "box");
        assert_eq!(borders(&clicked), rest, "{case}");
    }
}

#[test]
fn a_disabled_box_is_skipped_by_tab_ignores_presses_and_looks_faded() {
    let mut rt = start(App {
        disabled: true,
        ..App::default()
    });
    click(&mut rt, "box");
    press(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("next"));
    assert!(!rt.state.checked);
    assert!(spoken(&mut rt, "box").unwrap().is("disabled"));
    assert_eq!(element(&rt, "box").unwrap().layer_opacity, 0.5);
}

#[test]
fn screen_readers_hear_its_label_its_help_and_each_state() {
    let states = |app| {
        let mut rt = start(app);
        let spoken = spoken(&mut rt, "box").unwrap();
        assert_eq!(spoken.role(), "check-box");
        assert_eq!(spoken.name(), "Share usage");
        assert_eq!(spoken.description(), "You can change this later.");
        ["checked", "unchecked", "mixed", "invalid"].map(|s| spoken.is(s))
    };
    assert_eq!(states(App::default()), [false, true, false, false]);
    assert_eq!(
        states(App {
            checked: true,
            invalid: true,
            ..App::default()
        }),
        [true, false, false, true]
    );
    assert_eq!(
        states(App {
            indeterminate: true,
            ..App::default()
        }),
        [false, false, true, false]
    );
}
