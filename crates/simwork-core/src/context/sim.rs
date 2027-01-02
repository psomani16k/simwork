use simwork_util::{address::Endpoint, id::Id, size::Size};
use std::collections::{HashMap, HashSet};

use simwork_util::{duration::Duration, id::IdGenerator, time::SimTime};

use crate::{
    application::id::ApplicationLayerId,
    context::{
        application::ApplicationLayerContext,
        bind::{BindId, BindMetadata, BindState},
        callback::CallbackId,
        connection::{ConnectionBuffer, ConnectionId, ConnectionMetadata},
        link::{LinkLayerContext, SendState},
        network::NetworkLayerContext,
        node::{Node, NodeId},
        physical::PhysicalContext,
        transport::TransportLayerContext,
    },
    event::EventId,
    link::id::LinkLayerId,
    network::id::NetworkLayerId,
    physical::id::PhysicalLayerId,
    transport::id::TransportLayerId,
};

#[derive(Default)]
pub struct SimCtx {
    pub id_generator: IdGenerator,
    pub now: SimTime,

    pub nodes: HashMap<NodeId, Node>,

    pub binds: HashMap<BindId, BindMetadata>,
    pub connections: HashMap<ConnectionId, ConnectionMetadata>,

    pub callbacks: HashMap<CallbackId, EventId>,

    pub pending_cancellation: HashSet<EventId>,

    pub app_ctx: HashMap<ApplicationLayerId, ApplicationLayerContext>,
    pub tran_ctx: HashMap<TransportLayerId, TransportLayerContext>,
    pub net_ctx: HashMap<NetworkLayerId, NetworkLayerContext>,
    pub link_ctx: HashMap<LinkLayerId, LinkLayerContext>,
    pub phy_ctx: HashMap<PhysicalLayerId, PhysicalContext>,
}

impl SimCtx {
    pub(crate) fn next_id<T: From<Id>>(&mut self) -> T {
        self.id_generator.next()
    }

    pub fn now(&self) -> SimTime {
        self.now
    }

    pub fn forward_clock_by_duration(&mut self, duration: Duration) {
        self.now += duration
    }

    /// panics if provided timestamp is strictly in the past
    pub fn forward_clock_to_timestamp(&mut self, timestamp: SimTime) {
        assert!(
            self.now <= timestamp,
            "tried to take timestamp to a past value!"
        );
        self.now = timestamp;
    }

    // lookups

    pub fn node(&self, id: NodeId) -> &Node {
        // this invariance should be held. There should be no way of creating a node without it
        // being registered in the ctx.
        self.nodes.get(&id).expect("Node for a given id exists")
    }

    pub fn channel_for(&self, id: LinkLayerId) -> PhysicalLayerId {
        self.link_ctx.get(&id).expect("Exists").physical
    }

    // link send state

    pub fn set_sending(&mut self, id: LinkLayerId) {
        let link = self.link_ctx.get_mut(&id).expect("Exists");
        assert!(
            link.send_state == SendState::Requested,
            "Tried to send a frame that was not requested in this callback"
        );
        link.send_state = SendState::Sending;
    }

    pub fn reset_requested(&mut self, id: LinkLayerId) {
        let link = self.link_ctx.get_mut(&id).expect("Exists");
        if link.send_state == SendState::Requested {
            link.send_state = SendState::Sendable;
        }
    }

    pub fn set_sendable(&mut self, id: LinkLayerId) {
        let link = self.link_ctx.get_mut(&id).expect("Exists");
        assert!(
            link.send_state == SendState::Sending,
            "Got ReadyToTransmit for a link that is not sending"
        );
        link.send_state = SendState::Sendable;
    }

    // callbacks

    pub fn register_callback(&mut self, callback: CallbackId, event: EventId) {
        let old = self.callbacks.insert(callback, event);
        assert!(old.is_none(), "CallbackId is already scheduled");
    }

    pub fn forget_callback(&mut self, callback: CallbackId) {
        self.callbacks.remove(&callback);
    }

    pub fn cancel_callback(&mut self, callback: CallbackId) {
        if let Some(event) = self.callbacks.remove(&callback) {
            self.pending_cancellation.insert(event);
        }
    }

    // binds

    pub fn set_bind_bound(&mut self, id: BindId, trans_id: TransportLayerId, assigned: Endpoint) {
        let md = self
            .binds
            .get_mut(&id)
            .expect("A Bind should exist if it is being registered");
        assert!(md.assigned.is_none(), "Tried to register a bind twice");
        assert!(
            md.transport == trans_id,
            "Tried to register another transport's bind"
        );
        assert!(md.state == BindState::Unbound);
        md.assigned = Some(assigned);
        md.state = BindState::Bound
    }

    pub fn set_bind_failed(&mut self, id: BindId) {
        let md = self
            .binds
            .get_mut(&id)
            .expect("A Bind should exist if it is being registered");
        assert!(md.state == BindState::Unbound);
        md.state = BindState::Failed;
    }

    pub fn set_bind_unbound(&mut self, id: BindId) {
        let md = self
            .binds
            .get_mut(&id)
            .expect("A Bind should exist if it is being registered");
        assert!(md.state == BindState::Bound);
        md.state = BindState::Unbound;
        if md.connections.is_empty() {
            self.forget_bind(id);
        }
    }

    pub fn forget_bind(&mut self, id: BindId) {
        assert!(self.binds.contains_key(&id));
        let md = self.binds.get(&id).unwrap();
        assert!(md.state == BindState::Failed || md.state == BindState::Unbound);
        self.binds.remove(&id);
    }

    pub fn transport_for_bind(&self, id: BindId) -> Option<TransportLayerId> {
        self.binds.get(&id).map(|md| md.transport)
    }

    pub fn application_for_bind(&self, id: BindId) -> Option<ApplicationLayerId> {
        self.binds.get(&id).map(|md| md.application)
    }

    pub fn requested_endpoint_for_bind(&self, id: BindId) -> Option<Endpoint> {
        self.binds.get(&id).map(|md| md.requested)
    }

    pub fn is_bound(&self, id: BindId) -> bool {
        self.binds
            .get(&id)
            .map(|md| md.state == BindState::Bound)
            .unwrap_or(false)
    }

    // connection

    pub fn set_conn_connected(&mut self, id: ConnectionId) {
        let md = self
            .connections
            .get_mut(&id)
            .expect("A conn should exist if it is being set connected");
        md.connected = true;
    }

    pub fn set_conn_disconnected(&mut self, id: ConnectionId) {
        let md = self
            .connections
            .get_mut(&id)
            .expect("A conn should exist if it is being set connected");
        md.connected = false;
    }

    pub fn forget_conn(&mut self, id: ConnectionId) {
        assert!(
            self.connections.contains_key(&id),
            "Tried to remove a connection that doesn't exist"
        );
        let md = self.connections.remove(&id).unwrap();
        let bind_md = self
            .binds
            .get_mut(&md.bind)
            .expect("Bind should exist for a connection that is in removal");
        bind_md.connections.remove(&id);
        if bind_md.connections.is_empty() && bind_md.state == BindState::Unbound {
            self.forget_bind(md.bind);
        }
    }

    pub fn unregister_conn(&mut self, id: ConnectionId) {
        assert!(self.connections.contains_key(&id));
        self.connections.remove(&id);
    }

    pub fn application_for_conn(&self, conn: ConnectionId) -> Option<ApplicationLayerId> {
        let bind = self.connections.get(&conn).map(|md| md.bind)?;
        self.application_for_bind(bind)
    }

    pub fn transport_for_conn(&self, conn: ConnectionId) -> Option<TransportLayerId> {
        let bind = self.connections.get(&conn).map(|md| md.bind)?;
        self.transport_for_bind(bind)
    }

    pub fn add_buffer_size(&mut self, conn: ConnectionId, size: Size, accept_partial: bool) {
        let md = self
            .connections
            .get_mut(&conn)
            .expect("Sendable on a connection that is already forgotten");
        let new_size = match (&md.buffer, accept_partial) {
            (ConnectionBuffer::Full, true) => ConnectionBuffer::PartialAccept(size),
            (ConnectionBuffer::Full, false) => ConnectionBuffer::CompleteAccept(size),
            (ConnectionBuffer::PartialAccept(old), true) => {
                ConnectionBuffer::PartialAccept(*old + size)
            }
            (ConnectionBuffer::CompleteAccept(old), false) => {
                ConnectionBuffer::CompleteAccept(*old + size)
            }
            (ConnectionBuffer::PartialAccept(_), false) => {
                panic!("Tried to add non-partial size to partial connection buffer")
            }
            (ConnectionBuffer::CompleteAccept(_), true) => {
                panic!("Tried to add partial size to non-partial connection buffer")
            }
        };
        md.buffer = new_size;
    }
}
