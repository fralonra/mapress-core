use std::sync::Arc;

pub struct ImageResource {
    pub width: u32,
    pub height: u32,
    pub buffer: Arc<Vec<u8>>,
}
