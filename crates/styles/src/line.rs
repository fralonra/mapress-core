use defaulted::Defaulted;

#[derive(Debug, Clone, Copy, Default, Defaulted, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum LineCap {
    #[default]
    #[defaulted(default)]
    Butt,
    Round,
    Square,
}

#[derive(Debug, Clone, Copy, Default, Defaulted, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum LineJoin {
    Bevel,
    Miter(f64),
    #[default]
    #[defaulted(default)]
    Round,
}
