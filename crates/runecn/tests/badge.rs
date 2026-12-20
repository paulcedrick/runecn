//! Badge under a pointer, with no window.

use rune::{Color, Cx, El, Env, Runtime, col};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::badge::{Badge, BadgeVariant};

struct App {
    variant: BadgeVariant,
    look: State,
    dark: bool,
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let badge = Badge::new("New").variant(s.variant).state(s.look);
    col()
        .padding(40.0)
        .child(badge.build(&theme::kit(s.dark)).key("badge"))
}

/// The badge's fill, then the colour of each copy of its label that shows.
fn painted(rt: &mut Runtime<App>) -> (Option<Color>, Vec<Option<Color>>) {
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    let elements = rt.elements();
    let badge = elements
        .iter()
        .find(|e| e.key.as_deref() == Some("badge"))
        .unwrap();
    let labels = elements
        .iter()
        .filter(|e| e.text.as_deref() == Some("New") && e.opacity > 0.0);
    (badge.effective_fill, labels.map(|e| e.text_color).collect())
}

fn run(variant: BadgeVariant, look: State, dark: bool) -> Runtime<App> {
    let app = App {
        variant,
        look,
        dark,
    };
    let env = Env {
        system_dark: dark,
        scale: 2.0,
    };
    Runtime::new(app, view, (200.0, 120.0), env)
}

#[test]
fn hovering_paints_the_hover_look_the_gallery_shows() {
    for dark in [false, true] {
        for variant in [
            BadgeVariant::Default,
            BadgeVariant::Secondary,
            BadgeVariant::Destructive,
            BadgeVariant::Outline,
            BadgeVariant::Ghost,
            BadgeVariant::Link,
        ] {
            let mut live = run(variant, State::Rest, dark);
            painted(&mut live);
            let (x, y) = live.find("badge").unwrap();
            live.pointer_move(x, y);
            assert_eq!(
                painted(&mut live),
                painted(&mut run(variant, State::Hover, dark)),
                "{variant:?}, dark: {dark}"
            );
        }
    }
}
