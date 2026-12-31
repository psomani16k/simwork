//! Sends everything it receives back to where it came from. Works on TCP and UDP.
//!
//! Data refused with `NoBufferSpace` is lost, because the error doesn't return it. On TCP that
//! leaves a hole in the stream, so keep the traffic below what the send buffer can take.

use simwork_core::{
    application::{events::ApplicationErr, interface::ApplicationImpl},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
    transport::events::ApplicationToTransport,
};
use simwork_util::{address::Endpoint, duration::Duration, size::Size};

use crate::common::{Output, Server, to_transport};

pub struct EchoServerApplication {
    server: Server,
}

impl EchoServerApplication {
    pub fn new(local: Endpoint) -> Self {
        Self {
            server: Server::new(local),
        }
    }
}

impl ApplicationImpl for EchoServerApplication {
    fn on_start(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        self.server.start(ctx)
    }

    fn on_stop(&mut self, _ctx: &mut AppCtx) -> Vec<Output> {
        self.server.stop()
    }

    fn on_callback(&mut self, _ctx: &mut AppCtx, _callback: CallbackId) -> Vec<Output> {
        vec![]
    }

    fn on_bound(&mut self, _ctx: &mut AppCtx, bind: BindId, _local: Endpoint) -> Vec<Output> {
        self.server.on_bound(bind)
    }

    fn on_connected(&mut self, _ctx: &mut AppCtx, _conn: ConnectionId) -> Vec<Output> {
        vec![]
    }

    fn on_accepted(&mut self, _ctx: &mut AppCtx, _conn: ConnectionId) -> Vec<Output> {
        vec![]
    }

    fn on_disconnected(&mut self, _ctx: &mut AppCtx, _conn: ConnectionId) -> Vec<Output> {
        vec![]
    }

    fn on_sendable(
        &mut self,
        _ctx: &mut AppCtx,
        _conn: ConnectionId,
        _buf: &mut [u8],
    ) -> (Duration, Size) {
        (Duration::ZERO, Size::ZERO)
    }

    fn on_receive(&mut self, _ctx: &mut AppCtx, conn: ConnectionId, data: Vec<u8>) -> Vec<Output> {
        if !self.server.is_running() {
            return vec![];
        }
        vec![to_transport(ApplicationToTransport::Send(conn, data))]
    }

    fn on_receive_from(
        &mut self,
        _ctx: &mut AppCtx,
        _bind: BindId,
        _from: Endpoint,
        _data: Vec<u8>,
    ) -> Vec<Output> {
        vec![]
    }

    fn on_error(&mut self, _ctx: &mut AppCtx, err: ApplicationErr) -> Vec<Output> {
        self.server.on_error(err);
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{Harness, Out, UDP, now, outs, sent};

    #[test]
    fn returns_the_same_bytes_until_stopped() {
        let mut h = Harness::new();
        let mut app = EchoServerApplication::new(UDP);
        let started = app.on_start(&mut h.ctx());
        let bind = h.bind(&started);
        app.on_bound(&mut h.ctx(), bind, UDP);
        let conn = h.connection(bind, UDP);

        let echo = app.on_receive(&mut h.ctx(), conn, vec![1, 2, 3]);
        assert_eq!(outs(&echo), [now(Out::Send(conn, 3))]);
        assert_eq!(sent(&echo), [1, 2, 3]);

        assert_eq!(outs(&app.on_stop(&mut h.ctx())), [now(Out::Unbind(bind))]);
        assert!(app.on_receive(&mut h.ctx(), conn, vec![1]).is_empty());
    }
}
