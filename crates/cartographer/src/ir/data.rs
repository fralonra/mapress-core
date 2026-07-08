use mapress_core::{
    primitives::{Point, Rect},
    vector::mark::MarkId,
};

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

    // pub fn get_bounds(&self, mark_id: MarkId) -> Option<Rect> {
    //     self.layers
    //         .iter()
    //         .filter_map(|layer| layer.get_bounds(mark_id))
    //         .fold(None, |acc, next| {
    //             if let Some(bounds) = acc {
    //                 return Some(Rect::new(
    //                     Point::new(
    //                         bounds.min().x.min(next.min().x),
    //                         bounds.min().y.min(next.min().y),
    //                     ),
    //                     Point::new(
    //                         bounds.max().x.max(next.max().x),
    //                         bounds.max().y.max(next.max().y),
    //                     ),
    //                 ));
    //             }

    //             Some(*next)
    //         })
    // }

    pub fn layers(&self) -> &[RenderLayer] {
        &self.layers
    }
}
