use crate::ir::RenderLayer;

#[derive(Default)]
pub struct RenderData {
    layers: Vec<RenderLayer>,
}

impl RenderData {
    pub fn add_layer(&mut self, layer: RenderLayer) {
        self.layers.push(layer);
    }

    pub fn clear(&mut self) {
        for layer in &mut self.layers {
            layer.clear();
        }
    }

    pub fn layers(&self) -> &[RenderLayer] {
        &self.layers
    }
}
