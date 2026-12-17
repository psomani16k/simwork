use simwork_core::{
    application::events::ConnectionHandle,
    context::socket::SockCtx,
    socket::interface::{SocketEventOutput, SocketImpl},
};
use simwork_packet::Packet;
use simwork_util::address::Endpoint;

pub struct UdpSocket {}

impl SocketImpl for UdpSocket {
    fn bind(&mut self, _: &SockCtx, self_endpoint: Endpoint) -> Vec<SocketEventOutput> {
        todo!()
    }

    fn connect(&mut self, ctx: &SockCtx, remote_endpoint: Endpoint) -> Vec<SocketEventOutput> {
        todo!()
    }

    fn on_send(
        &mut self,
        ctx: &SockCtx,
        conn_handle: ConnectionHandle,
        data: Vec<u8>,
    ) -> Vec<SocketEventOutput> {
        todo!()
    }

    fn on_receive(&mut self, _: &SockCtx, packet: Packet) -> Vec<SocketEventOutput> {
        todo!()
    }

    fn close(&mut self, _: &SockCtx, conn_handle: ConnectionHandle) -> Vec<SocketEventOutput> {
        todo!()
    }
}
