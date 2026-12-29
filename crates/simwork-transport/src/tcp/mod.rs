pub mod bind_state;
pub mod connection_state;

use std::{collections::HashMap, vec};

use simwork_core::{
    application::{
        events::SocketToApplicationErr,
        handles::{Connected, ConnectionHandle, ConnectionId, Disconnected},
    },
    context::socket::SockCtx,
    node::events::SocketToNode,
    socket::{
        events::SocketOutput,
        handles::{BindHandle, Bound, Unbound},
        interface::SocketImpl,
    },
};
use simwork_packet::{Packet, header::Header};
use simwork_util::{
    address::{Endpoint, IpAddress},
    duration::Duration,
    id::CallbackId,
    protocols::SocketProtocol,
};

use crate::tcp::{
    bind_state::BindState,
    connection_state::{ConnectionState, ConnectionUpdateResult},
};

pub struct TcpSocket {
    binds: HashMap<BindHandle<Bound>, BindState>,
    connections: HashMap<ConnectionId, ConnectionState>,
    callbacks: HashMap<CallbackId, ConnectionId>,
}

impl TcpSocket {
    fn events_from_conn_result(
        &mut self,
        conn: ConnectionId,
        res: ConnectionUpdateResult,
    ) -> Vec<(Duration, SocketOutput)> {
        let ConnectionUpdateResult { events, callbacks } = res;
        callbacks.into_iter().for_each(|cb| {
            self.callbacks.insert(cb, conn);
        });
        events
    }
}

impl SocketImpl for TcpSocket {
    fn protocol(&self) -> SocketProtocol {
        SocketProtocol::Tcp
    }

    fn bind(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Unbound>,
        requested: Endpoint,
    ) -> Result<(BindHandle<Bound>, Endpoint), SocketToApplicationErr> {
        assert!(
            requested.port().is_tcp(),
            "TCP: bind to non-TCP {requested:?}"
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
        self.binds.insert(bound, BindState::Inactive);
        Ok((bound, ep))
    }

    fn listen(
        &mut self,
        _ctx: &mut SockCtx,
        bind: BindHandle<Bound>,
    ) -> Vec<(Duration, SocketOutput)> {
        assert!(self.binds.contains_key(&bind));
        assert!(matches!(
            self.binds.get(&bind).unwrap(),
            BindState::Inactive
        ));
        self.binds.insert(bind, BindState::Listen);
        vec![]
    }

    fn connect(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Bound>,
        remote: Endpoint,
        conn: ConnectionHandle<Disconnected>,
    ) -> Vec<(Duration, SocketOutput)> {
        assert!(self.binds.contains_key(&bind));
        assert!(matches!(
            self.binds.get(&bind).unwrap(),
            BindState::Inactive
        ));

        let mut output = Vec::new();

        self.binds.insert(bind, BindState::Connect(conn.id()));
        let mut conn_state = ConnectionState::new(bind, remote);
        let mut events = self.events_from_conn_result(conn.id(), conn_state.connect(ctx));
        self.connections.insert(conn.id(), conn_state);
        output.append(&mut events);
        output
    }

    fn send(
        &mut self,
        ctx: &mut SockCtx,
        conn: ConnectionHandle<Connected>,
        data: Vec<u8>,
    ) -> Vec<(Duration, SocketOutput)> {
        let res = {
            let conn_state = self.connections.get_mut(&conn.id()).unwrap();
            conn_state.on_send(ctx, data)
        };
        self.events_from_conn_result(conn.id(), res)
    }

    fn close(
        &mut self,
        ctx: &mut SockCtx,
        conn: ConnectionHandle<Connected>,
    ) -> Vec<(Duration, SocketOutput)> {
        todo!()
    }

    fn unbind(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Bound>,
    ) -> Vec<(Duration, SocketOutput)> {
        todo!()
    }

    fn on_receive(
        &mut self,
        ctx: &mut SockCtx,
        local: IpAddress,
        remote: IpAddress,
        packet: Packet,
    ) -> Vec<(Duration, SocketOutput)> {
        let (header, data, _) = packet.unwrap();
        let Header::Tcp(header) = header else {
            return vec![];
        };
        // bad checksums are dropped silently: no RST, no ACK
        if !header.verify(remote, local, &data) {
            return vec![];
        }
        let data: Vec<u8> = data.into();
        let mut output = Vec::new();

        output
    }

    fn on_callback(&mut self, ctx: &mut SockCtx, id: CallbackId) -> Vec<(Duration, SocketOutput)> {
        let conn = self
            .callbacks
            .get(&id)
            .expect("Callback must be registered!");
        let res = {
            let state = self.connections.get_mut(conn).unwrap();
            state.on_callback(ctx, id)
        };
        return self.events_from_conn_result(*conn, res);
    }
}
