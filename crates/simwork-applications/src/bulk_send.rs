//! Sends zeros as fast as the transport takes them, until stopped.
//!
//! Only sensible on TCP, where `Writable` follows the send buffer and congestion control. On UDP
//! nothing slows it down: with no `Writable` it sends nothing, and with too many it never ends.

use simwork_core::{
    application::{events::ApplicationErr, interface::ApplicationImpl},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{address::Endpoint, duration::Duration, size::Size};

use crate::common::{Client, Output};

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

    fn on_sendable(
        &mut self,
        _ctx: &mut AppCtx,
        conn: ConnectionId,
        buf: &mut [u8],
    ) -> (Duration, Size) {
        if !self.client.is_current(conn) {
            return (Duration::ZERO, Size::ZERO);
        }
        // `buf` is already zeroed
        (Duration::ZERO, Size::from_bits(buf.len() as u64 * 8))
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
    use crate::test_util::{Harness, TCP};

    #[test]
    fn fills_every_buffer_until_stopped() {
        let mut h = Harness::new();
        let mut app = BulkSendApplication::new(TCP);
        let (_, conn) = h.connect(&mut app.client, TCP);
        assert!(app.on_connected(&mut h.ctx(), conn).is_empty());
        for bytes in [1500, 1] {
            let filled = app.on_sendable(&mut h.ctx(), conn, &mut vec![0; bytes as usize]);
            assert_eq!(filled, (Duration::ZERO, Size::from_bytes(bytes)));
        }
        app.on_stop(&mut h.ctx());
        let filled = app.on_sendable(&mut h.ctx(), conn, &mut [0; 10]);
        assert_eq!(filled, (Duration::ZERO, Size::ZERO));
    }
}
