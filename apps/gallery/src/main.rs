use eframe::egui::{self, Ui};
use shadcn_egui_kit::Tabs;

mod preferences;
mod sections;

use preferences::Preferences;

const SECTIONS: &[&str] = &["Overview", "Actions", "Forms", "Feedback", "Overlays"];

#[derive(Default)]
struct Gallery {
    preferences: Preferences,
    section: usize,
    tab: usize,
    name: String,
    notes: String,
    email: String,
    subscribed: bool,
    notifications: bool,
    density: usize,
    fruit: usize,
    align_select_item: bool,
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
        Self {
            preferences,
            fruit: usize::MAX,
            align_select_item: true,
            amount: 45.0,
            ..Self::default()
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_max_width(960.0);
                ui.add_space(12.0);
                ui.heading("shadcn-egui-kit");
                ui.label("Nova component gallery");
                ui.add_space(12.0);
                self.preferences.show(ui);
                ui.separator();
                Tabs::new(&mut self.section, SECTIONS).show(ui);
                ui.add_space(12.0);
                match self.section {
                    1 => self.actions(ui),
                    2 => self.forms(ui),
                    3 => self.feedback(ui),
                    4 => self.overlays(ui),
                    _ => self.overview(ui),
                }
            });
        });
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
