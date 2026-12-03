use egui::{
    Color32, Frame, InnerResponse, Key, Popup, PopupCloseBehavior, RectAlign, Response, Shadow,
    Stroke, Ui,
};

use crate::Theme;

/// An interactive panel attached to a clickable widget.
pub struct Popover<'a> {
    anchor: &'a Response,
    align: RectAlign,
    width: f32,
}

impl<'a> Popover<'a> {
    pub fn new(anchor: &'a Response) -> Self {
        Self {
            anchor,
            align: RectAlign::BOTTOM_START,
            width: 240.0,
        }
    }

    pub fn align(mut self, align: RectAlign) -> Self {
        self.align = align;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(48.0);
        self
    }

    /// Toggle from the anchor and dismiss on Escape, outside click or `ui.close()`.
    pub fn show<R>(self, body: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
        let layer = anchored(self.anchor, "popover", self.align, self.width, 12.0);
        let result = layer.popup.show(|ui| {
            ui.multiply_opacity(layer.opacity);
            ui.set_width((layer.width - 26.0).max(1.0));
            body(ui)
        });
        let dismissed_from_inside = result.as_ref().is_some_and(|result| {
            result.response.should_close()
                && (result.response.container_contains_pointer()
                    || self.anchor.ctx.input(|input| {
                        input.key_pressed(Key::Enter) || input.key_pressed(Key::Space)
                    }))
        });
        finish_popup(
            self.anchor,
            layer.id,
            result.is_some(),
            dismissed_from_inside,
        );
        result
    }
}

pub(super) struct Anchored<'a> {
    pub(super) popup: Popup<'a>,
    pub(super) id: egui::Id,
    pub(super) was_open: bool,
    pub(super) width: f32,
    pub(super) opacity: f32,
}

pub(super) fn anchored<'a>(
    anchor: &'a Response,
    salt: &'static str,
    align: RectAlign,
    width: f32,
    padding: f32,
) -> Anchored<'a> {
    let id = anchor.id.with(salt);
    let open = Popup::is_id_open(&anchor.ctx, id) != anchor.clicked();
    popup_surface(
        anchor,
        Popup::from_toggle_button_response(anchor)
            .id(id)
            .align(align)
            .gap(4.0),
        width,
        padding,
        open,
    )
}

pub(super) fn popup_surface<'a>(
    anchor: &'a Response,
    popup: Popup<'a>,
    width: f32,
    padding: f32,
    open: bool,
) -> Anchored<'a> {
    let id = popup.get_id();
    let ctx = &anchor.ctx;
    let was_open = Popup::is_id_open(ctx, id);
    if !anchor.enabled() {
        Popup::close_id(ctx, id);
    }
    let opacity = ctx.animate_bool_with_time(id.with("fade"), anchor.enabled() && open, 0.14);
    let width = width.min(ctx.content_rect().width().max(32.0));
    let theme = Theme::current(ctx);
    let t = theme.tokens(ctx);
    let frame = Frame::NONE
        .fill(t.popover)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(theme.radius())
        .inner_margin(padding)
        .shadow(Shadow {
            offset: [0, 2],
            blur: 6,
            spread: 0,
            color: Color32::from_black_alpha(37),
        })
        .multiply_with_opacity(opacity);
    let foreground = t.popover_foreground;
    let popup = popup
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .width(width)
        .frame(frame)
        .style(move |style: &mut egui::Style| {
            style.visuals.override_text_color = Some(foreground);
        });
    Anchored {
        popup,
        id,
        was_open,
        width,
        opacity,
    }
}

pub(super) fn finish_popup(anchor: &Response, id: egui::Id, shown: bool, picked: bool) {
    let open = Popup::is_id_open(&anchor.ctx, id);
    anchor
        .ctx
        .accesskit_node_builder(anchor.id, |node| node.set_expanded(open));
    if shown && !open && (picked || anchor.ctx.input(|i| i.key_pressed(Key::Escape))) {
        anchor.request_focus();
    }
}
