use mapress_primitives::{Line, Point};
use mapress_styles::label::{LabelAlign, LabelStyle};

use crate::mark::configs::LabelConfig;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum LabelPosition {
    Align(LabelAlign),
    Static(Point),
    Follow(Line),
}

impl Default for LabelPosition {
    fn default() -> Self {
        LabelPosition::Align(LabelAlign::Bottom)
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
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Label {
    pub text: String,
    pub position: LabelPosition,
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
