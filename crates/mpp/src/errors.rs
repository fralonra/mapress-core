use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid file name: {0}")]
    InvalidFileName(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    // #[error(transparent)]
    // Rmp(#[from] rmp_serde::encode::Error),
    #[error(transparent)]
    Ser(#[from] serde_saphyr::ser::Error),
    #[error(transparent)]
    Yaml(#[from] serde_saphyr::Error),
}
