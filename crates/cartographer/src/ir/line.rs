use mapress_core::{
    primitives::Line,
    styles::{
        fill::Fill,
        line::{LineCap, LineJoin},
    },
};

#[derive(Debug)]
pub struct LineNode {
    pub path: Line,
    pub style: LineStyle,
}

#[derive(Debug)]
pub struct LineStyle {
    pub dash_array: Vec<f64>,
    pub dash_offset: f64,
    pub fill: Fill,
    pub line_cap: LineCap,
    pub line_join: LineJoin,
    pub width: f64,
}
