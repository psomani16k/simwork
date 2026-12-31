use simwork_packet::Packet;
use simwork_util::{address::MacAddress, duration::Duration, protocols::NetworkLayerProtocol};

use crate::{context::link::LinkCtx, link::events::LinkLayerOutput};

pub trait LinkLayerImpl {
    fn on_packet_from_node(
        &mut self,
        ctx: &mut LinkCtx,
        packet: Packet,
        protocol: NetworkLayerProtocol,
        dest_mac: MacAddress,
    ) -> Vec<(Duration, LinkLayerOutput)>;

    fn on_packet_from_channel(
        &mut self,
        ctx: &mut LinkCtx,
        packet: Packet,
    ) -> Vec<(Duration, LinkLayerOutput)>;

    fn on_channel_free(&mut self, ctx: &mut LinkCtx) -> Vec<(Duration, LinkLayerOutput)>;

    fn on_channel_busy(
        &mut self,
        ctx: &mut LinkCtx,
        returned_packet: Packet,
    ) -> Vec<(Duration, LinkLayerOutput)>;
}
