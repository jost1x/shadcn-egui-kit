use egui::{
    Color32, Frame, Key, Modifiers, Popup, Rect, Response, Role, ScrollArea, Sense, Shadow, Stroke,
    StrokeKind, TextStyle, TextWrapMode, Ui, Widget, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::Theme;

use super::{Icon, Label, appearance::focus};

const ROW_HEIGHT: f32 = 28.0;
const GROUP_HEIGHT: f32 = 22.0;
const MENU_PADDING: i8 = 4;
const MENU_INSET: f32 = MENU_PADDING as f32 + 1.0;

/// Placement of the dropdown relative to its trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectPosition {
    /// Open next to the trigger's edge.
    #[default]
    Popper,
    /// Place the selected row over the trigger where the viewport allows it.
    ItemAligned,
}

/// Single-choice dropdown. Empty option lists produce a disabled control.
pub struct Select<'a> {
    label: Option<&'a str>,
    value: &'a mut usize,
    options: &'a [&'a str],
    placeholder: &'a str,
    group_label: Option<&'a str>,
    width: Option<f32>,
    position: SelectPosition,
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
            placeholder: "Select…",
            group_label: None,
            width: None,
            position: SelectPosition::default(),
        }
    }

    /// Text to display while the index is outside the option list.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Show a heading inside the dropdown.
    pub fn group_label(mut self, label: &'a str) -> Self {
        self.group_label = Some(label);
        self
    }

    /// Set the width of the trigger and popup in points.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn position(mut self, position: SelectPosition) -> Self {
        self.position = position;
        self
    }
}

impl Widget for Select<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let radius = theme.radius();
        let label = self.label.map(|label| ui.add(Label::new(label)));
        let selected = self.options.get(*self.value).copied();
        let width = self.width.unwrap_or(ui.spacing().combo_width).max(40.0);
        let mut response = ui
            .add_enabled_ui(!self.options.is_empty(), |ui| {
                let (rect, response) = ui.allocate_exact_size(vec2(width, 32.0), Sense::click());
                let fill = if ui.visuals().dark_mode {
                    t.input
                        .gamma_multiply(if response.hovered() { 0.65 } else { 0.3 })
                } else {
                    Color32::TRANSPARENT
                };
                ui.painter().rect(
                    rect,
                    radius,
                    fill,
                    Stroke::new(1.0, t.input),
                    StrokeKind::Inside,
                );
                paint_text(
                    ui,
                    rect,
                    selected.unwrap_or(self.placeholder),
                    10.0,
                    30.0,
                    TextStyle::Body,
                    if selected.is_some() {
                        t.foreground
                    } else {
                        t.muted_foreground
                    },
                );
                Icon::ChevronDown.paint(
                    ui,
                    pos2(rect.right() - 17.0, rect.center().y),
                    t.muted_foreground,
                );
                response.widget_info(|| {
                    let mut info = WidgetInfo::new(Role::ComboBox);
                    info.enabled = response.enabled();
                    info.current_text_value = selected.map(str::to_owned);
                    info
                });
                response
            })
            .inner;
        if let Some(label) = label {
            response = response.labelled_by(label.id);
        }

        let popup_id = response.id.with("popup");
        let was_open = Popup::is_id_open(ui.ctx(), popup_id);
        if !response.enabled() && was_open {
            Popup::close_id(ui.ctx(), popup_id);
        }
        let opening = response.enabled() && (was_open != response.clicked());
        let opacity = ui.ctx().animate_bool_with_time_and_easing(
            popup_id.with("fade"),
            opening,
            0.16,
            egui::emath::easing::sin_out,
        );
        let frame = Frame::NONE
            .inner_margin(MENU_PADDING)
            .corner_radius(radius)
            .fill(t.popover.gamma_multiply(opacity))
            .stroke(Stroke::new(1.0, t.border.gamma_multiply(opacity)))
            .shadow(Shadow {
                offset: [0, 2],
                blur: 5,
                spread: 0,
                color: Color32::from_black_alpha(35).gamma_multiply(opacity),
            });
        let mut popup = Popup::menu(&response)
            .id(popup_id)
            .width(width)
            .gap(4.0)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .frame(frame);
        let heading_height = if self.group_label.is_some() {
            GROUP_HEIGHT
        } else {
            0.0
        };
        let list_height = heading_height + self.options.len() as f32 * ROW_HEIGHT;
        let max_height = ui
            .spacing()
            .combo_height
            .min((ui.ctx().content_rect().height() - 2.0 * MENU_INSET).max(ROW_HEIGHT))
            .max(ROW_HEIGHT);
        let mut initial_scroll = None;
        if self.position == SelectPosition::ItemAligned && selected.is_some() {
            let row_center = heading_height + (*self.value as f32 + 0.5) * ROW_HEIGHT;
            let offset =
                (row_center - max_height / 2.0).clamp(0.0, (list_height - max_height).max(0.0));
            if let egui::PopupAnchor::ParentRect(anchor) = (&response).into() {
                popup = popup
                    .at_position(pos2(
                        anchor.left(),
                        anchor.center().y - MENU_INSET - row_center + offset,
                    ))
                    .align(egui::RectAlign::BOTTOM_START)
                    .align_alternatives(&[])
                    .gap(0.0);
                initial_scroll = (!was_open).then_some(offset);
            }
        } else if opacity < 1.0 {
            // Choose the side at the final gap so the animation cannot flip it mid-flight.
            let side = popup.get_best_align();
            popup = popup
                .align(side)
                .align_alternatives(&[])
                .gap(1.0 + 3.0 * opacity);
        }

        let result = popup.show(|ui| {
            ui.multiply_opacity(opacity);
            ui.spacing_mut().item_spacing.y = 0.0;
            let keyboard_id = popup_id.with("keyboard_highlight");
            let (navigating, pointer_moved) = ui.input(|input| {
                (
                    input.key_pressed(Key::ArrowUp) || input.key_pressed(Key::ArrowDown),
                    input.pointer.delta() != egui::Vec2::ZERO,
                )
            });
            let keyboard_highlight = ui.data_mut(|data| {
                let active = data.get_temp_mut_or_default::<bool>(keyboard_id);
                *active = navigating || (was_open && *active && !pointer_moved);
                *active
            });
            let mut scroll = ScrollArea::vertical().max_height(max_height);
            if let Some(offset) = initial_scroll {
                scroll = scroll.vertical_scroll_offset(offset);
            }
            scroll
                .show(ui, |ui| {
                    let width = ui.available_width();
                    if let Some(label) = self.group_label {
                        let (rect, heading) =
                            ui.allocate_exact_size(vec2(width, GROUP_HEIGHT), Sense::hover());
                        paint_text(
                            ui,
                            rect,
                            label,
                            6.0,
                            6.0,
                            TextStyle::Small,
                            t.muted_foreground,
                        );
                        heading.widget_info(|| WidgetInfo::labeled(Role::Label, true, label));
                    }
                    let list_rect = Rect::from_min_size(
                        ui.next_widget_position(),
                        vec2(width, list_height - heading_height),
                    );
                    let pointer_in_list = ui.rect_contains_pointer(list_rect);
                    let mut entries = Vec::with_capacity(self.options.len());
                    for (index, &option) in self.options.iter().enumerate() {
                        let (rect, entry) =
                            ui.allocate_exact_size(vec2(width, ROW_HEIGHT), Sense::click());
                        let checked = index == *self.value;
                        entry.widget_info(|| {
                            WidgetInfo::selected(Role::ListBoxOption, true, checked, option)
                        });
                        let highlighted = if keyboard_highlight || !pointer_in_list {
                            entry.has_focus()
                        } else {
                            entry.hovered()
                        };
                        let foreground = if highlighted {
                            ui.painter().rect_filled(rect, radius - 4, t.accent);
                            t.accent_foreground
                        } else {
                            t.popover_foreground
                        };
                        paint_text(ui, rect, option, 6.0, 28.0, TextStyle::Body, foreground);
                        if checked {
                            Icon::Check.paint(
                                ui,
                                pos2(rect.right() - 16.0, rect.center().y),
                                foreground,
                            );
                        }
                        entries.push(entry);
                    }
                    if let Some(index) = entries.iter().position(Response::clicked) {
                        ui.close();
                        return Some(index);
                    }
                    if !entries.is_empty() {
                        navigate_options(ui, &entries, *self.value, was_open);
                    }
                    None
                })
                .inner
        });

        let is_open = Popup::is_id_open(ui.ctx(), popup_id);
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_expanded(is_open));
        if let Some(result) = result {
            ui.ctx()
                .accesskit_node_builder(popup_id, |node| node.set_role(Role::ListBox));
            if !is_open && ui.input(|input| input.key_pressed(Key::Escape)) {
                response.request_focus();
            }
            if let Some(index) = result.inner {
                if *self.value != index {
                    *self.value = index;
                    response.mark_changed();
                }
                response.request_focus();
            }
        }
        focus(ui, &response, t, radius);
        response
    }
}

fn paint_text(
    ui: &Ui,
    rect: Rect,
    text: &str,
    left: f32,
    right: f32,
    style: TextStyle,
    color: Color32,
) {
    let galley = WidgetText::from(text).into_galley(
        ui,
        Some(TextWrapMode::Truncate),
        (rect.width() - left - right).max(0.0),
        style,
    );
    let origin = pos2(rect.left() + left, rect.center().y - galley.size().y / 2.0);
    ui.painter()
        .galley_with_override_text_color(origin, galley, color);
}

fn navigate_options(ui: &mut Ui, entries: &[Response], selected: usize, was_open: bool) {
    let focused = entries.iter().position(Response::has_focus);
    let start = focused.unwrap_or(if selected < entries.len() {
        selected
    } else {
        0
    });
    let next = ui.input_mut(|input| {
        if input.consume_key(Modifiers::NONE, Key::ArrowDown) {
            Some((start + 1) % entries.len())
        } else if input.consume_key(Modifiers::NONE, Key::ArrowUp) {
            Some((start + entries.len() - 1) % entries.len())
        } else {
            None
        }
    });
    if let Some(index) = next.or((!was_open).then_some(start)) {
        ui.memory_mut(|memory| memory.move_focus(egui::FocusDirection::None));
        entries[index].request_focus();
    }
    if let Some(index) = next {
        entries[index].scroll_to_me(None);
    }
}
