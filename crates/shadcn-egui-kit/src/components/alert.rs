use egui::{Margin, Response, RichText, Sense, Stroke, Ui, Widget, WidgetInfo, vec2};

use crate::Theme;
use crate::theme::typography::{BODY_SIZE, medium_font};

use super::Icon;

/// Inline status message with an optional destructive appearance.
pub struct Alert<'a> {
    title: &'a str,
    description: &'a str,
    destructive: bool,
    icon: Option<Icon>,
}

impl<'a> Alert<'a> {
    pub fn new(title: &'a str, description: &'a str) -> Self {
        Self {
            title,
            description,
            destructive: false,
            icon: None,
        }
    }

    pub fn destructive(mut self, yes: bool) -> Self {
        self.destructive = yes;
        self
    }

    /// Adds a leading icon to the alert.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
}

impl Widget for Alert<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let (title_color, description_color) = if self.destructive {
            (t.destructive, t.destructive.gamma_multiply(0.9))
        } else {
            (t.card_foreground, t.muted_foreground)
        };

        let response = egui::Frame::NONE
            .fill(t.card)
            .stroke(Stroke::new(1.0, t.border))
            .corner_radius(theme.radius())
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(8.0, 2.0);

                let content = |ui: &mut Ui| {
                    ui.label(
                        RichText::new(self.title)
                            .font(medium_font(ui, BODY_SIZE))
                            .color(title_color),
                    );
                    ui.label(RichText::new(self.description).color(description_color));
                };

                if let Some(icon) = self.icon {
                    ui.horizontal_top(|ui| {
                        let (icon_rect, _) =
                            ui.allocate_exact_size(vec2(16.0, 18.0), Sense::hover());
                        icon.paint(
                            ui,
                            icon_rect.translate(vec2(0.0, 2.0)).center(),
                            title_color,
                        );
                        ui.vertical(content);
                    });
                } else {
                    content(ui);
                }
            })
            .response;
        response.widget_info(|| {
            WidgetInfo::labeled(
                egui::accesskit::Role::Alert,
                true,
                format!("{} {}", self.title, self.description),
            )
        });
        response
    }
}
