use simwork_util::address::Endpoint;

use crate::{
    context::{
        bind::{BindId, BindLookup},
        connection::{ConnectionId, ConnectionMetadata},
        view::ViewCtx,
    },
    transport::id::TransportLayerId,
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

    pub fn new_connection(&mut self, bind: BindId, remote: Endpoint) -> ConnectionId {
        let id = self.next_id();
        let conn = ConnectionMetadata {
            id,
            remote,
            bind,
            local: todo!(),
            connected: false,
        };
        self.sim_ctx.connections.insert(id, conn);
        id
    }
}

impl BindLookup for TranCtx<'_> {
    fn requested_endpoint(&self, id: BindId) -> Option<Endpoint> {
        self.sim_ctx.binds.get(&id).map(|md| md.requested)
    }
}
