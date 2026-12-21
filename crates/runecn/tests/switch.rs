//! Switch pressed with a pointer and a keyboard, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, col, text};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::switch::{Switch, SwitchSize};

#[derive(Default)]
struct App {
    checked: bool,
    size: SwitchSize,
    dark: bool,
    look: Option<State>,
    invalid: bool,
    disabled: bool,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(s.dark);
    let mut switch = Switch::new(s.checked)
        .size(s.size)
        .labelled_by("label")
        .description("Turns off the radios.")
        .invalid(s.invalid)
        .disabled(s.disabled)
        .on_checked_change(|s: &mut App, checked| s.checked = checked);
    if let Some(look) = s.look {
        switch = switch.state(look);
    }
    col()
        .items_start()
        .padding(40.0)
        .gap(40.0)
        .child(text("Airplane mode").key("label"))
        .child(switch.build(&k).key("switch"))
}

fn start(app: App) -> Runtime<App> {
    let dark = app.dark;
    run(app, view, (320.0, 240.0), dark)
}

/// How far the thumb is from the left end of the track.
fn thumb(rt: &Runtime<App>) -> f32 {
    let x = |key| element(rt, key).unwrap().rect[0];
    x("thumb") - x("switch")
}

#[test]
fn a_press_on_it_or_just_outside_and_space_and_enter_flip_it() {
    let mut rt = start(App::default());
    click(&mut rt, "switch");
    assert!(rt.state.checked);
    let [x, y, w, h] = element(&rt, "switch").unwrap().rect;
    click_at(&mut rt, (x + w + 11.0, y + h + 7.0));
    assert!(!rt.state.checked, "pressed just outside");
    // The press left focus on it.
    press(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.checked, "Space");
    press(&mut rt, Key::Enter);
    assert!(!rt.state.checked, "Enter");
}

#[test]
fn the_thumb_slides_to_the_other_end_in_150_ms() {
    for (size, end) in [(SwitchSize::Default, 15.0), (SwitchSize::Sm, 11.0)] {
        let mut rt = start(App {
            size,
            ..App::default()
        });
        assert_eq!(thumb(&rt), 1.0);
        let (x, y) = rt.find("switch").unwrap();
        rt.pointer_move(x, y);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        // The first frame shows where it starts from.
        for _ in 0..5 {
            rt.frame(1.0 / 60.0);
        }
        let part_way = thumb(&rt);
        assert!(part_way > 2.0 && part_way < end - 1.0, "{part_way}");
        for _ in 0..6 {
            rt.frame(1.0 / 60.0);
        }
        assert_eq!(thumb(&rt), end);
    }
}

#[test]
fn keyboard_focus_paints_the_focus_look_the_gallery_shows_and_a_press_does_not() {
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
        // An invalid switch keeps its red look when focused, as shadcn's does.
        assert_eq!(forced == rest, invalid, "dark: {dark}, invalid: {invalid}");

        let mut tabbed = start(app());
        press(&mut tabbed, Key::Tab);
        assert_eq!(borders(&tabbed), forced, "dark: {dark}, invalid: {invalid}");

        let mut clicked = start(app());
        click(&mut clicked, "switch");
        assert_eq!(borders(&clicked), rest, "dark: {dark}, invalid: {invalid}");
    }
}

#[test]
fn a_disabled_switch_takes_no_focus_or_presses_and_looks_faded() {
    let mut rt = start(App {
        disabled: true,
        ..App::default()
    });
    click(&mut rt, "switch");
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Text(" ".into()));
    assert!(!rt.state.checked);
    assert_eq!(focused(&rt), None);
    assert!(spoken(&mut rt, "switch").unwrap().is("disabled"));
    assert_eq!(element(&rt, "switch").unwrap().layer_opacity, 0.5);
}

#[test]
fn screen_readers_hear_its_label_its_help_and_whether_it_is_on() {
    for checked in [false, true] {
        let mut rt = start(App {
            checked,
            ..App::default()
        });
        let spoken = spoken(&mut rt, "switch").unwrap();
        assert_eq!(spoken.role(), "switch");
        assert_eq!(spoken.name(), "Airplane mode");
        assert_eq!(spoken.description(), "Turns off the radios.");
        assert_eq!(
            ["checked", "unchecked"].map(|s| spoken.is(s)),
            [checked, !checked]
        );
    }
}
