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

pub(super) fn destructive_fill(t: &ThemeTokens, dark_mode: bool, interacting: bool) -> Color32 {
    let opacity = match (dark_mode, interacting) {
        (false, false) => 0.10,
        (true, true) => 0.30,
        _ => 0.20,
    };
    t.destructive.gamma_multiply(opacity)
}

pub(super) fn invalid_border(ui: &mut Ui, color: Color32) {
    let widgets = &mut ui.visuals_mut().widgets;
    for state in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        state.bg_stroke = Stroke::new(1.0, color);
    }
}

pub(super) fn role_colors(
    v: Variant,
    t: &ThemeTokens,
    dark_mode: bool,
) -> (Color32, Color32, Color32) {
    match v {
        Variant::Default => (t.primary, t.primary_foreground, Color32::TRANSPARENT),
        Variant::Secondary => (t.secondary, t.secondary_foreground, Color32::TRANSPARENT),
        Variant::Destructive => (
            destructive_fill(t, dark_mode, false),
            t.destructive,
            Color32::TRANSPARENT,
        ),
        Variant::Outline => (t.background, t.foreground, t.border),
        Variant::Ghost => (Color32::TRANSPARENT, t.foreground, Color32::TRANSPARENT),
        Variant::Link => (Color32::TRANSPARENT, t.primary, Color32::TRANSPARENT),
    }
}

pub(super) fn surface(theme: &Theme, fill: Color32, border: Color32) -> egui::Frame {
    egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(theme.radius())
        .inner_margin(16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destructive_uses_tinted_surfaces_in_both_modes() {
        let theme = Theme::default();
        for (tokens, dark, resting_alpha, interaction_alpha) in
            [(&theme.light, false, 26, 51), (&theme.dark, true, 51, 77)]
        {
            let (fill, foreground, border) = role_colors(Variant::Destructive, tokens, dark);
            assert_eq!(fill.a(), resting_alpha);
            assert_eq!(foreground, tokens.destructive);
            assert_eq!(border, Color32::TRANSPARENT);
            assert_eq!(destructive_fill(tokens, dark, true).a(), interaction_alpha);
        }
    }
}
