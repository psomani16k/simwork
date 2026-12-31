//! What the apps share: getting bound and connected, stopping, and timers.

use simwork_core::{
    application::events::{ApplicationErr, ApplicationOutput, ApplicationToSelf},
    context::{
        application::AppCtx,
        bind::BindId,
        callback::{CallbackId, CancelCallback},
        connection::ConnectionId,
    },
    transport::events::ApplicationToTransport,
};
use simwork_util::{
    address::{Endpoint, IpAddress, Port},
    bandwidth::Bandwidth,
    duration::Duration,
    size::Size,
};

pub(crate) type Output = (Duration, ApplicationOutput);

/// `request` with no delay
pub(crate) fn to_transport(request: ApplicationToTransport) -> Output {
    (Duration::ZERO, ApplicationOutput::ToTransport(request))
}

/// `size` in bytes; panics if it is zero or not whole bytes
pub(crate) fn whole_bytes(size: Size) -> u64 {
    assert!(!size.is_zero(), "size must not be zero");
    assert!(
        size.as_bits().is_multiple_of(8),
        "size must be whole bytes, got {size:#}"
    );
    size.as_bytes()
}

/// Time between two messages of `bytes` at `rate`; panics if that is no time or forever
pub(crate) fn message_interval(bytes: u64, rate: Bandwidth) -> Duration {
    let interval = rate
        .transmission_time_bytes(bytes)
        .expect("rate must not be zero");
    assert!(!interval.is_zero(), "rate is too high for this size");
    interval
}

/// The one bind an app holds. Replies about any other bind are left over from before a `Stop`
#[derive(Default, Debug, PartialEq, Eq)]
enum Binding {
    #[default]
    None,
    Requested(BindId),
    Bound(BindId),
}

impl Binding {
    fn request(&mut self, ctx: &mut AppCtx, local: Endpoint) -> Output {
        assert!(
            *self == Binding::None,
            "Start on an app that is already running"
        );
        let bind = ctx.new_bind(local);
        *self = Binding::Requested(bind);
        to_transport(ApplicationToTransport::Bind(bind))
    }

    /// `false` if the app doesn't want this bind any more
    fn on_bound(&mut self, bind: BindId) -> bool {
        let wanted = *self == Binding::Requested(bind);
        if wanted {
            *self = Binding::Bound(bind);
        }
        wanted
    }

    /// A bind that is still requested is unbound once `on_bound` reports it
    fn release(&mut self) -> Vec<Output> {
        match std::mem::take(self) {
            Binding::Bound(bind) => vec![to_transport(ApplicationToTransport::Unbind(bind))],
            Binding::Requested(_) | Binding::None => vec![],
        }
    }

    /// An error on a bind that is already bound doesn't end it
    fn on_error(&mut self, bind: BindId) {
        if *self == Binding::Requested(bind) {
            *self = Binding::None;
        }
    }
}

/// Binds to `local` and listens
pub(crate) struct Server {
    local: Endpoint,
    binding: Binding,
    pub(crate) errors: Vec<ApplicationErr>,
}

impl Server {
    pub(crate) fn new(local: Endpoint) -> Self {
        Self {
            local,
            binding: Binding::None,
            errors: Vec::new(),
        }
    }

    pub(crate) fn start(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        vec![self.binding.request(ctx, self.local)]
    }

    /// Closes every connection too
    pub(crate) fn stop(&mut self) -> Vec<Output> {
        self.binding.release()
    }

    pub(crate) fn on_bound(&mut self, bind: BindId) -> Vec<Output> {
        if self.binding.on_bound(bind) {
            vec![to_transport(ApplicationToTransport::Listen(bind))]
        } else {
            vec![to_transport(ApplicationToTransport::Unbind(bind))]
        }
    }

    /// `false` once stopped; sending is no use then
    pub(crate) fn is_running(&self) -> bool {
        matches!(self.binding, Binding::Bound(_))
    }

    pub(crate) fn on_error(&mut self, err: ApplicationErr) {
        if let ApplicationErr::Bind(bind, _) = &err {
            self.binding.on_error(*bind);
        }
        self.errors.push(err);
    }
}

/// Binds to a free port and connects to `remote`, once per `Start`
pub(crate) struct Client {
    remote: Endpoint,
    binding: Binding,
    conn: Option<ConnectionId>,
    pub(crate) errors: Vec<ApplicationErr>,
}

impl Client {
    pub(crate) fn new(remote: Endpoint) -> Self {
        Self {
            remote,
            binding: Binding::None,
            conn: None,
            errors: Vec::new(),
        }
    }

    pub(crate) fn start(&mut self, ctx: &mut AppCtx) -> Vec<Output> {
        let local = match (self.remote.ip(), self.remote.port()) {
            (IpAddress::Ipv4(_), Port::Tcp(_)) => Endpoint::unspecified_tcp_v4(),
            (IpAddress::Ipv4(_), Port::Udp(_)) => Endpoint::unspecified_udp_v4(),
            (IpAddress::Ipv6(_), Port::Tcp(_)) => Endpoint::unspecified_tcp_v6(),
            (IpAddress::Ipv6(_), Port::Udp(_)) => Endpoint::unspecified_udp_v6(),
        };
        vec![self.binding.request(ctx, local)]
    }

    /// Closes the connection too
    pub(crate) fn stop(&mut self) -> Vec<Output> {
        self.conn = None;
        self.binding.release()
    }

    pub(crate) fn on_bound(&mut self, ctx: &mut AppCtx, bind: BindId) -> Vec<Output> {
        if !self.binding.on_bound(bind) {
            return vec![to_transport(ApplicationToTransport::Unbind(bind))];
        }
        let conn = ctx.new_connection(bind, self.remote);
        self.conn = Some(conn);
        vec![to_transport(ApplicationToTransport::Connect(conn))]
    }

    /// `false` for a connection from before a `Stop`
    pub(crate) fn is_current(&self, conn: ConnectionId) -> bool {
        self.conn == Some(conn)
    }

    /// The caller stops its timers if this was the current connection
    pub(crate) fn on_disconnected(&mut self, conn: ConnectionId) -> Vec<Output> {
        if self.is_current(conn) {
            self.stop()
        } else {
            vec![]
        }
    }

    /// Doesn't close anything, only `Disconnected` ends a connection
    pub(crate) fn on_error(&mut self, err: ApplicationErr) {
        if let ApplicationErr::Bind(bind, _) = &err {
            self.binding.on_error(*bind);
        }
        self.errors.push(err);
    }

    pub(crate) fn conn(&self) -> Option<ConnectionId> {
        self.conn
    }

    /// Skips `on_bound`, which can't create connections yet (see core-issues.md)
    #[cfg(test)]
    pub(crate) fn set_connected(&mut self, bind: BindId, conn: ConnectionId) {
        self.binding = Binding::Bound(bind);
        self.conn = Some(conn);
    }
}

/// At most one callback at a time
#[derive(Default)]
pub(crate) struct Timer(Option<CallbackId>);

impl Timer {
    pub(crate) fn start(&mut self, ctx: &mut AppCtx, delay: Duration) -> Output {
        assert!(self.0.is_none(), "timer is already running");
        let id = ctx.next_id();
        self.0 = Some(id);
        (
            delay,
            ApplicationOutput::ToSelf(ApplicationToSelf::Callback(id)),
        )
    }

    /// `true` if `id` is this timer, which is then free to start again
    pub(crate) fn fired(&mut self, id: CallbackId) -> bool {
        let ours = self.0 == Some(id);
        if ours {
            self.0 = None;
        }
        ours
    }

    pub(crate) fn cancel(&mut self, ctx: &mut AppCtx) {
        if let Some(id) = self.0.take() {
            ctx.cancel_callback(id);
        }
    }
}

/// Sends messages of zeros on one connection. What the transport refuses waits for `Writable`
pub(crate) struct ZeroSender {
    message: u64,
    unsent: u64,
}

impl ZeroSender {
    pub(crate) fn new(message: u64) -> Self {
        Self { message, unsent: 0 }
    }

    pub(crate) fn send(&self, conn: ConnectionId) -> Output {
        let data = vec![0u8; self.message as usize];
        to_transport(ApplicationToTransport::Send(conn, data))
    }

    /// Forgets what an earlier connection didn't send
    pub(crate) fn clear(&mut self) {
        self.unsent = 0;
    }

    /// For `NoBufferSpace`, which takes nothing of the message
    pub(crate) fn on_refused(&mut self) {
        self.unsent += self.message;
    }

    /// For `on_sendable`; `buf` is already zeroed
    pub(crate) fn fill(&mut self, buf: &[u8]) -> Size {
        let filled = self.unsent.min(buf.len() as u64);
        self.unsent -= filled;
        Size::from_bits(filled * 8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{Harness, Out, TCP, UDP, callback, now, outs};
    use simwork_core::{
        application::events::{BindErr, ConnectionErr},
        context::connection::ConnectionLookup,
    };
    use simwork_util::address::Ipv6Address;

    fn server(h: &mut Harness) -> (Server, BindId) {
        let mut server = Server::new(UDP);
        let started = server.start(&mut h.ctx());
        let bind = h.bind(&started);
        (server, bind)
    }

    #[test]
    fn server_binds_listens_and_unbinds() {
        let mut h = Harness::new();
        let (mut server, bind) = server(&mut h);
        assert_eq!(h.sim.requested_endpoint_for_bind(bind), Some(UDP));
        assert!(!server.is_running());
        assert_eq!(outs(&server.on_bound(bind)), [now(Out::Listen(bind))]);
        assert!(server.is_running());
        assert_eq!(outs(&server.stop()), [now(Out::Unbind(bind))]);
        assert!(!server.is_running());
        assert!(server.stop().is_empty());
    }

    #[test]
    fn stop_before_bound_unbinds_later() {
        let mut h = Harness::new();
        let (mut server, bind) = server(&mut h);
        assert!(server.stop().is_empty());
        assert_eq!(outs(&server.on_bound(bind)), [now(Out::Unbind(bind))]);
        assert!(!server.is_running());

        let mut client = Client::new(TCP);
        let started = client.start(&mut h.ctx());
        let bind = h.bind(&started);
        assert!(client.stop().is_empty());
        let outputs = client.on_bound(&mut h.ctx(), bind);
        assert_eq!(outs(&outputs), [now(Out::Unbind(bind))]);
    }

    #[test]
    fn restart_before_bound_keeps_only_the_new_bind() {
        let mut h = Harness::new();
        let (mut server, old) = server(&mut h);
        server.stop();
        let started = server.start(&mut h.ctx());
        let new = h.bind(&started);
        assert_eq!(outs(&server.on_bound(old)), [now(Out::Unbind(old))]);
        assert_eq!(outs(&server.on_bound(new)), [now(Out::Listen(new))]);
    }

    #[test]
    #[should_panic(expected = "already running")]
    fn starting_twice_panics() {
        let mut h = Harness::new();
        let (mut server, _) = server(&mut h);
        server.start(&mut h.ctx());
    }

    #[test]
    fn failed_bind_leaves_the_app_idle() {
        let mut h = Harness::new();
        let (mut server, bind) = server(&mut h);
        server.on_error(ApplicationErr::Bind(bind, BindErr::NoPortAvailable));
        assert_eq!(server.errors.len(), 1);
        assert!(server.stop().is_empty());
        assert_eq!(server.start(&mut h.ctx()).len(), 1);
    }

    #[test]
    fn failed_listen_keeps_the_bind() {
        let mut h = Harness::new();
        let (mut server, bind) = server(&mut h);
        server.on_bound(bind);
        server.on_error(ApplicationErr::Bind(bind, BindErr::NotSupported));
        assert_eq!(outs(&server.stop()), [now(Out::Unbind(bind))]);
    }

    #[test]
    fn client_binds_the_protocol_and_ip_version_of_the_remote() {
        let v6 = IpAddress::Ipv6(Ipv6Address::new([1; 16]));
        for (remote, local) in [
            (TCP, Endpoint::unspecified_tcp_v4()),
            (UDP, Endpoint::unspecified_udp_v4()),
            (
                Endpoint::new(v6, Port::Tcp(80)),
                Endpoint::unspecified_tcp_v6(),
            ),
            (
                Endpoint::new(v6, Port::Udp(80)),
                Endpoint::unspecified_udp_v6(),
            ),
        ] {
            let mut h = Harness::new();
            let started = Client::new(remote).start(&mut h.ctx());
            let bind = h.bind(&started);
            assert_eq!(h.sim.requested_endpoint_for_bind(bind), Some(local));
        }
    }

    #[test]
    #[ignore = "AppCtx::new_connection can't fill in `local` yet, see core-issues.md"]
    fn client_connects_once_bound() {
        let mut h = Harness::new();
        let mut client = Client::new(TCP);
        let started = client.start(&mut h.ctx());
        let bind = h.bind(&started);
        let outputs = client.on_bound(&mut h.ctx(), bind);
        let conn = client.conn().unwrap();
        assert_eq!(outs(&outputs), [now(Out::Connect(conn))]);
        assert_eq!(h.ctx().remote_endpoint_from_conn(conn), TCP);
        assert_eq!(h.ctx().bind_from_conn(conn), bind);
    }

    #[test]
    fn client_releases_its_bind_when_disconnected() {
        let mut h = Harness::new();
        let mut client = Client::new(TCP);
        let (bind, conn) = h.connect(&mut client, TCP);
        let other = h.connection(bind, UDP);
        assert!(client.on_disconnected(other).is_empty());
        assert!(client.is_current(conn));
        assert_eq!(
            outs(&client.on_disconnected(conn)),
            [now(Out::Unbind(bind))]
        );
        assert!(!client.is_current(conn));
        assert!(client.stop().is_empty());
    }

    #[test]
    fn stopped_client_ignores_its_old_connection() {
        let mut h = Harness::new();
        let mut client = Client::new(TCP);
        let (bind, conn) = h.connect(&mut client, TCP);
        assert_eq!(outs(&client.stop()), [now(Out::Unbind(bind))]);
        assert!(!client.is_current(conn));
        assert!(client.on_disconnected(conn).is_empty());
    }

    #[test]
    fn connection_error_does_not_end_the_connection() {
        let mut h = Harness::new();
        let mut client = Client::new(UDP);
        let (_, conn) = h.connect(&mut client, UDP);
        client.on_error(ApplicationErr::Connection(conn, ConnectionErr::Refused));
        assert_eq!(client.conn(), Some(conn));
        assert_eq!(client.errors.len(), 1);
    }

    #[test]
    fn timer_knows_its_own_callback_once() {
        let mut h = Harness::new();
        let mut timer = Timer::default();
        let (delay, id) = callback(&[timer.start(&mut h.ctx(), Duration::ms(3))]);
        assert_eq!(delay, Duration::ms(3));
        let other = h.ctx().next_id();
        assert!(!timer.fired(other));
        assert!(timer.fired(id));
        assert!(!timer.fired(id));
    }

    #[test]
    fn cancelled_timer_is_removed_from_the_queue() {
        let mut h = Harness::new();
        let mut timer = Timer::default();
        let (_, id) = callback(&[timer.start(&mut h.ctx(), Duration::ms(3))]);
        let event = h.ctx().next_id();
        h.sim.register_callback(id, event);
        timer.cancel(&mut h.ctx());
        assert!(h.sim.pending_cancellation.contains(&event));
        assert!(!timer.fired(id));
    }

    #[test]
    fn refused_messages_are_written_piece_by_piece() {
        let mut messages = ZeroSender::new(100);
        assert_eq!(messages.fill(&[0; 60]), Size::ZERO);
        messages.on_refused();
        assert_eq!(messages.fill(&[0; 60]), Size::from_bytes(60));
        assert_eq!(messages.fill(&[0; 60]), Size::from_bytes(40));
        assert_eq!(messages.fill(&[0; 60]), Size::ZERO);
    }

    #[test]
    #[should_panic(expected = "whole bytes, got 12 bits")]
    fn part_of_a_byte_panics() {
        whole_bytes(Size::from_bits(12));
    }

    #[test]
    #[should_panic(expected = "rate must not be zero")]
    fn zero_rate_panics() {
        message_interval(1, Bandwidth::ZERO);
    }

    #[test]
    #[should_panic(expected = "rate is too high")]
    fn rate_without_an_interval_panics() {
        message_interval(1, Bandwidth::MAX);
    }
}
