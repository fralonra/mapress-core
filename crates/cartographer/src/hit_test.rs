use geo::Geometry;
use mapress_core::{primitives::Rect, vector::mark::MarkId};

pub struct HitTestResult {
    pub mark: MarkId,
    pub bounds: Rect,
}

pub struct HitTestShape {
    pub id: MarkId,
    pub bounds: Rect,
    pub extra_geo: Option<Geometry>,
    pub label_bounds: Option<Rect>,
}
