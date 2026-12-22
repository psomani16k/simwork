use crate::{
    context::device::DevCtx, device::events::DeviceOutput, node::protocols::NodeProtocols,
};
use simwork_packet::Packet;
use simwork_util::{address::MacAddress, duration::Duration};

pub trait DeviceImpl {
    fn on_packet_from_node(
        &mut self,
        ctx: &mut DevCtx,
        packet: Packet,
        protocol: NodeProtocols,
        dest_mac: MacAddress,
    ) -> Vec<(Duration, DeviceOutput)>;

    fn on_packet_from_channel(
        &mut self,
        ctx: &mut DevCtx,
        packet: Packet,
    ) -> Vec<(Duration, DeviceOutput)>;

    fn on_channel_free(&mut self, ctx: &mut DevCtx) -> Vec<(Duration, DeviceOutput)>;

    fn on_channel_busy(
        &mut self,
        ctx: &mut DevCtx,
        returned_packet: Packet,
    ) -> Vec<(Duration, DeviceOutput)>;
}
