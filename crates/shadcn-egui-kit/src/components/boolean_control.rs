use egui::{
    Color32, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, Widget, WidgetInfo, pos2, vec2,
};

use crate::Theme;

use super::{Icon, appearance::focus};

/// Toggle with a checkmark.
pub type Checkbox<'a> = BooleanControl<'a, false>;
/// Toggle with a sliding thumb.
pub type Switch<'a> = BooleanControl<'a, true>;

/// Shared implementation of the two boolean widgets.
pub struct BooleanControl<'a, const SWITCH: bool> {
    label: &'a str,
    value: &'a mut bool,
}

impl<'a, const SWITCH: bool> BooleanControl<'a, SWITCH> {
    pub fn new(label: &'a str, value: &'a mut bool) -> Self {
        Self { label, value }
    }
}

impl<const SWITCH: bool> Widget for BooleanControl<'_, SWITCH> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::current(ui.ctx());
        let t = theme.tokens(ui.ctx());
        let text = ui.painter().layout_no_wrap(
            self.label.to_owned(),
            FontId::proportional(14.0),
            t.foreground,
        );
        let width = if SWITCH { 34.0 } else { 16.0 };
        let (rect, mut r) =
            ui.allocate_exact_size(vec2(width + 8.0 + text.size().x, 32.0), Sense::click());
        if r.clicked() {
            *self.value = !*self.value;
            r.mark_changed();
        }
        let role = if SWITCH {
            egui::accesskit::Role::Switch
        } else {
            egui::accesskit::Role::CheckBox
        };
        r.widget_info(|| WidgetInfo::selected(role, r.enabled(), *self.value, self.label));
        ui.ctx().accesskit_node_builder(r.id, |node| {
            node.set_toggled(if *self.value {
                egui::accesskit::Toggled::True
            } else {
                egui::accesskit::Toggled::False
            });
        });
        let track = Rect::from_center_size(
            pos2(rect.left() + width / 2.0, rect.center().y),
            vec2(width, if SWITCH { 18.0 } else { 16.0 }),
        );
        let off_fill = if r.hovered() { t.accent } else { t.muted };
        let progress = if SWITCH {
            ui.ctx().animate_bool_with_time_and_easing(
                r.id.with("slide"),
                *self.value,
                0.18,
                egui::emath::easing::sin_in_out,
            )
        } else {
            f32::from(*self.value)
        };
        let fill = if SWITCH {
            Color32::from(egui::lerp(
                egui::Rgba::from(off_fill)..=egui::Rgba::from(t.primary),
                progress,
            ))
        } else if *self.value {
            t.primary
        } else {
            off_fill
        };
        ui.painter().rect(
            track,
            if SWITCH { 9 } else { 4 },
            fill,
            Stroke::new(1.0, t.input),
            StrokeKind::Inside,
        );
        if SWITCH {
            let thumb_x = egui::lerp((track.left() + 9.0)..=(track.right() - 9.0), progress);
            let thumb_fill = egui::lerp(
                egui::Rgba::from(t.muted_foreground)..=egui::Rgba::from(t.primary_foreground),
                progress,
            );
            ui.painter().circle_filled(
                pos2(thumb_x, track.center().y),
                6.0,
                Color32::from(thumb_fill),
            );
        } else if *self.value {
            Icon::Check.paint(ui, track.center(), t.primary_foreground);
        }
        ui.painter().galley(
            pos2(track.right() + 8.0, rect.center().y - text.size().y / 2.0),
            text,
            t.foreground,
        );
        focus(ui, &r, t, theme.radius());
        r
    }
}
