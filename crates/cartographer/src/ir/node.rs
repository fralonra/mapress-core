use crate::ir::{BlockNode, LabelNode, LineNode, PointNode, RasterNode};

pub type NodeId = u64;

#[derive(Debug)]
pub enum RenderNode {
    Point(PointNode),
    Line(LineNode),
    Block(BlockNode),
    Label(LabelNode),
    Raster(RasterNode),
}
