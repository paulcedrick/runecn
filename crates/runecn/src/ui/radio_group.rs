//! Radio Group and its items.
//!
//! shadcn source: `bases/base/ui/radio-group.tsx` and "MARK: Radio Group" in
//! `styles/style-nova.css`. Rune's focus groups supply the keyboard: one Tab stop, and arrow keys
//! that choose the next item, wherever it is inside the group.

use std::rc::Rc;

use rune::{Color, El, StateAccess, Tx, TxHandler, col, el};
use rune_headless::StrHandler;
use rune_kit_core::{Kit, State};

use super::theme::{RING_WIDTH, Tokens, fade};

/// Make the group first, then its items from it with [`RadioGroup::item`], then put them back in
/// with whatever goes around each.
///
/// ```ignore
/// # use rune::row;
/// # use runecn::{theme, ui::{label::Label, radio_group::RadioGroup}};
/// # struct App { plan: Option<String> }
/// # let s = App { plan: None };
/// let k = theme::kit(false);
/// let plan = RadioGroup::new(s.plan.as_deref())
///     .on_value_change(|s: &mut App, value| s.plan = Some(value.to_owned()));
/// let items = [("free", "Free"), ("pro", "Pro")].map(|(value, name)| {
///     let label = format!("{value}-label");
///     row()
///         .gap(8.0)
///         .items_center()
///         .child(plan.item(value).labelled_by(&label).build(&k).key(value))
///         .child(Label::new(name).toggles(value).build(&k).key(label))
/// });
/// plan.label("Plan").children(items).build(&k).key("plan");
/// ```
pub struct RadioGroup {
    value: Option<String>,
    on_value_change: Option<StrHandler>,
    label: String,
    labelled_by: Option<String>,
    description: String,
    invalid: bool,
    disabled: bool,
    children: Vec<El>,
}

impl RadioGroup {
    /// `value` is the chosen item's, if one is chosen.
    pub fn new(value: Option<&str>) -> Self {
        Self {
            value: value.map(str::to_owned),
            on_value_change: None,
            label: String::new(),
            labelled_by: None,
            description: String::new(),
            invalid: false,
            disabled: false,
            children: Vec::new(),
        }
    }

    /// Runs with an item's value when it is chosen. Call this before [`RadioGroup::item`].
    pub fn on_value_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_value_change = Some(Rc::new(
            move |s: StateAccess<'_>, value: &str, _: &mut Tx| f(s.downcast::<S>(), value),
        ));
        self
    }

    /// Disables every item. Call this before [`RadioGroup::item`].
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `aria-invalid`: red borders and rings. Call this before [`RadioGroup::item`].
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// The radio button for `value`, to put in this group.
    pub fn item(&self, value: impl Into<String>) -> RadioGroupItem {
        let value = value.into();
        RadioGroupItem {
            checked: self.value.as_deref() == Some(value.as_str()),
            value,
            on_value_change: self.on_value_change.clone(),
            label: String::new(),
            labelled_by: None,
            description: String::new(),
            invalid: self.invalid,
            state: if self.disabled {
                State::Disabled
            } else {
                State::Rest
            },
        }
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// The name screen readers say for the group. Use [`RadioGroup::labelled_by`] if it is on
    /// screen.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The key of the text that names the group.
    pub fn labelled_by(mut self, key: impl Into<String>) -> Self {
        self.labelled_by = Some(key.into());
        self
    }

    /// Help or an error that screen readers read after the name. Nothing is drawn.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// A column, as wide as its parent. `.gap(..)` after `build` changes the space between items.
    pub fn build(self, _: &Kit) -> El {
        let mut e = col()
            .w_full()
            .gap(8.0)
            .role("radiogroup")
            .focus_group()
            .invalid(self.invalid)
            .disabled(self.disabled)
            .description(self.description)
            .children(self.children);
        if !self.label.is_empty() {
            e = e.label(self.label);
        }
        if let Some(key) = self.labelled_by {
            e = e.labelled_by(key);
        }
        e
    }
}

/// One radio button, from [`RadioGroup::item`].
pub struct RadioGroupItem {
    value: String,
    checked: bool,
    on_value_change: Option<StrHandler>,
    label: String,
    labelled_by: Option<String>,
    description: String,
    invalid: bool,
    state: State,
}

impl RadioGroupItem {
    /// The name screen readers say. Use [`RadioGroupItem::labelled_by`] if it is on screen.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The key of the text that names this item, such as a `Label`.
    pub fn labelled_by(mut self, key: impl Into<String>) -> Self {
        self.labelled_by = Some(key.into());
        self
    }

    /// Help that screen readers read after the name. Nothing is drawn.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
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
        let (on, disabled) = (self.checked, self.state == State::Disabled);
        let on_press = self.on_value_change.filter(|_| !disabled).map(|f| {
            let value = self.value;
            TxHandler::from_erased(move |s, tx| f(s, &value, tx))
        });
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
        // Nothing here moves or fades: shadcn's has no transition.
        let mut e = el()
            .size(16.0, 16.0)
            .radius(8.0)
            .fill(fill)
            .border(1.0, border)
            .instant_changes()
            .role("radio")
            .checked(on)
            // Where Tab enters the group.
            .focus_selected(on)
            .invalid(self.invalid)
            .description(self.description)
            .focusable(true)
            .disabled(disabled);
        if on {
            let dot = el().absolute(4.0, 4.0).size(8.0, 8.0).radius(4.0);
            e = e.child(dot.fill(t.primary_foreground));
        }

        // `after:-inset-x-3 after:-inset-y-2`: a press just outside the circle counts. Rune only looks
        // out there for an element that takes presses itself.
        if let Some(f) = on_press.clone() {
            let around = el().absolute(-12.0, -8.0).size(40.0, 32.0);
            e = e.child(around.key("around").on_press(f).a11y_hidden());
            // Pressing `around` focuses the circle: Rune looks for the nearest element that handles keys.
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

        if !self.label.is_empty() {
            e = e.label(self.label);
        }
        if let Some(key) = self.labelled_by {
            e = e.labelled_by(key);
        }
        if let Some(f) = on_press {
            e = e.on_press(f);
        }
        e
    }
}
