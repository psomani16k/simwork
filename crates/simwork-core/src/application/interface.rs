use crate::{
    application::events::{ApplicationErr, ApplicationOutput},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{address::Endpoint, duration::Duration, size::Size};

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
        bind: BindId,
        local: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)>;

    fn on_connected(
        &mut self,
        ctx: &mut AppCtx,
        conn: ConnectionId,
    ) -> Vec<(Duration, ApplicationOutput)>;

    fn on_accepted(
        &mut self,
        ctx: &mut AppCtx,
        conn: ConnectionId,
    ) -> Vec<(Duration, ApplicationOutput)>;

    /// `conn` is dead once this returns
    fn on_disconnected(
        &mut self,
        ctx: &mut AppCtx,
        conn: ConnectionId,
    ) -> Vec<(Duration, ApplicationOutput)>;

    /// fill `buf` and return how much was written; zero sends nothing
    fn on_sendable(
        &mut self,
        ctx: &mut AppCtx,
        conn: ConnectionId,
        buf: &mut [u8],
    ) -> (Duration, Size);

    fn on_receive(
        &mut self,
        ctx: &mut AppCtx,
        conn: ConnectionId,
        data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)>;

    fn on_receive_from(
        &mut self,
        ctx: &mut AppCtx,
        bind: BindId,
        from: Endpoint,
        data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)>;

    fn on_error(
        &mut self,
        ctx: &mut AppCtx,
        err: ApplicationErr,
    ) -> Vec<(Duration, ApplicationOutput)>;
}
