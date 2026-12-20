//! Dialog, its header and its footer.
//!
//! shadcn source: `bases/base/ui/dialog.tsx` and "MARK: Dialog" in `styles/style-nova.css`.
//! `rune-headless` supplies the role, and through Rune's modals keeps focus inside, closes on
//! Escape and on a press outside, and gives focus back. Whether it is open is the app's to hold.

use rune::{
    Color, Curve, Easing, El, HasPopup, Icon, IntoPressHandler, Transition, TxHandler, col, el,
    row, text,
};
use rune_headless as headless;
use rune_kit_core::Kit;

use super::button::{Button, ButtonSize, ButtonVariant};
use super::theme::{MEDIUM, TEXT_BASE, TEXT_SM, Tokens, fade, weight};

/// Lucide's `x` (1.94.0, ISC licence).
static X: Icon = Icon::svg(
    "x",
    concat!(
        r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" "#,
        r#"stroke-linecap="round" stroke-linejoin="round">"#,
        r#"<path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#,
    ),
);

/// `duration-100`, with CSS's own `ease`, which tw-animate-css uses.
const MOTION: Curve = Curve::tween(0.1, Easing::cubic(0.25, 0.1, 0.25, 1.0));

/// `DialogHeader`, with `DialogTitle` and `DialogDescription` inside it. They also name and describe
/// the dialog for screen readers.
pub struct DialogHeader {
    title: String,
    description: Option<String>,
}

impl DialogHeader {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    fn build(self, t: &Tokens) -> El {
        let title = text(self.title)
            .font(weight(TEXT_BASE, MEDIUM).lh(16.0))
            .color(t.popover_foreground)
            .wrap();
        let mut header = col().gap(8.0).child(title);
        if let Some(description) = self.description {
            header = header.child(
                text(description)
                    .font(TEXT_SM)
                    .color(t.muted_foreground)
                    .wrap(),
            );
        }
        header
    }
}

/// `DialogFooter`: a band along the bottom with its buttons at the end.
#[derive(Default)]
pub struct DialogFooter {
    children: Vec<El>,
    close_button: bool,
}

impl DialogFooter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Call it again to add another, in reading order.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// `showCloseButton`: ends with an outlined "Close" button. Off unless asked for.
    pub fn show_close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    fn build(self, close: Option<&TxHandler>, t: &Tokens, k: &Kit) -> El {
        let mut footer = row()
            .w_full()
            .justify_end()
            .gap(8.0)
            .padding(16.0)
            .corners([0.0, 0.0, t.radius_xl(), t.radius_xl()])
            .fill(fade(t.muted, 0.5))
            .border_sides([1.0, 0.0, 0.0, 0.0], t.border)
            .border_layout()
            .children(self.children);
        if self.close_button {
            let mut button = Button::new("Close").variant(ButtonVariant::Outline);
            if let Some(close) = close {
                button = button.on_press(close.clone());
            }
            footer = footer.child(button.build(k).key("footer-close"));
        }
        footer
    }
}

/// `build` adds the dialog to a list of layers that the app draws above its page.
///
/// ```ignore
/// # use rune::{Cx, El, HasPopup, col};
/// # use runecn::{theme, ui::{button::Button, dialog::{Dialog, DialogFooter, DialogHeader}}};
/// # struct App { renaming: bool }
/// fn view(s: &App, _: &mut Cx<App>) -> El {
///     let k = theme::kit(false);
///     let mut layer = Vec::new();
///     let rename = Button::new("Rename").on_press(|s: &mut App| s.renaming = true);
///     let page = col().child(Dialog::trigger(rename.build(&k), s.renaming));
///     Dialog::new("rename")
///         .open(s.renaming)
///         .on_close(|s: &mut App| s.renaming = false)
///         .header(DialogHeader::new("Rename project").description("Everyone will see it."))
///         .footer(DialogFooter::new().child(Button::new("Save").build(&k)))
///         .build(&k, &mut layer);
///     rune_headless::root(page, layer)
/// }
/// ```
pub struct Dialog {
    inner: headless::Dialog,
    close: Option<TxHandler>,
    header: Option<DialogHeader>,
    content: Vec<El>,
    footer: Option<DialogFooter>,
    close_button: bool,
    max_width: f32,
}

impl Dialog {
    /// `key` is this dialog's own in the window. Its panel gets the key `<key>-dialog`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            inner: headless::Dialog::new(key),
            close: None,
            header: None,
            content: Vec::new(),
            footer: None,
            close_button: true,
            max_width: 384.0,
        }
    }

    /// `DialogTrigger`: tells screen readers that this button opens a dialog. The button's own
    /// `on_press` opens it, and focus comes back to the button when it closes.
    pub fn trigger(button: El, open: bool) -> El {
        button.has_popup(HasPopup::Dialog).expanded(open)
    }

    pub fn open(mut self, open: bool) -> Self {
        self.inner = self.inner.open(open);
        self
    }

    /// Runs on Escape, a press outside, and each close button. Set the app's `open` to false here.
    /// Without it none of them close the dialog.
    pub fn on_close<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.close = Some(handler.into_tx_handler());
        self
    }

    /// Whether a press outside closes it, which it does unless told not to.
    pub fn click_outside(mut self, close: bool) -> Self {
        self.inner = self.inner.click_outside(close);
        self
    }

    /// Where focus goes on closing, by key, if what had it before opening is gone.
    pub fn focus_return(mut self, key: impl Into<String>) -> Self {
        self.inner = self.inner.focus_return(key);
        self
    }

    /// The name screen readers say, for a dialog with no header.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.inner = self.inner.label(label);
        self
    }

    pub fn header(mut self, header: DialogHeader) -> Self {
        self.header = Some(header);
        self
    }

    /// Call it again to add another block. On opening, focus goes to the dialog's first field, or
    /// else its first control, unless another one has `.autofocus()`.
    pub fn content(mut self, content: El) -> Self {
        self.content.push(content);
        self
    }

    pub fn footer(mut self, footer: DialogFooter) -> Self {
        self.footer = Some(footer);
        self
    }

    /// `showCloseButton`: the cross in the top right corner. On unless told not to.
    pub fn show_close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    /// `sm:max-w-sm`, 384 points. In a narrow window it leaves 16 on each side.
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    pub fn build(self, k: &Kit, layer: &mut Vec<El>) {
        let t = k.ext::<Tokens>();
        let mut inner = self.inner;

        let mut body = col().w_full().gap(16.0).padding(16.0);
        if let Some(header) = self.header {
            inner = inner.label(&header.title);
            if let Some(description) = &header.description {
                inner = inner.description(description);
            }
            body = body.child(header.build(&t));
        }
        body = body.children(self.content);

        let mut panel = col()
            .w_full()
            .max_w(self.max_width)
            .radius(t.radius_xl())
            .fill(t.popover)
            .outline(1.0, 0.0, fade(t.foreground, 0.1))
            // A press between the controls would otherwise take focus off the one being used.
            .preserve_focus_on_press(true)
            .child(body);
        if let Some(footer) = self.footer {
            panel = panel.child(footer.build(self.close.as_ref(), &t, k));
        }
        if self.close_button {
            let mut button = Button::icon(&X, "Close")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm);
            if let Some(close) = &self.close {
                button = button.on_press(close.clone());
            }
            let corner = button.build(k).key("close");
            panel = panel.child(corner.pin(None, Some(8.0), Some(8.0), None));
        }

        let overlay = el()
            .fill(fade(Color::BLACK, 0.1))
            .backdrop_blur(4.0)
            .transition(Transition::opacity())
            .transition_motion(MOTION, MOTION);
        // Fills the window with the panel in its middle, so scaling it scales the panel in place.
        // The motion goes here because this is what Rune mounts and removes.
        let middle = col()
            .center()
            .px(16.0)
            .transition(Transition::scale(0.95))
            .transition_motion(MOTION, MOTION);
        if let Some(close) = self.close {
            inner = inner.on_close_handler(close);
        }
        inner
            .scrim(overlay)
            .layer_box(middle)
            .content(panel)
            .build(layer);
    }
}
