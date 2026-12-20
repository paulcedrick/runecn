//! Slider.
//!
//! shadcn source: `bases/base/ui/slider.tsx` and "MARK: Slider" in `styles/style-nova.css`.
//!
//! The behaviour is written here, after Base UI 1.6.0's. `rune-headless` has sliders with one and two
//! thumbs, but none that stand upright, have more thumbs, or take a press on the track between two.

use std::rc::Rc;

use rune::{
    BoolHandler, Color, Drag, DragHandler, El, Key, KeyHandler, Orientation, Phase, StateAccess,
    StepHandler, Tx, ValueHandler, el, memo,
};
use rune_kit_core::{Kit, State};

use super::theme::{RING_WIDTH, TRANSITION, Tokens, fade};

const THUMB: f32 = 12.0;
const TRACK: f32 = 4.0;

type ValuesHandler = Rc<dyn Fn(StateAccess<'_>, Vec<f32>)>;

/// What the numbers do, and who hears about them.
#[derive(Clone)]
struct Core {
    key: String,
    values: Vec<f32>,
    min: f32,
    max: f32,
    step: f32,
    large_step: f32,
    vertical: bool,
    on_change: Option<ValuesHandler>,
    on_commit: Option<ValuesHandler>,
}

impl Core {
    fn thumb_key(&self, i: usize) -> String {
        format!("{}-{i}", self.key)
    }

    /// How far along the track `value` is, from 0 to 1.
    fn fraction(&self, value: f32) -> f32 {
        if self.max > self.min {
            (value - self.min) / (self.max - self.min)
        } else {
            0.0
        }
    }

    /// The nearest step to `value`, inside the limits.
    fn snap(&self, value: f32) -> f32 {
        if self.step <= 0.0 {
            return value.clamp(self.min, self.max);
        }
        let (min, step) = (exact(self.min), exact(self.step));
        let steps = ((exact(value) - min) / step).round();
        ((min + steps * step) as f32).clamp(self.min, self.max)
    }

    /// Thumb `i` moved to `value`, pushing the ones it runs into.
    fn push(&self, i: usize, value: f32) -> Vec<f32> {
        let mut next = self.values.clone();
        next[i] = value;
        for v in &mut next[..i] {
            *v = v.min(value);
        }
        for v in &mut next[i + 1..] {
            *v = v.max(value);
        }
        next
    }

    /// Where thumb `i` can go without reaching past its neighbours.
    fn room(&self, i: usize) -> (f32, f32) {
        let below = i.checked_sub(1).map_or(self.min, |i| self.values[i]);
        let above = self.values.get(i + 1).copied().unwrap_or(self.max);
        (below, above)
    }

    /// Whether this changed anything.
    fn change(&self, s: StateAccess<'_>, next: Vec<f32>) -> bool {
        let changed = next != self.values;
        if let Some(f) = self.on_change.as_ref().filter(|_| changed) {
            f(s, next);
        }
        changed
    }

    /// Moves thumb `i` from the keyboard or a screen reader, which is over as soon as it is done.
    fn set(&self, i: usize, value: f32, mut s: StateAccess<'_>, tx: &mut Tx) {
        let (below, above) = self.room(i);
        let mut next = self.values.clone();
        next[i] = value.clamp(below, above);
        tx.instant();
        if self.change(s.reborrow(), next.clone())
            && let Some(f) = &self.on_commit
        {
            f(s, next);
        }
    }

    /// Moves thumb `i` up or down by one step, or by a large one.
    fn step(&self, i: usize, up: bool, large: bool, s: StateAccess<'_>, tx: &mut Tx) {
        let by = if large { self.large_step } else { self.step };
        let by = if up { by } else { -by };
        let next = exact(self.snap(self.values[i])) + exact(by);
        self.set(i, next as f32, s, tx);
    }

    /// The thumb that a press moves. `at` is the pointer, from 0 to 1 along the track.
    fn closest(&self, at: f32) -> usize {
        let distance = |i: &usize| (self.fraction(self.values[*i]) - at).abs();
        let mut closest = 0;
        for i in 1..self.values.len() {
            if distance(&i) <= distance(&closest) {
                closest = i;
            }
        }
        self.movable(closest)
    }

    /// With several thumbs at the top end, only the lowest of them has somewhere to go.
    fn movable(&self, i: usize) -> usize {
        if self.values[i] < self.max {
            return i;
        }
        let first = self.values.iter().position(|v| *v == self.max);
        first.unwrap_or(i)
    }

    /// Follows one press from start to finish. `pressed` is the thumb under it, or `None` for the
    /// track. `at` gives the pointer's place along the track, from 0 to 1.
    fn drag(
        &self,
        pressed: Option<usize>,
        at: f32,
        mut s: StateAccess<'_>,
        d: &mut Drag,
        tx: &mut Tx,
    ) {
        if d.phase == Phase::Down {
            let i = pressed.map_or_else(|| self.closest(at), |i| self.movable(i));
            d.data = i as f32;
            tx.focus(self.thumb_key(i), false);
        }
        let i = d.data as usize;
        let [moved, _] = d.data_xy();
        if i >= self.values.len() {
            return;
        }
        let mut next = self.values.clone();
        if !d.cancelled() {
            let along = at.clamp(0.0, 1.0);
            next = self.push(i, self.snap(self.min + along * (self.max - self.min)));
            tx.instant();
            if self.change(s.reborrow(), next.clone()) {
                d.set_data_xy([1.0, 0.0]);
            }
        }
        if d.phase == Phase::Up
            && (moved > 0.0 || next != self.values)
            && let Some(f) = &self.on_commit
        {
            f(s, next);
        }
    }
}

/// 0.1 as 0.1 and not 0.100000001, so that steps of it add up to 0.7 and not 0.70000005.
fn exact(value: f32) -> f64 {
    value.to_string().parse().unwrap_or(value.into())
}

/// One thumb for each value.
///
/// ```ignore
/// # use runecn::{theme, ui::slider::Slider};
/// # struct App { volume: f32, price: Vec<f32> }
/// # let s = App { volume: 50.0, price: vec![20.0, 80.0] };
/// let k = theme::kit(false);
/// Slider::new("volume", [s.volume])
///     .label("Volume")
///     .on_value_change(|s: &mut App, values| s.volume = values[0])
///     .build(&k);
/// Slider::new("price", s.price.clone())
///     .label("Price")
///     .on_value_change(|s: &mut App, values| s.price = values)
///     .build(&k);
/// ```
pub struct Slider {
    core: Core,
    label: String,
    labelled_by: Option<String>,
    description: String,
    thumb_labels: Vec<String>,
    /// The thumb in `state`. The rest are at rest.
    state: (State, usize),
}

impl Slider {
    /// `key` is this slider's own in the window, and the slider needs to keep it. A `Label`'s
    /// `html_for` takes it too. The thumbs get the keys `<key>-0`, `<key>-1` and so on.
    pub fn new(key: impl Into<String>, values: impl IntoIterator<Item = f32>) -> Self {
        Self {
            core: Core {
                key: key.into(),
                values: values.into_iter().collect(),
                min: 0.0,
                max: 100.0,
                step: 1.0,
                large_step: 10.0,
                vertical: false,
                on_change: None,
                on_commit: None,
            },
            label: String::new(),
            labelled_by: None,
            description: String::new(),
            thumb_labels: Vec::new(),
            state: (State::Rest, 0),
        }
    }

    /// 0 unless set.
    pub fn min(mut self, min: f32) -> Self {
        self.core.min = min;
        self
    }

    /// 100 unless set.
    pub fn max(mut self, max: f32) -> Self {
        self.core.max = max;
        self
    }

    /// The values it stops at, counted from the minimum. 1 unless set.
    pub fn step(mut self, step: f32) -> Self {
        self.core.step = step;
        self
    }

    /// How far Page Up, Page Down, and Shift with an arrow key go. 10 unless set.
    pub fn large_step(mut self, step: f32) -> Self {
        self.core.large_step = step;
        self
    }

    /// `orientation="vertical"`: the minimum is at the bottom. It takes its parent's height, and at
    /// least 160 points.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.core.vertical = vertical;
        self
    }

    /// Runs with every thumb's value each time one moves.
    pub fn on_value_change<S: 'static>(mut self, f: impl Fn(&mut S, Vec<f32>) + 'static) -> Self {
        self.core.on_change = Some(Rc::new(move |s, values| f(s.downcast::<S>(), values)));
        self
    }

    /// Runs once a change is over: when the pointer lets go, or after each key.
    pub fn on_value_committed<S: 'static>(
        mut self,
        f: impl Fn(&mut S, Vec<f32>) + 'static,
    ) -> Self {
        self.core.on_commit = Some(Rc::new(move |s, values| f(s.downcast::<S>(), values)));
        self
    }

    /// The name screen readers say. Use [`Slider::labelled_by`] if it is on screen.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The key of the text that names the slider, such as a `Label`.
    pub fn labelled_by(mut self, key: impl Into<String>) -> Self {
        self.labelled_by = Some(key.into());
        self
    }

    /// Help that screen readers read after the name. Nothing is drawn.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// A name for each thumb, in place of the slider's.
    pub fn thumb_labels(mut self, labels: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.thumb_labels = labels.into_iter().map(Into::into).collect();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        if disabled {
            self.state = (State::Disabled, 0);
        }
        self
    }

    /// Paints thumb `i` in one state whatever the pointer and keyboard do, for a gallery.
    pub fn state(mut self, state: State, i: usize) -> Self {
        self.state = (state, i);
        self
    }

    pub fn build(mut self, k: &Kit) -> El {
        let t = k.ext::<Tokens>();
        let disabled = self.state.0 == State::Disabled;
        let core = &mut self.core;
        core.max = core.max.max(core.min);
        for v in &mut core.values {
            *v = v.clamp(core.min, core.max);
        }
        core.values.sort_by(f32::total_cmp);
        let core = Rc::new(core.clone());
        let vertical = core.vertical;

        // The thumbs stop at the ends of the track (`thumbAlignment="edge"`), so their centres
        // cover half a thumb less at each end.
        let edge = THUMB / 2.0;
        let ends: Vec<_> = core.values.iter().map(|v| core.fraction(*v)).collect();
        let (from, to) = match ends[..] {
            [] => (0.0, 0.0),
            [only] => (0.0, only),
            [first, .., last] => (first, last),
        };
        let bar = || el().fill(t.primary);
        let range = if vertical {
            bar().pin_frac(Some(0.0), Some(1.0 - to), Some(0.0), Some(from))
        } else {
            bar().pin_frac(Some(from), Some(0.0), Some(1.0 - to), Some(0.0))
        };
        let centres = if vertical {
            el().pin(Some(0.0), Some(edge), Some(0.0), Some(edge))
        } else {
            el().pin(Some(edge), Some(0.0), Some(edge), Some(0.0))
        };
        let mut track = el()
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .radius(TRACK / 2.0)
            .clip_rounded(TRACK / 2.0)
            .fill(t.muted)
            .child(centres.child(range));
        if ends.len() == 1 {
            // From the end of the track to where the centres begin.
            track = track.child(if vertical {
                bar().pin(Some(0.0), None, Some(0.0), Some(0.0)).h(edge)
            } else {
                bar().pin(Some(0.0), Some(0.0), None, Some(0.0)).w(edge)
            });
        }

        // The track is thin. A press counts as far out as the thumbs reach.
        let out = Some((TRACK - THUMB) / 2.0);
        let mut around = if vertical {
            el().pin(out, Some(0.0), out, Some(0.0))
        } else {
            el().pin(Some(0.0), out, Some(0.0), out)
        };
        if !disabled {
            let core = core.clone();
            around = around.on_drag_handler(DragHandler::from_erased(move |s, d, tx| {
                let at = if core.vertical {
                    (d.h - edge - d.y) / (d.h - THUMB)
                } else {
                    (d.x - edge) / (d.w - THUMB)
                };
                core.drag(None, at, s, d, tx);
            }));
        }

        // As long as the track less one thumb: a thumb is at its value's fraction of this.
        let travel = if vertical {
            el().pin(Some(0.0), Some(0.0), Some(0.0), Some(THUMB))
        } else {
            el().pin(Some(0.0), Some(0.0), Some(THUMB), Some(0.0))
        };
        let thumbs = ends.iter().enumerate().map(|(i, at)| {
            let thumb = self.thumb(i, &core, &t, disabled);
            // Level with the middle of the track: -1 is one track's thickness before it.
            let across = (TRACK - THUMB) / 2.0 / TRACK;
            if vertical {
                thumb.absolute_frac(across, 1.0 - at)
            } else {
                thumb.absolute_frac(*at, across)
            }
        });
        let travel = travel.children(thumbs);

        let mut root = if vertical {
            el().w(TRACK).h_full().min_h(160.0)
        } else {
            el().h(TRACK).w_full()
        };
        root = root
            .role("group")
            .disabled(disabled)
            .child(track)
            .child(around.a11y_hidden())
            .child(travel);
        if !self.label.is_empty() {
            root = root.label(&self.label);
        }
        if let Some(key) = &self.labelled_by {
            root = root.labelled_by(key.clone());
        }
        if disabled {
            root = root.layer_opacity(0.5);
        }
        root.key(&core.key)
    }

    fn thumb(&self, i: usize, core: &Rc<Core>, t: &Tokens, disabled: bool) -> El {
        let value = core.values[i];
        let ring = fade(t.ring, 0.5);
        let held = !matches!(self.state.0, State::Rest | State::Disabled) && self.state.1 == i;
        // One ring for hover, keyboard focus and a press, or two at once would look darker.
        let out = Some(-RING_WIDTH);
        let halo = el()
            .pin(out, out, out, out)
            .radius(THUMB / 2.0 + RING_WIDTH)
            .border(RING_WIDTH, ring)
            .group_opacity(if held { 1.0 } else { 0.0 }, 1.0)
            .group_motion(TRANSITION, TRANSITION);

        let mut thumb = el()
            .key(core.thumb_key(i))
            .size(THUMB, THUMB)
            .radius(THUMB / 2.0)
            .fill(Color::WHITE)
            .border(1.0, t.ring)
            .hover_group()
            .no_focus_ring()
            .child(halo)
            .role("slider")
            .orientation(if core.vertical {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            })
            .range_value(value.into(), core.min.into(), core.max.into())
            .range_step(core.step.into())
            .description(&self.description)
            .focusable(true);
        if let Some(label) = self.thumb_labels.get(i) {
            thumb = thumb.label(label);
        } else if let Some(key) = &self.labelled_by {
            thumb = thumb.labelled_by(key.clone());
        } else {
            thumb = thumb.label(&self.label);
        }
        if core.values.len() == 2 {
            let end = if i == 0 { "start" } else { "end" };
            thumb = thumb.a11y_value(format!("{value} {end} range"));
        }
        if disabled {
            return thumb;
        }

        // `after:-inset-2`: a press just outside the thumb takes it.
        let out = Some(-8.0);
        let length = memo::layout_size(&core.key).map(|[w, h]| if core.vertical { h } else { w });
        let dragged = core.clone();
        let grip =
            el().pin(out, out, out, out)
                .a11y_hidden()
                .on_drag_handler(DragHandler::from_erased(move |s, d, tx| {
                    let Some(length) = length.filter(|l| *l > THUMB) else {
                        return;
                    };
                    // From where the thumb was, so that it doesn't jump to the pointer.
                    if d.phase == Phase::Down {
                        d.set_data_rect([dragged.fraction(value), 0.0, 0.0, 0.0]);
                    }
                    let by = if dragged.vertical { -d.dy } else { d.dx };
                    let at = d.data_rect()[0] + by / (length - THUMB);
                    dragged.drag(Some(i), at, s, d, tx);
                }));

        let (stepped, shifted, limited, set) =
            (core.clone(), core.clone(), core.clone(), core.clone());
        thumb
            .child(grip)
            .on_step_handler(StepHandler::from_erased(move |s, by, tx| {
                stepped.step(i, by > 0, by.abs() > 1, s, tx);
            }))
            .on_key_handler(KeyHandler::from_erased(move |s, key, tx| {
                let up = match key.key {
                    Key::Up | Key::Right => true,
                    Key::Down | Key::Left => false,
                    _ => return false,
                };
                if key.mods.shift {
                    shifted.step(i, up, true, s, tx);
                }
                key.mods.shift
            }))
            .on_step_limit_handler(BoolHandler::from_erased(move |s, to_max, tx| {
                let (below, above) = limited.room(i);
                limited.set(i, if to_max { above } else { below }, s, tx);
            }))
            .on_set_value_handler(ValueHandler::from_erased(move |s, value, tx| {
                set.set(i, set.snap(value as f32), s, tx);
            }))
    }
}
