//! Fields pressed, tabbed through and read by a screen reader, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, TextEdit, col};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::checkbox::Checkbox;
use runecn::ui::field::{Field, FieldContent, FieldSet};
use runecn::ui::input::Input;
use runecn::ui::input_group::{InputGroup, InputGroupAddon, InputGroupButton};
use runecn::ui::radio_group::RadioGroup;
use runecn::ui::select::{Select, SelectGroup, SelectItem};
use runecn::ui::slider::Slider;
use runecn::ui::switch::Switch;
use runecn::ui::textarea::Textarea;

#[derive(Default)]
struct App {
    email: TextEdit,
    bio: TextEdit,
    site: TextEdit,
    agreed: bool,
    airplane: bool,
    plan: Option<String>,
    errors: Vec<String>,
    disabled: bool,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(false);
    let mut layer = Vec::new();
    let email = Input::new(&s.email)
        .labelled_by("email-label")
        .on_edit(|s: &mut App| &mut s.email);
    let bio = Textarea::new(&s.bio)
        .labelled_by("bio-label")
        .on_edit(|s: &mut App| &mut s.bio);
    let site = Input::new(&s.site)
        .labelled_by("site-label")
        .on_edit(|s: &mut App| &mut s.site);
    let site = InputGroup::input(site)
        .addon(InputGroupAddon::inline_end().button(InputGroupButton::new("Check")));
    let fruit = Select::new("fruit")
        .labelled_by("fruit-label")
        .group(SelectGroup::new().item(SelectItem::new("apple", "Apple")))
        .build(&k, &mut layer);
    let agree = Checkbox::new(s.agreed)
        .labelled_by("agree-label")
        .disabled(s.disabled)
        .on_checked_change(|s: &mut App, on| s.agreed = on);
    let airplane = Switch::new(s.airplane)
        .labelled_by("airplane-label")
        .on_checked_change(|s: &mut App, on| s.airplane = on);
    let plan = RadioGroup::new(s.plan.as_deref())
        .on_value_change(|s: &mut App, value| s.plan = Some(value.to_owned()));
    let pro = plan.item("pro").labelled_by("pro-label").build(&k);
    let volume = Slider::new("volume", [50.0]).labelled_by("volume-label");
    let fields = [
        Field::new("email")
            .label("Email")
            .control(email.build(&k))
            .description("We never share it.")
            .errors(s.errors.clone()),
        Field::new("bio")
            .label("Bio")
            .description("A few words.")
            .control(bio.build(&k)),
        Field::new("site")
            .label("Site")
            .control(site.build(&k))
            .description("With https."),
        Field::new("fruit")
            .label("Fruit")
            .control(fruit)
            .description("Pick one."),
        Field::new("volume")
            .label("Volume")
            .control(volume.build(&k)),
        Field::new("agree")
            .horizontal(true)
            .disabled(s.disabled)
            .control(agree.build(&k))
            .content(
                FieldContent::new()
                    .label("I agree")
                    .description("To the terms."),
            ),
        Field::new("airplane")
            .horizontal(true)
            .label("Airplane mode")
            .control(airplane.build(&k)),
        Field::new("pro").horizontal(true).label("Pro").control(pro),
    ];
    let page = FieldSet::new("Account")
        .description("All of it.")
        .child(plan.children(fields.map(|f| f.build(&k))).build(&k))
        .build(&k);
    rune_headless::root(col().padding(40.0).child(page.key("account")), layer)
}

fn start(app: App) -> Runtime<App> {
    run(app, view, (400.0, 900.0), false)
}

#[test]
fn pressing_a_label_reaches_each_kind_of_control() {
    let mut rt = start(App::default());
    for label in ["email-label", "bio-label", "site-label"] {
        click(&mut rt, label);
        type_text(&mut rt, "ada");
    }
    let s = &rt.state;
    let texts = [&s.email, &s.bio, &s.site].map(|t| t.text.as_str());
    assert_eq!(texts, ["ada"; 3]);
    for (label, control) in [
        ("fruit-label", "fruit-trigger"),
        ("volume-label", "volume-0"),
        ("agree-label", "agree"),
        ("airplane-label", "airplane"),
        ("pro-label", "pro"),
    ] {
        click(&mut rt, label);
        assert_eq!(focused(&rt).as_deref(), Some(control));
    }
    assert!(rt.state.agreed);
    assert!(rt.state.airplane);
    assert_eq!(rt.state.plan.as_deref(), Some("pro"));
}

#[test]
fn a_disabled_field_s_label_does_nothing() {
    let mut rt = start(App {
        disabled: true,
        ..App::default()
    });
    click(&mut rt, "email");
    click(&mut rt, "agree-label");
    assert!(!rt.state.agreed);
    assert_eq!(rt.state.email.text, "");
    assert_eq!(element(&rt, "agree-label").unwrap().opacity, 0.5);
}

/// What is read after the name of the one thing with this role and name.
fn description(rt: &mut Runtime<App>, role: &str, name: &str) -> String {
    fn find(node: &rune::rune_json::Value, role: &str, name: &str) -> Option<String> {
        if node["role"] == role && node["name"] == name {
            return Some(node["description"].as_str().unwrap_or_default().to_owned());
        }
        let children = node["children"].as_array()?;
        children.iter().find_map(|c| find(c, role, name))
    }
    find(&rt.accessibility_json(), role, name).unwrap_or_else(|| panic!("no {role} {name}"))
}

#[test]
fn screen_readers_hear_the_help_and_the_errors_with_the_control() {
    let mut rt = start(App::default());
    for (role, name, help) in [
        ("text-input", "Email", "We never share it."),
        ("multiline-text-input", "Bio", "A few words."),
        ("text-input", "Site", "With https."),
        ("combo-box", "Fruit", "Pick one."),
        ("check-box", "I agree", "To the terms."),
        ("group", "Account", "All of it."),
    ] {
        assert_eq!(description(&mut rt, role, name), help);
    }
    let error = |s: &str| s.to_owned();
    rt.state.errors = vec![error("Too short."), error("Too short."), error("No @.")];
    rt.invalidate();
    settle(&mut rt);
    assert_eq!(
        description(&mut rt, "text-input", "Email"),
        "We never share it. Too short. No @.",
        "each error once"
    );
}

#[derive(Default)]
struct Card {
    on: bool,
    presses: usize,
    look: Option<State>,
}

fn card(s: &Card, _: &mut Cx<Card>) -> El {
    let k = theme::kit(false);
    let mut field = Field::new("box")
        .horizontal(true)
        .card(s.on)
        .content(FieldContent::new().title("Pro").description("For teams."));
    if let Some(look) = s.look {
        field = field.state(look);
    }
    let control = Checkbox::new(s.on)
        .labelled_by("box-label")
        .disabled(s.look == Some(State::Disabled))
        .on_checked_change(|s: &mut Card, on| {
            s.on = on;
            s.presses += 1;
        });
    let field = field.control(control.build(&k)).build(&k);
    col().padding(40.0).child(field.key("card"))
}

fn start_card(look: Option<State>) -> Runtime<Card> {
    let app = Card {
        look,
        ..Card::default()
    };
    run(app, card, (400.0, 200.0), false)
}

#[test]
fn a_press_anywhere_on_a_card_toggles_it_once() {
    for (at, look, presses) in [
        ("card", None, 1),
        ("box-label", None, 1),
        ("box", None, 1),
        ("card", Some(State::Disabled), 0),
    ] {
        let mut rt = start_card(look);
        click(&mut rt, at);
        assert_eq!(rt.state.presses, presses, "{at} {look:?}");
    }
}

/// What is painted as wide as the card or wider: its fill, border and rings.
fn painted(rt: &Runtime<Card>) -> Vec<([f32; 4], [f32; 4], [f32; 4])> {
    let width = element(rt, "card").unwrap().rect[2] * 2.0;
    let wide = rt.instances.iter().filter(|i| i.rect[2] >= width - 8.0);
    wide.map(|i| (i.rect, i.fill, i.border)).collect()
}

#[test]
fn hover_and_keyboard_focus_paint_a_card_as_the_forced_states_do() {
    let mut rt = start_card(None);
    let rest = painted(&rt);
    press(&mut rt, Key::Tab);
    assert_ne!(painted(&rt), rest);
    assert_eq!(painted(&rt), painted(&start_card(Some(State::Focus))));

    let mut rt = start_card(None);
    let (x, y) = rt.find("card").unwrap();
    rt.pointer_move(x, y);
    settle(&mut rt);
    assert_ne!(painted(&rt), rest);
    assert_eq!(painted(&rt), painted(&start_card(Some(State::Hover))));
}
