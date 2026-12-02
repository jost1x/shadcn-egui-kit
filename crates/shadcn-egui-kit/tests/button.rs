#[cfg(all(target_os = "linux", feature = "snapshots"))]
use egui_kittest::Harness;
use shadcn_egui_kit::{
    BaseColor, Button, ColorTheme, Theme,
    egui::{self, Color32, Rect, Shape, ThemePreference},
};
#[cfg(all(target_os = "linux", feature = "snapshots"))]
use shadcn_egui_kit::{Variant, egui::Ui};

fn button_fill(shapes: &[egui::epaint::ClippedShape], rect: Rect) -> Color32 {
    shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Rect(shape) if shape.rect == rect => Some(shape.fill),
            _ => None,
        })
        .expect("button background should be painted")
}

#[test]
fn default_button_updates_when_the_theme_changes() {
    let ctx = egui::Context::default();
    for (theme, preference) in [
        (Theme::default(), ThemePreference::Light),
        (Theme::default(), ThemePreference::Dark),
        (
            Theme::nova(BaseColor::Neutral, ColorTheme::Blue),
            ThemePreference::Dark,
        ),
    ] {
        let expected = match preference {
            ThemePreference::Light => theme.light.primary,
            ThemePreference::Dark => theme.dark.primary,
            ThemePreference::System => unreachable!(),
        };
        theme.apply(&ctx, preference);
        let mut rect = Rect::NOTHING;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            rect = ui.add(Button::new("Save changes")).rect;
        });
        assert_eq!(button_fill(&output.shapes, rect), expected);
        output.textures_delta.clear();
    }
}

#[cfg(all(target_os = "linux", feature = "snapshots"))]
fn show_buttons(ui: &mut Ui) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.add_space(16.0);
        ui.horizontal_wrapped(|ui| {
            for (label, variant) in [
                ("Default", Variant::Default),
                ("Secondary", Variant::Secondary),
                ("Destructive", Variant::Destructive),
                ("Outline", Variant::Outline),
                ("Ghost", Variant::Ghost),
                ("Link", Variant::Link),
            ] {
                ui.add(Button::new(label).variant(variant));
            }
        });
    });
}

#[cfg(all(target_os = "linux", feature = "snapshots"))]
#[test]
fn nova_button_themes_snapshot() {
    let mut results = egui_kittest::SnapshotResults::new();
    for (name, mode, accent) in [
        (
            "nova-buttons-neutral-light",
            ThemePreference::Light,
            ColorTheme::Neutral,
        ),
        (
            "nova-buttons-neutral-dark",
            ThemePreference::Dark,
            ColorTheme::Neutral,
        ),
        (
            "nova-buttons-blue-dark",
            ThemePreference::Dark,
            ColorTheme::Blue,
        ),
    ] {
        let egui_theme = if mode == ThemePreference::Light {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        };
        let mut harness = Harness::builder()
            .with_size([560.0, 96.0])
            .with_theme(egui_theme)
            .with_context_setup(move |ctx| Theme::nova(BaseColor::Neutral, accent).apply(ctx, mode))
            .build_ui(show_buttons);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
}
