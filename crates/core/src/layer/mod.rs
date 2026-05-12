mod raster;
mod vector;

use crate::layer::{raster::RasterLayer, vector::VectorLayer};

pub type LayerId = u64;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Layer {
    pub id: LayerId,
    pub name: String,

    pub visible: bool,
    pub locked: bool,
    pub opacity: f64,

    pub data: LayerData,
}

impl Layer {
    pub fn new_raster(id: LayerId, width: u16, height: u16) -> Self {
        Layer {
            id,
            name: "".to_string(),
            visible: true,
            locked: false,
            opacity: 1.0,
            data: LayerData::Raster(RasterLayer::new(width, height)),
        }
    }

    pub fn new_vector(id: LayerId) -> Self {
        Layer {
            id,
            name: "".to_string(),
            visible: true,
            locked: false,
            opacity: 1.0,
            data: LayerData::Vector(VectorLayer::default()),
        }
    }

    pub fn is_raster(&self) -> bool {
        matches!(self.data, LayerData::Raster(_))
    }

    pub fn is_vector(&self) -> bool {
        matches!(self.data, LayerData::Vector(_))
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum LayerData {
    Vector(VectorLayer),
    Raster(RasterLayer),
}
