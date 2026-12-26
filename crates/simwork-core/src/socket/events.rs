use crate::{
    application::{
        events::SocketToApplication,
        handles::{Connected, ConnectionHandle, Disconnected},
        id::ApplicationId,
    },
    node::{events::SocketToNode, id::NodeId},
    socket::handles::{BindHandle, Bound, Unbound},
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpAddress},
    id::CallbackId,
    size::Size,
};

/// Everything that can be delivered to a socket, grouped by who sent it.
pub enum SocketEvent {
    FromSelf(SocketToSelf),
    FromApplication(ApplicationId, ApplicationToSocket),
    FromNode(NodeId, NodeToSocket),
}

pub enum SocketToSelf {
    Callback(CallbackId),
}

pub enum ApplicationToSocket {
    /// socket()+bind(); `None` picks an ephemeral port
    Bind(BindHandle<Unbound>, Endpoint),
    /// listens for incoming connections
    Listen(BindHandle<Bound>),
    /// connect to a remote endpoint
    Connect(BindHandle<Bound>, ConnectionHandle<Disconnected>, Endpoint),
    /// send data to a connection handle
    Send(ConnectionHandle<Connected>, Vec<u8>),
    /// socket must reply `Disconnected`
    Close(ConnectionHandle<Connected>),
    /// socket must reply `Disconnected` for each connection
    Unbind(BindHandle<Bound>),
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
