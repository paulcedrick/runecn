//! Icons that stand alone have a name for screen readers.

use rune::{Cx, El, Env, Icon, Runtime, col};
use runecn::theme;
use runecn::ui::{
    avatar::{Avatar, AvatarGroup},
    kbd::Kbd,
};

static ARROW_UP: Icon = Icon::svg(
    "arrow-up",
    "<svg viewBox='0 0 24 24'><path d='M12 19V5'/></svg>",
);

fn view(_: &(), _: &mut Cx<()>) -> El {
    let k = theme::kit(false);
    let group = AvatarGroup::new([Avatar::new("AL")]).count_icon(&ARROW_UP, "Add someone");
    col()
        .child(Kbd::icon(&ARROW_UP, "Up").build(&k))
        .child(group.build(&k))
}

#[test]
fn a_key_and_a_group_count_drawn_as_icons_have_names() {
    let env = Env {
        system_dark: false,
        scale: 2.0,
    };
    let mut rt = Runtime::new((), view, (200.0, 100.0), env);
    rt.frame(1.0 / 60.0);
    let elements = rt.elements();
    let names: Vec<_> = elements
        .iter()
        .filter(|e| e.role == "img")
        .map(|e| e.accessible_name.as_deref())
        .collect();
    assert_eq!(names, [Some("Up"), Some("Add someone")]);
}
