//! Select, its groups and its items.
//!
//! shadcn source: `bases/base/ui/select.tsx` and "MARK: Select" in `styles/style-nova.css`.
//! `rune-headless` supplies the roles, and through Rune moves the highlight, finds an item by
//! typing, closes on Escape and on a press outside, and gives focus back. Which item is chosen and
//! whether the list is open are the app's to hold.

use std::rc::Rc;

use rune::{
    Color, Curve, Easing, Effect, El, Icon, Live, ScrollFling, ScrollPos, ScrollSpec, Side,
    StateAccess, Transition, Tx, TxHandler, Vec2, col, el, icon, memo, row, text,
};
use rune_headless::{self as headless, FloatingPlacement, Placement, StrHandler};
use rune_kit_core::{Kit, State};

use super::theme::{
    Joined, RING_WIDTH, TEXT_SM, TEXT_XS, TRANSITION, Tokens, fade, raised_ring, shadow,
};

/// Lucide's `check`, `chevron-down` and `chevron-up` (1.94.0, ISC licence).
macro_rules! lucide {
    ($name:literal, $path:literal) => {
        Icon::svg(
            $name,
            concat!(
                r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" "#,
                r#"stroke-linecap="round" stroke-linejoin="round"><path d=""#,
                $path,
                r#""/></svg>"#,
            ),
        )
    };
}
static CHECK: Icon = lucide!("check", "M20 6 9 17l-5-5");
static CHEVRON_DOWN: Icon = lucide!("chevron-down", "m6 9 6 6 6-6");
static CHEVRON_UP: Icon = lucide!("chevron-up", "m18 15-6-6-6 6");

/// `duration-100`, with CSS's own `ease`, which tw-animate-css uses.
const MOTION: Curve = Curve::tween(0.1, Easing::cubic(0.25, 0.1, 0.25, 1.0));

// Heights in the list. Opening it over the trigger means knowing where each item will be.
const ITEM: f32 = 28.0;
const LABEL: f32 = 24.0;
const GROUP_PADDING: f32 = 4.0;
/// The line, with 4 above and below it.
const SEPARATOR: f32 = 9.0;
const SCROLL_BUTTON: f32 = 24.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectSize {
    Sm,
    #[default]
    Default,
}

pub struct SelectItem {
    value: String,
    label: String,
    disabled: bool,
}

impl SelectItem {
    /// `value` is what the app gets, and has to be different for each item. `label` is what shows.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// `SelectGroup`, with a `SelectLabel` if it is given one.
#[derive(Default)]
pub struct SelectGroup {
    label: Option<String>,
    items: Vec<SelectItem>,
    separated: bool,
}

impl SelectGroup {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn item(mut self, item: SelectItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SelectItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// The height of what comes before its first item, if it is the list's `index`th group.
    fn head(&self, index: usize) -> f32 {
        let above = if index > 0 { GROUP_PADDING } else { 0.0 };
        let separator = if self.separated { SEPARATOR } else { 0.0 };
        let label = if self.label.is_some() { LABEL } else { 0.0 };
        above + separator + GROUP_PADDING + label
    }
}

type OpenHandler = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;

/// `build` returns the trigger, which is as wide as its text unless you add `.w(..)`, and adds the
/// open list to the layers that the app draws above its page.
///
/// ```ignore
/// # use rune::{Cx, El, col};
/// # use runecn::{theme, ui::select::{Select, SelectGroup, SelectItem}};
/// # struct App { open: bool, fruit: Option<String> }
/// fn view(s: &App, _: &mut Cx<App>) -> El {
///     let k = theme::kit(false);
///     let mut layer = Vec::new();
///     let fruit = Select::new("fruit")
///         .label("Fruit")
///         .placeholder("Select a fruit")
///         .value(s.fruit.as_deref())
///         .on_value_change(|s: &mut App, value| s.fruit = Some(value.to_owned()))
///         .open(s.open)
///         .on_open_change(|s: &mut App, open| s.open = open)
///         .group(
///             SelectGroup::new()
///                 .label("Fruits")
///                 .item(SelectItem::new("apple", "Apple"))
///                 .item(SelectItem::new("banana", "Banana")),
///         )
///         .build(&k, &mut layer);
///     rune_headless::root(col().child(fruit.w(180.0)), layer)
/// }
/// ```
pub struct Select {
    key: String,
    groups: Vec<SelectGroup>,
    separator: bool,
    value: Option<String>,
    placeholder: String,
    label: Option<String>,
    labelled_by: Option<String>,
    open: bool,
    over_trigger: bool,
    size: SelectSize,
    joined: Option<Joined>,
    invalid: bool,
    state: State,
    on_open: Option<OpenHandler>,
    on_value: Option<StrHandler>,
}

impl Select {
    /// `key` is this select's own in the window. The trigger gets the key `<key>-trigger`, and needs
    /// to keep it. That is also the key for a `Label`'s `html_for`.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            groups: Vec::new(),
            separator: false,
            value: None,
            placeholder: String::new(),
            label: None,
            labelled_by: None,
            open: false,
            over_trigger: true,
            size: SelectSize::Default,
            joined: None,
            invalid: false,
            state: State::Rest,
            on_open: None,
            on_value: None,
        }
    }

    /// Call it again to add another, in reading order. A group with no items is left out.
    pub fn group(mut self, mut group: SelectGroup) -> Self {
        if !group.items.is_empty() {
            group.separated = std::mem::take(&mut self.separator);
            self.groups.push(group);
        }
        self
    }

    /// `SelectSeparator`: a line between the groups before and after it.
    pub fn separator(mut self) -> Self {
        self.separator = !self.groups.is_empty();
        self
    }

    /// The chosen item's value.
    pub fn value(mut self, value: Option<&str>) -> Self {
        self.value = value.map(str::to_owned);
        self
    }

    /// Runs with an item's value when it is chosen, after `on_open_change` has closed the list.
    pub fn on_value_change<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        self.on_value = Some(Rc::new(move |s, value, _| f(s.downcast::<S>(), value)));
        self
    }

    /// Shown while nothing is chosen. It also names the select if nothing else does.
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// The name screen readers say. Use [`Select::labelled_by`] if there is a label on screen.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The key of the text that names this select, such as a `Label`.
    pub fn labelled_by(mut self, key: impl Into<String>) -> Self {
        self.labelled_by = Some(key.into());
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Runs when the select wants to open or close. Set the app's `open` to what it is given.
    /// Without it the list neither opens nor closes.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.on_open = Some(Rc::new(move |s, open, _| f(s.downcast::<S>(), open)));
        self
    }

    /// `alignItemWithTrigger`: opens with the chosen item lying over the trigger, which it does
    /// unless told not to, or where there is no room for it. Otherwise it opens below the trigger,
    /// or above if it doesn't fit there.
    pub fn align_item_with_trigger(mut self, align: bool) -> Self {
        self.over_trigger = align;
        self
    }

    pub fn size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self
    }

    /// Its place in a `ButtonGroup`.
    pub fn joined(mut self, joined: Joined) -> Self {
        self.joined = Some(joined);
        self
    }

    /// `aria-invalid`: a red border and ring.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        if disabled {
            self.state = State::Disabled;
        }
        self
    }

    /// Paints the trigger in one state whatever the pointer and focus do, for a gallery.
    pub fn state(mut self, state: State) -> Self {
        self.state = state;
        self
    }

    pub fn build(self, k: &Kit, layer: &mut Vec<El>) -> El {
        let t = k.ext::<Tokens>();
        let disabled = self.state == State::Disabled;
        let mut inner = headless::Select::new(&self.key)
            .placeholder(&self.placeholder)
            .current(self.value.as_deref())
            .open(self.open)
            .disabled(disabled)
            .press_on_return(true)
            .trigger(self.trigger(&t, k.dark));
        if let Some(label) = &self.label {
            inner = inner.label(label);
        }
        for (i, group) in self.groups.iter().enumerate() {
            inner = inner.options(group.items.iter().map(|item| {
                headless::SelectOption::new(&item.value, &item.label)
                    .group(i.to_string())
                    .disabled(item.disabled)
            }));
        }

        if let Some(on_open) = self.on_open.clone() {
            let open = self.open;
            let toggle = on_open.clone();
            let close = on_open.clone();
            let on_value = self.on_value.clone();
            inner = inner
                .on_toggle_handler(TxHandler::from_erased(move |s, tx| toggle(s, !open, tx)))
                .on_close_handler(TxHandler::from_erased(move |s, tx| close(s, false, tx)))
                .on_choose_handler(Rc::new(move |mut s, value, tx| {
                    on_open(s.reborrow(), false, tx);
                    if let Some(on_value) = &on_value {
                        on_value(s, value, tx);
                    }
                }));
        }

        let (labelled_by, invalid) = (self.labelled_by.clone(), self.invalid);
        let mut trigger = if self.open && !disabled && !self.groups.is_empty() {
            self.list(inner, k, layer)
        } else {
            inner.open(false).build(layer)
        };
        if let Some(key) = labelled_by {
            trigger = trigger.labelled_by(key);
        }
        trigger.invalid(invalid)
    }

    fn trigger(&self, t: &Tokens, dark: bool) -> El {
        let chosen = self.value.as_deref().and_then(|value| {
            let mut items = self.groups.iter().flat_map(|group| &group.items);
            items.find(|item| item.value == value)
        });
        let (words, ink) = match chosen {
            Some(item) => (&item.label, t.foreground),
            None => (&self.placeholder, t.muted_foreground),
        };
        let (height, radius) = match self.size {
            SelectSize::Sm => (28.0, t.radius_md().min(10.0)),
            SelectSize::Default => (32.0, t.radius_lg()),
        };
        let (fill, hover) = if dark {
            (fade(t.input, 0.3), fade(t.input, 0.5))
        } else {
            (Color::TRANSPARENT, Color::TRANSPARENT)
        };
        let focused = self.state == State::Focus;
        let hovered = matches!(self.state, State::Hover | State::Pressed);
        let border = match (self.invalid, dark) {
            (true, false) => t.destructive,
            (true, true) => fade(t.destructive, 0.5),
            (false, _) if focused => t.ring,
            (false, _) => t.input,
        };

        let (mut corners, mut borders) = ([radius; 4], [1.0; 4]);
        if let Some(joined) = self.joined {
            corners = joined.corners(t.radius_lg());
            borders = joined.borders();
        }

        let value = text(words).font(TEXT_SM).color(ink).truncate();
        let chevron = icon(&CHEVRON_DOWN, 16.0).color(t.muted_foreground);
        let mut e = row()
            .h(height)
            .items_center()
            .justify_between()
            .gap(6.0)
            .pl(10.0)
            .pr(8.0)
            .corners(corners)
            .fill(if hovered { hover } else { fill })
            .hover_fill(hover)
            .hover_motion(TRANSITION, TRANSITION)
            .border_sides(borders, border)
            .border_layout()
            .child(value.shrink().min_w(0.0).a11y_hidden())
            .child(chevron.a11y_hidden());

        let ring = fade(t.ring, 0.5);
        if self.invalid {
            // Looks the same with and without focus.
            let ring = fade(t.destructive, if dark { 0.4 } else { 0.2 });
            e = e.outline(RING_WIDTH, 0.0, ring).no_focus_ring();
        } else if self.joined.is_some() {
            let ring = raised_ring(borders, corners, ring, focused);
            e = e.focus_border(t.ring).child(ring);
        } else if focused {
            e = e.outline(RING_WIDTH, 0.0, ring);
        } else {
            e = e.focus_border(t.ring).focus_ring(RING_WIDTH, 0.0, ring);
        }
        if self.state == State::Disabled {
            return e.layer_opacity(0.5);
        }
        e
    }

    /// Adds the open list to `layer`, and returns the trigger.
    fn list(self, inner: headless::Select, k: &Kit, layer: &mut Vec<El>) -> El {
        let t = *k.ext::<Tokens>();
        let trigger = memo::window_layout(&format!("{}-trigger", self.key));
        let height = self.height();
        let place = match (trigger, memo::window_size()) {
            (Some(at), Some(window)) if self.over_trigger => {
                over_trigger(at, window, self.active_middle(), height)
            }
            _ => None,
        };

        let mut surface = col()
            .min_w(144.0)
            .min_h(0.0)
            .radius(t.radius_lg())
            .fill(t.popover)
            .outline(1.0, 0.0, fade(t.foreground, 0.1));
        surface = k.elevate(surface, shadow::MD);
        if let Some([_, _, width, _]) = trigger {
            surface = surface.w(width.max(144.0));
        }

        let mut floating = FloatingPlacement::new(Placement::Bottom).gap(4.0);
        let scroll = if let (Some(place), Some([_, y, _, h])) = (place, trigger) {
            surface = surface.h(place.height);
            floating = FloatingPlacement::new(Placement::BottomStart)
                .gap(place.top - (y + h))
                .margin(5.0)
                .flip(false);
            Some(place.scroll)
        } else {
            None
        };

        // Where it grows from when it isn't over the trigger, which is the side nearest to it.
        let above = match (trigger, memo::window_size()) {
            (Some([x, y, w, h]), Some(window)) => {
                let at = floating.compute([x, y, x + w, y + h], (w, height), window);
                at.side == Side::Top
            }
            _ => false,
        };
        let over = place.is_some();
        let wrap_anchored = move |list: El| {
            if over {
                // `animate-none`, for the items as well. Their text starts one point left of the
                // trigger's.
                return list
                    .offset(1.0, 0.0)
                    .transition(Transition::none())
                    .mount_whole();
            }
            let (edge, from) = if above { (1.0, 8.0) } else { (0.0, -8.0) };
            let zoom = Transition::scale_anchor(0.95, Vec2::new(0.5, edge));
            let insertion = Effect {
                offset: Vec2::new(0.0, from),
                ..zoom.insertion
            };
            list.transition(Transition { insertion, ..zoom })
                .transition_motion(MOTION, MOTION)
        };

        let heads: Vec<_> = (self.groups.iter())
            .map(|group| (group.separated, group.label.clone()))
            .collect();
        let start = Start {
            list: format!("{}-list", self.key),
            item: self.start_item(),
            scroll,
        };
        inner
            .floating(floating)
            .surface(surface)
            .rows_container(col().key("items").pb(GROUP_PADDING))
            .render_group(move |_, group| {
                let i: usize = group.parse().expect("build numbers the groups");
                let (separated, label) = &heads[i];
                head(i, *separated, label.as_deref(), &t)
            })
            .render_option(move |item| option(&item, &t))
            .wrap_anchored(wrap_anchored)
            .build_with(layer, |items| scroller(items, start, &t))
    }

    /// The key of the item that is highlighted on opening: the chosen one, or else the first.
    fn start_item(&self) -> Option<String> {
        let items = || self.groups.iter().flat_map(|group| &group.items);
        let usable = || items().filter(|item| !item.disabled);
        let chosen = usable().find(|item| self.value.as_ref() == Some(&item.value));
        let item = chosen.or_else(|| usable().next())?;
        Some(headless::select_option_key(&self.key, &item.value))
    }

    fn height(&self) -> f32 {
        let groups = self.groups.iter().enumerate();
        let groups = groups.map(|(i, g)| g.head(i) + ITEM * g.items.len() as f32);
        groups.sum::<f32>() + GROUP_PADDING
    }

    /// How far down the list the middle of the chosen item is, or of the first if none is.
    fn active_middle(&self) -> f32 {
        let mut top = 0.0;
        let mut first = None;
        for (i, group) in self.groups.iter().enumerate() {
            top += group.head(i);
            for item in &group.items {
                let middle = top + ITEM / 2.0;
                if self.value.as_ref() == Some(&item.value) {
                    return middle;
                }
                first.get_or_insert(middle);
                top += ITEM;
            }
        }
        first.unwrap_or(0.0)
    }
}

/// Where the list goes to lie over the trigger.
#[derive(Clone, Copy)]
struct OverTrigger {
    top: f32,
    height: f32,
    /// How far it is scrolled, if the top of it doesn't fit in the window.
    scroll: f32,
}

/// The list's place with the point `middle` down it on the middle of `trigger`, cut to the window.
/// `None` if too little of it would show, going by Base UI's rules.
fn over_trigger(
    [_, y, _, h]: [f32; 4],
    (_, window): (f32, f32),
    middle: f32,
    height: f32,
) -> Option<OverTrigger> {
    const MARGIN: f32 = 10.0;
    const TOO_NEAR: f32 = 20.0;
    const MIN_HEIGHT: f32 = 100.0;
    let uncut = y + h / 2.0 - middle;
    let top = uncut.max(MARGIN);
    let shown = (uncut + height).min(window - MARGIN) - top;
    let too_near = y < TOO_NEAR || y + h > window - 2.0 * MARGIN - TOO_NEAR;
    (!too_near && shown >= height.min(MIN_HEIGHT)).then_some(OverTrigger {
        top,
        height: shown,
        scroll: top - uncut,
    })
}

/// What comes before a group's first item: the separator, the group's padding and its label.
fn head(index: usize, separated: bool, label: Option<&str>, t: &Tokens) -> El {
    let mut head = col().key(format!("group{index}"));
    if index > 0 {
        head = head.pt(GROUP_PADDING);
    }
    if separated {
        head = head.child(el().h(1.0).my(4.0).fill(t.border));
    }
    let mut inside = col().pt(GROUP_PADDING).px(GROUP_PADDING + 6.0);
    if let Some(label) = label {
        let label = text(label).font(TEXT_XS).color(t.muted_foreground);
        inside = inside.child(row().h(LABEL).items_center().child(label.truncate()));
    }
    head.child(inside)
}

fn option(item: &headless::SelectOptionState, t: &Tokens) -> El {
    let label = text(item.label)
        .font(TEXT_SM)
        .color(t.popover_foreground)
        .group_color(t.accent_foreground);
    let mut e = row()
        .h(ITEM)
        .mx(GROUP_PADDING)
        .pl(6.0)
        .pr(32.0)
        .items_center()
        .radius(t.radius_md())
        .hover_group()
        .focus_highlight(t.accent)
        .no_focus_ring()
        .child(label.truncate().min_w(0.0).a11y_hidden());
    if item.selected {
        let check = icon(&CHECK, 16.0)
            .color(t.popover_foreground)
            .group_color(t.accent_foreground)
            .a11y_hidden();
        e = e.child(check.pin(None, Some(6.0), Some(8.0), None));
    }
    if item.disabled {
        e = e.layer_opacity(0.5);
    }
    e
}

/// What happens once the list is on screen.
struct Start {
    /// The key of what scrolls.
    list: String,
    /// The key of the item to highlight.
    item: Option<String>,
    /// How far down to scroll, if not just far enough to show that item.
    scroll: Option<f32>,
}

/// The items, scrolling if they don't all fit, with `SelectScrollUpButton` and
/// `SelectScrollDownButton` over whichever end has more.
fn scroller(items: El, start: Start, t: &Tokens) -> El {
    let key = start.list.clone();
    let (up, down) = (Live::new([0.0, 0.0]), Live::new([0.0, 0.0]));
    // A button with nothing to scroll to waits outside the box, which cuts it off.
    let list = col()
        .key(key.clone())
        .min_h(0.0)
        .shrink()
        .scroll(ScrollSpec::default())
        // Keeps the highlighted item clear of the buttons, and shows the label above the first.
        .scroll_margin(SCROLL_BUTTON + GROUP_PADDING)
        .on_scroll_offset({
            let (up, down) = (up.clone(), down.clone());
            move |at: ScrollPos| {
                let (above, below) = (at.offset[1], at.max[1] - at.offset[1]);
                up.set([0.0, if above >= 1.0 { 0.0 } else { -SCROLL_BUTTON }]);
                down.set([0.0, if below >= 1.0 { 0.0 } else { SCROLL_BUTTON }]);
            }
        })
        .child(items);
    let button = |glyph: &'static Icon, speed: f32| {
        let (scrolled, stopped) = (key.clone(), key.clone());
        row()
            .h(SCROLL_BUTTON)
            .center()
            .fill(t.popover)
            // Only a pointer that moves scrolls it: the button can also turn up under one at rest,
            // while the arrow keys are in use.
            .on_pointer_move_any(move |_, tx| {
                let steady = ScrollFling::deceleration(1.0).keep_under_reduced_motion(true);
                tx.fling_with(scrolled.clone(), [0.0, speed], steady);
                tx.live_only();
            })
            .on_hover_change_any(move |over, tx| {
                if !over {
                    tx.stop_scroll(stopped.clone());
                }
                tx.live_only();
            })
            .a11y_hidden()
            .child(icon(glyph, 16.0).color(t.popover_foreground))
    };
    // An item every 40 ms.
    let speed = ITEM / 0.04;
    let (edge, none) = (Some(0.0), None);
    let up_button = button(&CHEVRON_UP, speed).pin(edge, edge, edge, none);
    let down_button = button(&CHEVRON_DOWN, -speed).pin(edge, none, edge, edge);
    let start = el()
        .key(format!("from-{:?}", start.scroll))
        .absolute(0.0, 0.0)
        .inert()
        .a11y_hidden()
        .on_mount_handler(TxHandler::any(move |tx| {
            if let Some(scroll) = start.scroll {
                tx.scroll_to_y(start.list.clone(), scroll);
            }
            if let Some(item) = &start.item {
                // Shown as if by the keyboard, or it has focus and no highlight until a key is pressed.
                tx.focus(item.clone(), true);
            }
            tx.live_only();
        }));
    col()
        .min_h(0.0)
        .shrink()
        .clip_rounded(t.radius_lg())
        .child(list)
        .child(up_button.live_offset(&up))
        .child(down_button.live_offset(&down))
        .child(start)
}
