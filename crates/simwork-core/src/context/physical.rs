use crate::{context::view::ViewCtx, physical::id::PhysicalLayerId};

pub(crate) struct PhysicalContext {}

pub type PhyCtx<'a> = ViewCtx<'a, PhysicalLayerId>;

impl PhyCtx<'_> {
    fn ctx(&self) -> Option<&PhysicalContext> {
        self.sim_ctx.phy_ctx.get(&self.id())
    }
}
