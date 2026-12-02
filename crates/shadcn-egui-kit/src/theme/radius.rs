/// Named corner-radius presets from the shadcn configurator.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum RadiusPreset {
    #[default]
    Default,
    None,
    Small,
    Medium,
    Large,
}

impl RadiusPreset {
    pub const ALL: [Self; 5] = [
        Self::Default,
        Self::None,
        Self::Small,
        Self::Medium,
        Self::Large,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::None => "None",
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    /// The base radius in logical points, rounded to whole points.
    pub const fn points(self) -> u8 {
        match self {
            Self::None => 0,
            Self::Small => 7,
            Self::Default | Self::Medium => 10,
            Self::Large => 14,
        }
    }
}
