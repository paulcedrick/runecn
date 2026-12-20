//! Button driven by a pointer and a keyboard, with no window.

use rune::{Color, Cx, El, ElementInfo, Env, Icon, Key, KeyEvent, Runtime, col};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::button::{Button, ButtonVariant};

static ARROW_UP: Icon = Icon::svg(
    "arrow-up",
    "<svg viewBox='0 0 24 24'><path d='M12 19V5'/></svg>",
);

const VARIANTS: [ButtonVariant; 6] = [
    ButtonVariant::Default,
    ButtonVariant::Outline,
    ButtonVariant::Secondary,
    ButtonVariant::Ghost,
    ButtonVariant::Destructive,
    ButtonVariant::Link,
];

struct App {
    button: fn(&App) -> Button,
    variant: ButtonVariant,
    look: State,
    dark: bool,
    presses: u32,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(s.dark);
    let button = (s.button)(s)
        .variant(s.variant)
        .on_press(|s: &mut App| s.presses += 1);
    col().padding(40.0).child(button.build(&k).key("button"))
}

fn run(
    button: fn(&App) -> Button,
    variant: ButtonVariant,
    look: State,
    dark: bool,
) -> Runtime<App> {
    let app = App {
        button,
        variant,
        look,
        dark,
        presses: 0,
    };
    let env = Env {
        system_dark: dark,
        scale: 2.0,
    };
    let mut rt = Runtime::new(app, view, (320.0, 160.0), env);
    settle(&mut rt);
    rt
}

/// Long enough for every transition to finish.
fn settle(rt: &mut Runtime<App>) {
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
}

fn save(s: &App) -> Button {
    Button::new("Save").state(s.look)
}

fn press_keys(rt: &mut Runtime<App>, keys: &[Key]) {
    for key in keys {
        rt.key(KeyEvent {
            key: key.clone(),
            mods: Default::default(),
        });
        settle(rt);
    }
}

fn click(rt: &mut Runtime<App>) {
    let (x, y) = rt.find("button").unwrap();
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn button(rt: &Runtime<App>) -> ElementInfo {
    rt.elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some("button"))
        .unwrap()
}

/// Every border on screen: where it is, its width and its colour.
fn borders(rt: &Runtime<App>) -> Vec<([f32; 4], f32, [f32; 4])> {
    let bordered = rt
        .instances
        .iter()
        .filter(|i| i.params[1] == rune::render::KIND_RECT && i.border[3] > 0.0);
    bordered.map(|i| (i.rect, i.params[0], i.border)).collect()
}

/// The button's fill, and how opaque each copy of its label is.
fn painted(rt: &Runtime<App>) -> (Option<Color>, Vec<f32>) {
    let elements = rt.elements();
    let fill = elements
        .iter()
        .find(|e| e.key.as_deref() == Some("fill"))
        .unwrap()
        .effective_fill;
    let labels = elements
        .iter()
        .filter(|e| e.text.as_deref() == Some("Save") && e.opacity > 0.0);
    (fill, labels.map(|e| e.opacity).collect())
}

#[test]
fn hovering_paints_the_hover_look_the_gallery_shows() {
    for dark in [false, true] {
        for variant in VARIANTS {
            let mut live = run(save, variant, State::Rest, dark);
            let rest = painted(&live);
            assert_eq!(
                rest,
                painted(&run(save, variant, State::Focus, dark)),
                "{variant:?}, dark: {dark}, at rest"
            );

            let (x, y) = live.find("button").unwrap();
            live.pointer_move(x, y);
            settle(&mut live);
            let forced = painted(&run(save, variant, State::Hover, dark));
            assert_eq!(painted(&live), forced, "{variant:?}, dark: {dark}, hovered");
            assert!(
                variant == ButtonVariant::Link || rest != forced,
                "{variant:?} has no hover look"
            );
        }
    }
}

#[test]
fn a_press_runs_the_handler_from_pointer_and_keyboard() {
    let mut rt = run(save, ButtonVariant::Default, State::Rest, false);
    click(&mut rt);
    assert_eq!(rt.state.presses, 1);
    press_keys(&mut rt, &[Key::Enter]);
    assert_eq!(rt.state.presses, 2);
}

#[test]
fn a_disabled_button_ignores_presses_and_looks_faded() {
    let mut rt = run(
        |_| Button::new("Save").disabled(true),
        ButtonVariant::Default,
        State::Rest,
        false,
    );
    click(&mut rt);
    press_keys(&mut rt, &[Key::Tab, Key::Enter]);
    assert_eq!(rt.state.presses, 0);
    let b = button(&rt);
    assert!(b.disabled, "screen readers hear it as disabled");
    assert_eq!(b.layer_opacity, 0.5);
}

#[test]
fn keyboard_focus_shows_the_focus_look_and_a_click_does_not() {
    for variant in VARIANTS {
        let start = || run(save, variant, State::Rest, false);
        let rest = borders(&start());

        let mut clicked = start();
        click(&mut clicked);
        assert_eq!(borders(&clicked), rest, "{variant:?}, clicked");

        let mut tabbed = start();
        press_keys(&mut tabbed, &[Key::Tab]);
        let forced = borders(&run(save, variant, State::Focus, false));
        assert_ne!(forced, rest, "{variant:?} has no focus look");
        assert_eq!(borders(&tabbed), forced, "{variant:?}, focused with Tab");
    }
}

#[test]
fn an_icon_button_has_a_name() {
    let rt = run(
        |_| Button::icon(&ARROW_UP, "Submit"),
        ButtonVariant::Outline,
        State::Rest,
        false,
    );
    let b = button(&rt);
    assert_eq!(
        (b.role, b.accessible_name.as_deref()),
        ("button", Some("Submit"))
    );
}
