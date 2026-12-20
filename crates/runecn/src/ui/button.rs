//! Button.
//!
//! shadcn source: `bases/base/ui/button.tsx` and "MARK: Button" in `styles/style-nova.css`.
//! `rune-headless` supplies the role, keyboard activation and disabled handling that Base UI's
//! `Button` supplies there; everything painted is here.

use rune::{Color, El, Icon, IntoPressHandler, TextStyle, TxHandler, el, icon, row, text};
use rune_headless as headless;
use rune_kit_core::{Kit, State};

use super::theme::{
    Joined, MEDIUM, RING_WIDTH, TEXT_SM, TEXT_XS, TRANSITION, Tokens, fade, raised_ring,
    underline_on_hover, weight,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
    Link,
}

/// On a [`Button::icon`], these are shadcn's `icon-xs`, `icon-sm`, `icon` and `icon-lg`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
}

/// `.cn-button-variant-*`.
struct Skin {
    fill: Color,
    hover: Color,
    border: Color,
    ink: Color,
    focus_border: Color,
    ring: Color,
}

impl Skin {
    fn new(variant: ButtonVariant, t: &Tokens, dark: bool) -> Self {
        let base = Skin {
            fill: Color::TRANSPARENT,
            hover: Color::TRANSPARENT,
            border: Color::TRANSPARENT,
            ink: t.foreground,
            focus_border: t.ring,
            ring: fade(t.ring, 0.5),
        };
        match variant {
            ButtonVariant::Default => Skin {
                fill: t.primary,
                hover: fade(t.primary, 0.8),
                ink: t.primary_foreground,
                ..base
            },
            ButtonVariant::Outline if dark => Skin {
                fill: fade(t.input, 0.3),
                hover: fade(t.input, 0.5),
                border: t.input,
                ..base
            },
            ButtonVariant::Outline => Skin {
                fill: t.background,
                hover: t.muted,
                border: t.border,
                ..base
            },
            ButtonVariant::Secondary => Skin {
                fill: t.secondary,
                hover: mix_oklab(t.secondary, t.foreground, 0.05),
                ink: t.secondary_foreground,
                ..base
            },
            ButtonVariant::Ghost => Skin {
                hover: if dark { fade(t.muted, 0.5) } else { t.muted },
                ..base
            },
            ButtonVariant::Destructive => Skin {
                fill: fade(t.destructive, if dark { 0.2 } else { 0.1 }),
                hover: fade(t.destructive, if dark { 0.3 } else { 0.2 }),
                ink: t.destructive,
                focus_border: fade(t.destructive, 0.4),
                ring: fade(t.destructive, if dark { 0.4 } else { 0.2 }),
                ..base
            },
            ButtonVariant::Link => Skin {
                ink: t.primary,
                ..base
            },
        }
    }
}

/// `color-mix(in oklch, a, b t%)`. Mixed in OKLab, which is the same colour for greys.
fn mix_oklab(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (a.to_oklab(), b.to_oklab());
    Color::from_oklab(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t))
}

/// `.cn-button-size-*`. `pad` is the CSS padding, inside the border.
pub(super) struct Metrics {
    pub height: f32,
    pub pad: f32,
    pub pad_by_icon: f32,
    pub gap: f32,
    pub radius: f32,
    pub icon: f32,
    pub font: TextStyle,
}

impl Metrics {
    pub fn new(size: ButtonSize, icon_only: bool, t: &Tokens) -> Self {
        let font = weight(TEXT_SM, MEDIUM);
        let base = Metrics {
            height: 32.0,
            pad: 10.0,
            pad_by_icon: 8.0,
            gap: 6.0,
            radius: t.radius_lg(),
            icon: 16.0,
            font,
        };
        match size {
            ButtonSize::Xs => Metrics {
                height: 24.0,
                pad: 8.0,
                pad_by_icon: 6.0,
                gap: 4.0,
                radius: t.radius_md().min(10.0),
                icon: 12.0,
                font: weight(TEXT_XS, MEDIUM),
            },
            ButtonSize::Sm => Metrics {
                height: 28.0,
                pad_by_icon: 6.0,
                gap: 4.0,
                radius: t.radius_md().min(12.0),
                icon: if icon_only { 16.0 } else { 14.0 },
                // text-[0.8rem] sets no line height of its own, so it keeps text-sm's ratio.
                font: TextStyle { size: 12.8, ..font }.lh(12.8 * 20.0 / 14.0),
                ..base
            },
            ButtonSize::Default => base,
            ButtonSize::Lg => Metrics {
                height: 36.0,
                ..base
            },
        }
    }
}

enum Content {
    Label {
        start: Option<&'static Icon>,
        end: Option<&'static Icon>,
    },
    Icon(&'static Icon),
}

/// ```ignore
/// # use rune::Icon;
/// # use runecn::{theme, ui::button::{Button, ButtonVariant}};
/// # struct App { saved: bool }
/// # static ARROW_UP: Icon = Icon::svg("arrow-up", "<svg viewBox='0 0 24 24'/>");
/// let k = theme::kit(false);
/// Button::new("Save").on_press(|s: &mut App| s.saved = true).build(&k);
/// Button::icon(&ARROW_UP, "Submit").variant(ButtonVariant::Outline).build(&k);
/// ```
pub struct Button {
    label: String,
    content: Content,
    variant: ButtonVariant,
    size: ButtonSize,
    /// In place of the ones `size` gives.
    pub(super) metrics: Option<Metrics>,
    joined: Option<Joined>,
    pub(super) state: State,
    on_press: Option<TxHandler>,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self::with(
            label.into(),
            Content::Label {
                start: None,
                end: None,
            },
        )
    }

    /// A square button showing only `icon`. `label` names it for screen readers.
    pub fn icon(icon: &'static Icon, label: impl Into<String>) -> Self {
        Self::with(label.into(), Content::Icon(icon))
    }

    fn with(label: String, content: Content) -> Self {
        Self {
            label,
            content,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            metrics: None,
            joined: None,
            state: State::Rest,
            on_press: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Its place in a `ButtonGroup`.
    pub fn joined(mut self, joined: Joined) -> Self {
        self.joined = Some(joined);
        self
    }

    /// An icon before the label (`data-icon="inline-start"`). Does nothing on [`Button::icon`].
    pub fn icon_start(mut self, icon: &'static Icon) -> Self {
        if let Content::Label { start, .. } = &mut self.content {
            *start = Some(icon);
        }
        self
    }

    /// An icon after the label (`data-icon="inline-end"`). Does nothing on [`Button::icon`].
    pub fn icon_end(mut self, icon: &'static Icon) -> Self {
        if let Content::Label { end, .. } = &mut self.content {
            *end = Some(icon);
        }
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        if disabled {
            self.state = State::Disabled;
        }
        self
    }

    /// Paints one state whatever the pointer and keyboard do, for a gallery.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_press = Some(handler.into_tx_handler());
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let skin = Skin::new(self.variant, &t, k.dark);
        let icon_only = matches!(self.content, Content::Icon(_));
        let m = self
            .metrics
            .unwrap_or_else(|| Metrics::new(self.size, icon_only, &t));
        let focused = self.state == State::Focus;
        let hovered = matches!(self.state, State::Hover | State::Pressed);

        let (mut corners, mut borders) = ([m.radius; 4], [1.0; 4]);
        if let Some(joined) = self.joined {
            // The small sizes round their corners less, but not in a group.
            corners = joined.corners(t.radius_lg());
            borders = joined.borders();
        }

        // `bg-clip-padding` under a transparent border: the fill stops one point short of the box
        // on every side, and that gap is where the focus border shows.
        let fill = el()
            .key("fill")
            .absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .corners(corners.map(|r| (r - 1.0).max(0.0)))
            .fill(if hovered { skin.hover } else { skin.fill })
            .group_fill(skin.hover)
            .group_motion(TRANSITION, TRANSITION);

        let mut e = row()
            .h(m.height)
            .center()
            .gap(m.gap)
            .corners(corners)
            .border_sides(
                borders,
                if focused {
                    skin.focus_border
                } else {
                    skin.border
                },
            )
            .border_layout()
            .focus_border(skin.focus_border)
            .hover_group_pointer()
            .press_offset(0.0, 1.0)
            .press_motion(TRANSITION, TRANSITION)
            .child(fill);

        let glyph = |i: &'static Icon| icon(i, m.icon).color(skin.ink).a11y_hidden();
        e = match self.content {
            Content::Icon(i) => e.w(m.height).child(glyph(i)),
            Content::Label { start, end } => {
                let pad = |icon: Option<_>| if icon.is_some() { m.pad_by_icon } else { m.pad };
                e = e.pl(pad(start)).pr(pad(end));
                if let Some(i) = start {
                    e = e.child(glyph(i));
                }
                let label = if self.variant == ButtonVariant::Link {
                    underline_on_hover(&self.label, m.font, skin.ink, hovered)
                } else {
                    text(&self.label).font(m.font).color(skin.ink)
                };
                e = e.child(label.a11y_hidden());
                if let Some(i) = end {
                    e = e.child(glyph(i));
                }
                e
            }
        };

        if self.joined.is_some() {
            e = e.child(raised_ring(borders, corners, skin.ring, focused));
        } else if focused {
            e = e.outline(RING_WIDTH, 0.0, skin.ring);
        } else {
            e = e.focus_ring(RING_WIDTH, 0.0, skin.ring);
        }
        if self.state == State::Pressed {
            e = e.offset(0.0, 1.0);
        }
        if self.state == State::Disabled {
            e = e.layer_opacity(0.5);
        }

        let mut b = headless::Button::new(e)
            .label(self.label)
            .disabled(self.state == State::Disabled);
        if let Some(handler) = self.on_press {
            b = b.on_press(handler);
        }
        b.build()
    }
}
