use std::collections::BTreeMap;

use mapress_core::{
    raster::palette::{Palette, PaletteId},
    vector::symbol::{SymbolCollection, SymbolSet},
};

#[cfg(not(feature = "heap_alloc"))]
type PaletteItem = Palette;
#[cfg(feature = "heap_alloc")]
type PaletteItem = std::sync::Arc<parking_lot::RwLock<Palette>>;

#[cfg(not(feature = "heap_alloc"))]
type SymbolSetItem = SymbolSet;
#[cfg(feature = "heap_alloc")]
type SymbolSetItem = std::sync::Arc<parking_lot::RwLock<SymbolSet>>;

pub struct Resources {
    symbol_collection: SymbolCollection,
    palettes: BTreeMap<PaletteId, PaletteItem>,
}

impl Default for Resources {
    fn default() -> Self {
        Resources {
            symbol_collection: SymbolCollection::default(),
            palettes: BTreeMap::default(),
        }
    }
}

impl Resources {
    pub fn add_palette(&mut self, palette: PaletteItem) {
        #[cfg(not(feature = "heap_alloc"))]
        self.palettes.insert(palette.id, palette);
        #[cfg(feature = "heap_alloc")]
        self.palettes.insert(palette.read().id, palette.clone());
    }

    pub fn add_symbol_set(&mut self, symbol_set: SymbolSetItem) {
        self.symbol_collection.load_symbol_set(symbol_set);
    }

    pub fn palettes(&self) -> &BTreeMap<PaletteId, PaletteItem> {
        &self.palettes
    }

    pub fn symbol_collection(&self) -> &SymbolCollection {
        &self.symbol_collection
    }
}
