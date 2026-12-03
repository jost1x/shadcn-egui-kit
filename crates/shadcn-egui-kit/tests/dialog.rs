use egui_kittest::{Harness, kittest::Queryable};
use shadcn_egui_kit::{
    Button, Dialog, Input, Theme, Variant,
    egui::{self, Id, Ui},
};

struct Profile {
    open: bool,
    focus_name: bool,
    name: String,
    username: String,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            open: true,
            focus_name: true,
            name: "Pedro Duarte".into(),
            username: "@peduarte".into(),
        }
    }
}

fn show_profile(ui: &mut Ui, profile: &mut Profile) {
    egui::CentralPanel::default().show(ui, |ui| {
        Dialog::new(Id::unique("profile-dialog"), "Edit profile")
            .description("Make changes to your profile here. Click save when you're done.")
            .show_with_footer(
                ui.ctx(),
                &mut profile.open,
                |ui| {
                    ui.spacing_mut().text_edit_width = ui.available_width();
                    let name = ui.add(Input::new("Name", &mut profile.name));
                    if profile.focus_name && !ui.is_sizing_pass() {
                        name.request_focus();
                        profile.focus_name = false;
                    }
                    ui.add(Input::new("Username", &mut profile.username));
                },
                |ui| {
                    if ui.add(Button::new("Save changes")).clicked() {
                        ui.close();
                    }
                    if ui
                        .add(Button::new("Cancel").variant(Variant::Outline))
                        .clicked()
                    {
                        ui.close();
                    }
                },
            );
    });
}

#[test]
fn close_and_footer_align_to_the_right_of_the_form() {
    let mut harness = Harness::builder()
        .with_size([320.0, 390.0])
        .with_context_setup(|ctx| Theme::default().apply(ctx, egui::ThemePreference::Light))
        .build_ui_state(show_profile, Profile::default());
    let close = harness.get_by_label("Close dialog").rect();
    let name = harness.get_by_label("Name");
    assert!(name.is_focused());
    let name = name.rect();
    let username = harness.get_by_label("Username").rect();
    let save = harness.get_by_label("Save changes").rect();
    let cancel = harness.get_by_label("Cancel").rect();

    assert!(close.bottom() < name.top());
    assert!((close.right() - name.right() - 4.0).abs() < 1.0);
    assert!(username.bottom() < save.top());
    assert!((save.right() - close.right()).abs() < 4.0);
    assert!(cancel.right() < save.left());
    assert!(save.right() < 320.0);

    harness.get_by_label("Cancel").click();
    harness.run();
    assert!(!harness.state().open);
}

#[cfg(all(target_os = "linux", feature = "snapshots"))]
#[test]
fn profile_dialog_snapshot() {
    let mode = egui::Theme::Light;
    let mut harness = Harness::builder()
        .with_size([465.0, 360.0])
        .with_theme(mode)
        .with_context_setup(move |ctx| Theme::default().apply(ctx, mode.into()))
        .build_ui_state(show_profile, Profile::default());
    harness.snapshot("nova-profile-dialog-light");
}
