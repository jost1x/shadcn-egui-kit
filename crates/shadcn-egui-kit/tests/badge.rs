use egui_kittest::Harness;
use shadcn_egui_kit::{
    Badge, Theme, Variant,
    egui::{self, CornerRadius, Shape, Ui},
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

#[test]
fn badge_updates_its_radius_when_the_theme_changes() {
    let ctx = egui::Context::default();
    for (selected, expected) in [(10, 10), (4, 4), (0, 0), (24, 10)] {
        let theme = Theme::default().with_radius(selected);
        theme.apply(&ctx, egui::ThemePreference::Light);
        let mut badge_rect = egui::Rect::NOTHING;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            badge_rect = ui.add(Badge::new("Status")).rect;
        });
        output.textures_delta.clear();
        let badge_shape = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                Shape::Rect(shape) if shape.rect == badge_rect => Some(shape),
                _ => None,
            })
            .expect("badge background should be painted");
        assert_eq!(badge_shape.corner_radius, CornerRadius::same(expected));
    }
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
