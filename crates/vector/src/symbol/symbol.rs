use defaulted::Defaulted;
use mapress_styles::label::LabelStyle;

use crate::symbol::{BlockElement, LineElement, PointElement, SymbolSetId};

pub type SymbolId = u64;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[serde(tag = "type")]
pub enum SymbolStyle {
    Block { elements: Vec<BlockElement> },
    Line { elements: Vec<LineElement> },
    Point { elements: Vec<PointElement> },
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Symbol {
    pub id: SymbolId,
    pub desc: String,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub long_desc: Option<String>,
    #[serde(flatten)]
    pub style: SymbolStyle,
    #[serde(skip_serializing_if = "Defaulted::is_defaulted")]
    pub label_style: LabelStyle,
}

impl Symbol {
    pub fn is_block(&self) -> bool {
        matches!(self.style, SymbolStyle::Block { .. })
    }

    pub fn is_line(&self) -> bool {
        matches!(self.style, SymbolStyle::Line { .. })
    }

    pub fn is_point(&self) -> bool {
        matches!(self.style, SymbolStyle::Point { .. })
    }
}

#[derive(Debug, Clone, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct SymbolRef {
    pub symbol_set: SymbolSetId,
    pub symbol: SymbolId,
}

impl SymbolRef {
    pub fn new(symbol_set_id: SymbolSetId, symbol_id: SymbolId) -> Self {
        Self {
            symbol_set: symbol_set_id,
            symbol: symbol_id,
        }
    }
}
