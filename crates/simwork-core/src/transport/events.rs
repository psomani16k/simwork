use crate::{
    application::{
        events::TransportToApplication,
        handles::{Connected, ConnectionHandle, Disconnected},
        id::ApplicationLayerId,
    },
    context::bind::BindId,
    network::{events::TransportToNetwork, id::NetworkLayerId},
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpAddress},
    id::CallbackId,
};

/// Everything that can be delivered to a socket, grouped by who sent it.
pub enum TransportLayerEvent {
    FromSelf(TransportToSelf),
    FromApplication(ApplicationLayerId, ApplicationToTransport),
    FromNetwork(NetworkLayerId, NetworkToTransport),
}

pub enum TransportToSelf {
    Callback(CallbackId),
}

pub enum ApplicationToTransport {
    /// socket()+bind(); `None` picks an ephemeral port
    Bind(Endpoint),
    /// listens for incoming connections
    Listen(BindId),
    /// connect to a remote endpoint
    Connect(BindId, ConnectionHandle<Disconnected>, Endpoint),
    /// send data to a connection handle
    Send(ConnectionHandle<Connected>, Vec<u8>),
    /// socket must reply `Disconnected`
    Close(ConnectionHandle<Connected>),
    /// socket must reply `Disconnected` for each connection
    Unbind(BindId),
}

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
