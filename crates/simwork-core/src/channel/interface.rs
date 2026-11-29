use crate::{event::channel_events::ChannelOutput, sim::ctx::SimCtx};
use simwork_packet::Packet;
use simwork_util::{address::MacAddress, duration::Duration};

pub trait ChannelImpl {
    fn on_packet_from_device(
        &mut self,
        ctx: &SimCtx,
        source: MacAddress,
        packet: Packet,
    ) -> Vec<(Duration, ChannelOutput)>;
}
