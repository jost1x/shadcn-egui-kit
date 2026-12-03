use std::{collections::BTreeSet, time::Duration};

use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};
use shadcn_egui_kit::{
    Button, Combobox, ComboboxItem, DropdownMenu, Empty, MenuEntry, MenuItem, Popover, Progress,
    Sheet, SheetSide, SheetState, Skeleton, Table, TableColumn, TableSort, Theme, Toast, Toaster,
    egui::{self, Id, Key, ThemePreference},
};

fn setup(ctx: &egui::Context) {
    Theme::default().apply(ctx, ThemePreference::Light);
}

#[test]
fn dropdown_keyboard_skips_disabled_items_and_returns_focus() {
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, chosen: &mut Option<usize>| {
            let trigger = ui.add(Button::new("Actions"));
            let entries = [
                MenuEntry::Label("Project"),
                MenuItem::new("Open", 0).into(),
                MenuItem::new("Disabled action", 1).enabled(false).into(),
                MenuEntry::Separator,
                MenuItem::new("Archive", 2).destructive(true).into(),
            ];
            if let Some(value) = DropdownMenu::new(&trigger).show(&entries) {
                *chosen = Some(value);
            }
        },
        None,
    );
    h.get_by_label("Actions").click();
    h.run();
    assert!(h.get_by_label("Open").is_focused());
    assert!(
        h.get_by_label("Disabled action")
            .accesskit_node()
            .is_disabled()
    );
    h.key_press(Key::ArrowDown);
    h.run();
    assert!(h.get_by_label("Archive").is_focused());
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), Some(2));
    assert!(h.get_by_label("Actions").is_focused());
    h.key_press(Key::Enter);
    h.run();
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_by_label("Archive").is_none());
    assert!(h.get_by_label("Actions").is_focused());
}

#[test]
fn popover_and_sheet_close_with_escape() {
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, sheet: &mut SheetState| {
            let filters = ui.add(Button::new("Filters"));
            Popover::new(&filters).show(|ui| {
                ui.label("Filter options");
            });
            let edit = ui.add(Button::new("Edit project"));
            if edit.clicked() {
                sheet.set_open(true);
            }
            Sheet::new(Id::unique("test-editor"), "Editor")
                .side(SheetSide::Left)
                .size(280.0)
                .return_focus_to(edit.id)
                .show(ui.ctx(), sheet, |ui| {
                    ui.label("Project details");
                });
        },
        SheetState::default(),
    );
    h.get_by_label("Filters").click();
    h.run();
    h.get_by_label("Filter options");
    h.key_press(Key::Escape);
    h.run();
    assert!(h.query_by_label("Filter options").is_none());
    assert!(h.get_by_label("Filters").is_focused());

    h.get_by_label("Edit project").click();
    h.run();
    assert!(h.state().is_open());
    let close = h.get_by_label("Close panel");
    assert!(close.is_focused());
    let content_left = h.get_by_label("Project details").rect().left();
    // Both sides have 16 points of padding plus the 1-point frame stroke.
    assert!((close.rect().right() - content_left - (280.0 - 34.0)).abs() < 1.0);
    h.key_press(Key::Escape);
    h.run();
    assert!(!h.state().is_open());
    assert!(h.query_by_label("Project details").is_none());
    assert!(h.get_by_label("Edit project").is_focused());
}

#[test]
fn combobox_filters_in_place_and_commits_with_enter() {
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, selected| {
            ui.add(
                Combobox::new("Owner", selected, &["Sofía", "Leo", "Mina"]).auto_highlight(true),
            );
        },
        usize::MAX,
    );
    let start = h.get_by_label("Owner").rect();
    h.get_by_label("Owner").click();
    h.run();
    let search = h.get_by_label("Owner");
    assert_eq!(search.rect(), start);
    search.type_text("ñ");
    h.run();
    let empty = h.get_by_label("No items found.").rect();
    assert!(empty.top() > start.bottom());
    assert!((empty.center().x - start.center().x).abs() <= 28.0);
    h.key_press(Key::Backspace);
    h.run();
    h.get_by_label("Owner").type_text("mi");
    h.run();
    h.get_by_label("Mina");
    assert!(h.query_by_label("Leo").is_none());
    assert_eq!(*h.state(), usize::MAX);
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), 2);
    assert!(h.get_by_label("Owner").is_focused());
    assert!(h.query_by_label("Leo").is_none());
}

#[test]
fn combobox_multiple_adds_and_removes_chips() {
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, selected: &mut BTreeSet<usize>| {
            ui.add(
                Combobox::multiple("Owners", selected, &["Sofía", "Leo", "Mina"]).show_clear(true),
            );
        },
        BTreeSet::from([0]),
    );
    h.get_by_label("Owners").click();
    h.run();
    h.get_by_label("Mina").click();
    h.run();
    assert_eq!(*h.state(), BTreeSet::from([0, 2]));
    h.get_by_label("Remove Sofía").click();
    h.run();
    assert_eq!(*h.state(), BTreeSet::from([2]));
    h.get_by_label("Clear selection").click();
    h.run();
    assert!(h.state().is_empty());
}

#[test]
fn combobox_multiple_keeps_three_chips_and_the_editor_on_one_row() {
    for rtl in [false, true] {
        let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
            move |ui, selected: &mut BTreeSet<usize>| {
                ui.add(
                    Combobox::multiple("Frameworks", selected, &["Next.js", "Nuxt.js", "Remix"])
                        .width(320.0)
                        .rtl(rtl),
                );
            },
            BTreeSet::from([0, 1, 2]),
        );
        let editor = h.get_by_label("Frameworks").rect();
        let first = h.get_by_label("Remove Next.js").rect();
        let last = h.get_by_label("Remove Remix").rect();
        assert!(
            (last.center().y - editor.center().y).abs() <= 2.0,
            "{rtl}: {last:?}, {editor:?}"
        );
        assert!((first.center().y - last.center().y).abs() <= 1.0);
        if rtl {
            assert!(editor.right() <= last.left());
        } else {
            assert!(editor.left() >= last.right());
        }
        h.get_by_label("Frameworks").click();
        h.run();
        h.get_by_label("Frameworks").type_text("zzz");
        h.run();
        h.get_by_label("No items found.");
        assert_eq!(h.state().len(), 3);
    }
}

#[test]
fn combobox_multiple_wraps_the_last_chip_and_search_together() {
    for rtl in [false, true] {
        let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
            move |ui, selected: &mut BTreeSet<usize>| {
                ui.add(
                    Combobox::multiple(
                        "Frameworks",
                        selected,
                        &["Next.js", "Nuxt.js", "SvelteKit", "Remix", "Astro"],
                    )
                    .width(320.0)
                    .rtl(rtl),
                );
            },
            BTreeSet::from([0, 1, 2, 3, 4]),
        );
        let first = h.get_by_label("Remove Next.js").rect();
        let fourth = h.get_by_label("Remove Remix").rect();
        let last = h.get_by_label("Remove Astro").rect();
        let editor = h.get_by_label("Frameworks").rect();
        assert!((first.center().y - fourth.center().y).abs() <= 2.0);
        assert!(last.top() >= fourth.bottom(), "{rtl}: {fourth:?}, {last:?}");
        assert!(
            (last.center().y - editor.center().y).abs() <= 2.0,
            "{rtl}: {last:?}, {editor:?}"
        );
        if rtl {
            assert!(editor.right() <= last.left());
        } else {
            assert!(editor.left() >= last.right());
        }
        h.get_by_label("Frameworks").click();
        h.run();
        h.get_by_label("Frameworks").type_text("zzz");
        h.run();
        assert!(h.get_by_label("No items found.").rect().top() >= editor.bottom() + 4.0);
    }
}

#[test]
fn combobox_popup_filters_custom_items_and_keeps_groups() {
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, selected| {
            let trigger = ui.add(Button::new("Choose a project"));
            let items = [
                ComboboxItem::new("Workspace")
                    .group("Current")
                    .detail("Engineering"),
                ComboboxItem::new("Roadmap")
                    .group("Current")
                    .detail("Product"),
                ComboboxItem::new("Archive").group("Past").enabled(false),
            ];
            Combobox::unlabelled(selected, &[])
                .items(&items)
                .auto_highlight(true)
                .show_popup(&trigger);
        },
        usize::MAX,
    );
    h.get_by_label("Choose a project").click();
    h.run();
    h.get_by_label("Current");
    h.get_by_label("Past");
    assert!(h.get_by_label("Archive").accesskit_node().is_disabled());
    h.get_by_label("Search options").type_text("product");
    h.run();
    h.get_by_label("Roadmap");
    assert!(h.query_by_label("Workspace").is_none());
    h.key_press(Key::Enter);
    h.run();
    assert_eq!(*h.state(), 1);
    assert!(h.get_by_label("Choose a project").is_focused());
}

#[test]
fn table_sort_and_select_all_preserve_selection_outside_the_view() {
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, (sort, selection): &mut (Option<TableSort>, BTreeSet<u32>)| {
            Table::new(
                Id::unique("table"),
                &[TableColumn::new("Name").sortable(true)],
            )
            .show(ui, &[1, 2], sort, Some(selection), |ui, row, _| {
                ui.label(format!("Project {row}"));
            });
        },
        (None, BTreeSet::from([3])),
    );
    h.get_by_label("Name").click();
    h.run();
    assert_eq!(
        h.state().0,
        Some(TableSort {
            column: 0,
            descending: false
        })
    );
    h.get_by_label("Name").click();
    h.run();
    assert_eq!(
        h.state().0,
        Some(TableSort {
            column: 0,
            descending: true
        })
    );
    h.get_by_label("Select row 2").click();
    h.run();
    assert_eq!(h.state().1, BTreeSet::from([2, 3]));
    h.get_by_label("Select all visible rows").click();
    h.run();
    assert_eq!(h.state().1, BTreeSet::from([1, 2, 3]));
    h.get_by_label("Select all visible rows").click();
    h.run();
    assert_eq!(h.state().1, BTreeSet::from([3]));
}

#[test]
fn toast_delivers_action_once_and_expires_timed_messages() {
    let mut queue = Toaster::new(Id::unique("toast-test"));
    queue.push(
        Toast::new("Archived")
            .description("Project moved to the archive.")
            .action("Undo", 7)
            .duration(None),
    );
    let mut h = Harness::builder().with_context_setup(setup).build_ui_state(
        |ui, (queue, actions): &mut (Toaster<i32>, Vec<i32>)| {
            ui.label("Main content");
            actions.extend(queue.show(ui.ctx()));
        },
        (queue, Vec::new()),
    );
    let description = h.get_by_label("Project moved to the archive.").rect();
    let action = h.get_by_label("Undo").rect();
    let dismiss = h.get_by_label("Dismiss notification").rect();
    assert!(description.right() < action.left() && action.right() < dismiss.left());
    assert!(
        (action.center().y - dismiss.center().y).abs() < 1.0,
        "action {action:?}, dismiss {dismiss:?}"
    );
    h.get_by_label("Undo").click();
    h.run();
    assert_eq!(h.state().1, [7]);
    assert!(h.query_by_label("Undo").is_none());
    h.state_mut()
        .0
        .push(Toast::new("Auto-dismiss").duration(Some(Duration::from_millis(100))));
    h.get_by_label("Main content").hover();
    h.run();
    assert!(h.query_by_label("Auto-dismiss").is_none());
    assert_eq!(h.state().1, [7]);
}

#[test]
fn status_widgets_expose_empty_and_progress_without_focusable_skeletons() {
    let h = Harness::builder().with_context_setup(setup).build_ui(|ui| {
        Empty::new("No projects")
            .description("Start by creating a project.")
            .show(ui, |ui| {
                ui.add(Button::new("Create project"));
            });
        ui.add(Skeleton::new(egui::vec2(120.0, 16.0)).animated(false));
        ui.add(Progress::new("Completion", 0.42));
        ui.add(Progress::indeterminate("Refreshing"));
    });
    h.get_by_label("No projects");
    h.get_by_label("Create project");
    let completion = h.get_by_label("Completion").accesskit_node().data();
    assert_eq!(completion.role(), egui::Role::ProgressIndicator);
    assert!((completion.numeric_value().unwrap() - 0.42).abs() < 0.001);
    let refreshing = h.get_by_label("Refreshing").accesskit_node().data();
    assert_eq!(refreshing.numeric_value(), None);
}
