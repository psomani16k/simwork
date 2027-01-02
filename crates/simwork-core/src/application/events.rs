use crate::{
    context::{bind::BindId, callback::CallbackId, connection::ConnectionId},
    transport::events::ApplicationToTransport,
};
use simwork_util::{address::Endpoint, size::Size};

/// Everything that can be delivered to an application, grouped by who sent it.
#[derive(Debug)]
pub enum ApplicationEvent {
    FromSelf(ApplicationToSelf),
    FromSim(SimToApplication),
    /// (sending socket, event)
    FromTransport(TransportToApplication),
}

#[derive(Debug)]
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
    /// once after `Connected`/`Accepted`, then whenever space is freed
    Sendable {
        conn: ConnectionId,
        /// space freed since the last one, not the total
        freed: Size,
        /// whether part of the data can be taken; false for datagrams
        partial: bool,
    },
    Received(ConnectionId, Vec<u8>),
    /// (bind, sender, data)
    Error(ApplicationErr),
}

/// Grouped by what failed. An error never ends a connection by itself, only `Disconnected` does
#[derive(Debug)]
pub enum ApplicationErr {
    Bind(BindId, BindErr),
    Connection(ConnectionId, ConnectionErr),
}

#[derive(Debug)]
pub enum BindErr {
    /// a failed bind stays failed; retry with a new `BindId`
    EndpointInUse(Endpoint),
    /// ephemeral bind found no free port
    NoPortAvailable,
    /// bind IP isn't local
    AddressNotAvailable(Endpoint),
    /// the transport refuses the request; a missing one is `None` from `new_bind`
    NotSupported,
    /// request on a bind that isn't bound
    BadBind,
}

#[derive(Debug)]
pub enum ConnectionErr {
    /// the conn is gone or its bind isn't bound; only the application wrapper reports this
    BadConnection,
    /// send on a conn that isn't connected
    NotConnected,
    /// no route to the remote's network
    NetworkUnreachable,
    /// the remote's network was reached, but not the host
    HostUnreachable,
    /// nothing listening at the remote
    Refused,
    /// peer sent RST
    Reset,
    /// retries or keepalives gave up
    TimedOut,
    /// datagram too large, not sent
    MessageTooBig,
}

/// Everything an application can produce, grouped by who receives it.
pub enum ApplicationOutput {
    ToTransport(ApplicationToTransport),
    ToSelf(ApplicationToSelf),
}
