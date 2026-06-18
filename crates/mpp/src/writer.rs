use std::{fs::File, io::Write, path::Path};

use serde::Serialize;

use crate::Error;

pub fn write_to_file<P, T>(data: &T, path: P) -> Result<(), Error>
where
    P: AsRef<Path>,
    T: Serialize,
{
    let mut file = File::create(&path)?;
    file.write_all(serde_saphyr::to_string(data)?.as_bytes())?;

    log::info!(
        "Successful writing data: {}",
        path.as_ref().to_string_lossy()
    );

    Ok(())
}
