//! Empty.
//!
//! shadcn source: `bases/base/ui/empty.tsx` and "MARK: Empty" in `styles/style-nova.css`.

use rune::{Align, El, Icon, TextStyle, col, icon, row, text};
use rune_kit_core::Kit;

use super::theme::{MEDIUM, TEXT_SM, Tokens, weight};

/// `max-w-sm`, on the header and the content.
const MAX_WIDTH: f32 = 384.0;

enum Media {
    Icon(&'static Icon),
    Custom(El),
}

/// What to show where there is nothing yet. It fills the width it is given and centres itself in
/// any extra height.
///
/// ```ignore
/// # use runecn::{theme, ui::{button::Button, empty::Empty}};
/// let k = theme::kit(false);
/// Empty::new("No projects yet")
///     .description("Create your first project to get started.")
///     .content(Button::new("Create project").build(&k))
///     .build(&k);
/// ```
pub struct Empty {
    title: String,
    description: Option<String>,
    media: Option<Media>,
    content: Vec<El>,
    outline: bool,
}

impl Empty {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            media: None,
            content: Vec::new(),
            outline: false,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// `EmptyMedia` with `variant="icon"`: an icon on a grey tile.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.media = Some(Media::Icon(icon));
        self
    }

    /// `EmptyMedia`: anything else above the title, such as an avatar.
    pub fn media(mut self, media: El) -> Self {
        self.media = Some(Media::Custom(media));
        self
    }

    /// `EmptyContent`: what to do about it. Call it again to add another line.
    pub fn content(mut self, content: El) -> Self {
        self.content.push(content);
        self
    }

    /// A dashed border (`className="border"`).
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let words = |s: String, font: TextStyle| {
            let width = balanced_width(&s, font, MAX_WIDTH);
            text(s).font(font).max_w(width).align(Align::Center).wrap()
        };

        let mut header = col().max_w(MAX_WIDTH).items_center().gap(8.0);
        if let Some(media) = self.media {
            let media = match media {
                Media::Icon(i) => row()
                    .size(32.0, 32.0)
                    .center()
                    .radius(t.radius_lg())
                    .fill(t.muted)
                    .child(icon(i, 16.0).color(t.foreground).a11y_hidden()),
                Media::Custom(media) => media,
            };
            header = header.child(media.mb(8.0));
        }
        // tracking-tight
        let title = weight(TEXT_SM, MEDIUM).tracking(14.0 * -0.025);
        header = header.child(words(self.title, title).color(t.foreground));
        if let Some(description) = self.description {
            // text-sm/relaxed
            let relaxed = TEXT_SM.lh(14.0 * 1.625);
            header = header.child(words(description, relaxed).color(t.muted_foreground));
        }

        let mut e = col()
            .w_full()
            .grow(1.0)
            .min_w(0.0)
            .center()
            .gap(16.0)
            .padding(24.0)
            .radius(t.radius_xl())
            .child(header);
        if !self.content.is_empty() {
            e = e.child(
                col()
                    .w_full()
                    .max_w(MAX_WIDTH)
                    .items_center()
                    .gap(10.0)
                    .children(self.content),
            );
        }
        if self.outline {
            e = e
                .border(1.0, t.border)
                .border_dash(3.0, 3.0)
                .border_layout();
        }
        e
    }
}

/// `text-balance`, which Rune doesn't have: the narrowest width that takes no more lines than
/// `max` does, so the lines come out about even.
fn balanced_width(s: &str, font: TextStyle, max: f32) -> f32 {
    let lines = |width: f32| rune::text::measure_lines(s, font, Some(width)).len();
    let fewest = lines(max);
    if fewest < 2 {
        return max;
    }
    let (mut narrow, mut wide) = (0.0, max);
    while wide - narrow > 1.0 {
        let mid = (narrow + wide) / 2.0;
        if lines(mid) > fewest {
            narrow = mid;
        } else {
            wide = mid;
        }
    }
    wide
}
