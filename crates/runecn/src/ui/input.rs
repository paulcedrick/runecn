//! Input.
//!
//! shadcn source: `bases/base/ui/input.tsx` and "MARK: Input" in `styles/style-nova.css`.
//! `rune-headless` supplies the name, description and states screen readers get, and Rune the
//! editing. The text, caret and selection live in a `TextEdit` the app holds.

use rune::{Color, El, TextEdit, Tx, row};
use rune_headless as headless;
use rune_kit_core::{Kit, State};

use super::theme::{Joined, RING_WIDTH, TEXT_SM, Tokens, fade};

/// Fills its parent's width; set another with `.w(..)` after `build`.
///
/// ```ignore
/// # use rune::TextEdit;
/// # use runecn::{theme, ui::{input::Input, label::Label}};
/// # struct App { email: TextEdit }
/// # let s = App { email: TextEdit::default() };
/// let k = theme::kit(false);
/// Label::new("Email").build(&k).key("email-label");
/// Input::new(&s.email)
///     .placeholder("you@example.com")
///     .labelled_by("email-label")
///     .on_edit(|s: &mut App| &mut s.email)
///     .build(&k)
///     .key("email");
/// ```
pub struct Input {
    field: headless::TextField,
    placeholder: String,
    labelled_by: Option<String>,
    autofocus: bool,
    pub(super) invalid: bool,
    joined: Option<Joined>,
    pub(super) state: State,
}

impl Input {
    pub fn new(edit: &TextEdit) -> Self {
        Self {
            field: headless::TextField::input(edit, TEXT_SM),
            placeholder: String::new(),
            labelled_by: None,
            autofocus: false,
            invalid: false,
            joined: None,
            state: State::Rest,
        }
    }

    /// Shown while the field is empty. It also names the field if nothing else does.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The name screen readers say. Use [`Input::labelled_by`] if there is a label on screen.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.field = self.field.label(label);
        self
    }

    /// The key of the text that names this field, such as a `Label`.
    pub fn labelled_by(mut self, key: impl Into<String>) -> Self {
        self.labelled_by = Some(key.into());
        self
    }

    /// Help or an error that screen readers read after the name. Nothing is drawn.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.field = self.field.description(description);
        self
    }

    /// `aria-invalid`: a red border and ring.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// `type="password"`: shows dots, and keeps the text out of copies and screen readers.
    pub fn secure(mut self, secure: bool) -> Self {
        self.field = self.field.secure(secure);
        self
    }

    /// The text can be selected and copied, not changed.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.field = self.field.read_only(read_only);
        self
    }

    /// Takes focus when the dialog it is in opens, instead of the first field there.
    pub fn autofocus(mut self) -> Self {
        self.autofocus = true;
        self
    }

    /// Its place in a `ButtonGroup`. It fills what the rest of the group leaves.
    pub fn joined(mut self, joined: Joined) -> Self {
        self.joined = Some(joined);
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

    /// Where the app keeps this field's `TextEdit`. Without it, nothing can be typed.
    pub fn on_edit<S: 'static>(
        mut self,
        edit: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static,
    ) -> Self {
        self.field = self.field.on_edit(edit);
        self
    }

    /// Runs after each change to the text.
    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.field = self.field.on_change(f);
        self
    }

    /// Runs when Enter is pressed.
    pub fn on_submit<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.field = self.field.on_submit(f);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let (state, invalid, joined) = (self.state, self.invalid, self.joined);
        let frame = FieldFrame {
            state,
            invalid,
            joined,
            invalid_border: fade(t.destructive, if k.dark { 0.5 } else { 1.0 }),
            buttons: Vec::new(),
        };
        let content = self.content(&t).px(10.0);
        frame.around(content, &t, k.dark).h(32.0)
    }

    /// The text and the caret, with nothing around them.
    pub(super) fn content(self, t: &Tokens) -> El {
        let disabled = self.state == State::Disabled;
        let mut field = self.field.disabled(disabled).invalid(self.invalid);
        if self.labelled_by.is_none() {
            field = field.placeholder_text(self.placeholder.clone());
        }
        let mut editor = field
            .build()
            .grow(1.0)
            .min_w(0.0)
            .color(t.foreground)
            .placeholder(self.placeholder, t.muted_foreground);
        if let Some(key) = self.labelled_by {
            editor = editor.labelled_by(key);
        }
        if self.autofocus {
            editor = editor.autofocus();
        }
        // A long value is cut at the padding, not at the border.
        let cut = row().grow(1.0).min_w(0.0).clip_rounded(0.0).child(editor);
        row().grow(1.0).min_w(0.0).items_center().child(cut)
    }
}

/// The fill, border and focus look of a text field, around what is in it: one `Input`, or all of an
/// `InputGroup`.
pub(super) struct FieldFrame {
    pub state: State,
    pub invalid: bool,
    pub invalid_border: Color,
    pub joined: Option<Joined>,
    /// Keys of the parts whose focus isn't the field's.
    pub buttons: Vec<String>,
}

impl FieldFrame {
    pub fn around(self, content: El, t: &Tokens, dark: bool) -> El {
        let disabled = self.state == State::Disabled;
        let fill = match (dark, disabled) {
            (false, false) => Color::TRANSPARENT,
            (false, true) => fade(t.input, 0.5),
            (true, false) => fade(t.input, 0.3),
            (true, true) => fade(t.input, 0.8),
        };
        let border = if self.invalid {
            self.invalid_border
        } else {
            t.input
        };
        let corners = self
            .joined
            .map_or([t.radius_lg(); 4], |joined| joined.corners(t.radius_lg()));

        let mut frame = row()
            .items_center()
            .corners(corners)
            .fill(fill)
            .border(1.0, border)
            .border_layout()
            .child(content);
        // The editor carries the role and name. This box sends presses on anything else to it.
        let mut e = headless::TextField::textbox_container(row())
            .w_full()
            .min_w(0.0)
            .corners(corners);

        // Browsers show a text field's focus look for a press as well as the keyboard. The border
        // turns into a ring drawn over it: `TextEdit::focused` would be late, because the view
        // isn't rebuilt when Rune moves focus itself, as it does when a dialog opens.
        let ring = fade(t.ring, 0.5);
        if self.invalid {
            // Looks the same with and without focus.
            let ring = fade(t.destructive, if dark { 0.4 } else { 0.2 });
            e = e.outline(RING_WIDTH, 0.0, ring);
        } else if self.state == State::Focus {
            frame = frame.outline(1.0, -1.0, t.ring);
            e = e.outline(RING_WIDTH, 0.0, ring);
        } else {
            frame = frame.focus_within_ring(1.0, -1.0, t.ring);
            e = e.focus_within_ring(RING_WIDTH, 0.0, ring);
            for key in self.buttons {
                frame = frame.focus_within_ring_except(key.clone());
                e = e.focus_within_ring_except(key);
            }
        }
        if disabled {
            e = e.layer_opacity(0.5);
        }
        let Some(joined) = self.joined else {
            return e.child(frame.w_full());
        };
        // The line it shares with the item before is that one's. This cuts off its own, and the
        // focus border with it.
        let [top, _, _, left] = joined.borders().map(|width| Some(width - 1.0));
        let frame = frame.pin(left, top, Some(0.0), Some(0.0));
        let cut = row().w_full().h_full().clip_rounded(0.0).child(frame);
        // `focus-visible:z-10`: over the items beside it, or they would cover its ring.
        e.grow(1.0).paint_order(1).child(cut)
    }
}
