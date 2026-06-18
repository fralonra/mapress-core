use indexmap::IndexMap;

use crate::layer::{Layer, LayerId};

#[cfg(not(feature = "heap_alloc"))]
type LayerCollection = IndexMap<LayerId, Layer>;
#[cfg(feature = "heap_alloc")]
type LayerCollection = IndexMap<LayerId, Box<Layer>>;

#[derive(Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Document {
    pub name: String,
    pub size: (u16, u16),
    pub layers: LayerCollection,
}
