use crate::{context::view::ViewCtx, link::id::LinkLayerId};

pub(crate) struct LinkLayerContext {}

pub type LinkCtx<'a> = ViewCtx<'a, LinkLayerId>;

impl LinkCtx<'_> {
    fn ctx(&self) -> Option<&LinkLayerContext> {
        self.sim_ctx.link_ctx.get(&self.id())
    }
}
