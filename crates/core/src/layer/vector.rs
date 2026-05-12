use indexmap::IndexMap;
use mapress_vector::mark::{Mark, MarkId};

#[derive(Debug, Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct VectorLayer {
    pub marks: IndexMap<MarkId, Mark>,
}
