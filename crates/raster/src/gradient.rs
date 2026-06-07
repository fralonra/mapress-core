use mapress_styles::color::Color;

#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum GradientFormula {
    #[default]
    Linear,
}

#[derive(Debug, Clone, Default, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct Gradient {
    pub max: f64,
    pub min: f64,

    pub from: Color,
    pub to: Color,

    pub formula: GradientFormula,
}

impl Gradient {
    pub fn evaluate(&self, value: f64) -> Option<Color> {
        assert!(self.max > self.min);

        match self.formula {
            GradientFormula::Linear => Some(lerp_color(
                self.from,
                self.to,
                (value.clamp(self.min, self.max) - self.min) / (self.max - self.min),
            )),
        }
    }
}

fn lerp_color(from: Color, to: Color, t: f64) -> Color {
    let t = t.clamp(0.0, 1.0);

    let r = (from.r as f64 * (1.0 - t) + to.r as f64 * t).round() as u8;
    let g = (from.g as f64 * (1.0 - t) + to.g as f64 * t).round() as u8;
    let b = (from.b as f64 * (1.0 - t) + to.b as f64 * t).round() as u8;
    let a = (from.a as f64 * (1.0 - t) + to.a as f64 * t).round() as u8;

    Color::new(r, g, b, a)
}
