//! Answers every `request` bytes it receives with `response` bytes, like a simple HTTP server.
//! Pair it with a `RequestClientApplication` that uses the same sizes.
//!
//! Meant for TCP. UDP loses messages and limits their size, and then the client waits forever.

use std::collections::HashMap;

use simwork_core::{
    application::{
        events::{ApplicationErr, ConnectionErr},
        interface::ApplicationImpl,
    },
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{address::Endpoint, duration::Duration, size::Size};

use crate::common::{Output, Server, ZeroSender, whole_bytes};

pub struct RequestServerApplication {
    server: Server,
    request: u64,
    response: u64,
    connections: HashMap<ConnectionId, Exchange>,
}

struct Exchange {
    /// bytes of the next request
    received: u64,
    responses: ZeroSender,
}

impl RequestServerApplication {
    /// Panics if a size is zero or not whole bytes
    pub fn new(local: Endpoint, request: Size, response: Size) -> Self {
        Self {
            server: Server::new(local),
            request: whole_bytes(request),
            response: whole_bytes(response),
            connections: HashMap::new(),
        }
    }
}

impl ApplicationImpl for RequestServerApplication {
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

    fn on_accepted(&mut self, _ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        let exchange = Exchange {
            received: 0,
            responses: ZeroSender::new(self.response),
        };
        self.connections.insert(conn, exchange);
        vec![]
    }

    fn on_disconnected(&mut self, _ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        self.connections.remove(&conn);
        vec![]
    }

    fn on_sendable(
        &mut self,
        _ctx: &mut AppCtx,
        conn: ConnectionId,
        buf: &mut [u8],
    ) -> (Duration, Size) {
        let filled = match self.connections.get_mut(&conn) {
            Some(exchange) if self.server.is_running() => exchange.responses.fill(buf),
            _ => Size::ZERO,
        };
        (Duration::ZERO, filled)
    }

    fn on_receive(&mut self, _ctx: &mut AppCtx, conn: ConnectionId, data: Vec<u8>) -> Vec<Output> {
        if !self.server.is_running() {
            return vec![];
        }
        let Some(exchange) = self.connections.get_mut(&conn) else {
            return vec![];
        };
        exchange.received += data.len() as u64;
        let mut output = vec![];
        while exchange.received >= self.request {
            exchange.received -= self.request;
            output.push(exchange.responses.send(conn));
        }
        output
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
            && let Some(exchange) = self.connections.get_mut(conn)
        {
            exchange.responses.on_refused();
        }
        self.server.on_error(err);
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{Harness, Out, TCP, now, outs};

    fn server(h: &mut Harness) -> (RequestServerApplication, BindId) {
        let (request, response) = (Size::from_bytes(10), Size::from_bytes(500));
        let mut app = RequestServerApplication::new(TCP, request, response);
        let started = app.on_start(&mut h.ctx());
        let bind = h.bind(&started);
        app.on_bound(&mut h.ctx(), bind, TCP);
        (app, bind)
    }

    #[test]
    fn answers_whole_requests_of_each_connection() {
        let mut h = Harness::new();
        let (mut app, bind) = server(&mut h);
        let (a, b) = (h.connection(bind, TCP), h.connection(bind, TCP));
        app.on_accepted(&mut h.ctx(), a);
        app.on_accepted(&mut h.ctx(), b);
        let mut receive = |conn, bytes| outs(&app.on_receive(&mut h.ctx(), conn, vec![0; bytes]));
        assert_eq!(receive(a, 9), []);
        assert_eq!(receive(b, 9), []);
        assert_eq!(receive(a, 1), [now(Out::Send(a, 500))]);
        assert_eq!(receive(b, 11), [now(Out::Send(b, 500)); 2]);
    }

    #[test]
    fn refused_response_goes_out_when_writable() {
        let mut h = Harness::new();
        let (mut app, bind) = server(&mut h);
        let conn = h.connection(bind, TCP);
        app.on_accepted(&mut h.ctx(), conn);
        app.on_receive(&mut h.ctx(), conn, vec![0; 10]);
        let err = ApplicationErr::Connection(conn, ConnectionErr::NoBufferSpace);
        app.on_error(&mut h.ctx(), err);
        for bytes in [400, 100, 0] {
            let filled = app.on_sendable(&mut h.ctx(), conn, &mut [0; 400]);
            assert_eq!(filled, (Duration::ZERO, Size::from_bytes(bytes)));
        }
    }

    #[test]
    fn forgets_closed_connections() {
        let mut h = Harness::new();
        let (mut app, bind) = server(&mut h);
        let conn = h.connection(bind, TCP);
        app.on_accepted(&mut h.ctx(), conn);
        app.on_disconnected(&mut h.ctx(), conn);
        assert!(app.connections.is_empty());
    }
}
