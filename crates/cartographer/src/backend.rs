use mapress_core::primitives::Rect;

use crate::ir::RenderNode;

pub trait BackendTrait {
    fn clear(&self);

    fn render(&self, node: &RenderNode) -> Option<Rect>;

    fn resize(&self, width: i32, height: i32);

    fn scale(&self, scale: f64);

    fn set_pivot(&self, x: f64, y: f64);

    fn snapshot(&self, _bounds: Option<Rect>) -> Option<Vec<u8>> {
        None
    }

    fn translate(&self, x: f64, y: f64);
}
