use eframe::egui::{self, Ui};
use shadcn_egui_kit::{
    Accordion, Alert, Avatar, AvatarSize, Badge, Breadcrumb, Button, ButtonGroup, Card, Checkbox,
    Collapsible, Dialog, FormField, Icon, Input, InputGroup, Kbd, Label, Pagination, RadioGroup,
    Select, SelectPosition, Separator, Size, Slider, Spinner, Switch, Tabs, Textarea, Theme,
    Toggle, ToggleGroup, Tooltip, TooltipSide, Variant,
};

use super::{Gallery, catalog::Page};

const FRUITS: &[&str] = &["Apple", "Banana", "Blueberry", "Grapes", "Pineapple"];

const VARIANTS: &[(&str, Variant)] = &[
    ("Default", Variant::Default),
    ("Secondary", Variant::Secondary),
    ("Destructive", Variant::Destructive),
    ("Outline", Variant::Outline),
    ("Ghost", Variant::Ghost),
    ("Link", Variant::Link),
];

fn example(ui: &mut Ui, title: &str, body: impl FnOnce(&mut Ui)) {
    Card::new(title).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.add_space(8.0);
        body(ui);
    });
    ui.add_space(12.0);
}

impl Gallery {
    pub(super) fn show_examples(&mut self, ui: &mut Ui) {
        match self.page {
            Page::Overview => self.overview(ui),
            Page::Projects => self.projects.show(ui, self.avatar_photo.as_ref()),
            Page::Button => self.buttons(ui),
            Page::ButtonGroup => self.button_group(ui),
            Page::Toggle => self.toggle(ui),
            Page::ToggleGroup => self.toggle_group(ui),
            Page::Input => self.inputs(ui),
            Page::InputGroup => self.input_group(ui),
            Page::Textarea => self.textareas(ui),
            Page::Label => self.labels(ui),
            Page::FormField => self.form_fields(ui),
            Page::Select => self.selects(ui),
            Page::Checkbox => self.checkboxes(ui),
            Page::Switch => self.switches(ui),
            Page::RadioGroup => self.radios(ui),
            Page::Slider => self.sliders(ui),
            Page::Kbd => self.kbd(ui),
            Page::Avatar => self.avatars(ui),
            Page::Card => self.cards(ui),
            Page::Badge => self.badges(ui),
            Page::Alert => self.alerts(ui),
            Page::Tabs => self.tabs(ui),
            Page::Separator => self.separators(ui),
            Page::Accordion => self.accordion(ui),
            Page::Breadcrumb => self.breadcrumb(ui),
            Page::Collapsible => self.collapsible(ui),
            Page::Pagination => self.pagination(ui),
            Page::Spinner => self.spinner(ui),
            Page::Sidebar => self.sidebar_demo.show(ui),
            Page::Dialog => self.dialogs(ui),
            Page::Tooltip => self.tooltips(ui),
            Page::DropdownMenu
            | Page::ContextMenu
            | Page::AlertDialog
            | Page::Popover
            | Page::Sheet
            | Page::Combobox
            | Page::Calendar
            | Page::Table
            | Page::Toast
            | Page::Empty
            | Page::Skeleton
            | Page::Progress => self.component_examples.show(self.page, ui),
        }
    }

    fn overview(&mut self, ui: &mut Ui) {
        example(ui, "Profile settings", |ui| {
            Tabs::new(&mut self.overview_tab, &["Profile", "Notifications"]).show(ui);
            ui.add_space(8.0);
            if self.overview_tab == 0 {
                ui.add(Input::new("Display name", &mut self.name).placeholder("Ada Lovelace"));
                ui.add(Textarea::new("Bio", &mut self.notes).placeholder("Tell us about yourself"));
            } else {
                ui.add(Switch::new(
                    "Desktop notifications",
                    &mut self.notifications,
                ));
                ui.add(Checkbox::new("Weekly summary", &mut self.subscribed));
            }
            ui.horizontal_wrapped(|ui| {
                if ui.add(Button::new("Save changes")).clicked() {
                    self.overview_saved = true;
                }
                if self.overview_saved {
                    ui.add(Badge::new("Saved").variant(Variant::Secondary));
                }
            });
        });
        example(ui, "Chart palette", |ui| {
            let ctx = ui.ctx();
            let theme = Theme::current(ctx);
            let tokens = if ctx.theme() == egui::Theme::Dark {
                theme.dark
            } else {
                theme.light
            };
            ui.horizontal_wrapped(|ui| {
                for (index, color) in tokens.chart_colors().into_iter().enumerate() {
                    ui.vertical(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(44.0, 25.0), egui::Sense::hover());
                        ui.painter().rect_filled(rect, 4, color);
                        ui.label(format!("{}", index + 1));
                    });
                }
            });
        });
    }

    fn buttons(&mut self, ui: &mut Ui) {
        example(ui, "Variants", |ui| {
            ui.horizontal_wrapped(|ui| {
                for &(label, variant) in VARIANTS {
                    if ui.add(Button::new(label).variant(variant)).clicked() {
                        self.clicks += 1;
                    }
                }
            });
            ui.label(format!("Clicks: {}", self.clicks));
        });
        example(ui, "Sizes, icon and disabled state", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(Button::new("Small").size(Size::Small));
                ui.add(Button::new("Default"));
                ui.add(Button::new("Large").size(Size::Large));
                ui.add(Button::icon("Confirm", Icon::Check));
                ui.add_enabled(false, Button::new("Disabled"));
            });
        });
    }

    fn button_group(&mut self, ui: &mut Ui) {
        example(ui, "Related actions", |ui| {
            ButtonGroup::show(ui, |ui| {
                ui.add(Button::new("Undo").variant(Variant::Outline));
                ui.add(Button::new("Redo").variant(Variant::Outline));
                ui.add(Button::new("Reset").variant(Variant::Outline));
            });
        });
    }

    fn toggle(&mut self, ui: &mut Ui) {
        example(ui, "Formatting", |ui| {
            ui.add(Toggle::new("Bold", &mut self.toggle_example));
        });
    }

    fn toggle_group(&mut self, ui: &mut Ui) {
        example(ui, "Text alignment", |ui| {
            ui.add_space(4.0);
            ToggleGroup::new(&mut self.toggle_group_example, &["Left", "Center", "Right"]).show(ui);
        });
    }

    fn inputs(&mut self, ui: &mut Ui) {
        example(ui, "Editable and disabled", |ui| {
            ui.add(Input::new("Display name", &mut self.input_example).placeholder("Ada Lovelace"));
            let mut disabled = "ada@example.com".to_owned();
            ui.add_enabled(false, Input::new("Account email", &mut disabled));
        });
    }

    fn input_group(&mut self, ui: &mut Ui) {
        example(ui, "URL with action", |ui| {
            InputGroup::show(ui, |ui| {
                ui.label("https://");
                ui.add(Input::unlabelled(&mut self.input_example).placeholder("example.com"));
                ui.add(Button::new("Copy").variant(Variant::Secondary));
            });
        });
    }

    fn textareas(&mut self, ui: &mut Ui) {
        example(ui, "Multiline and disabled", |ui| {
            ui.add(Textarea::new("Notes", &mut self.textarea_example).placeholder("Add a note"));
            let mut disabled = "This note is locked.".to_owned();
            ui.add_enabled(false, Textarea::new("Archived note", &mut disabled));
        });
    }

    fn labels(&mut self, ui: &mut Ui) {
        example(ui, "Label associated with a field", |ui| {
            let label = ui.add(Label::new("Workspace name"));
            ui.add(Input::unlabelled(&mut self.label_example).placeholder("Studio"))
                .labelled_by(label.id);
        });
    }

    fn form_fields(&mut self, ui: &mut Ui) {
        example(ui, "Labels, validation and disabled fields", |ui| {
            FormField::new("Name")
                .description("Shown on your profile.")
                .show(ui, |ui| {
                    ui.add(Input::unlabelled(&mut self.name).placeholder("Your name"))
                });
            let email_valid = self.email.split_once('@').is_some_and(|(name, host)| {
                !name.is_empty() && host.contains('.') && !host.contains('@')
            });
            FormField::new("Email")
                .error((!email_valid).then_some("Enter a valid email address."))
                .show(ui, |ui| {
                    ui.add(Input::unlabelled(&mut self.email).placeholder("name@example.com"))
                });
            FormField::new("Account plan")
                .description("Managed by your administrator.")
                .enabled(false)
                .show(ui, |ui| {
                    let mut plan = 0;
                    ui.add(Select::unlabelled(&mut plan, &["Personal"]))
                });
        });
    }

    fn selects(&mut self, ui: &mut Ui) {
        example(ui, "Grouped options and popup placement", |ui| {
            ui.add(Switch::new(
                "Align item with trigger",
                &mut self.align_select_item,
            ));
            let position = if self.align_select_item {
                SelectPosition::ItemAligned
            } else {
                SelectPosition::Popper
            };
            ui.add(
                Select::new("Fruit", &mut self.fruit, FRUITS)
                    .placeholder("Select a fruit")
                    .group_label("Fruits")
                    .width(192.0)
                    .position(position),
            );
        });
        example(ui, "Disabled", |ui| {
            let mut fruit = 1;
            ui.add_enabled(false, Select::new("Fruit", &mut fruit, FRUITS).width(192.0));
        });
    }

    fn checkboxes(&mut self, ui: &mut Ui) {
        example(ui, "Interactive and disabled", |ui| {
            ui.add(Checkbox::new("Weekly summary", &mut self.subscribed));
            ui.add_enabled(
                false,
                Checkbox::new("Required by your workspace", &mut true),
            );
        });
    }

    fn switches(&mut self, ui: &mut Ui) {
        example(ui, "Interactive and disabled", |ui| {
            ui.add(Switch::new(
                "Desktop notifications",
                &mut self.notifications,
            ));
            ui.add_enabled(false, Switch::new("Managed by your workspace", &mut false));
        });
    }

    fn radios(&mut self, ui: &mut Ui) {
        example(ui, "Single selection", |ui| {
            RadioGroup::new("Density", &mut self.density, &["Comfortable", "Compact"]).show(ui);
        });
    }

    fn sliders(&mut self, ui: &mut Ui) {
        example(ui, "Stepped and disabled", |ui| {
            ui.add(
                Slider::new("Volume", &mut self.amount, 0.0..=100.0)
                    .width(320.0)
                    .step_by(1.0),
            );
            ui.label(format!("{:.0}%", self.amount));
            let mut disabled_amount = 50.0;
            ui.add_enabled(
                false,
                Slider::new("Locked volume", &mut disabled_amount, 0.0..=100.0).width(320.0),
            );
        });
    }

    fn avatars(&self, ui: &mut Ui) {
        example(ui, "Initials, photo and status", |ui| {
            let row = egui::vec2(ui.available_width(), 40.0);
            let layout = egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true);
            ui.allocate_ui_with_layout(row, layout, |ui| {
                ui.add(Avatar::new("LC").alt("Leo Chen").size(AvatarSize::Small));
                let mut avatar = Avatar::new("SR").alt("Sofía Reyes");
                if let Some(photo) = &self.avatar_photo {
                    avatar = avatar.image(photo);
                }
                ui.add(avatar);
                ui.add(
                    Avatar::new("MK")
                        .alt("Mina Kim")
                        .size(AvatarSize::Large)
                        .badge(egui::Color32::from_rgb(34, 197, 94), "Online"),
                );
            });
        });
    }

    fn cards(&self, ui: &mut Ui) {
        Card::new("Workspace plan")
            .description("Manage the subscription for your team.")
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.add_space(8.0);
                ui.add(Badge::new("Personal").variant(Variant::Secondary));
            });
    }

    fn badges(&self, ui: &mut Ui) {
        example(ui, "Variants", |ui| {
            ui.horizontal_wrapped(|ui| {
                for (name, variant) in [
                    ("Badge", Variant::Default),
                    ("Secondary", Variant::Secondary),
                    ("Destructive", Variant::Destructive),
                    ("Outline", Variant::Outline),
                ] {
                    ui.add(Badge::new(name).variant(variant));
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.add(Badge::new("Ghost").variant(Variant::Ghost));
                ui.add(Badge::new("Link").variant(Variant::Link));
            });
        });
    }

    fn alerts(&self, ui: &mut Ui) {
        example(ui, "Default and destructive", |ui| {
            ui.add(
                Alert::new("Settings saved", "Your preferences have been updated.")
                    .icon(Icon::CircleCheck),
            );
            ui.add_space(8.0);
            ui.add(
                Alert::new("Payment failed", "Check your payment method and try again.")
                    .destructive(true)
                    .icon(Icon::CircleAlert),
            );
        });
    }

    fn tabs(&mut self, ui: &mut Ui) {
        example(ui, "Profile settings", |ui| {
            Tabs::new(&mut self.tabs_example, &["Profile", "Notifications"]).show(ui);
            ui.add_space(8.0);
            if self.tabs_example == 0 {
                ui.add(Input::new("Name", &mut self.name).placeholder("Your name"));
            } else {
                ui.add(Switch::new(
                    "Desktop notifications",
                    &mut self.notifications,
                ));
            }
        });
    }

    fn separators(&self, ui: &mut Ui) {
        example(ui, "Horizontal", |ui| {
            ui.label("Account");
            ui.add(Separator::horizontal());
            ui.label("Billing");
        });
        example(ui, "Vertical", |ui| {
            ui.horizontal(|ui| {
                ui.label("Overview");
                ui.add(Separator::vertical());
                ui.label("Settings");
                ui.add(Separator::vertical());
                ui.label("Help");
            });
        });
    }

    fn kbd(&self, ui: &mut Ui) {
        example(ui, "Keyboard shortcuts", |ui| {
            ui.horizontal(|ui| {
                ui.label("Open command menu");
                ui.add(Kbd::new("⌘"));
                ui.add(Kbd::new("K"));
            });
        });
    }

    fn collapsible(&mut self, ui: &mut Ui) {
        example(ui, "Project details", |ui| {
            Collapsible::new("project-details", "Project details").show(
                ui,
                &mut self.collapsible_example,
                |ui| {
                    ui.label("A shared workspace for your team.");
                },
            );
        });
    }

    fn accordion(&mut self, ui: &mut Ui) {
        example(ui, "Frequently asked questions", |ui| {
            Accordion::new(
                &mut self.accordion_example,
                &[
                    "Is there a free plan?",
                    "Can I invite my team?",
                    "Where is my data stored?",
                ],
            )
            .show(ui, |ui, index| {
                let answer = [
                    "Yes. The free plan includes the core workspace features.",
                    "Yes. Invite teammates from workspace settings.",
                    "Your workspace data is stored securely in your selected region.",
                ][index];
                ui.label(answer);
            });
        });
    }

    fn breadcrumb(&mut self, ui: &mut Ui) {
        const WORKSPACE: &[&str] = &["Home", "Components", "Breadcrumb"];
        example(ui, "Workspace location", |ui| {
            Breadcrumb::new(WORKSPACE).show(ui);
        });
        example(ui, "Custom separator", |ui| {
            Breadcrumb::new(WORKSPACE).separator("·").show(ui);
        });
        example(ui, "Dropdown", |ui| {
            Breadcrumb::new(WORKSPACE)
                .default_open(true)
                .dropdown(
                    1,
                    &["Documentation", "Themes", "GitHub"],
                    &mut self.breadcrumb_dropdown,
                )
                .show(ui);
        });
        example(ui, "Collapsed", |ui| {
            Breadcrumb::new(&[
                "Acme",
                "Engineering",
                "Platform",
                "Projects",
                "Design system",
            ])
            .collapsed(true)
            .show(ui);
        });
        example(ui, "Link navigation", |ui| {
            if let Some(index) = Breadcrumb::new(WORKSPACE).show(ui) {
                self.breadcrumb_target = Some(index);
            }
            if let Some(index) = self.breadcrumb_target {
                ui.label(format!("Navigate to: {}", WORKSPACE[index]));
            }
        });
        example(ui, "Right to left", |ui| {
            Breadcrumb::new(&["الرئيسية", "المكونات", "مسار التنقل"])
                .right_to_left(true)
                .show(ui);
        });
    }

    fn pagination(&mut self, ui: &mut Ui) {
        example(ui, "Project pages", |ui| {
            Pagination::new(&mut self.pagination_example, 8).show(ui);
            ui.label(format!("Page {} of 8", self.pagination_example + 1));
        });
    }

    fn spinner(&self, ui: &mut Ui) {
        example(ui, "Loading", |ui| {
            ui.horizontal(|ui| {
                ui.add(Spinner::new());
                ui.label("Loading projects…");
                ui.add(Spinner::new().size(26.0));
            });
        });
    }

    fn tooltips(&self, ui: &mut Ui) {
        example(ui, "Placement", |ui| {
            ui.horizontal_wrapped(|ui| {
                for (label, side) in [
                    ("Left", TooltipSide::Left),
                    ("Top", TooltipSide::Top),
                    ("Bottom", TooltipSide::Bottom),
                    ("Right", TooltipSide::Right),
                ] {
                    let anchor = ui.add(Button::new(label).variant(Variant::Outline));
                    Tooltip::show_at(&anchor, side, |ui| ui.label("Add to library"));
                }
            });
        });
    }

    fn dialogs(&mut self, ui: &mut Ui) {
        example(ui, "Edit profile", |ui| {
            ui.label(format!("{} · {}", self.profile.name, self.profile.username));
            let anchor = ui.add(Button::new("Open dialog"));
            if anchor.clicked() {
                self.profile_draft = self.profile.clone();
                self.dialog_open = true;
                self.focus_profile_name = true;
            }
            let mut save = false;
            Dialog::new(ui.scope_id().with("preview-dialog"), "Edit profile")
                .description("Make changes to your profile here. Click save when you're done.")
                .return_focus_to(anchor.id)
                .show_with_footer(
                    ui.ctx(),
                    &mut self.dialog_open,
                    |ui| {
                        ui.spacing_mut().text_edit_width = ui.available_width();
                        let name = ui.add(Input::new("Name", &mut self.profile_draft.name));
                        if self.focus_profile_name && !ui.is_sizing_pass() {
                            name.request_focus();
                            self.focus_profile_name = false;
                        }
                        ui.add(Input::new("Username", &mut self.profile_draft.username));
                    },
                    |ui| {
                        if ui.add(Button::new("Save changes")).clicked() {
                            save = true;
                            ui.close();
                        }
                        if ui
                            .add(Button::new("Cancel").variant(Variant::Outline))
                            .clicked()
                        {
                            ui.close();
                        }
                    },
                );
            if save {
                self.profile = self.profile_draft.clone();
            }
        });
    }
}
