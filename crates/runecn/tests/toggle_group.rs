//! Toggle Group pressed with a pointer and a keyboard, with no window.

mod common;

use common::*;
use rune::render::Instance;
use rune::{Cx, El, Key, Runtime, col};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::button::Button;
use runecn::ui::toggle::ToggleVariant;
use runecn::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

#[derive(Default)]
struct App {
    pressed: Vec<String>,
    multiple: bool,
    vertical: bool,
    disabled: bool,
    /// Forces this look on the first item.
    look: Option<State>,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(false);
    let mut bold = ToggleGroupItem::new("bold", "Bold");
    if let Some(look) = s.look {
        bold = bold.state(look);
    }
    let group = ToggleGroup::new(&s.pressed)
        .multiple(s.multiple)
        .vertical(s.vertical)
        .disabled(s.disabled)
        .variant(ToggleVariant::Outline)
        .spacing(0.0)
        .label("Formatting")
        .on_value_change(|s: &mut App, pressed| s.pressed = pressed)
        .item(bold)
        .item(ToggleGroupItem::new("italic", "Italic"))
        .item(ToggleGroupItem::new("strike", "Strike").disabled(true))
        .item(ToggleGroupItem::new("code", "Code"))
        .build(&k)
        .key("group");
    col()
        .items_start()
        .padding(40.0)
        .gap(8.0)
        .child(group)
        .child(Button::new("Next").build(&k).key("next"))
}

fn start(app: App) -> Runtime<App> {
    run(app, view, (400.0, 320.0), false)
}

#[test]
fn one_item_is_pressed_at_a_time_and_pressing_it_again_clears_it() {
    let mut rt = start(App::default());
    click(&mut rt, "bold");
    assert_eq!(rt.state.pressed, ["bold"]);
    click(&mut rt, "code");
    assert_eq!(rt.state.pressed, ["code"]);
    click(&mut rt, "strike");
    assert_eq!(rt.state.pressed, ["code"], "strike is disabled");
    click(&mut rt, "code");
    assert!(rt.state.pressed.is_empty());
}

#[test]
fn several_items_can_be_pressed_and_let_go_one_by_one() {
    let mut rt = start(App {
        multiple: true,
        ..App::default()
    });
    click(&mut rt, "bold");
    click(&mut rt, "code");
    assert_eq!(rt.state.pressed, ["bold", "code"]);
    click(&mut rt, "bold");
    assert_eq!(rt.state.pressed, ["code"]);
}

#[test]
fn it_is_one_tab_stop_and_arrows_move_without_pressing() {
    for (vertical, next, back, other) in [
        (false, Key::Right, Key::Left, Key::Down),
        (true, Key::Down, Key::Up, Key::Right),
    ] {
        let mut rt = start(App {
            vertical,
            ..App::default()
        });
        press(&mut rt, Key::Tab);
        let mut stops = vec![focused(&rt).unwrap()];
        for key in [&next, &next, &next, &back, &other] {
            press(&mut rt, key.clone());
            stops.push(focused(&rt).unwrap());
        }
        // Past the disabled one, and round the end.
        let expected = ["bold", "italic", "code", "bold", "code", "code"];
        assert_eq!(stops, expected, "vertical: {vertical}");
        assert!(rt.state.pressed.is_empty());

        press(&mut rt, Key::Text(" ".into()));
        assert_eq!(rt.state.pressed, ["code"]);
        press(&mut rt, Key::Tab);
        assert_eq!(focused(&rt).as_deref(), Some("next"));
        press_with(&mut rt, Key::Tab, SHIFT);
        assert_eq!(focused(&rt).as_deref(), Some("code"), "where it left");
    }
}

/// shadcn lifts the focused item with `z-10`, or the next one would cover a side of its ring.
#[test]
fn the_focus_ring_is_painted_over_the_next_item() {
    for look in [None, Some(State::Focus)] {
        let mut rt = start(App {
            pressed: vec!["italic".into()],
            look,
            ..App::default()
        });
        if look.is_none() {
            press(&mut rt, Key::Tab);
        }
        // Where each is painted, in pixels.
        let painted = |x: f32, width: f32, alpha: fn(&Instance) -> f32| {
            let near = |a: f32, b: f32| (a - b * 2.0).abs() < 1.0;
            let at = |i: &Instance| near(i.rect[0], x) && near(i.rect[2], width) && alpha(i) > 0.0;
            rt.instances.iter().rposition(at).unwrap()
        };
        let rect = |key: &str| element(&rt, key).unwrap().rect;
        let ([x, _, width, _], [next_x, _, next_width, _]) = (rect("bold"), rect("italic"));
        let ring = painted(x - 3.0, width + 6.0, |i| i.border[3]);
        let fill = painted(next_x, next_width, |i| i.fill[3]);
        assert!(ring > fill, "forced: {look:?}");
    }
}

#[test]
fn a_disabled_group_takes_no_focus_or_presses() {
    let mut rt = start(App {
        disabled: true,
        ..App::default()
    });
    click(&mut rt, "bold");
    assert!(rt.state.pressed.is_empty());
    press(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("next"));
    assert_eq!(element(&rt, "bold").unwrap().layer_opacity, 0.5);
}

#[test]
fn screen_readers_hear_the_group_and_which_items_are_pressed() {
    let mut rt = start(App {
        pressed: vec!["italic".into()],
        ..App::default()
    });
    let group = spoken(&mut rt, "group").unwrap();
    assert_eq!((group.role(), group.name()), ("group", "Formatting"));
    for (key, name, pressed) in [("bold", "Bold", false), ("italic", "Italic", true)] {
        let item = spoken(&mut rt, key).unwrap();
        assert_eq!(item.name(), name);
        assert_eq!(item.is("checked"), pressed);
    }
}
