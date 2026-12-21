//! Input Group.
//!
//! shadcn source: `bases/base/ui/input-group.tsx` and "MARK: Input Group" in
//! `styles/style-nova.css`.

use rune::{El, Icon, IntoPressHandler, col, icon, row, text};
use rune_kit_core::{Kit, State};

use super::button::{Button, ButtonSize, ButtonVariant, Metrics};
use super::input::{FieldFrame, Input};
use super::textarea::Textarea;
use super::theme::{Joined, MEDIUM, TEXT_SM, Tokens, weight};

enum Control {
    Input(Input),
    Textarea(Textarea),
}

/// An `Input` or a `Textarea` with icons, text and buttons inside its border. A press on any of it
/// but a button goes to the text.
///
/// ```ignore
/// # use rune::{Icon, TextEdit};
/// # use runecn::{theme, ui::{input::Input, input_group::{InputGroup, InputGroupAddon, InputGroupButton}}};
/// # struct App { query: TextEdit }
/// # let s = App { query: TextEdit::default() };
/// # static SEARCH: Icon = Icon::svg("search", "<svg viewBox='0 0 24 24'/>");
/// let k = theme::kit(false);
/// let clear = InputGroupButton::new("Clear")
///     .on_press(|s: &mut App| s.query = TextEdit::default());
/// InputGroup::input(
///     Input::new(&s.query)
///         .label("Search")
///         .on_edit(|s: &mut App| &mut s.query),
/// )
/// .addon(InputGroupAddon::inline_start().icon(&SEARCH))
/// .addon(InputGroupAddon::inline_end().button(clear))
/// .build(&k);
/// ```
pub struct InputGroup {
    control: Control,
    addons: Vec<InputGroupAddon>,
    joined: Option<Joined>,
}

impl InputGroup {
    /// `InputGroupInput`. The group takes its focus, disabled and invalid looks from the input.
    pub fn input(input: Input) -> Self {
        Self::with(Control::Input(input))
    }

    /// `InputGroupTextarea`.
    pub fn textarea(textarea: Textarea) -> Self {
        Self::with(Control::Textarea(textarea))
    }

    fn with(control: Control) -> Self {
        Self {
            control,
            addons: Vec::new(),
            joined: None,
        }
    }

    pub fn addon(mut self, addon: InputGroupAddon) -> Self {
        self.addons.push(addon);
        self
    }

    /// Its place in a `ButtonGroup`.
    pub fn joined(mut self, joined: Joined) -> Self {
        self.joined = Some(joined);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let has = |align: Align| self.addons.iter().any(|addon| addon.align == align);
        let stacked = has(Align::BlockStart) || has(Align::BlockEnd);
        let (above, below) = (has(Align::BlockStart), has(Align::BlockEnd));
        let space = |align: Align| {
            let mut beside = self.addons.iter().filter(|addon| addon.align == align);
            match (has(align), beside.any(|addon| addon.tight)) {
                (false, _) => 10.0,
                (true, false) => 6.0,
                (true, true) => 2.0,
            }
        };

        let (mut state, invalid, control, height) = match self.control {
            Control::Input(input) => {
                let (state, invalid) = (input.state, input.invalid);
                let text = input
                    .content(&t)
                    .pl(space(Align::InlineStart))
                    .pr(space(Align::InlineEnd));
                if stacked {
                    // Here a browser makes an input as high as Geist's own line, 18 points, and the
                    // space around it.
                    let top = if below { 12.0 } else { 4.0 };
                    let bottom = if above { 12.0 } else { 4.0 };
                    let line = row().h(top + 18.0 + bottom);
                    let text = text.pt(top).pb(bottom);
                    (state, invalid, line.child(text), None)
                } else {
                    (state, invalid, row().h(32.0).child(text), Some(32.0))
                }
            }
            Control::Textarea(textarea) => {
                let (state, invalid) = (textarea.state, textarea.invalid);
                let text = textarea.content(&t);
                let text = col().min_h(64.0).px(10.0).py(8.0).child(text);
                (state, invalid, text, None)
            }
        };
        let control = control.w_full().min_w(0.0);
        let control = if state == State::Disabled {
            control.layer_opacity(0.5)
        } else {
            control
        };
        if self.addons.iter().any(InputGroupAddon::disabled) {
            // `has-disabled:`: one disabled button fades the whole group.
            state = State::Disabled;
        }

        let (mut before, mut after, mut keys) = (Vec::new(), Vec::new(), Vec::new());
        for (i, addon) in self.addons.into_iter().enumerate() {
            let side = match addon.align {
                Align::InlineStart | Align::BlockStart => &mut before,
                Align::InlineEnd | Align::BlockEnd => &mut after,
            };
            keys.push(format!("addon-{i}"));
            side.push(addon.build(k).key(&keys[i]));
        }
        let content = if stacked {
            col().children(before).child(control)
        } else {
            let line = row().items_center().children(before);
            line.child(control.grow(1.0))
        };
        let content = content.w_full().min_w(0.0).children(after);

        let frame = FieldFrame {
            state,
            invalid,
            invalid_border: t.destructive,
            joined: self.joined,
            buttons: keys,
        };
        let e = frame.around(content, &t, k.dark);
        match height {
            Some(height) => e.h(height),
            None => e,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Align {
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

enum Part {
    Icon(&'static Icon),
    Text(String),
    Kbd(El),
    Button(InputGroupButton),
    Other(El),
}

/// What stands beside the text, or above or below it.
///
/// ```ignore
/// # use runecn::ui::{input_group::{InputGroupAddon, InputGroupButton}, kbd::Kbd};
/// # let k = runecn::theme::kit(false);
/// InputGroupAddon::inline_start().text("https://").tight();
/// InputGroupAddon::inline_end().kbd(Kbd::new("K").build(&k));
/// InputGroupAddon::block_end()
///     .text("0/240")
///     .child(rune::el().grow(1.0))
///     .button(InputGroupButton::new("Send"));
/// ```
pub struct InputGroupAddon {
    align: Align,
    parts: Vec<Part>,
    line: bool,
    tight: bool,
}

impl InputGroupAddon {
    /// Before the text.
    pub fn inline_start() -> Self {
        Self::at(Align::InlineStart)
    }

    /// After the text.
    pub fn inline_end() -> Self {
        Self::at(Align::InlineEnd)
    }

    /// Above the text.
    pub fn block_start() -> Self {
        Self::at(Align::BlockStart)
    }

    /// Below the text.
    pub fn block_end() -> Self {
        Self::at(Align::BlockEnd)
    }

    fn at(align: Align) -> Self {
        Self {
            align,
            parts: Vec::new(),
            line: false,
            tight: false,
        }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.parts.push(Part::Icon(icon));
        self
    }

    /// `InputGroupText`.
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.parts.push(Part::Text(text.into()));
        self
    }

    /// A built `Kbd`.
    pub fn kbd(mut self, kbd: El) -> Self {
        self.parts.push(Part::Kbd(kbd));
        self
    }

    pub fn button(mut self, button: InputGroupButton) -> Self {
        self.parts.push(Part::Button(button));
        self
    }

    /// Anything else, such as a `Spinner`, or `el().grow(1.0)` to push what follows to the far end.
    pub fn child(mut self, child: El) -> Self {
        self.parts.push(Part::Other(child));
        self
    }

    /// A line between a [`InputGroupAddon::block_start`] or a [`InputGroupAddon::block_end`] and the
    /// text (`className="border-b"` and `"border-t"`).
    pub fn line(mut self) -> Self {
        self.line = true;
        self
    }

    /// Closer to the input, so that the two read as one, as in "https://example.com". For an addon
    /// before or after the text (`className="pl-0.5!"` on shadcn's input).
    pub fn tight(mut self) -> Self {
        self.tight = true;
        self
    }

    fn disabled(&self) -> bool {
        self.parts
            .iter()
            .any(|part| matches!(part, Part::Button(b) if b.button.state == State::Disabled))
    }

    fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        // Pulled towards the border, so that the space around a button is the same on each side.
        let pull = self.parts.iter().fold(0.0_f32, |pull, part| match part {
            Part::Button(_) => -4.8,
            Part::Kbd(_) => pull.min(-2.4),
            _ => pull,
        });
        let parts = self.parts.into_iter().map(|part| match part {
            Part::Icon(i) => icon(i, 16.0).color(t.muted_foreground).a11y_hidden(),
            Part::Text(words) => text(words)
                .font(weight(TEXT_SM, MEDIUM))
                .color(t.muted_foreground),
            Part::Kbd(kbd) => kbd.radius(t.radius - 5.0),
            Part::Button(button) => button.build(k),
            Part::Other(child) => child,
        });

        let e = row().items_center().gap(8.0).py(6.0).children(parts);
        let line = if self.line { 1.0 } else { 0.0 };
        match self.align {
            Align::InlineStart => e.pl(8.0).ml(pull),
            Align::InlineEnd => e.pr(8.0).mr(pull),
            Align::BlockStart => e
                .w_full()
                .px(10.0)
                .pt(8.0)
                .pb(if self.line { 8.0 } else { 6.0 })
                .border_sides([0.0, 0.0, line, 0.0], t.border)
                .border_layout(),
            Align::BlockEnd => e
                .w_full()
                .px(10.0)
                .pt(if self.line { 8.0 } else { 6.0 })
                .pb(8.0)
                .border_sides([line, 0.0, 0.0, 0.0], t.border)
                .border_layout(),
        }
    }
}

/// On an [`InputGroupButton::icon`], these are shadcn's `icon-xs` and `icon-sm`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputGroupButtonSize {
    #[default]
    Xs,
    Sm,
}

/// A small `Button` for an [`InputGroupAddon`]. It is a ghost one unless you set another variant.
pub struct InputGroupButton {
    button: Button,
    icon_only: bool,
    size: InputGroupButtonSize,
    key: Option<String>,
}

impl InputGroupButton {
    pub fn new(label: impl Into<String>) -> Self {
        Self::with(Button::new(label), false)
    }

    /// Shows only `icon`. `label` names it for screen readers.
    pub fn icon(icon: &'static Icon, label: impl Into<String>) -> Self {
        Self::with(Button::icon(icon, label), true)
    }

    fn with(button: Button, icon_only: bool) -> Self {
        Self {
            button: button.variant(ButtonVariant::Ghost),
            icon_only,
            size: InputGroupButtonSize::default(),
            key: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.button = self.button.variant(variant);
        self
    }

    pub fn size(mut self, size: InputGroupButtonSize) -> Self {
        self.size = size;
        self
    }

    /// An icon before the label.
    pub fn icon_start(mut self, icon: &'static Icon) -> Self {
        self.button = self.button.icon_start(icon);
        self
    }

    /// An icon after the label.
    pub fn icon_end(mut self, icon: &'static Icon) -> Self {
        self.button = self.button.icon_end(icon);
        self
    }

    /// Fades the whole group, as shadcn does.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.button = self.button.disabled(disabled);
        self
    }

    /// Paints one state whatever the pointer and keyboard do, for a gallery.
    pub fn state(mut self, state: State) -> Self {
        self.button = self.button.state(state);
        self
    }

    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.button = self.button.on_press(handler);
        self
    }

    fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let base = Metrics::new(ButtonSize::Default, self.icon_only, &t);
        let metrics = match self.size {
            InputGroupButtonSize::Xs => Metrics {
                height: 24.0,
                pad: 6.0,
                gap: 4.0,
                radius: t.radius - 3.0,
                icon: if self.icon_only { 16.0 } else { 14.0 },
                ..base
            },
            InputGroupButtonSize::Sm => Metrics { gap: 8.0, ..base },
        };
        let mut button = self.button;
        button.metrics = Some(metrics);
        let e = button.build(k);
        match self.key {
            Some(key) => e.key(key),
            None => e,
        }
    }
}
