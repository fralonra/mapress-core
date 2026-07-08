use std::collections::{HashMap, HashSet};

// use aict::{Factory, FactoryBuilder};
// use geo::BoundingRect;
// use indexmap::{IndexMap, map::Iter};
use mapress_core::{primitives::Rect, vector::mark::MarkId};

use crate::{
    // common::get_bounding_box,
    // font_manager::FontManager,
    ir::{NodeId, RenderNode},
};

pub struct RenderLayer {
    // id_factory: Factory<NodeId>,

    // bboxes: HashMap<MarkId, Rect>,
    // nodes: IndexMap<NodeId, RenderNode>,
    nodes: HashMap<MarkId, Vec<RenderNode>>,
}

impl Default for RenderLayer {
    fn default() -> Self {
        // let id_factory = FactoryBuilder::new().rewind(true).build();

        RenderLayer {
            // id_factory,
            // bboxes: HashMap::default(),
            // nodes: IndexMap::default(),
            nodes: HashMap::default(),
        }
    }
}

impl RenderLayer {
    pub fn add_node(&mut self, render_node: RenderNode, mark_id: MarkId) {
        // TODO: handle limit reached
        // let node_id = self.id_factory.next().unwrap();

        let nodes = self.nodes.entry(mark_id).or_default();
        nodes.push(render_node);

        // self.bboxes.insert(mark_id, bounds);
        // self.nodes.insert(node_id, render_node);
    }

    pub fn add_nodes<I>(&mut self, nodes: I, mark_id: MarkId)
    where
        I: IntoIterator<Item = RenderNode>,
    {
        for render_node in nodes.into_iter() {
            self.add_node(render_node, mark_id);
        }
    }

    pub fn clear(&mut self) {
        // self.id_factory.reset();
        self.nodes.clear();
        // self.mark_node_map.clear();
    }

    // pub fn get_bounds(&self, mark_id: MarkId) -> Option<&Rect> {
    //     self.bboxes.get(&mark_id)
    // }

    // pub fn get_nodes(&self, mark_id: MarkId) -> impl Iterator<Item = &RenderNode> {
    //     self.mark_node_map
    //         .get(&mark_id)
    //         .into_iter()
    //         .flat_map(|nodes| nodes.into_iter())
    //         .filter_map(|id| self.nodes.get(id))
    // }

    pub fn merge(&mut self, other: RenderLayer) {
        for (mark_id, nodes) in other.nodes {
            let list = self.nodes.entry(mark_id).or_default();
            for node in nodes {
                list.push(node);
            }
        }

        // for (node_id, node) in other.nodes {
        //     self.nodes.insert(node_id, node);
        // }
    }

    pub fn nodes(&self) -> impl Iterator<Item = (&MarkId, &Vec<RenderNode>)> {
        self.nodes.iter()
    }

    pub fn remove_nodes(&mut self, mark_id: MarkId) {
        self.nodes.remove(&mark_id);

        // for node_id in node_set {
        //     self.nodes.swap_remove(&node_id);
        // }
    }
}
