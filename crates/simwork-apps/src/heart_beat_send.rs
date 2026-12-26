use simwork_core::{
    application::{
        events::{ApplicationOutput, ApplicationToSelf, SocketToApplicationErr},
        handles::{Connected, ConnectionHandle, Disconnected},
        interface::ApplicationImpl,
    },
    context::application::AppCtx,
    socket::{
        events::ApplicationToSocket,
        handles::{BindHandle, Bound},
    },
};
use simwork_util::{address::Endpoint, duration::Duration, id::CallbackId, size::Size};

pub struct HeartBeatSendApplication {
    bind: Option<BindHandle<Bound>>,
    conn: Option<ConnectionHandle<Connected>>,
    destination: Endpoint,
    delay: Duration,
    next_callback: Option<CallbackId>,
}

impl ApplicationImpl for HeartBeatSendApplication {
    fn on_start(&mut self, ctx: &mut AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        let handle = ctx.next_id();
        vec![(
            Duration::ZERO,
            ApplicationOutput::ToSocket(ApplicationToSocket::Bind(
                handle,
                Endpoint::unspecified_tcp_v4(),
            )),
        )]
    }

    fn on_stop(&mut self, _ctx: &mut AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        if let Some(handle) = self.conn {
            return vec![(
                Duration::ZERO,
                ApplicationOutput::ToSocket(ApplicationToSocket::Close(handle)),
            )];
        }
        if let Some(handle) = self.bind {
            return vec![(
                Duration::ZERO,
                ApplicationOutput::ToSocket(ApplicationToSocket::Unbind(handle)),
            )];
        }
        vec![]
    }

    fn on_callback(
        &mut self,
        ctx: &mut AppCtx,
        callback_id: CallbackId,
    ) -> Vec<(Duration, ApplicationOutput)> {
        if let Some(expected) = self.next_callback
            && expected == callback_id
            && self.conn.is_some()
        {
            let data = String::from("Hello! Are you alive?").into_bytes();
            let new_callback = ctx.next_id();
            self.next_callback = Some(new_callback);
            return vec![
                (
                    Duration::ZERO,
                    ApplicationOutput::ToSocket(ApplicationToSocket::Send(
                        self.conn.unwrap(),
                        data,
                    )),
                ),
                (
                    self.delay,
                    ApplicationOutput::ToSelf(ApplicationToSelf::Callback(new_callback)),
                ),
            ];
        }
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
        ctx: &mut AppCtx,
        bind: BindHandle<Bound>,
        conn: ConnectionHandle<Connected>,
        remote: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)> {
        if remote == self.destination {
            self.conn = Some(conn);
            let callback = ctx.next_id();
            self.next_callback = Some(callback);
            return vec![(
                Duration::ZERO,
                ApplicationOutput::ToSelf(ApplicationToSelf::Callback(callback)),
            )];
        }
        todo!("maybe let the user know that something went wrong here!");
        return vec![];
    }

    fn on_accepted(
        &mut self,
        ctx: &mut AppCtx,
        bind: BindHandle<Bound>,
        conn: ConnectionHandle<Connected>,
        remote: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }

    fn on_disconnected(
        &mut self,
        ctx: &mut AppCtx,
        conn: ConnectionHandle<Disconnected>,
    ) -> Vec<(Duration, ApplicationOutput)> {
        // only forget our conn, not some other one's teardown
        if self.conn.is_some_and(|c| c.id() == conn.id()) {
            self.conn = None;
        }
        vec![]
    }

    fn on_sendable(
        &mut self,
        _ctx: &mut AppCtx,
        _conn: ConnectionHandle<Connected>,
        _buf: &mut [u8],
    ) -> (Duration, Size) {
        (Duration::ZERO, Size::ZERO)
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
        ctx: &mut AppCtx,
        err: SocketToApplicationErr,
    ) -> Vec<(Duration, ApplicationOutput)> {
        todo!()
    }
}
