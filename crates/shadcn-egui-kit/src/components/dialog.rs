use egui::{Context, Id, RichText, Ui};

use crate::Theme;

use super::{Button, Icon, appearance::surface};

/// Modal dialog with caller-owned open state.
pub struct Dialog<'a> {
    id: Id,
    title: &'a str,
    description: Option<&'a str>,
    trigger: Option<Id>,
}

impl<'a> Dialog<'a> {
    pub fn new(id: Id, title: &'a str) -> Self {
        Self {
            id,
            title,
            description: None,
            trigger: None,
        }
    }
    pub fn description(mut self, text: &'a str) -> Self {
        self.description = Some(text);
        self
    }
    /// Returns keyboard focus to this trigger when the dialog closes.
    pub fn return_focus_to(mut self, trigger: Id) -> Self {
        self.trigger = Some(trigger);
        self
    }
    pub fn show<R>(
        self,
        ctx: &Context,
        open: &mut bool,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        let state_id = self.id.with("open");
        let was_open = ctx.data_mut(|data| {
            let previous = data.get_temp::<bool>(state_id).unwrap_or(false);
            data.insert_temp(state_id, *open);
            previous
        });
        let restore_focus = || {
            if let Some(trigger) = self.trigger {
                ctx.memory_mut(|memory| memory.request_focus(trigger));
            }
        };
        if !*open {
            if was_open {
                restore_focus();
            }
            return None;
        }
        let theme = Theme::current(ctx);
        let t = theme.tokens(ctx);
        let modal = egui::Modal::new(self.id)
            .frame(surface(&theme, t.popover, t.border))
            .backdrop_color(t.foreground.gamma_multiply(0.28))
            .show(ctx, |ui| {
                ui.set_max_width((ui.ctx().content_rect().width() - 48.0).clamp(100.0, 430.0));
                ui.visuals_mut().override_text_color = Some(t.popover_foreground);
                ui.horizontal(|ui| {
                    ui.heading(self.title);
                    let close = ui.add(Button::icon("Close dialog", Icon::X));
                    if !was_open {
                        close.request_focus();
                    }
                    if close.clicked() {
                        ui.close();
                    }
                });
                if let Some(description) = self.description {
                    ui.label(RichText::new(description).color(t.muted_foreground));
                }
                egui::ScrollArea::vertical()
                    .max_height((ui.ctx().content_rect().height() - 120.0).max(60.0))
                    .show(ui, body)
                    .inner
            });
        ctx.accesskit_node_builder(modal.response.id, |node| {
            node.set_role(egui::accesskit::Role::Dialog);
            node.set_label(self.title);
            node.set_modal();
        });
        if modal.should_close() {
            *open = false;
            // The modal layer owns focus until egui finishes this pass.
            ctx.request_repaint();
        }
        Some(modal.inner)
    }
}
