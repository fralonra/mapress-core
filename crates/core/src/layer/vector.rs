use indexmap::IndexMap;
use mapress_vector::mark::{Mark, MarkId};

#[cfg(not(feature = "heap_alloc"))]
type MarkItem = Mark;
#[cfg(feature = "heap_alloc")]
type MarkItem = std::sync::Arc<parking_lot::RwLock<Mark>>;

#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct VectorLayer {
    pub marks: IndexMap<MarkId, MarkItem>,
}
