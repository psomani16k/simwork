use super::connection::ConnectionBuffer;
use crate::{
    context::{
        bind::{BindId, BindLookup, BindState},
        callback::{CallbackId, CancelCallback},
        connection::{ConnectionId, ConnectionLookup, ConnectionMetadata},
        node::NodeId,
        view::ViewCtx,
    },
    network::events::{TransportToNetwork, TransportToNetworkSend},
    transport::{
        events::{IpPair, TransportLayerOutput},
        id::TransportLayerId,
    },
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpAddress},
    protocols::{NetworkLayerProtocol, TransportLayerProtocol},
};

pub struct TransportLayerContext {
    node: NodeId,
}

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
        let trans_id = self.id();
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
            assert!(
                bind_md.transport == Some(trans_id),
                "Tried to connect using another transport's bind"
            );
            bind_md.connections.insert(id);
        }
        self.sim_ctx.connections.insert(id, conn);
        id
    }

    pub fn remote_for_conn(&mut self, conn: ConnectionId) -> Option<Endpoint> {
        self.sim_ctx.connections.get(&conn).map(|md| md.remote)
    }

    pub fn has_network(&self, network_protocol: NetworkLayerProtocol) -> bool {
        let node = self.ctx().node;
        self.sim_ctx
            .node(node)
            .network_id_from_protocol(network_protocol)
            .is_some()
    }

    pub fn send_to_network_for_conn(
        &self,
        packet: Packet,
        conn: ConnectionId,
        transport_proto: TransportLayerProtocol,
    ) -> Result<TransportLayerOutput, Packet> {
        let local = self.local_endpoint_from_conn(conn);
        let remote = self.remote_endpoint_from_conn(conn);
        let proto = remote.ip().network_layer_protocol();
        match self.has_network(proto) {
            true => Ok(TransportLayerOutput::ToNetwork(TransportToNetwork::Send(
                TransportToNetworkSend {
                    packet,
                    ips: IpPair {
                        local: local.ip(),
                        remote: remote.ip(),
                    },
                    proto: transport_proto,
                },
            ))),
            false => Err(packet),
        }
    }

    pub fn send_to_network_with_ip_pair(
        &self,
        packet: Packet,
        ips: IpPair,
        transport_proto: TransportLayerProtocol,
    ) -> Result<TransportLayerOutput, Packet> {
        let proto = ips.remote.network_layer_protocol();
        match self.has_network(proto) {
            true => Ok(TransportLayerOutput::ToNetwork(TransportToNetwork::Send(
                TransportToNetworkSend {
                    packet,
                    ips,
                    proto: transport_proto,
                },
            ))),
            false => Err(packet),
        }
    }
}

impl CancelCallback for TranCtx<'_> {
    fn cancel_callback(&mut self, id: CallbackId) {
        self.sim_ctx.cancel_callback(id);
    }
}

impl BindLookup for TranCtx<'_> {
    fn requested_endpoint(&self, id: BindId) -> Option<Endpoint> {
        self.sim_ctx.binds.get(&id).map(|md| md.requested)
    }
}

impl ConnectionLookup for TranCtx<'_> {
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
