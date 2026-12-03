use std::{collections::BTreeSet, time::Duration};

use chrono::{Datelike, Days, Local};
use eframe::egui::{self, Ui};
use shadcn_egui_kit::{
    AlertDialog, Button, Calendar, CalendarDate, CalendarRange, Card, Combobox, ComboboxItem,
    ContextMenu, DropdownMenu, Empty, Icon, Input, MenuEntry, MenuItem, Popover, Progress, Sheet,
    SheetSide, SheetState, Skeleton, Table, TableColumn, TableSort, Toast, ToastKind, Toaster,
    Variant, Weekday,
};

use crate::catalog::Page;

pub(super) struct ComponentExamples {
    menu_action: Option<&'static str>,
    context_action: Option<&'static str>,
    show_archived: bool,
    alert_open: bool,
    alert_confirmed: bool,
    popover_text: String,
    combo_values: [usize; 8],
    combo_multiple: BTreeSet<usize>,
    combo_rtl: BTreeSet<usize>,
    calendars: CalendarExamples,
    sheet: SheetState,
    sheet_side: SheetSide,
    sheet_trigger: Option<egui::Id>,
    toasts: Toaster<()>,
    progress: f32,
    table_sort: Option<TableSort>,
    table_selected: BTreeSet<usize>,
}

impl Default for ComponentExamples {
    fn default() -> Self {
        Self {
            menu_action: None,
            context_action: None,
            show_archived: false,
            alert_open: false,
            alert_confirmed: false,
            popover_text: String::new(),
            combo_values: [usize::MAX; 8],
            combo_multiple: BTreeSet::from([0, 1, 2, 3, 4]),
            combo_rtl: BTreeSet::from([0]),
            calendars: CalendarExamples::default(),
            sheet: SheetState::default(),
            sheet_side: SheetSide::Right,
            sheet_trigger: None,
            toasts: Toaster::new(egui::Id::unique("component-demo-toasts")),
            progress: 0.64,
            table_sort: None,
            table_selected: BTreeSet::new(),
        }
    }
}

impl ComponentExamples {
    pub(super) fn show(&mut self, page: Page, ui: &mut Ui) {
        match page {
            Page::DropdownMenu => self.dropdown(ui),
            Page::ContextMenu => self.context_menu(ui),
            Page::AlertDialog => self.alert_dialog(ui),
            Page::Popover => self.popover(ui),
            Page::Sheet => self.sheet(ui),
            Page::Combobox => self.combobox(ui),
            Page::Calendar => self.calendars.show(ui),
            Page::Toast => self.toast(ui),
            Page::Empty => Self::empty(ui),
            Page::Skeleton => Self::skeleton(ui),
            Page::Progress => self.progress(ui),
            Page::Table => self.table(ui),
            _ => {}
        }
    }

    fn dropdown(&mut self, ui: &mut Ui) {
        Card::new("Project actions").show(ui, |ui| {
            let response = ui.add(Button::new("Open menu").variant(Variant::Outline));
            let items = [
                MenuEntry::Label("Project"),
                MenuItem::new("Edit project", "Edit project")
                    .icon(Icon::Settings)
                    .into(),
                MenuItem::new("Duplicate", "Duplicate")
                    .enabled(false)
                    .into(),
                MenuEntry::Separator,
                MenuItem::new("Show archived", "Show archived")
                    .checked(self.show_archived)
                    .into(),
                MenuItem::new("Archive project", "Archive project")
                    .destructive(true)
                    .into(),
            ];
            if let Some(action) = DropdownMenu::new(&response).show(&items) {
                if action == "Show archived" {
                    self.show_archived = !self.show_archived;
                }
                self.menu_action = Some(action);
            }
            if let Some(action) = self.menu_action {
                ui.label(action);
            }
        });
    }

    fn popover(&mut self, ui: &mut Ui) {
        Card::new("Inline editing").show(ui, |ui| {
            let trigger = ui.add(Button::new("Edit shortcut").variant(Variant::Outline));
            Popover::new(&trigger).show(|ui| {
                ui.add(
                    Input::new("Shortcut name", &mut self.popover_text).placeholder("Quick access"),
                );
                if ui.add(Button::new("Done")).clicked() {
                    ui.close();
                }
            });
            if !self.popover_text.is_empty() {
                ui.label(&self.popover_text);
            }
        });
    }

    fn context_menu(&mut self, ui: &mut Ui) {
        Card::new("Project actions").show(ui, |ui| {
            ui.label("Right-click or press Shift+F10 on the trigger.");
            let response = ui.add(Button::new("Context menu trigger").variant(Variant::Outline));
            let items = [
                MenuEntry::Label("Project"),
                MenuItem::new("Edit", "Edit").icon(Icon::Settings).into(),
                MenuItem::new("Duplicate", "Duplicate")
                    .enabled(false)
                    .into(),
                MenuEntry::Separator,
                MenuItem::new("Archive", "Archive").destructive(true).into(),
            ];
            if let Some(action) = ContextMenu::new(&response).show(&items) {
                self.context_action = Some(action);
            }
            if let Some(action) = self.context_action {
                ui.label(format!("Selected action: {action}"));
            }
        });
    }

    fn alert_dialog(&mut self, ui: &mut Ui) {
        Card::new("Destructive confirmation").show(ui, |ui| {
            let trigger = ui.add(Button::new("Delete draft").variant(Variant::Outline));
            if trigger.clicked() {
                self.alert_open = true;
                self.alert_confirmed = false;
            }
            if AlertDialog::new(
                ui.make_persistent_id("delete-draft"),
                "Delete draft?",
                "This will permanently delete the draft.",
            )
            .confirm_label("Delete")
            .destructive(true)
            .return_focus_to(trigger.id)
            .show(ui.ctx(), &mut self.alert_open)
            {
                self.alert_confirmed = true;
            }
            if self.alert_confirmed {
                ui.label("Draft deleted.");
            }
        });
    }

    fn sheet(&mut self, ui: &mut Ui) {
        Card::new("Placement").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (label, side) in [
                    ("Left", SheetSide::Left),
                    ("Right", SheetSide::Right),
                    ("Top", SheetSide::Top),
                    ("Bottom", SheetSide::Bottom),
                ] {
                    let trigger = ui.add(Button::new(label).variant(Variant::Outline));
                    if trigger.clicked() {
                        self.sheet_side = side;
                        self.sheet_trigger = Some(trigger.id);
                        self.sheet.set_open(true);
                    }
                }
            });
        });
        let mut sheet = Sheet::new(egui::Id::unique("sheet-demo"), "Project settings")
            .description("This panel uses the same drawer as the Sidebar.")
            .side(self.sheet_side);
        if let Some(trigger) = self.sheet_trigger {
            sheet = sheet.return_focus_to(trigger);
        }
        sheet.show(ui.ctx(), &mut self.sheet, |ui| {
            ui.add(Input::new("Project alias", &mut self.popover_text));
            if ui.add(Button::new("Done")).clicked() {
                ui.close_kind(egui::UiKind::Modal);
            }
        });
    }

    fn combobox(&mut self, ui: &mut Ui) {
        const FRAMEWORKS: &[&str] = &[
            "Astro", "Dioxus", "egui", "Iced", "Leptos", "React", "Slint", "Svelte", "Vue", "Yew",
        ];
        const MULTIPLE_FRAMEWORKS: &[&str] = &[
            "Next.js",
            "Nuxt.js",
            "SvelteKit",
            "Remix",
            "Astro",
            "Dioxus",
            "Leptos",
        ];
        const LANGUAGES: &[&str] = &["العربية", "الإنجليزية", "الإسبانية", "الفرنسية"];
        const ZONES: &[ComboboxItem<'_>] = &[
            ComboboxItem::new("Santiago").group("Americas"),
            ComboboxItem::new("Toronto").group("Americas"),
            ComboboxItem::new("Berlin").group("Europe"),
            ComboboxItem::new("Madrid").group("Europe"),
            ComboboxItem::new("Tokyo").group("Asia"),
        ];
        const PROJECTS: &[ComboboxItem<'_>] = &[
            ComboboxItem::new("Workspace")
                .detail("Engineering")
                .icon(Icon::Folder),
            ComboboxItem::new("Roadmap")
                .detail("Product")
                .icon(Icon::Folder),
            ComboboxItem::new("Archive")
                .detail("Read only")
                .icon(Icon::Folder)
                .enabled(false),
        ];
        let [basic, clear, groups, custom, invalid, auto, popup, addon] = &mut self.combo_values;
        Card::new("Editable field").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.add(
                        Combobox::new("Framework", basic, FRAMEWORKS)
                            .placeholder("Select a framework"),
                    );
                });
                ui.vertical(|ui| {
                    ui.add(
                        Combobox::new("Clearable framework", clear, FRAMEWORKS).show_clear(true),
                    );
                });
                ui.vertical(|ui| {
                    ui.add(Combobox::new("Auto-highlight", auto, FRAMEWORKS).auto_highlight(true));
                });
            });
        });
        ui.add_space(12.0);
        Card::new("Multiple selection").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.add(
                        Combobox::multiple(
                            "Frameworks",
                            &mut self.combo_multiple,
                            MULTIPLE_FRAMEWORKS,
                        )
                        .placeholder("Add a framework")
                        .width(320.0),
                    );
                });
                ui.vertical(|ui| {
                    ui.add(
                        Combobox::multiple("اللغات", &mut self.combo_rtl, LANGUAGES)
                            .placeholder("أضف لغة")
                            .width(320.0)
                            .rtl(true),
                    );
                });
            });
        });
        ui.add_space(12.0);
        Card::new("Groups and custom items").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.add(
                        Combobox::new("Timezone", groups, &[])
                            .items(ZONES)
                            .placeholder("Select a timezone"),
                    );
                });
                ui.vertical(|ui| {
                    ui.add(
                        Combobox::new("Project", custom, &[])
                            .items(PROJECTS)
                            .placeholder("Search projects…"),
                    );
                });
                ui.vertical(|ui| {
                    ui.add(
                        Combobox::new("Timezone with icon", addon, &[])
                            .items(ZONES)
                            .icon(Icon::Settings),
                    );
                });
            });
        });
        ui.add_space(12.0);
        Card::new("Invalid and disabled").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    let missing_value = *invalid == usize::MAX;
                    ui.add(
                        Combobox::new("Required framework", invalid, FRAMEWORKS)
                            .invalid(missing_value),
                    );
                });
                ui.vertical(|ui| {
                    let mut disabled = 1;
                    ui.add_enabled(
                        false,
                        Combobox::new("Locked framework", &mut disabled, FRAMEWORKS),
                    );
                });
            });
        });
        ui.add_space(12.0);
        Card::new("Search inside a popup").show(ui, |ui| {
            let button = ui.add(
                Button::new(
                    FRAMEWORKS
                        .get(*popup)
                        .copied()
                        .unwrap_or("Choose a framework"),
                )
                .variant(Variant::Outline),
            );
            Combobox::unlabelled(popup, FRAMEWORKS)
                .auto_highlight(true)
                .show_popup(&button);
        });
    }

    fn toast(&mut self, ui: &mut Ui) {
        Card::new("Notifications").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.add(Button::new("Success")).clicked() {
                    self.toasts.push(
                        Toast::new("Settings saved")
                            .kind(ToastKind::Success)
                            .description("Your preferences have been updated."),
                    );
                }
                if ui
                    .add(Button::new("With action").variant(Variant::Outline))
                    .clicked()
                {
                    self.toasts
                        .push(Toast::new("Draft archived").action("Undo", ()));
                }
                if ui
                    .add(Button::new("Persistent error").variant(Variant::Outline))
                    .clicked()
                {
                    self.toasts.push(
                        Toast::new("Connection unavailable")
                            .kind(ToastKind::Error)
                            .duration(None)
                            .description("Reopen this notification example to try again."),
                    );
                }
            });
        });
    }

    pub(super) fn notifications(&mut self, ctx: &egui::Context) {
        if !self.toasts.show(ctx).is_empty() {
            self.toasts
                .push(Toast::new("Draft restored").duration(Some(Duration::from_secs(3))));
        }
    }

    fn table(&mut self, ui: &mut Ui) {
        let records = [("Astro", 18), ("egui", 32), ("Leptos", 12)];
        let mut rows = [0, 1, 2];
        if let Some(sort) = self.table_sort {
            rows.sort_by(|&a, &b| {
                let order = if sort.column == 0 {
                    records[a].0.cmp(records[b].0)
                } else {
                    records[a].1.cmp(&records[b].1)
                };
                if sort.descending {
                    order.reverse()
                } else {
                    order
                }
            });
        }
        Card::new("Sortable rows with selection").show(ui, |ui| {
            Table::new(
                egui::Id::unique("table-demo"),
                &[
                    TableColumn::new("Framework").sortable(true),
                    TableColumn::new("Projects").sortable(true),
                ],
            )
            .striped(true)
            .show(
                ui,
                &rows,
                &mut self.table_sort,
                Some(&mut self.table_selected),
                |ui, row, col| {
                    let (name, count) = records[*row];
                    if col == 0 {
                        ui.label(name);
                    } else {
                        ui.label(count.to_string());
                    }
                },
            );
        });
    }

    fn empty(ui: &mut Ui) {
        Card::new("No results").show(ui, |ui| {
            Empty::new("Nothing in the archive")
                .icon(Icon::Folder)
                .description("Archived projects will appear here.")
                .show(ui, |_| ());
        });
    }

    fn skeleton(ui: &mut Ui) {
        Card::new("Loading profile").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add(Skeleton::new(egui::vec2(40.0, 40.0)).radius(20));
                ui.vertical(|ui| {
                    ui.add(Skeleton::new(egui::vec2(112.0, 14.0)));
                    ui.add(Skeleton::new(egui::vec2(80.0, 12.0)));
                });
            });
        });
    }

    fn progress(&mut self, ui: &mut Ui) {
        Card::new("Progress indicators").show(ui, |ui| {
            ui.add(shadcn_egui_kit::Slider::new(
                "Completion",
                &mut self.progress,
                0.0..=1.0,
            ));
            ui.add(Progress::new("Completion", self.progress).width(240.0));
            ui.label("Waiting for server");
            ui.add(Progress::indeterminate("Waiting for server").width(240.0));
        });
    }
}

struct CalendarExamples {
    months: [CalendarDate; 3],
    date: Option<CalendarDate>,
    dates: BTreeSet<CalendarDate>,
    range: Option<CalendarRange>,
}

impl Default for CalendarExamples {
    fn default() -> Self {
        let today = Local::now().date_naive();
        Self {
            months: [today; 3],
            date: Some(today),
            dates: BTreeSet::new(),
            range: Some(CalendarRange::new(today, today + Days::new(5))),
        }
    }
}

impl CalendarExamples {
    fn show(&mut self, ui: &mut Ui) {
        let today = Local::now().date_naive();
        let [single_month, range_month, multiple_month] = &mut self.months;
        let examples = |ui: &mut Ui| {
            ui.vertical(|ui| {
                Card::new("Single date").show(ui, |ui| {
                    ui.add(Calendar::new(single_month, &mut self.date).today(today));
                    ui.horizontal_wrapped(|ui| {
                        for (label, offset) in [("Today", 0), ("Tomorrow", 1), ("In a week", 7)] {
                            if ui
                                .add(Button::new(label).variant(Variant::Outline))
                                .clicked()
                            {
                                let day = today + Days::new(offset);
                                self.date = Some(day);
                                *single_month = day;
                            }
                        }
                    });
                });
            });
            ui.vertical(|ui| {
                Card::new("Date range").show(ui, |ui| {
                    ui.add(Calendar::range(range_month, &mut self.range).today(today));
                    let summary = match self.range {
                        Some(range) => match range.end() {
                            Some(end) => format!(
                                "{} – {}",
                                range.start().format("%b %-d"),
                                end.format("%b %-d")
                            ),
                            None => "Select an end date".to_owned(),
                        },
                        None => "Select a start date".to_owned(),
                    };
                    ui.label(summary);
                });
            });
            ui.vertical(|ui| {
                Card::new("Multiple dates").show(ui, |ui| {
                    ui.add(
                        Calendar::multiple(multiple_month, &mut self.dates)
                            .today(today)
                            .month_year_dropdown(today.year() - 10..=today.year() + 10)
                            .week_starts_on(Weekday::Mon)
                            .show_week_numbers(true)
                            .disabled(&|day| matches!(day.weekday(), Weekday::Sat | Weekday::Sun)),
                    );
                    ui.label("Weekends are unavailable.");
                });
            });
        };
        // The three cards and their padding take about 900 points at their natural size.
        if ui.available_width() >= 920.0 {
            ui.horizontal_top(examples);
        } else {
            ui.vertical(examples);
        }
    }
}
