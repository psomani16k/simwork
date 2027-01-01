use crate::{
    application::{events::TransportToApplication, id::ApplicationLayerId},
    context::{bind::BindId, callback::CallbackId, connection::ConnectionId},
    network::{events::TransportToNetwork, id::NetworkLayerId},
};
use simwork_packet::Packet;
use simwork_util::address::IpAddress;

/// Everything that can be delivered to a socket, grouped by who sent it.
#[derive(Debug)]
pub enum TransportEvent {
    FromSelf(TransportToSelf),
    FromApplication(ApplicationLayerId, ApplicationToTransport),
    FromNetwork(NetworkLayerId, NetworkToTransport),
}

#[derive(Debug)]
pub enum TransportToSelf {
    Callback(CallbackId),
}

#[derive(Debug)]
pub enum ApplicationToTransport {
    /// socket()+bind(); `None` picks an ephemeral port
    Bind(BindId),
    /// listens for incoming connections
    Listen(BindId),
    /// connect to a remote endpoint
    Connect(ConnectionId),
    /// send data to a connection handle
    Send(SendRequest),
    /// socket must reply `Disconnected`
    Disconnect(ConnectionId),
    /// socket must reply `Disconnected` for each connection
    Unbind(BindId),
}

/// Only the core can create one, apps get it from `AppCtx::send_event`
#[derive(Debug)]
pub struct SendRequest {
    pub(crate) conn: ConnectionId,
    pub(crate) data: Vec<u8>,
}

impl SendRequest {
    pub fn conn(&self) -> ConnectionId {
        self.conn
    }

    pub fn data(&self) -> &[u8] {
        &self.data
    }
}

#[derive(Debug)]
pub enum NetworkToTransport {
    Data(NetworkToTransportSend),
    Error(NetworkToTransportErr),
}

#[derive(Debug)]
pub struct NetworkToTransportSend {
    pub(crate) packet: Packet,
    pub(crate) ips: IpPair,
}

#[derive(Debug)]
pub enum NetworkToTransportErr {}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct IpPair {
    pub local: IpAddress,
    pub remote: IpAddress,
}

/// Everything a socket can produce, grouped by who receives it.
pub enum TransportLayerOutput {
    ToSelf(TransportToSelf),
    ToApplication(TransportToApplication),
    ToNetwork(TransportToNetwork),
}
