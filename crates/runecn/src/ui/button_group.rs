//! Button Group.
//!
//! shadcn source: `bases/base/ui/button-group.tsx` and "MARK: Button Group" in
//! `styles/style-nova.css`.

use rune::{El, Icon, col, icon, row, text};
use rune_kit_core::Kit;

use super::separator::Separator;
use super::theme::{Joined, MEDIUM, TEXT_SM, Tokens, weight};

enum Child<'a> {
    Item(Box<dyn FnOnce(Joined) -> El + 'a>),
    Separator,
    Group(ButtonGroup<'a>),
}

/// Controls that belong together, joined into one strip: buttons, an `Input`, a `Select`, text.
///
/// Each item is a function, because how a control is drawn depends on its place in the group. Hand
/// that place to the control's `joined`.
///
/// ```ignore
/// # use rune::TextEdit;
/// # use runecn::{theme, ui::{button::{Button, ButtonVariant}, button_group::ButtonGroup, input::Input}};
/// # struct App { query: TextEdit }
/// # let s = App { query: TextEdit::default() };
/// let k = theme::kit(false);
/// ButtonGroup::new()
///     .label("Search")
///     .item(|at| Input::new(&s.query).label("Search").joined(at).build(&k))
///     .item(|at| Button::new("Go").variant(ButtonVariant::Outline).joined(at).build(&k))
///     .build(&k)
///     .w(320.0);
/// ```
#[derive(Default)]
pub struct ButtonGroup<'a> {
    children: Vec<Child<'a>>,
    vertical: bool,
    label: String,
}

impl<'a> ButtonGroup<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn item(mut self, item: impl FnOnce(Joined) -> El + 'a) -> Self {
        self.children.push(Child::Item(Box::new(item)));
        self
    }

    /// `ButtonGroupSeparator`: a line between two items with no border of their own.
    pub fn separator(mut self) -> Self {
        self.children.push(Child::Separator);
        self
    }

    /// A group inside this one. Groups side by side have a gap between them.
    pub fn group(mut self, group: ButtonGroup<'a>) -> Self {
        self.children.push(Child::Group(group));
        self
    }

    /// `orientation="vertical"`.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// The name screen readers say for the group.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let nested = self.children.iter().any(|c| matches!(c, Child::Group(_)));
        let count = self.children.len();
        let children = self.children.into_iter().enumerate().map(|(i, child)| {
            let at = Joined {
                vertical: self.vertical,
                first: i == 0,
                last: i + 1 == count,
            };
            match child {
                Child::Item(item) => item(at),
                Child::Group(group) => group.build(k),
                // One point short of the group's border at each end.
                Child::Separator if self.vertical => {
                    let line = Separator::horizontal().build(k).fill(t.input);
                    col().px(1.0).child(line)
                }
                Child::Separator => {
                    let line = Separator::vertical().build(k).fill(t.input);
                    row().py(1.0).child(line)
                }
            }
        });
        let mut group = if self.vertical { col() } else { row() }
            .w_fit()
            .items_stretch()
            .gap(if nested { 8.0 } else { 0.0 })
            .role("group")
            .children(children);
        if !self.label.is_empty() {
            group = group.label(self.label);
        }
        group
    }
}

/// Text in a [`ButtonGroup`], such as a unit or the start of an address.
///
/// ```ignore
/// # use runecn::{theme, ui::button_group::{ButtonGroup, ButtonGroupText}};
/// let k = theme::kit(false);
/// ButtonGroup::new().item(|at| ButtonGroupText::new("https://").joined(at).build(&k));
/// ```
pub struct ButtonGroupText {
    text: String,
    icon: Option<&'static Icon>,
    joined: Option<Joined>,
}

impl ButtonGroupText {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            icon: None,
            joined: None,
        }
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Its place in the group.
    pub fn joined(mut self, joined: Joined) -> Self {
        self.joined = Some(joined);
        self
    }

    pub fn build(self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let (mut corners, mut borders) = ([t.radius_lg(); 4], [1.0; 4]);
        if let Some(joined) = self.joined {
            corners = joined.corners(t.radius_lg());
            borders = joined.borders();
        }
        let glyph = self.icon.map(|i| icon(i, 16.0).color(t.foreground));
        let words = text(self.text).font(weight(TEXT_SM, MEDIUM));
        row()
            .items_center()
            .gap(8.0)
            .px(10.0)
            .corners(corners)
            .border_sides(borders, t.border)
            .border_layout()
            .fill(t.muted)
            .children(glyph.map(El::a11y_hidden))
            .child(words.color(t.foreground))
    }
}
