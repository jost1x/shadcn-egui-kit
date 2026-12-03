use shadcn_egui_kit::{
    Input, Sidebar, SidebarCollapse, SidebarRegion, SidebarSide, SidebarState, Textarea, Theme,
    egui::{
        self, FontFamily, Id, Rect, Shape, StrokeKind, ThemePreference, epaint::TextShape, vec2,
    },
};

fn find_text<'a>(shape: &'a Shape, content: &str) -> Option<&'a TextShape> {
    match shape {
        Shape::Text(text) if text.galley.text() == content => Some(text),
        Shape::Vec(shapes) => shapes.iter().find_map(|shape| find_text(shape, content)),
        _ => None,
    }
}

#[test]
fn full_width_sidebar_field_keeps_room_for_the_nova_halo() {
    let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(820.0, 440.0));
    for mode in [ThemePreference::Light, ThemePreference::Dark] {
        for side in [SidebarSide::Left, SidebarSide::Right] {
            let ctx = egui::Context::default();
            let theme = Theme::default();
            theme.apply(&ctx, mode);
            let tokens = if mode == ThemePreference::Dark {
                &theme.dark
            } else {
                &theme.light
            };
            let sidebar = Sidebar::new(Id::unique("halo-test-sidebar"))
                .side(side)
                .width(206.0)
                .collapsible(SidebarCollapse::None);
            let mut state = SidebarState::default();
            let mut query = String::new();
            let mut render = |invalid, enabled| {
                let mut field = None;
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ui| {
                        sidebar.show(ui, &mut state, |ui, _, region| {
                            if region == SidebarRegion::Header {
                                ui.spacing_mut().text_edit_width = ui.available_width();
                                field = Some(
                                    ui.add_enabled(
                                        enabled,
                                        Input::new("Filter menu", &mut query)
                                            .placeholder("Search…")
                                            .invalid(invalid),
                                    ),
                                );
                            }
                        });
                    },
                );
                output.textures_delta.clear();
                (field.expect("sidebar input"), output.shapes)
            };
            let (normal, shapes) = render(false, true);
            let halo = |shapes: &[egui::epaint::ClippedShape]| {
                shapes.iter().find_map(|shape| match &shape.shape {
                    Shape::Rect(rect)
                        if rect.stroke.width == 3.0 && rect.stroke_kind == StrokeKind::Outside =>
                    {
                        Some((
                            rect.stroke.color,
                            rect.visual_bounding_rect(),
                            shape.clip_rect,
                        ))
                    }
                    _ => None,
                })
            };
            assert!(halo(&shapes).is_none());
            ctx.memory_mut(|memory| memory.request_focus(normal.id));

            let (focused, shapes) = render(false, true);
            assert!(focused.has_focus());
            assert_eq!(focused.rect, normal.rect);
            let (color, bounds, clip) = halo(&shapes).expect("focus halo");
            assert_eq!(color, tokens.ring.gamma_multiply(0.5));
            assert!(clip.contains_rect(bounds), "{mode:?}, {side:?}");

            let (invalid, shapes) = render(true, true);
            assert_eq!(invalid.rect, normal.rect);
            let (color, bounds, clip) = halo(&shapes).expect("error halo");
            let alpha = if mode == ThemePreference::Dark {
                0.4
            } else {
                0.2
            };
            assert_eq!(color, tokens.destructive.gamma_multiply(alpha));
            assert!(clip.contains_rect(bounds), "{mode:?}, {side:?}");

            let (disabled, shapes) = render(true, false);
            assert!(!disabled.enabled());
            assert_eq!(disabled.rect, normal.rect);
            assert!(halo(&shapes).is_none());
        }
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
