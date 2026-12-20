//! Toggle.
//!
//! shadcn source: `bases/base/ui/toggle.tsx` and "MARK: Toggle" in `styles/style-nova.css`.
//! `rune-headless` supplies the role, the state screen readers get, and the keyboard.

use rune::{Color, El, Icon, IntoPressHandler, TextStyle, Tx, TxHandler, icon, row, text};
use rune_headless as headless;
use rune_kit_core::{Kit, State};

use super::theme::{
    MEDIUM, RING_WIDTH, TEXT_SM, TRANSITION, TRANSITION_SPRING, Tokens, fade, raised_ring, weight,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleVariant {
    #[default]
    Default,
    Outline,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleSize {
    Sm,
    #[default]
    Default,
    Lg,
}

/// `.cn-toggle-size-*`. `pad` is the CSS padding, inside the border.
struct Metrics {
    height: f32,
    pad: f32,
    pad_by_icon: f32,
    radius: f32,
    icon: f32,
    font: TextStyle,
}

impl Metrics {
    fn new(size: ToggleSize, t: &Tokens) -> Self {
        let font = weight(TEXT_SM, MEDIUM);
        let base = Metrics {
            height: 32.0,
            pad: 10.0,
            pad_by_icon: 8.0,
            radius: t.radius_lg(),
            icon: 16.0,
            font,
        };
        match size {
            ToggleSize::Sm => Metrics {
                height: 28.0,
                pad_by_icon: 6.0,
                radius: t.radius_md().min(12.0),
                icon: 14.0,
                font: TextStyle { size: 12.8, ..font },
                ..base
            },
            ToggleSize::Default => base,
            ToggleSize::Lg => Metrics {
                height: 36.0,
                ..base
            },
        }
    }
}

/// Where a toggle sits in a `ToggleGroup` with no space between its items.
#[derive(Clone, Copy)]
pub(super) struct Joined {
    pub vertical: bool,
    pub first: bool,
    pub last: bool,
}

/// ```ignore
/// # use rune::Icon;
/// # use runecn::{theme, ui::toggle::{Toggle, ToggleVariant}};
/// # struct App { bold: bool }
/// # let s = App { bold: false };
/// # static BOLD: Icon = Icon::svg("bold", "<svg viewBox='0 0 24 24'/>");
/// let k = theme::kit(false);
/// Toggle::icon(&BOLD, "Bold", s.bold)
///     .variant(ToggleVariant::Outline)
///     .on_pressed_change(|s: &mut App, pressed| s.bold = pressed)
///     .build(&k);
/// ```
pub struct Toggle {
    label: String,
    icon_only: bool,
    start: Option<&'static Icon>,
    end: Option<&'static Icon>,
    pub(super) pressed: bool,
    pub(super) variant: ToggleVariant,
    pub(super) size: ToggleSize,
    pub(super) joined: Option<Joined>,
    invalid: bool,
    state: State,
    pub(super) on_press: Option<TxHandler>,
}

impl Toggle {
    pub fn new(label: impl Into<String>, pressed: bool) -> Self {
        Self {
            label: label.into(),
            icon_only: false,
            start: None,
            end: None,
            pressed,
            variant: ToggleVariant::default(),
            size: ToggleSize::default(),
            joined: None,
            invalid: false,
            state: State::Rest,
            on_press: None,
        }
    }

    /// Shows only `icon`. `label` names it for screen readers.
    pub fn icon(icon: &'static Icon, label: impl Into<String>, pressed: bool) -> Self {
        Self {
            icon_only: true,
            start: Some(icon),
            ..Self::new(label, pressed)
        }
    }

    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    /// An icon before the label (`data-icon="inline-start"`). Does nothing on [`Toggle::icon`].
    pub fn icon_start(mut self, icon: &'static Icon) -> Self {
        if !self.icon_only {
            self.start = Some(icon);
        }
        self
    }

    /// An icon after the label (`data-icon="inline-end"`). Does nothing on [`Toggle::icon`].
    pub fn icon_end(mut self, icon: &'static Icon) -> Self {
        if !self.icon_only {
            self.end = Some(icon);
        }
        self
    }

    /// Runs with what the toggle should turn into: the opposite of what `new` was given.
    pub fn on_pressed_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let pressed = !self.pressed;
        self.on_press = Some((move |s: &mut S, _: &mut Tx| f(s, pressed)).into_tx_handler());
        self
    }

    /// `aria-invalid`: a red border on the outline variant, and a red ring with keyboard focus.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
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

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let mut m = Metrics::new(self.size, &t);
        let disabled = self.state == State::Disabled;
        let focused = self.state == State::Focus;
        let filled = self.pressed || matches!(self.state, State::Hover | State::Pressed);
        let (focus_border, ring) = if self.invalid {
            let ring = fade(t.destructive, if k.dark { 0.4 } else { 0.2 });
            (t.destructive, ring)
        } else {
            (t.ring, fade(t.ring, 0.5))
        };

        let r = m.radius;
        let (mut corners, mut sides) = ([r; 4], [1.0; 4]);
        if let Some(Joined {
            vertical,
            first,
            last,
        }) = self.joined
        {
            m.pad = 8.0;
            m.pad_by_icon = 6.0;
            let (a, b) = (
                if first { t.radius_lg() } else { 0.0 },
                if last { t.radius_lg() } else { 0.0 },
            );
            corners = if vertical { [a, a, b, b] } else { [a, b, b, a] };
            if !first {
                // The item before draws the line between the two.
                sides[if vertical { 0 } else { 3 }] = 0.0;
            }
        }

        let pad = |by_icon: bool| if by_icon { m.pad_by_icon } else { m.pad };
        let mut e = row()
            .h(m.height)
            .min_w(m.height)
            .center()
            .gap(4.0)
            .pl(pad(self.start.is_some() && !self.icon_only))
            .pr(pad(self.end.is_some()))
            .corners(corners)
            .fill(if filled { t.muted } else { Color::TRANSPARENT })
            .hover_fill(t.muted)
            .hover_motion(TRANSITION, TRANSITION)
            .motion(TRANSITION_SPRING);
        if self.variant == ToggleVariant::Default {
            sides = [0.0; 4];
        } else {
            let border = match (self.invalid, focused) {
                (true, _) => t.destructive,
                (false, true) => t.ring,
                (false, false) => t.input,
            };
            e = e
                .border_sides(sides, border)
                .border_layout()
                .focus_border(focus_border);
        }

        let glyph = |i: &'static Icon| icon(i, m.icon).color(t.foreground).a11y_hidden();
        if let Some(i) = self.start {
            e = e.child(glyph(i));
        }
        if !self.icon_only {
            let label = text(&self.label).font(m.font).color(t.foreground);
            e = e.child(label.a11y_hidden());
        }
        if let Some(i) = self.end {
            e = e.child(glyph(i));
        }

        if self.joined.is_some() {
            e = e.child(raised_ring(sides, corners, ring, focused));
        } else if focused {
            e = e.outline(RING_WIDTH, 0.0, ring);
        } else {
            e = e.focus_ring(RING_WIDTH, 0.0, ring);
        }
        if disabled {
            e = e.layer_opacity(0.5);
        }

        let mut toggle = headless::Toggle::new(self.pressed, e)
            .label(self.label)
            .disabled(disabled);
        if let Some(f) = self.on_press {
            toggle = toggle.on_toggle_handler(f);
        }
        toggle.build().invalid(self.invalid)
    }
}
