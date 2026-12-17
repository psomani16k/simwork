use crate::{channel::id::ChannelId, context::Ctx};

pub(crate) struct ChannelContext {}

pub type ChanCtx<'a> = Ctx<'a, ChannelId>;

impl ChanCtx<'_> {
    fn ctx(&self) -> Option<&ChannelContext> {
        self.sim_ctx.chan_ctx.get(&self.id)
    }
}
