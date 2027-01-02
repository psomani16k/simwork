use crate::{
    application::events::BindErr,
    context::{bind::BindId, callback::CallbackId, connection::ConnectionId, transport::TranCtx},
    transport::events::{NetworkToTransportErr, TransportLayerOutput},
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpPair},
    duration::Duration,
    protocols::TransportLayerProtocol,
};

pub trait TransportLayerImpl {
    /// Protocol whose port space this socket owns
    fn protocol(&self) -> TransportLayerProtocol;

    /// Port 0 picks an ephemeral port, unspecified IP binds all local IPs; returns the endpoint bound.
    /// On `Err` the impl must not keep `bind`.
    fn on_bind_request(
        &mut self,
        ctx: &mut TranCtx,
        bind: BindId,
        requested: Endpoint,
    ) -> Result<Endpoint, BindErr>;

    fn on_listen_request(&mut self, ctx: &mut TranCtx, bind: BindId) -> Result<(), BindErr>;

    /// Mint the new conn with `ctx.next_id()` and report it via `Connected`
    fn on_connect_request(
        &mut self,
        ctx: &mut TranCtx,
        conn: ConnectionId,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    /// Send on a connection: its endpoints are fixed
    fn on_send_request(
        &mut self,
        ctx: &mut TranCtx,
        conn: ConnectionId,
        data: Vec<u8>,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    fn on_disconnect_request(
        &mut self,
        ctx: &mut TranCtx,
        conn: ConnectionId,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    fn on_unbind_request(
        &mut self,
        ctx: &mut TranCtx,
        bind: BindId,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    fn on_receive(
        &mut self,
        ctx: &mut TranCtx,
        ip: IpPair,
        packet: Packet,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    fn on_network_error(
        &mut self,
        ctx: &mut TranCtx,
        err: NetworkToTransportErr,
    ) -> Vec<(Duration, TransportLayerOutput)>;

    fn on_callback(
        &mut self,
        ctx: &mut TranCtx,
        id: CallbackId,
    ) -> Vec<(Duration, TransportLayerOutput)>;
}
