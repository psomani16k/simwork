use crate::{context::view::ViewCtx, network::id::NetworkLayerId};

pub(crate) struct NetworkLayerContext {}

pub type NetCtx<'a> = ViewCtx<'a, NetworkLayerId>;

impl NetCtx<'_> {
    fn ctx(&self) -> Option<&NetworkLayerContext> {
        self.sim_ctx.net_ctx.get(&self.id())
    }
}
