use std::collections::{HashMap, HashSet};

use aict::{Factory, FactoryBuilder};
use indexmap::{IndexMap, map::Iter};
use mapress_core::vector::mark::MarkId;

use crate::ir::{NodeId, RenderNode};

pub struct RenderLayer {
    id_factory: Factory<NodeId>,

    nodes: IndexMap<NodeId, RenderNode>,
    mark_node_map: HashMap<MarkId, HashSet<NodeId>>,
}

impl Default for RenderLayer {
    fn default() -> Self {
        let id_factory = FactoryBuilder::new().rewind(true).build();

        RenderLayer {
            id_factory,
            nodes: IndexMap::default(),
            mark_node_map: HashMap::default(),
        }
    }
}

impl RenderLayer {
    pub fn add_node(&mut self, render_node: RenderNode, mark_id: MarkId) {
        // TODO: handle limit reached
        let node_id = self.id_factory.next().unwrap();

        let node_set = self.mark_node_map.entry(mark_id).or_default();
        node_set.insert(node_id);

        self.nodes.insert(node_id, render_node);
    }

    pub fn add_nodes(&mut self, render_nodes: Vec<RenderNode>, mark_id: MarkId) {
        for node in render_nodes {
            self.add_node(node, mark_id);
        }
    }

    pub fn merge(&mut self, other: RenderLayer) {
        for (mark_id, mut node_set) in other.mark_node_map {
            let set = self.mark_node_map.entry(mark_id).or_default();
            for node_id in node_set.drain() {
                set.insert(node_id);
            }
        }

        for (node_id, node) in other.nodes {
            self.nodes.insert(node_id, node);
        }
    }

    pub fn nodes(&self) -> Iter<'_, NodeId, RenderNode> {
        self.nodes.iter()
    }

    pub fn remove_nodes(&mut self, mark_id: MarkId) {
        let Some(node_set) = self.mark_node_map.remove(&mark_id) else {
            return;
        };

        for node_id in node_set {
            self.nodes.swap_remove(&node_id);
        }
    }
}
