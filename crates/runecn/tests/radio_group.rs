//! Radio Group chosen from with a pointer and a keyboard, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, Runtime, col, row, text};
use rune_kit_core::State;
use runecn::theme;
use runecn::ui::button::Button;
use runecn::ui::label::Label;
use runecn::ui::radio_group::RadioGroup;

#[derive(Default)]
struct App {
    plan: Option<String>,
    dark: bool,
    /// Forces this look on the first item.
    look: Option<State>,
    invalid: bool,
    disabled: bool,
}

/// `team` is disabled.
const PLANS: [&str; 4] = ["free", "pro", "team", "max"];

fn view(s: &App, _: &mut Cx<App>) -> El {
    let k = theme::kit(s.dark);
    let plan = RadioGroup::new(s.plan.as_deref())
        .on_value_change(|s: &mut App, plan| s.plan = Some(plan.to_owned()))
        .invalid(s.invalid)
        .disabled(s.disabled);
    let items = PLANS.map(|value| {
        let label = format!("{value}-label");
        let mut item = plan
            .item(value)
            .labelled_by(&label)
            .description("Billed monthly.")
            .disabled(value == "team");
        if let Some(look) = s.look.filter(|_| value == "free") {
            item = item.state(look);
        }
        // As far from the group as a real layout puts an item.
        row()
            .gap(8.0)
            .items_center()
            .child(row().child(item.build(&k).key(value)))
            .child(Label::new(value).toggles(value).build(&k).key(label))
    });
    col()
        .padding(40.0)
        .gap(8.0)
        .child(text("Plan").key("plan-label"))
        .child(
            plan.labelled_by("plan-label")
                .description("Change it any time.")
                .children(items)
                .build(&k)
                .key("plan"),
        )
        .child(Button::new("Next").build(&k).key("next"))
}

fn start(app: App) -> Runtime<App> {
    let dark = app.dark;
    run(app, view, (320.0, 320.0), dark)
}

#[test]
fn pressing_an_item_or_its_label_chooses_it() {
    let mut rt = start(App::default());
    click(&mut rt, "pro");
    assert_eq!(rt.state.plan.as_deref(), Some("pro"));
    click(&mut rt, "free-label");
    assert_eq!(rt.state.plan.as_deref(), Some("free"));
    // shadcn's circle takes presses 12 points to each side and 8 above and below.
    let [x, y, _, h] = element(&rt, "max").unwrap().rect;
    click_at(&mut rt, (x - 11.0, y + h + 7.0));
    assert_eq!(rt.state.plan.as_deref(), Some("max"));
    click(&mut rt, "team");
    click(&mut rt, "team-label");
    assert_eq!(rt.state.plan.as_deref(), Some("max"), "team is disabled");
    click(&mut rt, "free");
    press(&mut rt, Key::Down);
    assert_eq!(
        rt.state.plan.as_deref(),
        Some("pro"),
        "arrows go on from it"
    );
}

#[test]
fn it_is_one_tab_stop_and_arrows_choose_past_disabled_items_and_around_the_end() {
    let mut rt = start(App {
        plan: Some("pro".into()),
        ..App::default()
    });
    press(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("pro"), "the chosen one");
    let mut chosen = Vec::new();
    for key in [Key::Down, Key::Down, Key::Up, Key::Left, Key::Right] {
        press(&mut rt, key);
        assert_eq!(focused(&rt), rt.state.plan);
        chosen.push(rt.state.plan.clone().unwrap());
    }
    assert_eq!(chosen, ["max", "free", "max", "pro", "max"]);
    press(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("next"));
    press_with(&mut rt, Key::Tab, SHIFT);
    assert_eq!(focused(&rt).as_deref(), Some("max"));
}

#[test]
fn with_nothing_chosen_tab_lands_on_the_first_item_and_space_chooses_it() {
    let mut rt = start(App::default());
    press(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("free"));
    assert_eq!(rt.state.plan, None, "Tab alone chooses nothing");
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(rt.state.plan.as_deref(), Some("free"));
}

#[test]
fn keyboard_focus_paints_the_focus_look_the_gallery_shows() {
    for (dark, chosen, invalid) in [
        (false, false, false),
        (true, false, false),
        (false, true, false),
        (true, true, false),
        (false, false, true),
        (true, true, true),
    ] {
        let app = || App {
            dark,
            plan: chosen.then(|| "free".into()),
            invalid,
            ..App::default()
        };
        let case = format!("dark: {dark}, chosen: {chosen}, invalid: {invalid}");
        let rest = borders(&start(app()));
        let forced = borders(&start(App {
            look: Some(State::Focus),
            ..app()
        }));
        // An invalid item keeps its red look when focused, as shadcn's does.
        assert_eq!(forced == rest, invalid, "{case}");
        let mut tabbed = start(app());
        press(&mut tabbed, Key::Tab);
        assert_eq!(borders(&tabbed), forced, "{case}");
    }
}

#[test]
fn a_disabled_group_takes_no_focus_or_presses_and_its_items_look_faded() {
    let mut rt = start(App {
        disabled: true,
        ..App::default()
    });
    click(&mut rt, "pro");
    click(&mut rt, "pro-label");
    assert_eq!(rt.state.plan, None);
    press(&mut rt, Key::Tab);
    assert_eq!(focused(&rt).as_deref(), Some("next"));
    for plan in PLANS {
        assert_eq!(element(&rt, plan).unwrap().layer_opacity, 0.5);
        assert!(spoken(&mut rt, plan).unwrap().is("disabled"));
    }
}

#[test]
fn screen_readers_hear_the_group_and_each_item() {
    let mut rt = start(App {
        plan: Some("pro".into()),
        invalid: true,
        ..App::default()
    });
    let group = spoken(&mut rt, "plan").unwrap();
    assert_eq!(group.role(), "radio-group");
    assert_eq!(group.name(), "Plan");
    assert_eq!(group.description(), "Change it any time.");
    assert!(group.is("invalid"));
    for (key, checked) in [("free", false), ("pro", true)] {
        let item = spoken(&mut rt, key).unwrap();
        assert_eq!(item.role(), "radio-button");
        assert_eq!(item.name(), key);
        assert_eq!(item.description(), "Billed monthly.");
        assert_eq!(
            ["checked", "unchecked"].map(|s| item.is(s)),
            [checked, !checked]
        );
    }
}
