//! Toggle Group and its items.
//!
//! shadcn source: `bases/base/ui/toggle-group.tsx` and "MARK: Toggle Group" in
//! `styles/style-nova.css`. Rune's focus groups supply the keyboard: one Tab stop, and arrow keys
//! that move between items.

use std::rc::Rc;

use rune::{El, FocusGroupAxis, Icon, StateAccess, TxHandler, col, row};
use rune_kit_core::{Kit, State};

use super::theme::Joined;
use super::toggle::{Toggle, ToggleSize, ToggleVariant};

type ValueHandler = Rc<dyn Fn(StateAccess<'_>, Vec<String>)>;

/// Toggles that belong together. One can be pressed at a time, or none, unless
/// [`ToggleGroup::multiple`] is on.
///
/// ```ignore
/// # use rune::Icon;
/// # use runecn::{theme, ui::toggle_group::{ToggleGroup, ToggleGroupItem}};
/// # struct App { align: Option<String> }
/// # let s = App { align: None };
/// # static LEFT: Icon = Icon::svg("left", "<svg viewBox='0 0 24 24'/>");
/// # static RIGHT: Icon = Icon::svg("right", "<svg viewBox='0 0 24 24'/>");
/// let k = theme::kit(false);
/// ToggleGroup::new(&s.align)
///     .label("Alignment")
///     .on_value_change(|s: &mut App, pressed| s.align = pressed.into_iter().next())
///     .item(ToggleGroupItem::icon("left", &LEFT, "Left"))
///     .item(ToggleGroupItem::icon("right", &RIGHT, "Right"))
///     .build(&k);
/// ```
pub struct ToggleGroup {
    value: Vec<String>,
    multiple: bool,
    items: Vec<ToggleGroupItem>,
    variant: ToggleVariant,
    size: ToggleSize,
    spacing: f32,
    vertical: bool,
    disabled: bool,
    label: String,
    on_value_change: Option<ValueHandler>,
}

impl ToggleGroup {
    /// `value` has the pressed items' values: an `Option` or a list.
    pub fn new(value: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        Self {
            value: value.into_iter().map(|v| v.as_ref().to_owned()).collect(),
            multiple: false,
            items: Vec::new(),
            variant: ToggleVariant::default(),
            size: ToggleSize::default(),
            spacing: 2.0,
            vertical: false,
            disabled: false,
            label: String::new(),
            on_value_change: None,
        }
    }

    /// Lets several items be pressed at once.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }

    pub fn item(mut self, item: ToggleGroupItem) -> Self {
        self.items.push(item);
        self
    }

    /// Runs with the values that should be pressed from now on.
    pub fn on_value_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<String>) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(move |s, value| f(s.downcast::<S>(), value)));
        self
    }

    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ToggleSize) -> Self {
        self.size = size;
        self
    }

    /// The space between items, in steps of 4 points. At 0 they join into one strip.
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    /// `orientation="vertical"`.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The name screen readers say for the group.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The values once this one has been pressed.
    fn after(&self, value: &str) -> Vec<String> {
        let on = self.value.iter().any(|v| v == value);
        let mut next = if self.multiple {
            self.value.clone()
        } else {
            Vec::new()
        };
        next.retain(|v| v != value);
        if !on {
            next.push(value.to_owned());
        }
        next
    }

    pub fn build(mut self, k: &Kit) -> El {
        let items = std::mem::take(&mut self.items);
        let (group, axis) = if self.vertical {
            (col(), FocusGroupAxis::Vertical)
        } else {
            (row().items_center(), FocusGroupAxis::Horizontal)
        };
        let mut group = group
            .w_fit()
            .gap(self.spacing * 4.0)
            .role("group")
            .disabled(self.disabled)
            .focus_group()
            .focus_group_axis(axis)
            .focus_group_memory(true);
        if !self.label.is_empty() {
            group = group.label(&self.label);
        }

        let last = items.len().saturating_sub(1);
        group.children(items.into_iter().enumerate().map(|(i, item)| {
            let ToggleGroupItem { value, mut toggle } = item;
            toggle.pressed = self.value.contains(&value);
            toggle.variant = self.variant;
            toggle.size = self.size;
            toggle.joined = (self.spacing == 0.0).then_some(Joined {
                vertical: self.vertical,
                first: i == 0,
                last: i == last,
            });
            toggle.on_press = self.on_value_change.clone().map(|f| {
                let next = self.after(&value);
                TxHandler::from_erased(move |s, _| f(s, next.clone()))
            });
            toggle.disabled(self.disabled).build(k).key(value)
        }))
    }
}

/// Its `value` is also its key.
pub struct ToggleGroupItem {
    value: String,
    toggle: Toggle,
}

impl ToggleGroupItem {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            toggle: Toggle::new(label, false),
        }
    }

    /// Shows only `icon`. `label` names it for screen readers.
    pub fn icon(value: impl Into<String>, icon: &'static Icon, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            toggle: Toggle::icon(icon, label, false),
        }
    }

    /// An icon before the label (`data-icon="inline-start"`).
    pub fn icon_start(mut self, icon: &'static Icon) -> Self {
        self.toggle = self.toggle.icon_start(icon);
        self
    }

    /// An icon after the label (`data-icon="inline-end"`).
    pub fn icon_end(mut self, icon: &'static Icon) -> Self {
        self.toggle = self.toggle.icon_end(icon);
        self
    }

    /// `aria-invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.toggle = self.toggle.invalid(invalid);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.toggle = self.toggle.disabled(disabled);
        self
    }

    /// Paints one state whatever the pointer and keyboard do, for a gallery.
    pub fn state(mut self, state: State) -> Self {
        self.toggle = self.toggle.state(state);
        self
    }
}
