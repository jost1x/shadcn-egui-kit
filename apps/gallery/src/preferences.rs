use eframe::egui::{self, ThemePreference, Ui};
use serde::{Deserialize, Serialize};
use shadcn_egui_kit::{
    BaseColor, Button, ColorTheme, RadiusPreset, Select, Theme, Variant, layout::Flex,
};

const STORAGE_KEY: &str = "shadcn-egui-kit.gallery.theme.v1";
const MODES: &[&str] = &["System", "Light", "Dark"];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct Preferences {
    mode: usize,
    base: String,
    accent: String,
    chart: String,
    radius_preset: Option<String>,
    #[serde(skip_serializing)]
    radius: u8,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            mode: 0,
            base: "neutral".into(),
            accent: "neutral".into(),
            chart: "neutral".into(),
            radius_preset: None,
            radius: RadiusPreset::Default.points(),
        }
    }
}

impl Preferences {
    pub(super) fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        let mut preferences: Self = storage
            .and_then(|storage| eframe::get_value(storage, STORAGE_KEY))
            .unwrap_or_default();
        preferences.normalize();
        preferences
    }

    fn normalize(&mut self) {
        let defaults = Self::default();
        if self.mode >= MODES.len() {
            self.mode = defaults.mode;
        }
        if !BaseColor::ALL.iter().any(|item| item.name() == self.base) {
            self.base = defaults.base;
        }
        if !ColorTheme::ALL
            .iter()
            .any(|item| item.name() == self.accent)
        {
            self.accent = defaults.accent;
        }
        if !ColorTheme::ALL.iter().any(|item| item.name() == self.chart) {
            self.chart = defaults.chart;
        }
        let preset = RadiusPreset::ALL[self.selected_radius()];
        self.set_radius(preset);
    }

    fn selected_radius(&self) -> usize {
        if let Some(label) = &self.radius_preset
            && let Some(index) = RadiusPreset::ALL
                .iter()
                .position(|preset| preset.label() == label)
        {
            return index;
        }
        // Older gallery versions saved the numeric slider value.
        RadiusPreset::ALL
            .iter()
            .enumerate()
            .min_by_key(|(_, preset)| preset.points().abs_diff(self.radius))
            .map_or(0, |(index, _)| index)
    }

    fn set_radius(&mut self, preset: RadiusPreset) {
        self.radius_preset = (preset != RadiusPreset::Default).then(|| preset.label().into());
        self.radius = RadiusPreset::Default.points();
    }

    pub(super) fn apply(&self, ctx: &egui::Context) {
        let base = BaseColor::ALL
            .iter()
            .copied()
            .find(|item| item.name() == self.base)
            .unwrap_or_default();
        let color = |name| {
            ColorTheme::ALL
                .iter()
                .copied()
                .find(|item| item.name() == name)
                .unwrap_or_default()
        };
        let mode = match self.mode {
            1 => ThemePreference::Light,
            2 => ThemePreference::Dark,
            _ => ThemePreference::System,
        };
        Theme::nova(base, color(&self.accent))
            .with_chart_color(color(&self.chart))
            .with_radius_preset(RadiusPreset::ALL[self.selected_radius()])
            .apply(ctx, mode);
    }

    pub(super) fn save(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, STORAGE_KEY, self);
    }

    pub(super) fn show(&mut self, ui: &mut Ui) {
        let old = self.clone();
        let bases: Vec<_> = BaseColor::ALL.iter().map(|v| v.name()).collect();
        let colors: Vec<_> = ColorTheme::ALL.iter().map(|v| v.name()).collect();
        let radius_options = RadiusPreset::ALL.map(RadiusPreset::label);
        Flex::row()
            .gap(12.0)
            .wrap(true)
            .align_cross(egui::Align::Min)
            .show(ui, |ui| {
                ui.vertical(|ui| ui.add(Select::new("Mode", &mut self.mode, MODES)));
                palette_select(ui, "Base", &mut self.base, &bases);
                palette_select(ui, "Accent", &mut self.accent, &colors);
                palette_select(ui, "Chart", &mut self.chart, &colors);
                ui.vertical(|ui| {
                    let mut radius = self.selected_radius();
                    if ui
                        .add(Select::new("Radius", &mut radius, &radius_options))
                        .changed()
                    {
                        self.set_radius(RadiusPreset::ALL[radius]);
                    }
                });
                if ui
                    .add(Button::new("Reset theme").variant(Variant::Ghost))
                    .clicked()
                {
                    *self = Self::default();
                }
            });
        if *self != old {
            self.apply(ui.ctx());
            ui.ctx().request_discard("theme updated");
        }
    }
}

fn palette_select(ui: &mut Ui, label: &str, value: &mut String, options: &[&str]) {
    let mut index = options.iter().position(|name| *name == value).unwrap_or(0);
    ui.vertical(|ui| {
        if ui.add(Select::new(label, &mut index, options)).changed() {
            *value = options[index].into();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Storage(HashMap<String, String>);

    impl eframe::Storage for Storage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.into(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn saves_and_restores_preferences() {
        let preferences = Preferences {
            mode: 1,
            base: "zinc".into(),
            accent: "blue".into(),
            chart: "rose".into(),
            radius_preset: Some("Medium".into()),
            ..Preferences::default()
        };
        let mut storage = Storage::default();
        preferences.save(&mut storage);
        assert_eq!(Preferences::load(Some(&storage)), preferences);
        storage.0.insert(STORAGE_KEY.into(), "invalid RON".into());
        assert_eq!(Preferences::load(Some(&storage)), Preferences::default());
    }

    #[test]
    fn migrates_saved_numeric_radii_to_the_nearest_preset() {
        for (old, expected) in [
            (0, RadiusPreset::None),
            (6, RadiusPreset::Small),
            (10, RadiusPreset::Default),
            (24, RadiusPreset::Large),
        ] {
            let mut storage = Storage::default();
            storage
                .0
                .insert(STORAGE_KEY.into(), format!("(radius:{old})"));
            let preferences = Preferences::load(Some(&storage));
            assert_eq!(RadiusPreset::ALL[preferences.selected_radius()], expected);
            preferences.save(&mut storage);
            assert_eq!(Preferences::load(Some(&storage)), preferences);
        }
    }
}
