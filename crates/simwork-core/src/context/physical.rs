use crate::{context::view::ViewCtx, physical::id::PhysicalLayerId};

pub(crate) struct ChannelContext {}

pub type ChanCtx<'a> = ViewCtx<'a, PhysicalLayerId>;

impl ChanCtx<'_> {
    fn ctx(&self) -> Option<&ChannelContext> {
        self.sim_ctx.phy_ctx.get(&self.id())
    }
}
