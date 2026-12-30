use std::collections::HashSet;

use simwork_util::address::Endpoint;

use crate::{
    application::id::ApplicationLayerId,
    context::{
        bind::{BindLookup, BindMetadata, BindState},
        callback::CancelCallback,
        connection::{ConnectionId, ConnectionLookup, ConnectionMetadata},
        view::ViewCtx,
    },
};

use super::{bind::BindId, callback::CallbackId};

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

    pub fn new_bind(&mut self, ep: Endpoint) -> BindId {
        let id = self.next_id();
        let bind = BindMetadata {
            id: id,
            transport: None,
            application: self.id(),
            requested: ep,
            assigned: None,
            state: BindState::Unbound,
            connections: HashSet::new(),
        };
        self.sim_ctx.binds.insert(id, bind);
        id
    }

    pub fn new_connection(&self, bind: BindId, remote: Endpoint) -> ConnectionId {
        let id = self.next_id();
        let conn = ConnectionMetadata {
            id,
            remote,
            bind,
            // comes from the network layer's ctx; fill in with the transport <-> network work
            local: todo!(),
            connected: false,
        };
        {
            let bind_md = self
                .sim_ctx
                .binds
                .get_mut(&bind)
                .expect("Connection creation needs an active bind");
            assert!(
                bind_md.state == BindState::Bound,
                "Tried to connect using an unbound bind"
            );
            bind_md.connections.insert(id);
        }
        self.sim_ctx.connections.insert(id, conn);
        id
    }
}

impl CancelCallback for AppCtx<'_> {
    fn cancel_callback(&mut self, id: CallbackId) {
        self.sim_ctx.cancel_callback(id);
    }
}

impl BindLookup for AppCtx<'_> {
    fn requested_endpoint(&self, id: BindId) -> Option<Endpoint> {
        self.sim_ctx.binds.get(&id).map(|md| md.requested)
    }
}

impl ConnectionLookup for AppCtx<'_> {
    fn bind_from_conn(&self, conn: ConnectionId) -> BindId {
        self.sim_ctx
            .connections
            .get(&conn)
            .map(|md| md.bind)
            .expect("Cannot have an active connection without an bind")
    }

    fn local_endpoint_from_conn(&self, conn: ConnectionId) -> Endpoint {
        self.sim_ctx
            .connections
            .get(&conn)
            .map(|md| md.local)
            .expect("No call to this function after connection is removed")
    }

    fn remote_endpoint_from_conn(&self, conn: ConnectionId) -> Endpoint {
        self.sim_ctx
            .connections
            .get(&conn)
            .map(|md| md.remote)
            .expect("No call to this function after connection is removed")
    }

    fn is_connected(&self, conn: ConnectionId) -> bool {
        self.sim_ctx
            .connections
            .get(&conn)
            .map(|md| md.connected)
            .expect("No call to this function after connection is removed")
    }
}
