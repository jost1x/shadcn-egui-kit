use egui::{Context, Response, RichText, Role, Sense, Ui, Widget, WidgetInfo, pos2, vec2};

use super::Icon;
use crate::Theme;

/// Linear progress with a determinate or indeterminate value.
pub struct Progress<'a> {
    label: &'a str,
    fraction: Option<f32>,
    width: Option<f32>,
}

impl<'a> Progress<'a> {
    pub fn new(label: &'a str, fraction: f32) -> Self {
        Self {
            label,
            fraction: Some(if fraction.is_nan() {
                0.0
            } else {
                fraction.clamp(0.0, 1.0)
            }),
            width: None,
        }
    }

    pub fn indeterminate(label: &'a str) -> Self {
        Self {
            label,
            fraction: None,
            width: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(1.0));
        self
    }
}

impl Widget for Progress<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let t = Theme::current(ui.ctx());
        let t = t.tokens(ui.ctx());
        let width = self
            .width
            .unwrap_or(ui.available_width())
            .min(ui.available_width())
            .max(1.0);
        let (rect, response) = ui.allocate_exact_size(vec2(width, 8.0), Sense::hover());
        response.widget_info(|| {
            let mut info =
                WidgetInfo::labeled(Role::ProgressIndicator, response.enabled(), self.label);
            info.value = self.fraction.map(f64::from);
            info
        });
        if self.fraction.is_some() {
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_min_numeric_value(0.0);
                node.set_max_numeric_value(1.0);
            });
        }
        if ui.is_rect_visible(rect) {
            ui.painter().rect_filled(rect, 4, t.muted);
            let (start, end) = match self.fraction {
                Some(value) => (0.0, value),
                None => {
                    let phase = cycle(ui.ctx(), 1.25);
                    let start = phase * 1.32 - 0.32;
                    (start.max(0.0), (start + 0.32).min(1.0))
                }
            };
            if end > start {
                let bar = egui::Rect::from_x_y_ranges(
                    (rect.left() + rect.width() * start)..=(rect.left() + rect.width() * end),
                    rect.y_range(),
                );
                ui.painter().rect_filled(bar, 4, t.primary);
            }
        }
        response
    }
}

/// Placeholder for content that is loading.
pub struct Skeleton {
    size: egui::Vec2,
    radius: Option<u8>,
    animated: bool,
}

impl Skeleton {
    pub fn new(size: egui::Vec2) -> Self {
        Self {
            size: size.max(egui::Vec2::ZERO),
            radius: None,
            animated: true,
        }
    }
    pub fn radius(mut self, radius: u8) -> Self {
        self.radius = Some(radius);
        self
    }
    pub fn animated(mut self, animated: bool) -> Self {
        self.animated = animated;
        self
    }
}

impl Widget for Skeleton {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let (rect, response) =
            ui.allocate_exact_size(self.size.min(ui.available_size()), Sense::hover());
        if ui.is_rect_visible(rect) {
            let opacity = if self.animated {
                let phase = cycle(ui.ctx(), 1.8);
                0.55 + 0.45 * (0.5 + 0.5 * (phase * std::f32::consts::TAU).cos())
            } else {
                1.0
            };
            let radius = self
                .radius
                .map(egui::CornerRadius::same)
                .unwrap_or(theme.radius());
            ui.painter()
                .rect_filled(rect, radius, t.muted.gamma_multiply(opacity));
        }
        response
    }
}

/// Empty content with a title, optional description and icon, and caller-provided actions.
pub struct Empty<'a> {
    title: &'a str,
    description: Option<&'a str>,
    icon: Option<Icon>,
}

impl<'a> Empty<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: None,
            icon: None,
        }
    }
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn show<R>(
        self,
        ui: &mut Ui,
        actions: impl FnOnce(&mut Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        egui::Frame::NONE.inner_margin(16).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.set_min_width(ui.available_width());
                if let Some(icon) = self.icon {
                    let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                    ui.painter().rect_filled(rect, theme.radius(), t.muted);
                    icon.paint(ui, pos2(rect.center().x, rect.center().y), t.foreground);
                }
                ui.heading(self.title);
                if let Some(description) = self.description {
                    ui.add(
                        egui::Label::new(RichText::new(description).color(t.muted_foreground))
                            .wrap(),
                    );
                }
                actions(ui)
            })
            .inner
        })
    }
}

fn cycle(ctx: &Context, seconds: f64) -> f32 {
    ctx.request_repaint_after_secs(1.0 / 30.0);
    ctx.input(|input| (input.time.rem_euclid(seconds) / seconds) as f32)
}
