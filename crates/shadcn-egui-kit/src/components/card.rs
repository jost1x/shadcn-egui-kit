use egui::{RichText, Ui};

use crate::Theme;
use crate::theme::typography::{TITLE_SIZE, medium_font};

use super::appearance::surface;

/// Bordered surface with optional heading.
pub struct Card<'a> {
    title: &'a str,
    description: Option<&'a str>,
}

impl<'a> Card<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: None,
        }
    }
    pub fn description(mut self, text: &'a str) -> Self {
        self.description = Some(text);
        self
    }
    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        surface(&theme, t.card, t.border).show(ui, |ui| {
            ui.visuals_mut().override_text_color = Some(t.card_foreground);
            ui.heading(RichText::new(self.title).font(medium_font(ui, TITLE_SIZE)));
            if let Some(description) = self.description {
                ui.label(RichText::new(description).color(t.muted_foreground));
            }
            body(ui)
        })
    }
}
