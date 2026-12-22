use simwork_core::{
    context::node::NodeCtx,
    node::events::NodeOutput,
};
use simwork_packet::Packet;
use simwork_util::{address::Ipv4Address, duration::Duration};

pub struct ArpNode {}

impl ArpNode {
    pub fn on_packet_from_socket(
        &mut self,
        ctx: &mut NodeCtx,
        packet: Packet,
        dest_ip: Ipv4Address,
    ) -> Vec<(Duration, NodeOutput)> {
        todo!()
    }

    pub fn on_packet_from_device(
        &mut self,
        ctx: &mut NodeCtx,
        packet: Packet,
    ) -> Vec<(Duration, NodeOutput)> {
        todo!()
    }
}
