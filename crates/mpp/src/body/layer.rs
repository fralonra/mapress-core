use binrw::{NullString, binrw};
use indexmap::IndexMap;
use mapress_core::layer::{self, LayerId};
use pco::{
    ChunkConfig,
    standalone::{simple_compress, simple_decompress},
};

use crate::{
    Error,
    bin_types::{BinOption, BinUuid},
    body::mark::Mark,
};

#[binrw]
#[brw(little)]
enum LayerData {
    #[brw(magic = 0u8)]
    Vector(LayerVector),
    #[brw(magic = 1u8)]
    Raster(LayerRaster),
}

impl TryFrom<&layer::LayerData> for LayerData {
    type Error = Error;

    fn try_from(value: &layer::LayerData) -> Result<Self, Self::Error> {
        Ok(match value {
            layer::LayerData::Vector(vector_layer) => {
                LayerData::Vector(LayerVector::try_from(vector_layer)?)
            }
            layer::LayerData::Raster(raster_layer) => {
                LayerData::Raster(LayerRaster::try_from(raster_layer)?)
            }
        })
    }
}

impl TryInto<layer::LayerData> for LayerData {
    type Error = Error;

    fn try_into(self) -> Result<layer::LayerData, Self::Error> {
        let data = match self {
            LayerData::Vector(layer_vector) => layer::LayerData::Vector(layer_vector.into()),
            LayerData::Raster(layer_raster) => layer::LayerData::Raster(layer_raster.try_into()?),
        };

        Ok(data)
    }
}

#[binrw]
#[brw(little)]
pub(super) struct Layer {
    pub id: LayerId,
    name: NullString,

    visible: u8,
    opacity: f64,

    data: LayerData,
}

impl TryFrom<&layer::Layer> for Layer {
    type Error = Error;

    fn try_from(value: &layer::Layer) -> Result<Self, Self::Error> {
        Ok(Layer {
            id: value.id,
            name: NullString::from(value.name.as_str()),
            visible: if value.visible { 1 } else { 0 },
            opacity: value.opacity,
            data: LayerData::try_from(&value.data)?,
        })
    }
}

#[cfg(feature = "heap_alloc")]
impl TryFrom<&std::sync::Arc<parking_lot::RwLock<layer::Layer>>> for Layer {
    type Error = Error;

    fn try_from(
        value: &std::sync::Arc<parking_lot::RwLock<layer::Layer>>,
    ) -> Result<Self, Self::Error> {
        Layer::try_from(&*value.read())
    }
}

impl TryInto<layer::Layer> for Layer {
    type Error = Error;

    fn try_into(self) -> Result<layer::Layer, Self::Error> {
        Ok(layer::Layer {
            id: self.id,
            name: self.name.to_string(),
            visible: self.visible > 0,
            opacity: self.opacity,
            data: self.data.try_into()?,
        })
    }
}

#[cfg(feature = "heap_alloc")]
impl TryInto<std::sync::Arc<parking_lot::RwLock<layer::Layer>>> for Layer {
    type Error = Error;

    fn try_into(self) -> Result<std::sync::Arc<parking_lot::RwLock<layer::Layer>>, Self::Error> {
        Ok(std::sync::Arc::new(parking_lot::RwLock::new(
            self.try_into()?,
        )))
    }
}

#[binrw]
#[brw(little)]
struct LayerRaster {
    palette: BinOption<BinUuid>,
    len: u64,
    #[br(count = len)]
    data: Vec<u8>,
}

impl TryFrom<&layer::RasterLayer> for LayerRaster {
    type Error = Error;

    fn try_from(value: &layer::RasterLayer) -> Result<Self, Self::Error> {
        let data: Vec<u8> = simple_compress(&value.data, &ChunkConfig::default())?;

        Ok(LayerRaster {
            palette: BinOption::from(value.palette.map(|palette| BinUuid::from(palette))),
            len: data.len() as u64,
            data,
        })
    }
}

impl TryInto<layer::RasterLayer> for LayerRaster {
    type Error = Error;

    fn try_into(self) -> Result<layer::RasterLayer, Self::Error> {
        let data = simple_decompress(&self.data)?;

        Ok(layer::RasterLayer {
            palette: self.palette.map(|palette| palette.into()),
            data,
        })
    }
}

#[binrw]
#[brw(little)]
struct LayerVector {
    mark_count: u32,
    #[br(count = mark_count)]
    marks: Vec<Mark>,
}

impl TryFrom<&layer::VectorLayer> for LayerVector {
    type Error = Error;

    fn try_from(value: &layer::VectorLayer) -> Result<Self, Self::Error> {
        let Ok(mark_count) = u32::try_from(value.marks.len()) else {
            return Err(Error::MaxMarkLimitReached);
        };

        Ok(LayerVector {
            mark_count,
            marks: value
                .marks
                .values()
                .map(|mark| Mark::from(mark))
                .collect::<Vec<Mark>>(),
        })
    }
}

impl Into<layer::VectorLayer> for LayerVector {
    fn into(self) -> layer::VectorLayer {
        layer::VectorLayer {
            marks: IndexMap::from_iter(self.marks.into_iter().map(|mark| (mark.id, mark.into()))),
        }
    }
}
