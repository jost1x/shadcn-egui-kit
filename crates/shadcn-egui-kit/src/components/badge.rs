use egui::{Color32, Response, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, vec2};

use crate::Theme;
use crate::theme::typography::medium_font;

use super::{Variant, appearance::role_colors};

const HEIGHT: u8 = 20;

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
        let (mut fill, fg, border) =
            role_colors(self.variant, theme.tokens(ui.ctx()), ui.visuals().dark_mode);
        if self.variant == Variant::Outline {
            fill = Color32::TRANSPARENT;
        }
        let galley = ui
            .painter()
            .layout_no_wrap(self.text.to_owned(), medium_font(ui, 12.0), fg);
        // 8 points of padding and a 1-point border on each side.
        let (rect, response) = ui.allocate_exact_size(
            vec2(galley.size().x + 18.0, f32::from(HEIGHT)),
            Sense::hover(),
        );
        response.widget_info(|| {
            WidgetInfo::labeled(egui::accesskit::Role::Label, response.enabled(), self.text)
        });
        if ui.is_rect_visible(rect) {
            let radius = theme.radius().nw.min(HEIGHT / 2);
            ui.painter().rect(
                rect,
                radius,
                fill,
                Stroke::new(1.0, border),
                StrokeKind::Inside,
            );
            ui.painter()
                .galley(rect.center() - galley.size() / 2.0, galley, fg);
        }
        response
    }
}
