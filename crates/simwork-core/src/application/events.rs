use crate::{
    context::{bind::BindId, connection::ConnectionId},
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
    Connected(ConnectionId),
    /// incoming connection on a listening bind; (bind, new conn, remote)
    Accepted(ConnectionId),
    /// always the last event for a conn
    Disconnected(ConnectionId),
    Writable(ConnectionId, Size),
    Received(ConnectionId, Vec<u8>),
    /// (bind, sender, data)
    Error(ApplicationErr),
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
    /// a queued conn died before accept
    ConnectionAborted(BindId),
    /// UDP send with no destination
    DestinationRequired(BindId),
    /// EBADF
    BadHandle(BindId),
    /// EINVAL
    InvalidArgument(BindId),
    /// EOPNOTSUPP
    NotSupported(BindId),
    /// no route to host; conn is dead
    HostUnreachable(ConnectionId),
    /// no route to network; conn is dead
    NetworkUnreachable(ConnectionId),
    /// nothing listening at the remote; conn is dead
    Refused(ConnectionId),
    /// peer sent RST; conn is dead
    Reset(ConnectionId),
    /// retries or keepalives gave up; conn is dead
    TimedOut(ConnectionId),
    /// send on a broken conn; conn is dead
    BrokenPipe(ConnectionId),
    /// conn is not connected
    NotConnected(ConnectionId),
    /// connect has started
    InProgress(ConnectionId),
    /// connect already pending
    AlreadyConnecting(ConnectionId),
    /// connect on a connected conn
    AlreadyConnected(ConnectionId),
    /// EAGAIN / EWOULDBLOCK
    WouldBlock(ConnectionId),
    /// datagram not sent; conn stays open
    MessageTooBig(ConnectionId),
    /// kernel output queue is full
    NoBufferSpace(ConnectionId),
    /// local network is down
    NetworkDown(ConnectionId),
    /// EINTR
    Interrupted(ConnectionId),
}

/// Everything an application can produce, grouped by who receives it.
pub enum ApplicationOutput {
    ToTransport(ApplicationToTransport),
    ToSelf(ApplicationToSelf),
}
