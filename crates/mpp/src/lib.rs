mod bin_types;
mod body;
mod compress;
mod errors;
mod header;
mod manifest;
mod packer;
mod unpacker;

pub use errors::Error;
pub use packer::MppPacker;
pub use unpacker::read_from_file;

pub const SCHEMA_VERSION: u32 = 0;
pub const FILE_EXT: &'static str = "mpp";
pub const EXTERNAL_IMAGE_EXT: &'static str = "png";

const FILE_NAME_MANIFEST: &'static str = "manifest";
