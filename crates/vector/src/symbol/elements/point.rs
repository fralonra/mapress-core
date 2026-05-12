use defaulted::Defaulted;
use mapress_styles::pattern::Pattern;

#[derive(Debug, Clone, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct PointElement {
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub pattern: Pattern,
}
