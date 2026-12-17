use simwork_core::{
    application::{
        events::{ApplicationOutput, ConnectionHandle, ConnectionStatus, SocketError},
        interface::ApplicationImpl,
    },
    context::application::AppCtx,
    socket::events::ApplicationToSocket,
};
use simwork_util::{address::Endpoint, duration::Duration, id::CallbackId, size::Size};

/// BulkSendApplication pushes 0's on the channel at the rate supported by the
/// underlaying stack.
pub struct BulkSendApplication {
    handle: Option<ConnectionHandle>,
    destination: Endpoint,
    source: Endpoint,
    sent: Size,
}

impl ApplicationImpl for BulkSendApplication {
    fn on_start(&mut self, _ctx: &AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        vec![(
            Duration::ZERO,
            ApplicationOutput::ToSocket(ApplicationToSocket::BindAndConnect(
                self.source,
                self.destination,
            )),
        )]
    }

    fn on_connection_status_update(
        &mut self,
        _ctx: &AppCtx,
        handle: ConnectionHandle,
        status: ConnectionStatus,
    ) -> Vec<(Duration, ApplicationOutput)> {
        match status {
            ConnectionStatus::Connected => {
                self.handle = Some(handle);
            }
            ConnectionStatus::Disconnected => {
                if self.handle == Some(handle) {
                    self.handle = None;
                }
            }
        }
        vec![]
    }

    fn on_sendable(
        &mut self,
        _ctx: &AppCtx,
        handle: ConnectionHandle,
        buf: &mut [u8],
    ) -> (Duration, Size) {
        if self.handle == Some(handle) {
            // the `buf` is already initialized as all 0 bytes
            let sendable = buf.len();
            let sendable_size = Size::from_bytes(sendable as u32);
            self.sent += sendable_size;
            (Duration::ZERO, sendable_size)
        } else {
            (Duration::ZERO, Size::ZERO)
        }
    }

    fn on_socket_error(
        &mut self,
        _ctx: &AppCtx,
        _handle: ConnectionHandle,
        _err: SocketError,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }

    fn on_receive(
        &mut self,
        _ctx: &AppCtx,
        _handle: ConnectionHandle,
        _data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }

    fn on_stop(&mut self, ctx: &AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        vec![(
            Duration::ZERO,
            ApplicationOutput::ToSocket(ApplicationToSocket::Unbind(self.source)),
        )]
    }

    fn on_callback(
        &mut self,
        _ctx: &AppCtx,
        _callback_id: CallbackId,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }
}
