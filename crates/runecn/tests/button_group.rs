//! Button Group from the keyboard, and what is painted where its items meet, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, TextEdit, col};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::button::{Button, ButtonVariant};
use runecn::ui::button_group::{ButtonGroup, ButtonGroupText};
use runecn::ui::input::Input;
use runecn::ui::select::{Select, SelectGroup, SelectItem};

#[derive(Default)]
struct App {
    amount: TextEdit,
    pressed: Vec<&'static str>,
    vertical: bool,
    look: Option<(&'static str, State)>,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(false);
    let look = |key: &str| match s.look {
        Some((focused, look)) if focused == key => look,
        _ => State::Rest,
    };
    let button = |key: &'static str| {
        Button::new(key)
            .variant(ButtonVariant::Secondary)
            .state(look(key))
            .on_press(move |s: &mut App| s.pressed.push(key))
    };
    let currency = Select::new("currency")
        .label("Currency")
        .group(SelectGroup::new().item(SelectItem::new("eur", "Euro")))
        .value(Some("eur"))
        .state(look("currency-trigger"));
    let mut layer = Vec::new();
    let group = ButtonGroup::new()
        .label("Payment")
        .vertical(s.vertical)
        .item(|at| button("Back").joined(at).build(&k).key("Back"))
        .separator()
        .item(|at| currency.joined(at).build(&k, &mut layer))
        .item(|at| button("Swap").joined(at).build(&k).key("Swap"))
        .item(|at| {
            Input::new(&s.amount)
                .label("Amount")
                .state(look("amount"))
                .on_edit(|s: &mut App| &mut s.amount)
                .joined(at)
                .build(&k)
                .key("amount")
        })
        .item(|at| {
            ButtonGroupText::new("cents")
                .joined(at)
                .build(&k)
                .key("cents")
        })
        .item(|at| button("Send").joined(at).build(&k).key("Send"));
    let group = group.build(&k).key("group").w(440.0);
    rune_headless::root(col().padding(40.0).child(group), layer)
}

fn start(app: App) -> Runtime<App> {
    run(app, view, (520.0, 400.0), false)
}

const CONTROLS: [&str; 5] = ["Back", "currency-trigger", "Swap", "amount", "Send"];

#[test]
fn tab_goes_through_the_controls_in_order_and_each_one_works() {
    let mut rt = start(App::default());
    let group = spoken(&mut rt, "group").unwrap();
    assert_eq!((group.role(), group.name()), ("group", "Payment"));
    for key in CONTROLS {
        press(&mut rt, Key::Tab);
        // The editor inside an Input has focus, not the Input.
        let focus = if key == "amount" { "input" } else { key };
        assert_eq!(focused(&rt).as_deref(), Some(focus));
        match key {
            "amount" => type_text(&mut rt, "20"),
            "currency-trigger" => {}
            _ => press(&mut rt, Key::Enter),
        }
    }
    assert_eq!(rt.state.pressed, ["Back", "Swap", "Send"]);
    assert_eq!(rt.state.amount.text, "20");
}

/// shadcn lifts the focused control with `z-10`, or what comes after it would cover its ring.
#[test]
fn no_neighbour_covers_the_focus_ring() {
    for (i, key) in CONTROLS.into_iter().enumerate() {
        for forced in [false, true] {
            for vertical in [false, true] {
                let look = forced.then_some((key, State::Focus));
                let mut rt = start(App {
                    vertical,
                    look,
                    ..App::default()
                });
                if !forced {
                    (0..=i).for_each(|_| press(&mut rt, Key::Tab));
                }
                let [x, y, w, h] = element(&rt, key).unwrap().rect.map(|n| n * 2.0);
                let near = |a: [f32; 4], b: [f32; 4]| (0..4).all(|i| (a[i] - b[i]).abs() <= 1.5);
                let around = [x - 6.0, y - 6.0, w + 12.0, h + 12.0];
                let ring = rt
                    .instances
                    .iter()
                    .position(|i| i.border[3] > 0.0 && i.params[0] == 6.0 && near(i.rect, around));
                let ring = ring.unwrap_or_else(|| panic!("{key} has no ring"));
                let covers = |[left, top, width, height]: [f32; 4]| {
                    let (mx, my) = (left + width / 2.0, top + height / 2.0);
                    let outside = mx < x || mx > x + w || my < y || my > y + h;
                    let reaches = left < x + w + 6.0
                        && left + width > x - 6.0
                        && top < y + h + 6.0
                        && top + height > y - 6.0;
                    outside && reaches
                };
                let after = &rt.instances[ring..];
                let covered = after.iter().any(|i| i.fill[3] > 0.0 && covers(i.rect));
                assert!(!covered, "{key}, forced: {forced}, vertical: {vertical}");
            }
        }
    }
}
