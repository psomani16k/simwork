use crate::{
    application::events::ConnectionHandle, context::socket::SockCtx, socket::events::SocketOutput,
};
use simwork_packet::Packet;
use simwork_util::{address::Endpoint, duration::Duration};

pub struct SocketEventOutput {
    pub delay: Duration,
    pub output: SocketOutput,
}

pub trait SocketImpl {
    /// Called when the application wants to initiate a connection
    fn connect(&mut self, ctx: &SockCtx, endpoint: Endpoint) -> Vec<SocketEventOutput>;

    fn bind(&mut self, ctx: &SockCtx, endpoint: Endpoint) -> Vec<SocketEventOutput>;

    /// Called when application requests to send data to destination
    fn on_send(
        &mut self,
        ctx: &SockCtx,
        conn_handle: ConnectionHandle,
        data: Vec<u8>,
    ) -> Vec<SocketEventOutput>;

    /// Called when there is a packet coming from destination
    fn on_receive(&mut self, ctx: &SockCtx, packet: Packet) -> Vec<SocketEventOutput>;

    /// Close socket
    fn close(&mut self, ctx: &SockCtx, handle: ConnectionHandle) -> Vec<SocketEventOutput>;
}
