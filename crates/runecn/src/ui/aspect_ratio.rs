//! AspectRatio.
//!
//! shadcn source: `bases/base/ui/aspect-ratio.tsx`.

use rune::{El, el};

/// A box that keeps its shape as its width changes, with its child stretched over all of it. Set
/// the width after `build`.
///
/// ```ignore
/// # use rune::el;
/// # use runecn::ui::aspect_ratio::AspectRatio;
/// AspectRatio::new(16.0 / 9.0).child(el()).build().w(384.0);
/// ```
pub struct AspectRatio {
    ratio: f32,
    child: Option<El>,
}

impl AspectRatio {
    /// `ratio` is width over height.
    pub fn new(ratio: f32) -> Self {
        Self { ratio, child: None }
    }

    pub fn child(mut self, child: El) -> Self {
        self.child = Some(child);
        self
    }

    pub fn build(self) -> El {
        let e = el().aspect_ratio(self.ratio);
        match self.child {
            Some(child) => e.child(child.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))),
            None => e,
        }
    }
}
