use crate::socket::{events::ApplicationToSocket, id::SocketId};
use simwork_util::{address::Endpoint, duration::Duration, id::CallbackId, size::Size};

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
    /// (handle, status, local, remote)
    ConnectionStatus(ConnectionHandle, ConnectionStatus, Endpoint, Endpoint),
    Writable(ConnectionHandle, Size),
    Data(ConnectionHandle, Vec<u8>),
    Error(ConnectionHandle, SocketError),
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub enum ConnectionStatus {
    Connected,
    Disconnected,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct ConnectionHandle(u64);

impl From<u64> for ConnectionHandle {
    fn from(value: u64) -> Self {
        ConnectionHandle(value)
    }
}

pub enum SocketError {}

/// Everything an application can produce, grouped by who receives it.
pub enum ApplicationOutput {
    ToSocket(ApplicationToSocket),
    ToSelf(ApplicationToSelf),
}
