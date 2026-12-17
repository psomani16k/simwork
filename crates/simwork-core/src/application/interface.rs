use crate::{
    application::events::{ApplicationOutput, ConnectionHandle, ConnectionStatus, SocketError},
    context::application::AppCtx,
};
use simwork_util::{duration::Duration, id::CallbackId, size::Size};

pub trait ApplicationImpl {
    /// called when the application is started
    fn on_start(&mut self, ctx: &AppCtx) -> Vec<(Duration, ApplicationOutput)>;

    /// Socket layer requesting for more data if available
    fn on_sendable(
        &mut self,
        ctx: &AppCtx,
        handle: ConnectionHandle,
        buf: &mut [u8],
    ) -> (Duration, Size);

    /// Errors thrown by socket arrive here
    fn on_socket_error(
        &mut self,
        ctx: &AppCtx,
        handle: ConnectionHandle,
        err: SocketError,
    ) -> Vec<(Duration, ApplicationOutput)>;

    /// Called when there is an update from the socket regarding the connection status
    fn on_connection_status_update(
        &mut self,
        ctx: &AppCtx,
        handle: ConnectionHandle,
        status: ConnectionStatus,
    ) -> Vec<(Duration, ApplicationOutput)>;

    /// Called when socket has data to give to the application
    fn on_receive(
        &mut self,
        ctx: &AppCtx,
        handle: ConnectionHandle,
        data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)>;

    /// called when the application is to be stopped
    fn on_stop(&mut self, ctx: &AppCtx) -> Vec<(Duration, ApplicationOutput)>;

    fn on_callback(
        &mut self,
        ctx: &AppCtx,
        callback_id: CallbackId,
    ) -> Vec<(Duration, ApplicationOutput)>;
}
