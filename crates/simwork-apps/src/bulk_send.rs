use simwork_core::{
    application::{
        events::{ApplicationOutput, SocketToApplicationErr},
        handles::{Connected, ConnectionHandle, ConnectionId, Disconnected},
        interface::ApplicationImpl,
    },
    context::application::AppCtx,
    socket::{
        events::ApplicationToSocket,
        handles::{BindHandle, Bound, Unbound},
    },
};
use simwork_util::{address::Endpoint, duration::Duration, id::CallbackId, size::Size};

/// BulkSendApplication pushes 0's on the channel at the rate supported by the
/// underlaying stack. Intended to be used with Tcp.
pub struct BulkSendApplication {
    bind: Option<BindHandle<Bound>>,
    conn: Option<ConnectionId>,
    destination: Endpoint,
    source: Endpoint,
    sent: Size,
}

impl ApplicationImpl for BulkSendApplication {
    fn on_start(&mut self, ctx: &mut AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        let bind: BindHandle<Unbound> = ctx.next_id();
        vec![(
            Duration::ZERO,
            ApplicationOutput::ToSocket(ApplicationToSocket::Bind(bind, self.source)),
        )]
    }

    fn on_stop(&mut self, _ctx: &mut AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        match self.bind.take() {
            Some(bind) => vec![(
                Duration::ZERO,
                ApplicationOutput::ToSocket(ApplicationToSocket::Unbind(bind)),
            )],
            None => vec![],
        }
    }

    fn on_callback(
        &mut self,
        _ctx: &mut AppCtx,
        _callback_id: CallbackId,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }

    fn on_bound(
        &mut self,
        ctx: &mut AppCtx,
        bind: BindHandle<Bound>,
        _local: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)> {
        self.bind = Some(bind);
        let conn = ctx.next_id();
        vec![(
            Duration::ZERO,
            ApplicationOutput::ToSocket(ApplicationToSocket::Connect(bind, conn, self.destination)),
        )]
    }

    fn on_connected(
        &mut self,
        _ctx: &mut AppCtx,
        _bind: BindHandle<Bound>,
        conn: ConnectionHandle<Connected>,
        _remote: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)> {
        self.conn = Some(conn.id());
        vec![]
    }

    fn on_accepted(
        &mut self,
        _ctx: &mut AppCtx,
        _bind: BindHandle<Bound>,
        _conn: ConnectionHandle<Connected>,
        _remote: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }

    fn on_disconnected(
        &mut self,
        _ctx: &mut AppCtx,
        conn: ConnectionHandle<Disconnected>,
    ) -> Vec<(Duration, ApplicationOutput)> {
        if self.conn == Some(conn.id()) {
            self.conn = None;
        }
        vec![]
    }

    fn on_sendable(
        &mut self,
        _ctx: &mut AppCtx,
        conn: ConnectionHandle<Connected>,
        buf: &mut [u8],
    ) -> (Duration, Size) {
        if self.conn == Some(conn.id()) {
            // the `buf` is already initialized as all 0 bytes
            let sendable_size = Size::from_bytes(buf.len() as u32);
            self.sent += sendable_size;
            (Duration::ZERO, sendable_size)
        } else {
            (Duration::ZERO, Size::ZERO)
        }
    }

    fn on_receive(
        &mut self,
        _ctx: &mut AppCtx,
        _conn: ConnectionHandle<Connected>,
        _data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }

    fn on_receive_from(
        &mut self,
        _ctx: &mut AppCtx,
        _bind: BindHandle<Bound>,
        _from: Endpoint,
        _data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }

    fn on_socket_error(
        &mut self,
        _ctx: &mut AppCtx,
        _err: SocketToApplicationErr,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }
}
