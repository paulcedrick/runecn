//! Badge.
//!
//! shadcn source: `bases/base/ui/badge.tsx` and "MARK: Badge" in `styles/style-nova.css`.

use rune::{Color, El, Icon, icon, row, text};
use rune_kit_core::{Kit, State};

use super::theme::{MEDIUM, TEXT_XS, TRANSITION, Tokens, fade, underline_on_hover, weight};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    /// Fills in on hover.
    Ghost,
    /// Underlined on hover.
    Link,
}

/// ```ignore
/// # use runecn::{theme, ui::badge::{Badge, BadgeVariant}};
/// let k = theme::kit(false);
/// Badge::new("Beta").variant(BadgeVariant::Secondary).build(&k);
/// ```
pub struct Badge {
    label: String,
    variant: BadgeVariant,
    start: Option<&'static Icon>,
    end: Option<&'static Icon>,
    state: State,
}

impl Badge {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::default(),
            start: None,
            end: None,
            state: State::Rest,
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    /// An icon before the label (`data-icon="inline-start"`).
    pub fn icon_start(mut self, icon: &'static Icon) -> Self {
        self.start = Some(icon);
        self
    }

    /// An icon after the label (`data-icon="inline-end"`).
    pub fn icon_end(mut self, icon: &'static Icon) -> Self {
        self.end = Some(icon);
        self
    }

    /// Paints one state whatever the pointer does, for a gallery. Only `Hover` differs from rest,
    /// and only on `Ghost` and `Link`.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let font = weight(TEXT_XS, MEDIUM);
        let hovered = self.state == State::Hover;
        let clear = Color::TRANSPARENT;
        let (fill, border, ink) = match self.variant {
            BadgeVariant::Default => (t.primary, clear, t.primary_foreground),
            BadgeVariant::Secondary => (t.secondary, clear, t.secondary_foreground),
            BadgeVariant::Destructive => (
                fade(t.destructive, if k.dark { 0.2 } else { 0.1 }),
                clear,
                t.destructive,
            ),
            BadgeVariant::Outline => (clear, t.border, t.foreground),
            BadgeVariant::Ghost => (clear, clear, t.foreground),
            BadgeVariant::Link => (clear, clear, t.primary),
        };
        let (hover_fill, hover_ink) = match self.variant {
            BadgeVariant::Ghost if k.dark => (fade(t.muted, 0.5), t.muted_foreground),
            BadgeVariant::Ghost => (t.muted, t.muted_foreground),
            _ => (fill, ink),
        };
        let (fill, ink) = if hovered {
            (hover_fill, hover_ink)
        } else {
            (fill, ink)
        };

        let glyph = |i: &'static Icon| {
            icon(i, 12.0)
                .color(ink)
                .group_color(hover_ink)
                .group_motion(TRANSITION, TRANSITION)
                .a11y_hidden()
        };
        let label = if self.variant == BadgeVariant::Link {
            underline_on_hover(&self.label, font, ink, hovered)
        } else {
            text(&self.label)
                .font(font)
                .color(ink)
                .group_color(hover_ink)
                .group_motion(TRANSITION, TRANSITION)
        };
        let pad = |icon: Option<_>| if icon.is_some() { 6.0 } else { 8.0 };

        let mut e = row()
            .w_fit()
            .h(20.0)
            .center()
            .gap(4.0)
            .pl(pad(self.start))
            .pr(pad(self.end))
            .radius(10.0)
            .fill(fill)
            .hover_fill(hover_fill)
            .hover_motion(TRANSITION, TRANSITION)
            .border(1.0, border)
            .border_layout()
            .hover_group_pointer();
        if let Some(i) = self.start {
            e = e.child(glyph(i));
        }
        e = e.child(label);
        if let Some(i) = self.end {
            e = e.child(glyph(i));
        }
        e
    }
}
