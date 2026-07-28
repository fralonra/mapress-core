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
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub decoration: TextDecoration,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub fill: Color,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub font: FontStyle,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub letter_spacing: f64,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub stroke: Option<Color>,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub stroke_width: f64,
}
