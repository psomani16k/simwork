use crate::{
    application::{
        events::SocketToApplicationErr,
        handles::{Connected, ConnectionHandle, Disconnected},
    },
    context::socket::SockCtx,
    socket::{
        events::SocketOutput,
        handles::{BindHandle, Bound, Unbound},
    },
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpAddress},
    duration::Duration,
    id::CallbackId,
    protocols::SocketProtocol,
};

pub trait SocketImpl {
    /// Protocol whose port space this socket owns
    fn protocol(&self) -> SocketProtocol;

    /// Port 0 picks an ephemeral port, unspecified IP binds all local IPs; returns the endpoint bound.
    /// On `Err` the impl must not keep `bind`.
    fn bind(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Unbound>,
        requested: Endpoint,
    ) -> Result<(BindHandle<Bound>, Endpoint), SocketToApplicationErr>;

    fn listen(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Bound>,
    ) -> Vec<(Duration, SocketOutput)>;

    /// Mint the new conn with `ctx.next_id()` and report it via `Connected`
    fn connect(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Bound>,
        remote: Endpoint,
        conn: ConnectionHandle<Disconnected>,
    ) -> Vec<(Duration, SocketOutput)>;

    /// Send on a connection: its endpoints are fixed
    fn send(
        &mut self,
        ctx: &mut SockCtx,
        conn: ConnectionHandle<Connected>,
        data: Vec<u8>,
    ) -> Vec<(Duration, SocketOutput)>;

    fn close(
        &mut self,
        ctx: &mut SockCtx,
        conn: ConnectionHandle<Connected>,
    ) -> Vec<(Duration, SocketOutput)>;

    fn unbind(
        &mut self,
        ctx: &mut SockCtx,
        bind: BindHandle<Bound>,
    ) -> Vec<(Duration, SocketOutput)>;

    fn on_receive(
        &mut self,
        ctx: &mut SockCtx,
        local: IpAddress,
        remote: IpAddress,
        packet: Packet,
    ) -> Vec<(Duration, SocketOutput)>;

    fn on_callback(&mut self, ctx: &mut SockCtx, id: CallbackId) -> Vec<(Duration, SocketOutput)>;
}
