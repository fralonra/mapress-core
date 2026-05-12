use mapress_core::{primitives::Point, styles::pattern::Pattern};

#[derive(Debug)]
pub struct PointNode {
    pub position: Point,
    pub style: PointStyle,
}

#[derive(Debug)]
pub struct PointStyle {
    pub pattern: Pattern,
}
