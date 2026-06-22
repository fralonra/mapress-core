use defaulted::Defaulted;

#[derive(Debug, Clone, Default, Defaulted)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct LineConfig {
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "Defaulted::is_defaulted")
    )]
    pub layer: i64,
}
