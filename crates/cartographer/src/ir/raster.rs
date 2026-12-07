use std::sync::Arc;

use mapress_core::primitives::Rect;

#[derive(Debug)]
pub struct RasterNode {
    pub bounds: Rect,
    pub data: Arc<Vec<u8>>,
}
