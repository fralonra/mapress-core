use mapress_styles::pattern::Pattern;

#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct PointElement {
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = " defaulted::Defaulted::is_defaulted")
    )]
    pub pattern: Pattern,
}
