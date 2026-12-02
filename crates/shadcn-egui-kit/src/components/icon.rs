use egui::{Color32, Pos2, Stroke, Ui, vec2};

/// Icons from Lucide. See assets/Lucide-LICENSE.txt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Check,
    X,
    ChevronDown,
    CircleAlert,
    CircleCheck,
}

impl Icon {
    pub(super) fn paint(self, ui: &Ui, center: Pos2, color: Color32) {
        let stroke = Stroke::new(1.5, color);
        let point = |x, y| center + vec2(x, y);
        let line = |a, b| {
            ui.painter().line_segment([a, b], stroke);
        };
        match self {
            Self::Check => {
                line(point(-4.5, 0.0), point(-1.5, 3.0));
                line(point(-1.5, 3.0), point(5.0, -3.5));
            }
            Self::X => {
                line(point(-4.0, -4.0), point(4.0, 4.0));
                line(point(-4.0, 4.0), point(4.0, -4.0));
            }
            Self::ChevronDown => {
                line(point(-4.0, -2.0), point(0.0, 2.0));
                line(point(0.0, 2.0), point(4.0, -2.0));
            }
            Self::CircleAlert => {
                ui.painter().circle_stroke(center, 6.5, stroke);
                line(point(0.0, -3.5), point(0.0, 0.5));
                ui.painter().circle_filled(point(0.0, 3.5), 0.9, color);
            }
            Self::CircleCheck => {
                ui.painter().circle_stroke(center, 6.5, stroke);
                line(point(-3.25, 0.0), point(-1.0, 2.25));
                line(point(-1.0, 2.25), point(3.5, -2.5));
            }
        }
    }
}
