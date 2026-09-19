use defaulted::Defaulted;

use crate::{color::Color, pattern::Pattern};

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum Fill {
    Color(Color),
    // CustomColor, todo
    // Gradient, todo
    Pattern(Pattern),
}

impl Default for Fill {
    fn default() -> Self {
        Fill::Color(Color::default())
    }
}

impl Defaulted for Fill {
    fn is_defaulted(&self) -> bool {
        matches!(self, Fill::Color(color) if color.is_defaulted())
    }
}
