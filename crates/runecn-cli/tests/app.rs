//! The whole point: after `runecn add button`, an app compiles and has a working Button.
//!
//! The app uses the Rune commit this repository is pinned to, so most of what it needs is already
//! built in `target/`.

mod common;

use std::fs;
use std::path::Path;
use std::process::Command;

use common::{App, Registry, repo};

const MAIN_RS: &str = r#"
mod view;

fn main() {}

#[test]
fn button_renders_and_responds() {
    let env = rune::Env { system_dark: false, scale: 1.0 };
    let mut rt = rune::Runtime::new(view::State::default(), view::view, (200.0, 100.0), env);
    rt.click("save");
    assert_eq!(rt.state.presses, 1);
}
"#;

const VIEW_RS: &str = r#"
use rune::{Cx, El, col};

use crate::ui::{button::Button, theme};

#[derive(Default)]
pub struct State { pub presses: u32 }

pub fn view(_: &State, _: &mut Cx<State>) -> El {
    let k = theme::kit(false);
    let save = Button::new("Save").on_press(|s: &mut State| s.presses += 1).build(&k);
    col().child(save.key("save"))
}
"#;

#[test]
fn a_copied_button_works_in_an_app() {
    let (registry, app) = (Registry::new(), App::new());
    let pins = fs::read_to_string(repo().join("Cargo.toml")).unwrap();
    let rune = pins.lines().find(|line| line.starts_with("rune = "));
    app.write(
        "Cargo.toml",
        &format!(
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{}\n",
            rune.unwrap()
        ),
    );
    app.write("src/main.rs", MAIN_RS);
    app.write("src/view.rs", VIEW_RS);
    fs::copy(repo().join("Cargo.lock"), app.path().join("Cargo.lock")).unwrap();
    let out = app.run(&registry, &["add", "button"]);
    assert!(out.ok, "{}", out.text);

    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).parent().unwrap();
    let test = Command::new(env!("CARGO"))
        .args(["test", "--offline"])
        .current_dir(app.path())
        .env("CARGO_TARGET_DIR", target)
        .output()
        .unwrap();
    let text = String::from_utf8([test.stdout, test.stderr].concat()).unwrap();
    assert!(test.status.success(), "{text}");
    assert!(!text.contains("warning"), "{text}");
}
