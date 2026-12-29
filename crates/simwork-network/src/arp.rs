use simwork_core::{
    context::network::NetCtx,
    network::events::NetworkLayerOutput,
};
use simwork_packet::Packet;
use simwork_util::{address::Ipv4Address, duration::Duration};

pub struct ArpNode {}

impl ArpNode {
    pub fn on_packet_from_socket(
        &mut self,
        ctx: &mut NetCtx,
        packet: Packet,
        dest_ip: Ipv4Address,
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
