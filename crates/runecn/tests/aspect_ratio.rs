//! AspectRatio in windows of different widths.

use rune::{Cx, El, Env, Runtime, col, el};
use runecn::ui::aspect_ratio::AspectRatio;

fn view(_: &(), _: &mut Cx<()>) -> El {
    let picture = el().key("picture");
    let frame = AspectRatio::new(16.0 / 9.0).child(picture).build();
    col().w_full().child(frame.w_full())
}

#[test]
fn its_child_keeps_the_shape_at_any_width() {
    for (width, height) in [(160.0, 90.0), (320.0, 180.0)] {
        let env = Env {
            system_dark: false,
            scale: 2.0,
        };
        let mut rt = Runtime::new((), view, (width, 400.0), env);
        rt.frame(1.0 / 60.0);
        let elements = rt.elements();
        let picture = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("picture"))
            .unwrap();
        assert_eq!(picture.rect, [0.0, 0.0, width, height]);
    }
}
