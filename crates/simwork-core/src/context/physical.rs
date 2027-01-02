use std::collections::BTreeSet;

use crate::{
    context::{node::NodeId, view::ViewCtx},
    link::id::LinkLayerId,
    physical::id::PhysicalLayerId,
};

pub struct PhysicalContext {
    links: BTreeSet<LinkLayerId>,
}

pub type PhyCtx<'a> = ViewCtx<'a, PhysicalLayerId>;

impl PhyCtx<'_> {
    fn ctx(&self) -> &PhysicalContext {
        self.sim_ctx.phy_ctx.get(&self.id()).expect("Exists")
    }

    fn ctx_mut(&mut self) -> &mut PhysicalContext {
        self.sim_ctx.phy_ctx.get_mut(&self.id()).expect("Exists")
    }

    pub fn has_link(&self, id: LinkLayerId) -> bool {
        self.ctx().links.contains(&id)
    }

    pub fn node_from_link(&self, id: LinkLayerId) -> NodeId {
        self.sim_ctx.link_ctx.get(&id).expect("Exists").node
    }

    pub fn links_other_than(&self, source: LinkLayerId) -> Vec<LinkLayerId> {
        self.ctx()
            .links
            .iter()
            .copied()
            .filter(|&id| id != source)
            .collect()
    }

    pub fn node_positin(&self, id: NodeId) {
        todo!()
    }
}
