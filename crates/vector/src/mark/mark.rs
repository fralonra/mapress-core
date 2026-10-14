#[cfg(feature = "heap_alloc")]
use std::sync::Arc;

use mapress_primitives::{Line, Point, Polygon};
#[cfg(feature = "heap_alloc")]
use parking_lot::RwLock;

use crate::{
    mark::{BlockConfig, External, Label, LineConfig},
    symbol::SymbolRef,
};

pub type MarkId = u64;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Mark {
    pub id: MarkId,
    pub data: MarkData,
}

impl Mark {
    pub fn new_block(id: MarkId, geo: Polygon) -> Self {
        Mark {
            id,
            data: MarkData::new_block(geo),
        }
    }

    pub fn new_external(id: MarkId, external: External) -> Self {
        Mark {
            id,
            data: MarkData::new_external(external),
        }
    }

    pub fn new_label(id: MarkId, label: Label) -> Self {
        Mark {
            id,
            data: MarkData::new_label(label),
        }
    }

    pub fn new_line(id: MarkId, geo: Line) -> Self {
        Mark {
            id,
            data: MarkData::new_line(geo),
        }
    }

    pub fn new_point(id: MarkId, geo: Point) -> Self {
        Mark {
            id,
            data: MarkData::new_point(geo),
        }
    }

    pub fn is_block(&self) -> bool {
        matches!(self.data, MarkData::Block { .. })
    }

    pub fn is_external(&self) -> bool {
        matches!(self.data, MarkData::External(_))
    }

    pub fn is_label(&self) -> bool {
        matches!(self.data, MarkData::Label(_))
    }

    pub fn is_line(&self) -> bool {
        matches!(self.data, MarkData::Line { .. })
    }

    pub fn is_point(&self) -> bool {
        matches!(self.data, MarkData::Point { .. })
    }
}

#[derive(Debug)]
#[cfg_attr(not(feature = "heap_alloc"), derive(Clone))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum MarkData {
    Block {
        geo: Polygon,
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        symbol: Option<SymbolRef>,
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        config: Option<BlockConfig>,
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        #[cfg(not(feature = "heap_alloc"))]
        label: Option<Label>,
        #[cfg(feature = "heap_alloc")]
        label: Option<Arc<RwLock<Label>>>,
    },
    External(External),
    #[cfg(not(feature = "heap_alloc"))]
    Label(Label),
    #[cfg(feature = "heap_alloc")]
    Label(Arc<RwLock<Label>>),
    Line {
        geo: Line,
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        symbol: Option<SymbolRef>,
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        config: Option<LineConfig>,
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        #[cfg(not(feature = "heap_alloc"))]
        label: Option<Label>,
        #[cfg(feature = "heap_alloc")]
        label: Option<Arc<RwLock<Label>>>,
    },
    Point {
        geo: Point,
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        symbol: Option<SymbolRef>,
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        #[cfg(not(feature = "heap_alloc"))]
        label: Option<Label>,
        #[cfg(feature = "heap_alloc")]
        label: Option<Arc<RwLock<Label>>>,
    },
}

#[cfg(feature = "heap_alloc")]
impl Clone for MarkData {
    fn clone(&self) -> Self {
        match self {
            MarkData::Block {
                geo,
                symbol,
                config,
                label,
            } => MarkData::Block {
                geo: geo.clone(),
                symbol: symbol.clone(),
                config: config.clone(),
                label: label
                    .as_ref()
                    .map(|label| Arc::new(RwLock::new(label.read().clone()))),
            },
            MarkData::External(external) => MarkData::External(external.clone()),
            MarkData::Label(label) => MarkData::Label(Arc::new(RwLock::new(label.read().clone()))),
            MarkData::Line {
                geo,
                symbol,
                config,
                label,
            } => MarkData::Line {
                geo: geo.clone(),
                symbol: symbol.clone(),
                config: config.clone(),
                label: label
                    .as_ref()
                    .map(|label| Arc::new(RwLock::new(label.read().clone()))),
            },
            MarkData::Point { geo, symbol, label } => MarkData::Point {
                geo: geo.clone(),
                symbol: symbol.clone(),
                label: label
                    .as_ref()
                    .map(|label| Arc::new(RwLock::new(label.read().clone()))),
            },
        }
    }
}

impl MarkData {
    pub fn new_block(geo: Polygon) -> Self {
        MarkData::Block {
            geo,
            symbol: None,
            config: None,
            label: None,
        }
    }

    pub fn new_external(external: External) -> Self {
        MarkData::External(external)
    }

    pub fn new_label(label: Label) -> Self {
        #[cfg(not(feature = "heap_alloc"))]
        return MarkData::Label(label);
        #[cfg(feature = "heap_alloc")]
        return MarkData::Label(Arc::new(RwLock::new(label)));
    }

    pub fn new_line(geo: Line) -> Self {
        MarkData::Line {
            geo,
            symbol: None,
            config: None,
            label: None,
        }
    }

    pub fn new_point(geo: Point) -> Self {
        MarkData::Point {
            geo,
            symbol: None,
            label: None,
        }
    }

    pub fn symbol(&self) -> Option<SymbolRef> {
        match self {
            MarkData::Block { symbol, .. } => symbol.clone(),
            MarkData::Line { symbol, .. } => symbol.clone(),
            MarkData::Point { symbol, .. } => symbol.clone(),
            _ => None,
        }
    }
}
