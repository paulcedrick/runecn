//! The window around the pages. Under `rune dev`, edits to these function bodies patch live.

use rune::{Cx, El, col, el, row, text};
use rune_kit_core::Kit;
use runecn::theme::{self, MEDIUM, SEMIBOLD, Tokens, weight};
use runecn::ui::button::{Button, ButtonSize, ButtonVariant};

use crate::{State, icons, pages::PAGES};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = s.dark.unwrap_or_else(|| cx.system_dark());
    let k = theme::kit(dark);
    let t = k.ext::<Tokens>();
    let page = PAGES.iter().find(|p| p.name == s.page).unwrap();
    let mut layer = Vec::new();
    let body = (page.view)(s, &k, &mut layer);
    let window = row()
        .w_full()
        .h_full()
        .fill(t.background)
        .child(sidebar(s.page, dark, &k))
        .child(
            col()
                .key(page.name)
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .scroll(Default::default())
                .padding(32.0)
                .gap(32.0)
                .child(body),
        );
    rune_headless::root(window, layer)
}

fn sidebar(current: &str, dark: bool, k: &Kit) -> El {
    let t = k.ext::<Tokens>();
    let link = |name: &'static str, title: &str| {
        let variant = if current == name {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Ghost
        };
        Button::new(title)
            .variant(variant)
            .size(ButtonSize::Sm)
            .on_press(move |s: &mut State| s.page = name)
            .build(k)
            .key(name)
    };
    let (icon, label) = if dark {
        (&icons::SUN, "Use light theme")
    } else {
        (&icons::MOON, "Use dark theme")
    };
    let top = row()
        .w_full()
        .items_center()
        .pl(10.0)
        .mb(12.0)
        .child(
            text("runecn")
                .font(weight(theme::TEXT_SM, SEMIBOLD))
                .color(t.foreground),
        )
        .child(el().grow(1.0))
        .child(
            Button::icon(icon, label)
                .variant(ButtonVariant::Ghost)
                .on_press(move |s: &mut State| s.dark = Some(!dark))
                .build(k)
                .key("appearance"),
        );
    col()
        .key("sidebar")
        .w(176.0)
        .h_full()
        .scroll(Default::default())
        .px(12.0)
        .py(16.0)
        .gap(4.0)
        .items_start()
        .border_sides([0.0, 1.0, 0.0, 0.0], t.border)
        .border_layout()
        .child(top)
        .children(PAGES.iter().map(|p| link(p.name, p.title)))
}

pub fn section(title: &str, body: El, k: &Kit) -> El {
    let t = k.ext::<Tokens>();
    col()
        .gap(16.0)
        .child(
            text(title)
                .font(weight(theme::TEXT_SM, MEDIUM))
                .color(t.foreground),
        )
        .child(body)
}

pub fn caption(s: &str, k: &Kit) -> El {
    text(s)
        .font(theme::TEXT_XS)
        .color(k.ext::<Tokens>().muted_foreground)
}

/// A caption, then what it names.
pub fn captioned(name: &str, items: impl IntoIterator<Item = El>, k: &Kit) -> El {
    row()
        .gap(16.0)
        .items_center()
        .child(el().w(64.0).child(caption(name, k)))
        .children(items)
}
