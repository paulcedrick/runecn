//! Card and its header.
//!
//! shadcn source: `bases/base/ui/card.tsx` and "MARK: Card" in `styles/style-nova.css`.

use rune::{El, TextStyle, col, row, text};
use rune_kit_core::Kit;

use super::theme::{MEDIUM, TEXT_BASE, TEXT_SM, Tokens, fade, weight};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardSize {
    #[default]
    Default,
    Sm,
}

/// `CardHeader`, with `CardTitle`, `CardDescription` and `CardAction` inside it.
pub struct CardHeader {
    title: String,
    description: Option<String>,
    action: Option<El>,
}

impl CardHeader {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            action: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Something in the top right corner, such as a button.
    pub fn action(mut self, action: El) -> Self {
        self.action = Some(action);
        self
    }

    fn build(self, size: CardSize, spacing: f32, t: &Tokens) -> El {
        // leading-snug
        let title: TextStyle = match size {
            CardSize::Default => weight(TEXT_BASE, MEDIUM).lh(16.0 * 1.375),
            CardSize::Sm => weight(TEXT_SM, MEDIUM).lh(14.0 * 1.375),
        };
        let mut words = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(4.0)
            .child(text(self.title).font(title).color(t.card_foreground).wrap());
        if let Some(description) = self.description {
            words = words.child(
                text(description)
                    .font(TEXT_SM)
                    .color(t.muted_foreground)
                    .wrap(),
            );
        }
        let mut header = row().px(spacing).gap(4.0).items_start().child(words);
        if let Some(action) = self.action {
            header = header.child(action);
        }
        header
    }
}

/// The parts stack in shadcn's order whichever order they are set in: image, header, content,
/// footer. Size the card itself after `build`.
///
/// ```ignore
/// # use rune::text;
/// # use runecn::{theme, ui::{button::Button, card::{Card, CardHeader}}};
/// let k = theme::kit(false);
/// Card::new()
///     .header(CardHeader::new("Plan").description("You are on the free plan."))
///     .content(text("3 of 5 projects used"))
///     .footer(Button::new("Upgrade").build(&k))
///     .build(&k)
///     .w(384.0);
/// ```
#[derive(Default)]
pub struct Card {
    size: CardSize,
    image: Option<El>,
    header: Option<CardHeader>,
    content: Vec<El>,
    footer: Option<El>,
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Sm` tightens the spacing and the title.
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// An image across the top, up to the card's edges. Give it a height or an aspect ratio.
    pub fn image(mut self, image: El) -> Self {
        self.image = Some(image);
        self
    }

    pub fn header(mut self, header: CardHeader) -> Self {
        self.header = Some(header);
        self
    }

    /// `CardContent`. Call it again to add another block.
    pub fn content(mut self, content: El) -> Self {
        self.content.push(content);
        self
    }

    pub fn footer(mut self, footer: El) -> Self {
        self.footer = Some(footer);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let radius = t.radius_xl();
        let spacing = match self.size {
            CardSize::Default => 16.0,
            CardSize::Sm => 12.0,
        };
        let mut e = col()
            .gap(spacing)
            .pt(if self.image.is_some() { 0.0 } else { spacing })
            .pb(if self.footer.is_some() { 0.0 } else { spacing })
            .clip_rounded(radius);
        if let Some(image) = self.image {
            e = e.child(image.w_full());
        }
        if let Some(header) = self.header {
            e = e.child(header.build(self.size, spacing, &t));
        }
        for content in self.content {
            e = e.child(col().px(spacing).child(content));
        }
        if let Some(footer) = self.footer {
            e = e.child(
                row()
                    .items_center()
                    .padding(spacing)
                    .fill(fade(t.muted, 0.5))
                    .border_sides([1.0, 0.0, 0.0, 0.0], t.border)
                    .border_layout()
                    .child(footer),
            );
        }
        // The ring goes on a box of its own, because a clip cuts off its element's own outline.
        col()
            .radius(radius)
            .fill(t.card)
            .outline(1.0, 0.0, fade(t.foreground, 0.1))
            .child(e)
    }
}
