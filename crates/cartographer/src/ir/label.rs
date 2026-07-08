use mapress_core::{
    primitives::{Line, Point},
    styles::label::{LabelAlign, LabelStyle},
    vector::mark::MarkId,
};

#[derive(Debug, Clone)]
pub enum LabelRenderPosition {
    Align(LabelAlign, MarkId),
    Follow(Line),
    Static(Point),
}

#[derive(Debug)]
pub struct LabelNode {
    pub text: String,
    pub position: LabelRenderPosition,
    pub style: LabelStyle,
}
