use egui::{
    Align2, Key, Modifiers, RectAlign, Response, Role, ScrollArea, Sense, TextStyle, Ui,
    WidgetInfo, pos2, vec2,
};

use crate::Theme;

use super::{Icon, popover};

/// One entry in a dropdown. The application owns the values and checked state.
pub enum MenuEntry<'a, T> {
    Item(MenuItem<'a, T>),
    Label(&'a str),
    Separator,
}

pub struct MenuItem<'a, T> {
    label: &'a str,
    value: T,
    icon: Option<Icon>,
    shortcut: Option<&'a str>,
    enabled: bool,
    destructive: bool,
    checked: Option<bool>,
}

impl<'a, T> MenuItem<'a, T> {
    pub fn new(label: &'a str, value: T) -> Self {
        Self {
            label,
            value,
            icon: None,
            shortcut: None,
            enabled: true,
            destructive: false,
            checked: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn shortcut(mut self, hint: &'a str) -> Self {
        self.shortcut = Some(hint);
        self
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }
}

impl<'a, T> From<MenuItem<'a, T>> for MenuEntry<'a, T> {
    fn from(item: MenuItem<'a, T>) -> Self {
        Self::Item(item)
    }
}

/// An action menu with keyboard traversal across enabled items.
pub struct DropdownMenu<'a> {
    anchor: &'a Response,
    width: f32,
    align: RectAlign,
}

impl<'a> DropdownMenu<'a> {
    pub fn new(anchor: &'a Response) -> Self {
        Self {
            anchor,
            width: 184.0,
            align: RectAlign::BOTTOM_START,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(80.0);
        self
    }
    pub fn align(mut self, align: RectAlign) -> Self {
        self.align = align;
        self
    }

    /// Return the activated item and close the menu. Escape restores focus to the trigger.
    pub fn show<T: Clone>(self, entries: &[MenuEntry<'_, T>]) -> Option<T> {
        let layer = popover::anchored(self.anchor, "dropdown-menu", self.align, self.width, 4.0);
        let focus_id = layer.id.with("initial-focus");
        let mut focus_pending = !layer.was_open
            || self
                .anchor
                .ctx
                .data(|data| data.get_temp::<bool>(focus_id).unwrap_or(false));
        let result = layer.popup.show(|ui| {
            ui.multiply_opacity(layer.opacity);
            ui.spacing_mut().item_spacing.y = 0.0;
            let theme = Theme::current(ui.ctx());
            let t = theme.tokens(ui.ctx());
            let max_height = (ui.ctx().content_rect().height() - 32.0).clamp(30.0, 320.0);
            ScrollArea::vertical()
                .max_height(max_height)
                .show(ui, |ui| {
                    let width = (layer.width - 10.0).min(ui.available_width());
                    let mut enabled = Vec::new();
                    let pointer =
                        !focus_pending && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
                    let mut picked = None;
                    for entry in entries {
                        match entry {
                            MenuEntry::Separator => {
                                let (row, _) =
                                    ui.allocate_exact_size(vec2(width, 9.0), Sense::hover());
                                ui.painter().hline(
                                    row.x_range(),
                                    row.center().y,
                                    egui::Stroke::new(1.0, t.border),
                                );
                            }
                            MenuEntry::Label(label) => {
                                let (row, response) =
                                    ui.allocate_exact_size(vec2(width, 24.0), Sense::hover());
                                ui.painter().text(
                                    pos2(row.left() + 8.0, row.center().y),
                                    Align2::LEFT_CENTER,
                                    label,
                                    TextStyle::Small.resolve(ui.style()),
                                    t.muted_foreground,
                                );
                                response
                                    .widget_info(|| WidgetInfo::labeled(Role::Label, true, *label));
                            }
                            MenuEntry::Item(item) => {
                                let (row, response) = ui
                                    .add_enabled_ui(item.enabled, |ui| {
                                        ui.allocate_exact_size(vec2(width, 28.0), Sense::click())
                                    })
                                    .inner;
                                response.widget_info(|| match item.checked {
                                    Some(checked) => WidgetInfo::selected(
                                        Role::MenuItemCheckBox,
                                        response.enabled(),
                                        checked,
                                        item.label,
                                    ),
                                    None => WidgetInfo::labeled(
                                        Role::MenuItem,
                                        response.enabled(),
                                        item.label,
                                    ),
                                });
                                if response.enabled() && pointer && response.hovered() {
                                    response.request_focus();
                                }
                                let highlighted = response.enabled()
                                    && (response.hovered() || response.has_focus());
                                if highlighted {
                                    ui.painter().rect_filled(row, theme.radius() - 4, t.accent);
                                }
                                let text = if !response.enabled() {
                                    t.muted_foreground
                                } else if item.destructive {
                                    t.destructive
                                } else if highlighted {
                                    t.accent_foreground
                                } else {
                                    t.popover_foreground
                                };
                                let inset = if item.checked.is_some() || item.icon.is_some() {
                                    28.0
                                } else {
                                    8.0
                                };
                                if let Some(icon) = item
                                    .checked
                                    .filter(|v| *v)
                                    .map(|_| Icon::Check)
                                    .or(item.icon)
                                {
                                    icon.paint(ui, pos2(row.left() + 14.0, row.center().y), text);
                                }
                                let right = item.shortcut.map_or(row.right() - 8.0, |hint| {
                                    ui.painter()
                                        .text(
                                            pos2(row.right() - 8.0, row.center().y),
                                            Align2::RIGHT_CENTER,
                                            hint,
                                            TextStyle::Small.resolve(ui.style()),
                                            t.muted_foreground,
                                        )
                                        .left()
                                        - 6.0
                                });
                                let label_rect = egui::Rect::from_min_max(
                                    pos2(row.left() + inset, row.top()),
                                    pos2(right, row.bottom()),
                                );
                                paint_row_label(ui, label_rect, item.label, text);
                                if response.clicked() {
                                    picked = Some(item.value.clone());
                                }
                                if response.enabled() {
                                    enabled.push(response);
                                }
                            }
                        }
                    }
                    if picked.is_some() {
                        ui.close();
                    } else if !ui.is_sizing_pass() {
                        navigate(ui, &enabled, focus_pending);
                        focus_pending = false;
                    }
                    picked
                })
                .inner
        });
        let shown = result.is_some();
        if shown && focus_pending {
            self.anchor
                .ctx
                .data_mut(|data| data.insert_temp(focus_id, true));
        } else {
            self.anchor
                .ctx
                .data_mut(|data| data.remove::<bool>(focus_id));
        }
        let picked = result.and_then(|result| result.inner);
        self.anchor
            .ctx
            .accesskit_node_builder(layer.id, |node| node.set_role(Role::Menu));
        popover::finish_popup(self.anchor, layer.id, shown, picked.is_some());
        picked
    }
}

pub(super) fn paint_row_label(ui: &Ui, rect: egui::Rect, label: &str, color: egui::Color32) {
    let galley = egui::WidgetText::from(label).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        rect.width().max(0.0),
        TextStyle::Body,
    );
    ui.painter().galley_with_override_text_color(
        pos2(rect.left(), rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
}

fn navigate(ui: &Ui, items: &[Response], opening: bool) {
    if items.is_empty() {
        return;
    }
    let focused = items.iter().position(Response::has_focus);
    let next = ui.input_mut(|i| {
        if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
            Some(focused.map_or(0, |index| (index + 1) % items.len()))
        } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
            Some(focused.map_or(items.len() - 1, |index| {
                (index + items.len() - 1) % items.len()
            }))
        } else if i.consume_key(Modifiers::NONE, Key::Home) {
            Some(0)
        } else if i.consume_key(Modifiers::NONE, Key::End) {
            Some(items.len() - 1)
        } else {
            None
        }
    });
    if let Some(index) = next.or(opening.then_some(0)) {
        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        items[index].request_focus();
        if next.is_some() {
            items[index].scroll_to_me(None);
        }
    }
}
