//! shadcn/ui's tokens, and the Rune `Kit` made from them.
//!
//! Source: shadcn-ui/ui at b37b8de86abf8da35698ac8a0249118959330ed6 (2026-12-18, CLI 4.24.1),
//! style **Nova**, base colour **neutral**: what `shadcn init --defaults` installs.
//! - colours and `--radius`: `apps/v4/registry/themes.ts`, entry `neutral`
//! - radius steps: `@theme inline` in `apps/v4/app/globals.css`
//! - sizes: `apps/v4/registry/styles/style-nova.css`
//! - type, shadow and transition scales: Tailwind CSS v4.3.5, `packages/tailwindcss/theme.css`
//!
//! 1rem is 16 points.

use rune::{
    Color, Curve, Easing, El, Shadow, Spring, TextDecoration, TextStyle, color::oklch,
    color::oklcha, el, text,
};
use rune_kit_core::{
    ButtonMetrics, BySize, Elevation, FieldMetrics, FocusRingMetrics, IconButtonMetrics, Kit,
    KitExt, KitTheme, Motion, PaletteFocus, PaletteSeed, PopoverMetrics, Radius, StateColors, Type,
};

/// shadcn's CSS variables under their own names. Components read these with
/// `k.ext::<Tokens>()`; an app overrides them with `k.with_ext(Tokens { .. })`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub background: Color,
    pub foreground: Color,
    pub card: Color,
    pub card_foreground: Color,
    pub popover: Color,
    pub popover_foreground: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub secondary: Color,
    pub secondary_foreground: Color,
    pub muted: Color,
    pub muted_foreground: Color,
    pub accent: Color,
    pub accent_foreground: Color,
    pub destructive: Color,
    pub border: Color,
    pub input: Color,
    pub ring: Color,
    /// `--radius`: the base every radius step is a multiple of.
    pub radius: f32,
}

impl Tokens {
    pub fn light() -> Self {
        Self {
            background: oklch(1.0, 0.0, 0.0),
            foreground: oklch(0.145, 0.0, 0.0),
            card: oklch(1.0, 0.0, 0.0),
            card_foreground: oklch(0.145, 0.0, 0.0),
            popover: oklch(1.0, 0.0, 0.0),
            popover_foreground: oklch(0.145, 0.0, 0.0),
            primary: oklch(0.205, 0.0, 0.0),
            primary_foreground: oklch(0.985, 0.0, 0.0),
            secondary: oklch(0.97, 0.0, 0.0),
            secondary_foreground: oklch(0.205, 0.0, 0.0),
            muted: oklch(0.97, 0.0, 0.0),
            muted_foreground: oklch(0.556, 0.0, 0.0),
            accent: oklch(0.97, 0.0, 0.0),
            accent_foreground: oklch(0.205, 0.0, 0.0),
            destructive: oklch(0.577, 0.245, 27.325),
            border: oklch(0.922, 0.0, 0.0),
            input: oklch(0.922, 0.0, 0.0),
            ring: oklch(0.708, 0.0, 0.0),
            radius: 10.0,
        }
    }

    pub fn dark() -> Self {
        Self {
            background: oklch(0.145, 0.0, 0.0),
            foreground: oklch(0.985, 0.0, 0.0),
            card: oklch(0.205, 0.0, 0.0),
            card_foreground: oklch(0.985, 0.0, 0.0),
            popover: oklch(0.205, 0.0, 0.0),
            popover_foreground: oklch(0.985, 0.0, 0.0),
            primary: oklch(0.922, 0.0, 0.0),
            primary_foreground: oklch(0.205, 0.0, 0.0),
            secondary: oklch(0.269, 0.0, 0.0),
            secondary_foreground: oklch(0.985, 0.0, 0.0),
            muted: oklch(0.269, 0.0, 0.0),
            muted_foreground: oklch(0.708, 0.0, 0.0),
            accent: oklch(0.269, 0.0, 0.0),
            accent_foreground: oklch(0.985, 0.0, 0.0),
            destructive: oklch(0.704, 0.191, 22.216),
            border: oklcha(1.0, 0.0, 0.0, 0.10),
            input: oklcha(1.0, 0.0, 0.0, 0.15),
            ring: oklch(0.556, 0.0, 0.0),
            radius: 10.0,
        }
    }

    pub fn radius_sm(&self) -> f32 {
        self.radius * 0.6
    }
    pub fn radius_md(&self) -> f32 {
        self.radius * 0.8
    }
    pub fn radius_lg(&self) -> f32 {
        self.radius
    }
    pub fn radius_xl(&self) -> f32 {
        self.radius * 1.4
    }
}

impl KitExt for Tokens {
    /// A kit nobody attached tokens to gets the neutral ones for its appearance.
    fn derive(kit: &Kit) -> Self {
        if kit.dark {
            Self::dark()
        } else {
            Self::light()
        }
    }
}

/// Tailwind's opacity modifier, `bg-primary/80`: the colour at `a` times its own alpha.
pub fn fade(c: Color, a: f32) -> Color {
    c.alpha(c.a * a)
}

/// Tailwind's text sizes, at the normal weight. Chain [`weight`] for another.
pub const TEXT_XS: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);
pub const TEXT_SM: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);
pub const TEXT_BASE: TextStyle = TextStyle::new(16.0, 400.0).lh(24.0);
pub const TEXT_LG: TextStyle = TextStyle::new(18.0, 400.0).lh(28.0);
pub const TEXT_XL: TextStyle = TextStyle::new(20.0, 400.0).lh(28.0);

pub const NORMAL: f32 = 400.0;
pub const MEDIUM: f32 = 500.0;
pub const SEMIBOLD: f32 = 600.0;

/// `style` at `weight`, as `font-medium` sets it.
pub const fn weight(style: TextStyle, weight: f32) -> TextStyle {
    TextStyle { weight, ..style }
}

/// Tailwind's default transition, which `transition-all` and `transition-colors` use.
pub const TRANSITION: Curve = Curve::tween(0.15, Easing::cubic(0.4, 0.0, 0.2, 1.0));

/// The same length for a change of fill or border between two views, where Rune takes a spring and
/// no curve: `El::motion`.
pub const TRANSITION_SPRING: Spring = Spring::from_motion(0.15, 0.0);

/// Width of the `focus-visible:ring-3` halo, drawn outside the control's border.
pub const RING_WIDTH: f32 = 3.0;

/// Where a control sits in a group whose items touch, such as a `ButtonGroup`. Only the group's outer
/// corners are round, and each line between two items is drawn once.
#[derive(Clone, Copy, Debug)]
pub struct Joined {
    pub vertical: bool,
    pub first: bool,
    pub last: bool,
}

impl Joined {
    /// For `El::corners`: the corners of this item, where the group's own have `radius`.
    pub fn corners(self, radius: f32) -> [f32; 4] {
        let a = if self.first { radius } else { 0.0 };
        let b = if self.last { radius } else { 0.0 };
        if self.vertical {
            [a, a, b, b]
        } else {
            [a, b, b, a]
        }
    }

    /// For `El::border_sides`: the widths of this item's border. The item before draws the line
    /// between the two.
    pub fn borders(self) -> [f32; 4] {
        match self {
            Self { first: true, .. } => [1.0; 4],
            Self { vertical: true, .. } => [0.0, 1.0, 1.0, 1.0],
            Self { .. } => [1.0, 1.0, 1.0, 0.0],
        }
    }
}

/// The focus ring of a control that touches the next one, as in a group with joined items. Rune paints
/// siblings in order, so a ring on the control itself would be covered on one side; shadcn lifts the
/// control with `focus-visible:z-10`.
///
/// Make it a child of the control. `borders` and `corners` are the control's own.
pub fn raised_ring(borders: [f32; 4], corners: [f32; 4], color: Color, forced: bool) -> El {
    let [top, right, bottom, left] = borders.map(|width| Some(-width));
    let ring = el()
        .pin(left, top, right, bottom)
        .corners(corners)
        .raise()
        .focus_ring(RING_WIDTH, 0.0, color);
    if forced {
        ring.outline(RING_WIDTH, 0.0, color)
    } else {
        ring
    }
}

/// `underline-offset-4`, measured from the baseline.
const UNDERLINE_OFFSET: f32 = 4.0;
/// Where Geist draws an underline below the baseline, in ems. Rune adds its offset to this; CSS
/// replaces it.
const GEIST_UNDERLINE: f32 = 0.1;

/// Text with `hover:underline underline-offset-4`, underlined while the nearest `hover_group` is
/// hovered, or always when `hovered`. Rune has no hover style for underlines, so this holds a plain
/// and an underlined copy and shows one of them.
pub fn underline_on_hover(s: &str, font: TextStyle, ink: Color, hovered: bool) -> El {
    let plain = || text(s).font(font).color(ink);
    let offset = UNDERLINE_OFFSET - GEIST_UNDERLINE * font.size;
    let underlined = plain().text_decoration(TextDecoration::underline(0..s.len()).offset(offset));
    if hovered {
        return underlined;
    }
    let instant = Curve::Instant;
    el().child(
        plain()
            .group_opacity(1.0, 0.0)
            .group_motion(instant, instant),
    )
    .child(
        underlined
            .absolute(0.0, 0.0)
            .group_opacity(0.0, 1.0)
            .group_motion(instant, instant)
            .a11y_hidden(),
    )
}

/// Tailwind's box shadows.
pub mod shadow {
    use super::{Color, Shadow};

    const fn layer(y: f32, blur: f32, spread: f32, alpha: f32) -> Shadow {
        Shadow {
            x: 0.0,
            y,
            blur,
            spread,
            color: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: alpha,
            },
            inset: false,
        }
    }

    pub const XS: &[Shadow] = &[layer(1.0, 2.0, 0.0, 0.05)];
    pub const SM: &[Shadow] = &[layer(1.0, 3.0, 0.0, 0.1), layer(1.0, 2.0, -1.0, 0.1)];
    pub const MD: &[Shadow] = &[layer(4.0, 6.0, -1.0, 0.1), layer(2.0, 4.0, -2.0, 0.1)];
    pub const LG: &[Shadow] = &[layer(10.0, 15.0, -3.0, 0.1), layer(4.0, 6.0, -4.0, 0.1)];
}

/// A Rune kit wearing `t`. It carries `t` for runecn's components, and sets the fields rune-kit's
/// own components read to the nearest shadcn value, so the two sit together in one app.
pub fn kit_with(t: Tokens) -> Kit {
    let mut k = Kit::from_palette_focus(
        PaletteSeed {
            bg: t.background,
            fg: t.foreground,
            accent: t.primary,
        },
        PaletteFocus::Custom(fade(t.ring, 0.5)),
    );

    let c = &mut k.c;
    c.page = t.background;
    c.bg_base = t.background;
    c.layer_01 = t.card;
    c.layer_02 = t.muted;
    c.bg_inverse = t.foreground;
    c.bg_contrast = t.primary;
    c.bg_button_neutral = t.background;
    c.bg_accent = t.primary;
    c.text_base = t.foreground;
    c.text_muted = t.muted_foreground;
    c.text_contrast = t.primary_foreground;
    c.text_accent = t.primary;
    c.icon_base = t.foreground;
    c.icon_muted = t.muted_foreground;
    c.icon_contrast = t.primary_foreground;
    c.icon_accent = t.primary;
    c.border_muted = t.border;
    c.border_base = t.border;
    c.border_strong = t.input;
    c.surface_float = t.popover;
    c.danger = StateColors {
        bg: fade(t.destructive, 0.1),
        fg: t.destructive,
        border: fade(t.destructive, 0.4),
        icon: t.destructive,
    };

    k.radius = Radius {
        xs: 4.0,
        sm: t.radius_sm(),
        md: t.radius_md(),
        lg: t.radius_lg(),
        xl: t.radius_xl(),
    };

    let ui_medium = weight(TEXT_SM, MEDIUM);
    let xs_medium = weight(TEXT_XS, MEDIUM);
    k.ty = Type {
        ui: TEXT_SM,
        ui_medium,
        ui_compact: TEXT_SM,
        small: TEXT_XS,
        small_medium: xs_medium,
        body: TEXT_SM,
        body_medium: ui_medium,
        text_small: TEXT_SM,
        text_small_medium: ui_medium,
        text_xsmall: TEXT_XS,
        text_xsmall_medium: xs_medium,
        ..k.ty
    };

    // `border` on buttons and fields is a ring one point wide, inside the box.
    let edge = |color| Shadow {
        x: 0.0,
        y: 0.0,
        blur: 0.0,
        spread: 1.0,
        color,
        inset: true,
    };
    let mut elevation = Elevation::default().with_input(vec![edge(t.input)]);
    elevation.raised = shadow::SM.to_vec();
    elevation.floating = shadow::MD.to_vec();
    elevation.md = shadow::MD.to_vec();
    elevation.overlay = shadow::LG.to_vec();
    elevation.button_neutral = vec![edge(t.border)];
    k.elevation = elevation;

    k.motion = Motion::default()
        .hover_motion(TRANSITION, TRANSITION)
        .press_motion(TRANSITION, TRANSITION);

    // rune-kit's five control sizes from Nova's xs, sm, default and lg. Nova has nothing above lg,
    // so ExtraLarge takes Vega's lg (h-10).
    let b = |height, padding_x, radius, icon| ButtonMetrics {
        height,
        padding_x,
        radius,
        icon,
    };
    k.metrics.button = Some(BySize {
        mini: b(24.0, 9.0, t.radius_md(), 12.0),
        small: b(28.0, 11.0, t.radius_md(), 14.0),
        regular: b(32.0, 11.0, t.radius_lg(), 16.0),
        large: b(36.0, 11.0, t.radius_lg(), 16.0),
        extra_large: b(40.0, 11.0, t.radius_lg(), 16.0),
    });
    let i = |size, radius, icon| IconButtonMetrics { size, radius, icon };
    k.metrics.icon_button = Some(BySize {
        mini: i(24.0, t.radius_md(), 12.0),
        small: i(28.0, t.radius_md(), 16.0),
        regular: i(32.0, t.radius_lg(), 16.0),
        large: i(36.0, t.radius_lg(), 16.0),
        extra_large: i(40.0, t.radius_lg(), 16.0),
    });
    k.metrics.field = Some(FieldMetrics {
        height: 32.0,
        large_height: 36.0,
        padding_x: 11.0,
        radius: t.radius_lg(),
        focus_width: RING_WIDTH,
        focus_offset: 0.0,
    });
    k.metrics.focus_ring = Some(FocusRingMetrics {
        width: RING_WIDTH,
        offset: 0.0,
    });
    k.metrics.popover = Some(PopoverMetrics {
        border_color: Some(fade(t.foreground, 0.1)),
        ..PopoverMetrics::kit(&k)
    });

    k.with_ext(t)
}

/// The neutral kit for one appearance.
pub fn kit(dark: bool) -> Kit {
    kit_with(if dark {
        Tokens::dark()
    } else {
        Tokens::light()
    })
}

/// The neutral kit for whichever appearance the window has, following the system's.
pub fn theme() -> KitTheme {
    KitTheme::new(|env| kit(env.dark))
}
