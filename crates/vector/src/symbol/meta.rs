use semver::Version;

use crate::symbol::SymbolSetId;

#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct SymbolSetMeta {
    pub name: SymbolSetId,
    pub version: Version,
}

impl SymbolSetMeta {
    pub fn new<T>(name: T, version: Version) -> Self
    where
        T: Into<String>,
    {
        Self {
            name: name.into(),
            version,
        }
    }

    pub fn name<T>(mut self, name: T) -> Self
    where
        T: Into<String>,
    {
        self.name = name.into();

        self
    }

    pub fn version<T>(mut self, version_string: T) -> Self
    where
        T: Into<Version>,
    {
        self.version = version_string.into();

        self
    }
}
