//! Shared section and caption layout helpers for gallery pages.

use rune::{El, col, el, row, text};
use rune_kit_core::Kit;
use runecn::theme::{self, MEDIUM, Tokens, weight};

pub fn section(title: &str, body: El, k: &Kit) -> El {
    let t = k.ext::<Tokens>();
    col()
        .gap(16.0)
        .child(
            text(title)
                .font(weight(theme::TEXT_SM, MEDIUM))
                .color(t.foreground),
        )
        .child(body)
}

pub fn caption(s: &str, k: &Kit) -> El {
    text(s)
        .font(theme::TEXT_XS)
        .color(k.ext::<Tokens>().muted_foreground)
}

/// A caption, then what it names.
pub fn captioned(name: &str, items: impl IntoIterator<Item = El>, k: &Kit) -> El {
    row()
        .gap(16.0)
        .items_center()
        .child(el().w(64.0).child(caption(name, k)))
        .children(items)
}
