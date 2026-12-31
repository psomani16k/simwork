use crate::{context::physical::PhyCtx, physical::events::PhysicalLayerOutput};
use simwork_packet::Packet;
use simwork_util::{address::MacAddress, duration::Duration};

pub trait PhysicalLayerImpl {
    fn on_packet_from_device(
        &mut self,
        ctx: &mut PhyCtx,
        source: MacAddress,
        packet: Packet,
    ) -> Vec<(Duration, PhysicalLayerOutput)>;
}
