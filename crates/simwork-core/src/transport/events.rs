use crate::{
    application::{events::TransportToApplication, id::ApplicationLayerId},
    context::{bind::BindId, connection::ConnectionId},
    network::{events::TransportToNetwork, id::NetworkLayerId},
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpAddress},
    id::CallbackId,
};

/// Everything that can be delivered to a socket, grouped by who sent it.
#[derive(Debug)]
pub enum TransportLayerEvent {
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
    Send(ConnectionId, Vec<u8>),
    /// socket must reply `Disconnected`
    Disconnect(ConnectionId),
    /// socket must reply `Disconnected` for each connection
    Unbind(BindId),
}

#[derive(Debug)]
pub enum NetworkToTransport {
    /// data, local, remote
    Data(Packet, IpAddress, IpAddress),
}

/// Everything a socket can produce, grouped by who receives it.
pub enum TransportOutput {
    ToSelf(TransportToSelf),
    ToApplication(TransportToApplication),
    ToNetwork(TransportToNetwork),
}
