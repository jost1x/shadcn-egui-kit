use egui::{Color32, Pos2, Stroke, Ui, vec2};

/// Icons from Lucide. See assets/Lucide-LICENSE.txt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Check,
    X,
    ChevronDown,
    CircleAlert,
    CircleCheck,
    ChevronLeft,
    ChevronRight,
    PanelLeft,
    Home,
    Inbox,
    Folder,
    Settings,
    Plus,
    Ellipsis,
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
            Self::ChevronLeft | Self::ChevronRight => {
                let dir = if self == Self::ChevronRight {
                    1.0
                } else {
                    -1.0
                };
                line(point(-2.0 * dir, -4.0), point(2.0 * dir, 0.0));
                line(point(2.0 * dir, 0.0), point(-2.0 * dir, 4.0));
            }
            Self::PanelLeft => {
                ui.painter().rect_stroke(
                    egui::Rect::from_min_max(point(-7.0, -5.5), point(7.0, 5.5)),
                    2,
                    stroke,
                    egui::StrokeKind::Inside,
                );
                line(point(-2.0, -5.0), point(-2.0, 5.0));
            }
            Self::Home => {
                ui.painter().line(
                    vec![
                        point(-6.0, -1.0),
                        point(0.0, -6.0),
                        point(6.0, -1.0),
                        point(5.0, -1.0),
                        point(5.0, 5.5),
                        point(-5.0, 5.5),
                        point(-5.0, -1.0),
                    ],
                    stroke,
                );
            }
            Self::Inbox => {
                ui.painter().line(
                    vec![
                        point(-7.0, 1.0),
                        point(-4.5, -5.0),
                        point(4.5, -5.0),
                        point(7.0, 1.0),
                        point(7.0, 5.0),
                        point(-7.0, 5.0),
                        point(-7.0, 1.0),
                        point(-3.0, 1.0),
                        point(-1.5, 3.0),
                        point(1.5, 3.0),
                        point(3.0, 1.0),
                        point(7.0, 1.0),
                    ],
                    stroke,
                );
            }
            Self::Folder => {
                ui.painter().line(
                    vec![
                        point(-7.0, -5.0),
                        point(-2.0, -5.0),
                        point(0.0, -3.0),
                        point(7.0, -3.0),
                        point(7.0, 5.0),
                        point(-7.0, 5.0),
                        point(-7.0, -5.0),
                    ],
                    stroke,
                );
            }
            Self::Settings => {
                ui.painter().circle_stroke(center, 5.0, stroke);
                ui.painter().circle_stroke(center, 2.0, stroke);
                for step in 0..8 {
                    let dir = egui::Vec2::angled(step as f32 * std::f32::consts::FRAC_PI_4);
                    line(center + dir * 5.0, center + dir * 7.0);
                }
            }
            Self::Plus => {
                line(point(-5.0, 0.0), point(5.0, 0.0));
                line(point(0.0, -5.0), point(0.0, 5.0));
            }
            Self::Ellipsis => {
                for x in [-5.0, 0.0, 5.0] {
                    ui.painter().circle_filled(point(x, 0.0), 1.0, color);
                }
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
