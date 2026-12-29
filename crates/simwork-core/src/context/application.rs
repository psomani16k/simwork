use simwork_util::address::Endpoint;

use crate::{
    application::id::ApplicationLayerId,
    context::{bind::BindLookup, view::ViewCtx},
};

use super::bind::BindId;

#[derive(Default)]
pub(crate) struct ApplicationLayerContext {}

pub type AppCtx<'a> = ViewCtx<'a, ApplicationLayerId>;

impl AppCtx<'_> {
    /// Metadata for `conn`; panics if it belongs to another app.
    fn ctx(&self) -> &ApplicationLayerContext {
        self.sim_ctx.app_ctx.get(&self.id()).expect("Exists")
    }

    fn ctx_mut(&mut self) -> &mut ApplicationLayerContext {
        self.sim_ctx.app_ctx.get_mut(&self.id()).expect("Exists")
    }
}

impl BindLookup for AppCtx<'_> {
    fn connected_endpoint(&self, id: BindId) -> Option<Endpoint> {
        self.sim_ctx.binds.get(&id).map(|md| md.endpoint)
    }
}
