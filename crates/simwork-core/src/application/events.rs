use crate::{
    application::handles::{Connected, ConnectionHandle, Disconnected},
    context::bind::BindId,
    transport::events::ApplicationToTransport,
};
use simwork_util::{address::Endpoint, id::CallbackId, size::Size};

/// Everything that can be delivered to an application, grouped by who sent it.
pub enum ApplicationEvent {
    FromSelf(ApplicationToSelf),
    FromSim(SimToApplication),
    /// (sending socket, event)
    FromTransport(TransportToApplication),
}

pub enum SimToApplication {
    Start,
    Stop,
}

#[derive(Debug)]
pub enum ApplicationToSelf {
    Callback(CallbackId),
    Error(ApplicationErr),
}

#[derive(Debug)]
pub enum TransportToApplication {
    /// reply to `Bind`
    Bound(BindId, Endpoint),
    /// reply to `Connect`; (bind, new conn, remote)
    Connected(BindId, Endpoint),
    /// incoming connection on a listening bind; (bind, new conn, remote)
    Accepted(BindId, Endpoint),
    /// always the last event for a conn
    Disconnected(ConnectionHandle<Disconnected>),
    Writable(ConnectionHandle<Connected>, Size),
    Received(ConnectionHandle<Connected>, Vec<u8>),
    /// (bind, sender, data)
    Error(Option<BindId>, ApplicationErr),
}

#[derive(Debug)]
pub enum ApplicationErr {
    /// returns the unbound handle so the app can retry
    EndpointInUse(BindId, Endpoint),
    /// ephemeral bind found no free port
    NoPortAvailable(BindId),
    /// bind IP isn't local
    AddressNotAvailable(BindId, Endpoint),
    /// EACCES, e.g. privileged port
    PermissionDenied(BindId, Endpoint),
    /// EMFILE: per-process limit
    TooManyOpenFiles(BindId),
    /// ENFILE: system-wide limit
    FileTableFull(BindId),
    /// a queued conn died before accept
    ConnectionAborted(BindId),
    /// UDP send with no destination
    DestinationRequired(BindId),
    /// EBADF
    BadHandle(BindId),
    /// ENOTSOCK
    NotSocket(BindId),
    /// EINVAL
    InvalidArgument(BindId),
    /// EOPNOTSUPP
    NotSupported,
    /// no route to host; conn is dead
    HostUnreachable(ConnectionHandle<Disconnected>),
    /// no route to network; conn is dead
    NetworkUnreachable(ConnectionHandle<Disconnected>),
    /// nothing listening at the remote; conn is dead
    Refused(ConnectionHandle<Disconnected>),
    /// peer sent RST; conn is dead
    Reset(ConnectionHandle<Disconnected>),
    /// retries or keepalives gave up; conn is dead
    TimedOut(ConnectionHandle<Disconnected>),
    /// send on a broken conn; conn is dead
    BrokenPipe(ConnectionHandle<Disconnected>),
    /// conn is not connected
    NotConnected(ConnectionHandle<Disconnected>),
    /// connect has started
    InProgress(ConnectionHandle<Disconnected>),
    /// connect already pending
    AlreadyConnecting(ConnectionHandle<Disconnected>),
    /// connect on a connected conn
    AlreadyConnected(ConnectionHandle<Connected>),
    /// EAGAIN / EWOULDBLOCK
    WouldBlock(ConnectionHandle<Connected>),
    /// datagram not sent; conn stays open
    MessageTooBig(ConnectionHandle<Connected>),
    /// kernel output queue is full
    NoBufferSpace(ConnectionHandle<Connected>),
    /// local network is down
    NetworkDown(ConnectionHandle<Connected>),
    /// EINTR
    Interrupted(ConnectionHandle<Connected>),
}

/// Everything an application can produce, grouped by who receives it.
pub enum ApplicationOutput {
    ToTransport(ApplicationToTransport),
    ToSelf(ApplicationToSelf),
}
