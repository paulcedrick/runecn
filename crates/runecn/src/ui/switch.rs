//! Switch.
//!
//! shadcn source: `bases/base/ui/switch.tsx` and "MARK: Switch" in `styles/style-nova.css`.
//! `rune-headless` supplies the role, the state screen readers get, and pressing it with Space or
//! Enter.

use rune::{Color, El, IntoPressHandler, Tx, TxHandler, el, row};
use rune_headless as headless;
use rune_kit_core::{Kit, State};

use super::theme::{RING_WIDTH, TRANSITION, TRANSITION_SPRING, Tokens, fade};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchSize {
    Sm,
    #[default]
    Default,
}

/// Only the switch. Put a `Label` next to it, which presses it through `toggles`.
///
/// ```ignore
/// # use rune::row;
/// # use runecn::{theme, ui::{label::Label, switch::Switch}};
/// # struct App { airplane: bool }
/// # let s = App { airplane: false };
/// let k = theme::kit(false);
/// row()
///     .gap(8.0)
///     .items_center()
///     .child(
///         Switch::new(s.airplane)
///             .labelled_by("airplane-label")
///             .on_checked_change(|s: &mut App, checked| s.airplane = checked)
///             .build(&k)
///             .key("airplane"),
///     )
///     .child(Label::new("Airplane mode").toggles("airplane").build(&k).key("airplane-label"));
/// ```
pub struct Switch {
    checked: bool,
    size: SwitchSize,
    label: String,
    labelled_by: Option<String>,
    description: String,
    invalid: bool,
    state: State,
    on_press: Option<TxHandler>,
}

impl Switch {
    pub fn new(checked: bool) -> Self {
        Self {
            checked,
            size: SwitchSize::default(),
            label: String::new(),
            labelled_by: None,
            description: String::new(),
            invalid: false,
            state: State::Rest,
            on_press: None,
        }
    }

    pub fn size(mut self, size: SwitchSize) -> Self {
        self.size = size;
        self
    }

    /// Runs with what the switch should turn into: the opposite of what `new` was given.
    pub fn on_checked_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let checked = !self.checked;
        self.on_press = Some((move |s: &mut S, _: &mut Tx| f(s, checked)).into_tx_handler());
        self
    }

    /// The name screen readers say. Use [`Switch::labelled_by`] if there is a label on screen.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The key of the text that names this switch, such as a `Label`.
    pub fn labelled_by(mut self, key: impl Into<String>) -> Self {
        self.labelled_by = Some(key.into());
        self
    }

    /// Help or an error that screen readers read after the name. Nothing is drawn.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// `aria-invalid`: a red border and ring.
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

    /// Paints one state whatever has focus, for a gallery.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let disabled = self.state == State::Disabled;
        let on_press = self.on_press.filter(|_| !disabled);
        let (w, h, thumb) = match self.size {
            SwitchSize::Default => (32.0, 18.4, 16.0),
            SwitchSize::Sm => (24.0, 14.0, 12.0),
        };
        let track = match (self.checked, k.dark) {
            (true, _) => t.primary,
            (false, false) => t.input,
            (false, true) => fade(t.input, 0.8),
        };
        let ink = match (self.checked, k.dark) {
            (_, false) => t.background,
            (false, true) => t.foreground,
            (true, true) => t.primary_foreground,
        };
        let border = match (self.invalid, k.dark) {
            (false, _) => Color::TRANSPARENT,
            (true, false) => t.destructive,
            (true, true) => fade(t.destructive, 0.5),
        };
        // `translate-x-[calc(100%-2px)]`, inside the border.
        let travel = if self.checked { thumb - 2.0 } else { 0.0 };

        let mut e = row()
            .size(w, h)
            .items_center()
            .radius(h / 2.0)
            .fill(track)
            .border(1.0, border)
            .border_layout()
            .motion(TRANSITION_SPRING)
            .child(
                el().key("thumb")
                    .size(thumb, thumb)
                    .radius(thumb / 2.0)
                    .fill(ink)
                    // Rounds to a pixel by itself, as in a browser. By default Rune evens out the
                    // gaps around it, and it ends up a pixel short.
                    .paint_contained_self()
                    .offset(travel, 0.0)
                    .offset_motion(TRANSITION),
            );

        // `after:-inset-x-3 after:-inset-y-2`: a press just outside the switch counts. Rune only looks
        // out there for an element that takes presses itself.
        if let Some(f) = on_press.clone() {
            let around = el().absolute(-12.0, -8.0).size(w + 24.0, h + 16.0);
            e = e.child(around.on_press(f).a11y_hidden());
            // Pressing `around` focuses the switch: Rune looks for the nearest element that handles keys.
            e = e.on_key_any(|_, _| false);
        }

        let ring = fade(t.ring, 0.5);
        if self.invalid {
            // Looks the same with and without focus.
            let ring = fade(t.destructive, if k.dark { 0.4 } else { 0.2 });
            e = e.outline(RING_WIDTH, 0.0, ring).no_focus_ring();
        } else if self.state == State::Focus {
            e = e.border(1.0, t.ring).outline(RING_WIDTH, 0.0, ring);
        } else {
            e = e.focus_border(t.ring).focus_ring(RING_WIDTH, 0.0, ring);
        }
        if disabled {
            e = e.layer_opacity(0.5);
        }

        let mut control = headless::Switch::new(self.checked, e)
            .label(self.label)
            .description(self.description)
            .disabled(disabled);
        if let Some(f) = on_press {
            control = control.on_toggle_handler(f);
        }
        let e = control.build().invalid(self.invalid);
        match self.labelled_by {
            Some(key) => e.labelled_by(key),
            None => e,
        }
    }
}
