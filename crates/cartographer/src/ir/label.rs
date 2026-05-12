use mapress_core::{
    primitives::{Line, Point},
    styles::{font::FontStyle, label::LabelStyle},
};

#[derive(Debug, Clone)]
pub enum LabelRenderPosition {
    Static(Point),
    Follow(Line),
}

#[derive(Debug)]
pub struct LabelNode {
    pub text: String,
    pub position: LabelRenderPosition,

    pub font: FontStyle,
    pub style: LabelStyle,
}
