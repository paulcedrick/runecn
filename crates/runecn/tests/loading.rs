//! Skeleton and Spinner over time, with and without reduced motion.

use rune::{Cx, El, Env, Runtime, col};
use runecn::theme;
use runecn::ui::{skeleton::Skeleton, spinner::Spinner};

type Component = fn() -> El;

fn view(component: &Component, _: &mut Cx<Component>) -> El {
    col().padding(20.0).child(component())
}

fn run(component: Component, reduced_motion: bool) -> Runtime<Component> {
    let env = Env {
        system_dark: false,
        scale: 2.0,
    };
    let mut rt = Runtime::new(component, view, (100.0, 100.0), env);
    rt.set_system_reduced_motion(reduced_motion);
    rt.frame(1.0 / 60.0);
    rt
}

/// Whether what is painted changes over the next half second.
fn moves(mut rt: Runtime<Component>) -> bool {
    let before = format!("{:?}", rt.instances);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    before != format!("{:?}", rt.instances)
}

fn skeleton() -> El {
    Skeleton::new().build(&theme::kit(false)).size(40.0, 16.0)
}

fn spinner() -> El {
    Spinner::new().build(&theme::kit(false))
}

#[test]
fn a_skeleton_pulses_unless_motion_is_reduced() {
    assert!(moves(run(skeleton, false)));
    assert!(!moves(run(skeleton, true)));
}

#[test]
fn a_spinner_keeps_turning_when_motion_is_reduced() {
    assert!(moves(run(spinner, true)));
}

#[test]
fn a_spinner_tells_screen_readers_something_is_loading() {
    let rt = run(spinner, false);
    let elements = rt.elements();
    let status = elements.iter().find(|e| e.role == "status").unwrap();
    assert_eq!(status.accessible_name.as_deref(), Some("Loading"));
}
