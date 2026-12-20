//! Skeleton.
//!
//! shadcn source: `bases/base/ui/skeleton.tsx` and "MARK: Skeleton" in `styles/style-nova.css`.

use rune::{Beat, Easing, El, LoopSpec, Sequence, el};
use rune_kit_core::Kit;

use super::theme::Tokens;

/// Tailwind's `animate-pulse`.
const EASE: Easing = Easing::cubic(0.4, 0.0, 0.6, 1.0);
const PULSE: &[Beat] = &[
    Beat::new(0.0),
    Beat::new(1.0).opacity(0.5).easing(EASE),
    Beat::new(2.0).easing(EASE),
];

/// A pulsing stand-in for something still loading. Size it, and round it for a circle, after
/// `build`. It holds still when the system asks for reduced motion.
///
/// ```ignore
/// # use runecn::{theme, ui::skeleton::Skeleton};
/// let k = theme::kit(false);
/// Skeleton::new().build(&k).size(250.0, 16.0);
/// Skeleton::new().build(&k).size(40.0, 40.0).radius(20.0);
/// ```
#[derive(Default)]
pub struct Skeleton;

impl Skeleton {
    pub fn new() -> Self {
        Self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        el().radius(t.radius_md())
            .fill(t.muted)
            .looping(LoopSpec::sequence(Sequence::new(PULSE).repeating()))
            .a11y_hidden()
    }
}
