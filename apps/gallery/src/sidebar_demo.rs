use eframe::egui::{self, Ui};
use shadcn_egui_kit::{
    Card, DropdownMenu, Icon, Input, MenuEntry, MenuItem, Select, Sidebar, SidebarAction,
    SidebarCollapse, SidebarGroup, SidebarMenuItem, SidebarRegion, SidebarSide, SidebarState,
    SidebarVariant, SidebarView, Switch, Theme,
};

const DESTINATIONS: &[(&str, Icon)] = &[
    ("Home", Icon::Home),
    ("Inbox", Icon::Inbox),
    ("Roadmap", Icon::Folder),
    ("Archive", Icon::Folder),
    ("Settings", Icon::Settings),
];

pub(super) struct SidebarDemo {
    state: SidebarState,
    variant: usize,
    side: usize,
    collapse: usize,
    narrow: bool,
    rtl: bool,
    loading: bool,
    projects_open: bool,
    submenu_open: bool,
    filter: String,
    destination: usize,
    unread: u8,
    new_projects: u8,
}

impl Default for SidebarDemo {
    fn default() -> Self {
        Self {
            state: SidebarState::default(),
            variant: 0,
            side: 0,
            collapse: 1,
            narrow: false,
            rtl: false,
            loading: false,
            projects_open: true,
            submenu_open: true,
            filter: String::new(),
            destination: 0,
            unread: 8,
            new_projects: 0,
        }
    }
}

impl SidebarDemo {
    pub(super) fn show(&mut self, ui: &mut Ui) {
        Card::new("Configuration").show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.vertical(|ui| {
                    ui.add(Select::new(
                        "Variant",
                        &mut self.variant,
                        &["Sidebar", "Floating", "Inset"],
                    ))
                });
                ui.vertical(|ui| ui.add(Select::new("Side", &mut self.side, &["Left", "Right"])));
                ui.vertical(|ui| {
                    ui.add(Select::new(
                        "Collapse",
                        &mut self.collapse,
                        &["Offcanvas", "Icon", "None"],
                    ))
                });
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(Switch::new("Drawer preview", &mut self.narrow));
                ui.add(Switch::new("Right to left", &mut self.rtl));
                ui.add(Switch::new("Loading", &mut self.loading));
            });
        });
        ui.add_space(12.0);

        let sidebar = Sidebar::new(ui.scope_id().with("workspace-preview"))
            .variant(
                [
                    SidebarVariant::Sidebar,
                    SidebarVariant::Floating,
                    SidebarVariant::Inset,
                ][self.variant],
            )
            .side([SidebarSide::Left, SidebarSide::Right][self.side])
            .collapsible(
                [
                    SidebarCollapse::Offcanvas,
                    SidebarCollapse::Icon,
                    SidebarCollapse::None,
                ][self.collapse],
            )
            .width(206.0)
            .resize_range(152.0..=270.0)
            .breakpoint(if self.narrow { f32::INFINITY } else { 680.0 })
            .rail(true)
            .rtl(self.rtl);
        sidebar.handle_shortcut(ui, &mut self.state);

        let theme = Theme::current(ui.ctx());
        let border = match ui.ctx().theme() {
            egui::Theme::Light => theme.light.border,
            egui::Theme::Dark => theme.dark.border,
        };
        egui::Frame::NONE
            .stroke(egui::Stroke::new(1.0, border))
            .show(ui, |ui| {
                let size = egui::vec2(ui.available_width(), 410.0);
                ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_min_size(size);
                    let mut state = std::mem::take(&mut self.state);
                    sidebar.show(ui, &mut state, |ui, view, region| {
                        self.slot(ui, view, region)
                    });
                    self.state = state;
                    sidebar.show_inset(ui, |ui| {
                        egui::Frame::NONE.inner_margin(12).show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                sidebar.trigger(ui, &mut self.state);
                                ui.heading(DESTINATIONS[self.destination].0);
                            });
                            if self.destination == 1 {
                                ui.label(format!("{} unread", self.unread));
                            }
                            if self.new_projects > 0 {
                                ui.label(format!("Projects added: {}", self.new_projects));
                            }
                        });
                    });
                });
            });
    }

    fn slot(&mut self, ui: &mut Ui, view: SidebarView, region: SidebarRegion) {
        match region {
            SidebarRegion::Header => {
                self.destination(ui, view, 0, "Studio");
                if !view.icon_only {
                    ui.spacing_mut().text_edit_width = ui.available_width();
                    ui.add(Input::new("Filter menu", &mut self.filter).placeholder("Search…"));
                }
                view.separator(ui);
            }
            SidebarRegion::Footer => {
                view.separator(ui);
                self.destination(ui, view, 4, "Settings");
            }
            SidebarRegion::Content if self.loading => {
                for _ in 0..5 {
                    view.skeleton(ui);
                }
            }
            SidebarRegion::Content => self.menu(ui, view),
        }
    }

    fn menu(&mut self, ui: &mut Ui, view: SidebarView) {
        let query = if view.icon_only {
            String::new()
        } else {
            self.filter.to_lowercase()
        };
        SidebarGroup::new("Workspace").show(ui, view, |ui| {
            if query.is_empty() || "home".contains(&query) {
                self.destination(ui, view, 0, "Home");
            }
            if query.is_empty() || "inbox".contains(&query) {
                let count = self.unread.to_string();
                let mut row = SidebarMenuItem::new("Inbox")
                    .icon(Icon::Inbox)
                    .active(self.destination == 1)
                    .action(SidebarAction::new("Inbox actions", Icon::Ellipsis).on_hover(true));
                if self.unread > 0 {
                    row = row.badge(&count);
                }
                let response = row.show(ui, view);
                if response.button.clicked() {
                    self.navigate(ui, view, 1);
                }
                if let Some(action) = response.action {
                    let menu = [
                        MenuEntry::Label("Inbox"),
                        MenuItem::new("Mark all as read", ())
                            .icon(Icon::Check)
                            .enabled(self.unread > 0)
                            .into(),
                    ];
                    if DropdownMenu::new(&action).show(&menu).is_some() {
                        self.unread = 0;
                    }
                }
            }
        });

        let mut group_open = self.projects_open;
        let action = SidebarGroup::new("Projects")
            .collapsible(&mut group_open)
            .action(SidebarAction::new("Add project", Icon::Plus))
            .show(ui, view, |ui| {
                if query.is_empty() {
                    let row = SidebarMenuItem::new("Planning")
                        .icon(Icon::Folder)
                        .active(matches!(self.destination, 2 | 3))
                        .expanded(self.submenu_open)
                        .show(ui, view);
                    if row.button.clicked() {
                        if view.icon_only {
                            self.navigate(ui, view, 2);
                        } else {
                            self.submenu_open = !self.submenu_open;
                        }
                    }
                    view.collapsible_submenu(ui, &row.button, self.submenu_open, |ui| {
                        self.destination(ui, view, 2, "Roadmap");
                        self.destination(ui, view, 3, "Archive");
                    });
                } else {
                    for index in [2, 3] {
                        let label = DESTINATIONS[index].0;
                        if label.to_lowercase().contains(&query) {
                            self.destination(ui, view, index, label);
                        }
                    }
                }
            });
        self.projects_open = group_open;
        if action.is_some_and(|action| action.clicked()) {
            self.new_projects = self.new_projects.saturating_add(1);
            self.navigate(ui, view, 2);
        }
    }

    fn destination(&mut self, ui: &mut Ui, view: SidebarView, index: usize, label: &str) {
        if SidebarMenuItem::new(label)
            .icon(DESTINATIONS[index].1)
            .active(self.destination == index)
            .show(ui, view)
            .button
            .clicked()
        {
            self.navigate(ui, view, index);
        }
    }

    fn navigate(&mut self, ui: &mut Ui, view: SidebarView, index: usize) {
        self.destination = index;
        if view.drawer {
            ui.close_kind(egui::UiKind::Modal);
        }
    }
}
