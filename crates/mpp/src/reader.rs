use std::{fs::File, io::BufReader, path::Path};

use serde::de::DeserializeOwned;

use crate::Error;

pub fn read_from_file<P, T>(path: P) -> Result<T, Error>
where
    P: AsRef<Path>,
    T: DeserializeOwned + 'static,
{
    let file = File::open(&path)?;
    let data = serde_saphyr::from_reader(BufReader::new(file))?;

    log::info!(
        "Successful reading data: {}",
        path.as_ref().to_string_lossy()
    );

    Ok(data)
}
