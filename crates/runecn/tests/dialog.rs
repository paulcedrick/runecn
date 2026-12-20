//! Dialog opened, used and closed with a pointer and a keyboard, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, KeyEvent, Mods, Runtime, TextEdit, col};
use runecn::theme;
use runecn::ui::button::Button;
use runecn::ui::dialog::{Dialog, DialogFooter, DialogHeader};
use runecn::ui::input::Input;

struct App {
    open: bool,
    name: TextEdit,
    /// A second field that asks for focus.
    email: Option<TextEdit>,
    behind: u32,
    click_outside: bool,
    close_button: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            open: false,
            name: TextEdit::default(),
            email: None,
            behind: 0,
            click_outside: true,
            close_button: true,
        }
    }
}

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(false);
    let mut layer = Vec::new();
    let button =
        |label: &str, key: &str, f: fn(&mut App)| Button::new(label).on_press(f).build(&k).key(key);
    let page = col()
        .padding(20.0)
        .gap(20.0)
        .items_start()
        .child(button("Before", "before", |s| s.behind += 1))
        .child(Dialog::trigger(
            button("Rename", "trigger", |s| s.open = true),
            s.open,
        ))
        .child(button("After", "after", |s| s.behind += 1));
    let name = Input::new(&s.name)
        .label("Name")
        .on_edit(|s: &mut App| &mut s.name);
    let email = s.email.iter().map(|edit| {
        Input::new(edit)
            .label("Email")
            .autofocus()
            .on_edit(|s: &mut App| s.email.as_mut().unwrap())
            .build(&k)
            .key("email")
    });
    Dialog::new("rename")
        .open(s.open)
        .on_close(|s: &mut App| s.open = false)
        .click_outside(s.click_outside)
        .show_close_button(s.close_button)
        .header(DialogHeader::new("Rename project").description("Everyone will see it."))
        .content(col().child(name.build(&k).key("name")).children(email))
        .footer(
            DialogFooter::new()
                .child(button("Save", "save", |_| {}))
                .show_close_button(true),
        )
        .build(&k, &mut layer);
    rune_headless::root(page, layer)
}

fn start(app: App) -> Runtime<App> {
    run(app, view, (640.0, 480.0), false)
}

fn opened(app: App) -> Runtime<App> {
    let mut rt = start(app);
    click(&mut rt, "trigger");
    assert!(
        element(&rt, "rename-dialog").is_some(),
        "its trigger opens it"
    );
    rt
}

/// How the dialog's panel looks right now: its opacity and scale, or `None` when it is gone.
fn panel(rt: &Runtime<App>) -> Option<(f32, f32)> {
    element(rt, "rename-layer").map(|e| (e.opacity, e.scale))
}

#[test]
fn opening_puts_focus_in_the_first_field_ready_to_type() {
    let mut rt = opened(App::default());
    assert_eq!(focused(&rt).as_deref(), Some("input"));
    type_text(&mut rt, "Orbit");
    assert_eq!(rt.state.name.text, "Orbit");

    let mut rt = opened(App::default());
    let on_opening = borders(&rt);
    click(&mut rt, "name");
    assert_eq!(on_opening, borders(&rt), "the field shows its focus look");
}

#[test]
fn a_later_field_can_ask_for_focus_on_opening() {
    let mut rt = opened(App {
        email: Some(TextEdit::default()),
        ..App::default()
    });
    type_text(&mut rt, "ada");
    assert_eq!(rt.state.email.unwrap().text, "ada");
}

#[test]
fn tab_goes_round_inside_both_ways() {
    let mut rt = opened(App::default());
    let mut walk = |mods| {
        let stops = (0..4).map(|_| {
            press_with(&mut rt, Key::Tab, mods);
            focused(&rt).unwrap()
        });
        stops.collect::<Vec<_>>()
    };
    let forward = ["save", "footer-close", "close", "input"];
    assert_eq!(walk(Mods::NONE), forward);
    assert_eq!(walk(SHIFT), ["close", "footer-close", "save", "input"]);
}

#[test]
fn every_way_to_close_it_gives_focus_back_to_the_trigger() {
    type Close = fn(&mut Runtime<App>);
    let ways: [(&str, Close); 4] = [
        ("Escape", |rt| press(rt, Key::Escape)),
        ("the cross", |rt| click(rt, "close")),
        ("the footer's Close", |rt| click(rt, "footer-close")),
        ("a press outside", |rt| click(rt, "before")),
    ];
    for (way, close) in ways {
        let mut rt = opened(App::default());
        assert!(panel(&rt).is_some());
        close(&mut rt);
        assert!(!rt.state.open, "{way} closes it");
        assert_eq!(panel(&rt), None, "{way} takes it off screen");
        assert_eq!(focused(&rt).as_deref(), Some("trigger"), "{way}");
        assert_eq!(rt.state.behind, 0, "{way} presses nothing behind it");
    }
}

#[test]
fn a_press_between_the_controls_keeps_it_open_and_keeps_focus() {
    let mut rt = opened(App::default());
    press(&mut rt, Key::Tab);
    let [x, y, w, _] = element(&rt, "rename-dialog").unwrap().rect;
    click_at(&mut rt, (x + w / 2.0, y + 4.0));
    assert!(rt.state.open);
    assert_eq!(focused(&rt).as_deref(), Some("save"));
}

#[test]
fn it_can_ignore_a_press_outside_and_hide_the_cross() {
    let mut rt = opened(App {
        click_outside: false,
        close_button: false,
        ..App::default()
    });
    assert!(element(&rt, "close").is_none());
    click(&mut rt, "before");
    assert!(rt.state.open);
    assert_eq!(rt.state.behind, 0, "the page behind stays out of reach");
    press(&mut rt, Key::Escape);
    assert!(!rt.state.open);
}

#[test]
fn screen_readers_hear_what_opens_it_and_what_it_is_for() {
    let mut rt = start(App::default());
    let trigger = spoken(&mut rt, "trigger").unwrap();
    assert_eq!(trigger.opens(), "dialog");
    assert!(trigger.is("collapsed"));
    click(&mut rt, "trigger");
    let dialog = spoken(&mut rt, "rename-dialog").unwrap();
    assert_eq!(
        (dialog.role(), dialog.name(), dialog.description()),
        ("dialog", "Rename project", "Everyone will see it.")
    );
}

#[test]
fn it_fades_and_grows_in_then_out_over_a_tenth_of_a_second() {
    let after = |rt: &mut Runtime<App>, hundredths: u32| {
        for _ in 0..hundredths {
            rt.frame(0.01);
        }
        panel(rt)
    };
    let halfway = |look: Option<(f32, f32)>| {
        let (opacity, scale) = look.expect("still on screen");
        assert!(opacity > 0.0 && opacity < 1.0, "opacity {opacity}");
        assert!(scale > 0.95 && scale < 1.0, "scale {scale}");
    };
    let mut rt = start(App::default());
    let (x, y) = rt.find("trigger").unwrap();
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    halfway(after(&mut rt, 5));
    assert_eq!(after(&mut rt, 6), Some((1.0, 1.0)));
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::NONE,
    });
    halfway(after(&mut rt, 5));
    assert_eq!(after(&mut rt, 6), None);
}

#[test]
fn it_leaves_a_margin_in_a_narrow_window() {
    let mut rt = run(App::default(), view, (320.0, 480.0), false);
    click(&mut rt, "trigger");
    let [x, _, w, _] = element(&rt, "rename-dialog").unwrap().rect;
    assert_eq!((x, w), (16.0, 288.0));
}
