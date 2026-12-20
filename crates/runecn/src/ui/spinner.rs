//! Spinner.
//!
//! shadcn source: `bases/base/ui/spinner.tsx`.

use rune::{Color, El, Icon, LoopSpec, icon};
use rune_kit_core::Kit;

use super::theme::Tokens;

/// Lucide's `loader-circle` (1.94.0, ISC licence, <https://lucide.dev/license>).
static LOADER: Icon = Icon::svg(
    "loader-circle",
    r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-6.219-8.56"/></svg>"#,
);

/// Work going on. It keeps turning under reduced motion, as shadcn's does: standing still, it would
/// look stuck.
///
/// ```ignore
/// # use runecn::{theme, ui::spinner::Spinner};
/// let k = theme::kit(false);
/// Spinner::new().size(24.0).build(&k);
/// ```
pub struct Spinner {
    size: f32,
    color: Option<Color>,
    label: String,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: 16.0,
            color: None,
            label: "Loading".into(),
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The foreground colour unless set.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// What screen readers say, "Loading" unless set.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let color = self.color.unwrap_or(k.ext::<Tokens>().foreground);
        icon(&LOADER, self.size)
            .color(color)
            .role("status")
            .label(self.label)
            // Tailwind's `animate-spin`: a turn a second.
            .looping(LoopSpec::rotation(1.0).essential(true))
    }
}
