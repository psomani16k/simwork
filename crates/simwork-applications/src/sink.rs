use simwork_core::{
    application::{
        events::{ApplicationOutput, ApplicationErr},
        handles::{Connected, ConnectionHandle, Disconnected},
        interface::ApplicationImpl,
    },
    context::application::AppCtx,
    transport::{
        events::ApplicationToTransport,
        handles::{BindHandle, Bound, Unbound},
    },
};
use simwork_util::protocols::TransportLayerProtocol;
use simwork_util::{address::Endpoint, duration::Duration, id::CallbackId, size::Size};

pub struct SinkApplication {
    bind: Option<BindHandle<Bound>>,
    received: Size,
    sink: Endpoint,
}

impl ApplicationImpl for SinkApplication {
    fn on_start(&mut self, ctx: &mut AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        let bind: BindHandle<Unbound> = ctx.next_id();
        vec![(
            Duration::ZERO,
            ApplicationOutput::ToTransport(ApplicationToTransport::Bind(bind, self.sink)),
        )]
    }

    fn on_stop(&mut self, _ctx: &mut AppCtx) -> Vec<(Duration, ApplicationOutput)> {
        match self.bind.take() {
            Some(bind) => vec![(
                Duration::ZERO,
                ApplicationOutput::ToTransport(ApplicationToTransport::Unbind(bind)),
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
        _ctx: &mut AppCtx,
        bind: BindHandle<Bound>,
        local: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)> {
        self.bind = Some(bind);
        // UDP has no listen; datagrams arrive via `on_receive_from`
        match TransportLayerProtocol::from(local) {
            TransportLayerProtocol::Tcp => vec![(
                Duration::ZERO,
                ApplicationOutput::ToTransport(ApplicationToTransport::Listen(bind)),
            )],
            TransportLayerProtocol::Udp => vec![],
        }
    }

    fn on_connected(
        &mut self,
        _ctx: &mut AppCtx,
        _bind: BindHandle<Bound>,
        _conn: ConnectionHandle<Connected>,
        _remote: Endpoint,
    ) -> Vec<(Duration, ApplicationOutput)> {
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
        _conn: ConnectionHandle<Disconnected>,
    ) -> Vec<(Duration, ApplicationOutput)> {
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
        data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)> {
        self.received += Size::from_bytes(data.len() as u32);
        vec![]
    }

    fn on_receive_from(
        &mut self,
        _ctx: &mut AppCtx,
        _bind: BindHandle<Bound>,
        _from: Endpoint,
        data: Vec<u8>,
    ) -> Vec<(Duration, ApplicationOutput)> {
        self.received += Size::from_bytes(data.len() as u32);
        vec![]
    }

    fn on_socket_error(
        &mut self,
        _ctx: &mut AppCtx,
        _err: ApplicationErr,
    ) -> Vec<(Duration, ApplicationOutput)> {
        vec![]
    }
}
