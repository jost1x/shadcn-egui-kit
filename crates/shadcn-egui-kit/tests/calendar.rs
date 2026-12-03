use std::collections::BTreeSet;

use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use shadcn_egui_kit::{
    Calendar, CalendarDate, CalendarRange, Theme, Weekday,
    egui::{self, Key, ThemePreference},
};

fn date(year: i32, month: u32, day: u32) -> CalendarDate {
    CalendarDate::from_ymd_opt(year, month, day).unwrap()
}

fn setup(ctx: &egui::Context) {
    Theme::default().apply(ctx, ThemePreference::Light);
}

#[test]
fn keyboard_crosses_months_and_skips_disabled_days() {
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, (month, selected)| {
            ui.add(Calendar::new(month, selected).disabled(&|day| day == date(2024, 3, 1)));
        },
        (date(2024, 2, 1), Some(date(2024, 2, 29))),
    );
    h.get_by_label("Thursday, February 29, 2024").focus();
    h.run();
    h.key_press(Key::ArrowRight);
    h.run();
    assert!(h.get_by_label("Saturday, March 2, 2024").is_focused());
    assert!(
        h.get_by_label("Friday, March 1, 2024")
            .accesskit_node()
            .is_disabled()
    );
    assert_eq!(h.state().0, date(2024, 3, 1));
    assert_eq!(h.state().1, Some(date(2024, 2, 29)));
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(h.state().1, Some(date(2024, 3, 2)));
    h.key_press(Key::PageUp);
    h.run();
    assert!(h.get_by_label("Friday, February 2, 2024").is_focused());
    h.key_press_modifiers(egui::Modifiers::SHIFT, Key::PageUp);
    h.run();
    assert!(h.get_by_label("Thursday, February 2, 2023").is_focused());
}

#[test]
fn range_orders_endpoints_across_years() {
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, (month, range)| {
            ui.horizontal(|ui| {
                ui.add(Calendar::range(month, range));
            });
        },
        (date(2026, 1, 1), None),
    );
    let friday = h.get_by_label("Friday, January 9, 2026");
    let next_friday = h.get_by_label("Friday, January 16, 2026");
    assert_eq!(friday.rect().center().x, next_friday.rect().center().x);
    assert!(friday.rect().bottom() <= next_friday.rect().top());
    friday.click();
    h.run();
    assert_eq!(
        h.state().1,
        Some(CalendarRange::from_start(date(2026, 1, 9)))
    );
    h.get_by_label("Previous month").click();
    h.run();
    assert_eq!(h.state().0, date(2025, 12, 1));
    h.get_by_label("Tuesday, December 30, 2025").click();
    h.run();
    assert_eq!(
        h.state().1,
        Some(CalendarRange::new(date(2025, 12, 30), date(2026, 1, 9))),
    );
    h.get_by_label("Monday, December 29, 2025").click();
    h.run();
    assert_eq!(
        h.state().1,
        Some(CalendarRange::from_start(date(2025, 12, 29)))
    );
}

#[test]
fn month_and_year_dropdowns_preserve_multiple_selection() {
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, (month, selection)| {
            ui.add(
                Calendar::multiple(month, selection)
                    .month_year_dropdown(2024..=2025)
                    .week_starts_on(Weekday::Mon)
                    .show_outside_days(false),
            );
        },
        (date(2024, 1, 1), BTreeSet::new()),
    );
    assert!(
        h.get_by_label("Previous month")
            .accesskit_node()
            .is_disabled()
    );
    h.get_by_label("Monday, January 1, 2024").click();
    h.run();
    h.get_by_label("Month").click();
    h.run();
    h.get_by_label("Feb").click();
    h.run();
    assert_eq!(h.state().0, date(2024, 2, 1));
    h.get_by_label("Thursday, February 29, 2024").click();
    h.run();
    assert_eq!(
        h.state().1,
        BTreeSet::from([date(2024, 1, 1), date(2024, 2, 29)])
    );
    h.get_by_label("Thursday, February 29, 2024").click();
    h.run();
    assert_eq!(h.state().1, BTreeSet::from([date(2024, 1, 1)]));
    h.get_by_label("Year").click();
    h.run();
    h.get_by_label("2025").click();
    h.run();
    assert_eq!(h.state().0, date(2025, 2, 1));
    assert!(h.query_by_label("Friday, January 31, 2025").is_none());
}
