use std::collections::HashMap;

use mapress_vector::mark::ExternalId;

use crate::resource_manager::ImageResource;

#[derive(Default)]
pub struct ResourceManager {
    images: HashMap<ExternalId, ImageResource>,
}

impl ResourceManager {
    pub fn get_external_image(&self, id: ExternalId) -> Option<&ImageResource> {
        self.images.get(&id)
    }

    pub fn images(&self) -> &HashMap<ExternalId, ImageResource> {
        &self.images
    }

    pub fn load_external_image(&mut self, id: ExternalId, data: ImageResource) {
        self.images.insert(id, data);
    }
}
