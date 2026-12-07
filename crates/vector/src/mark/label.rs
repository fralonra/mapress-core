use defaulted::Defaulted;
use mapress_primitives::{Line, Point};
use mapress_styles::label::LabelStyle;

use crate::mark::configs::LabelConfig;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum LabelAlign {
    Center,
    Left(f64),
    Top(f64),
    Right(f64),
    Bottom(f64),
}

#[derive(Debug, Clone, Copy, Default, Defaulted, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum LabelOrientation {
    #[default]
    #[defaulted(default)]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum LabelPosition {
    Align(LabelAlign),
    Follow((Line, bool)),
    Static(Point),
}

impl Default for LabelPosition {
    fn default() -> Self {
        LabelPosition::Align(LabelAlign::Bottom(0.0))
    }
}

// #[derive(Debug, Clone, Default)]
// #[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
// pub enum LabelTransformScope {
//     #[default]
//     AsWhole,
//     ByChar,
// }

#[derive(Debug, Clone, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct Label {
    pub text: String,
    pub position: LabelPosition,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub orientation: LabelOrientation,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub style: Option<LabelStyle>,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub config: Option<LabelConfig>,
    // #[serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")]
    // pub filter: Option<Filter>,
    // #[serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")]
    // pub transform: Option<(LabelTransformScope, Transform)>,
}
