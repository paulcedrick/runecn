//! Label.
//!
//! shadcn source: `bases/base/ui/label.tsx` and "MARK: Label" in `styles/style-nova.css`.

use rune::{El, ElementInfo, Key, KeyEvent, Mods, Tx, TxHandler, text};
use rune_kit_core::Kit;

use super::theme::{MEDIUM, TEXT_SM, Tokens, weight};

/// The name of a form control. To tie the two together, name the control's key here, and the
/// label's key in the control's `labelled_by`, which tells screen readers.
///
/// ```ignore
/// # use rune::TextEdit;
/// # use runecn::{theme, ui::{input::Input, label::Label}};
/// # let email = TextEdit::default();
/// let k = theme::kit(false);
/// Label::new("Email").html_for("email").build(&k).key("email-label");
/// Input::new(&email).labelled_by("email-label").build(&k).key("email");
/// ```
pub struct Label {
    text: String,
    disabled: bool,
    on_press: Option<TxHandler>,
}

impl Label {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            disabled: false,
            on_press: None,
        }
    }

    /// Pressing the label moves focus to the control with this key. For a Checkbox, a Switch or a
    /// radio button, use [`Label::toggles`].
    pub fn html_for(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        self.on_press = Some(TxHandler::any(move |tx| tx.focus(key.clone(), false)));
        self
    }

    /// Pressing the label focuses the Checkbox, Switch or radio button with this key, and presses
    /// it.
    pub fn toggles(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        self.on_press = Some(TxHandler::any(move |tx| press(tx, &key)));
        self
    }

    /// Fades the label along with the control it names, and stops presses on it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let label = text(self.text)
            .font(weight(TEXT_SM, MEDIUM).lh(14.0))
            .color(k.ext::<Tokens>().foreground)
            .opacity(if self.disabled { 0.5 } else { 1.0 });
        match self.on_press {
            Some(f) if !self.disabled => label.on_press(f),
            _ => label,
        }
    }
}

/// Focuses the control with this key and presses Space on it: Rune has no way to press another
/// element.
pub(super) fn press(tx: &mut Tx, key: &str) {
    let key = key.to_owned();
    tx.read_elements_erased(move |_, elements, tx| {
        // A disabled control takes no focus, and Space would go to whatever has it.
        let takes_focus = |e: &ElementInfo| e.focusable && e.key.as_deref() == Some(&key);
        if elements.iter().any(takes_focus) {
            tx.focus(key, false);
            tx.send_key(KeyEvent {
                key: Key::Text(" ".into()),
                mods: Mods::NONE,
            });
        }
    });
}
