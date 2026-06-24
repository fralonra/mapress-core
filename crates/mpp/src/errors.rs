use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid file name: {0}")]
    InvalidFileName(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    RmpEncode(#[from] rmp_serde::encode::Error),
    #[error(transparent)]
    RmpDecode(#[from] rmp_serde::decode::Error),
}
