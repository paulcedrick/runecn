//! The gallery's pages. Under `rune dev`, edits to these function bodies patch live.

use rune::{Color, Cx, El, Shadow, TextStyle, col, el, row, text};
use rune_kit_core::{Kit, State as Look};
use runecn::theme::{self, MEDIUM, SEMIBOLD, Tokens, shadow, weight};
use runecn::ui::button::{Button, ButtonSize, ButtonVariant};

use crate::{Page, State, icons};

const VARIANTS: [(&str, ButtonVariant); 6] = [
    ("Default", ButtonVariant::Default),
    ("Outline", ButtonVariant::Outline),
    ("Secondary", ButtonVariant::Secondary),
    ("Ghost", ButtonVariant::Ghost),
    ("Destructive", ButtonVariant::Destructive),
    ("Link", ButtonVariant::Link),
];

const SIZES: [(&str, ButtonSize); 4] = [
    ("xs", ButtonSize::Xs),
    ("sm", ButtonSize::Sm),
    ("default", ButtonSize::Default),
    ("lg", ButtonSize::Lg),
];

const STATES: [(&str, Look); 5] = [
    ("rest", Look::Rest),
    ("hover", Look::Hover),
    ("pressed", Look::Pressed),
    ("focus", Look::Focus),
    ("disabled", Look::Disabled),
];

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = s.dark.unwrap_or_else(|| cx.system_dark());
    let k = theme::kit(dark);
    let t = k.ext::<Tokens>();
    let page = match s.page {
        Page::Theme => theme_page(&k),
        Page::Button => button_page(&k, s.presses),
    };
    col()
        .w_full()
        .h_full()
        .fill(t.background)
        .child(header(s.page, dark, &k))
        .child(
            col()
                .key("page")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(Default::default())
                .padding(32.0)
                .gap(32.0)
                .child(page),
        )
}

fn header(page: Page, dark: bool, k: &Kit) -> El {
    let t = k.ext::<Tokens>();
    let tab = |label: &'static str, to: Page| {
        let variant = if page == to {
            ButtonVariant::Secondary
        } else {
            ButtonVariant::Ghost
        };
        Button::new(label)
            .variant(variant)
            .on_press(move |s: &mut State| s.page = to)
            .build(k)
            .key(label)
    };
    let (icon, label) = if dark {
        (&icons::SUN, "Use light theme")
    } else {
        (&icons::MOON, "Use dark theme")
    };
    row()
        .w_full()
        .h(56.0)
        .px(32.0)
        .gap(4.0)
        .items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], t.border)
        .child(
            text("runecn")
                .font(weight(theme::TEXT_SM, SEMIBOLD))
                .color(t.foreground)
                .mr(12.0),
        )
        .child(tab("Theme", Page::Theme))
        .child(tab("Button", Page::Button))
        .child(el().grow(1.0))
        .child(
            Button::icon(icon, label)
                .variant(ButtonVariant::Ghost)
                .on_press(move |s: &mut State| s.dark = Some(!dark))
                .build(k)
                .key("appearance"),
        )
}

fn section(title: &str, body: El, k: &Kit) -> El {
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

fn caption(s: &str, k: &Kit) -> El {
    text(s)
        .font(theme::TEXT_XS)
        .color(k.ext::<Tokens>().muted_foreground)
}

fn button_page(k: &Kit, presses: u32) -> El {
    let states = col().gap(16.0).children(STATES.map(|(name, look)| {
        row()
            .gap(16.0)
            .items_center()
            .child(el().w(64.0).child(caption(name, k)))
            .children(VARIANTS.map(|(label, v)| Button::new(label).variant(v).state(look).build(k)))
    }));
    let sizes = col().gap(16.0).children(SIZES.map(|(name, size)| {
        let b = |label: &str| {
            Button::new(label)
                .variant(ButtonVariant::Outline)
                .size(size)
        };
        row()
            .gap(16.0)
            .items_center()
            .child(el().w(64.0).child(caption(name, k)))
            .child(Button::new("Button").size(size).build(k))
            .child(b("Button").build(k))
            .child(b("New branch").icon_start(&icons::GIT_BRANCH).build(k))
            .child(b("Continue").icon_end(&icons::ARROW_RIGHT).build(k))
            .child(
                Button::icon(&icons::ARROW_UP, "Submit")
                    .variant(ButtonVariant::Outline)
                    .size(size)
                    .build(k),
            )
    }));
    let live = row()
        .gap(16.0)
        .items_center()
        .child(
            Button::new("Press me")
                .on_press(|s: &mut State| s.presses += 1)
                .build(k)
                .key("press-me"),
        )
        .child(caption(&format!("Presses: {presses}"), k));
    col()
        .gap(32.0)
        .child(section("States", states, k))
        .child(section("Sizes", sizes, k))
        .child(section("Live", live, k))
}

fn theme_page(k: &Kit) -> El {
    let t = k.ext::<Tokens>();
    let colors: [(&str, Color); 19] = [
        ("background", t.background),
        ("foreground", t.foreground),
        ("card", t.card),
        ("card-foreground", t.card_foreground),
        ("popover", t.popover),
        ("popover-foreground", t.popover_foreground),
        ("primary", t.primary),
        ("primary-foreground", t.primary_foreground),
        ("secondary", t.secondary),
        ("secondary-foreground", t.secondary_foreground),
        ("muted", t.muted),
        ("muted-foreground", t.muted_foreground),
        ("accent", t.accent),
        ("accent-foreground", t.accent_foreground),
        ("destructive", t.destructive),
        ("border", t.border),
        ("input", t.input),
        ("ring", t.ring),
        ("ring/50", theme::fade(t.ring, 0.5)),
    ];
    let swatch = |(name, c): (&str, Color)| {
        col()
            .w(144.0)
            .gap(6.0)
            .child(
                el().w_full()
                    .h(40.0)
                    .radius(t.radius_md())
                    .fill(c)
                    .border(1.0, t.border),
            )
            .child(caption(name, k))
    };
    let tile = |name: &str, radius: f32, layers: &[Shadow]| {
        let square = el()
            .size(64.0, 64.0)
            .radius(radius)
            .fill(t.card)
            .border(1.0, t.border);
        let square = layers.iter().fold(square, |e, layer| e.box_shadow(*layer));
        col()
            .gap(6.0)
            .items_center()
            .child(square)
            .child(caption(name, k))
    };
    let radii = [
        ("sm", t.radius_sm()),
        ("md", t.radius_md()),
        ("lg", t.radius_lg()),
        ("xl", t.radius_xl()),
    ];
    let shadows = [
        ("xs", shadow::XS),
        ("sm", shadow::SM),
        ("md", shadow::MD),
        ("lg", shadow::LG),
    ];
    let types: [(&str, TextStyle); 5] = [
        ("text-xs", theme::TEXT_XS),
        ("text-sm", theme::TEXT_SM),
        ("text-base", theme::TEXT_BASE),
        ("text-lg", theme::TEXT_LG),
        ("text-xl", theme::TEXT_XL),
    ];

    let colors = row().flex_wrap().gap(16.0).children(colors.map(swatch));
    let radii = row()
        .gap(24.0)
        .children(radii.map(|(name, r)| tile(name, r, &[])));
    let shadows = row()
        .gap(24.0)
        .children(shadows.map(|(name, layers)| tile(name, t.radius_lg(), layers)));
    let types = col().gap(8.0).children(types.map(|(name, style)| {
        row()
            .gap(16.0)
            .items_center()
            .child(el().w(64.0).child(caption(name, k)))
            .children([theme::NORMAL, MEDIUM, SEMIBOLD].map(|w| {
                text("The quick brown fox")
                    .font(weight(style, w))
                    .color(t.foreground)
            }))
    }));
    col()
        .gap(32.0)
        .child(section("Colours", colors, k))
        .child(section("Radius", radii, k))
        .child(section("Shadow", shadows, k))
        .child(section("Type", types, k))
}
