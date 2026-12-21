//! Toggle pressed with a pointer and a keyboard, with no window.

mod common;

use common::*;
use rune::{Cx, El, Icon, Key, Runtime, col};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::toggle::{Toggle, ToggleVariant};

static BOLD: Icon = Icon::svg(
    "bold",
    r#"<svg viewBox="0 0 24 24"><path d="M6 12h9"/></svg>"#,
);

#[derive(Default)]
struct App {
    pressed: bool,
    dark: bool,
    look: Option<State>,
    invalid: bool,
    disabled: bool,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(s.dark);
    let mut toggle = Toggle::icon(&BOLD, "Bold", s.pressed)
        .variant(ToggleVariant::Outline)
        .invalid(s.invalid)
        .disabled(s.disabled)
        .on_pressed_change(|s: &mut App, pressed| s.pressed = pressed);
    if let Some(look) = s.look {
        toggle = toggle.state(look);
    }
    col()
        .items_start()
        .padding(40.0)
        .child(toggle.build(&k).key("toggle"))
}

fn start(app: App) -> Runtime<App> {
    let dark = app.dark;
    run(app, view, (200.0, 200.0), dark)
}

#[test]
fn a_press_space_and_enter_each_flip_it() {
    let mut rt = start(App::default());
    click(&mut rt, "toggle");
    assert!(rt.state.pressed);
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Text(" ".into()));
    assert!(!rt.state.pressed, "Space");
    press(&mut rt, Key::Enter);
    assert!(rt.state.pressed, "Enter");
}

#[test]
fn the_pointer_and_the_keyboard_paint_the_looks_the_gallery_shows() {
    for (dark, invalid) in [(false, false), (true, false), (false, true), (true, true)] {
        let app = || App {
            dark,
            invalid,
            ..App::default()
        };
        let forced = |look| {
            start(App {
                look: Some(look),
                ..app()
            })
        };
        let case = format!("dark: {dark}, invalid: {invalid}");
        let fill = |rt: &Runtime<App>| element(rt, "toggle").unwrap().effective_fill;

        let mut hovered = start(app());
        assert_ne!(fill(&hovered), fill(&forced(State::Hover)), "{case}");
        let (x, y) = hovered.find("toggle").unwrap();
        hovered.pointer_move(x, y);
        settle(&mut hovered);
        assert_eq!(fill(&hovered), fill(&forced(State::Hover)), "{case}");

        let mut tabbed = start(app());
        assert_ne!(borders(&tabbed), borders(&forced(State::Focus)), "{case}");
        press(&mut tabbed, Key::Tab);
        assert_eq!(borders(&tabbed), borders(&forced(State::Focus)), "{case}");
    }
}

#[test]
fn a_disabled_toggle_takes_no_focus_or_presses_and_looks_faded() {
    let mut rt = start(App {
        disabled: true,
        ..App::default()
    });
    click(&mut rt, "toggle");
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Text(" ".into()));
    assert!(!rt.state.pressed);
    assert_eq!(focused(&rt), None);
    assert!(spoken(&mut rt, "toggle").unwrap().is("disabled"));
    assert_eq!(element(&rt, "toggle").unwrap().layer_opacity, 0.5);
}

#[test]
fn screen_readers_hear_its_name_and_whether_it_is_pressed() {
    for pressed in [false, true] {
        let mut rt = start(App {
            pressed,
            ..App::default()
        });
        let spoken = spoken(&mut rt, "toggle").unwrap();
        assert_eq!((spoken.role(), spoken.name()), ("button", "Bold"));
        assert_eq!(
            ["checked", "unchecked"].map(|s| spoken.is(s)),
            [pressed, !pressed]
        );
    }
}
