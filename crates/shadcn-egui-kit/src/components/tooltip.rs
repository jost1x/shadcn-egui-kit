use egui::{
    Color32, CornerRadius, FontId, Margin, Rect, RectAlign, Response, Shape, Stroke, TextStyle, Ui,
    pos2,
};

use crate::Theme;

/// Preferred position of a tooltip relative to its anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipSide {
    Left,
    #[default]
    Top,
    Bottom,
    Right,
}

impl TooltipSide {
    const fn align(self) -> RectAlign {
        match self {
            Self::Left => RectAlign::LEFT,
            Self::Top => RectAlign::TOP,
            Self::Bottom => RectAlign::BOTTOM,
            Self::Right => RectAlign::RIGHT,
        }
    }
}

/// Supplemental information attached to a widget.
pub struct Tooltip;
impl Tooltip {
    pub fn show<R>(
        anchor: &Response,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> Option<egui::InnerResponse<R>> {
        Self::show_at(anchor, TooltipSide::Top, body)
    }

    /// Shows a tooltip on the preferred side of its anchor.
    pub fn show_at<R>(
        anchor: &Response,
        side: TooltipSide,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> Option<egui::InnerResponse<R>> {
        let theme = Theme::current(&anchor.ctx);
        let t = theme.tokens(&anchor.ctx);
        let mut tooltip = if anchor.has_focus() {
            egui::Tooltip::for_widget(anchor)
        } else if anchor.enabled() {
            egui::Tooltip::for_enabled(anchor)
        } else {
            egui::Tooltip::for_disabled(anchor)
        };

        let radius = theme.radius().nw.saturating_sub(2);
        tooltip = tooltip.gap(6.0).width(320.0);
        let opacity = anchor.ctx.animate_bool_with_time_and_easing(
            anchor.id.with("tooltip-fade"),
            tooltip.popup.is_open(),
            0.12,
            egui::emath::easing::sin_out,
        );
        let fill = t.foreground.gamma_multiply(opacity);
        tooltip.popup = tooltip.popup.align(side.align()).frame(
            egui::Frame::NONE
                .fill(fill)
                .corner_radius(CornerRadius::same(radius))
                .inner_margin(Margin::symmetric(12, 6)),
        );

        let shown = tooltip.show(|ui| {
            ui.multiply_opacity(opacity);
            ui.set_max_width(320.0);
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.visuals_mut().override_text_color = Some(t.background);
            ui.style_mut()
                .text_styles
                .insert(TextStyle::Body, FontId::proportional(12.0));
            body(ui)
        });

        if let Some(shown) = &shown {
            let anchor_rect = anchor_rect_in_global_coordinates(anchor);
            paint_arrow(&shown.response, anchor_rect, fill);
        }
        shown
    }
}

fn anchor_rect_in_global_coordinates(anchor: &Response) -> Rect {
    let mut rect = anchor.interact_rect;
    if let Some(to_global) = anchor.ctx.layer_transform_to_global(anchor.layer_id) {
        rect = to_global * rect;
    }
    rect
}

fn paint_arrow(response: &Response, anchor: Rect, fill: Color32) {
    let popup = response.rect;
    let side = if popup.bottom() <= anchor.top() {
        TooltipSide::Top
    } else if popup.top() >= anchor.bottom() {
        TooltipSide::Bottom
    } else if popup.right() <= anchor.left() {
        TooltipSide::Left
    } else {
        TooltipSide::Right
    };
    let half = 4.0;
    let inset = 8.0;
    let points = match side {
        TooltipSide::Top => {
            let x = anchor
                .center()
                .x
                .clamp(popup.left() + inset, popup.right() - inset);
            vec![
                pos2(x - half, popup.bottom() - 1.0),
                pos2(x + half, popup.bottom() - 1.0),
                pos2(x, popup.bottom() + half),
            ]
        }
        TooltipSide::Bottom => {
            let x = anchor
                .center()
                .x
                .clamp(popup.left() + inset, popup.right() - inset);
            vec![
                pos2(x - half, popup.top() + 1.0),
                pos2(x + half, popup.top() + 1.0),
                pos2(x, popup.top() - half),
            ]
        }
        TooltipSide::Left => {
            let y = anchor
                .center()
                .y
                .clamp(popup.top() + inset, popup.bottom() - inset);
            vec![
                pos2(popup.right() - 1.0, y - half),
                pos2(popup.right() - 1.0, y + half),
                pos2(popup.right() + half, y),
            ]
        }
        TooltipSide::Right => {
            let y = anchor
                .center()
                .y
                .clamp(popup.top() + inset, popup.bottom() - inset);
            vec![
                pos2(popup.left() + 1.0, y - half),
                pos2(popup.left() + 1.0, y + half),
                pos2(popup.left() - half, y),
            ]
        }
    };
    response
        .ctx
        .layer_painter(response.layer_id)
        .add(Shape::convex_polygon(
            points,
            fill,
            Stroke::new(0.0, Color32::TRANSPARENT),
        ));
}
