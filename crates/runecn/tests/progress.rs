//! What Progress says and shows as its value changes, with no window.

mod common;

use common::*;
use rune::{Cx, El, Runtime, col};
use runecn::theme;
use runecn::ui::progress::Progress;

struct App(Option<f32>);

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(false);
    let bar = |progress: Progress, key: &str| progress.build(&k).key(key);
    let upload = Progress::new(s.0)
        .min(20.0)
        .max(70.0)
        .title("Upload")
        .show_value(true);
    let files = Progress::new(s.0)
        .label("Files")
        .value_text("3 of 10 files");
    let bars = [bar(upload, "upload"), bar(files, "files")];
    col().child(col().w(240.0).gap(20.0).children(bars))
}

/// How much of the upper track is filled, in points. It is dark on a light track.
fn filled(rt: &Runtime<App>) -> f32 {
    let [_, y, _, h] = element(rt, "upload").unwrap().rect;
    let track = [(y + h - 4.0) * 2.0, 8.0];
    let mut bars = rt.instances.iter();
    let bar = bars.find(|i| [i.rect[1], i.rect[3]] == track && i.fill[0] < 0.5);
    bar.map_or(0.0, |i| i.rect[2] / 2.0)
}

#[test]
fn screen_readers_hear_the_name_and_how_far_it_is() {
    let mut rt = run(App(Some(50.0)), view, (300.0, 200.0), false);
    let upload = spoken(&mut rt, "upload").unwrap();
    assert_eq!(
        (upload.role(), upload.name()),
        ("progress-indicator", "Upload")
    );
    assert_eq!(upload.value(), "60%");
    assert_eq!(upload.range(), [50.0, 20.0, 70.0]);
    assert_eq!(spoken(&mut rt, "files").unwrap().value(), "3 of 10 files");
    rt.state.0 = None;
    rt.invalidate();
    settle(&mut rt);
    let value = spoken(&mut rt, "upload").unwrap();
    assert_eq!(value.value(), "indeterminate progress");
}

#[test]
fn the_bar_slides_to_a_new_value_in_150_ms_and_stays_in_the_track() {
    let mut rt = run(App(Some(20.0)), view, (300.0, 200.0), false);
    assert_eq!(filled(&rt), 0.0);
    rt.state.0 = Some(45.0);
    rt.invalidate();
    for _ in 0..5 {
        rt.frame(1.0 / 60.0);
    }
    let half_way = filled(&rt);
    assert!(half_way > 10.0 && half_way < 110.0, "{half_way}");
    for _ in 0..6 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(filled(&rt), 120.0);
    rt.state.0 = Some(500.0);
    rt.invalidate();
    settle(&mut rt);
    assert_eq!(filled(&rt), 240.0);
}
