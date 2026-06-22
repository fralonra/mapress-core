use std::collections::BTreeMap;

use crate::symbol::{SymbolId, SymbolItem, SymbolRef, SymbolSet, SymbolSetId};

#[cfg(not(feature = "heap_alloc"))]
type SymbolSetItem = SymbolSet;
#[cfg(feature = "heap_alloc")]
type SymbolSetItem = std::sync::Arc<parking_lot::RwLock<SymbolSet>>;

#[derive(Default)]
pub struct SymbolCollection {
    symbol_sets: BTreeMap<SymbolSetId, SymbolSetItem>,
}

impl SymbolCollection {
    #[cfg(not(feature = "heap_alloc"))]
    pub fn find_symbol(&self, symbol_ref: &SymbolRef) -> Option<&SymbolItem> {
        self.symbol_sets
            .get(&symbol_ref.symbol_set)
            .and_then(|symbol_set| symbol_set.data.get(&symbol_ref.symbol))
    }

    #[cfg(feature = "heap_alloc")]
    pub fn find_symbol(&self, symbol_ref: &SymbolRef) -> Option<SymbolItem> {
        self.symbol_sets
            .get(&symbol_ref.symbol_set)
            .and_then(|symbol_set| symbol_set.read().data.get(&symbol_ref.symbol).cloned())
    }

    #[cfg(not(feature = "heap_alloc"))]
    pub fn get_symbol_set_data(
        &self,
        id: &SymbolSetId,
    ) -> Option<std::collections::btree_map::Iter<'_, SymbolId, SymbolItem>> {
        self.symbol_sets
            .get(id)
            .map(|symbol_set| symbol_set.data.iter())
    }

    #[cfg(feature = "heap_alloc")]
    pub fn get_symbol_set_data(&self, id: &SymbolSetId) -> Option<Vec<(SymbolId, SymbolItem)>> {
        self.symbol_sets.get(id).map(|symbol_set| {
            symbol_set
                .read()
                .data
                .iter()
                .map(|(id, item)| (*id, item.clone()))
                .collect::<Vec<(SymbolId, SymbolItem)>>()
        })
    }

    pub fn load_symbol_set(&mut self, symbol_set: SymbolSetItem) {
        #[cfg(not(feature = "heap_alloc"))]
        self.symbol_sets.insert(symbol_set.id, symbol_set);
        #[cfg(feature = "heap_alloc")]
        self.symbol_sets
            .insert(symbol_set.read().id, symbol_set.clone());
    }

    #[cfg(not(feature = "heap_alloc"))]
    pub fn mapping(&self) -> Vec<(&SymbolSetId, Vec<SymbolId>)> {
        self.symbol_sets
            .iter()
            .map(|(symbol_set_id, symbol_set)| {
                (
                    symbol_set_id,
                    symbol_set
                        .data
                        .iter()
                        .map(|(symbol_id, _)| *symbol_id)
                        .collect::<Vec<SymbolId>>(),
                )
            })
            .collect::<Vec<(&SymbolSetId, Vec<SymbolId>)>>()
    }

    #[cfg(feature = "heap_alloc")]
    pub fn mapping(&self) -> Vec<(&SymbolSetId, Vec<SymbolId>)> {
        self.symbol_sets
            .iter()
            .map(|(symbol_set_id, symbol_set)| {
                (
                    symbol_set_id,
                    symbol_set
                        .read()
                        .data
                        .iter()
                        .map(|(symbol_id, _)| *symbol_id)
                        .collect::<Vec<SymbolId>>(),
                )
            })
            .collect::<Vec<(&SymbolSetId, Vec<SymbolId>)>>()
    }
}
