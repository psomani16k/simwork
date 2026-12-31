//! Sends a short fixed message at once and then after every `delay`. Works on TCP and UDP.
//! A message that doesn't fit the send buffer is skipped.

use simwork_core::{
    application::{events::ApplicationErr, interface::ApplicationImpl},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{address::Endpoint, duration::Duration};

use crate::common::{Client, Output, Timer, send_whole};

const MESSAGE: &[u8] = b"Hello! Are you alive?";

pub struct HeartBeatSendApplication {
    client: Client,
    timer: Timer,
    delay: Duration,
}

impl HeartBeatSendApplication {
    /// Panics if `delay` is zero
    pub fn new(remote: Endpoint, delay: Duration) -> Self {
        assert!(!delay.is_zero(), "delay must not be zero");
        Self {
            client: Client::new(remote),
            timer: Timer::default(),
            delay,
        }
    }

    fn beat(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        let Some(conn) = self.client.conn() else {
            return vec![];
        };
        let beat = send_whole(ctx, conn, MESSAGE.to_vec());
        let timer = self.timer.start(ctx, self.delay);
        beat.into_iter().chain([timer]).collect()
    }
}

impl ApplicationImpl for HeartBeatSendApplication {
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
        self.beat(ctx)
    }

    fn on_bound(&mut self, ctx: &mut AppCtx, bind: BindId, _local: Endpoint) -> Vec<Output> {
        self.client.on_bound(ctx, bind)
    }

    fn on_connected(&mut self, ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        if !self.client.is_current(conn) {
            return vec![];
        }
        self.beat(ctx)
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

    fn on_sendable(&mut self, _ctx: &mut AppCtx, _conn: ConnectionId) -> Vec<Output> {
        vec![]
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
    use crate::test_util::{Harness, Out, UDP, callback, now, outs, sent};

    #[test]
    fn beats_at_once_and_after_every_delay() {
        let mut h = Harness::new();
        let mut app = HeartBeatSendApplication::new(UDP, Duration::sec(1));
        let (_, conn) = h.connect(&mut app.client, UDP);
        let mut outputs = app.on_connected(&mut h.ctx(), conn);
        for _ in 0..3 {
            let (delay, timer) = callback(&outputs);
            assert_eq!(delay, Duration::sec(1));
            assert_eq!(outs(&outputs)[0], now(Out::Send(conn, MESSAGE.len())));
            assert_eq!(sent(&outputs), MESSAGE);
            outputs = app.on_callback(&mut h.ctx(), timer);
        }
    }

    #[test]
    fn skips_a_beat_that_does_not_fit() {
        let mut h = Harness::new();
        let mut app = HeartBeatSendApplication::new(UDP, Duration::sec(1));
        let (_, conn) = h.connect(&mut app.client, UDP);
        h.set_space(conn, 5);
        let outputs = app.on_connected(&mut h.ctx(), conn);
        assert_eq!(outputs.len(), 1);
        let (_, timer) = callback(&outputs);
        h.set_space(conn, 100);
        assert!(app.on_sendable(&mut h.ctx(), conn).is_empty());
        assert_eq!(sent(&app.on_callback(&mut h.ctx(), timer)), MESSAGE);
    }

    #[test]
    fn stops_beating_when_disconnected() {
        let mut h = Harness::new();
        let mut app = HeartBeatSendApplication::new(UDP, Duration::sec(1));
        let (bind, conn) = h.connect(&mut app.client, UDP);
        let (_, timer) = callback(&app.on_connected(&mut h.ctx(), conn));
        let outputs = app.on_disconnected(&mut h.ctx(), conn);
        assert_eq!(outs(&outputs), [now(Out::Unbind(bind))]);
        assert!(app.on_callback(&mut h.ctx(), timer).is_empty());
    }

    #[test]
    fn connecting_after_stop_sends_nothing() {
        let mut h = Harness::new();
        let mut app = HeartBeatSendApplication::new(UDP, Duration::sec(1));
        let (_, conn) = h.connect(&mut app.client, UDP);
        app.on_stop(&mut h.ctx());
        assert!(app.on_connected(&mut h.ctx(), conn).is_empty());
    }

    #[test]
    #[should_panic(expected = "delay must not be zero")]
    fn zero_delay_panics() {
        HeartBeatSendApplication::new(UDP, Duration::ZERO);
    }
}
