use defaulted::Defaulted;

#[derive(Debug, Clone, Default, Defaulted)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct TextDecoration {
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub line_through: bool,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub overline: bool,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub underline: bool,
}
