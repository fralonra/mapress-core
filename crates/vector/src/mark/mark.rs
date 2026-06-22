use mapress_primitives::{Line, Point, Polygon};

use crate::{
    mark::{BlockConfig, Label, LineConfig},
    symbol::SymbolRef,
};

pub type MarkId = u64;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Mark {
    pub id: MarkId,
    pub data: MarkData,
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum MarkData {
    Block {
        geo: Polygon,
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        symbol: Option<SymbolRef>,
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        config: Option<BlockConfig>,
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        label: Option<Label>,
    },
    Label(Label),
    Line {
        geo: Line,
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        symbol: Option<SymbolRef>,
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        config: Option<LineConfig>,
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        label: Option<Label>,
    },
    Point {
        geo: Point,
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        symbol: Option<SymbolRef>,
        #[cfg_attr(
            feature = "serde",
            serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
        )]
        label: Option<Label>,
    },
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

    pub fn new_label(label: Label) -> Self {
        MarkData::Label(label)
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
