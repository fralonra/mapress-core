use mapress_core::primitives::Rect;

#[derive(Debug)]
pub struct RasterNode {
    pub bounds: Rect,
    pub data: Box<Vec<u8>>,
}
