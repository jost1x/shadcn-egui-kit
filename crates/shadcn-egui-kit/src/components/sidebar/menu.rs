use egui::{
    Align2, Color32, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui,
    WidgetInfo, WidgetText, pos2, vec2,
};

use crate::{Theme, ThemeTokens, theme::typography::medium_font};

use super::SidebarView;
use crate::Icon;

#[derive(Clone, Copy, Debug)]
pub struct SidebarAction<'a> {
    label: &'a str,
    icon: Icon,
    on_hover: bool,
}

impl<'a> SidebarAction<'a> {
    pub fn new(label: &'a str, icon: Icon) -> Self {
        Self {
            label,
            icon,
            on_hover: false,
        }
    }

    /// Hide the action until its row is hovered or focused.
    pub fn on_hover(mut self, enabled: bool) -> Self {
        self.on_hover = enabled;
        self
    }
}

pub struct SidebarMenuResponse {
    pub button: Response,
    pub action: Option<Response>,
}

/// Full-width sidebar row with a separate action target and an optional badge.
pub struct SidebarMenuItem<'a> {
    label: &'a str,
    icon: Option<Icon>,
    badge: Option<&'a str>,
    action: Option<SidebarAction<'a>>,
    active: bool,
    expanded: Option<bool>,
    outline: bool,
    height: f32,
}

impl<'a> SidebarMenuItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            badge: None,
            action: None,
            active: false,
            expanded: None,
            outline: false,
            height: 32.0,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn badge(mut self, label: &'a str) -> Self {
        self.badge = Some(label);
        self
    }

    pub fn action(mut self, action: SidebarAction<'a>) -> Self {
        self.action = Some(action);
        self
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Display an expand indicator and report disclosure state to assistive technology.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn outline(mut self, enabled: bool) -> Self {
        self.outline = enabled;
        self
    }

    /// Set the row height in logical points (24, 32, and 48 are typical).
    pub fn height(mut self, height: f32) -> Self {
        self.height = height.max(24.0);
        self
    }

    pub fn show(self, ui: &mut Ui, view: SidebarView) -> SidebarMenuResponse {
        self.render(ui, view, false)
    }

    fn render(self, ui: &mut Ui, view: SidebarView, heading: bool) -> SidebarMenuResponse {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let radius = theme.radius();
        let (id, row) = ui.allocate_space(vec2(ui.available_width(), self.height));
        let mut main = row;
        let mut action = None;
        if let Some(config) = self
            .action
            .filter(|_| !view.icon_only && row.width() >= 50.0)
        {
            let width = 24.0;
            let action_rect = if view.rtl {
                main.min.x += width + 4.0;
                Rect::from_min_size(
                    pos2(row.left() + 2.0, row.center().y - 12.0),
                    vec2(width, 24.0),
                )
            } else {
                main.max.x -= width + 4.0;
                Rect::from_min_size(
                    pos2(row.right() - width - 2.0, row.center().y - 12.0),
                    vec2(width, 24.0),
                )
            };
            action = Some((config, action_rect));
        }

        let clickable = !heading || self.expanded.is_some();
        let button = ui.interact(
            main,
            id,
            if clickable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        button.widget_info(|| {
            let label = self.badge.map_or_else(
                || self.label.to_owned(),
                |badge| format!("{}, {badge}", self.label),
            );
            if heading && !clickable {
                WidgetInfo::labeled(Role::Heading, button.enabled(), label)
            } else if self.expanded.is_some() {
                WidgetInfo::labeled(Role::Button, button.enabled(), label)
            } else {
                WidgetInfo::selected(Role::Button, button.enabled(), self.active, label)
            }
        });
        if let Some(expanded) = self.expanded {
            ui.ctx()
                .accesskit_node_builder(id, |node| node.set_expanded(expanded));
        }

        let emphasized =
            clickable && (button.hovered() || button.is_pointer_button_down_on() || self.active);
        if emphasized {
            ui.painter().rect_filled(row, radius, t.sidebar_accent);
        } else if self.outline {
            ui.painter().rect_stroke(
                row,
                radius,
                Stroke::new(1.0, t.sidebar_border),
                StrokeKind::Inside,
            );
        }
        paint_focus(ui, &button, t);
        let foreground = if emphasized {
            t.sidebar_accent_foreground
        } else if heading {
            t.muted_foreground
        } else {
            t.sidebar_foreground
        };

        if view.icon_only {
            if let Some(icon) = self.icon {
                icon.paint(ui, main.center(), foreground);
            } else {
                let initial: String = self.label.chars().take(1).collect();
                ui.painter().text(
                    main.center(),
                    Align2::CENTER_CENTER,
                    initial,
                    medium_font(ui, 13.0),
                    foreground,
                );
            }
        } else {
            let mut text = main.shrink2(vec2(8.0, 0.0));
            if let Some(icon) = self.icon {
                let x = if view.rtl {
                    text.right() - 7.0
                } else {
                    text.left() + 7.0
                };
                icon.paint(ui, pos2(x, main.center().y), foreground);
                if view.rtl {
                    text.max.x -= 22.0
                } else {
                    text.min.x += 22.0
                }
            }
            if let Some(expanded) = self.expanded {
                let x = if view.rtl {
                    text.left() + 6.0
                } else {
                    text.right() - 6.0
                };
                let openness = ui.ctx().animate_bool_with_time(
                    button.id.with("disclosure"),
                    expanded,
                    ui.style().animation_time,
                );
                let quarter_turn = std::f32::consts::FRAC_PI_2;
                let angle = if view.rtl {
                    (2.0 - openness) * quarter_turn
                } else {
                    openness * quarter_turn
                };
                let rotation = egui::emath::Rot2::from_angle(angle);
                let center = pos2(x, main.center().y);
                let stroke = Stroke::new(1.5, foreground);
                let point = |x, y| center + rotation * vec2(x, y);
                ui.painter().line(
                    vec![point(-2.0, -4.0), point(2.0, 0.0), point(-2.0, 4.0)],
                    stroke,
                );
                if view.rtl {
                    text.min.x += 18.0
                } else {
                    text.max.x -= 18.0
                }
            }
            if let Some(badge) = self.badge {
                let width = (text.width() / 3.0).clamp(0.0, 54.0);
                let x = if view.rtl {
                    text.left()
                } else {
                    text.right() - width
                };
                let badge_rect =
                    Rect::from_min_size(pos2(x, text.top()), vec2(width, text.height()));
                paint_label(
                    ui,
                    badge_rect,
                    badge,
                    TextStyle::Small,
                    foreground,
                    !view.rtl,
                );
                if view.rtl {
                    text.min.x += width + 4.0
                } else {
                    text.max.x -= width + 4.0
                }
            }
            paint_label(
                ui,
                text,
                self.label,
                if heading {
                    TextStyle::Small
                } else {
                    TextStyle::Body
                },
                foreground,
                view.rtl,
            );
        }

        let action = action.map(|(config, rect)| {
            let response = ui.interact(rect, id.with("action"), Sense::click());
            response.widget_info(|| {
                WidgetInfo::labeled(Role::Button, response.enabled(), config.label)
            });
            if !config.on_hover
                || ui.rect_contains_pointer(row)
                || button.has_focus()
                || response.has_focus()
            {
                if response.hovered() || response.is_pointer_button_down_on() {
                    ui.painter()
                        .rect_filled(response.rect, radius, t.sidebar_accent);
                }
                let color = if response.hovered() {
                    t.sidebar_accent_foreground
                } else {
                    foreground
                };
                config.icon.paint(ui, response.rect.center(), color);
                paint_focus(ui, &response, t);
            }
            response.on_hover_text(config.label)
        });
        let button = if view.icon_only {
            button.on_hover_text(self.label)
        } else {
            button
        };
        SidebarMenuResponse { button, action }
    }
}

/// Optional group label, disclosure and action around a list of rows.
pub struct SidebarGroup<'a> {
    label: &'a str,
    expanded: Option<&'a mut bool>,
    action: Option<SidebarAction<'a>>,
}

impl<'a> SidebarGroup<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            expanded: None,
            action: None,
        }
    }

    pub fn collapsible(mut self, expanded: &'a mut bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn action(mut self, action: SidebarAction<'a>) -> Self {
        self.action = Some(action);
        self
    }

    /// The return value is the optional action button's response.
    pub fn show(
        mut self,
        ui: &mut Ui,
        view: SidebarView,
        body: impl FnOnce(&mut Ui),
    ) -> Option<Response> {
        let mut action = None;
        let mut body_id = None;
        if !view.icon_only && !self.label.is_empty() {
            let mut row = SidebarMenuItem::new(self.label).height(26.0);
            row.expanded = self.expanded.as_deref().copied();
            row.action = self.action;
            let response = row.render(ui, view, true);
            body_id = Some(response.button.id.with("group-body"));
            if response.button.clicked()
                && let Some(expanded) = &mut self.expanded
            {
                **expanded = !**expanded;
            }
            action = response.action;
        }

        match (body_id, self.expanded.as_deref().copied()) {
            (Some(id), Some(open)) => {
                super::show_disclosure_body(ui, id, open, body);
            }
            (None, Some(false)) if !view.icon_only => {}
            _ => body(ui),
        }
        ui.add_space(8.0);
        action
    }
}

fn paint_label(
    ui: &Ui,
    rect: Rect,
    label: &str,
    style: TextStyle,
    color: Color32,
    align_right: bool,
) {
    if rect.width() <= 0.0 {
        return;
    }
    let galley =
        WidgetText::from(label).into_galley(ui, Some(TextWrapMode::Truncate), rect.width(), style);
    let x = if align_right {
        rect.right() - galley.size().x
    } else {
        rect.left()
    };
    ui.painter().galley_with_override_text_color(
        pos2(x, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
}

fn paint_focus(ui: &Ui, response: &Response, t: &ThemeTokens) {
    if response.enabled() && response.has_focus() {
        ui.painter().rect_stroke(
            response.rect.shrink(1.0),
            5,
            Stroke::new(2.0, t.sidebar_ring),
            StrokeKind::Inside,
        );
    }
}
