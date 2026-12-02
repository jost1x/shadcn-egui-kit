use egui::{Context, CornerRadius, FontId, Id, Stroke, TextStyle, ThemePreference, Visuals};

use crate::palette::{Colors, PALETTES};

mod color;
mod presets;
mod radius;
mod tokens;
pub(crate) mod typography;

pub use presets::{BaseColor, ColorTheme};
pub use radius::RadiusPreset;
pub use tokens::ThemeTokens;

fn colors(name: &str, dark: bool) -> Colors {
    let entry = PALETTES
        .iter()
        .find(|entry| entry.0 == name)
        .expect("built-in palette");
    if dark { entry.2 } else { entry.1 }
}

/// Nova styling for both egui appearances.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    pub light: ThemeTokens,
    pub dark: ThemeTokens,
    radius: u8,
}

impl Default for Theme {
    fn default() -> Self {
        Self::nova(BaseColor::Neutral, ColorTheme::Neutral)
    }
}

impl Theme {
    /// Resolves a base palette and overlays the selected shadcn color theme.
    pub fn nova(base: BaseColor, accent: ColorTheme) -> Self {
        let resolve = |dark| {
            let mut tokens = ThemeTokens::default();
            tokens.overlay(colors(base.name(), dark), false);
            if accent != ColorTheme::Neutral {
                tokens.overlay(colors(accent.name(), dark), false);
            }
            tokens
        };
        Self {
            light: resolve(false),
            dark: resolve(true),
            radius: RadiusPreset::Default.points(),
        }
    }

    /// Replaces only the five chart colors in both appearances.
    pub fn with_chart_color(mut self, chart: ColorTheme) -> Self {
        self.light.overlay(colors(chart.name(), false), true);
        self.dark.overlay(colors(chart.name(), true), true);
        self
    }

    /// Sets the base corner radius in logical points.
    pub fn with_radius(mut self, radius: u8) -> Self {
        self.radius = radius;
        self
    }

    /// Selects one of the named corner-radius presets.
    pub fn with_radius_preset(self, preset: RadiusPreset) -> Self {
        self.with_radius(preset.points())
    }

    /// Returns the currently installed theme, or Nova Neutral.
    pub fn current(ctx: &Context) -> Self {
        ctx.data(|data| data.get_temp(Self::id()))
            .unwrap_or_default()
    }

    fn id() -> Id {
        Id::unique("shadcn-egui-kit/theme")
    }

    /// Applies both styles to subsequent egui UI and sets the mode preference.
    /// Call before building UI for the frame, and again when changing the theme.
    pub fn apply(&self, ctx: &Context, preference: ThemePreference) {
        let changed = ctx.data_mut(|data| {
            if data.get_temp::<Self>(Self::id()).as_ref() == Some(self) {
                return false;
            }
            data.insert_temp(Self::id(), self.clone());
            true
        });
        if changed {
            let install = ctx.data_mut(|data| {
                let id = Id::unique("shadcn-egui-kit/font");
                let first = data.get_temp::<bool>(id).is_none();
                data.insert_temp(id, true);
                first
            });
            if install {
                typography::install(ctx);
            }
            for (mode, tokens) in [
                (egui::Theme::Light, &self.light),
                (egui::Theme::Dark, &self.dark),
            ] {
                let mut style = mode.default_style();
                style.visuals = self.visuals(mode, tokens);
                style
                    .text_styles
                    .insert(TextStyle::Body, FontId::proportional(typography::BODY_SIZE));
                style.spacing.interact_size.y = 32.0;
                style.spacing.button_padding = egui::vec2(10.0, 4.0);
                style.spacing.item_spacing = egui::vec2(8.0, 8.0);
                style.spacing.window_margin = egui::Margin::same(16);
                style.animation_time = 0.0;
                ctx.set_style_of(mode, style);
            }
        }
        let mode_changed = ctx.options(|options| {
            options.theme_preference != preference || options.fallback_theme != egui::Theme::Dark
        });
        if mode_changed {
            ctx.options_mut(|options| options.fallback_theme = egui::Theme::Dark);
            ctx.set_theme(preference);
        }
        if changed || mode_changed {
            ctx.request_repaint();
        }
    }

    pub(crate) fn radius(&self) -> CornerRadius {
        CornerRadius::same(self.radius)
    }

    pub(crate) fn tokens(&self, ctx: &Context) -> &ThemeTokens {
        match ctx.theme() {
            egui::Theme::Light => &self.light,
            egui::Theme::Dark => &self.dark,
        }
    }

    fn visuals(&self, mode: egui::Theme, t: &ThemeTokens) -> Visuals {
        let mut v = mode.default_visuals();
        v.panel_fill = t.background;
        v.window_fill = t.popover;
        v.window_stroke = Stroke::new(1.0, t.border);
        v.window_corner_radius = self.radius();
        v.menu_corner_radius = self.radius();
        v.faint_bg_color = t.muted;
        v.extreme_bg_color = t.background;
        v.text_edit_bg_color = Some(t.background);
        v.override_text_color = Some(t.foreground);
        v.weak_text_color = Some(t.muted_foreground);
        v.hyperlink_color = t.primary;
        v.error_fg_color = t.destructive;
        v.selection.bg_fill = t.primary;
        v.selection.stroke = Stroke::new(1.0, t.primary_foreground);

        for (w, fill, foreground, border) in [
            (
                &mut v.widgets.noninteractive,
                t.background,
                t.foreground,
                t.border,
            ),
            (&mut v.widgets.inactive, t.secondary, t.foreground, t.input),
            (
                &mut v.widgets.hovered,
                t.accent,
                t.accent_foreground,
                t.ring,
            ),
            (&mut v.widgets.active, t.accent, t.accent_foreground, t.ring),
            (&mut v.widgets.open, t.accent, t.accent_foreground, t.border),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.fg_stroke = Stroke::new(1.0, foreground);
            w.bg_stroke = Stroke::new(1.0, border);
            w.corner_radius = self.radius();
            w.expansion = 0.0;
        }
        v
    }
}
