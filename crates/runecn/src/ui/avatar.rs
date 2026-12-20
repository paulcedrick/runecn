//! Avatar, its badge and groups.
//!
//! shadcn source: `bases/base/ui/avatar.tsx` and "MARK: Avatar" in `styles/style-nova.css`.

use rune::{BlendMode, Color, El, Icon, Image, SurfaceFit, el, icon, row, text};
use rune_kit_core::Kit;

use super::theme::{TEXT_SM, TEXT_XS, Tokens};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl AvatarSize {
    fn points(self) -> f32 {
        match self {
            AvatarSize::Sm => 24.0,
            AvatarSize::Default => 32.0,
            AvatarSize::Lg => 40.0,
        }
    }
}

/// `AvatarBadge`: a dot in the bottom right corner.
#[derive(Default)]
pub struct AvatarBadge {
    icon: Option<&'static Icon>,
    color: Option<Color>,
}

impl AvatarBadge {
    pub fn new() -> Self {
        Self::default()
    }

    /// An icon inside the dot. Small avatars have no room for it and show the dot alone.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The primary colour unless set.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    fn build(self, size: AvatarSize, t: &Tokens) -> El {
        let points = match size {
            AvatarSize::Sm => 8.0,
            AvatarSize::Default => 10.0,
            AvatarSize::Lg => 12.0,
        };
        let mut e = row()
            .pin(None, None, Some(0.0), Some(0.0))
            .size(points, points)
            .center()
            .radius(points / 2.0)
            .fill(self.color.unwrap_or(t.primary))
            .outline(2.0, 0.0, t.background);
        if let Some(i) = self.icon.filter(|_| size != AvatarSize::Sm) {
            e = e.child(icon(i, 8.0).color(t.primary_foreground).a11y_hidden());
        }
        e
    }
}

/// A person's picture, or their initials until it has loaded and whenever it can't.
///
/// ```ignore
/// # use runecn::{theme, ui::avatar::{Avatar, AvatarGroup, AvatarSize}};
/// let k = theme::kit(false);
/// Avatar::new("CN").size(AvatarSize::Lg).build(&k);
/// AvatarGroup::new([Avatar::new("CN"), Avatar::new("ER")]).count("+3").build(&k);
/// ```
pub struct Avatar {
    fallback: String,
    image: Option<(Image, String)>,
    size: AvatarSize,
    badge: Option<AvatarBadge>,
}

impl Avatar {
    /// `fallback` is what shows without an image, such as initials.
    pub fn new(fallback: impl Into<String>) -> Self {
        Self {
            fallback: fallback.into(),
            image: None,
            size: AvatarSize::default(),
            badge: None,
        }
    }

    /// A picture from an `ImageCache`. `alt` says who it is, for screen readers.
    pub fn image(mut self, image: &Image, alt: impl Into<String>) -> Self {
        self.image = Some((image.clone(), alt.into()));
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    pub fn badge(mut self, badge: AvatarBadge) -> Self {
        self.badge = Some(badge);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let points = self.size.points();
        let radius = points / 2.0;
        // An image has a size once it has decoded, and never if it failed to.
        let loaded = self.image.filter(|(image, _)| image.size().is_some());
        let has_picture = loaded.is_some();
        let face = match loaded {
            Some((image, alt)) => el()
                .pixels_fit(image.pixels(), SurfaceFit::Fill)
                .role("img")
                .label(alt),
            None => row().center().fill(t.muted).child(
                text(self.fallback)
                    .font(font(self.size))
                    .color(t.muted_foreground),
            ),
        };
        // shadcn's hairline over the picture is `mix-blend-darken`, or `lighten` in dark mode. On
        // a translucent border like dark mode's, lighten is ordinary painting. Rune's `Darken`
        // paints the transparent middle black, so a picture gets `Multiply`, which is close.
        let blend = if has_picture && !k.dark {
            BlendMode::Multiply
        } else {
            BlendMode::Normal
        };
        // polybound-ignore ast/border-needs-layout -- empty absolute hairline overlay has no children
        let edge = el()
            .absolute(0.0, 0.0)
            .size(points, points)
            .radius(radius)
            .border(1.0, t.border)
            .blend_mode(blend)
            .a11y_hidden();
        let mut e = el()
            .size(points, points)
            .radius(radius)
            .child(face.size(points, points).radius(radius))
            .child(edge);
        if let Some(badge) = self.badge {
            e = e.child(badge.build(self.size, &t));
        }
        e
    }
}

fn font(size: AvatarSize) -> rune::TextStyle {
    match size {
        AvatarSize::Sm => TEXT_XS,
        _ => TEXT_SM,
    }
}

enum Count {
    Text(String),
    Icon(&'static Icon, String),
}

/// Overlapping avatars, all one size.
pub struct AvatarGroup {
    avatars: Vec<Avatar>,
    size: AvatarSize,
    count: Option<Count>,
}

impl AvatarGroup {
    pub fn new(avatars: impl IntoIterator<Item = Avatar>) -> Self {
        Self {
            avatars: avatars.into_iter().collect(),
            size: AvatarSize::default(),
            count: None,
        }
    }

    /// The size of every avatar in the group, over any they set.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// `AvatarGroupCount`: how many more there are, such as "+3".
    pub fn count(mut self, count: impl Into<String>) -> Self {
        self.count = Some(Count::Text(count.into()));
        self
    }

    /// An icon in place of the count. `label` names it for screen readers.
    pub fn count_icon(mut self, icon: &'static Icon, label: impl Into<String>) -> Self {
        self.count = Some(Count::Icon(icon, label.into()));
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let points = self.size.points();
        let mut faces: Vec<El> = self
            .avatars
            .into_iter()
            .map(|avatar| avatar.size(self.size).build(k))
            .collect();
        if let Some(count) = self.count {
            let count = match count {
                Count::Text(count) => text(count).font(TEXT_SM),
                Count::Icon(i, label) => {
                    let size = match self.size {
                        AvatarSize::Sm => 12.0,
                        AvatarSize::Default => 16.0,
                        AvatarSize::Lg => 20.0,
                    };
                    icon(i, size).role("img").label(label)
                }
            };
            faces.push(
                row()
                    .size(points, points)
                    .center()
                    .radius(points / 2.0)
                    .fill(t.muted)
                    .child(count.color(t.muted_foreground)),
            );
        }
        row()
            .w_fit()
            .children(faces.into_iter().enumerate().map(|(i, face)| {
                let overlap = if i == 0 { 0.0 } else { -8.0 };
                face.ml(overlap).outline(2.0, 0.0, t.background)
            }))
    }
}
