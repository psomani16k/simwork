use crate::{context::Ctx, node::id::NodeId};

pub(crate) struct NodeContext {}

pub type NodeCtx<'a> = Ctx<'a, NodeId>;

impl NodeCtx<'_> {
    fn ctx(&self) -> Option<&NodeContext> {
        self.sim_ctx.node_ctx.get(&self.id)
    }
}
