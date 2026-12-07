use defaulted::Defaulted;
use mapress_primitives::Point;

use crate::color::Color;

#[derive(Debug, Clone, Copy, Default, Defaulted, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum PatternExtendRule {
    #[default]
    #[defaulted(default)]
    Repeat,
    Static,
}

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum Pattern {
    // Shape, todo
    Circle {
        radius: f64,
        color: Color,
    },
    Svg {
        source: String,
        pivot: Point,
        width: f64,
        height: f64,
    },
}

impl Default for Pattern {
    fn default() -> Self {
        Pattern::Circle {
            radius: 1.0,
            color: Color::default(),
        }
    }
}

impl Defaulted for Pattern {
    fn is_defaulted(&self) -> bool {
        matches!(self, Pattern::Circle { radius, color } if *radius == 1.0 && color.is_defaulted())
    }
}
