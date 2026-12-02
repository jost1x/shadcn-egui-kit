use egui::{Response, RichText, Ui, accesskit::Invalid};

use crate::Theme;

use super::{Label, appearance::invalid_border};

/// Adds an accessible label, help text and validation message to one control.
///
/// The caller validates the value and provides an error when appropriate.
/// Return the control's response from the closure so the field can label it.
pub struct FormField<'a> {
    label: &'a str,
    description: Option<&'a str>,
    error: Option<&'a str>,
    enabled: bool,
}

impl<'a> FormField<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            description: None,
            error: None,
            enabled: true,
        }
    }

    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    pub fn error(mut self, error: impl Into<Option<&'a str>>) -> Self {
        self.error = error.into();
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Renders one control, such as an unlabelled kit widget or an egui widget.
    pub fn show(self, ui: &mut Ui, control: impl FnOnce(&mut Ui) -> Response) -> Response {
        let theme = Theme::current(ui.ctx());
        let tokens = theme.tokens(ui.ctx());
        ui.add_enabled_ui(self.enabled, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            let label = ui.add(Label::new(self.label));
            let response = ui
                .scope(|ui| {
                    if self.error.is_some() {
                        invalid_border(ui, tokens.destructive);
                    }
                    control(ui)
                })
                .inner
                .labelled_by(label.id);

            let description = self.description.map(|text| {
                ui.label(RichText::new(text).color(tokens.muted_foreground))
                    .id
                    .accesskit_id()
            });
            let error = self.error.map(|text| {
                ui.label(RichText::new(text).color(tokens.destructive))
                    .id
                    .accesskit_id()
            });
            if description.is_some() || error.is_some() {
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    if error.is_some() {
                        node.set_invalid(Invalid::True);
                    }
                    for id in description.into_iter().chain(error) {
                        node.push_described_by(id);
                    }
                });
            }
            response
        })
        .inner
    }
}
