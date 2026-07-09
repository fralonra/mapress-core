use defaulted::Defaulted;
use mapress_primitives::Point;
use mapress_styles::color::Color;

#[derive(Debug, Clone, Default, Defaulted)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct BlockConfig {
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "Defaulted::is_defaulted")
    )]
    pub custom_fill_color: Option<Color>,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "Defaulted::is_defaulted")
    )]
    pub custom_pattern_spawn_points: Vec<Point>,
}
