//! Sends everything it receives back to where it came from. Works on TCP and UDP.
//!
//! What doesn't fit the send buffer waits in the app, without a limit. It keeps growing if data
//! arrives faster than it can go back.

use std::collections::{HashMap, VecDeque};

use simwork_core::{
    application::{events::ApplicationErr, interface::ApplicationImpl},
    context::{application::AppCtx, bind::BindId, callback::CallbackId, connection::ConnectionId},
};
use simwork_util::{address::Endpoint, duration::Duration};

use crate::common::{Output, Server};

pub struct EchoServerApplication {
    server: Server,
    /// what still has to go back, each entry as it was received so datagrams aren't joined
    waiting: HashMap<ConnectionId, VecDeque<VecDeque<u8>>>,
}

impl EchoServerApplication {
    pub fn new(local: Endpoint) -> Self {
        Self {
            server: Server::new(local),
            waiting: HashMap::new(),
        }
    }

    fn echo(&mut self, ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        let mut outputs = vec![];
        if !self.server.is_running() {
            return outputs;
        }
        let Some(waiting) = self.waiting.get_mut(&conn) else {
            return outputs;
        };
        while let Some(data) = waiting.front_mut() {
            outputs.extend(ctx.send_event(conn, data, Duration::ZERO));
            if !data.is_empty() {
                break;
            }
            waiting.pop_front();
        }
        outputs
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

    fn on_disconnected(&mut self, _ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        self.waiting.remove(&conn);
        vec![]
    }

    fn on_sendable(&mut self, ctx: &mut AppCtx, conn: ConnectionId) -> Vec<Output> {
        self.echo(ctx, conn)
    }

    fn on_receive(&mut self, ctx: &mut AppCtx, conn: ConnectionId, data: Vec<u8>) -> Vec<Output> {
        if !self.server.is_running() {
            return vec![];
        }
        self.waiting.entry(conn).or_default().push_back(data.into());
        self.echo(ctx, conn)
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
    use crate::test_util::{Harness, Out, TCP, UDP, now, outs, sent};

    fn server(h: &mut Harness, local: Endpoint) -> (EchoServerApplication, BindId, ConnectionId) {
        let mut app = EchoServerApplication::new(local);
        let started = app.on_start(&mut h.ctx());
        let bind = h.bind(&started);
        app.on_bound(&mut h.ctx(), bind, local);
        let conn = h.connection(bind, local);
        (app, bind, conn)
    }

    #[test]
    fn full_buffer_delays_the_stream_but_keeps_every_byte_in_order() {
        let mut h = Harness::new();
        let (mut app, _, conn) = server(&mut h, TCP);
        h.set_space(conn, 4);
        let mut echoed = sent(&app.on_receive(&mut h.ctx(), conn, vec![1, 2, 3]));
        echoed.extend(sent(&app.on_receive(&mut h.ctx(), conn, vec![4, 5, 6])));
        assert_eq!(echoed, [1, 2, 3, 4]);
        for _ in 0..2 {
            h.set_space(conn, 1);
            echoed.extend(sent(&app.on_sendable(&mut h.ctx(), conn)));
        }
        assert_eq!(echoed, [1, 2, 3, 4, 5, 6]);
        h.set_space(conn, 1);
        assert!(app.on_sendable(&mut h.ctx(), conn).is_empty());
        app.on_disconnected(&mut h.ctx(), conn);
        assert!(app.waiting.is_empty());
    }

    #[test]
    fn datagrams_are_not_joined_or_split() {
        let mut h = Harness::new();
        let (mut app, _, conn) = server(&mut h, UDP);
        h.set_space(conn, 0);
        for bytes in [3, 2, 4] {
            assert!(
                app.on_receive(&mut h.ctx(), conn, vec![0; bytes])
                    .is_empty()
            );
        }
        h.set_space(conn, 7);
        let outputs = app.on_sendable(&mut h.ctx(), conn);
        assert_eq!(
            outs(&outputs),
            [now(Out::Send(conn, 3)), now(Out::Send(conn, 2))]
        );
        h.set_space(conn, 4);
        let outputs = app.on_sendable(&mut h.ctx(), conn);
        assert_eq!(outs(&outputs), [now(Out::Send(conn, 4))]);
    }

    #[test]
    fn returns_the_same_bytes_until_stopped() {
        let mut h = Harness::new();
        let (mut app, bind, conn) = server(&mut h, UDP);

        let echo = app.on_receive(&mut h.ctx(), conn, vec![1, 2, 3]);
        assert_eq!(outs(&echo), [now(Out::Send(conn, 3))]);
        assert_eq!(sent(&echo), [1, 2, 3]);

        assert_eq!(outs(&app.on_stop(&mut h.ctx())), [now(Out::Unbind(bind))]);
        assert!(app.on_receive(&mut h.ctx(), conn, vec![1]).is_empty());
    }
}
