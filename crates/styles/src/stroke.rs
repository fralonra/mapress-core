use defaulted::Defaulted;

use crate::color::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum Stroke {
    Color(Color),
}

impl Default for Stroke {
    fn default() -> Self {
        Stroke::Color(Color::default())
    }
}

impl Defaulted for Stroke {
    fn is_defaulted(&self) -> bool {
        matches!(self, Stroke::Color(color) if color.is_defaulted())
    }
}
