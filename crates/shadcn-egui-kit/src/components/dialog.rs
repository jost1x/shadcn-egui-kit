use std::sync::Arc;

use egui::{
    Align, Color32, Context, Frame, Id, Layout, RichText, Shape, Ui, Vec2, epaint::ClippedShape,
};

use crate::Theme;
use crate::theme::typography::{BODY_SIZE, TITLE_SIZE, medium_font};

use super::{Button, Icon, appearance::surface};

#[derive(Clone)]
struct DialogPaint {
    shapes: Arc<[ClippedShape]>,
    size: Vec2,
    opacity: f32,
}

/// Modal dialog with caller-owned open state.
pub struct Dialog<'a> {
    id: Id,
    title: &'a str,
    description: Option<&'a str>,
    trigger: Option<Id>,
    alert: bool,
}

impl<'a> Dialog<'a> {
    pub fn new(id: Id, title: &'a str) -> Self {
        Self {
            id,
            title,
            description: None,
            trigger: None,
            alert: false,
        }
    }
    pub fn description(mut self, text: &'a str) -> Self {
        self.description = Some(text);
        self
    }
    /// Returns keyboard focus to this trigger when the dialog closes.
    pub fn return_focus_to(mut self, trigger: Id) -> Self {
        self.trigger = Some(trigger);
        self
    }
    pub fn show<R>(
        self,
        ctx: &Context,
        open: &mut bool,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        self.show_inner(ctx, open, body, None::<fn(&mut Ui, bool)>)
    }

    /// Shows a dialog with a separate, right-aligned action footer.
    /// Add the primary action first so it appears at the right edge.
    pub fn show_with_footer<R>(
        self,
        ctx: &Context,
        open: &mut bool,
        body: impl FnOnce(&mut Ui) -> R,
        footer: impl FnOnce(&mut Ui),
    ) -> Option<R> {
        self.show_inner(ctx, open, body, Some(|ui: &mut Ui, _| footer(ui)))
    }

    pub(super) fn show_alert(
        mut self,
        ctx: &Context,
        open: &mut bool,
        footer: impl FnOnce(&mut Ui, bool),
    ) {
        self.alert = true;
        self.show_inner(ctx, open, |_| (), Some(footer));
    }

    fn show_inner<R>(
        self,
        ctx: &Context,
        open: &mut bool,
        body: impl FnOnce(&mut Ui) -> R,
        footer: Option<impl FnOnce(&mut Ui, bool)>,
    ) -> Option<R> {
        let state_id = self.id.with("open");
        let paint_id = self.id.with("exit-paint");
        let was_open = ctx.data(|data| data.get_temp::<bool>(state_id).unwrap_or(false));
        let opacity = ctx.animate_bool_with_time_and_easing(
            self.id.with("fade"),
            *open,
            0.18,
            egui::emath::easing::sin_out,
        );
        let restore_focus = || {
            if let Some(trigger) = self.trigger {
                ctx.memory_mut(|memory| memory.request_focus(trigger));
            }
        };
        if !*open {
            let paint = ctx.data(|data| data.get_temp::<DialogPaint>(paint_id));
            ctx.data_mut(|data| data.remove::<bool>(state_id));
            if let Some(paint) = &paint
                && opacity > 0.0
            {
                // Keep the modal layer during the exit without running the caller's UI again.
                egui::Modal::new(self.id)
                    .area(egui::Modal::default_area(self.id).fade_in(false))
                    .frame(Frame::NONE)
                    .backdrop_color(Color32::TRANSPARENT)
                    .show(ctx, |ui| {
                        ui.set_min_size(paint.size);
                        let mut painter = ui.painter().clone();
                        painter.multiply_opacity((opacity / paint.opacity).min(1.0));
                        for shape in paint.shapes.iter() {
                            painter
                                .with_clip_rect(shape.clip_rect)
                                .add(shape.shape.clone());
                        }
                    });
                return None;
            }
            ctx.data_mut(|data| data.remove::<DialogPaint>(paint_id));
            if was_open || paint.is_some() {
                restore_focus();
            }
            return None;
        }
        let theme = Theme::current(ctx);
        let t = theme.tokens(ctx);
        let viewport = ctx.content_rect();
        let width = (viewport.width() - 32.0).clamp(1.0, 384.0);
        let body_height =
            (viewport.height() - if footer.is_some() { 170.0 } else { 110.0 }).max(32.0);
        let backdrop_alpha = if ctx.theme() == egui::Theme::Light {
            30
        } else {
            128
        };
        let modal = egui::Modal::new(self.id)
            .area(egui::Modal::default_area(self.id).fade_in(false))
            .frame(
                surface(&theme, t.popover, t.border)
                    .inner_margin(0)
                    .multiply_with_opacity(opacity),
            )
            .backdrop_color(Color32::from_black_alpha(backdrop_alpha).gamma_multiply(opacity))
            .show(ctx, |ui| {
                ui.multiply_opacity(opacity);
                ui.set_width(width);
                ui.visuals_mut().override_text_color = Some(t.popover_foreground);
                ui.spacing_mut().item_spacing.y = 0.0;
                let opening = !was_open && !ui.is_sizing_pass();
                if opening {
                    ctx.data_mut(|data| data.insert_temp(state_id, true));
                }
                let content = egui::Frame::NONE
                    .inner_margin(16)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 8.0;
                        if self.alert {
                            ui.label(RichText::new(self.title).font(medium_font(ui, TITLE_SIZE)));
                        } else {
                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width(), 32.0),
                                Layout::right_to_left(Align::Center),
                                |ui| {
                                    let close = ui.add(Button::icon("Close dialog", Icon::X));
                                    if opening {
                                        close.request_focus();
                                    }
                                    if close.clicked() {
                                        ui.close();
                                    }
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(ui.available_width(), 32.0),
                                        Layout::left_to_right(Align::Center),
                                        |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(self.title)
                                                        .font(medium_font(ui, TITLE_SIZE)),
                                                )
                                                .wrap(),
                                            );
                                        },
                                    );
                                },
                            );
                        }
                        if let Some(description) = self.description {
                            ui.label(
                                RichText::new(description)
                                    .size(BODY_SIZE)
                                    .color(t.muted_foreground),
                            );
                        }
                        if self.alert {
                            body(ui)
                        } else {
                            egui::ScrollArea::vertical()
                                .max_height(body_height)
                                .show(ui, body)
                                .inner
                        }
                    })
                    .inner;
                if let Some(footer) = footer {
                    ui.scope(|ui| {
                        ui.visuals_mut().widgets.noninteractive.bg_stroke.color = t.border;
                        ui.add(egui::Separator::default().spacing(1.0));
                        let fill = egui::lerp(
                            egui::Rgba::from(t.popover)..=egui::Rgba::from(t.muted),
                            0.55,
                        );
                        let radius = theme.radius();
                        egui::Frame::NONE
                            .fill(fill.into())
                            .corner_radius(egui::CornerRadius {
                                nw: 0,
                                ne: 0,
                                sw: radius.sw,
                                se: radius.se,
                            })
                            .inner_margin(16)
                            .show(ui, |ui| {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(ui.available_width(), 32.0),
                                    Layout::right_to_left(Align::Center).with_main_wrap(true),
                                    |ui| footer(ui, opening),
                                )
                            });
                    });
                }
                (content, ui.is_sizing_pass())
            });
        ctx.accesskit_node_builder(modal.response.id, |node| {
            node.set_role(if self.alert {
                egui::Role::AlertDialog
            } else {
                egui::Role::Dialog
            });
            node.set_label(self.title);
            node.set_modal();
        });
        if !modal.inner.1 && opacity > 0.0 {
            let shapes = ctx.graphics(|layers| {
                layers.get(modal.response.layer_id).map(|list| {
                    list.all_entries()
                        .filter(|entry| !matches!(entry.shape, Shape::Noop | Shape::Callback(_)))
                        .cloned()
                        .collect()
                })
            });
            if let Some(shapes) = shapes {
                let paint = DialogPaint {
                    shapes,
                    size: modal.response.rect.size(),
                    opacity,
                };
                ctx.data_mut(|data| data.insert_temp(paint_id, paint));
            }
        }
        if modal.should_close() && (!self.alert || !modal.backdrop_response.clicked()) {
            *open = false;
            // The modal layer owns focus until egui finishes this pass.
            ctx.request_repaint();
        }
        Some(modal.inner.0)
    }
}
