use crate::document::Document;

#[cfg(not(feature = "heap_alloc"))]
type DocumentCollection = Vec<Document>;
#[cfg(feature = "heap_alloc")]
type DocumentCollection = Vec<Box<Document>>;

#[derive(Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Project {
    pub meta: ProjectMeta,
    pub documents: DocumentCollection,
}

#[derive(Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct ProjectMeta {
    pub name: String,
    pub author: Option<String>,
}
