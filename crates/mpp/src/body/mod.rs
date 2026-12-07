mod color;
mod document;
mod font;
mod label;
mod layer;
mod mark;
mod primitive;
mod symbol_ref;

use binrw::{NullString, binrw};
use mapress_core::project::{Project, ProjectMeta};

use crate::{Error, bin_types::BinOption, body::document::Document, compress::CompressOptions};

#[binrw]
#[brw(little)]
pub struct Body {
    name: NullString,
    author: BinOption<NullString>,

    doc_count: u32,
    #[br(count = doc_count)]
    documents: Vec<Document>,
}

impl Body {
    pub fn from_project(
        project: &Project,
        _compress_options: Option<CompressOptions>,
    ) -> Result<Self, Error> {
        let Ok(doc_count) = u32::try_from(project.documents.len()) else {
            return Err(Error::MaxDocumentLimitReached);
        };

        Ok(Body {
            name: NullString::from(project.meta.name.as_str()),
            author: BinOption::from(
                project
                    .meta
                    .author
                    .as_ref()
                    .map(|author| NullString::from(author.as_str())),
            ),
            doc_count,
            documents: project
                .documents
                .iter()
                .filter_map(|document| match Document::try_from(document) {
                    Ok(document) => Some(document),
                    Err(err) => {
                        log::warn!("Failed to parse document: {err:?}");
                        None
                    }
                })
                .collect::<Vec<Document>>(),
        })
    }

    pub fn into_project(self) -> Project {
        Project {
            meta: ProjectMeta {
                name: self.name.to_string(),
                author: self.author.map(|author| author.to_string()),
            },
            documents: self
                .documents
                .into_iter()
                .map(|document| document.into())
                .collect(),
        }
    }
}
