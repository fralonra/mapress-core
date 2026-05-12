use defaulted::Defaulted;

const DEFAULT_FONT_FAMILY: &'static str = "Serif";
const DEFAULT_FONT_SIZE: f64 = 16.0;

#[derive(Debug, Clone, Copy, Default, Defaulted)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum FontSlant {
    Italic,
    #[default]
    #[defaulted(default)]
    Normal,
    Oblique,
}

#[derive(Debug, Clone, Copy, Default, Defaulted)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum FontWeight {
    Bold,
    #[default]
    #[defaulted(default)]
    Normal,
    Thin,
}

#[derive(Debug, Clone, Defaulted)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct FontStyle {
    #[serde(skip_serializing_if = "is_default_font_family")]
    pub family: String,
    #[serde(skip_serializing_if = "is_default_font_size")]
    pub size: f64,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub slant: FontSlant,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub weight: FontWeight,
}

impl Default for FontStyle {
    fn default() -> Self {
        FontStyle {
            family: default_font_family(),
            size: default_font_size(),
            slant: FontSlant::default(),
            weight: FontWeight::default(),
        }
    }
}

fn default_font_family() -> String {
    DEFAULT_FONT_FAMILY.to_owned()
}

fn default_font_size() -> f64 {
    DEFAULT_FONT_SIZE
}

fn is_default_font_family(v: &str) -> bool {
    v == DEFAULT_FONT_FAMILY
}

fn is_default_font_size(v: &f64) -> bool {
    *v == DEFAULT_FONT_SIZE
}
