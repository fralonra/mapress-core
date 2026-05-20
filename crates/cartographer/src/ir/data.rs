use crate::ir::RenderLayer;

#[derive(Default)]
pub struct RenderData {
    layers: Vec<RenderLayer>,
}

impl RenderData {
    pub fn add_layer(&mut self, layer: RenderLayer) {
        self.layers.push(layer);
    }

    pub fn layers(&self) -> &[RenderLayer] {
        &self.layers
    }
}
