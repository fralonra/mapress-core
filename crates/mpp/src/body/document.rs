use binrw::{NullString, binrw};
use indexmap::IndexMap;
use mapress_core::document;

use crate::{Error, body::layer::Layer};

#[binrw]
#[brw(little)]
pub(super) struct Document {
    name: NullString,
    size: (u16, u16),

    layer_count: u32,
    #[br(count = layer_count)]
    layers: Vec<Layer>,
}

impl TryFrom<&document::Document> for Document {
    type Error = Error;

    fn try_from(value: &document::Document) -> Result<Self, Self::Error> {
        let Ok(layer_count) = u32::try_from(value.layers.len()) else {
            return Err(Error::MaxLayerLimitReached);
        };

        Ok(Document {
            name: NullString::from(value.name.as_str()),
            size: value.size,
            layer_count,
            layers: value
                .layers
                .values()
                .filter_map(|layer| match Layer::try_from(layer) {
                    Ok(layer) => Some(layer),
                    Err(err) => {
                        log::warn!("Failed to parse layer: {err:?}");
                        None
                    }
                })
                .collect::<Vec<Layer>>(),
        })
    }
}

#[cfg(feature = "heap_alloc")]
impl TryFrom<&std::sync::Arc<parking_lot::RwLock<document::Document>>> for Document {
    type Error = Error;

    fn try_from(
        value: &std::sync::Arc<parking_lot::RwLock<document::Document>>,
    ) -> Result<Self, Self::Error> {
        Document::try_from(&*value.read())
    }
}

impl From<Document> for document::Document {
    fn from(value: Document) -> document::Document {
        document::Document {
            name: value.name.to_string(),
            size: value.size,
            layers: IndexMap::from_iter(value.layers.into_iter().filter_map(|layer| {
                let id = layer.id;
                match layer.try_into() {
                    Ok(layer) => Some((id, layer)),
                    Err(err) => {
                        log::warn!("Failed to parse layer: {err:?}");
                        None
                    }
                }
            })),
        }
    }
}

#[cfg(feature = "heap_alloc")]
impl From<Document> for std::sync::Arc<parking_lot::RwLock<document::Document>> {
    fn from(value: Document) -> std::sync::Arc<parking_lot::RwLock<document::Document>> {
        std::sync::Arc::new(parking_lot::RwLock::new(value.into()))
    }
}
