//! Calls apps the way `ApplicationLayer` does, without a running simulator.

use simwork_core::{
    application::{
        events::{ApplicationOutput, ApplicationToSelf},
        id::ApplicationLayerId,
    },
    context::{
        application::AppCtx,
        bind::{BindId, BindMetadata, BindState},
        callback::CallbackId,
        connection::{ConnectionBuffer, ConnectionId, ConnectionMetadata},
        sim::SimCtx,
    },
    transport::{events::ApplicationToTransport, id::TransportLayerId},
};
use simwork_util::{
    address::{Endpoint, IpAddress, Ipv4Address, Port},
    duration::Duration,
    size::Size,
};
use std::collections::HashSet;

use crate::common::{Client, Output};

pub(crate) const TCP: Endpoint = endpoint(Port::Tcp(80));
pub(crate) const UDP: Endpoint = endpoint(Port::Udp(80));

const fn endpoint(port: Port) -> Endpoint {
    Endpoint::new(IpAddress::Ipv4(Ipv4Address::new([10, 0, 0, 1])), port)
}

/// An output that can be compared; `Send` keeps only the length
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(crate) enum Out {
    Bind(BindId),
    Listen(BindId),
    Connect(ConnectionId),
    Send(ConnectionId, usize),
    Disconnect(ConnectionId),
    Unbind(BindId),
    Callback(CallbackId),
}

pub(crate) fn outs(outputs: &[Output]) -> Vec<(Duration, Out)> {
    outputs
        .iter()
        .map(|(delay, output)| {
            let out = match output {
                ApplicationOutput::ToTransport(request) => match request {
                    ApplicationToTransport::Bind(id) => Out::Bind(*id),
                    ApplicationToTransport::Listen(id) => Out::Listen(*id),
                    ApplicationToTransport::Connect(id) => Out::Connect(*id),
                    ApplicationToTransport::Send(send) => Out::Send(send.conn(), send.data().len()),
                    ApplicationToTransport::Disconnect(id) => Out::Disconnect(*id),
                    ApplicationToTransport::Unbind(id) => Out::Unbind(*id),
                },
                ApplicationOutput::ToSelf(ApplicationToSelf::Callback(id)) => Out::Callback(*id),
                ApplicationOutput::ToSelf(ApplicationToSelf::Error(_)) => {
                    panic!("apps must not send themselves errors")
                }
            };
            (*delay, out)
        })
        .collect()
}

/// `out` with no delay
pub(crate) fn now(out: Out) -> (Duration, Out) {
    (Duration::ZERO, out)
}

/// The callback in `outputs` and its delay; panics unless there is exactly one
pub(crate) fn callback(outputs: &[Output]) -> (Duration, CallbackId) {
    let mut found = outs(outputs).into_iter().filter_map(|(delay, o)| match o {
        Out::Callback(id) => Some((delay, id)),
        _ => None,
    });
    let callback = found.next().expect("a callback");
    assert!(found.next().is_none(), "more than one callback");
    callback
}

/// The bytes of every `Send`, joined
pub(crate) fn sent(outputs: &[Output]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (_, output) in outputs {
        if let ApplicationOutput::ToTransport(ApplicationToTransport::Send(send)) = output {
            bytes.extend_from_slice(send.data());
        }
    }
    bytes
}

pub(crate) struct Harness {
    pub(crate) sim: SimCtx,
    app: ApplicationLayerId,
    transport: TransportLayerId,
}

impl Harness {
    pub(crate) fn new() -> Self {
        let sim = SimCtx::default();
        Self {
            app: sim.id_generator.next(),
            transport: sim.id_generator.next(),
            sim,
        }
    }

    pub(crate) fn ctx(&mut self) -> AppCtx<'_> {
        self.sim.view(self.app)
    }

    pub(crate) fn wait(&mut self, delay: Duration) {
        self.sim.forward_clock_by_duration(delay);
    }

    /// Answers the `Bind` in `outputs` like the transport wrapper does
    pub(crate) fn bind(&mut self, outputs: &[Output]) -> BindId {
        let [(Duration::ZERO, Out::Bind(bind))] = outs(outputs)[..] else {
            panic!("expected one Bind");
        };
        let requested = self.sim.requested_endpoint_for_bind(bind).unwrap();
        self.sim.set_bind_bound(bind, self.transport, requested);
        bind
    }

    /// With 10,000 bytes of send buffer
    pub(crate) fn connection(&mut self, bind: BindId, remote: Endpoint) -> ConnectionId {
        let id = self.sim.id_generator.next();
        let connection = ConnectionMetadata {
            id,
            local: self.sim.binds[&bind].requested,
            remote,
            bind,
            connected: true,
            buffer: ConnectionBuffer::Full,
        };
        self.sim.connections.insert(id, connection);
        self.set_space(id, 10_000);
        id
    }

    pub(crate) fn set_space(&mut self, conn: ConnectionId, bytes: u32) {
        let space = Size::from_bytes(bytes);
        let connection = self.sim.connections.get_mut(&conn).unwrap();
        connection.buffer = match connection.remote.port() {
            Port::Tcp(_) => ConnectionBuffer::PartialAccept(space),
            Port::Udp(_) => ConnectionBuffer::CompleteAccept(space),
        };
    }

    /// Puts `client` in the state it has when `on_connected` is called
    pub(crate) fn connect(
        &mut self,
        client: &mut Client,
        remote: Endpoint,
    ) -> (BindId, ConnectionId) {
        let bind = self.sim.id_generator.next();
        let metadata = BindMetadata {
            id: bind,
            application: self.app,
            requested: Endpoint::unspecified_tcp_v4(),
            state: BindState::Bound,
            connections: HashSet::new(),
            transport: Some(self.transport),
            assigned: None,
        };
        self.sim.binds.insert(bind, metadata);
        let conn = self.connection(bind, remote);
        client.set_connected(bind, conn);
        (bind, conn)
    }
}
