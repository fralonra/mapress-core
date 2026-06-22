use crate::document::Document;

#[cfg(not(feature = "heap_alloc"))]
type DocumentItem = Document;
#[cfg(feature = "heap_alloc")]
type DocumentItem = std::sync::Arc<parking_lot::RwLock<Document>>;

#[derive(Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct Project {
    pub meta: ProjectMeta,
    pub documents: Vec<DocumentItem>,
}

#[derive(Default)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct ProjectMeta {
    pub name: String,
    pub author: Option<String>,
}
