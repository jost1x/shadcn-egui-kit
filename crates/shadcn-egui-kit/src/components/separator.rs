use egui::{Response, Sense, Ui, Widget, vec2};

use crate::Theme;

/// Visual divider between content regions.
pub struct Separator {
    vertical: bool,
}

impl Separator {
    /// Creates a horizontal separator that fills the available width.
    pub const fn horizontal() -> Self {
        Self { vertical: false }
    }

    /// Creates a vertical separator sized to the current row height.
    pub const fn vertical() -> Self {
        Self { vertical: true }
    }
}

impl Default for Separator {
    fn default() -> Self {
        Self::horizontal()
    }
}

impl Widget for Separator {
    fn ui(self, ui: &mut Ui) -> Response {
        let (size, line_start, line_end) = if self.vertical {
            let height = ui.spacing().interact_size.y;
            (vec2(8.0, height), vec2(4.0, 0.0), vec2(4.0, height))
        } else {
            let width = ui.available_width().max(0.0);
            (vec2(width, 8.0), vec2(0.0, 4.0), vec2(width, 4.0))
        };
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        let theme = Theme::current(ui.ctx());
        let border = theme.tokens(ui.ctx()).border;
        ui.painter().line_segment(
            [rect.min + line_start, rect.min + line_end],
            egui::Stroke::new(1.0, border),
        );
        response
    }
}
