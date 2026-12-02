use egui::{Response, RichText, Ui, Widget};

use crate::Theme;

use super::appearance::surface;

/// Inline status message with an optional destructive appearance.
pub struct Alert<'a> {
    title: &'a str,
    description: &'a str,
    destructive: bool,
}

impl<'a> Alert<'a> {
    pub fn new(title: &'a str, description: &'a str) -> Self {
        Self {
            title,
            description,
            destructive: false,
        }
    }
    pub fn destructive(mut self, yes: bool) -> Self {
        self.destructive = yes;
        self
    }
}

impl Widget for Alert<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let border = if self.destructive {
            t.destructive
        } else {
            t.border
        };
        surface(&theme, t.card, border)
            .show(ui, |ui| {
                ui.label(RichText::new(self.title).strong().color(t.card_foreground));
                ui.label(RichText::new(self.description).color(t.card_foreground));
            })
            .response
    }
}
