//! One page per component, and the theme's. `reference/<name>.html` is laid out like each, so the
//! two can be compared.

use rune::{Color, El, Shadow, TextEdit, TextStyle, col, el, row, text};
use rune_kit_core::{Kit, State as Look};
use runecn::theme::{self, MEDIUM, SEMIBOLD, Tokens, shadow, weight};
use runecn::ui::alert::{Alert, AlertVariant};
use runecn::ui::aspect_ratio::AspectRatio;
use runecn::ui::avatar::{Avatar, AvatarBadge, AvatarGroup, AvatarSize};
use runecn::ui::badge::{Badge, BadgeVariant};
use runecn::ui::button::{Button, ButtonSize, ButtonVariant};
use runecn::ui::card::{Card, CardHeader, CardSize};
use runecn::ui::dialog::{Dialog, DialogFooter, DialogHeader};
use runecn::ui::empty::Empty;
use runecn::ui::input::Input;
use runecn::ui::kbd::{Kbd, KbdGroup};
use runecn::ui::label::Label;
use runecn::ui::select::{Select, SelectGroup, SelectItem, SelectSize};
use runecn::ui::separator::Separator;
use runecn::ui::skeleton::Skeleton;
use runecn::ui::spinner::Spinner;

use crate::layout::{caption, captioned, section};
use crate::{State, form_pages, icons};

pub struct Page {
    pub name: &'static str,
    pub title: &'static str,
    /// The last argument takes what floats above the page.
    pub view: fn(&State, &Kit, &mut Vec<El>) -> El,
}

macro_rules! pages {
    ($($name:literal, $title:literal, $view:path;)*) => {
        pub const PAGES: &[Page] = &[$(Page { name: $name, title: $title, view: $view }),*];
        pub const SCENES: &[(&str, fn(&mut State))] = &[$(
            (concat!($name, "-light"), |s| s.show($name, false)),
            (concat!($name, "-dark"), |s| s.show($name, true)),
        )*];
    };
}

pages! {
    "theme", "Theme", theme;
    "button", "Button", button;
    "badge", "Badge", badge;
    "separator", "Separator", separator;
    "label", "Label", label;
    "kbd", "Kbd", kbd;
    "card", "Card", card;
    "alert", "Alert", alert;
    "skeleton", "Skeleton", skeleton;
    "spinner", "Spinner", spinner;
    "avatar", "Avatar", avatar;
    "aspect-ratio", "Aspect Ratio", aspect_ratio;
    "empty", "Empty", empty;
    "input", "Input", input;
    "dialog", "Dialog", dialog;
    "select", "Select", select;
    "select-scroll", "Select, scrolling", select_scroll;
    "textarea", "Textarea", form_pages::textarea;
    "checkbox", "Checkbox", form_pages::checkbox;
    "switch", "Switch", form_pages::switch;
    "radio-group", "Radio Group", form_pages::radio_group;
    "toggle", "Toggle", form_pages::toggle;
    "toggle-group", "Toggle Group", form_pages::toggle_group;
    "slider", "Slider", form_pages::slider;
    "progress", "Progress", form_pages::progress;
    "button-group", "Button Group", form_pages::button_group;
    "input-group", "Input Group", form_pages::input_group;
    "field", "Field", form_pages::field;
    "form", "A complete form", form_pages::form;
}

const VARIANTS: [(&str, ButtonVariant); 6] = [
    ("Default", ButtonVariant::Default),
    ("Outline", ButtonVariant::Outline),
    ("Secondary", ButtonVariant::Secondary),
    ("Ghost", ButtonVariant::Ghost),
    ("Destructive", ButtonVariant::Destructive),
    ("Link", ButtonVariant::Link),
];

const SIZES: [(&str, ButtonSize); 4] = [
    ("xs", ButtonSize::Xs),
    ("sm", ButtonSize::Sm),
    ("default", ButtonSize::Default),
    ("lg", ButtonSize::Lg),
];

const STATES: [(&str, Look); 5] = [
    ("rest", Look::Rest),
    ("hover", Look::Hover),
    ("pressed", Look::Pressed),
    ("focus", Look::Focus),
    ("disabled", Look::Disabled),
];

pub fn button(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let states = col().gap(16.0).children(STATES.map(|(name, look)| {
        row()
            .gap(16.0)
            .items_center()
            .child(el().w(64.0).child(caption(name, k)))
            .children(VARIANTS.map(|(label, v)| Button::new(label).variant(v).state(look).build(k)))
    }));
    let sizes = col().gap(16.0).children(SIZES.map(|(name, size)| {
        let b = |label: &str| {
            Button::new(label)
                .variant(ButtonVariant::Outline)
                .size(size)
        };
        row()
            .gap(16.0)
            .items_center()
            .child(el().w(64.0).child(caption(name, k)))
            .child(Button::new("Button").size(size).build(k))
            .child(b("Button").build(k))
            .child(b("New branch").icon_start(&icons::GIT_BRANCH).build(k))
            .child(b("Continue").icon_end(&icons::ARROW_RIGHT).build(k))
            .child(
                Button::icon(&icons::ARROW_UP, "Submit")
                    .variant(ButtonVariant::Outline)
                    .size(size)
                    .build(k),
            )
    }));
    let live = row()
        .gap(16.0)
        .items_center()
        .child(
            Button::new("Press me")
                .on_press(|s: &mut State| s.presses += 1)
                .build(k)
                .key("press-me"),
        )
        .child(caption(&format!("Presses: {}", s.presses), k));
    col()
        .gap(32.0)
        .child(section("States", states, k))
        .child(section("Sizes", sizes, k))
        .child(section("Live", live, k))
}

fn badge(_: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let variants = [
        ("Default", BadgeVariant::Default),
        ("Secondary", BadgeVariant::Secondary),
        ("Destructive", BadgeVariant::Destructive),
        ("Outline", BadgeVariant::Outline),
        ("Ghost", BadgeVariant::Ghost),
        ("Link", BadgeVariant::Link),
    ];
    let looks = [("rest", Look::Rest), ("hover", Look::Hover)].map(|(name, look)| {
        let badges = variants.map(|(label, v)| Badge::new(label).variant(v).state(look).build(k));
        captioned(name, badges, k)
    });
    let icons = row().gap(8.0).children([
        Badge::new("Verified")
            .variant(BadgeVariant::Secondary)
            .icon_start(&icons::BADGE_CHECK)
            .build(k),
        Badge::new("Bookmark")
            .variant(BadgeVariant::Outline)
            .icon_end(&icons::BOOKMARK)
            .build(k),
        Badge::new("Failed")
            .variant(BadgeVariant::Destructive)
            .icon_start(&icons::CIRCLE_ALERT)
            .build(k),
    ]);
    col()
        .gap(32.0)
        .child(section("Variants", col().gap(16.0).children(looks), k))
        .child(section("With an icon", icons, k))
}

fn separator(_: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let t = k.ext::<Tokens>();
    let line = |s: &str| text(s).font(theme::TEXT_SM).color(t.foreground);
    let horizontal = col()
        .w(384.0)
        .gap(16.0)
        .child(line("The theme and Button came first."))
        .child(Separator::horizontal().build(k))
        .child(line("The simple components build on them."));
    let vertical = row()
        .h(20.0)
        .items_center()
        .gap(16.0)
        .child(line("Blog"))
        .child(Separator::vertical().build(k))
        .child(line("Docs"))
        .child(Separator::vertical().build(k))
        .child(line("Source"));
    col()
        .gap(32.0)
        .child(section("Horizontal", horizontal, k))
        .child(section("Vertical", vertical, k))
}

fn label(_: &State, k: &Kit, _: &mut Vec<El>) -> El {
    col()
        .gap(32.0)
        .child(section("Label", Label::new("Email address").build(k), k))
        .child(section(
            "Disabled",
            Label::new("Email address").disabled(true).build(k),
            k,
        ))
}

fn kbd(_: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let keys = row().gap(16.0).children([
        Kbd::new("K").build(k),
        Kbd::new("Esc").build(k),
        Kbd::new("Ctrl + B").build(k),
        Kbd::icon(&icons::ARROW_UP, "Up").build(k),
    ]);
    let group = KbdGroup::new([Kbd::new("Ctrl"), Kbd::new("Shift"), Kbd::new("P")]).build(k);
    col()
        .gap(32.0)
        .child(section("Keys", keys, k))
        .child(section("Group", group, k))
}

fn card(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let t = k.ext::<Tokens>();
    let body = |s: &str| text(s).font(theme::TEXT_SM).color(t.card_foreground).wrap();
    let plan = Card::new()
        .header(
            CardHeader::new("Plan")
                .description("You are on the free plan.")
                .action(
                    Button::new("Compare")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .build(k),
                ),
        )
        .content(body("3 of 5 projects used this month."))
        .footer(Button::new("Upgrade").build(k));
    let reports = Card::new()
        .size(CardSize::Sm)
        .header(
            CardHeader::new("Scheduled reports")
                .description("Weekly snapshots. No more manual exports."),
        )
        .content(body("Send them to a channel or to a teammate."))
        .footer(
            Button::new("Set up")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .build(k),
        );
    let cover = AspectRatio::new(16.0 / 9.0)
        .child(el().pixels(s.images().cover.pixels()))
        .build();
    let meetup = Card::new()
        .image(cover)
        .header(
            CardHeader::new("Design systems meetup")
                .description("A practical talk on component APIs."),
        )
        .footer(Button::new("View event").build(k));
    let side_by_side = row()
        .gap(16.0)
        .items_start()
        .child(plan.build(k).w(312.0))
        .child(reports.build(k).w(312.0));
    col()
        .gap(32.0)
        .child(section("Sizes", side_by_side, k))
        .child(section("With an image", meetup.build(k).w(312.0), k))
}

fn alert(_: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let alerts = [
        Alert::new()
            .icon(&icons::CIRCLE_CHECK)
            .title("Payment successful")
            .description("A receipt has been sent to your email address."),
        Alert::new()
            .variant(AlertVariant::Destructive)
            .icon(&icons::CIRCLE_ALERT)
            .title("Payment failed")
            .description(
                "Your payment could not be processed. Please check your payment method and try again.",
            ),
        Alert::new()
            .title("Dark mode is now available")
            .description("Enable it under your profile settings to get started.")
            .action(Button::new("Enable").size(ButtonSize::Xs).build(k)),
        Alert::new()
            .icon(&icons::CIRCLE_CHECK)
            .title("Your changes have been saved."),
        Alert::new().description("This one has only a description."),
    ];
    let alerts = col()
        .w(448.0)
        .gap(16.0)
        .children(alerts.map(|a| a.build(k)));
    section("Alerts", alerts, k)
}

fn skeleton(_: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let bar = |w: f32| Skeleton::new().build(k).size(w, 16.0);
    let person = row()
        .gap(16.0)
        .items_center()
        .child(Skeleton::new().build(k).size(48.0, 48.0).radius(24.0))
        .child(col().gap(8.0).child(bar(250.0)).child(bar(200.0)));
    let card = Card::new()
        .content(col().gap(8.0).child(bar(192.0)).child(bar(144.0)))
        .content(Skeleton::new().build(k).h(160.0))
        .build(k)
        .w(320.0);
    col()
        .gap(32.0)
        .child(section("A person", person, k))
        .child(section("A card", card, k))
}

fn spinner(_: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let sizes = row()
        .gap(24.0)
        .items_center()
        .children([12.0, 16.0, 24.0, 32.0].map(|size| Spinner::new().size(size).build(k)));
    section("Sizes", sizes, k)
}

fn avatar(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let sizes = [AvatarSize::Sm, AvatarSize::Default, AvatarSize::Lg];
    let faces = &s.images().faces;
    let people = || {
        ["AL", "GH", "KJ"]
            .into_iter()
            .zip(faces)
            .map(|(name, face)| Avatar::new(name).image(face, name))
    };
    let row_of = |make: &dyn Fn(AvatarSize) -> Avatar| {
        row()
            .gap(8.0)
            .items_center()
            .children(sizes.map(|size| make(size).size(size).build(k)))
    };
    let pair = |a: El, b: El| row().gap(48.0).items_center().child(a).child(b);
    let face = |_| Avatar::new("AL").image(&faces[0], "AL");
    let plus = || AvatarBadge::new().icon(&icons::PLUS);
    let check = || AvatarBadge::new().icon(&icons::CHECK);
    let groups = |make: &dyn Fn(AvatarGroup) -> AvatarGroup| {
        row()
            .gap(32.0)
            .items_center()
            .children(sizes.map(|size| make(AvatarGroup::new(people())).size(size).build(k)))
    };
    col()
        .gap(32.0)
        .child(section(
            "Picture and fallback",
            pair(row_of(&face), row_of(&|_| Avatar::new("AL"))),
            k,
        ))
        .child(section(
            "Badge",
            pair(
                row_of(&|size| face(size).badge(AvatarBadge::new())),
                row_of(&|_| Avatar::new("AL").badge(AvatarBadge::new())),
            ),
            k,
        ))
        .child(section(
            "Badge with an icon",
            pair(
                row_of(&|size| face(size).badge(plus())),
                row_of(&|_| Avatar::new("AL").badge(check())),
            ),
            k,
        ))
        .child(section("Group", groups(&|g| g), k))
        .child(section("Group with a count", groups(&|g| g.count("+3")), k))
        .child(section(
            "Group with an icon",
            groups(&|g| g.count_icon(&icons::PLUS, "Add someone")),
            k,
        ))
}

fn aspect_ratio(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let t = k.ext::<Tokens>();
    let picture = |ratio: f32, width: f32| {
        let cover = el()
            .radius(t.radius_lg())
            .pixels_fit(s.images().cover.pixels(), rune::SurfaceFit::Fill);
        AspectRatio::new(ratio).child(cover).build().w(width)
    };
    let row = row()
        .gap(16.0)
        .items_start()
        .child(picture(16.0 / 9.0, 320.0))
        .child(picture(1.0, 160.0))
        .child(picture(9.0 / 16.0, 96.0));
    section("16:9, 1:1 and 9:16", row, k)
}

fn empty(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let projects = Empty::new("No projects yet")
        .icon(&icons::FOLDER_CODE)
        .description(
            "You haven't created any projects yet. Get started by creating your first project.",
        )
        .content(
            row()
                .gap(8.0)
                .child(Button::new("Create project").build(k))
                .child(
                    Button::new("Import project")
                        .variant(ButtonVariant::Outline)
                        .build(k),
                ),
        );
    let offline = Empty::new("User offline")
        .media(
            Avatar::new("AL")
                .image(&s.images().faces[0], "AL")
                .size(AvatarSize::Lg)
                .build(k),
        )
        .description("Leave a message to notify them, or try again later.")
        .content(Button::new("Leave message").size(ButtonSize::Sm).build(k))
        .outline();
    col()
        .gap(32.0)
        .child(section("With an icon", projects.build(k), k))
        .child(section("Outlined, with an avatar", offline.build(k), k))
}

fn input(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let looks = [
        ("rest", Look::Rest, false),
        ("focus", Look::Focus, false),
        ("disabled", Look::Disabled, false),
        ("invalid", Look::Rest, true),
    ];
    let states = looks.map(|(name, look, invalid)| {
        let fields = ["", "ada@example.com"].map(|value| {
            Input::new(&TextEdit::new(value))
                .placeholder("you@example.com")
                .label("Email")
                .state(look)
                .invalid(invalid)
                .build(k)
                .w(240.0)
        });
        captioned(name, fields, k)
    });
    let named = col()
        .w(320.0)
        .gap(8.0)
        .child(Label::new("Project name").build(k).key("project-label"))
        .child(
            Input::new(&s.project)
                .placeholder("Type one and press Enter")
                .labelled_by("project-label")
                .on_edit(|s: &mut State| &mut s.project)
                .on_submit(|s: &mut State, _| s.submitted = s.project.text.clone())
                .build(k)
                .key("project"),
        )
        .child(caption(&format!("Submitted: {}", s.submitted), k));
    col()
        .gap(32.0)
        .child(section("States", col().gap(16.0).children(states), k))
        .child(section("Live", named, k))
}

fn dialog(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let t = k.ext::<Tokens>();
    let trigger = |name: &'static str, label: &str| {
        let button = Button::new(label)
            .variant(ButtonVariant::Outline)
            .on_press(move |s: &mut State| s.dialog = Some(name))
            .build(k)
            .key(name);
        Dialog::trigger(button, s.dialog == Some(name))
    };
    let close = |s: &mut State| s.dialog = None;
    let new = |name: &'static str| {
        Dialog::new(format!("{name}-panel"))
            .open(s.dialog == Some(name))
            .on_close(close)
    };
    let body = |s: &str| text(s).font(theme::TEXT_SM).color(t.popover_foreground);

    let name = Input::new(&s.name)
        .labelled_by("name-label")
        .on_edit(|s: &mut State| &mut s.name)
        .build(k);
    let username = Input::new(&s.username)
        .labelled_by("username-label")
        .on_edit(|s: &mut State| &mut s.username)
        .build(k);
    let field = |key: &str, label: &str, input: El| {
        col()
            .gap(12.0)
            .child(Label::new(label).build(k).key(format!("{key}-label")))
            .child(input.key(key))
    };
    new("edit-profile")
        .header(
            DialogHeader::new("Edit profile")
                .description("Make changes to your profile here. Click save when you're done."),
        )
        .content(field("name", "Name", name))
        .content(field("username", "Username", username))
        .footer(
            DialogFooter::new()
                .child(
                    Button::new("Cancel")
                        .variant(ButtonVariant::Outline)
                        .on_press(close)
                        .build(k),
                )
                .child(Button::new("Save changes").on_press(close).build(k)),
        )
        .build(k, layer);
    new("close-in-footer")
        .header(
            DialogHeader::new("No cross in the corner")
                .description("The footer has the close button instead."),
        )
        .show_close_button(false)
        .content(body("Escape and a press outside close it too."))
        .footer(DialogFooter::new().show_close_button(true))
        .build(k, layer);
    new("no-footer")
        .header(DialogHeader::new("Only a header"))
        .content(body("A footer is optional.").wrap())
        .build(k, layer);

    let triggers = row()
        .gap(16.0)
        .child(trigger("edit-profile", "Edit profile"))
        .child(trigger("close-in-footer", "Close in the footer"))
        .child(trigger("no-footer", "No footer"));
    section("Open one", triggers, k)
}

pub fn theme(_: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let t = k.ext::<Tokens>();
    let colors: [(&str, Color); 19] = [
        ("background", t.background),
        ("foreground", t.foreground),
        ("card", t.card),
        ("card-foreground", t.card_foreground),
        ("popover", t.popover),
        ("popover-foreground", t.popover_foreground),
        ("primary", t.primary),
        ("primary-foreground", t.primary_foreground),
        ("secondary", t.secondary),
        ("secondary-foreground", t.secondary_foreground),
        ("muted", t.muted),
        ("muted-foreground", t.muted_foreground),
        ("accent", t.accent),
        ("accent-foreground", t.accent_foreground),
        ("destructive", t.destructive),
        ("border", t.border),
        ("input", t.input),
        ("ring", t.ring),
        ("ring/50", theme::fade(t.ring, 0.5)),
    ];
    let swatch = |(name, c): (&str, Color)| {
        col()
            .w(144.0)
            .gap(6.0)
            .child(
                el().w_full()
                    .h(40.0)
                    .radius(t.radius_md())
                    .fill(c)
                    .border(1.0, t.border),
            )
            .child(caption(name, k))
    };
    let tile = |name: &str, radius: f32, layers: &[Shadow]| {
        let square = el()
            .size(64.0, 64.0)
            .radius(radius)
            .fill(t.card)
            .border(1.0, t.border);
        let square = layers.iter().fold(square, |e, layer| e.box_shadow(*layer));
        col()
            .gap(6.0)
            .items_center()
            .child(square)
            .child(caption(name, k))
    };
    let radii = [
        ("sm", t.radius_sm()),
        ("md", t.radius_md()),
        ("lg", t.radius_lg()),
        ("xl", t.radius_xl()),
    ];
    let shadows = [
        ("xs", shadow::XS),
        ("sm", shadow::SM),
        ("md", shadow::MD),
        ("lg", shadow::LG),
    ];
    let types: [(&str, TextStyle); 5] = [
        ("text-xs", theme::TEXT_XS),
        ("text-sm", theme::TEXT_SM),
        ("text-base", theme::TEXT_BASE),
        ("text-lg", theme::TEXT_LG),
        ("text-xl", theme::TEXT_XL),
    ];

    let colors = row().flex_wrap().gap(16.0).children(colors.map(swatch));
    let radii = row()
        .gap(24.0)
        .children(radii.map(|(name, r)| tile(name, r, &[])));
    let shadows = row()
        .gap(24.0)
        .children(shadows.map(|(name, layers)| tile(name, t.radius_lg(), layers)));
    let types = col().gap(8.0).children(types.map(|(name, style)| {
        row()
            .gap(16.0)
            .items_center()
            .child(el().w(64.0).child(caption(name, k)))
            .children([theme::NORMAL, MEDIUM, SEMIBOLD].map(|w| {
                text("The quick brown fox")
                    .font(weight(style, w))
                    .color(t.foreground)
            }))
    }));
    col()
        .gap(32.0)
        .child(section("Colours", colors, k))
        .child(section("Radius", radii, k))
        .child(section("Shadow", shadows, k))
        .child(section("Type", types, k))
}

fn items(items: &[(&str, &str)]) -> SelectGroup {
    let items = items
        .iter()
        .map(|(value, label)| SelectItem::new(*value, *label));
    SelectGroup::new().items(items)
}

fn select(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let mut states = col().gap(16.0);
    for (name, look) in [
        ("Rest", Look::Rest),
        ("Hover", Look::Hover),
        ("Focus", Look::Focus),
        ("Disabled", Look::Disabled),
        ("Invalid", Look::Rest),
    ] {
        let mut cell = |part: &str, value, size| {
            Select::new(format!("{name}-{part}"))
                .label("Fruit")
                .placeholder("Select a fruit")
                .value(value)
                .group(items(&[("apple", "Apple")]))
                .size(size)
                .invalid(name == "Invalid")
                .state(look)
                .build(k, layer)
                .w(144.0)
        };
        let cells = [
            cell("empty", None, SelectSize::Default),
            cell("chosen", Some("apple"), SelectSize::Default),
            cell("small", Some("apple"), SelectSize::Sm),
        ];
        states = states.child(captioned(name, cells, k));
    }

    let fruit = Select::new("fruit")
        .label("Fruit")
        .placeholder("Select a fruit")
        .value(s.fruit.as_deref())
        .on_value_change(|s: &mut State, value| s.fruit = Some(value.to_owned()))
        .open(s.select == Some("fruit"))
        .on_open_change(|s: &mut State, open| s.select = open.then_some("fruit"))
        .group(
            items(&[
                ("apple", "Apple"),
                ("banana", "Banana"),
                ("blueberry", "Blueberry"),
            ])
            .label("Fruits")
            .item(SelectItem::new("grapes", "Grapes").disabled(true)),
        )
        .separator()
        .group(items(&[("carrot", "Carrot"), ("leek", "Leek")]).label("Vegetables"))
        .build(k, layer);
    col()
        .gap(32.0)
        .child(section("States", states, k))
        .child(section("Open it", row().pt(64.0).child(fruit.w(192.0)), k))
}

const TIMEZONES: [(&str, &[(&str, &str)]); 5] = [
    (
        "North America",
        &[
            ("est", "Eastern Standard Time"),
            ("cst", "Central Standard Time"),
            ("mst", "Mountain Standard Time"),
            ("pst", "Pacific Standard Time"),
            ("akst", "Alaska Standard Time"),
            ("hst", "Hawaii Standard Time"),
        ],
    ),
    (
        "Europe & Africa",
        &[
            ("gmt", "Greenwich Mean Time"),
            ("cet", "Central European Time"),
            ("eet", "Eastern European Time"),
            ("west", "Western European Summer Time"),
            ("cat", "Central Africa Time"),
            ("eat", "East Africa Time"),
        ],
    ),
    (
        "Asia",
        &[
            ("msk", "Moscow Time"),
            ("ist", "India Standard Time"),
            ("cst_china", "China Standard Time"),
            ("jst", "Japan Standard Time"),
            ("kst", "Korea Standard Time"),
            ("ist_indonesia", "Indonesia Central Standard Time"),
        ],
    ),
    (
        "Australia & Pacific",
        &[
            ("awst", "Australian Western Standard Time"),
            ("acst", "Australian Central Standard Time"),
            ("aest", "Australian Eastern Standard Time"),
            ("nzst", "New Zealand Standard Time"),
            ("fjt", "Fiji Time"),
        ],
    ),
    (
        "South America",
        &[
            ("art", "Argentina Time"),
            ("bot", "Bolivia Time"),
            ("brt", "Brasilia Time"),
            ("clt", "Chile Standard Time"),
        ],
    ),
];

fn select_scroll(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let mut timezone = Select::new("timezone")
        .label("Timezone")
        .placeholder("Select a timezone")
        .value(s.timezone.as_deref())
        .on_value_change(|s: &mut State, value| s.timezone = Some(value.to_owned()))
        .open(s.select == Some("timezone"))
        .on_open_change(|s: &mut State, open| s.select = open.then_some("timezone"));
    for (region, zones) in TIMEZONES {
        timezone = timezone.group(items(zones).label(region));
    }
    let timezone = timezone.build(k, layer).w(288.0);
    section("A long list", row().pt(224.0).child(timezone), k)
}
