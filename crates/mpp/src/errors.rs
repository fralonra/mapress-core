use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Binrw(#[from] binrw::Error),
    #[error(transparent)]
    Image(#[from] image::error::ImageError),
    #[error("Invalid file name: {0}")]
    InvalidFileName(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Pco(#[from] pco::errors::PcoError),
    #[error("Too many documents")]
    MaxDocumentLimitReached,
    #[error("Too many layers")]
    MaxLayerLimitReached,
    #[error("Too many marks")]
    MaxMarkLimitReached,
}
