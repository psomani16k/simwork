pub mod state_key;
pub mod tcp_state;

use std::collections::HashMap;

use simwork_core::{
    application::events::{ConnectionHandle, ConnectionStatus, SocketToApplication},
    node::events::SocketToNode,
    socket::{
        ctx::SocketCtx,
        events::SocketOutput,
        interface::{SocketEventOutput, SocketImpl},
    },
};
use simwork_packet::{
    Packet,
    header::{Header, tcp::TcpHeader},
};
use simwork_util::{
    address::{Endpoint, IpAddress, Ipv4Address, Ipv6Address},
    duration::Duration,
};

use crate::tcp::{state_key::TcpStateKey, tcp_state::TcpSocketState};

pub struct TcpSocketHandler {
    state: HashMap<TcpStateKey, TcpSocketState>,
}

impl TcpSocketHandler {
    pub fn state_key(ctx: &SocketCtx, header: &TcpHeader) -> TcpStateKey {
        if ctx.local_ip.is_none() {
            let remote = Endpoint::new(ctx.remote_ip.unwrap(), header.destination_port());
            return TcpStateKey::from_remote(ctx, remote);
        } else {
            let local = Endpoint::new(ctx.local_ip.unwrap(), ctx.local_port);
            let remote = Endpoint::new(ctx.remote_ip.unwrap(), header.destination_port());
            return TcpStateKey::new(local, remote);
        }
    }

    pub fn look_up_state(
        &self,
        ctx: &SocketCtx,
        src: Option<Endpoint>,
        dest: Endpoint,
    ) -> Option<&TcpState> {
        let src = match src {
            Some(s) => s,
            None => {
                let local_ip = match dest.ip() {
                    IpAddress::Ipv4(_) => IpAddress::Ipv4(Ipv4Address::UNSPECIFIED),
                    IpAddress::Ipv6(_) => IpAddress::Ipv6(Ipv6Address::UNSPECIFIED),
                };
                Endpoint::new(local_ip, ctx.local_port)
            }
        };
        self.state.get(&(src, dest))
    }

    pub fn on_receive_syn(
        &mut self,
        ctx: &SocketCtx,
        key: (Endpoint, Endpoint),
        header: &TcpHeader,
    ) -> Vec<SocketEventOutput> {
        let (local, remote) = key;
        self.state.insert(key, TcpState::SynReceived);
        let mut h = TcpHeader::default();
        h.set_src_port(local.port().raw_port());
        h.set_dest_port(remote.port().raw_port());
        h.set_syn();
        // The peer's SYN takes up one sequence number.
        h.set_ack(header.seq_number().wrapping_add(1));
        let p = Packet::from_header(Header::TCP(h), ctx.sim_ctx.id_generator.get_id());
        vec![SocketEventOutput {
            delay: Duration::ZERO,
            output: SocketOutput::ToNode(SocketToNode::Send(p, remote.ip())),
        }]
    }

    pub fn on_receive_syn_ack(
        &mut self,
        ctx: &SocketCtx,
        key: TcpStateKey,
        header: &TcpHeader,
    ) -> Vec<SocketEventOutput> {
        let Some(state) = self.state.get(&key) else {
            return vec![];
        };
        let mut h = TcpHeader::default();
        h.set_src_port(local.port().raw_port());
        h.set_dest_port(remote.port().raw_port());
        h.set_ack(header.seq_number().wrapping_add(1));
        let p = Packet::from_header(Header::TCP(h), ctx.sim_ctx.id_generator.get_id());
        let conn_handle = ctx.sim_ctx.id_generator.next();
        vec![
            SocketEventOutput {
                delay: Duration::ZERO,
                output: SocketOutput::ToApplication(SocketToApplication::ConnectionStatus(
                    ConnectionStatus::Connected(conn_handle),
                )),
            },
            SocketEventOutput {
                delay: Duration::ZERO,
                output: SocketOutput::ToNode(SocketToNode::Send(p, remote.ip())),
            },
        ]
    }
}

impl SocketImpl for TcpSocketHandler {
    fn connect(&mut self, ctx: &SocketCtx, endpoint: Endpoint) -> Vec<SocketEventOutput> {
        let key = TcpStateKey::from_remote(ctx, endpoint);
        self.state.insert(key, TcpSocketState::new_syn_sent());
        let mut header = TcpHeader::default();
        header.set_src_port(ctx.local_port.raw_port());
        header.set_dest_port(endpoint.port().raw_port());
        header.set_syn();
        let packet = Packet::from_header(Header::TCP(header), ctx.sim_ctx.id_generator.get_id());
        vec![SocketEventOutput {
            delay: Duration::ZERO,
            output: SocketOutput::ToNode(SocketToNode::Send(packet, endpoint.ip())),
        }]
    }

    fn bind(&mut self, ctx: &SocketCtx, port: Endpoint) -> Vec<SocketEventOutput> {
        vec![]
    }

    fn on_send(
        &mut self,
        ctx: &SocketCtx,
        data: Vec<u8>,
        conn_handle: ConnectionHandle,
    ) -> Vec<SocketEventOutput> {
        todo!()
    }

    fn on_receive(&mut self, ctx: &SocketCtx, packet: Packet) -> Vec<SocketEventOutput> {
        let (header, data, _) = packet.unwrap();
        let Header::TCP(header) = header else {
            return vec![];
        };
        let Some(key) = Self::state_key(ctx, &header) else {
            return vec![];
        };
        let syn = header.is_syn();
        let ack = header.is_ack();
        let fin = header.is_fin();
        match (syn, ack, fin) {
            (true, false, false) => self.on_receive_syn(ctx, key, &header),
            (true, true, false) => self.on_receive_syn_ack(ctx, key, &header),
            (true, false, true) => todo!(),
            (false, true, true) => todo!(),
            (false, true, false) => todo!(),
            (false, false, true) => todo!(),
            (false, false, false) => todo!(),
            _ => {
                vec![]
            }
        }
    }

    fn close(&mut self, ctx: &SocketCtx) -> Vec<SocketEventOutput> {
        todo!()
    }
}

//                             +---------+ ---------\      active OPEN
//                             |  CLOSED |            \    -----------
//                             +---------+<---------\   \   create TCB
//                               |     ^              \   \  snd SYN
//                  passive OPEN |     |   CLOSE        \   \
//                  ------------ |     | ----------       \   \
//                   create TCB  |     | delete TCB         \   \
//                               V     |                      \   \
//           rcv RST (note 1)  +---------+            CLOSE    |    \
//        -------------------->|  LISTEN |          ---------- |     |
//       /                     +---------+          delete TCB |     |
//      /           rcv SYN      |     |     SEND              |     |
//     /           -----------   |     |    -------            |     V
// +--------+      snd SYN,ACK  /       \   snd SYN          +--------+
// |        |<-----------------           ------------------>|        |
// |  SYN   |                    rcv SYN                     |  SYN   |
// |  RCVD  |<-----------------------------------------------|  SENT  |
// |        |                  snd SYN,ACK                   |        |
// |        |------------------           -------------------|        |
// +--------+   rcv ACK of SYN  \       /  rcv SYN,ACK       +--------+
//    |         --------------   |     |   -----------
//    |                x         |     |     snd ACK
//    |                          V     V
//    |  CLOSE                 +---------+
//    | -------                |  ESTAB  |
//    | snd FIN                +---------+
//    |                 CLOSE    |     |    rcv FIN
//    V                -------   |     |    -------
// +---------+         snd FIN  /       \   snd ACK         +---------+
// |  FIN    |<----------------          ------------------>|  CLOSE  |
// | WAIT-1  |------------------                            |   WAIT  |
// +---------+          rcv FIN  \                          +---------+
//   | rcv ACK of FIN   -------   |                          CLOSE  |
//   | --------------   snd ACK   |                         ------- |
//   V        x                   V                         snd FIN V
// +---------+               +---------+                    +---------+
// |FINWAIT-2|               | CLOSING |                    | LAST-ACK|
// +---------+               +---------+                    +---------+
//   |              rcv ACK of FIN |                 rcv ACK of FIN |
//   |  rcv FIN     -------------- |    Timeout=2MSL -------------- |
//   |  -------            x       V    ------------        x       V
//    \ snd ACK              +---------+delete TCB          +---------+
//      -------------------->|TIME-WAIT|------------------->| CLOSED  |
//                           +---------+                    +---------+
