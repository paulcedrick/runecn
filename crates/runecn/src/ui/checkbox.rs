//! Checkbox.
//!
//! shadcn source: `bases/base/ui/checkbox.tsx` and "MARK: Checkbox" in `styles/style-nova.css`.
//! `rune-headless` supplies the role, the state screen readers get, and pressing it with Space.

use rune::{Color, El, Icon, IntoPressHandler, Transition, Tx, TxHandler, el, icon, row};
use rune_headless as headless;
use rune_kit_core::{Kit, State};

use super::theme::{RING_WIDTH, TRANSITION_SPRING, Tokens, fade};

/// Lucide's `check` (1.94.0, ISC licence).
static CHECK: Icon = Icon::svg(
    "check",
    concat!(
        r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" "#,
        r#"stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#,
    ),
);

/// Only the box. Put a `Label` next to it, which presses it through `toggles`.
///
/// ```ignore
/// # use rune::row;
/// # use runecn::{theme, ui::{checkbox::Checkbox, label::Label}};
/// # struct App { agreed: bool }
/// # let s = App { agreed: false };
/// let k = theme::kit(false);
/// row()
///     .gap(8.0)
///     .items_center()
///     .child(
///         Checkbox::new(s.agreed)
///             .labelled_by("agree-label")
///             .on_checked_change(|s: &mut App, checked| s.agreed = checked)
///             .build(&k)
///             .key("agree"),
///     )
///     .child(Label::new("I agree").toggles("agree").build(&k).key("agree-label"));
/// ```
pub struct Checkbox {
    checked: bool,
    indeterminate: bool,
    label: String,
    labelled_by: Option<String>,
    description: String,
    invalid: bool,
    state: State,
    on_press: Option<TxHandler>,
}

impl Checkbox {
    pub fn new(checked: bool) -> Self {
        Self {
            checked,
            indeterminate: false,
            label: String::new(),
            labelled_by: None,
            description: String::new(),
            invalid: false,
            state: State::Rest,
            on_press: None,
        }
    }

    /// Neither on nor off, for a box that stands for several others. Screen readers say "mixed".
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Runs with what the box should turn into: the opposite of what `new` was given.
    pub fn on_checked_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let checked = !self.checked;
        self.on_press = Some((move |s: &mut S, _: &mut Tx| f(s, checked)).into_tx_handler());
        self
    }

    /// The name screen readers say. Use [`Checkbox::labelled_by`] if there is a label on screen.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The key of the text that names this checkbox, such as a `Label`.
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
        let on = self.checked && !self.indeterminate;
        let fill = match (on, k.dark) {
            (true, _) => t.primary,
            (false, true) => fade(t.input, 0.3),
            (false, false) => Color::TRANSPARENT,
        };
        let border = match (self.invalid, on, k.dark) {
            (true, _, true) => fade(t.destructive, 0.5),
            (true, false, false) => t.destructive,
            (_, true, _) => t.primary,
            (false, false, _) => t.input,
        };
        let mut e = row()
            .size(16.0, 16.0)
            .center()
            .radius(4.0)
            .fill(fill)
            .border(1.0, border)
            .motion(TRANSITION_SPRING);
        if on || self.indeterminate {
            e = e.child(
                icon(&CHECK, 14.0)
                    .color(if on {
                        t.primary_foreground
                    } else {
                        t.foreground
                    })
                    .transition(Transition::none())
                    .a11y_hidden(),
            );
        }

        // `after:-inset-x-3 after:-inset-y-2`: a press just outside the box counts. Rune only looks
        // out there for an element that takes presses itself.
        if let Some(f) = on_press.clone() {
            let around = el().absolute(-12.0, -8.0).size(40.0, 32.0);
            e = e.child(around.key("around").on_press(f).a11y_hidden());
            // Pressing `around` focuses the box: Rune looks for the nearest element that handles keys.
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

        let mut control = headless::Checkbox::new(self.checked, e)
            .indeterminate(self.indeterminate)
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
