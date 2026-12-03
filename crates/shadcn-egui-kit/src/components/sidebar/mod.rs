mod menu;

pub use menu::{SidebarAction, SidebarGroup, SidebarMenuItem, SidebarMenuResponse};

use egui::{
    Align, Align2, Frame, Id, Key, Layout, Margin, Modal, Modifiers, Panel, Rect, Response,
    ScrollArea, Shadow, Stroke, Ui, UiBuilder, Vec2, vec2,
};
use std::ops::RangeInclusive;

use crate::Theme;

use super::{Button, Icon, Variant};

const INSET_MARGIN: i8 = 8;
const INSET_SIDE_MARGIN: i8 = 4;
const SIDEBAR_PADDING: i8 = 8;
const RAIL_WIDTH: f32 = SIDEBAR_PADDING as f32;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarSide {
    #[default]
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    #[default]
    Sidebar,
    Floating,
    Inset,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SidebarCollapse {
    /// Slide off the edge.
    #[default]
    Offcanvas,
    /// Keep a narrow navigation rail with icons.
    Icon,
    /// Keep the desktop sidebar open.
    None,
}

/// State owned by the application. Save `is_open()` if desktop collapse should persist.
/// The drawer has independent state so resizing a window does not change the desktop choice.
#[derive(Clone, Debug)]
pub struct SidebarState {
    open: bool,
    drawer_open: bool,
    drawer_needs_focus: bool,
    drawer_was_visible: bool,
    trigger: Option<Id>,
    width: Option<f32>,
    drag_start_width: Option<f32>,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self::new(true)
    }
}

impl SidebarState {
    pub fn new(open: bool) -> Self {
        Self {
            open,
            drawer_open: false,
            drawer_needs_focus: false,
            drawer_was_visible: false,
            trigger: None,
            width: None,
            drag_start_width: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    pub fn is_drawer_open(&self) -> bool {
        self.drawer_open
    }

    pub fn set_drawer_open(&mut self, open: bool) {
        if open != self.drawer_open {
            self.drawer_needs_focus = open;
            self.drawer_open = open;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarRegion {
    Header,
    Content,
    Footer,
}

/// Layout information passed to sidebar slots.
#[derive(Clone, Copy, Debug)]
pub struct SidebarView {
    pub icon_only: bool,
    pub drawer: bool,
    pub rtl: bool,
}

/// Native egui sidebar. Call `show` before rendering the central panel.
/// On a narrow viewport, the sidebar becomes a modal drawer.
pub struct Sidebar {
    id: Id,
    side: SidebarSide,
    variant: SidebarVariant,
    collapse: SidebarCollapse,
    width: f32,
    icon_width: f32,
    drawer_width: f32,
    breakpoint: f32,
    resize_range: Option<RangeInclusive<f32>>,
    rail: bool,
    rtl: bool,
    animation_duration: f32,
}

impl Sidebar {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            side: SidebarSide::Left,
            variant: SidebarVariant::Sidebar,
            collapse: SidebarCollapse::Offcanvas,
            width: 256.0,
            icon_width: 48.0,
            drawer_width: 288.0,
            breakpoint: 680.0,
            resize_range: None,
            rail: false,
            rtl: false,
            animation_duration: 0.30,
        }
    }

    pub fn side(mut self, side: SidebarSide) -> Self {
        self.side = side;
        self
    }

    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn collapsible(mut self, collapse: SidebarCollapse) -> Self {
        self.collapse = collapse;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(48.0);
        self
    }

    pub fn icon_width(mut self, width: f32) -> Self {
        self.icon_width = width.max(48.0);
        self
    }

    pub fn drawer_width(mut self, width: f32) -> Self {
        self.drawer_width = width.max(48.0);
        self
    }

    /// A zero breakpoint disables the responsive drawer.
    pub fn breakpoint(mut self, width: f32) -> Self {
        self.breakpoint = width.max(0.0);
        self
    }

    /// Enable drag resizing with the same edge control used for toggling.
    pub fn resize_range(mut self, range: RangeInclusive<f32>) -> Self {
        let min = (*range.start()).max(96.0);
        self.resize_range = Some(min..=(*range.end()).max(min));
        self
    }

    /// Add a control along the inner edge for toggling the desktop sidebar.
    pub fn rail(mut self, enabled: bool) -> Self {
        self.rail = enabled;
        self
    }

    /// Use right-to-left alignment inside the sidebar; physical placement uses `side`.
    pub fn rtl(mut self, enabled: bool) -> Self {
        self.rtl = enabled;
        self
    }

    /// Duration in seconds for sidebar transitions. Set to zero to disable motion.
    pub fn animation_duration(mut self, seconds: f32) -> Self {
        self.animation_duration = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.30
        };
        self
    }

    pub fn is_drawer(&self, ui: &Ui) -> bool {
        ui.ctx().content_rect().width() < self.breakpoint
    }

    pub fn toggle(&self, ui: &Ui, state: &mut SidebarState) {
        if self.is_drawer(ui) {
            state.set_drawer_open(!state.is_drawer_open());
        } else if self.collapse != SidebarCollapse::None {
            state.open = !state.open;
        }
    }

    /// Consume the default Command/Ctrl+B shortcut for this sidebar.
    /// Call once per frame for the sidebar that should own the shortcut.
    pub fn handle_shortcut(&self, ui: &Ui, state: &mut SidebarState) {
        if (self.is_drawer(ui) || self.collapse != SidebarCollapse::None)
            && ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::B))
        {
            self.toggle(ui, state);
        }
    }

    /// Render an accessible trigger and toggle the current presentation when clicked.
    pub fn trigger(&self, ui: &mut Ui, state: &mut SidebarState) -> Response {
        let drawer = self.is_drawer(ui);
        let enabled = drawer || self.collapse != SidebarCollapse::None;
        let open = if drawer {
            state.drawer_open
        } else {
            state.open || !enabled
        };
        let label = if open {
            "Close sidebar"
        } else {
            "Open sidebar"
        };
        let response = ui.add_enabled(
            enabled,
            Button::icon(label, Icon::PanelLeft).variant(Variant::Outline),
        );
        if response.clicked() {
            self.toggle(ui, state);
        }
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_expanded(if drawer {
                state.drawer_open
            } else {
                state.open || !enabled
            })
        });
        state.trigger = Some(response.id);
        response.on_hover_text(label)
    }

    /// Show sticky header and footer slots with a scrolling content slot between them.
    /// To dismiss the drawer from a nested widget, call `ui.close_kind(egui::UiKind::Modal)`.
    pub fn show(
        &self,
        ui: &mut Ui,
        state: &mut SidebarState,
        mut render: impl FnMut(&mut Ui, SidebarView, SidebarRegion),
    ) {
        if self.is_drawer(ui) {
            state.drag_start_width = None;
            self.show_drawer(ui, state, &mut render);
            return;
        }

        state.set_drawer_open(false);
        Self::finish_drawer(ui, state);
        let icon_only = self.collapse == SidebarCollapse::Icon && !state.open;
        let frame = self.frame(ui, false);
        let bounds = ui.available_rect_before_wrap();
        let max = bounds.width().max(0.0);
        let resize_range = self
            .resize_range
            .as_ref()
            .map(|range| (*range.start()).min(max)..=(*range.end()).min(max));
        let expanded_width = (if let Some(range) = &resize_range {
            state
                .width
                .unwrap_or(self.width)
                .clamp(*range.start(), *range.end())
        } else {
            self.width
        })
        .min(max);
        let duration = if state.drag_start_width.is_some() {
            0.0
        } else {
            self.animation_duration
        };
        let openness = if self.collapse == SidebarCollapse::None {
            1.0
        } else {
            ui.ctx().animate_bool_with_time_and_easing(
                ui.make_persistent_id(self.id.with(self.collapse)),
                state.open,
                duration,
                egui::emath::easing::sin_in_out,
            )
        };
        let (width, show_icons) = if self.collapse == SidebarCollapse::Icon {
            let compact_width =
                self.icon_width + frame.outer_margin.sum().x + frame.stroke.width * 2.0;
            (
                egui::lerp(compact_width..=expanded_width, openness),
                openness < 0.35,
            )
        } else if self.collapse == SidebarCollapse::Offcanvas {
            (expanded_width * openness, false)
        } else {
            (expanded_width, false)
        };
        let view = SidebarView {
            icon_only: show_icons,
            drawer: false,
            rtl: self.rtl,
        };
        let panel_id = if icon_only {
            self.id.with("icons")
        } else {
            self.id
        };
        let panel = self
            .edge_panel(panel_id)
            .resizable(false)
            .show_separator_line(false)
            .exact_size(width.min(max))
            .frame(frame);

        let visible = width > 0.0;
        if visible {
            panel.show(ui, |ui| {
                if self.collapse == SidebarCollapse::Offcanvas && openness < 1.0 {
                    let mut rect = ui.max_rect();
                    let inner_width = (expanded_width - frame.total_margin().sum().x).max(0.0);
                    match self.side {
                        SidebarSide::Left => rect.min.x = rect.max.x - inner_width,
                        SidebarSide::Right => rect.max.x = rect.min.x + inner_width,
                    }
                    let mut sliding = ui.new_child(UiBuilder::new().max_rect(rect));
                    sliding.multiply_opacity(0.55 + 0.45 * openness);
                    self.contents(&mut sliding, view, &mut render);
                } else {
                    if self.collapse == SidebarCollapse::Icon && !show_icons {
                        ui.multiply_opacity(0.55 + 0.45 * openness);
                    }
                    self.contents(ui, view, &mut render);
                }
            });
        }
        if self.variant == SidebarVariant::Inset {
            let pass = ui.ctx().cumulative_pass_nr();
            let id = self.inset_layout_id(ui);
            ui.data_mut(|data| data.insert_temp(id, (pass, visible)));
        }
        self.edge_handle(ui, state, bounds, frame.outer_margin, resize_range);
    }

    /// Fill the remaining layout with an inset surface after showing the sidebar.
    /// In a scroll area with unbounded height, the surface grows with its contents.
    pub fn show_inset<R>(&self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
        if self.variant != SidebarVariant::Inset || self.is_drawer(ui) {
            return body(ui);
        }
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let pass = ui.ctx().cumulative_pass_nr();
        let id = self.inset_layout_id(ui);
        let sidebar_visible =
            ui.data(|data| data.get_temp::<(u64, bool)>(id)) == Some((pass, true));
        let horizontal_margin = if sidebar_visible {
            INSET_SIDE_MARGIN
        } else {
            INSET_MARGIN
        };
        let margin = Margin::symmetric(horizontal_margin, INSET_MARGIN);
        let background = ui.painter().add(egui::Shape::Noop);
        let inset = Frame::NONE
            .fill(t.background)
            .corner_radius(theme.radius())
            .outer_margin(margin)
            .shadow(Shadow {
                offset: [0, 1],
                blur: 4,
                spread: 0,
                color: egui::Color32::from_black_alpha(24),
            })
            .show(ui, |ui| {
                let available = ui.available_size_before_wrap();
                if available.x.is_finite() {
                    ui.set_min_width(available.x.max(0.0));
                }
                if available.y.is_finite() {
                    ui.set_min_height(available.y.max(0.0));
                }
                body(ui)
            });
        ui.painter().set(
            background,
            egui::Shape::rect_filled(inset.response.rect, 0, t.sidebar),
        );
        inset.inner
    }

    fn inset_layout_id(&self, ui: &Ui) -> Id {
        self.id.with(ui.ctx().viewport_id()).with("inset-layout")
    }

    fn edge_panel(&self, id: Id) -> Panel {
        match self.side {
            SidebarSide::Left => Panel::left(id),
            SidebarSide::Right => Panel::right(id),
        }
    }

    fn frame(&self, ui: &Ui, drawer: bool) -> Frame {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let frame = Frame::NONE.inner_margin(SIDEBAR_PADDING).fill(t.sidebar);
        if drawer || self.variant == SidebarVariant::Sidebar {
            frame.stroke(Stroke::new(1.0, t.sidebar_border))
        } else if self.variant == SidebarVariant::Floating {
            frame
                .stroke(Stroke::new(1.0, t.sidebar_border))
                .outer_margin(6)
                .corner_radius(theme.radius())
                .shadow(Shadow {
                    offset: [0, 2],
                    blur: 7,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(36),
                })
        } else {
            frame
        }
    }

    fn show_drawer(
        &self,
        ui: &Ui,
        state: &mut SidebarState,
        render: &mut impl FnMut(&mut Ui, SidebarView, SidebarRegion),
    ) {
        let id = ui.make_persistent_id(self.id).with("drawer");
        let openness = ui.ctx().animate_bool_with_time(
            id.with("slide"),
            state.drawer_open,
            self.animation_duration,
        );
        if openness <= 0.0 {
            Self::finish_drawer(ui, state);
            return;
        }
        state.drawer_was_visible = true;
        let bounds = ui.ctx().content_rect();
        let width = self.drawer_width.min((bounds.width() - 24.0).max(1.0));
        let offset = width * (1.0 - openness);
        let (align, slide_x) = match self.side {
            SidebarSide::Left => (Align2::LEFT_TOP, -offset),
            SidebarSide::Right => (Align2::RIGHT_TOP, offset),
        };
        let area = Modal::default_area(id)
            .accessible_name("Sidebar")
            .constrain(false)
            .fade_in(false)
            .anchor(align, vec2(slide_x, 0.0));
        let frame = self.frame(ui, true);
        let modal = Modal::new(id)
            .area(area)
            .frame(frame)
            .backdrop_color(egui::Color32::from_black_alpha(
                (100.0 * openness).round() as u8
            ))
            .show(ui.ctx(), |ui| {
                let size =
                    (vec2(width, bounds.height()) - frame.total_margin().sum()).max(Vec2::ZERO);
                ui.set_max_size(size);
                ui.set_min_size(size);
                if !state.drawer_open {
                    let opacity = ui.opacity();
                    ui.disable();
                    ui.set_opacity(opacity);
                }
                self.contents(
                    ui,
                    SidebarView {
                        icon_only: false,
                        drawer: true,
                        rtl: self.rtl,
                    },
                    &mut |ui, view, region| {
                        if region == SidebarRegion::Header {
                            let close = ui.add(Button::icon("Close sidebar", Icon::X));
                            if state.drawer_needs_focus && !ui.is_sizing_pass() {
                                close.request_focus();
                                state.drawer_needs_focus = false;
                            }
                            if close.clicked() {
                                ui.close();
                            }
                        }
                        render(ui, view, region);
                    },
                );
            });
        if state.drawer_open && modal.should_close() {
            state.set_drawer_open(false);
            ui.ctx().request_repaint();
        }
    }

    fn finish_drawer(ui: &Ui, state: &mut SidebarState) {
        if std::mem::take(&mut state.drawer_was_visible)
            && let Some(trigger) = state.trigger
        {
            ui.memory_mut(|memory| memory.request_focus(trigger));
        }
    }

    fn contents(
        &self,
        ui: &mut Ui,
        view: SidebarView,
        render: &mut impl FnMut(&mut Ui, SidebarView, SidebarRegion),
    ) {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        ui.visuals_mut().override_text_color = Some(t.sidebar_foreground);
        ui.style_mut().animation_time = self.animation_duration;
        let layout = Layout::top_down(if view.rtl { Align::Max } else { Align::Min });
        let mut slot = |ui: &mut Ui, region| {
            ui.scope_builder(UiBuilder::new().layout(layout), |ui| {
                render(ui, view, region)
            });
        };
        let fixed_slot = |panel: Panel| {
            panel
                .show_separator_line(false)
                .size_range(0.0..=f32::INFINITY)
                .frame(Frame::NONE)
        };
        fixed_slot(Panel::top("header")).show(ui, |ui| slot(ui, SidebarRegion::Header));
        fixed_slot(Panel::bottom("footer")).show(ui, |ui| slot(ui, SidebarRegion::Footer));
        let mut scroll = ScrollArea::vertical()
            .id_salt("sidebar-content")
            .auto_shrink([false, false]);
        if view.icon_only {
            scroll =
                scroll.scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        }
        scroll.show(ui, |ui| slot(ui, SidebarRegion::Content));
    }

    fn edge_handle(
        &self,
        ui: &Ui,
        state: &mut SidebarState,
        bounds: Rect,
        margin: Margin,
        resize_range: Option<RangeInclusive<f32>>,
    ) {
        use egui::{CursorIcon, Role, Sense, WidgetInfo, accesskit::Action};

        let can_toggle = self.rail && self.collapse != SidebarCollapse::None;
        let can_resize = resize_range.is_some();
        if !(can_toggle || can_resize) || !bounds.is_positive() {
            return;
        }

        let remaining = ui.available_rect_before_wrap();
        let (width, direction, inset) = match self.side {
            SidebarSide::Left => (
                remaining.left() - bounds.left(),
                1.0,
                f32::from(margin.right),
            ),
            SidebarSide::Right => (
                bounds.right() - remaining.right(),
                -1.0,
                f32::from(margin.left),
            ),
        };
        let distance = (width - inset).max(0.0);
        let x = match self.side {
            SidebarSide::Left => bounds.left() + distance,
            SidebarSide::Right => bounds.right() - distance,
        };
        let rect = Rect::from_center_size(
            egui::pos2(x, bounds.center().y),
            vec2(RAIL_WIDTH, bounds.height()),
        )
        .intersect(bounds);
        let id = ui.make_persistent_id(self.id.with("edge"));
        let response = ui.interact(
            rect,
            id,
            if can_resize {
                Sense::click_and_drag()
            } else {
                Sense::click()
            },
        );
        let label = match (can_toggle, can_resize) {
            (true, true) => "Toggle or resize sidebar",
            (true, false) => "Toggle sidebar",
            _ => "Resize sidebar",
        };
        let role = if can_toggle {
            Role::Button
        } else {
            Role::Splitter
        };
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(role, response.enabled(), label);
            if can_resize {
                info.value = Some(f64::from(width));
            }
            info
        });

        if response.hovered() || response.dragged() {
            ui.set_cursor_icon(if can_resize {
                CursorIcon::ResizeHorizontal
            } else {
                CursorIcon::PointingHand
            });
        }
        if response.hovered() || response.dragged() || response.has_focus() {
            let ring = Theme::current(ui.ctx()).tokens(ui.ctx()).sidebar_ring;
            let line_x = x + if width > 0.0 { -direction } else { direction };
            ui.painter().vline(
                line_x.clamp(rect.left(), rect.right()),
                rect.y_range(),
                Stroke::new(2.0, ring),
            );
        }

        if can_toggle && response.clicked() {
            state.open = !state.open;
            ui.ctx().request_repaint();
        }
        let expanded = state.open || self.collapse == SidebarCollapse::None;
        ui.ctx().accesskit_node_builder(id, |node| {
            if can_toggle {
                node.set_expanded(expanded);
            }
            if let Some(range) = &resize_range {
                node.set_min_numeric_value(f64::from(*range.start()));
                node.set_max_numeric_value(f64::from(*range.end()));
                node.set_numeric_value_step(8.0);
                node.add_action(Action::Increment);
                node.add_action(Action::Decrement);
            }
        });

        let Some(range) = resize_range else { return };
        if let Some(delta) = response.total_drag_delta() {
            let start = *state.drag_start_width.get_or_insert(width);
            let requested = start + delta.x * direction;
            if expanded || requested >= *range.start() {
                state.open = true;
                state.width = Some(requested.clamp(*range.start(), *range.end()));
                ui.ctx().request_repaint();
            }
        } else {
            state.drag_start_width = None;
        }

        let key_step = if response.has_focus() {
            ui.input_mut(|input| {
                let left = input.consume_key(Modifiers::NONE, Key::ArrowLeft);
                let right = input.consume_key(Modifiers::NONE, Key::ArrowRight);
                (f32::from(right) - f32::from(left)) * direction
            })
        } else {
            0.0
        };
        let accessibility_step = ui.input(|input| {
            input.num_accesskit_action_requests(id, Action::Increment) as f32
                - input.num_accesskit_action_requests(id, Action::Decrement) as f32
        });
        let steps = key_step + accessibility_step;
        if steps != 0.0 {
            let current = state
                .width
                .unwrap_or(self.width)
                .clamp(*range.start(), *range.end());
            state.open = true;
            state.width = Some((current + 8.0 * steps).clamp(*range.start(), *range.end()));
            ui.ctx().request_repaint();
        }
    }
}

fn show_disclosure_body(ui: &mut Ui, id: Id, open: bool, body: impl FnOnce(&mut Ui)) {
    let openness = ui.ctx().animate_bool_with_time_and_easing(
        id,
        open,
        ui.style().animation_time,
        egui::emath::easing::sin_in_out,
    );
    if openness == 0.0 {
        return;
    }
    let height_id = id.with("height");
    let height = ui.data(|data| data.get_temp::<f32>(height_id));
    let mut child = ui.new_child(UiBuilder::new().id_salt(id));
    if openness < 1.0 {
        let top = child.max_rect().top();
        let mut clip = child.clip_rect();
        clip.max.y = clip.max.y.min(top + height.unwrap_or(0.0) * openness);
        child.shrink_clip_rect(clip);
        if !open {
            let opacity = child.opacity();
            child.disable();
            child.set_opacity(opacity);
        }
        child.multiply_opacity(0.65 + 0.35 * openness);
    }
    body(&mut child);
    let mut rect = child.min_rect();
    let measured = rect.height();
    ui.data_mut(|data| data.insert_temp(height_id, measured));
    rect.max.y = rect.min.y + measured * openness;
    ui.advance_cursor_after_rect(rect);
}

impl SidebarView {
    /// Animate a submenu below its disclosure button. Pass the current open state each frame.
    pub fn collapsible_submenu(
        self,
        ui: &mut Ui,
        trigger: &Response,
        open: bool,
        body: impl FnOnce(&mut Ui),
    ) {
        if !self.icon_only {
            show_disclosure_body(ui, trigger.id.with("submenu"), open, |ui| {
                self.submenu(ui, body)
            });
        }
    }

    /// Draw a separator using the sidebar's border color.
    pub fn separator(self, ui: &mut Ui) {
        let theme = Theme::current(ui.ctx());
        let color = theme.tokens(ui.ctx()).sidebar_border;
        let (rect, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 9.0), egui::Sense::hover());
        ui.painter()
            .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, color));
    }

    /// Indent a submenu and paint its guide line alongside the items.
    pub fn submenu(self, ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
        if self.icon_only {
            return;
        }
        let inset = if self.rtl {
            Margin {
                right: 14,
                ..Margin::ZERO
            }
        } else {
            Margin {
                left: 14,
                ..Margin::ZERO
            }
        };
        let response = Frame::NONE.inner_margin(inset).show(ui, body).response;
        let color = Theme::current(ui.ctx()).tokens(ui.ctx()).sidebar_border;
        let rect = response.rect;
        let x = if self.rtl {
            rect.right() - 7.0
        } else {
            rect.left() + 7.0
        };
        ui.painter()
            .vline(x, rect.y_range(), Stroke::new(1.0, color));
    }

    /// Draw a loading placeholder with the same height as a menu row.
    pub fn skeleton(self, ui: &mut Ui) {
        let color = Theme::current(ui.ctx()).tokens(ui.ctx()).sidebar_accent;
        let (row, _) =
            ui.allocate_exact_size(vec2(ui.available_width(), 30.0), egui::Sense::hover());
        let center = if self.icon_only {
            row.center()
        } else {
            let x = if self.rtl {
                row.right() - 14.0
            } else {
                row.left() + 14.0
            };
            egui::pos2(x, row.center().y)
        };
        ui.painter()
            .rect_filled(Rect::from_center_size(center, Vec2::splat(14.0)), 4, color);
        if !self.icon_only {
            let width = (row.width() - 36.0).clamp(0.0, 100.0);
            let x = if self.rtl {
                row.right() - 29.0 - width
            } else {
                row.left() + 29.0
            };
            let text = Rect::from_min_size(egui::pos2(x, row.center().y - 4.0), vec2(width, 8.0));
            ui.painter().rect_filled(text, 3, color);
        }
    }
}
