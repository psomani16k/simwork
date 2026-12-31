//! Sends messages of zeros at a constant rate during `on`, then nothing during `off`, and repeats
//! that until stopped. A message is only sent if its share of the rate fits in the on period.
//!
//! Meant for UDP. On TCP a message that doesn't fit the send buffer is dropped, not sent later.

use simwork_core::{
    application::{events::ApplicationErr, interface::ApplicationImpl},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{
    address::Endpoint, bandwidth::Bandwidth, duration::Duration, size::Size, time::SimTime,
};

use crate::common::{Client, Output, Timer, ZeroSender, message_interval, whole_bytes};

pub struct OnOffSendApplication {
    client: Client,
    timer: Timer,
    messages: ZeroSender,
    interval: Duration,
    on: Duration,
    off: Duration,
    /// end of the current on period
    on_until: SimTime,
}

impl OnOffSendApplication {
    /// Panics if `message` is zero or not whole bytes, `rate` is zero, or `on` is too short for
    /// one message at `rate`
    pub fn new(
        remote: Endpoint,
        message: Size,
        rate: Bandwidth,
        on: Duration,
        off: Duration,
    ) -> Self {
        let bytes = whole_bytes(message);
        let interval = message_interval(bytes, rate);
        assert!(on >= interval, "on period is too short for one message");
        Self {
            client: Client::new(remote),
            timer: Timer::default(),
            messages: ZeroSender::new(bytes),
            interval,
            on,
            off,
            on_until: SimTime::default(),
        }
    }

    fn send(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        let Some(conn) = self.client.conn() else {
            return vec![];
        };
        let next = ctx.now() + self.interval;
        let delay = if next + self.interval <= self.on_until {
            self.interval
        } else {
            self.on_until + self.off - ctx.now()
        };
        vec![self.messages.send(conn), self.timer.start(ctx, delay)]
    }
}

impl ApplicationImpl for OnOffSendApplication {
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
        if ctx.now() >= self.on_until {
            self.on_until = ctx.now() + self.on;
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
        self.on_until = ctx.now() + self.on;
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

    /// When messages are sent, in us, for one message per ms
    fn send_times(on: Duration, off: Duration, count: usize) -> Vec<u128> {
        let mut h = Harness::new();
        h.wait(Duration::ms(5));
        let rate = Bandwidth::from_mega_bits_per_sec(8);
        let mut app = OnOffSendApplication::new(UDP, Size::from_bytes(1000), rate, on, off);
        let (_, conn) = h.connect(&mut app.client, UDP);
        let mut outputs = app.on_connected(&mut h.ctx(), conn);
        let mut times = vec![];
        for _ in 0..count {
            assert_eq!(outs(&outputs)[0], now(Out::Send(conn, 1000)));
            times.push(h.sim.now().as_us());
            let (delay, timer) = callback(&outputs);
            h.wait(delay);
            outputs = app.on_callback(&mut h.ctx(), timer);
        }
        times
    }

    #[test]
    fn sends_only_during_on_periods() {
        let times = send_times(Duration::ms(3), Duration::ms(10), 7);
        assert_eq!(times, [5000, 6000, 7000, 18000, 19000, 20000, 31000]);
    }

    #[test]
    fn message_that_does_not_fit_the_period_waits() {
        let times = send_times(Duration::us(2500), Duration::ms(1), 5);
        assert_eq!(times, [5000, 6000, 8500, 9500, 12000]);
    }

    #[test]
    fn no_off_period_is_a_constant_rate() {
        let times = send_times(Duration::ms(2), Duration::ZERO, 5);
        assert_eq!(times, [5000, 6000, 7000, 8000, 9000]);
    }

    #[test]
    #[should_panic(expected = "too short for one message")]
    fn on_period_without_room_panics() {
        send_times(Duration::us(999), Duration::ZERO, 1);
    }
}
