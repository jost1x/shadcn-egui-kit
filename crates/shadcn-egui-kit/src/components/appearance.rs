use egui::{Color32, Response, Stroke, StrokeKind, Ui};

use crate::{Theme, ThemeTokens};

/// Visual roles shared by buttons and badges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

pub(super) fn focus(ui: &Ui, r: &Response, t: &ThemeTokens, radius: egui::CornerRadius) {
    if r.has_focus() && r.enabled() {
        // A second, contrasting edge keeps the ring visible on both the
        // component surface and the surrounding panel.
        ui.painter().rect_stroke(
            r.rect.expand(2.0),
            radius,
            Stroke::new(2.0, t.ring),
            StrokeKind::Outside,
        );
        ui.painter().rect_stroke(
            r.rect.expand(1.0),
            radius,
            Stroke::new(1.0, t.foreground),
            StrokeKind::Outside,
        );
    }
}

pub(super) fn role_colors(v: Variant, t: &ThemeTokens) -> (Color32, Color32, Color32) {
    match v {
        Variant::Default => (t.primary, t.primary_foreground, Color32::TRANSPARENT),
        Variant::Secondary => (t.secondary, t.secondary_foreground, Color32::TRANSPARENT),
        Variant::Destructive => (
            t.destructive,
            t.destructive_foreground,
            Color32::TRANSPARENT,
        ),
        Variant::Outline => (t.background, t.foreground, t.border),
        Variant::Ghost | Variant::Link => (Color32::TRANSPARENT, t.primary, Color32::TRANSPARENT),
    }
}

pub(super) fn surface(theme: &Theme, fill: Color32, border: Color32) -> egui::Frame {
    egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(theme.radius())
        .inner_margin(16)
}
