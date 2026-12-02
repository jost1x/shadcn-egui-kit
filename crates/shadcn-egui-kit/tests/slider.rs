use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use shadcn_egui_kit::{
    Slider, Theme,
    egui::{self, Key, ThemePreference, Ui, pos2},
};

struct Values {
    volume: f32,
    disabled: f32,
}

fn show_sliders(ui: &mut Ui, values: &mut Values) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.add(
            Slider::new("Volume", &mut values.volume, 0.0..=100.0)
                .width(240.0)
                .step_by(1.0),
        );
        ui.add_enabled(
            false,
            Slider::new("Muted", &mut values.disabled, 0.0..=100.0).width(240.0),
        );
    });
}

fn sliders(mode: egui::Theme) -> Harness<'static, Values> {
    Harness::builder()
        .with_size([300.0, 125.0])
        .with_theme(mode)
        .with_context_setup(move |ctx| Theme::default().apply(ctx, ThemePreference::from(mode)))
        .build_ui_state(
            show_sliders,
            Values {
                volume: 45.0,
                disabled: 25.0,
            },
        )
}

#[test]
fn slider_tracks_the_pointer_and_keyboard() {
    let mut harness = sliders(egui::Theme::Light);
    let volume = harness.get_by_label("Volume");
    let rect = volume.rect();
    assert_eq!(rect.width(), 240.0);
    assert_eq!(volume.accesskit_node().data().numeric_value(), Some(45.0));
    volume.focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(harness.state().volume, 46.0);

    let start = rect.center();
    let end = pos2(rect.right() - 2.0, start.y);
    harness.hover_at(start);
    harness.drag_at(start);
    harness.run();
    harness.hover_at(end);
    harness.run();
    harness.drop_at(end);
    harness.run();
    assert_eq!(harness.state().volume, 100.0);

    let muted = harness.get_by_label("Muted");
    assert!(muted.accesskit_node().is_disabled());
    let end = pos2(muted.rect().right() - 2.0, muted.rect().center().y);
    harness.hover_at(end);
    harness.drag_at(end);
    harness.run();
    harness.drop_at(end);
    harness.run();
    assert_eq!(harness.state().disabled, 25.0);
}

#[cfg(all(target_os = "linux", feature = "snapshots"))]
#[test]
fn nova_slider_snapshots() {
    let mut results = egui_kittest::SnapshotResults::new();
    for (mode, name) in [
        (egui::Theme::Light, "nova-slider-light"),
        (egui::Theme::Dark, "nova-slider-dark"),
    ] {
        let mut harness = sliders(mode);
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
}
