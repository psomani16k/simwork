use crate::{
    context::{callback::CallbackId, physical::PhyCtx},
    link::id::LinkLayerId,
    physical::events::PhysicalLayerOutput,
};
use simwork_packet::Packet;
use simwork_util::duration::Duration;

pub trait PhysicalLayerImpl {
    fn on_packet_from_link(
        &mut self,
        ctx: &mut PhyCtx,
        source: LinkLayerId,
        packet: Packet,
    ) -> Vec<(Duration, PhysicalLayerOutput)>;

    fn on_callback(
        &mut self,
        ctx: &mut PhyCtx,
        id: CallbackId,
    ) -> Vec<(Duration, PhysicalLayerOutput)>;
}
