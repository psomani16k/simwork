use crate::{context::node::NodeCtx, node::events::NodeOutput};
use simwork_packet::Packet;
use simwork_util::{address::IpAddress, duration::Duration};

pub trait NodeImpl {
    fn on_packet_from_socket(
        &mut self,
        ctx: &mut NodeCtx,
        packet: Packet,
        dest_ip: IpAddress,
    ) -> Vec<(Duration, NodeOutput)>;

    fn on_packet_from_device(
        &mut self,
        ctx: &mut NodeCtx,
        packet: Packet,
    ) -> Vec<(Duration, NodeOutput)>;
}
