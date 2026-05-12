use defaulted::Defaulted;
use mapress_primitives::Point;

#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct LabelConfig {
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub letter_spacing: f64,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub offset: Option<Point>,
}
