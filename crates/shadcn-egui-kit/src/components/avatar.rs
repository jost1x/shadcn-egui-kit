use egui::epaint::RectShape;
use egui::load::{SizeHint, TexturePoll};
use egui::{
    Color32, ImageSource, Rect, Response, Role, Sense, Stroke, TextureOptions, Ui, Widget,
    WidgetInfo, pos2, vec2,
};

use crate::{Theme, theme::typography::medium_font};

/// Avatar diameter in logical points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AvatarSize {
    Small,
    #[default]
    Default,
    Large,
}

impl AvatarSize {
    fn diameter(self) -> u8 {
        match self {
            Self::Small => 24,
            Self::Default => 32,
            Self::Large => 40,
        }
    }
}

/// Circular profile image with a text fallback when the image is unavailable.
pub struct Avatar<'a> {
    fallback: &'a str,
    alt: Option<&'a str>,
    image: Option<ImageSource<'a>>,
    size: AvatarSize,
    badge: Option<(Color32, &'a str)>,
}

impl<'a> Avatar<'a> {
    pub fn new(fallback: &'a str) -> Self {
        Self {
            fallback,
            alt: None,
            image: None,
            size: AvatarSize::Default,
            badge: None,
        }
    }

    /// Use a texture or an image source supported by the app's egui loaders.
    pub fn image(mut self, source: impl Into<ImageSource<'a>>) -> Self {
        self.image = Some(source.into());
        self
    }

    /// Give the avatar a descriptive accessible name.
    pub fn alt(mut self, name: &'a str) -> Self {
        self.alt = Some(name);
        self
    }

    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Add a status dot at the lower right with an accessible status label.
    pub fn badge(mut self, color: Color32, label: &'a str) -> Self {
        self.badge = Some((color, label));
        self
    }
}

impl Widget for Avatar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let size = self.size.diameter();
        let diameter = f32::from(size);
        let (rect, response) = ui.allocate_exact_size(vec2(diameter, diameter), Sense::hover());
        response.widget_info(|| {
            let name = self.alt.unwrap_or(self.fallback);
            let label = match self.badge {
                Some((_, status)) => format!("{name}, {status}"),
                None => name.to_owned(),
            };
            WidgetInfo::labeled(Role::Image, response.enabled(), label)
        });

        if !ui.is_rect_visible(rect) {
            return response;
        }

        let theme = Theme::current(ui.ctx());
        let tokens = theme.tokens(ui.ctx());
        let radius = size / 2;
        ui.painter().rect_filled(rect, radius, tokens.muted);
        let size_hint = SizeHint::Width((diameter * ui.ctx().pixels_per_point()).ceil() as u32);
        let texture = self.image.and_then(|source| {
            match source.load(ui.ctx(), TextureOptions::LINEAR, size_hint) {
                Ok(TexturePoll::Ready { texture }) if texture.size.min_elem() > 0.0 => {
                    Some(texture)
                }
                _ => None,
            }
        });

        if let Some(texture) = texture {
            // Crop to the middle square before applying the circular mask.
            let side = texture.size.min_elem();
            let uv_size = vec2(side / texture.size.x, side / texture.size.y);
            let uv = Rect::from_center_size(pos2(0.5, 0.5), uv_size);
            ui.painter()
                .add(RectShape::filled(rect, radius, Color32::WHITE).with_texture(texture.id, uv));
        } else {
            let font = medium_font(
                ui,
                match self.size {
                    AvatarSize::Small => 10.0,
                    AvatarSize::Default => 14.0,
                    AvatarSize::Large => 16.0,
                },
            );
            let galley = ui.painter().layout(
                self.fallback.to_owned(),
                font,
                tokens.muted_foreground,
                diameter - 6.0,
            );
            ui.painter().with_clip_rect(rect.shrink(3.0)).galley(
                rect.center() - galley.size() / 2.0,
                galley,
                tokens.muted_foreground,
            );
        }

        if let Some((color, _)) = self.badge {
            let dot_radius = diameter / 8.0;
            let center = rect.right_bottom() - vec2(dot_radius, dot_radius);
            ui.painter()
                .circle(center, dot_radius, color, Stroke::new(2.0, tokens.card));
        }

        response
    }
}
