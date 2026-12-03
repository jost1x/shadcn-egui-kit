use eframe::egui::{self, Ui};
use shadcn_egui_kit::{
    Alert, Badge, Button, Card, Checkbox, Dialog, FormField, Icon, Input, RadioGroup, Select,
    SelectPosition, Size, Slider, Switch, Tabs, Textarea, Theme, Tooltip, TooltipSide, Variant,
};

use super::Gallery;

const VARIANTS: &[(&str, Variant)] = &[
    ("Default", Variant::Default),
    ("Secondary", Variant::Secondary),
    ("Destructive", Variant::Destructive),
    ("Outline", Variant::Outline),
    ("Ghost", Variant::Ghost),
    ("Link", Variant::Link),
];

impl Gallery {
    pub(super) fn overview(&mut self, ui: &mut Ui) {
        Card::new("Preview")
            .description("A compact settings screen built with the kit.")
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                Tabs::new(&mut self.tab, &["Profile", "Notifications"]).show(ui);
                ui.add_space(8.0);
                if self.tab == 0 {
                    ui.add(Input::new("Display name", &mut self.name).placeholder("Ada Lovelace"));
                    ui.add(
                        Textarea::new("Bio", &mut self.notes).placeholder("Tell us about yourself"),
                    );
                } else {
                    ui.add(Switch::new(
                        "Desktop notifications",
                        &mut self.notifications,
                    ));
                    ui.add(Checkbox::new("Weekly summary", &mut self.subscribed));
                }
                if ui.add(Button::new("Save changes")).clicked() {
                    self.clicks += 1;
                }
                if self.clicks > 0 {
                    ui.add(Badge::new("Saved").variant(Variant::Secondary));
                }
            });
        ui.add_space(12.0);
        Card::new("Chart palette").show(ui, |ui| {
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

    pub(super) fn actions(&mut self, ui: &mut Ui) {
        Card::new("Button").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for &(name, variant) in VARIANTS {
                    if ui.add(Button::new(name).variant(variant)).clicked() {
                        self.clicks += 1;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.add(Button::new("Small").size(Size::Small));
                ui.add(Button::new("Large").size(Size::Large));
                ui.add(Button::icon("Confirm", Icon::Check));
                ui.add_enabled(false, Button::new("Disabled"));
            });
            ui.label(format!("Variant activations: {}", self.clicks));
        });
    }

    pub(super) fn forms(&mut self, ui: &mut Ui) {
        Card::new("Profile form").show(ui, |ui| {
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
            FormField::new("Notes")
                .description("Add details that help others understand your profile.")
                .show(ui, |ui| {
                    ui.add(Textarea::unlabelled(&mut self.notes).placeholder("Add a note"))
                });
            FormField::new("Account plan")
                .description("This setting is managed by your administrator.")
                .enabled(false)
                .show(ui, |ui| {
                    let mut plan = 0;
                    ui.add(Select::unlabelled(&mut plan, &["Personal"]))
                });
        });
        ui.add_space(12.0);
        Card::new("Selection controls").show(ui, |ui| {
            ui.add(Checkbox::new("Weekly summary", &mut self.subscribed));
            ui.add(Switch::new(
                "Desktop notifications",
                &mut self.notifications,
            ));
            RadioGroup::new("Density", &mut self.density, &["Comfortable", "Compact"]).show(ui);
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
                Select::new(
                    "Fruit",
                    &mut self.fruit,
                    &["Apple", "Banana", "Blueberry", "Grapes", "Pineapple"],
                )
                .placeholder("Select a fruit")
                .group_label("Fruits")
                .width(192.0)
                .position(position),
            );
            ui.add(
                Slider::new("Volume", &mut self.amount, 0.0..=100.0)
                    .width(320.0)
                    .step_by(1.0),
            );
            ui.label(format!("{:.0}%", self.amount));
            let mut disabled_amount = 50.0;
            ui.add_enabled(
                false,
                Slider::new("Disabled volume", &mut disabled_amount, 0.0..=100.0).width(320.0),
            );
        });
    }

    pub(super) fn feedback(&self, ui: &mut Ui) {
        Card::new("Badge").show(ui, |ui| {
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
        ui.add_space(12.0);
        ui.add(
            Alert::new(
                "Settings saved",
                "Your preferences will be used the next time you open the gallery.",
            )
            .icon(Icon::CircleCheck),
        );
        ui.add(
            Alert::new(
                "Payment failed",
                "Your payment could not be processed. Please check your payment method and try again.",
            )
            .destructive(true)
            .icon(Icon::CircleAlert),
        );
    }

    pub(super) fn overlays(&mut self, ui: &mut Ui) {
        Card::new("Dialog and tooltip").show(ui, |ui| {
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
            let anchor = ui.add(Button::new("Open dialog"));
            Tooltip::show(&anchor, |ui| ui.label("Open the profile editor"));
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
