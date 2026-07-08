use mapress_core::primitives::Rect;

use crate::ir::RenderNode;

pub trait BackendTrait {
    // fn bounding_box(&self, node: &RenderNode) -> Rect;

    fn render(&self, node: &RenderNode) -> Option<Rect>;

    fn snapshot(&self, bounds: Option<Rect>) -> Option<Vec<u8>> {
        None
    }
}
