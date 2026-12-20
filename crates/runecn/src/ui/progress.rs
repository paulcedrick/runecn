//! Progress.
//!
//! shadcn source: `bases/base/ui/progress.tsx` and "MARK: Progress" in `styles/style-nova.css`.

use rune::{El, col, el, row, text};
use rune_kit_core::Kit;

use super::theme::{MEDIUM, TEXT_SM, TRANSITION, Tokens, weight};

const TRACK: f32 = 4.0;

/// How far along something is.
///
/// ```ignore
/// # use runecn::{theme, ui::progress::Progress};
/// let k = theme::kit(false);
/// Progress::new(66.0).label("Upload progress").build(&k);
/// Progress::new(66.0).title("Upload progress").show_value(true).build(&k);
/// Progress::new(None).label("Connecting").build(&k);
/// ```
pub struct Progress {
    value: Option<f32>,
    min: f32,
    max: f32,
    label: String,
    title: Option<String>,
    show_value: bool,
    value_text: Option<String>,
}

impl Progress {
    /// `None` when there is no telling how far along it is. The track is empty then.
    pub fn new(value: impl Into<Option<f32>>) -> Self {
        Self {
            value: value.into(),
            min: 0.0,
            max: 100.0,
            label: String::new(),
            title: None,
            show_value: false,
            value_text: None,
        }
    }

    /// 0 unless set.
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// 100 unless set.
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// The name screen readers say. Nothing is drawn.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// `ProgressLabel`: a name above the track, which screen readers say too.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `ProgressValue`: the value above the track, such as "66%".
    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    /// What to draw and say in place of the percentage, such as "3 of 10 files".
    pub fn value_text(mut self, text: impl Into<String>) -> Self {
        self.value_text = Some(text.into());
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let value = self.value.map(|v| v.clamp(self.min, self.max));
        let fraction = match value {
            Some(v) if self.max > self.min => (v - self.min) / (self.max - self.min),
            _ => 0.0,
        };
        let value_text = match (self.value_text, value) {
            (Some(text), _) => Some(text),
            (None, Some(_)) => Some(format!("{:.0}%", fraction * 100.0)),
            (None, None) => None,
        };

        let indicator = el()
            .h_full()
            .w_frac(fraction)
            .fill(t.primary)
            .frame_motion(TRANSITION);
        let track = el()
            .w_full()
            .h(TRACK)
            .radius(TRACK / 2.0)
            .clip_rounded(TRACK / 2.0)
            .fill(t.muted)
            .child(indicator);

        let name = self.title.as_ref().unwrap_or(&self.label);
        let mut e = col()
            .w_full()
            .gap(12.0)
            .role("progressbar")
            .label(name)
            .a11y_value(value_text.as_deref().unwrap_or("indeterminate progress"));
        if let Some(v) = value {
            e = e.range_value(v.into(), self.min.into(), self.max.into());
        }

        let title = self.title.map(|title| {
            text(title)
                .font(weight(TEXT_SM, MEDIUM))
                .color(t.foreground)
        });
        let shown = value_text.filter(|_| self.show_value).map(|value| {
            text(value)
                .font(TEXT_SM)
                .font_features([(*b"tnum", 1)])
                .color(t.muted_foreground)
        });
        if title.is_some() || shown.is_some() {
            // The track already says both.
            let line = row()
                .gap(12.0)
                .child(title.unwrap_or_else(el))
                .justify_between()
                .children(shown);
            e = e.child(line.a11y_hidden());
        }
        e.child(track)
    }
}
