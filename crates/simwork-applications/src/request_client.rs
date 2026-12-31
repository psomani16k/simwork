//! Sends a request, waits for the whole response, waits for `delay` and repeats, `count` times in
//! total. Then it closes. Pair it with a `RequestServerApplication` that uses the same sizes.
//!
//! Meant for TCP. UDP loses messages and limits their size, and then this waits forever.

use simwork_core::{
    application::{
        events::{ApplicationErr, ConnectionErr},
        interface::ApplicationImpl,
    },
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{address::Endpoint, duration::Duration, size::Size, time::SimTime};

use crate::common::{Client, Output, Timer, ZeroSender, whole_bytes};

pub struct RequestClientApplication {
    client: Client,
    timer: Timer,
    requests: ZeroSender,
    response: u64,
    delay: Duration,
    count: u32,
    /// requests not answered yet
    remaining: u32,
    /// when the open request was sent
    sent_at: SimTime,
    /// bytes of the open response
    received: u64,
    /// from sending a request to the last byte of its response
    response_times: Vec<Duration>,
}

impl RequestClientApplication {
    /// Panics if a size is zero or not whole bytes, or `count` is zero
    pub fn new(
        remote: Endpoint,
        request: Size,
        response: Size,
        delay: Duration,
        count: u32,
    ) -> Self {
        assert!(count > 0, "count must not be zero");
        Self {
            client: Client::new(remote),
            timer: Timer::default(),
            requests: ZeroSender::new(whole_bytes(request)),
            response: whole_bytes(response),
            delay,
            count,
            remaining: 0,
            sent_at: SimTime::default(),
            received: 0,
            response_times: Vec::new(),
        }
    }

    fn request(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        let Some(conn) = self.client.conn() else {
            return vec![];
        };
        self.sent_at = ctx.now();
        self.received = 0;
        vec![self.requests.send(conn)]
    }
}

impl ApplicationImpl for RequestClientApplication {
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
        self.request(ctx)
    }

    fn on_bound(&mut self, ctx: &mut AppCtx, bind: BindId, _local: Endpoint) -> Vec<Output> {
        self.client.on_bound(ctx, bind)
    }

    fn on_connected(&mut self, ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        if !self.client.is_current(conn) {
            return vec![];
        }
        self.remaining = self.count;
        self.requests.clear();
        self.request(ctx)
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
        conn: ConnectionId,
        buf: &mut [u8],
    ) -> (Duration, Size) {
        if !self.client.is_current(conn) {
            return (Duration::ZERO, Size::ZERO);
        }
        (Duration::ZERO, self.requests.fill(buf))
    }

    fn on_receive(&mut self, ctx: &mut AppCtx, conn: ConnectionId, data: Vec<u8>) -> Vec<Output> {
        if !self.client.is_current(conn) || self.received >= self.response {
            return vec![];
        }
        self.received += data.len() as u64;
        if self.received < self.response {
            return vec![];
        }
        self.response_times.push(ctx.now() - self.sent_at);
        self.remaining -= 1;
        if self.remaining == 0 {
            return self.client.stop();
        }
        vec![self.timer.start(ctx, self.delay)]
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
        if let ApplicationErr::Connection(conn, ConnectionErr::NoBufferSpace) = &err
            && self.client.is_current(*conn)
        {
            self.requests.on_refused();
        }
        self.client.on_error(err);
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{Harness, Out, TCP, callback, now, outs};

    fn client(h: &mut Harness) -> (RequestClientApplication, BindId, ConnectionId) {
        let (request, response) = (Size::from_bytes(10), Size::from_bytes(500));
        let delay = Duration::ms(5);
        let mut app = RequestClientApplication::new(TCP, request, response, delay, 2);
        let (bind, conn) = h.connect(&mut app.client, TCP);
        let outputs = app.on_connected(&mut h.ctx(), conn);
        assert_eq!(outs(&outputs), [now(Out::Send(conn, 10))]);
        (app, bind, conn)
    }

    #[test]
    fn sends_the_next_request_after_the_response_and_then_closes() {
        let mut h = Harness::new();
        let (mut app, bind, conn) = client(&mut h);
        h.wait(Duration::ms(1));
        assert!(app.on_receive(&mut h.ctx(), conn, vec![0; 499]).is_empty());
        h.wait(Duration::ms(1));
        let (delay, timer) = callback(&app.on_receive(&mut h.ctx(), conn, vec![0; 1]));
        assert_eq!(delay, Duration::ms(5));
        h.wait(delay);
        let outputs = app.on_callback(&mut h.ctx(), timer);
        assert_eq!(outs(&outputs), [now(Out::Send(conn, 10))]);
        h.wait(Duration::ms(3));
        let outputs = app.on_receive(&mut h.ctx(), conn, vec![0; 500]);
        assert_eq!(outs(&outputs), [now(Out::Unbind(bind))]);
        assert_eq!(app.response_times, [Duration::ms(2), Duration::ms(3)]);
        assert!(app.on_disconnected(&mut h.ctx(), conn).is_empty());
    }

    #[test]
    fn refused_request_goes_out_when_writable() {
        let mut h = Harness::new();
        let (mut app, _, conn) = client(&mut h);
        let err = ApplicationErr::Connection(conn, ConnectionErr::NoBufferSpace);
        app.on_error(&mut h.ctx(), err);
        let filled = app.on_sendable(&mut h.ctx(), conn, &mut [0; 400]);
        assert_eq!(filled, (Duration::ZERO, Size::from_bytes(10)));
    }

    #[test]
    fn disconnecting_between_requests_stops_the_timer() {
        let mut h = Harness::new();
        let (mut app, bind, conn) = client(&mut h);
        let (_, timer) = callback(&app.on_receive(&mut h.ctx(), conn, vec![0; 500]));
        let outputs = app.on_disconnected(&mut h.ctx(), conn);
        assert_eq!(outs(&outputs), [now(Out::Unbind(bind))]);
        assert!(app.on_callback(&mut h.ctx(), timer).is_empty());
    }
}
