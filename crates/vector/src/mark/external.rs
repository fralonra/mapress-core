use mapress_primitives::Point;
use uuid::Uuid;

pub type ExternalId = Uuid;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub enum ExternalType {
    Image(Point),
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
pub struct External {
    pub id: ExternalId,
    pub ty: ExternalType,
}
