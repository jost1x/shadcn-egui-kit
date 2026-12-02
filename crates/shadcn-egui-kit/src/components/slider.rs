use std::ops::RangeInclusive;

use egui::{Color32, Rect, Response, Stroke, Ui, Widget, pos2, vec2};

use crate::Theme;

use super::Label;

const TRACK_HEIGHT: f32 = 4.0;
const THUMB_RADIUS: f32 = 6.0;
const HIT_HEIGHT: f32 = 24.0;

/// Labeled numeric slider.
pub struct Slider<'a> {
    label: &'a str,
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    width: Option<f32>,
    step: Option<f32>,
}

impl<'a> Slider<'a> {
    pub fn new(label: &'a str, value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            label,
            value,
            range,
            width: None,
            step: None,
        }
    }

    /// Sets the desired width in logical points, capped by the available width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Sets a positive step in value units for pointer and keyboard input.
    pub fn step_by(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }
}

impl Widget for Slider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            let label = ui.add(Label::new(self.label));
            let start = f64::from(*self.range.start());
            let span = f64::from(*self.range.end()) - start;
            let response = ui
                .scope(|ui| {
                    let width = self.width.unwrap_or(ui.spacing().slider_width);
                    ui.spacing_mut().slider_width = width
                        .min(ui.available_width())
                        .max(2.0 * THUMB_RADIUS + 1.0);
                    let height = HIT_HEIGHT.max(ui.text_style_height(&egui::TextStyle::Body));
                    ui.spacing_mut().interact_size.y = height;
                    let visuals = ui.visuals_mut();
                    for state in [
                        &mut visuals.widgets.noninteractive,
                        &mut visuals.widgets.inactive,
                        &mut visuals.widgets.hovered,
                        &mut visuals.widgets.active,
                    ] {
                        state.bg_fill = Color32::TRANSPARENT;
                        state.fg_stroke = Stroke::NONE;
                    }
                    // egui uses hitbox height divided by 2.5 for its base handle radius.
                    // Match its horizontal inset to our painted thumb.
                    let mut slider = egui::Slider::new(self.value, self.range)
                        .show_value(false)
                        .trailing_fill(false)
                        .handle_shape(egui::style::HandleShape::Rect {
                            aspect_ratio: THUMB_RADIUS / (height / 2.5),
                        });
                    if let Some(step) = self.step.filter(|step| step.is_finite() && *step > 0.0) {
                        slider = slider.step_by(f64::from(step));
                    }
                    ui.add(slider)
                })
                .inner
                .labelled_by(label.id);

            if ui.is_rect_visible(response.rect) {
                let rect = response.rect;
                let enabled = response.enabled();
                let ratio = if span == 0.0 {
                    0.0
                } else {
                    ((f64::from(*self.value) - start) / span).clamp(0.0, 1.0) as f32
                };
                let ratio = if ratio.is_finite() { ratio } else { 0.0 };
                let center = pos2(
                    egui::lerp(
                        (rect.left() + THUMB_RADIUS)..=(rect.right() - THUMB_RADIUS),
                        ratio,
                    ),
                    rect.center().y,
                );
                let track = Rect::from_center_size(rect.center(), vec2(rect.width(), TRACK_HEIGHT));
                let painter = ui.painter();
                let progress_end = if enabled {
                    center.x
                } else {
                    let thumb_edge = THUMB_RADIUS - 0.5;
                    let left_of_thumb =
                        Rect::from_min_max(track.min, pos2(center.x - thumb_edge, track.bottom()));
                    let right_of_thumb =
                        Rect::from_min_max(pos2(center.x + thumb_edge, track.top()), track.max);
                    painter
                        .with_clip_rect(left_of_thumb)
                        .rect_filled(track, 2, t.muted);
                    painter
                        .with_clip_rect(right_of_thumb)
                        .rect_filled(track, 2, t.muted);
                    center.x - thumb_edge
                };
                if enabled {
                    painter.rect_filled(track, 2, t.muted);
                }
                painter
                    .with_clip_rect(Rect::from_min_max(
                        track.min,
                        pos2(progress_end, track.bottom()),
                    ))
                    .rect_filled(track, 2, t.primary);
                let thumb_hovered = response
                    .hover_pos()
                    .is_some_and(|pos| pos.distance(center) <= THUMB_RADIUS + 8.0);
                if enabled && (thumb_hovered || response.dragged() || response.has_focus()) {
                    painter.circle_filled(center, THUMB_RADIUS + 3.0, t.ring.gamma_multiply(0.5));
                }
                painter.circle(
                    center,
                    THUMB_RADIUS - 0.5,
                    Color32::WHITE,
                    Stroke::new(1.0, t.ring),
                );
            }
            response
        })
        .inner
    }
}
