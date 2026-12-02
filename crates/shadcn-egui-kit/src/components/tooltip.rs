use egui::{Response, Ui};

use crate::Theme;

/// Supplemental information attached to a widget.
pub struct Tooltip;
impl Tooltip {
    pub fn show<R>(
        anchor: &Response,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> Option<egui::InnerResponse<R>> {
        let theme = Theme::current(&anchor.ctx);
        let tooltip = if anchor.has_focus() {
            egui::Tooltip::for_widget(anchor)
        } else if anchor.enabled() {
            egui::Tooltip::for_enabled(anchor)
        } else {
            egui::Tooltip::for_disabled(anchor)
        };
        tooltip.show(|ui| {
            let t = theme.tokens(ui.ctx());
            ui.visuals_mut().override_text_color = Some(t.popover_foreground);
            body(ui)
        })
    }
}
