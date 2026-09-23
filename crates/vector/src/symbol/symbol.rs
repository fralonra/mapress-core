#[cfg(feature = "heap_alloc")]
use std::sync::Arc;

use mapress_styles::label::LabelStyle;
#[cfg(feature = "heap_alloc")]
use parking_lot::RwLock;

use crate::symbol::{BlockElement, LineElement, PointElement, SymbolSetId};

pub type SymbolId = u64;

#[derive(Debug)]
#[cfg_attr(not(feature = "heap_alloc"), derive(Clone))]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "serde", serde(tag = "type"))]
pub enum SymbolStyle {
    #[cfg(not(feature = "heap_alloc"))]
    Block { elements: Vec<BlockElement> },
    #[cfg(feature = "heap_alloc")]
    Block {
        elements: Vec<Arc<RwLock<BlockElement>>>,
    },
    #[cfg(not(feature = "heap_alloc"))]
    Line { elements: Vec<LineElement> },
    #[cfg(feature = "heap_alloc")]
    Line {
        elements: Vec<Arc<RwLock<LineElement>>>,
    },
    #[cfg(not(feature = "heap_alloc"))]
    Point { elements: Vec<PointElement> },
    #[cfg(feature = "heap_alloc")]
    Point {
        elements: Vec<Arc<RwLock<PointElement>>>,
    },
}

#[cfg(feature = "heap_alloc")]
impl Clone for SymbolStyle {
    fn clone(&self) -> Self {
        match self {
            SymbolStyle::Block { elements } => {
                let elements = elements
                    .iter()
                    .map(|element| Arc::new(RwLock::new(element.read().clone())))
                    .collect::<Vec<Arc<RwLock<BlockElement>>>>();
                SymbolStyle::Block { elements }
            }
            SymbolStyle::Line { elements } => {
                let elements = elements
                    .iter()
                    .map(|element| Arc::new(RwLock::new(element.read().clone())))
                    .collect::<Vec<Arc<RwLock<LineElement>>>>();
                SymbolStyle::Line { elements }
            }
            SymbolStyle::Point { elements } => {
                let elements = elements
                    .iter()
                    .map(|element| Arc::new(RwLock::new(element.read().clone())))
                    .collect::<Vec<Arc<RwLock<PointElement>>>>();
                SymbolStyle::Point { elements }
            }
        }
    }
}

impl PartialEq for SymbolStyle {
    fn eq(&self, other: &Self) -> bool {
        match self {
            SymbolStyle::Block { elements } => {
                let SymbolStyle::Block { elements: other } = other else {
                    return false;
                };

                return compare_values(elements, other);
            }
            SymbolStyle::Line { elements } => {
                let SymbolStyle::Line { elements: other } = other else {
                    return false;
                };

                return compare_values(elements, other);
            }
            SymbolStyle::Point { elements } => {
                let SymbolStyle::Point { elements: other } = other else {
                    return false;
                };

                return compare_values(elements, other);
            }
        }

        #[cfg(not(feature = "heap_alloc"))]
        fn compare_values<T: PartialEq>(v1: &[T], v2: &[T]) -> bool {
            if v1.len() != v2.len() {
                return false;
            }

            v1.iter().zip(v2.iter()).all(|(a, b)| a == b)
        }
        #[cfg(feature = "heap_alloc")]
        fn compare_values<T: PartialEq>(v1: &[Arc<RwLock<T>>], v2: &[Arc<RwLock<T>>]) -> bool {
            if v1.len() != v2.len() {
                return false;
            }

            v1.iter()
                .zip(v2.iter())
                .all(|(a, b)| *(a.read()) == *(b.read()))
        }
    }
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

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Symbol {
    pub id: SymbolId,
    pub desc: String,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub long_desc: Option<String>,
    #[cfg_attr(feature = "serde", serde(flatten))]
    pub style: SymbolStyle,
    #[cfg_attr(
        feature = "serde",
        serde(default, skip_serializing_if = "defaulted::Defaulted::is_defaulted")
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
