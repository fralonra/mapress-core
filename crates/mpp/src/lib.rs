mod bin_types;
mod body;
mod compress;
mod errors;
mod header;
mod mpp;
mod reader;
mod writer;

pub use errors::Error;
pub use mpp::Mpp;
pub use reader::read_from_file;
pub use writer::write_to_file;

pub const FILE_EXT: &'static str = "mpp";
