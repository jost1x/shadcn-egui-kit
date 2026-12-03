use std::collections::BTreeSet;

use egui::{
    Align, Align2, Frame, Id, Key, Layout, Margin, Modifiers, Popup, PopupCloseBehavior, Rect,
    RectAlign, Response, Role, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, TextStyle, Ui,
    Widget, WidgetInfo, pos2, vec2,
};

use super::{Icon, Label, appearance::focus, popover};
use crate::{Theme, ThemeTokens, theme::typography::medium_font};

/// An option whose searchable label may be accompanied by a group, icon or detail.
#[derive(Clone, Copy)]
pub struct ComboboxItem<'a> {
    label: &'a str,
    group: Option<&'a str>,
    detail: Option<&'a str>,
    icon: Option<Icon>,
    enabled: bool,
}

impl<'a> ComboboxItem<'a> {
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            group: None,
            detail: None,
            icon: None,
            enabled: true,
        }
    }

    pub const fn group(mut self, group: &'a str) -> Self {
        self.group = Some(group);
        self
    }
    pub const fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }
    pub const fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

enum Selection<'a> {
    Single(&'a mut usize),
    Multiple(&'a mut BTreeSet<usize>),
}

impl Selection<'_> {
    fn contains(&self, index: usize) -> bool {
        match self {
            Self::Single(value) => **value == index,
            Self::Multiple(values) => values.contains(&index),
        }
    }

    fn pick(&mut self, index: usize) -> bool {
        match self {
            Self::Single(value) => std::mem::replace(*value, index) != index,
            Self::Multiple(values) => {
                if !values.insert(index) {
                    values.remove(&index);
                }
                true
            }
        }
    }

    fn clear(&mut self) -> bool {
        match self {
            Self::Single(value) => std::mem::replace(*value, usize::MAX) != usize::MAX,
            Self::Multiple(values) => !std::mem::take(*values).is_empty(),
        }
    }

    fn multiple(&self) -> bool {
        matches!(self, Self::Multiple(_))
    }
}

enum Options<'a> {
    Labels(&'a [&'a str]),
    Items(&'a [ComboboxItem<'a>]),
}

impl<'a> Options<'a> {
    fn len(&self) -> usize {
        match self {
            Self::Labels(labels) => labels.len(),
            Self::Items(items) => items.len(),
        }
    }

    fn get(&self, index: usize) -> Option<ComboboxItem<'a>> {
        match self {
            Self::Labels(labels) => labels.get(index).map(|label| ComboboxItem::new(label)),
            Self::Items(items) => items.get(index).copied(),
        }
    }
}

/// Editable autocomplete field. The caller keeps the selected option indices.
pub struct Combobox<'a> {
    label: Option<&'a str>,
    selection: Selection<'a>,
    options: Options<'a>,
    placeholder: &'a str,
    width: f32,
    show_clear: bool,
    invalid: bool,
    auto_highlight: bool,
    leading: Option<Icon>,
    rtl: bool,
}

impl<'a> Combobox<'a> {
    /// A single selection. Use `usize::MAX` to start with no selection.
    pub fn new(label: &'a str, value: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self {
            label: Some(label),
            ..Self::unlabelled(value, options)
        }
    }

    pub fn unlabelled(value: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self::build(None, Selection::Single(value), options)
    }

    /// Multiple selection. Each value can be removed from its chip or toggled in the list.
    pub fn multiple(
        label: &'a str,
        values: &'a mut BTreeSet<usize>,
        options: &'a [&'a str],
    ) -> Self {
        Self::build(Some(label), Selection::Multiple(values), options)
    }

    fn build(label: Option<&'a str>, selection: Selection<'a>, options: &'a [&'a str]) -> Self {
        Self {
            label,
            selection,
            options: Options::Labels(options),
            placeholder: "Select an option…",
            width: 220.0,
            show_clear: false,
            invalid: false,
            auto_highlight: false,
            leading: None,
            rtl: false,
        }
    }

    /// Replace plain labels with richer options, optionally grouped by adjacent group names.
    pub fn items(mut self, items: &'a [ComboboxItem<'a>]) -> Self {
        self.options = Options::Items(items);
        self
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(96.0);
        self
    }
    pub fn show_clear(mut self, enabled: bool) -> Self {
        self.show_clear = enabled;
        self
    }
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    pub fn auto_highlight(mut self, enabled: bool) -> Self {
        self.auto_highlight = enabled;
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.leading = Some(icon);
        self
    }
    pub fn rtl(mut self, enabled: bool) -> Self {
        self.rtl = enabled;
        self
    }

    fn selected_label(&self) -> &str {
        match &self.selection {
            Selection::Single(value) => self.options.get(**value).map_or("", |item| item.label),
            Selection::Multiple(_) => "",
        }
    }

    fn has_value(&self) -> bool {
        match &self.selection {
            Selection::Single(value) => self.options.get(**value).is_some(),
            Selection::Multiple(values) => !values.is_empty(),
        }
    }

    /// Alternative composition for an external trigger, with a search field in the popup.
    pub fn show_popup(mut self, anchor: &Response) -> Response {
        let layer = popover::anchored(
            anchor,
            "combobox-popup",
            RectAlign::BOTTOM_START,
            self.width,
            4.0,
        );
        let state_id = layer.id.with("query");
        let input_id = layer.id.with("input");
        let mut state = if layer.was_open {
            anchor
                .ctx
                .data(|data| data.get_temp::<Search>(state_id))
                .unwrap_or_default()
        } else {
            Search {
                focus_pending: true,
                ..Search::default()
            }
        };
        let result = layer.popup.show(|ui| {
            ui.multiply_opacity(layer.opacity);
            ui.set_width((layer.width - 10.0).max(1.0));
            let keys = reading_keys(ui, input_id, true);
            Frame::NONE
                .inner_margin(Margin::symmetric(4, 4))
                .show(ui, |ui| {
                    let search = ui.add(
                        TextEdit::singleline(&mut state.query)
                            .id(input_id)
                            .desired_width(ui.available_width())
                            .hint_text("Search…"),
                    );
                    ui.ctx()
                        .accesskit_node_builder(search.id, |node| node.set_label("Search options"));
                    if state.focus_pending && !ui.is_sizing_pass() {
                        search.request_focus();
                        state.focus_pending = false;
                    }
                    if search.changed() {
                        state.edited = true;
                        state.active = None;
                    }
                });
            let picked = self.list(ui, &mut state, keys, input_id);
            if picked.is_some() && !self.selection.multiple() {
                ui.close();
            }
            picked
        });
        let shown = result.is_some();
        let picked = result.and_then(|result| result.inner);
        let mut response = anchor.clone();
        if let Some(index) = picked
            && self.selection.pick(index)
        {
            response.mark_changed();
        }
        save_search(&anchor.ctx, layer.id, state_id, state);
        popover::finish_popup(
            anchor,
            layer.id,
            shown,
            picked.is_some() && !self.selection.multiple(),
        );
        response
    }

    fn list(&self, ui: &mut Ui, state: &mut Search, keys: Keys, input: Id) -> Option<usize> {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let query = state.edited.then(|| state.query.to_lowercase());
        let matches: Vec<_> = (0..self.options.len())
            .filter_map(|index| {
                let item = self.options.get(index)?;
                query
                    .as_ref()
                    .is_none_or(|query| {
                        item.label.to_lowercase().contains(query)
                            || item
                                .detail
                                .is_some_and(|detail| detail.to_lowercase().contains(query))
                    })
                    .then_some((index, item))
            })
            .collect();
        if matches.is_empty() {
            Frame::NONE
                .inner_margin(Margin::symmetric(8, 7))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(egui::RichText::new("No items found.").color(t.muted_foreground));
                    });
                });
            state.active = None;
            return None;
        }
        let enabled: Vec<_> = matches
            .iter()
            .filter(|(_, item)| item.enabled)
            .map(|(index, _)| *index)
            .collect();
        if !state.active.is_some_and(|index| enabled.contains(&index)) {
            state.active = None;
        }
        if keys.step != 0 && !enabled.is_empty() {
            let position = state
                .active
                .and_then(|index| enabled.iter().position(|value| *value == index));
            state.active = Some(match position {
                Some(position) => {
                    enabled[(position as isize + keys.step).rem_euclid(enabled.len() as isize)
                        as usize]
                }
                None if keys.step > 0 => enabled[0],
                None => enabled[enabled.len() - 1],
            });
        } else if self.auto_highlight && state.active.is_none() {
            state.active = enabled.first().copied();
        }
        let mut picked = if keys.choose { state.active } else { None };
        let height = (ui.ctx().content_rect().height() - 80.0).clamp(28.0, 210.0);
        ScrollArea::vertical().max_height(height).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut group = None;
            for (index, item) in matches {
                if item.group != group {
                    if group.is_some() {
                        ui.separator();
                    }
                    group = item.group;
                    if let Some(group) = group {
                        Frame::NONE
                            .inner_margin(Margin::symmetric(8, 4))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(group).small().color(t.muted_foreground),
                                );
                            });
                    }
                }
                let (rect, entry) = ui
                    .add_enabled_ui(item.enabled, |ui| {
                        ui.allocate_exact_size(
                            vec2(
                                ui.available_width(),
                                if item.detail.is_some() { 44.0 } else { 28.0 },
                            ),
                            Sense::click(),
                        )
                    })
                    .inner;
                entry.widget_info(|| {
                    WidgetInfo::selected(
                        Role::ListBoxOption,
                        entry.enabled(),
                        self.selection.contains(index),
                        item.label,
                    )
                });
                if entry.hovered() && ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO) {
                    state.active = Some(index);
                }
                let active = item.enabled && (state.active == Some(index) || entry.has_focus());
                let color = if active {
                    ui.painter().rect_filled(rect, theme.radius() - 4, t.accent);
                    t.accent_foreground
                } else if item.enabled {
                    t.popover_foreground
                } else {
                    t.muted_foreground
                };
                let from_start = |offset| {
                    if self.rtl {
                        rect.right() - offset
                    } else {
                        rect.left() + offset
                    }
                };
                let check_x = from_start(rect.width() - 13.0);
                if self.selection.contains(index) {
                    Icon::Check.paint(ui, pos2(check_x, rect.center().y), color);
                }
                let mut content = rect.shrink2(vec2(8.0, 0.0));
                if self.rtl {
                    content.min.x += 20.0;
                } else {
                    content.max.x -= 20.0;
                }
                if let Some(icon) = item.icon {
                    icon.paint(ui, pos2(from_start(15.0), rect.center().y), color);
                    if self.rtl {
                        content.max.x -= 22.0;
                    } else {
                        content.min.x += 22.0;
                    }
                }
                if let Some(detail) = item.detail {
                    paint_text(
                        ui,
                        content.with_max_y(rect.center().y + 2.0),
                        item.label,
                        color,
                        TextStyle::Body,
                        self.rtl,
                    );
                    paint_text(
                        ui,
                        content.with_min_y(rect.center().y + 2.0),
                        detail,
                        t.muted_foreground,
                        TextStyle::Small,
                        self.rtl,
                    );
                } else {
                    paint_text(ui, content, item.label, color, TextStyle::Body, self.rtl);
                }
                if entry.clicked() {
                    picked = Some(index);
                }
                if state.active == Some(index) {
                    ui.ctx().accesskit_node_builder(input, |node| {
                        node.set_active_descendant(entry.id.accesskit_id())
                    });
                    if keys.step != 0 {
                        entry.scroll_to_me(None);
                    }
                }
            }
        });
        picked
    }
}

#[derive(Clone, Default)]
struct Search {
    query: String,
    edited: bool,
    active: Option<usize>,
    focus_pending: bool,
}

#[derive(Default)]
struct Keys {
    step: isize,
    choose: bool,
}

fn reading_keys(ui: &Ui, input: Id, open: bool) -> Keys {
    if !ui.memory(|memory| memory.has_focus(input)) {
        return Keys::default();
    }
    ui.input_mut(|i| Keys {
        step: isize::from(i.consume_key(Modifiers::NONE, Key::ArrowDown))
            - isize::from(i.consume_key(Modifiers::NONE, Key::ArrowUp)),
        choose: open && i.consume_key(Modifiers::NONE, Key::Enter),
    })
}

fn save_search(ctx: &egui::Context, popup: Id, id: Id, search: Search) {
    if Popup::is_id_open(ctx, popup) {
        ctx.data_mut(|data| data.insert_temp(id, search));
    } else {
        ctx.data_mut(|data| data.remove::<Search>(id));
    }
}

fn paint_text(ui: &Ui, rect: Rect, text: &str, color: egui::Color32, style: TextStyle, rtl: bool) {
    let galley = egui::WidgetText::from(text).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        rect.width().max(0.0),
        style,
    );
    let x = if rtl {
        rect.right() - galley.size().x
    } else {
        rect.left()
    };
    ui.painter().galley_with_override_text_color(
        pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
}

impl Widget for Combobox<'_> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let label = self.label.map(|label| ui.add(Label::new(label)));
        let input_id = ui.next_auto_id().with("combobox-input");
        let popup_id = input_id.with("list");
        let state_id = input_id.with("query");
        let was_open = Popup::is_id_open(ui.ctx(), popup_id);
        let mut state = if was_open {
            ui.data(|data| data.get_temp::<Search>(state_id))
                .unwrap_or_default()
        } else {
            Search {
                query: self.selected_label().to_owned(),
                ..Search::default()
            }
        };
        let keys = reading_keys(ui, input_id, was_open);
        let multiple = self.selection.multiple();
        let has_chips = multiple && self.has_value();
        let clear_visible = self.show_clear && (self.has_value() || !state.query.is_empty());
        // Reserve accessory slots so typing never shifts the field.
        let trailing = match (multiple, self.show_clear) {
            (true, true) => 27,
            (true, false) if has_chips => 4,
            (true, false) => 10,
            (false, true) => 50,
            (false, false) => 27,
        };
        let leading = if self.leading.is_some() {
            26
        } else if has_chips {
            4
        } else {
            10
        };
        let vertical_padding = if multiple { 4 } else { 1 };
        let margins = if self.rtl {
            (trailing, leading)
        } else {
            (leading, trailing)
        };
        let dark = ui.visuals().dark_mode;
        let (fill, resting_border) = if dark && multiple {
            // Match the chips field on Nova's dark canvas even inside a lighter card.
            (
                t.background.blend(t.input.gamma_multiply(0.3)),
                t.background.blend(t.input),
            )
        } else if dark {
            (t.input.gamma_multiply(0.3), t.input)
        } else {
            (egui::Color32::TRANSPARENT, t.input)
        };
        let width = self.width.min((ui.available_width() - 8.0).max(1.0));
        let mut removed = None;
        let field = Frame::NONE
            .inner_margin(4)
            .show(ui, |ui| {
                let field = Frame::NONE
                    .fill(fill)
                    .corner_radius(theme.radius())
                    .inner_margin(Margin {
                        left: margins.0,
                        right: margins.1,
                        top: vertical_padding,
                        bottom: vertical_padding,
                    })
                    .show(ui, |ui| {
                        let content_width = (width - f32::from(margins.0 + margins.1)).max(1.0);
                        ui.set_width(content_width);
                        let mut search = |ui: &mut Ui, width: f32, height: f32| {
                            ui.add(
                                TextEdit::singleline(&mut state.query)
                                    .id(input_id)
                                    .frame(Frame::NONE.inner_margin(Margin::symmetric(0, 2)))
                                    .min_size(vec2(1.0, height))
                                    .desired_width(width)
                                    .align(if self.rtl {
                                        Align2::RIGHT_CENTER
                                    } else {
                                        Align2::LEFT_CENTER
                                    })
                                    .hint_text(if has_chips {
                                        String::new()
                                    } else {
                                        self.placeholder.to_owned()
                                    }),
                            )
                        };
                        if let Selection::Multiple(values) = &self.selection {
                            let layout = if self.rtl {
                                Layout::right_to_left(Align::Center)
                            } else {
                                Layout::left_to_right(Align::Center)
                            }
                            .with_main_wrap(true);
                            ui.allocate_ui_with_layout(vec2(content_width, 24.0), layout, |ui| {
                                ui.spacing_mut().item_spacing = vec2(4.0, 3.0);
                                ui.spacing_mut().interact_size.y = 24.0;
                                for &index in values.iter() {
                                    if let Some(item) = self.options.get(index)
                                        && chip(ui, item.label, content_width, t, self.rtl)
                                            .clicked()
                                    {
                                        removed = Some(index);
                                    }
                                }
                                if ui.available_size_before_wrap().x < 24.0_f32.min(content_width) {
                                    ui.end_row();
                                }
                                search(ui, ui.available_size_before_wrap().x.max(1.0), 24.0)
                            })
                            .inner
                        } else {
                            search(ui, content_width, 30.0)
                        }
                    });
                let mut edit = field.inner;
                let rect = field.response.rect;
                let focused = edit.has_focus() && edit.enabled();
                let border = if self.invalid {
                    t.destructive
                } else if focused {
                    t.ring
                } else {
                    resting_border
                };
                ui.painter().rect_stroke(
                    rect,
                    theme.radius(),
                    Stroke::new(1.0, border),
                    StrokeKind::Inside,
                );
                if focused || (self.invalid && edit.enabled()) {
                    let alpha = if self.invalid {
                        if dark { 0.4 } else { 0.2 }
                    } else {
                        0.5
                    };
                    ui.painter().rect_stroke(
                        rect,
                        theme.radius(),
                        Stroke::new(3.0, border.gamma_multiply(alpha)),
                        StrokeKind::Outside,
                    );
                }
                let trailing_x = |offset| {
                    if self.rtl {
                        rect.left() + offset
                    } else {
                        rect.right() - offset
                    }
                };
                let toggle = !multiple
                    && accessory(
                        ui,
                        input_id.with("toggle"),
                        pos2(trailing_x(14.0), rect.center().y),
                        Icon::ChevronDown,
                        "Toggle options",
                    )
                    .clicked();
                let clear_offset = if multiple { 14.0 } else { 37.0 };
                let clear = clear_visible
                    && accessory(
                        ui,
                        input_id.with("clear"),
                        pos2(trailing_x(clear_offset), rect.center().y),
                        Icon::X,
                        "Clear selection",
                    )
                    .clicked();
                if let Some(icon) = self.leading {
                    let x = if self.rtl {
                        rect.right() - 13.0
                    } else {
                        rect.left() + 13.0
                    };
                    icon.paint(ui, pos2(x, rect.center().y), t.muted_foreground);
                }
                if let Some(label) = label {
                    edit = edit.labelled_by(label.id);
                }
                (edit, rect, toggle, clear)
            })
            .inner;
        let (mut edit, rect, toggle, clear) = field;
        if edit.clicked() {
            edit.request_focus();
        }
        if clear {
            if self.selection.clear() {
                edit.mark_changed();
            }
            state.query.clear();
            state.edited = false;
            state.active = None;
            edit.request_focus();
        }
        if let Some(index) = removed {
            if self.selection.pick(index) {
                edit.mark_changed();
            }
            edit.request_focus();
        }
        let edited = edit.changed() && !clear && removed.is_none();
        if edited {
            state.edited = true;
            state.active = None;
        }
        let open = edit.enabled()
            && if toggle {
                !was_open
            } else {
                was_open
                    || edit.gained_focus()
                    || edit.clicked()
                    || edited
                    || clear
                    || keys.step != 0
            };
        if toggle && open {
            edit.request_focus();
        }
        let mut anchor = edit.clone();
        anchor.rect = rect;
        anchor.interact_rect = rect;
        if open
            && !was_open
            && !edited
            && !state.query.is_empty()
            && let Some(mut cursor) = TextEdit::load_state(ui.ctx(), edit.id)
        {
            let range = egui::text::CCursorRange::two(
                egui::text::CCursor::new(0),
                egui::text::CCursor::new(state.query.chars().count()),
            );
            cursor.cursor.set_char_range(Some(range));
            TextEdit::store_state(ui.ctx(), edit.id, cursor);
        }
        let input_ctx = edit.ctx.clone();
        let opacity = input_ctx.animate_bool_with_time(popup_id.with("content"), open, 0.14);
        let result = Popup::from_response(&anchor)
            .id(popup_id)
            .width(rect.width())
            .gap(4.0)
            .align(if self.rtl {
                RectAlign::BOTTOM_END
            } else {
                RectAlign::BOTTOM_START
            })
            .open_memory((open != was_open).then_some(open.into()))
            .close_behavior(PopupCloseBehavior::IgnoreClicks)
            .frame(
                Frame::NONE
                    .fill(t.popover)
                    .corner_radius(theme.radius())
                    .inner_margin(4)
                    .stroke(Stroke::new(1.0, t.border))
                    .shadow(egui::Shadow {
                        offset: [0, 2],
                        blur: 6,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(37),
                    })
                    .multiply_with_opacity(opacity),
            )
            .show(|ui| {
                ui.multiply_opacity(opacity);
                ui.set_width((rect.width() - 10.0).max(1.0));
                let picked = self.list(ui, &mut state, keys, input_id);
                if picked.is_some() && !self.selection.multiple() {
                    ui.close();
                }
                picked
            });
        let outside = result.as_ref().is_some_and(|popup| {
            !anchor.container_contains_pointer() && popup.response.clicked_elsewhere()
        });
        if was_open && outside {
            Popup::close_id(ui.ctx(), popup_id);
        }
        let picked = result.and_then(|popup| popup.inner);
        // Typing filters the list; the caller's selection changes only on commit or clear.
        if edited {
            edit.flags.remove(egui::response::Flags::CHANGED);
        }
        if let Some(index) = picked {
            if self.selection.pick(index) {
                edit.mark_changed();
            }
            state.edited = false;
            state.query.clear();
            edit.request_focus();
        }
        save_search(ui.ctx(), popup_id, state_id, state);
        let expanded = Popup::is_id_open(ui.ctx(), popup_id);
        ui.ctx().accesskit_node_builder(popup_id, |node| {
            node.set_role(Role::ListBox);
            if self.selection.multiple() {
                node.set_multiselectable();
            }
        });
        ui.ctx().accesskit_node_builder(edit.id, |node| {
            node.set_role(Role::EditableComboBox);
            node.set_expanded(expanded);
            if self.invalid {
                node.set_invalid(egui::accesskit::Invalid::True);
            }
        });
        edit
    }
}

fn accessory(ui: &Ui, id: Id, center: egui::Pos2, icon: Icon, label: &str) -> Response {
    let theme = Theme::current(ui.ctx());
    let t = theme.tokens(ui.ctx());
    let rect = Rect::from_center_size(center, vec2(22.0, 26.0));
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, response.enabled(), label));
    let color = if response.hovered() {
        ui.painter().rect_filled(rect, theme.radius() - 4, t.accent);
        t.accent_foreground
    } else {
        t.muted_foreground
    };
    icon.paint(ui, center, color);
    focus(ui, &response, t, theme.radius() - 4);
    response
}

fn chip(ui: &mut Ui, label: &str, max_width: f32, t: &ThemeTokens, rtl: bool) -> Response {
    let font = medium_font(ui, 12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font.clone(), t.foreground);
    let width = (galley.size().x + 22.0).min(max_width);
    let (rect, response) = ui.allocate_exact_size(vec2(width, 21.0), Sense::click());
    response.widget_info(|| {
        WidgetInfo::labeled(Role::Button, response.enabled(), format!("Remove {label}"))
    });
    let fill = if response.hovered() {
        t.accent
    } else {
        t.muted
    };
    ui.painter().rect_filled(rect, 4, fill);
    if response.has_focus() && response.enabled() {
        ui.painter()
            .rect_stroke(rect, 4, Stroke::new(1.0, t.ring), StrokeKind::Inside);
    }
    if width >= 22.0 {
        let (text_rect, close_x) = if rtl {
            (
                rect.with_min_x(rect.left() + 15.0)
                    .with_max_x(rect.right() - 6.0),
                rect.left() + 8.0,
            )
        } else {
            (
                rect.with_min_x(rect.left() + 6.0)
                    .with_max_x(rect.right() - 15.0),
                rect.right() - 8.0,
            )
        };
        let painter = ui.painter().with_clip_rect(text_rect);
        let x = if rtl {
            text_rect.right() - galley.size().x
        } else {
            text_rect.left()
        };
        painter.galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            t.foreground,
        );
        ui.painter().text(
            pos2(close_x, rect.center().y),
            Align2::CENTER_CENTER,
            "×",
            font,
            if response.hovered() {
                t.foreground
            } else {
                t.muted_foreground
            },
        );
    }
    response
}
