use egui::{Key, Modifiers, Response, Ui, Widget};

use crate::Theme;

use super::{Icon, Label, appearance::focus};

/// Single-choice dropdown. Empty option lists produce a disabled control.
pub struct Select<'a> {
    label: Option<&'a str>,
    value: &'a mut usize,
    options: &'a [&'a str],
}

impl<'a> Select<'a> {
    pub fn new(label: &'a str, value: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self {
            label: Some(label),
            ..Self::unlabelled(value, options)
        }
    }

    /// Use with a `FormField` or link the response to another accessible label.
    pub fn unlabelled(value: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self {
            label: None,
            value,
            options,
        }
    }
}
impl Widget for Select<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let label = self.label.map(|label| ui.add(Label::new(label)));
        let id_salt = label.as_ref().map_or_else(
            || {
                let id = ui.next_auto_id();
                ui.skip_ahead_auto_ids(1);
                id
            },
            |label| label.id,
        );
        let selected = self.options.get(*self.value).copied().unwrap_or("Select…");
        let mut changed = false;
        let mut picked = false;
        let mut r = ui
            .add_enabled_ui(!self.options.is_empty(), |ui| {
                let trigger = ui.make_persistent_id(id_salt);
                let was_open = egui::ComboBox::is_open(ui.ctx(), trigger);
                egui::ComboBox::from_id_salt(id_salt)
                    .selected_text(selected)
                    .icon(|ui, rect, visuals, _| {
                        Icon::ChevronDown.paint(ui, rect.center(), visuals.fg_stroke.color)
                    })
                    .show_ui(ui, |ui| {
                        // Let native rows use their interaction and selection
                        // foregrounds instead of the global body text color.
                        let visuals = ui.visuals_mut();
                        visuals.override_text_color = None;
                        visuals.widgets.inactive.fg_stroke.color = t.popover_foreground;
                        let mut entries = Vec::with_capacity(self.options.len());
                        for (index, &option) in self.options.iter().enumerate() {
                            let entry = ui.selectable_label(index == *self.value, option);
                            if entry.clicked() {
                                changed = *self.value != index;
                                *self.value = index;
                                picked = true;
                                ui.close();
                            }
                            entries.push(entry);
                        }
                        if entries.is_empty() {
                            return;
                        }
                        let focused = entries.iter().position(Response::has_focus);
                        let start = focused.unwrap_or((*self.value).min(entries.len() - 1));
                        let next = ui.input_mut(|input| {
                            if input.consume_key(Modifiers::NONE, Key::ArrowDown) {
                                Some((start + 1) % entries.len())
                            } else if input.consume_key(Modifiers::NONE, Key::ArrowUp) {
                                Some((start + entries.len() - 1) % entries.len())
                            } else {
                                None
                            }
                        });
                        if let Some(next) = next.or((!was_open).then_some(start)) {
                            ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
                            entries[next].request_focus();
                        }
                        if let Some(next) = next {
                            entries[next].scroll_to_me(None);
                        }
                    })
                    .response
            })
            .inner;
        if let Some(label) = label {
            r = r.labelled_by(label.id);
        }
        if changed {
            r.mark_changed();
        }
        if picked {
            r.request_focus();
        }
        focus(ui, &r, t, theme.radius());
        r
    }
}
