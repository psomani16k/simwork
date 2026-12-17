use crate::{
    application::events::{ConnectionHandle, SocketToApplication},
    node::events::SocketToNode,
};
use simwork_packet::Packet;
use simwork_util::address::{Endpoint, IpAddress};

/// Everything that can be delivered to a socket, grouped by who sent it.
pub enum SocketEvent {
    FromSelf(SocketToSelf),
    FromApplication(ApplicationToSocket),
    FromNode(NodeToSocket),
}

pub enum SocketToSelf {}

pub enum ApplicationToSocket {
    Connect(Endpoint),
    /// Closes one connection; socket must reply with `Disconnected` for it
    Close(ConnectionHandle),
    Bind(Endpoint),
    /// Closes all connections on the endpoint; socket must reply `Disconnected` for each
    Unbind(Endpoint),
    /// (local, remote)
    BindAndConnect(Endpoint, Endpoint),
    Send(Vec<u8>, ConnectionHandle),
}

pub enum NodeToSocket {
    /// data, local, remote
    Data(Packet, IpAddress, IpAddress),
}

/// Everything a socket can produce, grouped by who receives it.
pub enum SocketOutput {
    ToSelf(SocketToSelf),
    ToApplication(SocketToApplication),
    ToNode(SocketToNode),
}
