//! Separator.
//!
//! shadcn source: `bases/base/ui/separator.tsx`.

use rune::{El, Orientation, el};
use rune_kit_core::Kit;

use super::theme::Tokens;

/// A line between things, one point thick, as long as its parent allows.
///
/// ```ignore
/// # use runecn::{theme, ui::separator::Separator};
/// let k = theme::kit(false);
/// rune::col().child(Separator::horizontal().build(&k));
/// rune::row().h(20.0).child(Separator::vertical().build(&k));
/// ```
pub struct Separator {
    vertical: bool,
}

impl Separator {
    /// Between things stacked in a `col()`.
    pub fn horizontal() -> Self {
        Self { vertical: false }
    }

    /// Between things side by side in a `row()`, as tall as the row.
    pub fn vertical() -> Self {
        Self { vertical: true }
    }

    pub fn build(self, k: &Kit) -> El {
        let line = el().role("separator").fill(k.ext::<Tokens>().border);
        if self.vertical {
            line.orientation(Orientation::Vertical)
                .w(1.0)
                .self_stretch()
        } else {
            line.h(1.0).w_full()
        }
    }
}
