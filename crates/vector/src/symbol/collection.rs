use std::collections::{BTreeMap, btree_map::Iter};

use crate::symbol::{Symbol, SymbolId, SymbolRef, SymbolSet, SymbolSetId, SymbolSetMeta};

#[derive(Default)]
pub struct SymbolCollection {
    symbol_sets: BTreeMap<SymbolSetId, SymbolSet>,
}

impl SymbolCollection {
    pub fn find_symbol(&self, symbol_ref: &SymbolRef) -> Option<&Symbol> {
        self.symbol_sets
            .get(&symbol_ref.symbol_set)
            .and_then(|symbol_set| symbol_set.data.get(&symbol_ref.symbol))
    }

    pub fn get_symbol_set_data(&self, id: &SymbolSetId) -> Option<Iter<'_, SymbolId, Symbol>> {
        self.symbol_sets
            .get(id)
            .map(|symbol_set| symbol_set.data.iter())
    }

    pub fn get_symbol_set_meta(&self, id: &SymbolSetId) -> Option<&SymbolSetMeta> {
        self.symbol_sets.get(id).map(|symbol_set| &symbol_set.meta)
    }

    pub fn load_symbol_set(&mut self, symbol_set: SymbolSet) {
        self.symbol_sets
            .insert(symbol_set.id().to_owned(), symbol_set);
    }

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
}
