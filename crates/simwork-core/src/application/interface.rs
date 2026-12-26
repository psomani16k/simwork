use crate::{
    application::{
        events::{ApplicationOutput, SocketToApplicationErr},
        handles::{Connected, ConnectionHandle, Disconnected},
    },
    context::application::AppCtx,
    socket::handles::{BindHandle, Bound},
};
use simwork_util::{address::Endpoint, duration::Duration, id::CallbackId, size::Size};

pub trait ApplicationImpl {
    fn on_start(&mut self, ctx: &mut AppCtx) -> Vec<(Duration, ApplicationOutput)>;

    fn on_stop(&mut self, ctx: &mut AppCtx) -> Vec<(Duration, ApplicationOutput)>;

    fn on_callback(
        &mut self,
        ctx: &mut AppCtx,
        callback_id: CallbackId,
    ) -> Vec<(Duration, ApplicationOutput)>;

    fn on_bound(
        &mut self,
        ctx: &mut AppCtx,
        bind: BindHandle<Bound>,
        local: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)>;

    fn on_connected(
        &mut self,
        ctx: &mut AppCtx,
        bind: BindHandle<Bound>,
        conn: ConnectionHandle<Connected>,
        remote: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)>;

    fn on_accepted(
        &mut self,
        ctx: &mut AppCtx,
        bind: BindHandle<Bound>,
        conn: ConnectionHandle<Connected>,
        remote: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)>;

    /// `conn` is dead once this returns
    fn on_disconnected(
        &mut self,
        ctx: &mut AppCtx,
        conn: ConnectionHandle<Disconnected>,
    ) -> Vec<(Duration, ApplicationOutput)>;

    /// fill `buf` and return how much was written; zero sends nothing
    fn on_sendable(
        &mut self,
        ctx: &mut AppCtx,
        conn: ConnectionHandle<Connected>,
        buf: &mut [u8],
    ) -> (Duration, Size);

    fn on_receive(
        &mut self,
        ctx: &mut AppCtx,
        conn: ConnectionHandle<Connected>,
        data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)>;

    fn on_receive_from(
        &mut self,
        ctx: &mut AppCtx,
        bind: BindHandle<Bound>,
        from: Endpoint,
        data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)>;

    fn on_socket_error(
        &mut self,
        ctx: &mut AppCtx,
        err: SocketToApplicationErr,
    ) -> Vec<(Duration, ApplicationOutput)>;
}
