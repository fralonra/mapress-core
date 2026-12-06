use binrw::binrw;

use crate::SCHEMA_VERSION;

#[binrw]
#[brw(little)]
pub struct Header {
    version: u32,
}

impl Header {
    pub fn new() -> Self {
        Header {
            version: SCHEMA_VERSION,
        }
    }
}
