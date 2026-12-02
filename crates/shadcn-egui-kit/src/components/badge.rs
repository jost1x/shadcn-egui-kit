use egui::{Response, RichText, Stroke, Ui, Widget};

use crate::Theme;

use super::{Variant, appearance::role_colors};

/// Compact status label.
pub struct Badge<'a> {
    text: &'a str,
    variant: Variant,
}

impl<'a> Badge<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            variant: Variant::Default,
        }
    }
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }
}
impl Widget for Badge<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let (fill, fg, border) = role_colors(self.variant, theme.tokens(ui.ctx()));
        egui::Frame::NONE
            .fill(fill)
            .stroke(Stroke::new(1.0, border))
            .corner_radius(12)
            .inner_margin(egui::Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.label(RichText::new(self.text).color(fg).size(12.0))
            })
            .inner
    }
}
