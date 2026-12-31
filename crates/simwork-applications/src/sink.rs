//! Accepts every connection and throws away what it receives. Works on TCP and UDP.

use simwork_core::{
    application::{events::ApplicationErr, interface::ApplicationImpl},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{address::Endpoint, duration::Duration, size::Size};

use crate::common::{Output, Server};

pub struct SinkApplication {
    server: Server,
    received: Size,
}

impl SinkApplication {
    pub fn new(local: Endpoint) -> Self {
        Self {
            server: Server::new(local),
            received: Size::ZERO,
        }
    }
}

impl ApplicationImpl for SinkApplication {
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

    fn on_receive(&mut self, _ctx: &mut AppCtx, _conn: ConnectionId, data: Vec<u8>) -> Vec<Output> {
        self.received += Size::from_bits(data.len() as u64 * 8);
        vec![]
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
    use crate::test_util::{Harness, Out, UDP, now, outs};

    #[test]
    fn counts_the_bytes_of_every_connection() {
        let mut h = Harness::new();
        let mut app = SinkApplication::new(UDP);
        let started = app.on_start(&mut h.ctx());
        let bind = h.bind(&started);
        let outputs = app.on_bound(&mut h.ctx(), bind, UDP);
        assert_eq!(outs(&outputs), [now(Out::Listen(bind))]);
        for bytes in [10, 0, 7] {
            let conn = h.connection(bind, UDP);
            assert!(app.on_accepted(&mut h.ctx(), conn).is_empty());
            assert!(
                app.on_receive(&mut h.ctx(), conn, vec![1; bytes])
                    .is_empty()
            );
        }
        assert_eq!(app.received, Size::from_bytes(17));
    }
}
