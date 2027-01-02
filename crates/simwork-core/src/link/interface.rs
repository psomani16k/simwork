use simwork_packet::Packet;
use simwork_util::{address::MacAddress, duration::Duration, protocols::NetworkLayerProtocol};

use crate::{
    context::{callback::CallbackId, link::LinkCtx},
    link::events::LinkLayerOutput,
};

pub trait LinkLayerImpl {
    fn on_packet_from_network(
        &mut self,
        ctx: &mut LinkCtx,
        packet: Packet,
        protocol: NetworkLayerProtocol,
        dest_mac: MacAddress,
    ) -> Vec<(Duration, LinkLayerOutput)>;

    fn on_packet_from_physical(
        &mut self,
        ctx: &mut LinkCtx,
        packet: Packet,
    ) -> Vec<(Duration, LinkLayerOutput)>;

    fn on_physical_medium_free(&mut self, ctx: &mut LinkCtx) -> Vec<(Duration, LinkLayerOutput)>;

    fn on_physical_medium_busy(&mut self, ctx: &mut LinkCtx) -> Vec<(Duration, LinkLayerOutput)>;

    fn on_ready_to_transmit(&mut self, ctx: &mut LinkCtx) -> Vec<(Duration, LinkLayerOutput)>;

    fn on_callback(
        &mut self,
        ctx: &mut LinkCtx,
        id: CallbackId,
    ) -> Vec<(Duration, LinkLayerOutput)>;
}
