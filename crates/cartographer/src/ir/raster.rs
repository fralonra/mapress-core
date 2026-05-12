use mapress_core::primitives::Rect;

#[derive(Debug)]
pub struct RasterNode {
    pub rect: Rect,
    pub data: Vec<u8>,
}
