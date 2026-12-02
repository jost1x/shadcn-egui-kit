use shadcn_egui_kit::{
    Input, Textarea, Theme,
    egui::{self, FontFamily, Rect, Shape, ThemePreference, epaint::TextShape},
};

fn find_text<'a>(shape: &'a Shape, content: &str) -> Option<&'a TextShape> {
    match shape {
        Shape::Text(text) if text.galley.text() == content => Some(text),
        Shape::Vec(shapes) => shapes.iter().find_map(|shape| find_text(shape, content)),
        _ => None,
    }
}

#[test]
fn single_line_centers_hint_and_value_while_textarea_starts_at_top() {
    let ctx = egui::Context::default();
    Theme::default().apply(&ctx, ThemePreference::Light);
    let mut hint = String::new();
    let mut value = String::from("Ada Lovelace");
    let mut notes = String::from("A short bio");
    let mut field_rects = [Rect::NOTHING; 3];
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        field_rects = [
            ui.add(Input::new("Empty", &mut hint).placeholder("Your name"))
                .rect,
            ui.add(Input::new("Name", &mut value)).rect,
            ui.add(Textarea::new("Notes", &mut notes)).rect,
        ];
    });
    output.textures_delta.clear();
    let text = |content| {
        output
            .shapes
            .iter()
            .find_map(|clipped| find_text(&clipped.shape, content))
            .expect("field text should be painted")
    };
    let bounds = |content| {
        let text = text(content);
        text.galley.rect.translate(text.pos.to_vec2())
    };
    for (index, content) in ["Your name", "Ada Lovelace"].into_iter().enumerate() {
        assert!(
            (bounds(content).center().y - field_rects[index].center().y).abs() <= 1.0,
            "{content} should be vertically centered"
        );
    }
    let notes_rect = bounds("A short bio");
    assert!(notes_rect.top() >= field_rects[2].top());
    assert!(notes_rect.bottom() < field_rects[2].center().y);

    let label = &text("Name").galley.job.sections[0].format.font_id;
    assert_eq!(label.size, 14.0);
    assert_eq!(
        label.family,
        FontFamily::Name("shadcn-egui-kit/Geist Medium".into())
    );
    for content in ["Your name", "Ada Lovelace", "A short bio"] {
        let font = &text(content).galley.job.sections[0].format.font_id;
        assert_eq!(font.size, 14.0);
        assert_eq!(font.family, FontFamily::Proportional);
    }
}
