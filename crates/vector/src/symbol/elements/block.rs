use defaulted::Defaulted;
use mapress_styles::{fill::Fill, pattern::PatternExtendRule};

use crate::symbol::elements::LineElement;

#[derive(Debug, Clone, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct BlockElement {
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub extend_rule: PatternExtendRule,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub fill: Option<Fill>,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub stroke: Vec<LineElement>,
}
