use mapress_styles::{fill::Fill, pattern::PatternExtendRule};

use crate::symbol::elements::LineElement;

#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct BlockElement {
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub extend_rule: PatternExtendRule,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub fill: Option<Fill>,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub stroke: Vec<LineElement>,
}
