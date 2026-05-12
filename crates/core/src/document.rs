use indexmap::IndexMap;

use crate::layer::{Layer, LayerId};

#[derive(Clone, Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Document {
    pub name: String,
    pub size: (u16, u16),
    pub layers: IndexMap<LayerId, Layer>,
}
