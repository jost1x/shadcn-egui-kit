use egui_kittest::Harness;
use shadcn_egui_kit::{
    egui::{Align, Pos2, Rect, Sense, Ui, Vec2},
    layout::Flex,
};

fn item(ui: &mut Ui) -> Rect {
    ui.allocate_exact_size(Vec2::new(70.0, 20.0), Sense::hover())
        .0
}

#[test]
fn row_wraps_at_the_available_width_and_keeps_its_gap() {
    for (width, wraps) in [(320.0, false), (190.0, true)] {
        let harness = Harness::builder().with_size([width, 160.0]).build_ui_state(
            |ui, rects| {
                let parent_gap = ui.spacing().item_spacing;
                let mut calls = 0;
                let result = Flex::row()
                    .gap(10.0)
                    .wrap(true)
                    .align_main(Align::Min)
                    .align_cross(Align::Min)
                    .show(ui, |ui| {
                        calls += 1;
                        assert_eq!(ui.layout().main_align, Align::Min);
                        assert_eq!(ui.layout().cross_align, Align::Min);
                        [item(ui), item(ui), item(ui)]
                    });
                assert_eq!(ui.spacing().item_spacing, parent_gap);
                assert_eq!(calls, 1);
                *rects = result.inner;
            },
            [Rect::NOTHING; 3],
        );
        let [first, second, third] = *harness.state();
        assert_eq!(second.left() - first.right(), 10.0);
        assert_eq!(second.top(), first.top());
        if wraps {
            assert_eq!(third.left(), first.left());
            assert_eq!(third.top() - first.bottom(), 10.0);
        } else {
            assert_eq!(third.top(), first.top());
            assert_eq!(third.left() - second.right(), 10.0);
        }
    }
}

#[test]
fn column_wraps_with_a_finite_height() {
    let harness = Harness::builder().with_size([280.0, 72.0]).build_ui_state(
        |ui, rects| {
            *rects = Flex::column()
                .gap(12.0)
                .wrap(true)
                .show(ui, |ui| [item(ui), item(ui), item(ui)])
                .inner;
        },
        [Rect::NOTHING; 3],
    );
    let [first, second, third] = *harness.state();
    assert_eq!(
        second.left_top(),
        Pos2::new(first.left(), first.bottom() + 12.0)
    );
    assert_eq!(
        third.left_top(),
        Pos2::new(first.right() + 12.0, first.top())
    );
}

#[test]
fn cross_alignment_positions_items_across_a_column() {
    let harness = Harness::builder().with_size([250.0, 100.0]).build_ui_state(
        |ui, (item_rect, parent_right)| {
            *parent_right = ui.available_rect_before_wrap().right();
            *item_rect = Flex::column().align_cross(Align::Max).show(ui, item).inner;
        },
        (Rect::NOTHING, 0.0),
    );
    let (item_rect, parent_right) = *harness.state();
    assert_eq!(item_rect.right(), parent_right);
}
