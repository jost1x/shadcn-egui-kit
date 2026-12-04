use eframe::egui::{self, Ui};
use shadcn_egui_kit::{Button, Sidebar, SidebarRegion, SidebarState, Variant};

mod catalog;
mod component_examples;
mod preferences;
mod projects;
mod sections;
mod sidebar_demo;

use catalog::{Page, chrome_frame};
use preferences::Preferences;
use sidebar_demo::SidebarDemo;

#[derive(Default)]
struct Gallery {
    preferences: Preferences,
    page: Page,
    catalog: SidebarState,
    sidebar_demo: SidebarDemo,
    projects: projects::Projects,
    component_examples: component_examples::ComponentExamples,
    show_theme: bool,
    tabs_example: usize,
    toggle_example: bool,
    toggle_group_example: usize,
    collapsible_example: bool,
    accordion_example: Option<usize>,
    pagination_example: usize,
    breadcrumb_dropdown: usize,
    breadcrumb_target: Option<usize>,
    overview_tab: usize,
    overview_saved: bool,
    name: String,
    notes: String,
    email: String,
    input_example: String,
    label_example: String,
    textarea_example: String,
    subscribed: bool,
    notifications: bool,
    density: usize,
    fruit: usize,
    align_select_item: bool,
    avatar_photo: Option<egui::TextureHandle>,
    amount: f32,
    clicks: u32,
    dialog_open: bool,
    focus_profile_name: bool,
    profile: Profile,
    profile_draft: Profile,
}

#[derive(Clone)]
struct Profile {
    name: String,
    username: String,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: "Pedro Duarte".into(),
            username: "@peduarte".into(),
        }
    }
}

impl Gallery {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let preferences = Preferences::load(cc.storage);
        preferences.apply(&cc.egui_ctx);
        let avatar_photo =
            eframe::icon_data::from_png_bytes(include_bytes!("../assets/avatar-demo.png"))
                .ok()
                .map(|photo| {
                    cc.egui_ctx.load_texture(
                        "gallery-avatar",
                        egui::ColorImage::from_rgba_unmultiplied(
                            [photo.width as usize, photo.height as usize],
                            &photo.rgba,
                        ),
                        egui::TextureOptions::LINEAR,
                    )
                });
        Self {
            preferences,
            avatar_photo,
            email: "alex@".into(),
            fruit: usize::MAX,
            align_select_item: true,
            amount: 45.0,
            pagination_example: 1,
            ..Self::default()
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let frame = chrome_frame(ui);
        let catalog = Sidebar::new(egui::Id::unique("gallery-catalog")).width(184.0);
        if self.page != Page::Sidebar || self.catalog.is_drawer_open() {
            catalog.handle_shortcut(ui, &mut self.catalog);
        }
        egui::Panel::top("gallery-header")
            .show_separator_line(false)
            .frame(frame)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    catalog.trigger(ui, &mut self.catalog);
                    ui.heading("shadcn-egui-kit");
                    if ui
                        .add(Button::new("Theme settings").variant(if self.show_theme {
                            Variant::Secondary
                        } else {
                            Variant::Outline
                        }))
                        .clicked()
                    {
                        self.show_theme = !self.show_theme;
                    }
                });
                if self.show_theme {
                    ui.add_space(8.0);
                    self.preferences.show(ui);
                }
            });

        catalog.show(ui, &mut self.catalog, |ui, view, region| {
            if region == SidebarRegion::Content {
                self.page.sidebar(ui, view);
            }
        });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(self.page)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let width = ui.available_width().min(720.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(width, 0.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.add_space(12.0);
                                ui.heading(self.page.title());
                                ui.add_space(12.0);
                                self.show_examples(ui);
                                ui.add_space(12.0);
                            },
                        );
                    });
                });
        });
        match self.page {
            Page::Projects => self.projects.notifications(ui.ctx()),
            Page::Toast => self.component_examples.notifications(ui.ctx()),
            _ => {}
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.preferences.save(storage);
    }

    fn persist_egui_memory(&self) -> bool {
        false
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "shadcn-egui-kit",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1040.0, 760.0])
                .with_min_inner_size([420.0, 360.0])
                .with_app_id("shadcn-egui-kit-gallery"),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(Gallery::new(cc)))),
    )
}
