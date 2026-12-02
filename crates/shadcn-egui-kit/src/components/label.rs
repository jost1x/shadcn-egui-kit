use egui::{Response, RichText, Ui, Widget};

/// Visible field or section label.
pub struct Label<'a>(&'a str);

impl<'a> Label<'a> {
    pub fn new(text: &'a str) -> Self {
        Self(text)
    }
}

impl Widget for Label<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.label(RichText::new(self.0).strong())
    }
}
