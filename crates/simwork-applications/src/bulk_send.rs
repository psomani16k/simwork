//! Sends zeros as fast as the transport takes them, until stopped.
//!
//! Only sensible on TCP, where buffer space is freed as data is acknowledged. On UDP nothing slows
//! it down: if the space is freed at once, it sends forever without time moving on.

use simwork_core::{
    application::{events::ApplicationErr, interface::ApplicationImpl},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::address::Endpoint;

use crate::common::{Client, Output, send_whole};

pub struct BulkSendApplication {
    client: Client,
}

impl BulkSendApplication {
    pub fn new(remote: Endpoint) -> Self {
        Self {
            client: Client::new(remote),
        }
    }
}

impl ApplicationImpl for BulkSendApplication {
    fn on_start(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        self.client.start(ctx)
    }

    fn on_stop(&mut self, _ctx: &mut AppCtx) -> Vec<Output> {
        self.client.stop()
    }

    fn on_callback(&mut self, _ctx: &mut AppCtx, _callback: CallbackId) -> Vec<Output> {
        vec![]
    }

    fn on_bound(&mut self, ctx: &mut AppCtx, bind: BindId, _local: Endpoint) -> Vec<Output> {
        self.client.on_bound(ctx, bind)
    }

    fn on_connected(&mut self, _ctx: &mut AppCtx, _conn: ConnectionId) -> Vec<Output> {
        vec![]
    }

    fn on_accepted(&mut self, _ctx: &mut AppCtx, _conn: ConnectionId) -> Vec<Output> {
        vec![]
    }

    fn on_disconnected(&mut self, _ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        self.client.on_disconnected(conn)
    }

    fn on_sendable(&mut self, ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        if !self.client.is_current(conn) {
            return vec![];
        }
        let space = ctx.sendable_space(conn).as_bytes();
        send_whole(ctx, conn, vec![0; space as usize])
            .into_iter()
            .collect()
    }

    fn on_receive(
        &mut self,
        _ctx: &mut AppCtx,
        _conn: ConnectionId,
        _data: Vec<u8>,
    ) -> Vec<Output> {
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
        self.client.on_error(err);
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{Harness, Out, TCP, now, outs};
    use simwork_util::size::Size;

    #[test]
    fn fills_every_buffer_until_stopped() {
        let mut h = Harness::new();
        let mut app = BulkSendApplication::new(TCP);
        let (_, conn) = h.connect(&mut app.client, TCP);
        assert!(app.on_connected(&mut h.ctx(), conn).is_empty());
        for bytes in [1500, 1] {
            h.set_space(conn, bytes);
            let outputs = app.on_sendable(&mut h.ctx(), conn);
            assert_eq!(outs(&outputs), [now(Out::Send(conn, bytes as usize))]);
            assert_eq!(h.ctx().sendable_space(conn), Size::ZERO);
            assert!(app.on_sendable(&mut h.ctx(), conn).is_empty());
        }
        app.on_stop(&mut h.ctx());
        h.set_space(conn, 10);
        assert!(app.on_sendable(&mut h.ctx(), conn).is_empty());
    }
}
