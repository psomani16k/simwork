use crate::{
    application::events::ConnectionHandle, context::socket::SockCtx, socket::events::SocketOutput,
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpAddress},
    duration::Duration,
};

pub trait SocketImpl {
    fn connect(&mut self, ctx: &SockCtx, remote: Endpoint) -> Vec<(Duration, SocketOutput)>;

    fn close(&mut self, ctx: &SockCtx, handle: ConnectionHandle) -> Vec<(Duration, SocketOutput)>;

    fn bind(&mut self, ctx: &SockCtx, local: Endpoint) -> Vec<(Duration, SocketOutput)>;

    fn unbind(&mut self, ctx: &SockCtx, local: Endpoint) -> Vec<(Duration, SocketOutput)>;

    fn on_send(
        &mut self,
        ctx: &SockCtx,
        conn_handle: ConnectionHandle,
        data: Vec<u8>,
    ) -> Vec<(Duration, SocketOutput)>;

    fn on_receive(
        &mut self,
        ctx: &SockCtx,
        local: IpAddress,
        remote: IpAddress,
        packet: Packet,
    ) -> Vec<(Duration, SocketOutput)>;
}
