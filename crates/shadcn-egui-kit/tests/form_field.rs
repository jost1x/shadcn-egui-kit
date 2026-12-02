use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use shadcn_egui_kit::{
    FormField, Input, Select, Textarea, Theme,
    egui::{Key, ThemePreference, accesskit::Invalid},
};

#[derive(Default)]
struct Values {
    email: String,
    notes: String,
    color: usize,
    plan: usize,
}

#[test]
fn fields_label_controls_and_expose_help_errors_and_disabled_state() {
    for mode in [ThemePreference::Light, ThemePreference::Dark] {
        let mut harness = Harness::builder()
            .with_context_setup(move |ctx| Theme::default().apply(ctx, mode))
            .with_size([440.0, 530.0])
            .build_ui_state(
                |ui, values: &mut Values| {
                    let error = values.email.is_empty().then_some("Enter your email.");
                    FormField::new("Email")
                        .description("Used for account updates.")
                        .error(error)
                        .show(ui, |ui| ui.add(Input::unlabelled(&mut values.email)));
                    FormField::new("Notes")
                        .show(ui, |ui| ui.add(Textarea::unlabelled(&mut values.notes)));
                    FormField::new("Color").show(ui, |ui| {
                        ui.add(Select::unlabelled(&mut values.color, &["Red", "Blue"]))
                    });
                    FormField::new("Plan").enabled(false).show(ui, |ui| {
                        ui.add(Select::unlabelled(&mut values.plan, &["Personal"]))
                    });
                },
                Values::default(),
            );

        let email = harness.get_by_label("Email");
        assert_eq!(email.accesskit_node().data().invalid(), Some(Invalid::True));
        assert_eq!(
            email.accesskit_node().data().described_by(),
            &[
                harness
                    .get_by_label("Used for account updates.")
                    .accesskit_node()
                    .locate()
                    .0,
                harness
                    .get_by_label("Enter your email.")
                    .accesskit_node()
                    .locate()
                    .0,
            ]
        );
        harness.get_by_label("Notes");
        assert!(harness.get_by_label("Plan").accesskit_node().is_disabled());

        email.focus();
        harness.run();
        harness.get_by_label("Email").type_text("ada@example.com");
        harness.run();
        let email = harness.get_by_label("Email");
        assert_eq!(email.accesskit_node().data().invalid(), None);
        assert_eq!(email.accesskit_node().data().described_by().len(), 1);
        assert!(harness.query_by_label("Enter your email.").is_none());

        harness.get_by_label("Color").focus();
        harness.run();
        for key in [Key::Enter, Key::ArrowDown, Key::Enter] {
            harness.key_press(key);
            harness.run();
        }
        assert_eq!(harness.state().color, 1);
    }
}
