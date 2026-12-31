use crate::{context::network::NetCtx, network::events::NetworkLayerOutput};
use simwork_packet::Packet;
use simwork_util::{address::IpAddress, duration::Duration, protocols::NetworkLayerProtocol};

pub trait NetworkLayerImpl {
    fn protocol(&self) -> NetworkLayerProtocol;

    fn on_packet_from_socket(
        &mut self,
        ctx: &mut NetCtx,
        packet: Packet,
        dest_ip: IpAddress,
    ) -> Vec<(Duration, NetworkLayerOutput)>;

    fn on_packet_from_device(
        &mut self,
        ctx: &mut NetCtx,
        packet: Packet,
    ) -> Vec<(Duration, NetworkLayerOutput)>;

    fn on_callback(
        &mut self,
        ctx: &mut NetCtx,
        packet: Packet,
    ) -> Vec<(Duration, NetworkLayerOutput)>;
}
