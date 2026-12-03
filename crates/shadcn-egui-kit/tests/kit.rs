use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use shadcn_egui_kit::{
    BaseColor, Button, Checkbox, ColorTheme, Dialog, Input, RadioGroup, Select, Slider, Switch,
    Tabs, Textarea, Theme, Tooltip,
    egui::{self, Color32, Key, ThemePreference},
};

#[test]
fn palette_and_overrides() {
    let neutral = Theme::default();
    assert_eq!(neutral.light.background, Color32::WHITE);
    assert_eq!(neutral.dark.background, Color32::from_gray(10));
    assert_eq!(
        neutral.dark.border.to_srgba_unmultiplied(),
        [255, 255, 255, 26]
    );
    let blue = Theme::nova(BaseColor::Neutral, ColorTheme::Blue);
    assert_ne!(blue.light.primary, neutral.light.primary);
    assert_ne!(blue.dark.primary, neutral.dark.primary);
    for base in BaseColor::ALL {
        for accent in ColorTheme::ALL {
            let theme = Theme::nova(*base, *accent);
            assert_eq!(theme.light.background.a(), 255, "{base:?} {accent:?}");
            assert_eq!(theme.dark.foreground.a(), 255, "{base:?} {accent:?}");
        }
    }
    let mut overridden = neutral.clone().with_chart_color(ColorTheme::Blue);
    assert_eq!(neutral.light.primary, overridden.light.primary);
    assert_ne!(
        neutral.light.chart_colors(),
        overridden.light.chart_colors()
    );
    overridden.light.background = Color32::LIGHT_BLUE;
    let ctx = egui::Context::default();
    overridden.apply(&ctx, ThemePreference::System);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    assert_eq!(Theme::current(&ctx), overridden);
    let input = egui::RawInput {
        system_theme: Some(egui::Theme::Light),
        ..Default::default()
    };
    let mut output = ctx.run_ui(input, |ui| {
        assert_eq!(ui.ctx().theme(), egui::Theme::Light);
        assert_eq!(ui.visuals().panel_fill, Color32::LIGHT_BLUE);
    });
    output.textures_delta.clear();
    overridden.apply(&ctx, ThemePreference::Dark);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
}

#[derive(Default)]
struct State {
    name: String,
    notes: String,
    checked: bool,
    switched: bool,
    disabled: bool,
    radio: usize,
    tab: usize,
    select: usize,
    slider: f32,
    dialog: bool,
}

#[test]
fn named_inputs_and_keyboard_interaction() {
    let mut h = Harness::builder()
        .with_context_setup(|ctx| Theme::default().apply(ctx, ThemePreference::Dark))
        .with_size([440.0, 600.0])
        .build_ui_state(
            |ui, s: &mut State| {
                ui.add(Input::new("Name", &mut s.name).invalid(true));
                ui.add(Textarea::new("Notes", &mut s.notes));
                ui.add(Checkbox::new("Weekly summary", &mut s.checked));
                ui.add(Switch::new("Notifications", &mut s.switched));
                ui.add_enabled(false, Switch::new("Unavailable", &mut s.disabled));
                RadioGroup::new("Density", &mut s.radio, &["Comfortable", "Compact"]).show(ui);
                Tabs::new(&mut s.tab, &["Summary", "Settings"]).show(ui);
                ui.add(Select::new("Palette", &mut s.select, &["Neutral", "Blue"]));
                ui.add(Slider::new("Volume", &mut s.slider, 0.0..=100.0));
            },
            State::default(),
        );
    h.get_by_label("Name").focus();
    h.run();
    h.get_by_label("Name").type_text("Ada");
    h.run();
    assert_eq!(h.state().name, "Ada");
    h.get_by_label("Weekly summary").click();
    h.run();
    assert!(h.state().checked);
    h.get_by_label("Notifications").focus();
    h.run();
    h.key_press(Key::Space);
    h.run();
    assert!(h.state().switched);
    assert!(h.get_by_label("Unavailable").accesskit_node().is_disabled());
    assert!(!h.state().disabled);
    h.get_by_label("Summary").focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert_eq!(h.state().tab, 1);
    h.get_by_label("Comfortable").focus();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    assert_eq!(h.state().radio, 1);
    h.get_by_label("Palette").focus();
    h.run();
    assert!(h.get_by_label("Palette").is_focused(), "combo trigger");
    h.key_press(Key::Enter);
    h.run();
    assert!(h.get_by_label("Neutral").is_focused(), "first option");
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(h.get_by_label("Blue").is_focused(), "second option");
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().select, 1);
}

#[test]
fn opening_select_does_not_scroll_to_the_selected_option() {
    let labels: Vec<_> = (0..30).map(|index| format!("Option {index:02}")).collect();
    let options: Vec<_> = labels.iter().map(String::as_str).collect();
    let mut selected = options.len() - 1;
    let mut harness = Harness::builder()
        .with_size([320.0, 600.0])
        .with_context_setup(|ctx| Theme::default().apply(ctx, ThemePreference::Light))
        .build_ui(|ui| {
            ui.add(Select::new("Palette", &mut selected, &options));
        });
    let trigger = harness.get_by_label("Palette");
    let trigger_bottom = trigger.rect().bottom();
    trigger.click();
    harness.run();
    let first = harness.get_by_label("Option 00").rect();
    assert!(first.top() >= trigger_bottom);
    assert!(first.top() - trigger_bottom < 30.0);
}

#[test]
fn modal_dismisses_and_restores_focus() {
    let mut h = Harness::builder()
        .with_context_setup(|ctx| {
            Theme::default().apply(ctx, ThemePreference::Dark);
        })
        .build_ui_state(
            |ui, s: &mut State| {
                let trigger = ui.add(Button::new("Open dialog"));
                if trigger.clicked() {
                    s.dialog = true;
                }
                Dialog::new(egui::Id::unique("test-dialog"), "Confirmation")
                    .return_focus_to(trigger.id)
                    .show(ui.ctx(), &mut s.dialog, |ui| ui.label("Confirm changes"));
            },
            State::default(),
        );
    h.get_by_label("Open dialog").click();
    h.run();
    assert!(h.state().dialog);
    h.get_by_label("Close dialog");
    h.key_press(Key::Escape);
    h.run();
    assert!(!h.state().dialog);
    assert!(h.get_by_label("Open dialog").is_focused());
    h.key_press(Key::Enter);
    h.run();
    assert!(h.state().dialog);
    h.get_by_label("Close dialog").click();
    h.run();
    assert!(!h.state().dialog);
}

#[test]
fn tooltip_appears_on_keyboard_focus() {
    let mut h = Harness::builder()
        .with_context_setup(|ctx| Theme::default().apply(ctx, ThemePreference::Light))
        .build_ui(|ui| {
            let anchor = ui.add(Button::new("Details"));
            Tooltip::show(&anchor, |ui| ui.label("More information"));
        });
    assert!(h.query_by_label("More information").is_none());
    h.get_by_label("Details").focus();
    h.run();
    h.get_by_label("More information");
}

#[cfg(all(target_os = "linux", feature = "snapshots"))]
#[test]
fn nova_snapshots() {
    use shadcn_egui_kit::{Badge, Card, Variant};
    let mut results = egui_kittest::SnapshotResults::new();
    for (name, mode, accent) in [
        (
            "nova-neutral-light",
            ThemePreference::Light,
            ColorTheme::Neutral,
        ),
        (
            "nova-neutral-dark",
            ThemePreference::Dark,
            ColorTheme::Neutral,
        ),
        ("nova-blue-dark", ThemePreference::Dark, ColorTheme::Blue),
    ] {
        let mut text = String::new();
        let mut enabled = true;
        let mut harness = Harness::builder()
            .with_size([350.0, 252.0])
            .with_theme(if mode == ThemePreference::Light {
                egui::Theme::Light
            } else {
                egui::Theme::Dark
            })
            .with_context_setup(move |ctx| Theme::nova(BaseColor::Neutral, accent).apply(ctx, mode))
            .build_ui(|ui| {
                let style = ui.style().clone();
                egui::Frame::central_panel(&style).show(ui, |ui| {
                    Card::new("Preferences")
                        .description("Nova theme preview")
                        .show(ui, |ui| {
                            ui.set_min_width(280.0);
                            ui.add(
                                Input::new("Display name", &mut text).placeholder("Ada Lovelace"),
                            );
                            ui.add(Switch::new("Notifications", &mut enabled));
                            ui.horizontal(|ui| {
                                ui.add(Button::new("Save changes"));
                                ui.add(Badge::new("Ready").variant(Variant::Secondary));
                            });
                        });
                });
            });
        harness.snapshot(name);
        results.extend_harness(&mut harness);
    }
}

#[cfg(all(target_os = "linux", feature = "snapshots"))]
#[test]
fn selected_option_has_a_check_without_a_selection_fill() {
    for mode in [egui::Theme::Light, egui::Theme::Dark] {
        let theme = Theme::default();
        let tokens = match mode {
            egui::Theme::Light => &theme.light,
            egui::Theme::Dark => &theme.dark,
        };
        let foreground = tokens.popover_foreground.to_srgba_unmultiplied();
        let background = tokens.popover.to_srgba_unmultiplied();
        let mut selected = 1;
        let mut harness = Harness::builder()
            .with_size([240.0, 230.0])
            .with_theme(mode)
            .with_context_setup(move |ctx| theme.apply(ctx, mode.into()))
            .build_ui(|ui| {
                ui.add(Select::new(
                    "Mode",
                    &mut selected,
                    &["System", "Light", "Dark"],
                ));
            });
        harness.get_by_label("Mode").click();
        harness.run();
        harness.get_by_label("Dark").hover();
        harness.run();
        let row = harness.get_by_label("Light").rect();
        let rect = egui::Rect::from_center_size(
            egui::pos2(row.right() - 16.0, row.center().y),
            egui::vec2(14.0, 14.0),
        );
        let image = harness.render().expect("render dropdown");
        let mut pixels = image.enumerate_pixels().filter_map(|(x, y, pixel)| {
            rect.contains(egui::pos2(x as f32 + 0.5, y as f32 + 0.5))
                .then_some(pixel.0)
        });
        assert!(pixels.clone().any(|pixel| pixel == background), "{mode:?}");
        assert!(
            pixels.any(|pixel| {
                // The diagonal check is antialiased, so the renderer may blend
                // even its darkest pixels with the surrounding popover.
                let distance = |a: [u8; 4], b: [u8; 4]| {
                    a.iter()
                        .zip(b)
                        .map(|(&a, b)| u32::from(a.abs_diff(b)))
                        .sum::<u32>()
                };
                distance(pixel, foreground) * 3 < distance(pixel, background)
            }),
            "check must use the popover foreground in {mode:?}"
        );
    }
}
