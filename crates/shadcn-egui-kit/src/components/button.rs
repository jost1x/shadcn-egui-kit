use egui::{Color32, Response, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, vec2};

use crate::Theme;
use crate::theme::typography::{BODY_SIZE, medium_font};

use super::{
    Icon, Variant,
    appearance::{destructive_fill, focus, role_colors},
};

/// Button dimensions in logical points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    Small,
    #[default]
    Default,
    Large,
    Icon,
}

/// Pressable control supporting standard egui response methods.
pub struct Button<'a> {
    label: &'a str,
    variant: Variant,
    size: Size,
    icon: Option<Icon>,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            variant: Variant::Default,
            size: Size::Default,
            icon: None,
        }
    }
    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
    /// Creates an icon-only button with a required accessible name.
    pub fn icon(label: &'a str, icon: Icon) -> Self {
        Self {
            label,
            variant: Variant::Ghost,
            size: Size::Icon,
            icon: Some(icon),
        }
    }

    pub(super) fn render(
        self,
        ui: &mut Ui,
        role: egui::accesskit::Role,
        selected: Option<bool>,
    ) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let dark_mode = ui.visuals().dark_mode;
        let (mut fill, mut fg, mut border) = role_colors(self.variant, t, dark_mode);
        if self.variant == Variant::Outline && dark_mode {
            fill = t.input.gamma_multiply(0.30);
            border = t.input;
        }
        let height = match self.size {
            Size::Small => 28.0,
            Size::Default | Size::Icon => 32.0,
            Size::Large => 40.0,
        };
        let galley = self.icon.is_none().then(|| {
            ui.painter().layout_no_wrap(
                self.label.to_owned(),
                medium_font(ui, BODY_SIZE),
                Color32::PLACEHOLDER,
            )
        });
        let width = galley
            .as_ref()
            .map_or(height, |text| (text.size().x + 20.0).max(height));
        let (rect, r) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        r.widget_info(|| match selected {
            Some(value) => WidgetInfo::selected(role, r.enabled(), value, self.label),
            None => WidgetInfo::labeled(role, r.enabled(), self.label),
        });
        if r.hovered() || r.is_pointer_button_down_on() {
            let pressed = r.is_pointer_button_down_on();
            match self.variant {
                Variant::Default => {
                    fill = t.primary.gamma_multiply(if pressed { 0.70 } else { 0.80 });
                }
                Variant::Secondary => {
                    let strength = if pressed { 0.10 } else { 0.05 };
                    fill = egui::lerp(
                        egui::Rgba::from(t.secondary)..=egui::Rgba::from(t.foreground),
                        strength,
                    )
                    .into();
                }
                Variant::Outline => {
                    fill = if dark_mode {
                        t.input.gamma_multiply(if pressed { 0.60 } else { 0.50 })
                    } else {
                        t.muted
                    };
                    fg = t.foreground;
                }
                Variant::Ghost => {
                    fill = if dark_mode {
                        t.muted.gamma_multiply(if pressed { 0.65 } else { 0.50 })
                    } else {
                        t.muted
                    };
                    fg = t.foreground;
                }
                Variant::Destructive => {
                    fill = destructive_fill(t, dark_mode, true);
                }
                Variant::Link => {}
            }
        }
        ui.painter().rect(
            rect,
            theme.radius(),
            fill,
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
        if let Some(galley) = galley {
            let origin = rect.center() - galley.size() / 2.0;
            if self.variant == Variant::Link && r.hovered() {
                let line = origin + vec2(0.0, galley.size().y);
                ui.painter().line_segment(
                    [line, line + vec2(galley.size().x, 0.0)],
                    Stroke::new(1.0, fg),
                );
            }
            ui.painter().galley(origin, galley, fg);
        }
        if let Some(icon) = self.icon {
            icon.paint(ui, rect.center(), fg);
        }
        focus(ui, &r, t, theme.radius());
        r
    }
}

impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.render(ui, egui::accesskit::Role::Button, None)
    }
}
