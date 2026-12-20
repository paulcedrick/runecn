//! Textarea.
//!
//! shadcn source: `bases/base/ui/textarea.tsx` and "MARK: Textarea" in `styles/style-nova.css`.
//! `rune-headless` supplies the name, description and states screen readers get, and Rune the
//! editing. The text, caret and selection live in a `TextEdit` the app holds.

use rune::{Color, El, ScrollSpec, TextEdit, Tx, col};
use rune_headless as headless;
use rune_kit_core::{Kit, State};

use super::theme::{RING_WIDTH, TEXT_SM, Tokens, fade};

/// Text over several lines. It fills its parent's width, starts 64 points tall and grows with its
/// text. `.max_h(..)` after `build` stops it there and scrolls the rest.
///
/// ```ignore
/// # use rune::TextEdit;
/// # use runecn::{theme, ui::{label::Label, textarea::Textarea}};
/// # struct App { bio: TextEdit }
/// # let s = App { bio: TextEdit::default() };
/// let k = theme::kit(false);
/// Label::new("Bio").html_for("bio").build(&k).key("bio-label");
/// Textarea::new(&s.bio)
///     .placeholder("Tell us about yourself")
///     .labelled_by("bio-label")
///     .on_edit(|s: &mut App| &mut s.bio)
///     .build(&k)
///     .key("bio");
/// ```
pub struct Textarea {
    field: headless::TextField,
    placeholder: String,
    labelled_by: Option<String>,
    autofocus: bool,
    pub(super) invalid: bool,
    pub(super) state: State,
}

impl Textarea {
    pub fn new(edit: &TextEdit) -> Self {
        Self {
            field: headless::TextField::area(edit, TEXT_SM).return_inserts_newline(true),
            placeholder: String::new(),
            labelled_by: None,
            autofocus: false,
            invalid: false,
            state: State::Rest,
        }
    }

    /// Shown while the field is empty. It also names the field if nothing else does.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The name screen readers say. Use [`Textarea::labelled_by`] if there is a label on screen.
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

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let disabled = self.state == State::Disabled;
        let (state, invalid) = (self.state, self.invalid);
        let content = self.content(&t);

        let fill = match (k.dark, disabled) {
            (false, false) => Color::TRANSPARENT,
            (false, true) => fade(t.input, 0.5),
            (true, false) => fade(t.input, 0.3),
            (true, true) => fade(t.input, 0.8),
        };
        let border = match (invalid, k.dark) {
            (false, _) => t.input,
            (true, false) => t.destructive,
            (true, true) => fade(t.destructive, 0.5),
        };

        let mut frame = col()
            .w_full()
            .grow(1.0)
            .shrink()
            .min_h(0.0)
            .px(10.0)
            .py(8.0)
            .radius(t.radius_lg())
            .fill(fill)
            .border(1.0, border)
            .border_layout()
            .child(content);
        // The editor carries the role and name. This box sends presses on its padding to it.
        let mut e = headless::TextField::textbox_container(col())
            .min_h(64.0)
            .w_full()
            .min_w(0.0)
            .radius(t.radius_lg());

        // As Input does: the focus look follows Rune's focus, and an invalid field keeps its own.
        let ring = fade(t.ring, 0.5);
        if invalid {
            let ring = fade(t.destructive, if k.dark { 0.4 } else { 0.2 });
            e = e.outline(RING_WIDTH, 0.0, ring);
        } else if state == State::Focus {
            frame = frame.outline(1.0, -1.0, t.ring);
            e = e.outline(RING_WIDTH, 0.0, ring);
        } else {
            frame = frame.focus_within_ring(1.0, -1.0, t.ring);
            e = e.focus_within_ring(RING_WIDTH, 0.0, ring);
        }
        if disabled {
            e = e.layer_opacity(0.5);
        }
        e.child(frame)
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
            .w_full()
            .color(t.foreground)
            .placeholder(self.placeholder, t.muted_foreground);
        if let Some(key) = self.labelled_by {
            editor = editor.labelled_by(key);
        }
        if self.autofocus {
            editor = editor.autofocus();
        }
        col()
            .w_full()
            .shrink()
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .child(editor)
    }
}
