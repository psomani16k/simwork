use crate::{
    application::handles::ConnectionHandle,
    socket::{
        events::ApplicationToSocket,
        handles::{BindHandle, Bound, Unbound},
        id::SocketId,
    },
};
use simwork_util::{address::Endpoint, id::CallbackId, size::Size};

/// Everything that can be delivered to an application, grouped by who sent it.
pub enum ApplicationEvent {
    FromSelf(ApplicationToSelf),
    FromSim(SimToApplication),
    /// (sending socket, event)
    FromSocket(SocketId, SocketToApplication),
}

pub enum SimToApplication {
    Start,
    Stop,
}

pub enum ApplicationToSelf {
    Callback(CallbackId),
}

pub enum SocketToApplication {
    /// reply to `Bind`
    Bound(BindHandle<Bound>, Endpoint),
    /// reply to `Connect`; (bind, new conn, remote)
    Connected(BindHandle<Bound>, ConnectionHandle, Endpoint),
    /// incoming connection on a listening bind; (bind, new conn, remote)
    Accepted(BindHandle<Bound>, ConnectionHandle, Endpoint),
    /// always the last event for a conn
    Disconnected(ConnectionHandle),
    Writable(ConnectionHandle, Size),
    Received(ConnectionHandle, Vec<u8>),
    /// (bind, sender, data)
    Error(SocketToApplicationErr),
}

pub enum SocketToApplicationErr {
    /// returns the unbound handle so the app can retry
    EndpointInUse(BindHandle<Unbound>, Endpoint),
    /// ephemeral bind found no free port
    NoPortAvailable(BindHandle<Unbound>),
    Unreachable(BindHandle<Bound>),
}

/// Everything an application can produce, grouped by who receives it.
pub enum ApplicationOutput {
    ToSocket(ApplicationToSocket),
    ToSelf(ApplicationToSelf),
}
