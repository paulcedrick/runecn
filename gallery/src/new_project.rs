//! A complete form, made from every form control.
//!
//! It only needs its own state, so a test can run it without the gallery:
//! `crates/runecn/tests/form.rs` fills it in and submits it from the keyboard.

use rune::{El, TextEdit, Tx, col, el, row};
use rune_kit_core::Kit;
use runecn::ui::alert::Alert;
use runecn::ui::button::{Button, ButtonVariant};
use runecn::ui::button_group::ButtonGroup;
use runecn::ui::checkbox::Checkbox;
use runecn::ui::field::{
    Field, FieldContent, FieldGroup, FieldLegendVariant, FieldSeparator, FieldSet,
};
use runecn::ui::input::Input;
use runecn::ui::input_group::{InputGroup, InputGroupAddon};
use runecn::ui::progress::Progress;
use runecn::ui::radio_group::RadioGroup;
use runecn::ui::select::{Select, SelectGroup, SelectItem};
use runecn::ui::slider::Slider;
use runecn::ui::switch::Switch;
use runecn::ui::textarea::Textarea;
use runecn::ui::toggle::{Toggle, ToggleVariant};
use runecn::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Project {
    pub name: String,
    pub address: String,
    pub region: String,
    pub about: String,
    pub plan: String,
    pub seats: f32,
    pub extras: Vec<&'static str>,
    pub theme: String,
    pub pinned: bool,
    pub updates: bool,
}

/// What is typed and chosen so far, and the last project made from it.
#[derive(Default)]
pub struct NewProject {
    name: TextEdit,
    address: TextEdit,
    region: Option<String>,
    region_open: bool,
    about: TextEdit,
    plan: Option<String>,
    seats: f32,
    extras: Vec<&'static str>,
    theme: Option<String>,
    pinned: bool,
    updates: bool,
    agreed: bool,
    /// Errors show from the first try on.
    tried: bool,
    pub created: Option<Project>,
}

const EXTRAS: [(&str, &str); 2] = [("backups", "Daily backups"), ("domain", "My own domain")];

impl NewProject {
    pub fn new() -> Self {
        Self {
            plan: Some("solo".into()),
            seats: 1.0,
            theme: Some("auto".into()),
            ..Self::default()
        }
    }

    /// The fields that can be wrong, in the order they are on screen: key, and error if it is.
    fn checks(&self) -> [(&'static str, Option<String>); 4] {
        let wrong = |wrong: bool, why: &str| wrong.then(|| why.to_owned());
        let address = &self.address.text;
        [
            (
                "name",
                wrong(self.name.text.trim().is_empty(), "Give it a name."),
            ),
            (
                "address",
                wrong(address.is_empty(), "Choose an address.").or(wrong(
                    !address
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '-'),
                    "Use only letters, numbers and dashes.",
                )),
            ),
            ("region", wrong(self.region.is_none(), "Choose a region.")),
            ("terms", wrong(!self.agreed, "Accept the terms first.")),
        ]
    }

    fn submit(&mut self, tx: &mut Tx) {
        self.tried = true;
        let first = self.checks().into_iter().find(|(_, e)| e.is_some());
        if let Some((key, _)) = first {
            // `region` is a Select, which focuses by its trigger.
            let key = if key == "region" {
                "region-trigger"
            } else {
                key
            };
            return tx.focus(key, true);
        }
        self.created = Some(Project {
            name: self.name.text.trim().to_owned(),
            address: self.address.text.clone(),
            region: self.region.clone().unwrap_or_default(),
            about: self.about.text.clone(),
            plan: self.plan.clone().unwrap_or_default(),
            seats: self.seats,
            extras: self.extras.clone(),
            theme: self.theme.clone().unwrap_or_default(),
            pinned: self.pinned,
            updates: self.updates,
        });
    }
}

/// `S` is the app's state, with a [`NewProject`] somewhere in it.
pub fn view<S: AsMut<NewProject> + 'static>(s: &NewProject, k: &Kit, layer: &mut Vec<El>) -> El {
    let checks = s.checks();
    let done = checks.iter().filter(|(_, error)| error.is_none()).count();
    let error = |key: &str| {
        let shown = checks.iter().filter(|_| s.tried);
        shown.clone().find(|(k, _)| *k == key)?.1.clone()
    };
    let submit = |s: &mut S, tx: &mut Tx| s.as_mut().submit(tx);

    let name = Input::new(&s.name)
        .placeholder("Analytical Engine")
        .labelled_by("name-label")
        .invalid(error("name").is_some())
        .on_edit(|s: &mut S| &mut s.as_mut().name)
        .on_submit(submit);
    let address = Input::new(&s.address)
        .labelled_by("address-label")
        .invalid(error("address").is_some())
        .on_edit(|s: &mut S| &mut s.as_mut().address)
        .on_submit(submit);
    let address = InputGroup::input(address)
        .addon(InputGroupAddon::inline_start().text("https://").tight())
        .addon(InputGroupAddon::inline_end().text(".example.com"));
    let regions = [
        ("eu", "Frankfurt"),
        ("us", "Virginia"),
        ("asia", "Singapore"),
    ];
    let regions = regions.map(|(value, label)| SelectItem::new(value, label));
    let region = Select::new("region")
        .placeholder("Choose a region")
        .labelled_by("region-label")
        .invalid(error("region").is_some())
        .group(SelectGroup::new().items(regions))
        .value(s.region.as_deref())
        .on_value_change(|s: &mut S, value| s.as_mut().region = Some(value.to_owned()))
        .open(s.region_open)
        .on_open_change(|s: &mut S, open| s.as_mut().region_open = open)
        .build(k, layer);
    let about = Textarea::new(&s.about)
        .placeholder("What is it for?")
        .labelled_by("about-label")
        .on_edit(|s: &mut S| &mut s.as_mut().about);
    let details = FieldSet::new("New project")
        .description("You can change all of this later.")
        .group(
            FieldGroup::new()
                .child(
                    Field::new("name")
                        .label("Name")
                        .control(name.build(k))
                        .error(error("name"))
                        .build(k),
                )
                .child(
                    Field::new("address")
                        .label("Address")
                        .control(address.build(k))
                        .error(error("address"))
                        .build(k),
                )
                .child(
                    Field::new("region")
                        .label("Region")
                        .control(region.w_full())
                        .description("Where its data is kept.")
                        .error(error("region"))
                        .build(k),
                )
                .child(
                    Field::new("about")
                        .label("About")
                        .control(about.build(k))
                        .build(k),
                ),
        );

    let plans = RadioGroup::new(s.plan.as_deref())
        .on_value_change(|s: &mut S, value| s.as_mut().plan = Some(value.to_owned()));
    let cards = [
        ("solo", "Solo", "For one person."),
        ("team", "Team", "Shared, with roles."),
    ]
    .map(|(value, title, help)| {
        let item = plans.item(value).labelled_by(format!("{value}-label"));
        Field::new(value)
            .horizontal(true)
            .card(s.plan.as_deref() == Some(value))
            .content(FieldContent::new().title(title).description(help))
            .control(item.build(k))
            .build(k)
    });
    let plan = FieldSet::new("Plan")
        .variant(FieldLegendVariant::Label)
        .child(plans.label("Plan").children(cards).build(k));
    let seats = Slider::new("seats", [s.seats])
        .min(1.0)
        .max(20.0)
        .labelled_by("seats-label")
        .on_value_change(|s: &mut S, values| s.as_mut().seats = values[0]);
    let seats = Field::new("seats")
        .label("Seats")
        .description(format!("{} in total.", s.seats))
        .control(seats.build(k));

    let extras = EXTRAS.map(|(key, label)| {
        let tick = Checkbox::new(s.extras.contains(&key))
            .labelled_by(format!("{key}-label"))
            .on_checked_change(move |s: &mut S, on| {
                let extras = &mut s.as_mut().extras;
                extras.retain(|extra| *extra != key);
                if on {
                    extras.push(key);
                }
            });
        let field = Field::new(key).horizontal(true);
        field.control(tick.build(k)).label(label).build(k)
    });
    let extras = FieldSet::new("Extras")
        .variant(FieldLegendVariant::Label)
        .group(FieldGroup::checkboxes().children(extras));

    let themes = [("light", "Light"), ("dark", "Dark"), ("auto", "Auto")];
    let theme = themes
        .into_iter()
        .fold(ToggleGroup::new(&s.theme), |group, (value, label)| {
            group.item(ToggleGroupItem::new(value, label))
        })
        .variant(ToggleVariant::Outline)
        .spacing(0.0)
        .label("Theme")
        .on_value_change(|s: &mut S, values| {
            // One of them always stays chosen.
            if let Some(value) = values.into_iter().next() {
                s.as_mut().theme = Some(value);
            }
        });
    let pin = Toggle::new("Pin", s.pinned)
        .variant(ToggleVariant::Outline)
        .on_pressed_change(|s: &mut S, on| s.as_mut().pinned = on);
    let look = row()
        .gap(8.0)
        .child(theme.build(k).key("theme"))
        .child(pin.build(k).key("pin"));
    let updates = Switch::new(s.updates)
        .labelled_by("updates-label")
        .on_checked_change(|s: &mut S, on| s.as_mut().updates = on);
    let updates = Field::new("updates")
        .horizontal(true)
        .content(
            FieldContent::new()
                .label("Email updates")
                .description("Once a week."),
        )
        .control(updates.build(k));
    let options = FieldGroup::new()
        .child(plan.build(k))
        .child(seats.build(k))
        .child(extras.build(k))
        .child(look)
        .child(updates.build(k));

    let terms = Checkbox::new(s.agreed)
        .labelled_by("terms-label")
        .invalid(error("terms").is_some())
        .on_checked_change(|s: &mut S, on| s.as_mut().agreed = on);
    let terms = Field::new("terms")
        .horizontal(true)
        .control(terms.build(k))
        .content(
            FieldContent::new()
                .label("I accept the terms")
                .error(error("terms")),
        );
    let progress = Progress::new(done as f32)
        .max(checks.len() as f32)
        .title("Required fields")
        .value_text(format!("{done} of {}", checks.len()))
        .show_value(true);
    let outline = |label: &str| Button::new(label).variant(ButtonVariant::Outline);
    let others = ButtonGroup::new()
        .item(|at| {
            let example = outline("Example").joined(at).on_press(|s: &mut S| {
                let s = s.as_mut();
                s.name = TextEdit::new("Analytical Engine");
                s.address = TextEdit::new("engine");
                s.region = Some("eu".into());
            });
            example.build(k).key("example")
        })
        .item(|at| {
            let clear = outline("Clear").joined(at);
            let clear = clear.on_press(|s: &mut S| *s.as_mut() = NewProject::new());
            clear.build(k).key("clear")
        });
    let buttons = row()
        .w_full()
        .gap(8.0)
        .child(
            Button::new("Create project")
                .on_press(submit)
                .build(k)
                .key("create"),
        )
        .child(el().grow(1.0))
        .child(others.build(k));

    let column = |child: El| el().w(304.0).child(child);
    let mut page = col()
        .w(640.0)
        .gap(20.0)
        .child(
            row()
                .gap(32.0)
                .items_start()
                .child(column(details.build(k)))
                .child(column(options.build(k))),
        )
        .child(FieldSeparator::new().build(k))
        .child(
            row()
                .gap(32.0)
                .items_start()
                .child(column(terms.build(k)))
                .child(column(progress.build(k))),
        )
        .child(buttons);
    if let Some(project) = &s.created {
        let at = format!("It opens at https://{}.example.com.", project.address);
        let alert = Alert::new()
            .title(format!("{} is ready", project.name))
            .description(at);
        page = page.child(alert.build(k).key("created"));
    }
    page
}
