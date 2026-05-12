use defaulted::Defaulted;
use mapress_styles::{
    fill::Fill,
    line::{LineCap, LineJoin},
    stroke::Stroke,
};

use crate::symbol::elements::PointElement;

#[derive(Debug, Clone)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct LineElement {
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub dash_array: Vec<f64>,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub dash_offset: f64,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub fill: Option<Fill>,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub line_cap: LineCap,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub line_join: LineJoin,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub joint_style: Option<PointElement>,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub stroke: Option<Stroke>,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub stroke_width: f64,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub width: f64,
}

impl Default for LineElement {
    fn default() -> Self {
        LineElement {
            dash_array: vec![],
            dash_offset: 0.0,
            fill: Some(Fill::default()),
            line_cap: LineCap::default(),
            line_join: LineJoin::default(),
            joint_style: None,
            stroke: None,
            stroke_width: 0.0,
            width: 1.0,
        }
    }
}
