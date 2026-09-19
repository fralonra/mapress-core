use defaulted::Defaulted;

use crate::{color::Color, font::FontStyle, text::TextDecoration};

const DEFAULT_FILL: Color = Color {
    r: 0,
    g: 0,
    b: 0,
    a: 255,
};

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum LabelAlign {
    Center,
    Left(f64),
    Top(f64),
    Right(f64),
    Bottom(f64),
}

#[derive(Debug, Clone, Defaulted, PartialEq)]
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
        serde(skip_serializing_if = "is_default_fill", default = "default_fill")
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

impl Default for LabelStyle {
    fn default() -> Self {
        LabelStyle {
            decoration: TextDecoration::default(),
            fill: default_fill(),
            font: FontStyle::default(),
            letter_spacing: 0.0,
            stroke: None,
            stroke_width: 0.0,
        }
    }
}

fn default_fill() -> Color {
    DEFAULT_FILL
}

fn is_default_fill(v: &Color) -> bool {
    v.r == DEFAULT_FILL.r && v.g == DEFAULT_FILL.g && v.b == DEFAULT_FILL.b && v.a == DEFAULT_FILL.a
}
