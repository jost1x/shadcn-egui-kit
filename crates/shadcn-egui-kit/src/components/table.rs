use egui::{
    Align, Frame, Id, Layout, Response, RichText, Role, ScrollArea, Stroke, Ui, UiBuilder,
    WidgetInfo, accesskit::SortDirection, vec2,
};
use std::{collections::BTreeSet, hash::Hash};

use crate::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableSort {
    pub column: usize,
    pub descending: bool,
}

pub struct TableColumn<'a> {
    title: &'a str,
    width: f32,
    sortable: bool,
}

impl<'a> TableColumn<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            width: 120.0,
            sortable: false,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(32.0);
        self
    }
    pub fn sortable(mut self, sortable: bool) -> Self {
        self.sortable = sortable;
        self
    }
}

/// A horizontally scrolling table with stable row keys and optional selection.
/// Applications supply the row order and render the contents of each cell.
pub struct Table<'a> {
    id: Id,
    columns: &'a [TableColumn<'a>],
    striped: bool,
}

pub struct TableResponse {
    pub response: Response,
    pub sort_changed: bool,
    pub selection_changed: bool,
}

impl<'a> Table<'a> {
    pub fn new(id: Id, columns: &'a [TableColumn<'a>]) -> Self {
        Self {
            id,
            columns,
            striped: false,
        }
    }
    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// Sort updates the caller's sort descriptor. Reorder the rows before the next call.
    /// Select-all affects the supplied rows and preserves selection outside this view.
    pub fn show<K: Clone + Ord + Hash + std::fmt::Debug>(
        self,
        ui: &mut Ui,
        rows: &[K],
        sort: &mut Option<TableSort>,
        selected: Option<&mut BTreeSet<K>>,
        cell_body: impl FnMut(&mut Ui, &K, usize),
    ) -> TableResponse {
        self.show_inner(
            ui,
            rows,
            sort,
            selected,
            cell_body,
            None::<fn(&K, &Response)>,
        )
    }

    /// Like `show`, with a focusable response for each body row. Attach context menus here.
    pub fn show_with_rows<K: Clone + Ord + Hash + std::fmt::Debug>(
        self,
        ui: &mut Ui,
        rows: &[K],
        sort: &mut Option<TableSort>,
        selected: Option<&mut BTreeSet<K>>,
        cell_body: impl FnMut(&mut Ui, &K, usize),
        on_row: impl FnMut(&K, &Response),
    ) -> TableResponse {
        self.show_inner(ui, rows, sort, selected, cell_body, Some(on_row))
    }

    fn show_inner<K: Clone + Ord + Hash + std::fmt::Debug>(
        self,
        ui: &mut Ui,
        rows: &[K],
        sort: &mut Option<TableSort>,
        mut selected: Option<&mut BTreeSet<K>>,
        mut cell_body: impl FnMut(&mut Ui, &K, usize),
        mut on_row: Option<impl FnMut(&K, &Response)>,
    ) -> TableResponse {
        let row_sense = if on_row.is_some() {
            egui::Sense::focusable_noninteractive()
        } else {
            egui::Sense::hover()
        };
        let theme = Theme::current(ui.ctx());
        let tokens = theme.tokens(ui.ctx());
        let selection_width = if selected.is_some() { 42.0 } else { 0.0 };
        let minimum = selection_width + self.columns.iter().map(|column| column.width).sum::<f32>();
        let total = minimum.max(ui.available_width());
        let extra = (total - minimum) / self.columns.len().max(1) as f32;
        let mut sort_changed = false;
        let mut selection_changed = false;
        let scroll = ScrollArea::horizontal().id_salt(self.id).show(ui, |ui| {
            ui.scope_builder(
                UiBuilder::new()
                    .id_salt(self.id)
                    .accessibility_role(Role::Table),
                |ui| {
                    ui.set_min_width(total);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    Frame::NONE.fill(tokens.muted).show(ui, |ui| {
                        row(ui, "header", egui::Sense::hover(), |ui| {
                            if let Some(selection) = selected.as_deref_mut() {
                                cell(ui, selection_width, Role::ColumnHeader, |ui| {
                                    let count =
                                        rows.iter().filter(|key| selection.contains(*key)).count();
                                    let mut all = !rows.is_empty() && count == rows.len();
                                    let response = ui.add_enabled(
                                        !rows.is_empty(),
                                        egui::Checkbox::without_text(&mut all)
                                            .indeterminate(count > 0 && count < rows.len()),
                                    );
                                    response.widget_info(|| {
                                        WidgetInfo::selected(
                                            Role::CheckBox,
                                            response.enabled(),
                                            all,
                                            "Select all visible rows",
                                        )
                                    });
                                    if response.changed() {
                                        if all {
                                            selection.extend(rows.iter().cloned());
                                        } else {
                                            for key in rows {
                                                selection.remove(key);
                                            }
                                        }
                                        selection_changed = true;
                                    }
                                });
                            }
                            for (index, column) in self.columns.iter().enumerate() {
                                cell(ui, column.width + extra, Role::ColumnHeader, |ui| {
                                    let active = sort.filter(|sort| sort.column == index);
                                    if column.sortable {
                                        let mark = active.map_or(" ↕", |sort| {
                                            if sort.descending { " ↓" } else { " ↑" }
                                        });
                                        let button = ui.add(
                                            egui::Button::new(format!("{}{mark}", column.title))
                                                .frame_when_inactive(false)
                                                .truncate(),
                                        );
                                        button.widget_info(|| {
                                            WidgetInfo::labeled(
                                                Role::Button,
                                                button.enabled(),
                                                column.title,
                                            )
                                        });
                                        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                                            if let Some(sort) = active {
                                                node.set_sort_direction(if sort.descending {
                                                    SortDirection::Descending
                                                } else {
                                                    SortDirection::Ascending
                                                });
                                            }
                                        });
                                        if button.clicked() {
                                            *sort = Some(TableSort {
                                                column: index,
                                                descending: active
                                                    .is_some_and(|sort| !sort.descending),
                                            });
                                            sort_changed = true;
                                            ui.ctx().request_repaint();
                                        }
                                    } else {
                                        ui.add(
                                            egui::Label::new(RichText::new(column.title).strong())
                                                .truncate(),
                                        );
                                    }
                                });
                            }
                        });
                    });
                    line(ui, total, tokens.border);
                    for (index, key) in rows.iter().enumerate() {
                        let checked = selected
                            .as_ref()
                            .is_some_and(|selected| selected.contains(key));
                        let fill = if checked {
                            tokens.accent.gamma_multiply(0.6)
                        } else if self.striped && index % 2 == 1 {
                            tokens.muted.gamma_multiply(0.55)
                        } else {
                            egui::Color32::TRANSPARENT
                        };
                        let response = Frame::NONE
                            .fill(fill)
                            .show(ui, |ui| {
                                row(ui, self.id.with(key), row_sense, |ui| {
                                    if let Some(selection) = selected.as_deref_mut() {
                                        cell(ui, selection_width, Role::Cell, |ui| {
                                            let mut checked = checked;
                                            let response = ui.checkbox(&mut checked, "");
                                            response.widget_info(|| {
                                                WidgetInfo::selected(
                                                    Role::CheckBox,
                                                    response.enabled(),
                                                    checked,
                                                    format!("Select row {}", index + 1),
                                                )
                                            });
                                            if response.changed() {
                                                if checked {
                                                    selection.insert(key.clone());
                                                } else {
                                                    selection.remove(key);
                                                }
                                                selection_changed = true;
                                            }
                                        });
                                    }
                                    for (index, column) in self.columns.iter().enumerate() {
                                        cell(ui, column.width + extra, Role::Cell, |ui| {
                                            cell_body(ui, key, index)
                                        });
                                    }
                                })
                            })
                            .inner;
                        if let Some(on_row) = &mut on_row {
                            on_row(key, &response);
                        }
                        line(ui, total, tokens.border);
                    }
                },
            )
            .response
        });
        TableResponse {
            response: scroll.inner,
            sort_changed,
            selection_changed,
        }
    }
}

fn row(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    sense: egui::Sense,
    body: impl FnOnce(&mut Ui),
) -> Response {
    ui.scope_builder(
        UiBuilder::new()
            .id_salt(id_salt)
            .sense(sense)
            .layout(Layout::left_to_right(Align::Center))
            .accessibility_role(Role::Row),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            body(ui);
        },
    )
    .response
}

fn cell(ui: &mut Ui, width: f32, role: Role, body: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(vec2(width, 38.0), Layout::top_down(Align::Min), |ui| {
        ui.set_min_size(vec2(width, 38.0));
        ui.shrink_clip_rect(ui.max_rect());
        ui.scope_builder(UiBuilder::new().accessibility_role(role), |ui| {
            Frame::NONE
                .inner_margin(egui::Margin::symmetric(8, 3))
                .show(ui, body);
        });
    });
}

fn line(ui: &mut Ui, width: f32, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 1.0), egui::Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, color));
}
