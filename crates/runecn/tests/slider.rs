//! Slider dragged, pressed and moved from the keyboard, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, col, text};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::slider::Slider;

struct App {
    values: Vec<f32>,
    committed: Vec<Vec<f32>>,
    range: (f32, f32, f32),
    vertical: bool,
    disabled: bool,
    dark: bool,
    look: Option<State>,
}

impl App {
    fn new(values: &[f32]) -> Self {
        Self {
            values: values.to_vec(),
            committed: Vec::new(),
            range: (0.0, 100.0, 1.0),
            vertical: false,
            disabled: false,
            dark: false,
            look: None,
        }
    }
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let (min, max, step) = s.range;
    let mut slider = Slider::new("slider", s.values.clone())
        .min(min)
        .max(max)
        .step(step)
        .vertical(s.vertical)
        .labelled_by("label")
        .description("Applies at once.")
        .disabled(s.disabled)
        .on_value_change(|s: &mut App, values| s.values = values)
        .on_value_committed(|s: &mut App, values| s.committed.push(values));
    if let Some(look) = s.look {
        slider = slider.state(look, 0);
    }
    // 212 long, less one thumb: 2 points for each of the 100 values.
    col()
        .padding(40.0)
        .child(text("Volume").key("label"))
        .child(
            col()
                .size(212.0, 212.0)
                .child(slider.build(&theme::kit(s.dark))),
        )
}

fn start(app: App) -> Runtime<App> {
    let dark = app.dark;
    run(app, view, (320.0, 340.0), dark)
}

fn drag(rt: &mut Runtime<App>, from: (f32, f32), by: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    // In pieces, so that the thumb moves under the pointer on the way.
    for i in 1..=4 {
        let part = i as f32 / 4.0;
        rt.pointer_move(from.0 + by.0 * part, from.1 + by.1 * part);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(from.0 + by.0, from.1 + by.1);
    settle(rt);
}

#[test]
fn dragging_a_thumb_moves_it_by_as_much_and_commits_once() {
    let mut rt = start(App::new(&[50.0]));
    let (x, y) = rt.find("slider-0").unwrap();
    click_at(&mut rt, (x + 4.0, y));
    assert!(rt.state.committed.is_empty(), "nothing moved");
    // From off its middle, and from just outside it: neither makes the thumb jump.
    drag(&mut rt, (x + 4.0, y), (40.0, 30.0));
    assert_eq!(rt.state.values, [70.0]);
    assert_eq!(rt.state.committed, [[70.0]], "one drag is one commit");
    drag(&mut rt, (x + 40.0, y + 12.0), (-60.0, 0.0));
    assert_eq!(rt.state.values, [40.0]);
    drag(&mut rt, (x - 20.0, y), (500.0, 0.0));
    assert_eq!(rt.state.values, [100.0], "stops at the end");
}

#[test]
fn a_press_on_the_track_brings_the_nearest_thumb_there() {
    let mut rt = start(App::new(&[20.0, 80.0]));
    let [x, y, ..] = element(&rt, "slider").unwrap().rect;
    // 6 for half a thumb, then 2 for each value. A little above the thin track counts.
    click_at(&mut rt, (x + 6.0 + 2.0 * 40.0, y - 3.0));
    assert_eq!(rt.state.values, [40.0, 80.0]);
    assert_eq!(focused(&rt).as_deref(), Some("slider-0"));
    let from = (x + 6.0 + 2.0 * 65.0, y + 2.0);
    drag(&mut rt, from, (40.0, 0.0));
    assert_eq!(rt.state.values, [40.0, 85.0], "keeps hold of it for a drag");
    assert_eq!(focused(&rt).as_deref(), Some("slider-1"));
}

#[test]
fn a_thumb_pushes_the_next_one_and_both_can_leave_the_end() {
    let mut rt = start(App::new(&[20.0, 80.0]));
    let at = rt.find("slider-0").unwrap();
    rt.pointer_move(at.0, at.1);
    rt.pointer_down(at.0, at.1);
    rt.pointer_move(at.0 + 140.0, at.1);
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.values, [90.0, 90.0]);
    rt.pointer_up(at.0 + 140.0, at.1);
    settle(&mut rt);
    drag(&mut rt, (at.0 + 140.0, at.1), (60.0, 0.0));
    assert_eq!(rt.state.values, [90.0, 100.0]);

    let mut rt = start(App::new(&[100.0, 100.0]));
    let at = rt.find("slider-1").unwrap();
    drag(&mut rt, at, (-60.0, 0.0));
    assert_eq!(rt.state.values, [70.0, 100.0], "not stuck at the end");
}

#[test]
fn the_keyboard_steps_jumps_and_stops_at_the_limits() {
    let mut rt = start(App::new(&[50.0]));
    press(&mut rt, Key::Tab);
    for (key, mods, value) in [
        (Key::Right, rune::Mods::NONE, 51.0),
        (Key::Up, rune::Mods::NONE, 52.0),
        (Key::Left, rune::Mods::NONE, 51.0),
        (Key::Down, rune::Mods::NONE, 50.0),
        (Key::Right, SHIFT, 60.0),
        (Key::Down, SHIFT, 50.0),
        (Key::PageUp, rune::Mods::NONE, 60.0),
        (Key::PageDown, rune::Mods::NONE, 50.0),
        (Key::End, rune::Mods::NONE, 100.0),
        (Key::Right, rune::Mods::NONE, 100.0),
        (Key::Home, rune::Mods::NONE, 0.0),
        (Key::Left, rune::Mods::NONE, 0.0),
    ] {
        press_with(&mut rt, key.clone(), mods);
        assert_eq!(rt.state.values, [value], "{key:?}");
    }
    // The two that changed nothing said nothing.
    assert_eq!(rt.state.committed.len(), 10);
}

#[test]
fn with_two_thumbs_the_keyboard_stops_each_at_the_other() {
    let mut rt = start(App::new(&[20.0, 80.0]));
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::End);
    assert_eq!(rt.state.values, [80.0, 80.0]);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.values, [80.0, 80.0]);
    press(&mut rt, Key::Home);
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Left);
    assert_eq!(rt.state.values, [0.0, 79.0]);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.values, [0.0, 0.0]);
}

#[test]
fn values_land_on_steps_counted_from_the_minimum() {
    let mut app = App::new(&[0.5]);
    app.range = (0.5, 1.0, 0.1);
    let mut rt = start(app);
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.values, [0.7]);
    let [x, y, w, _] = element(&rt, "slider").unwrap().rect;
    click_at(&mut rt, (x + w * 0.83, y + 2.0));
    assert_eq!(rt.state.values, [0.9]);
}

#[test]
fn upright_the_bottom_is_the_minimum() {
    let mut app = App::new(&[50.0]);
    app.vertical = true;
    let mut rt = start(app);
    let at = rt.find("slider-0").unwrap();
    drag(&mut rt, at, (0.0, -40.0));
    assert_eq!(rt.state.values, [70.0]);
    assert_eq!(rt.find("slider-0").unwrap().1, at.1 - 40.0);
    let [x, y, _, h] = element(&rt, "slider").unwrap().rect;
    click_at(&mut rt, (x + 2.0, y + h - 6.0 - 2.0 * 10.0));
    assert_eq!(rt.state.values, [10.0]);
}

/// The rings around thumbs, with how strongly each is painted.
fn rings(rt: &Runtime<App>) -> Vec<([f32; 4], [f32; 4])> {
    borders(rt)
        .into_iter()
        .filter(|(_, width, _)| *width > 2.0)
        .map(|(rect, _, color)| (rect, color))
        .collect()
}

#[test]
fn hover_keyboard_focus_and_a_press_paint_one_ring_like_the_forced_looks() {
    for dark in [false, true] {
        let new = |look| App {
            dark,
            look,
            ..App::new(&[50.0])
        };
        let mut rt = start(new(None));
        assert!(rings(&rt).is_empty());
        let (x, y) = rt.find("slider-0").unwrap();

        rt.pointer_move(x, y);
        settle(&mut rt);
        let hover = rings(&rt);
        assert_eq!(hover.len(), 1);
        assert_eq!(hover, rings(&start(new(Some(State::Hover)))));
        rt.pointer_down(x, y);
        settle(&mut rt);
        assert_eq!(rings(&rt), hover, "pressed");
        rt.pointer_up(x, y);
        rt.pointer_move(1.0, 1.0);
        settle(&mut rt);
        assert!(rings(&rt).is_empty(), "a pointer's focus shows nothing");

        press(&mut rt, Key::Right);
        press(&mut rt, Key::Left);
        assert_eq!(rings(&rt), hover, "focus");
    }
}

#[test]
fn a_disabled_slider_ignores_the_pointer_and_tab() {
    let mut app = App::new(&[50.0]);
    app.disabled = true;
    let mut rt = start(app);
    let at = rt.find("slider-0").unwrap();
    drag(&mut rt, at, (40.0, 0.0));
    let [x, y, ..] = element(&rt, "slider").unwrap().rect;
    click_at(&mut rt, (x + 20.0, y + 2.0));
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Right);
    assert_eq!(rt.state.values, [50.0]);
    assert_eq!(focused(&rt), None);
    assert!(spoken(&mut rt, "slider-0").unwrap().is("disabled"));
}

#[test]
fn screen_readers_hear_each_thumb_and_can_set_it() {
    let mut rt = start(App::new(&[20.0, 80.0]));
    let low = spoken(&mut rt, "slider-0").unwrap();
    assert_eq!((low.role(), low.name()), ("slider", "Volume"));
    assert_eq!(low.description(), "Applies at once.");
    assert_eq!(low.value(), "20 start range");
    assert_eq!(low.range(), [20.0, 0.0, 100.0, 1.0]);
    let high = spoken(&mut rt, "slider-1").unwrap();
    assert_eq!(high.value(), "80 end range");
    let action = rune::a11y::Action::SetValue;
    let value = rune::a11y::ActionData::NumericValue(64.6);
    rt.accessibility_action("slider-1", action, Some(value));
    settle(&mut rt);
    assert_eq!(rt.state.values, [20.0, 65.0]);
}
