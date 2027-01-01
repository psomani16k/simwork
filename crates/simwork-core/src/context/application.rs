use std::collections::{HashSet, VecDeque};

use simwork_util::{address::Endpoint, duration::Duration, size::Size};

use crate::{
    application::{events::ApplicationOutput, id::ApplicationLayerId},
    context::{
        bind::{BindLookup, BindMetadata, BindState},
        connection::{ConnectionId, ConnectionLookup, ConnectionMetadata},
        node::NodeId,
        view::ViewCtx,
    },
    transport::events::{ApplicationToTransport, SendRequest},
};

use super::{bind::BindId, connection::ConnectionBuffer};

pub struct ApplicationLayerContext {
    node: NodeId,
}

impl ApplicationLayerContext {
    pub fn new(node: NodeId) -> Self {
        Self { node }
    }
}

pub type AppCtx<'a> = ViewCtx<'a, ApplicationLayerId>;

impl AppCtx<'_> {
    /// Metadata for `conn`; panics if it belongs to another app.
    fn ctx(&self) -> &ApplicationLayerContext {
        self.sim_ctx.app_ctx.get(&self.id()).expect("Exists")
    }

    fn ctx_mut(&mut self) -> &mut ApplicationLayerContext {
        self.sim_ctx.app_ctx.get_mut(&self.id()).expect("Exists")
    }

    /// Takes what fits from the front of `data`, the rest stays there.
    /// `None` if nothing was taken
    #[must_use = "the buffer space is already used up; return this from the callback"]
    pub fn send_event(
        &mut self,
        conn: ConnectionId,
        data: &mut VecDeque<u8>,
        delay: Duration,
    ) -> Option<(Duration, ApplicationOutput)> {
        let conn_md = self.sim_ctx.connections.get_mut(&conn)?;
        let len = match conn_md.buffer {
            ConnectionBuffer::Full => 0,
            ConnectionBuffer::PartialAccept(space) => data.len().min(space.as_bytes() as usize),
            // all or nothing, a datagram is never split
            ConnectionBuffer::CompleteAccept(space) if data.len() as u64 > space.as_bytes() => 0,
            ConnectionBuffer::CompleteAccept(_) => data.len(),
        };
        if len == 0 {
            return None;
        }

        let taken = Size::from_bytes(len as u32);
        conn_md.buffer = match conn_md.buffer {
            ConnectionBuffer::PartialAccept(space) if space > taken => {
                ConnectionBuffer::PartialAccept(space - taken)
            }
            ConnectionBuffer::CompleteAccept(space) if space > taken => {
                ConnectionBuffer::CompleteAccept(space - taken)
            }
            _ => ConnectionBuffer::Full,
        };

        let data = data.drain(..len).collect();
        let request = ApplicationToTransport::Send(SendRequest { conn, data });
        Some((delay, ApplicationOutput::ToTransport(request)))
    }

    pub fn sendable_space(&self, conn: ConnectionId) -> Size {
        if let Some(c) = self.sim_ctx.connections.get(&conn) {
            match c.buffer {
                ConnectionBuffer::Full => Size::ZERO,
                ConnectionBuffer::PartialAccept(size) => size,
                ConnectionBuffer::CompleteAccept(size) => size,
            }
        } else {
            Size::ZERO
        }
    }

    pub fn new_bind(&mut self, ep: Endpoint) -> Option<BindId> {
        let trans = self
            .sim_ctx
            .node(self.ctx().node)
            .transport_id_from_port(ep.port())?;
        let id = self.next_id();
        let bind = BindMetadata {
            id: id,
            transport: trans,
            application: self.id(),
            requested: ep,
            assigned: None,
            state: BindState::Unbound,
            connections: HashSet::new(),
        };
        self.sim_ctx.binds.insert(id, bind);
        Some(id)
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
            buffer: ConnectionBuffer::Full,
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
