//! Sends messages of zeros at a constant rate, headers not included, until stopped.
//!
//! Meant for UDP. On TCP a message that doesn't fit the send buffer is dropped, not sent later.

use simwork_core::{
    application::{events::ApplicationErr, interface::ApplicationImpl},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{address::Endpoint, bandwidth::Bandwidth, duration::Duration, size::Size};

use crate::common::{Client, Output, Timer, ZeroSender, message_interval, whole_bytes};

pub struct ConstantRateSendApplication {
    client: Client,
    timer: Timer,
    messages: ZeroSender,
    interval: Duration,
}

impl ConstantRateSendApplication {
    /// Panics if `message` is zero or not whole bytes, or `rate` is zero
    pub fn new(remote: Endpoint, message: Size, rate: Bandwidth) -> Self {
        let bytes = whole_bytes(message);
        Self {
            client: Client::new(remote),
            timer: Timer::default(),
            messages: ZeroSender::new(bytes),
            interval: message_interval(bytes, rate),
        }
    }

    fn send(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        let Some(conn) = self.client.conn() else {
            return vec![];
        };
        vec![
            self.messages.send(conn),
            self.timer.start(ctx, self.interval),
        ]
    }
}

impl ApplicationImpl for ConstantRateSendApplication {
    fn on_start(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        self.client.start(ctx)
    }

    fn on_stop(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        self.timer.cancel(ctx);
        self.client.stop()
    }

    fn on_callback(&mut self, ctx: &mut AppCtx, callback: CallbackId) -> Vec<Output> {
        if !self.timer.fired(callback) {
            return vec![];
        }
        self.send(ctx)
    }

    fn on_bound(&mut self, ctx: &mut AppCtx, bind: BindId, _local: Endpoint) -> Vec<Output> {
        self.client.on_bound(ctx, bind)
    }

    fn on_connected(&mut self, ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        if !self.client.is_current(conn) {
            return vec![];
        }
        self.send(ctx)
    }

    fn on_accepted(&mut self, _ctx: &mut AppCtx, _conn: ConnectionId) -> Vec<Output> {
        vec![]
    }

    fn on_disconnected(&mut self, ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        if self.client.is_current(conn) {
            self.timer.cancel(ctx);
        }
        self.client.on_disconnected(conn)
    }

    fn on_sendable(
        &mut self,
        _ctx: &mut AppCtx,
        _conn: ConnectionId,
        _buf: &mut [u8],
    ) -> (Duration, Size) {
        (Duration::ZERO, Size::ZERO)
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
    use crate::test_util::{Harness, Out, UDP, callback, now, outs};

    #[test]
    fn sends_one_message_per_interval() {
        let mut h = Harness::new();
        // 1000 bytes at 8 Mbit/s take 1 ms
        let rate = Bandwidth::from_mega_bits_per_sec(8);
        let mut app = ConstantRateSendApplication::new(UDP, Size::from_bytes(1000), rate);
        let (_, conn) = h.connect(&mut app.client, UDP);
        let mut outputs = app.on_connected(&mut h.ctx(), conn);
        for _ in 0..3 {
            let (delay, timer) = callback(&outputs);
            assert_eq!(delay, Duration::ms(1));
            assert_eq!(outs(&outputs)[0], now(Out::Send(conn, 1000)));
            outputs = app.on_callback(&mut h.ctx(), timer);
        }
        app.on_stop(&mut h.ctx());
        let (_, timer) = callback(&outputs);
        assert!(app.on_callback(&mut h.ctx(), timer).is_empty());
    }
}
