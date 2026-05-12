use mapress_core::{
    primitives::Polygon,
    styles::{fill::Fill, pattern::PatternExtendRule},
};

#[derive(Debug)]
pub struct BlockNode {
    pub shape: Polygon,
    pub style: BlockStyle,
}

#[derive(Debug)]
pub struct BlockStyle {
    pub extend_rule: PatternExtendRule,
    pub fill: Fill,
}
