use egui::{Response, Sense, Ui, Widget, WidgetInfo, vec2};

use crate::Theme;

use super::{Button, Icon, Popover, Separator, Variant};

/// Two-state button.
pub struct Toggle<'a> {
    label: &'a str,
    pressed: &'a mut bool,
}

impl<'a> Toggle<'a> {
    pub fn new(label: &'a str, pressed: &'a mut bool) -> Self {
        Self { label, pressed }
    }
}

impl Widget for Toggle<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let mut response = Button::new(self.label)
            .variant(if *self.pressed {
                Variant::Secondary
            } else {
                Variant::Outline
            })
            .render(ui, egui::accesskit::Role::Button, Some(*self.pressed));
        if response.clicked() {
            *self.pressed = !*self.pressed;
            response.mark_changed();
        }
        response
    }
}

/// A group of mutually exclusive toggle options.
pub struct ToggleGroup<'a> {
    selected: &'a mut usize,
    options: &'a [&'a str],
}

impl<'a> ToggleGroup<'a> {
    pub fn new(selected: &'a mut usize, options: &'a [&'a str]) -> Self {
        Self { selected, options }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let mut responses = Vec::new();
        let old = *self.selected;
        ui.horizontal(|ui| {
            for (index, label) in self.options.iter().enumerate() {
                let selected = index == *self.selected;
                let response = Button::new(label)
                    .variant(if selected {
                        Variant::Secondary
                    } else {
                        Variant::Outline
                    })
                    .render(ui, egui::accesskit::Role::Button, Some(selected));
                if response.clicked() {
                    *self.selected = index;
                }
                responses.push(response);
            }
        });
        let mut response = responses
            .into_iter()
            .reduce(|left, right| left | right)
            .unwrap_or_else(|| ui.allocate_response(vec2(0.0, 0.0), Sense::hover()));
        if old != *self.selected {
            response.mark_changed();
        }
        response
    }
}

/// Horizontal row for related buttons.
pub struct ButtonGroup;

impl ButtonGroup {
    pub fn show<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
        grouped(ui, contents)
    }
}

/// Bordered row for an input and its adjacent controls.
pub struct InputGroup;

impl InputGroup {
    pub fn show<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
        grouped(ui, contents)
    }
}

fn grouped<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let theme = Theme::current(ui.ctx());
    let t = theme.tokens(ui.ctx());
    egui::Frame::new()
        .stroke(egui::Stroke::new(1.0, t.border))
        .corner_radius(theme.radius())
        .inner_margin(6.0)
        .show(ui, |ui| ui.horizontal(contents).inner)
}

/// Keyboard keycap label.
pub struct Kbd<'a>(&'a str);

impl<'a> Kbd<'a> {
    pub fn new(key: &'a str) -> Self {
        Self(key)
    }
}

impl Widget for Kbd<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let galley = ui.painter().layout_no_wrap(
            self.0.to_owned(),
            egui::FontId::monospace(12.0),
            t.foreground,
        );
        let size = galley.size() + vec2(12.0, 6.0);
        let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect(
            rect,
            4,
            t.muted,
            egui::Stroke::new(1.0, t.border),
            egui::StrokeKind::Inside,
        );
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, t.foreground);
        response
    }
}

/// Expandable section with caller-rendered content.
pub struct Collapsible<'a> {
    id: egui::Id,
    title: &'a str,
}

impl<'a> Collapsible<'a> {
    pub fn new(id: impl std::hash::Hash + std::fmt::Debug, title: &'a str) -> Self {
        Self {
            id: egui::Id::unique(id),
            title,
        }
    }

    pub fn show<R>(
        self,
        ui: &mut Ui,
        open: &mut bool,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        ui.push_id(self.id, |ui| {
            let response = ui.add(Button::new(self.title).variant(Variant::Ghost));
            response.widget_info(|| {
                WidgetInfo::selected(
                    egui::accesskit::Role::DisclosureTriangle,
                    response.enabled(),
                    *open,
                    self.title,
                )
            });
            if response.clicked() {
                *open = !*open;
            }
            if *open { Some(body(ui)) } else { None }
        })
        .inner
    }
}

/// Single-open accordion. The selected panel is rendered by the caller.
pub struct Accordion<'a> {
    open: &'a mut Option<usize>,
    titles: &'a [&'a str],
}

impl<'a> Accordion<'a> {
    pub fn new(open: &'a mut Option<usize>, titles: &'a [&'a str]) -> Self {
        Self { open, titles }
    }

    pub fn show(self, ui: &mut Ui, mut panel: impl FnMut(&mut Ui, usize)) -> Response {
        let mut responses = Vec::new();
        for (index, title) in self.titles.iter().enumerate() {
            let open = *self.open == Some(index);
            let response = ui.add(Button::new(title).variant(if open {
                Variant::Secondary
            } else {
                Variant::Ghost
            }));
            if response.clicked() {
                *self.open = if open { None } else { Some(index) };
            }
            responses.push(response);
            if *self.open == Some(index) {
                panel(ui, index);
            }
            ui.add(Separator::horizontal());
        }
        responses
            .into_iter()
            .reduce(|left, right| left | right)
            .unwrap_or_else(|| ui.allocate_response(vec2(0.0, 0.0), Sense::hover()))
    }
}

/// Page navigation with previous and next controls.
pub struct Pagination<'a> {
    page: &'a mut usize,
    pages: usize,
}

impl<'a> Pagination<'a> {
    pub fn new(page: &'a mut usize, pages: usize) -> Self {
        Self { page, pages }
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        if self.pages == 0 {
            *self.page = 0;
            return ui.allocate_response(vec2(0.0, 0.0), Sense::hover());
        }
        *self.page = (*self.page).min(self.pages - 1);
        let mut responses = Vec::new();
        let current = *self.page;
        let mut items = Vec::new();
        if self.pages <= 5 {
            items.extend((0..self.pages).map(Some));
        } else if current <= 1 {
            items.extend([Some(0), Some(1), Some(2), None]);
        } else if current >= self.pages - 2 {
            items.extend([
                None,
                Some(self.pages - 3),
                Some(self.pages - 2),
                Some(self.pages - 1),
            ]);
        } else {
            items.extend([
                Some(0),
                None,
                Some(current - 1),
                Some(current),
                Some(current + 1),
                None,
            ]);
        }
        ui.horizontal(|ui| {
            let prev = pagination_control(ui, "Previous", Icon::ChevronLeft, *self.page > 0, true);
            if prev.clicked() {
                *self.page -= 1;
            }
            responses.push(prev);
            for item in items {
                if let Some(page) = item {
                    let label = (page + 1).to_string();
                    let response = ui.add(Button::new(&label).variant(if page == *self.page {
                        Variant::Outline
                    } else {
                        Variant::Ghost
                    }));
                    if response.clicked() {
                        *self.page = page;
                    }
                    responses.push(response);
                } else {
                    let (rect, response) = ui.allocate_exact_size(vec2(24.0, 32.0), Sense::hover());
                    let theme = Theme::current(ui.ctx());
                    let t = theme.tokens(ui.ctx());
                    Icon::Ellipsis.paint(ui, rect.center(), t.muted_foreground);
                    responses.push(response);
                }
            }
            let next = pagination_control(
                ui,
                "Next",
                Icon::ChevronRight,
                *self.page + 1 < self.pages,
                false,
            );
            if next.clicked() {
                *self.page += 1;
            }
            responses.push(next);
        });
        responses
            .into_iter()
            .reduce(|left, right| left | right)
            .unwrap_or_else(|| ui.allocate_response(vec2(0.0, 0.0), Sense::hover()))
    }
}

fn pagination_control(
    ui: &mut Ui,
    label: &str,
    icon: super::Icon,
    enabled: bool,
    leading_icon: bool,
) -> Response {
    let theme = Theme::current(ui.ctx());
    let t = theme.tokens(ui.ctx());
    let icon_color = if enabled {
        t.foreground
    } else {
        t.muted_foreground
    };
    let mut icon_response = None;
    let button = ui.horizontal(|ui| {
        if leading_icon {
            let (rect, response) = ui.allocate_exact_size(vec2(12.0, 32.0), Sense::hover());
            icon.paint(ui, rect.center(), icon_color);
            icon_response = Some(response);
        }
        let response = ui.add_enabled(enabled, Button::new(label).variant(Variant::Ghost));
        if !leading_icon {
            let (rect, response) = ui.allocate_exact_size(vec2(12.0, 32.0), Sense::hover());
            icon.paint(ui, rect.center(), icon_color);
            icon_response = Some(response);
        }
        response
    });
    match icon_response {
        Some(icon) => button.inner | icon,
        None => button.inner,
    }
}

/// Animated indeterminate loading indicator.
pub struct Spinner {
    size: f32,
}

impl Spinner {
    pub fn new() -> Self {
        Self { size: 18.0 }
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(4.0);
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Spinner {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(vec2(self.size, self.size), Sense::hover());
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        response.widget_info(|| {
            WidgetInfo::labeled(egui::accesskit::Role::ProgressIndicator, true, "Loading")
        });
        let phase = ui.input(|input| input.time as f32 * 5.0);
        let center = rect.center();
        let radius = self.size * 0.36;
        for index in 0..8 {
            let angle = phase + index as f32 * std::f32::consts::TAU / 8.0;
            let point = center + vec2(angle.cos(), angle.sin()) * radius;
            let alpha = (index as f32 + 1.0) / 8.0;
            ui.painter()
                .circle_filled(point, self.size * 0.07, t.primary.gamma_multiply(alpha));
        }
        ui.ctx().request_repaint();
        response
    }
}

/// Breadcrumb trail. Returns the clicked ancestor index, if any.
pub struct Breadcrumb<'a> {
    items: &'a [&'a str],
    separator: &'a str,
    collapse_middle: bool,
    right_to_left: bool,
    default_open: bool,
    dropdown: Option<(usize, &'a [&'a str], &'a mut usize)>,
}

impl<'a> Breadcrumb<'a> {
    pub fn new(items: &'a [&'a str]) -> Self {
        Self {
            items,
            separator: "·",
            collapse_middle: false,
            right_to_left: false,
            default_open: false,
            dropdown: None,
        }
    }

    /// Sets the glyph rendered between breadcrumb items.
    pub fn separator(mut self, separator: &'a str) -> Self {
        self.separator = separator;
        self
    }

    /// Replaces middle items with an ellipsis when the trail is long.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapse_middle = collapsed;
        self
    }

    /// Renders the trail in right-to-left visual order.
    pub fn right_to_left(mut self, right_to_left: bool) -> Self {
        self.right_to_left = right_to_left;
        self
    }

    /// Opens a breadcrumb dropdown once when it first appears.
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Turns one ancestor into a dropdown with caller-owned selected state.
    pub fn dropdown(
        mut self,
        index: usize,
        options: &'a [&'a str],
        selected: &'a mut usize,
    ) -> Self {
        self.dropdown = Some((index, options, selected));
        self
    }

    /// Shows the trail and returns the index of a clicked link.
    pub fn show(mut self, ui: &mut Ui) -> Option<usize> {
        let mut selected = None;
        let visible: Vec<Option<usize>> = if self.collapse_middle && self.items.len() > 4 {
            vec![
                Some(0),
                None,
                Some(self.items.len() - 2),
                Some(self.items.len() - 1),
            ]
        } else {
            (0..self.items.len()).map(Some).collect()
        };
        ui.with_layout(
            if self.right_to_left {
                egui::Layout::right_to_left(egui::Align::Center)
            } else {
                egui::Layout::left_to_right(egui::Align::Center)
            },
            |ui| {
                for (position, item) in visible.into_iter().enumerate() {
                    if position > 0 {
                        ui.label(self.separator);
                    }
                    let Some(index) = item else {
                        ui.label("…");
                        continue;
                    };
                    let label = self.items[index];
                    if index == self.items.len().saturating_sub(1) {
                        let theme = Theme::current(ui.ctx());
                        ui.label(
                            egui::RichText::new(label).color(theme.tokens(ui.ctx()).foreground),
                        );
                    } else if let Some((dropdown_index, options, value)) = &mut self.dropdown {
                        if *dropdown_index == index {
                            let theme = Theme::current(ui.ctx());
                            let tokens = theme.tokens(ui.ctx());
                            let text = ui.add(
                                egui::Label::new(
                                    egui::RichText::new(label).color(tokens.muted_foreground),
                                )
                                .sense(Sense::click()),
                            );
                            let (rect, icon) = ui.allocate_exact_size(
                                vec2(12.0, text.rect.height()),
                                Sense::click(),
                            );
                            Icon::ChevronDown.paint(ui, rect.center(), tokens.muted_foreground);
                            let anchor = text | icon;
                            let popup_id = anchor.id.with("popover");
                            let initialized_id =
                                anchor.id.with("breadcrumb-dropdown-initialized-v2");
                            let initialize_open = self.default_open
                                && ui
                                    .data(|data| data.get_temp::<bool>(initialized_id))
                                    .is_none();
                            if initialize_open {
                                egui::Popup::open_id(ui.ctx(), popup_id);
                            }
                            Popover::new(&anchor).width(160.0).show(|menu| {
                                menu.spacing_mut().item_spacing.y = 2.0;
                                for (option_index, option) in options.iter().enumerate() {
                                    if menu.selectable_label(false, *option).clicked() {
                                        **value = option_index;
                                        selected = Some(index);
                                        menu.close();
                                    }
                                }
                            });
                            if initialize_open && egui::Popup::is_id_open(ui.ctx(), popup_id) {
                                ui.data_mut(|data| data.insert_temp(initialized_id, true));
                            }
                            continue;
                        }
                        if breadcrumb_link(ui, label).clicked() {
                            selected = Some(index);
                        }
                    } else if breadcrumb_link(ui, label).clicked() {
                        selected = Some(index);
                    }
                }
            },
        );
        selected
    }
}

fn breadcrumb_link(ui: &mut Ui, label: &str) -> Response {
    let theme = Theme::current(ui.ctx());
    ui.add(
        egui::Label::new(egui::RichText::new(label).color(theme.tokens(ui.ctx()).muted_foreground))
            .sense(Sense::click()),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}
