//! Alert.
//!
//! shadcn source: `bases/base/ui/alert.tsx` and "MARK: Alert" in `styles/style-nova.css`.

use rune::{El, Icon, col, el, icon, row, text};
use rune_kit_core::Kit;

use super::theme::{MEDIUM, TEXT_SM, Tokens, fade, weight};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
}

/// A message in the page. Screen readers announce it as soon as it appears.
///
/// ```ignore
/// # use runecn::{theme, ui::alert::{Alert, AlertVariant}};
/// let k = theme::kit(false);
/// Alert::new()
///     .variant(AlertVariant::Destructive)
///     .title("Payment failed")
///     .description("Check your payment method and try again.")
///     .build(&k);
/// ```
#[derive(Default)]
pub struct Alert {
    variant: AlertVariant,
    icon: Option<&'static Icon>,
    title: Option<String>,
    description: Option<String>,
    action: Option<El>,
}

impl Alert {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn variant(mut self, variant: AlertVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// `AlertAction`: something in the top right corner, up to 60 points wide.
    pub fn action(mut self, action: El) -> Self {
        self.action = Some(action);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let (ink, muted) = match self.variant {
            AlertVariant::Default => (t.card_foreground, t.muted_foreground),
            AlertVariant::Destructive => (t.destructive, fade(t.destructive, 0.9)),
        };
        // With an icon, shadcn's grid always has two rows, so a single line still gets their gap.
        let lone = self.title.is_none() || self.description.is_none();
        let spare_row = self.icon.is_some() && lone;

        let mut words = col().grow(1.0).min_w(0.0).gap(2.0);
        if let Some(title) = self.title {
            words = words.child(text(title).font(weight(TEXT_SM, MEDIUM)).color(ink).wrap());
        }
        if let Some(description) = self.description {
            words = words.child(text(description).font(TEXT_SM).color(muted).wrap());
        }
        if spare_row {
            words = words.child(el());
        }

        let mut e = row()
            .w_full()
            .items_start()
            .gap(8.0)
            .px(10.0)
            .py(8.0)
            .radius(t.radius_lg())
            .fill(t.card)
            .border(1.0, t.border)
            .border_layout()
            .role("alert");
        if let Some(i) = self.icon {
            e = e.child(icon(i, 16.0).color(ink).mt(2.0).a11y_hidden());
        }
        e = e.child(words);
        if let Some(action) = self.action {
            e = e
                .pr(72.0)
                .child(action.pin(None, Some(8.0), Some(8.0), None));
        }
        e
    }
}
