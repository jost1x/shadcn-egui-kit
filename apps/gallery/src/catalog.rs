use eframe::egui::{self, Ui};
use shadcn_egui_kit::{SidebarGroup, SidebarMenuItem, SidebarView, Theme};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum Page {
    #[default]
    Overview,
    Projects,
    Button,
    ButtonGroup,
    Input,
    InputGroup,
    Textarea,
    Label,
    FormField,
    Select,
    Combobox,
    Calendar,
    Checkbox,
    Switch,
    RadioGroup,
    Slider,
    Toggle,
    ToggleGroup,
    Avatar,
    Card,
    Table,
    Badge,
    Alert,
    Progress,
    Skeleton,
    Empty,
    Toast,
    Tabs,
    Separator,
    Accordion,
    Breadcrumb,
    Collapsible,
    Pagination,
    Spinner,
    Kbd,
    Sidebar,
    DropdownMenu,
    ContextMenu,
    Popover,
    Sheet,
    Dialog,
    AlertDialog,
    Tooltip,
}

const GROUPS: &[(&str, &[Page])] = &[
    ("Gallery", &[Page::Overview, Page::Projects]),
    (
        "Actions",
        &[
            Page::Button,
            Page::ButtonGroup,
            Page::Toggle,
            Page::ToggleGroup,
        ],
    ),
    (
        "Forms",
        &[
            Page::Input,
            Page::InputGroup,
            Page::Textarea,
            Page::Label,
            Page::FormField,
            Page::Select,
            Page::Combobox,
            Page::Calendar,
            Page::Checkbox,
            Page::Switch,
            Page::RadioGroup,
            Page::Slider,
        ],
    ),
    (
        "Display",
        &[
            Page::Avatar,
            Page::Card,
            Page::Table,
            Page::Badge,
            Page::Alert,
            Page::Progress,
            Page::Separator,
            Page::Spinner,
            Page::Skeleton,
            Page::Empty,
            Page::Toast,
        ],
    ),
    (
        "Navigation & overlays",
        &[
            Page::Tabs,
            Page::Accordion,
            Page::Breadcrumb,
            Page::Collapsible,
            Page::Pagination,
            Page::Sidebar,
            Page::DropdownMenu,
            Page::ContextMenu,
            Page::Popover,
            Page::Sheet,
            Page::Dialog,
            Page::AlertDialog,
            Page::Tooltip,
            Page::Kbd,
        ],
    ),
];

impl Page {
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Sheet => "Sheet",
            Self::Popover => "Popover",
            Self::DropdownMenu => "Dropdown Menu",
            Self::ContextMenu => "Context Menu",
            Self::AlertDialog => "Alert Dialog",
            Self::Toast => "Toast",
            Self::Empty => "Empty",
            Self::Skeleton => "Skeleton",
            Self::Progress => "Progress",
            Self::Combobox => "Combobox",
            Self::Calendar => "Calendar",
            Self::Projects => "Projects",
            Self::Button => "Button",
            Self::ButtonGroup => "Button Group",
            Self::Toggle => "Toggle",
            Self::ToggleGroup => "Toggle Group",
            Self::Input => "Input",
            Self::InputGroup => "Input Group",
            Self::Textarea => "Textarea",
            Self::Label => "Label",
            Self::FormField => "Form Field",
            Self::Select => "Select",
            Self::Checkbox => "Checkbox",
            Self::Switch => "Switch",
            Self::RadioGroup => "Radio Group",
            Self::Slider => "Slider",
            Self::Kbd => "Kbd",
            Self::Avatar => "Avatar",
            Self::Card => "Card",
            Self::Table => "Table",
            Self::Badge => "Badge",
            Self::Alert => "Alert",
            Self::Tabs => "Tabs",
            Self::Separator => "Separator",
            Self::Accordion => "Accordion",
            Self::Breadcrumb => "Breadcrumb",
            Self::Collapsible => "Collapsible",
            Self::Pagination => "Pagination",
            Self::Spinner => "Spinner",
            Self::Sidebar => "Sidebar",
            Self::Dialog => "Dialog",
            Self::Tooltip => "Tooltip",
        }
    }

    pub(super) fn sidebar(&mut self, ui: &mut Ui, view: SidebarView) {
        ui.spacing_mut().item_spacing.y = 2.0;
        for &(group, pages) in GROUPS {
            SidebarGroup::new(group).show(ui, view, |ui| {
                for &page in pages {
                    let row = SidebarMenuItem::new(page.title())
                        .height(28.0)
                        .active(*self == page)
                        .show(ui, view);
                    if row.button.clicked() {
                        *self = page;
                        if view.drawer {
                            ui.close();
                        }
                    }
                }
            });
        }
    }
}

pub(super) fn chrome_frame(ui: &Ui) -> egui::Frame {
    let theme = Theme::current(ui.ctx());
    let tokens = match ui.ctx().theme() {
        egui::Theme::Light => &theme.light,
        egui::Theme::Dark => &theme.dark,
    };
    egui::Frame::NONE
        .inner_margin(12)
        .fill(tokens.background)
        .stroke(egui::Stroke::new(1.0, tokens.border))
}
