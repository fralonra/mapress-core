use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Parsing error")]
    Parse(String),
}
