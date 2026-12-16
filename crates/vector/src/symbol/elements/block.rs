#[cfg(feature = "heap_alloc")]
use std::sync::Arc;

use mapress_styles::{fill::Fill, pattern::PatternExtendRule};
#[cfg(feature = "heap_alloc")]
use parking_lot::RwLock;

use crate::symbol::elements::LineElement;

#[derive(Debug, Default)]
#[cfg_attr(not(feature = "heap_alloc"), derive(Clone, PartialEq))]
#[cfg_attr(
    feature = "serde",
    derive(serde::Deserialize, serde::Serialize),
    serde(default)
)]
pub struct BlockElement {
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub extend_rule: PatternExtendRule,
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub fill: Option<Fill>,
    #[cfg(not(feature = "heap_alloc"))]
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub stroke: Vec<LineElement>,
    #[cfg(feature = "heap_alloc")]
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "defaulted::Defaulted::is_defaulted")
    )]
    pub stroke: Vec<Arc<RwLock<LineElement>>>,
}

#[cfg(feature = "heap_alloc")]
impl Clone for BlockElement {
    fn clone(&self) -> Self {
        let stroke = self
            .stroke
            .iter()
            .map(|element| Arc::new(RwLock::new(element.read().clone())))
            .collect::<Vec<Arc<RwLock<LineElement>>>>();

        BlockElement {
            extend_rule: self.extend_rule,
            fill: self.fill.clone(),
            stroke,
        }
    }
}

#[cfg(feature = "heap_alloc")]
impl PartialEq for BlockElement {
    fn eq(&self, other: &Self) -> bool {
        return self.extend_rule == other.extend_rule
            && self.fill == other.fill
            && compare_values(&self.stroke, &other.stroke);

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
