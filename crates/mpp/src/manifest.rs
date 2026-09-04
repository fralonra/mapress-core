use binrw::binrw;
use mapress_core::project::Project;

use crate::{Error, body::Body, header::Header};

#[binrw]
#[brw(little, magic = b"MAPRESS")]
pub struct Manifest {
    header: Header,
    body: Body,
}

impl Manifest {
    pub fn from_project(project: &Project) -> Result<Self, Error> {
        let body = Body::from_project(project, None)?;
        let header = Header::new();

        Ok(Manifest { header, body })
    }

    pub fn into_project(self) -> Project {
        self.body.into_project()
    }
}
