use simwork_core::{
    application::{
        events::{ApplicationEvent, SocketToApplication, SocketToApplicationErr},
        handles::{Connected, ConnectionHandle, Disconnected},
        id::ApplicationId,
    },
    context::SimCtx,
    event::EventType,
    node::events::{NodeEvent, SocketToNode},
    socket::{
        events::{ApplicationToSocket, SocketEvent},
        handles::{BindHandle, Bound, Unbound},
        socket::Socket,
    },
};
use simwork_packet::{data::PacketData, header::Header};
use simwork_sockets::udp::UdpSocket;
use simwork_util::address::{Endpoint, IpAddress, Ipv4Address, Ipv6Address, Port};

/// One UDP socket and its context, driven through `Socket::handle_event`
struct SocketWorld {
    ctx: SimCtx,
    socket: Socket,
}

impl SocketWorld {
    fn udp() -> Self {
        let mut ctx = SimCtx::default();
        // ids share the sim's generator so they can't collide with ones the socket mints
        let node = ctx.id_generator.next();
        let socket = Socket::new(&mut ctx, node, Box::new(UdpSocket::new()));
        Self { ctx, socket }
    }

    fn app(&self) -> ApplicationId {
        self.ctx.id_generator.next()
    }

    fn handle(&self) -> BindHandle<Unbound> {
        self.ctx.id_generator.next()
    }

    /// Fresh conn handle the app mints before `Connect`
    fn conn_handle(&self) -> ConnectionHandle<Disconnected> {
        self.ctx.id_generator.next()
    }

    /// Timestamps dropped: everything here is instantaneous for now
    fn from_app(&mut self, app: ApplicationId, ev: ApplicationToSocket) -> Vec<EventType> {
        self.socket
            .handle_event(&mut self.ctx, SocketEvent::FromApplication(app, ev))
            .into_iter()
            .map(|(_, ev)| ev)
            .collect()
    }

    /// App-bound events as (app, event); panics on anything else or on a foreign socket id
    fn to_app(&self, out: Vec<EventType>) -> Vec<(ApplicationId, SocketToApplication)> {
        out.into_iter()
            .map(|ev| match ev {
                EventType::ToApplication(app, ApplicationEvent::FromSocket(sock, ev)) => {
                    assert_eq!(sock, self.socket.id(), "event from another socket");
                    (app, ev)
                }
                _ => panic!("expected only app events"),
            })
            .collect()
    }

    /// Binds a fresh handle and expects exactly one `Bound` to `app`
    fn bind(&mut self, app: ApplicationId, ep: Endpoint) -> (BindHandle<Bound>, Endpoint) {
        let h = self.handle();
        let out = self.from_app(app, ApplicationToSocket::Bind(h, ep));
        match self.to_app(out).as_slice() {
            [(to, SocketToApplication::Bound(bind, local))] if *to == app => (*bind, *local),
            _ => panic!("expected a single Bound to {app:?}"),
        }
    }

    /// Connects `bind` to `remote` with a fresh handle; expects one `Connected` for that handle
    fn connect(
        &mut self,
        app: ApplicationId,
        bind: BindHandle<Bound>,
        remote: Endpoint,
    ) -> ConnectionHandle<Connected> {
        let conn = self.conn_handle();
        let id = conn.id();
        let out = self.from_app(app, ApplicationToSocket::Connect(bind, conn, remote));
        match self.to_app(out).as_slice() {
            [(to, SocketToApplication::Connected(b, c, r))] if *to == app => {
                assert_eq!((*b, c.id(), *r), (bind, id, remote));
                *c
            }
            _ => panic!("expected a single Connected to {app:?}"),
        }
    }
}

/// Node-bound events; panics on anything else
fn to_node(out: Vec<EventType>) -> Vec<SocketToNode> {
    out.into_iter()
        .map(|ev| match ev {
            EventType::ToNode(_, NodeEvent::FromSocket(ev)) => ev,
            _ => panic!("expected only node events"),
        })
        .collect()
}

fn ep4(ip: [u8; 4], port: u16) -> Endpoint {
    Endpoint::new(IpAddress::Ipv4(Ipv4Address::new(ip)), Port::Udp(port))
}

fn ep6(ip: [u8; 16], port: u16) -> Endpoint {
    Endpoint::new(IpAddress::Ipv6(Ipv6Address::new(ip)), Port::Udp(port))
}

/// Expects the bind to fail with `EndpointInUse` for `ep`, addressed to `app`
fn assert_in_use(w: &SocketWorld, out: Vec<EventType>, app: ApplicationId, ep: Endpoint) {
    match w.to_app(out).as_slice() {
        [(to, SocketToApplication::Error(SocketToApplicationErr::EndpointInUse(_, e)))] => {
            assert_eq!(*to, app);
            assert_eq!(*e, ep);
        }
        _ => panic!("expected a single EndpointInUse"),
    }
}

// ---------- bind ----------

/// Bind to a specific ip:port.
/// Expect one `Bound` to the app, at exactly the requested endpoint.
#[test]
fn bind_specific_address() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let requested = ep4([10, 0, 0, 1], 53);

    let (_, local) = w.bind(app, requested);
    assert_eq!(local, requested);
}

/// Bind with port 0.
/// Expect the first port of Linux's ephemeral range, 32768, on the same IP.
#[test]
fn bind_port_zero_picks_first_ephemeral() {
    let mut w = SocketWorld::udp();
    let app = w.app();

    let (_, local) = w.bind(app, ep4([10, 0, 0, 1], 0));
    assert_eq!(local, ep4([10, 0, 0, 1], 32768));
}

/// Take 32768 explicitly, then bind with port 0.
/// Expect the ephemeral pick to skip to 32769.
#[test]
fn bind_port_zero_skips_taken_port() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    w.bind(app, ep4([10, 0, 0, 1], 32768));

    let (_, local) = w.bind(app, ep4([10, 0, 0, 1], 0));
    assert_eq!(local, ep4([10, 0, 0, 1], 32769));
}

/// Bind the same endpoint twice.
/// Expect the second bind to fail with `EndpointInUse`.
#[test]
fn bind_same_endpoint_twice_is_in_use() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let ep = ep4([10, 0, 0, 1], 53);
    w.bind(app, ep);

    let h = w.handle();
    let out = w.from_app(app, ApplicationToSocket::Bind(h, ep));
    assert_in_use(&w, out, app, ep);
}

/// Bind 0.0.0.0:53, then 10.0.0.1:53.
/// Expect `EndpointInUse`: the wildcard already covers every local IP.
#[test]
fn bind_specific_after_wildcard_conflicts() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    w.bind(app, ep4([0, 0, 0, 0], 53));

    let ep = ep4([10, 0, 0, 1], 53);
    let h = w.handle();
    let out = w.from_app(app, ApplicationToSocket::Bind(h, ep));
    assert_in_use(&w, out, app, ep);
}

/// Bind 10.0.0.1:53, then 0.0.0.0:53.
/// Expect `EndpointInUse`: the wildcard would overlap the specific bind.
#[test]
fn bind_wildcard_after_specific_conflicts() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    w.bind(app, ep4([10, 0, 0, 1], 53));

    let ep = ep4([0, 0, 0, 0], 53);
    let h = w.handle();
    let out = w.from_app(app, ApplicationToSocket::Bind(h, ep));
    assert_in_use(&w, out, app, ep);
}

/// Bind the same port on two different specific IPs.
/// Expect both to be `Bound`.
#[test]
fn bind_different_ips_same_port_ok() {
    let mut w = SocketWorld::udp();
    let app = w.app();

    w.bind(app, ep4([10, 0, 0, 1], 53));
    w.bind(app, ep4([10, 0, 0, 2], 53));
}

/// Bind the same port on a specific v4 and a specific v6 IP.
/// Expect both to be `Bound` (wildcard dual-stack conflict is still an open question).
#[test]
fn bind_v4_and_v6_same_port_ok() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let mut v6 = [0u8; 16];
    v6[..4].copy_from_slice(&[0x20, 0x01, 0x0d, 0xb8]);
    v6[15] = 1; // 2001:db8::1

    w.bind(app, ep4([10, 0, 0, 1], 53));
    w.bind(app, ep6(v6, 53));
}

/// App A holds 10.0.0.1:53; app B tries the same endpoint.
/// Expect the `EndpointInUse` error to go to B, not A.
#[test]
fn bind_error_reaches_requesting_app() {
    let mut w = SocketWorld::udp();
    let (a, b) = (w.app(), w.app());
    let ep = ep4([10, 0, 0, 1], 53);
    w.bind(a, ep);

    let h = w.handle();
    let out = w.from_app(b, ApplicationToSocket::Bind(h, ep));
    assert_in_use(&w, out, b, ep);
}

/// Bind, unbind, then bind the same endpoint again.
/// Expect unbind to emit nothing and the rebind to succeed.
#[test]
fn unbind_frees_the_port() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let ep = ep4([10, 0, 0, 1], 53);
    let (bind, _) = w.bind(app, ep);

    let out = w.from_app(app, ApplicationToSocket::Unbind(bind));
    assert!(out.is_empty(), "unbind with no conns emits nothing");

    let (_, local) = w.bind(app, ep);
    assert_eq!(local, ep);
}

// ---------- connect / send / close ----------

/// Connect a bound handle to a remote.
/// Expect one `Connected(bind, conn, remote)` to the binding app.
#[test]
fn connect_reports_connected() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let (bind, _) = w.bind(app, ep4([10, 0, 0, 1], 5000));

    // `connect` asserts the Connected's shape and recipient
    w.connect(app, bind, ep4([10, 0, 0, 2], 53));
}

/// Send "hi" on a conn from 10.0.0.1:5000 to 10.0.0.2:53.
/// Expect one datagram to the node for 10.0.0.2: right ports, valid checksum, payload intact.
#[test]
fn send_emits_valid_datagram() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let (local, remote) = (ep4([10, 0, 0, 1], 5000), ep4([10, 0, 0, 2], 53));
    let (bind, _) = w.bind(app, local);
    let conn = w.connect(app, bind, remote);

    let out = w.from_app(app, ApplicationToSocket::Send(conn, b"hi".to_vec()));
    let mut sent = to_node(out);
    assert_eq!(sent.len(), 1, "expected exactly one node event");
    let SocketToNode::Send(pkt, dst) = sent.pop().unwrap() else {
        panic!("expected SocketToNode::Send");
    };
    assert_eq!(dst, remote.ip());

    let Header::Udp(h) = *pkt.peek_header() else {
        panic!("expected a UDP header");
    };
    assert_eq!(h.src_port(), local.port());
    assert_eq!(h.dest_port(), remote.port());
    assert!(
        h.verify(local.ip(), remote.ip(), pkt.peek_data()),
        "bad checksum"
    );

    // `wrap` nests: UDP packet -> raw-data packet -> bytes
    let PacketData::Packet(raw) = pkt.peek_data() else {
        panic!("expected a nested raw-data packet");
    };
    let PacketData::Data(bytes) = raw.peek_data() else {
        panic!("expected raw bytes");
    };
    assert_eq!(bytes, b"hi");
}

/// Close a conn.
/// Expect one `Disconnected(conn)` to the app.
#[test]
fn close_reports_disconnected() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let (bind, _) = w.bind(app, ep4([10, 0, 0, 1], 5000));
    let conn = w.connect(app, bind, ep4([10, 0, 0, 2], 53));

    let out = w.from_app(app, ApplicationToSocket::Close(conn));
    match w.to_app(out).as_slice() {
        [(to, SocketToApplication::Disconnected(c))] => {
            assert_eq!(*to, app);
            assert_eq!(c.id(), conn.id());
        }
        _ => panic!("expected a single Disconnected"),
    }
}

/// Send on a conn after closing it.
/// Expect a panic: a closed handle is misuse, never silently sent.
#[test]
#[should_panic]
fn send_after_close_panics() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let (bind, _) = w.bind(app, ep4([10, 0, 0, 1], 5000));
    let conn = w.connect(app, bind, ep4([10, 0, 0, 2], 53));
    w.from_app(app, ApplicationToSocket::Close(conn));

    w.from_app(app, ApplicationToSocket::Send(conn, b"hi".to_vec()));
}

/// Connect with a bound handle after unbinding it.
/// Expect a panic: `Bound` is `Copy`, so a stale copy must be rejected.
#[test]
#[should_panic]
fn connect_after_unbind_panics() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let (bind, _) = w.bind(app, ep4([10, 0, 0, 1], 5000));
    w.from_app(app, ApplicationToSocket::Unbind(bind));

    w.from_app(
        app,
        ApplicationToSocket::Connect(bind, w.conn_handle(), ep4([10, 0, 0, 2], 53)),
    );
}

// ---------- unbind teardown ----------

/// Unbind a handle that still has two conns.
/// Expect a `Disconnected` for each conn, in handle order, so the trace is deterministic.
#[test]
fn unbind_disconnects_its_conns() {
    let mut w = SocketWorld::udp();
    let app = w.app();
    let (bind, _) = w.bind(app, ep4([10, 0, 0, 1], 5000));
    let c1 = w.connect(app, bind, ep4([10, 0, 0, 2], 53));
    let c2 = w.connect(app, bind, ep4([10, 0, 0, 3], 53));

    let out = w.from_app(app, ApplicationToSocket::Unbind(bind));
    let closed: Vec<_> = w
        .to_app(out)
        .into_iter()
        .map(|(to, ev)| match ev {
            SocketToApplication::Disconnected(c) if to == app => c.id(),
            _ => panic!("expected only Disconnected to the app"),
        })
        .collect();
    assert_eq!(closed, vec![c1.id(), c2.id()]);
}
