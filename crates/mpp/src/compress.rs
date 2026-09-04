pub struct CompressOptions {
    pub zstd_level: i32,
}

impl Default for CompressOptions {
    fn default() -> Self {
        CompressOptions {
            zstd_level: zstd::DEFAULT_COMPRESSION_LEVEL,
        }
    }
}
