use std::collections::BTreeMap;

use mapress_core::{
    raster::palette::{Palette, PaletteId},
    vector::symbol::{SymbolCollection, SymbolSet},
};

pub struct Resources {
    pub(crate) symbol_collection: SymbolCollection,
    pub(crate) palettes: BTreeMap<PaletteId, Palette>,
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
    pub fn add_palette(&mut self, palette: Palette) {
        self.palettes.insert(palette.id, palette);
    }

    pub fn add_symbol_set(&mut self, symbol_set: SymbolSet) {
        self.symbol_collection.load_symbol_set(symbol_set);
    }
}
