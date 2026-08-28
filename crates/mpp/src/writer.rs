use std::{fs::File, io::BufWriter, path::Path};

use binrw::BinWrite;
use mapress_core::project::Project;

use crate::{Error, Mpp};

pub fn write_to_file<P>(project: &Project, path: P) -> Result<(), Error>
where
    P: AsRef<Path>,
{
    let mpp = Mpp::from_project(project)?;

    let file = File::create(&path)?;
    let writer = &mut BufWriter::new(file);
    mpp.write(writer)?;

    log::info!(
        "Successful writing data: {}",
        path.as_ref().to_string_lossy()
    );

    Ok(())
}
