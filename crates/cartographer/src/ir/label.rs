use mapress_core::{
    primitives::{Line, Point},
    styles::label::LabelStyle,
};

#[derive(Debug, Clone)]
pub enum LabelRenderPosition {
    Follow {
        path: Line,
        offset: Point,
        rotate: bool,
    },
    Static(Point),
}

#[derive(Debug)]
pub struct LabelNode {
    pub text: String,
    pub position: LabelRenderPosition,
    pub style: LabelStyle,
}
