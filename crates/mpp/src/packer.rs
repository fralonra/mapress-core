use std::{fs::File, io::BufWriter, path::Path};

use binrw::BinWrite;
use image::{ExtendedColorType, save_buffer};
use mapress_core::{project::Project, resource_manager::ResourceManager};
use tempfile::tempdir;
use zstd::Encoder;

use crate::{
    EXTERNAL_IMAGE_EXT, Error, FILE_NAME_MANIFEST, compress::CompressOptions, manifest::Manifest,
};

pub struct MppPacker<'a> {
    project: &'a Project,
    resource: Option<&'a ResourceManager>,

    compress_options: CompressOptions,
}

impl<'a> MppPacker<'a> {
    pub fn from_project(project: &'a Project) -> Self {
        MppPacker {
            project,
            resource: None,
            compress_options: CompressOptions::default(),
        }
    }

    pub fn with_compress_options(mut self, options: CompressOptions) -> Self {
        self.compress_options = options;
        self
    }

    pub fn with_resource(mut self, resource: &'a ResourceManager) -> Self {
        self.resource = Some(resource);
        self
    }

    pub fn with_zstd_level(mut self, level: i32) -> Self {
        self.compress_options.zstd_level = level;
        self
    }

    pub fn write_to_file<P>(self, path: P) -> Result<(), Error>
    where
        P: AsRef<Path>,
    {
        let temp_dir = tempdir()?;

        let manifest_file = File::create(&temp_dir.path().join(FILE_NAME_MANIFEST))?;
        let manifest = Manifest::from_project(self.project)?;
        manifest.write(&mut BufWriter::new(manifest_file))?;

        let output_file = File::create(&path)?;

        let mut encoder =
            Encoder::new(output_file, self.compress_options.zstd_level)?.auto_finish();
        let mut archive = tar::Builder::new(&mut encoder);

        // TODO: trim
        if let Some(resource) = self.resource {
            for (id, image) in resource.images() {
                let path = temp_dir.path().join(format!("{id}.{EXTERNAL_IMAGE_EXT}"));
                save_buffer(
                    path,
                    &image.buffer,
                    image.width,
                    image.height,
                    ExtendedColorType::Rgba8,
                )?;
            }
        }

        archive.append_dir_all(".", temp_dir)?;

        log::info!(
            "Successful writing data: {}",
            path.as_ref().to_string_lossy()
        );

        Ok(())
    }
}
