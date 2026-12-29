use simwork_core::{context::network::NetCtx, network::events::NetworkLayerOutput};
use simwork_packet::Packet;
use simwork_util::{address::Ipv6Address, duration::Duration};

pub struct Ipv6Node {}

impl Ipv6Node {
    pub fn on_packet_from_socket(
        &mut self,
        ctx: &mut NetCtx,
        packet: Packet,
        dest_ip: Ipv6Address,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        todo!()
    }

    pub fn on_packet_from_device(
        &mut self,
        ctx: &mut NetCtx,
        packet: Packet,
    ) -> Vec<(Duration, NetworkLayerOutput)> {
        todo!()
    }
}
