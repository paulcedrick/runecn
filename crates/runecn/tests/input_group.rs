//! Input Group pressed, typed into and tabbed through, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, TextEdit, col};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::input::Input;
use runecn::ui::input_group::{InputGroup, InputGroupAddon, InputGroupButton};
use runecn::ui::label::Label;
use runecn::ui::textarea::Textarea;

#[derive(Default)]
struct App {
    query: TextEdit,
    message: TextEdit,
    cleared: usize,
    look: Option<State>,
    disabled: bool,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(false);
    let mut input = Input::new(&s.query)
        .labelled_by("label")
        .disabled(s.disabled)
        .on_edit(|s: &mut App| &mut s.query);
    if let Some(look) = s.look {
        input = input.state(look);
    }
    let clear = InputGroupButton::new("Clear")
        .key("clear")
        .on_press(|s: &mut App| s.cleared += 1);
    let query = InputGroup::input(input)
        .addon(InputGroupAddon::inline_start().text("https://"))
        .addon(InputGroupAddon::inline_end().button(clear));
    let message = InputGroup::textarea(
        Textarea::new(&s.message)
            .label("Message")
            .on_edit(|s: &mut App| &mut s.message),
    )
    .addon(InputGroupAddon::block_end().text("0/240"));
    col()
        .padding(40.0)
        .gap(40.0)
        .child(Label::new("Site").html_for("query").build(&k).key("label"))
        .child(query.build(&k).key("query"))
        .child(message.build(&k).key("message"))
}

fn start(app: App) -> Runtime<App> {
    run(app, view, (400.0, 400.0), false)
}

/// Presses the group this far from its left and bottom edges.
fn press_at(rt: &mut Runtime<App>, key: &str, x: f32, up: f32) {
    let [left, top, _, height] = element(rt, key).unwrap().rect;
    click_at(rt, (left + x, top + height - up));
}

#[test]
fn a_press_on_the_text_beside_or_below_it_lets_you_type() {
    let mut rt = start(App::default());
    press_at(&mut rt, "query", 20.0, 16.0);
    type_text(&mut rt, "rune");
    assert_eq!(rt.state.query.text, "rune");
    press_at(&mut rt, "message", 20.0, 16.0);
    type_text(&mut rt, "hi");
    assert_eq!(rt.state.message.text, "hi");
    click(&mut rt, "label");
    type_text(&mut rt, "s");
    assert_eq!(rt.state.query.text, "runes", "from its label");
}

#[test]
fn a_press_on_its_button_only_runs_the_button() {
    let mut rt = start(App::default());
    click(&mut rt, "clear");
    assert_eq!(rt.state.cleared, 1);
    type_text(&mut rt, "x");
    assert_eq!(rt.state.query.text, "");
}

/// The rings and borders around the first group, or inside it, and not the button's.
fn around(rt: &Runtime<App>) -> Vec<([f32; 4], f32, [f32; 4])> {
    let width = element(rt, "query").unwrap().rect[2] * 2.0;
    let top = element(rt, "message").unwrap().rect[1] * 2.0;
    let mut borders = borders(rt);
    borders.retain(|(rect, ..)| rect[2] >= width - 1.0 && rect[1] < top - 10.0);
    borders
}

#[test]
fn the_border_and_ring_follow_focus_in_the_text_but_not_on_the_button() {
    let rest = around(&start(App::default()));
    let mut rt = start(App::default());
    press(&mut rt, Key::Tab);
    let forced = start(App {
        look: Some(State::Focus),
        ..App::default()
    });
    assert_ne!(around(&rt), rest);
    assert_eq!(around(&rt), around(&forced));
    press(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("clear"));
    assert_eq!(around(&rt), rest);
}

#[test]
fn a_disabled_input_takes_no_text_from_a_press_beside_it() {
    let mut rt = start(App {
        disabled: true,
        ..App::default()
    });
    press_at(&mut rt, "query", 20.0, 16.0);
    type_text(&mut rt, "x");
    assert_eq!(rt.state.query.text, "");
    assert_eq!(element(&rt, "query").unwrap().layer_opacity, 0.5);
}
