use egui::{Align2, Frame, Response, RichText, Stroke, StrokeKind, Ui, Widget, vec2};

use crate::Theme;

use super::{Label, appearance::invalid_border};

const HALO_WIDTH: f32 = 3.0;
// Leave one extra point for the antialiased edge at the clip boundary.
const HALO_CLEARANCE: i8 = 4;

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
            let radius = theme.radius();
            let frame = Frame::NONE
                .fill(ui.visuals().text_edit_bg_color())
                .corner_radius(radius)
                .inner_margin(ui.spacing().button_padding);
            let mut r = Frame::NONE
                .inner_margin(HALO_CLEARANCE)
                .show(ui, |ui| {
                    let field = ui.add(
                        edit.frame(frame)
                            .hint_text(self.placeholder)
                            .min_size(vec2(0.0, 30.0)),
                    );
                    let invalid = ui.visuals().widgets.inactive.bg_stroke.color == t.destructive;
                    let halo = if !field.enabled() {
                        None
                    } else if invalid {
                        let alpha = if ui.visuals().dark_mode { 0.4 } else { 0.2 };
                        Some((t.destructive, alpha))
                    } else if field.has_focus() {
                        Some((t.ring, 0.5))
                    } else {
                        None
                    };
                    let border = halo.map_or_else(
                        || ui.style().interact(&field).bg_stroke,
                        |(color, _)| Stroke::new(1.0, color),
                    );
                    ui.painter()
                        .rect_stroke(field.rect, radius, border, StrokeKind::Inside);
                    if let Some((color, alpha)) = halo {
                        ui.painter().rect_stroke(
                            field.rect,
                            radius,
                            Stroke::new(HALO_WIDTH, color.gamma_multiply(alpha)),
                            StrokeKind::Outside,
                        );
                    }
                    field
                })
                .inner;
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
            r
        })
        .inner
    }
}
