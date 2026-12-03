use std::collections::BTreeSet;

use eframe::egui::{self, Ui};
use shadcn_egui_kit::{
    AlertDialog, Avatar, Badge, Button, Combobox, ContextMenu, DropdownMenu, Empty, FormField,
    Icon, Input, MenuEntry, MenuItem, Popover, Progress, Select, Sheet, SheetState, Skeleton,
    Table, TableColumn, TableSort, Toast, ToastKind, Toaster, Variant,
};

const OWNERS: &[&str] = &["Sofía Reyes", "Leo Chen", "Mina Kim", "Taylor Brooks"];
const STATUSES: &[&str] = &["Planned", "In progress", "Done"];
const FILTERS: &[&str] = &["All statuses", "Planned", "In progress", "Done"];

#[derive(Clone)]
struct Project {
    id: u64,
    name: String,
    owner: usize,
    status: usize,
    progress: f32,
}

enum Notice {
    Restore(Project),
}

#[derive(Clone, Copy)]
enum RowAction {
    Edit(u64),
    Archive(u64),
    Delete(u64),
}

fn project_actions(id: u64) -> [MenuEntry<'static, RowAction>; 4] {
    [
        MenuItem::new("Edit project", RowAction::Edit(id)).into(),
        MenuItem::new("Archive project", RowAction::Archive(id)).into(),
        MenuEntry::Separator,
        MenuItem::new("Delete permanently", RowAction::Delete(id))
            .destructive(true)
            .into(),
    ]
}

struct PendingDelete {
    id: u64,
    name: String,
    trigger: egui::Id,
}

pub(super) struct Projects {
    projects: Vec<Project>,
    selected: BTreeSet<u64>,
    sort: Option<TableSort>,
    status_filter: usize,
    only_mine: bool,
    query: String,
    edit: SheetState,
    draft: Option<Project>,
    edit_trigger: Option<egui::Id>,
    pending_delete: Option<PendingDelete>,
    delete_open: bool,
    toasts: Toaster<Notice>,
    loading_until: Option<f64>,
    next_id: u64,
}

impl Default for Projects {
    fn default() -> Self {
        let projects = [
            ("Workspace redesign", 0, 1, 0.65),
            ("Accessibility audit", 1, 1, 0.4),
            ("Release checklist", 2, 2, 1.0),
            ("Usage report", 3, 0, 0.0),
            ("Keyboard shortcuts", 0, 2, 1.0),
        ]
        .into_iter()
        .enumerate()
        .map(|(id, (name, owner, status, progress))| Project {
            id: id as u64,
            name: name.to_owned(),
            owner,
            status,
            progress,
        })
        .collect::<Vec<_>>();
        Self {
            next_id: projects.len() as u64,
            projects,
            selected: BTreeSet::new(),
            sort: None,
            status_filter: 0,
            only_mine: false,
            query: String::new(),
            edit: SheetState::default(),
            draft: None,
            edit_trigger: None,
            pending_delete: None,
            delete_open: false,
            toasts: Toaster::new(egui::Id::unique("projects-toasts")),
            loading_until: None,
        }
    }
}

impl Projects {
    pub(super) fn show(&mut self, ui: &mut Ui, photo: Option<&egui::TextureHandle>) {
        let time = ui.input(|i| i.time);
        if self.loading_until.is_some_and(|end| time >= end) {
            self.loading_until = None;
        }
        let new_project = ui
            .horizontal_wrapped(|ui| {
                let add = ui.add(Button::new("New project"));
                if add.clicked() {
                    self.open_editor(add.id, None);
                }
                let filter = ui.add(Button::new("Filters").variant(Variant::Outline));
                Popover::new(&filter).show(|ui| {
                    ui.add(Select::new(
                        "Status filter",
                        &mut self.status_filter,
                        FILTERS,
                    ));
                    ui.checkbox(&mut self.only_mine, "Only my projects");
                    if ui.add(Button::new("Apply filters")).clicked() {
                        ui.close();
                    }
                });
                if ui
                    .add(Button::new("Refresh").variant(Variant::Ghost))
                    .clicked()
                {
                    self.loading_until = Some(time + 0.8);
                }
                let mut avatar = Avatar::new("SR").alt("Sofía Reyes");
                if let Some(photo) = photo {
                    avatar = avatar.image(photo);
                }
                let account = ui
                    .add(avatar)
                    .interact(egui::Sense::click())
                    .on_hover_text("Account menu");
                account.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, account.enabled(), "Account menu")
                });
                let menu = [
                    MenuEntry::Label("Sofía Reyes"),
                    MenuEntry::Separator,
                    MenuItem::new("Show my projects", true)
                        .icon(Icon::Folder)
                        .into(),
                    MenuItem::new("Show all owners", false).into(),
                ];
                if let Some(only_mine) = DropdownMenu::new(&account).show(&menu) {
                    self.only_mine = only_mine;
                }
                add.id
            })
            .inner;
        ui.add_space(8.0);
        ui.add(Input::new("Search projects", &mut self.query).placeholder("Project name or owner"));
        ui.add_space(8.0);
        if let Some(end) = self.loading_until {
            ui.label("Refreshing projects…");
            ui.add(Progress::indeterminate("Refreshing projects"));
            ui.ctx()
                .request_repaint_after_secs((end - time).max(0.0) as f32);
            ui.add_space(8.0);
            for _ in 0..4 {
                ui.add(Skeleton::new(egui::vec2(ui.available_width(), 30.0)));
            }
        } else {
            self.results(ui);
        }
        self.editor(ui);
        self.confirm_delete(ui.ctx(), new_project);
    }

    fn results(&mut self, ui: &mut Ui) {
        let query = self.query.trim().to_lowercase();
        let mut projects: Vec<_> = self
            .projects
            .iter()
            .filter(|project| {
                (!self.only_mine || project.owner == 0)
                    && (self.status_filter == 0 || project.status + 1 == self.status_filter)
                    && (project.name.to_lowercase().contains(&query)
                        || OWNERS[project.owner].to_lowercase().contains(&query))
            })
            .collect();
        if let Some(sort) = self.sort {
            projects.sort_by(|a, b| {
                let order = match sort.column {
                    0 => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                    1 => OWNERS[a.owner].cmp(OWNERS[b.owner]),
                    2 => a.status.cmp(&b.status),
                    3 => a.progress.total_cmp(&b.progress),
                    _ => a.id.cmp(&b.id),
                };
                if sort.descending {
                    order.reverse()
                } else {
                    order
                }
            });
        }
        if projects.is_empty() {
            let empty = self.projects.is_empty();
            Empty::new(if empty {
                "No projects yet"
            } else {
                "No matching projects"
            })
            .description(if empty {
                "Create a project to track its progress."
            } else {
                "Try another search or clear the filters."
            })
            .icon(Icon::Folder)
            .show(ui, |ui| {
                if empty {
                    let trigger = ui.add(Button::new("Create project"));
                    if trigger.clicked() {
                        self.open_editor(trigger.id, None);
                    }
                } else if ui
                    .add(Button::new("Clear filters").variant(Variant::Outline))
                    .clicked()
                {
                    self.status_filter = 0;
                    self.only_mine = false;
                    self.query.clear();
                }
            });
            return;
        }
        ui.label(format!(
            "{} projects · {} selected",
            projects.len(),
            self.selected.len()
        ));
        let ordered: Vec<_> = (0..projects.len())
            .map(|index| projects[index].id)
            .collect();
        let by_id: std::collections::BTreeMap<_, _> = projects
            .into_iter()
            .map(|project| (project.id, project))
            .collect();
        let mut dropdown_event = None;
        let mut context_event = None;
        Table::new(
            egui::Id::unique("project-table"),
            &[
                TableColumn::new("Project").width(154.0).sortable(true),
                TableColumn::new("Owner").width(110.0).sortable(true),
                TableColumn::new("Status").width(108.0).sortable(true),
                TableColumn::new("Progress").width(76.0).sortable(true),
                TableColumn::new("Actions").width(65.0),
            ],
        )
        .show_with_rows(
            ui,
            &ordered,
            &mut self.sort,
            Some(&mut self.selected),
            |ui, id, column| {
                let project = by_id[id];
                match column {
                    0 => {
                        ui.add(egui::Label::new(&project.name).truncate())
                            .on_hover_text(&project.name);
                    }
                    1 => {
                        ui.add(egui::Label::new(OWNERS[project.owner]).truncate());
                    }
                    2 => {
                        ui.add(Badge::new(STATUSES[project.status]).variant(
                            if project.status == 2 {
                                Variant::Default
                            } else {
                                Variant::Secondary
                            },
                        ));
                    }
                    3 => {
                        ui.add_space(9.0);
                        ui.add(Progress::new("Project completion", project.progress))
                            .on_hover_text(format!("{:.0}%", project.progress * 100.0));
                    }
                    _ => {
                        let button = ui.add(Button::icon(
                            &format!("Actions for {}", project.name),
                            Icon::Ellipsis,
                        ));
                        if let Some(action) = DropdownMenu::new(&button)
                            .align(egui::RectAlign::BOTTOM_END)
                            .show(&project_actions(*id))
                        {
                            dropdown_event = Some((button.id, action));
                        }
                    }
                }
            },
            |id, row| {
                row.ctx.accesskit_node_builder(row.id, |node| {
                    node.set_label(format!("Project {}", by_id[id].name));
                });
                if let Some(action) = ContextMenu::new(row).show(&project_actions(*id)) {
                    context_event = Some((row.id, action));
                }
            },
        );
        match context_event.or(dropdown_event) {
            Some((trigger, RowAction::Edit(id))) => {
                self.open_editor(
                    trigger,
                    self.projects
                        .iter()
                        .find(|project| project.id == id)
                        .cloned(),
                );
            }
            Some((_, RowAction::Archive(id))) => {
                if let Some(index) = self.projects.iter().position(|project| project.id == id) {
                    let project = self.projects.remove(index);
                    self.selected.remove(&id);
                    self.toasts.push(
                        Toast::new("Project archived")
                            .description(&project.name)
                            .action("Undo", Notice::Restore(project)),
                    );
                }
            }
            Some((trigger, RowAction::Delete(id))) => {
                if let Some(project) = self.projects.iter().find(|project| project.id == id) {
                    self.pending_delete = Some(PendingDelete {
                        id,
                        name: project.name.clone(),
                        trigger,
                    });
                    self.delete_open = true;
                }
            }
            None => {}
        }
    }

    fn confirm_delete(&mut self, ctx: &egui::Context, fallback: egui::Id) {
        let Some(pending) = &mut self.pending_delete else {
            return;
        };
        let description = format!(
            "Delete {} permanently? This action cannot be undone.",
            pending.name
        );
        if AlertDialog::new(
            egui::Id::unique("delete-project"),
            "Delete project?",
            &description,
        )
        .confirm_label("Delete project")
        .destructive(true)
        .return_focus_to(pending.trigger)
        .show(ctx, &mut self.delete_open)
        {
            self.projects.retain(|project| project.id != pending.id);
            self.selected.remove(&pending.id);
            pending.trigger = fallback;
            self.toasts.push(
                Toast::new("Project deleted")
                    .description(&pending.name)
                    .kind(ToastKind::Success),
            );
        }
    }

    fn open_editor(&mut self, trigger: egui::Id, project: Option<Project>) {
        self.draft = Some(project.unwrap_or(Project {
            id: self.next_id,
            name: String::new(),
            owner: usize::MAX,
            status: 0,
            progress: 0.0,
        }));
        self.edit_trigger = Some(trigger);
        self.edit.set_open(true);
    }

    fn editor(&mut self, ui: &Ui) {
        let Some(draft) = &mut self.draft else { return };
        let creating = draft.id == self.next_id;
        let mut save = false;
        let mut sheet = Sheet::new(
            egui::Id::unique("project-editor"),
            if creating {
                "New project"
            } else {
                "Edit project"
            },
        )
        .description("Set the project name, owner and status.");
        if let Some(trigger) = self.edit_trigger {
            sheet = sheet.return_focus_to(trigger);
        }
        sheet.show(ui.ctx(), &mut self.edit, |ui| {
            let invalid = draft.name.trim().is_empty();
            FormField::new("Project name")
                .error(invalid.then_some("Enter a project name."))
                .show(ui, |ui| ui.add(Input::unlabelled(&mut draft.name)));
            ui.add(
                Combobox::new("Project owner", &mut draft.owner, OWNERS)
                    .placeholder("Choose an owner")
                    .auto_highlight(true),
            );
            ui.add(Select::new("Project status", &mut draft.status, STATUSES).width(140.0));
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        !invalid && draft.owner < OWNERS.len(),
                        Button::new("Save project"),
                    )
                    .clicked()
                {
                    save = true;
                    ui.close_kind(egui::UiKind::Modal);
                }
                if ui
                    .add(Button::new("Cancel").variant(Variant::Outline))
                    .clicked()
                {
                    ui.close_kind(egui::UiKind::Modal);
                }
            });
        });
        if save {
            let mut project = draft.clone();
            project.name = project.name.trim().to_owned();
            project.progress = match project.status {
                0 => 0.0,
                1 => project.progress.clamp(0.25, 0.9),
                _ => 1.0,
            };
            if creating {
                self.next_id += 1;
                self.projects.push(project.clone());
            } else if let Some(existing) = self
                .projects
                .iter_mut()
                .find(|existing| existing.id == project.id)
            {
                *existing = project.clone();
            }
            self.toasts.push(
                Toast::new(if creating {
                    "Project created"
                } else {
                    "Project saved"
                })
                .description(project.name)
                .kind(ToastKind::Success),
            );
        }
    }

    pub(super) fn notifications(&mut self, ctx: &egui::Context) {
        for Notice::Restore(project) in self.toasts.show(ctx) {
            self.toasts.push(
                Toast::new("Project restored")
                    .description(&project.name)
                    .kind(ToastKind::Success),
            );
            self.projects.push(project);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{Harness, kittest::Queryable};
    use shadcn_egui_kit::Theme;

    #[test]
    fn project_flow_filters_edits_archives_and_restores() {
        let mut app = Harness::builder()
            .with_size([820.0, 700.0])
            .with_max_steps(12)
            .with_context_setup(|ctx| Theme::default().apply(ctx, egui::ThemePreference::Light))
            .build_ui_state(
                |ui, projects: &mut Projects| {
                    projects.show(ui, None);
                    projects.notifications(ui.ctx());
                },
                Projects::default(),
            );

        app.get_by_label("Search projects").focus();
        app.run();
        app.get_by_label("Search projects").type_text("workspace");
        app.run();
        assert_eq!(app.state().query, "workspace");
        assert!(app.query_by_label("Accessibility audit").is_none());
        app.get_by_label("Actions for Workspace redesign").click();
        app.run();
        app.get_by_label("Edit project").click();
        app.run();
        app.get_by_label("Project owner").click();
        app.run();
        app.get_by_label("Project owner").type_text("Mina");
        app.run();
        app.key_press(egui::Key::Enter);
        app.run();
        app.get_by_label("Save project").click();
        app.run();
        assert_eq!(app.state().projects[0].owner, 2);

        app.get_by_label("Actions for Workspace redesign").click();
        app.run();
        app.get_by_label("Archive project").click();
        app.run();
        assert_eq!(app.state().projects.len(), 4);
        app.get_by_label("No matching projects");
        app.get_by_label("Undo").click();
        app.run();
        assert_eq!(app.state().projects.len(), 5);
        app.get_by_label("Actions for Workspace redesign");
    }

    #[test]
    fn project_context_menu_requires_confirmation_to_delete() {
        let mut app = Harness::builder()
            .with_size([820.0, 700.0])
            .with_max_steps(16)
            .with_context_setup(|ctx| Theme::default().apply(ctx, egui::ThemePreference::Light))
            .build_ui_state(
                |ui, projects: &mut Projects| projects.show(ui, None),
                Projects::default(),
            );
        let row = "Project Workspace redesign";
        app.get_by_label(row)
            .click_button(egui::PointerButton::Secondary);
        app.run();
        app.get_by_label("Edit project");
        app.key_press(egui::Key::Escape);
        app.run();
        assert!(app.get_by_label(row).is_focused());

        app.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
        app.run();
        assert!(app.get_by_label("Edit project").is_focused());
        app.key_press(egui::Key::End);
        app.run();
        app.key_press(egui::Key::Enter);
        app.run();
        assert!(app.get_by_label("Cancel").is_focused());
        app.get_by_label("Cancel").click();
        app.run();
        assert_eq!(app.state().projects.len(), 5);
        assert!(app.get_by_label(row).is_focused());

        app.get_by_label("Actions for Workspace redesign").click();
        app.run();
        app.get_by_label("Delete permanently").click();
        app.run();
        app.get_by_label("New project").click();
        app.run();
        assert_eq!(app.state().projects.len(), 5);
        app.get_by_label("Delete project");
        app.key_press(egui::Key::Escape);
        app.run();
        assert_eq!(app.state().projects.len(), 5);
        assert!(
            app.get_by_label("Actions for Workspace redesign")
                .is_focused()
        );

        app.get_by_label("Actions for Workspace redesign").click();
        app.run();
        app.get_by_label("Delete permanently").click();
        app.run();
        app.get_by_label("Delete project").click();
        app.run();
        assert_eq!(app.state().projects.len(), 4);
        assert!(app.query_by_label(row).is_none());
        assert!(app.get_by_label("New project").is_focused());
    }
}
