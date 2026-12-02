use egui_kittest::Harness;
use shadcn_egui_kit::{
    Badge, Theme, Variant,
    egui::{self, Ui},
};

fn show_badges(ui: &mut Ui) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.add_space(16.0);
        ui.horizontal_wrapped(|ui| {
            for (label, variant) in [
                ("Badge", Variant::Default),
                ("Secondary", Variant::Secondary),
                ("Destructive", Variant::Destructive),
                ("Outline", Variant::Outline),
            ] {
                let response = ui.add(Badge::new(label).variant(variant));
                assert_eq!(response.rect.height(), 20.0);
            }
        });
    });
}

#[test]
fn badge_variants_share_the_same_height() {
    Harness::builder()
        .with_size([350.0, 72.0])
        .with_context_setup(|ctx| Theme::default().apply(ctx, egui::ThemePreference::Light))
        .build_ui(show_badges)
        .run();
}

#[cfg(all(target_os = "linux", feature = "snapshots"))]
#[test]
fn nova_badges_snapshot() {
    Harness::builder()
        .with_size([350.0, 72.0])
        .with_theme(egui::Theme::Light)
        .with_context_setup(|ctx| Theme::default().apply(ctx, egui::ThemePreference::Light))
        .build_ui(show_badges)
        .snapshot("nova-badges-light");
}
