use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use shadcn_egui_kit::{
    Alert, Icon, Theme,
    egui::{self, ThemePreference, Ui},
};

fn show_alerts(ui: &mut Ui) {
    egui::CentralPanel::default().show(ui, |ui| {
        ui.set_width(448.0);
        ui.add(
            Alert::new(
                "Account updated successfully",
                "Your profile information has been saved. Changes will be reflected immediately.",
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
    });
}

#[test]
fn alerts_use_the_alert_accessibility_role() {
    let harness = Harness::builder()
        .with_size([480.0, 200.0])
        .with_context_setup(|ctx| Theme::default().apply(ctx, ThemePreference::Light))
        .build_ui(show_alerts);

    for label in [
        "Account updated successfully Your profile information has been saved. Changes will be reflected immediately.",
        "Payment failed Your payment could not be processed. Please check your payment method and try again.",
    ] {
        let node = harness.get_by_role_and_label(egui::accesskit::Role::Alert, label);
        assert_eq!(node.accesskit_node().role(), egui::accesskit::Role::Alert);
    }
}

#[cfg(all(target_os = "linux", feature = "snapshots"))]
#[test]
fn nova_alerts_snapshot() {
    Harness::builder()
        .with_size([480.0, 200.0])
        .with_theme(egui::Theme::Light)
        .with_context_setup(|ctx| Theme::default().apply(ctx, ThemePreference::Light))
        .build_ui(show_alerts)
        .snapshot("nova-alerts-light");
}
