use std::collections::{BTreeSet, HashSet};

use mapress_raster::palette::PaletteId;
use mapress_vector::symbol::SymbolSetId;

use crate::document::Document;

#[derive(Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Project {
    pub meta: ProjectMeta,
    pub documents: Vec<Document>,
}

#[derive(Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct ProjectMeta {
    pub name: String,
    pub author: Option<String>,

    pub symbol_sets: BTreeSet<SymbolSetId>,
    pub palettes: HashSet<PaletteId>,
}
