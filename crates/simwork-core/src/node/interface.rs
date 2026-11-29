use crate::{event::node_events::NodeOutput, sim::ctx::SimCtx};
use simwork_packet::Packet;
use simwork_util::{address::IpAddress, duration::Duration};

pub trait NodeImpl {
    fn on_packet_from_socket(
        &mut self,
        ctx: &SimCtx,
        packet: Packet,
        dest_ip: IpAddress,
    ) -> Vec<(Duration, NodeOutput)>;

    fn on_packet_from_device(
        &mut self,
        ctx: &SimCtx,
        packet: Packet,
    ) -> Vec<(Duration, NodeOutput)>;
}
