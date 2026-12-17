use simwork_core::{
    application::{
        events::{ApplicationOutput, ConnectionHandle, ConnectionStatus, SocketError},
        interface::ApplicationImpl,
    },
    context::application::AppCtx,
    socket::events::ApplicationToSocket,
};
use simwork_util::{address::Endpoint, duration::Duration, id::CallbackId, size::Size};

pub struct SinkApplication {
    received: Size,
    sink: Endpoint,
}

impl ApplicationImpl for SinkApplication {
    fn on_start(&mut self, _ctx: &AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        vec![(
            Duration::ZERO,
            ApplicationOutput::ToSocket(ApplicationToSocket::Bind(self.sink)),
        )]
    }

    fn on_sendable(
        &mut self,
        _ctx: &AppCtx,
        _handle: ConnectionHandle,
        _buf: &mut [u8],
    ) -> (Duration, Size) {
        (Duration::ZERO, Size::ZERO)
    }

    fn on_socket_error(
        &mut self,
        _ctx: &AppCtx,
        _handle: ConnectionHandle,
        _err: SocketError,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }

    fn on_connection_status_update(
        &mut self,
        _ctx: &AppCtx,
        _handle: ConnectionHandle,
        _status: ConnectionStatus,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }

    fn on_receive(
        &mut self,
        _ctx: &AppCtx,
        _handle: ConnectionHandle,
        data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)> {
        self.received += Size::from_bytes(data.len() as u32);
        vec![]
    }

    fn on_stop(&mut self, _ctx: &AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        vec![(
            Duration::ZERO,
            ApplicationOutput::ToSocket(ApplicationToSocket::Unbind(self.sink)),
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
