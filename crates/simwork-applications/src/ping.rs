//! Sends a numbered message at once and then after every `delay`, and measures how long each takes
//! to come back. Needs an `EchoServerApplication` at the remote. Works on TCP and UDP.
//! A ping that doesn't fit the send buffer is skipped and isn't counted as lost.

use std::collections::HashMap;

use simwork_core::{
    application::{events::ApplicationErr, interface::ApplicationImpl},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{address::Endpoint, duration::Duration, size::Size, time::SimTime};

use crate::common::{Client, Output, Timer, send_whole, whole_bytes};

const SEQUENCE_BYTES: usize = 8;

pub struct PingApplication {
    client: Client,
    timer: Timer,
    message: usize,
    delay: Duration,
    next_sequence: u64,
    /// pings without a reply, by sequence number
    waiting: HashMap<u64, SimTime>,
    /// start of a reply that isn't complete yet, TCP may split them anywhere
    partial: Vec<u8>,
    round_trips: Vec<Duration>,
}

impl PingApplication {
    /// Panics if `message` is under 8 bytes or not whole bytes, or `delay` is zero
    pub fn new(remote: Endpoint, message: Size, delay: Duration) -> Self {
        let message = whole_bytes(message) as usize;
        assert!(
            message >= SEQUENCE_BYTES,
            "a ping needs {SEQUENCE_BYTES} bytes for its number"
        );
        assert!(!delay.is_zero(), "delay must not be zero");
        Self {
            client: Client::new(remote),
            timer: Timer::default(),
            message,
            delay,
            next_sequence: 0,
            waiting: HashMap::new(),
            partial: Vec::new(),
            round_trips: Vec::new(),
        }
    }

    fn ping(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        let Some(conn) = self.client.conn() else {
            return vec![];
        };
        let mut data = vec![0u8; self.message];
        data[..SEQUENCE_BYTES].copy_from_slice(&self.next_sequence.to_be_bytes());
        let ping = send_whole(ctx, conn, data);
        if ping.is_some() {
            self.waiting.insert(self.next_sequence, ctx.now());
            self.next_sequence += 1;
        }
        let timer = self.timer.start(ctx, self.delay);
        ping.into_iter().chain([timer]).collect()
    }
}

impl ApplicationImpl for PingApplication {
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
        self.ping(ctx)
    }

    fn on_bound(&mut self, ctx: &mut AppCtx, bind: BindId, _local: Endpoint) -> Vec<Output> {
        self.client.on_bound(ctx, bind)
    }

    fn on_connected(&mut self, ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        if !self.client.is_current(conn) {
            return vec![];
        }
        self.waiting.clear();
        self.partial.clear();
        self.ping(ctx)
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

    fn on_receive(&mut self, ctx: &mut AppCtx, conn: ConnectionId, data: Vec<u8>) -> Vec<Output> {
        if !self.client.is_current(conn) {
            return vec![];
        }
        self.partial.extend(data);
        while self.partial.len() >= self.message {
            let reply: Vec<u8> = self.partial.drain(..self.message).collect();
            let (sequence, _) = reply
                .split_first_chunk::<SEQUENCE_BYTES>()
                .expect("checked in new");
            // `None` for a duplicate
            if let Some(sent_at) = self.waiting.remove(&u64::from_be_bytes(*sequence)) {
                self.round_trips.push(ctx.now() - sent_at);
            }
        }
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

    fn ping(h: &mut Harness, bytes: u32) -> (PingApplication, ConnectionId, Vec<Output>) {
        let mut app = PingApplication::new(UDP, Size::from_bytes(bytes), Duration::ms(10));
        let (_, conn) = h.connect(&mut app.client, UDP);
        let outputs = app.on_connected(&mut h.ctx(), conn);
        (app, conn, outputs)
    }

    #[test]
    fn matches_replies_by_number() {
        let mut h = Harness::new();
        let (mut app, conn, first) = ping(&mut h, 20);
        assert_eq!(outs(&first)[0], now(Out::Send(conn, 20)));
        let (delay, timer) = callback(&first);
        h.wait(delay);
        let second = app.on_callback(&mut h.ctx(), timer);
        let (delay, timer) = callback(&second);
        h.wait(delay);
        let third = app.on_callback(&mut h.ctx(), timer);
        h.wait(Duration::ms(1));

        // the second is lost, the third overtakes the first and arrives twice
        for reply in [&third, &third, &first] {
            app.on_receive(&mut h.ctx(), conn, sent(reply));
        }
        assert_eq!(app.round_trips, [Duration::ms(1), Duration::ms(21)]);
        assert_eq!(app.waiting.len(), 1);
    }

    #[test]
    fn puts_split_and_joined_replies_back_together() {
        let mut h = Harness::new();
        let (mut app, conn, first) = ping(&mut h, 20);
        let (_, timer) = callback(&first);
        let mut stream = sent(&first);
        stream.extend(sent(&app.on_callback(&mut h.ctx(), timer)));
        for (part, complete) in [(&stream[..5], 0), (&stream[5..30], 1), (&stream[30..], 2)] {
            app.on_receive(&mut h.ctx(), conn, part.to_vec());
            assert_eq!(app.round_trips.len(), complete);
        }
    }

    #[test]
    fn skipped_ping_is_not_waited_for() {
        let mut h = Harness::new();
        let (mut app, conn, first) = ping(&mut h, 20);
        let (_, timer) = callback(&first);
        h.set_space(conn, 19);
        let skipped = app.on_callback(&mut h.ctx(), timer);
        assert!(sent(&skipped).is_empty());
        assert_eq!(app.waiting.len(), 1);
        let (_, timer) = callback(&skipped);
        h.set_space(conn, 20);
        let second = app.on_callback(&mut h.ctx(), timer);
        assert_eq!(sent(&second)[..SEQUENCE_BYTES], 1u64.to_be_bytes());
    }

    #[test]
    #[should_panic(expected = "a ping needs 8 bytes")]
    fn message_without_room_for_the_number_panics() {
        ping(&mut Harness::new(), 7);
    }
}
