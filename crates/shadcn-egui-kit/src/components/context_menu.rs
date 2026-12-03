use egui::{Key, Modifiers, PointerButton, Popup, RectAlign, Response, Sense, Stroke, StrokeKind};

use crate::Theme;

use super::{MenuEntry, dropdown_menu::show_menu, popover::popup_surface};

/// Action menu attached to a widget or a region. It opens with right click or Shift+F10.
pub struct ContextMenu<'a> {
    target: &'a Response,
    width: f32,
}

impl<'a> ContextMenu<'a> {
    /// Use a focusable target, such as a button or a table body row from `Table::show_with_rows`,
    /// to make the keyboard shortcut available.
    pub fn new(target: &'a Response) -> Self {
        Self {
            target,
            width: 184.0,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(80.0);
        self
    }

    /// Returns the chosen item. Escape or activation restores focus to the target.
    pub fn show<T: Clone>(self, entries: &[MenuEntry<'_, T>]) -> Option<T> {
        let target = self.target.interact(Sense::click());
        let ctx = &target.ctx;
        let id = target.id.with("context-menu");
        let pointer_id = id.with("pointer-anchor");
        let was_open = Popup::is_id_open(ctx, id);
        let by_pointer = target.enabled()
            && (target.secondary_clicked()
                || (target.container_contains_pointer()
                    && ctx.input(|i| i.pointer.button_clicked(PointerButton::Secondary))));
        let by_keyboard = target.enabled()
            && !by_pointer
            && target.has_focus()
            && ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::F10));
        let opening = by_pointer || by_keyboard;
        if opening {
            ctx.data_mut(|data| data.insert_temp(pointer_id, by_pointer));
        }
        let at_pointer = ctx.data(|data| data.get_temp::<bool>(pointer_id).unwrap_or(false));
        let mut popup = Popup::from_response(&target)
            .id(id)
            .align(RectAlign::BOTTOM_START)
            .gap(if at_pointer { 0.0 } else { 4.0 })
            .open_memory(opening.then_some(true.into()));
        if at_pointer {
            popup = popup.at_pointer_fixed();
        }
        let layer = popup_surface(&target, popup, self.width, 4.0, was_open || opening);
        let chosen = show_menu(&target, layer, entries, opening);
        if !self.target.sense.senses_click() && target.has_focus() && target.enabled() {
            let theme = Theme::current(ctx);
            let ring = theme.tokens(ctx).ring;
            ctx.layer_painter(target.layer_id)
                .with_clip_rect(target.interact_rect)
                .rect_stroke(
                    target.rect,
                    theme.radius(),
                    Stroke::new(1.5, ring),
                    StrokeKind::Inside,
                );
        }
        chosen
    }
}
