//! Label.
//!
//! shadcn source: `bases/base/ui/label.tsx` and "MARK: Label" in `styles/style-nova.css`.

use rune::{El, text};
use rune_kit_core::Kit;

use super::theme::{MEDIUM, TEXT_SM, Tokens, weight};

/// The name of a form control. To tie the two together for screen readers, key the label and pass
/// the same key to the control's `labelled_by`.
///
/// ```ignore
/// # use runecn::{theme, ui::label::Label};
/// let k = theme::kit(false);
/// Label::new("Email").build(&k).key("email-label");
/// ```
pub struct Label {
    text: String,
    disabled: bool,
}

impl Label {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            disabled: false,
        }
    }

    /// Fades the label along with the control it names.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self, k: &Kit) -> El {
        text(self.text)
            .font(weight(TEXT_SM, MEDIUM).lh(14.0))
            .color(k.ext::<Tokens>().foreground)
            .opacity(if self.disabled { 0.5 } else { 1.0 })
    }
}
