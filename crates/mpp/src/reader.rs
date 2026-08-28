use std::{fs::File, io::BufReader, path::Path};

use binrw::BinRead;
use mapress_core::project::Project;

use crate::{Error, Mpp};

pub fn read_from_file<P, T>(path: P) -> Result<Project, Error>
where
    P: AsRef<Path>,
{
    let file = File::open(&path)?;
    let mut reader = BufReader::new(file);

    let mpp = Mpp::read(&mut reader)?;

    log::info!(
        "Successful reading data: {}",
        path.as_ref().to_string_lossy()
    );

    Ok(mpp.into_project())
}
