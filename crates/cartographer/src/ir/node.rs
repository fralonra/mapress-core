use crate::ir::{BlockNode, LabelNode, LineNode, PointNode, RasterNode};

pub type NodeId = u64;

#[derive(Debug)]
pub enum RenderNode {
    Point((f64, PointNode)),
    Line((f64, LineNode)),
    Block((f64, BlockNode)),
    Label((f64, LabelNode)),
    Raster((f64, RasterNode)),
}
