use std::ops::RangeInclusive;

use egui::{Response, Ui, Widget};

use crate::Theme;

use super::appearance::focus;

/// Labeled numeric slider.
pub struct Slider<'a> {
    label: &'a str,
    value: &'a mut f32,
    range: RangeInclusive<f32>,
}

impl<'a> Slider<'a> {
    pub fn new(label: &'a str, value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            label,
            value,
            range,
        }
    }
}
impl Widget for Slider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        ui.scope(|ui| {
            ui.visuals_mut().slider_trailing_fill = true;
            let r = ui.add(
                egui::Slider::new(self.value, self.range)
                    .text(self.label)
                    .show_value(false),
            );
            focus(ui, &r, t, theme.radius());
            r
        })
        .inner
    }
}
