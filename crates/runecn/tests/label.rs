//! Labels pressed to reach the controls they name, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, TextEdit, col};
use runecn::theme;
use runecn::ui::checkbox::Checkbox;
use runecn::ui::input::Input;
use runecn::ui::label::Label;
use runecn::ui::select::{Select, SelectGroup, SelectItem};
use runecn::ui::textarea::Textarea;

#[derive(Default)]
struct App {
    email: TextEdit,
    bio: TextEdit,
    agreed: bool,
    /// Disables the checkbox.
    disabled: bool,
    /// Disables its label too.
    label_disabled: bool,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(false);
    let mut layer = Vec::new();
    let label = |name: &str, control: &str| {
        let label = Label::new(name).html_for(control).build(&k);
        label.key(format!("{name}-label"))
    };
    let fruit = Select::new("fruit")
        .labelled_by("fruit-label")
        .group(SelectGroup::new().item(SelectItem::new("apple", "Apple")))
        .build(&k, &mut layer);
    let page = col()
        .padding(40.0)
        .gap(8.0)
        .child(label("email", "email"))
        .child(
            Input::new(&s.email)
                .labelled_by("email-label")
                .on_edit(|s: &mut App| &mut s.email)
                .build(&k)
                .key("email"),
        )
        .child(label("bio", "bio"))
        .child(
            Textarea::new(&s.bio)
                .labelled_by("bio-label")
                .on_edit(|s: &mut App| &mut s.bio)
                .build(&k)
                .key("bio"),
        )
        .child(label("fruit", "fruit-trigger"))
        .child(fruit)
        .child(
            Label::new("I agree")
                .toggles("agree")
                .disabled(s.label_disabled)
                .build(&k)
                .key("agree-label"),
        )
        .child(
            Checkbox::new(s.agreed)
                .labelled_by("agree-label")
                .disabled(s.disabled)
                .on_checked_change(|s: &mut App, on| s.agreed = on)
                .build(&k)
                .key("agree"),
        );
    rune_headless::root(page, layer)
}

fn start(app: App) -> Runtime<App> {
    run(app, view, (320.0, 480.0), false)
}

#[test]
fn pressing_a_label_puts_the_keyboard_in_its_control() {
    let mut rt = start(App::default());
    click(&mut rt, "email-label");
    type_text(&mut rt, "ada");
    assert_eq!(rt.state.email.text, "ada");
    click(&mut rt, "bio-label");
    type_text(&mut rt, "hi");
    assert_eq!(rt.state.bio.text, "hi");
    click(&mut rt, "fruit-label");
    assert_eq!(focused(&rt).as_deref(), Some("fruit-trigger"));
}

#[test]
fn pressing_a_checkbox_s_label_toggles_it_and_focuses_it() {
    let mut rt = start(App::default());
    let rest = borders(&rt);
    click(&mut rt, "agree-label");
    assert!(rt.state.agreed);
    assert_eq!(focused(&rt).as_deref(), Some("agree"));
    click(&mut rt, "agree-label");
    assert!(!rt.state.agreed);
    assert_eq!(borders(&rt), rest, "no focus ring: no key was pressed");
}

#[test]
fn the_label_of_a_disabled_checkbox_does_nothing() {
    for label_disabled in [false, true] {
        let mut rt = start(App {
            disabled: true,
            label_disabled,
            ..App::default()
        });
        click(&mut rt, "email");
        type_text(&mut rt, "ada");
        click(&mut rt, "agree-label");
        // A screen reader's press leaves focus in the email.
        click(&mut rt, "email");
        rt.accessibility_action("agree-label", rune::a11y::Action::Click, None);
        settle(&mut rt);
        assert!(!rt.state.agreed);
        assert_eq!(rt.state.email.text, "ada", "the email gets no space");
    }
}

#[test]
fn tab_skips_labels() {
    let mut rt = start(App::default());
    let stops: Vec<_> = (0..4)
        .map(|_| {
            press(&mut rt, Key::Tab);
            focused(&rt).unwrap()
        })
        .collect();
    assert_eq!(stops, ["input", "input", "fruit-trigger", "agree"]);
}
