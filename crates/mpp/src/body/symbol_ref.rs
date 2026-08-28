use binrw::binrw;
use mapress_core::vector::symbol::{self, SymbolId};

use crate::bin_types::BinUuid;

#[binrw]
#[brw(little)]
pub(super) struct SymbolRef {
    symbol_set: BinUuid,
    symbol: SymbolId,
}

impl From<&symbol::SymbolRef> for SymbolRef {
    fn from(value: &symbol::SymbolRef) -> Self {
        SymbolRef {
            symbol_set: BinUuid::from(value.symbol_set),
            symbol: value.symbol,
        }
    }
}

impl Into<symbol::SymbolRef> for SymbolRef {
    fn into(self) -> symbol::SymbolRef {
        symbol::SymbolRef::new(self.symbol_set.into(), self.symbol)
    }
}
