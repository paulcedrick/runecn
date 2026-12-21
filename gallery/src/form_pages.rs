//! The form controls' pages, and what they hold between frames.

use rune::{El, TextEdit, col, el, row};
use rune_kit_core::{Kit, State as Look};
use runecn::ui::button::{Button, ButtonSize, ButtonVariant};
use runecn::ui::button_group::{ButtonGroup, ButtonGroupText};
use runecn::ui::checkbox::Checkbox;
use runecn::ui::field::{
    Field, FieldContent, FieldGroup, FieldLegendVariant, FieldSeparator, FieldSet,
};
use runecn::ui::input::Input;
use runecn::ui::input_group::{
    InputGroup, InputGroupAddon, InputGroupButton, InputGroupButtonSize,
};
use runecn::ui::kbd::Kbd;
use runecn::ui::label::Label;
use runecn::ui::progress::Progress;
use runecn::ui::radio_group::RadioGroup;
use runecn::ui::select::{Select, SelectGroup, SelectItem};
use runecn::ui::slider::Slider;
use runecn::ui::switch::{Switch, SwitchSize};
use runecn::ui::textarea::Textarea;
use runecn::ui::toggle::{Toggle, ToggleSize, ToggleVariant};
use runecn::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use crate::layout::{captioned, section};
use crate::new_project::{self, NewProject};
use crate::{State, icons};

#[derive(Default)]
pub struct Form {
    pub bio: TextEdit,
    pub terms: bool,
    pub airplane: bool,
    pub density: Option<String>,
    pub saved: bool,
    pub align: Option<String>,
    pub formats: Vec<String>,
    pub volume: Vec<f32>,
    pub price: Vec<f32>,
    pub uploaded: f32,
    pub query: TextEdit,
    pub message: TextEdit,
    pub project: NewProject,
}

impl AsMut<NewProject> for State {
    fn as_mut(&mut self) -> &mut NewProject {
        &mut self.form.project
    }
}

impl Form {
    pub fn new() -> Self {
        Self {
            volume: vec![50.0],
            price: vec![20.0, 80.0],
            uploaded: 40.0,
            project: NewProject::new(),
            ..Self::default()
        }
    }
}

/// The looks a control without a hover one has.
const LOOKS: [(&str, Look, bool); 4] = [
    ("rest", Look::Rest, false),
    ("focus", Look::Focus, false),
    ("disabled", Look::Disabled, false),
    ("invalid", Look::Rest, true),
];

pub fn textarea(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let states = LOOKS.map(|(name, look, invalid)| {
        let areas = ["", "I make compilers.\nAnd tea."].map(|value| {
            Textarea::new(&TextEdit::new(value))
                .placeholder("Tell us about yourself")
                .label("Bio")
                .state(look)
                .invalid(invalid)
                .build(k)
                .w(240.0)
        });
        captioned(name, areas, k)
    });
    let tall = Textarea::new(&TextEdit::new("One\nTwo\nThree\nFour\nFive"))
        .label("Lines")
        .build(k)
        .w(240.0);
    let live = col()
        .w(320.0)
        .gap(8.0)
        .child(Label::new("Bio").html_for("bio").build(k).key("bio-label"))
        .child(
            Textarea::new(&s.form.bio)
                .placeholder("It grows as you type")
                .labelled_by("bio-label")
                .on_edit(|s: &mut State| &mut s.form.bio)
                .build(k)
                .key("bio")
                .max_h(160.0),
        );
    col()
        .gap(32.0)
        .child(section("States", col().gap(16.0).children(states), k))
        .child(section("Grown", tall, k))
        .child(section("Live", live, k))
}

/// A control, then the label that names and presses it.
fn labelled(key: &str, control: El, name: &str, disabled: bool, k: &Kit) -> El {
    let label = Label::new(name).toggles(key).disabled(disabled).build(k);
    row()
        .gap(12.0)
        .items_center()
        .child(control.key(key))
        .child(label.key(format!("{key}-label")))
}

pub fn checkbox(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let boxes = [(false, false), (true, false), (false, true)];
    let states = LOOKS.map(|(name, look, invalid)| {
        let boxes = boxes.map(|(checked, indeterminate)| {
            Checkbox::new(checked)
                .indeterminate(indeterminate)
                .label("Example")
                .state(look)
                .invalid(invalid)
                .build(k)
        });
        captioned(name, boxes, k)
    });
    let live = labelled(
        "terms",
        Checkbox::new(s.form.terms)
            .labelled_by("terms-label")
            .on_checked_change(|s: &mut State, checked| s.form.terms = checked)
            .build(k),
        "Accept terms and conditions",
        false,
        k,
    );
    col()
        .gap(32.0)
        .child(section("States", col().gap(16.0).children(states), k))
        .child(section("With a label", live, k))
}

pub fn switch(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let switches = [
        (SwitchSize::Default, false),
        (SwitchSize::Default, true),
        (SwitchSize::Sm, false),
        (SwitchSize::Sm, true),
    ];
    let states = LOOKS.map(|(name, look, invalid)| {
        let switches = switches.map(|(size, checked)| {
            Switch::new(checked)
                .size(size)
                .label("Example")
                .state(look)
                .invalid(invalid)
                .build(k)
        });
        captioned(name, switches, k)
    });
    let live = labelled(
        "airplane",
        Switch::new(s.form.airplane)
            .labelled_by("airplane-label")
            .on_checked_change(|s: &mut State, checked| s.form.airplane = checked)
            .build(k),
        "Airplane mode",
        false,
        k,
    );
    col()
        .gap(32.0)
        .child(section("States", col().gap(16.0).children(states), k))
        .child(section("With a label", live, k))
}

pub fn radio_group(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let states = LOOKS.map(|(name, look, invalid)| {
        let group = RadioGroup::new(Some("on")).invalid(invalid);
        let items = ["off", "on"].map(|value| group.item(value).label(value).state(look).build(k));
        let group = group.label(name).child(row().gap(16.0).children(items));
        captioned(name, [group.build(k).w_fit()], k)
    });
    let density = RadioGroup::new(s.form.density.as_deref().or(Some("comfortable")))
        .on_value_change(|s: &mut State, value| s.form.density = Some(value.to_owned()));
    let items = [
        ("default", "Default"),
        ("comfortable", "Comfortable"),
        ("compact", "Compact"),
        ("custom", "Custom"),
    ]
    .map(|(value, name)| {
        let item = density
            .item(value)
            .labelled_by(format!("{value}-label"))
            .disabled(value == "custom");
        labelled(value, item.build(k), name, value == "custom", k)
    });
    let live = density.label("Density").children(items).build(k).w(240.0);
    col()
        .gap(32.0)
        .child(section("States", col().gap(16.0).children(states), k))
        .child(section("With labels", live, k))
}

/// The looks a control with a hover one has.
const HOVER_LOOKS: [(&str, Look, bool); 5] = [
    ("rest", Look::Rest, false),
    ("hover", Look::Hover, false),
    ("focus", Look::Focus, false),
    ("disabled", Look::Disabled, false),
    ("invalid", Look::Rest, true),
];
const TOGGLE_VARIANTS: [ToggleVariant; 2] = [ToggleVariant::Default, ToggleVariant::Outline];
const TOGGLE_SIZES: [(&str, ToggleSize); 3] = [
    ("sm", ToggleSize::Sm),
    ("default", ToggleSize::Default),
    ("lg", ToggleSize::Lg),
];

pub fn toggle(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let states = HOVER_LOOKS.map(|(name, look, invalid)| {
        let toggles = TOGGLE_VARIANTS.map(|variant| {
            [false, true].map(|pressed| {
                Toggle::icon(&icons::BOLD, "Bold", pressed)
                    .variant(variant)
                    .state(look)
                    .invalid(invalid)
                    .build(k)
            })
        });
        captioned(name, toggles.into_iter().flatten(), k)
    });
    let sizes = TOGGLE_SIZES.map(|(name, size)| {
        let new = |toggle: Toggle| toggle.variant(ToggleVariant::Outline).size(size).build(k);
        captioned(
            name,
            [
                new(Toggle::icon(&icons::BOLD, "Bold", false)),
                new(Toggle::new("Italic", false)),
                new(Toggle::new("Italic", false).icon_start(&icons::ITALIC)),
                new(Toggle::new("Italic", false).icon_end(&icons::ITALIC)),
            ],
            k,
        )
    });
    let live = Toggle::new("Bookmark", s.form.saved)
        .icon_start(&icons::BOOKMARK)
        .variant(ToggleVariant::Outline)
        .on_pressed_change(|s: &mut State, pressed| s.form.saved = pressed)
        .build(k)
        .key("bookmark");
    col()
        .gap(32.0)
        .child(section("States", col().gap(16.0).children(states), k))
        .child(section("Sizes", col().gap(16.0).children(sizes), k))
        .child(section("Live", row().child(live), k))
}

/// Bold, italic and underline, italic being in state `look`.
fn formats(prefix: &str, group: ToggleGroup, look: Look) -> ToggleGroup {
    let item =
        |name: &str, icon, label| ToggleGroupItem::icon(format!("{prefix}{name}"), icon, label);
    group
        .label("Formatting")
        .item(item("bold", &icons::BOLD, "Bold"))
        .item(item("italic", &icons::ITALIC, "Italic").state(look))
        .item(item("underline", &icons::UNDERLINE, "Underline"))
}

pub fn toggle_group(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let looks = [
        ("rest", Look::Rest),
        ("hover", Look::Hover),
        ("focus", Look::Focus),
        ("disabled", Look::Disabled),
    ];
    let states = looks.map(|(name, look)| {
        let group = |id: &str, variant, spacing| {
            let prefix = format!("{name}-{id}-");
            let group = ToggleGroup::new([format!("{prefix}underline")])
                .variant(variant)
                .spacing(spacing);
            formats(&prefix, group, look).build(k)
        };
        let groups = [
            group("spaced", ToggleVariant::Default, 2.0),
            group("outline", ToggleVariant::Outline, 2.0),
            group("joined", ToggleVariant::Outline, 0.0),
        ];
        captioned(name, groups, k)
    });
    let vertical = TOGGLE_SIZES.map(|(name, size)| {
        let prefix = format!("{name}-vertical-");
        let group = ToggleGroup::new([format!("{prefix}bold")])
            .variant(ToggleVariant::Outline)
            .size(size)
            .spacing(0.0)
            .vertical(true);
        formats(&prefix, group, Look::Rest).build(k)
    });
    let one = ToggleGroup::new(&s.form.align)
        .label("Alignment")
        .variant(ToggleVariant::Outline)
        .spacing(0.0)
        .on_value_change(|s: &mut State, pressed| s.form.align = pressed.into_iter().next())
        .item(ToggleGroupItem::new("left", "Left"))
        .item(ToggleGroupItem::new("center", "Center"))
        .item(ToggleGroupItem::new("right", "Right"));
    let several = ToggleGroup::new(&s.form.formats)
        .multiple(true)
        .on_value_change(|s: &mut State, pressed| s.form.formats = pressed);
    let live = row()
        .gap(16.0)
        .child(one.build(k))
        .child(formats("", several, Look::Rest).build(k));
    col()
        .gap(32.0)
        .child(section("States", col().gap(16.0).children(states), k))
        .child(section(
            "Vertical",
            row().gap(16.0).items_start().children(vertical),
            k,
        ))
        .child(section("Live: one at a time, and several", live, k))
}

pub fn slider(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let looks = [
        ("rest", Look::Rest),
        ("hover", Look::Hover),
        ("focus", Look::Focus),
        ("disabled", Look::Disabled),
    ];
    let states = looks.map(|(name, look)| {
        let sliders = [vec![30.0], vec![25.0, 75.0]].map(|values| {
            let slider = Slider::new(format!("{name}-{}", values.len()), values)
                .label("Amount")
                .state(look, 0);
            col().w(240.0).child(slider.build(k))
        });
        captioned(name, sliders, k)
    });
    let ends = [vec![0.0], vec![100.0], vec![0.0, 40.0, 100.0]].map(|values| {
        let key = format!("ends-{}-{}", values[0], values.len());
        let slider = Slider::new(key, values).label("Amount");
        col().w(160.0).child(slider.build(k))
    });
    let vertical = [vec![30.0], vec![25.0, 75.0]].map(|values| {
        Slider::new(format!("vertical-{}", values.len()), values)
            .label("Amount")
            .vertical(true)
            .build(k)
    });
    let volume = Slider::new("volume", s.form.volume.clone())
        .label("Volume")
        .on_value_change(|s: &mut State, values| s.form.volume = values);
    let price = Slider::new("price", s.form.price.clone())
        .label("Price")
        .step(5.0)
        .on_value_change(|s: &mut State, values| s.form.price = values);
    let live = [volume, price].map(|slider| col().w(240.0).child(slider.build(k)));
    col()
        .gap(32.0)
        .child(section("States", col().gap(20.0).children(states), k))
        .child(section(
            "At the ends",
            row().gap(32.0).items_center().children(ends),
            k,
        ))
        .child(section(
            "Vertical",
            row().gap(32.0).px(8.0).h(160.0).children(vertical),
            k,
        ))
        .child(section(
            "Live",
            row().gap(32.0).items_center().children(live),
            k,
        ))
}

pub fn progress(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let narrow = |progress: Progress| col().w(320.0).child(progress.build(k));
    let values = [
        None,
        Some(0.0),
        Some(1.0),
        Some(33.0),
        Some(66.0),
        Some(100.0),
    ];
    let bars = values.map(|value| narrow(Progress::new(value).label("Progress")));
    let titled = [
        Progress::new(56.0)
            .title("Upload progress")
            .show_value(true),
        Progress::new(56.0).title("Upload progress"),
        Progress::new(56.0).label("Upload").show_value(true),
        Progress::new(3.0)
            .max(10.0)
            .title("Copying")
            .value_text("3 of 10 files")
            .show_value(true),
    ];
    let more = Button::new("Add 20")
        .variant(ButtonVariant::Outline)
        .on_press(|s: &mut State| s.form.uploaded = (s.form.uploaded + 20.0) % 120.0);
    let live = row()
        .gap(32.0)
        .items_center()
        .child(narrow(Progress::new(s.form.uploaded).label("Upload")))
        .child(more.build(k));
    col()
        .gap(32.0)
        .child(section("Values", col().gap(16.0).children(bars), k))
        .child(section(
            "With a label and a value",
            col().gap(20.0).children(titled.map(narrow)),
            k,
        ))
        .child(section("Live", live, k))
}

/// Three buttons with the middle one in `look`.
fn three<'a>(k: &'a Kit, variant: ButtonVariant, size: ButtonSize, look: Look) -> ButtonGroup<'a> {
    let looks = [("Day", Look::Rest), ("Week", look), ("Month", Look::Rest)];
    let group = ButtonGroup::new().label("Period");
    looks.into_iter().fold(group, |group, (name, look)| {
        group.item(move |at| {
            let button = Button::new(name).variant(variant).size(size);
            button.state(look).joined(at).build(k)
        })
    })
}

pub fn button_group(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let (outline, secondary) = (ButtonVariant::Outline, ButtonVariant::Secondary);
    let looks = [
        ("rest", Look::Rest),
        ("hover", Look::Hover),
        ("focus", Look::Focus),
        ("disabled", Look::Disabled),
    ];
    let states = looks.map(|(name, look)| {
        let groups = [outline, secondary, ButtonVariant::Default]
            .map(|variant| three(k, variant, ButtonSize::Default, look).build(k));
        captioned(name, groups, k)
    });

    let sizes = [ButtonSize::Xs, ButtonSize::Sm, ButtonSize::Lg]
        .map(|size| three(k, outline, size, Look::Rest).build(k));
    let split = [secondary, ButtonVariant::Default].map(|variant| {
        ButtonGroup::new()
            .item(|at| Button::new("Copy").variant(variant).joined(at).build(k))
            .separator()
            .item(|at| {
                let more = Button::icon(&icons::CHEVRON_DOWN, "More").variant(variant);
                more.joined(at).build(k)
            })
            .build(k)
    });

    let site = TextEdit::new("example.com");
    let fields = [Look::Rest, Look::Focus].map(|look| {
        let text = ButtonGroup::new()
            .item(|at| ButtonGroupText::new("https://").joined(at).build(k))
            .item(|at| {
                Input::new(&site)
                    .label("Site")
                    .state(look)
                    .joined(at)
                    .build(k)
            });
        let button = ButtonGroup::new()
            .item(|at| {
                let input = Input::new(&s.form.query).placeholder("Search").state(look);
                input.joined(at).build(k)
            })
            .item(|at| Button::new("Go").variant(outline).joined(at).build(k));
        let select = |look, layer: &mut Vec<El>| {
            let currency = Select::new(format!("currency-{look:?}"))
                .label("Currency")
                .group(SelectGroup::new().item(SelectItem::new("eur", "€")))
                .value(Some("eur"))
                .state(look);
            ButtonGroup::new()
                .item(|at| currency.joined(at).build(k, layer))
                .item(|at| {
                    Input::new(&TextEdit::new("20"))
                        .label("Amount")
                        .joined(at)
                        .build(k)
                })
                .item(|at| {
                    let send = Button::icon(&icons::ARROW_RIGHT, "Send").variant(outline);
                    send.joined(at).build(k)
                })
                .build(k)
        };
        let select = select(look, layer);
        row()
            .gap(16.0)
            .children([text.build(k), button.build(k), select].map(|group| group.w(190.0)))
    });

    let vertical = [Look::Rest, Look::Focus].map(|look| {
        let group = three(k, outline, ButtonSize::Default, look).vertical(true);
        group.build(k)
    });
    let stacked = ButtonGroup::new()
        .vertical(true)
        .item(|at| Button::new("Up").variant(secondary).joined(at).build(k))
        .separator()
        .item(|at| Button::new("Down").variant(secondary).joined(at).build(k));
    let nested = ButtonGroup::new()
        .group(three(k, outline, ButtonSize::Default, Look::Rest))
        .group(ButtonGroup::new().item(|at| {
            let next = Button::icon(&icons::ARROW_RIGHT, "Next").variant(outline);
            next.joined(at).build(k)
        }));
    let others = row()
        .gap(16.0)
        .items_start()
        .children(vertical)
        .child(stacked.build(k))
        .child(nested.build(k));

    col()
        .gap(32.0)
        .child(section("States", col().gap(16.0).children(states), k))
        .child(section(
            "Sizes and separators",
            row()
                .gap(16.0)
                .items_center()
                .children(sizes)
                .children(split),
            k,
        ))
        .child(section("With fields", col().gap(16.0).children(fields), k))
        .child(section("Vertical and nested", others, k))
}

pub fn input_group(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let input = |value: &str, look, invalid| {
        let input = Input::new(&TextEdit::new(value)).label("Field");
        input
            .placeholder("Placeholder")
            .state(look)
            .invalid(invalid)
    };
    let narrow = |group: InputGroup| group.build(k).w(192.0);
    let states = LOOKS.map(|(name, look, invalid)| {
        let search = InputGroup::input(input("", look, invalid))
            .addon(InputGroupAddon::inline_start().icon(&icons::SEARCH));
        let price = InputGroup::input(input("20", look, invalid))
            .addon(InputGroupAddon::inline_end().text("EUR"));
        let site = InputGroup::input(input("rune", look, invalid))
            .addon(InputGroupAddon::inline_start().text("https://").tight())
            .addon(InputGroupAddon::inline_end().icon(&icons::CHECK));
        captioned(name, [search, price, site].map(narrow), k)
    });

    let start = InputGroupAddon::inline_start;
    let end = InputGroupAddon::inline_end;
    let rest = || InputGroup::input(input("", Look::Rest, false));
    let small = InputGroupButtonSize::Sm;
    let (secondary, outline) = (ButtonVariant::Secondary, ButtonVariant::Outline);
    let add = || InputGroupButton::icon(&icons::PLUS, "Add");
    let button = InputGroupButton::new;
    let buttons = [
        [
            rest().addon(end().button(button("Clear").state(Look::Hover))),
            rest().addon(end().button(button("Send").variant(secondary))),
            rest().addon(
                start().button(
                    button("All")
                        .variant(outline)
                        .icon_end(&icons::CHEVRON_DOWN),
                ),
            ),
        ],
        [
            rest().addon(end().button(add().state(Look::Hover))),
            rest().addon(end().button(add().variant(secondary).state(Look::Focus))),
            rest().addon(end().button(button("Go").size(small).state(Look::Hover))),
        ],
        [
            rest().addon(end().kbd(Kbd::new("K").build(k))),
            rest().addon(end().icon(&icons::CIRCLE_ALERT).button(add())),
            rest().addon(end().button(button("Off").disabled(true))),
        ],
    ]
    .map(|groups| row().gap(16.0).children(groups.map(narrow)));

    let text = TextEdit::new("Two lines\nof text");
    let area = || Textarea::new(&text).label("Message");
    let stacked = [
        rest().addon(InputGroupAddon::block_start().text("First name")),
        rest().addon(InputGroupAddon::block_end().text("20/240")),
        InputGroup::textarea(area()).addon(InputGroupAddon::block_start().line().text("main.rs")),
        InputGroup::textarea(area().state(Look::Focus)).addon(
            InputGroupAddon::block_end()
                .text("0/240")
                .child(el().grow(1.0))
                .button(button("Send").variant(ButtonVariant::Default)),
        ),
    ]
    .map(|group| group.build(k).w(144.0));

    let joined = ButtonGroup::new()
        .item(|at| ButtonGroupText::new("https://").joined(at).build(k))
        .item(|at| {
            let site = InputGroup::input(input("rune", Look::Focus, false));
            site.addon(end().icon(&icons::CHECK)).joined(at).build(k)
        })
        .item(|at| ButtonGroupText::new(".com").joined(at).build(k));
    let live = InputGroup::textarea(
        Textarea::new(&s.form.message)
            .placeholder("Write a message")
            .on_edit(|s: &mut State| &mut s.form.message),
    )
    .addon(
        InputGroupAddon::block_end()
            .text(format!("{}/240", s.form.message.text.chars().count()))
            .child(el().grow(1.0))
            .button(button("Clear").on_press(|s: &mut State| s.form.message = TextEdit::default())),
    );
    col()
        .gap(28.0)
        .child(section("States", col().gap(12.0).children(states), k))
        .child(section(
            "Buttons and keys",
            col().gap(12.0).children(buttons),
            k,
        ))
        .child(section(
            "Above and below",
            row().gap(16.0).items_start().children(stacked),
            k,
        ))
        .child(section(
            "In a Button Group, and live",
            row()
                .gap(16.0)
                .items_start()
                .child(joined.build(k).w(304.0))
                .child(live.build(k).w(304.0)),
            k,
        ))
}

pub fn field(s: &State, k: &Kit, _: &mut Vec<El>) -> El {
    let input = |key: &str, value: &str| {
        let input = Input::new(&TextEdit::new(value)).placeholder("Placeholder");
        input.labelled_by(format!("{key}-label"))
    };
    let wrong = |text: &str| Some(text.to_owned());
    let stacked = [
        [
            Field::new("after")
                .label("Username")
                .control(input("after", "").build(k))
                .description("Others see this."),
            Field::new("before")
                .label("Email")
                .description("We never share it.")
                .control(input("before", "").build(k)),
            Field::new("bio").label("Bio").control(
                Textarea::new(&TextEdit::new("I make compilers."))
                    .labelled_by("bio-label")
                    .build(k),
            ),
        ],
        [
            Field::new("wrong")
                .label("Email")
                .control(input("wrong", "ada").invalid(true).build(k))
                .error(wrong("Enter an email address.")),
            Field::new("wrongs")
                .label("Password")
                .control(input("wrongs", "abc").invalid(true).build(k))
                .errors(["Use 8 characters.", "Add a number."].map(str::to_owned)),
            Field::new("off")
                .label("Team")
                .control(input("off", "Rune").disabled(true).build(k))
                .description("Only its owner can.")
                .disabled(true),
        ],
    ]
    .map(|fields| {
        let fields = fields.map(|field| el().w(192.0).child(field.build(k)));
        row().gap(16.0).items_start().children(fields)
    });

    let tick = |key: &str, on: bool| Checkbox::new(on).labelled_by(format!("{key}-label"));
    let help = |title: &str| {
        let content = FieldContent::new().label(title);
        content.description("Turns off every connection.")
    };
    let beside = [
        Field::new("plain")
            .control(tick("plain", true).build(k))
            .label("Accept terms"),
        Field::new("helped")
            .control(tick("helped", false).build(k))
            .content(help("Airplane mode")),
        Field::new("airplane")
            .content(help("Airplane mode"))
            .control(
                Switch::new(s.form.airplane)
                    .labelled_by("airplane-label")
                    .on_checked_change(|s: &mut State, on| s.form.airplane = on)
                    .build(k),
            ),
    ]
    .map(|field| el().w(192.0).child(field.horizontal(true).build(k)));

    let plans = RadioGroup::new(Some("b")).label("Plan");
    let card = |value: &str, look, title: &str| {
        let off = look == Look::Disabled;
        let item = plans.item(value).labelled_by(format!("{value}-label"));
        let content = FieldContent::new().title(title);
        let field = Field::new(value)
            .content(content.description("For one person."))
            .control(item.disabled(off).build(k));
        let on = value.starts_with('b');
        field.horizontal(true).card(on).state(look).build(k)
    };
    let cards = [
        ("a", Look::Rest, "Rest"),
        ("b", Look::Rest, "Chosen"),
        ("c", Look::Hover, "Hover"),
        ("d", Look::Focus, "Focus"),
        ("e", Look::Disabled, "Disabled"),
    ]
    .map(|(value, look, title)| el().w(120.0).child(card(value, look, title)));
    let cards = row().gap(16.0).items_start().children(cards);

    let colours = RadioGroup::new(Some("red"));
    let items = [("red", "Red"), ("blue", "Blue")].map(|(value, name)| {
        let item = colours.item(value).labelled_by(format!("{value}-label"));
        Field::new(value)
            .horizontal(true)
            .control(item.build(k))
            .label(name)
            .build(k)
    });
    let alerts = ["Email", "Push"].map(|name| {
        Field::new(name)
            .horizontal(true)
            .control(tick(name, false).build(k))
            .label(name)
            .build(k)
    });
    let sets = [
        FieldSet::new("Address")
            .description("Where to send it.")
            .child(
                Field::new("city")
                    .label("City")
                    .control(input("city", "").build(k))
                    .build(k),
            )
            .build(k),
        FieldSet::new("Colour")
            .variant(FieldLegendVariant::Label)
            .description("Pick one.")
            .child(colours.label("Colour").children(items).build(k))
            .build(k),
        FieldGroup::new()
            .group(FieldGroup::checkboxes().child(alerts[0].clone()))
            .child(FieldSeparator::new().build(k))
            .child(alerts[1].clone())
            .child(FieldSeparator::new().text("Or").build(k))
            .child(Button::new("Skip").variant(ButtonVariant::Outline).build(k))
            .build(k),
    ]
    .map(|set| el().w(192.0).child(set));

    col()
        .gap(20.0)
        .child(section(
            "Under the label",
            col().gap(12.0).children(stacked),
            k,
        ))
        .child(section(
            "Beside the label",
            row().gap(16.0).items_start().children(beside),
            k,
        ))
        .child(section("Cards", plans.children([cards]).build(k), k))
        .child(section(
            "Sets and groups",
            row().gap(16.0).items_start().children(sets),
            k,
        ))
}

/// The form controls put to use.
pub fn form(s: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    new_project::view::<State>(&s.form.project, k, layer)
}
