use egui::{Key, Modifiers, Response, Ui};

use crate::Theme;

use super::{Button, Label, Variant, appearance::focus};

/// An exclusive vertical list of radio choices.
pub struct RadioGroup<'a> {
    label: &'a str,
    value: &'a mut usize,
    options: &'a [&'a str],
}

impl<'a> RadioGroup<'a> {
    pub fn new(label: &'a str, value: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self {
            label,
            value,
            options,
        }
    }
    pub fn show(self, ui: &mut Ui) -> Response {
        ui.add(Label::new(self.label));
        choices(ui, self.value, self.options, false)
    }
}

/// A horizontal tab list. The caller renders the selected panel.
pub struct Tabs<'a> {
    value: &'a mut usize,
    options: &'a [&'a str],
}

impl<'a> Tabs<'a> {
    pub fn new(value: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { value, options }
    }
    pub fn show(self, ui: &mut Ui) -> Response {
        choices(ui, self.value, self.options, true)
    }
}

fn choices(ui: &mut Ui, value: &mut usize, options: &[&str], tabs: bool) -> Response {
    let theme = Theme::current(ui.ctx());
    let t = theme.tokens(ui.ctx());
    let render = |ui: &mut Ui| {
        let mut focused = None;
        let mut responses = Vec::new();
        let old = *value;
        for (index, &label) in options.iter().enumerate() {
            let response = if tabs {
                Button::new(label)
                    .variant(if index == *value {
                        Variant::Default
                    } else {
                        Variant::Ghost
                    })
                    .render(ui, egui::accesskit::Role::Tab, Some(index == *value))
            } else {
                let response = ui.radio(index == *value, label);
                focus(ui, &response, t, theme.radius());
                response
            };
            if response.clicked() {
                *value = index;
            }
            if response.has_focus() {
                focused = Some(index);
            }
            responses.push(response);
        }
        if let Some(index) = focused {
            let (back, forward) = if tabs {
                (Key::ArrowLeft, Key::ArrowRight)
            } else {
                (Key::ArrowUp, Key::ArrowDown)
            };
            let next = ui.input_mut(|input| {
                if input.consume_key(Modifiers::NONE, back) {
                    Some((index + options.len() - 1) % options.len())
                } else if input.consume_key(Modifiers::NONE, forward) {
                    Some((index + 1) % options.len())
                } else {
                    None
                }
            });
            if let Some(next) = next {
                *value = next;
                ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
                responses[next].request_focus();
            }
        }
        let combined = responses.into_iter().reduce(|a, b| a | b);
        (combined, old != *value)
    };
    let group = if tabs {
        ui.horizontal_wrapped(render)
    } else {
        ui.vertical(render)
    };
    ui.ctx().accesskit_node_builder(group.response.id, |node| {
        node.set_role(if tabs {
            egui::accesskit::Role::TabList
        } else {
            egui::accesskit::Role::RadioGroup
        });
    });
    let (children, changed) = group.inner;
    let mut response = children.unwrap_or(group.response);
    if changed {
        response.mark_changed();
    }
    response
}
