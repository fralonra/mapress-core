use std::{fs::File, path::Path, sync::Arc};

use binrw::BinRead;
use mapress_core::{
    layer::LayerData,
    project::Project,
    resource_manager::{ImageResource, ResourceManager},
    vector::mark::{ExternalType, MarkData},
};
use tar::Archive;
use tempfile::tempdir;
use zstd::Decoder;

use crate::{EXTERNAL_IMAGE_EXT, Error, FILE_NAME_MANIFEST, manifest::Manifest};

pub fn read_from_file<P>(path: P) -> Result<(Project, ResourceManager), Error>
where
    P: AsRef<Path>,
{
    let temp_dir = tempdir()?;

    let source_file = File::open(&path)?;

    let decoder = Decoder::new(source_file)?;
    let mut archive = Archive::new(decoder);

    archive.unpack(temp_dir.path())?;

    let mut manifest_file = File::open(temp_dir.path().join(FILE_NAME_MANIFEST))?;
    let manifest = Manifest::read(&mut manifest_file)?;
    let project = manifest.into_project();

    let mut resource = ResourceManager::default();
    for document in &project.documents {
        #[cfg(feature = "heap_alloc")]
        let document = document.read();

        for (_, layer) in &document.layers {
            #[cfg(feature = "heap_alloc")]
            let layer = layer.read();

            let LayerData::Vector(vector) = &layer.data else {
                continue;
            };

            for (_, mark) in &vector.marks {
                #[cfg(feature = "heap_alloc")]
                let mark = mark.read();

                let MarkData::External(external) = &mark.data else {
                    continue;
                };

                match external.ty {
                    ExternalType::Image(_) => {
                        match image::open(
                            temp_dir
                                .path()
                                .join(format!("{}.{EXTERNAL_IMAGE_EXT}", external.id)),
                        ) {
                            Ok(img) => {
                                let image = ImageResource {
                                    width: img.width(),
                                    height: img.height(),
                                    buffer: Arc::new(img.into_bytes()),
                                };

                                resource.load_external_image(external.id, image);
                            }
                            Err(err) => {
                                log::warn!("Failed to load external data: {}. {err}", external.id);
                            }
                        }
                    }
                }
            }
        }
    }

    log::info!(
        "Successful reading data: {}",
        path.as_ref().to_string_lossy()
    );

    Ok((project, resource))
}
