//! Kbd and KbdGroup.
//!
//! shadcn source: `bases/base/ui/kbd.tsx` and "MARK: Kbd" in `styles/style-nova.css`.

use rune::{El, Icon, icon, row, text};
use rune_kit_core::Kit;

use super::theme::{MEDIUM, TEXT_XS, Tokens, weight};

enum Cap {
    Text(String),
    Icon(&'static Icon, String),
}

/// One key, or a shortcut written out.
///
/// ```ignore
/// # use runecn::{theme, ui::kbd::{Kbd, KbdGroup}};
/// let k = theme::kit(false);
/// KbdGroup::new([Kbd::new("Ctrl"), Kbd::new("K")]).build(&k);
/// ```
pub struct Kbd {
    cap: Cap,
}

impl Kbd {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            cap: Cap::Text(key.into()),
        }
    }

    /// A key drawn as `icon`. `label` names it for screen readers.
    pub fn icon(icon: &'static Icon, label: impl Into<String>) -> Self {
        Self {
            cap: Cap::Icon(icon, label.into()),
        }
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let cap = match self.cap {
            Cap::Text(key) => text(key).font(weight(TEXT_XS, MEDIUM)),
            Cap::Icon(i, label) => icon(i, 12.0).role("img").label(label),
        };
        row()
            .w_fit()
            .h(20.0)
            .min_w(20.0)
            .px(4.0)
            .center()
            .radius(t.radius_sm())
            .fill(t.muted)
            .child(cap.color(t.muted_foreground))
    }
}

/// Keys pressed together or in turn.
pub struct KbdGroup {
    keys: Vec<Kbd>,
}

impl KbdGroup {
    pub fn new(keys: impl IntoIterator<Item = Kbd>) -> Self {
        Self {
            keys: keys.into_iter().collect(),
        }
    }

    pub fn build(self, k: &Kit) -> El {
        row()
            .w_fit()
            .items_center()
            .gap(4.0)
            .children(self.keys.into_iter().map(|key| key.build(k)))
    }
}
