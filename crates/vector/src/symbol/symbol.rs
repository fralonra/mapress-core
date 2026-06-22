use mapress_styles::label::LabelStyle;

use crate::symbol::{BlockElement, LineElement, PointElement, SymbolSetId};

pub type SymbolId = u64;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(tag = "type"))]
pub enum SymbolStyle {
    Block { elements: Vec<BlockElement> },
    Line { elements: Vec<LineElement> },
    Point { elements: Vec<PointElement> },
}

impl SymbolStyle {
    pub fn new_block() -> Self {
        SymbolStyle::Block { elements: vec![] }
    }

    pub fn new_line() -> Self {
        SymbolStyle::Line { elements: vec![] }
    }

    pub fn new_point() -> Self {
        SymbolStyle::Point { elements: vec![] }
    }
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Symbol {
    pub id: SymbolId,
    pub desc: String,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub long_desc: Option<String>,
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub style: SymbolStyle,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub label_style: LabelStyle,
}

impl Symbol {
    pub fn new_block(id: SymbolId) -> Symbol {
        Symbol {
            id,
            desc: String::default(),
            long_desc: None,
            style: SymbolStyle::new_block(),
            label_style: LabelStyle::default(),
        }
    }

    pub fn new_line(id: SymbolId) -> Symbol {
        Symbol {
            id,
            desc: String::default(),
            long_desc: None,
            style: SymbolStyle::new_line(),
            label_style: LabelStyle::default(),
        }
    }

    pub fn new_point(id: SymbolId) -> Symbol {
        Symbol {
            id,
            desc: String::default(),
            long_desc: None,
            style: SymbolStyle::new_point(),
            label_style: LabelStyle::default(),
        }
    }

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
