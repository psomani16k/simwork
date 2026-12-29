use crate::{
    application::{
        events::ApplicationErr,
        handles::{Connected, ConnectionHandle, Disconnected},
    },
    context::{bind::BindId, transport::TranCtx},
    transport::events::TransportOutput,
};
use simwork_packet::Packet;
use simwork_util::{
    address::{Endpoint, IpAddress},
    duration::Duration,
    id::CallbackId,
    protocols::TransportLayerProtocol,
};

pub trait TransportLayerImpl {
    /// Protocol whose port space this socket owns
    fn protocol(&self) -> TransportLayerProtocol;

    /// Port 0 picks an ephemeral port, unspecified IP binds all local IPs; returns the endpoint bound.
    /// On `Err` the impl must not keep `bind`.
    fn bind(&mut self, ctx: &mut TranCtx, requested: Endpoint) -> Result<Endpoint, ApplicationErr>;

    fn listen(&mut self, ctx: &mut TranCtx, bind: BindId) -> Result<(), ApplicationErr>;

    /// Mint the new conn with `ctx.next_id()` and report it via `Connected`
    fn connect(
        &mut self,
        ctx: &mut TranCtx,
        bind: BindId,
        remote: Endpoint,
        conn: ConnectionHandle<Disconnected>,
    ) -> Vec<(Duration, TransportOutput)>;

    /// Send on a connection: its endpoints are fixed
    fn send(
        &mut self,
        ctx: &mut TranCtx,
        conn: ConnectionHandle<Connected>,
        data: Vec<u8>,
    ) -> Vec<(Duration, TransportOutput)>;

    fn close(
        &mut self,
        ctx: &mut TranCtx,
        conn: ConnectionHandle<Connected>,
    ) -> Vec<(Duration, TransportOutput)>;

    fn unbind(&mut self, ctx: &mut TranCtx, bind: BindId) -> Vec<(Duration, TransportOutput)>;

    fn on_receive(
        &mut self,
        ctx: &mut TranCtx,
        local: IpAddress,
        remote: IpAddress,
        packet: Packet,
    ) -> Vec<(Duration, TransportOutput)>;

    fn on_callback(
        &mut self,
        ctx: &mut TranCtx,
        id: CallbackId,
    ) -> Vec<(Duration, TransportOutput)>;
}
