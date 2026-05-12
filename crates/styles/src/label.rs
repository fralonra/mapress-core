use defaulted::Defaulted;

use crate::{color::Color, font::FontStyle, text::TextDecoration};

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum LabelAlign {
    Left,
    Top,
    Right,
    Bottom,
}

#[derive(Debug, Clone, Default, Defaulted)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct LabelStyle {
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub decoration: TextDecoration,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub fill: Color,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub font: FontStyle,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub stroke: Option<Color>,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub stroke_width: f64,
}
