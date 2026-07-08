use mapress_core::{primitives::Rect, vector::mark::MarkId};

pub struct HitTestResult {
    pub mark: MarkId,
    pub bounds: Rect,
}
