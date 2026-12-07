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

impl From<SymbolRef> for symbol::SymbolRef {
    fn from(value: SymbolRef) -> symbol::SymbolRef {
        symbol::SymbolRef::new(value.symbol_set.into(), value.symbol)
    }
}
