use egui::Color32;

use crate::palette::Colors;

use super::color::{contrasting_text, oklch_to_color};

/// Mutable semantic colors for one appearance.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThemeTokens {
    pub background: Color32,
    pub foreground: Color32,
    pub card: Color32,
    pub card_foreground: Color32,
    pub popover: Color32,
    pub popover_foreground: Color32,
    pub primary: Color32,
    pub primary_foreground: Color32,
    pub secondary: Color32,
    pub secondary_foreground: Color32,
    pub muted: Color32,
    pub muted_foreground: Color32,
    pub accent: Color32,
    pub accent_foreground: Color32,
    pub destructive: Color32,
    pub border: Color32,
    pub input: Color32,
    pub ring: Color32,
    pub chart_1: Color32,
    pub chart_2: Color32,
    pub chart_3: Color32,
    pub chart_4: Color32,
    pub chart_5: Color32,
    pub sidebar: Color32,
    pub sidebar_foreground: Color32,
    pub sidebar_primary: Color32,
    pub sidebar_primary_foreground: Color32,
    pub sidebar_accent: Color32,
    pub sidebar_accent_foreground: Color32,
    pub sidebar_border: Color32,
    pub sidebar_ring: Color32,
    /// Text on a solid destructive surface, derived for built-in palettes.
    pub destructive_foreground: Color32,
}

impl ThemeTokens {
    pub(super) fn overlay(&mut self, colors: Colors, chart_only: bool) {
        for &(name, value) in colors {
            if chart_only && !name.starts_with("chart-") {
                continue;
            }
            let target = match name {
                "background" => &mut self.background,
                "foreground" => &mut self.foreground,
                "card" => &mut self.card,
                "card-foreground" => &mut self.card_foreground,
                "popover" => &mut self.popover,
                "popover-foreground" => &mut self.popover_foreground,
                "primary" => &mut self.primary,
                "primary-foreground" => &mut self.primary_foreground,
                "secondary" => &mut self.secondary,
                "secondary-foreground" => &mut self.secondary_foreground,
                "muted" => &mut self.muted,
                "muted-foreground" => &mut self.muted_foreground,
                "accent" => &mut self.accent,
                "accent-foreground" => &mut self.accent_foreground,
                "destructive" => &mut self.destructive,
                "border" => &mut self.border,
                "input" => &mut self.input,
                "ring" => &mut self.ring,
                "chart-1" => &mut self.chart_1,
                "chart-2" => &mut self.chart_2,
                "chart-3" => &mut self.chart_3,
                "chart-4" => &mut self.chart_4,
                "chart-5" => &mut self.chart_5,
                "sidebar" => &mut self.sidebar,
                "sidebar-foreground" => &mut self.sidebar_foreground,
                "sidebar-primary" => &mut self.sidebar_primary,
                "sidebar-primary-foreground" => &mut self.sidebar_primary_foreground,
                "sidebar-accent" => &mut self.sidebar_accent,
                "sidebar-accent-foreground" => &mut self.sidebar_accent_foreground,
                "sidebar-border" => &mut self.sidebar_border,
                "sidebar-ring" => &mut self.sidebar_ring,
                _ => continue,
            };
            *target = oklch_to_color(value);
        }
        if !chart_only {
            self.destructive_foreground = contrasting_text(self.destructive);
        }
    }

    /// Chart colors in their upstream order.
    pub fn chart_colors(&self) -> [Color32; 5] {
        [
            self.chart_1,
            self.chart_2,
            self.chart_3,
            self.chart_4,
            self.chart_5,
        ]
    }
}
