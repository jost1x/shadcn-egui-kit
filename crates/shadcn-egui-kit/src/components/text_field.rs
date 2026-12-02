use egui::{Align2, Response, RichText, Ui, Widget, vec2};

use crate::Theme;

use super::{
    Label,
    appearance::{focus, invalid_border},
};

/// Single or multiline editable text. Labels remain visible while typing.
pub struct TextField<'a, const MULTILINE: bool> {
    label: Option<&'a str>,
    text: &'a mut String,
    placeholder: &'a str,
    invalid: bool,
}

/// Single-line text input.
pub type Input<'a> = TextField<'a, false>;
/// Multiline text input.
pub type Textarea<'a> = TextField<'a, true>;

impl<'a, const M: bool> TextField<'a, M> {
    pub fn new(label: &'a str, text: &'a mut String) -> Self {
        Self {
            label: Some(label),
            ..Self::unlabelled(text)
        }
    }

    /// Use with a `FormField` or link the response to another accessible label.
    pub fn unlabelled(text: &'a mut String) -> Self {
        Self {
            label: None,
            text,
            placeholder: "",
            invalid: false,
        }
    }
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl<const M: bool> Widget for TextField<'_, M> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let label = self.label.map(|label| ui.add(Label::new(label)));
        ui.scope(|ui| {
            if self.invalid {
                invalid_border(ui, t.destructive);
            }
            let edit = if M {
                egui::TextEdit::multiline(self.text).desired_rows(3)
            } else {
                egui::TextEdit::singleline(self.text).align(Align2::LEFT_CENTER)
            };
            let mut r = ui.add(edit.hint_text(self.placeholder).min_size(vec2(0.0, 30.0)));
            if let Some(label) = label {
                r = r.labelled_by(label.id);
            }
            if self.invalid {
                let error = ui.label(RichText::new("Invalid value").color(t.destructive));
                ui.ctx().accesskit_node_builder(r.id, |node| {
                    node.set_invalid(egui::accesskit::Invalid::True);
                    node.set_described_by(vec![error.id.accesskit_id()]);
                });
            }
            focus(ui, &r, t, theme.radius());
            r
        })
        .inner
    }
}
