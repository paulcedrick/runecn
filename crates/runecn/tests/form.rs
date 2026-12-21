//! The gallery's complete form, filled in and sent without a pointer.

mod common;
#[path = "../../../gallery/src/new_project.rs"]
mod new_project;

use common::*;
use new_project::{NewProject, Project};
use rune::{Cx, El, Key, Runtime, col};
use runecn::theme;

impl AsMut<NewProject> for NewProject {
    fn as_mut(&mut self) -> &mut NewProject {
        self
    }
}

fn view(s: &NewProject, _: &mut Cx<NewProject>) -> El {
    let k = theme::kit(false);
    let mut layer = Vec::new();
    let page = new_project::view::<NewProject>(s, &k, &mut layer);
    rune_headless::root(col().padding(20.0).child(page), layer)
}

fn start() -> Runtime<NewProject> {
    run(NewProject::new(), view, (700.0, 800.0), false)
}

/// Moves to the next control with Tab, and checks that it is this one.
fn tab_to(rt: &mut Runtime<NewProject>, key: &str) {
    press(rt, Key::Tab);
    assert_eq!(focused(rt).as_deref(), Some(key));
}

fn space(rt: &mut Runtime<NewProject>) {
    type_text(rt, " ");
}

#[test]
fn it_can_be_filled_in_and_sent_with_the_keyboard_alone() {
    let mut rt = start();
    // The text fields' editors are all called "input".
    tab_to(&mut rt, "input");
    type_text(&mut rt, "Difference Engine");
    tab_to(&mut rt, "input");
    type_text(&mut rt, "engine-2");
    tab_to(&mut rt, "region-trigger");
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Down);
    press(&mut rt, Key::Enter);
    tab_to(&mut rt, "input");
    type_text(&mut rt, "Adds.");
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "Prints.");
    tab_to(&mut rt, "solo");
    press(&mut rt, Key::Down);
    tab_to(&mut rt, "seats-0");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Right);
    tab_to(&mut rt, "backups");
    space(&mut rt);
    tab_to(&mut rt, "domain");
    // The theme: Light, Dark or Auto.
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Right);
    space(&mut rt);
    tab_to(&mut rt, "pin");
    space(&mut rt);
    tab_to(&mut rt, "updates");
    space(&mut rt);
    tab_to(&mut rt, "terms");
    space(&mut rt);
    tab_to(&mut rt, "create");
    press(&mut rt, Key::Enter);

    assert_eq!(
        rt.state.created,
        Some(Project {
            name: "Difference Engine".into(),
            address: "engine-2".into(),
            region: "us".into(),
            about: "Adds.\nPrints.".into(),
            plan: "team".into(),
            seats: 3.0,
            extras: vec!["backups"],
            theme: "dark".into(),
            pinned: true,
            updates: true,
        })
    );
    assert!(element(&rt, "created").is_some());
}

#[test]
fn sending_it_unfinished_goes_to_each_thing_that_is_wrong_in_turn() {
    let mut rt = start();
    press(&mut rt, Key::Tab);
    // Return in a text field sends the form.
    press(&mut rt, Key::Enter);
    assert!(rt.state.created.is_none());
    type_text(&mut rt, "Engine");
    press(&mut rt, Key::Enter);
    type_text(&mut rt, "not this");
    press(&mut rt, Key::Enter);
    for _ in 0..8 {
        press(&mut rt, Key::Backspace);
    }
    type_text(&mut rt, "engine");
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt).as_deref(), Some("region-trigger"));
    let heard = spoken(&mut rt, "region-trigger").unwrap();
    assert_eq!(
        heard.description(),
        "Where its data is kept. Choose a region."
    );
    press(&mut rt, Key::Enter);
    press(&mut rt, Key::Enter);
    press_with(&mut rt, Key::Tab, SHIFT);
    press(&mut rt, Key::Enter);
    assert_eq!(focused(&rt).as_deref(), Some("terms"));
    space(&mut rt);
    assert!(rt.state.created.is_none());
    tab_to(&mut rt, "create");
    space(&mut rt);
    let made = rt.state.created.as_ref().unwrap();
    assert_eq!((&*made.name, &*made.address), ("Engine", "engine"));
}
