use crate::{
    context::{callback::CallbackId, network::NetCtx},
    network::events::{LinkToNetworkErr, NetworkLayerOutput, TransportToNetworkErr},
};
use simwork_packet::Packet;
use simwork_util::{
    address::{IpPair, MacPair},
    duration::Duration,
    protocols::{NetworkLayerProtocol, TransportLayerProtocol},
};

pub trait NetworkLayerImpl {
    fn protocol(&self) -> NetworkLayerProtocol;

    fn on_packet_from_transport(
        &mut self,
        ctx: &mut NetCtx,
        packet: Packet,
        ips: IpPair,
        proto: TransportLayerProtocol,
    ) -> Vec<(Duration, NetworkLayerOutput)>;

    fn on_error_from_transport(
        &mut self,
        ctx: &mut NetCtx,
        err: TransportToNetworkErr,
    ) -> Vec<(Duration, NetworkLayerOutput)>;

    fn on_packet_from_link(
        &mut self,
        ctx: &mut NetCtx,
        packet: Packet,
        macs: MacPair,
    ) -> Vec<(Duration, NetworkLayerOutput)>;

    fn on_error_from_link(
        &mut self,
        ctx: &mut NetCtx,
        err: LinkToNetworkErr,
    ) -> Vec<(Duration, NetworkLayerOutput)>;

    fn on_callback(
        &mut self,
        ctx: &mut NetCtx,
        id: CallbackId,
    ) -> Vec<(Duration, NetworkLayerOutput)>;
}
