use egui::{
    Align, Align2, Color32, Context, Id, Layout, Response, RichText, Role, Sense, Shadow, Stroke,
    StrokeKind, TextStyle, Ui, UiBuilder, UiKind, WidgetInfo, vec2,
};
use std::{collections::VecDeque, time::Duration};

use super::{Icon, appearance::surface};
use crate::{Theme, theme::typography::medium_font};

const VIEWPORT_MARGIN: f32 = 24.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastKind {
    #[default]
    Default,
    Success,
    Error,
}

pub struct Toast<A = ()> {
    title: String,
    detail: Option<String>,
    action: Option<(String, A)>,
    duration: Option<Duration>,
    kind: ToastKind,
}

impl<A> Toast<A> {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            detail: None,
            action: None,
            duration: Some(Duration::from_secs(5)),
            kind: ToastKind::Default,
        }
    }

    pub fn description(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn action(mut self, label: impl Into<String>, value: A) -> Self {
        self.action = Some((label.into(), value));
        self
    }
    /// Pass `None` to keep the notification visible until dismissed.
    pub fn duration(mut self, duration: Option<Duration>) -> Self {
        self.duration = duration;
        self
    }
}

struct Entry<A> {
    id: u64,
    toast: Toast<A>,
    remaining: Option<f64>,
    first_seen: Option<f64>,
    last_seen: Option<f64>,
    paused: bool,
}

/// Caller-owned notification queue. Draw it once after the main UI.
pub struct Toaster<A = ()> {
    id: Id,
    next_id: u64,
    entries: VecDeque<Entry<A>>,
}

impl<A> Toaster<A> {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            next_id: 0,
            entries: VecDeque::new(),
        }
    }

    pub fn push(&mut self, toast: Toast<A>) {
        let remaining = toast.duration.map(|duration| duration.as_secs_f64());
        self.entries.push_back(Entry {
            id: self.next_id,
            toast,
            remaining,
            first_seen: None,
            last_seen: None,
            paused: false,
        });
        self.next_id = self.next_id.wrapping_add(1);
    }

    /// Returns actions activated in this pass. Expiry pauses on pointer hover or keyboard focus.
    pub fn show(&mut self, ctx: &Context) -> Vec<A> {
        if self.entries.is_empty() {
            return Vec::new();
        }
        let time = ctx.input(|i| i.time);
        if ctx.memory(|memory| memory.top_modal_layer().is_some()) {
            // A modal owns interaction. Do not age notifications while they are hidden.
            for entry in &mut self.entries {
                entry.last_seen = None;
            }
            return Vec::new();
        }
        let mut resolved = Vec::new();
        egui::Area::new(self.id)
            .kind(UiKind::GenericArea)
            .anchor(Align2::RIGHT_BOTTOM, egui::Vec2::splat(-VIEWPORT_MARGIN))
            .order(egui::Order::Foreground)
            .fade_in(false)
            .show(ctx, |ui| {
                ui.set_width(
                    (ctx.content_rect().width() - 2.0 * VIEWPORT_MARGIN).clamp(1.0, 384.0),
                );
                let pointer = ui.input(|i| i.pointer.hover_pos());
                let viewport = ctx.content_rect();
                let visible = if viewport.height() < 440.0 { 1 } else { 3 };
                for entry in self.entries.iter_mut().take(visible) {
                    let first = *entry.first_seen.get_or_insert(time);
                    let elapsed = entry
                        .last_seen
                        .replace(time)
                        .map_or(0.0, |last| (time - last).max(0.0));
                    if !entry.paused
                        && let Some(remaining) = entry.remaining.as_mut()
                    {
                        *remaining -= elapsed;
                        if *remaining <= 0.0 {
                            resolved.push((entry.id, false));
                            continue;
                        }
                    }
                    let opacity = ((time - first) / 0.18).clamp(0.0, 1.0) as f32;
                    if opacity < 1.0 {
                        ctx.request_repaint();
                    }
                    let row = ui.scope_builder(
                        UiBuilder::new()
                            .id_salt(entry.id)
                            .accessibility_role(if entry.toast.kind == ToastKind::Error {
                                egui::Role::Alert
                            } else {
                                egui::Role::Status
                            })
                            .accessibility_label(&entry.toast.title),
                        |ui| {
                            ui.multiply_opacity(opacity);
                            toast_row(ui, &entry.toast)
                        },
                    );
                    entry.paused = pointer
                        .is_some_and(|pointer| row.response.rect.contains(pointer))
                        || row.inner.2;
                    if row.inner.0 || row.inner.1 {
                        resolved.push((entry.id, row.inner.1));
                    } else if !entry.paused
                        && let Some(remaining) = entry.remaining
                    {
                        ctx.request_repaint_after(Duration::from_secs_f64(remaining.max(0.0)));
                    }
                }
            });
        let mut actions = Vec::new();
        for (id, invoke) in resolved {
            if let Some(index) = self.entries.iter().position(|entry| entry.id == id)
                && let Some(entry) = self.entries.remove(index)
                && invoke
                && let Some((_, action)) = entry.toast.action
            {
                actions.push(action);
            }
            ctx.request_repaint();
        }
        actions
    }
}

fn toast_row<A>(ui: &mut Ui, toast: &Toast<A>) -> (bool, bool, bool) {
    let theme = Theme::current(ui.ctx());
    let tokens = theme.tokens(ui.ctx());
    let radius = egui::CornerRadius::same(theme.radius().nw.saturating_add(6));
    let shadow = Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(if ui.visuals().dark_mode { 64 } else { 29 }),
    };
    surface(&theme, tokens.popover, tokens.border)
        .corner_radius(radius)
        .inner_margin(16)
        .shadow(shadow)
        .show(ui, |ui| {
            ui.visuals_mut().override_text_color = Some(tokens.popover_foreground);
            let width = ui.available_width();
            let gap = 12.0;
            let close_width = 24.0;
            let action_height = 28.0;
            let action_width = toast.action.as_ref().map(|(label, _)| {
                let font = TextStyle::Small.resolve(ui.style());
                let preferred = ui
                    .painter()
                    .layout_no_wrap(label.clone(), font, tokens.foreground)
                    .size()
                    .x
                    + 20.0;
                preferred.min((width * 0.38).max(28.0))
            });
            let text_width = (width
                - close_width
                - gap
                - action_width.map_or(0.0, |action_width| action_width + gap))
            .max(1.0);
            let foreground = if toast.kind == ToastKind::Error {
                tokens.destructive
            } else {
                tokens.popover_foreground
            };
            let title = ui.painter().layout(
                toast.title.clone(),
                medium_font(ui, 14.0),
                foreground,
                text_width,
            );
            let detail = toast.detail.as_ref().map(|detail| {
                ui.painter().layout(
                    detail.clone(),
                    TextStyle::Body.resolve(ui.style()),
                    tokens.muted_foreground,
                    text_width,
                )
            });
            let text_height =
                title.size().y + detail.as_ref().map_or(0.0, |detail| 4.0 + detail.size().y);

            ui.allocate_ui_with_layout(
                vec2(width, text_height.max(action_height)),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    let close = dismiss_button(ui, close_width, action_height);

                    let action = toast.action.as_ref().zip(action_width).map(
                        |((label, _), action_width)| {
                            ui.allocate_ui_with_layout(
                                vec2(action_width, action_height),
                                Layout::left_to_right(Align::Center),
                                |ui| {
                                    ui.spacing_mut().interact_size.y = action_height;
                                    ui.add(
                                        egui::Button::new(RichText::new(label).small())
                                            .min_size(vec2(action_width, action_height))
                                            .truncate()
                                            .fill(tokens.popover)
                                            .stroke(Stroke::new(1.0, tokens.border)),
                                    )
                                },
                            )
                            .inner
                        },
                    );

                    ui.allocate_ui_with_layout(
                        vec2(text_width, text_height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.add(egui::Label::new(title));
                            if let Some(detail) = detail {
                                ui.add(egui::Label::new(detail));
                            }
                        },
                    );
                    (
                        close.clicked(),
                        action.as_ref().is_some_and(Response::clicked),
                        close.has_focus() || action.as_ref().is_some_and(Response::has_focus),
                    )
                },
            )
            .inner
        })
        .inner
}

fn dismiss_button(ui: &mut Ui, width: f32, height: f32) -> Response {
    let theme = Theme::current(ui.ctx());
    let tokens = theme.tokens(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    response.widget_info(|| {
        WidgetInfo::labeled(Role::Button, response.enabled(), "Dismiss notification")
    });
    let radius = theme.radius() - 4;
    let color = if response.hovered() || response.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, radius, tokens.accent);
        tokens.accent_foreground
    } else {
        tokens.muted_foreground
    };
    Icon::X.paint(ui, rect.center(), color);
    if response.has_focus() && response.enabled() {
        ui.painter().rect_stroke(
            rect,
            radius,
            Stroke::new(1.5, tokens.ring),
            StrokeKind::Inside,
        );
    }
    response
}
