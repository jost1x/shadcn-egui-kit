use egui_kittest::{Harness, kittest::Queryable};
use shadcn_egui_kit::{
    Button, Theme, Tooltip, TooltipSide, Variant,
    egui::{self, Align, Layout, ThemePreference},
};

fn harness_for(side: TooltipSide) -> Harness<'static, ()> {
    Harness::builder()
        .with_size([400.0, 240.0])
        .with_theme(egui::Theme::Light)
        .with_context_setup(|ctx| {
            Theme::default().apply(ctx, ThemePreference::Light);
            ctx.global_style_mut(|style| style.interaction.tooltip_delay = 0.0);
        })
        .build_ui(move |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.with_layout(Layout::top_down(Align::Center), |ui| {
                    ui.add_space(96.0);
                    let anchor = ui.add(Button::new("Library").variant(Variant::Outline));
                    Tooltip::show_at(&anchor, side, |ui| ui.label("Add to library"));
                });
            });
        })
}

#[test]
fn tooltip_honors_each_preferred_side() {
    for side in [
        TooltipSide::Left,
        TooltipSide::Top,
        TooltipSide::Bottom,
        TooltipSide::Right,
    ] {
        let mut harness = harness_for(side);
        harness.get_by_label("Library").hover();
        harness.run();

        let anchor = harness.get_by_label("Library").rect();
        let tooltip = harness.get_by_label("Add to library").rect();
        match side {
            TooltipSide::Left => assert!(tooltip.right() <= anchor.left()),
            TooltipSide::Top => assert!(tooltip.bottom() <= anchor.top()),
            TooltipSide::Bottom => assert!(tooltip.top() >= anchor.bottom()),
            TooltipSide::Right => assert!(tooltip.left() >= anchor.right()),
        }
    }
}

#[cfg(all(target_os = "linux", feature = "snapshots"))]
#[test]
fn nova_tooltip_snapshot() {
    let mut harness = harness_for(TooltipSide::Bottom);
    harness.get_by_label("Library").hover();
    harness.run();
    harness.snapshot("nova-tooltip-light");
}
