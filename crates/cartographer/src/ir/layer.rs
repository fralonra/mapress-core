use indexmap::IndexMap;
use mapress_core::vector::mark::MarkId;

use crate::ir::RenderNode;

pub struct RenderLayer {
    nodes: IndexMap<MarkId, Vec<RenderNode>>,
}

impl Default for RenderLayer {
    fn default() -> Self {
        RenderLayer {
            nodes: IndexMap::default(),
        }
    }
}

impl RenderLayer {
    pub fn add_node(&mut self, render_node: RenderNode, mark_id: MarkId) {
        let nodes = self.nodes.entry(mark_id).or_default();
        nodes.push(render_node);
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
        self.nodes.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn nodes(&self) -> impl Iterator<Item = (&MarkId, &Vec<RenderNode>)> {
        self.nodes.iter()
    }

    pub fn remove_nodes(&mut self, mark_id: MarkId) {
        self.nodes.shift_remove(&mark_id);
    }
}
