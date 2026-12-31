use crate::{
    application::events::BindErr,
    context::{bind::BindId, callback::CallbackId, connection::ConnectionId, transport::TranCtx},
    transport::events::TransportLayerOutput,
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpAddress},
    duration::Duration,
    protocols::TransportLayerProtocol,
};

pub trait TransportLayerImpl {
    /// Protocol whose port space this socket owns
    fn protocol(&self) -> TransportLayerProtocol;

    /// Port 0 picks an ephemeral port, unspecified IP binds all local IPs; returns the endpoint bound.
    /// On `Err` the impl must not keep `bind`.
    fn bind(
        &mut self,
        ctx: &mut TranCtx,
        bind: BindId,
        requested: Endpoint,
    ) -> Result<Endpoint, BindErr>;

    fn listen(&mut self, ctx: &mut TranCtx, bind: BindId) -> Result<(), BindErr>;

    /// Mint the new conn with `ctx.next_id()` and report it via `Connected`
    fn connect(
        &mut self,
        ctx: &mut TranCtx,
        conn: ConnectionId,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    /// Send on a connection: its endpoints are fixed
    fn send(
        &mut self,
        ctx: &mut TranCtx,
        conn: ConnectionId,
        data: Vec<u8>,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    fn disconnect(
        &mut self,
        ctx: &mut TranCtx,
        conn: ConnectionId,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    fn unbind(&mut self, ctx: &mut TranCtx, bind: BindId) -> Vec<(Duration, TransportLayerOutput)>;

    fn on_receive(
        &mut self,
        ctx: &mut TranCtx,
        local: IpAddress,
        remote: IpAddress,
        packet: Packet,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    fn on_callback(
        &mut self,
        ctx: &mut TranCtx,
        id: CallbackId,
    ) -> Vec<(Duration, TransportLayerOutput)>;
}
