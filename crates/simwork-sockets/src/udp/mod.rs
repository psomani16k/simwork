use std::vec;

use simwork_core::{
    application::{
        events::{SocketToApplication, SocketToApplicationErr},
        handles::ConnectionHandle,
    },
    context::socket::SockCtx,
    node::events::{SocketToNode, SocketToNodeErr},
    socket::{
        events::SocketOutput,
        handles::{BindHandle, Bound, Unbound},
        interface::SocketImpl,
    },
};
use simwork_packet::{
    Packet, Wrap,
    header::{Header, udp::UdpHeader},
};
use simwork_util::{
    address::{Endpoint, IpAddress},
    duration::Duration,
    id::CallbackId,
    protocols::SocketProtocol,
};

pub struct UdpSocket {}

impl UdpSocket {
    pub fn new() -> Self {
        Self {}
    }
}

impl SocketImpl for UdpSocket {
    fn protocol(&self) -> SocketProtocol {
        SocketProtocol::Udp
    }

    fn bind(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Unbound>,
        requested: Endpoint,
    ) -> Result<(BindHandle<Bound>, Endpoint), SocketToApplicationErr> {
        assert!(
            requested.port().is_udp(),
            "UDP: bind to non-UDP {requested:?}"
        );

        let port = if requested.port().is_unspecified() {
            ctx.first_free_port()
        } else {
            Some(requested.port())
        };

        let port = if port.is_some() {
            port.unwrap()
        } else {
            return Err(SocketToApplicationErr::NoPortAvailable(bind));
        };

        let ep = Endpoint::new(requested.ip(), port);
        let bound = ctx.register_bind(ep, bind)?;
        Ok((bound, ep))
    }

    fn listen(
        &mut self,
        _ctx: &mut SockCtx,
        _bind: BindHandle<Bound>,
    ) -> Vec<(Duration, SocketOutput)> {
        vec![]
    }

    fn connect(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Bound>,
        remote: Endpoint,
    ) -> Vec<(Duration, SocketOutput)> {
        let conn = ctx.next_id();
        ctx.register_conn(bind, conn, remote);
        vec![(
            Duration::ZERO,
            SocketOutput::ToApplication(SocketToApplication::Connected(bind, conn, remote)),
        )]
    }

    fn send(
        &mut self,
        ctx: &mut SockCtx,
        conn: ConnectionHandle,
        data: Vec<u8>,
    ) -> Vec<(Duration, SocketOutput)> {
        let (bind, local, remote) = ctx
            .conn_endpoints(conn)
            .expect("UDP send on a connection this socket doesn't hold");
        // specific bind IP is used as-is; wildcard asks routing, like Linux choosing saddr
        let src_ip = if local.ip().is_unspecified() {
            match ctx.source_ip_for(remote.ip()) {
                Some(ip) => ip,
                None => {
                    let err = SocketToApplicationErr::Unreachable(bind);
                    return vec![(
                        Duration::ZERO,
                        SocketOutput::ToApplication(SocketToApplication::Error(err)),
                    )];
                }
            }
        } else {
            local.ip()
        };
        let header = UdpHeader::new(Endpoint::new(src_ip, local.port()), remote);
        let packet = Packet::from_raw_data(data, ctx.next_id()).wrap(header, ctx.next_id());
        vec![(
            Duration::ZERO,
            SocketOutput::ToNode(SocketToNode::Send(packet, remote.ip())),
        )]
    }

    fn close(
        &mut self,
        ctx: &mut SockCtx,
        conn: ConnectionHandle,
    ) -> Vec<(Duration, SocketOutput)> {
        ctx.unregister_conn(conn);
        vec![(
            Duration::ZERO,
            SocketOutput::ToApplication(SocketToApplication::Disconnected(conn)),
        )]
    }

    fn unbind(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Bound>,
    ) -> Vec<(Duration, SocketOutput)> {
        let mut conns = ctx.conns_for_bind(bind);
        // set order is random; sort so the same run emits the same trace
        conns.sort();
        ctx.unregister_bind(bind);
        conns
            .into_iter()
            .map(|c| {
                (
                    Duration::ZERO,
                    SocketOutput::ToApplication(SocketToApplication::Disconnected(c)),
                )
            })
            .collect()
    }

    fn on_receive(
        &mut self,
        ctx: &mut SockCtx,
        local: IpAddress,
        remote: IpAddress,
        packet: Packet,
    ) -> Vec<(Duration, SocketOutput)> {
        let mut output = Vec::new();
        // peek, don't unwrap: port unreachable must hand the datagram back intact
        let header = match packet.peek_header() {
            Header::Udp(udp_header) => *udp_header,
            _ => unreachable!("node delivered a non-UDP header to UDP"),
        };
        // like Linux: bad checksums are dropped silently (UDP_MIB_CSUMERRORS), no ICMP
        if !header.verify(remote, local, packet.peek_data()) {
            return vec![];
        }
        let remote_ep = Endpoint::new(remote, header.src_port());
        let local_ep = Endpoint::new(local, header.dest_port());
        let bind = match ctx.bind_for_received_endpoint(local_ep) {
            Some(bind) => bind,
            None => {
                let err = SocketToNodeErr::PortUnreachable(packet, local_ep, remote_ep);
                output.push((
                    Duration::ZERO,
                    SocketOutput::ToNode(SocketToNode::Error(err)),
                ));
                return output;
            }
        };

        let (_, data, _) = packet.unwrap();
        let conn = match ctx.conn_from_endpoints(local_ep, remote_ep) {
            Some(c) => c,
            None => {
                let mut e = self.connect(ctx, bind, remote_ep);
                output.append(&mut e);
                ctx.conn_from_endpoints(local_ep, remote_ep).unwrap()
            }
        };

        output.push((
            Duration::ZERO,
            SocketOutput::ToApplication(SocketToApplication::Received(conn, data.into())),
        ));

        return output;
    }

    fn on_callback(
        &mut self,
        _ctx: &mut SockCtx,
        _id: CallbackId,
    ) -> Vec<(Duration, SocketOutput)> {
        unreachable!("UPD never schedules a callback")
    }
}
