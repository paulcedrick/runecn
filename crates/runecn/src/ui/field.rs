//! Field.
//!
//! shadcn source: `bases/base/ui/field.tsx` and "MARK: Field" in `styles/style-nova.css`.

use rune::{Color, Curve, El, TextStyle, TxHandler, col, el, row, text};
use rune_headless as headless;
use rune_kit_core::{Kit, State};

use super::label::{self, Label};
use super::separator::Separator;
use super::theme::{MEDIUM, RING_WIDTH, TEXT_BASE, TEXT_SM, Tokens, fade, weight};

/// `leading-snug` and `leading-normal`, on `text-sm`.
const SNUG: f32 = 19.25;
const LOOSE: f32 = 21.0;

/// A form control with its label, its help and its error, in the order you add them.
///
/// `new` takes the control's key. Pressing the label focuses the control, and toggles it if it is a
/// Checkbox, a Switch or a radio button. Screen readers read the help and the error after the
/// control's name. For the name itself, give the control `.labelled_by("<key>-label")`.
///
/// ```ignore
/// # use rune::TextEdit;
/// # use runecn::{theme, ui::{field::Field, input::Input}};
/// # struct App { email: TextEdit, error: Option<String> }
/// # let s = App { email: TextEdit::default(), error: None };
/// let k = theme::kit(false);
/// Field::new("email")
///     .label("Email")
///     .control(
///         Input::new(&s.email)
///             .labelled_by("email-label")
///             .invalid(s.error.is_some())
///             .on_edit(|s: &mut App| &mut s.email)
///             .build(&k),
///     )
///     .description("We never share it.")
///     .error(s.error.clone())
///     .build(&k);
/// ```
///
/// A Checkbox or a Switch goes beside its label, with any help under the label:
///
/// ```ignore
/// # use runecn::{theme, ui::{field::{Field, FieldContent}, switch::Switch}};
/// # struct App { airplane: bool }
/// # let s = App { airplane: false };
/// let k = theme::kit(false);
/// Field::new("airplane")
///     .horizontal(true)
///     .content(
///         FieldContent::new()
///             .label("Airplane mode")
///             .description("Turns off every connection."),
///     )
///     .control(
///         Switch::new(s.airplane)
///             .labelled_by("airplane-label")
///             .on_checked_change(|s: &mut App, on| s.airplane = on)
///             .build(&k),
///     )
///     .build(&k);
/// ```
pub struct Field {
    key: String,
    parts: Vec<Part>,
    horizontal: bool,
    invalid: bool,
    card: Option<bool>,
    state: State,
}

enum Part {
    Label(String),
    Title(String),
    Description(String),
    Error(Vec<String>),
    Control(El),
    Content(FieldContent),
    Other(El),
}

impl Field {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            parts: Vec::new(),
            horizontal: false,
            invalid: false,
            card: None,
            state: State::Rest,
        }
    }

    /// `FieldLabel`. It gets the key `<key>-label`.
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.parts.push(Part::Label(text.into()));
        self
    }

    /// `FieldTitle`: looks like a label, and does nothing when pressed. It gets the key
    /// `<key>-label` too.
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.parts.push(Part::Title(text.into()));
        self
    }

    /// The built control, such as an `Input`. It gets this field's key, unless it has one.
    ///
    /// Beside its label, an `Input`, a `Textarea` or a `Slider` needs a width: `.w(..)` after its
    /// `build`.
    pub fn control(mut self, control: El) -> Self {
        self.parts.push(Part::Control(control));
        self
    }

    /// `FieldDescription`: help for filling it in.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.parts.push(Part::Description(text.into()));
        self
    }

    /// `FieldError`: what is wrong, if anything is. It also makes the field [`Field::invalid`].
    pub fn error(self, error: impl Into<Option<String>>) -> Self {
        self.errors(error.into())
    }

    /// `FieldError` with a list, if there is more than one.
    pub fn errors(mut self, errors: impl IntoIterator<Item = String>) -> Self {
        self.parts.push(Part::Error(unique(errors)));
        self
    }

    /// What goes beside the control, if it is more than a label.
    pub fn content(mut self, content: FieldContent) -> Self {
        self.parts.push(Part::Content(content));
        self
    }

    /// Anything else, such as a `Button` beside another.
    pub fn child(mut self, child: El) -> Self {
        self.parts.push(Part::Other(child));
        self
    }

    /// Puts the parts side by side. For shadcn's `responsive`, pass whether there is room: from 448
    /// points.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// Makes the label red. The control has its own `invalid`.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Fades the label, and stops presses on it. The control has its own `disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        if disabled {
            self.state = State::Disabled;
        }
        self
    }

    /// Paints a [`Field::card`] in one state whatever the pointer and focus do, for a gallery.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    /// Puts the field in a box that is one large label, a `Field` inside a `FieldLabel` in shadcn. A
    /// press anywhere on it toggles the control; `checked` is whether that is on. Use
    /// [`FieldContent::title`] for its name.
    pub fn card(mut self, checked: bool) -> Self {
        self.card = Some(checked);
        self
    }

    pub fn build(mut self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let disabled = self.state == State::Disabled;
        let has_content = self.parts.iter().any(|p| matches!(p, Part::Content(_)));

        // What screen readers read after the control's name, in the order it is on screen.
        let mut help = Vec::new();
        for part in &self.parts {
            match part {
                Part::Content(content) => content.parts.iter().for_each(|p| p.help(&mut help)),
                part => part.help(&mut help),
            }
        }
        let mut control_key = self.key.clone();
        let mut toggles = false;
        for part in &mut self.parts {
            if let Part::Control(control) = part {
                if let Some(key) = control.key_ref() {
                    control_key = key.to_owned();
                }
                let role = control.role_name();
                toggles = matches!(role, "checkbox" | "radio" | "switch");
                let mut e = std::mem::replace(control, el()).key(&control_key);
                for text in &help {
                    e = e.append_control_description(text);
                }
                if self.horizontal && has_content && matches!(role, "checkbox" | "radio") {
                    e = e.mt(1.0);
                }
                *control = e;
            }
        }

        let errors = |p: &Part| matches!(p, Part::Error(errors) if !errors.is_empty());
        let wrong = self.parts.iter().any(|p| match p {
            Part::Content(content) => content.parts.iter().any(errors),
            p => errors(p),
        });
        let cx = Context {
            key: &self.key,
            control: &control_key,
            toggles,
            ink: if self.invalid || wrong {
                t.destructive
            } else {
                t.foreground
            },
            disabled,
            fills: !self.horizontal,
            grows: self.horizontal,
        };
        let parts = build_parts(self.parts, &cx, None, k);
        let field = if self.horizontal {
            let row = row().children(parts);
            if has_content {
                row.items_start()
            } else {
                row.items_center()
            }
        } else {
            col().children(parts)
        };
        let field = field.w_full().gap(8.0);

        let Some(checked) = self.card else {
            return field;
        };
        let (fill, border) = match (checked, k.dark) {
            (false, _) => (Color::TRANSPARENT, t.border),
            (true, false) => (fade(t.primary, 0.05), fade(t.primary, 0.3)),
            (true, true) => (fade(t.primary, 0.1), fade(t.primary, 0.2)),
        };
        let hover = fade(t.muted, 0.5);
        let ring = fade(t.ring, 0.5);
        let forced = self.state == State::Hover;
        let mut inside = col()
            .w_full()
            .padding(10.0)
            .radius(t.radius_lg())
            .border(1.0, border)
            .border_layout()
            .fill(if forced { hover } else { fill })
            .instant_changes()
            .child(field);
        // Not the button that a press would make of it: the control is what screen readers use.
        let mut card = col().w_full().radius(t.radius_lg()).role("group");
        if self.state == State::Focus {
            inside = inside.outline(1.0, -1.0, t.ring);
            card = card.outline(RING_WIDTH, 0.0, ring);
        } else {
            inside = inside.focus_visible_within_ring(1.0, -1.0, t.ring);
            card = card.focus_visible_within_ring(RING_WIDTH, 0.0, ring);
        }
        if !disabled {
            inside = inside
                .hover_fill(hover)
                .hover_motion(Curve::Instant, Curve::Instant);
            card = card.on_press(TxHandler::any(move |tx| label::press(tx, &control_key)));
        }
        card.child(inside)
    }
}

/// `FieldContent`: what stands beside a control, as a column.
#[derive(Default)]
pub struct FieldContent {
    parts: Vec<Part>,
}

impl FieldContent {
    pub fn new() -> Self {
        Self::default()
    }

    /// See [`Field::label`].
    pub fn label(mut self, text: impl Into<String>) -> Self {
        self.parts.push(Part::Label(text.into()));
        self
    }

    /// See [`Field::title`].
    pub fn title(mut self, text: impl Into<String>) -> Self {
        self.parts.push(Part::Title(text.into()));
        self
    }

    /// See [`Field::description`].
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.parts.push(Part::Description(text.into()));
        self
    }

    /// See [`Field::error`].
    pub fn error(self, error: impl Into<Option<String>>) -> Self {
        self.errors(error.into())
    }

    /// See [`Field::errors`].
    pub fn errors(mut self, errors: impl IntoIterator<Item = String>) -> Self {
        self.parts.push(Part::Error(unique(errors)));
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.parts.push(Part::Other(child));
        self
    }
}

/// What a part needs to know about the field it is in.
struct Context<'a> {
    key: &'a str,
    control: &'a str,
    toggles: bool,
    ink: Color,
    disabled: bool,
    /// A label is as wide as the field, or as its text.
    fills: bool,
    /// A label takes the space the control leaves.
    grows: bool,
}

impl Part {
    fn help(&self, to: &mut Vec<String>) {
        match self {
            Part::Description(text) => to.push(text.clone()),
            Part::Error(errors) => to.extend(errors.iter().cloned()),
            _ => {}
        }
    }
}

fn unique(errors: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for error in errors {
        if !error.is_empty() && !seen.contains(&error) {
            seen.push(error);
        }
    }
    seen
}

fn build_parts(
    mut parts: Vec<Part>,
    cx: &Context,
    legend: Option<FieldLegendVariant>,
    k: &Kit,
) -> Vec<El> {
    let t = k.ext::<Tokens>();
    parts.retain(|part| !matches!(part, Part::Error(errors) if errors.is_empty()));
    let count = parts.len();
    let name_font = weight(TEXT_SM, MEDIUM).lh(SNUG);
    let parts = parts.into_iter().enumerate();
    let parts = parts.map(|(i, part)| match part {
        Part::Label(words) => {
            let label = Label::new(words).disabled(cx.disabled);
            let label = if cx.toggles {
                label.toggles(cx.control)
            } else {
                label.html_for(cx.control)
            };
            let label = label.build(k).font(name_font).color(cx.ink).wrap();
            let label = label.key(format!("{}-label", cx.key));
            match cx {
                Context { fills: true, .. } => label.w_full(),
                Context { grows: true, .. } => label.grow(1.0),
                _ => label,
            }
        }
        Part::Title(words) => text(words)
            .font(name_font)
            .color(cx.ink)
            .wrap()
            .opacity(if cx.disabled { 0.5 } else { 1.0 })
            .key(format!("{}-label", cx.key)),
        Part::Description(words) => {
            // It moves closer to what it explains.
            let up = match (i, legend) {
                (0, Some(FieldLegendVariant::Legend)) => -6.0,
                _ if i + 2 == count => -4.0,
                _ => 0.0,
            };
            text(words)
                .font(TEXT_SM.lh(LOOSE))
                .color(t.muted_foreground)
                .wrap()
                .w_full()
                .mt(up)
        }
        Part::Error(errors) => error(errors, t.destructive),
        Part::Control(control) | Part::Other(control) => control,
        Part::Content(content) => {
            let cx = Context {
                fills: false,
                grows: false,
                ..*cx
            };
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .items_start()
                .children(build_parts(content.parts, &cx, None, k))
        }
    });
    parts.collect()
}

fn error(errors: Vec<String>, ink: Color) -> El {
    let line = |s: &str| text(s).font(TEXT_SM).color(ink).wrap();
    let e = match errors.as_slice() {
        [one] => line(one).w_full(),
        many => col().pl(16.0).gap(4.0).children(many.iter().map(|one| {
            let dot = el()
                .absolute(-12.5, 8.5)
                .size(4.5, 4.5)
                .radius(2.25)
                .fill(ink);
            row().child(line(one).grow(1.0)).child(dot)
        })),
    };
    headless::TextField::error_live_region(e.role("alert"))
}

/// Fields under each other, as wide as their parent.
///
/// ```ignore
/// # use runecn::{theme, ui::field::{Field, FieldGroup, FieldSeparator}};
/// # let k = theme::kit(false);
/// # let (name, email) = (Field::new("name").build(&k), Field::new("email").build(&k));
/// FieldGroup::new()
///     .child(name)
///     .child(FieldSeparator::new().text("Or").build(&k))
///     .child(email)
///     .build(&k);
/// ```
#[derive(Default)]
pub struct FieldGroup {
    children: Vec<El>,
    checkboxes: bool,
    nested: bool,
}

impl FieldGroup {
    pub fn new() -> Self {
        Self::default()
    }

    /// Closer together, for a list of checkboxes (`data-slot="checkbox-group"`).
    pub fn checkboxes() -> Self {
        Self {
            checkboxes: true,
            ..Self::default()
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

    /// A group inside this one, whose fields are closer together.
    pub fn group(mut self, mut group: FieldGroup) -> Self {
        group.nested = true;
        self.children.push(group.column());
        self
    }

    pub fn build(self, _: &Kit) -> El {
        self.column()
    }

    fn column(self) -> El {
        let gap = match (self.nested, self.checkboxes) {
            (true, _) => 16.0,
            (_, true) => 12.0,
            _ => 20.0,
        };
        col().w_full().gap(gap).children(self.children)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldLegendVariant {
    /// The heading of a part of a form.
    #[default]
    Legend,
    /// As large as a field's label, for a RadioGroup or a list of checkboxes.
    Label,
}

/// Fields that belong together, under a `FieldLegend`, which names them for screen readers.
///
/// ```ignore
/// # use runecn::{theme, ui::{field::{FieldLegendVariant, FieldSet}, radio_group::RadioGroup}};
/// # let k = theme::kit(false);
/// # let plans = RadioGroup::new(None).build(&k);
/// FieldSet::new("Plan")
///     .variant(FieldLegendVariant::Label)
///     .description("You can change it later.")
///     .child(plans)
///     .build(&k);
/// ```
pub struct FieldSet {
    legend: String,
    variant: FieldLegendVariant,
    parts: Vec<Part>,
    closer: bool,
}

impl FieldSet {
    pub fn new(legend: impl Into<String>) -> Self {
        Self {
            legend: legend.into(),
            variant: FieldLegendVariant::default(),
            parts: Vec::new(),
            closer: false,
        }
    }

    pub fn variant(mut self, variant: FieldLegendVariant) -> Self {
        self.variant = variant;
        self
    }

    /// `FieldDescription`.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.parts.push(Part::Description(text.into()));
        self
    }

    /// `FieldError`: what is wrong with them together, if anything is.
    pub fn error(mut self, error: impl Into<Option<String>>) -> Self {
        self.parts.push(Part::Error(unique(error.into())));
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.closer |= child.role_name() == "radiogroup";
        self.parts.push(Part::Other(child));
        self
    }

    pub fn group(mut self, group: FieldGroup) -> Self {
        self.closer |= group.checkboxes;
        self.parts.push(Part::Other(group.column()));
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let mut help = Vec::new();
        self.parts.iter().for_each(|part| part.help(&mut help));
        let cx = Context {
            key: "",
            control: "",
            toggles: false,
            ink: t.foreground,
            disabled: false,
            fills: true,
            grows: false,
        };
        let parts = build_parts(self.parts, &cx, Some(self.variant), k);
        let font: TextStyle = match self.variant {
            FieldLegendVariant::Legend => TEXT_BASE,
            FieldLegendVariant::Label => TEXT_SM,
        };
        let legend = text(&self.legend).font(weight(font, MEDIUM));
        let gap = if self.closer { 12.0 } else { 16.0 };
        let mut set = col().w_full().role("group").label(self.legend);
        for text in &help {
            set = set.append_control_description(text);
        }
        set.child(legend.color(t.foreground).wrap().mb(6.0))
            .child(col().w_full().gap(gap).children(parts))
    }
}

/// A line between the fields of a [`FieldGroup`], with or without a word on it.
#[derive(Default)]
pub struct FieldSeparator {
    text: String,
}

impl FieldSeparator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let line = row().w_full().child(Separator::horizontal().build(k));
        let e = row().w_full().h(20.0).my(-8.0).justify_center();
        let e = e.child(line.absolute(0.0, 10.0));
        if self.text.is_empty() {
            return e;
        }
        let words = text(self.text).font(TEXT_SM).color(t.muted_foreground);
        e.child(row().px(8.0).fill(t.background).child(words))
    }
}
