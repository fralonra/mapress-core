use std::collections::BTreeMap;

use semver::Version;
use uuid::Uuid;

use crate::symbol::{SymbolId, symbol::Symbol};

pub type SymbolSetId = Uuid;

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct SymbolSet {
    pub id: SymbolSetId,
    pub name: String,
    pub version: Version,

    #[serde(with = "map_as_vec")]
    pub data: BTreeMap<SymbolId, Symbol>,
}

impl Default for SymbolSet {
    fn default() -> Self {
        SymbolSet {
            id: SymbolSetId::new_v4(),
            name: String::default(),
            version: Version::new(0, 1, 0),
            data: BTreeMap::default(),
        }
    }
}

impl SymbolSet {
    // pub fn from_manifest(manifest: Manifest) -> Result<Self> {
    //     Ok(Self {
    //         meta: SymbolSetMeta {
    //             name: manifest.name,
    //             version: Version::parse(&manifest.version)?,
    //         },
    //         data: manifest.symbols,
    //     })
    // }

    // pub fn from_path<P>(path: P) -> Result<Self>
    // where
    //     P: AsRef<Path>,
    // {
    //     SymbolSet::from_manifest(Manifest::from_path(path)?)
    // }

    // pub fn to_manifest(&self) -> Result<Manifest> {
    //     Ok(Manifest {
    //         name: self.meta.name.clone(),
    //         version: self.meta.version.to_string(),
    //         symbols: self.data.clone(),
    //     })
    // }
}

#[cfg(feature = "serde")]
mod map_as_vec {
    use std::collections::BTreeMap;

    use serde::{Deserialize, ser::SerializeSeq};

    use crate::symbol::{Symbol, SymbolId};

    pub fn serialize<S>(map: &BTreeMap<SymbolId, Symbol>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(map.len()))?;
        for value in map.values() {
            seq.serialize_element(value)?;
        }
        seq.end()
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<BTreeMap<SymbolId, Symbol>, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let vec: Vec<Symbol> = Vec::deserialize(deserializer)?;
        Ok(vec.into_iter().map(|symbol| (symbol.id, symbol)).collect())
    }
}
