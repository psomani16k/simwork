use simwork_core::{
    application::events::ConnectionHandle,
    context::socket::SockCtx,
    socket::{events::SocketOutput, interface::SocketImpl},
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpAddress},
    duration::Duration,
};

pub struct UdpSocket {}

impl SocketImpl for UdpSocket {
    fn connect(&mut self, ctx: &SockCtx, remote: Endpoint) -> Vec<(Duration, SocketOutput)> {
        todo!()
    }

    fn close(&mut self, ctx: &SockCtx, handle: ConnectionHandle) -> Vec<(Duration, SocketOutput)> {
        todo!()
    }

    fn bind(&mut self, ctx: &SockCtx, local: Endpoint) -> Vec<(Duration, SocketOutput)> {
        todo!()
    }

    fn unbind(&mut self, ctx: &SockCtx, local: Endpoint) -> Vec<(Duration, SocketOutput)> {
        todo!()
    }

    fn on_send(
        &mut self,
        ctx: &SockCtx,
        conn_handle: ConnectionHandle,
        data: Vec<u8>,
    ) -> Vec<(Duration, SocketOutput)> {
        todo!()
    }

    fn on_receive(
        &mut self,
        ctx: &SockCtx,
        local: IpAddress,
        remote: IpAddress,
        packet: Packet,
    ) -> Vec<(Duration, SocketOutput)> {
        todo!()
    }
}
