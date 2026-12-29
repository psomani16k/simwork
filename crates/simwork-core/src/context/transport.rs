use simwork_util::address::Endpoint;

use crate::{
    context::{
        bind::{BindId, BindLookup},
        view::ViewCtx,
    }, transport::id::TransportLayerId,
};

pub struct TransportLayerContext {}

pub type TranCtx<'a> = ViewCtx<'a, TransportLayerId>;

impl TranCtx<'_> {
    /// Metadata for `conn`; panics if it belongs to another app.
    fn ctx(&self) -> &TransportLayerContext {
        self.sim_ctx.tran_ctx.get(&self.id()).expect("Exists")
    }

    fn ctx_mut(&mut self) -> &mut TransportLayerContext {
        self.sim_ctx.tran_ctx.get_mut(&self.id()).expect("Exists")
    }
}

impl BindLookup for TranCtx<'_> {
    fn connected_endpoint(&self, id: BindId) -> Option<Endpoint> {
        self.sim_ctx.binds.get(&id).map(|md| md.endpoint)
    }
}
