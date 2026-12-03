use egui::{
    Align, Align2, Color32, Context, Frame, Id, Layout, Modal, RichText, ScrollArea, Stroke, Ui,
    Vec2, vec2,
};

use super::{Button, Icon};
use crate::Theme;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    Left,
    #[default]
    Right,
    Top,
    Bottom,
}

/// Caller-owned visibility. The sheet keeps its own transition and focus state.
#[derive(Clone, Debug, Default)]
pub struct SheetState {
    open: bool,
    focus_on_open: bool,
    visible: bool,
}

impl SheetState {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn set_open(&mut self, open: bool) {
        if self.open != open {
            self.focus_on_open = open;
            self.open = open;
        }
    }

    pub(crate) fn finish(&mut self, ctx: &Context, trigger: Option<Id>) {
        if std::mem::take(&mut self.visible)
            && let Some(trigger) = trigger
        {
            ctx.memory_mut(|memory| memory.request_focus(trigger));
        }
    }
}

/// A modal panel that slides from the viewport edge.
pub struct Sheet<'a> {
    id: Id,
    title: &'a str,
    description: Option<&'a str>,
    side: SheetSide,
    size: f32,
    duration: f32,
    trigger: Option<Id>,
}

impl<'a> Sheet<'a> {
    pub fn new(id: Id, title: &'a str) -> Self {
        Self {
            id,
            title,
            description: None,
            side: SheetSide::Right,
            size: 360.0,
            duration: 0.26,
            trigger: None,
        }
    }

    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }
    /// Width for left and right sheets, height for top and bottom sheets.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size.max(48.0);
        self
    }
    pub fn animation_duration(mut self, seconds: f32) -> Self {
        if seconds.is_finite() {
            self.duration = seconds.max(0.0);
        }
        self
    }
    pub fn return_focus_to(mut self, trigger: Id) -> Self {
        self.trigger = Some(trigger);
        self
    }

    /// Show the header and scrolling body. Use `ui.close_kind(egui::UiKind::Modal)` from nested controls.
    pub fn show(self, ctx: &Context, state: &mut SheetState, body: impl FnOnce(&mut Ui)) {
        let theme = Theme::current(ctx);
        let t = theme.tokens(ctx);
        let frame = Frame::NONE
            .fill(t.popover)
            .stroke(Stroke::new(1.0, t.border))
            .inner_margin(16);
        self.show_surface(ctx, state, frame, |ui, opening| {
            ui.visuals_mut().override_text_color = Some(t.popover_foreground);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), 32.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    close_button(ui, opening);
                    ui.allocate_ui_with_layout(
                        vec2(ui.available_width(), 32.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(egui::Label::new(RichText::new(self.title).strong()).truncate());
                        },
                    );
                },
            );
            if let Some(description) = self.description {
                ui.label(RichText::new(description).color(t.muted_foreground));
            }
            ui.add_space(8.0);
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, body);
        });
    }

    pub(super) fn show_surface(
        &self,
        ctx: &Context,
        state: &mut SheetState,
        frame: Frame,
        body: impl FnOnce(&mut Ui, bool),
    ) {
        let id = self.id;
        let progress = ctx.animate_bool_with_time_and_easing(
            id.with("slide"),
            state.open,
            self.duration,
            egui::emath::easing::sin_in_out,
        );
        if progress <= 0.0 {
            state.finish(ctx, self.trigger);
            return;
        }
        state.visible = true;
        let bounds = ctx.content_rect().size();
        let (size, align, direction) = match self.side {
            SheetSide::Left => (
                vec2(self.size.min((bounds.x - 24.0).max(1.0)), bounds.y),
                Align2::LEFT_TOP,
                vec2(-1.0, 0.0),
            ),
            SheetSide::Right => (
                vec2(self.size.min((bounds.x - 24.0).max(1.0)), bounds.y),
                Align2::RIGHT_TOP,
                vec2(1.0, 0.0),
            ),
            SheetSide::Top => (
                vec2(bounds.x, self.size.min((bounds.y - 24.0).max(1.0))),
                Align2::LEFT_TOP,
                vec2(0.0, -1.0),
            ),
            SheetSide::Bottom => (
                vec2(bounds.x, self.size.min((bounds.y - 24.0).max(1.0))),
                Align2::LEFT_BOTTOM,
                vec2(0.0, 1.0),
            ),
        };
        let offset = direction * size * (1.0 - progress);
        let area = Modal::default_area(id)
            .anchor(align, offset)
            .constrain(false)
            .fade_in(false)
            .accessible_name(self.title);
        let modal = Modal::new(id)
            .area(area)
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha((100.0 * progress).round() as u8))
            .show(ctx, |ui| {
                let size = (size - frame.total_margin().sum()).max(Vec2::ZERO);
                ui.set_max_size(size);
                ui.set_min_size(size);
                if !state.open {
                    let opacity = ui.opacity();
                    ui.disable();
                    ui.set_opacity(opacity);
                }
                let opening = state.focus_on_open && ui.is_visible() && !ui.is_sizing_pass();
                body(ui, opening);
                if opening {
                    state.focus_on_open = false;
                }
            });
        ctx.accesskit_node_builder(modal.response.id, |node| {
            node.set_role(egui::Role::Dialog);
            node.set_label(self.title);
            node.set_modal();
        });
        if state.open && modal.should_close() {
            state.set_open(false);
            ctx.request_repaint();
        }
    }
}

pub(super) fn close_button(ui: &mut Ui, opening: bool) {
    let close = ui.add(Button::icon("Close panel", Icon::X));
    if opening {
        close.request_focus();
    }
    if close.clicked() {
        ui.close_kind(egui::UiKind::Modal);
    }
}
