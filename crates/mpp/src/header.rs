use binrw::binrw;

#[binrw]
#[brw(little)]
pub struct Header {
    version: u32,
}

impl Header {
    pub fn new() -> Self {
        Header { version: 0 }
    }
}
