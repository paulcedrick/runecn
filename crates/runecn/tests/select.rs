//! Select opened, searched and chosen from with a pointer and a keyboard, with no window.

mod common;

use common::*;
use rune::{Cx, El, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_core::State as Look;
use runecn::theme;
use runecn::ui::dialog::{Dialog, DialogHeader};
use runecn::ui::select::{Select, SelectGroup, SelectItem};

const WINDOW: (f32, f32) = (640.0, 480.0);

struct App {
    open: bool,
    fruit: Option<String>,
    /// How far down the window the trigger is.
    top: f32,
    /// Adds this many items after the others.
    more: usize,
    over_trigger: bool,
    disabled: bool,
    look: Look,
    /// Puts the select in a dialog, which is open.
    dialog: Option<bool>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            open: false,
            fruit: None,
            top: 200.0,
            more: 0,
            over_trigger: true,
            disabled: false,
            look: Look::Rest,
            dialog: None,
        }
    }
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    let k = theme::kit(cx.system_dark());
    let mut layer = Vec::new();
    let mut select_layer = Vec::new();
    let more = (0..s.more).map(|i| SelectItem::new(format!("more-{i}"), format!("Number {i}")));
    let fruit = Select::new("fruit")
        .label("Fruit")
        .placeholder("Select a fruit")
        .value(s.fruit.as_deref())
        .on_value_change(|s: &mut App, value| s.fruit = Some(value.to_owned()))
        .open(s.open)
        .on_open_change(|s: &mut App, open| s.open = open)
        .align_item_with_trigger(s.over_trigger)
        .state(s.look)
        .disabled(s.disabled)
        .group(
            SelectGroup::new()
                .label("Fruits")
                .item(SelectItem::new("apple", "Apple"))
                .item(SelectItem::new("banana", "Banana"))
                .item(SelectItem::new("blueberry", "Blueberry")),
        )
        .separator()
        .group(
            SelectGroup::new()
                .label("Vegetables")
                .item(SelectItem::new("carrot", "Carrot").disabled(true))
                .item(SelectItem::new("leek", "Leek"))
                .items(more),
        )
        .build(&k, &mut select_layer)
        .w(192.0);
    let mut page = col().items_start().pt(s.top).px(20.0);
    if let Some(open) = s.dialog {
        Dialog::new("basket")
            .open(open)
            .on_close(|s: &mut App| s.dialog = Some(false))
            .header(DialogHeader::new("Basket"))
            .content(fruit)
            .build(&k, &mut layer);
    } else {
        page = page.child(fruit);
    }
    layer.extend(select_layer);
    rune_headless::root(page, layer)
}

fn start(app: App) -> Runtime<App> {
    run(app, view, WINDOW, false)
}

fn opened(app: App) -> Runtime<App> {
    let mut rt = start(app);
    click(&mut rt, "fruit-trigger");
    assert!(shown(&rt), "a press opens it");
    rt
}

fn shown(rt: &Runtime<App>) -> bool {
    element(rt, "fruit-content").is_some()
}

/// The highlighted item's value.
fn highlighted(rt: &Runtime<App>) -> Option<String> {
    let lit = rt.elements().into_iter().find(|e| {
        let item = e
            .key
            .as_deref()
            .is_some_and(|k| k.starts_with("fruit-option-"));
        item && e.effective_fill.is_some()
    })?;
    assert_eq!(lit.key, focused(rt), "the highlighted item has focus");
    Some(lit.key?.trim_start_matches("fruit-option-").to_owned())
}

/// Where an element is: its top and bottom.
fn span(rt: &Runtime<App>, key: &str) -> (f32, f32) {
    let [_, y, _, h] = element(rt, key).unwrap_or_else(|| panic!("no {key}")).rect;
    (y, y + h)
}

fn assert_in_window(rt: &Runtime<App>) {
    let (top, bottom) = span(rt, "fruit-content");
    assert!(top >= 0.0 && bottom <= WINDOW.1, "{top} to {bottom}");
}

#[test]
fn a_pointer_opens_it_and_chooses() {
    let mut rt = opened(App::default());
    assert_eq!(highlighted(&rt).as_deref(), Some("apple"));
    let (x, y) = rt.find("fruit-option-banana").unwrap();
    rt.pointer_move(x, y);
    settle(&mut rt);
    assert_eq!(highlighted(&rt).as_deref(), Some("banana"));

    click(&mut rt, "fruit-option-banana");
    assert_eq!(rt.state.fruit.as_deref(), Some("banana"));
    assert!(!shown(&rt), "choosing closes it");
    assert_eq!(focused(&rt).as_deref(), Some("fruit-trigger"));
}

#[test]
fn a_keyboard_opens_it_moves_through_it_and_chooses() {
    for key in [Key::Enter, Key::Text(" ".into()), Key::Down, Key::Up] {
        let mut rt = start(App::default());
        press(&mut rt, Key::Tab);
        press(&mut rt, key.clone());
        assert!(shown(&rt), "{key:?} opens it");
        assert_eq!(highlighted(&rt).as_deref(), Some("apple"));
    }

    let mut rt = start(App::default());
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Down);
    for (key, lands_on) in [
        (Key::Down, "banana"),
        (Key::Down, "blueberry"),
        (Key::Down, "leek"), // past the disabled one
        (Key::Up, "blueberry"),
        (Key::Home, "apple"),
        (Key::End, "leek"),
    ] {
        press(&mut rt, key);
        assert_eq!(highlighted(&rt).as_deref(), Some(lands_on));
    }
    assert_eq!(rt.state.fruit, None, "moving through it chooses nothing");
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.fruit.as_deref(), Some("leek"));
    assert!(!shown(&rt));
    assert_eq!(focused(&rt).as_deref(), Some("fruit-trigger"));
}

#[test]
fn typing_finds_an_item_by_its_label() {
    let mut rt = opened(App::default());
    for c in ["b", "l"] {
        rt.key(KeyEvent {
            key: Key::Text(c.into()),
            mods: Mods::NONE,
        });
        rt.frame(0.05);
    }
    settle(&mut rt);
    assert_eq!(highlighted(&rt).as_deref(), Some("blueberry"));
}

#[test]
fn it_closes_without_choosing_and_gives_focus_back() {
    type Close = fn(&mut Runtime<App>);
    let ways: [(&str, Close); 3] = [
        ("Escape", |rt| press(rt, Key::Escape)),
        ("a press outside", |rt| click_at(rt, (600.0, 460.0))),
        ("a press on the trigger", |rt| {
            click_at(rt, rt.find("fruit-trigger").unwrap())
        }),
    ];
    for (way, close) in ways {
        // Below the trigger, so that the trigger can be pressed.
        let mut rt = opened(App {
            fruit: Some("banana".into()),
            over_trigger: false,
            ..App::default()
        });
        assert_eq!(highlighted(&rt).as_deref(), Some("banana"));
        press(&mut rt, Key::Down);
        close(&mut rt);
        assert!(!shown(&rt), "{way} closes it");
        assert_eq!(rt.state.fruit.as_deref(), Some("banana"), "{way}");
        assert_eq!(focused(&rt).as_deref(), Some("fruit-trigger"), "{way}");
    }
}

#[test]
fn a_press_on_a_label_or_a_disabled_item_does_nothing() {
    let mut rt = opened(App::default());
    for key in ["group1", "fruit-option-carrot"] {
        click(&mut rt, key);
        assert!(shown(&rt), "{key}");
        assert_eq!(focused(&rt).as_deref(), Some("fruit-option-apple"), "{key}");
        assert_eq!(rt.state.fruit, None, "{key}");
    }
}

#[test]
fn a_disabled_select_does_not_open() {
    let mut rt = start(App {
        disabled: true,
        ..App::default()
    });
    click(&mut rt, "fruit-trigger");
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Down);
    assert!(!rt.state.open);
    assert_eq!(focused(&rt), None);
    assert_eq!(element(&rt, "fruit-trigger").unwrap().layer_opacity, 0.5);
}

#[test]
fn live_hover_and_focus_look_like_the_states_the_gallery_shows() {
    let dark = |look| {
        let app = App {
            look,
            ..App::default()
        };
        run(app, view, WINDOW, true)
    };
    let mut rt = dark(Look::Rest);
    let fill = |rt: &Runtime<App>| element(rt, "fruit-trigger").unwrap().effective_fill;
    let rest = fill(&rt);
    let (x, y) = rt.find("fruit-trigger").unwrap();
    rt.pointer_move(x, y);
    settle(&mut rt);
    assert_ne!(fill(&rt), rest);
    assert_eq!(fill(&rt), fill(&dark(Look::Hover)));

    let mut rt = dark(Look::Rest);
    press(&mut rt, Key::Tab);
    assert_eq!(borders(&rt), borders(&dark(Look::Focus)));
}

#[test]
fn it_opens_with_the_chosen_item_over_the_trigger() {
    // The last is in a list that has to be scrolled for it to get there.
    for (fruit, more) in [
        (None, 0),
        (Some("blueberry"), 0),
        (Some("leek"), 0),
        (Some("more-20"), 40),
    ] {
        let rt = opened(App {
            fruit: fruit.map(str::to_owned),
            more,
            ..App::default()
        });
        let item = span(&rt, &format!("fruit-option-{}", fruit.unwrap_or("apple")));
        let trigger = span(&rt, "fruit-trigger");
        assert_eq!(item.0 + item.1, trigger.0 + trigger.1, "{fruit:?}");
        assert_eq!(highlighted(&rt).as_deref(), fruit.or(Some("apple")));
    }
}

#[test]
fn it_stays_in_the_window_near_an_edge() {
    let at = |top| App {
        top,
        ..App::default()
    };
    let rt = opened(at(4.0));
    assert_in_window(&rt);
    assert_eq!(
        span(&rt, "fruit-content").0,
        span(&rt, "fruit-trigger").1 + 4.0
    );

    let rt = opened(at(444.0));
    assert_in_window(&rt);
    assert_eq!(
        span(&rt, "fruit-content").1,
        span(&rt, "fruit-trigger").0 - 4.0
    );
}

#[test]
fn a_list_too_long_for_the_window_scrolls_to_every_item() {
    for top in [4.0, 200.0, 444.0] {
        for (fruit, over_trigger) in [
            ("apple", true),
            ("more-20", true),
            ("more-39", true),
            ("more-20", false),
        ] {
            let mut rt = opened(App {
                top,
                over_trigger,
                more: 40,
                fruit: Some(fruit.into()),
                ..App::default()
            });
            let case = format!("{fruit} from {top}");
            assert_in_window(&rt);
            let list = span(&rt, "fruit-content");
            assert!(list.1 - list.0 >= 100.0, "{case}: room for a few, {list:?}");
            let in_view = |rt: &Runtime<App>, value: &str| {
                let item = span(rt, &format!("fruit-option-{value}"));
                item.0 >= list.0 && item.1 <= list.1
            };
            assert!(in_view(&rt, fruit), "{case}");
            press(&mut rt, Key::End);
            assert!(in_view(&rt, "more-39"), "{case}, End");
            press(&mut rt, Key::Home);
            assert!(in_view(&rt, "apple"), "{case}, Home");
            assert_eq!(
                span(&rt, "items").0,
                list.0,
                "{case}, the label above it shows"
            );
        }
    }
}

#[test]
fn resting_on_a_scroll_button_scrolls_until_the_pointer_leaves() {
    let mut rt = opened(App {
        more: 40,
        ..App::default()
    });
    let top = |rt: &Runtime<App>| span(rt, "fruit-option-banana").0;
    let first = top(&rt);
    let (_, bottom) = span(&rt, "fruit-content");
    rt.pointer_move(100.0, bottom - 10.0);
    for _ in 0..12 {
        rt.frame(1.0 / 60.0);
    }
    let moved = top(&rt);
    assert!(moved < first - 28.0, "down, {first} to {moved}");

    rt.pointer_move(600.0, 20.0);
    rt.frame(1.0 / 60.0);
    let stopped = top(&rt);
    settle(&mut rt);
    assert_eq!(top(&rt), stopped);

    let (list_top, _) = span(&rt, "fruit-content");
    rt.pointer_move(100.0, list_top + 10.0);
    settle(&mut rt);
    assert_eq!(top(&rt), first, "and back up");
}

#[test]
fn the_scroll_buttons_get_out_of_the_way_at_either_end() {
    let mut rt = opened(App {
        more: 40,
        ..App::default()
    });
    for (key, other_way, value) in [
        (Key::End, Key::Up, "more-39"),
        (Key::Home, Key::Down, "apple"),
    ] {
        rt.pointer_move(600.0, 20.0);
        press(&mut rt, key);
        press(&mut rt, other_way);
        let (top, bottom) = span(&rt, &format!("fruit-option-{value}"));
        let near_the_edge = if value == "apple" {
            top + 1.0
        } else {
            bottom - 1.0
        };
        rt.pointer_move(100.0, near_the_edge);
        settle(&mut rt);
        assert_eq!(highlighted(&rt).as_deref(), Some(value));
    }
}

#[test]
fn it_grows_in_and_out_when_it_opens_beside_the_trigger() {
    let mut rt = start(App {
        over_trigger: false,
        ..App::default()
    });
    let look = |rt: &Runtime<App>| element(rt, "fruit-content").map(|e| (e.opacity, e.scale));
    let partway = |rt: &Runtime<App>| {
        let (opacity, scale) = look(rt).expect("on screen partway through");
        opacity > 0.0 && opacity < 1.0 && scale > 0.95 && scale < 1.0
    };
    let (x, y) = rt.find("fruit-trigger").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
    assert!(partway(&rt), "{:?}", look(&rt));
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(look(&rt), Some((1.0, 1.0)));

    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::NONE,
    });
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
    assert!(partway(&rt), "{:?}", look(&rt));
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
    assert_eq!(look(&rt), None);
}

#[test]
fn screen_readers_hear_what_it_is_and_which_item_is_chosen() {
    let mut rt = start(App {
        fruit: Some("banana".into()),
        ..App::default()
    });
    let trigger = spoken(&mut rt, "fruit-trigger").unwrap();
    assert_eq!((trigger.role(), trigger.name()), ("combo-box", "Fruit"));
    assert_eq!(trigger.value(), "Banana");
    assert_eq!(trigger.opens(), "listbox");
    assert!(trigger.is("collapsed"));

    click(&mut rt, "fruit-trigger");
    assert!(spoken(&mut rt, "fruit-trigger").unwrap().is("expanded"));
    let list = spoken(&mut rt, "fruit-content").unwrap();
    assert_eq!((list.role(), list.name()), ("list-box", "Fruit"));
    let banana = spoken(&mut rt, "fruit-option-banana").unwrap();
    assert_eq!(
        (banana.role(), banana.name()),
        ("list-box-option", "Banana")
    );
    assert!(banana.is("selected"));
    assert!(
        !spoken(&mut rt, "fruit-option-apple")
            .unwrap()
            .is("selected")
    );
    assert!(
        spoken(&mut rt, "fruit-option-carrot")
            .unwrap()
            .is("disabled")
    );
}

#[test]
fn it_works_inside_a_dialog() {
    let mut rt = opened(App {
        dialog: Some(true),
        ..App::default()
    });
    press(&mut rt, Key::Escape);
    assert!(!shown(&rt));
    assert_eq!(rt.state.dialog, Some(true), "Escape closes only the list");
    assert_eq!(focused(&rt).as_deref(), Some("fruit-trigger"));

    press(&mut rt, Key::Down);
    click(&mut rt, "fruit-option-blueberry");
    assert_eq!(rt.state.fruit.as_deref(), Some("blueberry"));
    assert_eq!(rt.state.dialog, Some(true));
    assert_eq!(focused(&rt).as_deref(), Some("fruit-trigger"));
}

#[test]
fn it_appears_at_once_over_the_trigger_and_goes_at_once() {
    let mut rt = start(App::default());
    let (x, y) = rt.find("fruit-trigger").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
    for part in ["fruit-content", "fruit-option-apple"] {
        assert_eq!(element(&rt, part).unwrap().opacity, 1.0, "{part}");
    }
    rt.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::NONE,
    });
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
    assert!(!shown(&rt));
}
